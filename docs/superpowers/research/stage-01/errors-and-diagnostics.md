# Errors, failure and diagnostics

Research for stage 1, written on 2026-12-09. Nothing here is adopted: rule 3 has the developer
approve each direct dependency. The report recommends and does not decide.

Marks: **verified** is a command run or a page read today (named); **recalled** is memory,
unchecked. Figures come from the crates.io API fetched on 2026-12-09, the advisory database at
commit `35cac1c` (2026-12-08), the crates' own sources downloaded from crates.io into
`/private/tmp/claude-501/s/713062087652/scratchpad/stage1/errors/dl/`, and the scratch builds in
`.../stage1/errors/x/`. `libraries.md` sections 5.1, 5.2, 5.9 and 6.1 are built on, not repeated.

## 1. The strategy proposed

The developer asked: "thiserror v2 is good but is that all that is needed?" The answer is that
`thiserror` is the one crate that is needed, and that most of a strategy is not a crate at all:
it is five decisions about types, one about panics, and one about where a log line is written.

### 1.1 Rules a programmer follows

1. **One closed `enum` per crate, derived with `thiserror` 2.** This is §16 as written. Variants
   carry typed data (identifiers, small enums, numbers), never a `String` and never a
   `Box<dyn Error>`. The `#[error("...")]` text is English for developers and logs, built only
   from non-private fields; the shell never reads it.
2. **A crate wraps the errors of the crates below it, and only those.** Store, backend contract
   and engine each have their own enum; `EngineError` holds `Store(#[from] StoreError)` and
   `Backend(#[from] BackendError)`. A protocol crate cannot be named by the engine (§6), so
   `zganda-jmap` maps its own `JmapError` into the protocol-neutral `BackendError` at its edge,
   with one `From` impl. That mapping is where a protocol's quirks are decided once.
3. **A variant says what a caller may do, not what happened inside.** The test for a variant is
   "does some caller act differently on it?" `Interrupted(Delivery)` exists because P9 needs to
   know whether the server may have received the request; `Status(u16)` stays inside the JMAP
   crate.
4. **Questions about an error are methods with an exhaustive `match`,** written next to the type
   (`is_transient`, `delivery`), so a new variant is a compile error in one place. No wildcard
   arm: `wildcard_enum_match_arm` is on and stays on.
5. **Private data is private by type.** A field that may hold message content, an address or a
   credential has type `Private<T>` (a one-field wrapper whose `Debug` prints `<private>` and
   which has no `Display`) or `secrecy::SecretString`. Then `{}`, `%field` and a panic message
   from `expect` on the `Result` cannot print it. Rule 10 stops depending on care.
6. **No report layer in any library crate.** No `anyhow`, `eyre`, `error-stack`, `miette` or
   `eros` in domain, store, backend, protocol, engine or core. The one edge that prints a chain
   (the command line, the log) walks `Error::source()` with twelve lines of our own code.
7. **A fault becomes a `Code` in one function, in `zganda-runtime`,** by an exhaustive `match`
   over the engine's error. `Code` is a closed `enum` of unit and small struct variants, with
   typed parameters that are identifiers and enums only. The shell turns a `Code` into words with
   `i18n`; the log writes the `Code` and nothing else about the fault (§1.3).
8. **Retry is data on the error and in the outbox row,** not a library's closure. The error says
   whether the request may have reached the server (`Delivery`); the outbox row holds the attempt
   count and the next attempt time; a pure function `next_attempt(count)` gives the delay.
9. **A panic is a bug and ends the process.** `expect("why this holds")` states an invariant;
   a constructor of a validated value returns `Result`, because bad input is not a bug.
   `catch_unwind` is not used, because it cannot work under `panic = "abort"`.
10. **Diagnostics are `tracing` events written by effectful crates only.** The pure crates
    (`zganda-domain`, `-kit`, `-app`) do not depend on `tracing`; `deny.toml` can say so with a
    `wrappers` list. A fault is logged once, where it is handled, as its `Code` plus identifiers.

### 1.2 What the code looks like

Verified: this compiles, with these lints on, in the scratch package `thiserror-ex` (section 4).

```rust
// zganda-store
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("{0} is not in the store")]
    Missing(MessageId),
    #[error("the database is busy")]
    Busy,
    #[error("table {table} is inconsistent")]
    Corrupt { table: Table },
    #[error("disk failure")]
    Disk(#[from] std::io::Error),
}

// zganda-backend: what the engine sees, whatever the protocol
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("offline")] Offline,
    #[error("authentication required")] AuthRequired,
    #[error("interrupted")] Interrupted(Delivery),            // NotSent | MaybeReceived
    #[error("protocol violation at {at}")] Protocol { at: Stage },
}

// zganda-jmap: its own error, mapped once at the crate's edge
impl From<JmapError> for BackendError {
    fn from(error: JmapError) -> Self {
        match error {
            JmapError::Status(401 | 403) => Self::AuthRequired,
            JmapError::Status(_) => Self::Protocol { at: Stage::Method },
            JmapError::Timeout => Self::Interrupted(Delivery::MaybeReceived),
        }
    }
}

// zganda-engine
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("store: {0}")]   Store(#[from] StoreError),
    #[error("backend: {0}")] Backend(#[from] BackendError),
    #[error("cancelled")]    Cancelled,
}

// zganda-runtime: the one place a fault becomes a code
pub const fn code(error: &EngineError) -> Code {
    match error {
        EngineError::Cancelled => Code::Withdrawn,
        EngineError::Store(StoreError::Busy) => Code::Busy,
        EngineError::Store(StoreError::Corrupt { table }) => Code::StoreDamaged { table: *table },
        EngineError::Store(StoreError::Missing(_) | StoreError::Disk(_)) => Code::StoreUnreadable,
        EngineError::Backend(
            BackendError::Offline | BackendError::Interrupted(Delivery::NotSent),
        ) => Code::Offline,
        EngineError::Backend(BackendError::AuthRequired) => Code::SignInAgain,
        EngineError::Backend(BackendError::Interrupted(Delivery::MaybeReceived)) => Code::Unconfirmed,
        EngineError::Backend(BackendError::Protocol { at }) => Code::ServerMisbehaved { at: *at },
    }
}

// zganda-runtime: the log line carries the code, never the error's text or fields
tracing::warn!(code = ?code(&error), "operation failed");

// any crate: a value that must never print
pub struct Private<T>(T);
impl<T> core::fmt::Debug for Private<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("<private>") }
}
```

### 1.3 From a fault to the shell and the log

The path has three steps, and each is one function:

1. **Fault to `Code`** (above). It is `const`, pure and exhaustive: a new variant anywhere below
   stops the build here, which is P15 working. `Code` should live where both the core and the
   shell can name it (`zganda-domain` is the candidate: it is pure, the core's `Event` can carry
   it, and its parameters are domain identifiers). That placement is the developer's choice.
2. **`Code` to words** is the shell's: a QML `i18n` call on a `Code` name and its parameters.
   The core never formats text (rule 9).
3. **`Code` to the log** is the `tracing::warn!` line. Its fields are `Copy` identifiers and enums,
   so there is nothing private to leak. Verified: `?code` as a field does not trip `use_debug`
   (section 4).

The chain of `source()` texts goes to the log only at the command line and at `debug` level,
because it can be long, not because it is unsafe: rule 5 makes every text in it safe.

### 1.4 What is deliberately not in the strategy

`eros`, `terrors`, `error_set`, `snafu`, `derive_more`, `displaydoc`, `anyhow`, `eyre`,
`error-stack`, `miette`, `tracing-error`, `metrics`, `tokio-console`, OpenTelemetry. Section 2
gives the facts and section 3 the reason for each. The one that deserves the developer's own
decision is `eros`, which they named; it is analysed at length in 3.2.

## 2. The field

Counts of crates are from `probe.sh` (names new to our `Cargo.lock`; it compares by name, so a
second major of a locked crate counts as zero; see 7.1). "Rel" is non-yanked releases since
2025-12-09, prereleases included. "Dl" is crates.io's `recent_downloads` (90 days). `unsafe` is a
token count in `src/` with comments stripped (the same proxy as `libraries.md`); "forbid" means
the root says so (only `secrecy` does).

### 2.1 Error types and composition

| Crate | Newest (date) | Rel | Owner | Dl (90 d) | Licence | unsafe | Crates / new |
| --- | --- | --- | --- | --- | --- | --- | --- |
| thiserror | 2.0.21 (2026-09-23) | 4 | dtolnay | 627 M | MIT/Apache | 0 | 6 / 0 |
| snafu | 0.9.2 (2026-07-21) | 3 | shepmaster | 31 M | MIT/Apache | 0 | 7 / 3 |
| derive_more | 2.1.1 (2025-12-22) | 1 | JelteF | 183 M | MIT | 0 | 11 / 4 |
| displaydoc | 0.2.7 (2026-07-28) | 2 | Manishearth, yaahc | 323 M | MIT/Apache | 0 | 5 / 1 |
| eros | 0.8.1 (2026-10-06) | 18 (4 stable) | mcmah309 | 9.9 k | Apache-2.0 | 369 | 6 / 2 |
| terrors | 0.3.3 (2025-04-22) | 0 | spacejam | 14 k | MIT/Apache | 2 | 1 / 1 |
| error_set | 0.9.2 (2026-06-30) | 1 | mcmah309 | 147 k | Apache-2.0 | 0 | 11 / 6 |
| exn | 0.3.1 (2026-08-25) | 6 | andylokandy, tisonkun | 97 k | Apache-2.0 | 0 | 1 / 1 |
| error-stack | 0.8.0 (2026-08-11) | 3 | TimDiekmann, hashdotai | 2.1 M | MIT/Apache | 4 | 3 / 2 |
| anyhow | 1.0.105 (2026-11-23) | 5 | dtolnay | 343 M | MIT/Apache | 107 | 1 / 0 |
| eyre | 0.6.14 (2026-08-11) | 1 | (eyre-rs) | 29 M | MIT/Apache | 78 | 4 / 4 |
| miette | 7.6.0 (2025-04-27) | 0 | zkat | 32 M | Apache-2.0 | 66 | 8 / 2 |
| tracing-error | 0.2.1 (2024-11-29) | 0 | hawkw | 20 M | MIT | 5 | 10 / 9 |

Notes. The `eros` figure of 369 is 351 in `union_to_enum.rs` (one `downcast_error_unchecked` per
generated conversion), 16 in `error_union.rs`, 2 elsewhere. `eros` has a prerelease `0.9.0-rc.0`
(2026-11-02) on crates.io; the stable line is 0.8.1 and docs.rs `latest` serves 0.8.1 (verified,
`https://docs.rs/eros/latest/eros/index.html`). `eros` was created on 2025-01-22 and has 45
versions, 28,357 downloads in all. `error_set` pulls `regex` (with `aho-corasick`, `memchr`) into
its proc-macro, which brings `Unlicense OR MIT` crates; `thiserror`'s 6 crates are 2 new by
(name, version), see 7.1. `error-stack` with feature `spantrace` is 13 crates, 11 new.
RustSec: `error-stack` RUSTSEC-2026-0198 (unsound `Report::frames_mut`, patched >= 0.8.0),
`eyre` RUSTSEC-2024-0021 (patched >= 0.6.12), `anyhow` RUSTSEC-2026-0190 (patched in 1.0.103); no
advisory for the others in this table (verified, advisory db `35cac1c`). The crates here read the
environment only as follows: `eros` and `error-stack` call `std::backtrace::Backtrace::capture`,
which reads `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE` (verified in their sources); none starts a
thread or reads a clock.

### 2.2 Diagnostics, redaction, retry

| Crate | Newest (date) | Rel | Owner | Dl (90 d) | Licence | unsafe | Crates / new |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tracing | 0.1.44 (2025-12-18) | 1 | tokio-rs team | 327 M | MIT | 7 (+28 core) | 4 / 4 |
| tracing-subscriber | 0.3.23 (2026-03-13) | 1 | tokio-rs team | 227 M | MIT | 27 | 7 / 6 |
| tracing-log | 0.2.0 (2023-10-25) | 0 | tokio-rs team | 195 M | MIT | see source | 4 / 4 |
| log | 0.4.35 (2026-10-30) | 6 | rust-lang | 463 M | MIT/Apache | 6 | 1 / 0 |
| metrics | 0.25.1 (2026-12-01) | 3 | LucioFranco, tobz | 35 M | MIT | not counted | 3 / 2 |
| console-subscriber | 0.5.0 (2025-10-30) | 0 | tokio-rs team | 11 M | MIT | not counted | 92 / 74 |
| opentelemetry (API) | 0.33.1 (2026-10-09) | 3 | OpenTelemetry org | 103 M | Apache-2.0 | not counted | 12 / 6 |
| secrecy | 0.10.3 (2024-10-09) | 0 | tony-iqlusion | 69 M | MIT/Apache | 0 (forbid) | 2 / 2 |
| veil | 0.3.0 (2025-12-22) | 1 | prima-crates | 1.9 M | MIT/Apache | 0 | 7 / 3 |
| backon | 1.7.0 (2026-12-02) | 1 | Xuanwo | 53 M | Apache-2.0 | 6 | 2 / 2 |
| tokio-retry2 | 0.9.1 (2026-01-11) | 3 | (single owner) | 7.5 M | MIT | not counted | 9 / 5 |
| tokio-retry | 0.3.2 (2026-06-09) | 2 | (single owner) | 11.8 M | MIT | not counted | not probed |
| backoff | 0.4.0 (2021-12-14) | 0 | | 21 M | MIT/Apache | | unmaintained, RUSTSEC-2025-0012 |

`tracing`'s `unsafe` and sink figures are `libraries.md` 5.2, not re-measured. `tracing-subscriber`
RUSTSEC-2025-0055 is patched from 0.3.20 (0.3.23 is current). `tracing`
RUSTSEC-2023-0078 is patched in 0.1.40. `backoff` is out because its advisory fails the gate.
`tracing-error` pulls `tracing-subscriber`, hence its 10 crates. `console-subscriber` needs a
Tokio build flag (recalled); its 92 crates include `tonic`, `prost`, `hyper`. Licences seen by the
probes beyond today's allow list: `Unlicense` (via `regex` in `error_set` only), `0BSD`,
`BSD-3-Clause` (via `console-subscriber` only).

### 2.3 Verdicts

- **thiserror 2.** Adopt. Proc-macro only, no `unsafe`, no run-time footprint; generates exactly
  what a hand-written impl would (its own README says switching is not an API break, verified).
- **snafu.** Reject. Context selectors are a second idiom for a gain we do not need: our
  variants are built where the fault is, not wrapped from a `Result` with `.context()`.
  It compiled clean under the lints (section 4).
- **derive_more.** Reject for errors; reconsider only if the owner takes it for newtypes
  (`libraries.md` 5.6). Compiled clean, but needs `#[from(skip)]` and `#[error(not(source))]`
  on every non-error payload, which is noise.
- **displaydoc.** Reject. It turns doc comments into `Display`; with
  `doc_paragraphs_missing_punctuation` and `missing_docs` on, the doc must end in a full stop, which then appears in the message
  (section 4).
- **eros.** Not recommended as the error model; see 3.2. A fair, narrow use is possible and is
  stated there.
- **terrors.** Reject. The same idea as `eros` in one crate with no macros; no release in the
  last twelve months (last: 2025-04-22), 14 k downloads, one owner. It lacks context and has no
  `into_enum` naming beyond `E1..`.
- **error_set.** The most interesting rival: sets of variants that nest, statically closed, a
  plain `enum` at the end. Not recommended now; see 3.3.
- **exn, stackerror, culpa, fehler.** Not considered: `exn` is a context tree (a rival of
  `error-stack`); the others are idle or unmaintained (`fehler` 2020, `culpa` 2024).
- **error-stack, anyhow, eyre, miette, tracing-error.** Reject for the libraries (3.4). `miette`
  may earn a place later, in a stage that parses user-written scripts (Sieve), where source
  spans are the subject; that is a later stage's question.
- **tracing 0.1.44 + tracing-subscriber 0.3.23.** Adopt, as `libraries.md` 5.2 recommends,
  in effectful crates only.
- **tracing-log.** Defer until a dependency emits through `log`; no such dependency exists yet.
- **log.** Reject as our facade (flat records, no spans).
- **metrics, tokio-console, OpenTelemetry.** Reject; 3.7.
- **secrecy.** Adopt for credentials (`libraries.md` 5.9). **veil.** Reject: a derive that is
  worth less than the hand-written `Private<T>` in 1.2, and it adds a crate with a macro.
- **backon.** Not needed for the outbox (3.5); it may serve a connection-level reconnect loop,
  which is the async researcher's call.
- **tokio-retry, tokio-retry2, Tower's retry.** Not needed; same reason. **backoff:** fails the
  gate.

## 3. Reasoning per decision

### 3.1 Closed enums with `thiserror`, and what stacking costs

Why closed: the project's principles ask for it (P3, P15) and the lint table enforces it
(`wildcard_enum_match_arm`). A closed `enum` is the Haskell sum type the developer knows; a
`match` over it is checked by the compiler.

**What stacking costs.** With a closed enum per crate that wraps the one below, the nesting depth
of an error is the number of layers it crosses: store (1), engine (2), runtime (the match). Three
costs are real, and none is large:

- A pattern in `code` is two levels deep (`EngineError::Store(StoreError::Busy)`). Reading is fine
  at two levels; it would be poor at four. The rule that keeps depth at two is rule 2 of 1.1:
  protocol errors do not climb, they are mapped into the neutral `BackendError` at the protocol
  crate's edge.
- Each layer repeats a `#[from]` line per lower crate: one line, not boilerplate.
- A new variant in a lower crate breaks only the `match` over it, in the one function that
  decides what it means; intermediate layers do not change (they hold the lower enum whole).
  This is the property open sets give up (3.2).

The alternative of **flattening** (the engine enum lists every leaf) loses it: every new leaf
edits every layer. `error_set` flattens by machine, see 3.3.

**`thiserror` limits that matter.** A variant marked `#[from]` may hold no field but the source;
a variant that needs context (a table, an id) is written with a field and `map_err`, which is
what the code in 1.2 does. `thiserror`'s `#[backtrace]` support needs nightly in its README
(recalled from the text; not tested), so on stable it adds nothing the strategy needs. The
duplicate `thiserror` 1.0.69 in `Cargo.lock` (from `clang-format` under CXX-Qt) fires
`multiple_crate_versions` for `thiserror` and `thiserror-impl`: **verified**, section 4. The grant
(`allowed-duplicate-crates`) is the developer's.

**Strongest alternative: one error type per function or per concern, not per crate.** It would
say exactly what each function can fail with. In Rust it means a type per function (cost) or an
open set (3.2). The developer's own §16 chose one per crate, and for a million-message program
with a dozen crates that is the readable end of the trade.

### 3.2 `eros`, and open error sets

**What it is.** `ErrorUnion<(A, B, C)>` is a `Box` holding one error whose concrete type is one of
a tuple of types; the tuple is a type-level list (`Cons`/`End`), sealed, up to 26 members, plus
`AnyError` (the set of all errors). `eros::Result<T, (A, B)>` is `Result<T, ErrorUnion<(A, B)>>`.
(All verified in `eros-0.8.1` source and README.)

The operations, each exercised in the scratch package `eros-ex`:

- `.union()` turns a `Result<T, E>` into one whose set is `(E,)`; `bail!(x)` makes a union from
  `x`.
- `.widen()` adds types: the target set must be a superset, in any order (a `(io::Error,
  fmt::Error)` widens to `(fmt::Error, io::Error)`; verified, example `perm`). Widening into a
  smaller set is a compile error, but the message is the type-level list, e.g. ``the trait bound
  `End: SupersetOf<Cons<Error, End>, _>` is not satisfied`` (verified, example `neg_widen`).
- `.narrow::<T, _>()` extracts one type or a smaller set and returns the rest in the type;
  `.recover::<T, _>(|t| ok_value)` handles a type and removes it from the set. Verified:
  `sync_patiently` takes `Result<(), (Busy, io::Error, Offline, ...)>` to a set without `Busy`
  and compiles.
- `.try_recover(...)` is the same for an untyped `AnyError` result.
- `.into_enum()` gives an owned `E1<A>`..`E26<..>` with variants named `A`, `B`, `C`... by
  position. `as_enum` and `as_mut_enum` borrow. `.into_inner()` gives the boxed error;
  `.into_single()` the sole member of a one-type set; `into_std_error()` a `StdError` wrapper.
- `.context(..)`, `.with_context(|| ..)`, `.user_context(..)` and the attribute macro
  `#[eros::context("..{}", arg)]` add context frames.

**Features** (verified, `Cargo.toml`). Default: `context`, `backtrace`. Others: `location` (adds
`#[track_caller]` locations), `user_context` (frames marked for end users), `better_backtrace`
(adds `color-backtrace`, `btparse`), `anyhow` (conversions), `diagnostic` (adds `serde_json`),
`std`. Without `context` and `backtrace` and `location` the context methods are no-ops and the
box is a plain boxed error.

**What it stores at run time.** One heap allocation per error: the error, a `Backtrace` (if
`backtrace`), a `Vec<ContextFrame>` (if `context`; each frame is a string or boxed error plus the
call-site `Location`), a function pointer, and with `location` the creation site. Verified in
`error_union.rs`. `Backtrace::capture()` is called at creation: it reads `RUST_BACKTRACE` /
`RUST_LIB_BACKTRACE` once, and captures only when one is set.

**What it reads from the environment.** Only through that `Backtrace::capture()`. No clock, no
thread (verified by search). `clippy.toml`'s `disallowed-methods` for pure crates cannot see it:
the call is inside the dependency. Pure crates, if they used `eros`, would need
`default-features = false` to keep the environment out.

**Its `unsafe`.** 369 tokens, no `forbid`. An `unsafe impl Send/Sync` for `ErrorUnion`,
`ptr::read` in a boxed re-allocation, and `downcast_error_unchecked` after a `TypeId` check, one per
generated conversion. The soundness argument is "the `TypeId` was checked, and the tuple type
parameter is invariant" (a comment in the source explains the `PhantomData<fn(E) -> E>`). Our
rule is that our own pure crates forbid `unsafe`; a dependency's `unsafe` is judged by its
record, and `eros` has none yet: no advisory (verified), but it is 22 months old.

**Maturity.** One owner (`mcmah309`, who also owns `error_set`). 45 versions since 2025-01-22,
of which 18 in the last twelve months (4 stable: 0.6.0, 0.7.0, 0.8.0, 0.8.1; the rest are
`-rc`/`-alpha`). A minor bump has been a breaking change each time (0.2 to 0.8 in a year); a
`0.9.0-rc.0` is out. 9.9 k downloads in 90 days against 627 M for `thiserror`; reverse
dependencies are few. A yanked release exists (0.3.2, 2025-10-15); a yank in a dependency fails the
gate until the pin moves (the lock is ours, so only matters on update). None of this is a defect.
It is the profile of a young crate in active design, and the stage-1 decision is an
all-application one: we would be its early users.

**Does it work under our gate?** Yes, completely: the `eros` three-layer example, with
`#[eros::context]`, `with_context`, `recover`, `widen`, `into_enum`, `bail!`, produced **no lint
on our lines and none inside macro output**. Section 4. This is a result in its favour that I did
not expect.

**What it would mean for the design.**

1. *§16's "a closed error `enum`, one per crate".* It would be replaced, not extended: the
   crate's vocabulary becomes a set of types (`Busy`, `Offline`, `Interrupted`...) and each
   function lists the ones it can return. Each failure needs its own type with `Error` and
   `Display`, which `eros` does not derive: so `eros` needs `thiserror` anyway (the example's
   `store.rs` is one `#[derive(thiserror::Error)]` struct per failure). The "no enum
   boilerplate" claim is therefore half true: no enum, one struct per failure.
2. *Layer rule P1.* The engine's set is the union of what it calls; to name it, the engine
   writes a 7-member tuple (`Faults`), and a protocol's own set cannot appear in it (the engine
   names no protocol crate), so the mapping into neutral types (`Offline`, `Interrupted`...) is
   still written, as `From` impls or as `map_err`. The layering we already have is the
   boilerplate; `eros` does not remove it.
3. *Exhaustive `match`.* `into_enum` gives `E7::A(..) .. E7::G(..)`, exhaustive and with no
   wildcard arm: the `code` function in `eros-ex` compiles clean. But a reader of the arm
   `E7::E(interrupted)` must look up the tuple to learn that `E` is `Interrupted`; the names are
   positions. `narrow` chains are an alternative but are not a `match` and give no exhaustiveness
   message. `AnyError` results (`eros::Result<T>` with the default) are open: nothing can be
   matched exhaustively on them, which contradicts P15. A ban by `disallowed-types` for
   `eros::AnyError` **fires on the spelling `eros::Result<(), eros::AnyError>` but not on
   `eros::Result<()>`** (the default type parameter does not name it), nor on `bail!("text")`
   or `?` from a foreign error. So the ban is not airtight (verified).
4. *Identity is the type.* A union member is found by `TypeId`; `(io::Error, io::Error)` is a
   legal type but its values cannot be built (verified: error E0283 on `ErrorUnion::new`), and
   an `io::Error` from the disk and one from the network are indistinguishable. Every source
   needs a distinct newtype. A closed enum tells them apart by variant (`Store(Disk(..))`
   versus `Backend(Io(..))`) for free.
5. *Rule 10 (nothing private).* The `context` feature takes any `String`
   (`Into<ContextValue>`), and `{:?}` and `{:#?}` of an `ErrorUnion` print every context frame
   (verified: running `with_context(|| format!("for account {}", "alice@example.org"))` prints
   the address in both `{:?}` and `{:#?}`). Nothing in the types prevents free text. Two defences
   exist: turn off `context` and `backtrace` (then the `context` methods are no-ops, and the
   crate's remaining value is the sets), or ban `eros::Context::context` and `with_context` with
   `clippy.toml` `disallowed-methods`. **Verified: the ban fires on a direct call and on the
   expansion of `#[eros::context]`.** Either defence removes the feature the crate leads with.
6. *Pure crates.* With `default-features = false` it has no environment access, the types are
   pure data, and `Box` allocation is per error. It would be admissible in the pure crates only
   in that form. It is not a reason to choose it there: pure crates have few failures
   (`ParseError`, `Invalid`) and want plain enums.
7. *Interoperating with `thiserror` enums.* `ErrorUnion` does not implement `std::error::Error`
   (the source has `// is_error(&error_union); //todo`), so it cannot be a `#[from]` or `#[source]`
   of a `thiserror` enum; the bridge is `into_std_error()` or `into_enum()` and a hand-written
   `From` (the README shows it, "Approach B"). Mixing is possible, but it is a seam.
8. *Widening cascades.* Adding a type to a lower layer's set makes every `widen()` above it fail
   to compile, with the message quoted above, until every intermediate alias is updated. That is
   what "the type checks the whole call graph" costs; it is also the closed-world guarantee. With
   nested enums only the final `match` changes.

**An OCaml programmer will read it as polymorphic variants. How true is that?** True in the part
they care about: `widen` is the coercion `(e :> [ `A | `B | `C ])`, `recover` and `narrow` are a
`match` that peels some tags and returns the rest at a smaller type, and the set is written in the
signature with no new type declared. The differences are the ones that bite. (a) The tag is a
*type*, not a label, so two sources of the same type collide (point 4). (b) There is no row
polymorphism: you cannot write `[> `A ]` for "A and anything else"; the nearest is `AnyError`, the
open top, which loses the types. (c) The representation is a heap box and a run-time `TypeId`
comparison, where a polymorphic variant is a tagged word; every `narrow` and `into_enum` is a
dynamic test dressed in a static type. (d) Matching a set goes through `E1..E26` with
positional names, where OCaml matches on the labels directly. (e) Up to 26 members. The `eros`
README itself says it is "an open sum type"; its guarantees hold, but the checking is by trait
resolution, so errors read as type-level lists.

**Strongest case for `eros`, stated fairly.** The pain it removes is real in a program where
many functions have different small failure sets and callers handle different subsets: no
function carries a variant it cannot return, `recover` documents what a layer handled, and
there is no intermediate enum to keep in step. A mail engine might have exactly that shape
(sync, send, reconcile, each with its own mix of store, backend and cancellation). Against it:
the layering of our design already narrows each crate's vocabulary to a handful of variants;
the engine is one crate, so its enum has seven or eight variants; the cost of a single
`EngineError` that includes variants a given function never returns is small, and `code` must
handle them anyway because the runtime sees the whole enum.

**A narrow use that would be sound:** inside the engine only, for functions with sharply
different sets, with `default-features = false, features = ["std"]`, with `AnyError` banned, and
converted to `EngineError` by `into_enum` at the engine's public edge. I do not recommend it
for stage 1; it can be adopted later in one crate without touching another, which is a good
reason not to decide it now. That is a point for waiting for `eros` 0.9 and its first year of
use.

### 3.3 `error_set`

It declares sets of variants and generates a plain `enum` per set and `From` between a set and
each superset, flattened:

```text
EngineError := StoreError || BackendError || { Cancelled }
```

Verified in `errorset-ex`: it compiles under the lints with no lint inside the macro output (its
`#[allow(...)]` attributes in the expansion do not trip `allow_attributes`, which does not look
into an external macro). Closer to the closed-enum model than `eros`: the end result is a normal
`enum`, `match` is exhaustive with `wildcard_enum_match_arm` satisfied, and there is no run-time
cost. It is also the nearest to "polymorphic variants with subtyping by explicit coercion": a
`StoreError` converts into an `EngineError` with `?`.

Two things stopped me from recommending it. Its DSL is a macro language of its own (a thing the
developer's rule 2 makes awkward: a `#[display(..)]` on a field that is not used in the text
**fires `unused_variables` inside the expansion, on our field**, and the only reshape is to
print every field; verified), and a one-field variant is taken as a *source*, so
`Missing(MessageId)` does not compile (`MessageId: Error` is required; verified), forcing named
fields. And the flattened enum loses the layer: `Store(Disk(..))` becomes `Disk(..)`, and two
layers' `Disk` variants would have to be told apart by name. I did not test a name clash.
It also pulls `regex` into the dependency graph of the proc-macro (6 new crates, a licence
`Unlicense` option on `aho-corasick` and `memchr`).

### 3.4 Context and report crates

The question is whether the application needs a report layer at all. The answer is no, for
these reasons.

- **What a report is for.** A report (`anyhow::Error`, `eyre::Report`, `error_stack::Report`,
  `miette::Report`) carries a chain of human text and a backtrace to be printed to a developer
  or an operator. zganda's core produces codes, not words (§16, rule 9): the user never reads a
  report, and the log line carries a `Code`. What remains is the developer reading the log, who
  needs the *chain of variants* and a place, and gets that from `source()` and `Debug` of our own
  enums.
- **Free text is the hazard.** `anyhow::Context`, `eyre::WrapErr`, `error_stack::attach` and
  `eros::Context` all accept a `String`. A context string built with `format!` from a message
  field breaks rule 10 and the type system cannot see it. A closed enum has no such door.
- **They leak into the API.** `anyhow::Result` in a function's signature makes every caller
  unable to match; it is the `AnyError` problem of 3.2. `error-stack`'s `Report<C>` is typed,
  but exposes the framework in every signature (the other agent says the same, and I agree).
- **Where one could sit without leaking:** in `zganda-runtime` and `zganda-cli`, at the edge, if
  a developer wants colour and a backtrace on a crash. Their costs are `anyhow` 0 new crates (it
  is in the lock as CXX-Qt's build tooling, 107 `unsafe` tokens) or `eyre` 4 new. For a
  command line whose errors are our own enums, a twelve-line chain printer is smaller than a
  dependency. I would add none, and say so in `DEPENDENCIES.md`.
- **`tracing-error`** captures the `tracing` span stack into an error (`SpanTrace`). It would
  tell, for an error deep in an async task, which account and mailbox span it happened under.
  That is a real want of the "one tree of tasks per account" design (§11). But it costs 9 new
  crates (it takes `tracing-subscriber`), its last release is 2024-11-29, and the same
  information is on the log line if the *handling* site logs inside the span. Reject for now;
  reconsider if faults are found to lose their account.
- **`miette`** is for diagnostics with source spans (parsers, compilers, config files). The only
  zganda part that parses user-written text with spans is a later one (Sieve scripts, perhaps
  query syntax). It is not an error-handling choice for stage 1.

**Strongest alternative: `thiserror` in libraries and `anyhow` in the application,** the common
Rust default. It is cheaper to write. Against it for us: P3 and P15 (an `anyhow::Error` cannot
be matched exhaustively), rule 10 (free-text context), and the fact that the application here is
not a shell around libraries but a core whose every failure must become a code.

### 3.5 Recovery policy, only as far as it shapes types

P9 says only the endpoint can decide whether an operation may be repeated. For error types that
means:

- Every error that can arise *after a request has been sent* says so: `Interrupted(Delivery)`
  with `NotSent` and `MaybeReceived`. A retry decision is a `match` on it; for an operation the
  server treats as idempotent (JMAP `Email/set` with a client id, say) the engine may repeat a
  `MaybeReceived`; for one that is not, it must reconcile first. The error cannot decide; it
  supplies the fact.
- A transient/permanent split is a method (`is_transient`) next to the enum, exhaustive, with no
  wildcard; not a crate trait and not a field set at the raise site.
- The outbox (§10) already holds state across restarts: the attempt count and the next attempt
  time are columns, not a library's in-memory counter. A pure function from `count` to delay (with
  a cap and jitter from an injected seed, to be testable) is twenty lines and is data-driven.
  `backon` 1.7.0 offers `.when(|e| e.is_transient())`, `.notify(..)` and exponential backoff with
  jitter (verified in its source), but its schedule lives in a future's memory and uses `fastrand`
  for jitter; that fits an in-process reconnect loop, which is the async researcher's area. I
  would not use it for the outbox.
- `tokio-retry`, `tokio-retry2` and Tower's `retry::Policy` are the same idea with a different
  closure; none shapes our types more than `backon` does.

### 3.6 Panics

The profile sets `panic = "abort"` for dev and release (`Cargo.toml`, verified). Consequences:

- **The panic hook still runs, then the process aborts** (std docs for `set_hook`, verified: "the
  hook will run with both the aborting and unwinding runtimes"). So a hook may write one safe line
  and flush the log, and must not print the payload without thought: `expect` on a `Result`
  prints the error's `Debug`, and `assert_eq!` prints both sides. This is why rule 5 matters for
  `Debug`, not only for `Display`: a `Private<T>` prints `<private>` there too.
- **`expect` is allowed and `unwrap` is not** (`expect_used` is off, `unwrap_used` on). The
  strategy reads `expect("reason")` as an invariant statement, as the lint table's own comment
  does. `panic_in_result_fn` and `unwrap_in_result` are on: a function that returns `Result`
  may not panic in its body, so a bug found inside one is returned as a variant or the function
  is split. That is a real constraint: an invariant check inside a `Result` function must be
  written as an error variant, or moved out.
- **Constructors return `Result`** for any value built from input (`MessageId::parse`, an
  address, a mailbox name). `expect` is for a constant known valid by construction (and is better
  as a `const` evaluated at compile time where the type allows).
- **`catch_unwind` cannot work.** With `abort` it never returns `Err`. Libraries that catch
  panics (a Tokio task's `JoinError::is_panic`, `rayon`, `std::thread::JoinHandle::join`) will
  never see one in a build of ours. Tokio's panic-catching is therefore dead code, which is §16's
  intent. **Tests are the exception:** Cargo ignores the `panic` setting for tests, benchmarks,
  build scripts and proc macros (Cargo book `profiles`, verified in the local 1.100.1 copy), so
  `#[should_panic]` works in tests and a test cannot show that a library `catch_unwind` is
  harmless; `zganda-test-abort` covers the real case.
- **Nothing unwinds, so no `Drop` runs.** Temp files and lock files are left behind; §16's
  "start-up is recovery" is the answer, and each destructor-based clean-up (a SQLite
  transaction guard, a temp-file guard) is only a convenience for the normal path.
- **Suggestion:** a `disallowed-methods` entry for `std::panic::catch_unwind` and
  `futures::FutureExt::catch_unwind` (same mechanism as the verified `eros` ban), so nobody
  writes code that cannot work. That is the developer's to grant.

### 3.7 Diagnostics

**`tracing` against `log`.** `tracing` (spans, structured fields, one tree of tasks per account);
`log` is flat. Decided in `libraries.md` 5.2; I add three findings.

- A field recorded with `?value` formats `Debug` inside the macro, and `use_debug` is on: it does
  **not** fire. Verified in `thiserror-ex`: `tracing::warn!(code = ?code(error), "..")` and
  `tracing::warn!(error = ?error, "..")` are clean. This closes `libraries.md` section 8 item 3.
- `tracing::Value` is sealed (verified, `tracing-core` `field.rs`): a bare field value must be a
  primitive, `&str`, `dyn Error`, or wrapped with `%` or `?`. A type with `Debug` but no
  `Display` (`Private<T>`) cannot be written `%x`, so the only way to print it is the redacted
  `Debug`.
- The `#[instrument]` attribute records **every argument with `Debug` by default** (verified, the
  `tracing-attributes` doc says so at line 97) and has `skip_all` to avoid it. Recommend the
  `attributes` feature off (as `libraries.md` does), and no `#[instrument]`: spans are written by
  hand with chosen fields. That is a rule 10 decision.

**May the pure crates emit events?** Mechanically yes (no I/O, no clock), but I recommend no. An
event reads a global dispatcher: the function's result no longer depends on its arguments alone,
which is what the pure crates promise ("the same events give the same model"). Cargo can enforce
it as a crate boundary (P14): a `deny.toml` `[bans] deny` entry for `tracing` with
`wrappers` naming the effectful crates, the same device used today for `zganda-domain`. The pure
core reports through values: the fault enters as an `Event`, the runtime logs it. If the core
must say "something odd happened", it returns an `Effect` that the runtime turns into an event.
Verified: the pure crates' `clippy.toml` does not catch `tracing` or `eros`, since neither is in
`disallowed-methods`, so the guarantee would come from the dependency graph and not from the
lint.

**Redaction by type.** `Private<T>` (1.2; verified, `thiserror-ex/src/private.rs`) with a test
that the text of a failing value contains no address; `secrecy::SecretString` for credentials
(`libraries.md` 5.9); `veil` rejected. For types that are *mostly* private (an address, a subject,
a snippet) the domain crate should expose them as a newtype whose `Debug` redacts and which has
no `Display`; the domain-modelling researcher decides the newtypes, the rule is this one's.

**`tracing-subscriber`, `tracing-log`, `tracing-error`.** `tracing-subscriber` `registry` + `fmt`
without `env-filter` in the shells (7 crates, 6 new), as `libraries.md` says; `env-filter` reads
the environment and belongs to the command line only. `tracing-log` is a bridge for dependencies
that emit through `log`; defer until one does (`cargo tree -i log` will say). `tracing-error` is
rejected in 3.4.

**`metrics`.** 3 crates, 2 new. It is a facade with no consumer: a desktop program has no
scraper, and what would be measured (sync durations, queue lengths) is a field on a `tracing`
span or an event. Reject. If rule 7 (measure on the million-message fixture) needs timings, the
benchmark harness records them, not the program.

**`tokio-console`.** `console-subscriber` is 92 crates (74 new), brings `tonic`, `hyper`, a
network listener, and needs a build flag (recalled). A desktop client must not open a diagnostic
port by default. It could be a developer-only build later. Reject for stage 1.

**OpenTelemetry.** 12 crates for the API alone and many more with an exporter (a network
client, a collector to send to). There is no collector, and exporting traces from a mail client is
a privacy question that rule 10 answers before the engineering one does. Reject.

**Qt and QML messages meeting Rust's.** `libraries.md` 6.1 settles this and I confirm its
shape: leave Qt's message handler installed, add a `tracing_subscriber::Layer` in `zganda-shell`
that calls `qt_message_output`, so the process has one sink (Qt's) holding both, and the command
line, which links no Qt, writes the `fmt` layer to stderr. Consequences for errors: (1) the
Layer must never map a level to `QtFatalMsg` (it aborts after the handler returns); (2) Rust
events are not filtered by `QT_LOGGING_RULES`, so the Layer filters by `Targets`; (3) the
`tracing` events a fault produces carry a `Code` and identifiers, so they are safe in whatever
sink Qt picks (journald, Apple unified logging, `OutputDebugString`), which on macOS and Linux
may be readable by other processes of the same user.

## 4. What the gate said

All runs from the repository root with `mise exec -- cargo clippy --manifest-path <scratch>
--config 'build.warnings="deny"' --lib` (and `--tests` where stated), with the `[lints.*]`
tables of the root `Cargo.toml` copied in and the root `clippy.toml` beside the package. Rust
1.100.1, `rust-version = "1.100.1"`, edition 2024. Packages: `thiserror-ex`, `eros-ex`,
`errorset-ex`, `rivals-ex` (snafu, derive_more, displaydoc, terrors), `thiserror-pure` (the
`thiserror-ex` source with `crates/domain/clippy.toml`), `dup-ex` (two `thiserror` majors).

### 4.1 The `thiserror` three-layer example (`thiserror-ex`, about 250 lines with docs)

Final state: **clean** with `--lib`; `cargo test` passes (3 tests). Lints that fired on my first
drafts and how I reshaped; none fired inside `thiserror`'s output.

- `inline_modules`: module bodies must be files. Not about errors.
- `variant_size_differences`: `Protocol { at: &'static str }` was more than three times larger
  than the other variants. Reshaped to `at: Stage` (a one-byte enum). Lesson for error enums: a
  `&'static str` or `u64` field next to unit variants trips this lint; use small enums.
- `match_same_arms` (pedantic): two arms returning `Code::Offline`. Merged with `|`.
- **`rest_pattern_accessible_field` against `unneeded_field_pattern`.** Matching a struct
  variant and ignoring its fields has no spelling that satisfies both: `Corrupt { .. }` trips
  the first, `Corrupt { table: _ }` trips the second. The reshape that works is to *use* the
  fields (here `Code::StoreDamaged { table: *table }`), which is the better design anyway
  (a code with typed parameters), or to use tuple variants. A contradiction in the lint table
  that error enums meet at once; the developer may wish to know.
- `use_debug` did not fire on `tracing::warn!(code = ?code(error), ..)`.
- `thiserror-pure` (domain's `clippy.toml`): clean; the `disallowed-*` entries do not touch
  errors or `tracing`.
- With `--tests` the only lints are `dead_code_pub_in_binary` on every `pub` item (the
  library's own unit-test target is compiled as a binary and has no use of them) and
  `tests_outside_test_module` for `#[test]` functions at the top of an integration-test file.
  The first is **not caused by errors**: it applies to any library crate with `pub` items and no
  in-crate test that uses them, so the gate's `--lib --bins --tests` invocation will hit it in
  the first real crate. The second is cured by a `mod tests` wrapper. I report both so that they
  are not mistaken for properties of the crates under test.

### 4.2 The `eros` three-layer example (`eros-ex`, about 230 lines with docs)

Final state: **clean** with `--lib`, with `eros` 0.8.1 default features, using `bail!`, `union`,
`widen`, `recover`, `into_enum`, `with_context` and `#[eros::context]`; `cargo test` passes.
Nothing fired in `eros`'s macro output, and nothing in my lines except a silly `let _ = count;`
(`let_underscore_untyped`) which I removed. The same `--tests` lints as 4.1.

With `disallowed-methods = [eros::Context::with_context, eros::Context::context]` added to the
scratch `clippy.toml`: the ban fires on the direct call and on the `#[eros::context]` expansion
(reported at the attribute). With `disallowed-types = [eros::AnyError]`: fires on
`eros::Result<(), eros::AnyError>` and not on `eros::Result<()>`.

The scratch example shows the size of the difference. `eros-ex` needs one struct per failure
(`Busy`, `Offline`, `Interrupted`, ...: nine in all, each with a `thiserror` derive), a seven-type
`Faults` tuple in the engine, and a `code` function whose arms are `E7::A(_busy)` ..
`E7::G(_cancelled)`; the `thiserror` version needs five enums and the same `code` function with
named variants. Line counts are comparable; the readability of `code` differs.

### 4.3 The others

- **`errorset-ex`:** clean after reshaping. Fired: an `unused_variables` on a `#[display]`-less
  field inside the macro's expansion (on our field; reshaped by printing it); a hard error for a
  non-`Error` payload in a one-field variant (reshaped to named fields); `variant_size_differences`
  and `unneeded_field_pattern` on my code, as above.
- **`rivals-ex`:** `snafu` clean; `derive_more` clean (with `#[from(skip)]`,
  `#[error(not(source))]`); `terrors` clean; **`displaydoc` fired
  `doc_paragraphs_missing_punctuation` on the doc comments that serve as messages**, so the
  message must end with a full stop. The lint cannot be satisfied without the stop appearing in
  `Display`.
- **`dup-ex`:** `multiple_crate_versions` fires for `thiserror` (1.0.69, 2.0.21) and for
  `thiserror-impl`, as `libraries.md` feared; the remedy is `allowed-duplicate-crates` in
  `clippy.toml` (and `deny.toml`'s `multiple-versions` already only warns).

## 5. What it changes in `ARCHITECTURE.md`

Proposals, each the developer's decision. Quotations are from today's text.

1. **§16, row "Fault":** `A Result carrying a closed error enum, one per crate`. Proposal: add
   one sentence to the section: "A variant carries typed data, never a string. A value that may
   hold message content, an address or a credential has a type whose `Debug` hides it and which
   has no `Display`." (Rule 5; makes "Error text and logs are safe to share" a property of types.)
2. **§16, bullet "The core produces codes, never words":** add where the one conversion lives:
   "A fault becomes a code in one function in `zganda-runtime`, by an exhaustive `match`."
   and say in §7 or §6 where `Code` is defined (candidate: `zganda-domain`).
3. **§16, bullet "The program is built to abort on panic":** add "Neither `catch_unwind` nor a
   library that depends on it is used." and "The panic hook writes one safe line."
4. **§6, rules the graph enforces:** add "**The pure crates do not depend on `tracing`.**
   `deny.toml` lists the crates that may." (P14: a crate boundary is stronger than a lint.)
5. **§17 or `ANALYZER-CONFIG.md`:** if the developer wants it, `disallowed-methods` entries for
   `catch_unwind`; and an explicit entry stating the pair `rest_pattern_accessible_field` and
   `unneeded_field_pattern` and how matches on struct variants are written.
6. **§16 and the docs:** none for `eros`. If the developer takes it later for one crate, §16
   would gain an exception with the rules of 3.2 (`default-features = false`, `AnyError`
   banned, `Context` banned).

## 6. The other agent's claims

Its text is lines 1 to 200 and 420 to 970 of `clean.txt`. Each claim below is a lead I checked.

- **"thiserror and derive_more can produce essentially the same `std::error::Error` type."**
  Confirmed: both compile to the same trait impls (`rivals-ex`). `derive_more` needs
  `#[from(skip)]` and `#[error(not(source))]` on non-error payloads, which its text omits.
- **"eros composes them structurally with tuples, avoiding intermediary enums."** Confirmed in
  `ErrorUnion`; qualified: each failure still needs its own type with `Error` and `Display`
  (3.2, point 1).
- **"narrow, recover and try_recover consume variants and leave the remaining set in the
  type."** Confirmed (`sync_patiently` and the README examples).
- **"Untracked `AnyError` can erase a precise set while allowing downcasting."** Confirmed
  (`narrow`, `try_recover`); and it is the part that breaks exhaustiveness.
- **"Context and backtraces can travel with the value."** Confirmed; the cost on rule 10 is not
  in its text.
- **"OCaml developer → eros: OCaml's polymorphic variants are open."** True in part; see 3.2 for
  the list of differences. Its "closest cultural match" is not an argument for the project.
- **"terrors: less established."** Confirmed: one release in 2025, 14 k downloads, single owner.
- **"error-stack: Report<C>, `change_context`, `attach`, `attach_opaque`, multi-error
  `Report<[C]>`, request by type."** The method names are confirmed in `error-stack` 0.8.0 source
  and README; I did not run it. Its remark that `Report` should not be the canonical type is
  correct for this project.
- **"error-stack ... `thiserror` for named contexts and `Report` for propagation."** Plausible;
  unverified by a build, and rejected for the reasons in 3.4.
- **"miette ... README explicitly demonstrates `thiserror`."** Confirmed (README line 102:
  "`thiserror` ... plays nicely with `miette`").
- **"tracing-error captures the active span stack."** Confirmed from the crate docs
  (`SpanTrace`).
- **"A `#[from]` variant cannot contain unrelated semantic fields."** Confirmed in the
  `thiserror` README (only the source, and possibly a backtrace).
- **"thiserror's statement: switching to hand-written impls is not an API break."** Confirmed
  (README line 48).
- **"anyhow + thiserror is the practical default"** and **"use `error-stack` as the application
  facade, with `thiserror` for the domain."** An opinion for a general application; refuted for
  this one by P3, P15 and rule 10 (3.4).
- **"OpenTelemetry is usually unnecessary for a local desktop application."** Confirmed, and
  stronger: rule 10 excludes it.
- **"Best combined stack: thiserror/snafu, eros, error-stack, tracing + tracing-error, miette,
  backon."** The author says it is too many layers; agreed. Not adopted.
- **"effing-mad / corophage, ractor-supervisor / bastion."** Unverified and out of scope; no
  crate here supplies fault containment (that is the engine's task tree, §11).
- **Its code samples** (`thiserror` with `#[source]` and `#[from]` on one field, in the first
  example) were not compiled. Per the README `#[from]` implies `#[source]`, so the repetition is
  harmless.

## 7. Conflicts and pitfalls; what is left; the developer's choices; sources

### 7.1 Conflicts and pitfalls

- **`thiserror` 1.0.69 in the lock** fires `multiple_crate_versions` (verified). The grant
  `allowed-duplicate-crates = ["thiserror", "thiserror-impl"]` would be added in `clippy.toml`
  and in the three pure crates' copies, with the reason (CXX-Qt's `clang-format`). The probe's
  "0 new" for `thiserror` counts by name only.
- **`rest_pattern_accessible_field` and `unneeded_field_pattern` contradict** on a struct
  variant whose fields are all ignored (4.1).
- **`variant_size_differences` is on** and fires on error enums with one wide variant; payloads
  should be small enums or ids.
- **`dead_code_pub_in_binary` on the unit-test target and `tests_outside_test_module` on
  integration tests** will meet the first crate with a public item (4.1).
- **`panic_in_result_fn`** forbids an `expect` or an `assert!` inside a function that returns
  `Result`; an invariant there becomes a variant or moves out (3.6).
- **A panic message prints `Debug`** of an `Err` and of `assert_eq!` operands; `Debug` must be safe
  (3.6, 3.7).
- **`#[instrument]` records arguments with `Debug`** by default (3.7).
- **`eros` `Debug` prints context strings**; `Display` does not (`{}` prints the root and the
  `source` chain only). A log line using `?error` would leak what `{}` does not (3.2).
- **`eros` 0.x breaks at each minor**; `Cargo.lock` pins it, and Renovate would raise the pin
  weekly. A stable line of four releases in 12 months.
- **The three-day rule**: `eros` 0.9.0-rc.0 is a prerelease and is not taken by a plain
  `"0.8"` requirement; nothing is blocked.
- **Behaviour I did not measure:** the run-time cost of an `ErrorUnion` per error on the million
  message read path (a failure in bulk, e.g. 10^5 parse failures with `RUST_BACKTRACE=1`),
  and `error_set` name clashes between layers.

### 7.2 Left to a later stage

- Sink details, the Qt `Layer`, and the CLI's `fmt` setup: stages 10 and 17 (`libraries.md`).
- The shape of the `Code` type, its parameters and the `i18n` mapping: stage 12 (interface and
  strings).
- The outbox's retry columns and schedule: the stage of the outbox (§10).
- The engine's task tree, cancellation and reconnect loops (and `backon`, if used): the async
  researcher and the engine stage.
- `miette` or similar for Sieve and query diagnostics: the stage that parses them.
- `tracing-log`: when a dependency uses `log`.
- The `Private<T>` newtypes of the domain (address, subject, snippet): the domain-modelling
  researcher.

### 7.3 Choices that are the developer's

1. Whether to keep one closed enum per crate (recommended) or to take `eros` for the engine
   later; and, if `eros`, the three conditions in 3.2.
2. The `allowed-duplicate-crates` grant for `thiserror` (or hold to 1.x, or hand-write).
3. Where `Code` is defined (`zganda-domain` proposed).
4. Whether pure crates may emit events (recommended: no, enforced in `deny.toml`).
5. Whether to ban `catch_unwind` by `disallowed-methods`.
6. Whether `Private<T>` is ours or a derive (`veil`) is adopted; and whether any report crate
   (`anyhow`, `eyre`) is wanted at the command line's edge (recommended: none).

### 7.4 Sources

Read today:
- `https://crates.io/api/v1/crates/<name>` and `/owner_user`, `/owner_team` for the 40 crates of
  section 2, saved in `.../stage1/errors/data/`.
- `https://docs.rs/eros/latest/eros/index.html` (version 0.8.1 served); the `eros` 0.8.1 crate's
  `README.md`, `Cargo.toml`, `src/error_union.rs`, `src/type_set.rs`, `src/narrowing.rs`,
  `src/union_to_enum.rs`.
- Sources and READMEs of `terrors` 0.3.3, `error_set` 0.9.2, `exn` 0.3.1, `error-stack` 0.8.0,
  `thiserror` 2.0.21, `snafu` 0.9.2, `miette` 7.6.0, `tracing-error` 0.2.1, `backon` 1.7.0,
  `veil` 0.3.0 (downloaded from crates.io, treated as data, none run except through the builds).
- The Rust 1.100.1 documentation installed with the toolchain: Cargo book `profiles`
  (the `panic` setting and tests), `std::panic::set_hook`, `std::panic::catch_unwind`.
- `tracing-attributes` 0.1.31 and `tracing-core` 0.1.3x in `~/.cargo/registry/src/`.
- The RustSec advisory database, commit `35cac1c`.
- Repository: `ARCHITECTURE.md` §6 and §16, `Cargo.toml`, `clippy.toml`,
  `crates/domain/clippy.toml`, `deny.toml`, `docs/superpowers/research/stage-01/libraries.md`.
- Scratch: `/private/tmp/claude-501/s/713062087652/scratchpad/stage1/errors/x/` (the packages),
  `.../stage1/errors/lib.sh` (the lint run), `.../test-deps/errors-*` (the probes).

Recalled, not checked: that `tokio-console` needs `tokio_unstable`; Tower's `retry::Policy` shape;
the release history of the `tracing` family beyond the crates.io dates; that `fastrand` seeds
from the environment in `backon`'s jitter.
