# Testing in Rust: research for `docs/TESTING.md`

Researched 2026-12-09. This adds to `research/stage-00/testing.md` (its Rust rows 1 to 11 and 17
stand; its C++ rows are obsolete) and to `research/stage-01/testing-qml-and-core.md` (QML, Qt
objects, Crux-style tests of `update`). It does not repeat them: where they already decide
something, this file says "stands" and gives only what is new.

Marks. **verified**: read today at the URL given, or measured today by the command or scratch
build named. **recalled**: from memory, unchecked. **unmeasured**: needs a tool this research was
not allowed to install (cargo-fuzz, a nightly toolchain, cargo-mutants, cargo-llvm-cov, Kani,
cargo-insta); the documentation is cited and the claim is not a measurement.

Crate facts come from `https://crates.io/api/v1/crates/<name>` read today. Scratch builds are
under `/private/tmp/claude-501/s/713062087652/scratchpad/stage1/testing-rust/` (`tt/`: the
non-concurrent tools; `conc/`: shuttle, loom, Tokio, Hegel). Each is a package with its own
`[workspace]`, the repository's `[workspace.lints.*]` tables as `[lints.*]`, the repository's
`clippy.toml` (and, where stated, `crates/domain/clippy.toml`), run from the repository root as
`mise exec -- cargo clippy --manifest-path <scratch> --all-targets --config 'build.warnings="deny"'`
and `cargo nextest run`, under Rust 1.100.1, Clippy 0.1.100 and the three-day rule.

---

## 1. The strategy

### 1.1 One sentence

**Every guarantee of §17 is supported by the cheapest test whose claim is strong enough, and
each test says in its name and its group what kind of claim it makes.** There are nine kinds of
claim; a programmer picks the kind from the table, not the tool.

### 1.2 The kinds of claim, the tool, the group

| Kind of claim | What a pass means | Tool | Group | Applies to (§17 row) |
| --- | --- | --- | --- | --- |
| **Example** | This input gives this output | `#[test]`; `rstest` `#[case]` where a table helps | fast | core's `update` tables (Crux style, see the other survey), parser edge cases, every fixed bug |
| **Property** | For this many generated inputs, a law held | `proptest!` | fast (few cases), slow (many) | law of views, parse/print round trip, idempotence, core deterministic (replayed sequences) |
| **Model** | For generated command sequences, the system agreed with a simple reference after every step | `proptest-state-machine` | fast (few), slow (many) | engine converges; never sent twice; the outbox and the store's commands |
| **Enumeration** | For every one of a finite, listed set of cases, it held | plain loop over a list the code itself provides | fast if under the budget, else slow | store survives a crash at every step; a send broken at every point |
| **Characterisation** | The output is what a human reviewed and accepted | `insta` with file snapshots | fast | recorded exchanges decoded, view models, diffs, error codes |
| **Totality** | No byte string makes the parser panic, loop or run out of memory (searched, not proved) | `cargo-fuzz` with `libfuzzer-sys` and `arbitrary`; corpus replay under nextest | fuzz: slow, on request; replay: fast | parsers are total |
| **Compile-time** | This code does not compile, with this message | `trybuild` | slow | a smart constructor cannot be bypassed; a `nutype` or builder rejects what it should |
| **Performance** | The cost of this operation, on this machine | `criterion` or `divan` (not decided here, see 4.4) | slow | GUI thread never waits, million-message read path |
| **Strength of the tests** | A planted change in the code made some test fail | `cargo-mutants`; `cargo-llvm-cov` shows what no test reaches | slow, scheduled, never in `just ci` | all of the above, as a measurement, not a guarantee |

Two kinds are listed in the old survey and left out here on purpose: schedule exploration
(`shuttle`, `loom`) and bounded proof (`kani`). Section 3 gives the reasons; the short form is
that the design has no code they would apply to in stage 1, and each has a clear later trigger.

### 1.3 The rules a programmer follows

1. **Pick the weakest kind that carries the claim, then add the next kind only for a reason.**
   A parser gets examples first, a property when it has a law, a fuzz target when it takes
   untrusted bytes. Do not write a property where one example says everything.
2. **A property is written over the constructor's output, never over raw fields.** A strategy
   builds a value through the same smart constructor the program uses (`prop_map` over
   `Address::parse`'s input, or `prop_filter_map` with `.ok()`), so a shrunk value is still valid
   (P3). This is why proptest and not `quickcheck`: see 3.5.
3. **No `with_cases`, `ProptestConfig` or seed in source.** The case count is the default in the
   fast group and `PROPTEST_CASES` in the slow profile's environment. (`with_cases` in source
   overrides the variable, so one such line silently defeats the slow run.) A failing property
   stays failing until fixed; its persisted `cc` line is committed, and the shrunk case is also
   written as an example test named for what it found.
4. **A model test has three parts, each small:** the reference (a `BTreeMap` or a `Vec`), the
   transitions (a closed `enum`, matched exhaustively), and one invariant function. The system
   under test is the real code behind a fake port; the fake has a contract test (rule 9).
5. **Time is a value, randomness is an argument, the disk is a `tempfile` directory.** A test of
   the engine runs on Tokio's paused clock (`#[tokio::test(start_paused = true)]`, verified,
   section 2.7); `SystemTime` is behind the clock port. No test sleeps in real time.
6. **A snapshot is a file and is reviewed.** `insta` file snapshots only (no inline snapshots, no
   `expect-test`: section 2.5). CI never writes a snapshot; a changed snapshot is a diff in the
   pull request that a person reads.
7. **One integration test binary per crate** (`tests/it/main.rs` with modules), plus `tests/slow.rs`
   for the slow group, as stage 0 already named it. Many small binaries link slowly and multiply
   nextest's per-binary start. Unit tests sit in `#[cfg(test)] mod tests` beside the code, as the
   `tests_outside_test_module` lint demands (verified in every scratch file).
8. **A test is named for the behaviour, as a sentence:** `parse_names_a_missing_at`,
   `outbox_sends_each_message_once`; the lint `redundant_test_prefix` forbids `test_`. Properties
   live in a module called `props`, models in a module called `models`, so that nextest can
   select them by name (`test(/::props::/)`) for the slow profile (section 2.1).
9. **A fake is allowed only at a port the architecture names, and is kept honest by a contract
   suite**: one set of tests, written against the trait, that runs against the fake in the fast
   group and against the real thing in the live tier (§17, "real servers in a separate tier").
   A fake that the contract suite cannot tell from the real thing is the aim; a difference found
   live becomes a case in the suite and a fix in the fake. No mocking library, no call counting.
10. **A flaky test is a defect.** nextest's `retries = 1` with `flaky-result = "fail"` (stage 0,
    verified in `.config/nextest.toml`) already makes a pass-on-retry a failure. The fix is to
    remove the dependency on time, order or the machine, never a longer timeout.
11. **Test-only code lives in test targets or in `#[cfg(test)]`** and is never a feature of a
    shipped crate. A helper shared by several crates' tests is a crate of its own, listed in
    `deny.toml` with `wrappers = ["zganda-no-dependents"]`, as `zganda-test-abort` is.
12. **A test asserts the observable result, not the path.** The model after the events, the
    effects returned, the rows in the store, the bytes on the wire. It never asserts that a
    private function was called.

### 1.4 What the code looks like

A property over a smart constructor, and a model test of the outbox. The mail domain here is the
scratch crate's (`tt::EmailAddress`, `tt::Outbox`); the code compiled and ran clean under the gate's
lints (section 4).

```rust
#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use tt::{EmailAddress, base_subject};

    /// Text the parser must accept: built from the pieces the grammar allows.
    fn address_text() -> impl Strategy<Value = String> {
        (
            prop::collection::vec(prop::char::range('!', '?'), 1..12),
            prop::collection::vec(prop::char::range('a', 'z'), 1..10),
        )
            .prop_map(|(local, domain)| {
                format!("{}@{}.example", local.into_iter().collect::<String>(),
                        domain.into_iter().collect::<String>())
            })
    }

    proptest! {
        #[test]
        fn display_then_parse_is_the_identity(text in address_text()) {
            let address = EmailAddress::parse(&text).unwrap();
            prop_assert_eq!(&address, &EmailAddress::parse(&address.to_string()).unwrap());
        }

        #[test]
        fn base_subject_is_idempotent(subject in "[a-zA-Z: ]{0,30}") {
            let once = base_subject(&subject);
            prop_assert_eq!(base_subject(once), once);
        }
    }
}
```

```rust
impl ReferenceStateMachine for Model {                // the reference: a map
    type State = BTreeMap<u32, bool>;                 // id -> sent
    type Transition = Step;                           // closed enum: Enqueue(u32) | Send(u32)
    fn init_state() -> BoxedStrategy<Self::State> { Just(BTreeMap::new()).boxed() }
    fn transitions(_: &Self::State) -> BoxedStrategy<Step> { /* prop_oneof![...] */ }
    fn apply(state: Self::State, step: &Step) -> Self::State { /* match, no wildcard */ }
}
impl StateMachineTest for System {                    // the system: the real Outbox
    type SystemUnderTest = Outbox;
    type Reference = Model;
    fn check_invariants(state: &Outbox, ref_state: &BTreeMap<u32, bool>) {
        let waiting = ref_state.values().filter(|sent| !**sent).count();
        assert_eq!(state.waiting(), waiting, "waiting count differs from the model");
    }
    /* init_test and apply as in the scratch file */
}
prop_state_machine! { #[test] fn outbox_follows_its_model(sequential 1..30 => System); }
```

Haskell and OCaml readers: `proptest` is the Hedgehog shape (a strategy is a generator that
carries its own shrinking, so shrinks of a `map`ped value are `map`s of shrinks and cannot leave
the constructor's range). The `quickcheck` crate is QuickCheck proper (`Arbitrary` and `shrink`
belong to the type, so a shrink can build a value no constructor would). `proptest-state-machine`
is the model-based layer of `quickcheck-state-machine` or Hedgehog's `Gen.Command`; the OCaml
equivalent is `ocaml-qcheck`'s `STM`.

### 1.5 What it asks of the project

- Dev-dependencies, on approval one by one (rule 3): `proptest`, `proptest-state-machine`,
  `rstest` (optional), `insta`, `tempfile`, `tokio` with `test-util`, `trybuild`, `libtest-mimic`
  (the other survey needs it), `criterion` or `divan`. Tools run from mise: `cargo-nextest` (there),
  `cargo-llvm-cov`, `cargo-mutants`, `cargo-insta`, `cargo-fuzz` (the last needs the dated nightly).
- Three configuration grants that the gate will ask for (section 4): `unexpected_cfgs` entries if
  `loom` or `coverage` is ever used; nothing for the others.
- A clippy.toml finding: the pure crates ban `std::fs` entry points, and that includes their
  tests; a corpus-replay test cannot live in a pure crate (section 2.8).

---

## 2. The field, measured

### 2.1 Table of candidates

"Rel." is releases in the twelve months to 2026-12-09; "dl90" is downloads in 90 days; "crates" is
what `probe.sh` counted for the tree (new to our `Cargo.lock` in brackets), with the feature set
named. "unsafe" counts the word `unsafe` in the crate's `src/` outside comment lines (verified,
`~/.cargo/registry/src`); none of these forbids it except as stated. All owners are read from
crates.io only where noted; licences are as published.

| Candidate | Version, date | Rel. | dl90 | Licence | Crates (new) | unsafe | Threads, env, clock, I/O | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| proptest | 1.12.0, 2026-10-10 | 3 | 94.7 M | MIT OR Apache-2.0 | 14 (11) with `std` only; 25 (22) default | 8 | `fork`, `timeout` (default) spawn processes and threads; reads `PROPTEST_*` env; writes `*.proptest-regressions` | **Adopt.** See 2.2 |
| proptest-state-machine | 0.9.0, 2026-10-10 | 3 | 1.4 M | same | 26 (23) | 0 | as proptest | **Adopt.** Turns proptest's default features back on (2.2) |
| proptest-derive / test-strategy | 0.9.0 / 0.4.5 | 2 / 2 | 7.6 M / 1.6 M | MIT OR Apache-2.0 | not probed | not read | proc macros | Reject for domain types: a derived `Arbitrary` bypasses the smart constructor (rule 2) |
| rstest | 0.29.1, 2026-11-29 | 4 | 46.2 M | MIT OR Apache-2.0 | 16 (9), no default features | 0 | proc macro | Optional; clean under the gate; 2.3 |
| test-case | 3.4.1, 2026-11-01 | 2 | 15.4 M | MIT | not probed | not read | proc macro | Reject: rstest does more |
| insta | 1.49.0, 2026-10-03 | 11 | 47.2 M | Apache-2.0 | 12 (9); with `yaml` 14 (9) | 1 | reads `INSTA_*`, `CI` env; writes snapshot files; `console` for diffs | **Adopt**, file snapshots, no inline, `yaml` only if a serde type must be shown (2.5) |
| expect-test | 1.5.1, 2024-12-21 | 0 | 11.6 M | MIT OR Apache-2.0 | 3 (3) | 0 | rewrites source files with `UPDATE_EXPECT` | Reject: its fill-in writes code the gate rejects (2.5); no release in two years |
| similar-asserts | 2.0.0, 2026-04-01 | 1 | 8.0 M | Apache-2.0 | 5 (3) | 0 | none | Optional; nextest output already shows a diff; skip unless diffs of big values hurt |
| tempfile | 3.27.0, 2026-03-11 | 4 | 299.6 M | MIT OR Apache-2.0 | 9 (6) | 4 | creates files and directories | **Adopt** (store, engine tests only) |
| criterion | 0.8.2, 2026-02-04 | 1 | 92.3 M | Apache-2.0 OR MIT | 44 (23), no default features | 7 | threads, files under `target/criterion` | Candidate for benchmarks (2.4) |
| divan | 0.1.21, 2025-04-10 | 0 | 4.9 M | MIT OR Apache-2.0 | 18 (8) | 116 | registers benches through a linker section | Reject: no release in 20 months, 116 `unsafe` |
| trybuild | 1.0.126, 2026-11-30 | 12 | 23.0 M | MIT OR Apache-2.0 | 21 (9) | 0 | runs `cargo` as a child; writes under `target/tests/trybuild` | **Adopt**, slow group only (2.6) |
| libtest-mimic | 0.8.2, 2026-03-16 | 1 | 7.9 M | MIT/Apache-2.0 | 19 (10) | 0 (forbids it) | none | Adopt when a `harness = false` target is needed (the other survey) |
| loom | 0.7.3, 2026-11-08 | 1 | 24.0 M | MIT | 20 (18) | 52 | models threads | Not now; 3.1 |
| shuttle | 0.9.11, 2026-12-02 | 12 | 3.2 M | Apache-2.0 | 31 (28) | 3 | models threads | Not now; 3.1 |
| turmoil | 0.7.2, 2026-04-24 | 2 | 1.0 M | MIT | 34 (23) | not read | simulated network, one thread | Not now; 3.2 |
| madsim | 0.2.34, 2025-10-11 | 0 | 1.6 M | Apache-2.0 | not probed | not read | replaces Tokio, libc time and randomness; `[patch.crates-io]` of git forks | Reject; 3.2 |
| mad-turmoil | 0.2.2, 2026-11-06 | 2 | 18 k | MIT | not probed | not read | overrides `clock_gettime` and randomness | Reject; 3.2 |
| hegeltest (Hegel) | 0.54.5, 2026-12-08 | 270 | 3.4 M | MIT | 34 (26) | 232 in the crate, 1,036 in `hegeltest-c`, the engine | in-process engine, writes `.hegel/` in the working directory | Watch; 3.4 |
| bolero | 0.13.7, 2026-10-03 | 3 | 1.7 M | MIT | 28 (17) | not read | drives libFuzzer, AFL, honggfuzz, Kani | Reject as the foundation; 2.8 |
| arbtest | 0.3.2, 2024-12-18 | 0 | 2.5 M | MIT OR Apache-2.0 | 2 (2) | not read | none | Reject: dormant; its only advantage (seeded bytes) is `arbitrary`'s |
| quickcheck | 1.1.0, 2026-02-10 | 1 | 17.3 M | Unlicense OR MIT | 14 (10) | not read | none | Reject for our types; 3.4 |
| arbitrary | 1.5.0, 2026-10-06 | 1 | 62.6 M | MIT OR Apache-2.0 | 1 (1) | not read | none | Adopt in the fuzz crate only |
| libfuzzer-sys | 0.4.13, 2026-06-04 | 3 | 26.1 M | (MIT OR Apache-2.0) AND NCSA | 7 (2) | C++ vendored | links libFuzzer | Fuzz crate only; needs `NCSA` (2.8) |
| wiremock | 0.6.5, 2025-08-24 | 0 | 42.4 M | MIT/Apache-2.0 | 87 (73) | not read | starts an HTTP server | Reject; 2.9 |
| httpmock | 0.9.0, 2026-10-20 | 2 | 7.1 M | MIT | not probed | not read | starts an HTTP server | Reject; 2.9 |
| mockito | 1.7.2, 2026-02-02 | 1 | 11.2 M | MIT | not probed | not read | starts an HTTP server | Reject; 2.9 |
| assert_cmd | 2.2.2, 2026-05-11 | 5 | 23.1 M | MIT OR Apache-2.0 | 12 (9) | not read | runs a process | Candidate for the command line (stage 17), not the foundation |
| trycmd / snapbox | 1.2.1 / 1.2.2 | 7 / 8 | 2.3 M / 3.7 M | MIT OR Apache-2.0 | not probed | not read | runs a process; snapshot files | Candidate for stage 17, as above |
| mockall | 0.15.0, 2026-06-28 | 1 | 38.5 M | MIT OR Apache-2.0 | not probed | not read | proc macro | Reject: §17 says no mocks |
| datatest-stable | 0.3.3, 2025-09-29 | 0 | 1.2 M | MIT OR Apache-2.0 | not probed | not read | none | Candidate for the corpus replay; no release in 14 months; a loop does the job |
| fail-parallel | 0.6.0, 2026-07-10 | 2 | 2.1 M | Apache-2.0 | not probed | not read | global failpoint registry | Not needed: stage-00's step hooks (2.4) |
| cargo-nextest | 0.9.152, 2026-11-13 | 44 | 2.0 M | Apache-2.0 OR MIT | tool | n/a | n/a | Already adopted |
| cargo-llvm-cov | 0.9.4, 2026-12-06 | 18 | 2.2 M | Apache-2.0 OR MIT | tool | n/a | n/a | Adopt as a tool, slow group (2.10) |
| cargo-mutants | 27.1.0, 2026-06-02 | 7 | 0.6 M | MIT | tool | n/a | n/a | Adopt as a tool, scheduled (2.10) |
| cargo-fuzz | 0.13.2, 2026-06-09 | 1 | 3.0 M | MIT OR Apache-2.0 | tool | n/a | n/a | Adopt as a tool (2.8) |
| kani-verifier | 0.68.0, 2026-09-16 | 2 | 1.3 M | MIT OR Apache-2.0 | tool | n/a | own toolchain | Not now; 3.3 |
| gungraun | 0.20.1, 2026-11-28 | 12 | 1.8 M | Apache-2.0 OR MIT | not probed | not read | needs Valgrind (Linux) | Linux CI only, later; stage-00 row 10 stands |

### 2.2 proptest and proptest-state-machine (verified by build)

- **The `proptest!` macro, `prop_compose!`, a strategy written as a function returning
  `impl Strategy`, `prop_assert!`, and `prop_state_machine!` all compiled clean under every lint
  of the gate with the root `clippy.toml`** and ran under nextest (24 tests in the scratch crate,
  4 s cold). Nothing fired inside macro output; Clippy skips lints on expansions of external
  macros. The one thing that fired is ours and is in 4.
- **`default-features = false, features = ["std"]` is undone by `proptest-state-machine`.** That
  crate depends on proptest with its default features; `cargo tree -e features -i proptest` shows
  `proptest feature "default"` and `"bit-set"` reached through it. So with a model test anywhere in
  the workspace the tree is 26 crates, not 14: `rusty-fork`, `wait-timeout`, `tempfile`, `bit-set`
  come back. `fork` and `timeout` are then compiled but only used if a test asks for them
  (`ProptestConfig { fork: true }`), which our rule 3 forbids anyway. The saving is therefore not
  available; say so in `docs/DEPENDENCIES.md` rather than write a feature line that does nothing.
- **Failure persistence in an integration test.** The default `SourceParallel` looks for
  `lib.rs`/`main.rs`; for a file under `tests/` it prints "failed to find lib.rs or main.rs" and
  falls back to saving beside the test: `tests/t_fail.proptest-regressions` (verified by a
  deliberately failing property). The message is on stderr, once per property, and is noise.
  The file is plain text with `cc <hash>` lines; it is the thing to commit. A failing run in
  `just ci` writes a file, and the gate's final `git status --porcelain` check would then fail
  too; that is the right outcome (the test already failed).
- **The report of a failure** prints the minimal input (`minimal failing input: rest = ""`), the
  message you gave `prop_assert!`, and no seed on the screen; the seed is the `cc` hash. For a
  reproducible CI run set `PROPTEST_RNG_SEED`; `PROPTEST_CASES` sets the count (recalled from the
  stage-00 survey; the variable's interaction with `with_cases` is documented there).
- **Strategies for domain types.** The strategy builds text from the grammar and the test calls
  the parser (above); or, for a type whose constructor takes parts, builds the parts and calls
  the constructor with `prop_filter_map`. A `Strategy` implemented by hand (a struct with a
  `ValueTree`) is never needed for this; the combinators already shrink.
- **The slow group.** Nextest's `slow` profile filters `binary(slow)`. A property is in a fast
  binary, so more cases for it needs a second selection, not a second binary. Proposal: a profile
  `props` with `default-filter = "test(/::props::|::models::/)"` and `PROPTEST_CASES` in its
  environment (nextest's per-profile `[profile.x.env]` is **recalled**, not checked: check on the
  build). `just test-slow` then runs both.

### 2.3 rstest (verified by build)

`#[rstest]` with `#[case]` and `#[values]` compiled clean with no default features (the default
`async-timeout` feature is not needed for sync tests), and nextest lists each case as its own test
(`parse_names_what_is_wrong::case_3`, `domain_is_folded::text_2___Aexample_ORG__`). Names are
numbers, not words: a failing `case_3` costs a lookup. Unlike the table-in-one-test form, one
failure does not hide the next. For the core's `update` tables, where each row is a model, events
and expected effects, a plain `#[test]` per behaviour with a helper is clearer than a table of
structs; use rstest for tables of *scalars* (text in, error out). Optional dependency.

`std::assert_matches!` is stable on 1.100.1 (verified: `library/std/src/lib.rs:784` says
`#[stable(feature = "assert_matches", since = "1.96.0")]`). It is **not** at `std::assert_matches::`
(`use std::assert_matches::assert_matches` fails: "could not find `assert_matches` in `std`"); it is
at the root, and bare `assert_matches!` is not in scope either. Write `std::assert_matches!(...)`.
This corrects the stage-00 survey's open point ("confirm the import path on a build").

### 2.4 Fakes, crash points, time (the survey's choices, tried)

- **Tokio's paused clock** works as the survey said: `#[tokio::test(start_paused = true)]` with
  features `rt`, `time`, `test-util`, `macros` (4 direct features, tree of 7 crates, 3 new, verified
  by probe) passed an hour's `sleep` in 6 ms and clean under the gate. It governs
  `tokio::time::Instant` only.
- **Crash injection by step hooks** (stage-00 row 6e) stands; `fail-parallel` is not needed. The
  design that follows from rule 4 of 1.3: the writer takes a list of steps from the code itself
  (`WRITER_STEPS`), and the test loops over it: that is an *enumeration*, not a property.
- **Benchmarks.** Both `criterion` and `divan` compile clean (no lint fires on `criterion_group!`
  or `#[divan::bench]`, even with `#![forbid(unsafe_code)]` in the bench file, which divan's
  expansion does not trip), run (`cargo bench`: divan median 42.7 ns, criterion 41.8 ns for
  `EmailAddress::parse`) and are listed by nextest (`tt::bench/crit parse`). The difference is
  upkeep: divan's last release is 2025-04-10 and it holds 116 `unsafe`; criterion has 44 crates
  (23 new) with no default features. Recommend criterion, as stage 0's survey did; the two are
  equal under the gate.

### 2.5 Snapshots: insta, and why not expect-test (verified by build)

- `assert_debug_snapshot!` inline, `assert_snapshot!` to a file, and `assert_yaml_snapshot!` (the
  `yaml` feature; it needs `serde::Serialize` on the value, so it would put serde derives on
  domain types: reject) compiled clean.
- **First run of a new snapshot fails** (4 of 24 tests failed on the first run, 24 of 24 passed
  after `INSTA_UPDATE=always`): the right behaviour in CI, which must not write. File snapshots
  are written directly under `tests/snapshots/`, with names `<test file>__<module>__<test>.snap`.
  Inline snapshots need `cargo-insta` to accept (not installed here; **unmeasured**): another tool
  for a gain of nothing. Rule: file snapshots only.
- **Snapshot files cannot carry a licence header**, so `REUSE.toml` must cover
  `**/snapshots/*.snap` and `*.proptest-regressions` (one annotation each). No other consequence.
- **`expect-test` is rejected on a measurement.** Its auto-fill (`UPDATE_EXPECT=1`) wrote
  `expect![[r#"\n one\n two"#]]` for a value with no quote or backslash, and the gate's
  `needless_raw_strings` then fired on the generated code (verified). A hand edit fixes it, which
  defeats the point of the tool. It also has no release since 2024-12-21.
- A review of a snapshot is a review of a file in the pull request. For parsers' output of
  recorded exchanges this is the "golden file" kind of §6.1.

### 2.6 trybuild (verified by build)

Works under nextest: one test per `compile_fail("tests/ui/*.rs")` call, which builds a hidden
crate (`tt-tests`) under `target/tests/trybuild/` and compares stderr to `tests/ui/*.stderr`. The
first run writes `wip/*.stderr` (move it to accept; delete `wip/`). **It took 2.6 s warm and 4.2 s
cold for one case** against a fast-group `slow-timeout` of 5 s with `terminate-after = 1`
(`.config/nextest.toml`): a handful of cases would be killed. So it belongs in `tests/slow.rs`.
The hidden crate does **not** inherit our lint table (it is its own package), so the compile-fail
files are not linted by the gate; the `.stderr` files must be pinned to the toolchain (Rust moves
the text of errors between releases; stage 0 pins the toolchain, and Renovate's bump is the time
to refresh them). The `.stderr` text contains paths relative to the crate: no absolute path leaked
in my run.

### 2.7 libtest-mimic with nextest (verified by build)

A `[[test]] harness = false` target using `Trial::test(...)` is listed and run by nextest one
trial per test (`tt::mimic parses::anna@example.org`). It compiled clean under the lints. This
confirms row 2 of the other survey for plain Rust trials.

### 2.8 Fuzzing and the fuzz crate (documentation; **unmeasured**, no nightly installed)

Read today (`https://rust-fuzz.github.io/book/cargo-fuzz/setup.html`): libFuzzer "works on x86-64
Linux, x86-64 macOS and Apple-Silicon (aarch64) macOS, and Windows (MSVC ASan)", and "requires the
nightly compiler since it uses the `-Z` compiler flag". The stage-00 survey read the cargo-fuzz
README instead, which says "not Windows": the book is newer on this and says Windows is supported;
unmeasured either way. No Linux arm64 is named as unsupported; the survey's table says it works.
`mise.toml` has no nightly today; the task says the project pins a dated nightly for fuzzing only.

- **Where the crate sits.** The cargo-fuzz layout is `fuzz/Cargo.toml` with its own `[workspace]`
  table, outside `crates/*`. The root `members = ["crates/*"]` then does not see it, and the root
  `[workspace.lints]` do not apply to it (it cannot inherit; copy what it needs or none). Consequences
  that I could check:
  - `cargo deny` run on the root manifest does not see `fuzz/`. If it were a member, the gate would
    see `libfuzzer-sys` 0.4.13 and reject it: **verified**, `cargo deny --config deny.toml check
    licenses` on a scratch tree with `libfuzzer-sys` reports `NCSA - University of Illinois/NCSA
    Open Source License` as `rejected`. Keeping `fuzz/` outside the workspace keeps `NCSA` out of
    the allow list; adding `NCSA` would be the developer's decision, and is the narrowest grant if
    the crate ever joins.
  - The fuzz crate needs its own `cargo deny` run if its dependencies are to be vetted (a second
    `deny` invocation with `--manifest-path fuzz/Cargo.toml` and the same `deny.toml`, which would
    then need the NCSA line, or a second `deny.toml`). Proposal for the developer; **unmeasured**.
  - The crate's own `Cargo.lock` is a second lock file for Renovate to move; the three-day rule
    (`.cargo/config.toml`, read from the crate's directory upward) applies if it sits under the
    repository.
- **The corpus replay must not be in a pure crate.** `crates/domain/clippy.toml` bans
  `std::fs::read`, `read_to_string`, `write` and `File::open` (verified: all four fire in a scratch
  test under that file, including inside `#[cfg(test)]`, 4 above). A parser that lives in a pure
  crate is therefore replayed from a test in a crate that is allowed I/O (a `zganda-fuzz-replay`
  test crate or the shell's tests) or by embedding the corpus with `include_bytes!` (a big
  committed corpus becomes a big binary). `std::fs::read_dir` is not in the list: the list "is not a
  proof" (its own comment).
- **What each fuzz target is:** `pub fn fuzz_one(data: &[u8])` in the parser's crate behind no
  feature (it is ordinary code, total by construction), called by `fuzz_target!` in `fuzz/` and by
  the replay test. A structure-aware target takes `arbitrary::Arbitrary` input and builds a value
  through the constructor.
- **`bolero`** (0.13.7): one test is a property under `cargo test` and a fuzz target under
  `cargo bolero test`. It pulls 28 crates (17 new) and wraps four engines. It does not remove the
  nightly, the second crate or the corpus; it saves one file per target. Not a foundation choice.
- **Time budget:** I ran no fuzzer. The survey's "10 minutes per target in scheduled CI" is a
  proposal with no measurement behind it; stage 2 measures.

### 2.9 HTTP and process fakes

None belongs in the foundation. §17 says "no mocks, fakes at ports". `wiremock` is 87 crates (73
new) and starts a server; `httpmock` and `mockito` do too. A fake at the `zganda-backend` port is a
hand-written value in the test crate that holds a `BTreeMap` of mail and answers the trait; the real
protocol is checked by recorded exchanges and live servers (§17 rows "Backends read real servers").
Where the stage-17 command line needs process tests, `assert_cmd` (12 crates, 9 new) and
`trycmd`/`snapbox` (snapshot files of command lines) are the candidates, each with its stage.

### 2.10 Coverage and mutation (documentation; **unmeasured**: tools not installed)

- **cargo-llvm-cov 0.9.4 (2026-12-06)**, read today (README on GitHub): line, region and (nightly)
  branch coverage; wraps `cargo test`, `cargo nextest` and `cargo run`; supports workspaces
  (`--workspace`, `--exclude`, `--exclude-from-report`); supports proc macros and trybuild;
  doc-tests are nightly-only; `--include-ffi` merges C/C++ coverage with `CC`, `CXX`, `LLVM_COV`,
  `LLVM_PROFDATA` set to a clang whose LLVM matches rustc's, with the compatibility table "Rust
  1.99-1.101 with LLVM 23" (rustc 1.100.1 uses LLVM 23.1.5; Homebrew llvm is 23.1.7, per the other
  survey). By default it excludes files under `tests/`, `benches/`, `examples/` and `tests.rs`, so
  our test code does not dilute the figure. Prebuilt binaries for macOS arm64 and Linux arm64 exist.
  - **`harness = false` targets** run as ordinary test binaries, so they are instrumented; the
    README gives no special case. **Not measured.**
  - **A process killed by a signal writes no counters** unless `--continuous-mode` is on, and on
    Apple targets that needs three `-C link-arg=-Wl,-sectalign,...` flags (README). The abort
    tests (slow group) die by abort: their coverage is lost by default. Say so in TESTING.md.
  - **CXX-Qt crates:** the shell and shim are built by `cxx-qt-build` and linked against Qt; the
    survey proposes excluding them (`--exclude zganda-shell`) and measuring the pure crates and
    the store, engine and backends, which is what the mutation and coverage questions are about.
- **cargo-mutants 27.1.0 (2026-06-02):** book pages read today:
  - works in a workspace, copying the whole tree to a temporary directory (unless `--in-place`),
    mutating all packages of the starting directory by default and running by default only the
    mutated package's tests; `--test-workspace=true` runs all;
  - `--test-tool=nextest` or `test_tool = "nextest"` in `.cargo/mutants.toml`; nextest runs each
    test in its own process and fails fast; **nextest does not run doctests** so doctest-only
    behaviour shows as missed; the book says cargo-mutants itself is faster under `cargo test`;
  - extra cargo or nextest arguments pass through `--cargo-arg=--profile=mutants`, so a nextest
    profile `mutants` with `retries = 0` and no `flaky-result` is the place to set it.
  - **`cap_lints` and our strict lints: unmeasured and not answered by the page I could reach**
    (`book/src/cap-lints.md` and `mutants.rs/cap-lints.html` are 404 today). The risk is plain: a
    mutation produces warnings (unused variable, `unused_results`, `arithmetic_side_effects` if it
    turns `+` into `*`...), and `build.warnings = "deny"` (our gate) would make every such mutant
    "unviable" instead of tested. **Run mutation with `build.warnings` unset**, which is the repo's
    everyday setting (`.cargo/config.toml` has none; the recipes pass it): that avoids the problem
    without touching any lint. To be confirmed on a build.
  - Mutation runs only on the pure crates and the store at first; the Qt crates fail to build in a
    temporary copy without `build/` KDE prefix (`ZGANDA_KDE_PREFIX` is under `{{config_root}}`), so
    exclude them with `--exclude`. **Unmeasured.**

### 2.11 Lints a test meets, beyond section 4 (verified; scratch probes)

- `tests_outside_test_module`: satisfied by `#[cfg(test)] mod tests` in every target, including
  integration tests and benches (stage 0's `slow.rs` files do this).
- `missing_assert_message` does **not** fire in test targets (`assert!(x)` and `assert_eq!(a, b)`
  without a message passed in `tests/`), and does fire for the same code in the library
  (`warning: assert without any message`). A test needs no message; a model's `check_invariants`
  should have one for the same reason a library does.
- `use_debug` did **not** fire for `format!("{x:?}")` or `{:?}` in `assert!`/`prop_assert!`
  messages, in tests or in library code (probed; the lint seems to look at other call sites).
  So error text can still hold `Debug` output through `format!`: rule 10 (nothing private logged)
  must be kept by review of the types' `Debug` impls, not by this lint.
- `panic_in_result_fn` **fires on an assertion inside a `#[test] fn f() -> Result<(), E>`** (verified:
  `used panic!() or assertion in a function that returns Result`), and `allow-panic-in-tests` does
  not cover it. So the `testresult`/`?`-in-tests style is not available when the test also asserts.
  Tests `unwrap`, which `allow-unwrap-in-tests` covers.
- `iter_over_hash_type` fires on iterating a `HashMap` in a test; `disallowed_types` for `HashMap`
  fires in a pure crate's tests too. Tests use `BTreeMap`, as the code does.
- `dbg!`, `println!` fire in tests (`print_stdout`, `dbg_macro`); `allow-print-in-tests` and
  `allow-dbg-in-tests` are not set in `clippy.toml`. Use captured assertion messages.
- `dead_code` (`dead-code-pub-in-binary`) fires on **every public item of a library whose unit-test
  build uses none of them** (7 warnings in my first run). A library with no `#[cfg(test)]` test
  that touches its items fails `--tests`; stage 0's one real test in `zganda-domain` is what
  prevents it. A new crate with only integration tests needs one unit test or `test = false` in
  `[lib]` (as the shell and `test-abort` have).
- `cargo bench` with `panic = "abort"` in the dev profile: cargo ignores `panic` for the test
  profile (tests and `cargo nextest` unwound normally: `proptest` shrinking worked, which needs
  `catch_unwind`). So the abort rule does not reach tests; proptest, Hegel and trybuild all depend
  on catching a panic. Record that in TESTING.md: "abort on panic" is a property of the shipped
  profiles and the abort test program, not of the test profile.

---

## 3. Reasoning per decision

### 3.1 Concurrency: loom and shuttle

Verified from the READMEs read today.

- **loom** (0.7.3, 2026-11-08, Tokio project, MIT): runs a closure repeatedly, **exhaustively**
  permuting executions under the C11 memory model with state reduction. Limits it states itself:
  `SeqCst` accesses are treated as `AcqRel` (false alarms) and some load-buffering executions are
  not explored (so a pass is not a proof). You replace `std::sync`, `std::thread` and atomics with
  `loom::` types under `#[cfg(loom)]` and run with `RUSTFLAGS="--cfg loom"`.
- **shuttle** (0.9.11, 2026-12-02, AWS Labs, Apache-2.0, 12 releases in the year): **randomised**
  (and PCT) scheduling of the same kind of replaced types; unsound but scales to bigger tests; a
  failing schedule is reproducible. Its repository also holds **wrappers** (`shuttle-tokio`,
  `shuttle-parking_lot`, `shuttle-enabler`) that swap a dependency for a Shuttle-aware one under a
  `shuttle` feature; this is the route to Tokio code. Whether `shuttle-tokio` is complete enough
  for `zganda-engine`'s use is **unmeasured** (I compiled and ran only threads, `Mutex` and
  `shuttle::sync::mpsc::sync_channel`).
- **Built and run:** a scratch with two threads racing `Outbox::enqueue(7)` behind a
  `shuttle::sync::Mutex`, asserting exactly one wins, under `shuttle::check_random(.., 100)`, and a
  bounded `sync_channel(1)` with a producer thread, asserting FIFO order. Both pass and are clean
  under the gate **except `shadow_reuse` on `let outbox = Arc::clone(&outbox)`**, the usual closure
  idiom (name the clones `first` and `second`). A loom test needs `#![cfg(loom)]` and the gate then
  says `unexpected cfg condition name: loom` (verified): it needs
  `[workspace.lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ["cfg(loom)"] }`, a change
  to the root lint table that the developer decides (rule 2). With `RUSTFLAGS="--cfg loom"` the loom
  test passed in 6 ms.
- **They apply to code that uses the primitives; they cannot see a real Tokio runtime or a
  channel crate they do not wrap.** The architecture (§15) has a core thread and an inbox, a store
  writer thread, readers, the router, and the engine's Tokio tasks; the "pure crates" start no
  thread and use no lock. So **no pure crate has anything for loom or shuttle to check**. The code
  that would is `zganda-runtime` (inbox, router, shutdown order) and `zganda-store` (writer
  hand-over), and what they check is mostly what a *channel library* guarantees, not our code.
  Where we write a lock-free structure or our own synchronisation, loom is right; where we compose
  a channel, a `Mutex` and a shutdown sequence, shuttle can find an ordering bug (a send after
  close; a drop that races the join). Neither is a stage-1 decision: the runtime stage decides
  the channel crate (another area) and then whether to route it through a `sync` facade module so
  that `#[cfg(shuttle)]` swaps it. A facade has a cost: every `use std::sync::...` in those two
  crates goes through it.
- **Maintenance:** shuttle 12 releases in 12 months, loom 1; both owned by large organisations.
  Neither has an advisory I know of: **unchecked** (no `cargo audit` run today).
- **Verdict:** adopt neither now; record the trigger (a hand-written synchronisation primitive, or
  a shutdown-order bug in the runtime) and choose shuttle first (Tokio wrappers, randomised scale,
  Apache-2.0 which the allow list has), loom only for a lock-free structure.

### 3.2 Deterministic simulation: turmoil, madsim, mad-turmoil, paused clock

- **turmoil** 0.7.2 (Tokio project, MIT): README read today, now "a family of crates":
  `turmoil` (framework), `turmoil-net` (simulated socket stack, drop-in for `tokio::net`),
  `turmoil-fs`, `turmoil-io-uring`. It runs hosts in one thread and injects latency, drops,
  partitions, crashes and torn writes "under manual control or a seeded RNG". It simulates the
  **network and file system below your code**, which is what protocol crates would use.
- **madsim** 0.2.34 (2025-10-11, no release in 14 months, Apache-2.0): replaces Tokio by its own
  runtime and `madsim-tokio` and patches `getrandom`, `quanta` and others through `[patch.crates-io]`
  **git forks**. `deny.toml` has `unknown-git = "deny"` and `allow-git` names only KDAB's repository:
  adopting madsim would need git sources allowed, and the "crates.io only" rule fails. **Rejected.**
- **mad-turmoil** 0.2.2 (2026-11-06, MIT): adds madsim-style determinism to turmoil by overriding
  `clock_gettime` and randomness, "only for simulation binaries". It is a symbol override at link
  level (**unsafe by nature**; I did not count it) and reads the environment for the seed in its
  example. Not for the foundation.
- **For our two §17 rows** ("the engine converges"; "a message is never sent twice"), the design
  already puts the seam where the network is: `zganda-backend`'s traits. A hand-written fake behind
  that trait, driven by `proptest-state-machine` on a current-thread Tokio runtime with paused
  time, needs none of the three: the generated transitions are `Enqueue`, `Tick(duration)`,
  `ServerAnswers(outcome)`, `Fault(kind)`, `Crash`; the reference is "what each server holds and
  what the outbox says"; the invariant after every step is convergence (when quiet) and "no
  message id appears twice in the server's received list". Turmoil would add a simulated *socket
  stack*, useful once the protocol crates exist (stage 14 onward) to test their reconnect and
  timeout code: **the trigger is a protocol crate with its own I/O loop**. Not before.
  The "never sent twice" enumeration (break the exchange at every point of a send) is an
  enumeration test, not a property: a list of break points the sender exposes, and a loop.
- **Paused clock limits:** only `tokio::time`; `std::time::SystemTime` is invisible (clock port);
  a test that spawns blocking work (`spawn_blocking`) lets time advance unexpectedly: mad-turmoil's
  README warns about Tokio's `parking_lot` feature too (read today).

### 3.3 Model checking and interpreters: Kani, Miri

- **Kani 0.68.0** (2026-09-16, AWS): release assets for `aarch64-apple-darwin`,
  `aarch64-unknown-linux-gnu` (and the two x86 ones) exist (0.67.0 assets read today); the install
  guide (read today) lists only three platforms and says "other platforms ... build from source",
  which is older than the assets; **no Windows**. **It needs its own toolchain:** `cargo install --locked
  kani-verifier` then `cargo kani setup` "will download the Kani compiler and other necessary
  dependencies" into `~/.kani/` (`KANI_HOME`). It is another pinned tool in mise and a second
  compiler; the release notes name a pinned nightly toolchain (**recalled**).
  It proves assertions, absence of panics and overflows, and function contracts over **all inputs
  of bounded size**; loops need bounds or `#[kani::loop_decreases]` (0.68 release note, read).
  What it could prove on a pure crate: that `EmailAddress::parse` never panics for any string up to
  N bytes, that a pure `update` function's state transition table has no unreachable arm. For text
  and collections the bound is small (a `String` of 8 bytes) and the cost grows quickly; a parser
  over `&str` is the poor case. It is not measured here. **A verdict:** Kani buys the strongest
  claim on a few small functions (a counter, a state transition, a `NonZero` conversion), at the cost
  of a second toolchain on two platforms and a harness language (`#[kani::proof]`) the lints treat
  as test code only if it is under `cfg(kani)` (an `unexpected_cfgs` grant again). **Not now**;
  revisit when a pure function with a numeric or small-state invariant carries real risk (UID
  arithmetic, sequence numbers).
- **Miri:** needs a nightly toolchain (**recalled**; unmeasured here). The project pins a dated
  nightly for fuzzing only, so Miri would be a second use of that pin. For crates that
  `#![forbid(unsafe_code)]` (every crate but shell and shim), Miri adds **little**: safe Rust cannot
  have the undefined behaviour Miri detects; what remains is (a) unsafe in *dependencies* running
  under our tests (tempfile 4, proptest 8, insta 1, criterion 7 occurrences of `unsafe` in the
  versions above; each is a library others test) and (b) the interpreter's other value: it runs
  with integer-overflow, aliasing and leak checks on safe code only where the code is actually
  broken, which `overflow-checks = true` already gives. Miri cannot cross into C++ or Qt (the
  stage-00 survey, row 11b; its `-Zmiri-native-lib` is experimental). So: **Miri is worth running
  on `zganda-shell`'s pure Rust helpers only if it ever holds hand-written `unsafe` beyond what
  CXX-Qt generates, and on nothing else.** Honest answer: very little.

### 3.4 The rival to proptest: Hegel, bolero, arbtest, quickcheck

- **Hegel** (`hegeltest` 0.54.5 published 2026-12-08, created 2026-03-16): **270 releases in the
  year** (crates.io, today), on a "minor releases may break" scheme (`0.N.0` breaking, `0.N.M`
  other: hegel.dev/compatibility, read today) and a banner "Hegel is in beta ... we may make breaking
  changes". The engine is in-process: Hypothesis's design in a Rust library `libhegel`
  (`hegeltest-c`, 1,036 `unsafe` occurrences, verified by grep; `hegeltest` itself 232) and prebuilt
  `libhegel` exists for macOS arm64 and Linux arm64/amd64 and Windows (Rust Windows support
  "somewhat experimental"). The tree is 34 crates, 26 new, with `0BSD` and `Zlib` among the licences
  (`0BSD` is not in `deny.toml`'s allow list: it would need a line). Cargo's three-day rule picked
  0.54.3, not 0.54.5, in my lock (verified: "available: v0.54.5, published 14 hours ago").
  - **Built:** `#[hegel::test] fn f(tc: TestCase) { let s: String = tc.draw(gs::text()); ... }`
    compiled **clean under the gate** and ran in 11 ms (no network, no download at build: the crate
    builds `hegeltest-c` from source; `build = false` in both manifests).
  - **Shrinking:** on a deliberately wrong claim about `base_subject` (`len >= subject.len()/2`) it
    reported `let subject = "\u{a0}";`, a one-character string, the true minimal counterexample (a
    non-breaking space is trimmed to nothing), and printed an attribute
    `#[hegel::reproduce_failure("AAEAAAAEAQAAAKAAAAA=")]`. That is excellent output. I did not
    run proptest on the same claim, so I cannot say it is better than proptest's: proptest's
    shrinks through `prop_map` are also minimal for simple strategies and are known (stage-00
    survey) to be poor through `prop_flat_map`. The claim "best in class" stays the stage-00
    survey's, **recalled**.
  - **Files:** it created `.hegel/examples/...` (a database) in the working directory on a
    *passing* run too. A tree of untracked hash-named files that `git status` shows: the gate's
    "worktree changed" check would fail unless `.hegel/` is in `.gitignore`.
  - **State machines:** the stage-00 survey says `#[hegel::state_machine]` exists; I did not try it
    (unmeasured).
  - **Verdict:** a strong candidate in a year. Today: breaking minor releases about weekly (0.53 on
    2026-11-17 to 0.54 by 2026-12-01 per the survey), a beta, a C engine's worth of `unsafe` in a
    dev-dependency, and a crate created nine months ago. A property written for proptest is ~10
    lines that port mechanically (generators for strategies), so the cost of waiting is small and the
    cost of adopting early is a weekly migration. **Watch; revisit at 1.0.**
- **quickcheck** 1.1.0 (2026-02-10, BurntSushi): it is the *closest port* the developer knows. Reasons
  it loses *here*: (1) `Arbitrary` is per type, so a value of `EmailAddress` has one generator for
  every test; a test wanting only `.example` domains must wrap it; (2) `shrink()` is per type and
  cannot know the constructor, so a shrunk `Address` can be one `parse` would refuse (P3);
  (3) no persistence of failures and no state-machine layer; (4) no case-count control by
  environment beyond `QUICKCHECK_TESTS` (**recalled**). It is smaller (14 crates, 10 new with the
  `rand` it needs); that is its one advantage.
- **arbtest** (0.3.2, 2024-12-18): the shrinker is "shrink the random byte string", unreleased for two
  years, no persistence, 2 crates. **bolero**: 2.8.
- **The strongest alternative strategy:** adopt Hegel now for the best shrinking and stay at one
  engine for properties and (via bolero-like integration) nothing for fuzzing, accepting weekly
  migrations. Reasonable if the developer values its shrinks above stability; I recommend proptest
  because a gate that runs every property in CI cannot tolerate a dev-dependency that breaks weekly.

### 3.5 Where this differs from the stage-00 survey

- Row 3 said `default-features = false, features = ["std", "bit-set"]` for proptest: with
  `proptest-state-machine` the default features come back (2.2).
- Row 2 said std `assert_matches!` is at an uncertain path: it is `std::assert_matches!` (2.3).
- Row 5 listed `expect-test` as an option: rejected on a measurement (2.5).
- The slow-group selection by binary name does not reach properties and models in fast binaries
  (2.2); a second filter by test path is proposed.
- `libfuzzer-sys` forces `NCSA` into `deny.toml` unless the fuzz crate stays outside the graph
  `cargo deny` reads (2.8): measured.

---

## 4. What the gate said

Scratch `tt/` (library `tt` with `EmailAddress`, `base_subject`, `Outbox`; 10 test targets and 2
benches), root `clippy.toml`, then `crates/domain/clippy.toml`; `--all-targets`,
`build.warnings="deny"`. After the fixes below both configurations pass, apart from the lines marked
"domain only". **No lint fired inside the output of any of: `proptest!`, `prop_compose!`,
`prop_state_machine!`, `#[rstest]`, `insta::assert_*`, `expect!`, `similar_asserts::assert_eq!`,
`criterion_group!`, `#[divan::bench]`, `trybuild::TestCases`, `libtest_mimic`, `#[tokio::test]`,
`#[hegel::test]`, `shuttle::check_random`.** Every warning was on a line we wrote.

| Lint | Where it fired | Cause | Answer |
| --- | --- | --- | --- |
| `renamed_function_params` | `impl StateMachineTest` (`apply`, `check_invariants`) | proptest-state-machine's trait names the parameters `state`, `ref_state`, `transition`; I wrote `outbox`, `reference` | Use the trait's names. The model's parameters are then `state` (the system) and `ref_state` (the model). A permanent naming rule for model tests |
| `unused_variables` | `apply` | `reference` unused after the rename | `_ref_state` (not a suppression) |
| `equatable_if_let` (nursery) | `if let Err(AddressError::NoAt) = EmailAddress::parse(..)` in a property | ours | `== Err(AddressError::NoAt)` (needs `PartialEq`, which the error enum derives) |
| `needless_raw_strings` | `expect![[r#"..."#]]` | ours, and the tool's own auto-fill writes the same | reason to drop expect-test (2.5) |
| `dead_code_pub_in_binary` x7 | the library in test mode | no unit test touched the public items | one unit test in `lib.rs` that does, or `[lib] test = false` |
| `panic_in_result_fn` | assertion in `fn() -> Result<(), E>` test | ours | return `()` and `unwrap` |
| `shadow_reuse` | `let outbox = Arc::clone(&outbox)` in a shuttle closure | ours | name the clones |
| `unexpected_cfgs` | `#![cfg(loom)]` | no `check-cfg` entry | needs a root lint-table change; the developer's |
| `unused_variables`, `iter_over_hash_type`, `disallowed_methods` (`fs::read`, `Instant::now`), `disallowed_types` (`HashMap`) | probe tests | domain only for the last three | by design of the pure crates; the `fs` ones are why a corpus replay is not a pure-crate test |
| `disallowed_methods` (`std::fs::write`, `read_to_string`) | `tempfile` test | domain only | a pure crate has no use for `tempfile`; tests of it belong in store or engine |

Did not fire (checked, so not a worry): `unwrap_used`, `panic`, `indexing_slicing` in tests
(`clippy.toml` allows them; `unwrap` was used in 8 places); `missing_docs` on test and bench crates
(the `//!` line is enough); `tests_outside_test_module`; `unused_results` with `let _: T = ...` and
with the macros; `use_debug` (2.11); `missing_assert_message` in tests (2.11);
`multiple_crate_versions` (no duplicate crates in the scratch trees: **not** tested against the
repository's `Cargo.lock`, whose `syn` duplicate is already allowed; adding dev-dependencies to the
real workspace may add duplicates: the probe's "new" counts say how many crates, not whether
versions clash; `cargo deny`'s `multiple-versions = "warn"` and Clippy's `cargo` group decide).

Behaviour of the tools under nextest (verified): 24 scratch tests including trybuild, insta file
snapshots, proptest, a model test, rstest cases and two libtest-mimic trials ran in 3.6 s; a
failing proptest wrote `tests/t_fail.proptest-regressions`; benches are listed as
`tt::bench/crit parse`.

---

## 5. What it changes in `ARCHITECTURE.md`

Proposals only, quoted by section.

1. **§17, "The engine converges" and "A message is never sent twice"**: they read "Fake backends
   driven by scripted and generated sequences ... with a controlled clock" and "The same harness,
   breaking the exchange at every point of a send". Add what the evidence is: "A model test
   (generated command sequences against a reference) and an enumeration test (every break point)".
   No change of substance; it names the two kinds, which differ in what a pass means.
2. **§17, "The store survives a crash"**: say it is an enumeration over the writer's own list of
   steps, so the list must be code, not a comment.
3. **§17, "Parsers are total"**: add "corpus replay in the fast group; the replay is not in a pure
   crate, whose lints ban file reads".
4. **§17 closing paragraph** ("`docs/TESTING.md` says how ..."): nothing to change; the nine kinds
   of 1.2 are what it says.
5. **§6 table**: if a test-support crate is wanted (fixtures, fakes, the replay), a row such as the
   existing `zganda-test-abort` rule: listed in `deny.toml` with no dependents. The developer
   decides whether the fakes live with the port (`zganda-backend` under `cfg(test)` cannot be
   used by `zganda-engine`'s tests) or in a crate of their own; a fake used by two crates must be
   in a third. That is a real constraint of Cargo (a `#[cfg(test)]` item is invisible to other
   crates), and it argues for a `zganda-test-support` crate or a `testing` feature of `backend`.
6. **Rule 17 (umbrella) and §17**: add that "abort on panic" does not apply to Cargo's test
   profile, so a test may rely on catching a panic.

## 6. The other agent's claims

Lines 1046 to 1062 (the list) and 1862 to 2115 (the essay), `clean.txt`.

| Claim | Result |
| --- | --- |
| proptest is "the closest modern Rust equivalent to QuickCheck-style property testing and shrinking" (1046) | **Partly refuted.** The crate named `quickcheck` is the port; proptest is closer to Hedgehog (integrated shrinking). Verified by reading both designs and building proptest; quickcheck not built |
| proptest "the best modern default" (essay §2) | **Confirmed** for stability and features; Hegel's shrinks are better in my one probe (3.4) |
| "A property of proptest: generation belongs to the property and its input domain, not necessarily to the type globally" | **Confirmed** (strategies are values, `any::<T>()` is the type's default) |
| loom: "deterministic, exhaustive exploration of interleavings" | **Confirmed** (README) with the caveats the README states: SeqCst weakened, load-buffering not explored |
| shuttle: "randomized, with additional exhaustive/PCT schedulers ... scales farther" | **Confirmed** for randomised and PCT (README). "Exhaustive" not seen in the README I read: **unverifiable** |
| "Loom is not a replacement ... adapting real systems to its primitives is a major restriction" | **Confirmed**; the same is true of shuttle (a `cfg` swap of imports) |
| Miri "essential when the application owns meaningful unsafe code" | **Confirmed in principle**; for us nearly nothing (3.3) |
| Kani "can cover panic freedom, arithmetic overflow ... function contracts" | **Confirmed** by the install page and 0.68 note (contracts, loop decreases); not run |
| Kani "poorly suited as a whole-application default" | **Confirmed**, by the bounds and the second toolchain |
| trybuild: "for ordinary application code, it usually has limited value" | **Confirmed**: slow group, few cases (2.6) |
| cargo-mutants "expensive; apply periodically to small critical crates" | **Confirmed** (book: copies the whole tree; slower under nextest; doctests missed) |
| wiremock listed under "Boundary and integration scenarios" | **Refuted for us**: 87 crates and a mock, against §17 (2.9) |
| mockall "interaction testing" listed (essay §1) with the remark that "observable behavior and controlled fakes" beat mocks | **Confirmed** (the remark); mockall rejected |
| "Property tests ... `normalizing twice == normalizing once`" | **Confirmed** by the scratch property over `base_subject` |
| pretty_assertions for readable failures | **Unverified, dormant**: last release 2024-09-15; `similar-asserts` or nextest's diff |
| iai-callgrind for instruction-count benchmarks | **Outdated name**: the project is now `gungraun` (stage-00 survey; crates.io today: 0.20.1) |
| cargo-semver-checks, tokio-console as test tools | Out of scope: nothing is published (§6), tokio-console is observability |

## 7. Conflicts, pitfalls, what is left, and the developer's choices

**Conflicts and pitfalls**

- **Proptest's regressions file and the three-day rule:** none; but the file is written beside the
  test file in integration tests, and `REUSE.toml` must cover it.
- **`proptest-state-machine` re-enables proptest's `fork` and `timeout` features** (2.2).
- **`trybuild` and the fast budget** (2.6): slow group only.
- **Rule 2 and `cfg` names.** Anything gated on `cfg(loom)`, `cfg(kani)`, `cfg(fuzzing)` or
  `cfg(coverage)` needs a `check-cfg` entry in the root lint table; the table's notes say `unsafe_code`
  is not there because a crate cannot override part of the inherited table. An `unexpected_cfgs` entry
  is a configuration grant for the developer. The fuzz crate sits outside, and cargo-llvm-cov sets
  `cfg(coverage)` (a README note: "Rust 1.80+ warns ... add a `lints` table"), which warns *only if
  our code uses* the cfg: it need not.
- **The `.hegel/` directory, `tests/snapshots/`, `*.proptest-regressions`, `target/criterion`:** each
  needs a `.gitignore` or a `REUSE.toml` decision.
- **Abort on panic and tests** (2.11): the test profile unwinds.
- **Pure crates cannot read a corpus** (2.8).
- **Fakes shared by two crates need a crate of their own** (section 5, item 5).

**Left to later stages**

- Stage 2 (toolkit): the model-test harness, the controllable clock port, the fake backend and its
  contract suite, the fuzz recipe and the corpus layout, the benchmark harness. Time budgets for
  fuzz targets, the number of cases per profile, the nextest `props` profile.
- The runtime stage: whether a `sync` facade for shuttle is worth it (3.1).
- Stage 14 onward: turmoil, if a protocol crate has its own I/O loop (3.2).
- Stage 17: `assert_cmd`, `trycmd`/`snapbox`.
- Stage 6 and 12: the Qt tests, in the other survey.

**Choices that are the developer's**

1. Approve each dev-dependency of 1.5, one at a time (rule 3), and the tools in `mise.toml`.
2. proptest now and Hegel at 1.0, or Hegel now (3.4).
3. `unexpected_cfgs` entries in the root lint table, if loom, shuttle-by-cfg or Kani are ever used.
4. Whether `fuzz/` stays outside the workspace (no `NCSA`, a second deny run) or joins it (add `NCSA`).
5. Where fakes live (item 5 of section 5).
6. The nextest `props` profile and `PROPTEST_CASES` values.
7. Whether to run mutation testing on the pure crates only, scheduled, and whether to publish its
   result anywhere.

**Unmeasured, to measure on a build before `docs/TESTING.md` is trusted**

- cargo-fuzz and `libfuzzer-sys` on the dated nightly on macOS arm64: the fuzz run, the replay, the
  time per target, the second `cargo deny` run.
- cargo-llvm-cov with the workspace's CXX-Qt crates excluded, and with the nextest `slow` profile's
  abort tests under `--continuous-mode`; with `harness = false`.
- cargo-mutants with nextest, with and without `build.warnings="deny"`, on `zganda-domain`.
- Kani on one pure function, and Miri on anything, if ever.
- nextest's `[profile.x.env]` for `PROPTEST_CASES`.
- `shuttle-tokio` against `zganda-engine`'s real use of Tokio.
- Hegel's state machines, and Hegel's and proptest's shrinks on the same claim.
- `cargo audit` / RustSec for loom, shuttle, hegeltest, insta, proptest (not run today).

## 8. Sources (read 2026-12-09)

- crates.io API for every crate in 2.1: `https://crates.io/api/v1/crates/<name>`.
- `https://raw.githubusercontent.com/tokio-rs/loom/master/README.md`
- `https://raw.githubusercontent.com/awslabs/shuttle/main/README.md` and `.../wrappers/README.md`
- `https://raw.githubusercontent.com/tokio-rs/turmoil/main/README.md`
- `https://raw.githubusercontent.com/madsim-rs/madsim/main/README.md`
- `https://raw.githubusercontent.com/s2-streamstore/mad-turmoil/main/README.md`
- `https://raw.githubusercontent.com/hegeldev/hegel/main/frontends/rust/README.md` and
  `https://hegel.dev/compatibility`
- `https://raw.githubusercontent.com/model-checking/kani/main/docs/src/install-guide.md` and
  `https://github.com/model-checking/kani/releases/tag/kani-0.67.0` (assets)
- `https://raw.githubusercontent.com/sourcefrog/cargo-mutants/main/book/src/nextest.md` and
  `.../workspaces.md`
- `https://raw.githubusercontent.com/taiki-e/cargo-llvm-cov/main/README.md`
- `https://rust-fuzz.github.io/book/cargo-fuzz/setup.html`
- Local: `~/.cargo/registry/src` (unsafe counts; `hegeltest-0.54.3`, `hegeltest-c-0.53.3`),
  `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/lib/rustlib/src/rust/library/std/src/lib.rs`
  (`assert_matches`), the repository's `Cargo.toml`, `clippy.toml`, `crates/domain/clippy.toml`,
  `.config/nextest.toml`, `deny.toml`, `.cargo/config.toml`.
- Scratch builds: `/private/tmp/claude-501/s/713062087652/scratchpad/stage1/testing-rust/{tt,conc}`;
  probes `testing-*` under `.../scratchpad/test-deps/`.
