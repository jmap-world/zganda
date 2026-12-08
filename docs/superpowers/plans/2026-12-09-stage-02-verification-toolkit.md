# Stage 2: Verification toolkit — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build, on stage 1's tools, the mechanisms every later stage closes on (properties in two
groups, a fuzzing loop, a test-support crate, golden files, a generator of synthetic mail, a check
of it from outside Rust, benchmark records, coverage and mutation runs), and show each one
catching a planted defect of the kind it exists for.

**Architecture:** Two crates join the workspace, both for tests alone: `zganda-mailgen`
(`crates/mailgen`), a pure function of a seed, a mix and an index that depends on no crate of
ours, and `zganda-testkit` (`crates/testkit`), which holds what several crates' tests share (one
test per file, shared `proptest` strategies, the runner of the foreign oracle). A small C# program
in `oracle/` reads mail with MimeKit and prints JSON lines; Rust decides what "equal" means. The
rest is recipes, a nextest profile, two workflows, two Bun scripts under `tools/` and three
existing check scripts extended.

**Tech Stack:** Rust 1.100.1 and the dated nightly of `mise.toml` (fuzzing only), cargo-nextest,
proptest, insta and cargo-insta, libtest-mimic, cargo-fuzz with libFuzzer, criterion, gungraun
with Valgrind (Linux), cargo-llvm-cov, cargo-mutants, `mail-builder`, `encodify`, `rand`,
`rand_pcg`, `mailparse`, `serde` and `serde_json`, the .NET SDK 11.0.100 with C# 15 and MimeKit
5.0.0, Bun 1.4.5 with Oxlint and Oxfmt, just, mise.

**Spec:** `docs/superpowers/specs/2026-12-09-stage-02-verification-toolkit-design.md`. Context:
`ARCHITECTURE.md`; the umbrella `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md` §4
(rules) and §6.2; `docs/TESTING.md`, `docs/DEPENDENCIES.md`, `docs/ANALYZER-CONFIG.md`; the nine
strategy files linked from `AGENTS.md`; the research in `docs/superpowers/research/stage-02/`
(`fuzzing.md` §1, §4 and §6; `properties-and-golden-files.md` §1; `mail-generator.md` §1 and §6;
`foreign-parser.md` §1, §3.3 and §5; `benchmarks.md` §1 and §4.3; `coverage-and-mutation.md` §1
and §4). The developer's .NET project, whose C# settings are adopted, is
`/Users/admin/projects/jmap-world/dotNet-jmap-client-library`.

## How to work this plan

- **Branch.** `stage-02-verification-toolkit`. Task 1 commits the SPEC, the research and this plan
  before any other work. Nothing is pushed until Task 16 asks.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters, a body saying
  why, signed with `git commit -S`, files staged by name, the body ending with exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind (no `Co-Authored-By`, no session line, no generated-by line).
- **Questions.** Whatever this plan sends to the developer goes through the question tool, one
  question at a time, each with its context and, for a choice, every option with its measured
  facts and the recommendation first. Nothing is decided on their behalf.
- **Stops.** A task stops and asks the developer when: a lint, a `cargo deny` check,
  `multiple_crate_versions`, an analyser or a formatter fails on something the task cannot reshape
  (report the rule, the code or dependency path, why reshaping fails and the narrowest grant); a
  dependency outside the approved list below is needed, or a feature beyond those this plan
  names; a strategy file's or
  `docs/TESTING.md`'s rule is contradicted by a build; a measured time breaks a limit of
  `.config/nextest.toml`. Never add an `allow`, `expect`, `#pragma`, suppression attribute, ignore
  file or allowlist, and never weaken a lint (rule 2). The conflicts the SPEC foresees (§11) are
  collected with their evidence for the checkpoint (Task 15) unless one blocks the gate earlier,
  in which case it is a stop.
- **Host rules.** No global change to the Mac: nothing written to `~/.config/mise`, no `sudo`, no
  `brew install`. NuGet's package cache `~/.nuget/packages` already exists and may be used.
  `sudo` is allowed inside the OrbStack machine `zganda-linux` only; never touch
  `divbast-podman`. Temporary files go in the session's scratchpad or under `target/`.
- **The Linux machine.** Commit on the Mac, then
  `orb -m zganda-linux bash -lc 'cd ~/zganda && git fetch origin && git checkout -B
  stage-02-verification-toolkit origin/stage-02-verification-toolkit && mise exec -- just <recipe>'`
  (`origin` of that clone is the Mac's checkout; `docs/PLATFORMS.md`, The Linux machine). Use it
  for what runs only there (the fuzzer, instruction counts) and for what can differ there.
- **Commands.** Cargo runs as `mise exec -- cargo …` from the repository root; recipes as
  `mise exec -- just <recipe>`. **The whole gate** is `fish -c 'just ci'`, whose `workflows` recipe
  gets its token through the developer's fish wrapper while rbw is unlocked; when it is locked,
  run every recipe of `ci` but `workflows` in `ci`'s order, then
  `test -z "$(git status --porcelain)"`, and say in the ledger that `workflows` was not run. Never
  print or export a token.
- **Planted violations** are made in the working tree, run, recorded, and reverted before the
  task commits; no commit holds one. Each is recorded in `docs/TESTING.md`'s verification log:
  date, machine, command, what was seen. Task 16 shows each again on the branch's last commit.
- **Test groups (rule 17).** An implementing or reviewing agent runs the fast group
  (`mise exec -- just test`) and the slow tests its task touched; the whole slow group runs in
  Task 16.
- **Documents** are British English, wrapped by hand at 100 columns (table rows excepted). The
  living documents (`docs/*.md`, `ARCHITECTURE.md`, the umbrella) state current thinking, with no
  "changed" or "previously" notes; reasons go in commit messages. The SPEC, this PLAN and the
  research are not edited after Task 1's commits, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold a
  comment starts with the two SPDX lines in its own comment syntax.

## Global Constraints

- **Approved dependencies, and no others** (each approved by the developer on 2026-12-09), each at
  the version current when added, subject to the three-day minimum publish age:
  `mail-builder` (2.0.1 judged, `default-features = false`), `encodify` (1.0.3), `rand` (0.10.4,
  `default-features = false`, adding back only a feature the build names), `rand_pcg` and
  `rand_core` (0.10), all in `zganda-mailgen`'s `[dependencies]`; `mailparse` (0.19.0) in
  `zganda-mailgen`'s `[dev-dependencies]` only; `serde` (with `derive`) and `serde_json`
  (1.0.157 or later), `libtest-mimic` and `proptest` in `zganda-testkit`'s `[dependencies]`;
  `tempfile` in its `[dev-dependencies]`; `insta` in `zganda-mailgen`'s `[dev-dependencies]`;
  `cargo-insta` (the release matching the locked `insta`) as a `lazy` tool in `mise.toml`; the
  .NET SDK 11.0.100 as a `lazy` tool in `mise.toml`; in `oracle/`: MimeKit 5.0.0 and the .NET
  project's analyser packages and CSharpier at the versions that project pins
  (`Meziantou.Analyzer` 3.0.344, `Roslynator.Analyzers` 5.0.1, `SonarAnalyzer.CSharp`
  10.37.0.15768, `Microsoft.VisualStudio.Threading.Analyzers` 18.12.1,
  `Microsoft.CodeAnalysis.BannedApiAnalyzers` 5.6.0, `Nullable.Extended.Analyzer` 1.19.0,
  `CSharpier.MsBuild` 1.4.2). Every other library of the strategy files waits for its stage.
- **A crate shared by two of our crates** is written once in the root `[workspace.dependencies]`
  and referenced with `.workspace = true` (`libtest-mimic` and `insta` move there).
- **No shipped crate depends on `zganda-testkit` or `zganda-mailgen`,** which `just deny` enforces
  over normal dependencies; `zganda-mailgen` depends on no crate of ours, in its tests either.
- **Fixed values of the SPEC.** Fast group: proptest's default of 256 cases. Slow group:
  `PROPTEST_CASES` 10,000 unless the caller's environment holds another value. Fuzzing: 60 s a
  target by default, the address sanitiser by default, Linux only; `fuzz.yml` 600 s by default and
  60 s a target on a pull request that changes it. MimeKit over 20,000 messages; `mailparse` over
  a few hundred (this plan: 450); a million messages in the slow group, in memory. Generator:
  seven scripts (Latin, Latin with diacritics, Cyrillic, Arabic, Hebrew, Chinese, Japanese),
  threads up to twelve deep, one to three attachments, every address under an RFC 2606 domain,
  dates in UTC, a default mix whose mean is near 4 KB a message. `measure.yml` weekly.
- **Gate:** `just ci` passes on the host at every commit. The fast group keeps its limits: 5 s a
  test, 2 minutes a run. Test and benchmark builds unwind; `[profile.dev]` and
  `[profile.release]` keep `panic = "abort"`.
- **Test layout.** Test names are sentences of behaviour. Unit tests in `#[cfg(test)] mod tests`,
  properties in `mod props`, model tests in `mod models`. A crate's test targets are at most:
  `tests/integration.rs` (its one integration test binary, every `#[test]` inside a
  `#[cfg(test)] mod`), `tests/corpus.rs` (`harness = false`, a crate with a fuzz target only) and
  `tests/slow.rs` (the slow group). No case count and no seed in source.
- **Nothing private** in a record, a corpus, a log or a test: synthetic material only; no host
  name, serial number or absolute path in a benchmark record; `DOTNET_CLI_TELEMETRY_OPTOUT=1`
  wherever `dotnet` runs.
- **Licences and REUSE:** every licence a new crate or package brings is added to `deny.toml`'s
  allow list with the crates that need it (`0BSD` and `BSD-3-Clause` are expected), and its text
  to `LICENSES/` if `reuse lint` needs it, without asking. Every new file that cannot hold a
  comment is covered by `REUSE.toml`.

## Review Focus

1. **The oracle program missing, stale or printing nothing.** A slow test that runs a program that
   was never built, or that reads zero lines, must fail naming `just oracle`, never pass with
   nothing compared. Pinned in Task 11: `OracleError::NotBuilt` and `OracleError::Count`, each with
   a fast test.
2. **A corpus or golden file whose bytes git rewrites.** `.gitattributes` says `* text=auto
   eol=lf`, so a corpus input or a binary golden holding CRLF would change at its first commit.
   Expected: the bytes on disk after a fresh clone are the bytes written. Pinned in Task 3 (a
   `crlf` seed and `git ls-files --eol`) and Task 8 (a fresh clone passes the binary snapshots).
3. **A heavier mix changing the default's messages where it should not.** A later stage passes
   `Mix { attachment_bytes: …, ..Mix::default() }`; the headers and text of every message must stay
   those of the default mix, so its records stay comparable. Pinned by a property in Task 8.
4. **Indices at the ends of the range.** `Corpus::message(0)` (no parent can exist),
   `message(1)`, and `message(u64::MAX)` must not overflow under the debug build's overflow checks.
   Pinned by a test in Task 7 and the reply property in Task 8.
5. **A benchmark record that leaks the machine's identity.** Expected: no host name, user name,
   serial number or absolute path in a record. Pinned by a check step in Task 12.

---

## File structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `ARCHITECTURE.md`, the umbrella | §7 of the SPEC, made in place | 1 |
| `references/standards.toml` | RFC 2606, 5788, 6657, 6761 | 1 |
| `.config/nextest.toml` | The slow filter, the properties' limit, the `mutants` profile | 2, 13 |
| `justfile` | `test-slow`, `deny`, `fuzz`, `fuzz-min`, `snapshots`, `oracle`, `bench`, `coverage`, `mutation`, `ci` | 2–4, 5, 10–13 |
| `crates/testkit/` | `zganda-testkit`: `files`, `generators`, `oracle`; `tests/integration.rs`, `tests/slow.rs` | 3, 6, 11 |
| `crates/domain/tests/corpus.rs`, `crates/domain/tests/integration.rs` | The corpus replay; the domain's shared-generator property | 3, 6 |
| `crates/app/src/lib.rs` | The model test draws its counts from the shared strategy | 6 |
| `fuzz/corpus/placeholder_count/` | The hand-written seeds | 3 |
| `.github/workflows/fuzz.yml`, `measure.yml`, `slow.yml`, `ci.yml` | The new workflows; the slow and checks jobs gain the .NET SDK | 4, 10, 11, 13 |
| `crates/mailgen/` | `zganda-mailgen`: `lib.rs`, `mix.rs`, `record.rs`, `stream.rs`, `words.rs`, `body.rs`, `thread.rs`, `message.rs`; `tests/integration.rs`, `tests/slow.rs`, `tests/support/checks.rs`, `tests/snapshots/` | 7–9 |
| `oracle/` | The C# program and its adopted configuration | 10 |
| `tools/mirror.ts`, `tools/suppressions.ts`, `tools/versions.ts` | Extended checks | 4, 10, 13 |
| `tools/bench.ts`, `benchmarks/` | The benchmark record and its comparison; committed records | 12 |
| `crates/bench/benches/parse_instructions/groups.rs` | The instruction-count limit | 12 |
| `tools/measure.ts`, `.cargo/mutants.toml` | The weekly difference; what is not mutated, with reasons | 13 |
| `mise.toml`, `renovate.json` | `cargo-insta`, `dotnet`, the .NET environment; moving pins together | 5, 10, 14 |
| `deny.toml`, `deny.shipped.toml` | Crate edges and licences; the ban over normal dependencies | 3, 6–8, 11 |
| `.gitignore`, `.gitattributes`, `REUSE.toml`, `LICENSES/` | The fuzz directories; exact bytes; coverage of new files | 3–5, 8, 12 |
| `docs/TESTING.md`, `DEPENDENCIES.md`, `ANALYZER-CONFIG.md`, `STANDARDS.md`, `PLATFORMS.md`, `REGISTER.md`, `.claude/skills/opening-and-closing-stages/SKILL.md` | The records | every task's log rows; 10, 14 |

---

### Task 1: Open the stage

**Files:**
- Modify: `docs/superpowers/specs/2026-12-09-stage-02-verification-toolkit-design.md` (status
  line only)
- Modify: `ARCHITECTURE.md` (§6 table and rules, §17), the umbrella (§5 row 2, §6.2, §6.14, §10)
- Modify: `references/standards.toml`, `docs/TESTING.md` (verification log)

**Interfaces:**
- Produces: the baseline rows Task 16 compares against (fast group's time and test count).

- [ ] **Step 1: Mark the SPEC approved.** Its status line becomes `**Status:** approved on
  2026-12-09. Names of crates, files and recipes are provisional.` Nothing else in it changes.
- [ ] **Step 2: Make §7 of the SPEC.** In `ARCHITECTURE.md`: the two §6 rows and the §6 rules
  exactly as SPEC §7's table states them; §17's "Parsers are total" row adds that every saved
  input and past crash is replayed in the fast group; §17's paragraph on `docs/TESTING.md` says
  its mechanisms are built in stage 2. In the umbrella: §5 row 2's Owns cell, §6.2 replaced by
  SPEC Appendix A (without the quote markers), §6.14's clock wording and §10's .NET row, each as
  SPEC §7 states. Each is written as current design, with no "changed" note.
- [ ] **Step 3: Commit the design.** `git add` the SPEC, `docs/superpowers/research/stage-02/`,
  `ARCHITECTURE.md` and the umbrella; subject
  `docs: design stage 2 and bring the architecture in line with it`.
- [ ] **Step 4: Commit this plan.** Subject `docs: plan the verification toolkit stage`.
- [ ] **Step 5: Add the four standards.** RFC 2606, 6761 to the area that holds DNS and naming
  (or a new `naming` area if none), RFC 5788 beside the IMAP keywords, RFC 6657 beside MIME, each
  in the form the file uses; then `mise exec -- bun tools/reference.ts pin` and
  `mise exec -- just reference`. Expected: the four files exist under
  `references/ref-standards/`, `git diff` shows four entries and their sums.
- [ ] **Step 6: Measure the fast group before the stage.** On the host, after
  `mise exec -- just _kde-current`: three warm runs of `/usr/bin/time -p mise exec -- cargo
  nextest run --locked --workspace`. Record the median and nextest's test count as a log row.
- [ ] **Step 7: Gate and commit.** `mise exec -- just reuse fmt-check`; subject
  `references: add the reserved names, keywords and charset standards`.

### Task 2: Properties in two groups

**Files:**
- Modify: `.config/nextest.toml`, `justfile` (`test-slow`)

**Interfaces:**
- Produces: the slow filter `binary(slow) | test(/^(props|models)::/)`, which Tasks 6–9 rely on to
  put a `props` module of an integration test in both groups; `just test-slow`'s order, which
  Tasks 4 and 11 extend: build the binaries, (the oracle, Task 11), the slow profile, (the fuzzer
  on Linux, Task 4).

- [ ] **Step 1: See the gap.** `mise exec -- cargo nextest list --locked --workspace --profile
  slow`. Expected: no `props::` or `models::` test is listed.
- [ ] **Step 2: Widen the slow profile.** In `[profile.slow]`:
  `default-filter = "binary(slow) | test(/^(props|models)::/)"`, and one override table:

  ```toml
  [[profile.slow.overrides]]
  filter = "test(/^(props|models)::/)"
  slow-timeout = { period = "60s", terminate-after = 30 }
  ```

  The comment above the profile says what the group holds and why the properties get a longer
  limit (a large case count, not a program start).
- [ ] **Step 3: Set the count in the recipe.** `test-slow`'s nextest line becomes
  `PROPTEST_CASES="${PROPTEST_CASES:-10000}" {{gate_env}} cargo nextest run {{cargo_gate}}
  --workspace --profile slow`, so a caller's value wins (not just's `[env]` attribute, which would
  override it). The recipe's comment says so in its last line (`just --list` shows only that).
- [ ] **Step 4: See it reach them.** Step 1's command lists
  `zganda-domain props::printing_then_parsing_gives_the_same_count` and the app's `models::` test.
  `mise exec -- just test-slow` passes; record its wall time and the time of the two properties
  (`--status-level all`).
- [ ] **Step 5: Planted defect, one input in 2,000.** In `Display for PlaceholderCount`, write
  `{n}0` when `n % 2_000 == 1_999`. Run `mise exec -- just test` three times: expected PASS in most
  runs (256 cases find it about one run in eight; record each outcome). Run `mise exec -- just
  test-slow`: expected FAIL, a shrunk count, and a new `proptest-regressions/lib.txt`. Run it again:
  expected FAIL at once from the saved case. Run `PROPTEST_CASES=20 mise exec -- just test-slow`:
  expected FAIL from the saved case still. Record all; restore; delete the file.
- [ ] **Step 6: Gate.** `mise exec -- just lint test`. Expected: PASS.
- [ ] **Step 7: Commit.** Subject `test: run properties at 10,000 cases in the slow group`.

### Task 3: The test-support crate and the corpus replay

**Files:**
- Create: `crates/testkit/Cargo.toml`, `crates/testkit/src/lib.rs`, `crates/testkit/src/files.rs`,
  `crates/testkit/tests/integration.rs`
- Create: `crates/domain/tests/corpus.rs`; modify `crates/domain/Cargo.toml`
- Create: `fuzz/corpus/placeholder_count/{zero,forty-two,u32-max,u32-overflow,not-utf8,empty,crlf}`
- Create: `deny.shipped.toml`; modify `deny.toml`, `justfile` (`deny`), `Cargo.toml`
  (`[workspace.dependencies] libtest-mimic`), `crates/shell/Cargo.toml` (`.workspace = true`)
- Modify: `.gitignore` (drop `fuzz/corpus/`), `.gitattributes`, `REUSE.toml`

**Interfaces:**
- Produces (`zganda_testkit::files`), used by every parser crate from now on:

  ```rust
  pub enum Presence { Required, Optional }
  pub struct Directory<'a> {
      pub name: &'a str,        // the first part of each trial's name
      pub path: &'a Path,
      pub presence: Presence,
      pub check: fn(&[u8]),     // panics on a failure, as a fuzz target does
  }
  pub fn trials(directories: &[Directory<'_>]) -> Vec<libtest_mimic::Trial>;
  pub fn run(trials: Vec<libtest_mimic::Trial>) -> std::process::ExitCode;
  pub fn fuzz_replay(target: &str, check: fn(&[u8])) -> std::process::ExitCode;
  ```

  A trial is named `<name>::<file name>` and reads its file when it runs, not when listed. Files
  are taken in name order. A `Required` directory that is missing, unreadable or holds no file is
  one failing trial `<name>::files` naming the path and the reason; an `Optional` one that is
  missing gives no trial; an entry that is not a file is a failing trial named for it.
  `fuzz_replay` replays `fuzz/corpus/<target>/` (`Required`, name `corpus`) and
  `fuzz/regressions/<target>/` (`Optional`, name `regressions`), found from the testkit's own
  `env!("CARGO_MANIFEST_DIR")`, and parses the command line with `Arguments::from_args`.

- [ ] **Step 1: Write the failing tests** in `crates/testkit/tests/integration.rs`, inside
  `#[cfg(test)] mod tests`, each over a `tempfile::tempdir()`, run through
  `libtest_mimic::run(&Arguments { quiet: true, test_threads: Some(1), ..Arguments::default() },
  trials(..))`:

  ```rust
  fn each_file_of_a_directory_is_one_trial_named_for_it()
  // files a, b; names == ["corpus::a", "corpus::b"]; (num_passed, num_failed) == (2, 0)
  fn a_required_directory_with_no_file_is_one_failing_trial()
  // empty dir; names == ["corpus::files"]; num_failed == 1
  fn a_required_directory_that_is_missing_is_one_failing_trial()
  fn an_optional_directory_that_is_missing_gives_no_trial()          // trials(..).is_empty()
  fn a_check_that_panics_fails_the_trial_of_that_file_alone()
  // files a = b"ok", b = b"x"; check panics on a leading x; (1, 1)
  fn a_file_is_handed_over_byte_for_byte()
  // file holding b"4\r\n2\xff"; check asserts equality with those bytes; (1, 0)
  ```

- [ ] **Step 2: Run them.** `mise exec -- cargo nextest run --locked -p zganda-testkit`.
  Expected: FAIL to compile, `zganda_testkit::files` does not exist.
- [ ] **Step 3: Write the crate.** `Cargo.toml`: name `zganda-testkit`, description "What several
  crates' tests share: one test per file of a directory, shared generators, and the runner of the
  foreign mail parser.", the workspace's package keys, `[lints] workspace = true`, `[lib]
  test = false` and `bench = false` with the comment the shell's manifest uses for the same reason
  (`dead_code_pub_in_binary` on a library harness), `libtest-mimic.workspace = true` under
  `[dependencies]` with a comment that this crate's library is test code, `tempfile` under
  `[dev-dependencies]`. No `clippy.toml`: the root one applies. `lib.rs` has
  `#![forbid(unsafe_code)]` and a crate comment saying nothing shipped may depend on it. Then `files.rs` to the interface.
- [ ] **Step 4: Run them.** Same command. Expected: PASS, 6 tests.
- [ ] **Step 5: The seeds and the replay.** Write the seven seeds (`0`; `42`; `4294967295`;
  `4294967296`; the bytes `ff fe`; nothing; `4\r\n2`). `.gitattributes` gains
  `fuzz/corpus/** -text` and `fuzz/regressions/** -text` with a comment (the bytes are inputs and
  must not be normalised); `.gitignore` drops `fuzz/corpus/` and its comment line about the corpus;
  `REUSE.toml` gains an annotation for `fuzz/corpus/**` and `fuzz/regressions/**` (GPL-3.0-only;
  bytes that hold no header). `crates/domain/Cargo.toml` gains `zganda-testkit` under
  `[dev-dependencies]` and `[[test]] name = "corpus"`, `path = "tests/corpus.rs"`,
  `harness = false`, with a comment. `tests/corpus.rs` is a `main` returning
  `zganda_testkit::files::fuzz_replay("placeholder_count", zganda_domain::fuzz_one)`.
- [ ] **Step 6: See the bytes kept.** `git add fuzz/corpus` then
  `git ls-files --eol fuzz/corpus/placeholder_count/crlf`. Expected: `i/crlf` and `attr/-text`.
  `mise exec -- cargo nextest list --locked -p zganda-domain`: seven `corpus::` trials.
- [ ] **Step 7: The edges.** `deny.toml`: `{ crate = "zganda-testkit", wrappers =
  ["zganda-domain"] }` with a comment (the crates whose tests use it; Task 6 adds `zganda-app`).
  `deny.shipped.toml`: a header comment saying it is read with `--exclude-dev`, so that a crate
  named here may have no normal dependent but those listed, and one entry
  `{ crate = "zganda-testkit", wrappers = ["zganda-no-dependents"] }`. The `deny` recipe gains a
  second line, `cargo deny --locked --exclude-dev --config deny.shipped.toml check bans`, and its
  comment says why (cargo-deny cannot tell a development edge from a normal one).
- [ ] **Step 8: Planted.** (a) Empty `fuzz/corpus/placeholder_count/` in the working tree; `mise
  exec -- just test`. Expected: FAIL, `corpus::files … no file`. (b) Add `zganda-testkit` to
  `zganda-domain`'s `[dependencies]`; `mise exec -- just deny`. Expected: the first line passes,
  the second fails `crate 'zganda-testkit = 0.0.0' is explicitly banned`. Record both; restore.
- [ ] **Step 9: Gate.** `mise exec -- just lint test deny reuse fmt-check`. Expected: PASS. Record
  the fast group's time with the replay.
- [ ] **Step 10: Commit.** Subject `testkit: replay each fuzz corpus file as a test of its own`.

### Task 4: The fuzzing loop

**Files:**
- Modify: `justfile` (`fuzz`, `fuzz-min`, `test-slow`), `.gitignore` (`fuzz/found/`)
- Create: `.github/workflows/fuzz.yml`
- Modify: `tools/mirror.ts`

**Interfaces:**
- Consumes: `fuzz_replay` (Task 3).
- Produces: `just fuzz [target=all] [seconds=60] [sanitizer=address]` and `just fuzz-min
  [target=all]`, used by `test-slow`, `fuzz.yml` and Task 16; `mirror`'s table of workflows and the
  recipes each must run, which Task 13 extends.

- [ ] **Step 1: Write `fuzz`.** Start from `fuzzing.md` §4's recipe (shebang form, parameters as
  exported variables, never pasted into the script), changed thus: on macOS it exits 1 saying
  fuzzing runs on Linux and naming `zganda-linux`; it runs `mise install "rust@${toolchain}"
  cargo:cargo-fuzz` first; for each target it makes `fuzz/found/<target>/` and runs
  `cargo "+${toolchain}" fuzz run --sanitizer "$sanitizer" "$name" "fuzz/found/$name"
  "fuzz/corpus/$name" -- -max_total_time="$seconds" -rss_limit_mb=2048 -timeout=10`, so libFuzzer
  writes only into the ignored directory; no `--jobs`. It keeps going after a failing target and
  exits 1 at the end if any failed. The comment's last line stands alone.
- [ ] **Step 2: Write `fuzz-min`.** For each target: first merge what was found into the tracked
  corpus with libFuzzer's own merge, which adds only inputs that reach new coverage
  (`cargo fuzz run <target> fuzz/corpus/<target> fuzz/found/<target> -- -merge=1`), then shrink
  the tracked corpus with `cargo fuzz cmin <target> fuzz/corpus/<target>`, then print
  `git status --short fuzz/corpus` so a person reads the difference. Confirm both commands against
  the pinned cargo-fuzz's `--help`. It refuses on macOS as `fuzz` does.
- [ ] **Step 3: Refusals.** On the host: `mise exec -- just fuzz` exits 1 naming `zganda-linux`. On
  `zganda-linux`: `just fuzz nosuch` exits 2 listing the targets; `just fuzz all 6x` exits 2.
  Record.
- [ ] **Step 4: A run leaves the tree clean.** On `zganda-linux`, in a clean checkout of the
  branch: `just fuzz placeholder_count 60`. Expected: exit 0; inputs/s printed (record it);
  `git status --porcelain` empty; new files only under `fuzz/found/`. If `fuzz/Cargo.lock` changed
  (SPEC §11.7), record it for the checkpoint.
- [ ] **Step 5: Planted crash.** In `fuzz_one`, `assert!(!bytes.starts_with(b"zg!"), "planted")`.
  On `zganda-linux`: `just fuzz placeholder_count 60`. Expected: exit 1, `planted`, a
  `crash-<sha1>` in `fuzz/artifacts/placeholder_count/`; record the time to find it. Promote it:
  copy the file unchanged to `fuzz/regressions/placeholder_count/`; `just test` on Linux and on the
  host: expected FAIL `regressions::crash-<sha1> … planted`. Record; remove the assertion and the
  copied file (no commit holds a planted crash).
- [ ] **Step 6: The slow group's fuzz run.** `test-slow` ends with: on Linux `just fuzz all 60`; on
  macOS one line saying the fuzz run belongs to Linux, exit 0.
- [ ] **Step 7: The workflow.** `fuzz.yml`, after `fuzzing.md` §4's linted draft:
  `workflow_dispatch` with `target` (default `all`), `seconds` (default `600`) and `sanitizer`
  (default `address`); `pull_request` with `paths: [.github/workflows/fuzz.yml]`, which runs every
  target for 60 s; `permissions: {}` at the top, `contents: read` on the one job on
  `ubuntu-26.04-arm`; `MISE_VERSION` as the other workflows write it; inputs reach the recipe only
  through `env:`; `just fuzz "$TARGET" "$SECONDS" "$SANITIZER"`; two artifacts uploaded with
  `if: ${{ !cancelled() }}`: `fuzz/artifacts/` and `fuzz/found/`. No pull request is opened. The
  header comment says how a person promotes a crash.
- [ ] **Step 8: `mirror` learns the workflow.** Replace `slowFindings` with one table of
  `[workflow, recipes it must run]`: `slow.yml` → `test-slow`, `fuzz.yml` → `fuzz`; a missing
  workflow is a refusal, as now. Planted: delete the `just fuzz` line; `mise exec -- just mirror`.
  Expected: `.github/workflows/fuzz.yml: no step runs \`just fuzz\``. Restore.
- [ ] **Step 9: Gate.** `fish -c 'just workflows'` (actionlint, zizmor, pinact on the new file),
  `mise exec -- just mirror scripts fmt-check`. Expected: PASS.
- [ ] **Step 10: Commit.** Subject `fuzz: add a recipe and an on-request workflow for the fuzzer`.

### Task 5: Golden files

**Files:**
- Modify: `mise.toml` (`cargo-insta`), `renovate.json` (group `insta` with `cargo-insta`),
  `justfile` (`snapshots`), `.gitattributes`, `REUSE.toml`
- Modify: `Cargo.toml` (`[workspace.dependencies] insta`), `crates/app/Cargo.toml`

**Interfaces:**
- Produces: `just snapshots`; binary snapshot files `*.snap.<ext>` kept byte for byte, used by
  Task 8.

- [ ] **Step 1: Pin `cargo-insta`** at the release equal to the locked `insta`, `lazy = true`,
  `lazy_bins = ["cargo-insta"]`, from a backend with published arm64 binaries for macOS and Linux
  if one exists (else `cargo:`), with a comment. A `renovate.json` rule groups `insta` and
  `cargo-insta`, as the `gungraun` rule does, with its description.
- [ ] **Step 2: Move `insta` to the workspace.** `insta = { version = "…", default-features =
  false }` in `[workspace.dependencies]`; `zganda-app` uses `.workspace = true`.
- [ ] **Step 3: Write `snapshots`.** Runs `cargo insta test` over the workspace with nextest, both
  groups (the default and `slow` profiles), `--unreferenced=reject`, without writing a snapshot
  (`--check` or `INSTA_UPDATE=no`, whichever the pinned release offers), and fails naming each
  unreferenced file. Confirm each flag against the pinned release's `--help` and its docs in
  `references/ref-docs/`. Its comment says it runs at a stage's end and why it cannot be the
  gate's test line.
- [ ] **Step 4: Exact bytes.** `.gitattributes` gains `*.snap.* -text` with its reason;
  `REUSE.toml`'s snapshot annotation gains `**/snapshots/*.snap.*`.
- [ ] **Step 5: Planted orphan.** Copy the app's `.snap` to a new name in the same directory;
  `mise exec -- just snapshots`. Expected: FAIL naming the copy. Record; delete it. Then
  `mise exec -- just snapshots` passes.
- [ ] **Step 6: Gate and commit.** `mise exec -- just lint test reuse fmt-check`. Subject
  `test: find snapshot files no test refers to`.

### Task 6: Shared generators

**Files:**
- Create: `crates/testkit/src/generators.rs`; modify `crates/testkit/Cargo.toml`, `src/lib.rs`
- Create: `crates/domain/tests/integration.rs`; modify `crates/domain/src/lib.rs` (its `mod props`
  moves out)
- Modify: `crates/app/Cargo.toml`, `crates/app/src/lib.rs` (`mod models`), `deny.toml`

**Interfaces:**
- Produces: `zganda_testkit::generators::placeholder_count() -> impl Strategy<Value =
  zganda_domain::PlaceholderCount>`, built by `PlaceholderCount::parse` of the decimal text of any
  `u32` (rule 2), so a shrunk value is one the parser made.

- [ ] **Step 1: Write the failing property** in `crates/domain/tests/integration.rs`:

  ```rust
  #[cfg(test)]
  mod props {
      use proptest::prelude::*;
      use zganda_domain::PlaceholderCount;
      use zganda_testkit::generators::placeholder_count;

      proptest! {
          #[test]
          fn printing_then_parsing_gives_the_same_count(count in placeholder_count()) {
              prop_assert_eq!(PlaceholderCount::parse(&count.to_string()), Ok(count));
          }
      }
  }
  ```

  and delete the unit test's `mod props` from `crates/domain/src/lib.rs`.
- [ ] **Step 2: Run it.** `mise exec -- cargo nextest run --locked -p zganda-domain`. Expected:
  FAIL to compile, no `generators` module.
- [ ] **Step 3: Implement `placeholder_count`;** the testkit gains `proptest.workspace = true` and
  `zganda-domain` under `[dependencies]`. The module comment says why a crate cannot use these in
  its own unit tests (two copies of the crate in the unit-test build) and where such a property
  goes instead.
- [ ] **Step 4: The second user.** In the app's model test, draw `Event::ServiceAnswered` from
  `placeholder_count().prop_map(|count| Event::ServiceAnswered(count.0))`; the app gains the
  testkit under `[dev-dependencies]`. `deny.toml`: `zganda-domain`'s wrappers gain
  `zganda-testkit`; `zganda-testkit`'s gain `zganda-app`.
- [ ] **Step 5: Run.** `mise exec -- just test deny`. Expected: PASS;
  `cargo nextest list --locked --workspace --profile slow` lists the domain's
  `props::printing_then_parsing_gives_the_same_count` from the `integration` binary.
- [ ] **Step 6: Gate and commit.** `mise exec -- just lint`. Subject
  `testkit: share the placeholder count's strategy between two crates`.

### Task 7: The generator, part one: messages of one part

**Files:**
- Create: `crates/mailgen/Cargo.toml`, `src/lib.rs`, `src/mix.rs`, `src/record.rs`,
  `src/stream.rs`, `src/words.rs`, `src/body.rs`, `src/message.rs`
- Create: `crates/mailgen/tests/integration.rs`, `crates/mailgen/tests/support/checks.rs`
- Modify: `deny.toml`, `deny.shipped.toml`

**Interfaces:**
- Produces (`zganda_mailgen`), the whole public surface, used by Tasks 8, 9, 11 and later stages:

  ```rust
  pub struct Corpus { /* seed, mix */ }
  impl Corpus {
      pub const fn new(seed: u64, mix: Mix) -> Self;
      pub fn message(&self, index: u64) -> Message;   // pure; any index, any order
  }
  pub struct Message {
      pub bytes: Vec<u8>,          // RFC 5322 and MIME, CRLF line ends
      pub record: Record,
      pub leaves: Vec<Vec<u8>>,    // each leaf's decoded bytes, in the record's depth-first order
  }
  pub struct Record {
      pub index: u64,
      pub from: Address, pub to: Vec<Address>, pub cc: Vec<Address>,
      pub subject: String,                      // decoded
      pub date: i64,                            // Unix seconds; every Date is +0000
      pub message_id: String,                   // without angle brackets, as RFC 8621 has it
      pub in_reply_to: Option<String>, pub references: Vec<String>,
      pub mailbox: Mailbox, pub keywords: Vec<Keyword>,
      pub size: u64,                            // octets of `bytes`
      pub body: Part,
  }
  pub struct Address { pub name: String, pub email: String }
  pub enum Part { Multipart { subtype: Multipart, parts: Vec<Part> }, Leaf(Leaf) }
  pub enum Multipart { Alternative, Mixed }
  pub struct Leaf {
      pub content_type: String,                 // "text/plain", "text/html", "application/…"
      pub charset: Option<String>,              // text parts: "utf-8" or "us-ascii"
      pub encoding: Encoding,
      pub file_name: Option<String>,            // decoded
      pub decoded_length: u64,
  }
  pub enum Encoding { SevenBit, QuotedPrintable, Base64 }  // as_str(): "7bit", …
  pub enum Script { Latin, LatinDiacritics, Cyrillic, Arabic, Hebrew, Chinese, Japanese }
  pub enum Mailbox { Inbox, Archive, Sent, Drafts, Junk, Trash }
  pub enum Keyword { Seen, Flagged, Answered, Draft, Forwarded, Junk }  // as_str(): "$seen", …
  pub struct Mix { /* pub fields: shape, script, encoding and mailbox weights; keyword chances;
                      reply chance; attachment count and size; paragraph count */ }
  impl Default for Mix;
  ```

  Every type derives `Debug, Clone, PartialEq, Eq`; the enums also `Copy`. `Keyword::as_str` and
  `Mailbox::as_str` give the names RFC 8621 and RFC 5788 use; `Encoding::as_str` the value of
  `Content-Transfer-Encoding` in lower case.

  Fixed forms, part of the pinned output: a `Message-ID` is
  `<{index:016x}.{seed:016x}@zganda.example>` (the record holds it without the brackets); a
  boundary is `zg-{seed:016x}-{index:016x}-{depth}`. A date is whole seconds in UTC, between the
  years 2000 and 9999, computed without overflow at any index, and a reply is dated after its
  parent.

- [ ] **Step 1: Write the failing tests** in `tests/integration.rs`, inside `#[cfg(test)] mod
  tests`, with the checks of our own in `tests/support/checks.rs` (brought in by
  `#[path = "support/checks.rs"] mod checks;`, so that Task 9's slow test shares them):
  `pub(crate) fn problems(bytes: &[u8]) -> Vec<String>` (not `pub`, which `unreachable_pub` refuses
  in a test binary) names each line over 78 octets without its CRLF,
  each bare LF and bare CR, and each RFC 2047 encoded word whose decoded bytes are not UTF-8 on
  their own (decoded by a small base64 and Q decoder written there, not by `encodify`, which the
  check must not trust).

  ```rust
  fn every_message_passes_our_checks()
  // indices 0..300, 1_000_000..1_000_050 and u64::MAX - 5..=u64::MAX: problems(&bytes) is empty,
  // and the failure message names the index
  fn the_same_seed_gives_the_same_bytes()      // two Corpus::new(7, Mix::default()), 0..100
  fn another_seed_gives_other_bytes()          // seeds 7 and 8 differ at index 0
  fn the_record_size_is_the_length_of_the_bytes()
  fn every_address_is_under_a_reserved_domain()
  // from, to and cc end in ".example", ".test" or ".invalid"; Message-ID's right side too
  fn every_script_and_encoding_occurs_in_the_first_thousand()
  ```

  and in `#[cfg(test)] mod props`:

  ```rust
  fn a_message_made_alone_equals_the_same_index_of_a_run(seed in any::<u64>(), index in 0u64..64)
  // (0..=index).map(|i| corpus.message(i)).last() == fresh corpus.message(index)
  ```

- [ ] **Step 2: Run them.** `mise exec -- cargo nextest run --locked -p zganda-mailgen`.
  Expected: FAIL to compile.
- [ ] **Step 3: The manifest.** Name `zganda-mailgen`, description "A deterministic generator of
  synthetic mail: raw bytes and the record each message was made from.", workspace keys,
  `[lints] workspace = true`, the approved dependencies with comments (why `encodify` is named
  directly; why `rand` has no default features). No crate of ours, in any table. `deny.toml`:
  `{ crate = "zganda-mailgen", wrappers = ["zganda-testkit"] }`; `deny.shipped.toml`: the same
  entry.
- [ ] **Step 4: Streams (`stream.rs`).** Every draw comes from a `rand_pcg` generator that is a pure
  function of `(seed, index, part ordinal, tag)`, where the tag names the decision (head, subject,
  body, attachment, …). Distinct inputs must give distinct generator states with no arithmetic
  collision (for instance `Pcg64::new` with the seed and index in the state and the part and tag in
  the stream). Each decision draws a fixed number of values, so that a mix field changes only the
  parts it touches. Whole numbers only: `rand`'s ranges and `u32` weights, no float from the
  platform.
- [ ] **Step 5: Words (`words.rs`).** Per script: twelve words, six given names, six family names,
  written for the crate, in NFC. No list is taken from elsewhere.
- [ ] **Step 6: Bodies and assembly (`body.rs`, `message.rs`).** A text body is drawn from the
  script's words in paragraphs; its encoding is drawn from the mix and applied with `encodify`
  (`qp`, `base64`); a body drawn as 7bit that is not ASCII or has a line over 76 octets becomes
  quoted-printable, and the record says so. The part is handed to `mail-builder` with its
  `Content-Transfer-Encoding` already set, so the library writes it as given. The date, the
  `Message-ID` in its fixed form and every value the library would otherwise take from the clock
  or the host are supplied. Addresses are `userN@example.org`,
  `example.net` or `example.com`, with names from the script.
- [ ] **Step 7: Run them.** Expected: PASS. If one of our checks fails on what `mail-builder`
  writes, that is a finding: reshape what is passed to it; if reshaping fails, stop.
- [ ] **Step 8: Planted.** Pass a 100-octet header value as a raw, unfolded header; run. Expected:
  `every_message_passes_our_checks` fails naming the index and the line. Record; restore.
- [ ] **Step 9: Gate.** `mise exec -- just lint test deny reuse`. Record new lock entries and any
  duplicate version (`cargo tree -d`); a duplicate that fails a check is a stop, one that only warns
  goes to the checkpoint with its path.
- [ ] **Step 10: Commit.** Subject
  `mailgen: generate seeded single-part messages and their records`.

### Task 8: The generator, part two: threads, parts, and the checks that pin it

**Files:**
- Create: `crates/mailgen/src/thread.rs`; modify `src/message.rs`, `src/mix.rs`, `src/record.rs`
- Modify: `crates/mailgen/Cargo.toml` (`mailparse`, `insta` in `[dev-dependencies]`),
  `tests/integration.rs`; create `tests/snapshots/`
- Modify: `deny.toml` (licences `0BSD`, `BSD-3-Clause`), `LICENSES/`

**Interfaces:**
- Consumes: Task 7's types.
- Produces: `pub fn parent(seed: u64, mix: &Mix, index: u64) -> Option<u64>` (private to the
  crate unless a test needs it public); the pinned output files.

- [ ] **Step 1: Write the failing tests:**

  ```rust
  // mod tests
  fn message_zero_replies_to_nothing()
  fn a_reply_names_its_parent_and_the_chain_above_it()
  // for the first reply in 0..1000: in_reply_to == parent's message_id; references ends with it;
  // references.len() <= 12; subject == "Re: " + root's subject; parent's from is among the to
  fn every_shape_occurs_in_the_first_thousand()
  // plain, alternative with HTML, mixed with 1, 2 and 3 attachments; an RFC 2231 file name
  fn mailparse_reads_each_part_as_the_record_describes_it()
  // 0..400 and 50 indices from 10^9: for each message, mailparse's subject, each leaf's
  // content type and decoded bytes equal the record and `leaves`; failure names the index
  fn the_first_messages_of_seed_seven_are_as_reviewed()
  // indices 0..8: insta::assert_binary_snapshot!(format!("seed_7_message_{index}.eml"), bytes)
  fn the_first_hundred_records_of_seed_seven_are_as_reviewed()
  // insta::assert_snapshot! of described(record) for 0..100, a text written for the test
  // (one line a field, the part tree indented), never a serialised value (rule 8)

  // mod props
  fn a_reply_has_a_parent_with_a_lower_index(seed in any::<u64>(), index in any::<u64>())
  fn a_heavier_attachment_mix_changes_no_header_and_no_text(
      seed in any::<u64>(), index in 0u64..10_000)
  // Mix { attachment size larger, ..Mix::default() }: every record field but size and the
  // attachments' decoded lengths equal, and every text leaf's bytes equal
  ```

- [ ] **Step 2: Run them.** Expected: FAIL (compile, then assertions).
- [ ] **Step 3: Threads (`thread.rs`).** `parent` is a pure function of the head stream: with the
  mix's reply chance, `index - d` with `d` drawn with a skew toward recent messages (no draw
  below index 0); `References` is the walk up that chain, cut to the last twelve. A reply's
  subject is the root's with `Re: `, its `To` holds the parent's sender.
- [ ] **Step 4: Parts.** `multipart/alternative` (plain and HTML from the same words);
  `multipart/mixed` (a body and one to three attachments of random bytes, base64, file names
  from the script's words with a fitting extension, which `mail-builder` writes with RFC 2231).
  Every boundary is supplied, a pure function of seed, index and depth. Tune `Mix::default()` so
  that the mean size over the first 10,000 messages of seed 7 is between 3.5 and 4.5 KB; record
  the mean, the shape and encoding counts (as `mail-generator.md` §6.4 lists them) and the
  longest line.
- [ ] **Step 5: Run them.** `INSTA_UPDATE=always` once for the first run, then read every new
  `.snap` and open two `.snap.eml` files in a mail program, then run again without it. Expected:
  PASS. `git ls-files --eol` on a `.snap.eml` after `git add` shows `-text`.
- [ ] **Step 6: Planted, each recorded and reverted.** (a) One weight of `Mix::default()` changed:
  the pinned tests fail. (b) One leaf's `decoded_length` reported 2 too large: the `mailparse`
  test fails naming the index. (c) One byte of a `.snap.eml` changed: the binary snapshot fails;
  with `CI=true` no file is written (`git status`). (d) The `.snap.eml`'s CRLF changed to LF: the
  snapshot fails. (e) A fresh clone of the branch into the scratchpad,
  `mise exec -- cargo nextest run --locked -p zganda-mailgen` there: PASS (git kept the CRLF).
- [ ] **Step 7: Gate.** `mise exec -- just lint test deny reuse fmt-check snapshots`. Expected:
  PASS.
- [ ] **Step 8: Commit.** Subject `mailgen: add threads, attachments and a pinned output`.

### Task 9: A million messages

**Files:**
- Create: `crates/mailgen/tests/slow.rs`; modify `crates/mailgen/Cargo.toml` (`[[test]] name =
  "slow"`)

**Interfaces:**
- Consumes: `Corpus`, `checks::problems` (Task 7).

- [ ] **Step 1: Write the test:** `a_million_messages_pass_our_checks_and_have_unique_message_ids`,
  in `#[cfg(test)] mod tests`: for indices `0..1_000_000` of seed 7, `problems(&bytes)` is empty
  and the `Message-ID` was not seen before; nothing is written to disk and no `Message` is kept.
  The failure names the index.
- [ ] **Step 2: Run it.** `mise exec -- cargo nextest run --locked -p zganda-mailgen --profile slow
  --status-level all`. Expected: PASS. Record the debug build's time against the slow profile's
  ten-minute limit; over it is a stop.
- [ ] **Step 3: Measure the release build.** `/usr/bin/time -l mise exec -- cargo nextest run
  --locked --cargo-profile release -p zganda-mailgen --profile slow` (or `-v` on Linux): record
  the time, the total of `size` over the million (sum it in a throwaway local change, not
  committed) and the peak resident memory, on the host and on `zganda-linux`.
- [ ] **Step 4: Gate and commit.** `mise exec -- just lint test`. Subject
  `mailgen: check a million generated messages in the slow group`.

### Task 10: The oracle program and its gate

**Files:**
- Create: `oracle/global.json`, `oracle/nuget.config`, `oracle/Directory.Build.props`,
  `oracle/Directory.Build.targets`, `oracle/Nullable.Guard.targets`,
  `oracle/Directory.Packages.props`, `oracle/BannedSymbols.txt`, `oracle/.editorconfig`,
  `oracle/Oracle.csproj`, `oracle/Program.cs` (and more `.cs` files if the analysers ask for
  them), `oracle/packages.lock.json`
- Modify: `mise.toml` (`dotnet`, `[env]`), `renovate.json`, `justfile` (`oracle`, `ci`),
  `.github/workflows/ci.yml` (`checks`), `tools/mirror.ts`, `tools/suppressions.ts`,
  `tools/versions.ts`, `docs/ANALYZER-CONFIG.md`

**Interfaces:**
- Produces: `just oracle`, which leaves the built program at a path under
  `target/oracle/` (through MSBuild's `ArtifactsPath`), used by Task 11; one JSON line (RFC 8259)
  per `NNNNNNN.eml` file of the directory given as its one argument, in file-name order:

  ```json
  {"file":"0000042.eml","subject":"…","from":[{"name":"…","address":"…"}],"to":[…],"cc":[…],
   "date":1767225600,"messageId":"…","inReplyTo":null,"references":["…"],
   "body":{"type":"multipart/mixed","parts":[{"type":"text/plain","charset":"utf-8",
   "encoding":"quoted-printable","fileName":null,"decodedLength":312}]},
   "violations":[{"name":"…","severity":"Major"}]}
  ```

  `messageId`, `inReplyTo` and `references` without angle brackets; `date` in Unix seconds;
  `encoding` as the header names it, lower case; `violations` as MimeKit's parser reports them,
  name and severity as MimeKit spells them. Exit 0 when every file was read, otherwise non-zero
  with the file named on standard error.

- [ ] **Step 1: The SDK.** `mise.toml`: `dotnet = { version = "11.0.100", lazy = true, lazy_bins =
  ["dotnet"] }` with a comment (only the oracle needs it; jobs that build it install it), and in
  `[env]` `DOTNET_CLI_TELEMETRY_OPTOUT = "1"` and `DOTNET_NOLOGO = "1"`, with a comment (nothing is
  sent to another service). Check on `zganda-linux`, which has no SDK, that
  `mise exec -- dotnet --version` installs it and prints `11.0.100`; if `lazy` does not work for
  this backend, record it and keep the explicit install steps of Step 8 as the only install.
- [ ] **Step 2: The adopted configuration.** Copy from the .NET project and adapt, each file with
  our SPDX header in its comment syntax: `global.json` (the SDK, `rollForward: disable`; no test
  runner entry); `nuget.config` (as there); `Directory.Build.props` (as there, minus
  `RuntimeIdentifiers`, plus `RestoreLockedMode` always true and
  `ArtifactsPath` = `$(MSBuildThisFileDirectory)../target/oracle`, each with its reason);
  `Directory.Packages.props` (the same `GlobalPackageReference`s, and `PackageVersion` MimeKit
  5.0.0; no public-API analyser); `Directory.Build.targets` (the banned-symbols lists and the
  nullable guard; no layer or runtime-dependency guards); `Nullable.Guard.targets` (as there);
  `BannedSymbols.txt` (the clock, `Guid.NewGuid`, `System.Random`, the suppression attributes;
  not `Console`, whose use is this program's job); `.editorconfig` (as there, `root = true`).
- [ ] **Step 3: The program.** `Oracle.csproj` (`OutputType` Exe, `PublishAot` false, MimeKit),
  `Program.cs` in C# 15: reads the directory, parses each file with MimeKit's parser with its
  compliance reporting on, writes one line per file with `Utf8JsonWriter`, decides nothing.
  `dotnet restore oracle/Oracle.csproj` once without locked mode writes `packages.lock.json`.
- [ ] **Step 4: The recipe.** `just oracle`: `dotnet restore oracle/Oracle.csproj --locked-mode`,
  then `dotnet build oracle/Oracle.csproj --configuration Release --no-restore`, every analyser
  and the CSharpier check in the build. `ci` gains `oracle` after `scripts`. `fmt` gains the
  build with `-p:CSharpier_Check=false`, which formats the C# in place, as the .NET project's
  `justfile` does.
- [ ] **Step 5: Run it.** `mise exec -- just oracle`: PASS with no warning. Then copy three of
  Task 8's `.snap.eml` files to a scratch directory as `0000000.eml`… and run the built program on
  it: three lines whose fields agree with the three records in the text snapshot.
- [ ] **Step 6: The extended checks.**
  - `mirror.ts`: `CHECKS` gains `oracle`.
  - `suppressions.ts`: `FORMS` gains, each with one bracketed character so the file never matches
    itself, `#pragma warning disable`, `#nullable disable` and an applied `SuppressMessage` or
    `UnconditionalSuppressMessage` attribute (`[`, optional `assembly:`, the name, `(`), so that
    `BannedSymbols.txt`, which names the attribute types without `[`, does not match.
  - `versions.ts`: fails unless `oracle/global.json`'s `sdk.version` equals `mise.toml`'s `dotnet`
    version (read from the `[tools]` table, plain string or table form), naming both.
  - `renovate.json`: one rule groups the SDK in `mise.toml` and `global.json`, as the `gungraun`
    rule does, and its description says the versions check holds them equal.
- [ ] **Step 7: Planted, each recorded and reverted.** In `oracle/`: a line formatted against
  CSharpier; a catch of `Exception` (an analyser error); a `PackageVersion` added without its
  lock entry. `mise exec -- just oracle` fails on each, naming it. Then `#pragma warning disable
  CA1031` in `Program.cs`: `just suppressions` fails naming the line; `global.json` at
  `11.0.101`: `just versions` fails naming both versions; `ci.yml` without `just oracle`:
  `just mirror` fails.
- [ ] **Step 8: CI.** `ci.yml`'s `checks` job gains, before `just oracle`, a step `mise install
  dotnet` with a comment (the SDK is lazy, and only this job of `ci.yml` builds the oracle), and
  the step `run: just oracle`. Measure on the host what restore and build cost from a cold NuGet
  cache (`NUGET_PACKAGES` in the scratchpad) for the checkpoint.
- [ ] **Step 9: `docs/ANALYZER-CONFIG.md`.** A section for the C# of `oracle/`, to the standard of
  the others: the decisions (adopted from the .NET project), versions, the files, what is left out
  and why (the public-API lock, the Native AOT checks and runtime identifiers, the layer guards,
  the ban on `Console`), and its verification log rows.
- [ ] **Step 10: Gate.** The whole gate. If Oxfmt and NuGet disagree on `packages.lock.json`
  (SPEC §11.2), or an adopted analyser has a rule a console program cannot meet (§11.4), stop.
- [ ] **Step 11: Commit.** Subject `oracle: read generated mail with MimeKit in a C# program`.

### Task 11: The oracle in the slow group

**Files:**
- Create: `crates/testkit/src/oracle.rs`, `crates/testkit/tests/slow.rs`
- Modify: `crates/testkit/Cargo.toml` (`serde`, `serde_json`, `zganda-mailgen`; `[[test]] name =
  "slow"`), `crates/testkit/tests/integration.rs`, `justfile` (`test-slow`),
  `.github/workflows/slow.yml`, `deny.toml`

**Interfaces:**
- Consumes: `zganda_mailgen::{Corpus, Mix, Record, Part, Leaf}` (Task 7), the program's lines
  (Task 10).
- Produces (`zganda_testkit::oracle`), for stages 21 and 22:

  ```rust
  pub fn write(dir: &Path, corpus: &Corpus, indices: Range<u64>) -> io::Result<Vec<Record>>;
  // each message as `{index:07}.eml`; returns the records, keeps no bytes
  pub fn read(dir: &Path) -> Result<Vec<Seen>, OracleError>;   // runs the program once
  pub fn differences(record: &Record, seen: &Seen) -> Vec<Difference>;
  pub fn serious(seen: &Seen) -> Vec<&Violation>;              // Major or Critical
  pub struct Seen { pub index: u64, pub subject: String, pub from: Vec<SeenAddress>,
      pub to: Vec<SeenAddress>, pub cc: Vec<SeenAddress>, pub date: i64,
      pub message_id: String, pub in_reply_to: Option<String>, pub references: Vec<String>,
      pub body: SeenPart, pub violations: Vec<Violation> }
  pub enum SeenPart { Multipart { content_type: String, parts: Vec<SeenPart> },
      Leaf { content_type: String, charset: Option<String>, encoding: String,
             file_name: Option<String>, decoded_length: u64 } }
  pub struct Violation { pub name: String, pub severity: Severity }
  pub enum Severity { /* MimeKit's levels, by its names */ }
  pub struct Difference { pub field: String, pub expected: String, pub seen: String }
  pub enum OracleError { NotBuilt { path: PathBuf }, Start(io::Error),
      Exit { status: ExitStatus, stderr: String }, Line { number: usize, error: serde_json::Error },
      Count { files: usize, lines: usize } }
  ```

  `OracleError`'s `Display` for `NotBuilt` names `just oracle`. `serde` derives `Deserialize` on
  the `Seen` types, with `camelCase` names, in this crate only.

- [ ] **Step 1: Write the failing fast tests** in `tests/integration.rs`:

  ```rust
  fn a_line_the_oracle_prints_reads_as_seen()          // a fixed line, every field asserted
  fn a_record_and_a_line_that_agrees_with_it_differ_in_nothing()
  // record of Corpus::new(7, Mix::default()).message(3); a Seen built from it by hand
  fn a_wrong_charset_is_named_with_both_values()
  fn a_major_violation_is_serious_and_a_minor_one_is_not()
  fn reading_with_no_built_program_names_the_recipe()
  // OracleError::NotBuilt's message contains "just oracle" (point the path at a missing file
  // through a crate-private function that takes the program's path)
  fn fewer_lines_than_files_is_an_error()              // OracleError::Count
  ```

- [ ] **Step 2: Run them.** Expected: FAIL to compile.
- [ ] **Step 3: Implement `oracle.rs`.** `read` runs `dotnet <built dll> <dir>` with
  `DOTNET_CLI_TELEMETRY_OPTOUT=1` set on the child, checks the exit, parses each line, and fails
  `Count` when the number of lines differs from the number of `.eml` files. `differences`
  compares subject, addresses, date, the three identifiers, and the part tree field by field.
  `deny.toml`: `zganda-mailgen`'s wrappers already name the testkit.
- [ ] **Step 3a: The guard `serde`'s first user owes.** `docs/DEPENDENCIES.md` asks the first user
  of `serde` to show that no pure crate's manifest can hold it ("Planted: a pure crate depends on
  it"). Ask the developer, one question, recommendation first: (a) `deny.toml` entries for `serde`
  and `serde_json` whose wrappers list today's direct dependents (about twelve, from
  `cargo tree -i serde -e normal,build,dev --depth 1 --target all`) and `zganda-testkit`, which
  fails `just deny` on a pure crate but also whenever a library update adds a direct `serde`
  dependent, so Renovate's pull requests would need the list edited; (b) `disallowed-macros` and
  `disallowed-types` for `serde`'s derives and traits in the three pure crates' `clippy.toml`,
  which fires on any use, while a manifest entry left unused already fails Cargo's
  `unused_dependencies`. Apply the answer, then plant `serde` in `zganda-domain` (used, for
  (b)) and show the check failing; record; revert.
- [ ] **Step 4: Run them.** Expected: PASS.
- [ ] **Step 5: The slow test** in `tests/slow.rs`:
  `mimekit_reads_twenty_thousand_messages_as_their_records_say`: `write` 0..20,000 of seed 7 into a
  `tempfile` directory, `read`, then for each line `differences` is empty and `serious` is empty;
  the failure lists at most the first 20, each with its index and field or violation name.
- [ ] **Step 6: The recipe and the workflow.** `test-slow` depends on `oracle` (built before the
  slow profile). `slow.yml`: both jobs gain a `mise install dotnet` step before `just test-slow`,
  with a comment; the Linux job's fuzz run needs nothing more, as `just fuzz` installs the nightly
  and `cargo-fuzz`.
- [ ] **Step 7: Run it.** `mise exec -- cargo nextest run --locked -p zganda-testkit --profile
  slow` on the host and on `zganda-linux` (the oracle's first run on Linux arm64). Expected: PASS;
  record each time.
- [ ] **Step 8: Planted, each recorded and reverted.** (a) In `mailgen`, one leaf's record charset
  reported as `iso-8859-1`: the slow test fails naming the index and `charset`. (b) A header of
  1,500 octets written unfolded: the slow test fails naming MimeKit's violation (and our own check
  in the fast group fails too).
- [ ] **Step 9: Gate and commit.** `mise exec -- just lint test deny`, `fish -c 'just
  workflows'`. Subject `testkit: compare generated mail with what MimeKit reads`.

### Task 12: Benchmark records and a budget

**Files:**
- Create: `tools/bench.ts`, `benchmarks/` (records)
- Modify: `justfile` (`bench`), `crates/bench/benches/parse_instructions/groups.rs`

**Interfaces:**
- Produces: `just bench [dir=target/benchmarks] [against=] [host=]`, and one record per run,
  `<dir>/<YYYY-MM-DD>-<short commit>-<os>-<arch>.json`, formatted by Oxfmt:

  ```json
  {
    "format": 1,
    "taken": "2026-12-09T10:00:00Z",
    "machine": { "model": "Mac17,7", "chip": "Apple M5 Max", "memoryBytes": 0,
      "cores": { "performance": 0, "efficiency": 0 }, "os": "macOS", "osVersion": "26.7.3",
      "kernel": "…", "arch": "arm64", "virtual": false, "host": null, "power": "mains" },
    "toolchain": { "rustc": "1.100.1", "llvm": "…", "valgrind": null, "gungraunRunner": null },
    "source": { "commit": "<40 hex>", "clean": true },
    "results": [ { "tool": "criterion", "name": "parse_a_ten_digit_count", "unit": "ns",
      "value": 0, "lower": 0, "upper": 0 },
      { "tool": "gungraun", "name": "…", "unit": "instructions", "value": 0 } ]
  }
  ```

  `power` is `mains`, `battery` or `unknown`; `host` is the caller's description of the machine a
  virtual one runs on. `results` is a list any later measurement adds to.

- [ ] **Step 1: The limit.** On `zganda-linux`, `mise exec -- cargo bench --locked -p zganda-bench
  --bench parse_instructions`: record the instruction count. Give the benchmark gungraun's absolute
  limit on it (`Callgrind::hard_limits` with the `Ir` event, as the pinned 0.20.1 source in
  `~/.cargo/registry/src/` spells it), set about 10 % above the count, with a comment saying how
  the number was set and that a change of compiler may move it.
- [ ] **Step 2: Planted loop.** Add a loop of 1,000 iterations through `black_box` to the measured
  function's call; run on `zganda-linux`. Expected: gungraun fails the run naming the limit.
  Record; keep the change for Step 6.
- [ ] **Step 3: The script.** `tools/bench.ts write --out <file> [--host <text>]` runs the
  machine's commands (macOS: `sysctl -n hw.model machdep.cpu.brand_string hw.memsize
  hw.perflevel0.physicalcpu hw.perflevel1.physicalcpu kern.hv_vmm_present`, `sw_vers
  -productVersion`, `pmset -g batt`; Linux: `lscpu`, `/etc/os-release`, `/proc/meminfo`,
  `systemd-detect-virt`; both: `uname -r`, `rustc -vV`, `git rev-parse HEAD`,
  `git status --porcelain`; Linux: `valgrind --version`), reads criterion's
  `target/criterion/<name>/new/estimates.json` (the median's point estimate and its 95 % bounds)
  and gungraun's saved summary, and writes the record. `tools/bench.ts compare <earlier> <later>`
  prints each result beside the earlier one with the difference in per cent, and a line when the
  machines' model, chip, os version or virtual flag, or the toolchains, differ; it always exits 0
  once both files read. A file that cannot be read is a refusal (`lib.RefusalError`).
- [ ] **Step 4: The recipe.** `just bench` runs `cargo bench --locked -p zganda-bench --bench
  parse -- --noplot` everywhere and, on Linux, the instruction-count bench with
  `--save-summary=pretty-json`; then `bun tools/bench.ts write`, `bunx --bun oxfmt` on the record,
  and, when `against` is given, `compare`. On macOS it says the instruction counts belong to Linux.
- [ ] **Step 5: Records.** On the host, on mains power and idle: `mise exec -- just bench
  benchmarks`; on `zganda-linux`: `just bench benchmarks "" "<the host's model and chip>"`. Check
  each record: `grep -c -e "$(hostname)" -e "$USER" -e /Users/ -e /home/` gives 0, and `ioreg`'s
  serial number is absent. Copy the Linux record to the host's checkout.
- [ ] **Step 6: Comparison shows the change.** With Step 2's loop in place, on the host:
  `mise exec -- just bench target/benchmarks benchmarks/<host record>`. Expected: the parse
  result's line shows the slowdown; exit 0. Remove the loop.
- [ ] **Step 7: Gate and commit.** `mise exec -- just scripts fmt-check reuse lint`. Subject
  `bench: record each run with the machine it was taken on`.

### Task 13: Coverage, mutation and the weekly run

**Files:**
- Modify: `justfile` (`coverage`, `mutation`), `.config/nextest.toml` (`[profile.mutants]`)
- Create: `.cargo/mutants.toml`, `tools/measure.ts`, `.github/workflows/measure.yml`
- Modify: `tools/mirror.ts`

**Interfaces:**
- Produces: `just coverage [groups=fast]` (`fast` or `all`) and `just mutation [base=]`, both
  writing under `target/measure/`: `coverage.json` (llvm-cov's summary), `lcov.info`, the HTML
  report, `mutants.out/`; `tools/measure.ts <now> <previous>` printing a Markdown summary.

- [ ] **Step 1: `coverage`.** After `coverage-and-mutation.md` §1, tidied and re-run: measures the
  chosen groups with `cargo llvm-cov nextest --no-report` (both profiles for `all`, accumulated),
  then reports a per-crate summary to the terminal and writes the three files, ignoring
  `tests/` files; the crates that link Qt are included only when `bun tools/kde.ts check`
  passes, and the recipe says which it did. It does not depend on `_kde-current`.
- [ ] **Step 2: `mutation`.** `.cargo/mutants.toml` names the crates not mutated (`crates/shell`,
  `crates/shim`, `crates/test-abort`) each with its reason, and the nextest test tool.
  `[profile.mutants]` in `.config/nextest.toml`: `retries = 0`, `fail-fast = true`, with its
  reason. The recipe runs `cargo mutants` with `NEXTEST_PROFILE=mutants`, without the gate's Cargo
  flags (with warnings denied every mutant fails to build), output under `target/measure/`; with a
  `base`, it first writes `git diff <base>...HEAD` to `target/measure/changes.diff` and passes
  `--in-diff`. Exit 0, 2 (missed) and 3 (timeouts) are results and the recipe succeeds; any
  other status fails it. Confirm that a caught mutant's tests run once (the log of one mutant).
- [ ] **Step 3: Planted, each recorded and reverted.** (a) A public function no test calls in
  `zganda-kit`: `just coverage` names its lines uncovered. (b) The assertion of
  `parse_reads_a_number_and_names_what_is_wrong` on `"x"` removed: `just mutation` lists a
  surviving mutant in `PlaceholderCount::parse` and exits 0. (c) `just mutation main` lists only
  mutants in lines this branch changed.
- [ ] **Step 4: `tools/measure.ts`.** Reads two directories' `coverage.json` and
  `mutants.out/outcomes.json`, prints a Markdown table of each crate's line, function and region
  coverage now and before, and the missed mutants that are new and those that are gone. A missing
  previous directory prints the current figures alone with one line saying so.
- [ ] **Step 5: `measure.yml`.** `schedule` weekly (`17 4 * * 1`), `workflow_dispatch`, and
  `pull_request` with `paths: [.github/workflows/measure.yml]`; `permissions: {}`, the job
  `contents: read` and `actions: read`; one job on `ubuntu-26.04-arm`: checkout, mise, `just
  coverage`, `just mutation`, download the previous successful scheduled or requested run's
  artifact with `gh run download` (the job token, through `env:`), `bun tools/measure.ts
  target/measure target/previous >> "$GITHUB_STEP_SUMMARY"`, upload `target/measure/` with
  `if: ${{ !cancelled() }}`. It fails only when a tool cannot run. Nothing is committed or sent
  elsewhere.
- [ ] **Step 6: `mirror` learns it:** `measure.yml` → `coverage`, `mutation`. Planted: delete
  `just mutation` from it; `just mirror` fails naming it. Restore.
- [ ] **Step 7: Measure.** A full `just coverage all` and a full `just mutation` on the host: time,
  totals, missed mutants (each read and noted for the checkpoint).
- [ ] **Step 8: Gate and commit.** `fish -c 'just workflows'`, `mise exec -- just mirror scripts
  fmt-check`. Subject `measure: add coverage and mutation recipes and a weekly run`.

### Task 14: The documents

**Files:**
- Modify: `docs/TESTING.md`, `docs/DEPENDENCIES.md`, `docs/STANDARDS.md`, `docs/PLATFORMS.md`,
  `docs/REGISTER.md`, `mise.toml` (the comment on lazy tools),
  `.claude/skills/opening-and-closing-stages/SKILL.md`

- [ ] **Step 1: `docs/TESTING.md`,** rewritten in place as SPEC §5.10 lists: the kinds of test gain
  the per-file test, the byte-exact snapshot (and how to read its failure: `git diff --no-index`
  on the two files it names) and the foreign oracle; rule 3 loses its gap; rule 9
  names the corpus, the regressions and promotion; rule 12 names the three test targets a crate may
  have; rule 13 names `zganda-testkit`, its limit (no shipped dependent) and the unit-test cycle;
  rule 16 says when each measurement is taken; "Running each tool" becomes the recipes; new
  sections: the rule on machines (SPEC §5.7), the generator (how a later stage uses `Corpus`,
  `Mix`, `leaves`), the oracle, benchmark records, and the table of SPEC §5.9; the tools table and
  the lint-copy comparison stay true. The verification log keeps every row the tasks wrote.
- [ ] **Step 2: `docs/DEPENDENCIES.md`:** a row for each library and tool of SPEC §6 with version,
  where it may be used, features, status, and its x64 Linux and Windows claims as SPEC §13 states
  them; the `serde` row's users and the Testing section's opening sentence gain the test-support
  crate, as SPEC §6 words the two changes; `rand_pcg`'s row is marked added, with its pinned
  output; new pitfalls found by the tasks.
- [ ] **Step 3: The rest.** `docs/STANDARDS.md`: the RFCs of SPEC §8 against this stage, "written,
  never read: the generator's output only", and C# 15. `docs/PLATFORMS.md`: SPEC §13's two tables
  and the Linux arm64 result of Task 11. `docs/REGISTER.md`: the QML coverage and mutation entry
  rewritten as SPEC §12 says. `mise.toml`: the comment says three workflows use lazy tools and the
  gate none, and that the .NET SDK is installed by the jobs that build the oracle. The skill gains,
  under Closing, the Linux fuzz run, the survivors of `just mutation main` read, `just snapshots`,
  and a record committed in `benchmarks/` where one is owed.
- [ ] **Step 4: Gate and commit.** `mise exec -- just fmt-check reuse suppressions`. Subject
  `docs: describe the verification toolkit`.

### Task 15: The checkpoint

- [ ] **Step 1: Prepare the evidence** in the ledger: each conflict of SPEC §11 that arose, with its
  command, output and the narrowest grant; the measured budgets so far (fast group before and
  after, slow group at 10,000 cases, fuzz inputs a second on Linux, the million's time, bytes and
  memory, the oracle's time for 20,000 on both machines, coverage and mutation runs, what the
  .NET SDK adds to the checks job); the surviving mutants.
- [ ] **Step 2: Ask the developer,** one question at a time through the question tool: each
  conflict that needs a grant (recommendation first); then whether the budgets are acceptable;
  then their first read of `docs/TESTING.md`. Apply each answer, recording a grant in the tool's
  configuration with its reason and in `docs/ANALYZER-CONFIG.md`.
- [ ] **Step 3: Commit** what the answers changed, one commit per concern.

### Task 16: Closing

- [ ] **Step 1: The planted defects on the last commit.** Re-run every row of SPEC §14's table
  (and Steps 8 of Tasks 3, 4 and 7) on the branch's last commit, each reverted after; record each
  row in the verification log with today's date and machine.
- [ ] **Step 2: The whole slow group** in one run on the host, `mise exec -- just test-slow`, and
  on `zganda-linux` (the fuzz run included). After any failure: fix, then run the whole group
  again.
- [ ] **Step 3: The gate** on the host (`fish -c 'just ci'`) and on `zganda-linux`
  (`mise exec -- just ci` but `workflows`, which needs the token).
- [ ] **Step 4: Stage-end measurements.** `mise exec -- just snapshots`; `mise exec -- just
  mutation main`, each survivor killed by a test or noted for the pull request with why it
  stands; the fast group's time after the stage, three warm runs, against Task 1's baseline.
- [ ] **Step 5: Records.** The verification log complete; `docs/TESTING.md` approved by the
  developer (ask, one question); `ARCHITECTURE.md` changed only as Task 1 made it.
- [ ] **Step 6: Commit** what Steps 1–5 wrote: subject `docs: record the evidence that closes the
  verification toolkit stage`.
- [ ] **Step 7: Ask the developer whether to push** (rule 12). On yes: push, open the pull request
  with a brief body a human engineer would write (no stage, plan, spec, task or AI line), and
  read the runs of `ci`, `fuzz` and `measure`, which run because the pull request changes their
  files; fix CI by updating the pull request. Merge only when the developer says so.
