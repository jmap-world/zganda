# Testing

How zganda's tests are written. `ARCHITECTURE.md` §17 lists each guarantee and its evidence; this
says how that evidence is made. `cargo-nextest` runs everything, in two groups: the fast group
runs in `just ci`; the slow group runs at a stage's end and on request.

## Kinds of test

Choose the kind from the claim, then use its tool.

| A pass means | Tool | Group |
| --- | --- | --- |
| This input gives this output | `#[test]` | fast |
| The core, given this model and event, asks for these effects | a table of `update` calls, each effect resolved by hand and its event fed back | fast |
| A law held for many generated inputs | `proptest` | fast; many more cases in slow |
| After every step of a generated sequence, the system agreed with a simple reference | `proptest-state-machine` | fast; many more cases in slow |
| It held at every one of a listed set of points | a loop over a list the code itself provides | fast |
| The output is what a person reviewed | `insta`, file snapshots | fast |
| No bytes make a parser panic, hang or exhaust memory | `cargo-fuzz`; the saved corpus is replayed as plain tests | on request; replay is fast |
| This code does not compile | `trybuild` | slow |
| No order of threads breaks it | `shuttle` | fast; many more schedules in slow |
| It survives a network that drops, delays and partitions | `turmoil` | fast |
| A list model keeps Qt's model contract | `QAbstractItemModelTester`, from Rust | fast |
| The interface behaves | Qt Quick Test, off screen, one result per test function through `libtest-mimic` | slow |
| This operation costs this much | `criterion`; `gungraun` instruction counts on Linux | slow |

## Rules

1. **Use the weakest kind that carries the claim.** A parser has examples first, a property when
   it has a law, a fuzz target when it reads untrusted bytes.
2. **A generator builds a value through the constructor the program uses,** so a shrunk value is
   still valid. No generator is derived from a type's fields.
3. **No case count and no seed in source.** The environment sets them, so the slow group can run
   many more. A property that failed keeps its saved case, committed, and the shrunk input also
   becomes an example test named for what it found.
4. **A model test has three small parts:** a reference (a map or a list), a closed `enum` of
   steps, and one invariant. The system under test is the real code behind a fake port.
5. **Time is a value, randomness is an argument, the disk is a temporary directory.** Engine
   tests run on Tokio's paused clock. No test sleeps or reads the machine's clock.
6. **A fake is allowed only at a port the architecture names,** and one contract suite runs
   against both the fake and the real thing. No mocking library, and no test asserts that a
   function was called.
7. **A test asserts what can be observed:** the model after the events, the effects returned, the
   rows in the store, the bytes on the wire.
8. **A snapshot is a file, changed by a person and read in review.** CI never writes one. A
   snapshot shows text written for the test, not a serialised domain value.
9. **Every parser of untrusted bytes has a `fuzz_one(bytes)` function beside it.** The fuzz crate
   lives outside the workspace, on its own dated nightly toolchain, under a copy of the
   workspace's lints. A crash becomes a corpus file, and the corpus is replayed on the stable
   toolchain in the fast group.
10. **The crates that own threads take their synchronisation types from one module,** which a
    test build replaces with `shuttle`'s. A protocol crate's connection code runs on `turmoil`'s
    network in tests.
11. **An interface test asserts properties, geometry, focus, signals, model rows and accessible
    names.** Rendered images are not compared; a single pixel is read only where a colour is the
    behaviour.
12. **A test is named for the behaviour, as a sentence:** `outbox_sends_each_message_once`. Unit
    tests sit in `#[cfg(test)] mod tests` beside the code; each crate has one integration test
    binary, and `tests/slow.rs` for its slow tests. Properties are in a module named `props`,
    models in `models`.
13. **A helper that several crates' tests share is a crate of its own,** which nothing shipped
    depends on.
14. **A flaky test is a defect.** A pass on retry is reported as a failure. The fix removes the
    dependence on time, order or the machine; it is never a longer timeout.
15. **Test and benchmark builds unwind; the program aborts on panic.** A test of the abort runs
    the real program as a child process.
16. **Coverage and mutation are measurements, never gates.** `cargo-llvm-cov` shows what no test
    reaches and `cargo-mutants` shows what tests reach but do not check. No percentage is a
    threshold. A mutant that survives in a pure crate is read by a person.

## Shape

```rust
#[cfg(test)]
mod props {
    use proptest::prelude::*;

    use super::EmailAddress;

    /// Text the grammar accepts, built from the pieces it allows.
    fn address_text() -> impl Strategy<Value = String> {
        ("[a-z0-9]{1,12}", "[a-z]{1,10}")
            .prop_map(|(local, domain)| format!("{local}@{domain}.example"))
    }

    proptest! {
        #[test]
        fn printing_then_parsing_gives_the_same_address(text in address_text()) {
            let address = EmailAddress::parse(&text).unwrap();
            prop_assert_eq!(&address, &EmailAddress::parse(&address.to_string()).unwrap());
        }
    }
}
```

## Not used

`quickcheck`: its shrinking belongs to the type and can build a value no constructor accepts.
Hegel: in beta, with breaking releases about weekly. Mocking libraries and HTTP mock servers: a
fake at a port and recorded exchanges do the work. `expect-test`: what it writes fails the lints.
Golden images: rendering differs by platform, font and style. `loom` waits for a lock-free
structure of our own, Kani for a small numeric invariant with real risk, Miri for hand-written
`unsafe` outside generated bridge code.

## Verification log

One row per measurement and per planted violation, in the form `docs/ANALYZER-CONFIG.md` uses. The
machine is the macOS host, Mac17,7, macOS 26.7.3, Apple M5 Max, unless the row names the Linux
machine `zganda-linux` (`docs/PLATFORMS.md`), where Valgrind runs. The first two rows are the
baseline taken before any test tool was added: the first shows what the fast group costs when
nothing needs building, the second what a build from an empty `target/` costs. Later rows are
compared with them, so that a tool which makes the fast group or the build much slower shows
as a change from these figures.

| Date | Machine | Command | What was seen |
| --- | --- | --- | --- |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace`, three runs after `just _kde-current` passed, timed with `/usr/bin/time -p` | 18 tests run, 18 passed, 0 skipped; wall time 5.08 s (the first run, which compiled the test binaries), 0.32 s, 0.31 s; median 0.32 s; nextest's own summary 0.06 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo clean`, then `/usr/bin/time -p mise exec -- just build` | Removed 44089 files, 4.1 GiB; build finished in 28.70 s, wall time 29.02 s (user 211.90 s, sys 35.39 s) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted wrong law in `crates/domain/src/lib.rs`: the property parses `format!("{count}0")` instead of the printed count; `mise exec -- cargo nextest run -p zganda-domain` | Failed with minimal failing input `count = PlaceholderCount(1)` (left `Ok(PlaceholderCount(10))`, right `Ok(PlaceholderCount(1))`); `crates/domain/proptest-regressions/lib.txt` was written with one `cc` line, shown by `git status --porcelain` as untracked |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | same planted law, same command, second run | Failed again at once with the same minimal input and `successes: 0`: the saved case ran before any new case. The law was restored and the file deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in `crates/app/src/lib.rs`: `model.helper_error = None;` removed from `update`'s `HelperAnswered` arm; `mise exec -- cargo nextest run -p zganda-app` | `models::update_agrees_with_the_table_after_every_event` failed on the invariant `view(state) == *ref_state` (left `helper_error: Some("")`, right `None`), shrunk to the transitions `[HelperFailed(""), HelperAnswered(0)]` from the empty view; `crates/app/proptest-regressions/lib.txt` was written with one `cc` line. The line was restored and the file deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted change in `crates/app/src/lib.rs`: the snapshot test feeds `ServiceAnswered(43)` instead of `42`; `CI=true mise exec -- cargo nextest run -p zganda-app` | `tests::the_view_after_a_press_and_both_answers_reads_as_reviewed` failed with a diff (`-service answer: 42`, `+service answer: 43`); no `.snap.new` was written, and `git status --porcelain -uall` showed nothing new |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | same planted change, same command with `CI` unset | Failed with the same diff, and `crates/app/src/snapshots/…reads_as_reviewed.snap.new` was written; `git status --porcelain -uall` showed it as untracked (plain `--porcelain` shows only the untracked directory when none of its files is tracked). The line was restored and the file deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run -p zganda-app --profile slow`, with the case's `.stderr` accepted | `tests::a_shell_cannot_read_the_model` passed in 0.24 s (the first run, which built the case's crate, took 2.3 s overall); the first run before acceptance failed and wrote `crates/app/wip/model_fields_are_private.stderr` (error E0616, private field), which `git status --porcelain -uall` did not show, as `wip/` carries its own `.gitignore` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted change in `crates/app/src/lib.rs`: `service_answer` of `Model` made `pub`; `mise exec -- cargo nextest run -p zganda-app --profile slow` | `tests::a_shell_cannot_read_the_model` failed with "Expected test case to fail to compile, but it succeeded."; `mise exec -- cargo nextest list --workspace` does not list the case and `--profile slow` does. The field was made private again and `wip/` deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | from `crates/shell`, `QT_QPA_PLATFORM=offscreen`: `zganda-test-qml -functions -input tests/qml/tst_window.qml`, then `zganda-test-qml -input tests/qml/tst_window.qml Window::test_a_press_shows_both_answers`, then the whole file, each timed with `/usr/bin/time -p` | `-functions` exited 0 and printed one line, `Window::test_a_press_shows_both_answers()`, on stderr, nothing on stdout, in 0.22 s; `tst_network.qml` lists `Network::test_an_image_item_is_refused()` and `Network::test_rich_text_with_an_image_is_rendered()`. The one function ran in 0.28 s, exit 0, its report on stdout (`PASS` for `initTestCase`, the function and `cleanupTestCase`, `Totals: 3 passed`); the whole file 0.24 s. An unknown name (`Window::test_none`) exits non-zero with `Could not find the following test functions` on stderr |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted QML error in `crates/shell/tests/qml/tst_window.qml`: `TestCase`'s `name:` written `nam:`; `mise exec -- cargo nextest run -p zganda-shell --profile slow` | `-functions` exited non-zero; the run listed `qml::tst_window::listing` in place of the file's functions, and it FAILED (twice, with the retry) with both streams, among them `tst_window.qml:15,5: Cannot assign to non-existent property "nam"`; the other three tests passed. The line was restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted change in `crates/shell/tests/qml/tst_window.qml`: the expected service answer made `Service answered 43`; `mise exec -- cargo nextest run -p zganda-shell --profile slow` | Only `qml::tst_window::Window::test_a_press_shows_both_answers` FAILED, after its 10 s wait, with `FAIL!  : zganda::Window::test_a_press_shows_both_answers() property text`, `Actual (): Service answered 42`, `Expected (): Service answered 43` and `Loc: [.../crates/shell/tests/qml/tst_window.qml(33)]`. The line was restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- just test-slow`, the shell's slow target on `libtest-mimic` | 13 tests run, 13 passed; the shell's four: `qml::tst_window::Window::test_a_press_shows_both_answers` 0.33 s, `the_engine_has_no_network` 2.02 s, `refuses_to_start_without_breeze` 0.08 s, `stops_without_its_helper` 0.12 s; nextest's summary 2.02 s, wall time 10.69 s with the builds. The harness lists in 0.09 s (`--list --format terse`, one `-functions` start), and `--list --format terse --ignored` in 0.00 s, starting nothing |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted empty QML directory: `crates/shell/tests/qml/tst_window.qml` moved out, leaving only `tst_network.qml`; `mise exec -- cargo nextest run -p zganda-shell --profile slow`, before and after the harness built a test for every `qml::` name | Before: the list showed `qml::listing`, and nextest reported it PASS, because `--exact qml::listing` built no test and the harness exited 0 after running none (`--exact qml::tst_window` likewise: 0 tests, exit 0). After: `qml::listing` FAILED, with the retry, with `…/crates/shell/tests/qml holds no tst_*.qml file to list`; `--exact qml::tst_window` and `--exact qml::tst_window::test_x` fail with `… is not the name of a QML test: expected qml::<file stem>::<TestCase name>::<function>`, exit 101. The file was moved back; `just test-slow` 13 of 13 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo bench -p zganda-domain --bench parse` | `parse_a_ten_digit_count` took 5.84 ns per call (confidence interval 5.80 ns to 5.89 ns, 100 samples, 769 million iterations; the first run, 5.87 ns to 6.18 ns); the first build of the bench's dependencies took 20.8 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest list --workspace`, with the bench target `parse` declared `harness = false` | The bench target is not listed in the fast group (nor in `slow`): nextest lists only test targets, so the bench never runs in `just test` and has no time there |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo +nightly-2026-12-05 fuzz run placeholder_count -- -max_total_time=60` | No crash: 98,640,573 runs in 61 s, 1,617,058 executions per second at the end, coverage 100 edges, 44 corpus inputs, 575 MB resident. Sanitiser: AddressSanitizer, cargo-fuzz's default (`-Zsanitizer=address` in `cargo fuzz build -v`), with SanitizerCoverage's inline 8-bit counters and compare tracing |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted panic in `fuzz_one`: `assert!(!bytes.starts_with(b"zg!"), "planted")`; same command with `-max_total_time=600`, from an empty corpus | Not found: 899,924,818 runs in 601 s, about 1.5 million per second, coverage 102 edges. The three-byte comparison compiles to one call of `bcmp`, which leaves libFuzzer no per-byte hint; on macOS no interceptor appears to report `bcmp` to it (inferred, not confirmed), so the fuzzer must guess all three bytes at once |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted panic in `fuzz_one` written byte by byte: `assert!(!matches!(bytes, [b'z', b'g', b'!', ..]), "planted")`; same command with `-max_total_time=600`, from an empty corpus | Found after about 14,700 runs, 0.89 s of wall time with the build: "deadly signal", the panic message `planted`, and `fuzz/artifacts/placeholder_count/crash-5f1a…` holding `zg!\0f!`. The code was restored and `fuzz/artifacts/` and `fuzz/corpus/` deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `CARGO_BUILD_WARNINGS=deny mise exec -- cargo +nightly-2026-12-05 fuzz build placeholder_count` (cargo-fuzz has no `--config`; the variable is `build.warnings`), and `mise exec -- cargo clippy --locked --manifest-path fuzz/Cargo.toml --config 'build.warnings="deny"'` | Both clean, with `fuzz_target!`'s expansion under the copied lint table. A planted unused binding failed the fuzz build with "warnings are denied by `build.warnings` configuration"; a planted `todo!()` drew `clippy::todo`, which only the copied table turns on. Clippy runs on the stable toolchain: the pinned nightly's minimal profile has no Clippy |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo deny --manifest-path fuzz/Cargo.toml --config fuzz/deny.toml --locked check` | `advisories ok, bans ok, licenses ok, sources ok`, exit 0. With `NCSA` taken out of the allow list, `licenses FAILED` on libfuzzer-sys's `(MIT OR Apache-2.0) AND NCSA` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `python3 -I compare_lints.py Cargo.toml fuzz/Cargo.toml`, a script that loads both files with `tomllib` and compares `workspace.lints` with `lints` entry by entry | `equal`, exit 0: cargo 1 entry, rust 34, clippy 102 in each. With `todo` set to `allow` in a copy of the fuzz table: `differs: clippy.todo: root='warn' fuzz='allow'`, exit 1 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- cargo llvm-cov nextest --locked --workspace --exclude zganda-shell --exclude zganda-shim --exclude zganda-test-abort` | 21 tests passed; wall time 2.72 s with the build warm. Line coverage per crate: app 98.32%, backend 100%, cli 69.51%, domain 100%, engine 100%, kit 100%, render 66.67%, runtime 68.36%, store 100%; total 80.36% of lines, 78.21% of regions, 67.50% of functions; no branch data (stable Rust reports none). `zganda-shell`, `zganda-shim` and `zganda-test-abort` are excluded by the command and were not measured: the first two link Qt and their tests start whole programs, and the abort tests end their own process; measuring a Qt-linked crate was not tried |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- cargo mutants --test-tool=nextest --package zganda-domain --package zganda-kit --package zganda-app --output target/`, with `build.warnings` unset (`.cargo/config.toml` sets none and `CARGO_BUILD_WARNINGS` was empty, so no override was needed) | 6 mutants found: 2 caught, 1 missed, 3 unviable, 0 timed out; 100 s wall time (baseline 9 s build, 0 s test; test timeout auto-set to 20 s). Missed: `crates/domain/src/lib.rs:57:5: replace fuzz_one with ()`: the tests give it only inputs that satisfy the law it checks, so a body that checks nothing behaves the same on them. Unviable: `update` as `vec![Default::default()]`, `view` as `Default::default()`, and `PlaceholderCount::parse` as `Ok(Default::default())`, because the types have no `Default` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted weak test, two tries in `crates/domain/src/lib.rs`; `mise exec -- cargo mutants --test-tool=nextest --package zganda-domain --output target/` | First try: the `Empty` assertion removed from `parse_reads_a_number_and_names_what_is_wrong`; no mutant of `text.is_empty()` was generated, because cargo-mutants replaces function bodies and operators, not method calls, so the run showed nothing (1 caught, 1 missed, 1 unviable). Second try: the caught mutant `Display::fmt` of `PlaceholderCount` replaced with `Ok(Default::default())` (line 43) is caught by two tests, `props::printing_then_parsing_gives_the_same_count` and `tests::fuzz_one_checks_a_count_it_can_read`; with the property's assertion and the `fuzz_one(b"42")` call taken out, the run reported 2 missed (that mutant and `fuzz_one` at line 57), 1 unviable, in 61 s. Restored with `git checkout`, the run caught the `fmt` mutant again (1 caught, 1 missed, 1 unviable, 59 s) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just lint` with the instruction-count benchmark in `crates/domain/benches/` | Failed: `clippy::disallowed_methods` on `std::env::args` ("a pure crate reads no environment", the pure crate's `clippy.toml`), twice, at the `main!(library_benchmark_groups = parse)` line: gungraun's `main!` writes a `main` that reads the arguments. The benchmarks moved to `zganda-bench`, which has no `clippy.toml` of its own; there the same file is clean |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `sudo apt-get install -y valgrind`; `valgrind --version` | `valgrind-3.26.0` (package `1:3.26.0-0ubuntu1`, arm64) |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions`, twice, with `gungraun-runner` 0.20.1 from `mise.toml` | `parse_a_ten_digit_count`: 149 instructions, 161 L1 hits, 0 LL hits, 5 RAM hits, 166 reads and writes, 336 estimated cycles; the second run identical (`No change`). Build 8.0 s, the run 0.15 s |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | planted: the same command with `CARGO_PROFILE_BENCH_STRIP=symbols`, the release profile's setting, in place of the bench profile's `strip = "none"` | Every count 0 (`-100.000%` against the saved 149), and still `Gungraun result: Ok`: Callgrind finds the benchmark function by its symbol, and a stripped binary has none. Without the bench profile the count is silently wrong |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run -p zganda-runtime --lib`, with `tests::stop_delivers_every_queued_event_under_any_schedule` written and `shuttle` 0.9.11 added, before `crate::sync` existed | The new test FAILED: the core's thread was still `std`'s, and the first `send` on the test's `shuttle` channel panicked with `ExecutionState::try_with failed with error: NotSet`, printing a failing schedule and seed; the other five passed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | same command, with `lib.rs` taking its threads and channels from `crate::sync` (`sync_shuttle.rs` in the unit-test build) and `tests::only_a_changed_view_model_is_sent` inside `shuttle::check_random` | 6 tests run, 6 passed; the schedule test, 1000 random schedules, 0.038 s; `only_a_changed_view_model_is_sent`, 100 schedules, 0.010 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted ordering bug in `crates/runtime/src/lib.rs`: `RuntimeHandle::stop` joins the thread before it drops the sender; `mise exec -- cargo nextest run -p zganda-runtime --lib --no-fail-fast` | Both thread tests FAILED, with the retry, each with `deadlock! blocked tasks: [main-thread (task main-thread(0)), zganda-core (task zganda-core(1))]`, the failing schedule and the seed; 4 passed, 2 failed, 0.43 s wall time. The order was restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just build-release`, then `nm -U` on `target/release/zganda-render` and on the `parse` bench binary | The release program keeps 1 defined symbol (stripped, as before); the bench binary 2605, `PlaceholderCount::parse` among them: `[profile.bench]` does not reach the release profile |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo bench --locked -p zganda-bench --bench parse`, the criterion benchmark from its new crate | 5.51 ns per call (confidence interval 5.49 ns to 5.53 ns, 100 samples, 788 million iterations) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted: `zganda-bench` taken out of `zganda-domain`'s wrappers in `deny.toml`; `mise exec -- cargo deny --locked check bans` | `bans FAILED`: `crate 'zganda-domain = 0.0.0' is explicitly banned`, `direct parent 'zganda-bench = 0.0.0' … was not marked as a wrapper`, through the development dependency. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `renovate --platform=local --dry-run=lookup` in the pinned image `renovate:45.15.3@sha256:f4c70585…`, over a scratch copy with `gungraun` and `gungraun-runner` set back to 0.19.4 | Both updates to 0.20.1 land on the one branch `renovate/gungraun`: the cargo manager's `gungraun` and the mise manager's `cargo:gungraun-runner` (whose package name is `gungraun-runner`, so the rule matches package names, not dependency names). `renovate-config-validator --strict` and `check-managers.js` pass on `renovate.json` |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `mise exec -- just build lint`, with `zganda-bench` in place and no exclusion | `build` passed; `lint` failed, exit 101, on one warning in `crates/bench/benches/parse_instructions/groups.rs:13`, the `#[library_benchmark]` line: `clippy::significant_drop_tightening`, "temporary `__lock` is currently being dropped at the end of its contained scope", from gungraun's generated perf-mode batch. The macOS host's `just ci` passed on the same files: there the guard is a stub without `Drop` |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | the same, with `#![cfg_attr(target_os = "linux", expect(clippy::significant_drop_tightening, reason = …))]` at the head of `groups.rs`, the bench files touched first | Passed, exit 0: `Checking zganda-bench`, no warning, `qmllint` clean |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just lint` with the same attribute, the bench files touched first | Passed, exit 0, no warning: the `cfg_attr` is inert on macOS, so no `unfulfilled_lint_expectations` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` with the `cfg_attr(… expect(clippy::significant_drop_tightening …))` attribute in `groups.rs` | Failed, exit 1, at `suppressions`: `crates/bench/benches/parse_instructions/groups.rs:14: suppression: expect(`. Every other recipe of `ci` passed. The exclusion moved to `zganda-bench`'s own copy of the lint table and the attribute went |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `python3 -I compare_lints.py Cargo.toml crates/bench/Cargo.toml`, the script of the fuzz table's row; the same against `crates/test-abort/Cargo.toml` and `fuzz/Cargo.toml` | Bench: exit 1, one difference, `differs: clippy.significant_drop_tightening: root=None fuzz='allow'` (the script calls every copy `fuzz`); cargo 1 entry each, rust 34 each, clippy 102 and 103. Abort test: one difference, `clippy.panic` absent from the copy. Fuzz: `equal` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` at `46eb0cb`, the bench crate under its own lint table, `workflows` included | Passed, exit 0, worktree clean; fast group 23 of 23 |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `mise exec -- just build lint` at `46eb0cb`, the bench files touched first; then `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions` | Both recipes passed, exit 0, no warning; the benchmark still counts 149 instructions (`No change`) |
