# Testing methodology and tooling: research for `docs/TESTING.md`

Researched 2026-12-07. Every version and date below was read today from the crates.io API
(`https://crates.io/api/v1/crates/<name>`), the GitHub API, or the project's own documentation,
unless marked **(recalled)**. "Verified" means read today from the primary source given.

Context that shapes every choice: pure `domain`/`session`, synchronous SQLite `store`, Tokio
`engine`, `bridge` the only `unsafe` crate and the only CXX-Qt user, abort on panic, two test
groups (fast: in-process, no network, no window, no real-time waits, within a budget; slow: the
rest), every lint on, nothing suppressed in source, six platforms, one maintainer.

---

## 1. Recommendation table

| # | Decision | Recommended | Version, release date | Why, in one line |
| --- | --- | --- | --- | --- |
| 1 | Rust runner | **cargo-nextest**, plus `cargo test --doc` as a separate step | 0.9.152, 2026-11-13 | One process per test (fits abort-on-panic and global failpoint state), per-test and global timeouts, filtersets, profiles, `flaky-result = "fail"`, JUnit. |
| 1a | Fast/slow split | Slow tests live in **dedicated integration-test targets named `slow`** (one per crate that needs one), gated by `required-features = ["slow-tests"]`; nextest profiles `default` (fast) and `slow` select them by `binary(slow)` | n/a | The fast group never even compiles slow code; selection is by target, not by a name convention a test can forget. |
| 1b | Fast budget | nextest `profile.default.global-timeout` (whole run) + `slow-timeout = { period, terminate-after }` per test; CTest `--timeout` per test plus a recipe-level wall clock for the C++ group | nextest ≥0.9.100 for `global-timeout` | Both fail the gate on overrun without extra tooling. |
| 2 | Example and table-driven tests | Plain `#[test]` with a table (array of structs) iterated in the body, **rstest** where named cases help; std `assert_eq!` / `assert_matches!`; **similar-asserts** for diffs | rstest 0.29.1, 2026-11-29; similar-asserts 2.0.0, 2026-04-01; `assert_matches!` stable since Rust 1.96 | Matches §17 "table-driven tests of `update`"; std now has `assert_matches!`, so no crate for it. |
| 3 | Property testing | **proptest** with **proptest-state-machine** for model-based tests | proptest 1.12.0, 2026-10-10; proptest-state-machine 0.9.0, 2026-10-10 | Mature, maintained, persisted regressions, `PROPTEST_CASES`/`PROPTEST_RNG_SEED`, reference-model state machines; no runtime threads in the default path. |
| 4 | Fuzzing | **cargo-fuzz + libFuzzer** (`libfuzzer-sys`) with `arbitrary`; each target's body is a plain function also replayed over the corpus by a stable fast test | cargo-fuzz 0.13.2, 2026-06-09; libfuzzer-sys 0.4.13, 2026-06-04; arbitrary 1.5.0, 2026-10-06 | The standard in Rust; `tmin`/`cmin`/`coverage` built in; corpus replay keeps crashes as permanent tests on every platform. |
| 5 | Golden files | **insta** + cargo-insta (file snapshots, review tool); **trycmd/snapbox** for the command-line front end | insta 1.49.0, 2026-10-03; trycmd 1.2.1, 2026-07-21; snapbox 1.2.2, 2026-05-26 | Review workflow, CI refuses to write snapshots, `--unreferenced=reject` keeps them honest. |
| 6a | Time | A **clock port** (trait) for wall-clock time in session/store; Tokio **`test-util`** paused clock (`start_paused = true`) for engine timers | tokio 1.54.1, 2026-10-21 | Tokio's paused clock only governs `tokio::time::Instant`; `SystemTime` needs our own port. |
| 6b | Randomness | One seeded RNG passed in (no `thread_rng` in the core); seed printed on failure | n/a | Determinism by construction. |
| 6c | File system | **tempfile** for real directories; in-memory SQLite (`:memory:` or `file:…?mode=memory`) only where durability is not under test | tempfile 3.27.0, 2026-03-11; rusqlite 0.43.0, 2026-11-15 | Real disk semantics for the store; no simulated FS can intercept SQLite's own I/O. |
| 6d | Network / engine | **Hand-written fake backends** behind the `zganda-backend` traits, driven by proptest-state-machine on a current-thread runtime with paused time; **turmoil** only if a protocol crate needs a simulated socket | turmoil 0.7.2, 2026-04-24 | The architecture already puts a trait seam where the network is; DST frameworks that replace Tokio (madsim) are not needed. |
| 6e | Crash injection | **Explicit step hooks in the store writer**, driven by a test that enumerates every step and reopens; `fail-parallel` if a macro library is wanted | fail-parallel 0.6.0, 2026-07-10 | "Stop at every step" needs an enumerable list of steps; a hook port gives that without global state. |
| 7 | Test doubles | **Hand-written fakes**, no mocking library | (mockall 0.15.0, 2026-06-28, rejected) | §17 already says "no mocks"; fakes test behaviour, mocks test calls. |
| 8 | Coverage | **cargo-llvm-cov** (line + region on stable; Rust and C++ merged through `--include-ffi` / `show-env`); no threshold gate | 0.9.4, 2026-12-06 | One LLVM toolchain for both languages; branch coverage is nightly-only and MC/DC was removed from rustc. |
| 9 | Mutation testing (Rust) | **cargo-mutants**, scheduled weekly and per-PR with `--in-diff`, not in the gate | 27.1.0, 2026-06-02 | Alive and fast; measures test strength where coverage cannot. |
| 10 | Benchmarks | **criterion** (wall time, stored baselines with hardware recorded) + **gungraun** on Linux CI (instruction counts) | criterion 0.8.2, 2026-02-04; gungraun 0.20.1, 2026-11-28 | Criterion is maintained again under `criterion-rs`; gungraun gives noise-free regressions on shared CI runners. |
| 11a | Compile-fail tests | **trybuild**, sparingly, slow group | 1.0.126, 2026-11-30 | The usual tool; stderr snapshots are stable under a pinned toolchain. |
| 11b | Miri | **Not for the bridge's FFI**; use ASan/UBSan on the C++ test binaries instead. Miri only on any pure-Rust `unsafe` the bridge might hold | n/a | Miri cannot execute calls into C++/Qt (its `-Zmiri-native-lib` is experimental, Unix-only and unsound). |
| 12 | C++ framework | **Qt Test**, under **CTest** with `LABELS fast`/`slow` and `TIMEOUT` | Qt 6.12.1 docs; CMake 4.5.1 docs | `QAbstractItemModelTester`, `QSignalSpy`, `QTRY_*`, key/mouse simulation, data-driven tests, `failOnWarning()`; nothing else has these. |
| 13 | Interface tests | Qt Test widget tests on the `offscreen` platform (slow group, since they create windows); accessibility asserted through `QAccessible::queryAccessibleInterface`; no external driver yet | n/a | Open drivers for Qt Widgets are immature (Spix's Widgets support is Qt 6-only and new; KDE's AT-SPI WebDriver is Linux-only). |
| 14 | C++ property/fuzz | **None** for the thin `ui/` layer | n/a | It holds no logic; parsers are in Rust and fuzzed there. |
| 15 | C++ coverage / mutation | **llvm-cov** (clang source-based, merged with Rust); **Mull** only if `ui/` ever grows logic | Mull 0.39.1, 2026-11-19; gcovr 8.9, 2026-12-01 (only if GCC builds need coverage) | Same format as Rust's coverage. |
| 16 | Across the bridge | Rust-side translation logic tested as plain Rust; QObjects and item models tested from C++ with Qt Test (`QAbstractItemModelTester`, `QSignalSpy`) under `QTEST_GUILESS_MAIN`-style mains where no widget is needed | CXX-Qt 0.10.0, 2026-08-24 | This is how CXX-Qt tests itself (C++ Qt Test + `QSignalSpy`, `QT_QPA_PLATFORM=offscreen`, valgrind). |
| 17 | Method | Google test **sizes** (small/medium/large) as the fast/slow definition; a "functional core, imperative shell" shape (many pure tests, few integration); flaky = defect, detected by nextest retries with `flaky-result = "fail"` and scheduled stress runs; no quarantine list | n/a | See §2.17. |

---

## 2. Alternatives and reasoning per decision

### 2.1 Runner, the fast/slow split and the time budget

**cargo-nextest 0.9.152 (2026-11-13), verified** (crates.io; changelog
`https://raw.githubusercontent.com/nextest-rs/nextest/main/site/src/changelog.md`). Licence
Apache-2.0 OR MIT; MSRV 1.91. What it adds over `cargo test`, all verified in the docs today:

- **One process per test.** Matters here twice: a global failpoint registry or a test that
  aborts cannot affect another test, and a hung test is killed on its own.
- **Timeouts.** `slow-timeout = { period = "…", terminate-after = N, grace-period = "…",
  on-timeout = "fail" }` per profile and per override; `global-timeout = "…"` for the whole run
  (since 0.9.100); `bench.slow-timeout`, `bench.global-timeout` (0.9.117). On Windows the test is
  killed through a job object, grace period ignored. (`https://nexte.st/docs/features/slow-tests/`)
- **Retries and flakiness.** `retries = N` or `{ backoff, count, delay, max-delay, jitter }`;
  **`flaky-result = "fail"`** (0.9.131, 2026-03-18) marks a pass-on-retry as a failure, so
  retries become a flake *detector* rather than a mask.
- **Stress runs.** `--stress-count` / `--stress-duration`; since 0.9.148 a stress run exits
  non-zero if any iteration failed. This is the scheduled flake hunt.
- **Filtersets.** `test()`, `package()`, `deps()`, `rdeps()`, `binary()`, `binary_id()`,
  `kind()`, `platform()`, `default()`, `group()` (CLI only, 0.9.133); operators `& | - not`.
  (`https://nexte.st/docs/filtersets/reference/`)
- **Profiles** with `inherits` (0.9.115), `default-filter`, per-test `[[profile.X.overrides]]`,
  **test groups** with `max-threads` (for tests that share a resource), `threads-required`.
- **JUnit** (`[profile.ci.junit] path = "junit.xml"`; `junit.report-skipped` since 0.9.143),
  **archives** (`cargo nextest archive`, reuse a build on another machine), **leak detection**
  (`leak-timeout`), Perfetto/Chrome trace export of a run (0.9.131), JSON schema for
  `.config/nextest.toml` (0.9.134), `nextest-version = { required = "…" }` to pin a minimum.
- **Security note:** 0.9.150 fixed GHSA-vc25-qg58-w57c in the experimental run-recording
  feature; pin `nextest-version = "0.9.150"` or later, and do not enable recording.

**Doctests: nextest still does not run them** (issue nextest-rs/nextest#16, open, checked today
via the GitHub API). Either run `cargo test --doc --workspace` as a separate fast step, or decide
that documentation examples are compiled (`no_run`) and behaviour is tested only in `#[test]`s.
cargo-mutants also warns that behaviour caught only by doctests shows as "missed" under nextest
(`https://raw.githubusercontent.com/sourcefrog/cargo-mutants/main/book/src/nextest.md`).

**Alternative: `cargo test` alone.** Loses per-test isolation, per-test kill, flaky detection,
filtersets. It wins only on doctests and on zero extra tooling. Rejected.

**Splitting fast from slow, options considered:**

| Option | For | Against |
| --- | --- | --- |
| `#[ignore = "slow: …"]` + `--run-ignored only` | Built in; works with `cargo test` | Conflates "slow" with "broken"; Clippy's `ignore_without_reason` only forces a reason string; slow deps still compile into the fast build |
| Test-name prefix (`slow_…`) + filterset `test(/^slow_/)` | Simple | One forgotten prefix silently puts a slow test in the gate; nothing enforces it |
| Separate crate `zganda-slowtests` | Total separation | Tests cannot reach `pub(crate)` items; one crate for unrelated concerns |
| **Dedicated `[[test]] name = "slow"` per crate, `required-features = ["slow-tests"]`** | Fast group never compiles slow code or its dev-dependencies' features; selection by target is structural; `cargo test` without the feature also skips them | Needs `--features slow-tests` (or `--all-features`) in the slow recipe and in Clippy's `--all-targets --all-features` run |

Recommended: the last row, with nextest profiles:

```toml
# .config/nextest.toml (sketch; values are the owner's)
nextest-version = { required = "0.9.150" }

[profile.default]                 # the fast group, run by `just ci`
default-filter = "not binary(slow)"
slow-timeout = { period = "2s", terminate-after = 3 }   # any single fast test over 6 s fails
global-timeout = "120s"                                  # whole fast group budget
retries = 1
flaky-result = "fail"
fail-fast = false

[profile.default.junit]
path = "junit.xml"

[profile.slow]
default-filter = "binary(slow)"
slow-timeout = { period = "60s", terminate-after = 10 }
global-timeout = "2h"
```

**Enforcing the budget.** `global-timeout` terminates the run when exceeded (verified); whether
the exit status is the same "failed" code as a test failure is **not stated in the docs**
(changelog 0.9.148 says the run is reported as "cancelled" by the global timeout): measure it
with a planted `sleep`. Two weaknesses of a wall-clock budget: it varies by runner and by
parallelism. A complementary check that is machine-stable is the **per-test** limit
(`terminate-after`), which catches the usual cause (one test that waits on real time). A
third option is a recipe that reads `junit.xml` and fails on the sum of test times; it is our own
code, so rule 3 counts against it.

C++: `set_tests_properties(… PROPERTIES LABELS "fast" TIMEOUT 5)` and `ctest -L fast`, `ctest
-L slow`; `ctest --repeat until-fail:N` for flake hunts (CMake 4.5.1 docs, verified). Qt Test's
own per-function watchdog is `QTEST_FUNCTION_TIMEOUT` (milliseconds, default five minutes,
`qFatal` on expiry; verified in the Qt 6.12.1 overview).

### 2.2 Example and table-driven tests; assertions

Verified versions: rstest 0.29.1 (2026-11-29, MIT OR Apache-2.0, 45.7 M downloads/90 days);
test-case 3.4.1 (2026-11-01, MIT); pretty_assertions 1.4.1 (2024-09-15, no release in two years);
similar-asserts 2.0.0 (2026-04-01, Apache-2.0); googletest 0.14.4 (2026-10-27, Apache-2.0);
assert_matches 1.5.0 (2021-02-05, dormant).

- **std `assert_matches!` is stable since Rust 1.96** (rust-lang/rust#137487 merged 2026-02-12,
  milestone 1.96.0; tracking issue #82775 closed 2026-05-27). The `assert_matches` crate is no
  longer needed. The release-notes link places it at the std root; confirm the import path on a
  build.
- For `update` (messages in, model and effects out), a table is a `const`/`static` array of
  `Case { name, given, msgs, expect_model, expect_effects }` iterated in one `#[test]`, with the
  case name in the failure message. This needs no library. Its weakness, that the first failure
  hides the rest and nextest sees one test, is what **rstest `#[case]`** fixes: each case becomes
  its own test function that nextest lists, times and retries separately. rstest also gives
  fixtures and `#[values]` (cartesian products).
- **test-case** does the same as rstest's `#[case]` with less; pick one, and rstest has more
  use (rstest 45.7 M vs test-case 15.3 M downloads in 90 days) and fixtures.
- **similar-asserts** gives a line diff on `assert_eq!` failure, by the author of insta (shared
  `similar` dependency). pretty_assertions does the same but is unreleased since 2024.
- **googletest-rust** (matchers, non-fatal `expect_that!`) is maintained, but brings a second
  assertion vocabulary; strict Rust projects (rustc, cargo, rust-analyzer, tokio) use std
  asserts plus snapshots **(recalled)**. Rejected as a default.
- Interaction with Clippy `restriction`: `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`
  all fire in tests. Clippy has `allow-unwrap-in-tests`, `allow-expect-in-tests`,
  `allow-panic-in-tests`, `allow-indexing-slicing-in-tests` (also `allow-dbg-in-tests`,
  `allow-print-in-tests` **(recalled)**) in `clippy.toml`, applying to `#[test]` functions and
  `#[cfg(test)]` code (verified, `https://doc.rust-lang.org/clippy/lint_configuration.html`).
  These are configuration, not source suppression, so they fit the rules; each is an owner
  exclusion. The alternative is tests returning `Result<(), E>` and using `?`
  (testresult 0.4.2, 2026-09-16, gives a catch-all error type with location).

### 2.3 Property testing

| Crate | Version, date (verified) | Shrinking | Persistence / seeds | Stateful | State |
| --- | --- | --- | --- | --- | --- |
| **proptest** | 1.12.0, 2026-10-10; MSRV 1.88 | Strategy-coupled value trees (shrinks through `map`, poorly through `prop_flat_map`) | `proptest-regressions/<path>.txt` by default (`FileFailurePersistence::SourceParallel`); `PROPTEST_RNG_SEED`; `PROPTEST_CASES` (default 256); `PROPTEST_MAX_SHRINK_ITERS` | proptest-state-machine 0.9.0 | Active (rand 0.10 update, soundness fixes in 1.12) |
| proptest-derive | 0.9.0, 2026-10-10 | — | — | — | `#[derive(Arbitrary)]` for proptest |
| test-strategy | 0.4.5, 2026-02-11 | — | — | — | `#[proptest]` attribute and derive; third-party |
| quickcheck | 1.1.0, 2026-02-10 | Type-based `shrink()` per type | No persistence file | No | Revived after years; still minimal |
| bolero | 0.13.7, 2026-10-03; MIT | Engine-dependent | Corpus directories | Via `TypeGenerator` | One main maintainer (AWS, s2n-quic); front end over libFuzzer/AFL/honggfuzz/Kani |
| arbtest (+arbitrary) | 0.3.2, 2024-12-18 | Shrinks by shrinking the random byte seed | Prints a seed to paste back | No | Tiny, by matklad; dormant since 2024 |
| **hegeltest** (Hegel) | 0.54.3, 2026-12-01; MIT; created 2026-03-16 | Hypothesis-style internal (choice-sequence) shrinking: best in class | Database, `#[hegel::reproduce_failure("…")]` blobs, `HEGEL_SEED`, `hegel.toml` profiles (`development`, `ci`, custom), `HEGEL_TEST_CASES` | `#[hegel::state_machine]`, concurrent state machines | **Beta**: minor versions are breaking and arrive weekly (0.53.0 on 2026-11-17 to 0.54.3 on 2026-12-01); Rust on Windows "somewhat experimental"; engine `libhegel` is in-process Rust with a C ABI; C++ frontend Linux/macOS only (`https://hegel.dev/compatibility`) |

Recommendation: **proptest + proptest-state-machine**. It is the one that is mature, stable,
cross-platform, and already gives every §17 need: the law of views (random change sequences,
diff applied to a copy, compared with the re-run query) is a plain `proptest!`; "the engine
converges" and "never sent twice" are `ReferenceStateMachine` (reference model: the server's
state as a map) + `StateMachineTest` (system: engine + fake backend + store) with
`prop_state_machine! { #[test] fn converges(sequential 1..40 => EngineTest); }`
(verified in the proptest book via Context7).

How a property is written, for TESTING.md:

- **Case counts.** Default 256. Fast group: leave the default or lower per test via
  `ProptestConfig::with_cases(n)`; slow group: `PROPTEST_CASES=10000` in the `slow` nextest
  profile's environment (nextest sets per-profile env through overrides **(recalled; check the
  key)**). Note `PROPTEST_CASES` is overridden by an explicit `with_cases` in source.
- **Seeds.** Random by default; failure prints the seed and persists the minimal case.
  `PROPTEST_RNG_SEED=<u64>` reproduces a run.
- **Failure persistence.** Commit `proptest-regressions/` files; persisted cases are replayed
  before new ones on every run. That is how a found case becomes permanent. Better still, copy
  the shrunk case into an explicit example test with a name that says what it found.
- **Determinism.** The code under test must be deterministic for shrinking and replay to work;
  in the engine harness, use the paused Tokio clock and a seeded RNG drawn from the strategy.
- **Features.** proptest's default features include `fork` and `timeout`, which run cases in a
  subprocess (rusty-fork, tempfile). Consider `default-features = false, features = ["std",
  "bit-set"]` to keep the tree small; measure what remains.
- **Watch Hegel.** Its shrinking and state-machine support are stronger and it covers C++ too;
  revisit when it reaches 1.0 and Windows is supported.

### 2.4 Fuzzing

Verified: cargo-fuzz 0.13.2 (2026-06-09); libfuzzer-sys 0.4.13 (2026-06-04, licence
`(MIT OR Apache-2.0) AND NCSA` because it vendors libFuzzer); afl 0.19.2 (2026-12-05);
honggfuzz 0.5.63 (2026-11-22); libafl 0.16.1 (2026-08-11, MSRV 1.93.1); bolero 0.13.7.

- **cargo-fuzz still needs nightly** and, per its README, "only works on x86-64 and Aarch64, and
  only on Unix-like operating systems (not Windows)" (verified,
  `https://github.com/rust-fuzz/cargo-fuzz`). It runs on macOS arm64 and Linux x64/arm64.
- **afl.rs** (AFL++): Rust Fuzz Book lists x86-64 Linux, x86-64 macOS and ARM64 macOS; **Linux
  arm64 is not listed** (verified,
  `https://raw.githubusercontent.com/rust-fuzz/book/master/src/afl/setup.md`). Needs
  `cargo afl system-config` (sudo) for best results. AFL++ itself is AGPL-3.0 (a tool, not
  linked into the product).
- **honggfuzz-rs**: Linux-centred. **LibAFL**: a library for building fuzzers; too much for a
  one-maintainer project. **bolero**: one test that runs as a random property test under plain
  `cargo test` and as a fuzz target under `cargo bolero test --engine libfuzzer|afl|honggfuzz`;
  attractive, but it vendors C fuzzers and rests on one maintainer.

Recommended shape:

1. Each parser exposes (or its crate's test support holds) `fn fuzz_one(data: &[u8])` that calls
   the parser and asserts totality (value or error, no panic) plus any round-trip property.
2. `fuzz/` crate (cargo-fuzz layout) with one `fuzz_target!` per boundary, structure-aware
   through `arbitrary::Arbitrary` where the input has structure (for instance an IMAP response
   sequence rather than raw bytes).
3. **Corpus replay as a fast, stable test on every platform**: a test (datatest-stable 0.3.3,
   2025-09-29, a nextest-compatible file-driven harness, or a plain loop over a directory) feeds
   every file in `fuzz/corpus/<target>/` and `fuzz/regressions/<target>/` to `fuzz_one`. A crash
   found by the fuzzer is minimised (`cargo fuzz tmin`) and committed to `regressions/`; it is
   then a permanent test that needs no nightly.
4. Corpus kept small in the repository after `cargo fuzz cmin`; the large working corpus lives
   in CI cache or a separate branch.
5. Scheduled CI on Linux x64 and arm64: each target for a fixed time
   (`-- -max_total_time=600`), ASan on by default in cargo-fuzz (`--sanitizer address`), with an
   occasional run without sanitizer for speed. ClusterFuzzLite is possible (its GitHub Actions
   live in the oss-fuzz repository, active 2026-12-03; the docs repo saw one commit in 2026), but
   a plain scheduled workflow is simpler for one maintainer.
6. Windows: no fuzzing; corpus replay only. macOS arm64: local fuzzing works.
7. Abort on panic: libFuzzer treats an abort as a crash, so the product's `panic = "abort"` is
   compatible; cargo-fuzz builds the fuzz profile itself.

### 2.5 Golden files and snapshots

Verified: insta 1.49.0 / cargo-insta 1.49.0 (2026-10-03, Apache-2.0); insta-cmd 0.7.0
(2026-06-14); expect-test 1.5.1 (published 2024-12-21); goldenfile 1.11.0 (2026-02-25);
snapbox 1.2.2; trycmd 1.2.1; assert_cmd 2.2.2; assert_fs 1.1.4.

- **insta** (`https://insta.rs/docs/advanced/`, verified): `INSTA_UPDATE` is `auto` (=`no`
  when `CI` is set, else write `.snap.new`), `new`, `always`, `unseen`, `no`, `force`;
  `cargo insta review` to accept or reject; `cargo insta test --unreferenced=reject` fails on
  orphan snapshots; redactions and filters for unstable data; `glob!` for one snapshot per input
  file (fixture databases, recorded exchanges). Since PR #924 (2026-06-11) an explicit `--accept`
  overrides `CI=true`.
- **How snapshots stay honest:** CI never writes (`CI=true`, `INSTA_UPDATE=no`); a snapshot change
  appears in the diff and is reviewed like code; `--unreferenced=reject` in the slow/full run;
  snapshots of *data* (Debug/YAML of model and effects), never of formatted user text (the core
  produces codes, not words); keep each snapshot small enough to read.
- **expect-test** (inline, `UPDATE_EXPECT=1`, no review tool) is what rust-analyzer uses; fewer
  dependencies, less tooling. A reasonable choice if the owner prefers inline expectations.
- **goldenfile**: minimal, no review workflow.
- **CLI (rule 15):** **trycmd** for file-driven `cmd`/`stdout` cases (`TRYCMD=overwrite` to
  update) and **snapbox** for programmatic cases; both from the assert-rs project that cargo
  uses. insta-cmd is the alternative if insta is already adopted. CLI end-to-end tests spawn a
  process, so by rule 17 they are in the slow group unless run in-process through the runtime
  handle.

### 2.6 Time, randomness, file system, network; fault and crash injection

**Time.** `tokio::time::pause()` and `#[tokio::test(start_paused = true)]` need the `test-util`
and `time` features and a `current_thread` runtime; the clock auto-advances to the next timer
when the runtime is idle; **it affects only Tokio's `Instant`, "and the `Instant` in std
continues to work as normal"** (verified, `https://docs.rs/tokio/latest/tokio/time/fn.pause.html`).
Consequences: the engine must take time only through `tokio::time`; wall-clock time (message
dates, "last synced") must come through a clock port injected into session/engine; `SystemTime`
and `std::time::Instant` are banned in core crates (§17's banned-API lint already does this for
domain/session). `mock_instant` 0.6.1 (2026-06-08, 0BSD) is a global-state alternative; rejected
in favour of an explicit port.

**Deterministic simulation.**

| Tool | Version, last activity (verified) | What it does | Fit |
| --- | --- | --- | --- |
| turmoil (tokio-rs) | 0.7.2, 2026-04-24; commits 2026-12-03 | Many hosts on one thread; simulated network; new `turmoil-net` (0.1.0) and `turmoil-fs` (0.1.0, 2026-10-19: torn writes, crashes) | Good for protocol crates against a simulated server socket; cannot intercept SQLite's C I/O |
| madsim | 0.2.34, 2025-10-11; last commit 2026-02-16 | Replaces Tokio and std via `cfg(madsim)` | Invasive; slowing activity. Rejected |
| shuttle (awslabs) | 0.9.11, 2026-12-02 | Randomised schedule exploration for concurrent code | Only if we write our own sync primitives |
| loom | 0.7.3, 2026-11-08 | Exhaustive interleavings for small lock-free code | Same; the architecture shares no locks across crates |
| stateright | 0.31.0, 2025-07-27 | Model checker for actor systems | Out of scope |

The engine talks to backends through `zganda-backend` traits, so the natural harness is a fake
backend (an in-memory server with scripted and generated faults) under proptest-state-machine,
on a paused current-thread runtime. This is deterministic simulation without a framework.

**File system.** tempfile 3.27.0 (2026-03-11) for a per-test directory; the store opens a real
SQLite file there. In-memory SQLite is fine for query/view logic but not for crash or migration
tests.

**Crash injection** ("stop the writer at every step of a transaction and reopen"):

- `fail` (tikv/fail-rs) 0.5.1 was last **released 2022-10-08** (repo not archived, pushed
  2026-11-17). Global registry, `FAILPOINTS` env, `failpoints` feature compiles them in.
- `fail-parallel` 0.6.0 (2026-07-10, slatedb fork) passes a registry explicitly so tests can run
  in parallel; maintained.
- `failpoints` 0.2.0 (2022) is dormant.
- **Recommended: an explicit step hook** in the writer: the writer's commit path is a sequence of
  named steps (write blob, fsync blob, insert row, commit, announce); in test builds a hook
  receives each step and may say "stop here". The test first runs once to *enumerate* the steps,
  then runs N times stopping at step k, drops everything, reopens, and asserts the store is in a
  state it knows how to open and that no announced commit is lost. In-process "stop" means
  abandoning the transaction (SQLite rolls back); that tests the program's own ordering. A slow
  variant runs the writer in a child process and kills it (`SIGKILL`, `TerminateProcess`) at the
  step, which also exercises SQLite's journal recovery. Power-loss behaviour below SQLite's
  `fsync` is SQLite's own tested guarantee and is out of scope.
- Note: nextest's process-per-test isolation makes even a global failpoint registry safe, which
  narrows the gap between `fail` and `fail-parallel`.

### 2.7 Test doubles

mockall 0.15.0 (2026-06-28) is alive and popular (38 M downloads/90 days); faux 0.1.13 (2025);
mockito 1.7.2 and wiremock 0.6.5 are HTTP mock servers (process-local sockets: slow group by our
definition). Current practice in strict Rust projects favours hand-written fakes and
"sans-I/O" designs **(recalled; see Fowler "Mocks Aren't Stubs", Shore "Testing Without Mocks",
matklad "How to Test")**. The architecture already decided this (§17: "No mocks, no threads").
Rule for TESTING.md: a double is allowed only at a port the architecture names (backend trait,
clock, RNG, writer step hook, front-end handle); it is a working fake with its own tests, never
an expectation-recording mock.

### 2.8 Coverage

cargo-llvm-cov 0.9.4 (2026-12-06, verified). From its README (verified,
`https://raw.githubusercontent.com/taiki-e/cargo-llvm-cov/main/README.md`): line, region and
function coverage on stable; **`--branch` is unstable (nightly)**; `--mcdc` flag exists but
**rustc removed its MC/DC implementation** (rust-lang/rust#124144 comment 2025-10-30); three
re-introduction PRs (#161222, #161223, #161224) are **open** today. Doctest coverage is
nightly-only (`--doctests`). It supports `cargo llvm-cov nextest`, `--include-ffi` for C/C++
linked into a Rust binary (needs `CC`/`CXX`/`LLVM_COV`/`LLVM_PROFDATA` from an LLVM matching
rustc's), and `show-env` to instrument arbitrary external runs (CTest) then `report`. Has
`--fail-under-lines`, `--fail-under-regions`, `--fail-uncovered-lines`. Apple targets need a
page-alignment linker flag (README).

Alternatives: cargo-tarpaulin 0.38.0 (2026-12-06; ptrace/LLVM engines, best on Linux x64);
grcov 0.10.9 (2026-11-24, MPL-2.0, Mozilla; aggregates gcov and LLVM profiles). Both lose to
cargo-llvm-cov on accuracy and cross-language merging.

**Thresholds as a gate:** the usual guidance (Google's "Code Coverage Best Practices", 2020,
**recalled**; also Fowler "TestCoverage") is that coverage finds untested code and should not be
a target. Recommend: report coverage in the slow run, read uncovered lines during a stage's
review, no percentage gate; use mutation testing for strength.

### 2.9 Mutation testing

cargo-mutants 27.1.0 (2026-06-02, MIT; NEWS verified). Features relevant here: `--in-diff`
(only mutants in changed code, for PRs), `--shard k/n` with `--sharding slice|round-robin`,
`--test-tool=nextest` / `test_tool = "nextest"` in `.cargo/mutants.toml`, timeouts as a multiple
of the baseline (default 5x, minimum 20 s), JSON outcomes, reflink tree copies, deterministic
order since 26.0.

Two conflicts with this project's rules:

1. **Strict lints make mutants "unviable"** (book page `lints.md`, verified). The book offers
   `--cap-lints=true` / `cap_lints = true`. This only affects the mutated scratch builds, not the
   gate, so it is not a relaxation of the gate, but it is a configuration choice the owner
   should approve explicitly.
2. **Skipping uses `#[mutants::skip]` in source**, which conflicts with "nothing suppressed in
   source". Use `exclude_re` / `exclude_globs` in `.cargo/mutants.toml` instead (the new
   `#[mutants::exclude_re]` attribute is also in source).

Use: weekly scheduled full run (sharded across the four CI runners), per-PR `--in-diff` run as
an advisory job, surviving mutants reviewed at a stage's end. Not in the gate (too slow and not
deterministic in duration). Alternative `mutagen` is dead (last release 2018).

### 2.10 Benchmarks

| Crate | Version, date (verified) | Notes |
| --- | --- | --- |
| **criterion** | 0.8.2, 2026-02-04; repo `criterion-rs/criterion.rs`, pushed 2026-11-24 | Maintained again under a new org; 0.8 dropped async-std, added alloca layout randomisation; `--save-baseline` / `--baseline` for stored comparisons; pulls rayon, plotters, clap (dev-only) |
| divan | 0.1.21, 2025-04-10; repo pushed 2026-07-19 | Nice API, allocation counting; no release in 20 months |
| **gungraun** (formerly iai-callgrind) | 0.20.1, 2026-11-28; iai-callgrind 0.16.2 (2026-12-04) is the old name | Valgrind (Callgrind, Cachegrind, DHAT) or Linux perf; one run, instruction counts; **not on Windows**; Valgrind is not available on macOS arm64 **(recalled)** |
| tango-bench | 0.9.0, 2026-10-16 | Paired A/B benchmarking, robust on noisy machines; small community |

Continuous services: Bencher (`bencherdev/bencher`, active; self-hostable; supports gungraun),
CodSpeed (SaaS, active). For one maintainer, **stored baselines** are simpler: criterion's
`target/criterion` baseline exported with the hardware (CPU model, cores, RAM, OS, power state)
into a results file under `docs/` or a branch, per rule 7. Benchmarks are slow group; the
million-message fixture benchmarks are their own target. Qt side: `QBENCHMARK` with `-callgrind`
(Linux), `-perf` (Linux), `-tickcounter` (verified in Qt 6.12.1 docs).

### 2.11 Compile-fail tests and Miri

trybuild 1.0.126 (2026-11-30, dtolnay) and ui_test 0.30.7 (2026-06-02, used by Clippy/Miri
themselves). trybuild compares compiler stderr with `.stderr` files; this is stable only with a
pinned toolchain (the project pins through `mise.toml`). Each case is a full `rustc` invocation,
so put them in the slow group. Use them for guarantees the type system makes and nothing else
checks: private fields of domain values cannot be constructed outside the crate, a `ServerRef`
cannot be parsed outside its backend crate. `compile_fail` doctests are the cheap alternative
but do not check *why* compilation fails, and nextest does not run them.

**Miri** cannot help the bridge: its `unsafe` is FFI into C++/Qt, and Miri's native-call support
(`-Zmiri-native-lib`) is "work in progress", Unix-only, supports only integer and pointer
arguments, and is "unsound in the sense that Miri stops tracking details … on memory shared with
native code" (verified, Miri README in rust-lang/rust). The evidence for the bridge is the Qt
tests run under ASan and UBSan (§17 already lists sanitizers) and valgrind on Linux, as CXX-Qt
does in its own CI. Run Miri (`cargo +nightly miri nextest run -p zganda-bridge` on the pure parts)
only if the bridge ever holds `unsafe` that is not FFI.

### 2.12 C++ framework

Verified latest: Catch2 v3.16.1 (2026-10-08, BSL-1.0); GoogleTest v1.18.0 (2026-08-10,
BSD-3-Clause); doctest v2.5.3 (2026-07-06, MIT; maintenance resumed); Boost.UT v2.3.1
(2025-04-02). All are maintained; none offers what a Qt layer needs:

- `QAbstractItemModelTester` (in QtTest; `FailureReportingMode::QtTest|Warning|Fatal`;
  `setUseFetchMore` since 6.4; verified `https://doc.qt.io/qt-6/qabstractitemmodeltester.html`).
  It can be used from another framework with `Fatal` mode, but then failures are `qFatal`.
- `QSignalSpy`, `QTRY_COMPARE`/`QTRY_VERIFY` (spin the event loop until true or timeout),
  `QTest::qWaitFor`, key and mouse simulation, `_data()` data-driven tests with tags, global data
  (`initTestCase_data`), `QBENCHMARK`.
- `QTest::failOnWarning()` with no argument (since 6.8) fails the test on *any* `qWarning`,
  which turns Qt's own runtime warnings (bad connections, model misuse) into failures
  (verified, Qt 6.12.1 Best Practices).
- `QTEST_THROW_ON_FAIL` (6.8) lets `QCOMPARE` work in non-void helpers (needs exceptions).
- Output `-o file,junitxml`, `-o -,tap` for CI.

Under CTest: `add_test`, `LABELS`, `TIMEOUT`, `ENVIRONMENT "QT_QPA_PLATFORM=offscreen"`. Fast
label for tests that create no window (model and QObject tests with a `QCoreApplication` or
`QGuiApplication` main); slow label for widget tests.

### 2.13 Interface tests

- **Platform plugins.** Qt's docs: offscreen "is only fully supported on X11" (verified, Qt
  6.12.1 overview). CXX-Qt's own CMake skips offscreen on Apple because their static Qt cannot
  load the plugin (verified, `tests/CMakeLists.txt` in KDAB/cxx-qt). On macOS GitHub runners a
  real Cocoa session exists; on Linux, offscreen or Xvfb.
- **Rule 17 says anything that creates a window is slow.** An offscreen `QWidget::show()` creates
  a window. So widget tests are slow; the fast C++ group is model/QObject tests. This is an owner
  decision worth confirming (§5).
- **What cannot be tested headless:** real focus and activation, native dialogs, the platform
  theme and style metrics, DPI scaling, drag and drop between processes, accessibility bridges to
  a screen reader (AT-SPI, NSAccessibility, UIA), tray and notifications, clipboard ownership.
  Rule 16 already assigns these to desktop evidence.
- **Accessibility in tests:** `QAccessible::queryAccessibleInterface(widget)` returns the
  interface; assert `role()`, `text(QAccessible::Name)` non-empty, `state().focusable`, and walk
  children to check every control has a name (rule 9). Whether this works under offscreen
  without an assistive client attached is **not verified**; measure it.
- **Drivers for a running Qt Widgets app:** Squish (commercial). Spix v0.14 (2026-01-05, MIT) is
  mostly Qt Quick; its README lists a `Spix::QtWidgets` scene "(Qt6 only)"; it embeds an RPC
  server (anyrpc) in the app. KDE's selenium-webdriver-at-spi (Appium over AT-SPI, used in KDE CI)
  is Linux-only, 8 stars. GammaRay v3.4.1 (2026-09-23, GPL) is an introspection tool, not a test
  driver. "qt-pilot" does not exist under that name on GitHub. Recommendation: no external
  driver now; the command-line front end (rule 15) covers end-to-end behaviour, and an AT-SPI
  driver can be assessed when the interface stages begin.

### 2.14 C++ property testing and fuzzing

RapidCheck: no releases ever, last push 2026-10-05. Hegel's C++ frontend: beta, Linux/macOS
only. libFuzzer harnesses in C++: possible with clang `-fsanitize=fuzzer`. The `ui/` layer holds
no logic and receives already-parsed values from Rust; there is no input boundary in C++ to fuzz.
Recommend none, revisited if C++ ever parses anything (it should not, by the architecture).

### 2.15 C++ coverage and mutation

- **llvm-cov** (clang `-fprofile-instr-generate -fcoverage-mapping`): same profile format as Rust,
  merged through cargo-llvm-cov `show-env` + CTest + `cargo llvm-cov report`, provided clang's
  LLVM matches rustc's (Homebrew llvm is approved; Apple clang will usually not match).
- **gcovr** 8.9 (2026-12-01): for GCC/gcov builds; only if the Linux gate builds with GCC and
  wants coverage from it.
- **Mull** 0.39.1 (2026-11-19, Apache-2.0): clang plugin per LLVM version (`mull-<N>`), Linux
  packages and a Homebrew tap (verified, `https://mull.readthedocs.io/en/latest/Installation.html`).
  **dextool** v5.3 (2025-09-09), last push 2026-04-20: slowing. Neither is worth adopting for a
  logic-free layer now.

### 2.16 Testing across the bridge

CXX-Qt has no testing chapter in its book (checked the book's file list today). Its own tests
(verified, `tests/basic_cxx_qt/cpp/main.cpp`): a C++ Qt Test class instantiates the
Rust-backed QObject, calls invokables, checks properties, and counts signals with `QSignalSpy`;
CTest runs them with `QT_QPA_PLATFORM=offscreen` (not on Apple) and under valgrind (not on
Windows). Recommended split:

- **Rust side, fast, no Qt:** the bridge's translation of a view diff into row operations
  (insert/remove/move/change ranges) and its row cache are plain Rust functions tested with
  proptest: apply the row operations to a `Vec` and compare with the new snapshot. This is where
  the logic lives, and it needs no Qt.
- **C++ side, fast, no window:** for each item model, a Qt Test that attaches
  `QAbstractItemModelTester` (QtTest mode), feeds a scripted then a generated sequence of diffs
  through the bridge, and uses `QSignalSpy` on `rowsInserted`/`rowsRemoved`/`dataChanged`/
  `modelReset`; `QTest::failOnWarning()` on. These need a `Q(Core|Gui)Application` and an event
  loop but no window.
- **Stall detector (§17):** a test-build event-loop watchdog (for instance an event filter or
  `QAbstractEventDispatcher` hooks timing each dispatch against 16 ms); Qt provides no ready-made
  one **(recalled; not researched further)**.
- **Abort at the bridge:** because Cargo builds tests with unwind (§4 below), the "panic aborts
  at the bridge" measurement must be a separate binary built with the product profile, run as a
  child process that asserts an abnormal exit.

### 2.17 Method

- **Shape.** Google's test *sizes* fit rule 17 exactly: small = one process, one thread, no
  I/O, no sleep; medium = one machine, localhost; large = anything
  (`https://abseil.io/resources/swe-book/html/ch11.html`, ch14; **recalled content**). For a
  deterministic core with effects at the edge ("functional core, imperative shell", Bernhardt
  2012; "sans-I/O"), the bulk of tests are small tests of pure functions (`update`, domain
  parsers, view diffs), a layer of in-process harness tests through ports (engine + fake backend
  + real store in a temp dir), and a thin top of slow tests (real servers, windows, processes).
  That is a pyramid in count; the "trophy" and "honeycomb" shapes argue for more integration
  tests in systems whose logic lives in wiring, which this design avoids. Name the kinds by
  what they prove (§17's rows), not by pyramid layer.
- **When a double is acceptable:** only at a port the architecture defines, as a fake with its
  own contract tests (the same contract test suite runs against the fake backend and, in the
  slow group, against a real server through the recorded-exchange or live tier). This keeps the
  fake honest.
- **What a test must assert:** observable outcomes at the layer's boundary (model and effects;
  store contents and announcements; Qt signals and model contents), never internal calls; every
  test asserts something specific (a test that only checks "no panic" is a fuzz/property
  totality test and is named as such); one behaviour per test; failure messages name the case.
- **Flaky tests are defects.** Google defines a flaky result as pass and fail "with the same
  code" (`https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how-we.html`,
  verified title and definition). Detection: nextest `retries = 1` with `flaky-result = "fail"`
  in every profile (a pass on retry fails the run and names the test); scheduled
  `cargo nextest run --stress-count N` and `ctest --repeat until-fail:N`; Qt Test `-repeat n`.
  Quarantine: for a single maintainer a quarantine list is an allowlist, which rule 2 forbids
  agents to create; recommend no quarantine, fix or delete with the owner's decision.
- **Placement and naming in Rust.** Unit tests in a `#[cfg(test)] mod tests` at the bottom of the
  module (Clippy `restriction` has `tests_outside_test_module` **(recalled)**); integration tests
  in `tests/`, with **one integration test binary per crate** (`tests/it/main.rs` with modules)
  rather than one per file, because each file is a separate link (matklad, "Delete Cargo
  Integration Tests", 2021, verified date on matklad.github.io); plus the `slow` target. Test
  names state the behaviour (`update_with_offline_fault_queues_retry`), no `test_` prefix
  (Clippy `redundant_test_prefix`, restriction **(recalled)**).
- **Test-only code hygiene.** Test helpers in a `#[cfg(test)]` module or a `test-support`
  feature of the crate (never a public API used by production), or a workspace-internal
  `zganda-testkit` crate as a dev-dependency only; fakes live with the port they fake; the
  pure-crate API bans apply to test code too (a domain test must not read the clock), except the
  dev-dependencies the owner grants (proptest). Fixtures (schema databases, recorded exchanges)
  under `tests/fixtures/` with a README of provenance (rule 10).

### 2.18 What the list misses

1. **The panic strategy in tests.** Cargo: "Tests, benchmarks, build scripts, and proc macros
   ignore the `panic` setting. The `rustc` test harness currently requires `unwind` behavior"
   (verified, `https://doc.rust-lang.org/cargo/reference/profiles.html#panic`). So tests run
   with unwind while the product aborts; `-Zpanic-abort-tests` is still unstable. TESTING.md must
   say that abort-on-panic is proven by a dedicated binary test, and that `#[should_panic]`
   tests prove only that a panic is raised, not what the process does.
2. **Fixture databases per released schema** (§17): a file-driven test (datatest-stable or insta
   `glob!`) that migrates each `fixtures/schema/vN.sqlite` and snapshots the resulting schema
   (`sqlite_schema`) and invariants. Fast if small.
3. **Recorded exchanges** as a corpus that feeds both the backend tests (replay) and the fuzz
   seeds.
4. **Contract tests for fakes**: the same test suite parametrised over fake and real backend.
5. **Dependency-feature checks**: `cargo-hack` 0.6.47 (2026-12-03) `--each-feature` to ensure each
   crate builds and tests with its features alone (the `slow-tests` feature especially).
6. **Bounded model checking** with Kani 0.68.0 (2026-09-16) for small, critical pure functions
   (identifier encoding, diff application). Optional; a later decision.
7. **Test data generation for the million-message fixture**: a deterministic generator (seeded)
   so the fixture is rebuilt, not stored; `fake` 5.1.0 exists but a domain-specific generator from
   the proptest strategies keeps one source of truth.
8. **Sanitizers for Rust tests**: `-Zsanitizer=address` is nightly; on stable, rely on ASan/UBSan
   on the C++ side and on `cargo-careful` 0.4.10 (2026-04-01; runs tests with a debug-assertion
   std, nightly) as an optional slow job.
9. **Hegel as a single property library for both languages** once it reaches 1.0.

---

## 3. What must be measured on a build

1. Exit status and output of nextest when `global-timeout` fires (planted `sleep` in a fast test);
   whether it fails `just ci` distinctly from a test failure.
2. The fast group's wall time on each of the four runners and on the macOS host, to set
   `global-timeout` and `slow-timeout` values; and the variance across ten runs.
3. Whether `required-features = ["slow-tests"]` on `[[test]] name = "slow"` interacts badly with
   `cargo clippy --workspace --all-targets` (slow targets are skipped without the feature: the
   lint run must add `--all-features` or `--features slow-tests`).
4. proptest's dependency tree with `default-features = false` and the features we need; and
   whether proptest's `fork`/`timeout` are wanted.
5. That `PROPTEST_CASES` can be set per nextest profile (the env-in-profile key) and that
   explicit `with_cases` does not silently cap the slow run.
6. cargo-fuzz on macOS arm64 and Linux arm64 with the pinned nightly; ASan works on both.
7. That `cargo llvm-cov` can merge Rust and C++ (CTest) coverage with Homebrew llvm's version
   matching rustc's LLVM; the Apple page-alignment flag.
8. `QAccessible::queryAccessibleInterface` under `offscreen` on Linux and under Cocoa on macOS:
   names and roles readable without an assistive client.
9. `QAbstractItemModelTester` against a CXX-Qt model with `QCoreApplication` only (no
   `QGuiApplication`), so the test is fast-group eligible.
10. cargo-mutants with `cap_lints = true` and `test_tool = "nextest"`: viable-mutant ratio and run
    time per crate.
11. insta's transitive dependency count and licences under the project's deny policy.
12. Whether Clippy `restriction`/`nursery` lints fire on rstest and proptest macro expansions
    (macro-generated code in tests), which would force owner exclusions.
13. The std `assert_matches!` import path on the pinned toolchain (≥1.96).

## 4. Known conflicts and pitfalls

1. **Tests unwind, the product aborts** (Cargo profiles docs, above). Any guarantee about
   aborting needs a child-process test.
2. **nextest does not run doctests** (nextest#16, open). A separate `cargo test --doc` step, or a
   policy that doc examples are not tests.
3. **Tokio's paused clock does not touch `std::time`** (tokio docs). A single stray
   `std::time::Instant::now()` in the engine makes a timer test nondeterministic.
4. **Paused time requires `current_thread`.** Tests of the multi-thread runtime cannot pause
   time; keep engine logic runtime-flavour-agnostic.
5. **Strict lints vs cargo-mutants** (unviable mutants) and **`#[mutants::skip]` is in-source**
   (cargo-mutants book). Use config-file exclusions.
6. **Clippy restriction lints in tests** (`unwrap_used`, `panic`, `indexing_slicing`,
   `expect_used`): either `allow-*-in-tests` configuration (owner exclusions) or `Result`-returning
   tests.
7. **Offscreen is "only fully supported on X11"** (Qt docs); CXX-Qt cannot load it with static Qt
   on Apple. Widget tests may behave differently per platform.
8. **Widget tests create windows**, so by rule 17 they are slow; the C++ fast group is
   model/QObject tests only. If the owner wants offscreen widget tests in the gate, rule 17 needs
   rewording.
9. **MC/DC is gone from rustc** and branch coverage is nightly-only; cargo-llvm-cov's `--mcdc`
   flag exists but has nothing to drive.
10. **fail-rs has not released since 2022**; its global registry is process-wide (safe only under
    nextest's process-per-test).
11. **cargo-fuzz: nightly and not Windows; afl.rs: not Linux arm64.** Fuzz on Linux and macOS;
    replay corpora everywhere.
12. **libfuzzer-sys licence includes NCSA** (`(MIT OR Apache-2.0) AND NCSA`): check it against the
    licence policy; it is a fuzz-only dependency.
13. **proptest regressions files are written next to sources**; CI checkouts must not depend on
    write access, and the files must be committed.
14. **Hegel releases a breaking minor nearly weekly** (0.53.0 to 0.54.3 in two weeks).
15. **Miri cannot run CXX-Qt FFI** (Miri README).
16. **nextest run recording** had an arbitrary-code advisory (GHSA-vc25-qg58-w57c) fixed in
    0.9.150; keep the experimental feature off and pin the minimum version.
17. **gungraun does not run on Windows** and needs Valgrind or perf; instruction-count benchmarks
    are Linux-only.

## 5. Choices that are the owner's

1. **Offscreen widget tests: slow (as rule 17 reads) or fast?** Fast gives earlier feedback on
   the interface; slow keeps the gate free of platform-plugin variance.
2. **Doctests:** run them (`cargo test --doc` step) or treat documentation examples as
   compiled-only.
3. **Fast-group budget mechanism:** nextest `global-timeout` (wall clock, runner-dependent) only,
   or also a per-test `terminate-after` (stable), or a JUnit-sum check of our own.
4. **Table tests:** plain loops (no dependency) or rstest `#[case]` (one listed test per case).
5. **Unwrap in tests:** `allow-unwrap-in-tests` and friends in `clippy.toml`, or tests return
   `Result` (testresult).
6. **Snapshots:** insta (review tool, more deps) or expect-test (inline, fewer deps).
7. **Crash injection:** an explicit writer step hook (our code, rule 3 must justify it) or
   `fail-parallel` macros in production source behind a feature.
8. **proptest now, Hegel later**, or adopt Hegel now for its shrinking and C++ reach, accepting
   beta churn and experimental Windows support.
9. **Benchmarks:** criterion only, or criterion plus gungraun on Linux CI; continuous service
   (Bencher, CodSpeed) or stored baselines.
10. **Coverage:** reported only (recommended) or a threshold gate.
11. **Mutation testing cadence:** weekly full + advisory per-PR, or per-stage only.

## 6. Sources (all read 2026-12-07)

- crates.io API for every Rust version quoted: `https://crates.io/api/v1/crates/<name>`
- nextest changelog: `https://raw.githubusercontent.com/nextest-rs/nextest/main/site/src/changelog.md`
- nextest slow tests and timeouts: `https://nexte.st/docs/features/slow-tests/`
- nextest configuration reference: `https://nexte.st/docs/configuration/reference/`
- nextest filterset reference: `https://nexte.st/docs/filtersets/reference/`
- nextest doctest issue: `https://github.com/nextest-rs/nextest/issues/16` (state via GitHub API)
- Cargo profiles, `panic`: `https://doc.rust-lang.org/cargo/reference/profiles.html`
- std `assert_matches!` stabilisation: `https://github.com/rust-lang/rust/pull/137487`,
  `https://github.com/rust-lang/rust/issues/152227`, `https://github.com/rust-lang/rust/issues/82775`
- Clippy lint configuration: `https://doc.rust-lang.org/clippy/lint_configuration.html`
- proptest changelog: `https://raw.githubusercontent.com/proptest-rs/proptest/main/proptest/CHANGELOG.md`
- proptest Config and FileFailurePersistence: `https://docs.rs/proptest/latest/proptest/test_runner/struct.Config.html`
- proptest state machine book: `https://github.com/proptest-rs/proptest/blob/main/book/src/proptest/state-machine.md`
- Hegel: `https://github.com/hegeldev/hegel`, `https://hegel.dev/compatibility`, `https://docs.rs/hegeltest/latest/hegel/`
- bolero: `https://github.com/camshaft/bolero`
- cargo-fuzz: `https://github.com/rust-fuzz/cargo-fuzz`
- afl.rs: `https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/README.md`,
  `https://raw.githubusercontent.com/rust-fuzz/book/master/src/afl/setup.md`
- insta: `https://insta.rs/docs/advanced/`, `https://insta.rs/docs/quickstart/`, `https://github.com/mitsuhiko/insta/pull/924`
- tokio pause: `https://docs.rs/tokio/latest/tokio/time/fn.pause.html`
- turmoil: `https://raw.githubusercontent.com/tokio-rs/turmoil/main/README.md`
- fail-rs: `https://github.com/tikv/fail-rs`; fail-parallel: `https://github.com/slatedb/fail-parallel`
- cargo-llvm-cov: `https://raw.githubusercontent.com/taiki-e/cargo-llvm-cov/main/README.md`
- MC/DC: `https://github.com/rust-lang/rust/issues/124144`, PRs #161222–#161224 (state via GitHub API)
- cargo-mutants: `https://raw.githubusercontent.com/sourcefrog/cargo-mutants/main/NEWS.md`, book pages
  `lints.md`, `nextest.md`, `pr-diff.md`, `timeouts.md` under
  `https://raw.githubusercontent.com/sourcefrog/cargo-mutants/main/book/src/`
- criterion changelog: `https://raw.githubusercontent.com/criterion-rs/criterion.rs/master/CHANGELOG.md`
- gungraun: `https://raw.githubusercontent.com/gungraun/gungraun/main/README.md`
- Miri README (native-lib): `https://github.com/rust-lang/rust/blob/main/src/tools/miri/README.md`
- Qt Test overview (6.12.1): `https://doc.qt.io/qt-6/qtest-overview.html`
- QAbstractItemModelTester: `https://doc.qt.io/qt-6/qabstractitemmodeltester.html`
- QTest namespace (`failOnWarning`, `QTEST_THROW_ON_FAIL`): `https://doc.qt.io/qt-6/qtest.html`,
  `https://doc.qt.io/qt-6/qttest-best-practices.html`
- CTest: `https://cmake.org/cmake/help/latest/manual/ctest.1.html`
- CXX-Qt tests: `https://github.com/KDAB/cxx-qt/tree/main/tests` (`tests/CMakeLists.txt`,
  `tests/basic_cxx_qt/cpp/main.cpp`)
- Spix: `https://github.com/faaxm/spix`; KDE AT-SPI WebDriver: `https://invent.kde.org/sdk/selenium-webdriver-at-spi`
  (GitHub mirror `KDE/selenium-webdriver-at-spi`)
- Mull install: `https://mull.readthedocs.io/en/latest/Installation.html`
- Repository activity and release data (GitHub API) for Catch2, GoogleTest, doctest, Boost.UT,
  RapidCheck, Mull, dextool, gcovr, GammaRay, ClusterFuzzLite, oss-fuzz, AFL++, LibAFL, madsim,
  shuttle, divan, Bencher, CodSpeed.
- Google: `https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how-we.html`;
  `https://abseil.io/resources/swe-book/html/ch11.html` and `ch14.html` (content recalled)
- matklad: `https://matklad.github.io/` (post list and dates verified; content recalled)
