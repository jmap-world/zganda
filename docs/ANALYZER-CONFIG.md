# Analyzer configuration

The compiler, linter, formatter and analyser configuration of zganda, measured rather than
assumed, and the repository checks that stand beside it. It covers Rust, QML, the shim's C++, the
TypeScript scripts, the C# program under `oracle/` and the repository's own checks, on macOS 26
and on Ubuntu 26.04, both on arm64. Every claim below was observed on a build; the verification
log at the end says how. The configuration lives in the files listed under "The files"; this
document explains them and does not repeat them.

**Status:** measured during stage 0, on 2026-12-08, on the macOS host (Mac17,7, Apple M5 Max,
macOS 26.7.3) and in the OrbStack machine `zganda-linux` (Ubuntu 26.04.1, aarch64). Every recipe
of the gate has passed on both from a fresh clone: `just ci` in one run on the host, and in the
machine every recipe of `ci` but `workflows`, then the slow group. Every planted violation of spec
§21 that the host can show is in the verification log. The developer reviewed the three lists
(what is on, what is off, what is not enforced) at the stage's checkpoint on 2026-12-08, and
settled there every question the stage had left open (Decisions; "Settled at the checkpoint").
Still owed before the stage closes (spec §21): CI's first run on the stage's pull request, with
the wildcard arm shown failing there and the Renovate checks run, and what each runner alone can
show.

## Decisions

- 2026-12-08, the developer, superseding the same day's "no time limit": the slow group stops a
  test at 10 minutes, reporting it slow every minute, and the whole slow run at 2 hours
  (nextest's `[profile.slow]`).
- 2026-12-08, the developer: a crate that may be a dependency of nothing (`zganda-shell`,
  `zganda-cli`, `zganda-render`, `zganda-test-abort`) is encoded in `deny.toml` by the sentinel
  wrapper `zganda-no-dependents`, a crate that does not exist.
- 2026-12-08, the developer: Qt's include directories are passed to the shim's compile again as
  system directories (`-isystem` for the headers directory, each module's directory and, on
  macOS, each framework's `Headers`; `-iframework` for the framework directory), asked of the
  `qmake` CXX-Qt uses, in `crates/shim/build.rs`. Under `-Wpedantic`, Qt's headers as CXX-Qt
  passes them (`-I`, `-F`) raise 3,862 `-Wgnu-include-next` from Homebrew's forwarding headers
  and 2 `-Wc++26-extensions` from `QtCore`, none removable at its cause. As system headers they
  raise none, and no warning in the shim's own C++ or the bridge's generated C++ is hidden; it
  is what CMake does with an imported target's headers. Clang keeps the system entry of a
  directory given twice, and the first of `-iframework` and `-F` (seen, verification log).
- 2026-12-08, the developer: `syn` is granted in `allowed-duplicate-crates` (`clippy.toml` and
  the pure crates' copies). 2.0.119 comes through CXX-Qt (`cxx-qt-gen`, `cxx-qt-macro`, and
  `thiserror-impl` under `thiserror`); 3.0.10 through cxx (`cxxbridge-macro`, `cxx-gen`) and
  `serde_derive`. cargo-deny still reports `codespan-reporting` 0.11.1/0.13.1 and
  `unicode-width` 0.1.14/0.2.3 as warnings, all inside CXX-Qt's and cxx's build tooling;
  Clippy's `multiple_crate_versions` does not flag them.
- 2026-12-08, the developer: `clippy::multiple_unsafe_ops_per_block` is off (below, "What is off").
- 2026-12-08, the developer: `serde_json` 1.0.157 taken into the lock file once, inside the
  three-day minimum publish age, because 1.0.154 carries RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650 and 1.0.157 is the fix (published 2026-12-07 03:08 UTC). `cargo update -p
  serde_json --precise 1.0.157` alone is refused (`version 1.0.157 is too new`); the bypass is
  `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` on that one command, set in no file. A version
  already in the lock file is used as it stands, so `--locked` builds need nothing more.
- 2026-12-08, the controller: `MACOSX_DEPLOYMENT_TARGET=26.0` in `mise.macos.env`, the spec's
  macOS 26. Homebrew's Qt asks for no newer (`LC_BUILD_VERSION` minos: QtQml 26.0, QtCore and
  QtNetwork 14.4). Unset, cc took the SDK's version (`MacOSX27.sdk`, so 27.0, newer than the
  host's 26.7.3); the shim's objects now carry minos 26.0.
- 2026-12-08, the developer: the shim's and the shell's C++ is compiled as C++20
  (`-std=c++20` in each `build.rs`'s `cc_builder`), every warning still on (`-Wall -Wextra
  -Wpedantic`, `-Werror` under the gate). CXX-Qt has no setting of its own: its
  `setup_cc_builder` calls `std("c++17")` after our closure, and the later `-std=c++20` wins.
  Under C++17, `-Wpedantic` fails the gate in the code `qmlcachegen` writes for a QML module
  (`Q_GLOBAL_STATIC(Registry, unitRegistry)`: `-Wvariadic-macro-arguments-omitted`, a C++20
  extension); KDE Frameworks 6 are themselves built as C++20.
- 2026-12-08, the developer: rustc's `linker_messages` is off in the workspace table (below,
  "What is off").
- 2026-12-08, the developer: `clippy::unnecessary_box_returns` and `clippy::missing_safety_doc`
  are off (below, "What is off").
- 2026-12-08, the developer: the shell's library has `test = false` and `bench = false`; a unit
  test added to it would be skipped until they are removed (said in `crates/shell/Cargo.toml`).
  Its public items are used only by the crate's binaries, so a test harness of the library
  builds them unused (`dead_code`, 13 warnings). `just build` and `just lint` therefore spell the
  targets out (`--lib --bins --tests --benches --examples`): `--all-targets` builds a library's
  test harness whatever its manifest says.
- 2026-12-08, the developer: the shell sets the application's plugin paths right after creating
  the `QApplication` (spec §8 step 2), before step 3 sets the Breeze style; the engine's import
  paths stay at step 6. `QApplication::setStyle("breeze")` finds the Breeze plugin only on the
  plugin path, and falls back silently when it is not there (the spike's finding), so in the
  literal order step 8's style check would always refuse.
- 2026-12-08, the developer: the abort test program and its QML type live in a test-only crate,
  `zganda-test-abort` (`crates/test-abort/`), so that nothing test-only ships in the window. It
  panics on purpose with `panic!`, which `clippy::panic` refuses wherever it is written (as it
  refuses `std::panic::panic_any`, seen). The crate therefore does not take `[lints] workspace =
  true`: its manifest carries a copy of the workspace table without `clippy::panic`, to be kept
  in step with the root table by hand. `deny.toml` lets it depend on the shim and on CXX-Qt's
  crates and cxx, each row widened by its name alone, and lets nothing depend on it. Its
  library cannot carry `#![forbid(unsafe_code)]`: the planted attribute fails with seven errors
  in CXX-Qt's generated code (seen). Its build script finds CXX-Qt's `qmake` through
  `build-support/qmake.rs`, the one copy the shim's and the shell's build scripts also
  `include!`; it mirrors `qt-build-utils`' `installation/qmake.rs` at the pinned rev.
- 2026-12-08, the developer, replacing "`overflow-checks = true` in every profile": everyday
  builds are debug builds with overflow checks on; the release build is optimised in every
  sense. `[profile.dev]` keeps `panic = "abort"` and `overflow-checks = true`. `[profile.release]`
  has `panic = "abort"`, `overflow-checks = false`, `opt-level = 3`, `lto = "fat"`,
  `codegen-units = 1`, `debug = false` and `strip = "symbols"`, each key checked against
  Cargo 1.100.1's own documentation (`reference/profiles.html` in the toolchain's `rust-docs`).
  No `target-cpu=native`: the binaries must run on any arm64 machine of the platform. The tests,
  slow group included, run the debug profile, so they keep the checks.
- 2026-12-08, the developer: licences are never a question. `deny.toml`'s allow list is kept
  equal to what the graph holds, `REUSE.toml` covers every path and `LICENSES/` holds every
  licence's text. CXX-Qt's graph brought `MIT`, `Apache-2.0`, `Unicode-3.0` and `Zlib` beside our
  `GPL-3.0-only`.
- 2026-12-08, the developer: a file copied from upstream keeps its own header byte for byte:
  `.clang-format` (Extra CMake Modules', MIT) and `.github/renovate/check-managers.js` (divbast's,
  BSD-2-Clause), each licence's text in `LICENSES/`.
- 2026-12-08, the developer: `check-managers.js` is converted to an ECMAScript module, so that the
  copy needs no `package.json` of its own to declare CommonJS; it reaches Renovate's CommonJS
  manager list through `createRequire`.
- 2026-12-08, the developer: mise's tools are cached in CI by GitHub's cache action under the KDE
  prefix's rules (restored on every run but the daily one, saved only from `main` and the daily
  run); the mise action's own cache stays off. The controller's two rulings under it: the rustup
  and Cargo homes mise's Rust lives in are cached too, and the runner image is in the key.
- 2026-12-08, the developer: Rust is installed with rustup's minimal profile and the components
  Clippy, rustfmt and the standard library's source (`mise.toml`), so the cache holds no offline
  documentation.
- 2026-12-08, the developer, at the stage 0 checkpoint, reviewing Clippy's off list group by group
  under the rule "turn on anything that legitimately makes the code more correct, even if it is
  not idiomatic": `let_underscore_untyped`, `else_if_without_else`, `shadow_reuse`,
  `shadow_same`, `panic_in_result_fn`, `default_numeric_fallback` and `integer_division` are
  turned on, and rustc's `unused_results`. Every other lint of the off list stays off with its
  reason; `expect_used`, `unreachable` and `missing_copy_implementations` after an explanation.
  The findings in our own code were fixed, none suppressed: a value thrown away is thrown away
  in writing (`let _: u32 = …`), a literal carries its type, a rebinding takes a new name.
- 2026-12-08, the developer, after the rework's report: `shadow_reuse`'s last finding was in the
  code cxx generates for a `fn` pointer argument (`let function = FatFunction { …, ptr: function
  as … }`, `cxxbridge-macro` 1.0.205's `expand.rs`), in the shim's test-only `call_rust`.
  `call_rust` was redesigned so that the bridge takes no `fn` pointer: it takes `&Callback`, an
  opaque `extern "Rust"` type holding the function, whose `run` method the C++ calls
  (`crates/shim/cpp/call_rust.{h,cpp}`). Its behaviour and scope are unchanged, and
  `shadow_reuse` is on.
- 2026-12-08, the developer, at the checkpoint: the six restriction lints on trial
  (`arithmetic_side_effects`, `definition_in_module_root`, `inline_modules`,
  `multiple_inherent_impl`, `rest_pattern_accessible_field`, `use_debug`) are on for good.
- 2026-12-08, the developer, at the checkpoint: Oxlint's two rules stay off (What is off), and
  `skipLibCheck` is `false`: the type check reads every declaration file, the packages' and ours.
- 2026-12-08, the developer, at the checkpoint: no Node in this checkout. `mise.toml` sets
  `[settings] disable_tools = ["node"]` (the setting exists in mise 2026.12.3, CI's, and
  2026.12.4, the host's), so a Node that a developer's own mise configuration provides is not put
  on `PATH`. Oxlint and Oxfmt are started with `bunx --bun`: their launchers ask for `node`, and
  without the flag bunx runs whatever `node` is on `PATH`, which on the host was the global Node
  and is now mise's refusing shim.
- 2026-12-08, the developer: Renovate runs every six hours (`renovate.yml`, cron
  `41 */6 * * *`) in place of daily. The stall check's "Renovate silent" window follows, from
  48 hours to 24: the check fails when the last successful Renovate run is more than 24 hours
  old, which is four six-hourly runs missed; the old window, 48 hours, was two daily runs.
- 2026-12-08, the developer: CI installs Qt through the aqtinstall release 3.3.0
  (install-qt-action's `aqtversion: "==3.3.0"`) in place of the commit `4c759852…`, as the
  release was seen fetching Qt 6.12.1 on both platforms of the gate (verification log); a custom
  manager in `renovate.json` (PyPI datasource) proposes each new release.
- 2026-12-08, the developer: the gate's set-up, repeated in `ci.yml` and `slow.yml`,
  was to move into a local composite action under `.github/actions/`. Not done: zizmor's
  `self-repository` audit refuses the `./` form of a local action and actionlint 1.7.12 the `$/`
  form zizmor asks for, as for a local reusable workflow (verification log), so neither passes
  both without an ignore. The developer, at the checkpoint, kept the copies: the set-up stays
  written out in each workflow and is kept alike by hand (What is not enforced).
- 2026-12-08, the developer, at the checkpoint: `qmllint` reports eight
  categories (ten settings, counting the two `Quick.` variants of attached-property reuse) it
  leaves off or at info by default (`.qmllint.ini`, below), and the window's QML also reports
  `Shadow`; the Qt Quick tests keep `Shadow` off for Qt Quick Test's hooks. `CompilerWarnings`
  stays off. The shim's settings are unchanged.
- 2026-12-08, the developer, at the checkpoint: the fast group's limits stay at 5 seconds a test
  and 2 minutes for the run. Measured beside them on fresh clones: the fast group's 16 tests in
  0.067 s on the host and in 0.008 s in `zganda-linux` (verification log); the runners' times
  are owed to CI's first run.
- 2026-12-08, the developer, at the checkpoint: `deny.toml`'s settings beyond spec §9.5 are
  accepted as they are: `allow-wildcard-paths`, `unknown-registry = "deny"`,
  `unmaintained = "all"`, and cargo-deny's warnings for wrappers no crate yet uses.
- 2026-12-08, the developer, at the checkpoint: Cargo's `unused_dependencies` reporting only in
  `build-release` is accepted, with the gap for `[dev-dependencies]`, which no target selection
  checks (What is not enforced).
- 2026-12-08, the developer, at the checkpoint: `.github/actionlint.yaml`, declaring the runner
  labels `ubuntu-26.04-arm` and `ubuntu-26.04` that actionlint 1.7.12 does not know, is granted
  (spec §23).
- 2027-01-02, the developer: `.github/actionlint.yaml` ignores, in `all-tests.yml` alone,
  actionlint's refusal of a reusable call written `$/.github/workflows/<name>.yml`, until
  actionlint accepts that form.
- 2026-12-08, the developer, at the checkpoint: Renovate stays without the `workflow_run` trigger
  on `ci`, which zizmor's dangerous-triggers audit refuses. A green Renovate pull request merges
  at Renovate's next run: the next six-hourly one, or the one after a push to `main`.
- 2026-12-08, the developer, at the checkpoint: the `postUpgradeTasks` rule for the KDE pins
  outside Frameworks and Plasma (`libraries/**` of the pin table), which the plan did not list,
  is accepted.
- 2026-12-08, at the checkpoint, correcting Task 9's record: the macOS menu bar works. The
  developer saw the menu in the system menu bar during the start-up measurement runs. The
  controller then read the menu bar through System Events, with `zganda` frontmost, for the
  debug build and for the release build: it holds the Apple menu and "zganda", and the
  application menu ends with "Quit zganda". Qt gave the window's "Quit"
  action the quit role from its text (its text-based menu role, after macOS's convention) and
  moved it into the application menu; that left "File" empty, and macOS hides an empty menu.
  Task 9's "drawn nowhere" was wrong (verification log; Pitfalls).
- 2026-12-08, the developer, at the checkpoint: the X11 libraries Qt's own prebuilt binaries
  bring on Linux are accepted. `libQt6Gui` and the `offscreen` platform plugin name `libX11`,
  and the running program loads `libX11` and `libxcb` through them; under Wayland they are
  loaded but unused. Dropping them needs a Qt built without xcb (`docs/PLATFORMS.md`,
  `docs/REGISTER.md`).
- 2026-12-08, the developer: GitHub's merge methods on `jmap-world/zganda` are squash and rebase;
  merge commits are turned off (applied on 2026-12-08). The squash commit message is left at
  GitHub's default ("Default message"), which keeps a one-commit pull request's commit message,
  its trailers included.
- 2026-12-09, the developer: `thiserror` and `thiserror-impl` are granted in
  `allowed-duplicate-crates`, in the root `clippy.toml` and the five crates' copies. CXX-Qt's
  build tooling holds 1.0.69 (`clang-format` under `cxx-qt-gen`) beside the 2.0 our error types
  derive with; the grant is recorded with the libraries of the stage 1 design of that date
  ([`DEPENDENCIES.md`](DEPENDENCIES.md)).
- 2026-12-09, the developer: the benchmarks live in a crate of their own, `zganda-bench`
  (`crates/bench/`), which has no `clippy.toml` of its own and so is not a pure crate. gungraun's
  `main!` writes the benchmark's `main` into the benchmark file, and that `main` calls
  `std::env::args()`, which `clippy::disallowed_methods` refuses in every target of a pure crate
  (seen on `zganda-domain`); Clippy has no exemption by target. gungraun's own guide also places
  library benchmarks in a separate workspace member, so that they measure what a caller gets.
  `deny.toml` lets it depend on `zganda-domain` and lets nothing depend on it.
- 2026-12-09, the developer: `clippy::significant_drop_tightening` is off in `zganda-bench` alone,
  through the crate's own copy of the lint table in `crates/bench/Cargo.toml`, the root table
  with that one entry added at `allow` (below, "What is off"). A suppression in the source is
  refused by `just suppressions`, which keeps no allowlist.
- 2026-12-09, the developer: `clippy::unneeded_field_pattern` is off, in the root lint table and
  its three copies, as the losing side of its pair with `rest_pattern_accessible_field` (What is
  off). Every partial struct pattern fired one or the other; a field left out is named `field: _`.
- 2026-12-09, the developer: the backend contract, `zganda-backend`, has a `clippy.toml` of its
  own, the root settings with the bans on `serde`'s and `tracing`'s entry points, as the
  architecture says the contract depends on neither. The pure crates' other bans are not
  repeated there: the contract is not pure, as its traits return futures that the protocol crates
  fill with network exchanges.
- 2026-12-09, the developer: the measured budgets of the test tools are accepted, the time the
  .NET SDK adds to CI's `checks` job among them, and the SDK and NuGet's packages are cached in
  CI, in the jobs that install the SDK (The C# of `oracle/`, The gate).
- 2026-12-09, the developer: the four pure crates' `clippy.toml` ban `tracing` with the same
  entries as the backend contract's (its logging and span macros, `Span`, `Level`, `Dispatch`,
  `Subscriber`, `Instrument` and the calls that install a subscriber), as the architecture says
  the domain, the kit and the core depend on it no more than the contract does.
- 2026-12-09, the developer: `deny.toml` keeps `include-dev = true`, so the licences of
  development dependencies are held to the same allow list as those of normal ones: test code is
  ours to keep. `0BSD` and `BSD-3-Clause` are on the list for `mailparse`, a development
  dependency of `zganda-mailgen`, alone.
- 2026-12-09, the developer: the second `rand_pcg` is accepted, 0.10.3 for the generator of
  synthetic mail beside the 0.3.1 that `shuttle` brings to `zganda-runtime`'s tests. Neither
  `cargo deny` nor Clippy reports it, both being test code, and the two cannot be one until
  `shuttle` moves to `rand` 0.10.
- 2026-12-09, the developer: the stable toolchain carries rustup's `llvm-tools` component, whose
  `llvm-cov` and `llvm-profdata` cargo-llvm-cov needs at rustc's own LLVM version. The fuzz
  crate's dated nightly is the second Rust entry in `mise.toml`; Renovate moves its date weekly
  through a regex manager in `renovate.json`, since its mise manager moves only the first entry.
- 2026-12-11, the developer: the seal of `zganda-domain`'s `Entity` trait holds by convention. It
  is `#[doc(hidden)] pub mod __private { pub trait Sealed {} }` in `kind` (the file
  `kind/__private.rs`), public and hidden from the documentation, because rustc's
  `unnameable_types` fires on the usual seal, a trait in a private module, when it is a
  supertrait of a public trait, and `just suppressions` refuses an `expect`. What it leaves open is
  under "What is not enforced".
- 2026-12-11, the developer: `deny` checks that `fuzz/Cargo.lock` is current, and Renovate keeps
  it so: a `postUpgradeTasks` rule runs `cargo update --workspace --manifest-path
  fuzz/Cargo.toml` after every Cargo update, and that command joins `RENOVATE_ALLOWED_COMMANDS`,
  so an update that moves the fuzz crate's requirements still merges itself.
- 2026-12-19, the developer: the CodeQL CLI is pinned in `mise.toml`, `lazy`, and `just codeql`
  runs on this machine the queries of GitHub's code scanning, so that an agent sees a finding
  before a push. GitHub's default setup on each pull request stays the gate; `just ci` does not
  run it (The gate).
- 2026-12-19, the developer: `clippy::too_many_lines` fires past 400 lines, not Clippy's default of
  100, in the root `clippy.toml` and the seven crates' copies. At 100 it refused the store's one
  `match` of every statement and its SQL, one line each. Cut in parts, the list needed tests for
  what the compiler had checked when it was whole.
- 2026-12-19, the developer: `panic_in_result_fn`, `unwrap_in_result` and `redundant_pub_crate` are
  off, in the root lint table and its three copies, after the code they had shaped was read
  (What is off).

## Versions

Each pinned version was the newest release at least three days old when it was pinned, on
2026-12-08, or on 2026-12-09 for the nightly and the test tools, unless its row says otherwise; Qt,
the KDE libraries and the C++ compilers are the ones the platform's variant or KDE's Flatpak SDK
carries, pinned in `platform.toml`. Tools are pinned in `mise.toml`, packages in `package.json`,
crates in `Cargo.toml` and `Cargo.lock`, and actions in the workflows; Renovate moves these.

The nightly toolchain, cargo-fuzz, cargo-llvm-cov, cargo-mutants, gungraun-runner and CodeQL carry
mise's `lazy = true` (with `lazy_bins` naming the command of each tool given with its backend): a
bare `mise install`, which is what `jdx/mise-action` runs, skips them, and each is installed the
first time its command runs, under `mise exec` or a recipe as much as in a shell (mise's
documentation, [Lazy tools](https://mise.jdx.dev/dev-tools/shims.html#lazy-tools); mise 2026.12.3
and 2026.12.4 both honour it, the nightly as the second entry of `rust` included). Neither `just ci`
nor any workflow runs them, and three of them are built from source, so every runner without a
cache, and every change to `mise.toml`, which renews the cache's key, would pay minutes and cache
space for tools no job uses. `mise install --include-lazy` installs them all at once.

| Component | Version |
| --- | --- |
| Rust: rustc, Cargo, Clippy (0.1.100), rustfmt | 1.100.1, edition 2024, resolver 3; rustup's minimal profile with `clippy`, `rustfmt`, `rust-src`, `llvm-tools` and `rust-analyzer` |
| Rust nightly, for the fuzz crate only | `nightly-2026-12-05`, minimal profile with `rust-src`, no Clippy |
| cargo-fuzz / cargo-llvm-cov / cargo-mutants / gungraun-runner (Linux) | 0.13.2 / 0.9.3 / 27.1.0 / 0.20.1 |
| cargo-nextest | 0.9.152 |
| CodeQL CLI | 2.27.7 (`github:github/codeql-cli-binaries`, mise's registry entry `codeql`); the query packs `just codeql` downloads are the newest at the time it runs |
| cargo-deny | 0.22.3 |
| CXX-Qt (`cxx-qt`, `cxx-qt-lib`, `cxx-qt-build`) | 0.10.0 from git, `https://github.com/KDAB/cxx-qt` at `2e0365c0a18e216b408c484d7a8d80360ddce839`, the merge of the issue 1508 fix, in no release yet (the developer's decision) |
| `cxx` | 1.0.205 |
| Qt, with `qmllint`, `qmlformat` and `qmlcachegen` | 6.12.1 in the macOS variant; 6.12 in KDE's Flatpak SDK, which brings the same tools |
| KDE Frameworks / Plasma (Breeze) / Kirigami Addons, in the macOS variant | 6.33.0 / 6.8.4 / 1.16.2; KDE's Flatpak SDK carries Frameworks 6.33 too |
| C++ compiler | macOS: the variant's clang 23.1.5. Linux: the SDK's GCC |
| Linker on Linux | `lld`, from Flatpak's extension `org.freedesktop.Sdk.Extension.llvm23//26.08` |
| C++ standard | C++20 (`-std=c++20`) |
| clang-format | 23.1.5, with the style file of Extra CMake Modules 6.32.0 |
| CMake / Ninja, for the shell's probe and, on Linux, the action library | 4.5.1 / 1.13.2 |
| oras / gh, for `just platform` | 1.5.0 / 2.108.0 |
| Bun | 1.4.5 |
| Oxlint / Oxfmt / `tsrs` / `@types/bun` | 1.96.0 / 0.81.0 / 7.1.0-beta.tsrs9 (no stable release; pinned at its beta by the developer) / 1.4.5 |
| just / uv / reuse / jq | 1.59.0 / 0.13.13 / 6.3.0 / 1.8.2 |
| sqlfluff | 4.6.1, through mise's `pipx` backend; released on 2026-12-17 and pinned on 2026-12-18 with the developer's approval, inside the three days |
| actionlint / shellcheck / zizmor / pinact / betterleaks | 1.7.12 / 0.12.0 / 1.33.1 / 5.0.2 / 1.10.1 |
| mise | 2026.12.3 in every workflow (`MISE_VERSION`) and in `zganda-linux`, its signature checked |
| Actions | `actions/checkout` v7.0.1, `actions/cache` v6.1.0, `jdx/mise-action` v5.5.0, `actions/create-github-app-token` v3.4.0, `renovatebot/github-action` v48.0.1, `codecov/codecov-action` v7.1.1, `coverallsapp/github-action` v2.3.8, each pinned to its commit |
| Renovate | `ghcr.io/renovatebot/renovate:45.15.3`, pinned by digest; its validator and the manager check run inside it |

## The files

| File | What it does |
| --- | --- |
| `mise.toml` | Pins every tool, each with a comment saying why it is there; loads the environment of the platform's debug variant and puts its `host/bin` on `PATH`, where `just platform` has written them; hides Node (`[settings] disable_tools`). The one place a tool version is written. |
| `platform.toml` | Pins Qt and the KDE libraries: each variant of `zganda-platform` by its OCI index's digest, and KDE's Flatpak SDK, with the LLVM extension that gives it `lld` and the extension of its translations, by a commit for each architecture, and the source archive of `kirigami-app-components`, which the SDK does not carry, by its commit and hash. Pins the release of MSVC that the Windows variants are built with, too. |
| `build/platform/<system>-<processor>-<kind>.env` | Not tracked: written by `just platform` from the variant's own build environment, the compilers, their flags, `QMAKE`, `SDKROOT` and `MACOSX_DEPLOYMENT_TARGET` among it. mise skips a file that is not there, so on Linux the variables are absent, not empty, and the cc crate takes the SDK's GCC. |
| `Cargo.toml` | The workspace, its one lint table (`[workspace.lints]`, every lint at `warn`, each one off with its reason as a comment), the development and release profiles, and the bench profile, which keeps the symbols the release profile strips, since gungraun finds the benchmark function by its symbol. |
| `crates/test-abort/Cargo.toml` | The test-only crate's own copy of the lint table, less `clippy::panic`. |
| `crates/bench/Cargo.toml` | The benchmark crate's own copy of the lint table, with `clippy::significant_drop_tightening` added at `allow`. |
| `fuzz/Cargo.toml` | The fuzz crate, a workspace of its own outside the gate, built by cargo-fuzz on the pinned nightly; its own copy of the lint table, the root table unchanged, since a crate outside the workspace cannot inherit it. |
| `fuzz/deny.toml` | cargo-deny for the fuzz crate: the root's advisories, sources and bans, and the licences its graph holds, `NCSA` among them for `libfuzzer-sys` and `Zlib` for `foldhash`, which the store brings through `rusqlite`'s statement cache; of the root's crate edges, only the two its graph reaches, `rusqlite` and `icu_collator`, each with `zganda-store` its one wrapper. |
| `crates/shell/Cargo.toml` | The shell's library with `test = false` and `bench = false`. |
| `crates/{mailgen,testkit}/Cargo.toml` | Each library with `test = false` and `bench = false`, for the shell's reason: its public items are used only by other crates' tests and its own integration test, so a unit-test harness builds them unused, and `dead_code_pub_in_binary` fails the gate (40 warnings on the generator's library, 21 on the testkit's). Their unit tests go in `tests/integration.rs` (`TESTING.md`, rule 12). |
| `clippy.toml` | Clippy's test relaxations, the limit of `too_many_lines` and the allowed duplicates: `syn`, and `thiserror` with `thiserror-impl`. |
| `crates/{domain,kit,app,mailgen,models}/clippy.toml` | Each a complete copy of the root file plus the banned lists of spec §9.4, serde's derives, traits and `serde_json`'s entry points, and `tracing`'s macros, span and level types and subscriber calls, in `disallowed-macros`, `disallowed-types` and `disallowed-methods`, since a pure crate has no wire or stored form and does not log: a crate's own file replaces the root's. `hashbrown::HashMap` and `hashbrown::HashSet` are in `disallowed-types` beside the standard ones, as their order differs per run; `BTreeMap` or `IndexMap` is used instead. `std::sync::mpsc::SyncSender::send` is in `disallowed-methods` too: a sender blocked in it registers with the channel's waker, whose lock every successful `try_recv` then takes, so a GUI thread draining the channel could wait on the reader thread; `try_send` is used instead. Nine of `jiff`'s functions are in `disallowed-methods`, those that read the clock, the environment or the zone database: they exist in every crate of a workspace build, as the runtime enables `jiff`'s `std`, and a crate that uses `jiff` and is linted alone is warned that they cannot be found. The five are byte for byte alike. Clippy ignores an entry whose crate is not a dependency of the crate it checks. |
| `crates/store/clippy.toml` | A complete copy of the root file plus bans on `serde_json`'s untyped `Value` and `Map`, the `json!` macro that builds one, and `from_value` and `to_value`, so that the store's JSON columns are read and written as typed structs only ([`Data.md`](Data.md), rule 4). Not the pure crates' bans on I/O, clocks and threads: the store writes its file from a thread of its own. |
| `crates/backend/clippy.toml` | A complete copy of the root file plus the bans on serde's derives and traits, `serde_json`'s entry points, and `tracing`'s macros, span and level types and subscriber calls, since the backend contract has no wire or stored form and does not log. Not the pure crates' bans on I/O, clocks, threads and the standard hash collections: the contract is not pure, and its traits return futures that the protocol crates fill. |
| `rustfmt.toml` | `style_edition = "2024"`, nothing else. |
| `.clangd`, `tools/compile-commands.ts` | clangd reads `target/compile_commands.json`, which `just compile-commands` writes from the compiler commands cc-rs prints when `CC_ENABLE_DEBUG_OUTPUT` is set; cc writes no database of its own. |
| `.claude/settings.json`, `.claude/marketplace/`, `.claude/agents/`, `.claude/rules/` | Claude Code's project settings: the commit trailers, in `attribution`, with no pull request footer; Sonnet at medium effort for a subagent launched with no model, in `env`, beside the three definitions in `.claude/agents/`; rules in `.claude/rules/` that, when a matching file is read or edited, point to the document or skill for its area, and restate nothing; the language servers: clangd, and from the repository's own marketplace qmlls, against the macOS variant's QML modules and CXX-Qt's, and rust-analyzer, which checks with Clippy and the gate's test features in its own target directory; these settings go in `initializationOptions`, as rust-analyzer reads `rust-analyzer.toml` only after its first check has started, and a hook that runs `tools/format-file.ts` after each edit, formatting the file as `just fmt` would. |
| `.cargo/config.toml` | Cargo's minimum publish age of three days. No warnings setting: the gate passes `build.warnings` itself. |
| `.config/nextest.toml` | The fast (default) and slow profiles: filters, limits, the retry and `flaky-result = "fail"`. |
| `deny.toml` | cargo-deny: advisories, the licence list, the sources (crates.io and CXX-Qt's repository), bans and the crate edges as `deny` entries with `wrappers`. The developer owns it. |
| `crates/*/build.rs`, `build-support/` | The C++ flags (C++20, `-Wall -Wextra -Wpedantic`, `-Werror` under `ZGANDA_GATE=1`, Qt's and KDE's headers as system headers), passed through CXX-Qt's `cc` builder by the shim's, the shell's and the abort program's build scripts. `qmake.rs` is CXX-Qt's own way of finding `qmake`, mirrored once and included by all three. `fileapi/` is the crate `zganda-fileapi`, which reads what a CMake target links. |
| `crates/shell/probe/` | The CMake project whose `linkset` target says what the shell links where Qt and the KDE libraries are static. It is configured, and never builds a program. |
| `.clang-format` | The style Extra CMake Modules publishes, copied byte for byte with its own MIT header. |
| `package.json`, `bun.lock`, `bunfig.toml` | The four development packages, locked; no install script runs (`trustedDependencies` empty); a minimum release age of three days. |
| `tsconfig.json` | The strict family of spec §12, and `skipLibCheck` written out as `false`. |
| `.qmllint.ini` | `qmllint`'s settings for every QML file: eight categories (ten settings, counting the two `Quick.` variants) raised to warning. |
| `crates/shell/qml/.qmllint.ini` | The same for the window's QML, plus `Shadow`; `qmllint` reads only the nearest settings file, so it repeats the root's. |
| `.sqlfluff` | sqlfluff's settings for our SQL: the SQLite dialect, the line length of 100, the raw templater, and no file skipped for its size; no rule excluded. |
| `.oxlintrc.json`, `.oxfmtrc.json` | Every Oxlint category at error with two rules off; Oxfmt at its defaults with the width written out as 100. |
| `tools/*.ts` | What fetches and checks Qt and the KDE libraries (`platform.ts`, `platform-pins.ts` and, for Windows' compiler, `platform-msvc.ts`; `sdk.ts`, `sdk-pins.ts`, `sdk-sandbox.ts`, `sdk-installation.ts`, `sdk-log.ts` and `sdk-library*.ts` on Linux), the four repository checks (`versions.ts`, `mirror.ts`, `no-cpp.ts`, `suppressions.ts`), the reference copies (`reference.ts` and the `reference-*.ts` it uses), and what they share (`lib.ts`, `workflows.ts`). |
| `oracle/` | The C# program that reads generated mail with MimeKit, and its own compiler, analyser, formatter and restore configuration (The C# of `oracle/`). |
| `justfile` | Every check as a recipe; `just ci` runs the gate. See "The gate". |
| `.github/workflows/` | `ci.yml` (`checks`, `gate` on Linux arm64 and x86-64 at once, `required`), `all-tests.yml` (the one weekly start, Monday 04:17 UTC, and on request: calls every workflow that runs tests and fails unless each succeeded), `slow.yml`, `fuzz.yml`, `mutation.yml`, `measure.yml`, `live.yml`, `renovate.yml`, `stall.yml`, `macos.yml` (the gate on macOS, weekly and on request, which no pull request waits for), `windows.yml` (builds the programs on Windows, x64 and Arm, and starts the window and the command line, weekly and on request; `required` does not include it). `live.yml` runs `just servers-up` and `just live` on the Linux arm64 runner, weekly and on request; `just mirror` fails when it lacks either. |
| `.github/actionlint.yaml` | Declares the runner labels `ubuntu-26.04-arm` and `ubuntu-26.04`, which actionlint 1.7.12 does not know; and ignores, in `all-tests.yml` alone, actionlint's refusal of the `$/` form of a reusable workflow call, which zizmor asks for. actionlint therefore does not check those calls against the called workflows. To be removed once actionlint accepts `$/`. |
| `renovate.json`, `.github/renovate/` | Renovate's configuration; divbast's manager-name check and its two bad fixtures. |
| `REUSE.toml`, `LICENSES/` | Licences for the files that cannot hold a header and for the documents; every licence's text. Its test-server lines are below. |
| `.editorconfig`, `.gitattributes` | UTF-8, LF line endings, two-space indentation, a final newline. `.gitattributes` marks the seed files and the recordings `-text`, below. |
| `servers/` | The test servers: `compose.yaml` and the Containerfile of James with every image pin, `servers.toml`, `exchanges.toml` and `deviations.toml`, each server's configuration, the seed files, and the recordings. Renovate reads the pins; the scripts of `tools/servers/` and `tools/exchanges/` read the tables, and the scripts' lint and tests are those of `tools/`. |

## What is on, and why

Oxlint (`.oxlintrc.json`): every category Oxlint offers is on as an error (`correctness`,
`suspicious`, `pedantic`, `perf`, `style`, `restriction`, `nursery`), `typescript/ban-ts-comment`
is on, and `options.reportUnusedDisableDirectives` is on. Oxlint runs on Bun (`bunx --bun`) with
`--type-aware --type-check --deny-warnings`; its type information comes from `tsrs`, which it
takes by itself when installed, and `oxlint-tsgolint` is not installed. Oxfmt (`.oxfmtrc.json`,
also run with `bunx --bun`) keeps its defaults except that `printWidth` is written out as 100.

Rust (`Cargo.toml`'s `[workspace.lints]`, inherited by every crate through `[lints] workspace =
true`): every lint sits at `warn`, and the gate makes warnings errors (below). rustc's groups
`future-incompatible`, `keyword-idents`, `let-underscore`, `nonstandard-style`, `rust-2018-idioms`,
`rust-2024-compatibility` and `unused` are on, with 26 of its lints that are allowed by default: 25
from Appendix A of the pivot design and `unused_results`, the checkpoint's (each confirmed by the
stable build of Rust 1.100.1, which would have reported an unknown one). Clippy's `all`, `pedantic`,
`nursery` and `cargo` groups are on, and 93 of its 135 `restriction` lints, written one by one: the
84 the appendix marks on less `multiple_unsafe_ops_per_block`, `unneeded_field_pattern` and
`unwrap_in_result` (What is off), the six it put on trial (`arithmetic_side_effects`, `use_debug`,
`rest_pattern_accessible_field`, `multiple_inherent_impl`, `inline_modules`,
`definition_in_module_root`), on for good since the checkpoint, and six the checkpoint turned on
(`let_underscore_untyped`, `else_if_without_else`, `shadow_reuse`, `shadow_same`,
`default_numeric_fallback`, `integer_division`). Before the checkpoint this document said 90; it was
89, the grant of `multiple_unsafe_ops_per_block` not subtracted. Clippy 0.1.100 has exactly the
appendix's 135 restriction lints; none has been added since. Cargo's own `unused_dependencies` is
on. `#![forbid(unsafe_code)]` heads every crate but the shell, the shim and the library of
`zganda-test-abort` (its CXX-Qt bridge needs `unsafe`, as the shell's does); it heads every binary,
the shell's and the abort program's included. `zganda-test-abort`, `zganda-bench` and the fuzz crate
carry their own copies of the table (What is not enforced). Clippy's settings (`clippy.toml`) relax
`unwrap_used`, `panic` and `indexing_slicing` inside tests, raise `too_many_lines` from 100 lines to
400 and allow three duplicate crates: `syn` (Decisions), and `thiserror` and `thiserror-impl`, whose
1.0.69 CXX-Qt's build tooling holds (`clang-format` under `cxx-qt-gen`) beside the 2.0.21 our error
types derive with, a grant given with the libraries ([`DEPENDENCIES.md`](DEPENDENCIES.md)), and
written in the root file and the seven crates' copies. The five pure crates' own copies (domain,
kit, app, the generator `zganda-mailgen` and the item models' state `zganda-models`) add the banned
lists of spec §9.4 and the bans on `serde`'s and `tracing`'s entry points, and the backend
contract's own copy adds those two bans alone. The store's own copy adds the bans on `serde_json`'s
untyped value, its macro and its two conversions. rustfmt runs with `style_edition = "2024"` and
nothing else.

cargo-deny (`deny.toml`): advisories refuse a vulnerability, an unmaintained crate anywhere in the
graph (`unmaintained = "all"`) and a yanked version; licences allow `MPL-2.0`, `MIT`,
`Apache-2.0`, `Unicode-3.0`, `Zlib`, `0BSD` and `BSD-3-Clause`, exactly what the graph holds,
development dependencies included (`include-dev = true`), each with the crates that bring it as a
comment; sources allow crates.io and, as the one git source,
`https://github.com/KDAB/cxx-qt`, and refuse an unknown registry or git source; bans refuse
wildcards (a path dependency between our own crates is not one, `allow-wildcard-paths = true`), warn
on duplicate versions, and carry one `deny` entry with `wrappers` for each row of spec §9.5's edge
table. The row "`zganda-shell`, `zganda-cli`, `zganda-render`: nothing" is three entries whose only
wrapper is `zganda-no-dependents`, a crate that does not exist: cargo-deny then refuses every real
dependent, whereas an empty `wrappers` list would ban the crate itself (the developer's decision,
2026-12-08); `zganda-test-abort` and `zganda-bench` have the same entry. Tokio's entry has an
empty list on purpose: no crate may depend on it until a stage names one. `zganda-engine`'s entry
has the sentinel wrapper too: the runtime depends on the engine again once the engine has a service
for it to call. Blitz's entry names
`zganda-render`. `zganda-models` may be a dependency of the shell and the benchmarks alone, and
`lru`, its row cache, of `zganda-models` alone, so that the cache stays behind the models'
interface. `zganda-models` joins the crates that may depend on the domain, and it and the shell
join the crates whose tests may use the test-support crate. `rusqlite` and `icu_collator` may be a
dependency of `zganda-store` alone, so that all SQL lives in the store and the display order of
its indexes is the store's. `zganda-store` may be a dependency of the engine, the runtime, the
test-support crate, which builds stores for tests, and the benchmarks; the store and the
benchmarks join the crates whose tests may use the test-support crate. So do the runtime and the
command line, whose tests fill their stores with it. `dirs`, which names the
system's data directory, may be a dependency of `zganda-runtime` alone, so that both programs
open the store it names.

nextest (`.config/nextest.toml`): the fast profile stops a test at 5 s and the run at 2 min,
retries a failed test once and fails one that passes only on the retry. The two groups are split
by binary name: the fast profile's `default-filter = "not binary(slow)"`, the slow profile's
`default-filter = "binary(slow)"`, the test targets named `slow` (spec §13.1). Every profile
inherits the default's settings, so the slow profile sets both limits itself (the developer's
decision, 2026-12-08): `slow-timeout = { period = "60s", terminate-after = 10 }` reports a slow
test every minute and stops it at ten, and `global-timeout = "2h"` stops the run. It keeps one
retry and fails a flaky test. One override raises the limit to twenty minutes for the generator's
million-message test (`package(zganda-mailgen) & binary(slow)`): a debug build, with overflow checks
and no inlining, needs five to ten minutes for it on the reference Mac, against about 12 s in a
release build. The profile `slow-hosted` inherits the slow one and leaves out `tst_million.qml`,
whose budgets in wall time a shared runner cannot hold (the developer's decision, 2026-12-19);
`slow.yml` names it in `ZGANDA_SLOW_PROFILE`, and every other run of
`just test-slow` keeps the budgets. The profile `snapshots-hosted` leaves the same file out of the
snapshot check in `slow.yml`, for the same reason. `just test-slow` builds the workspace's binaries before it runs
nextest: nextest (through `cargo test --no-run`) builds a package's binaries only for that
package's own integration tests, so `zganda-cli` is built for its tests and `zganda-render`,
which has none, is not (seen, verification log). An empty slow group now fails the run.

QML (`just lint`, `just fmt-check`): `qmllint --max-warnings 0` over our QML (the window's and its
Qt Quick tests), with Qt's and the KDE libraries' QML modules and the type descriptions CXX-Qt
writes for `org.zganda.shell` on its import path, never with `--ignore-settings`. The categories the
settings files do not name keep `qmllint`'s defaults, which are warnings except `Shadow` (raised to
a warning under `crates/shell/qml`, below) and `CompilerWarnings` (left off). The root
`.qmllint.ini` raises to warning the eight that are off or at info by default, in ten settings:
attached-property reuse (`AttachedPropertyReuse`, `Quick.AttachedPropertyReuse`,
`Quick.ControlsAttachedPropertyReuse`), `DeferredPropertyId`, `FunctionUsedBeforeDeclaration`,
`ImportFileSelector`, `MultilineStrings`, `UnusedImports`, `UseProperFunction` and `Void`, the key
names `qmllint --write-defaults` writes. `crates/shell/qml/.qmllint.ini` repeats them and adds
`Shadow` (a method or signal that hides one of its base type), because `qmllint` reads only the
settings file nearest to each file (seen, verification log); the tests under `tests/qml` take the
root's and keep `Shadow` off, since a Qt Quick test overrides `TestCase`'s hooks by name.
`CompilerWarnings` stays off: it reports code `qmlsc` cannot compile to C++, not a defect (the
developer's decision of 2026-12-08, Decisions). Our QML imports `org.kde.ki18n` and calls
`KI18n.i18n()`, which `qmllint` resolves from the installed `KF6I18nQml.qmltypes`, so no category
has to be turned off for it and Qt's context-property file is not needed (spec §10). `qmlformat` at
its defaults; it has no check mode, so `fmt-check` compares each file with what it would write.
A `pragma Singleton` file must be listed in a `qmldir` beside it, or `qmllint` reports it, so
`crates/shell/qml/qmldir` lists ours; the program uses the one the build generates. `qmllint`
compares paths to find a file in that list, so the recipes name every QML file by its whole path.

SQL (`.sqlfluff`; `just lint`, `just fmt`, `just fmt-check`): sqlfluff over every `.sql` file under
`crates/store/`, the schema under `src/` and the SQL the tests read under `tests/`, with every rule
of its default set (`rules = all`, nothing in `exclude_rules`) and the `sqlite` dialect, which reads
`STRICT`, `WITHOUT ROWID`, a collation name after `COLLATE` and `DEFERRABLE INITIALLY DEFERRED` with
no setting. The line length is the repository's 100. `templater = raw`, since the files are plain
SQL sent to SQLite as they are, and the default Jinja templater would read a `{{` or `{%` inside a
string literal as a template. `large_file_skip_byte_limit = 0`, since by default a file over 20,000
bytes is skipped with a warning and an exit code of 0. `just lint` runs `sqlfluff lint`; `just fmt`
runs `sqlfluff fix`, which rewrites what its rules can fix; `sqlfluff fix` has no check mode, so
`fmt-check` passes each file through `sqlfluff fix -` on standard input and compares it with the
file, as it does for `qmlformat`. `just doctor` compares `sqlfluff --version` with the pin, and
checks Qt and the KDE libraries against `platform.toml`. One reshape was needed on the first schema:
`RF04` refuses a keyword as a name, so the keyword table's text column is `name`, not `text`.

The shim's C++, and the C++ CXX-Qt generates (`crates/*/build.rs`): C++20,
`-Wall -Wextra -Wpedantic`, and `-Werror` when `ZGANDA_GATE=1`, which every Cargo command of the
gate's recipes sets. Cargo's `build.warnings` does not reach a build script's warnings, so the gate
needs the variable (seen). Qt's header directories, and in the shell the KDE libraries', are system
directories. `clang-format --dry-run --Werror` with the style of Extra CMake Modules 6.32.0. No
analyser set and no Qt strictness macros (§17 of the architecture).

TypeScript (`tsconfig.json`): `strict`, `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`,
`noPropertyAccessFromIndexSignature`, `noImplicitOverride`, `noImplicitReturns`,
`noFallthroughCasesInSwitch`, `noUnusedLocals`, `noUnusedParameters`, `verbatimModuleSyntax`,
`isolatedModules` and `erasableSyntaxOnly`, checked by Oxlint's type check, and `skipLibCheck`
written out as `false`, so that the packages' declaration files and ours are checked too. Bun
installs from the frozen lock (`just setup`), runs no dependency's install script and resolves
nothing published less than three days ago.

The repository checks, run once, on Linux in CI:

- `reuse lint`: every file's licence and copyright known, by header or by `REUSE.toml`.
  - The test servers add four `REUSE.toml` annotations. One covers the iCalendar and vCard seed
    files and Stalwart's set-up plans (`servers/stalwart/*.ndjson`), none of which has a comment
    syntax and each of which is sent to a server as it is. One covers `servers/exchanges/**`, the
    recordings, which are compared byte for byte with a fresh run. One gives James's mailet
    configuration, copied from the published image, `Apache-2.0` with its own copyright holder
    and ours; its text is `LICENSES/Apache-2.0.txt`, and the file's own header is kept. The Sieve
    seed script has comments, so it carries the two header lines.
  - `.gitattributes` marks `servers/seed/**` and `servers/exchanges/**` `-text`. The seed files end
    their lines in CRLF, as iCalendar, vCard and Sieve require, and a server reads them as they
    are. A recording's records end in CRLF and its blocks hold the bytes that crossed the wire,
    which need not be text. Git must change neither, or the comparison of a fresh run with the
    tracked file would fail on a clone that converted a line end.
- `workflows`: actionlint, which runs `shellcheck` on each `run:` script when it finds the program
  on the path, so `mise.toml` pins `shellcheck` and the same findings appear on every host and in
  CI; zizmor as the auditor persona with no configuration, no inline ignores and strict collection,
  its online audits included (they need `GITHUB_TOKEN`, which `_github-token` checks is a
  fine-grained or job token and never prints); pinact checking that every action is pinned to a
  commit whose tag its comment names (`--check --verify-comment`).
- `secrets`: betterleaks over every commit of every ref, honouring no inline allow comment
  (`--ignore-gitleaks-allow`), redacting what it prints.
- `suppressions`, `versions`, `mirror`, `no-cpp`: the four scripts of spec §15, each reading only
  tracked files and printing one line per finding. `suppressions` accepts one Rust form, the bridge
  grant (Generated code), and refuses any other; it scans Markdown only for the forms REUSE,
  betterleaks and gitleaks honour inside it, since the documents quote the rest; this document
  therefore names those forms without writing them out. It refuses C#'s three forms too: a warning
  pragma, the directive that turns nullable checking off, and an applied suppression attribute
  (`SuppressMessage` or `UnconditionalSuppressMessage`, after a `[` and an optional `assembly:`
  target and namespace), so that `oracle/BannedSymbols.txt`, which names the attribute types, does
  not match. `versions` holds mise's version equal in every workflow, and the SDK version of
  `oracle/global.json` equal to the `dotnet` entry of `mise.toml`'s `[tools]`, written as a string
  or as a table. `mirror` knows `oracle` as a repository check, and also checks that `slow.yml` runs
  `just test-slow` and `just snapshots`, that `mutation.yml` runs `just mutation`, and that `required` needs every job and runs `if: always()`. It fails too unless `all-tests.yml` has a
  weekly schedule and calls every workflow but `renovate.yml` and `stall.yml`, and each one called
  takes `workflow_call` and, `ci.yml` apart, has no schedule of its own.
- `deny` and `scripts`: cargo-deny and Oxlint, above. `deny` then checks that `fuzz/Cargo.lock`
  is current with `cargo metadata --locked` on the fuzz crate, which is a workspace of its own and
  outside cargo-deny's view: when a crate the fuzz targets reach gains a dependency, the lock
  must gain it in the same change, or the next fuzz run on Linux rewrites it and leaves the tree
  dirty. The command resolves with the stable toolchain and builds nothing. `scripts` then runs
  the tests of the scripts, `tools/**/*.test.ts`, with Bun's own test runner (`bun test ./tools`,
  no package).
- Renovate's configuration, in CI only, inside the pinned Renovate image: its validator in strict
  mode, then divbast's manager-name check on `renovate.json` and on each of its two bad fixtures,
  each of which must fail. `renovate.json` groups CXX-Qt's three crates by dependency name (one
  revision, one pull request). A custom manager moves the digests of `zganda-platform`'s variants in
  `platform.toml` (datasource `docker`), and Qt and the KDE libraries with them; one rule groups
  them as "zganda-platform", and another gives them no minimum release age. The other pins of
  `platform.toml` have no Renovate source. MSVC's moves by hand, together with the compiler of the
  platform, and `tools/platform.ts check` refuses a mismatch; the Flatpak commits are rewritten by
  `bun tools/sdk.ts pin`. The action library's pin moves by hand, with the commit that
  `zganda-platform`'s recipe of the library names. Every Cargo update is followed, once per branch,
  by `cargo update --workspace --manifest-path fuzz/Cargo.toml`: Renovate rewrites only the root
  lock, and a crate the fuzz targets reach can gain a dependency or a major version that
  `fuzz/Cargo.lock` lacks, which `deny` refuses. The command adds only what the new
  requirements need, and changes nothing when the lock is current. A new version of Rust,
  cargo-nextest, cargo-deny, cargo-mutants, clang-format or Renovate is followed by
  `bun tools/reference.ts pin-tools`, which writes the commit of that version's documentation, or
  the checksum of Rust's books, into `references/pins.toml`. `RENOVATE_ALLOWED_COMMANDS` in
  `renovate.yml`, which only the workflow sets, lists the commands a `postUpgradeTasks` may run.
  cargo-nextest's version is looked up on crates.io, since its mise manager cannot read the
  repository's tags, `cargo-nextest-<version>`. `renovate.json`'s custom managers also follow mise's
  version in each workflow, and the .NET SDK in `mise.toml`, which its mise manager skips as an
  unsupported datasource; that one is named `dotnet-sdk`, as its NuGet manager names the SDK of
  `oracle/global.json`, and one rule groups the two. Renovate runs every six hours, after each push
  to `main`, on a ticked dashboard box and on request; the stall check, daily, fails when no
  Renovate run has succeeded for 24 hours.
- Renovate's validator segfaults on Bun 1.4.5 while loading the native module `re2.node`, so it runs
  in the pinned Renovate image and not through `bunx`.
- `renovate.json` extends `config:best-practices`, which is `config:recommended` and seven more
  presets:
  - `docker:pinDigests` pins every image to its digest, as `servers/compose.yaml` and the
    Containerfiles of `servers/james/` and `servers/postfix/` already write them;
  - `helpers:pinGitHubActionDigests` pins actions and reusable workflows to a commit, as the
    workflows already do;
  - `:configMigration` opens a pull request when `renovate.json` uses a deprecated option;
  - `:pinDevDependencies` pins development dependencies to an exact version, which they already are;
  - `abandonments:recommended` marks a package without a release for a year as abandoned and
    changes no update;
  - `security:minimumReleaseAgeNpm` waits three days for an npm release, as the global
    `minimumReleaseAge` does;
  - `:maintainLockFilesWeekly` refreshes the lock files early on Monday, as pull requests named
    `build: Lock file maintenance`, since the preset's own message action replaces the global one.
  - The check found no rule of `renovate.json` that these presets fight, so it adds no setting. The
    lock-file message is read from Renovate's source and not yet seen in a real run.

## What is off, and why

Oxlint rules, each off because it contradicts another rule that stays on or fires on the code the
language needs. The rest of every category is on.

- `eslint/one-var` (`style`): in its default form it demands one `const` statement for every
  declaration of a scope, which merges unrelated exports of a module into one statement.
- `oxc/no-async-await` (`restriction`): it contradicts `typescript/promise-function-async`
  (`style`), which stays on. Bun Shell and `fetch` return promises, and `async`/`await` is the
  readable way to sequence them in the scripts.

Rust lints, each off for one of the four reasons of spec §9.2 (Appendix A of the pivot design),
written beside the table in `Cargo.toml` as comments.

The developer reviewed this list at the checkpoint (Decisions, 2026-12-08) and kept every lint
below off.

- *Bans what idiomatic Rust writes every day:* `implicit_return`, `question_mark_used`,
  `impl_trait_in_params`, `inline_trait_bounds`, `pattern_type_mismatch` (it rejects default
  binding modes).
- *It is how an invariant is stated (P11):* `expect_used`, `unreachable`, and since 2026-12-19
  `panic_in_result_fn` and `unwrap_in_result`. A function may both meet failures that are values
  and rely on an invariant. The first refused `assert!` there and let `expect` pass, though both
  stop the program; the second refused `expect` on a `Result` and let it pass on an `Option`.
  `unwrap_used` still refuses `unwrap`, and review still refuses a panic on bad input.
- *Ceremony with no defect behind it:* `missing_docs_in_private_items`,
  `missing_inline_in_public_items`, `min_ident_chars`, `single_char_lifetime_names`,
  `absolute_paths`, `arbitrary_source_item_ordering`, `module_name_repetitions`,
  `single_call_fn`, `pub_use`, `missing_trait_methods`, `integer_division_remainder_used`,
  `decimal_literal_representation`, `field_scoped_visibility_modifiers`, `float_arithmetic`,
  `redundant_type_annotations`.
- *Not this project's situation:* `std_instead_of_core`, `std_instead_of_alloc`,
  `alloc_instead_of_core` (no crate is `no_std`); `exhaustive_enums`, `exhaustive_structs`
  (nothing is published); `inline_asm_x86_att_syntax`, `inline_asm_x86_intel_syntax` (no x86,
  no assembly).
- *Unreliable by Clippy's own account:* `cognitive_complexity`.
- *The losing side of a pair:* `self_named_module_files` (against `mod_module_files`),
  `pub_with_shorthand` (against `pub_without_shorthand`), `semicolon_outside_block` (against
  `semicolon_inside_block`), `separated_literal_suffix` (against `unseparated_literal_suffix`),
  `big_endian_bytes` and `little_endian_bytes` (together they ban every fixed byte order;
  `host_endian_bytes` is on instead), and `unneeded_field_pattern` (against
  `rest_pattern_accessible_field`, on every struct pattern that leaves a field out: `{ a, .. }`
  fires the second and `{ a, b: _ }` the first). `b: _` keeps the pattern exhaustive, so a field
  added later breaks it and is looked at (P15), which `..` would let pass. Off in the root table
  and in each of its copies. The developer's decision of 2026-12-09.
- *The losing side of a pair:* Clippy's `redundant_pub_crate`, against rustc's `unreachable_pub`,
  which stays on. In a private module the first refuses `pub(crate)` and the second refuses `pub`,
  so modules were made public to pass both, and an unused `pub` item in a public module is not
  reported. The developer's decision of 2026-12-19.
- *Moot once indexing is banned:* `missing_asserts_for_indexing`.
- *A mail client's tests need Unicode text:* `non_ascii_literal`.
- *Fires on code we cannot change:* `multiple_unsafe_ops_per_block`. cxx and CXX-Qt generate
  `unsafe` blocks holding several operations (a `Pin<&mut T>` argument alone makes two: the
  unchecked unpinning and the call); every crate but the shim and the shell forbids `unsafe`, so
  it could fire only there. `undocumented_unsafe_blocks` stays on for hand-written blocks. The
  developer's decision of 2026-12-08.
- *Fires on code we cannot change:* `unnecessary_box_returns`. CXX-Qt's generated constructor of
  each QObject defined in Rust must return `Box<Self>` (cxx's wrapper `__new_rs_…`, which no
  attribute of ours reaches). The developer's decision of 2026-12-08.
- *Fires on code we cannot change:* `missing_safety_doc`. Docs that pass through CXX-Qt's bridge
  macro are invisible to it, so it fires on every `unsafe fn` declared in a bridge although each
  has its `# Safety` section, which stays. Only the shim and the shell can hold `unsafe`;
  `undocumented_unsafe_blocks` stays on. The developer's decision of 2026-12-08.
- *Fires on code we cannot change:* rustc's `linker_messages`, on by default. CXX-Qt prints Qt's
  rpath twice for a crate with a QML module, and Apple's `ld` warns `duplicate -rpath … ignored`
  with no switch to stop it. Revisit when a CXX-Qt update stops printing it twice. The developer's
  decision of 2026-12-08.
- *Fires on code we cannot change:* `significant_drop_tightening`, in `zganda-bench` only.
  gungraun's `#[library_benchmark]` writes a perf-mode batch into every benchmark, whose lock
  guard from `perf_enable!` lives to the end of its block. On Linux the guard has a `Drop`, and
  the lint asks for it to be dropped earlier; elsewhere it is a stub without one, so on macOS the
  lint is silent. The code is generated whole, and gungraun's `benchmark` feature, which brings
  the macros, requires the `perf` feature that brings the batch. The lint is `allow` in the
  crate's own copy of the lint table (`crates/bench/Cargo.toml`), on every platform, since
  Cargo's `[lints]` has no `expect` level; the crate holds only benchmark code. A gungraun
  release that stops the lint firing is therefore not noticed by the gate. The developer's
  decision of 2026-12-09.
- rustc's `missing_copy_implementations` (advice, and a promise once given) and
  `unused_crate_dependencies` (misfires on crates with several targets; Cargo's
  `unused_dependencies` replaces it).

Warnings at run time. Every test of `tst_window.qml` fails on a warning, but for one of Qt's, let
pass by its exact text, `DelegateModel::cancel: index out range` and two numbers. In `tst_lists.qml`
only the test that closes a window before its rows arrive fails on a warning, and on any. Qt's list
view, reset while it waits for a row it creates ahead, cancels that row once it is gone, and the
call only warns (`docs/REGISTER.md`, Accepted gaps). A test cannot expect the message, as it does
not always come. The developer's decision of 2027-01-02. Every test of `tst_frame.qml` fails on a
warning too, but for that one and, laying out from right to left, the two lines of one on a binding
of Kirigami's page row (`docs/REGISTER.md`, Accepted gaps).

## Generated code

- **Rust.** cxx's and CXX-Qt's macros expand inside `zganda-shell`, `zganda-shim` and
  `zganda-test-abort`, and Clippy lints the expansion: on the shim it reported
  `multiple_unsafe_ops_per_block` in cxx's wrapper, and on the shell three findings, all in
  generated code and none in ours (verification log). `shadow_reuse` fired once in cxx's wrapper
  of a `fn` pointer argument; the shim's bridge no longer takes one (Decisions). Three lints are
  off for that reason and
  one of rustc's is allowed, each the developer's grant (What is off):
  `multiple_unsafe_ops_per_block`, `unnecessary_box_returns`, `missing_safety_doc` and
  `linker_messages`. `unreachable_pub` fires
  when a bridge sits in a private module, because cxx and CXX-Qt make each item `pub` whatever is
  written; the bridges are public modules instead, with the documentation and `Debug` that
  `missing_docs` and `missing_debug_implementations` then ask for. No generated code is edited.
- **Rust: the bridge grant.** Lints exist so that people write code that is easy to read and
  keep; nobody reads or keeps a macro's expansion, and the only way to change it is to bend our
  own declarations, which made the design worse (a signal declared as a plain function, a record
  with a signal per property, a frame clock taken second-hand). So, by the developer's standing
  grant (`AGENTS.md`, rule 2), a CXX-Qt bridge module's `mod` line may carry
  `#[expect(<lints>, reason = "...")]`, where each lint fires in that bridge's generated code and
  is on this list: `clippy::shadow_reuse`, `clippy::multiple_inherent_impl`,
  `clippy::must_use_candidate`, `missing_debug_implementations` and `unnameable_types`. The first
  four fire in CXX-Qt's expansion of a signal declaration, and each of these bridges names them:
  the item models
  `message_list_model.rs` and `mailbox_tree_model.rs` (`dataChanged`), `record_object.rs` and
  `aggregate_object.rs` (`changed`), and the test-only `measure_probe.rs` (`frameSwapped`).
  `unnameable_types` fires in CXX-Qt's expansion of an enum declared with `#[qenum]`, whose
  generated module the bridge keeps to itself, and with it `multiple_inherent_impl` and
  `missing_debug_implementations`; the bridges `root_object.rs` (`Phase` and `StartFailure`) and
  `window_object.rs` (`Failure`, `ReadingPane`, `Details`, `Divider` and `Notice`) name these three.
  `shadow_reuse` alone fires in cxx's wrapper of a function that takes an argument by value, and
  the test-only `accessible.rs` and `model_tester.rs` name it alone. The grants sit on the `mod`
  lines in `crates/shell/src/model.rs`, `crates/shell/src/objects.rs` and
  `crates/shell/src/testing.rs`.
  `expect`, not `allow`, so a lint that stops firing after a CXX-Qt update fails the build and the
  grant shrinks with it. Correctness, suspicious and unsafe lints are never on the list: they can
  show that a declaration of ours made the macro emit something wrong. The expansion carries our
  spans, so the attribute also covers the file's own code; a bridge file therefore holds
  declarations only, its logic in a plain module beside it. A lint added to the list is added
  here first, with the bridge it fired in. `just suppressions` accepts exactly this form (an
  `expect` on a `mod name;` whose file holds a bridge, naming only these five lints, with a
  reason) and refuses any other.
- **C++.** The design expected CXX-Qt's generated C++ to be compiled with CXX-Qt's own flags,
  outside ours (spec §11 as first written). It is not: CXX-Qt's build crate compiles it with the
  same `cc` builder our build scripts configure, so the bridges' C++ and the code `qmlcachegen`
  writes for a QML module are compiled under C++20, `-Wall -Wextra -Wpedantic` and, in the gate,
  `-Werror`, like the shim's own. Under C++17 that code fails `-Wpedantic`; that is why the
  standard is C++20. No flag is routed by machinery of ours: the build scripts call CXX-Qt's own
  `cc_builder`. The generated C++ is written under `target/`, untracked, so `no-cpp` and
  clang-format never see it.
- **QML.** `qmllint` reads the type descriptions CXX-Qt generates for our QML module from
  `target/cxxqt-gate/qml_modules`, written by the shell's build script, which `just lint`'s Clippy
  run executes before `qmllint` runs. The gate's recipes name that directory in
  `CXX_QT_EXPORT_DIR`: CXX-Qt's own, `target/cxxqt`, is rewritten by every other build of the
  shell, and one without the test features, such as an editor's, leaves out the test types.

## The gate

| Recipe | Does | Runs in CI |
| --- | --- | --- |
| `reuse`, `workflows`, `secrets`, `suppressions`, `versions`, `mirror`, `no-cpp`, `deny`, `scripts`, `oracle` | The repository checks (What is on; The C# of `oracle/`) | `ci.yml` `checks`, on `ubuntu-26.04-arm`, once; `secrets` with the full history; `oracle` after `mise install dotnet` |
| `fmt-check` | Oxfmt, rustfmt, clang-format, `qmlformat` and `sqlfluff fix`, checking only | `gate`, both runners |
| `doc` | `cargo doc --workspace --no-deps` | `gate`, both runners |
| `build` | The development build, its targets spelled out | `gate`, both runners |
| `build-release` | The release build | `gate`, both runners |
| `lint` | Clippy over the same targets, then `qmllint`, then `sqlfluff lint` | `gate`, both runners |
| `test` | The fast group, which also checks that the window's QML is compiled to C++ ([`TESTING.md`](TESTING.md), Item models and the event loop), then the documentation examples | `gate`, both runners |
| `ci` | All of the above in that order, then fails if the worktree changed | The host; each `gate` job ends with the same worktree check |

`doc`, `build`, `build-release`, `lint`, `test` and `test-slow` depend on `_platform-current`, which
stops with a message naming `just platform` when Qt and the KDE libraries are missing or are not the
ones `platform.toml` pins, and on Linux when the action library built in the SDK is missing or
stale; `ci` does not fetch them. On Linux these recipes and `fmt-check` run inside KDE's Flatpak
SDK, through `just in-platform`, which runs its recipes as they are elsewhere; CI's steps use it on
both runners. The release recipes run with the release variant's environment.
`required` fails unless `checks` and both `gate` jobs succeeded. Outside `ci`: `setup`, `platform`,
`in-platform`, `fmt`, `test-slow`, `doctor` and `codeql`.

GitHub's CodeQL code scanning runs on every pull request through the repository's default setup
(`actions`, `c-cpp`, `csharp`, `javascript-typescript` and `rust`, the `default` suite, the
`remote` threat model, no build), and a new alert fails its check. `just codeql [languages]` runs
the same suites here: Rust and Actions unless languages or `all` are named, over a copy of the
files git tracks or would track, so that `references/`, `build/` and `target/` stay out as they
are out of a checkout in CI. It prints each finding, leaves the SARIF under `target/codeql/`, and
fails on any finding. A language takes minutes, so `just ci` leaves it to GitHub; run it before a
push that changes code the scan reads. Its query packs are downloaded when it runs, not pinned, so
a finding can appear here before GitHub's packs catch up, or the other way round.


Every Rust recipe of the gate (`build`, `build-release`, `lint`, `test`, `test-slow`, `doc`) runs
Cargo with `--locked --config 'build.warnings="deny"'`; `.cargo/config.toml` holds no warnings
setting, so everyday builds only warn. `build.warnings` is stable in Cargo 1.100 and fails rustc,
Clippy, rustdoc and Cargo's own manifest lints alike (seen, verification log). `deny` runs
`cargo deny --locked check`. `.cargo/config.toml` also holds Cargo's minimum publish age,
`[registry] global-min-publish-age = "3 days"`, stable since Cargo 1.100; the resolver ignores a
newer version unless it is already in the lock file (`resolver.incompatible-publish-age`
defaults to `deny`), and Cargo reports `Locking … as of 3 days ago` when it resolves.

## What is not enforced

- **Anything on Windows but that the programs build, and the window and the command line start.**
  No lint, test or warning as an error runs there, and `zganda-testkit` is not built
  ([`PLATFORMS.md`](PLATFORMS.md), Windows).
- **The pure crates' banned lists are not a proof.** Clippy matches exact items, not modules, so
  `disallowed-methods` and `disallowed-types` catch the common entry points to files, sockets,
  the clock, the environment, threads and processes, and a crate can still reach others. The
  strong guarantee is the dependency edges in `deny.toml`. serde has no such edge: its entries
  catch its use, and an unused manifest entry is caught only by `build-release`.
- **That a new crate carries `#![forbid(unsafe_code)]`** (spec §9.3).
- **That no other crate implements `zganda-domain`'s `Entity`, or `zganda-store`'s `Stored`
  and `Synced`.** Their seals, `kind::__private::Sealed` in the domain and
  `kinds::__private::{Stored, Synced}` in the store, are public (Decisions), so a crate of ours
  that names them could implement the traits for a type of its own, and only review catches it.
  They become seals the compiler checks once a trait can be declared implementable only inside
  its crate, `impl(crate) trait` (RFC 3323), is stable.
- **The C# program's gaps** are listed in its own section (The C# of `oracle/`).
- **SQL written inside Rust.** sqlfluff reads `.sql` files only, so the statements the store
  writes as string literals are not linted or formatted. Preparing each against the schema in a
  test catches a statement SQLite cannot read, but nothing checks their style.
- **That the standard library's bounded channel takes no lock in `try_recv` while no sender is
  blocked in it.** `zganda-models`' delivery relies on it, as `Inbox::drain` explains from the
  pinned toolchain's source; nothing checks it again when the toolchain moves, so the source it
  names is read again then.
- **That the copies of the lint table match the root table.** `zganda-test-abort` carries the
  root table less `clippy::panic`, `zganda-bench` the root table with
  `clippy::significant_drop_tightening` at `allow`, and the fuzz crate the root table unchanged.
  Nothing in the gate compares them; a change to the root table is made in each copy by hand.
  `docs/TESTING.md` (The fuzzer) gives the command that compares a copy with the root table,
  entry by entry. Nor that the pure crates' `clippy.toml` copies agree
  with the root file and with each other, nor that the backend contract's repeats the root's
  settings and its `serde` and `tracing` entries match the pure crates'.
- **The fuzz crate is outside the gate.** `fuzz/` is a workspace of its own, so `just ci` does
  not build, lint, format or deny-check it, and `cargo fmt --all` does not reach it. A change to
  a `fuzz_one` function's signature, or a nightly date that Renovate moves and that cannot build
  the targets, shows only when the fuzzer is next run (`docs/TESTING.md`, The fuzzer).
- **CXX-Qt's generated C++ beyond the compiler.** It is compiled under the gate's flags
  (Generated code), but clang-format and review never see it, and only CXX-Qt's own choice ties
  our flags to it: a CXX-Qt release that compiled it with another builder would leave it outside
  them, and no check would notice. A warning in it cannot be met at its cause; it comes to the
  developer as a grant (spec §23).
- **`qmllint` has no accessibility checks.** That an item has a name and a role, and that every
  control is reachable by keyboard, is not checked by any tool in stage 0 (spec §10).
- **Markdown is wrapped at 100 columns by hand and held by review.** Oxfmt leaves Markdown out
  (the developer's decision, spec §12), and nothing else checks the documents' layout.
- **An unused dependency is caught only by `build-release`.** Cargo's `unused_dependencies`
  fires on `cargo build --workspace` and `cargo check --workspace` but not when
  `--all-targets` is passed (seen with Cargo 1.100.1, though Cargo's documentation says
  `--all-targets` still lints `[dependencies]`), so `build` and `lint` never report it;
  `build-release` does. `[dev-dependencies]` are never checked: Cargo documents that no target
  selection covers them.
- **The minimum publish age covers registry versions only.** A git dependency (CXX-Qt's) has
  no publish time; its commit is pinned by hand and moved by Renovate.
- **The two coverage uploads' downloads.** `codecov/codecov-action` fetches Codecov's command-line
  program and `coverallsapp/github-action` its reporter when `measure.yml` runs, so neither is in
  `mise.toml` nor pinned by Renovate, and each action's own checks decide what they verify. The
  workflow gives Codecov `id-token: write`, which lets that job ask GitHub for tokens of any
  audience; the workflow's other jobs and its default permissions stay empty. A failed upload
  fails the run, so that it shows as a failed run and not only in a log.
- **That the workflows' set-up steps agree.** The gate's set-up is written in `ci.yml` and again
  in `slow.yml`, and the set-up steps are kept alike by hand. A local reusable workflow passes
  both zizmor and actionlint 1.7.12 only under the exclusion of `.github/actionlint.yaml`, which
  holds for the calls of `all-tests.yml` alone; a local composite action still meets both
  refusals (seen, verification log).
- **When a cache is saved.** Three caches are kept, all by GitHub's own cache action: mise's tools
  (mise's data directory); Cargo's downloads with the build output (`registry/` and `git/` under the
  Cargo home, and `target/`); and the .NET SDK with NuGet's packages (The C# of `oracle/`). Qt and
  the KDE libraries are not cached: each job fetches them. mise's own cache is off. All three follow
  one rule: runs on `main` save what pull requests restore, and the daily run restores nothing. The
  daily run also saves, but a cache entry cannot be replaced, so its save leaves an existing entry
  as it is; it repopulates a key only after GitHub has evicted the entry. Nothing checks that each
  save step keeps its `main`-or-schedule condition: a save step without it passes every check (seen,
  verification log). The mise entry also holds the rustup and Cargo homes mise's Rust lives in,
  without Cargo's downloads, and its key carries the runner image. Rust is installed with rustup's
  minimal profile plus Clippy, rustfmt and the standard library's source, so no offline
  documentation enters the cache: about 1.1 GB uncompressed per runner (the toolchain about 535 MB,
  the tools about 540 MB on macOS, the Cargo home about 19 MB; verification log). The Cargo entry is
  kept by the jobs that build Rust (the gate, the probe and the slow group), not by `checks`, whose
  one Cargo command, `cargo deny`, only downloads. It is restored before the first Cargo step and
  saved at the end of the job, so only from a job whose every step passed. Its key holds what
  Cargo's fingerprints can miss: the runner image, the Rust version, and `Cargo.lock`,
  `platform.toml`, `mise.toml`, `build-support/`, the build scripts, the shell's probe and
  `.cargo/config.toml`. Those jobs set `CARGO_INCREMENTAL=0`: a fresh CI build never reuses
  incremental data. Sizes on the host, not in CI: `target/` 4.0 GB, 3.8 GB of it debug, built with
  incremental on (154 MB of incremental data); `registry/` 115 MB and `git/` 18 MB.

## The C# of `oracle/`

`oracle/` holds a small C# 15 console program that reads every generated message file of a
directory with MimeKit and prints one JSON line per file: the decoded subject, addresses, date
and message identifiers, the tree of parts with each leaf's character set, transfer encoding,
file name and decoded length, and the compliance violations MimeKit's own parser reports, each
with its name and severity as MimeKit spells them. It decides nothing; what "equal" means stays
in Rust. Its configuration is the developer's .NET client library's, adopted, and lives in
`oracle/` alone: nothing else in the repository is C#.

**Status:** measured on 2026-12-09 on the macOS host (Mac17,7, Apple M5 Max, macOS 26.7.3) with
SDK 11.0.100: `just oracle` builds with no warning and no error, and every planted violation of
the table below fails it, naming the file and the rule. The Linux rows of the log are from
`zganda-linux`.

### Decisions

- 2026-12-09, the developer: MimeKit 5.0.0, the .NET SDK 11.0.100 as a `lazy` tool in
  `mise.toml`, and the .NET project's analyser packages and CSharpier at the versions that
  project pins. Its configuration is adopted (compiler, analysers, formatter, central package
  versions, locked restore, package source mapping, the audit, the banned list and the nullable
  guard), with the parts named under "Left out" removed.
- 2026-12-09, the developer: of that project's exclusions, those that hold for any C# are kept:
  `IDE0055` (CSharpier owns layout), `CS8524` and `IDE0072` (a discard arm would silence `CS8509`),
  one side of each of Meziantou's four contradictory pairs (`MA0174`, `MA0211`, `MA0157`, `MA0214`),
  and `S1451` (`IDE0073` checks the header). Those whose reason is the library's own shapes (unions,
  the closed error hierarchy, the `Id` newtype, `lang` in XML documentation, cancellation tokens
  with a default, `continue` labels, the split of `//` and `///` comments) are not taken: `CA1508`,
  `RCS1124`, `RCS1263`, `CA1815`, `RCS1134`, `CA1034`, `CA1032`, `S4027`, `CA1043`, `S3876`,
  `MA0181`, `MA0219`, `RCS1181` and `S2360` are on here, at error.
- 2026-12-09, the developer: `RestoreLockedMode` is true for every restore, not only under
  `ContinuousIntegrationBuild`, except one with `RestoreForceEvaluate`: a restore on a
  developer's machine never rewrites the lock file either, and the deliberate re-lock,
  `dotnet restore --force-evaluate` inside `oracle/`, which is also what Renovate runs when it
  moves a package, is not refused. After it, `just fmt` adds the final newline Oxfmt wants.

### Versions

| Component | Version |
| --- | --- |
| .NET SDK | 11.0.100 (`mise.toml`, `lazy`; `oracle/global.json` with `rollForward: disable`) |
| Language | C# 15 (`LangVersion 15.0`, `net11.0`'s default, pinned) |
| MimeKit | 5.0.0, which brings MimeKit.Core 5.0.0, MimeKit.Cryptography 5.0.0, BouncyCastle.Cryptography 2.7.0 and System.Security.Cryptography.Pkcs 10.0.13 (`oracle/packages.lock.json`) |
| NetAnalyzers | in the SDK, `AnalysisLevel latest-all` |
| Meziantou.Analyzer / Roslynator.Analyzers / SonarAnalyzer.CSharp | 3.0.344 / 5.0.1 / 10.37.0.15768 |
| Microsoft.VisualStudio.Threading.Analyzers / Microsoft.CodeAnalysis.BannedApiAnalyzers | 18.12.1 / 5.6.0 |
| Nullable.Extended.Analyzer / CSharpier.MsBuild | 1.19.0 / 1.4.2 |

### The files

| File | What it does |
| --- | --- |
| `oracle/global.json` | Pins SDK 11.0.100 exactly. The SDK reads it from the working directory, so every command runs inside `oracle/`. `just versions` keeps it equal to `mise.toml`. |
| `oracle/nuget.config` | Clears inherited package sources and maps every package to nuget.org. |
| `oracle/Directory.Build.props` | The language, compiler strictness (`Features=strict`, `WarningLevel 9999`), warnings as errors (compiler, analysers, MSBuild), `CheckForOverflowUnderflow`, `AnalysisLevel latest-all`, `EnforceCodeStyleInBuild`, `MeziantouAnalysisMode all-errors`, `GenerateDocumentationFile`, `CSharpier_Check`, the NuGet audit (`all`, `low`; only `NU1900` and `NU1905` stay warnings), the lock file, `RestoreLockedMode` on every restore but a `--force-evaluate` one, and `ArtifactsPath` at `target/oracle/`, so the build output stays out of the sources. |
| `oracle/Directory.Packages.props` | Central package versions with transitive pinning; every analyser and CSharpier as a `GlobalPackageReference` (no compile or runtime assets); MimeKit's version. |
| `oracle/Directory.Build.targets` | Adds `BannedSymbols.txt` and imports the nullable guard. |
| `oracle/Nullable.Guard.targets` | `NULL001` fails the build on a directive that turns nullable checking off or restores it, or on a warning pragma naming a `CS86xx` warning. |
| `oracle/BannedSymbols.txt` | Bans the clock, `TimeProvider.System`, `Guid.NewGuid`, `Random` and the two suppression attributes, each with its reason. |
| `oracle/.editorconfig` | `root = true`; every analyser diagnostic at error, Roslynator's rules on, the style and naming rules, the licence header template, the exclusions above with their reasons, and Sonar's off-by-default rules named one by one, as in the .NET project. |
| `oracle/Oracle.csproj` | `OutputType Exe`, `PublishAot false`, the MimeKit reference. |
| `oracle/*.cs` | `Program` (arguments, the loop, exit codes), `MessageFiles` (the `NNNNNNN.eml` names in ordinal order), `MessageJson` (one message as one JSON object, through `Utf8JsonWriter`), `ComplianceRecord` (MimeKit's `IMimeComplianceLogger`). |
| `oracle/packages.lock.json` | The lock file, with content hashes; `REUSE.toml` covers it as JSON, and Oxfmt formats it. |

The program reads each file with `MimeParser`, its `ComplianceLogger` set, which turns MimeKit's
compliance checks on (with none set, MimeKit performs none), and `MaxIssuesPerViolation` at 100,
so that one message cannot make its line unbounded. The compliance context is MimeKit's default,
`Transport`. Each line is built in memory and written only when the whole message was read; the
program exits 0 when every file was read, 1 naming the first file it could not read or may not
read, and 2 on a wrong argument or a directory it cannot or may not list. `date` is the Date
header in Unix seconds, or null when the header is missing or MimeKit cannot parse it (MimeKit
then gives `DateTimeOffset.MinValue`, which must not pass for a real date). The JSON is RFC
8259, with every character outside ASCII escaped (`Utf8JsonWriter`'s default encoder).

### What the rules made the code look like

These fired on the first drafts. Each was met by reshaping the code; no rule was turned off.

- **Asynchronous throughout** (`MA0045`, `MA0032`, `MA0040`, `CA2016`, `S8949`): a synchronous
  parse, decode, flush or `using` of a stream is refused in favour of the `Async` form, with
  `ConfigureAwait(false)` (`CA2007`) and a cancellation token passed to every call that takes
  one, `CancellationToken.None` from `Main`.
- **`CA1859` against `S3242`.** `CA1859` asks a private method for the concrete type its callers
  pass, `S3242` for the most general type the method uses: both fired on the same parameters.
  The entity is passed through locals typed `IMimeEntity`, which meets both, and the header
  fields are written inside the method that holds the parsed `MimeMessage`.
- **Members of internal types are internal** (`S3059`); comments above members are `///`
  summaries (`RCS1181`), with every parameter documented (`RCS1141`); no `<c>` element, which
  `MA0219` asks to carry a language attribute.
- **No cast** (`MA0181`): the newline is the UTF-8 literal `"\n"u8`. **No default value passed**
  (`S3254`): `MimeParser` is built without its default storage argument. **No `is false`**
  (`RCS1049`, `IDE0100`, `S1125`), **no `if` that a conditional expression can say** (`IDE0046`),
  and **a type switch keeps a `default` section** (`IDE0010`, `S131`).

Written from the start to meet a rule the .NET project measured: the transfer encoding is never
lower-cased (`CA1308`). The header's token is compared without case with the six MimeKit knows
and written as listed; another token is written as found.

### Left out, and why

| Part of the .NET project's configuration | Why it is not here |
| --- | --- |
| The public-API lock (PublicApiAnalyzers, `PublicAPI.*.txt`) | A program has no public surface. |
| The Native AOT checks (`IsAotCompatible`, the smoke publish, the native test runs) and `RuntimeIdentifiers` | The program is never published; it runs on the JIT from its build output. `PublishAot` is false, which also keeps the native compiler's packages out of the restore. |
| The layer table and its two guards (`LAYER001`, `DEPEND001`) | There is one project. |
| The ban on `Console` (and on reading the environment and building an `HttpClient`) | Printing is the program's job; the other two are bans on a library's choices, which a program makes for itself. |
| The test runner entry of `global.json` | The program has no tests of its own; the slow test of `zganda-testkit` that runs it is its test. |

### The gate

`just oracle` runs inside `oracle/`: `dotnet restore Oracle.csproj --locked-mode`, then `dotnet
build Oracle.csproj --configuration Release --no-restore`, every analyser and CSharpier's check part
of the build. It is a repository check: `just ci` runs it once, after `scripts`, and `ci.yml`'s
`checks` job runs `mise install dotnet` and then `just oracle`; no other job of `ci.yml` installs
the SDK. The SDK and NuGet's packages (`~/.nuget/packages`) are a CI cache of their own in that job
and in `slow.yml`, keyed on the runner's system and architecture and on the hashes of
`oracle/global.json` and `oracle/packages.lock.json`, restored and saved under the rules of mise's
tools (`slow.yml` saves from any run on `main`, since only it installs the SDK on macOS).
`MISE_DOTNET_ROOT` puts mise's shared SDK root inside mise's data directory, where the cache
restores it, whatever `DOTNET_ROOT` the runner sets. `just fmt` builds with
`-p:CSharpier_Check=false`, which rewrites each C# and MSBuild file CSharpier would have reported;
it restores (in locked mode) as part of the build, so it also works on a fresh clone. From an empty
NuGet cache (`NUGET_PACKAGES` and `NUGET_HTTP_CACHE_PATH` in a scratch directory) and with the
compiler server stopped, the locked restore took 2.7 s and downloaded 57 MB (238 MB unpacked, 12
packages), and the build 1.8 s; with the cache warm, `just oracle` takes 0.7 s.

### Not enforced, and pitfalls

- **A `PackageVersion` that nothing references** changes no graph, so the locked restore passes
  with it (seen). One that pins a transitive package fails as `NU1004`.
- **NuGet writes the lock file without a final newline;** Oxfmt adds one. A locked restore reads
  either and rewrites neither, so the two do not disagree in the gate; after a deliberate change
  to the graph, `just fmt` follows the restore that writes the lock file.
- **`--force-evaluate` and locked mode together fail** with `NU1512` (a warning made an error),
  exit 1, although the lock file is rewritten (seen while `RestoreLockedMode` was set
  unconditionally). The condition on `RestoreForceEvaluate` keeps the two apart, so the re-lock
  that Renovate's NuGet manager runs succeeds; not yet seen in Renovate itself, whose image also
  needs the SDK for it.
- **The SDK is not in CI's cache of mise's tools,** which is saved right after the mise action,
  before `mise install dotnet`; it has a cache of its own (The gate). Not yet seen on GitHub's
  runners: the first run on `main` saves it.
- **On Linux the SDK needs ICU** to start at all (`docs/PLATFORMS.md`); `zganda-linux` has
  `libicu78`, and CI's `checks` job relies on the runner image's.
- **The SDK finds `global.json` from the working directory,** not from the project, so a
  `dotnet` command run from the repository root with `oracle/Oracle.csproj` would take the
  highest SDK installed. The recipes run inside `oracle/`.
- **`suppressions` matches an attribute only after its `[`.** One later in a list
  (`[Obsolete, …]`) passes the scan; the build still fails on it, with `RS0030` and `S1309`
  (seen).
- **The global severity switch does not turn on Sonar's off-by-default rules;** the list in
  `.editorconfig` is the .NET project's for Sonar 10.37 and must be regenerated when Sonar moves.

### Verification log of the C#

| Date | Machine | Run | Seen |
| --- | --- | --- | --- |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `dotnet build` in `oracle/` of the first draft (synchronous, `public` members of internal types, `//` comments above members) | 31 errors, among them `MA0045` (×6), `MA0032`, `S3059` (×3), `RCS1181` (×4), `MA0219`, `RCS1049`, `IDE0100`, `S1125`, `IDE0010`, `S131`, `IDE0046`, `S3254`, `S3242`, `MA0181`, and CSharpier's `Was not formatted` on two C# files and on `Directory.Packages.props` and `Nullable.Guard.targets` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The second draft, asynchronous | `CA1859` against `S3242` on the same parameters, `RCS1141` (×2), `MA0032` (×2), `CA2016`, `MA0040`, `S8949`; met as "What the rules made the code look like" says |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just oracle` | PASS, 0 warnings, 0 errors; the program at `target/oracle/bin/Oracle/release/Oracle` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The first three `.snap.eml` files of `crates/mailgen/tests/snapshots/` copied to a scratch directory as `0000000.eml` to `0000002.eml`, beside `notes.txt` and `12.eml`; the built program on it | Three lines, exit 0, the other two files passed over. Each agrees with `integration__tests__seed_7_records.snap`: subjects (Chinese, Hebrew, Latin), every name and address of `from`, `to` and `cc`, dates 946684835, 946685333 and 946685557, the message identifiers, no `In-Reply-To` or references, and the parts (`text/plain` utf-8 quoted-printable 317; `multipart/alternative` with utf-8 quoted-printable 231 and 313; with us-ascii base64 224 and 297); no violation |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | All eight `.snap.eml` files; then no argument, `/nonexistent`, and a ninth file holding `garbage` | Eight lines: the replies' `inReplyTo` and `references` as recorded, `fileName` decoded from RFC 2231 (`smörgås.png`), no violation. Then `usage: …`, exit 2; `oracle: /nonexistent: Could not find a part of the path`, exit 2; `oracle: 0000008.eml: Failed to parse message headers.`, exit 1 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `private const int Success   =   0;` in `Program.cs`; `just oracle` | FAIL, exit 1: `oracle/Program.cs : error : Was not formatted.` Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `catch (Exception error)` without its filter in `Program.cs`; `just oracle` | FAIL, exit 1: `CA1031` and `S2221` at `Program.cs(80)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `PackageVersion` BouncyCastle.Cryptography 2.7.0 (a transitive package) added to `Directory.Packages.props`, the lock file unchanged; `just oracle` | FAIL, exit 1: `NU1004: Transitive dependency BouncyCastle.Cryptography moved to be centraly managed invalidated the lock file`; the lock file was not rewritten. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Probe: `PackageVersion` Newtonsoft.Json 13.0.3, referenced by nothing; `just oracle` | PASS, exit 0: no graph changed. Reverted; recorded under "Not enforced" |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: a warning pragma disabling `CA1031` as line 4 of `Program.cs` (intent-to-add); `just suppressions`, then `just oracle` | `suppressions` FAIL, exit 1: `oracle/Program.cs:4: suppression:` and the line. `oracle` FAIL: `S1309` at `Program.cs(4,1)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the directive that turns nullable checking off as line 4, and a qualified `SuppressMessage` attribute on `Program`; `just suppressions`, then `just oracle` | `suppressions` FAIL, exit 1, naming lines 4 and 15. `oracle` FAIL: `NULL001`, which stops the build before the compiler. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Probe: the attribute second in a list, after `System.Obsolete`; `just suppressions`, then `just oracle` | `suppressions` passes (the scan wants `[` before the name). `oracle` FAIL: `RS0030` (×2), `S1309`, and `S1133` for the `Obsolete`. Reverted; recorded under "Not enforced" |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `_ = DateTime.UtcNow;` in `Main`, and the two header lines removed from `Program.cs`; `just oracle` | FAIL, exit 1: `RS0030` naming `DateTime.UtcNow` and the list's reason, `S6354`, `S6566`, and `IDE0073` at `Program.cs(1,1)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `oracle/global.json` at 11.0.101; `just versions` | FAIL, exit 1: `oracle/global.json: the SDK 11.0.101, but mise.toml pins dotnet 11.0.100`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `mise.toml`'s entry as the plain string `dotnet = "11.0.102"`, then `"11.0.100"`; `bun tools/versions.ts` | `… the SDK 11.0.100, but mise.toml pins dotnet 11.0.102`, exit 1; then exit 0. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the `just oracle` step removed from `ci.yml`'s `checks`; `just mirror` | FAIL, exit 1: `` .github/workflows/ci.yml: ci runs `oracle`, but no step of checks does ``. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `dotnet restore` in `oracle/` with `-p:RestoreLockedMode=false`; `bunx --bun oxfmt --check` on the lock file; `oxfmt`; then a locked restore | Oxfmt reports the lock file; its only change is a final newline. The locked restore passes and leaves the file as Oxfmt wrote it |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `dotnet restore --force-evaluate` in `oracle/`, Roslynator moved to 5.0.0, then unchanged | `error NU1512: RestoreForceEvaluate overrides RestoreLockedMode`, exit 1, the lock file rewritten all the same (without its final newline). Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `renovate --platform=local --dry-run=extract` in the pinned image `renovate:45.15.3` over a scratch repository holding `mise.toml`, `renovate.json` and `oracle/` | Without a custom manager: the mise manager's `dotnet` has `skipReason: unsupported-datasource`. With it: `dotnet-sdk` 11.0.100 from `mise.toml` (`dotnet-version`), from `oracle/global.json` (NuGet manager) the same; MimeKit and the seven analyser packages from `Directory.Packages.props`, with the lock file. `renovate-config-validator --strict` and `check-managers.js` on `renovate.json`: pass |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Cold restore and build: `NUGET_PACKAGES` and `NUGET_HTTP_CACHE_PATH` in a scratch directory, `target/oracle/` removed, `dotnet build-server shutdown`; then the locked restore and the build, timed | Restore 2.7 s, 57 MB downloaded, 238 MB unpacked, 12 packages; build 1.8 s (1.68 s by MSBuild). Warm: `just oracle` 0.7 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just fmt`, then `just fmt-check`, `just reuse`, `just versions mirror suppressions scripts` | `fmt` changes nothing; all pass; REUSE 245 of 245 files |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | The clone at the commit; `mise install` (mise 2026.12.3), `mise ls dotnet`, then `mise exec -- dotnet --version` | `mise install` leaves the SDK out (`dotnet 11.0.100 (lazy)`); the first `dotnet` installs it into mise's `dotnet-root` (567 MB) and then stops: `Couldn't find a valid ICU package installed on the system`. After `sudo apt-get install -y libicu78` (78.2-2ubuntu1.1) and `mise uninstall dotnet@11.0.100`, `mise exec -- dotnet --version` installs it in 9.7 s and prints `11.0.100` |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just oracle` with an empty NuGet cache, then `just versions mirror suppressions`, then the built program on the first three `.snap.eml` files | PASS, 0 warnings, 0 errors, 6.0 s wall with the restore; the checks pass; the three lines are byte for byte the Mac's (the same MD5) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` at the commit (the read-only token through the fish wrapper) | PASS, exit 0 in 69 s wall: `workflows` with zizmor's online audits (no findings), `oracle` after `scripts`, fast group 57 of 57; `git status --porcelain` empty |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Fix: `UnauthorizedAccessException` caught with the other two; a scratch directory with `0000000.eml` and `0000001.eml` at `chmod 000`; then a directory at `chmod 000`; the built program on each | First: the line of `0000000.eml`, then `oracle: 0000001.eml: Access to the path … is denied.`, exit 1. Second: `oracle: <directory>: Access to the path … is denied.`, exit 2. Before the fix neither catch took this exception, which is not an `IOException` (read) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Fix: a copy of the first `.snap.eml` with `Date: not a date`; the built program | `"date":null`, exit 0 (MimeKit gives `DateTimeOffset.MinValue`, which was written as -62135596800) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Fix: `RestoreLockedMode` conditioned on `RestoreForceEvaluate`; Roslynator moved to 5.0.0 in `Directory.Packages.props`; `dotnet restore`, then `dotnet restore --force-evaluate`, in `oracle/` | Plain restore: `NU1004: The package reference Roslynator.Analyzers version has changed`, exit 1. `--force-evaluate`: exit 0, no error, the lock file rewritten to 5.0.0. Both files restored; `just oracle` PASS, 0 warnings |

## Pitfalls

Each of these failed silently or misled, on this stage's build.

1. **Cargo's `unused_dependencies` is silent under `--all-targets`.** It fires on a plain
   `cargo build --workspace`, so only `build-release` reports an unused dependency.
2. **`--all-targets` builds a library's test harness although its manifest says `test = false`.**
   Hence the spelled-out targets of `build` and `lint`.
3. **`build.warnings` does not reach a build script's warnings.** A compiler warning in the shim
   passed with warnings denied; the gate sets `ZGANDA_GATE=1`, on which the build scripts add
   `-Werror`.
4. **A nextest profile inherits the default's limits,** and no key unsets one: the slow profile
   must set both its limits itself.
5. **nextest builds a package's binaries only for that package's own tests.** `zganda-render` has
   none, so `test-slow` builds every binary first.
6. **Cargo 1.100 puts an integration test under `build/<package>/<hash>/out/`,** not in `deps/`,
   so a test that walks a fixed number of parents to the profile directory looks in the wrong
   place.
7. **A planted lint does not always fire as expected.** An `unwrap` on `Result<_, Infallible>` is
   not `unwrap_used`, and a wildcard arm covering one variant is
   `match_wildcard_for_single_variants`, not `wildcard_enum_match_arm`. Plant the real shape.
8. **A static library's Qt plugin is not registered by linking it.** Nothing on the link line refers
   to KDE's plugins, so the program would start without its style; `Q_IMPORT_PLUGIN` names each one
   in an object, which the linker keeps whole.
9. **The cc crate takes the SDK's macOS version** when `MACOSX_DEPLOYMENT_TARGET` is unset: 27.0
   on a 26.7.3 host. The variant's environment sets 15.0.
10. **CXX-Qt sets C++17 after the build script's flags run.** Our `-std=c++20` wins only
    because the compiler takes the last such flag, an order CXX-Qt chooses and does not promise.
11. **Linking Qt Quick Test into a program enables the QML debugger,** because the library calls
    `QQmlDebuggingEnabler::enableDebugging` when it loads. It is linked into `zganda-test-qml`
    alone; the window refuses the debugger.
12. **`QApplication::setStyle` falls back to the platform's style silently** when the plugin is
    neither linked in nor on the plugin path; hence the start-up check.
13. **`setImportPathList` drops Qt's own `qrc:/qt-project.org/imports`,** where Qt Quick Controls
    keeps a module it needs; the shell adds it back by name.
14. **reuse does not apply `.gitignore` inside a directory Git has not seen:** an untracked crate
    fails on the `.qmlls.ini` CXX-Qt writes beside every QML module. Stage the files first.
15. **reuse needs `libmagic`,** which `python-magic` loads at run time: Homebrew's on the Mac, the
    Ubuntu package `libmagic1t64` on Linux.
16. **On Linux on arm64, CXX-Qt's link fails with GNU `ld.bfd`,** the one linker of KDE's Flatpak
    SDK; with `lld` on the path, which Flatpak's LLVM extension gives, CXX-Qt passes
    `-fuse-ld=lld` itself.
17. **In `zganda-linux`, mise read the Mac's own configuration through OrbStack's mount** of the
    Mac's home, and installed the Mac's global tools, Node among them. `MISE_CEILING_PATHS` stops
    it (`docs/PLATFORMS.md`).
18. **A Tera condition inside a `mise.toml` value leaves the variable set but empty** where the
    condition is false, and an empty `CC` breaks the cc crate; the condition sits on the file
    name of `_.file` instead.
19. **A cache entry cannot be replaced.** The daily run's save leaves an existing entry as it is;
    a key is saved again only after GitHub has evicted it.
20. **Two flags of the plan do not exist.** betterleaks 1.10.1 has no `--no-allow-signatures`
    (`--ignore-gitleaks-allow` does that work), and pinact 5.0.2 has no `--verify`
    (`--verify-comment` does).
21. **A document that quotes a Markdown-scanned suppression form fails `suppressions`.** This
    document names them in words.
22. **Qt moves a menu action named "Quit" into macOS's application menu,** by its text-based
    menu role, and macOS hides the menu the move leaves empty. The window's "File" menu looked
    drawn nowhere; its action was at the end of the "zganda" menu, as "Quit zganda".

## Settled at the checkpoint

What the stage brought to the developer's checkpoint on 2026-12-08 (spec §24), and how each was
settled; the reasons are under Decisions. Nothing is left open. What only CI can show is owed to
its first run (Status).

- Clippy's off list, group by group: seven of its lints turned on, and rustc's `unused_results`;
  the six on trial on for good; every other lint off with its reason (What is off).
- Oxlint's two rules stay off; `skipLibCheck` is `false`; Node is hidden from the checkout.
- `qmllint`: eight categories (ten settings) raised to warnings, and `Shadow` for the window's QML;
  `CompilerWarnings` off; the shim's settings unchanged.
- `deny.toml` beyond spec §9.5, accepted.
- Cargo's `unused_dependencies` reporting only in `build-release`, accepted.
- The fast group's limits, kept at 5 seconds and 2 minutes.
- `.github/actionlint.yaml`'s runner label, granted.
- The gate's set-up written in `ci.yml` and again in `slow.yml`, kept as copies after a local composite action met the same refusals as a reusable workflow; `mirror`
  checking `slow.yml` and `required` beyond spec §15.
- Renovate without `workflow_run`, now every six hours, and the stall check's window of 24 hours.
- The `libraries/**` `postUpgradeTasks` rule, accepted.
- CI's Qt through the aqtinstall release 3.3.0, which Renovate moves.
- The macOS menu bar: native, and working; Task 9's record corrected.
- Qt's own X11 libraries on Linux, accepted as loaded but unused under Wayland.
- GitHub's merge methods: squash and rebase only.

## Verification log

One row per measurement and per planted violation.

| Date | Machine | Run | Seen |
| --- | --- | --- | --- |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse` with `tools/planted.ts` (`export {};`, no header) | Failed, exit 1: `tools/planted.ts` listed as having no copyright and licensing information (42 of 43 files) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse` after deleting `tools/planted.ts` | Passed, exit 0: every file compliant with REUSE 3.3 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `orb create ubuntu:26.04 zganda-linux`, then `uname -m` | Created (the form `ubuntu:26.04` is accepted; `resolute` is the same release); `aarch64` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | mise 2026.12.3 `linux-arm64` from its GitHub release, `minisign -Vm SHASUMS256.txt` with the key mise documents, then `sha256sum -c --strict` | Signature and comment signature verified; binary `OK`; `mise --version` 2026.12.3 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `mise trust && mise install` in the worktree, with `MISE_CEILING_PATHS` and an empty global config | All 15 tools of `mise.toml` installed for linux-arm64 (aqua, pipx and rust alike, 10 s); no finding for spec §22 on aqua packages. Without the ceiling, mise also read the Mac's `~/.config/mise/config.toml` and `~/mise.toml` through the home mount and installed those tools (Node among them) in the VM; removed again |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `gh api repos/miurahr/aqtinstall/commits/4c759852…` (the pinned commit) | Committed 2026-11-22T01:02:38Z, 16 days old on 2026-12-08 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `uv tool run --from git+…aqtinstall@4c759852… aqt list-qt linux_arm64 desktop --arch 6.12.1` | `linux_gcc_arm64`; host `linux_arm64`, target `desktop`, module `qtshadertools` listed |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `aqt install-qt linux_arm64 desktop 6.12.1 linux_gcc_arm64 -m qtshadertools --outputdir ~/Qt` at the pinned commit; then `~/Qt/6.12.1/gcc_arm64/bin/qmake -query QT_VERSION` | Installed in 17 s (1.8 GB); `6.12.1`; `Qt6ShaderTools` present |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | The same install with the release `aqtinstall==3.3.0` (spec §22: release or only a commit?) | Also worked for Linux arm64 desktop 6.12.1: `6.12.1` in 36 s. The commit pin is therefore not needed for this platform and target; whether macOS needs it is the host's question |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `bun add -d --exact` of the four packages; then `PATH` with only Bun's directory and `/usr/bin:/bin` (`command -v node` empty), `bunx oxlint --type-aware --type-check --deny-warnings tools/` and `bunx oxfmt --version` | Both ran with no Node on the path; `bunx` ran the copies in `node_modules` (no fetch). Oxlint 1.96.0, Oxfmt 0.81.0, `tsrs` 7.1.0-beta.tsrs9 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just scripts` with `const n: number = "x";` and an unused `const unused = 1;` in `tools/lib.ts` | Failed, exit 1: `TS2322 Type 'string' is not assignable to type 'number'`, `TS6133` for `n` and `unused`, and `eslint(no-unused-vars)` for both |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just scripts` on `tools/lib.ts` with every category on | Failed on `no-ternary`, `no-undefined`, `func-style`, `no-magic-numbers`, `no-console`, `no-process-exit`, `no-async-await` and, after rewriting, `one-var` and `promise-function-async`. The script was rewritten to need none of the first six; the last two are the off-rules above |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just scripts` after removing the planted lines | Passed, exit 0, no output |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just fmt-check` with a badly laid-out `package.json` | Failed, exit 1: `package.json` listed (and `.oxlintrc.json`, `REUSE.toml`, which were not yet formatted) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just fmt`, then `just fmt-check` | Passed, exit 0: all matched files use the correct format; `package.json` back in Oxfmt's key order |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `"left-pad": "1.3.0"` added to `package.json` without updating the lock; `just setup` | Failed, exit 1: `lockfile had changes, but lockfile is frozen` (`left-pad was added`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | The planted package removed; `just setup` | Passed: 11 installs checked, no changes |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `bun tools/kde.ts pin` on `kde/pins.toml` with every `sha256` zeroed | Exit 0, 17 checksums written; a diff against the zeroed table changes only `sha256` lines; the 16 shared with the KDE spike equal the spike's, and Extra CMake Modules 6.32.0 is `305f4e2b…9312` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` with `kconfig`'s `sha256` planted as 64 zeros, no `build/kde` | Failed, exit 1, after fetching ECM and kconfig only: `kconfig-6.32.0.tar.xz: expected 0000…0000, found 5ec91eeb…3fcf`; nothing unpacked (`build/kde` held only `downloads/`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Pin restored; `build/kde/downloads/extra-cmake-modules-6.32.0.tar.xz` truncated to half (347516 to 173758 bytes); `just kde` | `checksum does not match the pin; fetching it again`, fetched again, the kept kconfig tarball reused, the other 15 fetched, all 17 built; exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | First build: KDE's `KDECMakeSettings.cmake` runs `git rev-parse @{u}` and `git remote get-url` from the unpacked source | Inside the repository it found zganda's Git (`no upstream configured for branch 'stage-00-build-and-gate'`). The driver now runs CMake with `GIT_CEILING_DIRECTORIES=build/kde/src`; after that the same calls print `not a git repository` and read nothing of ours |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Cold `just kde` (spec §22): `build/kde` deleted, all 17 tarballs fetched, Homebrew clang 23.1.7, Qt 6.12.1 | Exit 0 in 177 s wall, downloads included; prefix 111 MB; `build/kde/prefix/lib/qml/org/kde/kirigami` present; stamp `qt-version=6.12.1`, `qt-prefix=/opt/homebrew`, `compiler=Homebrew clang version 23.1.7`, `platform=Darwin arm64` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` again, then `just doctor` and `just _kde-current` | `KDE prefix is current`, exit 0 in 0.18 s, nothing built; doctor: `KDE prefix: stamp current`, exit 0; `_kde-current` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | breeze-icons' `-DWITH_ICON_GENERATION=OFF` changed to `ON` in the table; `bun tools/kde.ts check`; reverted; then `CXX=/usr/bin/clang++` | Exit 1: ``KDE prefix is stale: kde/pins.toml differs from the stamp's copy; run `just kde` ``; after the revert exit 0; with Apple's clang exit 1: `stale: the host now has compiler=Apple clang version 21.0.0 (clang-2100.3.34.2)` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Spec §22, Qt's private interfaces: `otool -L` on all 84 `.dylib`/`.so` of the prefix, grep `Private`; then each build tree's `build.ninja` for Qt's versioned private include directories | No library links a `Private` module: in Qt 6 they are headers inside the public frameworks, so `otool` cannot show them. Compiled against Qt's private headers on macOS (QtCore and QtGui `6.12.1/…/private`): KColorScheme, KIconThemes and Kirigami. KConfig, KCoreAddons, KGuiAddons and KWindowSystem name `Qt6::CorePrivate`/`GuiPrivate` only on other platforms' paths; qqc2-desktop-style uses none here |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Spec §22, C++ library with Homebrew's clang: `otool -L` on every library of the prefix | Every library links the system's `/usr/lib/libc++.1.dylib`; none links Homebrew's libc++. Kirigami's 28 libraries and QML plugins also link `/opt/homebrew/opt/llvm/lib/libomp.dylib`: Kirigami's optional `find_package(OpenMP)` finds Homebrew clang's OpenMP (`-fopenmp=libomp`), which Apple's clang on the spike did not |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Common options moved into `kde/pins.toml` (`common`), stamp given `c-compiler=`, `cmake=`, `ninja=`; `bun tools/kde.ts check` on the prefix of the old format | Exit 1: `stale: kde/pins.toml differs from the stamp's copy; the host now has c-compiler=Homebrew clang version 23.1.7; … cmake=cmake version 4.5.1; … ninja=1.13.2` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `ZGANDA_KDE_PREFIX=/tmp/x bun tools/kde.ts build` (`/tmp/x` existing); also `build/../../x` and empty | Refused before anything ran, exit 1: `ZGANDA_KDE_PREFIX is /tmp/x, outside …/zganda/build/; refused`; `/tmp/x` still present afterwards. `build/../../x` resolves to `/Users/admin/projects/jmap-world/x`, refused; empty resolves to `/`, refused |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` after the stamp change | Rebuilt all 17, exit 0 in 180 s wall (tarballs already downloaded); stamp has seven lines |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` again, then `just doctor` | `KDE prefix is current`, exit 0; doctor `KDE prefix: stamp current`, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Common option `-DBUILD_QCH=OFF` planted as `ON` in `kde/pins.toml`; `bun tools/kde.ts check`; reverted (byte-identical) | Exit 1: `stale: kde/pins.toml differs from the stamp's copy`; after the revert exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `CC=/usr/bin/clang bun tools/kde.ts check` | Exit 1: `stale: the host now has c-compiler=Apple clang version 21.0.0 (clang-2100.3.34.2)` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | First `just kde` with `ZGANDA_KDE_DIR=kde-linux` and Qt on `PATH`, repeated after each fix (logs `build/kde-linux-try*.log`) | Failed in turn on: LibMount (KCoreAddons); Python3 Development (Python bindings on by default on Linux); WaylandProtocols, then no pkg-config, then Wayland for Qt6WaylandClient (KGuiAddons); `libEGL`, `libfontconfig`, `libfreetype` missing for Qt's `libQt6Gui` at link; Gettext (KI18n); zstd, zlib, bzip2, lzma, OpenSSL (KArchive); no Sonnet backend; KF6KCMUtils required by Breeze; KF6GlobalAccel required by Kirigami Addons. Each met by a package of `kde/linux-packages.txt` or an option in `cmake_linux`; the two libraries added on the developer's word |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | KIO with `-DKIOGUI_ONLY=ON`, then KCMUtils | KIO built; KCMUtils failed at generate: `The link interface of target "KF6::KIOGui" contains: KF6::Service but the target was not found` (KF6KIOConfig.cmake finds KService only when not `KIOGUI_ONLY`). KIO built whole instead |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Cold `just kde`: `build/kde-linux` deleted, 31 tarballs fetched | Exit 0 in 6 min 16 s wall, 43 min user; nproc 17; prefix 153 MB, 120 shared objects; stamp `qt-prefix=/home/admin/Qt/6.12.1/gcc_arm64`, `compiler=c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0`, `platform=Linux aarch64` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `readelf -d` on every shared object of `build/kde-linux/prefix`, NEEDED entries matching x11, xcb, ICE, SM | None |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `just kde` again, `just doctor`, `mise env` | `KDE prefix is current`; doctor exit 0 (Qt 6.12.1, stamp current in `build/kde-linux/prefix`); `mise env` has no `CC` or `CXX` line |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` after the pin table gained the Linux-only packages and the Plasma Wayland protocols; then `bun tools/kde.ts check` and `just doctor` | Rebuilt 18 libraries (the 17 before and the Plasma Wayland protocols, the only one fetched); the 13 marked `platforms = ["linux"]` skipped; exit 0; check exit 0; doctor exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `platforms = ["lunix"]` planted on one package; `bun tools/kde.ts build`; restored byte for byte | Refused before anything was deleted, exit 1: `kde/pins.toml: unknown platform "lunix"`; after the restore `check` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rust 1.100.1's own documentation (`rust-docs` of the pinned toolchain): Cargo's `build.warnings`, `[lints.cargo]`, `unused_dependencies` and `registry.global-min-publish-age`; Clippy's `lint_configuration` | `build.warnings` stable (`warn`/`allow`/`deny`); `[lints.cargo]` and the minimum publish age both stabilized in Rust 1.100; `allow-unwrap-in-tests`, `allow-panic-in-tests`, `allow-indexing-slicing-in-tests`, `allowed-duplicate-crates`, `disallowed-methods` and `disallowed-types` (with `reason`) all present |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `clippy-driver rustc -W help` (Clippy 0.1.100), its `restriction` group against Appendix A of the pivot design; `rustc -W help` for the appendix's allow-by-default lints | 135 restriction lints, the same names as the appendix's 84 + 6 + 45; none new. All 28 rustc lints the appendix names exist on stable |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just test` with the six crates' tests written and no items (TDD red) | Failed, exit 101: the gate stopped first on `missing documentation for the crate` (`zganda-store`, warnings denied by `build.warnings`); `cargo build --all-targets --keep-going` then showed E0425/E0422/E0433 for every missing item in all six crates |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just test` with the first `.config/nextest.toml` (`default-filter = "not binary(slow)"`, `"binary(slow)"`) | Failed, exit 96, before compiling: `failed to parse profile.default.default-filter: operator didn't match any binary names`; the same for `=slow`, `/^slow$/`, `#slow`, `~slow` and `binary_id(*::slow)`. The filters wait for the first `slow` target (above) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just test`, `build`, `build-release`, `lint`, `doc`, `fmt-check`, `deny`, `reuse`, `scripts` with the placeholders written | All exit 0; nextest: 7 tests run, 7 passed. No lint fired on the placeholders, the six on trial included |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `let unused = 1;` in `zganda-domain`; `just build` | Failed, exit 101: `` unused variable: `unused` ``, `` warnings are denied by `build.warnings` configuration ``; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `_ =>` arm covering one variant of `Event`, `"x".parse::<String>().unwrap()`, `dbg!` in `zganda-app`; `just lint` | Failed, exit 101, but on `match_wildcard_for_single_variants` (pedantic) rather than `wildcard_enum_match_arm`, and no `unwrap_used` (an `unwrap` on `Result<_, Infallible>` is not linted); `dbg_macro` fired |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same with `_ =>` covering two variants and `Option::unwrap`; `just lint` | Failed, exit 101: `wildcard_enum_match_arm`, `unwrap_used`, `dbg_macro` (and `missing_panics_doc`, `needless_pass_by_value`); reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `#[allow(dead_code)]` on `PlaceholderKitItem`; `just lint` | Failed, exit 101: `allow_attributes` and `allow_attributes_without_reason`; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `unsafe {}` in `zganda-domain`; `just build` | Failed, exit 101: `` usage of an `unsafe` block ``, the level set by `#![forbid(unsafe_code)]` (an error, not a warning); reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `std::fs::read("x")`, `std::time::Instant::now()`, a `std::collections::HashMap` in `zganda-app`; `just lint` | Failed, exit 101: `disallowed_methods` for `std::fs::read` and `std::time::Instant::now`, `disallowed_types` twice for `HashMap`; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `zganda-domain` added to `zganda-store` and unused, lock updated offline; `just build`, `just lint`, `just build-release` | `build` and `lint` passed, exit 0: Cargo's `unused_dependencies` does not fire with `--all-targets` (also not with `--lib`, `--tests`, `check --all-targets`, `doc`, `test --doc`). `build-release` failed, exit 101: `` unused dependency `zganda-domain` ``, `` warnings are denied by `build.warnings` configuration ``; so did plain `cargo build/check/clippy --workspace`. Reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Cargo's minimum publish age (spec §22): `cargo update --workspace` with `global-min-publish-age = "3 days"` | Cargo printed `Locking … to highest Rust 1.100.1 compatible versions as of 3 days ago`; the setting is read and applied to resolution |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `zganda-domain` added to `zganda-store` without updating `Cargo.lock`; `just build` | Failed, exit 101: `cannot update the lock file … because --locked was passed`; lock unchanged; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `pub const fn placeholder_number()->u32{` in `zganda-store`; `just fmt-check` | Failed, exit 1: `Diff in …/crates/store/src/lib.rs:8`; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `` [`NoSuchItem`] `` in a documentation comment of `zganda-store`; `just doc` | Failed, exit 101: `` unresolved link to `NoSuchItem` `` (`rustdoc::broken_intra_doc_links`), warnings denied; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Spec §22, `wrappers` on workspace members: `zganda-app` depending on `zganda-store` and `zganda-domain` on `zganda-kit`; `just deny` | Failed, exit 6, `bans FAILED`: `crate 'zganda-store = 0.0.0' is explicitly banned` after `direct parent 'zganda-app = 0.0.0' … was not marked as a wrapper`, and the same for `zganda-kit` under `zganda-domain`. Wrappers do apply to workspace members; the allowed edge `zganda-engine` → `zganda-store` passed. Reverted: `bans ok` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `tokio = { version = "1", default-features = false }` in `zganda-domain`; `just deny` | Failed, exit 6: `crate 'tokio = 1.54.1' is explicitly banned`; reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `allow-wildcard-paths = false` in `deny.toml`; `cargo deny check bans` | Failed: `found 1 wildcard dependency for crate 'zganda-engine'` (`zganda-store = { path = "../store" }`); so the setting is needed for our own path dependencies; restored |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | A test sleeping 6 s in `zganda-store`; `just test` | Failed, exit 100: `TRY 1 TMT [ 5.003s]`, retried, `TRY 2 TMT [ 5.003s]`; `8 tests run: 7 passed, 1 timed out`; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Spec §22, the whole-run limit: `global-timeout = "1ms"`; `just test` | Failed, exit 100 (the same status as any failed run): `Cancelling due to global timeout: 7 tests still running`, each `TERM` with SIGTERM, `7/7 tests were not run due to global timeout`; reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | A test in `zganda-store` that writes `target/planted-flaky-flag` and fails when the flag is absent; `just test` | Failed, exit 100: `TRY 1 FAIL`, `TRY 2 PASS`, `FLKY-FL 2/2` (`test configured to fail if flaky`); test and flag removed, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `cargo deny list` | `GPL-3.0-only (6)`: the six crates of ours; no other licence in the graph. `[licenses] allow = ["GPL-3.0-only"]`, `just deny` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | A scratch crate `crates/planted` depending on `itoa = "1"` (MIT OR Apache-2.0) and `cfg-if` from `https://github.com/rust-lang/cfg-if`; `just deny` | Failed, exit 12, `licenses FAILED, sources FAILED`: `license is not explicitly allowed` for both, `detected 'git' source not explicitly allowed` for cfg-if; crate and lock reverted, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just test-slow` with no `slow` target | Exit 4, `no tests to run` (the slow profile's `none()` filter) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | How a profile lifts an inherited limit in nextest 0.9.152: its built-in default configuration (embedded in the binary) and `cargo nextest run --help` | No key unsets `global-timeout`; nextest's own default is `global-timeout = "30y"` ("large enough to feel infinite"), so `[profile.slow]` sets that. `slow-timeout` is replaced as a whole value, and its plain form has no `terminate-after`. `--no-tests` takes `auto`, `pass` or `warn` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Throwaway: `[profile.slow]` with `slow-timeout = "1s"`, `global-timeout = "30y"`, filter on a test sleeping 7 s in `zganda-store`; `just test-slow` | Exit 0: `SLOW [> 1.000s]` … `SLOW [> 7.000s]`, then `PASS [ 7.013s]`, `1 passed (1 slow)`; the default profile's `terminate-after = 1` was not inherited. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just test-slow` with `--no-tests=warn` and no `slow` target | Exit 0, `warning: no tests to run` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Sentinel wrapper `zganda-no-dependents` for `zganda-shell`, `zganda-cli`, `zganda-render`; `just deny` | Exit 0, `bans ok` (three more `unused-wrapper` warnings) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Throwaway crates `crates/shell` and `crates/cli` (`zganda-shell`, `zganda-cli`), first with no edge, then `zganda-cli` depending on `zganda-shell`; `cargo deny check bans`, `just deny` | No edge: `bans ok` (the sentinel does not ban the crate itself). With the edge: exit 2, `direct parent 'zganda-cli = 0.0.0' of banned crate 'zganda-shell = 0.0.0' was not marked as a wrapper`, `crate 'zganda-shell = 0.0.0' is explicitly banned`. Both removed, lock restored, exit 0. Task 7 plants cli → shell again on the real crates |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7, RED: `crates/runtime/tests/slow.rs` and `crates/cli/tests/slow.rs` against skeleton crates; `just test-slow` | Failed to compile, exit 101: `unresolved imports zganda_runtime::RuntimeError, zganda_runtime::RuntimeHandle` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: `just build` with the runtime's public items used only by other crates | Failed: `dead_code_pub_in_binary` on `zganda-runtime` (lib test): `enum RuntimeError is never used` and the rest, because a library's test harness is a binary. Fixed by the fast unit tests spec §13.2 asks of every crate, which use them |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: binaries `target/debug/zganda-render` and `zganda-cli` removed; `cargo nextest run --workspace --profile slow` | `zganda-cli` rebuilt, `zganda-render` not; 3 tests failed, `the helper …/target/debug/zganda-render is missing or not executable`. So `just test-slow` runs `cargo build --workspace --bins` first |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: the runtime's slow test looking for `zganda-render` two directories above its executable | Failed: it looked in `target/debug/build/zganda-runtime/568de1b180bf5d3d/`; Cargo 1.100 puts the test in `…/build/zganda-runtime/<hash>/out/`. Replaced by a search of the ancestors |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7, GREEN: `just test-slow` | Exit 0, `Starting 7 tests across 2 binaries (9 binaries skipped via profile.slow.default-filter)`, `7 tests run: 7 passed` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: `just test` | Exit 0, `Starting 12 tests across 9 binaries (2 binaries skipped via profile.default.default-filter)`, `12 passed` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: `zganda-cli` with its standard output a pipe whose read end is closed | Exit 1, stderr `zganda-cli: could not write the answer: Broken pipe (os error 32)`, no panic. With fd 1 closed outright (`>&-`) it exits 0: Rust's standard output swallows writes to a closed descriptor (EBADF) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: throwaway crate `crates/shell` (`zganda-shell`) and `zganda-cli` depending on it; `just deny` | Failed, exit 2, `bans FAILED`: `direct parent 'zganda-cli = 0.0.0' of banned crate 'zganda-shell = 0.0.0' was not marked as a wrapper`, `crate 'zganda-shell = 0.0.0' is explicitly banned`. Crate removed, manifest and lock restored, `bans ok` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7: a planted `Effect::Planted` variant in `zganda-app`; `cargo build -p zganda-runtime` | Failed: `E0004 non-exhaustive patterns: Effect::Planted not covered` at the router's `match`; reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Throwaway: `[profile.slow]` with `slow-timeout = { period = "1s", terminate-after = 2 }`, a slow test sleeping 5 s | `SLOW [> 1.000s]`, `TRY 1 TMT [ 2.004s]`, retried, `TRY 2 TMT [ 2.005s]`, `1 timed out`, 4.3 s in all; reverted to `period = "60s", terminate-after = 10` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Throwaway: `[profile.slow]` with `global-timeout = "3s"`, two slow tests sleeping 2 s each, `--test-threads 1` | First `PASS [ 2.011s]`, then `Cancelling due to global timeout: 1 test still running`, `TERM` with SIGTERM at 0.99 s, `1/2 tests were not run due to global timeout`, 3.2 s in all; reverted to `2h` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7 fix: the core's loop planted as `received.iter().step_by(2)` (every other press dropped); `presses_are_processed_in_order`, whose helper logs and answers its run number | Failed: the log held 1 to 50 against the expected 1 to 100; reverted, passes (100 helper runs, 0.98 s) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 7 fix: `target/debug/zganda-render` moved away and a copy put in `target/`; `press_reaches_service_and_helper` | Failed: `…/target/debug/zganda-render is missing`; the copy above the profile directory was not used. Restored |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Throwaway: `zganda-cli`'s answer bound set to 2 s, copied into a temporary directory beside a `zganda-render` that runs `exec sleep 21` | Exit 1 after 2.0 s, stderr `zganda-cli: no answer within 2 s`. The helper outlived it (`sleep 21`, parent 1) and was killed by hand. Bound restored to 30 s |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: `cargo build -vv -p zganda-shim` with `-Wall -Wextra -Wpedantic` and Qt's directories as CXX-Qt passes them (`-I`, `-F`) | 3,862 warnings, every one `-Wgnu-include-next` from Homebrew's forwarding headers in `/opt/homebrew/include/Qt*`; then 2 `-Wc++26-extensions` (`= delete` with a message, `QtCore.framework/Headers/qmetasequence.h:293`) once those directories were `-isystem`; 0 once `/opt/homebrew/lib` was also `-iframework` (clang keeps the system entry of a directory given twice, and the first of `-iframework` and `-F`). No warning from the shim's own C++ or the bridge's generated C++ |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: `cargo build -vv` of the shim with `CC_ENABLE_DEBUG_OUTPUT=1` | Compiled by `/opt/homebrew/opt/llvm/bin/clang++` (`CXX` from `mise.macos.env`), `-std=c++17`, `-mmacosx-version-min=27.0` (cc takes the SDK's version, `MacOSX27.sdk`, when `MACOSX_DEPLOYMENT_TARGET` is unset) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: unused parameter planted in `refusing_factory.cpp`; `just build` (`ZGANDA_GATE=1`) | Failed, exit 101: `error: unused parameter 'unused' [-Werror,-Wunused-parameter]` from Homebrew's clang++ |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: the same plant, `cargo build -p zganda-shim` without and with `--config 'build.warnings="deny"'` | Both passed with `warning: unused parameter`: Cargo's `build.warnings` does not cover a build script's `cargo::warning`, so the gate needs `ZGANDA_GATE` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: a one-line function planted in `refusing_factory.cpp`; `just fmt-check` | Failed, exit 1: `code should be clang-formatted [-Wclang-format-violations]` (clang-format 23.1.5, ECM 6.32.0's style) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: plants removed; `just build fmt-check`, `just test doc` | Passed; `zganda-shim tests::the_factory_installs_on_a_fresh_engine` passed (15 of 15) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: `just lint` | Failed on two findings, each awaiting the developer: `multiple_crate_versions` for `syn` 2.0.119 and 3.0.10, and `multiple_unsafe_ops_per_block` on the `unsafe` block cxx generates for `install_refusing_factory` (`Pin::into_inner_unchecked` and the call) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: `just deny` | Licences: MIT, Apache-2.0, Unicode-3.0 and Zlib added (developer's instruction); bans and sources ok. Advisories failed: RUSTSEC-2026-0649 and RUSTSEC-2026-0650 on `serde_json` 1.0.154 (from `cxx-qt-build`), fixed in 1.0.157, published 2026-12-07 03:08 UTC and held back by the three-day cooling-off until 2026-12-10 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: `cargo update -p serde_json --precise 1.0.157` | Refused: `version 1.0.157 is too new (published 20 hours ago, minimum age 3 days)`, with the hint `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`; with that variable on the one command, `Updating serde_json v1.0.154 -> v1.0.157` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8: `otool -l` `LC_BUILD_VERSION` of Homebrew's Qt 6.12.1 and of the shim's objects | QtCore minos 14.4, QtNetwork 14.4, QtQml 26.0; with `MACOSX_DEPLOYMENT_TARGET=26.0`, `refusing_factory.o`, `lib.cxx.o` and `lib.cxxqt.o` minos 26.0 in debug and release (27.0 before) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8, after the developer's four decisions: `just build lint test doc deny fmt-check reuse`, then `just build-release` | All passed. `deny`: advisories, bans, licences and sources ok, no advisory ignored; 15 of 15 tests |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8 fix: `QMAKE` unset, `PATH` holding a temporary `qmake6` (a link to Homebrew's `qmake`) and no plain `qmake`; `ZGANDA_GATE=1 cargo build --locked -vv -p zganda-shim` | Passed, 0 compiler warnings; the same `-isystem` directories (`/opt/homebrew/include`, `include/Qt{Core,Network,Qml}`, the three frameworks' `Headers`) and `-iframework /opt/homebrew/lib` as with `qmake`: `build.rs` now chooses as CXX-Qt does (`QMAKE`, else the first usable of `qmake6`, `qmake-qt5`, `qmake`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 8 fix: `just build lint test fmt-check deny` | All passed; 15 of 15 tests |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9, RED: `just test-slow` with `crates/shell/tests/slow.rs` and no binaries | Failed to build, exit 101: `can't find bin zganda`, `zganda-test-qml`, `zganda-test-startup` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `ZGANDA_GATE=1 cargo build … --config build.warnings="deny"` of `zganda-shell` (`just test-slow`) | Failed: `qmlcache_loader.cpp:26:39: error: passing no argument for the '...' parameter of a variadic macro is a C++20 extension [-Werror,-Wvariadic-macro-arguments-omitted]`, on `Q_GLOBAL_STATIC(Registry, unitRegistry)` in the file qmlcachegen writes for `org.zganda.shell` (CXX-Qt compiles it with `-std=c++17` and the shell's `-Wpedantic`); the only C++ warning in the crate's build |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `cargo build --config build.warnings="deny"` of the shell's binaries, without `ZGANDA_GATE` | Failed: `warning: linker stderr: ld: duplicate -rpath '/opt/homebrew/lib' ignored` (`linker_messages`, on by default) for every binary: CXX-Qt's `cargo_link_libraries` runs twice for a crate with a QML module and prints `-Wl,-rpath,/opt/homebrew/lib` each time (its build output holds the line twice) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `cargo clippy --workspace --all-targets` | Three findings on generated code, none on ours: `unnecessary_box_returns` on cxx's `__new_rs_ZgandaShell_0 -> Box<Shell>` (and `ZgandaTestSetup`; CXX-Qt allows it on its own `new_rs_…` but not on cxx's wrapper); `missing_safety_doc` on the three `unsafe fn` declarations (`make_unique`, `setupLocalizedContext`, `quick_test_main_with_setup`) although the expanded `#[doc]` holds a `# Safety` section; `dead_code_pub_in_binary` on every public item in the `lib test` target, which `--all-targets` checks even with `[lib] test = false` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `unreachable_pub` with the bridges in private modules | Fired on every item of the three bridges: cxx and CXX-Qt make each `pub` whatever is written (`pub(crate)` tried). Public modules instead: then `missing_docs` and `missing_debug_implementations` on our own declarations, met with doc comments and a `Debug` that writes the opaque type's name |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `zganda` with `setImportPathList` of `qrc:/qt/qml` and the two directories only | Refused to load: `module "QtQuick.Controls.IndirectBasic" is not installed`; Qt Quick Controls' plugin keeps that module under `qrc:/qt-project.org/imports`, which is in Qt's default list. Loaded once that path was added |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `cargo nextest run --profile slow` outside the gate (the gate fails as above) | 10 of 10 passed: `the_window_shows_both_answers` 0.33 s, `the_engine_has_no_network` 2.02 s, `refuses_to_start_without_breeze` 0.09 s (`found QStyle "fusion", Qt Quick style "org.kde.desktop"`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9 plant: `install_refusing_factory` call removed from `set_up_engine`; slow group | `the_engine_has_no_network` failed on both tries: `the engine connected`; the other two passed. Restored |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `otool -L` on release `zganda` and on the 35 images it loads from the prefix (`lsof` on the running process, offscreen) | One C++ library across all: `/usr/lib/libc++.1.dylib` (36 references); `libomp` from Homebrew's LLVM in 17 (Kirigami's); Breeze's `styles/breeze6.so` and `kf6/kirigami/platform/org.kde.desktop.so` loaded |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: release `zganda` on the cocoa platform, light mode (`AppleInterfaceStyle` unset), window captured by its window number | Breeze in force: light Breeze colours, Kirigami page header "Placeholder", Breeze button "Ask", labels "Service answered -1" and "Helper read -1 bytes" before any press. No menu strip in the window, and the system menu bar seemed to show only the application menu "zganda", so this row first said the "File" menu with "Quit" was drawn nowhere; that was wrong (the checkpoint's reading, below). The press itself is covered by `tst_window.qml` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: release `zganda -qmljsdebugger=port:3768`, with Qt Quick Test linked into every binary of the crate | Debugger ENABLED: `QML Debugger: Waiting for connection on port 3768...`, listening on `*:3768`. QtQuickTest calls `QQmlDebuggingEnabler::enableDebugging` (`nm -m`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: the same, with Qt Quick Test linked into `zganda-test-qml` alone (`rustc-link-arg-bin`) | Refused: `QML Debugger: Ignoring "-qmljsdebugger=port:3768". Debugging has not been enabled.`; no listener on 3768 (`lsof`, `nc -z` refused) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9 throwaway (not kept): `ZgandaShell` made with `make_unique` in a unit test, no application object | Created, properties read (`-1`, `-1`), `press()` called, a property set and read back (7), object dropped: no crash. The runtime did not start (no `zganda-render` beside the test), so a queued view model was not tried; without an event loop it could not be delivered |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `qmllint --max-warnings 0 -I <prefix>/lib/qml -I target/cxxqt/qml_modules` over `Main.qml` and both tests | Passed, exit 0: Kirigami, `org.kde.ki18n` (`KI18n.i18n`, from the installed `KF6I18nQml.qmltypes`) and `org.zganda.shell` resolved; no list model, so the spike's list-model finding is left to stage 6 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9 plants: `text: i18n("Ask")`; then a `// qmllint disable unqualified` line; then `width:   480` with `just fmt-check` | First: exit 255, `Unqualified access [unqualified]` at `Main.qml:44:23`. Second: exit 0 (Task 12's `suppressions` is the check). Third: `fmt-check` exit 1 with qmlformat's diff. All restored; both pass |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: shell `build.rs` with `ZGANDA_QT_VERSION=6.12.0`; with the prefix an empty directory; with the stamp's `ninja=` changed; with the pin copy changed | Each refused, the last three naming `just kde`: "this host's Qt is 6.12.1 (/opt/homebrew/bin/qmake6), but mise.toml pins Qt 6.12.0"; "… is missing or unstamped"; "… stamped on another host or toolchain (this host now has: ninja=1.13.2)"; "kde/pins.toml differs from the copy …" |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9, after the developer's decisions: `-std=c++20`, `linker_messages`, `unnecessary_box_returns` and `missing_safety_doc` off, shell `[lib] test = false`; `just build` and `just lint` still with `--all-targets` | Failed, exit 101: `zganda-shell (lib test) generated 13 warnings` (`dead_code` on `StartupPaths`, `run`, `run_quick_tests` and the bridge declarations): `--all-targets` builds the library's test harness despite `test = false`. With the targets spelled out, `--benches` built the same harness until `bench = false` was added too |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: `just build`, `build-release`, `lint`, `test`, `test-slow`, `doc`, `deny`, `fmt-check`, `scripts`, `reuse`, the shell's files staged | All passed, exit 0; fast group 15 of 15, slow group 10 of 10; no C++ warning under `ZGANDA_GATE=1` with `-std=c++20` (the `qmlcache_loader.cpp` error above is gone) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10 RED: `just test-slow` with `panic_aborts_in_each_place` added and no `zganda-test-abort` | Failed, exit 101: `environment variable CARGO_BIN_EXE_zganda-test-abort not defined at compile time` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: `zganda-test-abort invokable`, `queued`, `thread`, `from-cpp`, built with the workspace's profiles (`panic = "abort"`); `just test-slow` | Each died of `SIGABRT` (shell status 134) after the panic hook printed its message; `panic_aborts_in_each_place` passed, slow group 11 of 11 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10 plant: the same test with `--config 'profile.dev.panic="unwind"'`, in a scratch target directory | Failed, as it should: `thread` survived, exit 3 (`the thread ended (panicked)`). `invokable`, `queued` and `from-cpp` still aborted, each through cxx 1.0.205's guard: `panic in ffi function zganda_shell::abort::qobject::ZgandaAbortProbe::panic_now` (likewise `…cxxQtThreadQueue::func`, `zganda_shim::ffi::call_rust::function`), `aborting`. Spec §9.6 reproduced. The probe was then in `zganda-shell`; it has moved to `zganda-test-abort` since |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: `just lint` with the deliberate panics written `std::panic::panic_any(…)` | Failed: `clippy::panic` fires on `panic_any` too ("should not be present in production code"), four places. Tried in their place: `None::<()>.expect(…)` fires `unnecessary_literal_unwrap`; `black_box(u32::MAX) + 1` fires `arithmetic_side_effects`; `std::panic::resume_unwind(…)` fires nothing but skips the panic hook. Left to the developer, who moved the program to `zganda-test-abort` with its own lint table (Decisions) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: Clippy on the code CXX-Qt and cxx generate for the two new bridges (a `#[qobject]` with a property, `Threading` and two invokables; an `extern "C++"` function taking `fn()`) | No finding beyond those of Task 9's row above; `dead_code_pub_in_binary` on `call_rust` in the shim's `lib test` target until a unit test called it |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: start of `target/release/zganda` (Kirigami, Breeze, desktop style; Kirigami's QML not compiled ahead of time) to its first frame, 5 runs, warm file cache (no `purge` without `sudo`). Method: a throwaway Python launcher reads Qt's own log, `QT_LOGGING_RULES=qt.scenegraph.time.renderloop=true` with `QT_MESSAGE_PATTERN=%{time boot}`, and subtracts its `CLOCK_MONOTONIC_RAW` reading just before spawning (Qt's boot clock is that clock: the line arrived 0.1 to 1.0 ms after its stamp). Nothing added to the program | First frame rendered (render thread): 237, 259, 257, 270, 258 ms, median 258 ms; first frame prepared on the GUI thread: median 268 ms. Error: the stamp's 1 ms resolution and the launcher's fork and exec, a few ms; not a cold start from disk |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: resident memory of the same runs, `ps -o rss` 2 s and 5 s after the first frame; one run also read with `footprint -p` | RSS 134.7 to 134.9 MiB, median 134.8 MiB, unchanged at 5 s; RSS counts the resident pages of shared Qt, KDE and Metal frameworks. `footprint`: `phys_footprint` 51 MB, peak 358 MB (graphics memory included) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: what `overflow-checks` costs in the release build: a throwaway benchmark (not committed) of three loops, built `--release` with `panic = "abort"` and the checks on, then off (`CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS`), 5 runs each | Medians, on/off: Collatz steps below 3 000 000 (`u64`, data-dependent) 414.5/293.8 ms, +41%; sum of products over two 1 000 000-element `u32` slices, 300 rounds, 79.3/25.2 ms, x3.1 (the check stops vectorisation); `i64` index mixing, 300 000 000 rounds, 798.1/734.5 ms, +8.7%. Worst cases: the program's work is not arithmetic-bound. Not a stop; stage 67 owns the profile |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: cold start and memory on Linux under the offscreen platform (spec §22) | Not run: `zganda-linux` has no KDE prefix or build yet; owed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: `zganda-test-abort` in its own crate, `panic!` in each place, the lint table without `clippy::panic`; `cargo clippy` with `build.warnings="deny"`; `cargo nextest run -p zganda-test-abort --profile slow` | Clippy clean; `panic_aborts_in_each_place` passed; each mode exit 134 (SIGABRT) by hand |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10 plant: `#![forbid(unsafe_code)]` at the head of `crates/test-abort/src/lib.rs`; `cargo check` | Failed: seven errors in CXX-Qt's generated code (`declaration of an unsafe function` twice, `usage of an unsafe block`, the unsafe `export_name` attribute three times); removed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: clean `just build-release` (`target/release` removed first), before and after the release profile of the developer's decision (`overflow-checks = false`, `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `debug = false`, `strip = "symbols"`) | Before 26 s (Cargo 25.15 s), after 30 s (Cargo 29.32 s), both exit 0. `zganda` 2 549 648 to 1 590 096 bytes; `zganda-test-abort` 2 398 416 to 1 513 936. The release `zganda-test-abort` still dies of SIGABRT in all four modes |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: start to first frame and RSS of the release `zganda` on the new profile, as above, 5 runs | First frame rendered: median 268.5 ms (258.9 to 394.0; the first run after the build was the slow one); RSS median 134.9 MiB. Within the spread of the old profile's runs |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: `just reuse` with `crates/test-abort/` untracked, then with its files staged | Untracked: failed, exit 1, on `crates/test-abort/.qmlls.ini` (CXX-Qt's build writes it beside every QML module), although `.gitignore` covers it: reuse does not apply the ignore inside a directory git has not seen. Staged: compliant |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10: `just build`, `build-release`, `lint`, `test`, `test-slow`, `doc`, `deny`, `fmt-check`, `reuse`, `scripts`, the files staged | All passed, exit 0; fast group 16 of 16, slow group 11 of 11 (`zganda-test-abort::slow tests::panic_aborts_in_each_place` among them) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10 fix plant: `from-cpp` made to call `std::process::abort()` instead of the shim, with the test requiring each mode's own panic message beside `SIGABRT` | Failed, as it should: `from-cpp: signal: 6 (SIGABRT), panic message missing`; reverted, passes |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10 fix plant: the probe's QML importing `org.zganda.missing` | The program ended at once, exit 4 in 0.1 s (`module "org.zganda.missing" is not installed`, then `the probe's QML did not load`); the test failed in 0.18 s naming `invokable`, exit 4, instead of waiting for the slow group's 10-minute limit. `objectCreationFailed` came before `loadData` returned. Reverted, passes |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 10 fix round 1: `just build`, `lint`, `test`, `test-slow`, `doc`, `deny`, `fmt-check`, `reuse`, `build-release`, with `build-support/qmake.rs` included by the three build scripts | All passed, exit 0; fast group 16 of 16, slow group 11 of 11 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: a clone on the machine's own disk (`git clone` of the Mac's checkout into `~/zganda`), then `mise config ls`, `mise install`, `just setup` | mise read the clone's `mise.toml` alone (the ceiling is not on the clone's path, and the machine has no global configuration); 15 tools present; 11 packages installed |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `just kde` in the clone (empty `build/kde-linux`, tarballs fetched) | Exit 0 in 4 min 28 s wall, 38 min 57 s user |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `just build`, from an empty `target/` | Failed, exit 101: `zganda-test-abort` (program and test) would not link: `undefined reference to cxx_qt_init_crate_zganda_shim` (and `…_cxx_qt_lib`, `…_cxx_qt`, `…_crate_zganda_test_abort`, `…_qml_module_org_zganda_test_abort`) from `/usr/bin/aarch64-linux-gnu-ld.bfd`. CXX-Qt's `QtPlatformLinker` (`qt-build-utils/src/platform.rs` at the pinned rev) had warned `Neither mold, lld, nor gold linkers were found. Linking with GNU ld.bfd will likely fail.`: it passes `-fuse-ld=lld` (else gold, else mold) when `ld` is bfd. No C++ warning under GCC with `-Werror`: Qt's and KDE's headers as `-isystem` hold |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `sudo apt-get install lld` (Ubuntu LLD 21.1.8), `target/` removed, `just build` | Passed, exit 0, 31 s wall (Cargo 31.07 s), every program linked by `lld` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `just build-release`, `lint` | Both passed, exit 0 (32 s, 23 s). The release `zganda` links with `quicktest.rs` in its library: `quick_test_main_with_setup` is not in its dynamic symbols and `libQt6QuickTest` is not `NEEDED`; only `zganda-test-qml` needs it. `qmllint` passed against the Linux prefix |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `just test` | Failed, exit 104: nextest's listing of `zganda-shell::bin/zganda` exited 127, `libQt6Qml.so.6: cannot open shared object file`. The installer's Qt lives in `~/Qt/6.12.1/gcc_arm64/lib`, outside the loader's path; the binaries' run path named only the KDE prefix, and CXX-Qt sets none for Qt |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11 fix: `build-support/qmake.rs` gains `qt_run_path` (`-Wl,-rpath,<QT_INSTALL_LIBS>` on Linux only), called by the shim's, the shell's and the abort program's build scripts; `readelf -d` on the release programs | `zganda`, `zganda-test-qml`, `zganda-test-startup`: `RUNPATH` `<clone>/build/kde-linux/prefix/lib:/home/admin/Qt/6.12.1/gcc_arm64/lib`; `zganda-test-abort`: Qt's alone; `zganda-cli` and `zganda-render` need only `libgcc_s` and `libc` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `just reuse` | Failed, exit 1: `NoEncodingModuleError`: reuse's `python-magic` found no `libmagic`. Passed once `libmagic1t64` was installed (110 of 110 files). On the Mac the library is Homebrew's `libmagic`, there as a dependency of another formula and not in the `Brewfile` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `just build`, `build-release`, `lint`, `test`, `test-slow`, `doc`, `deny`, `fmt-check`, `scripts`, `reuse` with the fix; `lld` and `libmagic1t64` added to `kde/linux-packages.txt` | All passed, exit 0; fast group 16 of 16 (the shim's two tests among them), slow group 11 of 11 in 2.0 s, each window test on the `offscreen` platform (`the_window_shows_both_answers` 0.15 s, `the_engine_has_no_network` 2.02 s, `refuses_to_start_without_breeze` 0.03 s). Spec §22: CXX-Qt (rev 2e0365c0) builds and runs on Linux arm64 with GCC 15.2.0 and `lld` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: the release `zganda` under `gdb`, `offscreen`, a breakpoint printing and continuing on each function its declarations reach, for 8 s | Called: `KIconTheme::initTheme` 1, `KColorSchemeManager::instance` 2 (ours and one inside KDE), `KLocalizedString::setApplicationDomain` 1, `KLocalization::Internal::createLocalizedContext` 1 (what the inline `KLocalization::setupLocalizedContext` calls), `QApplication::QApplication` 1, `QApplication::setStyle(QString)` 1, `QQuickStyle::setStyle` 1, `QApplication::style` 134 (Breeze's and the desktop style's calls too), `QStyle::name` 2, `QQmlApplicationEngine::load` 1. `QCoreApplication::exit` not called: only on a failed load. `quick_test_main_with_setup` is called by `zganda-test-qml` in the slow group |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: release `zganda -qmljsdebugger=port:3768`, `offscreen` | Refused: `QML Debugger: Ignoring "-qmljsdebugger=port:3768". Debugging has not been enabled.`; no listener on 3768 (`ss -ltn`) |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: `zganda-test-abort invokable`, `queued`, `thread`, `from-cpp`, debug and release builds, `offscreen` | Each of the eight died of `SIGABRT` (shell status 134) after the panic hook printed its own message (`a panic in an invokable called from QML`, `… in a closure queued to the GUI thread`, `… on a thread Rust spawned`, `… in Rust called from the shim's C++`); as on the Mac |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: start of the release `zganda` to its first frame and its memory under the `offscreen` platform, 5 runs, warm cache; Task 10's method, with `CLOCK_MONOTONIC` (Qt's `%{time boot}` on Linux: the line arrived 0.3 to 1.1 ms after its stamp). Recorded as offscreen: Qt Quick's `software` backend and render loop, no GPU, nothing shown | First frame (`Frame rendered with 'software' renderloop`): 79.5, 102.1, 78.4, 69.2, 86.2 ms, median 79.5 ms. `VmRSS` 2 s and 5 s after it: 76.8 to 78.4 MiB, median 78.2 MiB, unchanged. Three more runs each after `echo 3 > /proc/sys/vm/drop_caches`: 78.7, 100.8, 76.4 ms, so not a cold start either (the Mac's cache stands behind the machine's disk). Not comparable with the Mac's 258 ms on the cocoa platform with Metal |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 11: the shared objects the running `zganda` maps (`/proc/<pid>/maps`, `offscreen`), and their `NEEDED` entries | 103 objects; one C++ library, `libstdc++.so.6.0.35`; `libgomp` for `libKirigami`; Breeze's `styles/breeze6.so` and `kf6/kirigami/platform/org.kde.desktop.so` loaded. `libX11` and `libxcb` loaded through Qt's own `libQt6Gui` and `platforms/libqoffscreen.so` (and the system `libGLX`); none through a KDE library |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 11 fix: `just build`, `lint`, `test`, `test-slow`, `fmt-check`, `reuse` on the Mac with `qt_run_path` | All passed, exit 0; fast group 16 of 16, slow group 11 of 11 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12: `just suppressions no-cpp versions mirror secrets workflows` before the recipes existed | Each: `error: justfile does not contain recipe` (RED) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: `#[expect(dead_code, reason = "x")]` appended to `crates/domain/src/lib.rs`; `just suppressions` | FAIL, exit 1: `crates/domain/src/lib.rs:55: suppression: #[expect(dead_code, reason = "x")]`. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plants: `// qmllint disable` in `Main.qml`; `// oxlint-disable-next-line` and `// @ts-ignore` in `tools/lib.ts`; `#![cfg_attr(test, allow(dead_code))]` in `domain`; one at a time | Each FAIL, exit 1, naming the file, line and text (`crates/shell/qml/Main.qml:61`, `tools/lib.ts:108` twice, `crates/domain/src/lib.rs:54`). Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: a scratch file with all 17 forms of the Global Constraints list, one per line (intent-to-add) | 17 findings, one per line (patterns are case-insensitive). Removed. The script's own text and the tracked Markdown never match: `just suppressions` on the clean tree exits 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: an empty untracked `.betterleaksignore` at the root; `just suppressions` | FAIL, exit 1: `.betterleaksignore: a file a tool reads to pass over findings`. Removed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: `crates/shell/src/x.cpp` (intent-to-add); `just no-cpp` | FAIL, exit 1: `crates/shell/src/x.cpp: C or C++ outside crates/shim/`. Removed; the shim's own `.cpp` and `.h` pass |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plants for `versions` and `mirror`, with a temporary `.github/workflows/ci.yml` and `slow.yml` (intent-to-add, removed; Task 13 repeats these against the real workflows): Qt 6.12.0 and MISE_VERSION 2026.12.2 in one; `deny` run in `gate`; `test` missing from `gate`; a recipe `planted` in `ci` | `versions`: `slow.yml: Qt 6.12.0, but mise.toml pins 6.12.1` and `slow.yml: MISE_VERSION 2026.12.2, but ci.yml has 2026.12.3`. `mirror`: `` ci runs `test`, but no step of gate does ``; `` `just deny` is a step of gate, not checks ``; `` ci runs `planted`, which belongs to no job here ``. All exit 1; the consistent files exit 0. With no workflow: `versions` refuses (`no workflow is tracked`), `mirror` refuses (`there is no such workflow`), exit 1 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: a commit with a fabricated AWS-style key on the local branch `throwaway-secret-plant` (signed, never pushed); `just secrets` on it, then the branch deleted | Clean branch: `no leaks found`. Planted: exit 1, `aws-access-token`, `planted-secret.txt`, the key shown as `REDACTED`, plus `aws-secret-access-key`. After `git switch stage-00-build-and-gate` and `git branch -D`: `git branch` lists `main` and this branch only; `just secrets` exits 0. Betterleaks 1.10.1 has no `--no-allow-signatures`; its flag is `--ignore-gitleaks-allow`, used instead |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: a temporary workflow with `permissions: write-all` and `actions/checkout@v4`; actionlint, zizmor and pinact run singly (a fake `github_pat_` value, never a real token) | `actionlint` passes on `ubuntu-24.04` and rejects `ubuntu-26.04` as an unknown label (the runner-label file is Task 13's). zizmor `--offline`: exit 14, `excessive-permissions` and `unpinned-uses`. pinact: names `plant.yml:8 uses: actions/checkout@v4`, exit 3 (a fake token gets a 401 from the API; a real token is Task 13's). `_github-token` accepts `github_pat_` and `ghs_`, and refuses empty, `gho_`, `ghp_` and other values without printing them. pinact 5.0.2 has `--verify-comment`, not `--verify`. Not run to completion with no workflows: actionlint says `no project was found` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 plant: a recipe that appends to `.gitignore`, as the only dependency of `ci` (a copy of the justfile, so the real `ci` stays untouched) | FAIL, exit 1: `the worktree changed:` and ` M .gitignore` among the status lines. `.gitignore` restored. The real `just ci` stops at `workflows` (no GITHUB_TOKEN here, and no workflows yet) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12: `just suppressions no-cpp secrets reuse scripts fmt-check` | All passed, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 fix round 1: planted each of the three Markdown-scanned forms (REUSE's ignore-block start and end, in upper and lower case, and the two allow comments) in `docs/PLATFORMS.md`; `just suppressions` | Each FAIL, exit 1, `docs/PLATFORMS.md:106: suppression: ...`. A quoted `// qmllint disable` and `#[allow(x)]` in the same file: no finding (Markdown is scanned for these three forms only). Reverted. The plan, and `research/stage-00/repo-ci.md` (which held a real REUSE ignore block and two literal allow comments), now paraphrase them |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 fix round 1: `// qmllint  disable` (two spaces) and `// qmllint<TAB>disable` in `Main.qml`; a multi-line `#[cfg_attr(\n    test,\n    allow(dead_code)\n)]` in `crates/domain/src/lib.rs` | Each FAIL, exit 1: `Main.qml:61` both; `lib.rs:57: suppression: allow(dead_code)`. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 fix round 1: `X.C` (upper case) outside the shim; a file `tools/a:b.txt` holding `// @ts-ignore`; temporary workflows with no Qt step and no MISE_VERSION | `no-cpp` names `crates/shell/src/X.C`; the colon-named file is reported whole, `tools/a:b.txt:1`; `versions` refuses: `no workflow writes a Qt version`. All removed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 fix round 1: `just suppressions no-cpp scripts fmt-check reuse` | All passed, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 12 fix round 2: `just suppressions no-cpp` on the clean worktree, right after committing the log row without the literal forms | Passed, exit 0 (the previous HEAD failed on that row) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 RED: `ci.yml` with `actions/checkout@v7.0.1` and no `required` job, the gate as a call of a reusable `gate.yml`; actionlint, zizmor `--offline`, pinact `--no-api`, `just mirror`, `just versions` | actionlint: `ubuntu-26.04-arm` an unknown label, exit 1. zizmor: `unpinned-uses` (high) and `self-repository` on each `./.github/workflows/gate.yml` call, exit 14. pinact: `ci.yml:41 ... action can't be pinned`, exit 2. `mirror`: the six gate recipes have no step of `gate` (the job only calls the workflow), exit 1. `versions`: `gate.yml: Qt ${{ env.ZGANDA_QT_VERSION }}, but mise.toml pins 6.12.1`, exit 1 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13: the reusable workflow called as `$/.github/workflows/gate.yml`, the form zizmor 1.33.1 asks for | zizmor: no findings. actionlint 1.7.12: `reusable workflow call "$/.github/workflows/gate.yml" ... is not following the format "owner/repo/path/to/workflow.yml@ref" nor "./path/to/workflow.yml"`, exit 1. Neither form passes both without an ignore, so the gate is written in `ci.yml` and `probe.yml` (the brief's alternative) and `mirror` checks both |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 GREEN: `ci.yml`, `probe.yml`, `slow.yml`, `.github/actionlint.yaml` (the label `ubuntu-26.04-arm`); actionlint; zizmor `--offline --persona=auditor --no-config --no-ignores --strict-collection`; pinact `--check --no-api`; `just reuse fmt-check suppressions versions mirror no-cpp scripts` | All passed, exit 0. `just workflows` stops at `_github-token` (no token here); zizmor's online audits and pinact's `--verify-comment` are owed to the first CI run. Each pinned tag was read from GitHub's API (`git/ref/tags/<tag>`) and names the commit the workflows pin |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 plants for `versions`: Qt `"6.12.0"` written in `ci.yml`; Qt `"6.12.1"` written there (control); MISE_VERSION 2026.12.2 in `slow.yml` | `ci.yml: Qt 6.12.0, but mise.toml pins 6.12.1`, exit 1; the control exits 0; `slow.yml: MISE_VERSION 2026.12.2, but .github/workflows/ci.yml has 2026.12.3`, exit 1. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 plants for `mirror`: `doctor` added to `ci`; the `just deny` step removed; `just doc` moved from `gate` to `checks`; the `required` job removed; `required` needing only `checks`; `just lint` removed from `probe.yml`'s `gate` | Each exit 1: `` ci runs `doctor`, which belongs to no job here ``; `` ci runs `deny`, but no step of checks does ``; `` `just doc` is a step of checks, not gate ``; `` there is no `required` job ``; `` `required` does not need gate ``; `` probe.yml: ci runs `lint`, but no step of gate does ``. Reverted; the files compared equal to their copies |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 plant for `workflows`: `permissions: write-all` at the top of `ci.yml` and `actions/checkout@v7.0.1` | actionlint passes; zizmor `--offline`: `excessive-permissions` and `unpinned-uses`, both high; pinact `--no-api`: `ci.yml:42 ... action can't be pinned`. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 fix round 1 plants for `versions`: a job-level `env:` with `ZGANDA_QT_VERSION: 6.11.0` on `ci.yml`'s `gate`; `probe.yml`'s Qt step moved above its mise step | Each exit 1: `ci.yml: writes ZGANDA_QT_VERSION, which beats mise.toml's`; `probe.yml: job gate reads Qt's version before mise exports it`. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 fix round 1 plants for `mirror`: `if: always()` removed from `required`; `slow.yml`'s `just test-slow` step replaced by `just --list` | Each exit 1: `` `required` does not run `if: always()` ``; `` slow.yml: no step runs `just test-slow` ``. Reverted; the files compared equal to their copies |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 fix round 1: mise-action `cache: false` in every workflow (input `cache`, default `"true"`, read at the pinned commit); `just reuse fmt-check suppressions versions mirror no-cpp scripts`, actionlint, zizmor `--offline` | All passed, exit 0; zizmor: no findings |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14 plant, RED: a scratch `renovate.json` with an unknown option `notAnOption` and `matchManagers: ["github-action"]`, run through the `checks` step's commands in OrbStack's `docker` (image `ghcr.io/renovatebot/renovate:45.15.3@sha256:f4c70585…`, arm64) | `renovate-config-validator --strict`: exit 1, `Invalid configuration option: notAnOption` and `Invalid packageRules[0].matchManagers: … github-action`; `check-managers.js`: exit 1, `matchManagers names no manager: github-action`. The plant lived in the scratchpad and is gone |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14 GREEN: the real `renovate.json`; the whole `checks` step script run on the host | validator: `Config validated successfully`; `check-managers.js renovate.json`: exit 0; `bad-manager.json`: exit 1, `names no manager: github-action`; `bad-custom-manager.json`: exit 1, `names no manager: custom.regx`. `check-managers.js` needed `.github/renovate/package.json` (`"type": "commonjs"`): the root `package.json` says `module`, under which its `require` fails (seen, exit 1) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14: `renovate --platform=local --dry-run=extract` in the pinned image, `renovate.json` as its config file, over a committed copy of the tree | 31 distinct KDE deps found in `kde/pins.toml` (`gitlab-tags`, registry `https://invent.kde.org/`, `extractVersion ^v(?<version>.+)$`), `qt/qtbase` 6.12.1 from `mise.toml` (`github-tags`; lookup skipped here, no token), `jdx/mise` in each workflow. No error. Whether Qt's tags exist on `qt/qtbase` is owed to the first run |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14: `renovate.yml` first written with the `workflow_run` trigger on `ci`; zizmor 1.33.1 `--offline --persona=auditor --no-config --no-ignores --strict-collection` | `dangerous-triggers` (high) on `workflow_run`, as the brief foresaw; the trigger is dropped (daily schedule, push to main, dashboard edits and dispatch remain). `stall.yml` also drew `undocumented-permissions` and `concurrency-limits`; fixed with a comment per permission and a workflow `concurrency` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14 GREEN: `just reuse suppressions versions mirror no-cpp scripts fmt-check`; actionlint; zizmor as above; `pinact run --check --verify-comment` | all pass, no findings (`renovatebot/github-action` at `6ade2f45…` is v48.0.1, read from the tag with `gh api`). The stall steps' jq queries ran on a mock list of five pull requests: open-too-long named #1, red-or-pending #2 and #3, waiting-for-a-week #3, and the human and fresh ones none; the flake `awk` named only the job that had both outcomes |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14 fix round 1: `renovate --platform=local --dry-run=lookup` (GitHub token passed, not printed) in the pinned image, CXX-Qt rule with `matchDepNames` | the three crates in all three manifests (9 entries) share the one branch `renovate/cxx-qt` and group name `CXX-Qt`, one digest `9d542a1b…`. With `matchPackageNames` they would not group: for a cargo git `rev` the package name is the repository URL |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14 fix round 1: the Plasma rule's `allowedVersions` `!/^\\d+\\.\\d+\\.(8|9)\\d$/` against the 100 newest tags of `plasma/breeze` on invent.kde.org (read only) | excludes 17 betas (6.7.91, 6.7.90, 6.6.91, 6.6.90, … 6.0.90, 5.27.80, 5.26.90, 5.25.90) and keeps every release (6.8.4 … 6.8.0, 6.7.6 …); no kept tag has patch 80 or more. Frameworks tags carry `-rc1` only (semver prereleases, not proposed); `plasma-wayland-protocols` has none; `kirigami-addons` has `v0.11.90`, below the pin, never proposed: no rule needed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 14 fix round 1: `check-managers.js` as an ES module (`import`, `createRequire` for Renovate's CommonJS module list), `.github/renovate/package.json` deleted; run in the pinned image | validator OK; `renovate.json`: exit 0; `bad-manager.json`: exit 1 `names no manager: github-action`; `bad-custom-manager.json`: exit 1 `names no manager: custom.regx` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 follow-up: mise's tools cached by `actions/cache` restore and save around every mise action step (`ci.yml` `checks` and `gate`, `probe.yml`, `slow.yml`); `just reuse fmt-check suppressions versions mirror no-cpp scripts`; `just workflows` through fish with a fine-grained read-only token | All passed, exit 0. `_github-token`: a fine-grained personal access token. zizmor with its online audits: no findings; `pinact run --check --verify-comment` passed, so every pinned commit matches its tag comment |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 follow-up plant: `probe.yml`'s save step for mise's tools without its `main`-or-schedule condition; `just workflows versions mirror suppressions` | Nothing catches it: all exit 0, zizmor no findings. Recorded under "What is not enforced"; no check written. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 follow-up 2: rustup's and Cargo's homes (mise 2026.12.3's rust backend: `CARGO_HOME`, else `~/.cargo`; `RUSTUP_HOME`, else `~/.rustup`) added to mise's cache entry, without `registry/` and `git/`; the runner image (`ImageOS`, `ImageVersion`) added to its key. Size from the host's install | Toolchain 1.100.1 for aarch64-apple-darwin 1.4 GB, 923 MB of it `share/doc`; `~/.cargo` without `registry/` and `git/` about 19 MB; this repository's mise tools about 540 MB on macOS (CMake 276 MB, Bun 85 MB, nextest 42 MB, zizmor 34 MB, uv 28 MB, the rest under 25 MB each). About 2 GB uncompressed per runner, before any toolchain the image already holds in `~/.rustup` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 follow-up 2: `just reuse fmt-check suppressions versions mirror no-cpp scripts`; `just workflows` through fish with a fine-grained read-only token | All passed, exit 0; zizmor with its online audits: no findings; pinact `--verify-comment` passed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 follow-up 3: `rust` in `mise.toml` with `profile = "minimal"` (the option of mise 2026.12.3's rust backend, read in its source and documentation) and `components = "clippy,rustfmt,rust-src"`; `mise install`; `rustup component list --installed`; `just build lint test` | `mise install` updated rust@1.100.1; installed: cargo, clippy, rust-docs (kept from the earlier default-profile install, nothing deleted), rust-src, rust-std, rustc, rustfmt. `just build lint test` exit 0; nextest 16 passed. A fresh minimal toolchain with these components: about 535 MB on the host (bin 61 MB, lib 472 MB of which rust-src 79 MB), against 1.4 GB with the 923 MB of `share/doc`; the CI cache entry about 1.1 GB uncompressed per runner, in place of about 2 GB |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 13 follow-up 4: Cargo's downloads and `target/` cached in a separate entry by the gate jobs of `ci.yml` and `probe.yml` and the `slow` job, with `CARGO_INCREMENTAL=0`; `du -sh` of the host's build (local figures, not CI); `just reuse fmt-check suppressions versions mirror no-cpp scripts`; `just workflows` through fish with a fine-grained read-only token | Host: `target/` 4.0 GB (`target/debug` 3.8 GB with 154 MB of incremental data, `target/release` 204 MB), `~/.cargo/registry` 115 MB, `~/.cargo/git` 18 MB. All checks exit 0; zizmor with its online audits: no findings; pinact `--verify-comment` passed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16, spec §21 item 1: a fresh clone of the branch at 2e72b8a into `build/fresh-20261208-125541` (origin set to the GitHub address so the fish wrapper passes the read-only token; never fetched), then `mise trust`, `just setup`, `just kde` | `setup`: 11 packages from the frozen lock. `kde`: `KDE prefix is missing; building all`, 18 tarballs fetched, exit 0 in 201 s wall, downloads included; prefix 111 MB |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16: `fish -c 'just ci'` in the fresh clone, `target/` empty | Passed, exit 0 in 96 s wall. `_github-token`: a fine-grained personal access token; zizmor (online audits): no findings; pinact passed; betterleaks: `no leaks found`; `deny`: advisories, bans, licences and sources ok; Cargo `doc` 27.24 s, `build` 23.64 s, `build-release` 27.83 s, `clippy` 5.14 s (after `build`); fast group 16 of 16 in 0.067 s; the worktree check passed, `git status --porcelain` empty |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16: `just test-slow` in the fresh clone after `ci`; then `just build` twice, once after touching `crates/domain/src/lib.rs` (content unchanged) | `test-slow` exit 0 in 7 s wall: binaries 4.15 s, slow group 11 of 11 in 2.010 s. Cached `just build`: Cargo 0.14 s after the touch (nothing recompiled), 0.04 s with nothing changed. Worktree unchanged |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 16: a fresh clone of the branch at 2e72b8a into `~/zganda-fresh` from the Mac's checkout, login shell (`ZGANDA_KDE_DIR=kde-linux` from `/etc/profile.d`); `mise trust && mise install`; `mise exec -- just setup kde` | `mise install` 1 s (all 15 tools already installed). `kde`: `KDE prefix is missing; building all`, 31 tarballs fetched, exit 0 in 261 s wall with `setup`, downloads included; prefix 216 MB |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 16: every dependency of `ci` but `workflows` (no token in the machine; passed on the Mac above), `mise exec -- just reuse secrets suppressions versions mirror no-cpp deny scripts fmt-check doc build build-release lint test`, `target/` empty; then `git status --porcelain` | Passed, exit 0 in 88 s wall. betterleaks: `no leaks found`; `deny` ok on all four; Cargo `doc` 25.35 s, `build` 24.51 s, `build-release` 32.07 s, `clippy` 3.44 s; fast group 16 of 16 in 0.008 s. Worktree empty |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Task 16: `mise exec -- just test-slow` in the fresh clone; then `git status --porcelain` | Exit 0 in 6 s wall: binaries 3.14 s, slow group 11 of 11 in 2.007 s, on the `offscreen` platform. Worktree empty |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16, spec §22 (installer, the host's half): `aqt list-qt mac desktop --arch 6.12.1` and `aqt install-qt mac desktop 6.12.1 clang_64 -m qtshadertools` into a scratch directory, with the release `aqtinstall==3.3.0` and with the pinned commit 4c759852; `qmake -query QT_VERSION`; then deleted | Both list `clang_64` and install: release 34 s, commit 18 s, 1.8 GB each; `6.12.1`; `QtShaderTools.framework` present. With the Linux arm64 row above, the release fetches Qt 6.12.1 for both platforms of the gate; the commit pin is not needed for either, which contradicts the comment above the Qt step in `ci.yml` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16, spec §22 (start-up calls, the host's half): the release `zganda` under `lldb`, `offscreen`, an auto-continuing breakpoint on each function its declarations reach, interrupted after 45 s with the main thread in its event loop | Called: `KIconTheme::initTheme` 1, `KColorSchemeManager::instance` 2, `KLocalizedString::setApplicationDomain` 1, `KLocalization::Internal::createLocalizedContext` 1, `QApplication::QApplication(int&, char**, int)` 1 (its two locations, the complete and the base constructor, one hit each), `QApplication::setStyle(QString const&)` 1 (and `setStyle(QStyle*)` 1, which it calls), `QQuickStyle::setStyle` 1, `QApplication::style` 136, `QStyle::name` 1, `QQmlApplicationEngine::load(QUrl const&)` 1. `QCoreApplication::exit` not called, as on Linux |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant (spec §21, the second half of the `allow` row): `#[allow(dead_code)]` above `PlaceholderKitItem`; `just suppressions`, then `just lint` | `suppressions` failed, exit 1: `crates/kit/src/lib.rs:11: suppression: #[allow(dead_code)]`. `lint` failed, exit 101: `#[allow] attribute found` and `` `allow` attribute without specifying a reason ``. Reverted; `suppressions` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant: `fileFinding` in `tools/lib.ts` written without its spaces; `just fmt-check` | Failed, exit 1: Oxfmt lists `tools/lib.ts`, `Format issues found in above 1 files`. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant: `style_edition   =   "2024"` in `rustfmt.toml`; `just fmt-check` | Failed, exit 1: Oxfmt lists `rustfmt.toml`. Reverted; `fmt-check` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant: the expected value in `zganda-domain`'s first assertion changed from 42 to 43; `just test` | Failed, exit 100: `TRY 1 FAIL`, `TRY 2 FAIL` for `parse_reads_a_number_and_names_what_is_wrong`, `` assertion `left == right` failed ``, left `Ok(PlaceholderCount(42))`, right `Ok(PlaceholderCount(43))`. Reverted; 16 of 16 pass |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant (spec §21, Breeze missing): `check_styles` made to accept either style (`&&` written `\|\|`); the slow group, with a scratch copy of `.config/nextest.toml` whose slow profile ends a test after 10 s instead of 10 min | `refuses_to_start_without_breeze` failed on both tries, `TMT` after 10 s each: with the check broken, `zganda-test-startup` started the window instead of refusing; the other ten passed; exit 100. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant (spec §22, an image in rich text): `test_an_image_item_is_refused` removed from `tst_network.qml`, leaving the rich-text test alone, and `install_refusing_factory` removed from `set_up_engine`; `just test-slow`; then the factory restored with the image test still removed | Without the factory: `the_engine_has_no_network` failed on both tries, `the engine connected`, exit 100: the image named inside rich text is fetched. With the factory: passed, exit 0, so the factory stops it. Both restored; 11 of 11 pass |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 16 plant: `permissions: write-all` at the top of `ci.yml` and the first `actions/checkout` referenced as `@v7.0.1`; `fish -c 'just workflows'` (the read-only token, not printed); then the tag alone, through `pinact run --check --verify-comment` | `workflows` failed, exit 14, at zizmor: `excessive-permissions` (`ci.yml:19`) and `unpinned-uses` (`ci.yml:42`), both high. pinact on the tag alone: exit 1, proposing the commit with its `# v7.0.1` comment. Reverted; `just workflows` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Checkpoint rework: `cargo clippy` over the workspace (the `lint` recipe's targets) with the checkpoint's lints on, before any fix | 41 findings, all in code of ours but one: `unused_results` 22 (18 in the three build scripts' `cc` and `CxxQtBuilder::build` calls, one each in the runtime, the shell, the shim's test and the shell's slow test), `shadow_reuse` 11, `default_numeric_fallback` 8. `let_underscore_untyped`, `else_if_without_else`, `shadow_same`, `panic_in_result_fn` and `integer_division` found nothing |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | The findings fixed (renamed rebindings, typed literals, written discards; the build scripts collect their C++ flags first and add them in one loop), then Clippy again | One finding left: `shadow_reuse` at `crates/shim/src/lib.rs:38:22`, `function` shadowed, the previous binding at the same span: cxx's bridge macro writes `let function = FatFunction { …, ptr: function as … }` for a `fn` argument (`cxxbridge-macro` 1.0.205, `expand.rs` line 1023). Discarding CXX-Qt's `Interface` as `let _: Interface` raised `let_underscore_drop`; written `drop(builder.build())` instead |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: one function in `zganda-domain` breaking each lint the checkpoint turned on; `cargo clippy -p zganda-domain` | Each fired: `let_underscore_untyped` (`let _ = text.len()`), `shadow_reuse` (`let text = text.trim()`), `shadow_same` (`let divisor = divisor`), `unused_results` (`words.len();`), `default_numeric_fallback` (`vec![1]`), `integer_division` (`divisor / 2`), `else_if_without_else`, `panic_in_result_fn` (`assert!` in a function returning `Result`). Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just lint` with `shadow_reuse` held off for the developer and every other lint of the checkpoint on | Passed, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `tools/planted.d.ts` declaring `planted: NoSuchType`; `bunx --bun oxlint --type-aware --type-check --deny-warnings tools/` with `skipLibCheck` `false`, then `true` | With `false`: `TS2304 Cannot find name 'NoSuchType'`. With `true`: no output, exit 0, the declaration file unread. Deleted; `just scripts` exit 0 with `false` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- which node` with `PATH=/opt/homebrew/opt/mise/bin:/usr/bin:/bin`, before and after `disable_tools = ["node"]`; the same after with mise 2026.12.3 (its release binary, checksum verified, in a scratch directory) | Before: the global Node 26.12.0 (from `~/mise.toml`). After: nothing, exit 1, on 2026.12.4 and 2026.12.3; `mise settings disable_tools` lists `["node"]` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same in the host's own shell, whose profile puts mise's shims directory on `PATH`; `mise exec -- node --version`; `just setup scripts` | `which` finds the shim `~/.local/share/mise/shims/node`, which refuses to run (`node is not a valid shim`). `just scripts` failed on it, exit 1: `bunx oxlint` ran Oxlint's `#!/usr/bin/env node` launcher with whatever `node` was on `PATH`, until now the global Node. With `bunx --bun` (Oxlint and Oxfmt): passed; a planted `debugger;` in `tools/lib.ts` failed as `eslint(no-debugger)`, reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `qmllint --write-defaults` (Qt 6.12.1) in a scratch directory | Key names: `AttachedPropertyReuse`, `Quick.AttachedPropertyReuse`, `Quick.ControlsAttachedPropertyReuse`, `DeferredPropertyId`, `FunctionUsedBeforeDeclaration`, `ImportFileSelector`, `UseProperFunction`, `Void`, `Shadow`, `CompilerWarnings` at `disable`; `MultilineStrings`, `UnusedImports` at `info` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants, through the `lint` recipe's `qmllint` command: `function close(): void {}` in `Main.qml`'s window; `import QtQuick.Shapes` unused in `Main.qml`, then in `tst_window.qml`; `function init(): void {}` in `tst_window.qml`'s `TestCase` | `close`: failed, exit 255, `Method "close" already exists in base type "QWindow"` [shadow]. Unused import: failed, exit 255, `Unused import` [unused-imports], in both files. `init` in the test: passed, exit 0 (the root's settings, no `Shadow`). Each reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same unused import with both `.qmllint.ini` moved aside; `close` with only `crates/shell/qml/.qmllint.ini` moved aside; the import with `UnusedImports` removed from `crates/shell/qml/.qmllint.ini` alone | Without the files: `Info`, exit 0. With the root's only: `close` passes, exit 0. With the line removed below: `Info`, exit 0, although the root's file raises it: `qmllint` reads only the nearest settings file. Restored |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse suppressions` with both `.qmllint.ini` | Passed: 128 of 128 files with copyright and licence (the `;` comment headers); `suppressions` finds nothing in them |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Checkpoint rework: `just build build-release lint test test-slow doc deny fmt-check scripts reuse suppressions`, then `just versions mirror no-cpp` | Passed, exit 0: fast group 16 of 16, slow group 11 of 11, `deny` ok on all four, REUSE compliant |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Checkpoint rework: the machine's clone of the Mac checkout moved to the branch's head, then `mise exec -- just build lint test` | Passed, exit 0: no Clippy finding under GCC beyond the Mac's, `qmllint` clean with both settings files, fast group 16 of 16 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework fix round: the shim's `call_rust` takes `&Callback` (an opaque `extern "Rust"` type holding the `fn()`, whose `run` the C++ calls) and `shadow_reuse` is on in both tables; `cargo clippy` over the `lint` recipe's targets | No finding. A first version deriving `Clone, Copy` on `Callback` raised `trivially_copy_pass_by_ref` twice (the bridge's `&Callback` and `run(&self)`); cxx passes an opaque Rust type only by reference, so the derive was dropped |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `let text = text.trim();` in a function of `zganda-domain`, with the tables as committed; `cargo clippy -p zganda-domain` | `shadow_reuse` fired: `text` is shadowed. Reverted |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework fix round: `just build build-release lint test test-slow doc deny fmt-check scripts reuse suppressions no-cpp` | Passed, exit 0: fast group 16 of 16; slow group 11 of 11, the `from-cpp` mode's message and `SIGABRT` among them; `no-cpp` passed with `call_rust.cpp` in the shim |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Rework fix round: `mise exec -- just build lint test`, then `just test-slow`, in the machine's clone at the branch's head | Passed, exit 0: no finding under GCC; fast group 16 of 16; slow group 11 of 11 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework B: the set-up of `ci.yml`'s `checks` and `gate`, `probe.yml`'s `gate` and `slow.yml`'s `slow` moved into two local composite actions, `.github/actions/setup` and `.github/actions/save-cache`, called as `./.github/actions/...`; actionlint; zizmor `--offline --persona=auditor --no-config --no-ignores --strict-collection .github/workflows .github/actions` | actionlint: no findings. zizmor: 11 `self-repository` findings (low, "use '$/...' instead of './...'"), one on each call, the call inside `setup` included; exit 12 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework B: the same calls in the `$/.github/actions/...` form zizmor asks for | zizmor: no findings. actionlint 1.7.12 (the newest release, 2026-03-30): `specifying action "$/.github/actions/setup" in invalid format because ref is missing`, on each of the 10 calls in the workflows; exit 1. Neither form passes both without an ignore, so the change was reverted and stopped for the developer; nothing of it is committed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework B: install-qt-action v4.5.0's `action.yml` and `action/src/main.ts` at `b344308e…`, read with `gh api` | `aqtsource` is a full pip specifier and, when set, `aqtversion` is ignored; `aqtversion` (default `==3.3.*`) is appended to `aqtinstall` and passed to `pip install`. A release is therefore named by `aqtversion: "==3.3.0"`. PyPI: 3.3.0 uploaded 2025-06-02, the newest release |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework B: `aqtversion: "==3.3.0"` in the Qt step of `ci.yml`, `probe.yml` and `slow.yml`; a custom manager for it in `renovate.json`; `renovate.yml` on `41 */6 * * *`; the stall check's `RUN_HOURS` 24; `just reuse fmt-check suppressions versions mirror no-cpp scripts`; `fish -c 'just workflows'` with the read-only token (not printed) | All passed, exit 0; zizmor with its online audits: no findings; `pinact run --check --verify-comment` passed |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework B: the `checks` job's Renovate step script, run on the host in Docker 29.8.2 (arm64) with the pinned image `renovate:45.15.3@sha256:f4c70585…` | `renovate-config-validator --strict`: `Config validated successfully`; `check-managers.js renovate.json`: exit 0; both bad fixtures rejected, naming `github-action` and `custom.regx` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Rework B: `renovate --platform=local --dry-run=extract` in the pinned image over a committed copy of the tracked tree, `renovate.json` as its config file | `aqtinstall` 3.3.0 found by the new manager in `ci.yml`, `probe.yml` and `slow.yml` (datasource `pypi`, `replaceString` `aqtversion: "==3.3.0"`); exit 0, no error (only the known warning that some lookups need a GitHub token) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | At the checkpoint: the developer saw the menu in the system menu bar during the start-up measurement runs; the controller then read the menu bar through System Events, with `zganda` frontmost, for the debug build (`target/debug/zganda`) and the release build (`target/release/zganda`, built at 13:55) | Both builds: menu bar the Apple menu and "zganda". The application menu ends with "Quit zganda": Qt moved the window's "Quit" action into it by its text-based menu role, leaving "File" empty, and macOS hides an empty menu. The native menu bar works; Task 9's "drawn nowhere" is corrected |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Gate after the checkpoint: a fresh clone of the branch at 6c3ed60 into `build/fresh2-20261208-141804` (origin set to the GitHub address, never fetched or pushed), `mise trust`, `just setup`, `just kde` | Passed. `setup` under 1 s; `kde` cold in 185 s, prefix 824 MB for the whole `build/kde` directory |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Gate after the checkpoint: `fish -c 'just ci'` in that clone, `target/` empty (the read-only token for `workflows` passed by the fish wrapper) | Passed, exit 0 in 98 s wall: dev builds 25.5 s and 25.2 s, release 29.6 s, clippy 5.2 s, fast group 16 of 16 in 0.063 s; `git status --porcelain` empty afterwards |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Gate after the checkpoint: `just test-slow` in that clone after `ci` | Passed, exit 0: 11 of 11 in 2.028 s, 6 s wall; worktree still clean |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Gate after the checkpoint: a fresh clone of the branch at 6c3ed60 into `~/zganda-fresh2` from the Mac's checkout, `mise trust && mise install`, `mise exec -- just setup kde` | Passed. `mise install` 1 s (15 tools already installed); `setup kde` cold in 282 s, prefix 216 MB |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Gate after the checkpoint: `mise exec -- just reuse secrets suppressions versions mirror no-cpp deny scripts fmt-check doc build build-release lint test` (every dependency of `ci` but `workflows`, which needs a token the machine does not have) | Passed, exit 0 in 101 s wall: dev builds 27.3 s and 26.6 s, release 38.0 s, clippy 6.0 s, fast group 16 of 16 in 0.013 s; `git status --porcelain` empty |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Gate after the checkpoint: `mise exec -- just test-slow`; then `mise exec -- which node` and `mise exec -- just scripts` | `test-slow` passed: 11 of 11 in 2.016 s, offscreen, 6 s wall; worktree still empty. `which node` printed nothing and exited 1 (Node is hidden); `just scripts` exited 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Final review fix: `is_executable_file` in `crates/runtime/src/lib.rs` planted without its `is_file()` test, then without its permission test; `cargo nextest run -p zganda-runtime` | Without `is_file()`: `a_directory_is_refused_as_the_helper` failed. Without the permission test: `a_helper_without_execute_permission_is_refused` failed. Restored; 5 of 5 pass |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Final review fix: `stops_without_its_helper` (window and command line) before the window checked its helper; `cargo nextest run --workspace --profile slow -E 'test(stops_without_its_helper)'` | The command line's passed. The window's failed on both tries: the copy without a helper still ran after 30 s on `offscreen`. With the check in `zganda_shell::run`, both pass (the window's in 0.117 s) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | serde's derives and traits in `disallowed-macros` and `disallowed-types`, `serde_json`'s entry points in `disallowed-methods`, in the four pure crates' `clippy.toml`; `just lint` | Passed, exit 0: Clippy says nothing of an entry whose crate is not a dependency of the crate it checks |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `serde` (with `derive`) in `zganda-domain`'s `[dependencies]`, `#[derive(…, serde::Deserialize)]` on `PlaceholderCount`, the lock updated; `just lint` | Failed, exit 101: `use of a disallowed macro serde::Deserialize` and twice `use of a disallowed type serde::Deserializer` (in the derive's expansion), each with the note `a pure crate has no wire or stored form`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the same manifest entry, the derive removed; `just lint`, `just build`, `just build-release` | `lint` and `build` passed, exit 0; `build-release` failed, exit 101: `warning: unused dependency serde` at `crates/domain/Cargo.toml:14`, `cargo::unused_dependencies`, denied by `build.warnings`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `serde` and `serde_json` in `zganda-domain`, which calls `serde_json::from_str`, `to_string` and `json!`, returns `serde_json::Value` and derives `serde::Serialize`; `just lint` | Failed, exit 101: `disallowed_macros` for `serde_json::json` and `serde::Serialize`, `disallowed_methods` for `serde_json::from_str`, `to_string` and `to_value` (inside `json!`), `disallowed_types` for `serde_json::Value` and `serde::Serializer`; no entry reported as a path that does not exist. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `crates/backend/clippy.toml`: the root settings and the bans on `serde`'s and `tracing`'s entry points; `mise exec -- just lint` | Passed, exit 0: the backend contract depends on neither, and Clippy says nothing of their entries |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `serde` (with `derive`), `serde_json` and `tracing` (no defaults, `std`) in `zganda-backend`'s `[dependencies]`, the lock updated offline; a struct deriving `serde::Serialize`, and a function calling `tracing::info!`, holding `tracing::info_span!` as a `tracing::Span` and returning `serde_json::to_string` of the struct; `mise exec -- just lint` | Failed, exit 101: `disallowed macro` for `serde::Serialize`, `tracing::info`, `tracing::info_span`, `tracing::span` and `tracing::event` (inside `info!`), `disallowed method` for `serde_json::to_string`, `disallowed type` for `serde::Serializer` (in the derive), `tracing::Span` and `tracing::Level`, each with its note (`the contract has no wire or stored form`, `the contract does not log`); no entry reported as a path that does not exist. Manifest, source and lock restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Probe: the pure crates' `clippy.toml` in place of the backend contract's, and a trait whose method returns `impl Future<Output = Result<u32, String>> + Send`, implemented with `async move`; `mise exec -- just lint` | No banned list of the pure crates fired; the only findings were `manual_async_fn`, `items_after_test_module` and `dead_code`. The contract's own file was put back |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise where dotnet` on the host, then `fish -c 'just workflows'` and `mise exec -- just mirror fmt-check` with the .NET cache steps in `ci.yml`'s `checks` and in `slow.yml` | The SDK is at `~/.local/share/mise/installs/dotnet/11.0.100`, a link to mise's shared root `~/.local/share/mise/dotnet-root`. actionlint passes; zizmor (auditor persona, online audits) reports no findings; pinact verifies every pin; `mirror` and `fmt-check` pass |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `tracing`'s macros, types and subscriber calls added to the four pure crates' `clippy.toml`, the copies compared with `cmp`; `mise exec -- just lint` | The four files are byte for byte alike. Passed, exit 0: no pure crate depends on `tracing` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `tracing` (no defaults, `std`) in `zganda-domain`'s `[dependencies]`, the lock updated offline; a function calling `tracing::info!` and holding `tracing::info_span!` as a `tracing::Span`; `mise exec -- just lint` | Failed, exit 101: `disallowed macro` for `tracing::info`, `tracing::info_span`, `tracing::span` and `tracing::event`, `disallowed type` for `tracing::Span` and `tracing::Level`, each with the note `a pure crate does not log`; no entry reported as a path that does not exist. Manifest, source and lock restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Probe: `[lib] test = false` and `bench = false` removed from `zganda-mailgen`'s manifest, then from `zganda-testkit`'s; `mise exec -- cargo clippy --locked -p <crate> --lib --tests` | `zganda-mailgen (lib test) generated 40 warnings` and `zganda-testkit (lib test) generated 21 warnings`, each `dead_code_pub_in_binary` on a public item (`struct Record is never constructed` and the rest). Both manifests restored; `cargo nextest list` shows each crate's `integration` and `slow` binaries and no library binary |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, on `df129d0`, and again on `1e72ab8` and `405b92a` with the same result: `let _: std::io::Result<Vec<u8>> = std::fs::read("x");` in `Id::from_raw` (`crates/domain/src/id.rs`); `mise exec -- just lint` | Failed, exit 101: `use of a disallowed method` for `std::fs::read` with the note `a pure crate performs no I/O`, beside `let_underscore_must_use` and `let_underscore_drop` on the same line; `zganda-domain (lib) generated 3 warnings`, denied by `build.warnings`. Source restored |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, on `df129d0`, and again on `1e72ab8` and `405b92a` with the same result: `tokio = "1"` in `zganda-domain`'s `[dependencies]`, the lock updated offline (`tokio v1.54.1` added); `mise exec -- just deny` | Failed, exit 2: `error[banned]: crate 'tokio = 1.54.1' is explicitly banned` at `deny.toml`'s `{ crate = "tokio", wrappers = [] }`, the path `tokio v1.54.1 └── zganda-domain`; `advisories ok, bans FAILED, licenses ok, sources ok`. Manifest and lock restored |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, on `df129d0`, and again on `1e72ab8` and `405b92a` with the same result: a `pub const fn` in `crates/domain/src/kind.rs` matching a `Kind` with `Kind::Account => 1` and `_ => 0`; `mise exec -- just lint` | Failed, exit 101: `wildcard match will also match any future added variants` (`wildcard_enum_match_arm`), suggesting `Kind::Mailbox \| Kind::Message \| Kind::Thread \| Kind::Identity`; the only warning, denied by `build.warnings`. Source restored |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants on `a920d4e`, each reverted before the next: `std::fs::read` in `crates/domain/src/id.rs` with `just lint`; `tokio = "1"` in `zganda-domain`'s `[dependencies]`, the lock updated offline, with `just deny`; a `_` arm over `Kind` with `just lint` | Each failed as before: `disallowed_methods` (exit 101), `error[banned]: crate 'tokio = 1.54.1' is explicitly banned` (exit 2), `wildcard_enum_match_arm` (exit 101); tree clean after each |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant on `bbafd5e` and again on `a920d4e`: `fuzz/Cargo.lock` replaced by its copy from `7fca814`, which lacks `unicode-security` and three crates under it; `mise exec -- just deny` | Failed, exit 101, on the new last line: `error: cannot update the lock file …/fuzz/Cargo.lock because --locked was passed to prevent this`; the cargo-deny lines before it passed. Lock restored, tree clean. `cargo update --workspace --manifest-path fuzz/Cargo.toml` on the same stale lock adds exactly the four missing packages and gives the committed lock |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, on `71b7472` with the change that became `be1e819`: `.depend("QtQml.Models")` removed from the shell's QML module in `crates/shell/build.rs`; `mise exec -- just lint` | Passed, exit 0: the generated `qmldir` had no `depends` line and `plugin.qmltypes` read `prototype: "QAbstractListModel"`, but no QML yet read the model as an object, so `qmllint` had nothing to resolve. Restored |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, the same, with `Connections { target: page.messages }` added to `ListsPage.qml`; `mise exec -- just lint` | Failed, exit 255: `ListsPage.qml:21:17: Cannot assign binding of type MessageListModel to QObject [incompatible-type]`. With the dependency restored and the `Connections` kept, `just lint` passed. Both reverted. Outside the repository, without the dependency, `ListView { model: MessageListModel {} }` gave `QAbstractListModel was not found. Did you add all imports and dependencies? [import]` and `Type MessageListModel is used but it is not resolved [unresolved-type]` |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `19b85e3`: `lru = "0.19.2"` in `zganda-kit`'s `[dependencies]`, `cargo update -p zganda-kit`; `mise exec -- just deny` | Failed, exit 2: `error[banned]: crate 'lru = 0.19.2' is explicitly banned` at `{ crate = "lru", wrappers = ["zganda-models"] }`, with `direct parent 'zganda-kit = 0.0.0' of banned crate 'lru = 0.19.2' was not marked as a wrapper`; `bans FAILED`. Manifest and lock restored |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `19b85e3`: `hashbrown = "0.17.2"` in `zganda-models` and a function building a `hashbrown::HashMap<u8, u8>`; `mise exec -- just lint` | Failed, exit 101: `use of a disallowed type hashbrown::HashMap` twice, with the note `its order differs per run; use BTreeMap or IndexMap`, denied by `build.warnings`. Restored |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `7be9122`: `self.sender.send(item)` in the full branch of `Deliverer::send` in `crates/models/src/delivery.rs`; `mise exec -- just lint` | Failed, exit 101: `use of a disallowed method std::sync::mpsc::SyncSender::send` with the note `it registers the sender with the channel's waker, whose lock a receiver's try_recv then takes; poll try_send instead`; `zganda-models (lib) generated 2 warnings`. The five pure crates' copies compared alike. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants against the bridge grant in `tools/suppressions.ts`, each reverted; `mise exec -- just suppressions` | Each failed, exit 1: (a) `clippy::too_many_lines` added to the `aggregate_object` expect in `model.rs`: `crates/shell/src/model.rs:14: suppression: #[expect(`; (b) the `reason` removed from it: `crates/shell/src/model.rs:14: suppression: #[expect(`; (c) `#[expect(clippy::shadow_reuse, reason = "x")]` on the non-bridge `pub mod measure;` in `testing.rs`: `crates/shell/src/testing.rs:29: suppression: #[expect(clippy::shadow_reuse, reason = "x")]`; (d) one `expect` changed to `allow`: `crates/shell/src/model.rs:14: suppression: #[allow(`. Unplanted, it passed |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `echo $GITHUB_REF` added to the `run:` script of `stall.yml`'s first job; `fish -c 'just workflows'` | Failed, exit 1: `stall.yml:54:9: shellcheck reported issue in this script: SC2086:info:1:6: Double quote to prevent globbing and word splitting [shellcheck]`. Without the plant the recipe passes. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `rusqlite = { version = "0.44.0", default-features = false, features = ["bundled"] }` in `zganda-engine`'s `[dependencies]`, lock updated offline; `mise exec -- just deny` | Failed, exit 2: `error[banned]: crate 'rusqlite = 0.44.0' is explicitly banned` at `{ crate = "rusqlite", wrappers = ["zganda-store"] }`, with `direct parent 'zganda-engine = 0.0.0' of banned crate 'rusqlite = 0.44.0' was not marked as a wrapper`. Manifest and lock restored; exit 0 |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants against the store's temporary grant on `pub mod db;`, each reverted; `mise exec -- just suppressions` | Each failed, exit 1: (a) `unused` added beside `dead_code`: `crates/store/src/lib.rs:16: suppression: expect(`; (b) `expect` changed to `allow`: `crates/store/src/lib.rs:16: suppression: allow(`; (c) the reason removed: `crates/store/src/lib.rs:16: suppression: expect(dead_code)`; (d) a plain `#[expect(dead_code, reason = "…")]` without the `cfg_attr`: `crates/store/src/lib.rs:14: suppression: #[expect(dead_code, reason = …)]`; (e) the granted form on `pub mod address;` in `crates/domain/src/lib.rs`: `crates/domain/src/lib.rs:9: suppression: #[cfg_attr(not(test), expect(dead_code, reason = "x"))]`. Unplanted, it passed. Before the `cfg_attr`, the plain `expect` failed `just build`: `this lint expectation is unfulfilled` twice in `zganda-store (lib test)` |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | `sqlfluff lint crates/store` on the first `crates/store/src/schema.sql`, every default rule on | Failed once, `RF04` on the keyword table's column `text` (a keyword as a name); the column renamed `name`, the lint passed, exit 0, and `sqlfluff fix` changed nothing. `STRICT`, `WITHOUT ROWID`, `COLLATE zganda_root` and `DEFERRABLE INITIALLY DEFERRED` parsed with no setting |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `create VIEW planted AS SELECT id, account, FROM thread;` (one column a line) appended to `schema.sql`; `mise exec -- just lint` | Failed, exit 1, at `sqlfluff lint crates/store`: `L: 219 \| P: 1 \| CP01 \| Keywords must be consistently upper case.` and `L: 221 \| P: 12 \| CV03 \| Trailing comma in select statement forbidden`. A trailing comma in a `CREATE TABLE` column list instead fails as a parse error (`PRS`). Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: two spaces more after `seq` in `store_meta` of `schema.sql`; `mise exec -- just fmt-check` | Failed, exit 1: the diff of the file against `sqlfluff fix -`'s output, `-    seq   INTEGER NOT NULL CHECK (seq >= 0),` then `+    seq INTEGER NOT NULL CHECK (seq >= 0),`. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (SQL is constant), on `bc53674` with the closed `Statement` set in the working tree: `fn bad(db: &crate::db::Db, t: &str) { db.run_script(&format!("DROP TABLE {t}")); }` appended to `crates/store/src/error.rs`; `mise exec -- cargo build -p zganda-store` | Failed, exit 101: `error[E0716]: temporary value dropped while borrowed`, `argument requires that borrow lasts for 'static`: `run_script` takes only `&'static str`. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (SQL is constant): the `Commit` arm of `Statement::sql` in `crates/store/src/db/statement.rs` made `format!("COMMIT {}", "TRANSACTION")`, then `format!(…).leak()` to match the return type; `mise exec -- cargo build -p zganda-store` | The first failed, exit 101, on its type: `expected &str, found String`. The second failed, exit 101: `error[E0015]: cannot call non-const formatting macro in constant functions`, `cannot call non-const function format in constant functions` and `cannot call non-const method String::leak`. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (owner-only files), on `b380024` with the opening code in the working tree: `.mode(0o600)` made `.mode(0o644)` in `create_private` of `crates/store/src/file.rs`; `mise exec -- cargo test -p zganda-store --lib open::tests::a_new_directory_is_created_private` | Failed: `the file zganda.sqlite3`, left `"644"`, right `"600"`. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (an older layout is refused), on `b380024` with the opening code in the working tree: the `OtherLayout` return after the schema text comparison in `check_file` of `crates/store/src/open.rs` removed; `mise exec -- cargo test -p zganda-store --lib open::tests::another_layout_is_refused` | Failed: `the layout`, left `Ok(Opened { created: false, migrated: None, reindexed: false, swept: 0 })`, right `Err(OtherLayout)`. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (every table has a kind), on `771e492` with the table list in the working tree: `CREATE TABLE extra (id INTEGER PRIMARY KEY) STRICT;` appended to `crates/store/src/schema.sql`; `mise exec -- cargo test -p zganda-store --lib schema::` | Failed: `the tables of a new database and the listed tables`, the left set holding `"extra"` and the right set not. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | The store's temporary grant retired, its last line gone: the form it accepted, `#[cfg_attr(not(test), expect(dead_code, reason = "x"))]`, planted on `pub mod db;` in `crates/store/src/lib.rs`; `mise exec -- just suppressions` | Failed, exit 1: `crates/store/src/lib.rs:22: suppression: #[cfg_attr(not(test), expect(dead_code, reason = "x"))]`. Reverted, exit 0 |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (the store's `clippy.toml`), on `2d3f133`: a function appended to `crates/store/src/row/json.rs` that returns `serde_json::Value`, reads one with `serde_json::from_str`, builds one with `json!` and converts with `to_value`; `mise exec -- cargo clippy -p zganda-store --all-targets --features testing -- -D warnings` | Failed: `use of a disallowed type serde_json::Value` (three times), `use of a disallowed macro serde_json::json`, `use of a disallowed type serde_json::Map` and `use of a disallowed method serde_json::to_value` (twice), beside the lints any such function fires. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | The store's gate plants again, on `b45f871`, each in the working tree and reverted before the next: `echo $GITHUB_REF` in the first `run:` script of `stall.yml` (`fish -c 'just workflows'`); `rusqlite` in `zganda-engine`'s `[dependencies]`, lock updated offline (`mise exec -- just deny`); the lower-case view with a trailing comma appended to `schema.sql` (`mise exec -- just lint`); `run_script(&format!("DROP TABLE {t}"))` appended to `crates/store/src/error.rs` (`mise exec -- cargo build -p zganda-store`) | Each failed. `workflows`: exit 1, `stall.yml:54:9: shellcheck reported issue in this script: SC2086:info:1:6`. `deny`: `error[banned]: crate 'rusqlite = 0.44.0' is explicitly banned`, `direct parent 'zganda-engine = 0.0.0' of banned crate 'rusqlite = 0.44.0' was not marked as a wrapper`; restored, exit 0. `lint`: exit 1, `L: 218 \| P: 1 \| CP01` and `L: 220 \| P: 12 \| CV03`. Build: exit 101, `error[E0716]: temporary value dropped while borrowed`, `argument requires that borrow lasts for 'static`. Each reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | CodeQL 2.27.7 through mise; `mise exec -- just codeql` on `0d94b92` with the recipe added, then the plant: `crates/store/src/publish.rs` as at `ceabd15`, whose out-of-order assert prints the commit numbers, and `mise exec -- just codeql rust`; reverted | Clean run: exit 0, `rust: 0 finding(s)` over 258 of 258 Rust files, `actions: 0 finding(s)` over 8 of 8 workflows, the query packs `codeql/rust-queries` and `codeql/actions-queries` downloaded into `~/.codeql/packages`. Plant: exit 1, `rust/cleartext-logging crates/store/src/publish.rs:107`, the alert GitHub's scan raised on that commit in the pull request |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, in the working tree on `e9db343` with the views' handle added: a variant `Planted` added to `ListDefinition` in `crates/domain/src/view/list.rs`; `mise exec -- cargo check --locked -p zganda-store` | Did not compile: `E0004` in `crates/store/src/views/kept.rs` twice, `&ViewDefinition::List(ListDefinition::Planted)` not covered in `upkeep` and `&ListDefinition::Planted` not covered in `rows_most`, which an opening asks for the bound of its list. Reverted |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (a view model's field is compared): `pub busy: bool` added to `ViewModel` in `crates/app/src/view_model.rs` and not compared; `mise exec -- cargo build --locked -p zganda-app` | Did not compile: `E0027`, `pattern does not mention field busy`, once for each of the two destructurings in `changes`. Reverted |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | The core's plants shown again together before the branch lands, on `cc4490c`, one at a time: `pub busy: bool` in `ViewModel` and not compared (`cargo build --locked -p zganda-app`); `zganda-domain` in the dependencies of `zganda-kit`, then `zganda-store` in those of `zganda-app`, each after `cargo update --offline` (`just deny`); `std::time::Instant::now()` in `update` (`just lint`) | All four failed: `E0027`, `pattern does not mention field busy`, twice; `bans FAILED`, exit 2, with `crate 'zganda-domain = 0.0.0' is explicitly banned` and `direct parent 'zganda-kit = 0.0.0' … was not marked as a wrapper`, then the same for `zganda-store` under `zganda-app`; `use of a disallowed method std::time::Instant::now`, `a pure crate reads no clock`, exit 101. Each reverted, the lock file too |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | An editor's build between two lint runs: `mise exec -- just lint`, `mise exec -- cargo check --locked --workspace --all-targets --keep-going`, `just lint` again; first with `qmllint` reading `target/cxxqt`, then `target/cxxqt-gate` | `target/cxxqt`'s `plugin.qmltypes` went from 4 lines naming a probe to 0 both times. Before: the second `lint` failed, `ZgandaMeasureProbe was not found`, `ZgandaStallProbe was not found`. After: it passed, `target/cxxqt-gate` still holding 4; it also passed with that directory removed and an empty `CARGO_TARGET_DIR` |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (the runtime alone depends on `dirs`): `dirs = "7.0.0"` in `zganda-cli`'s `[dependencies]`, lock updated offline; `mise exec -- just deny` | Failed, exit 2: `error[banned]: crate 'dirs = 7.0.0' is explicitly banned` at `{ crate = "dirs", wrappers = ["zganda-runtime"] }`, with `direct parent 'zganda-cli = 0.0.0' of banned crate 'dirs = 7.0.0' was not marked as a wrapper`; `bans FAILED`. Manifest and lock restored; exit 0 |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (every effect has a performer): a variant `Planted` in `Effect` of `crates/app/src/effect.rs`; `mise exec -- cargo build --locked -p zganda-runtime` | Did not compile: `E0004`, `pattern zganda_app::Effect::Planted not covered`, at `match effect` in `route` of `crates/runtime/src/router.rs`. Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (every kind of view has an outlet): a variant `Planted` in `ListDefinition` of `crates/domain/src/view/list.rs`; `mise exec -- cargo build --locked -p zganda-runtime`, then again with arms for it in the two matches of `crates/store/src/views/kept.rs` | Did not compile: `E0004` in the store first, at those two matches, then, with the arms, `pattern ViewDefinition::List(ListDefinition::Planted) not covered` at `match definition` in `open` of `crates/runtime/src/router.rs`. Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (the shell depends on the store): `zganda-store = { path = "../store" }` in `zganda-shell`'s `[dependencies]`, lock updated offline; `mise exec -- just deny` | Failed, exit 2: `error[banned]: crate 'zganda-store = 0.0.0' is explicitly banned`, with `direct parent 'zganda-shell = 0.0.0' of banned crate 'zganda-store = 0.0.0' was not marked as a wrapper`. Manifest and lock restored; exit 0 |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Release `zganda -qmljsdebugger=port:3768` on the sources of `0336b15`, `offscreen`, `HOME` and `XDG_DATA_HOME` temporary | No debugger: nothing printed about it, and no listener on 3768 (`lsof`). `qtqml-config.h` of both variants has `QT_FEATURE_qml_debug -1` |
| 2027-01-02 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM `zganda-linux`, in the KDE SDK 6.12 | The same on `706cf66`, built by `mise exec -- just in-platform build-release` and run through `tools/sdk.ts run` against the SDK's `libQt6Qml.so.6` | Refused: `QML Debugger: Ignoring "-qmljsdebugger=port:3768". Debugging has not been enabled.`; no listener on 3768, inside the sandbox (`/proc/net/tcp`, `tcp6`) or on the machine (`ss -ltnp`) |
| 2027-01-02 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM `zganda-linux`, in the KDE SDK 6.12 | Plant (a stale action library): the first digits of the library's commit in `build/platform/app-components/zganda-library.ref` replaced with zeros; `mise exec -- just in-platform build` | Failed, exit 1, at `_platform-current`: `the action library is stale: it holds library 0000000…, sdk 8d224b9…, not the pinned library f5fc86e… built with the SDK 8d224b9…; run \`just platform\` outside the SDK`. Stamp restored; exit 0 |
| 2027-01-02 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM `zganda-linux`, in the KDE SDK 6.12 | Plant (an archive that is not the pinned one): the first eight digits of `[app-components]`'s `sha256` in `platform.toml` replaced with zeros and the build's stamp set aside; `mise exec -- just platform` | Failed, exit 1: `…/f5fc86e….tar.gz: the SHA-256 is ce85df55…, not 00000000…`; no stamp written, the earlier prefix left as it was and no working directory left under `build/`. Both restored; exit 0 |
| 2027-01-02 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM `zganda-linux`, in the KDE SDK 6.12 | Plant (a patch that does not apply): a removed line of `patches/kirigami-app-components/settings-by-keyboard.patch` changed to one the source does not hold (`root.closeTheDialog();`); `mise exec -- just platform` | Failed, exit 1: `…/settings-by-keyboard.patch does not apply: error: patch failed: src/actioncollection/qml/ShortcutsEditor.qml:261`; no working directory left under `build/`. Restored; exit 0 |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (a pure crate and the contract do not log): `tracing` (no defaults, `std`) in `zganda-domain`'s `[dependencies]`, then in `zganda-backend`'s, the lock updated offline; a function that calls `tracing::info!` and opens a `tracing::info_span!`; Clippy with the gate's flags on the crate and `zganda-runtime`; `cargo deny --locked check bans` | Both failed twice. Clippy, exit 101: `use of a disallowed macro` for `tracing::info`, `event`, `info_span` and `span`, `use of a disallowed type` for `tracing::Level` and `Span`. cargo-deny, exit 2: `crate 'tracing = 0.1.45' is explicitly banned`. Restored |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (who installs a sink): `tracing-subscriber` in `zganda-models`'s `[dependencies]`, the lock updated offline; `cargo deny --locked check bans` | Failed, exit 2: `crate 'tracing-subscriber = 0.3.24' is explicitly banned`. Restored |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (a pure crate reads no clock through `jiff`): `jiff::Timestamp::now().in_tz("Europe/Paris")` in `zganda-domain`; Clippy with the gate's flags on it and `zganda-runtime`, whose `std` feature of `jiff` makes both exist | Failed, exit 101: `use of a disallowed method` for `jiff::Timestamp::now` and for `jiff::Timestamp::in_tz`. Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants (singletons and `qmllint`), one at a time, through the `lint` recipe's `qmllint` command: an undeclared name in `crates/shell/qml/Failures.qml`; `function close(): void {}` in `StartWindow.qml`; `crates/shell/qml/qmldir` moved aside | Each failed, exit 255: `Unqualified access [unqualified]`; `Method "close" already exists in base type "QWindow"` `[shadow]`; `Type Bidi not declared as singleton in qmldir` `[import]`, and the same for `Failures`. Reverted |
