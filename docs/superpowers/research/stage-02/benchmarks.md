# Research: the benchmark harness that records results with the hardware they were taken on

Area of stage 2. Today is 2026-12-09. Everything below is marked **verified** (a file read under
`~/.cargo/registry/src/` or a URL read today, or a command run today; the command or URL is
named) or **recalled** (memory, not checked). Runs were made in a clone of the repository's
branch (commit `d8ba537`) under the scratch directory
`/private/tmp/claude-501/s/911785713562/scratchpad/stage2/benchmarks/`, and, for Valgrind, in a
clone `~/scratch-stage2-bench` of `zganda-linux`, removed afterwards. Nothing in the repository
was changed but this file.

## 1. What I would propose

**The shape.** One recipe runs every benchmark that can run on the machine and writes one record
file for the run. The record holds the results and the facts of the machine, the toolchain and
the commit. The record is committed under a directory of its own. A later stage compares by
asking the two tools to compare their own baselines, not by a comparison of ours.

**What a programmer meets.**

```sh
mise exec -- just bench                  # runs, writes records/<run>.toml, prints where
mise exec -- just bench-compare <record> # re-runs and compares with a stored record
```

- `just bench` runs `cargo bench --locked -p zganda-bench --bench parse -- --save-baseline
  <label> --noplot` on every platform and, on Linux, `--bench parse_instructions --
  --save-baseline=<label> --save-summary=pretty-json`. `<label>` is the short commit, with a
  `-dirty` suffix when `git status --porcelain` is not empty. (Both flags are verified below.)
- The record is one small file per run: `benchmarks/<UTC date>-<short commit>-<host id>.toml`
  (the directory name is a choice for the developer). It has four tables.
  - `[machine]`: the model identifier, chip or CPU name, memory, cores by kind, operating system
    and version, kernel, architecture, whether it is a virtual machine, power source and
    battery level, the thermal warning state.
  - `[toolchain]`: `rustc -vV`'s release, commit and LLVM; on Linux the Valgrind version and
    `gungraun-runner`'s.
  - `[source]`: the full commit and whether the tree was dirty.
  - `[[result]]`: for criterion, `name`, `unit = "ns"`, the `slope`, `median`, `mean`,
    `std_dev` point estimates and the 95 % bounds of `slope` and `median`, the sample count; for
    gungraun, `name`, `Ir` and, kept only as information, the cache counts and `EstimatedCycles`.
- Where a record is compared, `just bench-compare` copies the record's saved criterion
  baseline back into `target/criterion/<bench>/<label>/` and runs `--baseline <label>`; on Linux
  it passes `--baseline=<label> --callgrind-limits=ir=<n>%`, which exits 3 on a regression.

**What needs a script of ours, and what does not.** Neither criterion nor gungraun records
anything about the machine (verified: no such field in either's output, and no such code in
either's source). Something must collect the facts and join them to the results. Three ways, in
order of how little they write:

1. *No script.* The recipe appends the raw output of the commands of §4 (`sysctl`, `sw_vers`,
   `pmset -g batt`, or `lscpu`, `/etc/os-release`, `uname -srm`) and `rustc -vV` and `git
   rev-parse HEAD` to a text file beside a copy of the baseline directories. No parsing, nothing
   to type-check. A person reads it; a later stage compares the baselines with the tools.
2. *A recipe-sized TypeScript script* under `tools/` that runs the same commands, reads
   `estimates.json` and `summary.json`, and writes the TOML above. It enforces nothing; it is
   joining. It is the only part that is ours, about 100 lines, and it is linted and typed like
   the four that exist.
3. *`sysinfo`* in a Rust program: rejected for the reasons in the table of §2.

I would start with 1 for the machine and copy the tools' own files for the results, and move to
2 only when a stage needs to read the numbers back in a program. That is the developer's call.

**Rules to write beside it** (§3 gives the reasons).

- A wall-time budget is measured, recorded and gated on one named reference machine, plugged in
  and idle, and nowhere else. A wall time from a laptop on battery, a virtual machine or a shared
  CI runner is information, never a gate.
- An instruction-count budget (`Ir` only) may gate on any Linux machine of the same architecture,
  compiler and Valgrind version; the record says which.
- A comparison across two records is valid only when the `[machine]` and `[toolchain]` tables
  agree on model, operating system, rustc and, for gungraun, Valgrind version.

## 2. The field

Dates and counts are from the crates.io API fetched today (verified). "Rel." is releases in the
last twelve months. Repository facts are from `gh api` today (verified).

| Tool | Version, date | Rel. | Owner, licence | Stores what, where | Verdict |
| --- | --- | --- | --- | --- | --- |
| `criterion` (decided) | 0.8.2, 2026-02-04 | 1 | criterion-rs org; Apache-2.0 OR MIT | `target/criterion/<bench>/{new,base,<name>,change}/`: JSON, local files (§4.1) | Keep. Baselines are the comparison it offers |
| `gungraun` (decided) | 0.20.1, 2026-11-28 | 12 | gungraun org; Apache-2.0 OR MIT | `target/gungraun/<pkg>/<file>/<group>/<fn>/`: callgrind `.out`, `.log`, `summary.json` | Keep. Linux only; has limits and exit code 3 |
| `cargo-criterion` | 1.1.0, 2021-07-28 (repo last pushed 2025-05-17, last commit "Update README") | 0 | bheisler; Apache-2.0/MIT | `--message-format=json` stream, HTML history; reads criterion over a socket | Reject: unmaintained in practice, and criterion itself refuses `--baseline`, `--save-baseline` (other than `base`) and `--load-baseline` when run under it |
| `critcmp` | 0.1.8, 2023-07-12 (repo pushed 2024-09-25) | 0 | BurntSushi; Unlicense/MIT | Reads `target/criterion`; `--export` writes one JSON of a baseline | Reasonable for a person comparing two baselines; its README says it reads "undocumented internal data" of criterion, tested to 0.3.3. Not run here (installing is not allowed) so unverified against 0.8.2 |
| `criterion-table` | 0.4.2, 2022-03-15 | 0 | nu11ptr | Markdown tables from `cargo criterion` JSON | Reject: needs `cargo-criterion`; idle since 2022 |
| `cargo-benchcmp` | 0.4.5, 2024-08-29 | 0 | BurntSushi | Compares libtest `bench:` text | Reject: for libtest, not criterion's JSON |
| `iai` | 0.1.1, 2021-01-24 | 0 | bheisler | Nothing persistent | Reject: abandoned; `gungraun` is the successor line (it was `iai-callgrind`, still 0.16.2 on crates.io) |
| `divan` (already rejected) | 0.1.21, 2025-04-10 | 0 | nvzqz | Nothing: no baseline or output-file option in `src/cli.rs`, grep for "baseline" and "json" finds only prose | Only noted: it records nothing |
| Bencher (`bencher.dev`) | CLI and server in `bencherdev/bencher`, pushed 2026-12-03; licence field `NOASSERTION` | n/a | Bencher; Apache-2.0 or MIT, but anything under a directory named `plus` carries the Bencher Plus License (README, read) | A server database of reports; Bencher Metric Format JSON in; thresholds and alerts; `bencher run --error-on-alert` fails the job | Self-hostable with Docker (docs: "Bencher Self-Hosted Quickstart"), so no outside service is needed, but it is a server to run and keep; adapters exist for criterion and gungraun. A **testbed is only a name**, defaulting to `Linux`, `macOS` or `Windows`; a hardware "Spec" exists only for its own bare-metal runners. So it does not capture the machine either. Strongest alternative if the developer wants history and alerts later |
| CodSpeed | `codspeed-criterion-compat` 6.1.0, 2026-11-20 (14 releases a year) | 14 | CodSpeedHQ; MIT OR Apache-2.0 | Their cloud service | Sends results outside by default and replaces criterion by a compat crate: against the project's default. Its simulation mode supports arm64 (action release notes, search snippet; Ubuntu 26.04 on x86_64 and arm64); its wall-time mode "needs a dedicated runner" of theirs (`codspeed-macro-arm64-graviton-ubuntu-22-04`, docs). Reject for now |
| `github-action-benchmark` | README read | n/a | rhysd; MIT | A JSON data file kept in a `gh-pages` branch or a cache; chart page; alert comment; `fail-on-alert`; default threshold 200 % | Parses `cargo bench` text, so for criterion it would use `--output-format bencher`, which prints whole nanoseconds ("5 ns/iter (+/- 0)" for a 5.5 ns function: verified), losing the precision. Its own README puts runner noise at "+- 10~20 %". Reject |
| `hyperfine` | 2.0.0, 2026-10-07 | 4 | sharkdp; MIT OR Apache-2.0 | `--export-json`, CSV, Markdown to a file you name; no history | Not in the project (grep of manifests, docs, `mise.toml`, justfile found nothing); `mise registry` lists `aqua:sharkdp/hyperfine` and `cargo:hyperfine`. For whole-program times (start-up). It records nothing of the machine either |
| `sysinfo` (to describe the machine) | 0.40.5, 2026-11-30 | 18 | GuillaumeGomez; MIT | In memory | Works (§4.3) but 48 packages in a throwaway lock with the Windows and Objective-C bindings, Rust 1.95; reject for a task five commands do |
| `os_info` | 3.15.0, 2026-05-19 | 2 | stanislav-tkach; MIT | In memory | Works, but reports `bitness: X64` on arm64 (§4.3). Reject |
| `raw-cpuid` | 11.6.0, 2025-09-05 | 0 | gz; MIT | In memory | Reads the x86 CPUID instruction (recalled): useless on the project's two present platforms. Reject |

Not credible here: `iai-callgrind` under its old name, and `bencher` (the 2018 libtest-shaped
crate, 0.1.5), neither of which is the Bencher service.

Advisories: I did not query RustSec for the crates above; none is proposed as a dependency, so
the brief's per-library table is not filled for them. `critcmp`, `hyperfine` and `bencher` would
be tools in `mise.toml`, not crates in `Cargo.lock`.

## 3. Reasoning per decision

### 3.1 What criterion gives, and what it leaves to us

Verified by reading `criterion-0.8.2/src` and by the runs of §4.1.

- **Files.** For each benchmark id, `target/criterion/<id>/new/` holds `benchmark.json`,
  `estimates.json`, `sample.json`, `tukey.json`. After a run, `base/` is a copy of the same four
  (`copy_new_dir_to_base`, called with the baseline name; the default name is `base`).
  `--save-baseline NAME` writes `NAME/` instead of `base/`. A comparison writes
  `change/estimates.json`. With `default-features = false` no `report/` directory is made: the
  plot code is compiled out, though `--noplot` and `--plotting-backend` are still accepted.
  `csv_output` is a separate feature and is off, so no `raw.csv`.
- **Fields.** `benchmark.json`: `group_id`, `function_id`, `value_str`, `throughput`, `full_id`,
  `directory_name`, `title`. `estimates.json`: five estimates (`mean`, `median`,
  `median_abs_dev`, `slope`, `std_dev`), each with `point_estimate`, `standard_error` and
  `confidence_interval {confidence_level, lower_bound, upper_bound}`; the unit is nanoseconds
  (`slope.point_estimate` 5.5496 for the run printing 5.5496 ns). `sample.json`: `sampling_mode`
  ("Linear" or "Flat"), `iters[]`, `times[]` (100 each). `tukey.json`: four outlier fences.
  `change/estimates.json`: relative `mean` and `median` change with its interval (as a
  fraction: 0.0438 is +4.38 %).
- **Nothing about the machine.** No field names a host, CPU, operating system, compiler or
  commit, and a search of `src/` for hostname, cpuinfo, uname or rustc finds nothing. The files
  hold no path either, so they are safe to commit.
- **Options (all present in `configure_from_args`).** `--save-baseline NAME`;
  `--baseline NAME` (compare; panics, exit 101, when the baseline does not exist: "Baseline
  'nope' must exist before comparison is allowed"); `--baseline-lenient NAME`;
  `--load-baseline NAME` together with `--baseline OTHER` (compare two saved baselines with no
  run: verified, it printed `change: [−19.542% −15.610% −12.006%]`); `--discard-baseline`;
  `--noplot`; `--quick` (stops when the significance level is reached; conflicts with
  `--sample-size`; 0.2 s instead of 8 s); `--sample-size N`; `--measurement-time S`;
  `--warm-up-time S`; `--nresamples`; `--noise-threshold`; `--significance-level`;
  `--confidence-level`; `--profile-time S`; `--list`; `--test`; `--output-format
  criterion|bencher`. `CRITERION_HOME` moves the output directory.
- **`--message-format json` does not exist in criterion.** It is an option of `cargo-criterion`
  (the book's "External Tools" page, read). Run on the benchmark binary it fails with
  "unexpected argument found", exit 2 (verified). Under `cargo-criterion` (it sets
  `CARGO_CRITERION_PORT`), the library refuses `--baseline`, `--load-baseline` and any
  `--save-baseline` but `base`, with "Error: baselines are not supported when running with
  cargo-criterion" (source, `lib.rs`). So the two paths exclude each other: `cargo-criterion`
  gives machine-readable output and no baselines; plain criterion gives baselines and JSON files
  but no stdout stream.
- **Thresholds.** The defaults in `Default for Criterion` are: noise threshold 0.01 (1 %),
  significance level 0.05, confidence level 0.95, 100 samples, 100 000 resamples, 3 s warm-up,
  5 s measurement. (The book's page on command-line output says the noise threshold defaults to
  2 %; the source, which is what runs, says 1 %.) A change is reported "regressed" when a
  t-test finds p below the significance level and the whole confidence interval of the mean
  change lies above the noise threshold (`compare_to_threshold`).
- **It never fails the build.** A planted slowdown reported "Performance has regressed." and
  `cargo bench` still exited 0 (§4.4). A gate on a wall time therefore needs something that
  reads `change/estimates.json` or the text, which is the script the project is told not to
  write where a tool exists (Bencher's `--error-on-alert` and `github-action-benchmark`'s
  `fail-on-alert` are the tools; both are rejected above on other grounds).
- **The project's features** (`default-features = false`, `cargo_bench_support`) leave out only
  the HTML and plots and rayon. Baselines, `--quick`, `--output-format bencher` and the JSON
  files are all present.

### 3.2 What gungraun gives

Verified by `gungraun-runner-0.20.1/src/runner/args.rs`, `summary/model.rs` and the runs of §4.2.

- **Options** (each also an environment variable `GUNGRAUN_<NAME>`): `--save-baseline[=NAME]`,
  `--baseline[=NAME]`, `--load-baseline[=NAME]` (with `--baseline`; compares two saved ones with
  no run), all with **`=` required** (`--baseline main` does not parse); `--save-summary[=json|
  pretty-json]`; `--output-format` (default, json, pretty-json); `--callgrind-limits`
  (`ir=5%`, `ir=10000`, `@all=10%,ir=5%|10000`), whose breach makes the program exit with
  **code 3**; `--regression-fail-fast`; `--tolerance`; `--home DIR` (default
  `target/gungraun`); `--separate-targets`; `--parallel`; `--callgrind-metrics`.
- **Files.** `target/gungraun/zganda-bench/parse_instructions/parse/parse_a_ten_digit_count/`
  held, after `--save-baseline=main --save-summary=pretty-json`:
  `callgrind.parse_a_ten_digit_count.out.base@main` (9 235 bytes, mode 0600),
  `callgrind.parse_a_ten_digit_count.log.base@main` (1 200 bytes) and `summary.json`
  (6 592 bytes). The `.out` is the baseline proper: `--baseline=main` reads it.
- **`summary.json`** (schema version `"7"`): `baselines` (a pair), `benchmark_exe`,
  `benchmark_file`, `duration_ns`, `function_name`, `group`, `kind`, `module_path`,
  `output_dir`, `package_dir`, `profiles[]` (each: `tool`, `started_at`, `duration_ns`,
  `process_ns`, `data.total.metrics` and per-part metrics, each metric as `values {new, old}`
  and, when compared, `change {diff_pct, factor}`, and `regressions[]`), `project_root`,
  `started_at` (RFC 3339), `version`. The crate `gungraun-summary` 7.0.0 (2026-09-26) parses it
  in Rust.
- **Environment recorded:** the start time, the benchmark's path, `project_root` as an
  **absolute path** (`/home/admin/scratch-stage2-bench`), and in the `.out` file `cmd:` and
  `creator: callgrind-3.26.0` and the simulated cache sizes (`I1 cache: 32768 B`, `LL cache:
  8388608 B`). No CPU, kernel or distribution. The absolute paths mean a summary should be
  stripped of them before being committed (the home directory names a person).
- **Stability.** `Ir` was 149 here and 149 in the stage's earlier log (a different run, same
  commit family). The cache counts were not the same: L1 hits 160, RAM hits 6, estimated cycles
  370 here; 161, 5 and 336 in the log row of 2026-12-09. So a limit belongs on `Ir` alone;
  the others vary a little with the machine and are information.

### 3.3 Where the record lives

| Option | What it costs | What a later stage does to compare |
| --- | --- | --- |
| (a) A row typed in a Markdown log, as now | Nothing to build. The machine is typed by hand ("Mac17,7, macOS 26.7.3, Apple M5 Max") and has no power state, memory or compiler. Numbers are retyped, so they can be mistyped | Reads the row and runs again by hand; no tool can use it |
| (b) A file per run, committed (criterion baseline directory or a TOML) | A directory in the repository and the habit of writing one at each stage that has a budget. About 4 KB per criterion benchmark (`estimates.json` 1 KB, `sample.json` 2 KB, two small files) and 9 KB per gungraun benchmark. A recipe, and optionally one script | `--baseline`, `--load-baseline`, `--callgrind-limits` against the stored files; or a person diffing two TOML files |
| (c) Baselines only on the machine; the result in the pull request | No build; the baseline dies with the `target/` directory and the machine | Nothing reproducible; a stage can compare only on the same machine, before it cleans |
| (d) Artifacts of an on-request workflow | A workflow (it must pass `actionlint`, `zizmor`, `pinact`), runner minutes on Linux arm64; artifacts expire (GitHub's default retention is 90 days, recalled) | Download and compare; the runner's wall times are noise (§3.4); only the instruction counts mean anything |
| (e) An outside service (Bencher Cloud, CodSpeed) | Sends results out against the default; an account and a token | The service's thresholds. Bencher self-hosted keeps data in-house at the price of running it |

What established projects do (verified by reading their repositories today):

- **rustc-perf** (the compiler's own): dedicated Hetzner AX-42 machines with an 8-core AMD Ryzen
  7 PRO 8700GE, documented with the full `lscpu` in `docs/deployment.md`; the default metric is
  instructions, because it "has the least variation" (collector README); the results live in a
  server database, not in the repository.
- **The regex crate's `rebar`**: records are CSV files committed to the repository under
  `record/<group>/<date>/<engine>.csv` (README's `rebar report` line); a tool compares them.
  This is option (b).
- **Bevy**: criterion benchmarks in `benches/`; the README tells a person to use `--save-baseline`
  and `critcmp`; the results are not kept in the repository (README, read). Option (c).
- **tokio**: criterion 0.5.1 in `benches/`; CI runs `cargo check --benches` only (`ci.yml`,
  grep), so nothing is measured in CI.
- **nextest:** I did not check; not cited.

The pattern is: where results are kept at all, a committed plain file (rebar) or a dedicated
quiet machine with its hardware documented (rustc-perf); projects on shared runners do not
measure.

### 3.4 Noise, and which machine a budget is measured on

- **criterion's own words** (FAQ, read): on CI "you probably shouldn't (or, if you do, don't
  rely on the results). The virtualization used by Cloud-CI providers ... introduces a great
  deal of noise ... and Criterion.rs' statistical analysis can only do so much to mitigate
  that." The analysis page says it is "best to benchmark on a quiet computer".
- **gungraun's guide** (read): it "excels in CI environments because it produces consistent
  measurements even in noisy virtualized systems"; its `perf` mode "behaves much closer to
  wall-clock benchmarking".
- **github-action-benchmark** says its own example runners swing "+- 10~20 %".
- **rustc-perf** chose instructions for the same reason, in the words of a maintainer: wall time
  "has high variance, which makes it very hard to use in practice"; changes under 1 % are
  hard to see (internals.rust-lang.org thread, search snippet).

**Measured here** (§4.5): twelve full criterion runs of the one benchmark on this laptop gave slope
estimates from 5.55 ns to 11.77 ns, a factor of 2.1, with a median near 6.0 ns. An unchanged
build compared against a baseline taken minutes earlier printed "Performance has regressed",
`+4.38 %`, p = 0.00. The laptop was on battery (34 % to 36 %, `pmset -g batt`), and other
agents were building and benchmarking on it at the same time, which is just the condition the
facts of the machine record must capture. A planted slowdown of 75 extra instructions (+50 %
`Ir`) showed as only +12 % to +17 % in wall time, inside the spread of the unchanged runs.

**Recommended rule (for the developer to decide).** A wall-time budget names its reference
machine and is gated nowhere else. The reference is a machine the developer chooses, plugged in,
idle, with the power state in the record. Others record without gating. An instruction-count
budget gates on Linux arm64 (`zganda-linux`, and CI's `ubuntu-26.04-arm`, which is the same
architecture; I could not test the runner, so the claim that it gives the same `Ir` is
unmeasured) and says so. macOS has no instruction counts (Valgrind does not support recent
macOS: `docs/PLATFORMS.md`), so a macOS budget is a wall time on the reference Mac.

### 3.5 Larger measurements (so that the record does not shut them out)

One paragraph each; none is designed here.

- **A million-row load.** The Rust community uses criterion with `iter_batched` or
  `iter_batched_ref` to build a large input once per batch, with `sample_size(10)` and a long
  `measurement_time`, or `iter_custom` to time only the part wanted; a custom `Measurement`
  exists in criterion (the book lists "Custom Measurements"). The record needs a free unit
  (`ns`, `rows/s`) and the sample count, which the table above has.
- **Memory in use.** A counting global allocator (`dhat` 0.3.3, 2024-02-04; `stats_alloc`
  0.1.10, 2022-03-30; `peak_alloc` 0.3.0, 2025-06-23), or `dhat` under Valgrind, which
  `gungraun` also offers as a tool (`--dhat-limits`, verified in the argument list). It yields
  bytes, not nanoseconds, so a record row needs a `unit` field.
- **Start-up to first frame.** `hyperfine` for a whole process (`--export-json`, `--warmup`,
  `--prepare`); or the program prints its own `QElapsedTimer` reading at the first frame
  (`QQuickWindow::frameSwapped`, recalled), which is a figure produced by the program under
  test. The record needs a row without criterion statistics: a unit, a value and a count.
- **Frame times in a Qt Quick scene.** `QSG_RENDER_TIMING` (environment variable, recalled) and
  `frameSwapped` timestamps; `qmlbench` in Qt's own repository (recalled). Needs many values per
  run (a distribution, not one estimate), and an on-screen display, so only the desktop machine.

Consequence for the format: a result is `name`, `unit`, `kind` (what produced it) and a
small set of statistics, and may be a list of raw values. Criterion's and gungraun's own files
are kept as they are beside it, so nothing is lost for those two.

## 4. What the builds said

Verification-log form: date, machine, command, result. All dates 2026-12-09. The host is
Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GB, on battery (34 % to 36 %, "discharging"). Raw
outputs: `host-machine.txt` and `linux-machine.txt` in the scratch directory.

### 4.1 criterion

| Machine | Command | Result |
| --- | --- | --- |
| host | `mise exec -- cargo bench --locked -p zganda-bench --bench parse` in a clone of `d8ba537` | Built in 21.9 s; `parse_a_ten_digit_count time: [5.5031 ns 5.5496 ns 5.5971 ns]`, 12 high mild outliers. Files: `target/criterion/parse_a_ten_digit_count/{new,base}/{benchmark,estimates,sample,tukey}.json`; no `report/` directory. `new` and `base` byte-identical on a first run |
| host | `… -- --save-baseline main --noplot`, then `… -- --baseline main` | First `[5.8876 ns 5.9474 ns 6.0072 ns]`; second `[6.1212 ns 6.1718 ns 6.2196 ns]`, `change: [+2.9732% +4.3809% +5.7689%] (p = 0.00 < 0.05)`, "Performance has regressed." **On unchanged code.** Directory `main/` and `change/estimates.json` appeared |
| host | the benchmark binary with `--bench --output-format bencher --quick --noplot` | `bench:           5 ns/iter (+/- 0)`: whole nanoseconds |
| host | the binary with `--bench --message-format json` | `error: unexpected argument found`, exit 2 |
| host | `--bench --quick --noplot` | 0.22 s; `[5.8281 ns 6.0640 ns 6.1230 ns]` |
| host | `--bench --sample-size 20 --measurement-time 1 --warm-up-time 1 --noplot` | 2.9 s |
| host | `--bench --load-baseline main --baseline base` | No run; compared two saved baselines |
| host | `--bench --baseline nope` | panic at `analysis/mod.rs:56`, exit 101 |
| host | `CRITERION_HOME=<dir> … --quick --save-baseline x` | Files written under `<dir>`, not `target/` |

The `new/estimates.json` of the first run, in full (5 keys, one line in the file):
`slope` point estimate 5.549615634328001, 95 % interval 5.503094635218082 to 5.597121547960293,
standard error 0.0240610; `mean` 5.487; `median` 5.434; `median_abs_dev` 0.1042; `std_dev`
0.1711.

### 4.2 gungraun, in `zganda-linux`

Machine: OrbStack VM, Ubuntu 26.04.1 LTS, Linux 7.2.12-orbstack, aarch64, valgrind-3.26.0,
`gungraun-runner` 0.20.1 from `mise.toml`.

| Command | Result |
| --- | --- |
| `git clone -b stage-02-verification-toolkit <host repo> ~/scratch-stage2-bench`; `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions -- --save-summary=pretty-json --save-baseline=main` | Built in 13 s (the runner was already installed); `Instructions: 149`, `L1 Hits: 160`, `LL Hits: 0`, `RAM Hits: 6`, `Total read+write: 166`, `Estimated Cycles: 370`; "Gungraun result: Ok. 1 without regressions"; exit 0. Files: the `.out.base@main`, `.log.base@main` and `summary.json` of §3.2 |
| `… -- --baseline=main --callgrind-limits="ir=1%" --save-summary=pretty-json` (unchanged) | Every metric `(No change)`; Ok; exit 0 |
| clone removed: `rm -rf ~/scratch-stage2-bench`; `ls ~` shows no such directory | done (`~/scratch-stage2-fuzz` there belongs to another task) |

### 4.3 Describing the machine

Host (`host-machine.txt`):

- `sysctl -n machdep.cpu.brand_string`: `Apple M5 Max`.
- `sysctl hw.model hw.memsize hw.ncpu hw.perflevel0.physicalcpu hw.perflevel0.name
  hw.perflevel1.physicalcpu hw.perflevel1.name`: `Mac17,7`; 137438953472; 18; 6 `Super`; 12
  `Performance`. `hw.perflevel2.*` is "unknown oid". `hw.cpufrequency` is also unknown (Apple
  silicon). `kern.hv_vmm_present: 0`. Core kinds are named by the chip generation ("Super", not
  the earlier "Performance"/"Efficiency"), so a record must keep the names as read.
- `sw_vers`: macOS 26.7.3, build 25G342. `uname -srm`: `Darwin 25.6.0 arm64`.
- `system_profiler SPHardwareDataType`: model name, identifier, chip, "Total Number of Cores: 18
  (6 Super and 12 Performance)", memory. It also prints the serial number and hardware UUID,
  which must never be recorded (I filtered them from the saved file); it is slow and prints a
  stderr line. `sysctl` gives the same without the identifiers.
- `pmset -g batt`: "Now drawing from 'Battery Power'; 34%; discharging". `pmset -g therm`:
  "No thermal warning level has been recorded". `pmset -g | grep powermode`: 0 (low-power mode
  off, recalled meaning).

`zganda-linux` (`linux-machine.txt`), what a virtual machine says about itself:

- `lscpu`: `Vendor ID: Apple`, **`Model name: -`**, `CPU(s): 18`, "Core(s) per cluster: 18",
  `CPU max MHz: 2000` and min 2000 (a fixed figure, not the chip's real frequency; the host's
  `sysctl` `freq=4608` MHz seen through `sysinfo` is also not given here), BogoMIPS 48.00, a
  flags line (`asimd`, `sha3`, `i8mm`, `bf16`...), L1d 2.3 MiB (18 instances), L2 48 MiB (3
  instances), L3 64 MiB. `/proc/cpuinfo`: `CPU implementer 0x61` (Apple), `CPU part 0x000`, no
  model name. Nothing says M5 or Max.
- `lscpu` says 18 CPUs and `nproc` says 17 (the machine's cgroup limit). The memory is 33.7 GB
  (not the host's 137 GB).
- `systemd-detect-virt`: `lxc`. `/sys/class/dmi/id` does not exist, so no product name. No
  `/sys/class/power_supply`. The governor is `performance`.
- `/etc/os-release`: Ubuntu 26.04.1 LTS (Resolute Raccoon). `uname -srm`: `Linux
  7.2.12-orbstack-00394-gbecdd6130068 aarch64`.
- `lscpu --json` gives the same fields as `{field, data}` pairs with trailing colons in the names.
  It would need parsing by key.

So: **the chip generation of the host is invisible from inside the virtual machine.** A Linux
record made there must carry the host's description from outside (the record of the Mac) or
say "OrbStack VM on <host id>".

Crates, run in a throwaway package outside the repository (`sysprobe`, 20 lines, Rust 2024;
48 packages in its lock; not linted):

| | macOS host | `zganda-linux` |
| --- | --- | --- |
| `sysinfo` 0.40.5 | cpus 18, physical 18, brand "Apple M5 Max", frequency 4608, memory 137438953472, "macOS 26.7.3 Tahoe", kernel 25.6.0, arch arm64, product name `Mac17,7` | cpus 18, **brand ""**, vendor "Apple", frequency 2000, memory 33669160960, "Linux (Ubuntu 26.04)", kernel `7.2.12-orbstack…`, arch aarch64, **product name: Err** |
| `os_info` 3.15.0 | `Macos 26.7.3`, `bitness: X64`, architecture "arm64" | `Ubuntu 26.04.0`, codename "resolute", `bitness: X64`, architecture "aarch64" |

`sysinfo` adds no fact the commands do not give, knows no split of core kinds, and says what
`lscpu` says in the VM. `os_info` calls an arm64 machine `X64` (it means 64-bit).
`raw-cpuid`: not built; its crate reads x86 CPUID (recalled).

**What a GitHub runner says** (recalled, not checked: I may not start a workflow): a hosted
Linux arm64 runner is a virtual machine on Azure; `lscpu` there names the CPU model and the
hypervisor; `/sys/class/dmi/id` is likely present. I give no figures.

**Windows later** (recalled, unchecked): `Get-CimInstance Win32_Processor` and
`Win32_ComputerSystem`, or `systeminfo`; `rustc -vV` and `git` are the same everywhere.

**Which facts matter for comparing two results** (my judgement from the evidence above):

1. The chip or CPU name, and the model identifier (the VM hides both).
2. Core counts by kind: the benchmark thread may land on a "Super" or a "Performance" core, and
   macOS gives no control over which. This alone may explain a spread.
3. The operating system and kernel versions; whether it is a virtual machine and which.
4. Power source, battery level, low-power mode, thermal warning (macOS: `pmset`). Not available
   in the VM.
5. `rustc -vV` (release, commit, LLVM) and the Valgrind version for counts.
6. The commit, and whether the tree was dirty. The profile settings follow from the commit's
   `Cargo.toml`, so naming the commit is enough.
7. Memory size matters little for the present benchmarks; it will for a million-row load.

### 4.4 Planted slowdown

Change, in the scratch clone only, to `PlaceholderCount::parse` in `crates/domain/src/lib.rs`:
a loop over the bytes of the text adding each into a `black_box`ed accumulator (5 lines).

- **criterion, host:** `… -- --save-baseline main --noplot` on the original; then with the change
  `… -- --baseline main --noplot`: `time: [8.1675 ns 8.3238 ns 8.5091 ns]`, `change: [+12.518%
  +16.544% +20.664%] (p = 0.00 < 0.05)`, "Performance has regressed.", **exit 0**. Shown, but the
  same output appeared for no change at all (§4.1, +4.38 %), so on this machine the harness
  cannot tell a small real slowdown from noise, and a large one only by its size.
- **gungraun, `zganda-linux`:** the same change; `… -- --baseline=main --save-summary=pretty-json`:
  `Instructions: 224|149 (+50.3356%) [+1.50336x]`, `L1 Hits 268|160 (+67.5000%)`, `Estimated
  Cycles 478|370 (+29.1892%)`; "Gungraun result: Ok. 1 without regressions", **exit 0** (no limit
  set). With `--callgrind-limits="ir=5%"`: "Performance has regressed: Instructions (149 -> 224)
  regressed by +50.3356% (>+5.00000%)", "Gungraun result: Regressed. 0 without regressions; 1
  regressed", cargo's "bench failed ... (exit status: 3)". `summary.json` held
  `"regressions": [{"Soft": {"diff_pct": "50.33557046979866", "limit": "5", "metric":
  {"Callgrind": "Ir"}, "new": 224, "old": 149}}]`.

### 4.5 Noise on the host

Twelve full runs of the unchanged benchmark (slope point estimates): 5.55, 5.95 (baseline run),
then with the output directory elsewhere: 11.77 (the mid value of the printed interval), 6.56,
6.38, 6.25, 5.90, and a second set read from `estimates.json` slopes: 5.96, 5.96, 5.75, 6.21,
9.41. The logged rows of the stage were 5.84 and 5.51 ns. Range 5.5 to 11.8 ns; most runs 5.8
to 6.6; two runs were roughly double. The computer was shared with other processes (builds
started by other tasks), on battery. The sample is too small and the conditions too uncontrolled
to give a standard deviation of the machine; it shows only that spread across runs is larger
than the interval each run reports (about ±0.1 ns).

## 5. Conflicts with the rules, pitfalls, what is unmeasured, the developer's choices

**Conflicts with the rules.**

- Rule 3 / the brief: nothing here needs a new crate. A record writer, if the developer wants
  one, is a TypeScript script under `tools/`, which the brief allows if it enforces no rule and
  does not redo a tool. Comparing two records' numbers in our script would redo what
  `--load-baseline` does; hence the proposal to compare through the tools.
- Rule 10: `summary.json` holds absolute paths of the working directory (a home directory in my
  runs) and the callgrind `.out` holds `cmd:` and `ob=` lines with paths. Commit neither raw.
  `system_profiler` prints a serial number and a hardware UUID. The record must hold neither.
  Criterion's four files hold no path.
- The lints do not touch a recipe or a script of this kind. A change to `crates/bench` (for
  instance a custom criterion configuration) is under the bench crate's own lint table.
- `--baseline` of gungraun needs `=`; `--baseline main` fails. A recipe must use the equals form.

**Pitfalls seen.**

- criterion exits 0 on a regression and reports a false regression on unchanged code (+4.38 %).
- `--output-format bencher` rounds to whole nanoseconds, useless for a 5 ns function.
- A stripped benchmark binary makes gungraun count 0 and say Ok (already in `docs/TESTING.md`);
  a record taken without `[profile.bench]` is silently wrong.
- A saved criterion baseline is keyed by benchmark id and baseline name only: nothing stops a
  baseline from one machine being compared with a run on another. Only the record's `[machine]`
  table says so, and nothing enforces that it is read.
- gungraun's cache counts and estimated cycles moved by a few between two machines on the same
  commit; only `Ir` held still.
- `lscpu` in the VM reports 18 CPUs, `nproc` 17.
- `cargo-criterion`'s last release is 2021 and its last commit 2025-05-17.
- Bencher's licence field is `NOASSERTION`: part of the tree is under "Bencher Plus License".

**Unmeasured.**

- A GitHub-hosted `ubuntu-26.04-arm` runner: its `lscpu`, its noise, and whether `Ir` equals the
  VM's. No workflow was started.
- `critcmp` against criterion 0.8.2's files; `hyperfine` runs; Bencher and CodSpeed themselves
  (no account, nothing sent out).
- RustSec advisories and `unsafe` counts of `sysinfo`, `os_info`, `raw-cpuid` (not proposed).
- The noise of the Mac with nothing else running and on mains power. The spread above is not
  that measurement; it would be the reference machine's baseline.
- Whether the Windows commands named work.
- tokio's and nextest's benchmark practice beyond what is cited.

**Choices that are the developer's.**

1. Whether a record is a copy of the tools' files plus raw command output (no script), a TOML
   written by a script, or a Markdown row as now.
2. The directory and the naming of records, and whether the callgrind `.out` (needed for
   `--baseline=`) is committed or only the `summary.json`.
3. Which machine is the wall-time reference, and under what conditions (plugged in; idle).
4. Whether any wall time may fail a gate. My evidence says no.
5. The instruction-count limit in percent (the planted 50 % is far above any need; the
   logged counts repeat to the instruction).
6. Whether history and alerts justify running a self-hosted Bencher later.
7. Whether `hyperfine` enters `mise.toml` for the start-up measurements (it is in mise's
   registry as `aqua:sharkdp/hyperfine`; 2.0.0 is from 2026-10-07, over three days old).

**Sources.**

- `criterion-0.8.2/src/lib.rs`, `analysis/mod.rs`, `analysis/compare.rs`, `report.rs`,
  `Cargo.toml`; `gungraun-runner-0.20.1/src/runner/args.rs`, `summary/model.rs`;
  `gungraun-0.20.1/Cargo.toml` (all in `~/.cargo/registry/src/`).
- `https://bheisler.github.io/criterion.rs/book/faq.html`, `.../analysis.html`,
  `.../cargo_criterion/external_tools.html`.
- `https://gungraun.github.io/gungraun/latest/html/best_practices.html` (search extract).
- `https://github.com/bheisler/cargo-criterion`, `https://github.com/BurntSushi/critcmp`,
  `https://github.com/benchmark-action/github-action-benchmark` (READMEs).
- `https://bencher.dev/docs/reference/bencher-metric-format/`,
  `.../docs/explanation/testbeds/`, `.../docs/explanation/bencher-run/`,
  `https://github.com/bencherdev/bencher` (README, licence section).
- `https://codspeed.io/docs/instruments/walltime`,
  `https://codspeed.io/docs/integrations/ci/github-actions/configuration` (search extract).
- `https://github.com/rust-lang/rustc-perf` (`collector/README.md`, `docs/deployment.md`),
  `https://github.com/BurntSushi/rebar` (README), `https://github.com/bevyengine/bevy/blob/main/benches/README.md`,
  `https://github.com/tokio-rs/tokio/blob/master/.github/workflows/ci.yml`.
- `https://internals.rust-lang.org/t/what-is-perf-rust-lang-org-measuring-and-why-is-instructions-u-the-default/9815`
  (search extract).
- `https://github.com/sharkdp/hyperfine` (README, `Cargo.toml`); `https://crates.io/api/v1/crates/<name>`
  for every crate named.
- Repository: `docs/TESTING.md`, `docs/PLATFORMS.md`, `docs/DEPENDENCIES.md`, `mise.toml`,
  `crates/bench/`, `Cargo.toml` `[profile.bench]`.
