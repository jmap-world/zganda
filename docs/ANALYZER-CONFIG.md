# Analyzer configuration

This document records how the repository's checks are configured and why. It is written as the
stage's tasks land; a section that says "to be written" is owned by the task named beside it.

## Decisions

- 2026-12-08, the developer, superseding the same day's "no time limit": the slow group stops a
  test at 10 minutes, reporting it slow every minute, and the whole slow run at 2 hours
  (nextest's `[profile.slow]`).
- 2026-12-08, the developer: a crate that may be a dependency of nothing (`zganda-shell`,
  `zganda-cli`, `zganda-render`, `zganda-test-abort`) is encoded in `deny.toml` by the sentinel wrapper
  `zganda-no-dependents`, a crate that does not exist.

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

## Versions

To be written.

## The files

To be written.

## What is on, and why

Oxlint (`.oxlintrc.json`): every category Oxlint offers is on as an error (`correctness`,
`suspicious`, `pedantic`, `perf`, `style`, `restriction`, `nursery`), `typescript/ban-ts-comment`
is on, and `options.reportUnusedDisableDirectives` is on. Oxlint runs with `--type-aware
--type-check --deny-warnings`; its type information comes from `tsrs`, which it takes by itself
when installed, and `oxlint-tsgolint` is not installed. Oxfmt (`.oxfmtrc.json`) keeps its
defaults except that `printWidth` is written out as 100.

Rust (`Cargo.toml`'s `[workspace.lints]`, inherited by every crate through `[lints] workspace =
true`): every lint sits at `warn`, and the gate makes warnings errors (below). rustc's groups
`future-incompatible`, `keyword-idents`, `let-underscore`, `nonstandard-style`,
`rust-2018-idioms`, `rust-2024-compatibility` and `unused` are on, with 25 of its lints that are
allowed by default (Appendix A of the pivot design; each confirmed by the stable build of Rust
1.100.1, which would have reported an unknown one). Clippy's `all`, `pedantic`, `nursery` and
`cargo` groups are on, and 90 of its 135 `restriction` lints, written one by one: the 84 the
appendix marks on and the six on trial (`arithmetic_side_effects`, `use_debug`,
`rest_pattern_accessible_field`, `multiple_inherent_impl`, `inline_modules`,
`definition_in_module_root`). Clippy 0.1.100 has exactly the appendix's 135 restriction lints;
none has been added since. Cargo's own `unused_dependencies` is on. `#![forbid(unsafe_code)]`
heads every crate but the shell, the shim and the library of `zganda-test-abort` (its CXX-Qt
bridge needs `unsafe`, as the shell's does). Clippy's settings (`clippy.toml`) relax
`unwrap_used`, `panic` and `indexing_slicing` inside tests and allow no duplicate crate; the
three pure crates' own copies add the banned lists of spec §9.4. rustfmt runs with
`style_edition = "2024"` and nothing else.

cargo-deny (`deny.toml`): advisories refuse a vulnerability, an unmaintained crate anywhere in
the graph (`unmaintained = "all"`) and a yanked version; licences allow only `GPL-3.0-only`, the
one licence of stage 0's first graph; sources allow crates.io and, as the one git source,
`https://github.com/KDAB/cxx-qt`; bans refuse wildcards (a path dependency between our own
crates is not one, `allow-wildcard-paths = true`), warn on duplicate versions, and carry one
`deny` entry with `wrappers` for each row of spec §9.5's edge table. The row "`zganda-shell`,
`zganda-cli`, `zganda-render`: nothing" is three entries whose only wrapper is
`zganda-no-dependents`, a crate that does not exist: cargo-deny then refuses every real
dependent, whereas an empty `wrappers` list would ban the crate itself (the developer's
decision, 2026-12-08). Tokio's entry has an empty list on purpose: no crate may depend on it
until a stage names one. Blitz's entry names `zganda-render`.

nextest (`.config/nextest.toml`): the fast profile stops a test at 5 s and the run at 2 min,
retries a failed test once and fails one that passes only on the retry. The two groups are split
by binary name: the fast profile's `default-filter = "not binary(slow)"`, the slow profile's
`default-filter = "binary(slow)"`, the test targets named `slow` (spec §13.1). Every profile
inherits the default's settings, so the slow profile sets both limits itself (the developer's
decision, 2026-12-08): `slow-timeout = { period = "60s", terminate-after = 10 }` reports a slow
test every minute and stops it at ten, and `global-timeout = "2h"` stops the run. It keeps one
retry and fails a flaky test. `just test-slow` builds the workspace's binaries before it runs
nextest: nextest (through `cargo test --no-run`) builds a package's binaries only for that
package's own integration tests, so `zganda-cli` is built for its tests and `zganda-render`,
which has none, is not (seen, verification log). An empty slow group now fails the run.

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

- *Bans what idiomatic Rust writes every day:* `implicit_return`, `question_mark_used`,
  `shadow_reuse`, `shadow_same`, `impl_trait_in_params`, `inline_trait_bounds`,
  `pattern_type_mismatch` (it rejects default binding modes), `else_if_without_else`,
  `let_underscore_untyped`.
- *It is how an invariant is stated (P11):* `expect_used`, `unreachable`, `panic_in_result_fn`.
- *Ceremony with no defect behind it:* `missing_docs_in_private_items`,
  `missing_inline_in_public_items`, `min_ident_chars`, `single_char_lifetime_names`,
  `absolute_paths`, `arbitrary_source_item_ordering`, `default_numeric_fallback`,
  `module_name_repetitions`, `single_call_fn`, `pub_use`, `missing_trait_methods`,
  `integer_division`, `integer_division_remainder_used`, `decimal_literal_representation`,
  `field_scoped_visibility_modifiers`, `float_arithmetic`, `redundant_type_annotations`.
- *Not this project's situation:* `std_instead_of_core`, `std_instead_of_alloc`,
  `alloc_instead_of_core` (no crate is `no_std`); `exhaustive_enums`, `exhaustive_structs`
  (nothing is published); `inline_asm_x86_att_syntax`, `inline_asm_x86_intel_syntax` (no x86,
  no assembly).
- *Unreliable by Clippy's own account:* `cognitive_complexity`.
- *The losing side of a pair:* `self_named_module_files` (against `mod_module_files`),
  `pub_with_shorthand` (against `pub_without_shorthand`), `semicolon_outside_block` (against
  `semicolon_inside_block`), `separated_literal_suffix` (against `unseparated_literal_suffix`),
  `big_endian_bytes` and `little_endian_bytes` (together they ban every fixed byte order;
  `host_endian_bytes` is on instead).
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
  rpath (`-Wl,-rpath,/opt/homebrew/lib`) twice for a crate with a QML module, and Apple's `ld`
  warns `duplicate -rpath … ignored` with no switch to stop it. Revisit when a CXX-Qt update stops
  printing it twice. The developer's decision of 2026-12-08.
- rustc's `unused_results` (asks for `let _ =` on ordinary calls), `missing_copy_implementations`
  (advice, and a promise once given) and `unused_crate_dependencies` (misfires on crates with
  several targets; Cargo's `unused_dependencies` replaces it).

## Generated code

To be written.

## The gate

Every Rust recipe of the gate (`build`, `build-release`, `lint`, `test`, `test-slow`, `doc`) runs
Cargo with `--locked --config 'build.warnings="deny"'`; `.cargo/config.toml` holds no warnings
setting, so everyday builds only warn. `build.warnings` is stable in Cargo 1.100 and fails rustc,
Clippy, rustdoc and Cargo's own manifest lints alike (seen, verification log). `deny` runs
`cargo deny --locked check`. `.cargo/config.toml` also holds Cargo's minimum publish age,
`[registry] global-min-publish-age = "3 days"`, stable since Cargo 1.100; the resolver ignores a
newer version unless it is already in the lock file (`resolver.incompatible-publish-age`
defaults to `deny`), and Cargo reports `Locking … as of 3 days ago` when it resolves.

## What is not enforced

- **The pure crates' banned lists are not a proof.** Clippy matches exact items, not modules, so
  `disallowed-methods` and `disallowed-types` catch the common entry points to files, sockets,
  the clock, the environment, threads and processes, and a crate can still reach others. The
  strong guarantee is the dependency edges in `deny.toml`.
- **That a new crate carries `#![forbid(unsafe_code)]`** (spec §9.3).
- **That `zganda-test-abort`'s copy of the lint table matches the root table.** Nothing compares
  them; a change to the root table is made in the copy by hand.
- **An unused dependency is caught only by `build-release`.** Cargo's `unused_dependencies`
  fires on `cargo build --workspace` and `cargo check --workspace` but not when
  `--all-targets` is passed (seen with Cargo 1.100.1, though Cargo's documentation says
  `--all-targets` still lints `[dependencies]`), so `build` and `lint` never report it;
  `build-release` does. `[dev-dependencies]` are never checked: Cargo documents that no target
  selection covers them.
- **The minimum publish age covers registry versions only.** A git dependency (CXX-Qt's) has
  no publish time; its commit is pinned by hand and moved by Renovate.
- **A test that needs another package's binary finds the profile directory itself.** Cargo has
  no stable way to depend on a binary-only package. The runtime's slow tests look for
  `zganda-render` only in the target profile directory, the ancestor of their own executable
  whose parent holds Cargo's `CACHEDIR.TAG`: Cargo 1.100 puts a test in
  `target/<profile>/build/<package>/<hash>/out/`, not in `target/<profile>/deps/`, so a fixed
  number of parents would be wrong. A build directory moved outside the target directory
  (`build.build-dir`) would break this; the test then fails naming the missing file.
- **That the workflows' set-up steps agree.** The gate's steps are written in `ci.yml` and again
  in `probe.yml`, and their set-up a third time in `slow.yml`: a local reusable workflow is
  refused either way, by zizmor's `self-repository` audit in the `./` form and by actionlint
  1.7.12 in the `$/` form zizmor asks for (seen, verification log). `mirror` checks that
  `probe.yml`'s `gate` runs every gate recipe; the set-up steps are kept alike by hand.
- **When a cache is saved.** Two caches are kept, both by GitHub's own cache action: the KDE
  prefix, and mise's tools (mise's data directory; the developer's decision of 2026-12-08). mise's
  own cache is off. Spec §16 names only the KDE prefix, but its rules are written for the caches
  in general (runs on `main` save what pull requests restore; the daily run restores nothing,
  though it saves), and both follow them. Nothing checks that each save step keeps its
  `main`-or-schedule condition: a save step without it passes every check (seen, verification
  log). The Rust toolchain is not in mise's data directory but in rustup's, so it is not cached.

## Pitfalls

To be written.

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
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Task 9: release `zganda` on the cocoa platform, light mode (`AppleInterfaceStyle` unset), window captured by its window number | Breeze in force: light Breeze colours, Kirigami page header "Placeholder", Breeze button "Ask", labels "Service answered -1" and "Helper read -1 bytes" before any press. No menu strip in the window, and the system menu bar shows only the application menu "zganda": the "File" menu with "Quit" is drawn nowhere. The press itself is covered by `tst_window.qml` |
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
