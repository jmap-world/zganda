# Stage 0: Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Nim skeleton with the Rust and Qt repository every later stage builds in:
eleven crates, a CMake top level with one Qt window, a strict and practical configuration
measured on four platforms, the testing method, the library policy, and a gate that has been seen
to fail.

**Architecture:** A Cargo workspace of eleven crates (§6 of `ARCHITECTURE.md`) whose placeholders
form one thread from a C++ button, through `zganda_bridge` (CXX-Qt), into `runtime` and `session`,
and back. CMake is the top level and builds the bridge as a static library through CXX-Qt's CMake
package. `just` recipes, run under `mise exec`, are the gate; CI runs the same recipes on four
GitHub runners.

**Tech Stack:** Rust 1.100.1 (edition 2024), CXX-Qt 0.10.0, Qt 6.12.1, CMake 4.5.1 with Ninja,
just, mise, cargo-nextest, cargo-deny, Qt Test with CTest, clang-tidy, clazy, clang-format,
proptest, insta, criterion, cargo-fuzz, GitHub Actions, Renovate.

**Spec:** `docs/superpowers/specs/2026-12-07-stage-00-foundation-design.md` (the authority).
Context: `ARCHITECTURE.md` and `docs/superpowers/specs/2026-12-07-umbrella-design.md`. Research,
outside version control: `docs/superpowers/research/stage-00/{spike,rust-config,cpp-qt-config,
testing,libraries,repo-ci}.md`. Reference repositories, read only:
`/Users/admin/projects/jmap-world/dotNet-jmap-client-library` (justfile, `ci.yml`, `AGENTS.md`,
`docs/ANALYZER-CONFIG.md`, `REUSE.toml`) and `/Users/admin/projects/deerlab`
(`.github/workflows/renovate.yml`, `stall.yml`).

## Global Constraints

- **Nothing from the throwaway build is copied into the repository.** Its sources in the scratchpad
  show API shapes only; every file here is written fresh.
- **No rule is relaxed by an agent (umbrella rule 2).** No `#[allow]`, `#[expect]`, `NOLINT`,
  pragma, ignore file or allowlist is added. A lint that cannot be met is put to the developer.
  The three lint lists, `deny.toml` and the budgets change only by the developer's decision.
- **No library is adopted without approval (rule 3).** Approved by the spec: CXX-Qt's crates
  (`cxx-qt`, `cxx-qt-build`, and what they bring), `cxx`, `thiserror`, `proptest`, `insta`,
  `criterion`, `libfuzzer-sys`. Every other library waits for the checkpoint (Task 17). Tokio does
  not enter stage 0.
- **Home-made enforcement is an anti-goal.** No grep, wrapper or flag-routing layer to enforce a
  lint. What no adopted tool enforces is written under "Not enforced" in
  `docs/ANALYZER-CONFIG.md`. `versions` and `mirror` are repository checks the spec keeps.
- **Pins.** Every tool version is written once, exactly, in `mise.toml`. Values known on
  2026-12-07: Rust `1.100.1`; CMake `4.5.1`; Ninja `1.13.2`; just `1.59.0`; uv `0.13.13`;
  `pipx:reuse` `6.3.0`; `aqua:jqlang/jq` `1.8.2`; actionlint `1.7.12`; zizmor `1.33.1`; pinact
  `5.0.2`; betterleaks `1.10.1`; `pipx:clang-tidy` and `pipx:clang-format` `23.1.6`;
  cargo-nextest `0.9.152`; cargo-deny `0.22.3`; cargo-fuzz `0.13.2`; cargo-llvm-cov `0.9.4`;
  cargo-mutants `27.1.0`. cargo-insta has no recorded figure: take `mise latest` on the day and
  record it. Qt minimum `6.12`, Qt in CI `6.12.1`, CXX-Qt `=0.10.0`, cxx `1.0.205` or the newest
  1.0 on the day.
- **Package names** are `zganda-<name>`, except `zganda_bridge`.
- **Every crate except `zganda_bridge`** starts its root with `#![forbid(unsafe_code)]`.
- **Profiles:** `panic = "abort"` and `overflow-checks = true` in `dev` and `release`.
- **Warnings are errors in the gate only:** Cargo through `CARGO_BUILD_WARNINGS=deny` set by the
  recipes; CMake through the `gate` presets (`CMAKE_COMPILE_WARNING_AS_ERROR`,
  `CMAKE_LINK_WARNING_AS_ERROR`). Outside the gate a warning stays a warning.
- **Every cargo command in a recipe passes `--locked`.**
- **Compilers:** GCC on Linux; Homebrew clang (`/opt/homebrew/opt/llvm/bin/clang++`) on macOS arm64
  and the host; Apple clang (`/usr/bin/clang++`) on macOS x64. Every configure names its compiler,
  and the justfile exports the same `CC`/`CXX` to Cargo's build scripts.
- **C++20**, required, no extensions. Qt modules Core, Gui, Widgets, Test only.
- **Licence header**, two lines in the file's comment syntax, on every file that can hold one:
  `SPDX-License-Identifier: GPL-3.0-only` then `Copyright (c) 2026 Aryan Ameri`.
- **Global changes to the Mac:** only those already approved (Homebrew `qtbase`, `llvm`, `clazy`;
  Rust in `~/.cargo` and `~/.rustup` through mise; tools in mise's own directory). Never write to
  `~/.config/mise` or a shell profile; repo-local git configuration only.
- **Git:** work on the branch `stage/00-foundation`. Stage files by path, never `git add -A`.
  Every commit is `git commit -S`, with a Linux-kernel subject (`subsystem: imperative summary`,
  under 75 characters), a body wrapped at about 75 columns saying why, and exactly these two last
  lines, the second naming the model that wrote the commit:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:claude-5.5-opus
  ```

  No other AI attribution in commits, pull requests or issues. Push nothing, and contact no
  outside service on the project's behalf, until the developer says so.
- **Planted violations** are made in the working tree or on a local throwaway branch, observed,
  entered in the verification log of `docs/ANALYZER-CONFIG.md` (what was planted, the command,
  the exit status, the decisive output line), then discarded with `git restore` or by deleting the
  branch. None is committed to the stage branch, except the one in Task 18, which is reverted.
- **Measurements** of spec §19 are entered in the same verification log as each is answered.
  Where an answer blocks the design, stop and report to the developer; do not work around it.
- **Documents** are written in British English, in plain words.
- **Questions to the developer** go through the AskUserQuestion tool, never as prose.

## Review Focus

1. **The host's Qt is newer than CI's.** Homebrew moves to 6.12.2 or 6.13 before the pin does. A
   reasonable person expects the build to keep working above the minimum and `doctor` to say
   that the host differs from CI; a Qt below the minimum must fail at configure with CMake's
   message. Test added to Task 14 (doctor).
2. **A build outside the CMake path on a machine with no Qt.** A person who runs `cargo build -p
   zganda-cli` without `qmake` on `PATH` expects the CLI to build, since it links no Qt. Test
   added to Task 6.
3. **`just ci` on a worktree that was already dirty.** Uncommitted work of the developer's own
   must not fail the run; only a change made by a recipe may. Test added to Task 14.
4. **A checkout whose path contains a space.** Every recipe must quote its paths. Test added to
   Task 18 (the clean clone goes into a directory with a space in its name).
5. **No network.** The advisory database cannot be fetched. The `deny` check must fail, never pass
   on stale or missing data. Test added to Task 10.

---

## File structure

```text
.cargo/config.toml          registry cool-off; nothing about warnings
.clang-format               Qt's published style, adapted only by the header
.clang-tidy                 the groups of spec §8.4, every finding an error
.config/nextest.toml        profiles default (fast) and slow
.editorconfig  .gitattributes  .gitignore
.github/actionlint.yaml     the two runner labels (needs the developer's grant)
.github/workflows/          ci.yml  probe.yml  renovate.yml  stall.yml
AGENTS.md                   canonical agent file; CLAUDE.md is a symlink to it
ARCHITECTURE.md  README.md  LICENSE  LICENSES/  REUSE.toml  Brewfile
Cargo.toml  Cargo.lock      workspace, lint table, profiles, shared dependency versions
CMakeLists.txt              top level: Qt, CXX-Qt package, the bridge target, ui/
CMakePresets.json           dev/release/asan per platform, tidy-linux; build and test presets
cmake/ZgandaStrict.cmake    zganda_strict(<target>): warnings and Qt macros for our targets
clippy.toml  deny.toml  rustfmt.toml  justfile  mise.toml  renovate.json
crates/<name>/              Cargo.toml, src/lib.rs (src/main.rs for cli), tests as listed
crates/domain/clippy.toml   complete copy of the root file plus the banned lists
crates/session/clippy.toml  the same
fuzz/                       zganda-fuzz: lib (target bodies), fuzz_targets/, corpus/, tests/
ui/CMakeLists.txt  ui/src/{main.cpp,placeholder_window.h,placeholder_window.cpp}
ui/tests/{tst_placeholder_counter.cpp,tst_placeholder_window.cpp}
docs/ANALYZER-CONFIG.md  docs/TESTING.md  docs/DEPENDENCIES.md  docs/STANDARDS.md
```

The justfile keeps the dotNet shape: `set shell := ["mise", "exec", "--", "bash", "-euo",
"pipefail", "-c"]`; a variable `platform` (`linux`, `macos-arm64` or `macos-x64`, from `os()` and
`arch()`); `export CC` and `export CXX` per platform; `ci` runs two private lists, `_checks`
(`reuse workflows secrets versions mirror deny fmt-check analyse doc`) and `_gate` (`build
build-release lint test`). Each task adds its recipes to the right list.

---

### Task 1: Preconditions and the stage branch

**Files:** none changed until Step 4; then this plan and the spec are committed.

- [ ] **Step 1: Check that `main` holds the design documents.**

Run: `git -C /Users/admin/projects/jmap-world/zganda log --oneline -3 -- ARCHITECTURE.md`
Expected: one commit on `main` adding `ARCHITECTURE.md`, the umbrella, the old skeleton design
and the `.gitignore` change (spec §21). If there is none, ask the developer, through
AskUserQuestion, whether to make that commit now. Make it only on their word, staging exactly
`ARCHITECTURE.md`, `docs/superpowers/specs/2026-12-07-umbrella-design.md`,
`docs/superpowers/specs/2026-12-06-skeleton-app-design.md` and `.gitignore`, with the subject
`docs: add the architecture and the umbrella specification`.

- [ ] **Step 2: Cut the branch.**

Run: `git switch -c stage/00-foundation main`
Expected: `Switched to a new branch 'stage/00-foundation'`.

- [ ] **Step 3: Check the tools already present.**

Run: `mise --version; brew list --versions qtbase llvm clazy`
Expected: mise 2026.12.x; `qtbase 6.12.x`, `llvm 23.x`, `clazy 1.17.x`. Record the three in the
verification log when it exists (Task 2).

- [ ] **Step 4: Commit the spec and this plan.**

```bash
git add docs/superpowers/specs/2026-12-07-stage-00-foundation-design.md \
        docs/superpowers/plans/2026-12-07-stage-00-foundation.md
git commit -S   # subject: "docs: add the stage 0 design and plan"
```

---

### Task 2: Remove the Nim skeleton and pin the tools

**Files:**
- Delete: `src/`, `tests/`, `scripts/`, `config.nims`, `zganda.nimble`, `nimble.lock`,
  `nimalyzer.cfg`, `.nph.toml`, `docs/superpowers/plans/2026-12-06-skeleton-app.md`,
  `docs/superpowers/specs/2026-12-06-skeleton-app-design.md`
- Delete (untracked Nim output; list them first and delete only these): `.nimble/`, `nimcache/`,
  `bin/`, `testresults/`, `outputGotten.txt`, `nimble.paths`
- Rewrite: `mise.toml`, `.gitignore`, `REUSE.toml`, `Brewfile`, `.editorconfig`, `justfile`,
  `README.md` (a three-line placeholder until Task 16)
- Create: `docs/ANALYZER-CONFIG.md` (skeleton)

**Interfaces:**
- Produces: the justfile frame (`platform`, `CC`/`CXX`, `ci`, `_checks`, `_gate`), the recipe
  `reuse`, and the verification log every later task appends to.

- [ ] **Step 1: Delete the Nim files** with `git rm -r` for the tracked ones and `rm -r` for the
  listed untracked ones, after `ls` shows each is Nim output.

- [ ] **Step 2: Write `mise.toml`.** `[tools]` holds every pin of the Global Constraints, `uv`
  before `pipx:*`, Rust as `rust = { version = "1.100.1", components = "clippy,rustfmt,
  llvm-tools", profile = "minimal" }`. A top-level `min_version` names the mise release the
  workflows will install (the newest 2026.12.x on the day). `[env]` holds, each with a comment
  saying who reads it: `QT_MIN_VERSION = "6.12"`, `QT_VERSION = "6.12.1"`, `RUST_NIGHTLY =
  "nightly-YYYY-MM-DD"` (the newest dated nightly that `rustup toolchain install` accepts on the
  day), and `MACOSX_DEPLOYMENT_TARGET` set to the oldest macOS Qt 6.12 supports, from Qt's
  supported-platforms page. The last one is read by both CMake and the `cc` crate, which removes
  the deployment-target warning of spec §9 at its cause. No Nim entry and no `GIT_DEFAULT_HASH`
  remain.

- [ ] **Step 3: Install.**

Run: `mise install`
Expected: every tool installs. If uv fails mise's attestation check, hold uv at `0.13.7` as the
dotNet repository does, with its comment, and record a ruling. Never disable verification.

- [ ] **Step 4: Write the other files.**
  - `.gitignore`: SPDX header; `target/`, `build/`, `mise.lock`, `.claude/settings.local.json`,
    `.claude/worktrees/`, `.superpowers/`, `.remember/`, `fuzz/artifacts/`, `fuzz/coverage/`,
    `junit.xml`; keep `docs/superpowers/` tracked except `research/`, as today.
  - `Brewfile`: `qtbase`, `llvm`, `clazy`, with the comment that no recipe reads it.
  - `.editorconfig`: drop the Nim section; add `[*.rs]` indent 4; `[*.{cpp,h}]` indent 4;
    `[{CMakeLists.txt,*.cmake}]` indent 4.
  - `REUSE.toml`: the dotNet form. Code is no longer covered by glob. One annotation lists only
    what cannot hold a comment (`Cargo.lock`, `**/*.json`, `**/*.snap`,
    `**/proptest-regressions/**`, `fuzz/corpus/**`) as GPL-3.0-only; one gives `**/*.md`
    CC-BY-4.0 with `precedence = "override"`.
  - `justfile`: the frame described under "File structure", `default` (`just --list`) and
    `reuse` (`reuse lint`) in `_checks`.
  - `docs/ANALYZER-CONFIG.md`: headings from spec §16 (decisions, versions, files, on and why,
    left out and why, generated code, the gate, not enforced, pitfalls, verification log) and the
    log table: `| Date | Platform | What | Command | Result |`.

- [ ] **Step 5: Run the check.**

Run: `just reuse`
Expected: `Congratulations! Your project is compliant with version 3.3 of the REUSE Specification`.

- [ ] **Step 6: Plant a code file without the header.**

Run: `printf 'fn main() {}\n' > planted.rs && just reuse; echo "exit=$?"; rm planted.rs`
Expected: `exit=1`, naming `planted.rs`. Log it.

- [ ] **Step 7: Confirm Nim is gone.**

Run: `git ls-files | rg -i '\.(nim|nims|nimble)$|nimalyzer|nph'`
Expected: no output.

- [ ] **Step 8: Commit** every changed path by name.
Subject: `build: remove the Nim skeleton and pin the Rust and C++ tools`.

---

### Task 3: The workspace and the `domain` crate

**Files:**
- Create: `Cargo.toml`, `.cargo/config.toml`, `rustfmt.toml`, `clippy.toml`
- Create: `crates/domain/{Cargo.toml,clippy.toml,src/lib.rs,src/placeholder.rs}`

**Interfaces:**
- Produces, in `zganda_domain`:
  - `pub const UNIT: &str = "domain";`
  - `pub struct PlaceholderLabel` (`Debug, Clone, PartialEq, Eq`), with
    `pub fn parse(text: &str) -> Result<Self, PlaceholderLabelError>`,
    `pub fn from_utf8(bytes: &[u8]) -> Result<Self, PlaceholderLabelError>`,
    `pub fn as_str(&self) -> &str`, and `impl fmt::Display` writing the text unchanged.
  - `pub enum PlaceholderLabelError { Empty, TooLong { chars: usize }, ControlCharacter { index:
    usize }, NotUtf8 }` (`Debug, Clone, PartialEq, Eq`, `thiserror::Error`, not
    `#[non_exhaustive]`).
  - Rules: at least one character; at most 64 `char`s; no `char::is_control`. `index` counts
    `char`s. No trimming.

- [ ] **Step 1: Write the workspace.**
  - `Cargo.toml`: `[workspace]` with `resolver = "3"` and `members = ["crates/*"]`.
    `[workspace.package]`: `version = "0.0.0"`, `edition = "2024"`, `rust-version = "1.100"`,
    `license = "GPL-3.0-only"`, `publish = false`, and the metadata Clippy's `cargo` group asks
    for, inherited by each crate. `[workspace.dependencies]` is the only place a version is
    written (`thiserror`, `proptest`; each internal crate by `path`).
  - `[workspace.lints.rust]`, `[workspace.lints.clippy]`, `[workspace.lints.rustdoc]`,
    `[workspace.lints.cargo]`: the spec §7.2 proposal exactly. Groups at `warn` with `priority =
    -1`; the named lints at `warn`; the left-out lints at `allow`, each with a one-line comment
    giving the reason; Cargo's `unused_dependencies` at `warn`. Nothing at `forbid`.
  - `[profile.dev]` and `[profile.release]`: `panic = "abort"`, `overflow-checks = true`.
  - `.cargo/config.toml`: `[registry] global-min-publish-age = "7 days"`. No `build.warnings`.
  - `rustfmt.toml`: `style_edition = "2024"`.
  - `clippy.toml`: `allow-unwrap-in-tests = true`, `allow-print-in-tests = true`.

- [ ] **Step 2: Write `crates/domain`.** `Cargo.toml` with `description`, `[lints] workspace =
  true`, `thiserror` as a dependency and `proptest` as a dev-dependency. `clippy.toml`: the root
  file's lines, then `disallowed-methods` and `disallowed-types`, each entry with a `reason`:
  - methods: `std::fs::File::open`, `std::fs::File::create`, `std::fs::OpenOptions::open`,
    `std::fs::read`, `std::fs::read_to_string`, `std::fs::read_dir`, `std::fs::write`,
    `std::net::TcpStream::connect`, `std::net::TcpListener::bind`, `std::net::UdpSocket::bind`,
    `std::time::SystemTime::now`, `std::time::Instant::now`, `std::env::var`,
    `std::env::var_os`, `std::env::vars`, `std::env::args`, `std::thread::spawn`,
    `std::thread::Builder::spawn`, `std::process::Command::new`;
  - types: `std::collections::HashMap`, `std::collections::HashSet`.
  `src/lib.rs`: crate documentation, `#![forbid(unsafe_code)]`, `UNIT`, `mod placeholder` and its
  re-exports. The type and the error are declared with `todo!()` bodies so the tests compile.

- [ ] **Step 3: Write the failing tests** in `src/placeholder.rs`, `#[cfg(test)] mod tests`:

```rust
#[test]
fn parse_follows_the_rules() {
    let too_long = "a".repeat(65);
    let accented = "é".repeat(64);
    let cases = [
        ("zganda", Ok("zganda")),
        ("", Err(PlaceholderLabelError::Empty)),
        (too_long.as_str(), Err(PlaceholderLabelError::TooLong { chars: 65 })),
        (accented.as_str(), Ok(accented.as_str())),
        ("a\u{7}b", Err(PlaceholderLabelError::ControlCharacter { index: 1 })),
    ];
    for (input, expected) in cases {
        let got = PlaceholderLabel::parse(input);
        assert_eq!(got.as_ref().map(PlaceholderLabel::as_str), expected.as_ref().copied(),
                   "input {input:?}");
    }
}

#[test]
fn from_utf8_refuses_invalid_bytes() {
    assert_eq!(PlaceholderLabel::from_utf8(&[0xff]), Err(PlaceholderLabelError::NotUtf8));
}
```

  Beside the type, a `#[cfg(test)] pub(crate) fn any_label() -> impl
  Strategy<Value = PlaceholderLabel>` generator, and two properties:
  `display_then_parse_gives_the_label_back` (for any generated label, `parse(&label.to_string())
  == Ok(label)`) and `any_text_gives_a_label_or_an_error` (for any `String`, `parse` returns).
  A documentation example on `parse` shows one accepted and one refused input.

- [ ] **Step 4: Run them to see them fail.**

Run: `cargo nextest run -p zganda-domain --locked`
Expected: FAIL, each test panicking at `not yet implemented`.

- [ ] **Step 5: Implement** `parse`, `from_utf8` (`str::from_utf8` then `parse`), `as_str` and
  `Display`.

- [ ] **Step 6: Run the tests and the documentation example.**

Run: `cargo nextest run -p zganda-domain --locked && cargo test --doc -p zganda-domain --locked`
Expected: all pass. A failing property case leaves a file under
`crates/domain/proptest-regressions/`; commit it if one appears.

- [ ] **Step 7: Check under the gate's settings.**

Run: `CARGO_BUILD_WARNINGS=deny cargo clippy -p zganda-domain --all-targets --locked`
Expected: no finding. A finding is fixed in the code; one that would need unidiomatic code goes on
the list for Task 9, and the lint is not suppressed.

- [ ] **Step 8: Commit.** Subject: `domain: add the workspace and the domain placeholder`.

---

### Task 4: `session`, the library placeholders and `runtime`

**Files:**
- Create: `crates/session/{Cargo.toml,clippy.toml,src/lib.rs}`
- Create: `crates/{store,backend,imap,smtp,jmap,engine,runtime}/{Cargo.toml,src/lib.rs}`

**Interfaces:**
- Consumes: `zganda_domain::UNIT`.
- Produces:
  - `zganda_session`: `pub const UNIT: &str = "session";`; `pub enum PlaceholderMsg { Pressed }`;
    `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct PlaceholderModel` with a
    private `presses: u32` and `pub const fn presses(&self) -> u32`;
    `pub enum PlaceholderEffect { CountChanged(u32) }`;
    `#[must_use] pub fn update(model: PlaceholderModel, msg: PlaceholderMsg) ->
    (PlaceholderModel, Vec<PlaceholderEffect>)`. A press adds one, saturating at `u32::MAX`; an
    effect is produced only when the count changed. Tests build a model through
    `#[cfg(test)] pub(crate) const fn with_presses(presses: u32) -> PlaceholderModel`.
  - Each of `store`, `backend`, `imap`, `smtp`, `jmap`, `engine`: `pub const UNIT: &str` equal
    to its directory name.
  - `zganda_engine::units() -> [&'static str; 3]` = `[store::UNIT, backend::UNIT, UNIT]`.
  - `zganda_imap::units()`, `zganda_smtp::units()`, `zganda_jmap::units()` → `[&'static str; 2]`
    = `[backend::UNIT, UNIT]`.
  - `zganda_runtime`: `pub const UNIT: &str = "runtime";`; `#[derive(Debug, Default)] pub struct
    Runtime`, holding a `PlaceholderModel`; `pub fn press(&mut self) -> u32` (runs `update`,
    returns the count); `pub const fn count(&self) -> u32`; `pub fn units() -> Vec<&'static
    str>`, in this order with repeats dropped: `domain`, `session`, `engine::units()`,
    `imap::units()`, `smtp::units()`, `jmap::units()`, `runtime`.
- Dependencies, and only these: `engine` → `store`, `backend`; `imap`/`smtp`/`jmap` → `backend`;
  `runtime` → `domain`, `session`, `engine`, `imap`, `smtp`, `jmap`. `session` depends on nothing.

- [ ] **Step 1: Write the failing tests**, with `todo!()` bodies in place:

```rust
// crates/session/src/lib.rs
#[test]
fn presses_change_the_count_and_report_it() {
    let at_max = PlaceholderModel::with_presses(u32::MAX);
    let cases = [
        (PlaceholderModel::default(), 1, 1, vec![PlaceholderEffect::CountChanged(1)]),
        (PlaceholderModel::default(), 3, 3, vec![PlaceholderEffect::CountChanged(3)]),
        (at_max, 1, u32::MAX, vec![]),
    ];
    // for each: apply `presses` presses, collect every effect, assert count and effects
}

// crates/runtime/src/lib.rs
#[test]
fn units_cover_every_library_crate_once() {
    assert_eq!(units(), ["domain", "session", "store", "backend", "engine",
                         "imap", "smtp", "jmap", "runtime"]);
}

#[test]
fn a_press_reaches_the_session() {
    let mut runtime = Runtime::default();
    assert_eq!((runtime.press(), runtime.press(), runtime.count()), (1, 2, 2));
}
```

  Each of the six library crates
  gets one test: its `UNIT` equals its package name without the `zganda-` prefix
  (`env!("CARGO_PKG_NAME")`), and for `engine` and the protocols, `units()` in the order above.

- [ ] **Step 2: Run them to see them fail.**

Run: `cargo nextest run --workspace --locked`
Expected: FAIL at `not yet implemented` in `session` and `runtime`; the six `UNIT` tests already
pass, because a constant is its own implementation.

- [ ] **Step 3: Implement** `update` (`saturating_add`), `Runtime::press`, `Runtime::count` and
  `runtime::units` (a `Vec` that skips a name it already holds; no hash set).

- [ ] **Step 4: Run everything.**

Run: `cargo nextest run --workspace --locked && cargo test --doc --workspace --locked`
Expected: all pass.

- [ ] **Step 5: Check.**

Run: `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked`
Expected: no finding; otherwise as Task 3 Step 7.

- [ ] **Step 6: Commit.** Subject: `session: add the session, library and runtime placeholders`.

---

### Task 5: `cli`, printed through `runtime`

**Files:**
- Create: `crates/cli/{Cargo.toml,src/main.rs,tests/output.rs,tests/snapshots/}`

**Interfaces:**
- Consumes: `zganda_runtime::{Runtime, units}`.
- Produces: the binary `zganda-cli`. Its output is the line `zganda placeholder`, then one line
  `unit: <name>` per entry of `units()`, then `count: <n>` after one `Runtime::press`. It writes
  through `std::io::Write` on a locked `stdout` and returns `std::process::ExitCode` (failure if
  the write fails). `cli` depends on `runtime` only; `insta` is a dev-dependency.

- [ ] **Step 1: Write the failing test** `crates/cli/tests/output.rs`:

```rust
#[test]
fn prints_every_unit_and_the_count() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_zganda-cli"))
        .output().expect("the binary runs");
    assert!(out.status.success());
    insta::assert_snapshot!(String::from_utf8(out.stdout).expect("utf-8"));
}
```

- [ ] **Step 2: Run it to see it fail.**

Run: `cargo nextest run -p zganda-cli --locked`
Expected: FAIL (the binary prints nothing, so there is no snapshot to match).

- [ ] **Step 3: Implement `main`.**

- [ ] **Step 4: Accept the snapshot and run again.**

Run: `cargo insta test -p zganda-cli --accept --locked && cargo nextest run -p zganda-cli --locked`
Expected: PASS. Read the `.snap` file: eleven lines, in the order above, ending `count: 1`.

- [ ] **Step 5: Check.** As Task 4 Step 5.

- [ ] **Step 6: Commit** the crate and its snapshot. Subject:
  `cli: print the placeholder units through runtime`.

---

### Task 6: The bridge, the CMake build and the window

**Files:**
- Create: `crates/bridge/{Cargo.toml,build.rs,src/lib.rs,src/placeholder_counter.rs}`
- Create: `CMakeLists.txt`, `CMakePresets.json`, `ui/CMakeLists.txt`,
  `ui/src/{main.cpp,placeholder_window.h,placeholder_window.cpp}`,
  `ui/tests/{tst_placeholder_counter.cpp,tst_placeholder_window.cpp}`
- Modify: `Cargo.toml` (shared versions of `cxx`, `cxx-qt`, `cxx-qt-build`), `justfile`

**Interfaces:**
- Consumes: `zganda_runtime::Runtime`.
- Produces:
  - Package `zganda_bridge`: `crate-type = ["staticlib", "lib"]`, `links = "zganda_bridge"`;
    depends on `zganda-runtime`, `cxx`, `cxx-qt`; build-depends on `cxx-qt-build`. The build
    script runs `CxxQtBuilder::new().files(["src/placeholder_counter.rs"]).build()`.
  - The QObject `PlaceholderCounter` (backed by `PlaceholderCounterRust { count: u32, runtime:
    Runtime }`, `Default`) with `#[qproperty(u32, count)]` and `#[qinvokable] fn press(self:
    Pin<&mut Self>)`, which calls `Runtime::press` and sets `count`. C++ sees `count()`,
    `setCount`, `countChanged()` and `press()`. If CXX-Qt refuses `u32` for a property, use `i32`
    with `i32::try_from` and record a ruling.
  - The header `#include "zganda_bridge/src/placeholder_counter.cxxqt.h"`.
  - CMake targets: `zganda_bridge` (marked `SYSTEM`), `zganda_ui` (static library: the window),
    `zganda` (the program), `tst_placeholder_counter`, `tst_placeholder_window`.
  - `PlaceholderWindow : QMainWindow`, `explicit PlaceholderWindow(QWidget* parent = nullptr)`,
    holding one `PlaceholderCounter`, a `QPushButton` named `pressButton` and a `QLabel` named
    `countLabel` showing the count as a number, starting at `0`.
  - Presets: hidden `base` (Ninja, `binaryDir` `${sourceDir}/build/${presetName}`,
    `CMAKE_EXPORT_COMPILE_COMMANDS`), hidden `gate` (warnings and link warnings as errors), hidden
    compiler presets `linux` (`gcc`/`g++`), `macos-arm64` (Homebrew clang), `macos-x64` (Apple
    clang); visible `dev-<platform>` (Debug) and `release-<platform>` (Release), each inheriting
    `base`, `gate` and its compiler; build and test presets of the same names.
  - Recipes: `build` (`cargo build --workspace --locked`, then configure and build
    `dev-{{platform}}`), `build-release` (the same with `--release` and `release-{{platform}}`),
    `run`. Both builds set `CARGO_BUILD_WARNINGS=deny`. `build` and `build-release` join `_gate`.

- [ ] **Step 1: Write the top-level `CMakeLists.txt`.** `cmake_minimum_required(VERSION 3.25)`;
  C++20 required without extensions; `find_package(Qt6 6.12 REQUIRED COMPONENTS Core Gui Widgets
  Test)`; `qt_standard_project_setup(REQUIRES 6.12)`. Before `FetchContent_MakeAvailable`,
  declare Corrosion (`corrosion-rs/corrosion`, the commit of tag `v0.5.2`) and CXX-Qt's package
  (`KDAB/cxx-qt-cmake`, the commit of tag `0.10.0`), each `GIT_TAG <40-character commit>` with
  `# v0.5.2` or `# 0.10.0` after it; the first declaration wins, so ours pin Corrosion too. Find
  each commit with `git ls-remote <url> refs/tags/<tag>`. Then `cxx_qt_import_crate(MANIFEST_PATH
  Cargo.toml CRATES zganda_bridge LOCKED QT_MODULES Qt::Core)`, `set_target_properties(
  zganda_bridge PROPERTIES SYSTEM ON)`, `enable_testing()`, `add_subdirectory(ui)`.

- [ ] **Step 2: Write the fast C++ test first** `ui/tests/tst_placeholder_counter.cpp` (Qt Test,
  no window), with `ui/CMakeLists.txt` registering it with `LABELS fast`, `TIMEOUT 5` and
  `ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_FATAL_WARNINGS=1"`:

```cpp
void TestPlaceholderCounter::pressRaisesTheCountAndSignals()
{
    PlaceholderCounter counter;
    QSignalSpy spy(&counter, &PlaceholderCounter::countChanged);
    counter.press();
    counter.press();
    QCOMPARE(counter.getCount(), 2u);
    QCOMPARE(counter.property("count").toUInt(), 2u);
    QCOMPARE(spy.count(), 2);
}
```

  (Use whichever getter name CXX-Qt 0.10 generates; the throwaway build showed `getTotal()` for a
  property `total`.)

- [ ] **Step 3: Configure and build to see it fail.**

Run: `just build`
Expected: FAIL: the bridge crate or its header does not exist.

- [ ] **Step 4: Write the bridge crate** to the interface above. `src/lib.rs` has crate
  documentation and no `forbid(unsafe_code)`.

- [ ] **Step 5: Build and run the fast C++ test.**

Run: `just build && ctest --preset dev-$(just --evaluate platform) -L fast --output-on-failure`
Expected: `100% tests passed`.

- [ ] **Step 6: Write the slow window test** `ui/tests/tst_placeholder_window.cpp`, registered
  with `LABELS slow` and the same environment: find `pressButton` and `countLabel` by object
  name, check the label reads `0`, `QTest::mouseClick` the button, check it reads `1`. Run
  `ctest --preset dev-<platform> -L slow`; expected FAIL (no window yet).

- [ ] **Step 7: Write `PlaceholderWindow` and `main.cpp`** (a `QApplication`, one window, `show`,
  `exec`). Run the slow test again; expected PASS. Run `just run` once and press the button by
  hand: the label counts.

- [ ] **Step 8: Remove the toolchain warnings at their cause** (spec §9). With
  `MACOSX_DEPLOYMENT_TARGET` from `mise.toml`, the deployment mismatch should be gone: confirm
  in the build output. For `ignoring duplicate libraries: '-lSystem'`, find which side adds the
  second (`cargo rustc -p zganda_bridge -- --print native-static-libs` against the link line in
  `build/dev-macos-arm64/build.ninja`). For the `rust-objcopy` failure in `just build-release`,
  point Corrosion at rustup's proxy (`Rust_CARGO`/`Rust_COMPILER` set to `~/.cargo/bin/cargo` and
  `~/.cargo/bin/rustc`). A warning that can only be silenced, not removed, is entered under
  "Pitfalls" and on the checkpoint list; the gate presets stay as they are, so `build` stays red on
  macOS until the developer decides. Log each finding.

- [ ] **Step 9: Show the CLI builds with no Qt** (Review Focus 2).

Run: `env PATH="$(dirname "$(mise which cargo)"):/usr/bin:/bin" cargo build -p zganda-cli --locked --target-dir build/no-qt`
Expected: success, with no `qmake` reachable. Then `otool -L build/no-qt/debug/zganda-cli`
(`ldd` on Linux) lists only system libraries. Log it.

- [ ] **Step 10: Check the Rust side.** As Task 4 Step 5, now including `zganda_bridge`. Record
  any finding in generated code (expected: none, since Clippy skips macro output).

- [ ] **Step 11: Commit.** Subject: `bridge: link a Qt window to the runtime through CXX-Qt`.

---

### Task 7: The fast and slow groups

**Files:**
- Create: `.config/nextest.toml`
- Modify: `justfile`, `ui/CMakeLists.txt`

**Interfaces:**
- Produces the recipes `test` (in `_gate`), `test-slow` (filled in by Task 12) and `test-all`
  (`test` then `test-slow`), and the variable `slow_features := "zganda-cli/slow-tests"`.

- [ ] **Step 1: Write `.config/nextest.toml`.** `nextest-version = { required = "0.9.150" }`.
  `[profile.default]`: `slow-timeout = { period = "5s", terminate-after = 1 }`, `global-timeout =
  "120s"`, `retries = 1`, `flaky-result = "fail"`, `fail-fast = false`. `[profile.slow]`:
  `default-filter = "binary(slow)"`, `slow-timeout = { period = "60s", terminate-after = 10 }`,
  `global-timeout = "2h"`. The figures are the spec's starting figures; the developer sets the
  final ones at the checkpoint.

- [ ] **Step 2: Write `test`:** `cargo nextest run --workspace --locked`, then `cargo test --doc
  --workspace --locked`, then `ctest --preset dev-{{platform}} -L fast --output-on-failure`, each
  under `CARGO_BUILD_WARNINGS=deny`. It depends on `build` having run; it does not configure.

- [ ] **Step 3: Run it.**

Run: `just build && just test`
Expected: every Rust test and the fast C++ test pass. Record the wall time of each part.

- [ ] **Step 4: Plant the test violations, one at a time,** and log each:
  - a failing `assert_eq!` in `domain` and a failing `QCOMPARE` in the fast C++ test → `test`
    fails;
  - a fast Rust test that sleeps 6 s → nextest stops it at its limit, `test` fails;
  - `global-timeout = "1s"` with the suite as it is → `test` fails. Record nextest's exit status
    and message for this case (spec §19, "how does nextest exit");
  - a test that fails when the marker `std::env::temp_dir().join("zganda-flaky-probe")` is
    absent and creates it, so its first run fails and its retry passes → `test` fails as flaky
    (delete the marker afterwards);
  - a fast C++ test that sleeps 6 s → CTest's timeout fails it.

- [ ] **Step 5: Commit.** Subject: `test: add the fast and slow groups and their time limits`.

---

### Task 8: The first probe of the four runners

**Files:**
- Create: `.github/workflows/probe.yml` (on the stage branch; its final form comes in Task 13)

This answers early the questions that could reshape the design (spec §19, last paragraph):
whether CXX-Qt builds on Linux arm64 and with Qt 6.12, and whether mise and Qt reach each runner.

- [ ] **Step 1: Stop and ask the developer,** through AskUserQuestion, to create the remote (or to
  let you create it with `gh repo create`, naming visibility and owner) and to allow pushing
  `main` and scratch branches under `probe/`. Push nothing before the answer.

- [ ] **Step 2: Write `probe.yml`.** `on: push: branches: ["probe/**"]` and `workflow_dispatch`;
  `permissions: {}`; one job, `contents: read`, `cache-mode: none`, `timeout-minutes: 60`,
  `strategy.fail-fast: false`, matrix `include` of four entries `{platform, runner, qt-host,
  qt-arch}`: `linux` on `ubuntu-26.04` (`linux`, `linux_gcc_64`); `linux` on `ubuntu-26.04-arm`
  (`linux_arm64`, `linux_gcc_arm64`); `macos-x64` on `macos-26-intel` (`mac`, `clang_64`);
  `macos-arm64` on `macos-26` (`mac`, `clang_64`). Steps: `actions/checkout` with
  `persist-credentials: false`; `jdx/mise-action` with `version` from `min_version` and the
  `sha256` of that mise binary for the platform; `jurplel/install-qt-action` v4.5.0 with
  `version: 6.12.1`, `host`, `target: desktop`, `arch`, and `aqtsource:
  git+https://github.com/miurahr/aqtinstall.git@<40-character commit>` (the newest master commit
  that includes PR #1048; find it with `git ls-remote`); on `macos-26` only, `brew install llvm`;
  then `run: just build` and `run: just test`. Pin every action with `pinact run`.

- [ ] **Step 3: Push** `main`, then the stage branch's current commit as `probe/00-toolchain`.

- [ ] **Step 4: Read the four runs** (`gh run watch`, then `gh run view --log-failed`). For each
  runner record: mise install time and success; Qt install; the compiler used; configure, build
  and fast-test times; failures. A missing system library for Qt on Linux is added as an `apt-get
  install` step and recorded. If CXX-Qt cannot build on Linux arm64, or Qt cannot reach a runner,
  stop and report to the developer (spec §20).

- [ ] **Step 5: Delete the scratch branch** (`git push origin --delete probe/00-toolchain`) once
  the answers are logged.

- [ ] **Step 6: Commit** `probe.yml` and the log rows. Subject: `ci: add the probe workflow`.

---

### Task 9: The Rust lint set, settled on real code

**Files:**
- Modify: `Cargo.toml` (lint table), `clippy.toml` files if the settings need it, crate sources
  for real findings, `justfile`, `docs/ANALYZER-CONFIG.md`

**Interfaces:**
- Produces the recipes `lint` (`cargo clippy --workspace --all-targets --locked --features
  {{slow_features}}`, in `_gate`), `doc` (`cargo doc --workspace --no-deps --locked`, in
  `_checks`), `fmt` and the Rust half of `fmt-check` (`cargo fmt --all --check`, in `_checks`).
  All set `CARGO_BUILD_WARNINGS=deny`.

- [ ] **Step 1: Measure `pedantic` and `nursery`.** Run Clippy with every lint of both groups at
  `warn` over the workspace, with `--message-format=json`, and list each lint that fired, where,
  and whether the code was wrong or the lint asked for ceremony. Fix the code for each real
  finding. For each lint that asks for unidiomatic code, add it to the left-out list with its
  reason. Do the same for the spec's named lints that never fired: they stay on.

- [ ] **Step 2: Measure what the spec owes here:** how `wildcard_enum_match_arm` treats a foreign
  `#[non_exhaustive]` enum (in a scratch crate in the scratchpad, not in the repository); whether
  `build.warnings` fails `check`, Clippy and `cargo doc` alike; whether Cargo's
  `unused_dependencies` lint fires on a planted unused dependency; whether
  `global-min-publish-age` refuses a version younger than seven days (`cargo update -p <crate>
  --precise <a version published this week>` in a scratch copy). Log each.

- [ ] **Step 3: Write the three lists in `docs/ANALYZER-CONFIG.md`** (on as groups; on for a
  purpose; left out), each line with its reason, exactly as the manifest has them, and "Not
  enforced": a new crate's `forbid(unsafe_code)`; the banned lists catch common entry points,
  not every one.

- [ ] **Step 4: Run the recipes.**

Run: `just build lint doc fmt-check`
Expected: all pass.

- [ ] **Step 5: Plant the Rust violations, one at a time,** and log each (spec §18):

| Planted | Expected to fail |
| --- | --- |
| `let unused = 1;` in `domain` | `build` (rustc `unused_variables`) |
| `_ =>` arm on `PlaceholderLabelError` | `lint` (`wildcard_enum_match_arm`) |
| `.unwrap()` in non-test code | `lint` (`unwrap_used`) |
| `dbg!(1);` | `lint` (`dbg_macro`) |
| `#[allow(dead_code)]` on an item | `lint` (`allow_attributes`) |
| `unsafe {}` in `domain` | `build` (`forbid(unsafe_code)`) |
| `std::fs::read("x")`, `SystemTime::now()`, a `HashMap` in `session` | `lint` (banned lists) |
| an unused dependency in `store` | `build` or `lint` (Cargo's lint) |
| a dependency added to a manifest without updating `Cargo.lock` | `build` (`--locked`) |
| a Rust file laid out against rustfmt | `fmt-check` |
| `/// [missing]` in `domain` | `doc` (`broken_intra_doc_links`) |

- [ ] **Step 6: Commit.** Subject: `lint: settle the Rust lint set on the stage's code`.

---

### Task 10: Dependencies and crate edges

**Files:**
- Create: `deny.toml`
- Modify: `justfile` (`deny`, in `_checks`), `docs/ANALYZER-CONFIG.md`

- [ ] **Step 1: Write `deny.toml`** (cargo-deny version-2 schema):
  - `[graph] all-features = true`.
  - `[advisories]`: `yanked = "deny"`, `unsound = "all"`, `unmaintained` set so an unmaintained
    crate is at least reported (if the schema has no warning level for it, choose `"all"` and put
    the choice on the checkpoint list); no `ignore` entries.
  - `[licenses]`: `allow` holds `GPL-3.0-only` and only the licences the current graph contains
    (list them with `cargo deny list`); this is the proposal for the developer.
  - `[sources]`: `unknown-registry = "deny"`, `unknown-git = "deny"`.
  - `[bans]`: `wildcards = "deny"`, `allow-wildcard-paths = true` (path dependencies inside the
    workspace), `multiple-versions = "warn"`; `deny` entries with `wrappers`, one per row of the
    spec §7.5 table: `zganda-session` → `zganda-runtime`, `zganda_bridge`, `zganda-cli`;
    `zganda-store` → `zganda-engine`, `zganda-runtime`; `zganda-backend` → the three protocols,
    `zganda-engine`, `zganda-runtime`; each protocol and `zganda-engine` → `zganda-runtime`;
    `zganda-runtime` → `zganda_bridge`, `zganda-cli`; `zganda_bridge` and `zganda-cli` →
    `wrappers = []`; `cxx`, `cxx-qt` and every other crate of CXX-Qt → `zganda_bridge` plus the
    CXX-Qt crates that depend on them (from `cargo tree -i <crate> -e normal,build`); `tokio` →
    `wrappers = []`. Each entry has a `reason` naming the architecture's rule.

- [ ] **Step 2: Run it.**

Run: `just deny`
Expected: pass, with duplicate versions (`syn` 2 and 3) reported as warnings.

- [ ] **Step 3: Answer the two measurements** (spec §19): does a planted edge between two
  workspace crates fail; does an entry with `wrappers = []` refuse a dependent of `zganda-cli`
  without refusing `zganda-cli` itself. If either is no, stop: cargo-deny cannot express the
  edge, and spec §20 puts it to the developer. No check of our own is written.

- [ ] **Step 4: Plant, one at a time, and log:** `domain` depending on `tokio`; `jmap` on
  `store`; `engine` on `jmap`; `cli` on `zganda_bridge`; a dependency under a licence not on the
  list; a dependency from a git URL. Each → `deny` fails, naming the rule.

- [ ] **Step 5: Offline** (Review Focus 5).

Run: `HTTPS_PROXY=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 just deny; echo "exit=$?"`
Expected: non-zero, with a fetch error for the advisory database. If it passes on a cached
database, record that behaviour and put it on the checkpoint list: the spec says a failure to
fetch fails the check.

- [ ] **Step 6: Commit.** Subject:
  `deps: enforce licences, sources and crate edges with cargo-deny`.

---

### Task 11: C++ warnings, Qt strict mode and the analysers

**Files:**
- Create: `cmake/ZgandaStrict.cmake`, `.clang-format`, `.clang-tidy`
- Modify: `CMakeLists.txt`, `ui/CMakeLists.txt`, `CMakePresets.json` (`tidy-linux`), `justfile`,
  C++ sources for real findings, `docs/ANALYZER-CONFIG.md`

**Interfaces:**
- Produces `zganda_strict(<target>)`, applied to `zganda_ui`, `zganda` and both tests (never to
  `zganda_bridge`): `-Wall -Wextra -Wpedantic`, then `-Wconversion -Wsign-conversion -Wshadow
  -Wold-style-cast -Wnon-virtual-dtor -Wimplicit-fallthrough -Wformat=2
  -Wzero-as-null-pointer-constant`, with `-Wsuggest-override` (GCC and clang) and
  `-Winconsistent-missing-override` (clang only), each added only if the compiler accepts it
  (`check_cxx_compiler_flag`); definitions `QT_ENABLE_STRICT_MODE_UP_TO=0x060C00` and
  `QT_NO_CAST_FROM_ASCII`.
- Produces the recipe `analyse` (in `_checks`) and the C++ half of `fmt` and `fmt-check`
  (`clang-format --dry-run --Werror` over `git ls-files 'ui/*.cpp' 'ui/*.h'`).

- [ ] **Step 1: Apply `zganda_strict` and build** on the host with both macOS compilers (configure
  `dev-macos-x64` locally with Apple clang as well). Fix real findings. A named warning that
  fires only in `moc` output or Qt's headers is recorded and put on the checkpoint list, not
  silenced.

- [ ] **Step 2: Write `.clang-format`** from Qt's `_clang-format` at `qt/qt5` tag `v6.12.1`.
  Download it into its own new scratch directory, read it, check its licence, and copy it with our
  header added; if its licence is not ours, annotate it in `REUSE.toml` with its own licence
  instead. Format the C++ sources.

- [ ] **Step 3: Write `.clang-tidy`:** `Checks` turns on `bugprone-*`, `cert-*`,
  `clang-analyzer-*`, `concurrency-*`, `cppcoreguidelines-*`, `misc-*`, `modernize-*`,
  `performance-*`, `portability-*`, `readability-*` and turns off
  `modernize-use-trailing-return-type`; `WarningsAsErrors: '*'`; `HeaderFilterRegex` matching
  `/ui/` only; `SystemHeaders: false`. Add `tidy-linux` (clang, inherits `base` and `gate`) to the
  presets for CI.

- [ ] **Step 4: Write `analyse`.** On macOS it uses the `dev-<platform>` build's compile database
  (Homebrew clang already); on Linux it configures `tidy-linux`. It runs `clang-tidy -p <build
  dir>` over `git ls-files 'ui/*.cpp'`, then `clazy-standalone -p <build dir>
  --checks=level0,level1,level2 --extra-arg=-resource-dir=<that platform's clang
  -print-resource-dir>` over the same files. If clazy does not exit non-zero on a finding, find
  the option that makes it do so (spec §19); a wrapper that greps its output is not written.

- [ ] **Step 5: Run.**

Run: `just build analyse fmt-check`
Expected: pass. Record which tidy checks misfired on Qt code (parent ownership, `signals` and
`slots` sections, the generated header) and the proposed left-out entries with reasons.

- [ ] **Step 6: Plant, one at a time, and log:** an implicit narrowing (`int x = 3.5;` style
  through a variable) → `build`; `QString s = "bare";` → `build` (Qt's macro); a clang-tidy
  finding and a clazy finding (for example `qstring-allocations` or an old-style connect) →
  `analyse`; a C++ file laid out against clang-format → `fmt-check`.

- [ ] **Step 7: Write the C++ parts of `docs/ANALYZER-CONFIG.md`:** warnings, Qt macros on and
  left out (with the spec's reasons), tidy and clazy on and off, generated code (spec §8.5),
  "Not enforced" (`NOLINT` and pragmas), and the pitfalls (clazy's resource directory;
  `compare-member-check` crashes; `QT_NO_DEBUG_STREAM` breaks a CXX-Qt header).

- [ ] **Step 8: Commit.** Subject: `ui: settle the C++ warnings, Qt strict mode and analysers`.

---

### Task 12: The slow group, fuzzing and the on-request tools

**Files:**
- Create: `crates/cli/examples/abort_probe.rs`, `crates/cli/tests/slow.rs`
- Create: `fuzz/{Cargo.toml,src/lib.rs,fuzz_targets/label_from_utf8.rs,tests/corpus.rs}`,
  `fuzz/corpus/label_from_utf8/` (three seed files: `zganda`, an empty file, the byte `0xff`)
- Create: `crates/domain/benches/parse.rs`
- Modify: `Cargo.toml` (`members` gains `fuzz`; `criterion` and `libfuzzer-sys` versions),
  `crates/cli/Cargo.toml` (`[features] slow-tests = []`, `[[test]] name = "slow"
  required-features = ["slow-tests"]`), `crates/domain/Cargo.toml` (`criterion` dev-dependency
  with default features off, `[[bench]] harness = false`), `CMakePresets.json` (`asan-<platform>`),
  `justfile`

**Interfaces:**
- Consumes: `PlaceholderLabel::{from_utf8, parse}`.
- Produces:
  - `zganda_fuzz::label_from_utf8(data: &[u8])`: calls `PlaceholderLabel::from_utf8`; when it
    succeeds, asserts `parse(&label.to_string()) == Ok(label)`. The fuzz binary
    (`required-features = ["libfuzzer"]`, the feature enabling the optional `libfuzzer-sys`) is
    one line calling it. `[package.metadata] cargo-fuzz = true`.
  - Recipes: `test-slow` (nextest `--profile slow --features {{slow_features}}`; `ctest -L slow`
    in `dev-<platform>`; configure and build `asan-<platform>`, then every C++ test under it; each
    fuzz target for 30 s), `fuzz` (one target, `TIME` argument), `coverage`, `mutants`, `bench`.

- [ ] **Step 1: Write the corpus replay test** `fuzz/tests/corpus.rs`: for each file under
  `fuzz/corpus/label_from_utf8/`, call `zganda_fuzz::label_from_utf8`. With the lib's body still
  `todo!()`, run `cargo nextest run -p zganda-fuzz --locked`: FAIL. Implement the body: PASS. It
  runs in `just test`, since `test` uses `--workspace`.

- [ ] **Step 2: Run the fuzzer.**

Run: `just fuzz label_from_utf8 30`
Expected: the recipe installs `RUST_NIGHTLY` with rustup if missing, then `cargo
+"$RUST_NIGHTLY" fuzz run --features libfuzzer label_from_utf8 -- -max_total_time=30` ends with
no crash. If cargo-fuzz cannot build a crate that is a member of the workspace, record a ruling
and exclude `fuzz/` from the workspace (giving it its own `[workspace]`), with the corpus replay
run by `test` through `--manifest-path fuzz/Cargo.toml`.

- [ ] **Step 3: Write the abort test.** `examples/abort_probe.rs` spawns a thread that panics,
  joins it, then writes `survived` to stdout and returns. `tests/slow.rs`
  `panic_on_a_spawned_thread_aborts_the_process`: builds the example with `env!("CARGO")
  build --example abort_probe --locked` (the workspace's `dev` profile, so `panic = "abort"`),
  runs it, and asserts it was ended by signal 6 (`std::os::unix::process::ExitStatusExt`) and did
  not print `survived`. Run it first with `panic = "unwind"` set in a scratch edit of the profile:
  FAIL (it prints `survived`). Restore: PASS.

- [ ] **Step 4: Add `asan-<platform>`** presets: Debug, inheriting the compiler presets, with
  `-fsanitize=address,undefined -fno-omit-frame-pointer -fno-sanitize-recover=all` on our targets
  only, through `zganda_strict`'s sanitizer option. Run every C++ test under it.

- [ ] **Step 5: Run the whole slow group.**

Run: `just test-slow`
Expected: pass. Record its time.

- [ ] **Step 6: Measure the bridge's abort** (spec §18): add `panic!` to `press` in a scratch
  edit, run `build/dev-<platform>/ui/zganda` under `QT_QPA_PLATFORM=offscreen` with a timer that
  presses once (a scratch `main` edit), and record the exit status (expected 134, SIGABRT). For
  the other three platforms, push the same edits as the scratch branch `probe/00-abort`, with one
  extra step in that branch's copy of `probe.yml` that runs the program and prints its exit
  status; log the four results, delete the branch, discard the edits.

- [ ] **Step 7: Run the on-request tools once on `domain`** and log each: `just bench` (criterion,
  with the machine it ran on); `just coverage` (`cargo llvm-cov nextest --workspace --locked`,
  plus the C++ tests merged through `cargo llvm-cov show-env` and a clang build with
  `-fprofile-instr-generate -fcoverage-mapping`; if the merge fails, the recipe reports Rust only
  and the gap goes on the checkpoint list); `just mutants` (`cargo mutants -p zganda-domain
  --test-tool nextest`). Record what `overflow-checks` costs in the release build (criterion on a
  release build with and without it, the second in a scratch edit).

- [ ] **Step 8: Commit.** Subject: `test: add the slow group, fuzzing and on-request tools`.

---

### Task 13: The CI workflows

**Files:**
- Create: `.github/workflows/{ci.yml,renovate.yml,stall.yml}`, `.github/actionlint.yaml`,
  `renovate.json`
- Modify: `.github/workflows/probe.yml`

Read `ci.yml` of the dotNet repository and `renovate.yml`, `stall.yml` of deerlab first; copy
their structure, not their contents.

- [ ] **Step 1: Write `ci.yml`.** `on: push` (all branches) and `pull_request`; `permissions:
  {}`; `defaults.run.shell: bash`; concurrency as the dotNet file. Jobs:
  - `checks` (`ubuntu-26.04`, `timeout-minutes: 30`, `contents: read`): checkout with
    `fetch-depth: 0` and `persist-credentials: false`; mise; Qt (as probe); the apt packages the
    probe found plus `clazy`; then one step per `_checks` recipe, each exactly `run: just
    <recipe>`, with `GH_TOKEN: ${{ github.token }}` in `env` on the `workflows` and `secrets`
    steps only; then the worktree check (`git diff --exit-code && test -z "$(git status
    --porcelain --untracked-files=all)"`).
  - `gate` (`timeout-minutes: 45`, `contents: read`, `fail-fast: false`, the probe's matrix,
    `MISE_AUTO_INSTALL: "false"`, mise `install_args` naming only what the gate needs): checkout;
    mise; Qt; on `macos-26` only, `brew install llvm`; `run: just build`, `run: just
    build-release`, `run: just lint`, `run: just test`; the worktree check. The `test` step has
    its own `timeout-minutes`, which is the C++ fast group's budget in CI (spec §10.1).
  - `required`: the dotNet job, `needs: [checks, gate]`.
  No cache: the dotNet baseline; Task 18 records the times that would justify one.

- [ ] **Step 2: Bring `probe.yml` to its final form:** the same matrix and steps as `gate`, no
  `needs`, no secrets, `cache-mode: none`, ending with the worktree check.

- [ ] **Step 3: Write `renovate.yml` and `stall.yml`** after deerlab's: the App token step, the
  pinned Renovate action, `RENOVATE_REPOSITORIES` naming this repository, `cache-mode: none`, and
  each job guarded by `if: vars.ZGANDA_RENOVATE == 'enabled'`, so both are present and switched
  off until the developer supplies the App and its key (spec §21). `renovate.json`:
  `config:recommended`, `helpers:pinGitHubActionDigestsToSemver`, `minimumReleaseAge: "3 days"`,
  security updates not held, kernel-style commit subjects by manager (`build:` for mise and cargo,
  `ci:` for actions), the commit body ending with `Developed-by: Aryan Ameri
  <github@aryan.ameri.coffee>` and `Assisted-by: Renovate:renovate-{{{renovateVersion}}}`, and
  custom regex managers for `QT_VERSION` in `mise.toml` (`github-tags`, `qt/qtbase`), the two
  `GIT_TAG` pins in `CMakeLists.txt`, and the `aqtsource` commit.

- [ ] **Step 4: Write `.github/actionlint.yaml`** with the two `ubuntu-26.04` labels and a comment
  saying it awaits the developer's grant (spec §20); it goes on the checkpoint list.

- [ ] **Step 5: Pin and lint.**

Run: `pinact run && actionlint && zizmor --persona=auditor --no-config --no-ignores --strict-collection .`
Expected: every action pinned to a commit with a version comment; no finding from either linter.

- [ ] **Step 6: Commit.** Subject: `ci: add the gate, Renovate and stall workflows`.

---

### Task 14: The repository checks and `ci`

**Files:**
- Modify: `justfile`, every code and configuration file lacking the header, `REUSE.toml`

**Interfaces:**
- Produces the recipes `workflows`, `secrets`, `versions`, `mirror`, `doctor`, and `ci` with its
  worktree check.

- [ ] **Step 1: Headers.** Add the two-line header to every Rust, C++, CMake, TOML and YAML file,
  the justfile and the dot-files. Run `just reuse`; expected compliant.

- [ ] **Step 2: Write the recipes** (bash `[script]` recipes as in the dotNet justfile):
  - `workflows`: the dotNet recipe (token from `GH_TOKEN`, `GITHUB_TOKEN` or `gh auth token`;
    actionlint; zizmor as Task 13 Step 5; `pinact run --check --verify-comment`).
  - `secrets`: refuse a shallow clone, then `betterleaks git --ignore-gitleaks-allow --redact
    --verbose --no-color --no-banner --log-opts="--full-history --all" .`.
  - `versions`: fails, naming both files and values, unless (1) `find_package(Qt6 X` and
    `qt_standard_project_setup(REQUIRES X)` both equal `QT_MIN_VERSION`; (2) `QT_VERSION` is at or
    above `QT_MIN_VERSION` and in the same minor series; (3) `QT_ENABLE_STRICT_MODE_UP_TO` in
    `cmake/ZgandaStrict.cmake` encodes `QT_MIN_VERSION`; (4) every mise-action `version:` in the
    workflows equals `min_version`; (5) the version comment on the `cxx-qt-cmake` `GIT_TAG`
    equals the `cxx-qt` version in `Cargo.lock`; (6) the `aqtsource` commit is the same in
    `ci.yml` and `probe.yml`; (7) `rust-version` in `Cargo.toml` is the major and minor of the
    mise Rust pin. Values are read with `jq`, `sed` and `cargo metadata`.
  - `mirror`: the dotNet recipe, for two lists: `_checks` → job `checks`, `_gate` → job `gate`.
  - `doctor`: prints the tool versions mise resolves, the compilers the presets name, the Qt
    `qmake -query QT_VERSION` finds, and clazy's version; says when the host's Qt differs from
    `QT_VERSION`; fails if it is below `QT_MIN_VERSION`. Outside `ci`.
  - `ci`: the dotNet worktree-state comparison around `_checks` and `_gate`.

- [ ] **Step 3: Run the whole gate.**

Run: `just ci`
Expected: every recipe passes and the worktree is unchanged.

- [ ] **Step 4: A dirty worktree** (Review Focus 3).

Run: `printf 'note\n' > scratch-note.txt && just ci; echo "exit=$?"; rm scratch-note.txt`
Expected: `exit=0`.

- [ ] **Step 5: `doctor` against a newer host Qt** (Review Focus 1).

Run: `QT_VERSION=6.12.0 just doctor; echo "exit=$?"`
Expected: it says the host's Qt (6.12.1 or newer) differs from 6.12.0, and `exit=0`. Then
`QT_MIN_VERSION=6.99 just doctor` → non-zero, saying the host's Qt is below the minimum. Log both.

- [ ] **Step 6: Plant, one at a time, and log:** an action referenced by tag → `workflows`; a
  fabricated credential committed on a local throwaway branch, scanned there → `secrets` (delete
  the branch; it is never pushed); a recipe added to `_gate` with no step in `ci.yml` → `mirror`;
  a recipe that rewrites a tracked file, added to `_checks` → `ci` (worktree check); a Qt minimum
  changed in `CMakeLists.txt` alone → `versions`.

- [ ] **Step 7: Commit.** Subject: `build: add the repository checks and the ci recipe`.

---

### Task 15: The foundational libraries

**Files:**
- Create: `docs/DEPENDENCIES.md`
- Scratch only (branch `probe/00-libraries`, never merged): `crates/trial/`

- [ ] **Step 1: Build the trial crate** on a local branch cut from the stage branch: a workspace
  member `zganda-trial` depending on every library of spec §11.2 (`thiserror`, `tracing`,
  `tracing-subscriber`, `secrecy`, `serde`, `serde_json`, `jiff`, ICU4X's collator, normaliser
  and case-mapping crates, `url`, `indexmap`, `tokio` with `sync` only, `tokio-util`, `rustls`,
  `rustls-platform-verifier`), each used in a line or two, under the workspace lints. On that
  branch only, add `zganda-trial` to the `tokio` entry's wrappers in `deny.toml`.

- [ ] **Step 2: Measure on the host:** for each library, the crates it adds (`cargo tree -p
  zganda-trial -e normal --prefix none`, deduplicated, per library); its `unsafe` (count of
  `unsafe` blocks and functions in its sources under `~/.cargo/registry/src`, by a command in the
  scratchpad); build scripts and foreign code; licences; `just deny` and `just lint` on the
  branch.

- [ ] **Step 3: Push `probe/00-libraries`** (the developer allowed probe branches in Task 8), read
  the four runs, record them, delete the branch.

- [ ] **Step 4: Write `docs/DEPENDENCIES.md`:** the criteria of spec §11.1, one record per
  decision in the format of spec §11.1's last paragraph (decision and date, version and features,
  crates that use it, the figures per criterion, what was rejected and why, when to look again),
  the records for the libraries already admitted, a proposed record for each other line of §11.2,
  the front-runners of §11.3 and the refusals with their reasons.

- [ ] **Step 5: Commit** `docs/DEPENDENCIES.md` only. Subject: `docs: record the foundational
  libraries`.

---

### Task 16: The documents and the architecture changes

**Files:**
- Create: `docs/TESTING.md`, `docs/STANDARDS.md`
- Rewrite: `AGENTS.md` (becomes the file; `CLAUDE.md` becomes a symlink to it), `README.md`
- Modify: `docs/ANALYZER-CONFIG.md` (complete), `ARCHITECTURE.md`,
  `docs/superpowers/specs/2026-12-07-umbrella-design.md`

- [ ] **Step 1: `docs/TESTING.md`:** spec §10 in full: the two groups and how each is selected;
  the budgets as starting figures with the measured times beside them; flakiness; the tools table;
  the method (what a test asserts, randomness, files, properties, fuzzing, faults and crashes,
  doubles); the behaviours only the slow group covers; how tests are named and placed; which
  rows of §10.4 were shown and where (pointing at the verification log).

- [ ] **Step 2: `docs/STANDARDS.md`:** the register of rule 18 with REUSE 3.3, SPDX licence
  expressions, ISO C++20, the Rust 2024 edition and EditorConfig, each with its version and where
  the project meets it.

- [ ] **Step 3: `AGENTS.md`** under two hundred lines: the rules of umbrella §4, the
  architecture's principles by name, the commands (`just ci` before any claim of done, `just
  test-slow` at a stage's end), SPEC before PLAN before code, and the commit and pull-request
  rules copied verbatim from today's `CLAUDE.md`. Then:

```bash
git rm AGENTS.md                 # the old symlink to CLAUDE.md
git mv CLAUDE.md AGENTS.md       # keeps the history; then rewrite its content
ln -s AGENTS.md CLAUDE.md && git add CLAUDE.md
```

- [ ] **Step 4: `README.md`:** what the repository is, prerequisites (mise, Homebrew's
  `Brewfile` on macOS, Qt at or above the minimum elsewhere), the recipes, the platforms proven.

- [ ] **Step 5: Complete `docs/ANALYZER-CONFIG.md`:** decisions with "measured" beside each,
  versions, files, the gate's recipes and where each runs, the four platforms, every log row.

- [ ] **Step 6: Change `ARCHITECTURE.md`** exactly as spec §16 lists: the two §17 bullets; the
  §21 row; the bridge package name `zganda_bridge` in §6 with the reason; the §17 layer-direction
  row naming cargo-deny; the status line and the sentence opening §17 (the foundation exists;
  the four rows stage 0 owns have their evidence). Change the umbrella's §6.0 wording ("every
  Clippy group"; "each lint group and analyser check, one conflict at a time") to the curated set.

- [ ] **Step 7: Check.**

Run: `just reuse && rg -n 'Nim|nimble' AGENTS.md README.md docs/*.md`
Expected: compliant; no Nim mention outside history.

- [ ] **Step 8: Commit** in two commits: the documents (`docs: write the testing, standards and
  agent documents`) and the architecture with the umbrella (`docs: bring the architecture up to
  date with stage 0`).

---

### Task 17: The checkpoint

- [ ] **Step 1: Bring the batch to the developer** through AskUserQuestion, one question per
  item, each saying what was measured: the three Rust lint lists and the C++ equivalents (tidy
  left-outs, named warnings, clazy); `deny.toml` with its licence list and the `unmaintained`
  choice; each library of §11.2 with the trial build's figures; `docs/TESTING.md` and the
  budgets; the `actionlint.yaml` grant; every conflict of spec §20 that arose (toolchain warnings,
  clazy, `wildcard_enum_match_arm`, coverage merge, offline behaviour of `deny`); and whether to
  report the CXX-Qt hyphen pitfall upstream, from their account, with the text you propose.

- [ ] **Step 2: Rework** whatever they change, one commit per decision, each subject naming
  what changed (for example `lint: leave out <lint> as the developer decided`). Run `just ci`
  after each.

---

### Task 18: Close the stage

- [ ] **Step 1: The slow group on the host.**

Run: `just test-slow`
Expected: pass. Log it with its time.

- [ ] **Step 2: A clean clone, in a path with a space** (Review Focus 4).

Run: `git clone /Users/admin/projects/jmap-world/zganda "/private/tmp/claude-501/s/713062087652/scratchpad/clean clone" && cd "/private/tmp/claude-501/s/713062087652/scratchpad/clean clone" && git switch stage/00-foundation && mise trust && just ci`
Expected: every recipe passes. Log it.

- [ ] **Step 3: Stop and ask the developer** to allow pushing the stage branch and opening the
  pull request. On their word: `git push -u origin stage/00-foundation`, then `gh pr create` with
  a description of what the stage delivers and what was measured, and no AI attribution.

- [ ] **Step 4: Watch CI.** `checks`, the four `gate` jobs and `required` pass. Fix a failure by
  a new commit on the branch (rule 12), never by weakening a check. Log each runner's times; if a
  gate job exceeds about ten minutes, put a cache on the list for stage 1.

- [ ] **Step 5: Show CI failing.** Push one commit adding a `_ =>` arm on
  `PlaceholderLabelError`; see the four `gate` jobs and `required` fail; `git revert` it and push;
  see them pass. Log both runs. The fabricated credential is never pushed.

- [ ] **Step 6: The last log rows.** Every row of spec §19 has an answer; every planted violation
  of spec §18 has a row; `docs/ANALYZER-CONFIG.md` describes four platforms as measured. Commit
  (`docs: record the stage 0 measurements`), push.

- [ ] **Step 7: Report to the developer** that the stage meets spec §18, linking the pull
  request. An agent merges it only when the developer says so. Renovate is enabled by the
  developer after the merge; stage 1 begins by reading its first run.
