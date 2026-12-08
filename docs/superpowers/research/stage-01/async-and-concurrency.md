# Async and concurrency: one strategy

Written 2026-12-09 against the pinned toolchain (Rust 1.100.1). **verified** means I read the
source in `~/.cargo/registry/src/`, the page named, or ran the command today; **recalled** means
memory, unchecked. Scratch builds are in
`/private/tmp/claude-501/s/713062087652/scratchpad/stage1/async-and-concurrency/` (`plain`,
`tower`, `macros`, `traits`, `backoff`, `abort`), all under the root lint tables, `clippy.toml`
and `build.warnings="deny"`.

## 1. The strategy I would propose

**In one sentence:** Tokio, one runtime, owned by `zganda-engine`; plain `async fn` and `async`
blocks; native traits written as `fn ... -> impl Future + Send`; `tokio::select!` and `JoinSet`;
`CancellationToken` and `TaskTracker` for ownership; bounded `tokio::sync` channels at the seam,
with the synchronous side using `blocking_recv`; no Tower in our code; no actor library; no
`rayon`; no STM; `rusqlite` behind the existing writer thread.

**Rules a programmer follows**

1. **One runtime, one owner.** `zganda-engine` builds a multi-thread Tokio runtime with a small
   fixed number of workers, named `zganda-engine`, and a blocking pool capped at a few threads.
   `Engine` owns the `Runtime`, the root `CancellationToken` and a `TaskTracker`. Nobody else
   builds a runtime; `#[tokio::main]` is never used (it hides the owner). Tests use
   `#[tokio::test(start_paused = true)]`.
2. **Who may spawn.** Only the engine's account supervisor functions. A protocol crate returns
   futures; it never calls `tokio::spawn`. This is why `tower::buffer` (which spawns, verified)
   and any actor library stay out. A spawn is `JoinSet::spawn` inside a supervisor, or
   `TaskTracker::spawn_on` at the engine's root.
3. **One task tree per account.** Root token, `child_token()` per account, `JoinSet` per account
   for its loops (pull, push-wait, outbox replay, blob fetches). Cancelling the account's token
   ends the subtree; one account failing never touches another (§16).
4. **Cancellation.** A pull may be dropped at any `.await` (read-only). A **push is never
   raced against shutdown**: it is awaited to an end under its own timeout, and a push that
   cannot finish becomes `Unknown` (P9). Never put `Sender::send` of a value that must arrive
   in a `select!` branch: its documentation says the value is lost when another branch wins
   (verified, `tokio-1.54.1/src/sync/mpsc/bounded.rs:776`); use `reserve()` then `permit.send()`.
5. **Futures vocabulary.** From `std`: `Future`, `IntoFuture`, `pin!`, `ready!`, `poll_fn`.
   From Tokio: `select!` (with `biased;`), `join!`, `try_join!`, `JoinSet`, `time::timeout`.
   `futures-core` for the `Stream` trait where a crate's public API returns a stream.
   Not used: the `futures` meta crate, `futures::select!`, `futures::executor`,
   `futures-concurrency`, `futures-lite`.
6. **Async traits.** The backend contract is written as `fn m(&self, ..) -> impl Future<Output =
   ..> + Send;` (below). No `async-trait`, `trait-variant` or `dynosaur`. Engine and runtime are
   generic over the backend type; no `dyn`.
7. **Transport.** No `tower` in our code. Timeouts come from `reqwest`'s builder
   (`timeout`, `connect_timeout`, `read_timeout`), concurrency from one
   `tokio::sync::Semaphore` per account, and retries from a short loop in the code that knows the
   operation, taking its waits from `backon`'s `ExponentialBuilder` (as an iterator only).
   A retry is allowed only when the operation says `Replay::Safe` or the fault proves nothing
   was sent (P9).
8. **Channels.** All `tokio::sync::mpsc` with a capacity, because the same type serves async
   senders (`send().await`), synchronous senders (`blocking_send`) and synchronous receivers
   (`blocking_recv`). `oneshot` for one reply, `watch` for "latest value wins" state (an
   account's condition), `broadcast` not at all. The engine wraps the type so the core and the
   store never name Tokio (rule 10).
9. **The seam.** The core thread is an ordinary `std::thread` that calls `blocking_recv`. The
   engine calls the synchronous store through `spawn_blocking` on the capped blocking pool,
   never on a worker (§15). No `rayon`, no `parking_lot`, no `arc-swap`, no `flume`.
10. **Panics.** Abort on panic means a task panic ends the process (measured below);
    `JoinError::is_panic` is dead code outside tests, so no code handles it.

**What the code looks like** (compiled, `plain/src/`; 132 lines of contract, domain values and
fake, 153 of engine, 78 of transport, outside tests):

```rust
pub trait MailBackend: Send + Sync + 'static {
    /// Pull the changes since `since`.
    fn pull(&self, since: Option<&Cursor>)
        -> impl Future<Output = Result<Pulled, Fault>> + Send;
    /// Push one operation.
    fn push(&self, op: &Operation) -> impl Future<Output = Result<PushEnd, Fault>> + Send;
    // §11 also names "fetch a blob" and "wait for a change": two more methods of this shape.
}

impl MailBackend for FakeBackend {          // an implementor may still write `async fn`
    async fn pull(&self, since: Option<&Cursor>) -> Result<Pulled, Fault> { /* ... */ }
    async fn push(&self, _op: &Operation) -> Result<PushEnd, Fault> { /* ... */ }
}

async fn account<B: MailBackend>(id: AccountId, backend: Arc<B>, every: Duration,
        token: CancellationToken, out: mpsc::Sender<Report>) -> End {
    let mut cursor: Option<Cursor> = None;
    loop {
        let report = tokio::select! {
            biased;
            () = token.cancelled() => return End::Cancelled,
            pulled = backend.pull(cursor.as_ref()) => match pulled { /* Report::Synced / Failed */ },
        };
        tokio::select! {
            biased;
            () = token.cancelled() => return End::Cancelled,
            sent = out.send(report) => if sent.is_err() { return End::ConsumerGone },
        }
        // sleep(every), also raced against the token
    }
}

// Two accounts under one token; `out` is bounded, the consumer is a std thread on blocking_recv.
let mut set = JoinSet::new();
for (id, b) in accounts { let _abort: AbortHandle = set.spawn(account(id, b, every,
    token.child_token(), out.clone())); }
```

The consumer is `while rx.blocking_recv().is_some() { .. }` on a thread named `zganda-core`. The
`Engine` shuts down with `token.cancel(); tasks.close(); timeout(limit, tasks.wait());
runtime.shutdown_timeout(limit)`: every step bounded (P12). Four tests pass, including a
paused-clock run and a real two-worker run that stops within its limit.

## 2. The field

Dates and counts from crates.io today; "12 m" is releases since 2025-12-09. `unsafe` is a token
count over the crate's source (the version in the local registry, which can lag the latest).
"Crates" is from `probe.sh` (total in tree, new to our `Cargo.lock`). Licences are all inside
today's allow list unless noted. Advisories from the RustSec database (head 2026-12-08).

| Candidate | Latest, date | 12 m | Owners | Downloads (90 d) | `unsafe` | Crates (new) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tokio` 1.54.1, `rt-multi-thread,sync,time,macros` | 2026-10-21 | 23 | 2 users and `tokio-rs:core` | 361 M | 1066 | 11 (6) with `net,io-util`; `sync,time,rt`: 2 (2) | **Adopt.** Advisories 2026-0384 (1.54.0 only) and -0386 fixed in 1.54.1 |
| `tokio-util` 0.7.20, `rt` | 2026-10-09 | 3 | same | 283 M | 29 | 14 (10); without `rt`: 6 (6) | **Adopt** for `CancellationToken`, `TaskTracker` |
| `tokio-stream` 0.1.19 | 2026-07-22 | 2 | same | 183 M | 4 | 4 (4) | Only if a crate needs `ReceiverStream` or `timeout`; not by default |
| `smol` 2.0.2 / `async-executor` 1.14.1 | 2024-09-07 / 2026-11-02 | 0 / 1 | `smol-rs` | 9 M / 56 M | 0 (forbid) / 22 | 32 (30) / 9 (9) | Alive, but `reqwest` and `hyper-util` need Tokio: rejected |
| `async-std` 1.13.2 | 2025-08-15 | 0 | | 12 M | | | RUSTSEC-2025-0052: discontinued; fails the gate |
| `glommio` 0.9.0, `monoio` 0.2.4 | 2024-03 / 2024-08 | 0 | | 23 k / 356 k | | 70 (58) | Linux io_uring only; no release in two years: rejected |
| `futures` 0.3.34 (meta) | 2026-08-11 | 3 | `rust-lang-owner` | 248 M | 0 | 16 (11) | Reject: brings executor, `select!`, `Sink` |
| `futures-util` 0.3.34 | 2026-08-11 | 3 | same | 367 M | 136 | 5 (5) minimal | Arrives anyway through `tokio-util`; ours only if `StreamExt` needed |
| `futures-core` 0.3.34 | 2026-08-11 | 3 | same | 370 M | 5 | 1 (1) | **Adopt** for the `Stream` trait in signatures |
| `futures-lite` 2.7.0 | 2026-12-02 | 1 | `smol-rs` | 92 M | 0 (forbid) | 3 (3) | Reject: duplicates Tokio's own |
| `futures-concurrency` 7.7.1 | 2026-01-18 | 2 | 3 users | 9 M | | 15 (11) | Reject: not needed |
| `pin-project-lite` 0.2.19 | 2026-12-02 | 1 | `taiki-e` | 388 M | 12 | 1 | Transitive; direct only if we write a manual `Future` |
| `async-trait` 0.1.92 | 2026-08-08 | 2 | `dtolnay` | 249 M | 2 | 5 (1) | Passes the gate; boxes every call; keep as the fallback for `dyn` |
| `trait-variant` 0.1.3 | 2026-07-22 | 1 | `rust-lang-owner` | 5 M | 0 | 5 (1) | **Fails the gate** (`future_not_send` on its output) |
| `dynosaur` 0.3.1 | 2026-07-03 | 1 | 2 users | 0.7 M | 0 | 6 (2) | **Fails the gate** (`async_fn_in_trait`, `future_not_send`, `unreachable_pub`) |
| `tower` 0.5.3 (`timeout,limit,retry,util`) | 2026-01-12 | 1 | `tokio-rs` people, `tower-rs` team | 286 M | 0 (forbid) | 16 (16) | Works; not adopted (section 3.4) |
| `tower-service` / `tower-layer` 0.3.3 | 2024-08-13 | 0 | same | 258 M / 247 M | 0 (forbid) | 2 (2) | Stable and tiny; not ours to use |
| `tower-http` 0.7.1 | 2026-08-31 | 5 | same | 264 M | 1 | 13 (12) | Server-side and header middleware; no use in a client |
| `reqwest` 0.13.5 | 2026-09-08 | 10 | `seanmonstar` | 310 M | 5 | 112 (91), TLS included | Stage 19's choice; its Tower seams are in 3.4 |
| `hyper` 1.13.1 / `hyper-util` 0.1.21 | 2026-12-07 / 2026-09-24 | 8 / 2 | `seanmonstar`, `hyperium` | 336 M / 261 M | 61 / 17 | 51 (42) with `hyper-rustls` | `hyper` 1 has no `tower` dependency (verified); `hyper-util`'s client is a `tower::Service` |
| `backon` 1.7.0, no default features | 2026-12-02 | 1 | `Xuanwo` | 53 M | 6 | 2 (2) | **Adopt** for the back-off schedule only |
| `tokio-retry` 0.3.2 | 2026-06-09 | 2 | 2 users | 12 M | 0 | 9 (6) | Reject: needs more crates for the same schedule |
| `again` 0.1.2 | 2020-05-31 | 0 | | 0.5 M | | | Dead |
| `backoff` 0.4.0 | 2021-12-14 | 0 | | 21 M | | | RUSTSEC-2025-0012: unmaintained; fails the gate |
| `governor` 0.10.4 | 2025-12-16 | 2 | `antifuchs` | 26 M | 1 | 23 (18) | Reject unless a server demands requests per second; a semaphore does the rest |
| `tokio-scoped` 0.2.0, `moro` 0.4.0, `async-scoped` 0.9.0 | 2022, 2022, 2024 | 0 | single users | 0.6 M, 632, 6 M | | | Reject: see 3.5 |
| `crossbeam-channel` 0.5.17 | 2026-09-05 | 2 | 3 users, team | 184 M | 65 | 2 (2) | Only for sync `select!`; RUSTSEC-2025-0024 fixed in 0.5.15 |
| `flume` 0.12.0 | 2025-12-08 | 0 | `zesterer`, `rust-bus` | 97 M | 0 | 6 (6) | Fallback if the core needs a synchronous `select` (section 3.6) |
| `async-channel` 2.5.0 | 2025-07-06 | 0 | `smol-rs` | 101 M | | 8 (8) | Reject: Tokio's does the job |
| `kanal` 0.1.1 | 2025-03-23 | 0 | one user | 1.5 M | 72 | 4 (4) | Reject: pre-1.0 and unsafe-heavy |
| `crossfire` 3.1.23 | 2026-11-17 | 34 | one org | 0.25 M | | 10 (9) | Reject: 34 releases in 12 months |
| `parking_lot` 0.13.0 | 2026-10-21 | 1 | 2 users | 333 M | 105 | 6 (5) | Reject: panic=abort makes poisoning moot (3.7) |
| `arc-swap` 1.9.5 | 2026-11-09 | 9 | `vorner`, `rust-bus` | 139 M | 66 | 2 (1) | Reject: `watch` covers it |
| `rayon` 1.12.0 | 2026-04-14 | 1 | 2 users | 196 M | 150 (with core) | 6 (6) | Not now (3.10) |
| `stm` 0.4.0, `stm-core`, `async-stm` 0.5.0, `swym` | 2018, 2018, 2024, 2019 | 0 | single users | 2 k, 2 k, 2 k, 3 | 0 / | 8 (7) | Not fit (3.7) |
| `ractor` 0.16.6 | 2026-11-06 | 11 | one user | 0.64 M | 1 | 44 (34) | Reject (3.8) |
| `kameo` 0.22.2 | 2026-07-18 | 6 | one user | 0.58 M | 1 | 31 (22) | Reject (3.8) |
| `actix` 0.13.6 | 2026-11-08 | 1 | team | 3.2 M | 18 | 29 (22) | Reject (3.8) |
| `bastion` 0.4.5 | 2022-01-07 | 0 | 3 users | 6 k | | | Dead |
| `tokio-graceful-shutdown` 0.20.0 | 2026-07-30 | 2 | one user | 0.13 M | | 28 (18) | Reject: a subsystem tree is 40 lines of `JoinSet` and a token |
| `rusqlite` 0.43.0 `bundled` | 2026-11-15 | 9 | 2 users | 78 M | 488 (+4170 in `libsqlite3-sys`) | 14 (9) | Implied by §8 (3.11) |
| `sqlx` 0.9.1 (`sqlite`, `runtime-tokio`, `migrate`, `macros`) | 2026-11-18 | 2 | 2 users | 68 M | | 110 (86) | Fits an async-everywhere design; §8 is not one |
| `diesel` 2.4.1 (`sqlite`) | 2026-12-04 | 12 | team | 14 M | | 22 (17) | Six unsound or vulnerable advisories in 2026 (all patched in 2.3.8 and 2.3.10); no |
| `sea-query` 1.0.2 | 2026-08-12 | 15 | 2 users | 8 M | | 16 (8) | Not needed for a fixed schema |
| `rusqlite_migration` 2.9.0 | 2026-11-23 | 7 | one user | 1.5 M | | 16 (11) | Stage 7's candidate |
| `refinery` 0.10.0 | 2026-10-02 | 3 | 2 users | 4 M | | **fails to resolve** against `rusqlite` 0.43 (`links = "sqlite3"` conflict) | Reject for now |
| `tokio-rusqlite` 0.10.0 / `async-sqlite` 0.8.0 | 2026-11-20 / 2026-12-05 | 3 / 7 | | 1.1 M / 0.1 M | | 19 (14) | Reject: §8 already has the writer thread |
| `loom` 0.7.3, `tokio-test` 0.4.6, `mock_instant` 0.6.1 | 2026-11, 2026-09, 2026-06 | | | | | 20, 5, | Testing area's; named only |

The raw probe output is in `probes.out`, `probes2.out` and `probes3.out` of the scratch directory.

## 3. Reasoning per decision

### 3.1 The runtime

**Tokio.** It is the only runtime the HTTP stack runs on: `reqwest` 0.13.5 and `hyper-util` take
Tokio's I/O and timers (verified: both depend on `tokio`), and the IMAP stack (`tokio-rustls`,
verified in the probes) is the same. `smol` and `async-executor` are alive (releases in 2026,
`futures-lite` 2.7.0 on 2026-12-02), and `smol` forbids `unsafe`; but choosing them means writing
or adapting an HTTP client, and `async-compat` to run Tokio-bound crates beside them. The
strongest case for `smol`: smaller (9 crates), no work-stealing. It loses on the ecosystem alone.
`async-std` is discontinued; `glommio` and `monoio` are Linux-only (macOS and Windows are in the
platform list).

**Flavour.** I recommend `multi_thread` with a small fixed worker count (two to four; stage 14
measures), not `current_thread` on one engine thread.
- Futures must be `Send` anyway: a public trait cannot declare a non-`Send` future on stable
  (3.3), and `LocalRuntime` is behind `tokio_unstable` (verified, `runtime/mod.rs:614`).
  `LocalSet` is stable but gains nothing for a design with no `Rc` in async code.
- The backend parses bytes into domain values (P4) inside its own futures. An initial sync of a
  million messages is CPU work; on one thread it would stall every other account's I/O.
- Cost of multi-thread: 2 to 4 threads, all named and counted in §15's table. The feature is
  free in crates (`rt-multi-thread` adds none over `rt`, verified: both 2 crates).
- The strongest alternative: one thread, simple to reason about, parse on a dedicated pool.
  It is workable for one or two accounts. It breaks first on the thing the project is for.

**Features.** `tokio` with `default-features = false`. Engine: `rt-multi-thread`, `sync`, `time`,
`macros`. Protocol crates add `net`, `io-util`. Dev: `test-util`. Not enabled: `full`, `fs`
(blocking disk is §15's rule), `process`, `signal` (the runtime handle's concern, stage 17),
`parking_lot`, `io-uring`, `taskdump`. Any `tokio_unstable` cfg: none (the repository has no
`RUSTFLAGS`, and a cfg flag would be a build-wide switch).

**Ownership and stopping.** In 1 above. `Runtime::shutdown_timeout` exists (verified,
`runtime.rs:457`) and is the bounded form; plain `drop(Runtime)` waits for blocking tasks without
a limit and must not be used. `JoinSet` aborts its tasks on drop (verified, `join_set.rs:25`);
`TaskTracker` does not (verified, `task_tracker.rs:56`), so the tracker is only for waiting, and
the token is what stops.

**A panicking task under abort on panic.** I ran it (`abort/`): a task indexing out of bounds,
`panic = "abort"`: the panic message is printed, the process exits with status 134 (SIGABRT),
and the `JoinHandle` never sees a `JoinError`. With `panic = "unwind"` the same program prints
`join error, is_panic=true` and goes on. So §16's "an async runtime catches a panicking task;
neither is acceptable" is true of the default and false under our profile; the runtime's
`unhandled_panic` option is unstable (verified, `builder.rs:1315`) and moot. Two cautions:
`cargo test` builds with unwind whatever the profile says (recalled), so a test can observe
`is_panic` that production never can; and the panic message goes to standard error, so rule 10
means no `unwrap` on a value whose `Debug` shows mail data (`use_debug` already bans the
formatting in source, not in std's panic text).

### 3.2 Which parts of `futures`

The brief's list, item by item.

- **`std` already holds** `Future`, `IntoFuture`, `pin!`, `ready!`, `poll_fn`, `Waker::noop` and
  the `AsyncFn*` traits, stable (verified, `core/src/future`, `core/src/task`,
  `core/src/ops/async_function.rs`: 1.64, 1.85). Unstable on 1.100.1: `future::join!`
  (`future_join`) and `AsyncIterator` (`async_iterator`) (verified).
- **`Stream`**: not in `std`. Use `futures-core`'s trait in public signatures (1 crate, 5
  `unsafe`). `StreamExt` is needed only if a crate consumes streams with adapters; Tokio's own
  `tokio_stream::StreamExt` has `timeout` and `merge` but its `next()` needs `Unpin`, so a
  `timeout` stream must be `pin!`-ed (I hit it, `macros/`).
- **`select!`**: `tokio::select!`. It takes plain expressions, pins them itself and has
  `biased;`. `futures::select!` needs every future to be `Fuse + Unpin` (compile error E0277 on
  `std::future::Ready` until I wrote `.fuse()` and `pin!`, `macros/src/futures_side.rs`): more
  ceremony for nothing we need. **Neither macro made a lint fire** under our tables; nor did
  `tokio::join!`, `futures::join!`, `futures::select_biased!`, `FuturesUnordered`,
  `#[tokio::test]` (verified, `macros/` and `plain/`).
- **`join!`**: `tokio::join!` and `try_join!` for a fixed few branches in one task. It is an
  expression that awaits itself: no `.await` after it (the other agent's example is wrong,
  section 6).
- **`FuturesUnordered` against `JoinSet`.** `JoinSet` spawns: each future is its own task, it can
  run on another worker, a panic is a `JoinError` (moot here), and dropping the set aborts them.
  `FuturesUnordered` polls everything inside the current task: no `Send + 'static`, may
  borrow, no parallelism, and the whole set is as slow as its slowest poll. Rule: `JoinSet` for
  anything with an owner and a lifetime (account loops, blob fetches); `FuturesUnordered` not
  at all until a case shows it needs borrowing.
- **Kept out:** `futures` (16 crates, executor, `Sink`), `futures-lite`, `futures-concurrency`,
  `async-compat`, `pin-project`. `pin-project-lite` is in the graph through Tokio; we write it
  only if we hand-write a `Future`, which `async` blocks make unnecessary.
- **`futures-util` has a past:** RUSTSEC-2020-0059 and -0062 (both fixed in 0.3.7 and 0.3.2).
  None applies to 0.3.34.

**Cancellation safety of each pattern** (Tokio's documentation, verified in
`sync/mpsc/bounded.rs`, `sync/oneshot.rs`, `sync/semaphore.rs`):

| Pattern | Safe to drop mid-await? | Rule |
| --- | --- | --- |
| `Receiver::recv`, `recv_many` | Yes: no message was taken | May be a `select!` branch |
| `Sender::send(v)` | The message is not sent and **is lost** | Not for must-deliver values; use `reserve()` |
| `Sender::reserve` | Yes | The way to send inside `select!` |
| `oneshot::Receiver` (as `&mut`) | Yes | |
| `Semaphore::acquire` | Safe, but loses the place in the queue | Fair queue; acceptable |
| `time::timeout(d, fut)` | Drops `fut` on expiry | `fut` must be a read or a push whose end is recorded |
| `CancellationToken::cancelled()` | Yes | The usual first, `biased` branch |
| `JoinSet::join_next` | Yes | |
| `backend.pull()` | By design yes | Read-only |
| `backend.push()` | **No** | Never against shutdown; ends as `Unknown` on timeout |
| `spawn_blocking(f)` | The closure keeps running when its future is dropped | Store calls finish; their reply is dropped |

### 3.3 Async traits

On 1.100.1 (all verified by compiling):

| Form | Gate result | Send bound for callers | `dyn` |
| --- | --- | --- | --- |
| Native `async fn` in a `pub` trait | `async_fn_in_trait` fires (our `-D warnings` makes it an error) | Cannot be written on stable: return type notation is E0658 `experimental` (verified; project goal page 2026 says "intended late this year", blocked on the next trait solver) | No |
| `fn m() -> impl Future<Output = T> + Send` | **Clean** | Fixed in the trait, so `tokio::spawn` works on generic code | No: "references an `impl Trait` type in its return type" (E0038) |
| `#[trait_variant::make(Backend: Send)]` | `future_not_send` fires on the generated local variant, on our own line | Yes | No |
| `#[dynosaur::dynosaur]` | `async_fn_in_trait`, `future_not_send`, `unreachable_pub` | not for a plain async trait | Yes, boxed |
| `#[async_trait]` | **Clean** | `Send` by default | Yes, boxed on every call |

So the first two native forms, and `trait-variant` and `dynosaur` (macros whose output we cannot
reshape: rule 2), leave **the desugared native form** and `async-trait`. I recommend the first.

- **Why no `dyn`:** the engine does not need it. It is generic: `run_account::<B: MailBackend>`.
  The runtime, which depends on every protocol crate (§6), names the concrete types when it
  starts an account: `engine.add_account(id, JmapBackend::new(..))`. If one collection of
  accounts of mixed kinds is wanted, a closed `enum Backend { Jmap(..), Imap(..), Fake(..) }`
  in the runtime, implementing the trait by `match`, is exhaustive (P15) and costs nothing at run
  time. If a `dyn` is ever truly wanted, `async-trait` on a second, narrow trait is the fallback.
  Boxing cost per call is nothing next to a network round trip.
- **Fakes:** a fake with no `.await` must not be `async fn`: `unused_async_trait_impl` (pedantic)
  fires; write `fn m(..) -> impl Future<Output = T> + Send { std::future::ready(..) }` (verified,
  `plain/src/transport.rs` tests).
- **When RTN stabilises**, the trait can become `async fn` with the bound written at the
  use (`B::pull(..): Send`); implementors need no change. Native `dyn` for async traits is a
  project goal for 2026-2027 (recalled from the goal page, verified that it exists).
- **Stage 14's trait carries** `pull`, `push`, `fetch_blob`, and a wait for a server
  announcement. The last is better a method returning the next event as a future (called in a
  loop) than a `Stream`, because a future is what `select!` and cancellation understand.

### 3.4 Tower

**What I built.** Same job twice (`plain/src/transport.rs`, `tower/src/transport.rs`): one
exchange with a timeout, a concurrency limit shared by clones, and a retry that never repeats a
`Replay::Once` request unless the fault proves nothing was sent.

| | Plain | Tower |
| --- | --- | --- |
| Lines outside tests | 78 | 120 |
| New crates for the whole sketch (against our lock) | 11 (tokio, tokio-util and their deps) | 18 (adds `tower`, `tower-layer`, `tower-service`, `tracing`, `tracing-core`, `sync_wrapper`, `futures-*`) |
| Error type | `WireError`, a closed enum | `BoxError` out of `TimeoutLayer`; the policy must `downcast_ref::<WireError>()` and `is::<Elapsed>()` |
| Gate | clean | clean after three reshapings (below) |

Reshapings Tower forced: the opaque `impl Service` return type does not carry `Future: Send`
(`future_not_send` fired in a test; fixed by writing `Future: Send` in the return type); the inner
service's future had to be `Pin<Box<dyn Future>>` to be named; `ServiceExt` has to be imported
`as _`.

**Where Tower is real, and where it is not**, honestly:
- `Service` and `Layer` are a stable, shared vocabulary: `tower-service` 0.3.3 has been unchanged
  since 2024-08 and forbids `unsafe`. `reqwest::Client` implements `Service<Request>` (verified,
  `async_impl/client.rs:2758`) and `hyper_util`'s legacy client is a `Service` (verified,
  `client/legacy/client.rs:669`). `hyper` 1 itself has no `tower` dependency (verified), and
  `hyper-util` offers `TowerToHyperService` as an adapter.
- `reqwest`'s `ClientBuilder::connector_layer` (verified) wraps **connection establishment
  only** (its layer type is `Service<Unnameable, Response = Conn>`), not requests. Request-level
  layers mean wrapping the `Client` from outside, as in my build.
- `reqwest` already has what we would layer: `timeout`, `connect_timeout`, `read_timeout`,
  `pool_max_idle_per_host`, and a `retry` builder. Its default retries "only requests where an
  error or low-level protocol NACK is encountered that is known to be safe to retry" (verified,
  `retry.rs:9`); that is the server proving nothing happened, consistent with P9. A custom
  retry policy overrides it and "requests should not be retried if the server cannot safely
  handle the same request twice" (same file).
- The shape of `Service` is a liability for us: `call` must follow `poll_ready` or
  `ConcurrencyLimit` panics with `expect` (verified, `limit/concurrency/service.rs:86`); that is
  an illegal state with a representation (P3), kept honest only by `ServiceExt::ready`. `Retry`
  needs `Clone` services and `Policy::clone_request`; `RateLimit` is not `Clone`. `Buffer`
  spawns a task (verified, `buffer/service.rs:57`), which breaks the spawning rule.
- The ecosystem itself is waiting: `tower` 0.5.3 is the only release in the last year;
  issue 836 says to wait for return type notation before the "final form" of `Service`, and an
  earlier maintainer comment says an `async fn` `Service` "probably" cannot be considered until
  RTN is stable (verified by search today). A Tower-centred design would be rewritten on that
  day or never.

**Recommendation.** Tower is **not** where the engine's logic, the backend contract or the
protocol crates' public API go. Inside a protocol crate, use `reqwest`'s builder settings. Allow
a Tower layer only where a library asks for one (`connector_layer`), and then as that library's
vocabulary, not ours. The strongest alternative: Tower as the uniform transport stack across
JMAP, IMAP and SMTP, so that one `ConcurrencyLimit`, one tracing layer and one retry policy
exist. IMAP and SMTP are stateful sessions, not request/response, so a `Service<Request>` per
connection is a poor match; I would not bend them to it.

**Plain async functions and the rest.**
- Timeouts: `tokio::time::timeout`. The timeout is the caller's, written where the call is made.
- Retries: **not a layer.** P9 says only the endpoint can decide. The code that knows is the
  backend method (a JMAP `Email/set` with a client-chosen `create` id is repeatable; an
  `EmailSubmission/set` is not). So the retry sits in the backend's own call, driven by the
  operation's `Replay` and by a fault that says `NotSent`. The `Replay` type is two variants
  in the sketch; the engine's rule is the same: an unknown push is never repeated blind
  (§10). `backon` supplies only the schedule: `ExponentialBuilder` with `build()` as an
  iterator, `default-features = false` (2 crates, clean under the gate, bounded by
  `with_max_times`, `backon/`). Its `Retryable::retry` combinator is not used: it takes the
  decision out of our match. `tokio-retry` 0.3.2 does the same with more crates; `again` and
  `backoff` are dead.
- Concurrency limit: `Semaphore` per account; JMAP's own session `maxConcurrentRequests`
  (a server property, protocol crate) sets its size.
- Rate limit: none by default. `governor` (23 crates) only if a provider needs it.
- Back-pressure: a bounded channel and a semaphore are back-pressure. `poll_ready` adds a
  third channel for the same information.

### 3.5 Structured concurrency and cancellation

- **`JoinSet`** (in Tokio, no crate): the account's owner of its loops. Abort on drop.
- **`CancellationToken`** and **`TaskTracker`** (`tokio-util`, feature `rt`; 14 crates, 10
  new, of which `futures-util` and its macro crates are the bulk; `CancellationToken` alone,
  without `rt`, is 6 crates): the root token, `child_token()` per account, and the tracker so that
  `Engine::stop` can wait with a limit. Both used in `plain/src/engine.rs`; both clean.
- **Scoped tasks.** `moro` 0.4.0 (2022, 632 downloads in 90 days, concurrency without
  parallelism, sound because tasks only advance when polled: its README, verified) would suit
  borrowing inside one account function, but is unmaintained for four years and has one user
  base. `async-scoped` 0.9.0 (2024-01) is `unsafe` inside: its documentation says "the purely
  asynchronous API here is inherently unsafe" because `mem::forget` is allowed (verified);
  `tokio-scoped` 0.2.0 (2022) is older still. All three fail on age or on soundness. A task that
  needs a borrow becomes an `async` block in a `join!`, which borrows; a spawned task owns its
  data (`Arc`).
- **Who may spawn:** rule 2 in section 1. The test of "everything that runs has an owner" (P12)
  is then a grep: `tokio::spawn` appears nowhere, `JoinSet::spawn` and `TaskTracker::spawn_on`
  only in the engine.
- **A task tree is a `JoinSet` of `JoinSet`s**; I do not recommend `tokio-graceful-shutdown`
  (28 crates, one maintainer) for what is a token and a few lines.

### 3.6 Channels and the seam

**Rule:** the one channel type is `tokio::sync::mpsc` (bounded), plus `oneshot` and `watch`.
Reasons: it already is in the graph (`sync` alone is 2 crates); `send().await` waits without
blocking a worker; `blocking_send` and `blocking_recv` exist for threads that are not in the
runtime (verified, `bounded.rs:424`, `:1046`); `try_send` gives "drop and reset" where a
queue's policy says so.

| Seam | Channel | When full |
| --- | --- | --- |
| Engine task to the core | bounded `mpsc`, engine-wrapped | The task waits (`send().await`); the account slows, no thread blocks |
| Core thread to the engine | `try_send`, or `blocking_send` on the core's own thread | The core waits (§15: "may slow the core's thread") |
| Engine to the store writer | the store's own synchronous API; the engine calls it from `spawn_blocking` | Waits on a pool thread, bounded by disk |
| An account's condition | `watch` | Latest wins (coalesce) |
| One reply | `oneshot` | Cannot be full |
| GUI to the core | unbounded `std::sync::mpsc` or the exception below | The sender never waits (§15's exception) |

`std::sync::mpsc::sync_channel` is bounded and passed the gate (libraries.md 5.8). It is the
right choice **between two synchronous threads** (core to store writer, GUI to core). `std`'s
`oneshot` and `mpmc` are unstable (verified).

**`spawn_blocking` or a dedicated thread.** The store already has its one writer thread (§8);
that is the dedicated thread. The engine's calls into the store go through `spawn_blocking`
on the capped blocking pool (a pool thread blocks on the writer's reply; it is not an async
worker, which is §15's rule). A second dedicated engine-side "store gate" thread adds a
queue and no isolation. `spawn_blocking` closures cannot be aborted once started (documented
Tokio behaviour; recalled), so the reply is dropped on cancellation and the transaction
finishes: §16's "no transaction is left half applied" holds because the writer commits or rolls
back whole.

**A design question the sketch exposes (developer's choice).** §15 asks for one core inbox with
many senders in order, bounded, with one exception: the GUI's sender never waits. A single
bounded `mpsc` cannot be both. Options:
1. *Two channels and a synchronous select.* `flume` (6 crates, 0 `unsafe`, `Selector` over sync
   and async, but no release in 12 months) or `crossbeam-channel` (`select!`, 65 `unsafe`).
2. *One unbounded `std` channel* where every service reply is already bounded by construction
   (the core issues each request with an identifier and the kit's pending-reply map is itself
   bounded) and streams are `watch`-coalesced. P12 allows the exception only for the GUI, so
   this widens it, and needs saying in §15.
3. *One bounded `mpsc`*, the GUI using `try_send` and on `Full` the shell coalescing in its own
   small queue. This keeps every channel bounded and moves the exception to the shell.
My lean is 3 with a capacity measured in stage 10, because it needs no extra crate and keeps P12
unqualified; 1 if the stage 10 measurement shows the shell's queue is awkward.

### 3.7 Shared state

- **Locks.** Few and local (§15). Under `panic = "abort"` a std `Mutex` can never be poisoned in
  production, yet `lock()` still returns a `Result`, so `unwrap_used` bites. One helper
  (`m.lock().unwrap_or_else(PoisonError::into_inner)`) compiled clean (`backoff/src/lib.rs`);
  put it where the first lock is. `parking_lot` returns the guard directly but is 105 `unsafe`,
  needs Rust 1.95, and the lint table already treats `mutex_atomic`, `mutex_integer`, `rc_mutex`
  as errors: no. `std::sync::nonpoison::Mutex` is unstable (verified).
- **Snapshots read by many** (an account's condition, settings): `tokio::sync::watch` covers it
  and notifies; `arc-swap` (66 `unsafe`, 9 releases) adds nothing.
- **Atomics** for counters. **`Rc`/`RefCell`** inside the one thread that owns it (the core
  owns `Model` without a lock, §12); never in a future that crosses `spawn`.
- **STM.** The developer knows Haskell's. Plainly: no Rust STM crate is fit for use. `stm` 0.4.0
  and `stm-core` are from 2018, `async-stm` 0.5.0 from 2024, `swym` is a 2019 preview; downloads
  are a few thousand; none has an owner beyond one person. `stm` has 0 `unsafe` but a
  `retry`-blocking design on OS threads, not futures; `async-stm` ports it to futures with 8 crates.
  The architecture does not need one: the core's model has one owner; the store's writer is the
  transaction. The nearest idioms: `watch::Receiver::wait_for(pred)` is `retry` on one `TVar`;
  `Semaphore` is a `TVar Int`. Say so in the code's docs, not in a dependency.

### 3.8 Actors and supervision

`ractor` 0.16.6 (44 crates, 34 new), `kameo` 0.22.2 (31, 22), `actix` 0.13.6 (29, 22), `bastion`
(dead since 2022). What they add: a mailbox type, typed messages, a spawn API and supervision
trees that **restart a child that panics**. What the architecture already has is that, by hand:
owner threads with inboxes (§12, §15), engine tasks with a `JoinSet` and a token. And the part
they sell most, panic supervision, is void here: `ractor`'s own README says "If you set
`panic = 'abort'` in your `Cargo.toml`, panics will start cause program termination and not be
caught in the supervision flow" (verified, `README.md:250`); `kameo` and `ractor` both use
`catch_unwind` (verified, `actor.rs:905`, `kind.rs:62`) which cannot fire. P11 says a panic is
a bug that stops the program, so supervision-by-restart is the wrong model for panics; for
faults (errors as values) a loop with `backon` is the restart. Recommendation: the pattern, hand
written; no library.

### 3.9 Time

The brief's question is stage 2's coupling (libraries.md 6.5). My answer:

- **The engine may call** `tokio::time::{sleep, timeout, interval}` and nothing from
  `std::time::Instant`. Under `start_paused = true` the clock is frozen and advances only when
  every task is idle: all four scratch tests relied on it (verified: `engine` and `transport`
  tests run in 0.06 s with sleeps of seconds). It needs `test-util` in dev-dependencies only,
  and the current-thread flavour a test macro defaults to (the `#[tokio::test]` default).
- **The pure crates' clock** is a different thing: a value `Instant`-like passed in, by a port
  (`now()`), because `std::time::Instant::now` is disallowed there (`crates/domain/clippy.toml`).
  So there are two clocks and they need not be one: the pure side gets a timestamp as data from
  the runtime; the engine's timers are Tokio's. A single clock port with `sleep` would have to
  wrap `tokio::time::sleep` anyway and would be a second place to forget the paused clock.
- **Secrets and the user's credentials** stay ports (§11); nothing here changes that.
- `RUSTSEC-2026-0384` (the `Interval` race in 1.54.0): pin at least 1.54.1 (the lock will have
  it; verified fixed).
- Jitter in `backon` seeds from the OS; tests build the schedule without jitter or fix its seed
  (recalled: `with_jitter_seed`).

### 3.10 `rayon`

None today (P12, and it brings a global pool with no owner). A million-message import changes
the arithmetic only if the profile shows parsing on the engine's few workers is the bottleneck.
If it does, the owner is `zganda-engine`: **a Tokio `spawn_blocking` pool is already a bounded,
owned thread set**; use it for parse batches (the blocking cap is the parallelism bound). Only
if that is not enough, `rayon` with an explicit `ThreadPoolBuilder` owned by the engine, never
`par_iter` on the global pool, and ban the global pool in `clippy.toml` by `disallowed_methods`.
That is a stage 16 or 19 decision; it does not change the foundations.

### 3.11 Storage access (briefly)

§8 describes: one writer, many readers, WAL, custom collations, FTS5, SQL in one crate, the
store synchronous, Tokio banned in it. That shape **implies `rusqlite`**:
- `rusqlite` 0.43.0 resolved with `bundled`, `functions`, `collation`, `hooks`, `blob`, `backup`
  and `modern_sqlite` (14 crates, 9 new, verified). Collations and update hooks (change sets) are
  features of it. `libsqlite3-sys` 0.40.0 carries RUSTSEC-2026-0459 patched in 0.39.0: fine.
- `sqlx` 0.9.1 resolved at 110 crates (86 new), requires Tokio inside the store, and moves
  the writer into a pool with the one-writer rule in application code. Its compile-time
  checking and its migrations are the case for it; it is built for async-everywhere, which §6
  declines for the store.
- `diesel` 2.4.1: three 2026 SQLite-backend soundness advisories (patched 2.3.8, 2.3.10): no.
- `sea-query` 1.0.2 (a query builder): not needed for a fixed schema; `refinery` 0.10.0 does not
  resolve beside `rusqlite` 0.43; `rusqlite_migration` 2.9.0 is the stage 7 candidate.
- `tokio-rusqlite` and `async-sqlite` wrap a worker thread in a `Future` API: the writer
  thread we are already building.
**What would have to change for `sqlx`:** §6's "store is synchronous", `deny.toml`'s Tokio
ban for `zganda-store`, §8's "type cannot be copied" one-writer handle (a pool hands out
connections), the live-view readers' threads (§15), and the core's blocking `commit` (§12).

## 4. What the gate said

All commands: `mise exec -- cargo clippy --all-targets --manifest-path <scratch>/Cargo.toml
--config 'build.warnings="deny"'` from the repository root, with the root's lint tables.

**Final state: `plain`, `tower`, `backoff` clean (`macros` clean apart from a `bool_assert_
comparison` in my own test, since fixed).** What fired on the way, and where:

| Lint | Where | On whose line | Remedy |
| --- | --- | --- | --- |
| `async_fn_in_trait` (rustc) | native `pub trait` with `async fn`; `dynosaur` output | ours / macro output | desugar to `-> impl Future + Send` |
| `future_not_send` (nursery) | `trait-variant`'s local variant; `dynosaur`; a returned `impl Service` whose future is not `Send` | the macro's output, which we cannot reshape / ours | avoid the macros; write `Future: Send` |
| `unreachable_pub` | `dynosaur`'s generated trait | macro output | none from our side |
| `unused_async_trait_impl` (pedantic) | a fake `async fn` with no `.await` | ours | `std::future::ready` form |
| `unused_results` | `JoinSet::spawn` (an `AbortHandle`), `TaskTracker::spawn_on` (a `JoinHandle`), `TaskTracker::close` (a `bool`) | ours | `let _x: Type = ..;` as the lint table asks; wrap once in an `Engine` method |
| `dead_code_pub_in_binary` | every `pub` item the unit-test binary never uses | ours | each public item has a test that touches it |
| `inline_modules`, `redundant_imports`, `missing_errors_doc` | my first drafts | ours | ordinary |
| `if_then_some_else_none`, `unused_trait_names` | the Tower policy and `ServiceExt` | ours | `bool::then`, `use ServiceExt as _` |

**Silent:** `tokio::select!` (with `biased;`), `tokio::join!`, `#[tokio::test(start_paused)]`,
`futures_util::{join!, select_biased!}`, `FuturesUnordered`, `tokio_stream::StreamExt::timeout`,
`JoinSet`, `CancellationToken`, `TaskTracker`, `Runtime::Builder`, `Semaphore`, `time::timeout`,
`backon::ExponentialBuilder`, `async-trait`'s expansion. No `allow` or `expect` in any of it.

**Crates added** (against our 74-package `Cargo.lock`): `plain` 15 in the tree, 11 new;
`tower` 22 and 18; `macros` 13 and 9; `traits` 9 and 4; `backon` alone 2 and 2.
**Lines:** transport 78 (plain) against 120 (Tower), outside tests; engine 153;
the contract, domain values and fake 132.
`cargo test` of `plain` and `tower`: 4 tests each pass.

## 5. What it changes in `ARCHITECTURE.md`

All proposals; the developer decides.

1. **§6, the Tokio sentence** ("one async runtime (Tokio is proposed)"): state Tokio as chosen
   once stage 14 accepts it, with "multi-thread, a fixed small number of named workers, a capped
   blocking pool, built and owned by `zganda-engine`".
2. **§6 rules, "`zganda-backend` declares asynchronous traits but holds no executor"**: add that
   the traits are written `fn .. -> impl Future + Send` and are used generically, not as `dyn`
   (3.3).
3. **§11 "The engine owns ... one tree of tasks per account"**: add "only the engine spawns; a
   protocol crate returns futures and never spawns" and "a push is never cancelled; a push that
   cannot end becomes unknown (§10)".
4. **§12 "Tokio lives in the engine"**: add that the engine wraps its channel types so that
   `zganda-runtime`, `zganda-app` and `zganda-store` never name Tokio.
5. **§15, the inbox rule**: decide among the three options in 3.6; as written one bounded
   inbox with an unbounded exception cannot be one channel.
6. **§16, "an async runtime catches a panicking task; neither is acceptable here"**: reword to
   "under abort on panic a runtime cannot catch a task's panic: the process ends".
7. **`deny.toml`'s `tokio` entry** (`wrappers = []`): `wrappers` names the crates that may depend
   on it **directly**, including third parties. The list must hold `zganda-engine`, each protocol
   crate that uses Tokio's I/O, and every third-party crate that depends on it (`tokio-util`,
   `reqwest`, `hyper-util`, `tokio-rustls`, `tokio-stream` and others as the tree grows). The
   same applies to `tokio-util`, `tower`, `tower-service`, `futures-*` should they be banned
   outside the engine. This is the quiet cost of "keep Tokio in the engine": a longer list.
   Also `docs/ANALYZER-CONFIG.md` line 304 explains the empty list on purpose.
8. **§21 Decisions**: "Tokio as the async runtime" moves from Proposed once the developer approves
   the crate (rule 3 of the umbrella).

## 6. The other agent's claims (log lines 1127 to 1505)

| Claim | Result |
| --- | --- |
| "The futures crate does not require its own executor" | **Confirmed.** `futures-util` minimal is 5 crates with no executor |
| `join!(first, second).await` and `join!(a, b).await` | **Refuted.** `tokio::join!` and `futures::join!` are expressions that already await; I compiled both without `.await` |
| "Dropping a `JoinSet` aborts its tasks" | **Confirmed** (`join_set.rs:25`) |
| "Tower is largely runtime-agnostic; the `Service` abstraction does not depend on Tokio" | **Confirmed for the traits** (`tower-service` and `tower-layer`: 2 crates, no Tokio); **the useful middleware needs it**: `timeout`, `limit`, `retry` all enable `tokio/time` (verified, `tower-0.5.3/Cargo.toml`) |
| "Tower requires the caller to provide the retry policy because only the endpoint can tell idempotency" | **Confirmed**: `Policy` has no default; `clone_request` returning `None` is the way to refuse a repeat |
| `ready().await?.call(..)` expresses back-pressure | **Confirmed**, with the cost that `call` without `poll_ready` panics in `ConcurrencyLimit` |
| `timeout(retry(concurrency_limit(tracing(..))))`, "Tower can control cancellation, retries, fallback" | **Partly.** The nesting matters: timeout outside retry bounds the whole retry, inside bounds each try. Fallback is not a layer in `tower` 0.5.3 |
| `BoxCloneService` as the transport field | **Unverified** (not built); `reqwest` uses `BoxCloneSyncServiceLayer` internally (verified) |
| "Tokio channels do not implement `Stream`; `tokio-stream` wraps them" | **Confirmed** (`ReceiverStream`) |
| "`tokio-util::compat` bridges futures and Tokio I/O traits" | **Unverified**: `pub mod compat` exists behind a cfg (verified), not tried |
| "A spawned task normally must be `Send + 'static`" | **Confirmed** (multi-thread flavour) |
| "Choose rusqlite behind a dedicated storage service; the API uses a Tokio channel internally so the caller sees `async`" | **Confirmed for rusqlite and the writer thread; refuted in this design** for the Tokio channel inside the store: §6 and `deny.toml` keep Tokio out of the store. The seam is in the engine |
| "sqlx: larger dependency footprint" | **Confirmed**: 110 crates (86 new) against 14 (9 new) |
| "SQLx does not make concurrent writes possible; WAL, busy timeout, short write transactions" | **Confirmed** as SQLite behaviour (recalled) |
| "rusqlite: backup, blobs, hooks, loadable extensions, SQLCipher" | **Partly confirmed**: `backup`, `blob`, `hooks`, `collation`, `functions` resolve (verified); SQLCipher and loadable extensions not tried |

## 7. Conflicts, pitfalls, what is left, choices that are the developer's

**Conflicts and pitfalls**
- **`async_fn_in_trait` is an error under our gate**, so the idiomatic-looking `async fn` in the
  backend trait cannot be written; the desugared form is the only clean one. No `allow`.
- **Macros we cannot reshape** (`trait-variant`, `dynosaur`) fail the gate; a lint on a macro's
  output has no answer but a configuration grant (rule 2). I did not ask for one.
- **`unused_results` on every spawn** makes spawning noisy: one `Engine` method per spawn site.
- **Test panics are catchable, production panics are not.** Do not write a test that passes only
  because a task's panic was caught.
- **Shutdown is the hard part** (P12): a `spawn_blocking` closure cannot be cancelled;
  `Runtime::drop` without `shutdown_timeout` can wait forever; `Sender::send` in `select!`
  loses a value. Each is in the rules.
- **`tokio` 1.54.0 has RUSTSEC-2026-0384;** keep the three-day rule from taking a release
  that is bad in the other direction: the lock must hold 1.54.1 or later.
- **`deny.toml` wrappers** for `tokio` and friends (section 5, item 7): check with a planted
  violation that a third-party dependent is named, per umbrella rule 5.
- `reqwest`'s default TLS (`rustls` with `aws-lc-rs`, C code) is the TLS area's; the crate counts
  above include it.
- `tower-http` is not used; its version in the local registry (0.6.11) lags the latest (0.7.1).

**Left to a later stage**
- Stage 2: the clock for pure code (3.9).
- Stage 7: store details; `rusqlite_migration` against hand-written migrations; reader pool.
- Stage 10: the core inbox (3.6) and the hop delay.
- Stage 14: worker count, blocking-pool cap, the exact trait, the first `deny.toml` Tokio change.
- Stage 19 and later: `reqwest` features, TLS, `governor` if a provider needs a rate limit,
  `tokio-stream` if streams appear, JMAP push (EventSource) as a stream, `rayon` or not (3.10).
- Stage 24: the helper process's IPC is `std`.

**Choices that are the developer's**
1. Tokio itself, and `tokio-util` (rule 3: each crate approved directly).
2. Multi-thread against current-thread (3.1); I recommend multi-thread.
3. The core's inbox: the three options in 3.6.
4. Whether to allow `async-trait` as a fallback for a `dyn` boundary, and in which crate.
5. Whether Tower may appear at all, for a library that asks for a layer (3.4).
6. `backon` (2 crates, Apache-2.0) for the back-off schedule, or ten lines of our own.
7. How the `deny.toml` `tokio` list is to be kept short (a crate per protocol, or a wider list).

**Sources**
- Source of the versions pinned in `~/.cargo/registry/src/`: `tokio-1.54.1`, `tokio-util-0.7.20`,
  `tower-0.5.3`, `reqwest-0.13.5`, `hyper-util-0.1.21`, `hyper-1.13.0`, `ractor-0.16.6`,
  `kameo-0.22.2`, `backon-1.7.0`; the pinned standard library under
  `references/ref-docs/rust/library/`.
- crates.io API for versions, dates, owners, downloads (fetched today); RustSec advisory
  database head of 2026-12-08.
- Rust project goals: `https://goals.rust-lang.org/2026/rtn.html`,
  `https://goals.rust-lang.org/2026/afidt-box.html`.
- Tower: `https://github.com/tower-rs/tower/issues/753`, `.../issues/836`.
- `async-scoped` documentation (`docs.rs/async-scoped`) and `https://github.com/nikomatsakis/moro`.
- Scratch builds and probe output in
  `/private/tmp/claude-501/s/713062087652/scratchpad/stage1/async-and-concurrency/`
  and `.../test-deps/async-*`.
