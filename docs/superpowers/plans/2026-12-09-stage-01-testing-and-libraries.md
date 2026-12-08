# Stage 1: Testing method and foundational libraries — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Put every test tool that has code to test in stage 0's crates on the real build, each
shown by one real test or one run of its plain command and each check seen to fail on a planted
violation, then write `docs/TESTING.md`'s measured parts and `docs/DEPENDENCIES.md`, so that the
developer can approve both.

**Architecture:** No crate is added to the workspace. Test tools join the manifests of the crates
they test as development dependencies (`zganda-domain`, `zganda-app`, `zganda-runtime`,
`zganda-shell`); the command-line tools and a dated nightly are pinned in `mise.toml`; the fuzz
crate sits in `fuzz/`, outside the workspace, with its own lock file, lint table and `cargo deny`
configuration. Every other library decided in stage 1 waits for its first user, and
`docs/DEPENDENCIES.md` says what that user owes.

**Tech Stack:** Rust 1.100.1 (stable) and one dated nightly (fuzzing only), cargo-nextest,
proptest, proptest-state-machine, insta, trybuild, tempfile, libtest-mimic, shuttle, criterion,
gungraun with Valgrind (Linux), cargo-fuzz with libfuzzer-sys, cargo-llvm-cov, cargo-mutants, Qt
Quick Test 6.12, mise, just.

**Spec:** `docs/superpowers/specs/2026-12-09-stage-01-testing-and-libraries-design.md` (approved
2026-12-09). Context: `ARCHITECTURE.md`; the umbrella
`docs/superpowers/specs/2026-12-07-umbrella-v2-design.md` §4 (rules) and §6.1; the nine strategy
files linked from `AGENTS.md`; the research in `docs/superpowers/research/stage-01/`, above all
`testing-rust.md` §2 and §4 and `testing-qml-and-core.md` §2 and §10.

## How to work this plan

- **Branch.** `stage-01-testing-and-libraries`, which already holds the stage's design commits.
  This plan is committed on it before Task 1. Nothing is pushed until Task 19 asks.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters, a body saying
  why, signed with `git commit -S`, files staged by name, the body ending with exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind (no `Co-Authored-By`, no session line).
- **Questions.** Whatever this plan sends to the developer goes through the question tool, one
  question at a time, each with its context and, for a choice, every option with its measured
  facts and the recommendation first. Nothing is decided on their behalf.
- **Stops.** A task stops and asks the developer when: a lint, a `cargo deny` check or
  `multiple_crate_versions` fails on something the task cannot reshape (report the rule, the code
  or dependency path, why reshaping fails and the narrowest grant); a crate outside the approved
  list below is needed; a strategy file's rule is contradicted by a build. Never add an `allow`,
  `expect`, ignore file or allowlist, and never weaken a lint (rule 2).
- **Host rules.** No global change to the Mac: nothing written to `~/.config/mise`, no `sudo`, no
  `brew install`. `sudo` is allowed inside the OrbStack machine `zganda-linux` only. Never touch
  the OrbStack machine `divbast-podman`. Temporary files go in the session's scratchpad or in
  `build/`. Use `zganda-linux` only for what can differ on Linux.
- **Commands.** Cargo runs as `mise exec -- cargo …` from the repository root; recipes as
  `mise exec -- just <recipe>`. **The whole gate** is `fish -c 'just ci'`, whose `workflows`
  recipe gets its token through the developer's fish wrapper while rbw is unlocked; when it is
  locked, run every recipe of `ci` but `workflows` in `ci`'s order, then
  `test -z "$(git status --porcelain)"`, and say in the ledger that `workflows` was not run.
  Never print or export a token.
- **Planted violations** are made in the working tree, run, recorded, and reverted before the
  task commits; no commit holds one. Each is recorded in `docs/TESTING.md`'s verification log
  (created in Task 1): date, machine, command, what was seen.
- **Documents** are British English, wrapped by hand at 100 columns (table rows excepted). The
  living documents (`docs/*.md`, `ARCHITECTURE.md`, the umbrella) state current thinking, with no
  "changed" or "previously" notes; reasons go in commit messages. The SPEC, this PLAN and the
  research reports are not edited after this plan's first commit, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent.

## Global Constraints

- **Approved crates, and no others** (each approved one by one by the developer on 2026-12-09),
  each added at the version current then, subject to the three-day minimum publish age:
  `proptest` (1.12 judged), `proptest-state-machine` (0.9), `insta` (1.49), `trybuild` (1.0),
  `tempfile` (3), `libtest-mimic` (0.8), `shuttle` (0.9), `criterion` (0.8), `gungraun` (0.20,
  Linux), `libfuzzer-sys` (0.4, in `fuzz/` only, which brings `arbitrary` with it). All are
  development dependencies; none enters a `[dependencies]` table. A crate shared by two of our
  crates is written once in the root `[workspace.dependencies]` and referenced with
  `.workspace = true`.
- **Approved tools,** pinned in `mise.toml`, the one place a tool version is written: a dated
  nightly Rust toolchain (fuzzing only, never in `just ci`), `cargo-fuzz` (0.13), `cargo-llvm-cov`
  (0.9), `cargo-mutants` (27). Valgrind in `zganda-linux` only.
- **Not added in this stage:** Tokio, `rusqlite`, `rustls`, `serde`, `tracing` or any other library
  of the strategy files; `turmoil`, `shuttle`'s Tokio wrapper, Tokio's paused clock,
  `QAbstractItemModelTester` (they wait for the code they test); any recipe, any workflow, any
  nextest profile, the corpus and its replay (stage 2's).
- **Gate:** `just ci` passes on the host at every commit. The fast group keeps stage 0's limits:
  5 s per test (`slow-timeout = { period = "5s", terminate-after = 1 }`), 2 minutes per run.
  Slow: `trybuild` cases and the Qt Quick Test trials, in targets named `slow`.
- **Test names** are sentences of behaviour; unit tests in `#[cfg(test)] mod tests`, properties in
  `mod props`, model tests in `mod models` (`docs/TESTING.md` rule 12). No case count and no seed
  in source (rule 3).
- **Licences and REUSE:** every licence a new crate brings is added to `deny.toml`'s allow list
  with the crates that need it, and its text to `LICENSES/` if `reuse lint` needs it, without
  asking. Every new file that cannot hold a comment is covered by `REUSE.toml`.
- **Profiles:** `[profile.dev]` and `[profile.release]` keep `panic = "abort"`; test and bench
  builds unwind, which `proptest`, `trybuild` and `libtest-mimic` rely on.

## Review Focus

1. **A Qt Quick Test listing that fails or finds nothing.** If `zganda-test-qml -functions` cannot
   start (Breeze missing, a QML file that does not compile), a harness that lists zero trials
   passes silently. Expected: one failing trial that names the failure. Pinned by a test in
   Task 7.
2. **Bytes that are not UTF-8, or empty, reaching `fuzz_one`.** Expected: no panic; the function
   returns. Pinned by a unit test in Task 10.
3. **A schedule test that passes because the real `std` types ran.** If the switch of Task 15 does
   not reach the code under test, `shuttle` checks nothing. Expected: the planted ordering bug of
   Task 15 fails the test; it is run before the task commits.
4. **A local failing run that writes a file:** `*.snap.new`, a `proptest-regressions` file, a
   `wip/` stderr of `trybuild`. Expected: never committed by accident; `just ci`'s clean-worktree
   check fails on it. Checked once in Task 4 by running `git status --porcelain` after the planted
   snapshot change.
5. **The fuzz crate's lint table drifting from the workspace's.** Expected: identical rule for rule.
   Pinned by a comparison command in Task 10, recorded in `docs/TESTING.md` for whoever edits
   either table.

---

## File structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `Cargo.toml` | `[workspace.dependencies]` for shared development dependencies | 2 |
| `crates/domain/src/lib.rs` | `Display` for `PlaceholderCount`; `fuzz_one`; `mod props` | 2, 10 |
| `crates/domain/benches/parse.rs` | `criterion` benchmark of `PlaceholderCount::parse` | 8 |
| `crates/domain/benches/parse_instructions.rs` | `gungraun` instruction count of the same | 12 |
| `crates/app/src/lib.rs` | `mod models` (model test), snapshot test in `mod tests` | 3, 4 |
| `crates/app/src/snapshots/*.snap` | The reviewed snapshot | 4 |
| `crates/app/tests/slow.rs`, `crates/app/tests/ui/*` | The compile-fail case | 6 |
| `crates/runtime/src/lib.rs`, `crates/runtime/tests/slow.rs` | `tempfile` in place of hand-made temporary directories | 5 |
| `crates/runtime/src/sync.rs` | The one module that names threads and channels | 15 |
| `crates/shell/tests/slow.rs` | `libtest-mimic` harness: one trial per QML test function | 7 |
| `fuzz/` | `Cargo.toml` (own workspace, lint table), `Cargo.lock`, `deny.toml`, `fuzz_targets/placeholder_count.rs` | 10 |
| `mise.toml` | Nightly, `cargo-fuzz`, `cargo-llvm-cov`, `cargo-mutants` | 9 |
| `renovate.json` | Only if the nightly's date needs a rule to move (Task 9) | 9 |
| `REUSE.toml`, `deny.toml`, `LICENSES/`, `.gitignore` | Coverage of new files and licences; the fuzzer's output directories | as needed |
| `docs/TESTING.md` | Commands, reproduction, counts, sanitisers, tools tried and waiting, verification log | 1, 16 |
| `docs/DEPENDENCIES.md` | Criteria, register, pitfalls, shell libraries, how to record | 17 |
| `docs/PLATFORMS.md`, `docs/REGISTER.md`, `docs/ANALYZER-CONFIG.md` | Linux-only `gungraun`; the QML strength gap; any grant given | 12, 16 |

---

### Task 1: Baseline, and Renovate's first run

**Files:**
- Modify: `docs/TESTING.md` (append a `## Verification log` section with its table header)

**Interfaces:**
- Produces: the verification log table, columns `Date | Machine | Command | What was seen`, which
  every later task fills; the baseline figures Task 16 compares against.

- [ ] **Step 1: Read Renovate's first run.** `gh issue view 2` (the Dependency Dashboard) and
  `gh pr list --author app/renovate --state all --limit 50`. Note, for `docs/DEPENDENCIES.md`
  (Task 17), any pending or failed update that touches Rust, nextest, cargo-deny or a crate this
  stage adds. Expected: a short list in the ledger; nothing is changed.
- [ ] **Step 2: Measure the fast group before the tools.** On the host: `just _kde-current`, then
  three warm runs of `mise exec -- cargo nextest run --locked --workspace` with
  `/usr/bin/time -p`. Record the median wall time and nextest's test count.
- [ ] **Step 3: Measure the clean test build.** `mise exec -- cargo clean`, then
  `/usr/bin/time -p mise exec -- just build`. Record the wall time.
- [ ] **Step 4: Write the log section** in `docs/TESTING.md`: one paragraph (what each row
  proves, machine named in full as in `docs/ANALYZER-CONFIG.md`) and the two baseline rows.
- [ ] **Step 5: Commit.** `git add docs/TESTING.md`; subject
  `docs: measure the fast group before the test tools arrive`.

### Task 2: A property of the placeholder parser (`proptest`)

**Files:**
- Modify: `Cargo.toml` (add `[workspace.dependencies] proptest = "<current>"`)
- Modify: `crates/domain/Cargo.toml` (`[dev-dependencies] proptest.workspace = true`)
- Modify: `crates/domain/src/lib.rs`
- Modify: `REUSE.toml` (annotation for `**/proptest-regressions/*.txt` and
  `**/*.proptest-regressions`, GPL-3.0-only, as `Cargo.lock` is)

**Interfaces:**
- Produces: `impl core::fmt::Display for PlaceholderCount` (writes the count in decimal), used by
  Tasks 8, 10 and 12.

- [ ] **Step 1: Write the failing property** in a new `#[cfg(test)] mod props` in
  `crates/domain/src/lib.rs`:

  ```rust
  proptest! {
      #[test]
      fn printing_then_parsing_gives_the_same_count(
          count in any::<u32>().prop_map(PlaceholderCount),
      ) {
          prop_assert_eq!(PlaceholderCount::parse(&count.to_string()), Ok(count));
      }
  }
  ```

- [ ] **Step 2: Run it.** `mise exec -- cargo nextest run -p zganda-domain`. Expected: FAIL to
  compile, `PlaceholderCount` does not implement `Display`.
- [ ] **Step 3: Implement `Display` for `PlaceholderCount`**, decimal, with a doc comment.
- [ ] **Step 4: Run it.** Same command. Expected: PASS, 2 tests.
- [ ] **Step 5: Planted wrong law.** Change the assertion to parse `format!("{count}0")`; run.
  Expected: FAIL with a minimal failing input, and a new file
  `crates/domain/proptest-regressions/lib.txt` with a `cc` line. Run again: expected FAIL at once
  from the saved case (the output says it is replaying a persisted seed). Record both runs in the
  log; restore the law and delete the file.
- [ ] **Step 6: Gate.** `mise exec -- just lint test deny reuse`. Expected: PASS. If
  `multiple_crate_versions` or `cargo deny` fails, stop (How to work this plan, Stops).
- [ ] **Step 7: Commit.** Subject `domain: test the placeholder parser by a property`.

### Task 3: A model test of `update` (`proptest-state-machine`)

**Files:**
- Modify: `Cargo.toml` (`[workspace.dependencies] proptest-state-machine = "<current>"`)
- Modify: `crates/app/Cargo.toml` (`[dev-dependencies]` `proptest` and `proptest-state-machine`,
  both `.workspace = true`)
- Modify: `crates/app/src/lib.rs` (new `#[cfg(test)] mod models`)

**Interfaces:**
- Consumes: `zganda_app::{Event, Effect, Model, ViewModel, update, view, PLACEHOLDER_PAYLOAD}`.

- [ ] **Step 1: Write the model test.** Its three parts (`docs/TESTING.md` rule 4):
  - the reference: `ViewModel` itself, built by a function `fn expected(view: ViewModel, event:
    &Event) -> ViewModel` that states the table in the plainest form (a press changes nothing
    shown; `ServiceAnswered(n)` sets `service_answer`; `HelperAnswered(n)` sets `helper_bytes` and
    clears `helper_error`; `HelperFailed(m)` sets `helper_error`);
  - the steps: `Event`, generated by `prop_oneof![Just(Event::Pressed),
    any::<u32>().prop_map(Event::ServiceAnswered), any::<u64>().prop_map(Event::HelperAnswered),
    "[a-z ]{0,12}".prop_map(Event::HelperFailed)]`;
  - one invariant in `check_invariants(state, ref_state)`: `view(state) == *ref_state`.

  In `StateMachineTest::apply(state, ref_state, transition)` the effects are asserted too: a press
  asks for `[Effect::AskService, Effect::AskHelper(PLACEHOLDER_PAYLOAD.to_vec())]`, every other
  event for none. Parameter names are the traits' own (`state`, `ref_state`, `transition`), or
  `renamed_function_params` fires. The test:

  ```rust
  prop_state_machine! {
      #[test]
      fn update_agrees_with_the_table_after_every_event(sequential 1..30 => CoreUnderTest);
  }
  ```

- [ ] **Step 2: Run it.** `mise exec -- cargo nextest run -p zganda-app`. Expected: PASS.
- [ ] **Step 3: Planted defect.** Delete `model.helper_error = None;` from `update`'s
  `HelperAnswered` arm; run. Expected: FAIL, shrunk to a short sequence such as
  `[HelperFailed(""), HelperAnswered(0)]`. Record; restore; delete any saved regression file.
- [ ] **Step 4: Gate.** `mise exec -- just lint test deny`. Expected: PASS (same stop rule).
- [ ] **Step 5: Commit.** Subject `app: check update against a reference over generated events`.

### Task 4: A reviewed snapshot of the view (`insta`)

**Files:**
- Modify: `crates/app/Cargo.toml` (`insta` with `default-features = false`; add a feature back
  only if the snapshot test cannot be written without it, and say which and why in the ledger)
- Modify: `crates/app/src/lib.rs` (`mod tests`)
- Create: `crates/app/src/snapshots/zganda_app__tests__the_view_after_a_press_and_both_answers_reads_as_reviewed.snap`
- Modify: `REUSE.toml` (`**/snapshots/*.snap`, GPL-3.0-only)

- [ ] **Step 1: Write the test** in `mod tests`, with a helper `fn shown(view: &ViewModel) ->
  String` that writes one line per field (`service answer: 42`, `helper bytes: 6`,
  `helper error: none`; text written for the test, not a serialised value, rule 8):

  ```rust
  #[test]
  fn the_view_after_a_press_and_both_answers_reads_as_reviewed() {
      let mut model = Model::default();
      for event in [Event::Pressed, Event::ServiceAnswered(42), Event::HelperAnswered(6)] {
          let _: Vec<Effect> = update(&mut model, event);
      }
      insta::assert_snapshot!(shown(&view(&model)));
  }
  ```

- [ ] **Step 2: Run it.** `mise exec -- cargo nextest run -p zganda-app`. Expected: FAIL (no
  snapshot), and a `.snap.new` beside where the snapshot will be.
- [ ] **Step 3: Accept it by hand:** read the `.snap.new`, rename it to `.snap`. Run again.
  Expected: PASS.
- [ ] **Step 4: Planted change.** Feed `ServiceAnswered(43)`; run with `CI=true` set. Expected:
  FAIL with a diff, and no file written (`git status --porcelain` shows nothing new). Run again
  without `CI`: expected FAIL and a `.snap.new`, which `git status --porcelain` shows (Review Focus
  4). Record both; restore; delete the `.snap.new`.
- [ ] **Step 5: Gate.** `mise exec -- just reuse lint test deny`. Expected: PASS.
- [ ] **Step 6: Commit.** Subject `app: keep the placeholder view as a reviewed snapshot`.

### Task 5: Temporary directories (`tempfile`)

**Files:**
- Modify: `Cargo.toml` (`[workspace.dependencies] tempfile`, since Task 7 uses it too)
- Modify: `crates/runtime/Cargo.toml` (`[dev-dependencies] tempfile.workspace = true`)
- Modify: `crates/runtime/src/lib.rs` (`mod tests`: remove `temp_dir`)
- Modify: `crates/runtime/tests/slow.rs` (remove `temp_dir`)

- [ ] **Step 1: Replace each hand-made directory** with `tempfile::TempDir` (`tempfile::Builder`
  with a `zganda-runtime-` prefix), dropped at the end of the test, so that a failed assertion no
  longer leaves a directory behind and no `remove_dir_all` is written. Behaviour of every test is
  unchanged.
- [ ] **Step 2: Run.** `mise exec -- cargo nextest run -p zganda-runtime` and
  `mise exec -- just test-slow`. Expected: PASS, the same test names and counts as before.
- [ ] **Step 3: Gate and commit.** `mise exec -- just lint deny`. Subject
  `runtime: let tempfile own the tests' directories`.

### Task 6: A compile-fail case (`trybuild`)

**Files:**
- Modify: `crates/app/Cargo.toml` (`[dev-dependencies] trybuild`; `[[test]] name = "slow"` with a
  comment that it is slow because each case runs Cargo)
- Create: `crates/app/tests/slow.rs`
- Create: `crates/app/tests/ui/model_fields_are_private.rs` (licence header, then a `main` that
  reads `zganda_app::Model::default().service_answer`)
- Create: `crates/app/tests/ui/model_fields_are_private.stderr`
- Modify: `REUSE.toml` (`**/tests/ui/*.stderr`)

- [ ] **Step 1: Write the test:**

  ```rust
  #[cfg(test)]
  mod tests {
      /// A shell sees the view model only: the model's fields cannot be named outside the core.
      #[test]
      fn a_shell_cannot_read_the_model() {
          trybuild::TestCases::new().compile_fail("tests/ui/model_fields_are_private.rs");
      }
  }
  ```

- [ ] **Step 2: Run.** `mise exec -- cargo nextest run -p zganda-app --profile slow`. Expected:
  FAIL, with `wip/model_fields_are_private.stderr` written (error E0616, private field).
- [ ] **Step 3: Accept:** read it, move it to `tests/ui/`, delete `wip/`. Run. Expected: PASS;
  record the case's time.
- [ ] **Step 4: Planted violation.** Make `service_answer` `pub`; run. Expected: FAIL, "expected
  compile failure" or equivalent. Record; restore.
- [ ] **Step 5: Check the groups:** `mise exec -- cargo nextest list --workspace` does not show
  `a_shell_cannot_read_the_model`; `--profile slow` does.
- [ ] **Step 6: Gate and commit.** `mise exec -- just reuse lint test deny`. Subject
  `app: prove at compile time that a shell cannot read the model`.

### Task 7: One nextest result per QML test function (`libtest-mimic`)

**Files:**
- Modify: `crates/shell/Cargo.toml` (`[dev-dependencies] libtest-mimic`, `tempfile`; the `slow`
  target gains `harness = false`)
- Modify: `crates/shell/tests/slow.rs` (rewritten as a `libtest-mimic` harness)

**Interfaces:**
- Consumes: the binaries `zganda-test-qml`, `zganda-test-startup` and `zganda` (through
  `CARGO_BIN_EXE_*`), as today.
- Produces: trial names `qml::<file stem>::<TestCase name>::<function>` (for example
  `qml::tst_window::Window::test_a_press_shows_both_answers`) and, unchanged in name,
  `the_engine_has_no_network`, `refuses_to_start_without_breeze`, `stops_without_its_helper`.

- [ ] **Step 1: Measure what Qt Quick Test prints.** From `crates/shell`, with
  `QT_QPA_PLATFORM=offscreen`: `zganda-test-qml -functions -input tests/qml/tst_window.qml`, and
  one function run `zganda-test-qml -input tests/qml/tst_window.qml
  Window::test_a_press_shows_both_answers`. Record the exact output, the stream it is on, and the
  times (research `testing-qml-and-core.md` §10, item 4).
- [ ] **Step 2: Write the harness.** `fn main() -> ExitCode` builds `libtest_mimic::Arguments`
  from the command line and returns `libtest_mimic::run(&arguments, trials).exit_code()`. Trials:
  - for each `tests/qml/tst_*.qml` but `tst_network.qml`, found at run time, each function that
    `-functions` lists becomes a trial that runs `zganda-test-qml -input <file> <Case>::<function>`
    off screen and passes when the program exits 0; its failure message holds both streams;
  - `tst_network.qml` stays one trial, `the_engine_has_no_network`, run whole under the listener
    as today, because its functions share the port it watches;
  - `refuses_to_start_without_breeze` and `stops_without_its_helper` keep their behaviour, the
    latter with `tempfile` in place of its hand-made directory.

  When nextest runs one test (`--exact` with a name of the `qml::` form), the harness builds that
  one trial from the name and does not start Qt to list. Trial bodies return
  `Result<(), libtest_mimic::Failed>` and report through `?` and `Failed::from`; this target is
  not built with `cfg(test)`, so `unwrap` would fire `unwrap_used`.
- [ ] **Step 3: Write the listing failure as a trial (Review Focus 1).** When `-functions` exits
  non-zero or lists no function for a file, the harness adds one trial
  `qml::<file stem>::listing` that fails with both streams. Check it: rename `TestCase`'s `name`
  in a scratch copy of `tst_window.qml` to break the file's QML; run the slow profile for the
  shell; expected: `qml::tst_window::listing` FAILS. Restore.
- [ ] **Step 4: Run.** `mise exec -- just test-slow`. Expected: PASS; nextest lists
  `qml::tst_window::Window::test_a_press_shows_both_answers` and the three named trials; total
  count recorded.
- [ ] **Step 5: Planted QML failure.** Change the expected service answer in
  `tst_window.qml`'s test to 43; run the shell's slow tests. Expected: exactly that trial FAILS,
  and its message names the QML file, line and function (research §10, item 10). Record; restore.
- [ ] **Step 6: Gate and commit.** `mise exec -- just fmt-check lint test deny`. Subject
  `shell: report each Qt Quick test function as its own result`.

### Task 8: A benchmark (`criterion`)

**Files:**
- Modify: `crates/domain/Cargo.toml` (`criterion` with `default-features = false`, adding back
  only what `cargo bench` needs, recorded; `[[bench]] name = "parse" harness = false`)
- Create: `crates/domain/benches/parse.rs` (`//!` doc, `criterion_group!`, `criterion_main!`; one
  benchmark `parse_a_ten_digit_count` over `PlaceholderCount::parse("4294967295")`, its input
  through `std::hint::black_box`)

- [ ] **Step 1: Write it, and run its plain command:**
  `mise exec -- cargo bench -p zganda-domain --bench parse`. Expected: a time per call reported;
  record it with the machine.
- [ ] **Step 2: See where nextest puts it:** `mise exec -- cargo nextest list --workspace`.
  Record whether the bench target is listed in the fast group and, if so, its time there.
- [ ] **Step 3: Gate.** `mise exec -- just build lint test deny`. Expected: PASS; record the
  crates the lock gained. Same stop rule for duplicates and advisories.
- [ ] **Step 4: Commit.** Subject `domain: benchmark the placeholder parser with criterion`.

### Task 9: The tools and the nightly

**Files:**
- Modify: `mise.toml`
- Modify: `renovate.json` (only if Step 3 needs it)

- [ ] **Step 1: Read how mise pins a second Rust toolchain** beside the stable one (mise's `rust`
  backend documentation, current), and how a run selects it (`cargo +<toolchain>` or
  `mise exec rust@<toolchain> --`). Record the source read.
- [ ] **Step 2: Pin them.** In `mise.toml`, each with a one-line comment of what it is for: the
  nightly dated three or more days ago, minimal profile; `cargo-fuzz`; `cargo-llvm-cov`;
  `cargo-mutants`, each from the backend mise's registry names for it (`mise registry`), at its
  current release. The stable toolchain stays the default for every recipe. Then `mise install`.
  Expected: `cargo fuzz --version`, `cargo llvm-cov --version`, `cargo mutants --version` print
  the pinned versions; `mise exec -- rustc --version` still prints 1.100.1.
- [ ] **Step 3: Renovate and the nightly's date.** Find whether a datasource of Renovate's moves
  a dated nightly in `mise.toml` (its mise manager and `rust` versioning documentation). If none
  does, leave `renovate.json` unchanged and put the finding on the checkpoint list (Task 14). If a
  custom regex manager can, write it, and check it with the repository's Renovate validation as
  `.github/workflows/renovate.yml` runs it.
- [ ] **Step 4: What `cargo-llvm-cov` needs.** It wants `llvm-tools` matching rustc's LLVM. Ask the
  developer (question tool) between: adding the `llvm-tools` component to the pinned stable
  toolchain (measure its download size first; CI then fetches it too), and pointing
  `LLVM_COV`/`LLVM_PROFDATA` at a matching LLVM per machine (Homebrew's 23.1.7 against rustc's
  23.1.5 on the host; none in `zganda-linux`). Apply the answer.
- [ ] **Step 5: Gate and commit.** The whole gate (How to work this plan, Commands). Subject
  `build: pin the fuzzer, coverage and mutation tools and a nightly`.

### Task 10: The fuzz crate

**Files:**
- Modify: `crates/domain/src/lib.rs` (`pub fn fuzz_one(bytes: &[u8])` and two unit tests)
- Create: `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/deny.toml`,
  `fuzz/fuzz_targets/placeholder_count.rs`
- Modify: `REUSE.toml` (`fuzz/Cargo.lock`), `.gitignore` (`fuzz/target/`, `fuzz/corpus/`,
  `fuzz/artifacts/`, `fuzz/coverage/`, each with why: the corpus is kept from stage 2)

**Interfaces:**
- Produces: `zganda_domain::fuzz_one(bytes: &[u8])`: reads the bytes as UTF-8 and, when they are,
  parses them; when the parse succeeds, asserts with a message that printing and parsing again
  gives the same count. Never panics otherwise.

- [ ] **Step 1: Write the unit tests** in `mod tests`:
  `fuzz_one_accepts_bytes_that_are_not_text` (`fuzz_one(&[0xff, 0xfe])`, `fuzz_one(b"")`) and
  `fuzz_one_checks_a_count_it_can_read` (`fuzz_one(b"42")`). Run. Expected: FAIL to compile.
- [ ] **Step 2: Implement `fuzz_one`**, with a doc comment saying a fuzz target and the corpus
  replay call it. Run. Expected: PASS.
- [ ] **Step 3: Write the crate.** `fuzz/Cargo.toml`: package `zganda-fuzz`, the workspace's
  `edition`, `rust-version`, `license`, `publish = false`, a `description`;
  `[package.metadata] cargo-fuzz = true`; an empty `[workspace]` table; dependencies
  `libfuzzer-sys` and `zganda-domain = { path = "../crates/domain" }`; one `[[bin]]`
  `placeholder_count` with `test = false`, `doc = false`, `bench = false`; and `[lints.rust]`,
  `[lints.clippy]`, `[lints.cargo]` copied entry for entry from the root's `[workspace.lints.*]`,
  with a comment that the two are kept alike by hand. The target calls `zganda_domain::fuzz_one`.
  `fuzz/deny.toml` is the root's policy with `NCSA` added for `libfuzzer-sys`, and no crate
  edges.
- [ ] **Step 4: Compare the lint tables (Review Focus 5).** A one-off `python3 -I` script in the
  scratchpad loads both files with `tomllib` and compares `workspace.lints` with `lints`.
  Expected: equal. Record the command in the ledger for Task 16, which writes it into
  `docs/TESTING.md`.
- [ ] **Step 5: Build under the lints:** `mise exec -- cargo +<nightly> fuzz build
  placeholder_count` with `RUSTFLAGS` unchanged and `--config 'build.warnings="deny"'` passed the
  way cargo-fuzz allows (read its `--help`), and the same with
  `mise exec -- cargo +<nightly> clippy --manifest-path fuzz/Cargo.toml`. Expected: clean. If the
  output of `fuzz_target!` trips a lint, stop for this item only: record lint, line and the
  narrowest exclusion for the checkpoint (Task 14), and go on with Step 6.
- [ ] **Step 6: Run it.** `mise exec -- cargo +<nightly> fuzz run placeholder_count --
  -max_total_time=60`. Expected: no crash; record executions per second and the sanitiser in use.
- [ ] **Step 7: Planted panic.** In `fuzz_one`, panic when the bytes start with `b"zg!"`; run with
  `-max_total_time=600`. Expected: a crash file in `fuzz/artifacts/placeholder_count/`, found in a
  time you record. Restore; delete the artifact.
- [ ] **Step 8: Check its dependencies:** `mise exec -- cargo deny --manifest-path
  fuzz/Cargo.toml --config fuzz/deny.toml check`. Expected: PASS.
- [ ] **Step 9: Gate and commit.** `mise exec -- just reuse fmt-check lint test deny`, and
  `mise exec -- cargo fmt --manifest-path fuzz/Cargo.toml --check`. Subject
  `fuzz: add a fuzz target for the placeholder parser`.

### Task 11: Coverage and mutation, measured

**Files:** none committed but the log rows, which Task 16 writes.

- [ ] **Step 1: Coverage.** `mise exec -- cargo llvm-cov nextest --locked --workspace --exclude
  zganda-shell --exclude zganda-shim --exclude zganda-test-abort`. Expected: a report; record the
  totals per crate and the time. Record whether the crates that link Qt can be measured and what
  stops them.
- [ ] **Step 2: Mutation.** `mise exec -- cargo mutants --test-tool=nextest --package
  zganda-domain --package zganda-kit --package zganda-app`, with `build.warnings` unset (the
  repository's everyday setting). Expected: a summary of caught, missed, unviable and timed-out
  mutants; record it and the duration. Read every missed mutant and list it for Task 16.
- [ ] **Step 3: Planted weak test.** Remove the `Empty` assertion from
  `parse_reads_a_number_and_names_what_is_wrong`; run the mutation run on `zganda-domain`.
  Expected: a mutant of `text.is_empty()` reported missed. Record; restore.
- [ ] **Step 4: Clean up:** `git status --porcelain` is empty (`mutants.out/` is under `target/`
  or deleted).

### Task 12: Instruction counts on Linux (`gungraun`)

**Files:**
- Modify: `crates/domain/Cargo.toml` (`gungraun`, as a Linux-only development dependency if it
  does not build on macOS; `[[bench]] name = "parse_instructions" harness = false`)
- Create: `crates/domain/benches/parse_instructions.rs` (one `library_benchmark` of the same
  call as Task 8; when it can build only on Linux, the file says so and compiles to an empty
  `main` elsewhere, gated by `cfg(target_os = "linux")`)
- Modify: `docs/PLATFORMS.md` (Valgrind in `zganda-linux`; `gungraun` runs on Linux only), and
  `mise.toml` if a runner program must be pinned

- [ ] **Step 1: Install Valgrind** in `zganda-linux` (`sudo apt-get install -y valgrind`), and
  record its version.
- [ ] **Step 2: Find what `gungraun` needs** besides the library (its documentation): whether a
  `gungraun-runner` program of the exact same version must be installed, and how. If it must,
  pin it in `mise.toml` for Linux only (mise's per-tool `os` setting), and note for the
  checkpoint how the two versions are kept alike when Renovate moves one.
- [ ] **Step 3: Run it in `~/zganda`** through a login shell:
  `mise exec -- cargo bench -p zganda-domain --bench parse_instructions`. Expected: an
  instruction count; record it.
- [ ] **Step 4: Gate on both.** Host: `mise exec -- just build lint test deny`.
  `zganda-linux`: `just build lint`. Expected: PASS on both.
- [ ] **Step 5: Commit.** Subject `domain: count the parser's instructions under Valgrind`.

### Task 13: Measure the switch for `shuttle`

**Files:** none committed; measured in a scratch copy of the workspace, not the branch.

The runtime's core thread uses `std::thread::Builder` and `std::sync::mpsc::channel`. A schedule
test needs them replaced by `shuttle::thread` and `shuttle::sync::mpsc` in the test build. Measure
three switches on a copy of `crates/runtime` with a `src/sync.rs` that re-exports one or the
other, and Task 15's test:

- [ ] **Step 1: `cfg(shuttle)`.** Needs `unexpected_cfgs = { level = "warn", check-cfg =
  ["cfg(shuttle)"] }` in the root lint table, and a run with `RUSTFLAGS="--cfg shuttle"`, which
  rebuilds everything and is not reached by `just test` unless the recipe changes. Record: lint
  output without the entry, the extra build time, how the fast group would reach it.
- [ ] **Step 2: A cargo feature `shuttle` on `zganda-runtime`.** Record: how `just test` would
  enable it (`--features`, or a development dependency on the crate itself), what that does to
  the other tests of the crate (a test that starts a real thread outside `shuttle::check_*`
  fails) and to the shell and command line, which build the same crate, and `docs/TESTING.md`
  rule 13's objection.
- [ ] **Step 3: `cfg(test)`.** The library's own unit-test build takes `shuttle`'s types;
  `tests/slow.rs` and every other crate take `std`'s. Record which existing unit tests must then
  run inside `shuttle::check_random` (today `only_a_changed_view_model_is_sent` starts the real
  thread), and that no lint entry, recipe or flag is needed.
- [ ] **Step 4: Record** each switch's build, lint output and fast-group time in the ledger, for
  the checkpoint.

### Task 14: Checkpoint with the developer

**Files:** none.

Ask, one question at a time through the question tool, each with its measured facts:

- [ ] **Step 1: The switch for `shuttle`** (Task 13): the three options with their costs; the
  recommendation first, with its reason.
- [ ] **Step 2: `fuzz_target!` and the lints** (Task 10, Step 5), only if a lint fired: the lint,
  the line, and the narrowest exclusion.
- [ ] **Step 3: The nightly's pin** (Task 9, Step 3), only if Renovate cannot move it: the
  options found (a regex manager, moving it by hand with the stable toolchain's update, a
  scheduled check), with the recommendation.
- [ ] **Step 4: `gungraun`'s runner** (Task 12, Step 2), only if it needs a pin kept alike by hand.
- [ ] **Step 5: Report, without a question:** the grants given during Tasks 2 to 12, the
  budgets measured so far, and anything else of spec §13 the builds met. Record every answer in
  the ledger and, for a grant, in `docs/ANALYZER-CONFIG.md` (Task 16).

### Task 15: A schedule test of the core's thread (`shuttle`)

**Files:**
- Modify: `crates/runtime/Cargo.toml` (`[dev-dependencies] shuttle`; whatever the chosen switch
  needs)
- Create: `crates/runtime/src/sync.rs`
- Modify: `crates/runtime/src/lib.rs`
- Modify: the root `Cargo.toml` lint table only if the developer chose `cfg(shuttle)`, with the
  reason beside the entry

**Interfaces:**
- Produces: `crate::sync::{mpsc, thread}`: `std`'s in every build but the test build the
  developer chose, `shuttle`'s there. `lib.rs` names threads and channels only through it.

- [ ] **Step 1: Write the test** (in `mod tests`, or where the chosen switch puts it):

  ```rust
  /// Whatever order the two threads run in, `stop` returns only after every queued event has
  /// been handled, and the front end sees each change once, in order.
  #[test]
  fn stop_delivers_every_queued_event_under_any_schedule() {
      shuttle::check_random(
          || {
              let helper = std::env::current_exe().unwrap();
              let (changes, views) = shuttle::sync::mpsc::channel();
              let handle = RuntimeHandle::start(helper, Box::new(move |view| {
                  changes.send(view.service_answer).unwrap();
              }))
              .unwrap();
              for answer in 1..=3 {
                  handle.send(Event::ServiceAnswered(answer));
              }
              handle.stop();
              let seen: Vec<Option<u32>> = views.try_iter().collect();
              assert_eq!(seen, vec![Some(1), Some(2), Some(3)]);
          },
          1000,
      );
  }
  ```

  The iteration count is the one place a count is written in source; if the developer's switch
  allows the environment to set it, read it there instead (rule 3).
- [ ] **Step 2: Run.** Expected: FAIL to compile or FAIL at run time (`shuttle` panics: the
  runtime still uses `std`'s threads).
- [ ] **Step 3: Write `src/sync.rs`** and route `lib.rs` through it, with the switch chosen at the
  checkpoint; move any unit test that the switch puts under `shuttle` into `check_random`.
  Run. Expected: PASS, under 5 s.
- [ ] **Step 4: Planted ordering bug (Review Focus 3).** In `RuntimeHandle::stop`, join the
  thread before dropping the sender. Run. Expected: FAIL, `shuttle` reporting a deadlock and the
  schedule that reproduces it. Record; restore.
- [ ] **Step 5: Gate.** The whole gate, and `mise exec -- just test-slow`. Expected: PASS; the
  shell and command line still run real threads.
- [ ] **Step 6: Commit.** Subject `runtime: check the core's thread under every schedule`.

### Task 16: `docs/TESTING.md` from the builds

**Files:**
- Modify: `docs/TESTING.md`, `docs/ANALYZER-CONFIG.md`, `docs/REGISTER.md`

- [ ] **Step 1: Measure the after-figures:** the fast group (three warm runs, median) and the
  clean build, as in Task 1; compare with stage 0's limits (5 s per test, 2 minutes per run).
- [ ] **Step 2: Extend `docs/TESTING.md`** with what the builds showed, in place, as current
  practice (no history), each part short:
  - **Running each tool:** the plain command per tool, as run in Tasks 2 to 15, for stage 2 to wrap;
  - **A failing property:** where the `cc` line is saved (the `proptest-regressions/` directory
    beside a library's sources, a `.proptest-regressions` file beside an integration test), that
    it is committed, how a run replays it, how `PROPTEST_CASES` and `PROPTEST_RNG_SEED` set a
    run, and the default count;
  - **A snapshot:** how a new or changed one is accepted by hand and read in review;
  - **A compile-fail case:** how its `.stderr` is accepted, and that a toolchain update may move
    the compiler's wording;
  - **The fuzzer:** the nightly, the sanitiser it runs with, the lint-table comparison command
    (Task 10, Step 4), the dependency check;
  - **Coverage and mutation:** the crates measured, those left out and why, the missed mutants
    read (Task 11);
  - **Tools tried and tools waiting:** the table of spec §5.2 with each tool's status, and the
    four that wait with what they wait for;
  - **Verification log:** every row from Tasks 1 to 15, and the after-figures.
- [ ] **Step 3: `docs/ANALYZER-CONFIG.md`:** every grant the developer gave in this stage, with
  its reason, where the file keeps grants; the fuzz crate's copy of the lint table in "The files".
- [ ] **Step 4: `docs/REGISTER.md`:** the accepted gap that no free tool measures QML coverage or
  plants mutations in QML, so the strength of QML tests is not measured (spec §9).
- [ ] **Step 5: Commit.** Subject `docs: record how each test tool runs and what it showed`.

### Task 17: `docs/DEPENDENCIES.md`

**Files:**
- Create: `docs/DEPENDENCIES.md`
- Modify: `AGENTS.md` (one line under "Where things are": the file and what it holds)

- [ ] **Step 1: Gather** from the research reports and the strategy files: for every library
  decided in stage 1 (the nine areas), the version judged and its date, the crates that may depend
  on it, the features to enable, and spec §7's row of what its first user adds and the planted
  violation. Read each test tool's documentation for what it claims on Windows (spec §9) and
  record it.
- [ ] **Step 2: Write the page** with the five parts of spec §5.3, in this order: the criteria;
  the register, one table per area, columns `Library | Version judged | May be used by | Features
  | Status | Its first user adds`, where Status is "in the lock" for the tools of Tasks 2 to 15
  and "at first use" for the rest; the pitfalls of spec §13, items 4 to 6, and any the builds
  met; the shell's Qt modules and KDE libraries (from `crates/shell/build.rs` and
  `kde/pins.toml`), each with its purpose; how a later stage records what it adopts. It links to
  the strategy files and repeats none of their rules.
- [ ] **Step 3: Check** every relative link in the new page by opening its target, and the
  wrapping at 100 columns.
- [ ] **Step 4: Commit.** Subject `docs: record every library decided and what its first user owes`.

### Task 18: The strategy files' examples, compiled

**Files:**
- Modify: any of the nine strategy files whose example a build contradicts, only after the
  developer has answered.

- [ ] **Step 1: Build each code example** of the nine files in a scratch workspace in the
  scratchpad, with the root `Cargo.toml` lint table and the root `clippy.toml` (the pure crates'
  copy for an example that belongs in a pure crate), `--config 'build.warnings="deny"'`, adding
  only the declarations an example leaves out. Expected: each compiles clean; record the command.
- [ ] **Step 2: For each example or rule a build contradicts,** ask the developer (question tool)
  with the build's output and the proposed rewrite; rewrite in place as answered.
- [ ] **Step 3: Commit** if anything changed. Subject
  `docs: correct the strategy examples a build rejected`.

### Task 19: Close the stage

**Files:**
- Modify: `docs/TESTING.md` (the closing rows of the verification log)

- [ ] **Step 1: Host gate:** the whole gate, with `workflows` included (ask the developer to
  unlock rbw if it is locked). Expected: PASS, worktree clean.
- [ ] **Step 2: Slow group, one run:** `mise exec -- just test-slow`. Expected: PASS in one run;
  after any failure, fix and run the whole group again.
- [ ] **Step 3: Linux:** in `zganda-linux`, `~/zganda`, through a login shell: pull the branch,
  run every recipe of `ci` but `workflows`, then `just test-slow`, then Task 12's bench. Expected:
  PASS.
- [ ] **Step 4: Evidence:** each tool of spec §5.2's first table has its command and output in
  the log; each planted violation of spec §10 item 2 and 3 has its row, all on this branch; the
  budgets of spec §10 are recorded. Commit the closing rows: subject
  `docs: record the evidence that closes the testing stage`.
- [ ] **Step 5: Approval:** ask the developer (question tool), one question each, to approve
  `docs/TESTING.md` and then `docs/DEPENDENCIES.md`. Apply what they ask, commit, and repeat Step 1.
- [ ] **Step 6: Ask whether to push** (rule 12). Nothing is pushed or merged without that answer.
  The pull request body is brief and says what the change does: no stage, plan, spec, task or AI
  line.
