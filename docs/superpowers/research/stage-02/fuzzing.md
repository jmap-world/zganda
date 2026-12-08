# Stage 2 research: the fuzzer's recipe, workflow, corpus and replay

Researched on 2026-12-09. "Verified" means read in a source file or run today; "recalled" means
memory, unchecked. Every build was made in a scratch clone of the branch
`stage-02-verification-toolkit` (commit `d8ba537`) under the researcher's scratch directory, or in
a second clone on the Linux machine, removed afterwards. Nothing in the repository was changed
except this file.

## 1. What I would propose

### The shape

```text
fuzz/                       the cargo-fuzz crate (outside the workspace, as today)
  fuzz_targets/<target>.rs
  corpus/<target>/          small, reviewed seed inputs and kept discoveries; tracked
  regressions/<target>/     every input that once crashed, as cargo-fuzz named it; tracked
  artifacts/ coverage/      written by cargo-fuzz; stay ignored
crates/fuzz-replay/         a workspace crate, `zganda-fuzz-replay`, which may read files
  tests/replay.rs           one test per file of corpus/ and regressions/, on stable
```

Three changes to what exists: `fuzz/corpus/` leaves `.gitignore` (the comment there already says
the corpus is kept once a replay of it runs in the tests); `REUSE.toml` gets one annotation for
`fuzz/corpus/**` and `fuzz/regressions/**`, since the files are bytes that can hold no header;
`deny.toml` gets the two edges below.

### The recipes (`justfile`)

```sh
just fuzz                          # every target, 60 s each, address sanitizer
just fuzz placeholder_count 600    # one target, 600 s
just fuzz-min                      # cargo fuzz cmin on every target's corpus
```

`just fuzz <target|all> <seconds> <sanitizer>` takes its arguments as exported variables
(`fuzz $target="all" $seconds="60" $sanitizer="address":`), so that nothing a caller types is
pasted into the script text. It refuses a target `cargo fuzz list` does not name and a `seconds`
that is not digits, finds the nightly's name with `mise ls --json rust | jq …` (so the date stays
written once, in `mise.toml`), runs `cargo +<nightly> fuzz run` once per target with
`-max_total_time`, `-rss_limit_mb=2048` and `-timeout=10`, and carries on after a crash so that
`all` gives every target its time; it exits 1 when any target failed. The script I ran is in
section 4. cargo-fuzz has no "all", so the loop is the recipe's.

### The replay

`crates/fuzz-replay` has one test target, `tests/replay.rs`, with `harness = false` and
`libtest-mimic` (already decided, already in `Cargo.lock`). It lists `fuzz/corpus/<target>/` and
`fuzz/regressions/<target>/` for each target in a table of `(name, fn(&[u8]))`, and makes one
`Trial` per file. A failure names the file:

```text
FAIL zganda-fuzz-replay::replay placeholder_count::regressions::crash-487121b1…
    test panicked: planted
```

The table is the one place a new target is added to (one line: its name and its `fuzz_one`).
The crate depends on the pure crates as a development dependency and on nothing else new;
`[lints] workspace = true`; no `clippy.toml` of its own (as `zganda-bench`), so the pure crates'
`std::fs` ban does not reach it.

### The workflow (`.github/workflows/fuzz.yml`, on request)

`workflow_dispatch` with three inputs (`target`, `seconds`, `sanitizer`), one job on
`ubuntu-26.04-arm`, `permissions: {}` at the top and `contents: read` on the job. The inputs go
into `env:` and from there into the recipe's arguments, never into the script text. It installs
only what the recipe needs, `mise install just jq rust cargo:cargo-fuzz` (through the action's
`install_args`), runs `just fuzz`, and uploads two artifacts with `if: !cancelled()`: the
crashes (`fuzz/artifacts/`) and the corpus as it ended (`fuzz/corpus/`). It opens no pull request.
A person downloads the artifacts, runs `just fuzz-min`, reads the files, and commits the ones
worth keeping. A crash is promoted by copying it to `fuzz/regressions/<target>/` with its name.
The complete file I linted is in section 4.

### Promoting a crash

1. `just fuzz` prints `fuzz/artifacts/<target>/crash-<sha1>`; `cargo fuzz tmin` gives
   `minimized-from-<sha1>`.
2. Copy the file you want to `fuzz/regressions/<target>/` unchanged; the name is a SHA-1 of the
   content, so the same crash found twice is one file.
3. Fix the code; `just test` now replays the file in the fast group. Add a named example test
   for what it found when the bug is worth a sentence (as rule 3 of `docs/TESTING.md` says for
   properties).

## 2. The field

### Replaying a directory of files on stable

Facts from `crates.io`, the registry sources and builds of today. "New crates" is the growth of
`Cargo.lock` of the repository.

| Candidate | Version, date | Releases in 12 months | Owners | Licence | Unsafe | New crates | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Hand-written `libtest-mimic` harness | 0.8.2, 2026-03-16 | 1 | LukasKalbertodt, rust-bus | MIT/Apache-2.0 | `forbid(unsafe_code)` | 0 (already decided, in the lock) | **Recommended.** About 45 lines; clean on the lints at the first honest try; one named test per file |
| `datatest-stable` | 0.3.3, 2025-09-29 | 0; README badge "passively-maintained" | sunshowers, bmwill, nextest-bot (nextest authors) | MIT OR Apache-2.0 | `forbid(unsafe_code)` | 5: `bit-set`, `bit-vec`, `camino`, `datatest-stable`, `fancy-regex` | Works and names the file, but adds five crates for 15 lines saved; forces a `Result` return and a by-value `Vec<u8>`, which two pedantic lints reject (see section 4); name has no directory part |
| One `#[test]` looping over the directory | none | none | none | none | none | 0 | Works, 0.05 s for 2,000 files, but one result for all: a failure is one test and the list of bad files is in a message; no per-file retry or selection |
| `rstest` `#[files]` | 0.29.1, 2026-11-29 | 4 | la10736 | MIT OR Apache-2.0 | none in its source | 3 (`rstest`, `rstest_macros`, `relative-path`) | Rejected: a file added to the directory is not listed until the crate is rebuilt (seen); test names are mangled (`path_2__UP__UP_fuzz_corpus_…`) |
| `dir-test` | 0.4.1, 2024-12-04 | 0 | Y-Nak | Apache-2.0 | not counted | 2 (`dir-test`, `dir-test-macros`) | Rejected: it reads each file as UTF-8 at compile time; one non-UTF-8 corpus file is a compile error (seen) |
| `test-generator` | 0.3.1, 2022-12-08 | 0 | frehberg | MIT/Apache-2.0 | not counted | not built | Not tried: no release for four years, and it is a macro of the `rstest`/`dir-test` kind, with the stale-listing problem |
| `include_bytes!` per file, or `include_dir` | `include_dir` 0.7.4, 2024-06-17 | 0 | Michael-F-Bryan | MIT | not counted | 1 | Not built. The corpus becomes part of the test binary: every corpus change recompiles the test crate, the list is fixed at compile time, and `large_include_file` is on (its default limit is recalled as about 1 MB). regex-automata does it for a handful of crash files, each with a comment, which suits a few files, not a corpus |

RustSec: the advisory-db repository holds no directory for any of these crates (`404` from the
GitHub contents API for `crates/<name>` today). `cargo deny --locked check` on the scratch tree
with the recommended crate says `advisories ok, bans ok, licenses ok, sources ok`.

None of them starts threads of its own beyond `libtest-mimic`'s test threads, which `nextest`
turns off by running one process per test. `libtest-mimic` and `datatest-stable` read the process
arguments and the environment (`datatest-stable` reads `NEXTEST`, `NEXTEST_EXECUTION_MODE` and
`__DATATEST_CWD`, seen in `runner.rs`). Windows: `datatest-stable` documents `/` in relative
paths on every platform; `libtest-mimic` has no platform statement (`docs/DEPENDENCIES.md`); the
corpus replay does nothing but read files, so I expect no Windows issue (not tried).

### Where to put the replay

| Place | Result on a scratch build |
| --- | --- |
| A test in `crates/domain/tests/` | **Does not build.** `clippy.toml`'s ban applies to every target of the crate: `use of a disallowed method std::fs::read … a pure crate performs no I/O`, and `tests_outside_test_module` fires on a bare `#[test]` in `tests/`. Only the exact listed items are banned, so `fs::read_dir` passes, but nothing reads the bytes without `File::open` or `fs::read`; to go round it would be to evade the ban |
| The fuzz crate itself, `fuzz/tests/replay.rs` | Builds, clippy-clean and runs on stable (`libfuzzer-sys` compiles its C++ on stable and links into a test). But the crate is outside the workspace: `cargo nextest run --workspace` and `just test` do not reach it, so the gate needs a second invocation, a second lock file and `fuzz/deny.toml`, and the fast group builds libFuzzer's C++ |
| **A new workspace crate `zganda-fuzz-replay`** | Builds, clippy-clean under `build.warnings="deny"`, `cargo fmt`, `cargo doc` clean, runs in `just test` with the rest. Same pattern as `zganda-bench`, which exists for the same reason (its manifest says the pure crates' `clippy.toml` forbids what a harness does) |
| Each parser's own crate, through `tests/` with a different harness | Same ban as the first row; no crate-level way to lift it |

### The edges `deny.toml` needs for a new crate

Two entries, both seen to take `cargo deny --locked check bans` from `FAILED` to `ok`:

1. `zganda-fuzz-replay` in the `wrappers` of `zganda-domain` (and, later, of each pure crate it
   replays: `zganda-kit`, `zganda-app` as the targets arrive). Without it: `crate
   'zganda-domain = 0.0.0' is explicitly banned`, naming the dev-dependency.
2. `{ crate = "zganda-fuzz-replay", wrappers = ["zganda-no-dependents"] }`, so that nothing
   depends on it.

### The sanitizers, on Linux arm64 (nightly of `mise.toml`, minimal profile)

| `--sanitizer` | Result (verified, `zganda-linux`, 5 s each) |
| --- | --- |
| `address` (default) | Works; 1.3 million executions per second (section 4) |
| `none` | Works; 16.1 million runs in 6 s |
| `leak` | Works; 6.1 million runs in 6 s |
| `thread` | Fails: `mixing -Zsanitizer will cause an ABI mismatch in crate zganda_domain` (the standard library is not rebuilt) |
| `memory` | Fails: `…/lib/rustlib/src/rust/library/Cargo.lock does not exist … rustup component add rust-src` (cargo-fuzz adds `-Zbuild-std` for it) |

So the nightly entry in `mise.toml` has no `rust-src`, which `thread` and `memory` both need
(`thread` also needs `-Zbuild-std`, passed by `--build-std`, which I did not try). The workflow's
`sanitizer` input should offer `address`, `leak`, `none` unless the developer adds `rust-src` to
the nightly's components.

## 3. Reasoning per decision

### 3.1 cargo-fuzz 0.13.2 and libFuzzer: what matters here

All verified from `cargo-fuzz-0.13.2/src/` (in `~/.cargo/registry/src/`), `libfuzzer-sys-0.4.13`,
and runs.

**Subcommands** (`src/options/`): `init`, `add`, `build`, `check`, `list`, `fmt`, `run`, `cmin`,
`tmin`, `coverage`. There is no "all targets": `run`, `cmin`, `tmin`, `coverage` and `fmt` each
take one target name. `list` prints one name per line.

**Where it looks.** `--fuzz-dir <path>` is on every subcommand; without it cargo-fuzz walks up
from the working directory to the first `Cargo.toml` that is not a cargo-fuzz manifest and uses
`<that directory>/fuzz`. Run from `crates/domain` it fails (`No such file or directory`); from
the root, or with `--fuzz-dir ../../fuzz`, it works (seen). `--target-dir` is a build option of
`build`, `run`, `cmin`, `tmin`, `coverage` and `fmt`.

**Paths.** Corpus `fuzz/corpus/<target>/` (created if missing; a positional argument after the
target replaces it with other directories or files, and the first directory receives new
inputs); crash and timeout files in `fuzz/artifacts/<target>/`, through
`-artifact_prefix=<dir>/` which cargo-fuzz puts first on the command line; coverage in
`fuzz/coverage/<target>/{raw/,coverage.profdata}`. The build output is `fuzz/target/<triple>/release/`.

**Build options that matter:** `-s/--sanitizer address|leak|memory|thread|none` (default
`address`); `-D/--dev` and `-O/--release` (the default is release with debug assertions and
overflow checks, and `debug=line-tables-only`); `-a/--debug-assertions`; `--build-std` and
`-c/--careful` (build the standard library too; implied by `memory`); `--no-trace-compares`,
`--trace-div`, `--trace-gep`; `--no-cfg-fuzzing` (the default sets `--cfg fuzzing`);
`--disable-branch-folding` (on by default: it sets `-simplifycfg-branch-fold-threshold=0`);
`--strip-dead-code`; `--codegen-units` (1 in release); `--features`, `--all-features`,
`--no-default-features`; `--target <triple>`; `-Z <flag>`. It sets `RUSTFLAGS` itself and
appends the caller's `RUSTFLAGS` after, and sets `ASAN_OPTIONS=detect_odr_violation=0`. It passes
no `--locked` and no `--config`; `CARGO_BUILD_WARNINGS=deny` in the environment is how the
recipe denies warnings (this is what `docs/TESTING.md` says and I used it). An out-of-date
`fuzz/Cargo.lock` would be rewritten silently by a run; I know no switch for that (not found).

**Run options.** `-j/--jobs N` adds `-fork=N` after the corpus. Everything after `--` goes to the
binary. From `-help=1` of the built binary (verified), defaults and meanings:

| Option | Default | What it does |
| --- | --- | --- |
| `-max_total_time=N` | 0 (no limit) | Seconds to fuzz, then exit 0 |
| `-runs=N` | -1 (infinite) | `-runs=0` runs only the seed corpus: a replay (below) |
| `-max_len=N` | 0: guessed; the run printed `-max_len is not provided; … 4096` | Cap on input length; corpus files are truncated to it |
| `-timeout=N` | 1200 s | A unit running longer aborts; exit code 70 (`-timeout_exitcode`) |
| `-rss_limit_mb=N` | 2048 | Exit when RSS passes it |
| `-malloc_limit_mb=N` | 0: same as the RSS limit | |
| `-seed=N` | 0: random | Reproducible mutation order (accepted; I did not compare two runs) |
| `-dict=file` | none | Dictionary (section 3.6) |
| `-fork=N` | 0 | N parallel children; see the warning below |
| `-merge=1 NEW OLD…` | 0 | Merge interesting inputs into `NEW`; what `cmin` uses |
| `-minimize_crash=1` | 0 | What `tmin` uses, with `-runs=` |
| `-artifact_prefix=dir/` | set by cargo-fuzz | Where crash files go; a later one on the command line overrides |
| `-exact_artifact_path=file` | none | One crash file with an exact name, no hash |
| `-error_exitcode` | 77 | Exit code of a libFuzzer-detected failure |
| `-ignore_crashes` | 0 | Fork mode: keep going after a crash |
| `-jobs=N -workers=M` | 0 | The older parallel mode; writes `fuzz-<n>.log` in the working directory (seen) |
| `-only_ascii=1` | 0 | |

**Exit codes (seen).** A run that ends by time or by `-runs`: 0. A crash found: the fuzz binary
exits 77 and cargo-fuzz prints `Failing input`, the `Debug` form of the input, `Reproduce with`
and `Minimize test case with`, and exits **1**. A timeout is 70 by the option's text (not run).
`tmin` exits 0 and writes `minimized-from-<sha1>` beside the crash. `cmin` exits 0 and replaces
the corpus directory; it moves the old one into a temporary directory that is deleted.

**Warning: fork mode hides a crash from the exit code (seen).** With `--jobs 2` (`-fork=2`) the
planted panic was found, written to `fuzz/artifacts/…/crash-…` and printed, and both libFuzzer
and cargo-fuzz exited **0**. A recipe or workflow that uses `--jobs` must look in
`fuzz/artifacts/<target>/` instead of trusting the status, or leave `--jobs` out. I propose
leaving it out: one target on one core runs 1.3–1.6 million executions per second, and the
workflow can run targets one after another.

**`cmin` drops a crashing input silently (seen).** A file `zg!` put into the corpus with the
planted panic active: `cmin` printed `deadly signal` from the merge, finished, and the file was
gone (45 files in, 39 out). A crash left in `corpus/` is lost at the next `cmin`. That is the
reason for a separate `regressions/` directory.

**Replay with the fuzzer (seen).** `cargo fuzz run <target> -- -runs=0` read the 34 corpus files
and printed `Done 35 runs`, exit 0; `cargo fuzz run <target> <file>` runs one file ("Executed …
in 0 ms … fuzzing was not performed"). `cargo fuzz fmt <target> <file>` printed the `Debug` form
(`[50, 50]`). These need the nightly; the stable replay in the fast group does not.

**`coverage` needs more than the pinned nightly has (seen).** `cargo fuzz coverage` built and ran,
then failed on `…/nightly-2026-12-05-…/lib/rustlib/aarch64-apple-darwin/bin/llvm-profdata: No
such file or directory`: the minimal profile has no `llvm-tools`. `--llvm-path` can point at
another LLVM, but its version must match the compiler's LLVM, so that is not a quiet fix. Adding
`llvm-tools` to the nightly's `components` would make it work; that is the developer's choice,
and the stage's coverage recipe is `cargo-llvm-cov`, which uses the stable toolchain.

**Memory over a run (seen).** RSS rose to 576 MB at 16 million runs and stayed at 576 MB at 33
million (macOS), and 558 MB at 40 million (Linux): it levels off, so the 2048 MB limit is not
reached by a long run of this target. The cause is not established (AddressSanitizer's
quarantine is my guess).

### 3.2 The corpus in git

What well-run projects do (all from the repositories' trees and files today, via the GitHub API):

| Project | Corpus | Crashes and regressions | Time and CI |
| --- | --- | --- | --- |
| rustls (`rustls/rustls`, `fuzz/`) | In the repository: 512 files, 453,319 bytes in four targets (`message` 502, `server` 4, `client` 2, `unbuffered` 4), named like `Alert.10280050250016901720.bin`. `fuzz/.gitignore` ignores `target` and `artifacts` only; the README says `git clean --interactive -- ./corpus` removes generated files | Not found in the tree | `cifuzz.yml` on every pull request: OSS-Fuzz's CIFuzz, `fuzz-seconds: 150`, then `actions/upload-artifact` of `./out/artifacts` on failure. README: `cargo fuzz run message -- -max_total_time=120` |
| rust-lang/regex (`fuzz/`) | Not in the repository: `fuzz/.gitignore` has `target`, `corpus`, `artifacts`, `coverage` | `fuzz/regressions/clusterfuzz-testcase-minimized-<target>-<id>`: 17 files, from OSS-Fuzz, one per bug. In `regex-automata/tests/fuzz/testdata/`, `deserialize_dense_crash-<sha1>` and `…_minimized-from-<sha1>` (the names cargo-fuzz writes), each used by a `#[test]` with `include_bytes!` and a comment saying what the bug was | OSS-Fuzz builds with `fuzz/oss-fuzz-build.sh` |
| Stalwart mail-parser (`fuzz/`) | Not in the repository (`.gitignore`: `target corpus artifacts`) | none | One hand-written dictionary, `fuzz/mime.dict` (`"\x0d\x0a"`, `"--"`, `": "`, …), the one thing it keeps for the fuzzer |
| rust-analyzer (`crates/syntax/fuzz`) | Not in the repository | `crates/syntax/test_data/parser/fuzz-failures/NNNN.rs`: crashes kept as ordinary parser test data, read by the parser's own test | `fuzz.yml`: weekly and on request; it only builds (`cargo install --locked cargo-fuzz`, `cargo +nightly fuzz build`), runs nothing |
| Wasmtime (`fuzz/`) | Not in the repository (`.gitignore`: `artifacts`, `corpus`) | regression files appear as test inputs (`fuzzbug-60035.clif` in Cranelift's file tests) | OSS-Fuzz; a safety warning in the README |

Pattern: a corpus in git is the exception (rustls, which also feeds OSS-Fuzz's seed corpus);
most projects keep the corpus in the fuzzing service and keep **only crashes** in the repository,
replayed as ordinary tests. The proposal here is both: a small reviewed corpus and every crash.

What keeps a committed corpus small, with what I measured:

- `cmin` (`-merge=1`): on 35 files from a 20-second run it kept 34 files and 375 bytes; the
  corpus of this target is tiny because the law is tiny. Real targets will not be.
- `-max_len=<n>` in the recipe or the target's `.options`, so the fuzzer does not grow inputs
  past what the parser needs. Not set by the recipe I wrote (libFuzzer's guess was 4096); I would
  set it per target, once a target exists to measure.
- Hand-written seed files (the 8 files I used: `0`, `42`, `4294967295`, `4294967296`, empty,
  `\xff\xfe`, `+7`, `-1`). They are reviewed by reading, they have meaningful names, and they
  need no tool.
- A dictionary for formats with keywords (section 3.6).
- A count cap. Each replayed file is one process under `nextest`: 2,000 files cost 2.6 s with the
  recommended harness and 1.7 s with `datatest-stable`, against 0.05 s for one looping test
  (section 4). The fast profile stops a single test at 5 s, a whole run at 2 minutes
  (`.config/nextest.toml`), and `just ci` runs on a tight loop. A cap of a few hundred files and
  about 1 MiB per target is my suggestion; the number is the developer's. No script can enforce
  it (rule 2); it is a review rule, or the replay harness may fail when it sees more files than
  a number in its table, which is a test, not a script.

Naming. libFuzzer names a file by the SHA-1 of its content, so `cmin` and a second run cannot
make duplicates. Keep that name: hand-written seeds keep names that say what they are. A crash
keeps `crash-<sha1>`; its minimised form keeps `minimized-from-<sha1>`.

REUSE and the other checks, tried on a committed corpus in the scratch tree (all seen):

- `reuse lint` fails on every corpus file (`MISSING COPYRIGHT AND LICENSING INFORMATION`) and
  passes (`186 / 186`) with one `[[annotations]]` entry for `fuzz/corpus/**` and
  `fuzz/regressions/**` (a zero-byte file needs none).
- `betterleaks git …`: `no leaks found`, 3.7 MB scanned, with the committed files.
- `just suppressions` (`bun tools/suppressions.ts`) uses `git grep -I`, which skips binary files
  and reads text ones: a **text** corpus file that contains `#[allow(` or `qmllint disable` and so
  on would be reported as a suppression. Not tripped by this corpus; a mail corpus could. If it
  happens, the file is changed, not the check.
- Rule 10: the corpus is synthetic and must stay so. A fuzzer writes what it finds into
  `fuzz/corpus/`; the person who commits reads each file.

### 3.3 Replay on stable

Recommended: a `libtest-mimic` harness, hand-written (section 1). Strongest alternative:
`datatest-stable`.

Why `libtest-mimic`: it is already decided and in the lock file (`zganda-shell`'s slow test uses
it, so the pattern, `Arguments::from_args`, `Trial::test`, `exit_code`, exists); it costs no new
crate; the harness is plain Rust that sits under the project's lints; the test name is chosen by
us (`placeholder_count::corpus::empty`, `…::regressions::crash-487121b1…`), so it carries the
kind of file and nextest's filter expressions can select `regressions`. A directory that cannot be
read becomes one failing test, not a silent pass (the harness code does that in `main`), which
matters because a corpus replay that finds no directory and runs nothing would pass.

Why not `datatest-stable`, fairly: it is by the nextest authors, it reads the directory at
`--list` time just as ours does (new files are seen without a rebuild, seen), it is 15 lines
(`datatest_stable::harness! { { test = f, root = "…" } }`), and it passes the file's path. Against
it, on this build: five new crates (`camino`, `fancy-regex`, `bit-set`, `bit-vec` and itself)
for a regex we do not need; no release in 12 months and the README badge "passively-maintained";
the test function's signature is fixed (`fn(&Path) -> Result<()>` or `fn(&Path, Vec<u8>) ->
Result<()>`), and my first try with the byte-reading form drew two pedantic lints
(`needless_pass_by_value`, `unnecessary_wraps`) that need the reshaping I did (read the file
inside, take a `&Path`, `?` the read); the test name is `<function>::<relative path>` with no
directory prefix, so the same function over two directories gives names that could collide
(the file names in the two did not). If a second harness of this kind appears in a later stage
(snapshots from a directory), the choice can be looked at again; with one use it does not pay.

What a failure names, in both: the file (seen, above). How nextest lists it: one line per file,
`zganda-fuzz-replay::replay placeholder_count::corpus::zero` (seen, `cargo nextest list`). Under
the fast profile (`retries = 1`, `flaky-result = "fail"`) a failing replay is run twice and
reported `TRY 2 FAIL` (seen); that is the project's rule and costs nothing here.

`include_bytes!` or `include_dir`: not recommended, see the table.

### 3.4 Which crate replays

A workspace crate of its own, in `crates/fuzz-replay` (name `zganda-fuzz-replay`). It is the only
option of the four that builds under the pure crates' ban and is also reached by `just test`.
Its cost: one manifest, one table to extend per target, and two `deny.toml` entries per target
crate it replays. The strongest alternative is the replay inside `fuzz/`: it needs no new
manifest in the workspace and `fuzz_one`'s callers sit side by side, but it is outside
`--workspace`, so the fast group would need a separate command and the gate would build
`libfuzzer-sys` in the fast path; and a later stage's reading of "the fast group covers
everything" (rule 17) would then need a footnote. I prefer the workspace crate.

Naming and shape against the rules: `docs/TESTING.md` rule 12 says each crate has one integration
test binary and `tests/slow.rs` for slow tests; this crate's one binary is `tests/replay.rs`
with `harness = false`, as `zganda-shell`'s `slow` is a `harness = false` target. A crate with
only tests wants an empty `src/lib.rs` carrying a `//!` line (`missing_docs`), as `zganda-bench`
does not need because it has only benches; the file I used has two lines and the licence header.

### 3.5 The workflow

**Inputs.** `zizmor --persona=auditor --no-config --no-ignores --strict-collection --offline`
reports no findings on the file in section 4; `actionlint` exits 0; `pinact run --check
--verify-comment` exits 0. The pattern that matters is the template-injection audit: no
`${{ inputs.* }}` inside a `run:` text. They enter through `env:` (`TARGET`, `SECONDS_EACH`,
`SANITIZER`) and the shell uses `"$TARGET"`. `SECONDS` is not the name to use: it is a special
variable of bash and is reset. A `choice` input is validated by GitHub on a manual dispatch
(recalled for dispatch through the API); `target` and `seconds` are strings, so the recipe checks
them itself (I ran `just fuzz placeholder_count "5;ls"` and got `seconds must be a whole number`,
exit 2, and `just fuzz nosuch 5`, exit 2, listing the targets). I did not run zizmor online
(its online audits need a token, which is not mine to use); the justfile's `workflows` recipe
runs them when the developer's token is available.

**Artifacts.** `actions/upload-artifact` latest release `v7.0.2`, 2026-10-07, commit
`cf430e030ddbb5b0abf93d22962f4752f3646cd9` (the tag points at that commit directly; read from
`gh api repos/actions/upload-artifact/git/ref/tags/v7.0.2`). Inputs read from its `action.yml` at
that commit: `name`, `path`, `if-no-files-found` (`warn` default; `ignore` for a run that found no
crash), `retention-days` (0 means the repository default; at most 90 unless the repository
setting changes it), `compression-level` (6), `overwrite` (false), `include-hidden-files`
(false: no hidden file would be left out here), `archive`. `actions/download-artifact` is `v8.0.2`,
commit `9000827ccba6bdab643e8b6fd33ac0654aef8333`, for completeness; a person uses `gh run
download <id> -n fuzz-crashes`. `actions/checkout` stays at the commit `slow.yml` uses. Retention:
30 days in the draft; the choice is the developer's, and the artifacts are small.

**A pull request from the workflow, or a person?** Leave it to a person. Rule 12 says push and
merge only when the developer says so; the workflow has `contents: read`; a pull request needs
`contents: write` and `pull-requests: write`, a second token scope and a branch name to manage,
for files that must be read before they are kept anyway (rule 10 and the size cap). The cost of
leaving it out is two commands: `gh run download` and `just fuzz-min`. The alternative is stated
fairly: a bot pull request is how some projects keep a corpus growing; here it would put
unreviewed bytes in a branch, and cmin is better run by the person who also reads.

**Installing the nightly and cargo-fuzz.** Both are `lazy` in `mise.toml`. Verified by dry runs
in an empty mise data directory: a bare `mise install --dry-run` lists `rust@1.100.1` and not
the nightly or cargo-fuzz; `mise install --dry-run rust cargo:cargo-fuzz` lists
`rust@nightly-2026-12-05`, `rust@1.100.1` and `cargo:cargo-fuzz@0.13.2`: a lazy tool named on
the command line is installed, and `rust` brings both its entries. `--include-lazy` would also
build `cargo-llvm-cov`, `cargo-mutants` and (on Linux) `gungraun-runner` for no reason. The
action's `install_args` input ("Arguments to pass to `mise install`") carries the names
(`just jq rust cargo:cargo-fuzz`; the recipe needs `just` and `jq`). I have not run the action:
the build of `cargo-fuzz` from source on the runner, and its time, are unmeasured. mise first
runs the first command of a lazy tool by itself too, so a missed name would only cost time at
the recipe, not a failure (verified for the first-use path in the stage 1 log of
`docs/TESTING.md`, rows of 2026-12-09).

**The cache key.** `slow.yml` keys mise's cache on `hashFiles('mise.toml', 'mise.macos.env')`
and saves it before `just test-slow`, so tools installed afterwards are not saved. A fuzz job that
restored that key would find the bare set and build the nightly and cargo-fuzz each time. Give
the fuzz workflow its own key prefix (`mise-fuzz-…`) and save after its install step, only from
`main`, as `slow.yml` does; the set installed differs, so the two caches must not share a key.
A change to `mise.toml`'s lazy entries changes every key anyway, since the file is hashed whole.
I did not write or test the cache steps; they copy `slow.yml`'s.

**Linux arm64 with AddressSanitizer.** Works, on `zganda-linux` (Ubuntu 26.04.1 LTS, arm64, the
same OS family as the runner image; the runner itself was not used): see section 4. The binary
links `libstdc++` dynamically and AddressSanitizer statically (`-Zsanitizer=address` in
`cargo fuzz build -v`; the strings of the binary name AddressSanitizer).

**The `bcmp` limit.** `docs/TESTING.md` says that on macOS a panic behind `starts_with(b"zg!")`
was not found in 600 s. **On Linux arm64 it is found at once:** within 0.4 s of wall time from an
empty corpus, and with three more seeds after 150 to 234 executions each (section 4). The limit
is a property of macOS's libFuzzer and system library, not of the target; the document's wording
("on macOS") is right, and the note should say that Linux does not have it.

**Time.** See 3.7.

### 3.6 Structure-aware targets and dictionaries

`arbitrary` 1.5.0 is what `libfuzzer-sys` 0.4.13 depends on (verified in both manifests; it adds
no crate to `fuzz/Cargo.lock`). A target can take a structured value: `fuzz_target!(|input: T|
…)` where `T: Arbitrary`; the macro builds an `Unstructured` over the bytes and calls
`T::arbitrary_take_rest`, rejects the input (`return -1`, not kept in the corpus) when it returns
`Err`, and under `cargo fuzz fmt` prints the value's `Debug` form (`libfuzzer-sys/src/lib.rs`
lines 299–365). `Unstructured` offers `int_in_range`, `choose`, `bytes`, `arbitrary_len`, `ratio`
and `take_rest`, and its errors are `NotEnoughData`, `IncorrectFormat` and `EmptyChoose`.
The `derive` feature of `arbitrary` is off in `libfuzzer-sys` (`arbitrary-derive` is optional and
not in its defaults), so the project would have to turn it on to derive.
Rule 2 of `docs/TESTING.md` ("a generator builds a value through the constructor the program
uses") means: do not derive `Arbitrary` from fields. Write `Arbitrary` by hand so that it draws
the constructor's arguments from the `Unstructured` and calls the constructor, and returns
`Err(arbitrary::Error::IncorrectFormat)` when the constructor refuses, so that the fuzzer
learns to avoid that input and no invalid value ever reaches the code under test. Because both
the trait and the domain type are foreign to the fuzz crate, the impl has to be on a newtype
there, or the decoding is a plain function taking `&mut Unstructured`, in either the fuzz crate
or the pure crate. Where it lives decides how replay works: the replay crate calls `fuzz_one(&[u8])`
on the raw bytes, so the decoding must be reachable from stable code, either in the pure crate
(which then depends on `arbitrary`: a dependency the developer approves, rule 3 of the umbrella)
or in the replay crate (a test-only dependency on `arbitrary`, with the decoding written twice
or shared). I recommend the target's decoding sits in `fuzz_one` in the pure crate with the
`arbitrary` dependency, so that the fuzz target and the replay call one function with bytes, as
today; it is a decision for the stage that writes the first structured target.

Dictionaries (format read from <https://llvm.org/docs/LibFuzzer.html#dictionaries>, and used in
a run): `-dict=<file>`; one entry per line, `kw1="blah"` or just `"blah"`, `\\` and `\"` escapes,
`\xAB` for a byte, `#` starts a comment line; the format is AFL's. cargo-fuzz looks for no
dictionary on its own; the file is passed as `cargo fuzz run <target> -- -dict=<path>`. mail-parser
keeps `fuzz/mime.dict` in the fuzz directory. I would keep `fuzz/dictionaries/<target>.dict` and
have the recipe pass `-dict=` when the file exists (OSS-Fuzz expects `<target>.dict` beside the
binary, recalled). In my run a dictionary with `"zg!"` made the planted panic appear at once in
fork mode.

### 3.7 Time per target

Prior art, from the documents read today:

- ClusterFuzzLite (<https://google.github.io/clusterfuzzlite/running-clusterfuzzlite/>): code
  change mode defaults to 600 s and stops at the first crash; batch mode is "longer", scheduled,
  its example 3600 s; pruning (a `cmin`) daily; it saves the corpus with the CI's file storage.
  OSS-Fuzz's CIFuzz: 600 s by default, divided among all fuzzers; its example is for pull
  requests.
- rustls: CIFuzz, 150 s on every pull request; the README suggests 120 s for a local run.
- rust-analyzer: weekly schedule and on request, but the workflow only builds.
- OSS-Fuzz and ClusterFuzzLite are not proposed; they are prior art, and the first needs a
  project registration, the second a container build.

Recommendation: the recipe defaults to **60 s per target** (it is what `docs/TESTING.md` shows
today and long enough to compile and run a million inputs a second, ~100 million inputs, for a
parser this small); the workflow defaults to **600 s per target**, ClusterFuzzLite's default for
a run a person asks for, with a job timeout of 360 minutes so that "all" with many targets
fits. The time is per target, not divided among them; the unit then does not change when a
target is added, and an on-request run for 20 targets at 600 s is 200 minutes, a number the
person who asks sees. Both numbers are choices.

### 3.8 The lint-table copy

Cargo's `[lints] workspace = true` takes the table of the workspace the crate is a member of
(<https://doc.rust-lang.org/cargo/reference/workspaces.html>, the "lints" section; read today,
and `references/ref-docs/` holds no Cargo documentation). Nothing in the Cargo reference's
manifest, workspace or unstable pages offers `include` or a path for a lints table (searched for
`lints`, `include`, `inherit`). The unstable page says only that Cargo's own `[lints.cargo]` was
stabilised in 1.100. So no established way to share a table with a crate outside the workspace
exists at the pinned version. I know of two ways round it:

1. **Make `fuzz` a member of the root workspace** (`members = ["crates/*", "fuzz"]`, the
   `[workspace]` table of `fuzz/Cargo.toml` removed, `[lints] workspace = true`). I tried it and
   it works: `cargo +nightly-2026-12-05 fuzz build placeholder_count` builds into the root
   `target/aarch64-apple-darwin/release/` (instrumented artifacts get their own fingerprints but
   share the directory); `cargo build -p zganda-fuzz` and `cargo clippy --workspace …
   --config 'build.warnings="deny"'` pass on **stable**, so the gate would lint the fuzz crate
   for free and the Python comparison disappears for it. What it changes: `fuzz/Cargo.lock` and
   `fuzz/deny.toml` go; `libfuzzer-sys`, `arbitrary`, `cc`, `shlex`, `jobserver`, `libc`,
   `find-msvc-tools` enter `Cargo.lock`, and `NCSA` enters the root `deny.toml`'s allow list
   (seen: `licenses FAILED`, `NCSA` rejected, without it; and a `zganda-fuzz` entry in the
   `wrappers` of `zganda-domain`); the fast and lint builds compile libFuzzer's C++ (a few
   seconds, `cc`) on stable; `cargo-fuzz` then works without a lock of its own and without a
   second `--locked`. It reverses an earlier design choice (the fuzz crate as "a workspace of its
   own") and that is the developer's, and rule 4 of the umbrella wants it said openly.
2. Keep the copy and keep comparing, as now: three copies (`fuzz`, `zganda-test-abort`,
   `zganda-bench`) compared by the Python snippet by hand. The snippet is not a gate and not
   enforced, which `docs/TESTING.md` says; the cost is drift.

I do not know of a third. A generated copy (a recipe that writes the table) would be a script of
our own that enforces a rule, which rule 2 does not want.

## 4. What the builds said

All on the macOS host (Mac17,7, macOS 26.7.3, Apple M5 Max) in the scratch clone, unless marked
Linux. Commands ran under `mise exec --` from the clone's root. The clone was told to trust
itself through `MISE_TRUSTED_CONFIG_PATHS`. "Seen" is the output.

| Date | Machine | Command | Result |
| --- | --- | --- | --- |
| 2026-12-09 | host | `cargo fuzz --version`; `cargo +nightly-2026-12-05 fuzz run placeholder_count -- -max_total_time=20` | `cargo-fuzz 0.13.2`. No crash: 33,540,216 runs in 21 s, 1.6 million per second at the end, coverage 100, 36 inputs, 375 bytes, RSS 576 MB |
| 2026-12-09 | host | `ls fuzz/corpus/placeholder_count`; `cargo … fuzz cmin placeholder_count` | 35 files before, 34 after; `MERGE-OUTER: 34 new files with 129 new features added; 111 new coverage edges`, exit 0. Files are named by SHA-1 |
| 2026-12-09 | host | `cargo … fuzz run placeholder_count -- -runs=0`; with `>/dev/null`, `echo $?`; `fuzz run placeholder_count <one file>`; `fuzz fmt placeholder_count <file>`; `fuzz list` | `34 files found`, `Done 35 runs in 0 second(s)`, exit 0; one file: `Executed … in 0 ms … fuzzing was not performed`; `fmt`: `[50, 50]`; `list`: `placeholder_count` |
| 2026-12-09 | host | `cargo … fuzz coverage placeholder_count` | Failed after building: `llvm-profdata … No such file or directory` under the nightly's `lib/rustlib/…/bin` (minimal profile) |
| 2026-12-09 | host | Planted `assert!(!matches!(bytes, [b'z', b'g', b'!', ..]), "planted")` as the first line of `fuzz_one`; `cargo … fuzz run placeholder_count -- -max_total_time=60` from an empty corpus | `planted`, `SUMMARY: libFuzzer: deadly signal`, `crash-487121b1…` written, cargo-fuzz exit 1; the printed text includes `Reproduce with` and `Minimize test case with`; the run took under 60 s (the log does not say how long; found in a fraction of one second) |
| 2026-12-09 | host | `cargo … fuzz tmin placeholder_count <crash>`; the binary run directly on the crash; `<binary> -help=1` | `minimized-from-487121…` holding `[122, 103, 33]`, exit 0; direct run exit 77; option list as in 3.1 |
| 2026-12-09 | host | `cargo … fuzz run --jobs 2 placeholder_count -- -max_total_time=30 -seed=7 -dict=x.dict -max_len=64` with the plant | Crash found and written (`crash-5e17ee7a…`), `INFO: -fork=2` in the command line, cargo-fuzz exit **0**. The binary directly with `-fork=2`: exit 0. With `-jobs=2 -workers=2`: exit 1, and `fuzz-0.log`, `fuzz-1.log` written in the working directory (deleted) |
| 2026-12-09 | host | Plant active; file `zg!` copied into `fuzz/corpus/placeholder_count/`; `cargo … fuzz cmin placeholder_count` | Merge printed `planted`, `ERROR: libFuzzer: deadly signal`, then finished; corpus went from 45 files to 39 and the crash file was gone |
| 2026-12-09 | host | `crates/domain/tests/replay.rs`: a `#[test]` reading `../../fuzz/corpus/placeholder_count` with `fs::read_dir` and `fs::read`; `cargo clippy --locked --offline -p zganda-domain --all-targets --config 'build.warnings="deny"'` | Two warnings, build failed: `clippy::tests_outside_test_module` and `use of a disallowed method std::fs::read … a pure crate performs no I/O` |
| 2026-12-09 | host | `crates/replay-mimic` (later `fuzz-replay`): `libtest-mimic` harness, `tests/replay.rs`; first try had a tuple-of-`fn` constant, `.map().unwrap_or_default()` and `let check = *check` | Three warnings: `type_complexity`, `map_unwrap_or`, `shadow_same`. Reshaped into a `Target` struct, `map_or_default`, `target.check`; then clippy, `cargo fmt`, `cargo doc` clean |
| 2026-12-09 | host | `cargo nextest list -p zganda-fuzz-replay`; `cargo nextest run …` | 9 tests listed as `zganda-fuzz-replay::replay placeholder_count::corpus::empty` and so on; 9 passed in 0.045 s |
| 2026-12-09 | host | Plant active; `fuzz/regressions/placeholder_count/crash-487121…` holding `zg!`; the same run | `TRY 2 FAIL … placeholder_count::regressions::crash-487121b1…`, `test panicked: planted`, `10 tests run: 9 passed, 1 failed`, exit 1. The 8 seed files do not hold `zg!` and pass: the replay catches a known input, the fuzzer finds a new one |
| 2026-12-09 | host | `just fuzz placeholder_count 30` with the plant, from the 34-file corpus, then the replay with and without the crash file promoted into `regressions/` | Recipe exit 1, `fuzz/artifacts/placeholder_count/crash-36005923…`; replay: with the promoted file the run reports 2 failed (two crash files), as it should |
| 2026-12-09 | host | `datatest-stable` 0.3.3 version of the replay (`crates/replay-datatest`): first with `fn(&Path, Vec<u8>) -> Result<()>` | Two warnings: `needless_pass_by_value`, `unnecessary_wraps`. Reshaped to `fn(&Path) -> Result<()>` reading the file with `fs::read(path)?`: clean. `Cargo.lock` gained `bit-set`, `bit-vec`, `camino`, `datatest-stable`, `fancy-regex`. Names: `placeholder_count::<file>` from both roots, no directory part. Failure named `placeholder_count::crash-487121b1…` |
| 2026-12-09 | host | `rstest` 0.29.1 `#[files("../../fuzz/corpus/placeholder_count/*")]`; then a new file added with no source change; `cargo nextest list` for rstest, datatest and mimic | Clippy clean (unwrap allowed in `cfg(test)`); names `tests::placeholder_count::path_4__UP__UP_fuzz_corpus_placeholder_count_not_utf8`; the added file: rstest 0 matches, datatest 1, mimic 1 |
| 2026-12-09 | host | `dir-test` 0.4.1 `#[dir_test(dir: "$CARGO_MANIFEST_DIR/../../fuzz/corpus/placeholder_count", glob: "*")]` | Compile error: `…/not-utf8 wasn't a utf-8 file` |
| 2026-12-09 | host | 2,000 extra 12-byte files in the corpus; `cargo nextest run -p <crate>` for a looping `#[test]` (with `catch_unwind` per file), for the mimic crate, for the datatest crate | loop: 1 test, 0.049 s; mimic: 2,010 tests, 2.590 s; datatest: 2,010 tests, 1.715 s. The loop test is clippy-clean |
| 2026-12-09 | host | `fuzz/tests/replay.rs` in the fuzz crate; `cargo test` and `cargo nextest run` with `--manifest-path fuzz/Cargo.toml --target-dir <scratch>`; clippy on it | Built `libfuzzer-sys` (its C++) on stable in 2.6 s, test passed (0.06 s; nextest 0.075 s), clippy clean |
| 2026-12-09 | host | `cargo deny --locked check bans` with `zganda-fuzz-replay` added, before and after the two entries in `deny.toml`; then the whole `cargo deny --locked check` and the fuzz one | Before: `bans FAILED`, `crate 'zganda-domain = 0.0.0' is explicitly banned` via `(dev) zganda-fuzz-replay`; after: `bans ok`; full: `advisories ok, bans ok, licenses ok, sources ok`; fuzz: the same |
| 2026-12-09 | host | `fuzz` as a workspace member: `members = ["crates/*", "fuzz"]`, `[workspace]` removed, `[lints] workspace = true`; `cargo +nightly-2026-12-05 fuzz build`; `cargo build -p zganda-fuzz`; clippy on the workspace; `cargo deny --locked check licenses bans` | Fuzz build ok into `target/aarch64-apple-darwin/release/`; stable build ok (`target/debug/placeholder_count`, 2.4 MB); clippy clean on stable; `licenses FAILED` for `NCSA` and `bans FAILED` for the missing wrapper. Undone afterwards |
| 2026-12-09 | host | `reuse lint` with 8 corpus files and 2 regression files committed in the scratch clone; then with the annotation | 9 files missing information; with the `[[annotations]]` entry for `fuzz/corpus/**` and `fuzz/regressions/**`: `186 / 186`, compliant |
| 2026-12-09 | host | `betterleaks git --ignore-gitleaks-allow --redact --verbose --no-color --no-banner .`; `bun tools/versions.ts`; `bun tools/mirror.ts`; `cargo fmt --all --check`; `cargo nextest run --locked --workspace --exclude zganda-shell --exclude zganda-shim --exclude zganda-test-abort` | `no leaks found`; the other checks exit 0 or print nothing; 68 tests passed in 0.094 s with the new crate in the workspace |
| 2026-12-09 | host | `just fuzz all 10`; `just fuzz nosuch 5`; `just fuzz placeholder_count "5;ls"`; `just fuzz-min` | 17.5 million runs, exit 0; `no fuzz target 'nosuch'; the targets are: placeholder_count`, exit 2; `seconds must be a whole number, not '5;ls'`, exit 2; `34 new files … 112 new coverage edges` |
| 2026-12-09 | host | `mise install --dry-run` in empty mise directories: bare; `rust cargo:cargo-fuzz`; `cargo:cargo-fuzz`; `rust` | Bare: `rust@1.100.1` only (of those names); `rust cargo:cargo-fuzz`: `rust@nightly-2026-12-05`, `rust@1.100.1`, `cargo:cargo-fuzz@0.13.2`; `cargo:cargo-fuzz` alone: it; `rust`: both toolchains |
| 2026-12-09 | host | `mise ls --json rust \| jq -r '.[] \| select(.version\|startswith("nightly")) \| .version'` | `nightly-2026-12-05` |
| 2026-12-09 | host | `actionlint .github/workflows/fuzz.yml`; `zizmor --persona=auditor --no-config --no-ignores --strict-collection --offline …`; `pinact run --check --verify-comment …` | exit 0; `No findings to report`; exit 0 |
| 2026-12-09 | `zganda-linux`, Ubuntu 26.04.1, arm64 | In a new clone `~/scratch-stage2-fuzz` of the branch: `mise exec -- cargo +nightly-2026-12-05 fuzz run placeholder_count -- -max_total_time=30` | No crash: 40,908,515 runs in 31 s (38 s with the build), **1,319,629 executions per second**, coverage 100, 40 inputs, 412 bytes, RSS 558 MB; binary `fuzz/target/aarch64-unknown-linux-gnu/release/placeholder_count`; `-Zsanitizer=address` with `sanitizer-coverage-inline-8bit-counters`, `-level`, `-pc-table`, `-trace-compares`, and on Linux also `-stack-depth` |
| 2026-12-09 | `zganda-linux` | Planted `assert!(!bytes.starts_with(b"zg!"), "planted")`; empty corpus; `-max_total_time=60`; then seeds 1, 2, 3 | Found at once: `planted`, `deadly signal`, `crash-842df17e…` holding `zg!\xfe`, exit 1, 0.37 s of wall time in all; seeds 1, 2, 3: crash found after #150, #234 and #132 new-coverage lines, one artifact each. The `bcmp` limit does not hold on Linux |
| 2026-12-09 | `zganda-linux` | In a clone of the scratch tree: `cargo … fuzz run --sanitizer none\|leak\|thread\|memory placeholder_count -- -max_total_time=5` | none: 16.1 M runs, exit 0; leak: 6.1 M runs, exit 0; thread: `mixing -Zsanitizer will cause an ABI mismatch in crate zganda_domain`, exit 1; memory: `…/library/Cargo.lock does not exist … rustup component add rust-src`, exit 1 |
| 2026-12-09 | `zganda-linux` | `rm -rf ~/scratch-stage2-fuzz ~/scratch-stage2-fuzz2` | Both clones removed; `~/zganda` untouched |

The recipe as run (shebang style of `doctor`; the `$`-prefixed parameters become environment
variables, so nothing is pasted into the script):

```just
# Fuzzes one target, or every target when `all`, for the given seconds each, starting from the
# saved inputs in fuzz/corpus/<target>/. New inputs it finds are written there; a crash goes to
# fuzz/artifacts/<target>/. The toolchain is the dated nightly of mise.toml.
fuzz $target="all" $seconds="60" $sanitizer="address":
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    case "$seconds" in
        ""|*[!0-9]*) echo "seconds must be a whole number, not '$seconds'" >&2; exit 2 ;;
    esac
    toolchain="$(mise ls --json rust | jq -r '.[] | select(.version | startswith("nightly")) | .version')"
    known="$(cargo fuzz list)"
    if [ "$target" = all ]; then
        names="$known"
    elif printf '%s\n' "$known" | grep -qx -- "$target"; then
        names="$target"
    else
        echo "no fuzz target '$target'; the targets are:" >&2
        printf '%s\n' "$known" >&2
        exit 2
    fi
    export CARGO_BUILD_WARNINGS=deny
    status=0
    for name in $names; do
        cargo "+${toolchain}" fuzz run --sanitizer "$sanitizer" "$name" -- \
            -max_total_time="$seconds" -rss_limit_mb=2048 -timeout=10 || status=1
    done
    exit "$status"

# Minimises the saved inputs of one fuzz target, or of every target when `all`.
fuzz-min $target="all":
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    toolchain="$(mise ls --json rust | jq -r '.[] | select(.version | startswith("nightly")) | .version')"
    names="$target"
    if [ "$target" = all ]; then names="$(cargo fuzz list)"; fi
    for name in $names; do
        cargo "+${toolchain}" fuzz cmin "$name"
    done
```

`just --list` shows only the last line of a recipe's comment (seen for `test-slow`, whose list
entry is its second comment line), so the last line of each comment should stand alone.

The replay harness, as it passed the lints:

```rust
// tests/replay.rs of crates/fuzz-replay (header lines omitted)
#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use libtest_mimic::{Arguments, Failed, Trial};

/// A fuzz target: the name of its directories and the function that checks one input.
struct Target {
    name: &'static str,
    check: fn(&[u8]),
}

const TARGETS: &[Target] = &[Target { name: "placeholder_count", check: zganda_domain::fuzz_one }];

/// The two kinds of saved input, as directories under `fuzz/`.
const KINDS: [&str; 2] = ["corpus", "regressions"];

fn main() -> ExitCode {
    let arguments = Arguments::from_args();
    let trials = trials().unwrap_or_else(|failed| {
        vec![Trial::test("inputs_can_be_listed", move || Err(failed))]
    });
    libtest_mimic::run(&arguments, trials).exit_code()
}

fn trials() -> Result<Vec<Trial>, Failed> {
    let fuzz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz");
    let mut trials = Vec::new();
    for target in TARGETS {
        for kind in KINDS {
            let mut files = Vec::<PathBuf>::new();
            for entry in fs::read_dir(fuzz.join(kind).join(target.name))? {
                files.push(entry?.path());
            }
            files.sort();
            for path in files {
                let file = path.file_name().map_or_default(|n| n.to_string_lossy().into_owned());
                let check = target.check;
                trials.push(Trial::test(format!("{}::{kind}::{file}", target.name), move || {
                    check(&fs::read(&path)?);
                    Ok(())
                }));
            }
        }
    }
    Ok(trials)
}
```

The workflow as linted:

```yaml
name: fuzz
on:
  workflow_dispatch:
    inputs:
      target:    { description: The fuzz target's name, or "all" for every target,
                   required: true, default: all, type: string }
      seconds:   { description: How long each target is fuzzed, in seconds,
                   required: true, default: "600", type: string }
      sanitizer: { description: The sanitizer the targets are built with, required: true,
                   default: address, type: choice, options: [address, leak, memory, thread, none] }
permissions: {}
concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}-${{ github.event_name }}
  cancel-in-progress: false
env:
  MISE_VERSION: 2026.12.3        # with slow.yml's renovate comment
  MISE_HTTP_RETRIES: "5"
jobs:
  fuzz:
    runs-on: ubuntu-26.04-arm
    timeout-minutes: 360
    env: { CARGO_INCREMENTAL: "0" }
    permissions: { contents: read }
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with: { persist-credentials: false }
      - uses: jdx/mise-action@7e2b3c3d1450331892809a84e22e30e3f52c1e92 # v5.5.0
        with:
          version: ${{ env.MISE_VERSION }}
          install_args: just jq rust cargo:cargo-fuzz
          cache: false
      - name: Fuzz
        env:
          TARGET: ${{ inputs.target }}
          SECONDS_EACH: ${{ inputs.seconds }}
          SANITIZER: ${{ inputs.sanitizer }}
        run: just fuzz "$TARGET" "$SECONDS_EACH" "$SANITIZER"
      - name: Keep the crashes
        if: ${{ !cancelled() }}
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with: { name: fuzz-crashes, path: fuzz/artifacts/, if-no-files-found: ignore,
                retention-days: 30 }
      - name: Keep the corpus
        if: ${{ !cancelled() }}
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with: { name: fuzz-corpus, path: fuzz/corpus/, if-no-files-found: ignore,
                retention-days: 30 }
```

(The real file I linted is block-style YAML with `slow.yml`'s comments; the flow style above is
only to save space. `oxfmt --check` of that file was not run: `bun install` was not run in the
scratch tree.)

## 5. Conflicts with the rules, pitfalls, unmeasured, the developer's choices, sources

### Conflicts and pitfalls

- **Rule 2 (no lint relaxed).** None found for the recommended replay; the two lints that fired
  on the alternatives were answered by reshaping. Nothing here needs a grant. A `datatest-stable`
  harness or `rstest` would add macro output the lints have not been shown to accept for other
  signatures (the ones I tried passed after the reshaping).
- **Rule 3 (adopt before writing).** The replay harness is written by hand around `libtest-mimic`;
  `datatest-stable` would do the same job with a dependency, and the stage should say why it did
  not take it (five crates, no recent release, a fixed signature). No dependency in the
  recommendation needs approval: `libtest-mimic` is decided. A structured target adds `arbitrary`
  to a pure crate or a test crate, which needs it.
- **Rule 10 (nothing private).** `fuzz run` writes every new input into `fuzz/corpus/`, which is
  now tracked: a person must read each new file before committing it.
- **Rule 17 (fast group).** The replay is in the fast group; a corpus large enough to be slow
  there is a defect of the corpus (`nextest` costs about 1.3 ms a file).
- **The ignore rule in `.gitignore`.** The comment says the corpus is kept once a replay runs:
  that is this stage; the line `fuzz/corpus/` goes, `fuzz/artifacts/` and `fuzz/coverage/` stay.
  A crash must never be committed from `artifacts/` by `git add -A` by accident: it is ignored.
- **`docs/TESTING.md`'s "A known limit".** It is true of macOS; on Linux arm64 it does not hold.
  The note should name the platform, and the corpus advice ("an input behind such a comparison
  needs a corpus file") stays right on macOS.
- **`just suppressions`** reads text corpus files (see 3.2).
- **`--jobs` hides a crash** from both exit codes (see 3.1); the recipe leaves it out.
- **cargo-fuzz has no `--locked`**: a run may rewrite `fuzz/Cargo.lock`; the workflow does not
  commit, so no harm, but a local run leaves a changed file; `just ci`'s last step would catch it.
- **The nightly moves weekly** (Renovate); `CARGO_BUILD_WARNINGS=deny` in the recipe means a new
  nightly lint can stop a fuzz run. I put it there because `docs/TESTING.md` says the fuzz build
  takes warnings as errors; dropping it from the run (and keeping it in a check) is a choice.
- **`just --list`** shows only the last comment line.
- **The replay's directory is relative to the crate (`../../fuzz`)**; moving either moves the
  other. `CARGO_MANIFEST_DIR` is read at compile time (`env!`), so a test binary run from another
  directory still finds the files.
- **`libtest-mimic` run by plain `cargo test`** (the documentation-example recipe) would also run
  the replay's threads in parallel: it works (I only ran nextest); not tried.

### Unmeasured

- The `jdx/mise-action` with `install_args` and a lazy tool, on a real runner; the time to build
  `cargo-fuzz` from source there; whether `ubuntu-26.04-arm` has the same C++ toolchain
  `libfuzzer-sys`'s `cc` needs (the OrbStack machine, the same OS version, did).
- The cache keys and steps for the fuzz workflow (not written).
- `oxfmt --check` of `fuzz.yml`; the zizmor online audits; `just workflows` as a whole.
- The effect of `-max_len`, `-seed` reproducibility, `-timeout` exit code 70, `-rss_limit_mb` on a
  real target; every figure above is for the one placeholder target of 12 lines.
- `--sanitizer thread` and `memory` with `rust-src` added to the nightly.
- `tmin`'s minimised file replayed through the harness (only the crash file was).
- Whether a `choice` input is validated on dispatch through the API (recalled).
- How `datatest-stable` and `libtest-mimic` behave on Windows.
- Whether the 2,000-file timings hold on a runner with fewer cores (host: Apple M5 Max).

### The developer's choices

1. Replay crate (`zganda-fuzz-replay`) versus the replay inside `fuzz/`; and `libtest-mimic` by
   hand versus `datatest-stable`.
2. Whether `fuzz` becomes a member of the root workspace (removing the lint-table copy, the
   second lock and `fuzz/deny.toml`; adding `NCSA` and the fuzzing crates to the root's files).
3. The directory for crashes (`fuzz/regressions/` here) and for the dictionaries.
4. The corpus size cap, and whether the harness enforces a file count.
5. Defaults: 60 s for the recipe, 600 s for the workflow; time per target or divided.
6. Which sanitizers the workflow offers; whether to add `rust-src` (and `llvm-tools`) to the
   nightly's components, which makes `thread`, `memory` and `cargo fuzz coverage` possible.
7. Artifact retention (30 days drafted), and a pull request by person, not by the workflow.
8. Whether `CARGO_BUILD_WARNINGS=deny` belongs in the run recipe.
9. Where a structured target's decoding lives, and so which crate takes `arbitrary`.

### Sources

- cargo-fuzz 0.13.2 source: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cargo-fuzz-0.13.2/src/{main,options,project}.rs`,
  `src/options/{run,cmin,tmin,coverage,list,fmt}.rs`.
- libfuzzer-sys 0.4.13: `…/libfuzzer-sys-0.4.13/{Cargo.toml,src/lib.rs}`; arbitrary 1.5.0:
  `…/arbitrary-1.5.0/{Cargo.toml,src/unstructured.rs,src/error.rs}`; `datatest-stable-0.3.3`,
  `libtest-mimic-0.8.2`, `rstest-0.29.1` in the same registry directory.
- LLVM LibFuzzer documentation, dictionaries and merge: <https://llvm.org/docs/LibFuzzer.html>.
- ClusterFuzzLite: <https://google.github.io/clusterfuzzlite/running-clusterfuzzlite/>;
  OSS-Fuzz CIFuzz: <https://google.github.io/oss-fuzz/getting-started/continuous-integration/>.
- Projects' trees and files, read with the GitHub API on 2026-12-09: `rustls/rustls`
  (`fuzz/README.md`, `fuzz/.gitignore`, `.github/workflows/cifuzz.yml`, `fuzz/corpus/`),
  `rust-lang/regex` (`fuzz/.gitignore`, `fuzz/regressions/`, `fuzz/oss-fuzz-build.sh`,
  `regex-automata/tests/fuzz/`), `stalwartlabs/mail-parser` (`fuzz/.gitignore`, `fuzz/mime.dict`),
  `rust-lang/rust-analyzer` (`.github/workflows/fuzz.yml`,
  `crates/syntax/test_data/parser/fuzz-failures/`), `bytecodealliance/wasmtime` (`fuzz/`).
- `crates.io` API for `datatest-stable`, `libtest-mimic`, `rstest`, `dir-test`, `test-generator`,
  `include_dir`, `test-case`; RustSec advisory-db contents API.
- Actions: `gh api repos/actions/upload-artifact/releases/latest` and the `action.yml` at
  `cf430e030ddbb5b0abf93d22962f4752f3646cd9`; `actions/download-artifact` `v8.0.2`;
  `jdx/mise-action` `action.yml` at `7e2b3c3d1450331892809a84e22e30e3f52c1e92`.
- Cargo reference, workspaces (lints) and unstable pages: <https://doc.rust-lang.org/cargo/reference/workspaces.html>,
  `…/manifest.html`, `…/unstable.html`.
- The repository: `AGENTS.md`, `docs/TESTING.md`, `docs/PLATFORMS.md`, `docs/DEPENDENCIES.md`,
  `deny.toml`, `mise.toml`, `justfile`, `.github/workflows/slow.yml`, `.config/nextest.toml`,
  `crates/domain/clippy.toml`, `crates/bench/Cargo.toml`, `crates/shell/tests/slow.rs`,
  `tools/suppressions.ts`, `REUSE.toml`, `.gitignore`.

## 6. Follow-up: the replay through a test-support crate

Built on 2026-12-09 in a fresh clone (`repo2` in the same scratch directory), on the host, with
the corpus of five hand-written seeds and one regression file. Section 3.4 recommended a
separate `zganda-fuzz-replay` crate; the developer has chosen `zganda-testkit` instead, and this
section tries the replay through it, beside each parser.

### 6.1 What was built

- `crates/testkit` (`zganda-testkit`): `[lints] workspace = true`, no `clippy.toml`, `[dependencies]`
  `libtest-mimic = "0.8.2"` only (later also `proptest` and `zganda-domain`, 6.5).
  `[lib] test = false, bench = false` is needed: without it the library's own test harness
  makes `dead_code_pub_in_binary` fire on every public item (the same reason as in
  `zganda-shell`'s manifest). Public items: `struct Group<'a> { name, dir: &'a Path,
  check: fn(&[u8]) }` and `pub fn replay_files(groups: &[Group<'_>]) -> ExitCode`. A struct and
  not a tuple, because `type_complexity` rejected the tuple of three. The function parses the
  arguments with `libtest_mimic::Arguments::from_args`, makes one `Trial` per file named
  `<group>::<file name>`, and one failing trial `<group>::inputs` when a directory cannot be read
  or holds no file; it returns `libtest_mimic::run(..).exit_code()`. About 55 lines.
- `crates/domain`: `zganda-testkit = { path = "../testkit" }` under `[dev-dependencies]`, and
  `[[test]] name = "corpus" path = "tests/corpus.rs" harness = false`. `tests/corpus.rs` is a
  `main` of 8 lines of logic: it joins `env!("CARGO_MANIFEST_DIR")` with `../../fuzz`, builds two
  `Group`s (`corpus` for `fuzz/corpus/placeholder_count`, `regressions` for
  `fuzz/regressions/placeholder_count`) with `zganda_domain::fuzz_one`, and returns the result of
  `replay_files`. It calls no `std::fs` and no `std::env` function.

### 6.2 What the lints say in `crates/domain`

Command: `cargo clippy --workspace --exclude zganda-shell --exclude zganda-shim --exclude
zganda-test-abort --lib --bins --tests --benches --examples --config 'build.warnings="deny"'`
(the cargo line of `just lint`, without the shell, the shim and the abort test, which need the
KDE prefix), and `--all-targets` on the two crates for the first build.

**Nothing fires in `crates/domain`.** Not the `std::fs` ban (the calls are in the testkit; the
ban is on exact paths in the crate that is being linted), not the `std::env::args` ban (the call
is inside `libtest_mimic`), not `tests_outside_test_module` (there is no `#[test]`, the target is a
`main`), and `env!("CARGO_MANIFEST_DIR")` is accepted (it is a compile-time macro, not a call of
`std::env::var`). The file passes `cargo fmt --check`. So the pure crate's `clippy.toml` is on
its own lines: it is the testkit that does the I/O, and the testkit has no `clippy.toml`, so
the root one applies.

What did fire, all in the testkit, and was answered by reshaping: `dead_code_pub_in_binary`
(fixed by `[lib] test = false`), `too_long_first_doc_paragraph`, `double_must_use` (an
`ExitCode` is already `must_use`; the attribute was removed), `option_if_let_else` and, in the
first strategy, a `match` I replaced by `prop_filter_map`. No `allow`, no grant.

### 6.3 `deny.toml`

Two entries, with the domain's list extended:

```toml
  { crate = "zganda-domain", wrappers = [ …, "zganda-testkit" ] },   # the strategies, 6.5
  { crate = "zganda-testkit", wrappers = ["zganda-domain", "zganda-kit", "zganda-app"] },
```

The second is how the existing scheme says "these crates may depend on it": every crate that
dev-depends on the testkit is named, and anything else (`zganda-runtime`, `zganda-shell`, …) that
depends on it fails with `explicitly banned` (the mechanism seen for `zganda-fuzz-replay`).
**cargo-deny cannot tell a dev-dependency from a normal one in this check**: with
`zganda-testkit` moved to `[dependencies]` of `zganda-domain` as well, `cargo deny --locked check
bans` still said `bans ok` (seen). So "nothing ships it" is not expressed by the wrappers.

What does express it: `cargo deny --exclude-dev` ("Exclude dev-dependencies for workspace crates",
from `cargo deny --help`) drops the dev edges from the graph, so a second run with a stricter
file, in which the testkit's wrappers are `["zganda-no-dependents"]`, fails exactly when a normal
dependency exists. Seen: with the normal dependency in place,
`cargo deny --locked --exclude-dev --config <strict>.toml check bans` gave `error[banned]: crate
'zganda-testkit = 0.0.0' is explicitly banned`; with only the dev-dependency, `bans ok`. Costs: a
second configuration file (the ban entry differs, and `[graph] exclude-dev` in the main file would
hide every dev edge, including the existing `zganda-bench` entries) and a second `just deny` line.
`cargo deny --locked check` on the whole tree: `advisories ok, bans ok, licenses ok, sources ok`
(the lock gained `zganda-testkit` and nothing else).

### 6.4 Names, time, a planted panic, doc tests, coverage

- `cargo nextest list -p zganda-domain`: `zganda-domain::corpus corpus::empty`,
  `…corpus::forty-two`, `…corpus::not-utf8`, `…corpus::u32-overflow`, `…corpus::zero`,
  `…corpus regressions::nine`, beside the unit tests (`zganda-domain tests::…`, `props::…`).
- 2,000 further corpus files: `2010 tests run: 2010 passed` in 2.2 s (2.6 s with the separate
  crate earlier; the difference is noise).
- Planted `assert!(!matches!(bytes, [b'z', b'g', b'!', ..]), "planted")` and a regression file
  `crash-aaaa` holding `zg!`: `test regressions::crash-aaaa ... FAILED`, `test panicked:
  planted`, `2011 tests run: 2010 passed, 1 failed`. The failing test names the group and the
  file.
- **A missing or empty directory fails**, as asked (`regressions::inputs`, `…/regressions/
  placeholder_count: No such file or directory` and `… no input files`). The consequence to
  decide: git keeps no empty directory and no crash exists yet, so `fuzz/regressions/<target>/`
  cannot be empty or missing on day one. Either the first stage keeps one hand-written
  regression file per target (here: `nine`), or `regressions` is exempt from the rule.
- `cargo test --workspace --doc` (without the shell, shim and abort test): all `Doc-tests` lines
  `0 passed`; the testkit has none, because `test = false` also turns off its doctests.
  The `harness = false` target is not run by it (it runs under `cargo test` without `--doc`, as any
  integration target).
- `cargo llvm-cov nextest --workspace …` handles the target: 30 tests, `domain/src/lib.rs` 100 %
  of lines. The report now also lists `testkit/src/lib.rs` (84 % of lines) and
  `strategies.rs`: test support is measured like code unless it is excluded
  (`--exclude zganda-testkit`), which the coverage recipe may want.
- `cargo mutants --test-tool=nextest --package zganda-domain`: 3 mutants, 1 caught, 1 missed
  (`replace fuzz_one with ()`, as in `docs/TESTING.md`), 1 unviable; 4.8 s. The replay does not
  kill it, as the corpus inputs satisfy the law.

### 6.5 The dev-dependency cycle

Added to the testkit `src/strategies.rs` (`pub mod strategies`): `placeholder_count()`, a
`proptest` strategy of `zganda_domain::PlaceholderCount` built through the parser
(`any::<u32>().prop_filter_map("…", |n| PlaceholderCount::parse(&n.to_string()).ok())`, in the
spirit of rule 2); `proptest` (the workspace's pin) and `zganda-domain` became normal
dependencies of the testkit. Users: `crates/domain/tests/strategies.rs` (an integration test, with
its proptest in `#[cfg(test)] mod props`) and a `mod shared_strategies` in the unit tests of
`crates/app` (which has no dependency on the domain: it only prints the count and parses the text,
so it needs no import of the type); `zganda-app` gained the dev-dependency.

- **It builds.** Cargo accepts the dev-dependency cycle `zganda-domain` →(dev) `zganda-testkit`
  → `zganda-domain`. Clippy (the `just lint` line) is clean; the 30 tests of the workspace
  pass, the two new ones among them; `cargo deny --locked check` is `ok` (the domain's wrappers
  name the testkit, and the testkit's name its three dev-dependents). `--exclude-dev` strict run: ok.
- **The trap: a unit test of the domain cannot use the testkit's types.** In `crates/domain/src/
  lib.rs` a `#[cfg(test)]` module using `placeholder_count()` fails: `error[E0308]: mismatched
  types … expected PlaceholderCount, found zganda_domain::PlaceholderCount … there are multiple
  different versions of crate zganda_domain in the dependency graph`. The unit-test build of the
  library is one copy of the domain, the testkit's dependency is another. An integration test in
  `tests/` links the normal library, so one copy: that works. Hence the domain's shared-generator
  properties live in `tests/`, and `zganda-app`'s (which does not form the cycle) in its unit tests.
  Rule 12 of `docs/TESTING.md` says one integration binary per crate: `tests/corpus.rs` has to be a
  second one (it has its own harness), so rule 12 needs a sentence.
- **`cargo mutants`**: `--list` for domain, kit and app is the same six mutants as before; with
  `--workspace` it also lists five in the testkit (`replay_files`, `group_trials`, `files`), which
  `--package` leaves out. A run for `zganda-domain` works (above). **`cargo llvm-cov`** works
  (above). Neither is changed by the cycle; the testkit simply appears in coverage and, under
  `--workspace`, in mutation.

### 6.6 Which I would now choose

Given that the testkit exists anyway, **the testkit replay**, for these reasons:

1. One crate fewer. The separate crate needs its own manifest, a `deny.toml` pair and a table
   listing every parser crate, so it knows every pure crate; the testkit knows none (the group is
   an argument), and each parser's replay sits next to its `fuzz_one`, where the next person
   looks.
2. The pure crates' ban holds with no exception and no weakening: the I/O is in a crate whose
   job is I/O, and the 8-line `main` in the parser passes its `clippy.toml` as is (6.2).
3. Test support is where rule 13 of `docs/TESTING.md` already puts a helper that several crates
   share.

Costs against my earlier recommendation, honestly: each pure crate gains a `harness = false`
target and a second integration binary (rule 12 needs amending); the dev-dependency edge
cannot be told from a normal one by the usual `deny.toml` check, so a "nothing ships it" guard
needs the second `--exclude-dev` run (6.3); the dev-dependency cycle forbids unit tests that use
shared domain generators in the domain itself (6.5) and will do the same for `zganda-kit` once
the testkit depends on it; coverage and mutation see the testkit. The separate crate had none of
these: its edges were plain, and it needed a table entry per target. If the testkit's generators
were to grow a dependency on every pure crate, the cycle becomes a rule that every pure crate's
generator tests live in `tests/`; I would then reconsider splitting the generators from the
replay, so that the replay half (which depends on nothing of ours) stays free of the cycle.
