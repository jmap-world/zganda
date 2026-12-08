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
10. **Every channel is bounded and says what happens when it is full.** Tokio's `mpsc` where
    either end is a task (a plain thread uses `blocking_send` and `blocking_recv`), `oneshot` for
    one reply, `watch` for a value where the latest wins; `broadcast` is not used. Between two
    synchronous threads, `std`'s `sync_channel`. The engine wraps its channel types so that no
    other crate names Tokio.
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

## Not used

`async-trait`, `trait-variant`, `dynosaur`: the plain form needs no macro, and the last two fail
the lints. `parking_lot`, `arc-swap`, `flume`, `crossbeam-channel`: `std` and Tokio cover what
is needed today.
