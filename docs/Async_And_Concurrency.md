# Async and concurrency

How zganda runs work at the same time: which code is asynchronous, who owns what runs, and how
threads and tasks talk. `ARCHITECTURE.md` §6, §11 and §15 give the layers, the engine and the
threads this follows.

## Rules

1. **Asynchronous code lives in the engine and the protocol crates only.** Domain, kit, core and
   store are synchronous and never name Tokio.
2. **One runtime, one owner.** `zganda-engine` builds a multi-thread Tokio runtime with a small
   fixed number of named workers and a capped blocking pool, and stops it in bounded steps:
   cancel, wait with a limit, `shutdown_timeout`. Nothing else builds a runtime, and
   `#[tokio::main]` is not used.
3. **Only the engine spawns.** Each account has one tree of tasks: a child `CancellationToken`
   and a `JoinSet`. A `TaskTracker` at the root lets shutdown wait for them all. A protocol crate
   returns futures and never spawns; `tokio::spawn` appears nowhere.
4. **A pull may be dropped at any `.await`; a push is never raced against cancellation.** A push
   is awaited to an end under its own timeout, and one that cannot end is recorded as unknown
   (P9).
5. **A value that must arrive is sent with `reserve()` and then `send`.** `Sender::send` in a
   `select!` branch loses its value when another branch wins.
6. **An asynchronous trait method is `fn m(&self, ..) -> impl Future<Output = ..> + Send`.** An
   implementor may write `async fn`. Code is generic over the trait, never `dyn`; where backends
   of several kinds sit in one collection, they are a closed `enum` matched exhaustively.
7. **The vocabulary is `std` and Tokio's.** `Future`, `pin!` and `poll_fn` from `std`; `select!`
   (with `biased;`), `join!`, `try_join!`, `JoinSet` and `time::timeout` from Tokio.
   `futures-core` supplies `Stream` in a public signature; `futures-util` supplies stream
   adapters and `FuturesUnordered`. The `futures` crate, its `select!` and its executor are not
   used.
8. **No Tower in our code.** A timeout is the client's builder setting or `time::timeout`, written
   where the call is made. Concurrency is one `Semaphore` per account. A Tower layer is written
   only where a library's API asks for one.
9. **A retry is a loop in the code that knows the operation.** It repeats only what the
   operation says may be repeated, or what the fault proves was never sent
   ([Error handling](Error_Handling.md), rule 5). `backon`'s `ExponentialBuilder` gives the
   delays, as an iterator; its `retry` combinator is not used.
10. **Every channel is bounded and says what happens when it is full.** Tokio's `mpsc` where either
    end is a task (a plain thread uses `blocking_send` and `blocking_recv`), `oneshot` for one
    reply, `watch` for a value where the latest wins; `broadcast` is not used. Between two
    synchronous threads, `std`'s `sync_channel`. The engine wraps its channel types so that no other
    crate names Tokio. Two kinds of channel have no bound, `std`'s `channel`, because a sender that
    waited there would do harm, and both are bounded by what is sent (The runtime's threads): the
    core's inbox, since the GUI thread sends to it and must never wait, and a shell's delivery from
    the core's thread, in the Qt shell and in the command line, since that thread must not wait for
    a front end. No other channel is made without a bound, but for one that carries a single item,
    such as the word that the runtime has stopped.
11. **Blocking work never runs on an async worker.** The engine calls the synchronous store
    through `spawn_blocking`.
12. **Shared state is rare and local.** No lock crosses a crate boundary. A value that many read
    is a `watch`; a counter is an atomic; anything else is a `std` lock held by one module.
13. **A panic in a task ends the process,** as anywhere else. No code handles a task's panic.

## Shape

```rust
/// A mail protocol, as the engine drives it.
pub trait MailBackend: Send + Sync + 'static {
    /// Pulls the changes since `since`.
    fn pull(&self, since: Option<&Cursor>) -> impl Future<Output = Result<Pulled, Fault>> + Send;
}

async fn account<B: MailBackend>(
    backend: Arc<B>,
    token: CancellationToken,
    out: mpsc::Sender<Report>,
) -> End {
    let mut cursor: Option<Cursor> = None;
    loop {
        let report = tokio::select! {
            biased;
            () = token.cancelled() => return End::Cancelled,
            pulled = backend.pull(cursor.as_ref()) => report_of(pulled, &mut cursor),
        };
        let permit = tokio::select! {
            biased;
            () = token.cancelled() => return End::Cancelled,
            permit = out.reserve() => permit,
        };
        match permit {
            Ok(slot) => slot.send(report),
            Err(_closed) => return End::ConsumerGone,
        }
    }
}
```

## The runtime's threads

`zganda-runtime` owns two threads. `zganda-core` owns the core: the model, the pending replies and
the last view model. `zganda-lookup` owns one of the store's readers and answers the core's
questions to the store, one snapshot for each, so that the core's thread does not wait for a read.

For each item of its inbox the core's thread runs the core, routes the effects in order, and then
hands the shell the changes, if there are any. So a shell has a view's outlet before it is given the
change that names the view.

**The channels between these threads, the GUI thread and the store.**

| Channel | Bound | When full |
| --- | --- | --- |
| The core's inbox: events, replies and the word to stop | None of its own. A shell sends at the speed of its user; the lookup thread one reply for each request, of which the kit keeps at most `PENDING_MOST`; a view one word when it fails, and the store bounds the open views; the runtime "started" and "stop" | Never: a send returns at once |
| The questions to the lookup thread, a `sync_channel` | `LOOKUP_QUEUE` | The core's thread waits, for the disk alone |
| The Qt shell's root delivery: changes, the receiving end of each view and the folders to open | None of its own. The core's thread sends at most one batch of changes and a few ends for each item it takes from its inbox | Never: a send returns at once. The GUI thread takes `DRAIN_SLICE` items, then queues itself again |
| The command line's delivery: changes alone, as it shows no view | None of its own, as above | Never: a send returns at once. The main thread waits for each, up to `PHASE_BOUND` for them all |
| A view's delivery to its item model | `DELIVERY_BOUND` | The outlet gives the item back, and the store's views thread keeps it and offers it again (below) |

**A sender that nothing else bounds** may not send to the inbox as it is: it takes one of a fixed
number of permits before it sends, and waits while none is free. The core's thread gives a permit
back when it takes the item.

**No sender to the inbox takes a lock another thread may hold.** A receiver that blocks inside a
channel of the standard library makes each sender take the channel's waker lock. So the core's
thread takes without blocking and parks when there is nothing, and a sender puts its item and
unparks it.

**Where the core's thread waits:** for its inbox, for room in the lookup queue, and for room in the
queue of the views when it opens one. The last can take as long as an item model's delivery is full,
since a sink with no room holds the views thread: a GUI thread that has fallen behind slows the
core's thread, and never the other way.

**Starting and stopping.** The store opens first, then the lookup thread starts, then the core's.
They end in the other order, each waited for: the front end lets go of its outlets, the core's
thread takes "stop" and handles nothing behind it, the lookup thread ends once its queue is dropped,
and the store ends its views thread and then its writer. An outlet whose front end has gone takes
what it is offered and drops it. The Qt program stops the runtime from a thread of its own and waits
for it `STOP_BOUND`; past that it says so and exits with a failure, every commit being in the
store's log.

## The store's views thread

`zganda-store-views` keeps every live view current. It owns one reader, the store's one
subscription to commits, and the open views with their sinks; the store owns the thread, and stops
it and waits for it before the writer. It does one thing at a time: opens a view, answers a request
for rows, or brings the views up to date. So what a view sends leaves in the order it was made.

**Its channels, and what each does when full.**

| Channel | Bound | When full |
| --- | --- | --- |
| Requests to the thread, a `sync_channel` | `VIEWS_QUEUE` | `Views::open_*` waits for room. `Views::rows` never waits: the request comes back to its caller. `Views::close` does not use it |
| The slot the writer publishes into | One change set of `PUBLISHED_IDS_MOST` identifiers, and one more while the thread waits for a commit its snapshot saw | Commits merge; past the bound the value becomes a reset. The writer waits only for the slot's lock |
| A view's `Sink`, the port its consumer implements | The consumer's | The sink gives the item back, and the thread keeps it and offers it again |

**Where it waits.** With nothing to do the thread parks, in one place. A publication, a `Waker` and
the end of the writer each unpark it. The waker takes no lock: it raises an atomic flag and unparks
the thread, which reads the flag before it parks, so no wake is lost and the GUI thread may ask for
rows. Two short waits come inside its work: it parks for the one publication that its snapshot is
ahead of ([Storage access](Storage_Access.md), rule 12), and it sleeps `SINK_RETRY_MS` between two
rounds of offers to sinks with no room.

**While a sink has no room.**

- No snapshot is open. Items are offered inside the snapshot without waiting; what comes back is
  kept beside its view, the snapshot ends, and only then does the thread wait.
- Nothing is begun while an item is kept: no request is read and no publication taken. So no later
  item passes a kept one, and a view keeps at most what one piece of work made for it. The writer
  goes on, and the slot merges its commits.

In one turn the thread does at most `VIEWS_QUEUE` requests, then brings the views up to date once,
so neither requests nor commits can hold back the other. A request that leaves an item kept ends
the turn's requests: the thread waits until the item is taken and then brings the views up to date
in the same turn, before it reads another request. So requests that keep coming, each with an
answer its sink refuses at first, do not hold a commit back either.

**How a wait for a sink ends.**

- **The consumer takes the item.**
- **The view's owner closes it.** `Views::close` takes the identifier out of the register of open
  views, sets the view's mark and wakes the thread. It waits for nothing but the register's lock,
  which is held for one look and one change, so it returns however full the queue is. The thread
  reads the mark before each offer: once the close has returned at most the one item then being
  offered arrives, and the view is dropped with what was kept for it.
- **The store closes.** It sets a flag, which the thread reads between two requests, two views and
  two rounds of offers. The thread ends without telling any sink, and the end of the queue frees
  every caller that waits for room there.

**A sink never says that its consumer is gone.** It answers "taken" or "no room"; one whose consumer
is gone takes what it is offered and drops it, until the view's owner closes the view. When a view
ends with a fault its sink is told once, and nothing is offered after. A sink is dropped on the
views thread, so it must not own the `Store`, whose last owner waits for that thread.

## Not used

`async-trait`, `trait-variant`, `dynosaur`: the plain form needs no macro, and the last two fail
the lints. `parking_lot`, `arc-swap`, `flume`, `crossbeam-channel`: `std` and Tokio cover what
is needed today.
