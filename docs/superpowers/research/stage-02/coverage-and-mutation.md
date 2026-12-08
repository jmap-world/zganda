# Coverage and mutation recipes, and the scheduled workflow

Researcher's report for stage 2. Area: the `just` recipes for `cargo-llvm-cov` and `cargo-mutants`,
and a scheduled workflow that runs both as measurements. Today is 2026-12-09. Host: Mac17,7, macOS
26.7.3, Apple M5 Max, `cargo-llvm-cov 0.9.3`, `cargo-mutants 27.1.0`, Rust 1.100.1. Every run was
made in a scratch copy of the repository (`rsync` without `target/`, `build/`, `references/`,
`.git`), never in the repository. Claims are marked **verified** (read or run today) or
**recalled**.

## 1. What I would propose

Two recipes, one workflow, no new dependency, no configuration file for coverage and one small
one for mutation.

**Recipes** (in the `justfile`, next to `test-slow`):

```just
# Measures what the fast group reaches in the crates that do not link Qt. A measurement: no
# percentage fails it.
coverage:
    cargo llvm-cov nextest --locked --workspace --exclude zganda-shell --exclude zganda-shim --exclude zganda-test-abort --remap-path-prefix --no-report
    mkdir -p target/measure
    cargo llvm-cov report --remap-path-prefix --ignore-filename-regex '(^|/)tests/'
    cargo llvm-cov report --ignore-filename-regex '(^|/)tests/' --json --summary-only --output-path target/measure/coverage.json
    cargo llvm-cov report --ignore-filename-regex '(^|/)tests/' --lcov --output-path target/measure/lcov.info
    cargo llvm-cov report --ignore-filename-regex '(^|/)tests/' --html --output-dir target/measure

# Measures what the fast group reaches but does not check. Exit 2 (mutants missed) is a result,
# not a failure; any other non-zero status is.
mutation:
    #!/usr/bin/env -S mise exec -- bash
    set -uo pipefail
    mkdir -p target/measure
    cargo mutants --test-tool=nextest --workspace --exclude 'crates/shell/**' --exclude 'crates/shim/**' --exclude 'crates/test-abort/**' --cargo-arg=--profile=mutants --output target/measure
    status=$?
    case "$status" in 0|2) exit 0 ;; *) exit "$status" ;; esac
```

(The sketch above is not exactly what ran: I ran it with the report flags in the table of
section 4; the two `--remap-path-prefix` uses and the regex are the result of the pitfalls found
there. A tidied version must be re-run.)

**A nextest profile for mutants** in `.config/nextest.toml`, because mutation otherwise runs the
`default` profile, whose `retries = 1` runs every caught mutant's failing test twice:

```toml
[profile.mutants]
retries = 0
fail-fast = true
```

cargo-mutants selects it with `--cargo-arg=--profile=mutants` (its own `--profile` is the Cargo
build profile, a different thing). It inherits the default's `default-filter`, so the slow group is
not run (see section 5).

**Workflow** `.github/workflows/measure.yml`: `schedule` weekly (for example `17 3 * * 0`) and
`workflow_dispatch`; `permissions: {}` at the top; one job on `ubuntu-26.04-arm` with
`contents: read`; steps: checkout, `jdx/mise-action`, `just coverage`, `just mutation`, a summary
step, `actions/upload-artifact` of `target/measure/`. The job fails only when a tool cannot run.
A draft of the file passes `actionlint` (with the repository's `.github/actionlint.yaml`),
`zizmor --persona=auditor --no-config --no-ignores` ("No findings") and `pinact run --check
--verify-comment` (verified, section 4).

**What a person reads:** the run's summary page (a per-crate table of lines, functions and
regions, and the list of missed mutants), and the artifact (`coverage.json` of 5 KB, `lcov.info` of
28 KB, the HTML report of 228 KB, `mutants.out/` of under 1 MB). To compare this week with last
week: open the two runs' summaries side by side; for more, `gh run download` the previous artifact
and `diff` the two `coverage.json` and `missed.txt` files. Nothing is committed, posted or sent to
an outside service. If the developer wants a trend without a service, the smallest addition is one
step that downloads the previous run's artifact and prints the two tables' difference into the
summary (needs `actions: read`); I would not build it until two summaries have proved too little.

Planted defects were caught as the stage requires (section 4): an untested function shows as
uncovered lines 49-51 of a named file; a weakened assertion lets the mutant `replace is_even ->
bool with true` live, and the run exits 2.

## 2. The field

| Need | Tool | Latest (crates.io) | Verdict |
| --- | --- | --- | --- |
| Coverage | `cargo-llvm-cov` | 0.9.4 (2026-12-06); pinned 0.9.3 | Decided. Source-based LLVM coverage, nextest support, prebuilt binary for `aarch64-unknown-linux-gnu` (verified, release assets of v0.9.3) |
| Coverage | `cargo-tarpaulin` | 0.38.1 (2026-12-07) | Not needed; ptrace engine on Linux, LLVM engine elsewhere (recalled). Not looked at further |
| Coverage | `grcov` | 0.10.9 (2026-11-24) | Mozilla's collector; works from raw profile data (recalled); no gain over cargo-llvm-cov, which wraps `llvm-cov` itself |
| Mutation | `cargo-mutants` | 27.1.0 (2026-06-02); pinned the same | Decided. No other maintained Rust tool found |
| Mutation | `mutagen` | 0.1.2 (2018-10-10) | Dead; rejected |
| Trend, hosted | Codecov, Coveralls | not Rust crates | Prior art; nextest uploads lcov to Codecov (verified, its `coverage.yml`). Needs an upload token and sends data to a third party, which the project does not do by default |
| QML coverage | Qt Coco | commercial | Not free |
| QML coverage | `qoverage` (SanderVocke) | v0.1.14, 2026-04-08, GPL-3.0, Python | New since the register entry; see section 3, question 8 |
| QML mutation | `qmutant` (fihuza) | v1.1.0, 2026-10-01, MIT, Rust | Has releases now; Linux x86_64 only |

I did not record the full unsafe/threads/Windows table the brief asks for new dependencies,
because no new library is proposed: the mechanism adds no crate. The `mutants` crate (for
`#[mutants::skip]`) would be one, and I recommend against it below.

## 3. Reasoning per decision

### 3.1 cargo-llvm-cov at 0.9.3

**Verified from `cargo llvm-cov --help` and runs.**

- Formats: `--json` (`llvm-cov export -format=text`), `--lcov`, `--cobertura`, `--codecov`,
  `--text`, `--html`; `--summary-only` only with `--json`, `--lcov` or `--cobertura`. `--output-path`
  for the file formats and `--text`; `--output-dir` for `--text` and `--html`. Mind: `--html
  --output-dir D` writes `D/html/`, and `--text --output-dir D` writes `D/text/` (a nesting I saw:
  `out/html/html/index.html`). `--show-missing-lines` prints a list of uncovered lines per file
  after the table. `--open`, `--show-instantiations`, `--coverage-watermark HIGH,LOW` (colours of
  the HTML only).
- `--no-report` then `report`: works. `report` reads the profile data of the last run. Two
  constraints: `--no-report` cannot be combined with `--no-clean` (error), and filters such as
  `--ignore-filename-regex` and `--remap-path-prefix` belong to the step that reports or builds
  as stated below, not to both.
- nextest: `cargo llvm-cov nextest [llvm-cov options] [nextest options]`. It honours
  `.config/nextest.toml`: the slow-group run printed `TRY 2 FAIL`, which is the default's
  `retries = 1`. **Both `-P slow` and `--profile slow` reach nextest** (the help lists `--profile`
  as a Cargo build profile, but after `nextest` it is passed through; the slow tests ran, 8 of
  8). `--no-fail-fast` and `--ignore-run-fail` exist.
- Doctests: `cargo llvm-cov nextest --doctests` is refused ("doctest is not supported for
  nextest"); `--doctests` alone prints "unstable ... requires nightly". Doctests need a nightly
  and a separate `cargo llvm-cov --doc` run (nextest's own coverage workflow does exactly that
  with `--no-report` twice and one `report --doctests`, verified). The pinned nightly is
  installed with `profile = "minimal"` and has `llvm-tools` only if mise.toml lists it; I did not
  test it.
- `--branch`: on stable it fails at the first compile with "the option `Z` is only accepted on the
  nightly compiler" (exit 101). Nightly only.
- `--fail-under-lines`, `-functions`, `-regions`, `--fail-under-file-lines`, `--fail-uncovered-*`:
  off by default. `cargo llvm-cov report` exits 0; with `--fail-under-lines 99` it exited 1. Not
  to be used.
- Exit codes seen: 0 on success; a failing test under nextest gives 100 from nextest and the
  tool's own error line (`exit status: 100`).
- `tests/`, benches, build scripts, examples: the tool excludes `tests/`, `examples/`, `benches/`
  by a default path rule (examples return with `--include-examples`); build scripts are left out
  unless `--include-build-script`. **Pitfall, observed:** with `--remap-path-prefix` the file
  names become relative (`crates/app/tests/slow.rs`) and the default exclusion of `tests/` no
  longer matched: three `tests/slow.rs` files appeared at 0 % and the total fell from 81.32 % to
  60.79 %. Adding `--ignore-filename-regex '(^|/)tests/'` to each `report` brought back 81.32 %.
  The mechanism (default rule needs a leading slash) is inferred; the effect is verified.
- `#[cfg(test)]` modules inside `src/` files are counted: test code is part of the lines. The
  figures are therefore higher than the "code under test" would show. This is a property of
  `llvm-cov`, not a choice we can make short of an ignore regex per file.
- Paths: the reports hold absolute paths unless the run uses `--remap-path-prefix`. For
  comparison between runs on different machines the relative form is needed.
- Stale objects: running `-p zganda-domain` after a workspace run left the other crates' objects
  in `target/llvm-cov-target`, and a later `report` listed them at 0 % or mixed. In CI the target
  is fresh; locally `cargo llvm-cov clean --workspace` first.
- Per-package breakdown: the table is per file; `summary.json` lists files with their lines,
  functions, regions. A per-crate figure is the file name's second component (`crates/<crate>/`).
  `jq` does it (it is installed by mise; `stall.yml` already uses `jq`).

**The slow group can be measured, and so can child processes.** The slow tests start programs
(`zganda-render`, `zganda-cli`, the window); those must be built with instrumentation and where
nextest finds them. `cargo llvm-cov nextest -P slow` alone failed two tests ("zganda-render is
missing"), because nextest builds a package's binaries only for that package's own tests. What
worked: build the binaries under the tool's environment, then run with `--no-clean`:

```sh
cargo llvm-cov clean --workspace
( source <(cargo llvm-cov show-env --sh 2>/dev/null)
  export CARGO_TARGET_DIR="$CARGO_LLVM_COV_TARGET_DIR/llvm-cov-target"
  cargo build --locked --workspace --bins )
cargo llvm-cov nextest --no-clean --locked --workspace -P slow
```

(In one shell, exporting the show-env variables made the later `cargo llvm-cov nextest` fail on
`cargo metadata` with the wrapper still set; the subshell avoids it.) The binary of the child
process writes its own `.profraw` through the inherited `LLVM_PROFILE_FILE`, so `zganda-render`
shows 60 % lines from the slow group alone. Fast then slow in one report (`--no-clean` on the
second run) gave 95.33 % of lines for the nine crates, against 81.32 % for the fast group.

**What is lost:** a program that ends by `abort` writes no profile. `zganda-test-abort` shows 0 %
in the slow run although `panic_aborts_in_each_place` passed; so do the lines that only run before
an abort. Nothing in the tool changes this (I did not try `LLVM_PROFILE_FILE` tricks or the
runtime's `__llvm_profile_write_file`; the first needs code in the program).

### 3.2 The crates that link Qt

**Verified; about fifteen minutes.** With `build/kde` in the scratch copy a symlink to the real
`build/kde` (read only), `mise exec` gave `ZGANDA_KDE_PREFIX` and Qt 6.12.1, Homebrew's clang as
`CXX`. `ZGANDA_GATE=1 cargo llvm-cov nextest --locked --workspace --no-fail-fast`: 24 tests passed
(`zganda-shim` 2 of them), the shell crate built in 33 s. The report lists the Rust files of
`shell`, `shim` and `test-abort`. Fast group alone: `shim/src/lib.rs` 100 %, the shell's seven
files 0 % (no fast test), `test-abort` 0 %. With `QT_QPA_PLATFORM=offscreen` and the slow group
(13 tests, all passed, 2 s): shell lines 72 to 100 % per file (`lib.rs` 91 %, `object.rs` 87 %,
`quicktest.rs` 93 %), obtained entirely through the programs the tests start. The code CXX-Qt
generates is not in the report (it is in `OUT_DIR`; I did not look why). C++ is not measured (the
tool offers `--include-ffi`, which needs a matching Clang; not tried). So "measuring them has not
been tried" can become: **the Rust of the Qt crates can be measured, on the host, with the KDE
prefix, and mainly through the slow group**; `test-abort` cannot. A scheduled job that measures
them must set up Qt and the KDE prefix as `slow.yml` does (about 100 lines of cache and install
steps), so I would leave them out of the weekly job at first.

### 3.3 cargo-mutants at 27.1.0

The documentation is in the crate's source (`~/.cargo/registry/src/*/cargo-mutants-27.1.0/book/`),
read there; options from `cargo mutants --help`.

- **Configuration:** `.cargo/mutants.toml` is read by default; `--config FILE`, `--no-config`;
  `cargo mutants --emit-schema=config` prints a JSON Schema. List options append to those given on
  the command line; scalars on the command line win. Not needed for the proposed command, because
  all options are on the recipe's line; a file would be useful if the project wants `exclude_globs`
  and `timeout_multiplier` kept beside the code. A decision for the developer.
- **Selecting:** `--package/-p` (repeatable), `--workspace`, `--file/-f` and `--exclude/-e`
  (**globs for files**, not packages: `--exclude zganda-shell` matched nothing and silently listed
  the shell's mutants), `--re/-F` and `--exclude-re/-E` (regexes on the names `--list` shows),
  `--in-diff/-D FILE`, `--shard k/n` (k from 0 to n-1), `--sharding slice|round-robin`,
  `--iterate`, `--skip-calls`, `--features`.
- **Running:** `--test-tool nextest|cargo`, `--jobs/-j`, `--timeout/-t`, `--timeout-multiplier`,
  `--minimum-test-timeout` (default 20 s; seen: "Auto-set test timeout to 20s"), `--build-timeout`,
  `--baseline run|skip`, `--in-place`, `--cap-lints`, `--profile` (Cargo profile), `--cargo-arg`,
  `--cargo-test-arg`, `--check`, `--error` (error value to return from `Result` functions),
  `--no-shuffle` (now the default; `--shuffle` randomises), `--output DIR` (creates
  `DIR/mutants.out`), `--list`, `--list-files`, `--json` (only with `--list`), `--diff` (with
  `--list`), `--line-col true|false` (only the names `--list` prints; `missed.txt` kept its
  `line:col` in my run), `--annotations none|auto|github` (GitHub annotations are on when
  `$GITHUB_ACTION` is set), `-v` print caught, `-V` print unviable.
- **Exit codes** (documentation, and every one seen except 3, 5, 6 and 70 verified): 0 all viable
  mutants caught (seen); **2 some mutants missed (seen, many times)**; 3 some tests timed out; **4
  the baseline fails (seen: a planted wrong expectation gave 4)**; 1 usage error; 5 and 6
  `--in-diff` problems; 70 internal error. The recipe above treats 0 and 2 as results. Whether 3
  (a timeout) is a result or a failure is the developer's choice; a timeout usually means a mutant
  made a loop endless, which is information, but it can also mean a loaded runner.
  **A trap, seen:** a run in which every mutant is unviable exits 0 ("No mutants were viable").
- **`mutants.out/`:** `mutants.json` (all generated mutants, with diffs), `outcomes.json`
  (counts, per-mutant phases and times, `cargo_mutants_version`; summary values `CaughtMutant`,
  `MissedMutant`, `Unviable`, `Timeout`, `Success` for the baseline), `caught.txt`, `missed.txt`,
  `timeout.txt`, `unviable.txt` (one mutant per line, `file:line:col: replace ...`), `diff/`
  (one diff per mutant), `log/` (the book says `logs/`; the directory is `log/`), `debug.log`,
  `lock.json`. A second run renames the old directory to `mutants.out.old`. The book says the
  format may change between versions. For comparison between weeks, names with line numbers move
  when code above them changes; `outcomes.json` has `package`, `function.function_name`,
  `replacement` and `genre` per mutant, and
  `jq -r '.outcomes[] | select(.summary=="MissedMutant") | .scenario.Mutant | [.package, .function.function_name, .replacement] | @tsv'`
  gives a line-independent key.
- **nextest and `.config/nextest.toml`:** honoured. The log of each mutant says
  `nextest profile: default`; with `--cargo-arg=--profile=mutants` it said `mutants` (verified,
  both). The tool copies the tree, `.config/` included. The book recommends keeping nextest's
  fail-fast on. **Effect of `retries = 1`:** a caught mutant's failing tests ran twice (`TRY 1
  FAIL`, `TRY 2 START`, `TRY 2 FAIL` in the log); the result is the same, the cost is more for
  tests that take time. `flaky-result = "fail"` changes nothing for a caught or a missed mutant
  (a failing test that passes on retry would count as a fail, so the mutant is caught). With
  the `mutants` profile above there was no `TRY 2`. The profile's `default-filter` is inherited
  ("not binary(slow)"), so mutants are judged by the fast group only.
- **`build.warnings = "deny"`: ruinous, verified.** With `CARGO_BUILD_WARNINGS=deny` all 6 mutants
  of `zganda-domain` and `zganda-app` became unviable ("warnings are denied by `build.warnings`
  configuration": for example `unused variable: bytes` when a body is replaced), exit status 0.
  `--cap-lints=true` did not help (same 6 unviable): Cargo's own denial acts on the warnings that
  remain. The earlier measurement ran with it unset and so must the recipe and the workflow; the
  mutation recipe must not take `{{cargo_gate}}`. The book (`lints.md`) says the same about strict
  lints and suggests `--cap-lints`; here that is not enough.
- **`#[mutants::skip]`:** needs the `mutants` crate as a regular dependency (not a dev
  dependency) of every crate that uses it, version 0.0.3 or later; `cfg_attr(test,
  mutants::skip)` is honoured whatever the condition says. Would the project's rule against
  suppressions treat it as one? It is an attribute in source that removes a finding from a tool,
  which is what rule 2 forbids by name for `allow`, `expect`, `qmllint` comments and ignore files;
  `tools/suppressions.ts` may or may not look for it (I did not read it for this). I would count it
  as a suppression, and also as a new dependency that rule 3 reserves to the developer. The same
  effect is available without source marks through `exclude_re` and `exclude_globs` in
  `.cargo/mutants.toml` (visible in one place, with a reason beside it, like a grant in
  `docs/ANALYZER-CONFIG.md`). The developer decides which.
- **Mutants that the fast group cannot kill.** 36 mutants over the seven non-Qt crates with
  mutants (kit and backend have none): 8 missed, 22 caught, 6 unviable, 29 s wall (baseline 3 s of
  build). Of the 8, five are in `cli::main`, `cli::run`, `render::main` and `runtime::ask_helper`,
  code the slow group's tests exercise (their lines are covered by the slow run), and one is
  `fuzz_one`, kept by decision. So **a person reading `missed.txt` must know the fast group is
  all that judged them**; a profile `mutants-slow` with `default-filter = "all()"` would judge
  them too, at the price of starting programs per mutant. Not tried.

### 3.4 Which crates

`--list` over the whole workspace: 74 mutants in 15 files. Without the three Qt crates (excluded by
`--exclude 'crates/<crate>/**'`): 36 in 7 files: `app` 3, `cli` 6, `domain` 3, `engine` 2,
`render` 2, `runtime` 18, `store` 2. `zganda-kit` and `zganda-backend` produce none. `--list`
failed nowhere, and the run of those 36 completed with exit 2 (29 s). The recipe's selection by
`--exclude` globs keeps new crates in by default, which is what I would want (the opposite of
today's three named `--package`). The Qt crates give 38 mutants more in shell, shim and
test-abort; I did not run them.

Run time, from the book (`shards.md`, `performance.md`, `parallelism.md`, `pr-diff.md`): the cost is
about the number of viable mutants times (incremental build plus the whole test run). The ways to
bound it, in the book's order: faster builds and tests (a `mutants` Cargo profile, no debug
symbols); `--jobs 2` or `3`, never in proportion to cores; shards over machines (`--shard k/n`, one
matrix job each, rule of thumb at least ten mutants per shard, 8 to 32 shards, `--baseline=skip`
when a previous step proved the tests pass); `--in-diff` for pull requests (the book warns it
misses regressions caused by edits elsewhere); a full run on a schedule. Today the full run costs
half a minute, so none of this is needed; the point is to write the workflow so that a shard
matrix can be added without a redesign. With the million-message fixtures and slow tests the cost
will grow: that is for later stages to measure.

### 3.5 The scheduled workflow

**GitHub's rules, verified from the page "Events that trigger workflows"** (read today):
POSIX cron, five fields, UTC unless a `timezone` is given; shortest interval five minutes;
`schedule` runs only on the default branch, from its latest commit; the workflow file must be on
the default branch; **a run can be delayed at the start of every hour and "some queued jobs may be
dropped" under load**, hence an odd minute (`17`); **"In a public repository, scheduled workflows
are automatically disabled when no repository activity has occurred in 60 days"**, re-enabled in
the Actions tab. (Whether the repository is public I cannot tell from here; `ci.yml` already has a
daily `schedule` and `stall.yml` and `renovate.yml` too, so any of them failing would show.)

**zizmor:** `zizmor --persona=auditor --no-config --no-ignores --offline` on the draft: "No
findings to report" (v1.33.1). It found nothing about `schedule`. `actionlint` accepted it
(with the repository's runner-label file). `pinact run --check --verify-comment` passed.

**Pattern from the repository:** `stall.yml` and `renovate.yml`: `permissions: {}` on the
workflow and per-job grants; `concurrency` with `cancel-in-progress: false`; runner
`ubuntu-26.04-arm`; `timeout-minutes`; a comment at the top that says who is told when a run fails
("a scheduled run's failure goes to whoever last edited the cron line"). `slow.yml` has the mise
set-up and the cache steps; the draft uses the mise action without them, because the two tools do
not need a prebuilt KDE prefix. mise's cache of tools is worth copying from `slow.yml` once the
run time shows it matters.

**Runner and tools on Linux arm64:** `cargo-llvm-cov` has `aarch64-unknown-linux-gnu` and `-musl`
prebuilt assets (verified); mise installs it through `aqua:taiki-e/cargo-llvm-cov`. `cargo-mutants`
v27.1.0 has **no** aarch64 asset (release has only `x86_64` for macOS, Windows and Linux,
verified), so mise's `cargo:` backend compiles it from source, as it did on this Mac; I did not
time that build on Linux (the OrbStack machine had both tools installed already; its `nproc` is
17). The `llvm-tools` component is in `mise.toml` for the stable toolchain (its comment, line 13;
read, not run on Linux). `taiki-e/install-action` (latest v2.90.17, 2026-12-08, verified) lists
`cargo-mutants` version 27.1.0 in its manifest but I did not check whether it has an aarch64
binary; it would be a new action to pin and the project already installs both tools by mise.

**How results are left:**

- `$GITHUB_STEP_SUMMARY`: Markdown, **1 MiB per step, 20 summaries shown per job**; a larger write
  fails the upload of that step's summary, without failing the step (documentation, verified).
  Per-crate table: about 10 lines; missed mutants: a few lines each. Cap the missed list at, say,
  the first 50 and name the artifact for the rest.
- `actions/upload-artifact`: latest v7.0.2 (2026-10-07), commit
  `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (verified with `gh api`; the same pin
  rust-bitcoin's workflow uses). `retention-days` minimum 1, maximum 90 unless the repository
  setting changes it; `if-no-files-found: error` is available; `overwrite` defaults to false, so
  each run's artifact needs its own name (`measure-${{ github.run_id }}`). `compression-level`
  default 6.
- Commit or post: nothing. Rules: the workflow has `permissions: {}`, no push without the
  developer. rust-bitcoin's weekly mutants job (below) opens an issue when `missed.txt` is not
  empty; that needs `issues: write` and posts; it is a policy question for the developer, and the
  `stall.yml` pattern (a failing run notifies) does not fit, because a missed mutant must not fail
  the run.

**Comparing this week with last, least machinery first:**

1. Nothing: two run pages' summaries open side by side. Works from day one; cost: none.
2. A step that prints the delta against the previous run's `coverage.json` and `missed.txt`
   (`gh run list --workflow measure.yml --status success --limit 1`, `gh run download`, `diff`).
   Needs `actions: read`; a dozen lines of shell in the workflow.
3. A history file on a branch or in a cache: needs `contents: write` or a push, which the rules
   forbid without the developer.
4. Codecov or Coveralls (lcov or Cobertura upload with a token; nextest and others do it): the
   best trend graphs, an outside service and a secret; the project sends nothing out by default.
   For mutation there is no equivalent service.

I recommend 1, with 2 held back until a reader asks for it.

### 3.6 How others do it

- **rust-bitcoin**, `.github/workflows/cron-weekly-cargo-mutants.yml` (verified): `schedule` Sundays
  at 00:00 and `workflow_dispatch`, `permissions: {}`, job grants `contents: read` and `issues:
  write`; installs cargo-mutants with `taiki-e/install-action`; `cargo mutants --in-place
  --no-shuffle`; uploads `mutants.out` as an artifact (`if: always()`); if `missed.txt` is not
  empty, opens an issue with the first ten missed mutants. It has the same pin style as this
  repository. The same project runs fuzzing, Kani, Miri and an audit as daily crons.
- **nextest**, `.github/workflows/coverage.yml` (verified): on pushes to `main` and on pull
  requests, not a schedule; `cargo llvm-cov --no-report nextest`, then `cargo llvm-cov --no-report
  --doc`, then one `cargo llvm-cov report --doctests --lcov`; lcov to Codecov; the job has
  `continue-on-error: true`, so it can never fail a merge (nightly Rust "might break").
- **cargo-mutants**' own repository (verified): `tests.yml` runs mutation on its own pull requests
  and pushes (`branch-mutants` job, `--in-diff` against `origin/main`), and its example workflows
  (in the crate's `examples/workflows/`: `basic.yml`, `in-diff.yml`, `sharded.yml`) show the shard
  matrix with `fail-fast: false`, `--baseline=skip`, `--in-place`, and the artifact upload of
  `mutants.out` per shard. Those examples fail the job on a missed mutant; ours must not.

### 3.7 QML

The register's entry (no free tool for QML coverage or mutation) is **out of date in two places**
(search today, with `gh api` for the repositories). `qoverage` (SanderVocke, GPL-3.0, Python
wheels, last release v0.1.14 on 2026-04-08) instruments QML files with Qt's `qmldom` for a simple
coverage report; it bundles a static `qmldom` for Linux x64 and for other platforms wants Qt and
`--qmldom` pointing at Qt's tool (Qt > 6.5.0 per its readme). `qmutant` (fihuza, MIT, Rust,
created 2026-09-30, 0 stars, v1.1.0 on 2026-10-01) mutates the JavaScript inside bindings,
functions and signal handlers, with 15 mutators, and runs a command such as
`QT_QPA_PLATFORM=offscreen qmltestrunner -input tests`; its only release asset is Linux x86_64 (a
source build on arm64 or macOS was not tried). A third prototype, `igouss/qmlcoverage`, is a QML
debug-service patch for Qt 6.12 and needs engine changes. I ran none of them. All are one-person
projects a few weeks or months old; Qt's own Coco is commercial. They could be evaluated later
against the register's reopening condition ("a free tool that runs on our platforms"): none runs
on macOS arm64 or Linux arm64 as released.

## 4. What the builds said

All in the scratch copy `.../scratchpad/stage2/coverage/repo`, from `mise exec`. Times are the
tool's own or `time`'s on this Mac.

| Command | Seen |
| --- | --- |
| `cargo llvm-cov nextest --locked --workspace --exclude zganda-shell --exclude zganda-shim --exclude zganda-test-abort` | 22 tests passed (this checkout has one more than the log's 21); table printed. Total: regions 79.38 %, functions 69.05 %, lines 81.32 %, branches `-` |
| `cargo llvm-cov report` with `--summary-only --json`, `--json`, `--lcov`, `--cobertura`, `--codecov`, `--html --output-dir`, `--text --output-dir`, `--lcov --summary-only`, each after one `--no-report` run | Exit 0 each. Sizes: summary.json 5,010 B; full json 103,564 B; lcov.info 27,869 B (the summary-only lcov 1,335 B); cobertura.xml 86,022 B; codecov.json 6,168 B; HTML 228 KB in 12 files; text 72 KB |
| The JSON | `llvm.coverage.json.export` version 3.1.0, per-file `summary`, absolute file names |
| `... --show-missing-lines` (report) | "Uncovered Lines:" lists per file, e.g. `cli/src/main.rs: 22-24, 27-28, 31, ...` |
| `cargo llvm-cov nextest ... -P slow` and `--profile slow` | Both reach nextest; 6 passed, 2 failed (`press_reaches_service_and_helper`, `prints_both_fields`: no `zganda-render` in the llvm-cov target); `TRY 2` seen (`retries = 1`); exit 100 |
| Binaries built by `cargo build --bins` under `show-env`, then `nextest --no-clean -P slow` | 8 of 8 passed in 2 s; lines 37.79 %; `render` 60 % from the child process alone |
| `--no-report` with `--no-clean` | "error: --no-report may not be used together with --no-clean" |
| Fast run with `--no-clean` after the slow run | merged: lines 95.33 %, regions 92.49 %, functions 84.52 % |
| `cargo llvm-cov report --fail-under-lines 99` | exit 1; the same without the flag, exit 0 |
| `--branch` | "error: the option `Z` is only accepted on the nightly compiler", compile fails, exit 101 |
| `--doctests` with nextest; `--doctests` alone | "doctest is not supported for nextest"; "--doctests option is unstable ... requires nightly" and a failing run |
| `nextest --remap-path-prefix` then `report` | file names relative (`crates/domain/src/lib.rs`); `tests/slow.rs` of three crates then at 0 %; total 60.79 %; with `--ignore-filename-regex '(^|/)tests/'` 81.32 % and nine files |
| Planted: a function `doubled` (3 lines) in `zganda-domain`, no test; `cargo llvm-cov nextest -p zganda-domain --show-missing-lines` | domain/lib.rs 92.11 % lines, 85.71 % functions; "Uncovered Lines: .../crates/domain/src/lib.rs: 49-51", which are the body of `doubled` |
| Qt crates: `ZGANDA_GATE=1 cargo llvm-cov nextest --locked --workspace --no-fail-fast` with `build/kde` a symlink to the real one | 24 tests passed; shell compiled 33 s; table with `shell/src/*.rs` 0 %, `shim/src/lib.rs` 100 %, `test-abort` 0 %; total 49.45 % lines |
| The same with `QT_QPA_PLATFORM=offscreen -P slow` (after instrumented `--bins`) | 13 of 13 passed in 2 s; shell files 72-100 % lines; `shim` 5 %; `test-abort` 0 % |
| `cargo mutants --list --workspace` | 74 mutants; excluding the Qt crates by `-e 'crates/<c>/**'`, 36; `--exclude zganda-shell` matched nothing (it is a file glob) |
| `cargo mutants --test-tool=nextest --package zganda-domain --output D` | exit 2; "3 mutants tested in 4s: 1 missed, 1 caught, 1 unviable"; baseline "2s build + 0s test"; `D/mutants.out/` with `caught.txt` (the `Display::fmt` mutant), `missed.txt` (`fuzz_one` with `()`), `unviable.txt` (`parse` with `Ok(Default::default())`), empty `timeout.txt`, `outcomes.json` 6,489 B, `mutants.json` 5,063 B, `diff/` 3, `log/` 4, `debug.log` 17,504 B |
| The same under `CARGO_BUILD_WARNINGS=deny`, with and without `--cap-lints=true` | "6 mutants tested in 4s: 6 unviable"; "No mutants were viable"; exit 0 |
| Nextest profile in the mutant logs | `nextest profile: default`, with `TRY 2` lines; with a scratch `[profile.mutants]` (retries 0) and `--cargo-arg=--profile=mutants`: `nextest profile: mutants`, no `TRY 2` |
| Planted weak test: `is_even` with a test asserting only `is_even(2)` | "8 mutants tested in 6s: 2 missed, 5 caught, 1 unviable"; missed: `replace is_even -> bool with true`; the other four mutants of `is_even` (`false`, `==` to `!=`, `%` to `/`, `%` to `+`) caught; exit 2. With `assert!(!is_even(PlaceholderCount(3)))` added: 6 caught, `fuzz_one` missed only; `--exclude-re fuzz_one`: all caught, exit 0 |
| A planted wrong expectation (`PlaceholderCount(43)`) | "cargo test failed in an unmutated tree, so no mutants were tested"; exit 4 |
| `--shard 0/3`, `1/3`, `2/3` on `zganda-domain` | 3, 3, 2 mutants (8 in all); `--in-diff` of the planted change listed only the five `is_even` mutants |
| `just mutation` over the workspace without Qt crates (recipe in section 1) | 36 mutants: 8 missed, 22 caught, 6 unviable in 29 s; recipe exit 0; `target/measure/mutants.out` under 1 MB |
| `just coverage` (recipe) | total 60.79 % because `--ignore-filename-regex` was given to the run only; `report` with the regex and `--remap-path-prefix` gave 81.32 %, nine files. The recipe in section 1 has the regex on each `report` |
| `actionlint -config-file .github/actionlint.yaml measure.yml`; `zizmor --persona=auditor --no-config --no-ignores --offline`; `pinact run --check --verify-comment` | all clean (without the config file actionlint rejects the label `ubuntu-26.04-arm`, as in any copy outside the repository's tree) |

## 5. Conflicts with the rules, pitfalls, unmeasured, the developer's choices, sources

**Conflicts and strains.**

- Rule 2: `#[mutants::skip]` is an in-source suppression and a new dependency (section 3.3); the
  config-file route avoids both. Rule 3: the `mutants` crate would need the developer's approval.
- `TESTING.md` rule 16 says a surviving mutant in a pure crate "is read by a person". The proposed
  workflow leaves the list where a person can read it; nothing forces the reading.
- The recipes must not use `{{cargo_gate}}` (`build.warnings = "deny"`): it makes every mutant
  unviable and the run exit 0. A new `just ci` mirror check (`tools/mirror.ts`) may insist that
  recipes appear in `ci.yml`; `coverage` and `mutation` are meant not to be in the gate, so that
  script may need to be told, which is the developer's call (I did not read it).
- Today's `docs/TESTING.md` commands (`--package zganda-domain --package zganda-kit --package
  zganda-app --output target/`) write `mutants.out` straight under `target/`, and name three
  crates; the proposal changes both.

**Pitfalls (all seen unless marked).**

1. `--remap-path-prefix` makes the default `tests/` exclusion miss; give `--ignore-filename-regex
   '(^|/)tests/'` on every `report` call.
2. Report filters are per call: the regex given to the run alone changed nothing in `report`.
3. Stale objects: `-p` after a workspace run mixes crates. Clean first locally; CI starts fresh.
4. `--exclude` of cargo-mutants is a file glob, not a package.
5. All-unviable runs exit 0.
6. Under `build.warnings = "deny"` all mutants are unviable.
7. `retries = 1` doubles the cost of each failing test of a caught mutant; use a profile.
8. Children that call `abort` leave no profile, so the abort tests' crate shows 0 %.
9. `cargo llvm-cov nextest -P slow` needs the child binaries built under the tool's
   environment; a plain run fails two tests.
10. Test code inside `src/` (`#[cfg(test)]` modules) counts as lines.
11. Names in `missed.txt` carry line and column and move; key by function name.
12. cargo-mutants has no prebuilt aarch64 binary: the weekly job compiles it (not timed on Linux).
13. The book names `logs/`; the directory is `log/`.

**Unmeasured.** Any run on Linux arm64 (the OrbStack machine and CI); the time to compile
cargo-mutants there; whether the pinned nightly has `llvm-tools` (doctest coverage); `--jobs`
above 1; mutation of the Qt crates and of the slow group; `--in-diff` against a real pull request;
the artifact and summary steps of the workflow (a real GitHub run: the brief forbids starting
one); the size of the summary with the real tables; `--include-ffi` for the C++; the QML tools;
whether the repository is public (60-day rule); `tools/suppressions.ts`'s and `tools/mirror.ts`'s
reaction to the new recipes; the `jq` table of per-crate figures beyond a test of the one-liner on
a relative-path summary.

**Choices that are the developer's.**

1. Whether `.cargo/mutants.toml` exists, or the command line carries everything.
2. `#[mutants::skip]` (not recommended) or `exclude_re` and `exclude_globs` in the config file.
3. Whether exit 3 (timeouts) is a result or a failure for the recipe.
4. Whether mutation also runs the slow group (a second nextest profile); and whether coverage
   merges the fast and slow runs (95 % against 81 %) or stays the fast group's.
5. Whether the Qt crates join the weekly job (Qt and KDE set-up) or only a manual run.
6. How a run is compared: summaries by eye, a delta step, an issue like rust-bitcoin's, or Codecov.
7. Whether coverage and mutation are one job or two (two jobs run in parallel; mutation's cost
   will grow first, and a shard matrix needs a job of its own).
8. A weekly cadence against daily; the 60-day rule is met by any repository activity.

**Sources.**

- `cargo llvm-cov --help`, `report --help`, `nextest --help`, run at 0.9.3 (verified).
- cargo-mutants 27.1.0 source and book: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cargo-mutants-27.1.0/book/src/`
  (`exit-codes.md`, `nextest.md`, `mutants-out.md`, `config-file.md`, `lints.md`, `attrs.md`,
  `skip.md`, `shards.md`, `in-diff.md`, `ci.md`, `performance.md`, `parallelism.md`,
  `timeouts.md`) and `examples/workflows/sharded.yml`; `cargo mutants --help`.
- https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows
  (schedule section), https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands
  (job summary limits, via search snippet), `actions/upload-artifact`'s `action.yml` (inputs,
  retention) and its release v7.0.2.
- https://crates.io/api/v1/crates/{cargo-llvm-cov,cargo-mutants,cargo-tarpaulin,grcov,mutagen}.
- Release assets: https://github.com/sourcefrog/cargo-mutants (v27.1.0),
  https://github.com/taiki-e/cargo-llvm-cov (v0.9.3).
- https://github.com/rust-bitcoin/rust-bitcoin `.github/workflows/cron-weekly-cargo-mutants.yml`,
  https://github.com/nextest-rs/nextest `.github/workflows/coverage.yml`,
  https://github.com/sourcefrog/cargo-mutants `.github/workflows/tests.yml`.
- https://github.com/SanderVocke/qoverage, https://github.com/fihuza/qmutant,
  https://github.com/igouss/qmlcoverage; https://www.qt.io/quality-assurance/coco (commercial).
- The repository's `docs/TESTING.md`, `docs/REGISTER.md` (the QML entry), `.config/nextest.toml`,
  `.cargo/config.toml`, `mise.toml`, `justfile`, `.github/workflows/{stall,renovate,slow}.yml`.
