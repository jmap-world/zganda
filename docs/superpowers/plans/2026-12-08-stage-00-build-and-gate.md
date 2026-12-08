# Stage 0: Build and gate — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Nim skeleton with the Rust, QML and KDE repository every later stage builds
in, prove on macOS and Linux (both arm64) that the stack stands up, and prove that every gate
fails on the violation it exists for.

**Architecture:** A Cargo workspace of eleven crates carries one placeholder thread: a QML button
calls a CXX-Qt object, which sends an event to the runtime's one plain thread; `update` asks for
two effects, the router hands one to the engine's placeholder service and one to the render
helper over a pipe, and the changed fields return to the GUI thread through CXX-Qt's queue. The
KDE libraries are built from pinned tarballs by a Bun script into a prefix inside the checkout.
`just ci` is the gate on the host; GitHub Actions mirror it on `ubuntu-26.04-arm` and `macos-26`.

**Tech Stack:** Rust (stable, edition 2024), CXX-Qt, Qt 6.12 (Quick, Quick Test), KDE Frameworks
6.32, Kirigami Addons 1.16, Breeze 6.8, Bun with Bun Shell, Oxlint (with `tsrs`), Oxfmt,
cargo-nextest, cargo-deny, mise, just, REUSE, actionlint, zizmor, pinact, betterleaks, Renovate,
OrbStack.

**Spec:** `docs/superpowers/specs/2026-12-08-stage-00-build-and-gate-design.md` (approved
2026-12-08). Context: `ARCHITECTURE.md`; the umbrella
`docs/superpowers/specs/2026-12-07-umbrella-v2-design.md` §4 (rules) and §6.0;
`docs/superpowers/specs/2026-12-07-pivot-qml-crux-kirigami-design.md` Appendix A (the lint
classification); `docs/superpowers/research/pivot/spike-kde.md` (the KDE build recipe).

## How to work this plan

- **Branch.** Work on `stage-00-build-and-gate`, cut from `main` at 6c7e12f or later, in a
  worktree (superpowers:using-git-worktrees). This plan is the branch's first commit (rule 12).
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters, a body saying
  why, ending with exactly these two lines, signed with `git commit -S`, files staged by name:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution, no `Co-Authored-By`. Nothing is pushed until Task 18 says so.
- **Questions.** Anything this plan or the spec leaves to the developer goes to them through the
  question tool, one question at a time, each with its context. Nothing is decided on their
  behalf and listed for them to correct.
- **Stops.** A conflict of spec §23, a measurement of spec §22 that blocks the design, or a need
  for a library not listed under Global Constraints stops the task: report it to the developer
  and wait. Do not work around it (umbrella rule 2).
- **Host rules.** No global change to the Mac without the developer's word: nothing written to
  `~/.config/mise`, no `sudo`, no `brew install` (the developer runs `brew bundle`). Tools come
  from the project's `mise.toml`. `sudo` inside the OrbStack machine `zganda-linux` is allowed;
  it is a machine of this project.
- **Measurements and planted violations** are recorded as they happen, in the verification log
  of `docs/ANALYZER-CONFIG.md` (created in Task 1, filled by every task), one row each: date,
  machine (model, OS, CPU), what was run, what was seen.
- **Line width.** Documents are wrapped by hand at 100 columns (table rows and bare links
  excepted). British English.

## Global Constraints

- Platforms in the gate: macOS 26 on arm64 (host and `macos-26`), Ubuntu 26.04 on arm64
  (`ubuntu-26.04-arm` and OrbStack `zganda-linux`). Nothing x64, no Windows, no emulation.
- Licence header, first two comment lines of every file that can hold a comment:
  `SPDX-License-Identifier: GPL-3.0-only` and
  `SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>`. Documents are
  CC-BY-4.0 by `REUSE.toml` annotation; files that cannot hold a comment are annotated there.
- Dependencies approved with the spec, and no others: crates `cxx-qt`, `cxx-qt-lib`,
  `cxx-qt-build`, `cxx`, and `cc` only if the shim needs it; Bun development packages `oxlint`,
  `oxfmt`, `tsrs`, `@types/bun`. Any other need stops the task.
- No Node installed anywhere in the repository or on the host by this stage. Node runs only
  inside Renovate's pinned container image in CI. Amended by the developer at the checkpoint
  (2026-12-08): `mise.toml` sets `[settings] disable_tools = ["node"]`, hiding any Node a global
  mise configuration provides, and Oxlint and Oxfmt run through `bunx --bun`.
- Every tool version is written once, exactly, in `mise.toml` (the versions of the Pinned
  versions table below). Qt's version is `ZGANDA_QT_VERSION` in `mise.toml`; the host's Homebrew
  Qt must equal it exactly.
- Rust: stable only, pinned in `mise.toml`; no `rust-toolchain.toml`; edition 2024, resolver 3;
  `panic = "abort"` in every profile; every build `--locked`. Amended by the developer on
  2026-12-08 (spec §9.6): `overflow-checks = true` in `[profile.dev]` only; `[profile.release]`
  optimised in every sense (`overflow-checks = false`, `opt-level = 3`, `lto = "fat"`,
  `codegen-units = 1`, `debug = false`, `strip = "symbols"`).
- Warnings are errors in the gate only (`just ci` and CI), through Cargo's `build.warnings` and
  each other tool's own switch; plain warnings in everyday builds.
- Lints, as settled at the checkpoint (2026-12-08, spec §9.2): the six on trial are permanent;
  Clippy's `let_underscore_untyped`, `else_if_without_else`, `shadow_reuse`, `shadow_same`,
  `panic_in_result_fn`, `default_numeric_fallback` and `integer_division`, and rustc's
  `unused_results`, are on; `expect_used`, `unreachable`, `missing_copy_implementations`,
  `unused_crate_dependencies` and the rest of the off list stay off with their reasons.
  `skipLibCheck` is `false`. `.qmllint.ini` raises eight categories (ten settings,
  counting the two `Quick.` variants) to warnings, and `Shadow` for `crates/shell/qml`;
  `CompilerWarnings` stays off.
- `#![forbid(unsafe_code)]` in every crate but `zganda-shell` and `zganda-shim`, and, by the
  developer's decision of 2026-12-08, but the library of the test-only `zganda-test-abort`
  (spec §9.3).
- Nothing suppressed in source: no `#[allow]`, `#[expect]`, `#![allow]`, `cfg_attr(…allow…)`,
  `#[rustfmt::skip]`, `// qmllint disable`, Oxlint/ESLint disable comments, `oxfmt-ignore`,
  `prettier-ignore`, `@ts-ignore`, `@ts-expect-error`, `@ts-nocheck`, `clang-format off`,
  REUSE's ignore-block markers, `zizmor: ignore`, `shellcheck disable`, the inline allow comments
  of betterleaks and gitleaks, and no `.betterleaksignore`, `.gitleaksignore`, `.betterleaks.toml`,
  `.gitleaks.toml`. A granted exclusion lives in a tool's configuration.
- Supply-chain age: three days for Renovate (`minimumReleaseAge`), Bun (`minimumReleaseAge` in
  `bunfig.toml`) and Cargo's cooling-off setting.
- Fast group limits: 5 s per test, 2 min for the whole fast run, kept by the developer at the
  checkpoint (2026-12-08); one retry; a test that passes only on retry fails
  (`flaky-result = "fail"`). Slow group (the developer, 2026-12-08):
  10 min per test, 2 h for the whole slow run.
- macOS: every C++ compile with Homebrew's clang (`/opt/homebrew/opt/llvm/bin/clang`,
  `clang++`). Linux: GCC from the system.
- On Linux the KDE libraries are built for Wayland only. The `libX11` and `libxcb` that Qt's own
  prebuilt binaries load are accepted (the developer, 2026-12-08): unused under Wayland.
- The KDE prefix lives in `build/kde/prefix` (git-ignored), with a stamp.
- Crate package names `zganda-<name>`, directories `crates/<name>`. Binary names: `zganda` (the
  window), `zganda-cli`, `zganda-render`, and the test programs `zganda-test-qml`,
  `zganda-test-startup`, `zganda-test-abort`.

## Review Focus

1. **The helper binary is missing or not executable** beside the program: the window and the
   command line must stop with a clear message naming the path, not panic or hang. Pinned by
   `cli::slow::stops_without_its_helper` and `shell::slow::stops_without_its_helper`, and at the
   handle by the runtime's unit tests (a missing path, a file without execute permission, a
   directory); amended after the final review, which found the window opening instead.
2. **The helper dies or closes its pipe mid-exchange:** the runtime must turn it into an event
   the model records, not a panic (which would abort the whole program). Pinned by
   `runtime::slow::helper_that_exits_early_is_reported` (Task 7).
3. **The command line's output is a closed pipe** (`zganda-cli | head -c0`): it must exit with a
   non-zero status and no panic message. Pinned by `cli::slow::closed_stdout_exits_cleanly`
   (Task 7).
4. **A tarball in `build/kde/downloads` is truncated or corrupt** from an interrupted run: the
   driver must discard and fetch it again, never unpack it. Pinned by the planted
   `truncated-download` case in Task 4.
5. **Many presses before the first answer returns:** every press is processed, in order, and
   the GUI thread never blocks. Pinned by `runtime::slow::presses_are_processed_in_order`
   (Task 7).

## Pinned versions

Filled when this plan was written (2026-12-08); each is the newest release at least three days
old. A task that finds one has moved uses the newer one only if it is also three days old, and
records it.

| What | Version | mise key or where |
| --- | --- | --- |
| Rust (rustc, Clippy, rustfmt) | 1.100.1 | `rust` |
| cargo-nextest | 0.9.152 | `"aqua:nextest-rs/nextest/cargo-nextest"` |
| cargo-deny | 0.22.3 | `"aqua:EmbarkStudios/cargo-deny"` |
| Bun | 1.4.5 | `bun` |
| CMake | 4.5.1 | `"aqua:Kitware/CMake"` |
| Ninja | 1.13.2 | `"aqua:ninja-build/ninja"` |
| clang-format | 23.1.5 | `"pipx:clang-format"` (wheels for macOS and Linux arm64) |
| just | 1.59.0 | `"aqua:casey/just"` |
| uv | 0.13.13 | `"aqua:astral-sh/uv"` |
| reuse | 6.3.0 | `"pipx:reuse"` |
| actionlint | 1.7.12 | `"aqua:rhysd/actionlint"` |
| zizmor | 1.33.1 | `"aqua:zizmorcore/zizmor"` |
| pinact | 5.0.2 | `"aqua:suzuki-shunsuke/pinact"` |
| betterleaks | 1.10.1 | `"aqua:betterleaks/betterleaks"` |
| jq | 1.8.2 | `"aqua:jqlang/jq"` (the stall check's steps) |
| mise, in CI | 2026.12.3 | `MISE_VERSION` in each workflow |
| `oxlint` / `oxfmt` | 1.96.0 / 0.81.0 | `package.json` |
| `tsrs` | 7.1.0-beta.tsrs9 | `package.json`; no stable release exists; pinned at its beta by the developer's decision of 2026-12-08 |
| `@types/bun` | 1.4.5 | `package.json` |
| `cxx-qt`, `cxx-qt-lib`, `cxx-qt-build` | git `https://github.com/KDAB/cxx-qt`, rev `2e0365c0a18e216b408c484d7a8d80360ddce839` | the merge of the issue 1508 fix, unreleased; taken from git by the developer's decision of 2026-12-08, the one git source `deny.toml` allows |
| `cxx` / `cc` | 1.0.205 / 1.13.0 | crates.io |
| Qt | 6.12.1 | `ZGANDA_QT_VERSION`; Homebrew on the host, the installer in CI |
| KDE Frameworks (and Extra CMake Modules) / Plasma (Breeze) / Kirigami Addons | 6.32.0 / 6.8.4 / 1.16.2 | `kde/pins.toml` |
| aqtinstall | Amended (the developer, 2026-12-08, at the checkpoint): the release 3.3.0, named by install-qt-action's `aqtversion: "==3.3.0"` and moved by Renovate's PyPI manager. First written as `master` at `4c759852b1108cc801d8e24979136b895b5155d4` | First written: "v3.3.0 cannot fetch Qt 6.12; support merged 2026-11-22". The release was then seen fetching Qt 6.12.1 for macOS and Linux arm64. |
| `actions/checkout` | v7.0.1 `3d3c42e5aac5ba805825da76410c181273ba90b1` | |
| `actions/cache` | v6.1.0 `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` | |
| `jdx/mise-action` | v5.5.0 `7e2b3c3d1450331892809a84e22e30e3f52c1e92` | |
| `actions/create-github-app-token` | v3.4.0 `f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc` | |
| `jurplel/install-qt-action` | v4.5.0 `b344308e4483fc892e0d27b3cd1b173ebdd95f06` | with `aqtversion: "==3.3.0"` (amended, 2026-12-08; first written as `aqtsource` at the aqtinstall commit) |
| `renovatebot/github-action` | v48.0.1 | commit SHA looked up by `pinact run` in Task 14 |
| Renovate image | `ghcr.io/renovatebot/renovate:45.15.3` | pinned by digest in Task 14 |

## File structure

```text
.cargo/config.toml            build.warnings, cooling-off; nothing platform-specific
.config/nextest.toml          profiles default (fast) and slow
.github/workflows/            ci.yml, probe.yml, slow.yml, renovate.yml, stall.yml
.github/actionlint.yaml       runner labels only, if actionlint needs them (spec §23)
.github/renovate/             check-managers.js and its two bad fixtures (copied from divbast)
AGENTS.md  CLAUDE.md -> AGENTS.md
ARCHITECTURE.md  README.md  Brewfile  LICENSE  LICENSES/  REUSE.toml
Cargo.toml  Cargo.lock        workspace, [workspace.lints], profiles
clippy.toml                   root: test relaxations, allowed-duplicate-crates
deny.toml  rustfmt.toml  .clang-format (copied from ECM's tarball)
justfile  mise.toml  renovate.json
package.json  bun.lock  bunfig.toml  tsconfig.json  .oxlintrc.json  .oxfmtrc.json
kde/pins.toml                 one [[package]] per tarball, in build order
kde/linux-packages.txt        Ubuntu packages the Linux build needs, one per line
tools/
  kde.ts                      `build` (default), `check`, `pin`
  versions.ts  mirror.ts  no-cpp.ts  suppressions.ts
  lib.ts                      shared: finding(), readTracked()
crates/
  domain/ kit/ app/ store/ backend/ engine/   placeholders; the pure three carry clippy.toml
  runtime/                    thread, router, helper process
  render/                     binary zganda-render
  cli/                        binary zganda-cli
  shim/                       src/lib.rs, cpp/refusing_factory.{h,cpp}, build.rs
  shell/                      build.rs, src/main.rs, src/lib.rs (run), src/object.rs,
                              src/kde.rs (declarations), qml/Main.qml, src/bin/*.rs (test programs),
                              tests/qml/tst_*.qml, tests/slow.rs
docs/ANALYZER-CONFIG.md  docs/STANDARDS.md  docs/PLATFORMS.md  docs/REGISTER.md
build/                        git-ignored: kde/downloads, kde/src, kde/build, kde/prefix
```

Removed: `src/`, `tests/`, `scripts/`, `config.nims`, `zganda.nimble`, `nimble.lock`,
`nimble.paths`, `nimalyzer.cfg`, `.nph.toml` if present, `bin/`, and the untracked `.nimble/`,
`nimcache/`, `testresults/`, `outputGotten.txt`.

**Placeholder names** (each says it is one; the stage that owns the crate deletes it):

| Crate | Items |
| --- | --- |
| `zganda-domain` | `PlaceholderCount(u32)`, `PlaceholderCount::parse(&str) -> Result<PlaceholderCount, PlaceholderError>`, `PlaceholderError::{Empty, NotANumber}` |
| `zganda-kit` | `PlaceholderKitItem` (a unit struct with `Debug, Clone, Copy, PartialEq, Eq`) |
| `zganda-app` | `Event::{Pressed, ServiceAnswered(u32), HelperAnswered(u64), HelperFailed(String)}`, `Effect::{AskService, AskHelper(Vec<u8>)}`, `Model` (private fields), `ViewModel { service_answer: Option<u32>, helper_bytes: Option<u64>, helper_error: Option<String> }`, `update(&mut Model, Event) -> Vec<Effect>`, `view(&Model) -> ViewModel`, `PLACEHOLDER_PAYLOAD: &[u8] = b"zganda"` |
| `zganda-store` | `placeholder_number() -> u32` returning `42` |
| `zganda-backend` | `PlaceholderBackend` (unit struct) |
| `zganda-engine` | `PlaceholderService`, `PlaceholderService::answer(&self) -> u32` (asks `zganda-store`) |
| `zganda-runtime` | `RuntimeHandle::start(helper: PathBuf, on_change: Box<dyn Fn(ViewModel) + Send>) -> Result<RuntimeHandle, RuntimeError>`, `RuntimeHandle::send(&self, Event)`, `RuntimeHandle::stop(self)`, `RuntimeError::{HelperMissing(PathBuf), ThreadFailed}`, `helper_path_beside_current_exe() -> Result<PathBuf, RuntimeError>` |
| `zganda-shell` | QML type `ZgandaShell` (module `org.zganda.shell`) with invokable `press()` and properties `serviceAnswer: i32` (-1 until answered), `helperBytes: i64` (-1 until answered), `helperError: QString`; `pub fn run(paths: StartupPaths) -> ExitCode` |

---

## Phase A: The repository

### Task 1: Branch, remove the Nim skeleton, tools and licences

**Files:**
- Create: `docs/ANALYZER-CONFIG.md` (skeleton: the headings of spec §18 and an empty
  verification log table `| Date | Machine | Run | Seen |`), new `mise.toml`, new `justfile`,
  `Brewfile`
- Modify: `.gitignore` (drop every Nim entry; add `build/`, `target/`, `node_modules/`),
  `REUSE.toml`, `.editorconfig`, `.gitattributes` (headers)
- Delete: every Nim file listed under File structure

**Interfaces:**
- Produces: `mise.toml` with the tools of spec §14 at the Pinned versions; `[env]` entries
  `ZGANDA_QT_VERSION`, `ZGANDA_KDE_PREFIX = "{{config_root}}/build/kde/prefix"`, and on macOS only
  `CC`/`CXX` pointing at Homebrew's clang; recipes `default` (`just --list`), `doctor`, `reuse`.

- [ ] **Step 1: Cut the branch; commit this plan and the spec's two amendments**

The developer decided two things on 2026-12-08 while this plan was written; the spec records
them in the same commit as the plan: in §3 two rows ("`tsrs` pinned at its beta, there being
no stable release"; "CXX-Qt's crates from git at the merge of the issue 1508 fix, the one git
source `deny.toml` allows, until a release carries it"), and in §9.5's Sources row "crates.io
only, but for that one grant".

```bash
git switch -c stage-00-build-and-gate main
git add docs/superpowers/plans/2026-12-08-stage-00-build-and-gate.md \
        docs/superpowers/specs/2026-12-08-stage-00-build-and-gate-design.md
git commit -S   # "docs: plan stage 0, build and gate", body and the two trailers
```

- [ ] **Step 2: Remove the Nim skeleton**

`git rm -r` the tracked Nim files; delete the untracked ones. Expected: `git ls-files | grep -E
'\.(nim|nims|nimble)$'` prints nothing.

- [ ] **Step 3: Write `mise.toml`, `Brewfile` and the `justfile`'s first recipes**

- `mise.toml`: header, `[tools]` exactly as the Pinned versions table (backend keys quoted, one
  comment line per tool saying why), `[env]` as in Interfaces. The macOS-only `CC`/`CXX` use a
  Tera condition on `os()`; on Linux the variables must be **absent, not empty** (check with
  `mise env | grep -E '^(export )?CXX?='` in `zganda-linux` in Task 5; an empty value breaks the
  `cc` crate).
- `Brewfile`: `qtbase`, `qtdeclarative`, `qtshadertools`, `qtsvg`, `llvm`, each with a comment.
- `justfile`: `set shell := ["mise", "exec", "--", "bash", "-euo", "pipefail", "-c"]`; a comment
  line above every recipe; `default` lists recipes; `doctor` prints, for each, what the
  repository pins and what the host has: Qt (`qmake -query QT_VERSION` against
  `ZGANDA_QT_VERSION`, exact), Homebrew's clang present on macOS, the KDE prefix's stamp
  (`bun tools/kde.ts check`, from Task 4 on), and exits non-zero on any difference.

Run: `mise install && just doctor`. Expected: Qt line reports `6.12.1 = 6.12.1` (or the pinned
version), exit 0 apart from the KDE line, which reports the prefix missing.

- [ ] **Step 4: Narrow `REUSE.toml`; header every remaining file; plant the first violation**

`REUSE.toml` keeps annotations only for files that cannot hold a comment (`Cargo.lock`,
`bun.lock`, `*.json`, `kde/linux-packages.txt`, `LICENSE`) and for `docs/**` and `**/*.md`
(CC-BY-4.0). Every other tracked file gets the two-line header, replacing any
`Copyright (c)` form. Recipe `reuse: reuse lint`.

Create `tools/planted.ts` holding only `export {};` and no header. Run: `just reuse`.
Expected: FAIL naming it. Delete it, run again.
Expected: PASS. Record both in the verification log.

- [ ] **Step 5: Commit**

`git add` each changed file by name; commit `build: replace the Nim skeleton with the Rust
toolchain` (body: why, the trailers).

### Task 2: The OrbStack Linux machine

**Files:**
- Create: `kde/linux-packages.txt` (start with `build-essential`, `libgl-dev`,
  `libxkbcommon-dev`; CMake and Ninja come from mise; Task 5 adds what the build needs),
  `docs/PLATFORMS.md` (the table of spec §20)

**Interfaces:**
- Produces: OrbStack machine `zganda-linux`, Ubuntu 26.04 arm64, with mise and the repository's
  tools, and Qt at `ZGANDA_QT_VERSION` installed by aqtinstall into `~/Qt` inside the machine.

- [ ] **Step 1: Create the machine** (the developer granted this on 2026-12-08)

```bash
orb create ubuntu:26.04 zganda-linux     # arm64 is the default on Apple silicon; no emulation
orb -m zganda-linux uname -m             # Expected: aarch64
```

The existing `divbast-podman` machine is not touched.

- [ ] **Step 2: Install mise inside it, from its signed release, and the repository's tools**

The checkout is reached through OrbStack's mount of the Mac's home; work inside the machine from
the worktree path. Run `mise trust && mise install` there. Expected: every tool of `mise.toml`
installs for linux-arm64; any that does not is a finding for spec §22 (aqua packages).

- [ ] **Step 3: Install Qt with the installer at the pinned commit**

Inside the machine, with `uv tool run --from "git+https://github.com/miurahr/aqtinstall@<pinned
commit>" aqt install-qt linux_arm64 desktop <ZGANDA_QT_VERSION> linux_gcc_arm64 -m
qtshadertools`, or the release if the Pinned versions table says a release suffices (amended,
2026-12-08: it does; `zganda-linux` was installed from the commit before the release 3.3.0 was
seen fetching the same Qt). Expected:
`~/Qt/<version>/gcc_arm64/bin/qmake -query QT_VERSION` prints the pinned version. Record which
form worked (spec §22, "Does the installer fetch Qt…"); a failure here is spec §23's conflict:
stop and report.

- [ ] **Step 4: Record and commit**

Record the machine (OrbStack version, Ubuntu release, CPU) in the verification log. Commit
`kde/linux-packages.txt` and `docs/PLATFORMS.md` (`build: add the Linux arm64 build machine`).

### Task 3: Bun, Oxlint and Oxfmt

**Files:**
- Create: `package.json` (private, `"type": "module"`, `devDependencies`: exactly `oxlint`,
  `oxfmt`, `tsrs`, `@types/bun` at the pinned versions, `"trustedDependencies": []`), `bun.lock`,
  `bunfig.toml` (`[install] minimumReleaseAge = 259200` seconds, i.e. three days, with a comment),
  `tsconfig.json` (the strict flags of spec §12, `"types": ["bun"]`, `"noEmit": true`),
  `.oxlintrc.json`, `.oxfmtrc.json`, `tools/lib.ts`
- Modify: `justfile` (recipes `setup`, `scripts`, `fmt`, and the Oxfmt part of `fmt-check`)

**Interfaces:**
- Produces: `tools/lib.ts` exporting
  `finding(file: string, line: number | undefined, what: string): string` (formats
  `file:line: what` or `file: what`) and `readTracked(): Promise<string[]>` (runs
  `git ls-files -z` through Bun Shell, splits on NUL, fails the process if git fails).
- Recipes: `setup: bun install --frozen-lockfile`; `scripts: bunx oxlint --type-aware
  --type-check --deny-warnings tools/`; `fmt-check` runs `bunx oxfmt --check` over TypeScript,
  JSON, TOML and YAML (not Markdown).

- [ ] **Step 1: Write the failing check: a type error and a lint finding in a script**

Create `tools/lib.ts` with the two exports and, temporarily, `const n: number = "x";` and an
unused variable. Run: `just setup && just scripts`. Expected: FAIL, naming the type error and the
unused variable. If Oxlint, Oxfmt or `tsrs` will not run without Node, stop: spec §23.

- [ ] **Step 2: Configure Oxlint by the spec's rule**

`.oxlintrc.json`: every category Oxlint offers is classified, on unless a stated reason puts it
off; `typescript/ban-ts-comment` on; `options.reportUnusedDisableDirectives` on. Each off-rule's
reason goes in `docs/ANALYZER-CONFIG.md` (the file is JSON and cannot hold it). Remove the
planted lines. Run `just scripts`. Expected: PASS.

- [ ] **Step 3: Oxfmt**

`.oxfmtrc.json`: Oxfmt's defaults, `printWidth` 100. Plant a badly laid-out `package.json`. Run
`just fmt-check`. Expected: FAIL naming it. `just fmt`, then `just fmt-check`. Expected: PASS.
Plant a package in `package.json` without updating the lock; run `just setup`. Expected: FAIL
(frozen lock). Revert. Record all three.

- [ ] **Step 4: Commit** (`tools: add Bun with Oxlint and Oxfmt for the scripts`).

### Task 4: The KDE driver and pin table

**Files:**
- Create: `kde/pins.toml`, `tools/kde.ts`
- Modify: `justfile` (`kde`, and `_kde-current` used by later recipes), `.gitignore` (already
  has `build/`)

**Interfaces:**
- `kde/pins.toml`: one `[[package]]` per tarball, in build order, with keys `name`, `series`
  (`"frameworks"`, `"plasma"` or `"kirigami-addons"`), `version`, `sha256`, `cmake` (options on
  every platform), `cmake_macos`, `cmake_linux`; above each `version` line a comment
  `# renovate: datasource=gitlab-tags registryUrl=https://invent.kde.org depName=<group>/<name>`
  (`frameworks/…`, `plasma/breeze`, `libraries/kirigami-addons`).
- Download addresses are derived, never stored:
  `https://download.kde.org/stable/frameworks/<major.minor>/<name>-<version>.tar.xz`,
  `https://download.kde.org/stable/plasma/<version>/<name>-<version>.tar.xz`,
  `https://download.kde.org/stable/kirigami-addons/<name>-<version>.tar.xz`.
- `bun tools/kde.ts build` (default): for each package, in order: reuse
  `build/kde/downloads/<file>` if its SHA-256 equals the table's, else delete it and fetch it
  again, and refuse (exit 1, naming file, expected and found) if the fresh download does not
  match; unpack into `build/kde/src/<name>-<version>`; configure with CMake + Ninja into
  `build/kde/build/<name>` using the spike's common options (spike-kde.md, "Build recipe"),
  `CMAKE_PREFIX_PATH` = prefix plus Qt's prefix (`qmake -query QT_INSTALL_PREFIX`), the
  compiler from `CC`/`CXX` when set; build; install into `ZGANDA_KDE_PREFIX`.
  Before starting it compares the stamp (below) and does nothing if it matches; if it differs
  it deletes the prefix and builds all.
- Stamp, written last: `<prefix>/zganda-pins.toml` (a byte copy of `kde/pins.toml`) and
  `<prefix>/zganda-stamp.txt` with lines `qt-version=`, `qt-prefix=`, `compiler=` (first line of
  `${CXX:-c++} --version`), `platform=` (`uname -sm`).
- `bun tools/kde.ts check`: exit 0 if the stamp matches, else exit 1 with
  `KDE prefix is <missing|stale: what differs>; run \`just kde\``.
- `bun tools/kde.ts pin`: for each package, fetch `<derived url>.sha256`, take its first field,
  and rewrite that package's `sha256` line; used by Renovate (Task 14).
- Recipes: `kde: bun tools/kde.ts build`; `_kde-current: bun tools/kde.ts check`.

- [ ] **Step 1: Write the pin table**

Rows 1 to 16 of spike-kde.md's table with their extra options, Extra CMake Modules first (series
`frameworks`, name `extra-cmake-modules`), and **without** `kcodecs` and `kconfigwidgets` (spec
§7.1: added back only if a later step finds something needs them). Versions from the Pinned
versions table; each `sha256` from KDE's published `.sha256` file, by running `bun tools/kde.ts
pin` once Step 3 exists (write zeros first).

- [ ] **Step 2: Write the failing check: a wrong checksum**

With the driver's fetch-and-verify written and `sha256` of `kconfig` set to zeros, run
`just kde`. Expected: FAIL before anything is unpacked: `kconfig-…tar.xz: expected 000…, found
<sha>`. Record. Then the **Review Focus 4** case: truncate a correct download in
`build/kde/downloads` to half its size and run `just kde`. Expected: the file is fetched again
and the build proceeds. Record.

- [ ] **Step 3: Implement `pin`, `build` and `check` as specified; run `bun tools/kde.ts pin`**

Expected: every `sha256` filled; `git diff kde/pins.toml` shows only `sha256` lines.

- [ ] **Step 4: Build on the host**

Run: `time just kde`. Expected: exit 0; `build/kde/prefix/lib/qml/org/kde/kirigami` exists;
`just doctor` reports the stamp current. Record the cold time (spec §22). Run `just kde` again.
Expected: returns at once, building nothing. Record which of the built libraries link
Qt's private modules (`otool -L` on each `.dylib`, looking for `Private`), for spec §22. Change
one CMake option in the table, run `bun tools/kde.ts check`. Expected: exit 1, "stale". Revert.

- [ ] **Step 5: Run `just scripts` and `just fmt-check`; commit** (`build: build the KDE
  libraries from pinned tarballs`).

### Task 5: The KDE build on Linux, Wayland only

**Files:**
- Modify: `kde/pins.toml` (`cmake_linux` options), `kde/linux-packages.txt`,
  `docs/PLATFORMS.md`

- [ ] **Step 1: Build in `zganda-linux`**

Inside the machine: `sudo xargs -a kde/linux-packages.txt apt-get install -y`, then `just kde`
with `QMAKE` pointing at the Qt of Task 2. Expected at first: FAIL at some library's configure
step naming a missing system package or an X11 dependency.

- [ ] **Step 2: Make it pass, Wayland only**

For each failure: a missing development package is added to `kde/linux-packages.txt`; an X11
dependency is switched off with that library's own CMake option in `cmake_linux` (for example
KWindowSystem's and Breeze's X11 options; read each library's `CMakeLists.txt` for the exact
name). A further tarball (such as `plasma-wayland-protocols`) is added to the pin table. A
library that cannot build without X11 stops the task: spec §23. Repeat until `just kde` passes.

- [ ] **Step 3: Record and commit**

Record the cold build time on this machine, and the list of packages, in `docs/PLATFORMS.md`
(the row "What the KDE libraries need from the system"). Confirm `CC`/`CXX` are absent from
`mise env` here (Task 1). Commit (`build: build the KDE libraries on Linux for Wayland`).

### Task 6: The workspace, its lints and the pure crates

**Files:**
- Create: `Cargo.toml`, `.cargo/config.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`,
  `.config/nextest.toml`, and `crates/{domain,kit,app,store,backend,engine}/` each with
  `Cargo.toml` (`[lints] workspace = true`), `src/lib.rs`; `clippy.toml` in `domain`, `kit` and
  `app`
- Modify: `justfile` (`build`, `build-release`, `lint` (Rust part), `test`, `doc`, `deny`,
  `fmt-check` (rustfmt part))

**Interfaces:**
- Produces the placeholder items of the table above for these six crates.
- `Cargo.toml`: `[workspace] resolver = "3"`, members `crates/*`; `[workspace.package]` edition
  2024, `license = "GPL-3.0-only"`, `publish = false`, `rust-version` = the pinned stable;
  `[workspace.lints.rust]` and `[workspace.lints.clippy]` at `warn`: the groups of spec §9.2 and
  every `restriction` lint pivot-design Appendix A marks on or on trial, written one by one,
  each off-lint as a comment line with its reason (the reasons also go to
  `docs/ANALYZER-CONFIG.md`); `[profile.dev]` and `[profile.release]` with `panic = "abort"`,
  `overflow-checks = true`.
- `rustfmt.toml`: `style_edition = "2024"` and nothing that needs nightly.
- `.cargo/config.toml`: no warnings setting here (everyday builds warn); the gate passes
  `--config build.warnings="deny"` (spec §9.1). Cargo's cooling-off setting for three days if
  the pinned Cargo has it (owed: read Cargo's documentation for the exact key; if it is
  unstable-only, record that under "Not enforced" and rely on Renovate's age).
- Root `clippy.toml`: `allow-unwrap-in-tests`, `allow-panic-in-tests`,
  `allow-indexing-slicing-in-tests` = true; `allowed-duplicate-crates = []`.
- Pure crates' `clippy.toml`: the root's settings plus `disallowed-methods` (`std::fs::File::open`,
  `std::fs::File::create`, `std::fs::read`, `std::fs::read_to_string`, `std::fs::write`,
  `std::fs::OpenOptions::open`, `std::net::TcpStream::connect`, `std::net::TcpListener::bind`,
  `std::net::UdpSocket::bind`, `std::time::SystemTime::now`, `std::time::Instant::now`,
  `std::env::var`, `std::env::var_os`, `std::env::vars`, `std::env::args`,
  `std::thread::spawn`, `std::process::Command::new`) and `disallowed-types`
  (`std::collections::HashMap`, `std::collections::HashSet`), each with a `reason`.
- `deny.toml`: `[advisories]` vulnerabilities and unmaintained crates deny, yanked deny;
  `[licenses]` allow list empty until Step 4; `[sources]` crates.io, and `allow-git` holding only
  `https://github.com/KDAB/cxx-qt` (the developer's grant), unknown git deny;
  `[bans]` `wildcards = "deny"`, `multiple-versions = "warn"`, and one `deny` entry with
  `wrappers` per row of spec §9.5's table, Tokio's and Blitz's included.
- `.config/nextest.toml`: `[profile.default]` `default-filter = "not binary(slow)"`,
  `slow-timeout = { period = "5s", terminate-after = 1 }`, `global-timeout = "2m"`,
  `retries = 1`, `flaky-result = "fail"`; `[profile.slow]` `default-filter = "binary(slow)"`,
  `slow-timeout = { period = "60s", terminate-after = 5 }`, `retries = 1`,
  `flaky-result = "fail"`. Check each key against the pinned nextest's documentation.
- Gate recipes (all `--locked`, all with `--config build.warnings="deny"`, each depending on
  `_kde-current` from Task 9 on, when the shell exists): `build: cargo build --workspace
  --all-targets`; `build-release: cargo build --workspace --release`; `lint: cargo clippy
  --workspace --all-targets` (QML part added in Task 9); `test: cargo nextest run --workspace &&
  cargo test --workspace --doc`; `test-slow: cargo nextest run --workspace --profile slow`;
  `doc: cargo doc --workspace --no-deps`; `deny: cargo deny --locked check`; `fmt-check` adds
  `cargo fmt --all --check`.

- [ ] **Step 1: Write the failing tests for `zganda-app`**

In `crates/app/src/lib.rs`, a `#[cfg(test)] mod tests` with a table test:

```rust
#[test]
fn update_and_view_follow_the_table() {
    let mut model = Model::default();
    assert_eq!(update(&mut model, Event::Pressed),
               vec![Effect::AskService, Effect::AskHelper(PLACEHOLDER_PAYLOAD.to_vec())]);
    assert_eq!(update(&mut model, Event::ServiceAnswered(42)), vec![]);
    assert_eq!(update(&mut model, Event::HelperAnswered(6)), vec![]);
    assert_eq!(view(&model), ViewModel { service_answer: Some(42), helper_bytes: Some(6),
                                         helper_error: None });
}

#[test]
fn a_failed_helper_is_shown_not_lost() {
    let mut model = Model::default();
    let _effects = update(&mut model, Event::HelperFailed("exited early".to_owned()));
    assert_eq!(view(&model).helper_error.as_deref(), Some("exited early"));
}
```

One fast test in each other crate: `domain` (`parse("42") == Ok(PlaceholderCount(42))`,
`parse("") == Err(PlaceholderError::Empty)`, `parse("x") == Err(PlaceholderError::NotANumber)`);
`kit` (the item equals itself); `store` (`placeholder_number() == 42`); `backend` (the unit
value's `Debug` is `"PlaceholderBackend"`); `engine` (`PlaceholderService.answer() == 42`).

Run: `just test`. Expected: FAIL to compile (items missing).

- [ ] **Step 2: Implement the six crates' placeholders; `#![forbid(unsafe_code)]` in each**

Run: `just test`. Expected: PASS, 8 tests. Run `just build lint doc fmt-check`. Expected: PASS.
Each restriction lint that fires on this code is either satisfied idiomatically or, if it is
ceremony, listed for the checkpoint with what it fired on (spec §9.2); nothing is suppressed.

- [ ] **Step 3: Plant and observe, one at a time, recording each** (spec §21)

| Plant | Run | Expected |
| --- | --- | --- |
| `let unused = 1;` in `domain` | `just build` | FAIL, rustc `unused_variables` |
| `_ =>` arm on `Event` in `app`; an `unwrap()`; a `dbg!` | `just lint` | FAIL, `wildcard_enum_match_arm`, `unwrap_used`, `dbg_macro` |
| `#[allow(dead_code)]` on an item | `just lint` | FAIL, `allow_attributes` |
| an `unsafe {}` block in `domain` | `just build` | FAIL, `forbid(unsafe_code)` |
| `std::fs::read("x")`, `Instant::now()`, a `HashMap` in `app` | `just lint` | FAIL, `disallowed_methods`/`disallowed_types` |
| an unused dependency (`zganda-domain` in `zganda-store`) | `just build` / `just lint` | FAIL, Cargo's unused-dependency lint (owed: if it does not fire, record under "Not enforced") |
| a dependency edited in `Cargo.toml` without the lock | `just build` | FAIL, `--locked` |
| a misformatted line | `just fmt-check` | FAIL |
| a broken intra-doc link | `just doc` | FAIL |
| `zganda-app` depending on `zganda-store`; `zganda-domain` on `zganda-kit` | `just deny` | FAIL, the `wrappers` entries (spec §22: whether wrappers apply to workspace members; if not, stop: spec §23) |
| a fast test sleeping 6 s | `just test` | FAIL, terminated at 5 s |
| `global-timeout = "1ms"` | `just test` | FAIL, whole-run limit; record the exit status (spec §22) |
| a test that fails on first run and passes on retry (a file flag in `target/`) | `just test` | FAIL, flaky |

- [ ] **Step 4: Propose the licence list**

Run `cargo deny list`. Put exactly the licences present into `[licenses] allow`, and list them
for the checkpoint. Plant a dependency under a licence not on the list, and one from a git URL
other than CXX-Qt's, in a scratch crate. Run `just deny`. Expected: FAIL for both. Remove.

- [ ] **Step 5: Commit** (`build: add the workspace, its lints and the pure crates`).

## Phase B: The thread

### Task 7: The runtime, the render helper and the command line

**Files:**
- Create: `crates/runtime/{Cargo.toml,src/lib.rs,tests/slow.rs}`,
  `crates/render/{Cargo.toml,src/main.rs}`, `crates/cli/{Cargo.toml,src/main.rs,tests/slow.rs}`
  (each `tests/slow.rs` declared as `[[test]] name = "slow"`)

**Interfaces:**
- Consumes: `zganda-app` (`Event`, `Effect`, `update`, `view`, `ViewModel`), `zganda-engine`
  (`PlaceholderService`).
- Produces: `zganda-runtime` as in the placeholder table. `start` checks the helper exists and is
  executable (else `Err(RuntimeError::HelperMissing(path))`), spawns one named thread
  (`zganda-core`) that owns the `Model`, and returns. `send` puts the event on an
  `std::sync::mpsc` channel and returns at once. The thread, for each event: `update`; for each
  effect, `AskService` → `PlaceholderService.answer()` → `Event::ServiceAnswered`; `AskHelper` →
  spawn the helper with piped stdin/stdout, write the bytes, close stdin, read stdout to the end,
  parse one decimal line → `Event::HelperAnswered`, and any failure (spawn, write, read, parse,
  non-zero exit) → `Event::HelperFailed(<one-line description>)`; each resulting event is fed to
  `update`; after each event, `on_change(view(&model))` when the view model changed (compared
  with the last one sent). `stop` drops the sender and joins the thread. Routing is an exhaustive
  `match` on `Effect`.
- `zganda-render`: reads stdin to the end, writes `<byte count>\n` to stdout through a locked
  handle, exits 0; on a write error exits 1 without panicking.
- `zganda-cli`: starts the runtime with `helper_path_beside_current_exe()`, sends
  `Event::Pressed`, waits (a channel fed by `on_change`) until both fields are set or an error
  arrives, stops the runtime, prints `service_answer=<n>` and `helper_bytes=<n>` lines through a
  locked stdout (or `helper_error=<text>`), exit 0; a start error or a closed stdout gives a
  one-line message on stderr (locked) and exit 1. Links no Qt.

- [ ] **Step 1: Write the failing slow tests**

`crates/runtime/tests/slow.rs` (the helper is `env!("CARGO_BIN_EXE_zganda-render")` — add
`zganda-render` as a dev-dependency so Cargo builds it; if Cargo does not expose another crate's
binary that way, locate it beside the test binary under `target/<profile>/`):

```rust
#[test] fn press_reaches_service_and_helper() { /* start, send Pressed, wait ≤10 s; last view ==
    ViewModel { service_answer: Some(42), helper_bytes: Some(6), helper_error: None } */ }
#[test] fn missing_helper_is_an_error() { /* start("/nonexistent/zganda-render")
    == Err(RuntimeError::HelperMissing(..)) */ }
#[test] fn helper_that_exits_early_is_reported() { /* helper = a test script `/bin/sh -c 'exit 3'`
    written to a temp dir; view.helper_error is Some and names the exit status */ }
#[test] fn presses_are_processed_in_order() { /* 100 sends in a loop; send never blocks
    (whole loop < 50 ms); final view has both fields; on_change saw no panic */ }
```

`crates/cli/tests/slow.rs`:

```rust
#[test] fn prints_both_fields() { /* run CARGO_BIN_EXE_zganda-cli; stdout ==
    "service_answer=42\nhelper_bytes=6\n"; status 0 */ }
#[test] fn closed_stdout_exits_cleanly() { /* spawn with stdout piped, drop the read end before
    it writes; status code 1; stderr has no "panicked" */ }
#[test] fn links_no_qt() { /* on macOS `otool -L`, on Linux `ldd`, of the binary: no line
    contains "Qt" */ }
```

Run: `just test-slow`. Expected: FAIL to compile.

- [ ] **Step 2: Implement the three crates**

Run: `just test-slow`. Expected: PASS, 7 tests. `just test`, `just lint`, `just deny`: PASS
(`zganda-cli` depending on `zganda-shell` would now be refused; plant it once, see `just deny`
fail, remove it).

- [ ] **Step 3: Commit** (`runtime: carry the placeholder thread to a service and the helper`).

### Task 8: The shim

**Files:**
- Create: `crates/shim/{Cargo.toml,build.rs,src/lib.rs,cpp/refusing_factory.h,
  cpp/refusing_factory.cpp}`, `.clang-format` (copied byte for byte from the pinned Extra CMake
  Modules tarball's KDE style file, with the header added)
- Modify: `justfile` (`fmt-check` and `fmt` gain clang-format over `crates/shim/cpp/*`)

**Interfaces:**
- Produces: C++ class `zganda::RefusingNetworkAccessManagerFactory` (subclass of
  `QQmlNetworkAccessManagerFactory`) whose `create()` returns a `QNetworkAccessManager` subclass
  that answers every request with a reply already finished with
  `QNetworkReply::ProtocolUnknownError` and sends nothing; and one C++ function
  `void zganda_install_refusing_factory(QQmlEngine &engine)`, declared to Rust in
  `crates/shim/src/lib.rs` through a `cxx` bridge as `install_refusing_factory(engine:
  Pin<&mut QQmlEngine>)`. The header's first comment says why Rust cannot write this: the factory
  is not a `QObject`, so CXX-Qt cannot subclass it.
- Built by Cargo: with `cxx-qt-build` if it compiles a plain (non-`QObject`) Qt subclass and links
  Qt Network with fewer parts than `cc`; otherwise `cc` (spec §11; record which and why).
  Compiler flags `-Wall -Wextra -Wpedantic`, plus `-Werror` when the gate sets
  `ZGANDA_GATE=1` (the gate recipes export it).

- [ ] **Step 1: Write the failing check**

Plant a warning in `refusing_factory.cpp` (an unused parameter) and a layout that differs from
`.clang-format`. Run `ZGANDA_GATE=1 just build` and `just fmt-check`. Expected: FAIL each. The
factory's behaviour is tested from QML in Task 9.

- [ ] **Step 2: Implement; remove the plants**

Run: `just build fmt-check lint`. Expected: PASS. `zganda-shim` carries no `forbid(unsafe_code)`
(the bridge needs `unsafe`); `undocumented_unsafe_blocks` holds for any hand-written block.

- [ ] **Step 3: Register entry**

In `docs/REGISTER.md`, the shim's file moves from planned to written, with the CXX-Qt issue that
would let Rust write it (search KDAB/cxx-qt's issues; if none exists, list "file one" for the
checkpoint — filing it is outward-facing and needs the developer's word).

- [ ] **Step 4: Commit** (`shim: add the network factory that refuses every request`).

### Task 9: The shell: start-up, the window and its tests

**Files:**
- Create: `crates/shell/Cargo.toml`, `build.rs`, `src/main.rs`, `src/lib.rs`, `src/object.rs`,
  `src/kde.rs`, `qml/Main.qml`, `src/bin/zganda-test-qml.rs`, `src/bin/zganda-test-startup.rs`,
  `tests/qml/tst_window.qml`, `tests/qml/tst_network.qml`, `tests/slow.rs`
- Modify: `justfile` (`lint` gains `qmllint`; `fmt-check`/`fmt` gain `qmlformat`; gate
  recipes depend on `_kde-current`)

**Interfaces:**
- Consumes: `RuntimeHandle` (Task 7), `install_refusing_factory` (Task 8), the KDE prefix
  (`ZGANDA_KDE_PREFIX`).
- `build.rs` (std only): refuses, with a message naming `just kde`, unless
  `<prefix>/zganda-pins.toml` equals `kde/pins.toml` byte for byte and every line of
  `<prefix>/zganda-stamp.txt` equals what it recomputes (`qmake -query QT_VERSION` must also
  equal `ZGANDA_QT_VERSION` exactly, else a message naming both versions); emits
  `rerun-if-changed` for those files and `rerun-if-env-changed` for `QMAKE`, `CXX`,
  `ZGANDA_KDE_PREFIX`, `ZGANDA_QT_VERSION`; sets run paths (Linux) / install names (macOS) into
  the prefix as the spike did; builds the QML module `org.zganda.shell` (version 1.0) with
  `Main.qml` compiled in.
- `src/kde.rs`: `unsafe extern "C++"` declarations, written here from each library's header:
  KIconThemes' icon-theme initialisation, KColorScheme's manager, KI18n's
  `KLocalization::setupLocalizedContext` (or the function the pinned KI18n header offers for the
  QML engine) and `KLocalizedString::setApplicationDomain`; each block with a `// SAFETY:`
  comment. A function no declaration can reach stops the task (spec §8: a shim entry needs the
  developer).
- `pub struct StartupPaths { pub qml_import_paths: Vec<PathBuf>, pub plugin_paths: Vec<PathBuf> }`
  and `pub fn run(paths: StartupPaths) -> ExitCode` in `lib.rs`: the nine steps of spec §8 in
  order; step 8 compares `QApplication::style()`'s name with `"breeze"` and the Qt Quick style
  with `"org.kde.desktop"`, and on a mismatch writes `zganda: the Breeze style is not in force
  (found QStyle "<x>", Qt Quick style "<y>")` to locked stderr and returns `ExitCode::FAILURE`.
  `main.rs` builds `StartupPaths` from the prefix compiled in by `build.rs` and calls `run`.
- `object.rs`: the `ZgandaShell` QML type; `press()` calls `RuntimeHandle::send(Event::Pressed)`;
  `on_change` queues, through `CxxQtThread::queue`, a closure that sets the three properties;
  a queue error (object gone) is ignored.
- `Main.qml`: `import org.kde.kirigami as Kirigami`, `import org.kde.ki18n`; one
  `Kirigami.ApplicationWindow` with one page holding a `Button` (`text: KI18n.i18n("Ask")`) and
  two `Label`s (`KI18n.i18n("Service answered %1", shell.serviceAnswer)`, likewise for the
  helper), and one menu with one action ("Quit"). If the pinned KI18n module does not offer
  `KI18n.i18n`, use what it offers and record it; if `qmllint` cannot see it, Qt's
  `.contextProperties.ini` is the fallback (spec §10).
- `zganda-test-qml`: calls Qt Quick Test's `quick_test_main` (declared in `src/kde.rs`'s sibling
  `src/quicktest.rs`, from Qt's header) after the same set-up as `run` (factory included), over
  `tests/qml`. `zganda-test-startup`: calls `run` with `plugin_paths` set to an empty temporary
  directory, so Breeze cannot load.

- [ ] **Step 1: Write the failing slow tests** (`crates/shell/tests/slow.rs`; each runs a
  binary with `QT_QPA_PLATFORM=offscreen`)

```rust
#[test] fn the_window_shows_both_answers() { /* run zganda-test-qml with
    -input tests/qml/tst_window.qml; status 0 */ }
#[test] fn the_engine_has_no_network() { /* bind a TcpListener on 127.0.0.1:0, pass its port in
    an env var to zganda-test-qml -input tests/qml/tst_network.qml; status 0; the listener
    accepted no connection within 2 s */ }
#[test] fn refuses_to_start_without_breeze() { /* run zganda-test-startup; status 1; stderr
    contains "the Breeze style is not in force" */ }
```

`tst_window.qml` (`TestCase`, `when: windowShown`): creates `Main.qml`'s page, clicks the
button, `tryCompare` both labels to "Service answered 42" and "Helper read 6 bytes" within 10 s.
`tst_network.qml`: an `Image` with `source: "http://127.0.0.1:" + port + "/a.png"` reaches
`Image.Error`; a `Text` with `textFormat: Text.RichText` and an `<img>` at the same host is
rendered; both within 2 s.

Run: `just test-slow`. Expected: FAIL to compile.

- [ ] **Step 2: Implement `build.rs`, the declarations, `run`, the object and the QML**

Run: `just build && cargo run -p zganda-shell --bin zganda` on the host. Expected: the window
opens in Breeze with its menu; pressing the button shows both answers. Look by eye at where the
menu bar is drawn and at light mode (spec §22), and record what was seen. Run `otool -L` on
`zganda` and on each KDE library it loads: exactly one C++ standard library may appear across
them (Homebrew's clang against Homebrew's Qt, spec §22, first). Two different ones stop the task:
spec §23.

- [ ] **Step 3: Run the slow tests**

Run: `just test-slow`. Expected: PASS. Then plant: `install_refusing_factory` call removed from
the set-up. Run `just test-slow`. Expected: `the_engine_has_no_network` FAILS (a connection is
seen). Restore. Record. Also try whether the `ZgandaShell` object can be created and its
invokable called with no `QGuiApplication` (a throwaway test, not committed), and record the
answer for stage 10 (spec §22).

- [ ] **Step 4: QML lints**

`lint` runs `qmllint` with warnings as errors over `crates/shell/qml` and `tests/qml`, with
import paths to the prefix's QML and to the type descriptions CXX-Qt generates. Plant an
unqualified name (`i18n("x")` without the module) and a `// qmllint disable` comment. Expected:
`just lint` FAILS on the first (the second is Task 12's `suppressions`). Plant a misformatted
QML line; `just fmt-check` FAILS. Restore; all PASS. If the Rust-defined list-model finding of
the spike does not arise (no list model here), record that it is left to stage 6.

- [ ] **Step 5: The QML debugger** — run the release build with `-qmljsdebugger=port:3768`.
  Expected: refused, no listener on the port. Record.

- [ ] **Step 6: Commit** (`shell: start the Kirigami window from Rust and test it`).

### Task 10: The abort tests and the start-up measurements

**Files:**
- Create: `crates/shell/src/bin/zganda-test-abort.rs`; tests appended to
  `crates/shell/tests/slow.rs`

**Interfaces:**
- `zganda-test-abort <mode>`, modes: `invokable` (a QML-invoked method panics), `queued` (a
  closure queued through CXX-Qt's queue panics), `thread` (a `std::thread` it spawned panics),
  `from-cpp` (Rust called from the shim's C++ panics: a second bridge function in the shim used
  only by this program). Built with the workspace profiles, so `panic = "abort"` applies.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn panic_aborts_in_each_place() { for mode in ["invokable", "queued", "thread",
    "from-cpp"] { /* run the program; on Unix, status.signal() == Some(libc SIGABRT = 6) */ } }
```

Run: `just test-slow`. Expected: FAIL (program missing).

- [ ] **Step 2: Implement; run.** Expected: PASS on the host. Record each mode's result.

- [ ] **Step 3: Measure** (spec §22, architecture §19), each recorded with the machine:
  cold start to first frame and resident memory of `zganda` (release, the KDE stack loaded),
  five runs each, median; the cost of `overflow-checks` in the release build (a short
  arithmetic-heavy benchmark run with and without, as a throwaway, not committed); whether
  Clippy fires on CXX-Qt's generated code (already seen in Task 9's `just lint`).

- [ ] **Step 4: Commit** (`shell: show that a panic aborts at every boundary`).

### Task 11: Everything on Linux

- [ ] **Step 1:** In `zganda-linux`, with the KDE prefix of Task 5: `just build build-release
  lint test test-slow doc deny fmt-check scripts`. Expected: all PASS, the slow group under the
  offscreen platform. A failure is fixed in the task that owns the code, and that task's commit
  amended by a new commit on top.
- [ ] **Step 2:** Answer and record the Linux measurements: CXX-Qt 0.10 builds and runs on
  Linux arm64 (spec §22, first); each KDE declaration called; the abort modes; start-up time
  and memory under offscreen, recorded as such.
- [ ] **Step 3:** Commit any fixes (`build: build and test the stack on Linux arm64`).

## Phase C: The repository checks and CI

### Task 12: The four repository checks, and the workflow and secrets recipes

**Files:**
- Create: `tools/versions.ts`, `tools/mirror.ts`, `tools/no-cpp.ts`, `tools/suppressions.ts`
- Modify: `justfile` (`workflows`, `secrets`, `suppressions`, `versions`, `mirror`, `no-cpp`,
  and `ci`)

**Interfaces:**
- Consumes: `finding`, `readTracked` from `tools/lib.ts` (Task 3).
- Each script reads only tracked files, prints one `finding()` line per finding to stderr, and
  exits 1 if it printed any, 0 otherwise.
  - `versions.ts`: from `mise.toml` (Bun's TOML parser) takes `ZGANDA_QT_VERSION`; fails unless
    every workflow's Qt version input equals it, and every workflow's `MISE_VERSION` equals the
    others (mise itself is not in `mise.toml`; the workflows agree among themselves).
  - `mirror.ts`: reads the `ci` recipe's dependency list from `just --dump --dump-format json`
    and `.github/workflows/ci.yml` (Bun's YAML parser if the pinned Bun has one, else a
    line-based read of `run: just <recipe>` steps); fails on a recipe with no step, or a step in
    the wrong job: `reuse workflows secrets suppressions versions mirror no-cpp deny scripts`
    belong to `checks`; `fmt-check doc build build-release lint test` to `gate`.
  - `no-cpp.ts`: fails on any tracked path ending in `.c .cc .cpp .cxx .h .hh .hpp .hxx .m .mm`
    outside `crates/shim/`.
  - `suppressions.ts`: case-insensitive search of every tracked text file for each form in the
    Global Constraints' list, and of tracked paths plus the repository root's entries for the
    four ignore and configuration file names; every pattern brackets one character
    (`allow[(]`, `qmllint[ ]disable`) so the script never matches itself; only git's
    "no match" is tolerated.
- Recipes: `workflows: actionlint && zizmor --persona=auditor --no-config --no-ignores
  --strict-collection .github/workflows && pinact run --check --verify`, with
  `GITHUB_TOKEN` checked by a private `_github-token` recipe that accepts only a `github_pat_`
  or `ghs_` value and prints the kind, never the value (divbast's rule); `secrets: betterleaks
  git --no-allow-signatures --redact .`; the four scripts as `bun tools/<name>.ts`.
  `ci` runs, in order: the nine repository checks, then `fmt-check doc build build-release lint
  test` with `ZGANDA_GATE=1`, then fails if `git status --porcelain` prints anything.

- [ ] **Step 1: Write the failing checks** — plant, run, expect FAIL, one at a time:

| Plant | Recipe |
| --- | --- |
| `#[expect(dead_code, reason = "x")]` in `domain` | `suppressions` |
| `// qmllint disable` in `Main.qml`; `// oxlint-disable-next-line` in `tools/lib.ts`; `// @ts-ignore` | `suppressions` |
| an empty `.betterleaksignore` at the root (untracked) | `suppressions` |
| `crates/shell/src/x.cpp` (tracked) | `no-cpp` |
| a Qt version in a workflow that differs from `mise.toml` (after Task 13) | `versions` |
| a recipe added to `ci` with no step in `ci.yml` (after Task 13) | `mirror` |
| a fabricated AWS-style key committed on a local throwaway branch, never pushed | `secrets` |
| an action referenced by tag; `permissions: write-all` at a workflow's top (after Task 13) | `workflows` |
| a recipe that rewrites a tracked file, added to `ci` temporarily | `ci` (worktree check) |

Expected before implementation: the recipes do not exist (FAIL); after: each FAILS naming the
plant. Record every one.

- [ ] **Step 2: Implement the four scripts and the recipes; remove the plants**

Run: `just suppressions no-cpp secrets reuse scripts fmt-check`. Expected: PASS.

- [ ] **Step 3: Commit** (`tools: add the four repository checks`).

### Task 13: CI, probe and slow workflows

**Files:**
- Create: `.github/workflows/ci.yml`, `.github/workflows/probe.yml`,
  `.github/workflows/slow.yml`, and `.github/actionlint.yaml` only if actionlint rejects the
  runner labels (then it is a grant for the checkpoint, spec §23)

**Interfaces:**
- Every workflow: header; `permissions: {}` at the top; each job's own permissions with a
  comment on each grant beyond `contents: read`; `concurrency: group: ${{ github.workflow
  }}-${{ github.ref }}-${{ github.event_name }}`, `cancel-in-progress: ${{ github.event_name
  == 'pull_request' }}`; jobs with `name:` equal to their id and `timeout-minutes`; every
  action at the Pinned versions' commit with `# vX.Y.Z`; `actions/checkout` with
  `persist-credentials: false`; expressions reach `run:` only through `env:`;
  `env: MISE_VERSION: 2026.12.3` under `# renovate: datasource=github-releases depName=jdx/mise`
  and `MISE_HTTP_RETRIES: "5"`; mise installed by `jdx/mise-action` with that version.
- `ci.yml`: on `push` to `main`, `pull_request`, `schedule` (daily, `cron: "17 3 * * *"`), and
  `workflow_dispatch`. Jobs:
  - `checks` on `ubuntu-26.04-arm` (20 min): checkout with `fetch-depth: 0`; mise; `just
    setup`; one step per repository check, `run: just <recipe>`, `GITHUB_TOKEN: ${{
    github.token }}` only for `workflows`; then the Renovate validator step (Task 14 adds it).
  - `gate`, matrix `os: [ubuntu-26.04-arm, macos-26]`, `fail-fast: false` (90 min): checkout;
    on macOS a step `brew install llvm` (version recorded in the log); on Linux `sudo xargs -a
    kde/linux-packages.txt apt-get install -y`; Qt by `jurplel/install-qt-action` with
    `version: ${{ env.ZGANDA_QT_VERSION }}` read from `mise.toml` in an earlier step,
    `aqtversion: "==3.3.0"` (amended, 2026-12-08; first written as `aqtsource` the pinned
    aqtinstall commit), modules `qtshadertools`; mise; `just setup`; KDE
    prefix: `actions/cache` restore/save keyed `kde-${{ runner.os }}-${{ runner.arch }}-<image
    version>-${{ hashFiles('kde/pins.toml', 'kde/linux-packages.txt') }}-<Qt version>`, restore
    skipped when `github.event_name == 'schedule'`, save only on `push` to `main` and
    `schedule`; `just kde`; then one step per gate recipe with `ZGANDA_GATE: "1"`; then a step
    failing if `git status --porcelain` prints anything.
  - `required` on `ubuntu-26.04-arm` (5 min), `needs: [checks, gate]`, `if: always()`,
    `permissions: {}`: fails unless every `needs.*.result` is `success`.
- `probe.yml`: `workflow_dispatch` only, inputs `slow` (boolean). The `gate` job of `ci.yml`
  (written once as a reusable workflow `gate.yml` with `workflow_call`, called by both, if that
  keeps `mirror` simple; otherwise duplicated and both checked by `mirror`), plus `just
  test-slow` with `QT_QPA_PLATFORM: offscreen` when `slow` is true. No secrets.
- `slow.yml`: `workflow_dispatch` only; the gate's set-up and `just test-slow` on both runners.

- [ ] **Step 1: Failing check:** run `just workflows mirror versions` with the workflows half
  written (a tag-referenced action, a missing `required` job). Expected: FAIL. Complete them.
  Expected: PASS. Then the Task 12 plants that needed the workflows; record them.
- [ ] **Step 2: Commit** (`ci: mirror the gate on macOS and Linux arm64`).

### Task 14: Renovate and the stall check

**Files:**
- Create: `renovate.json`, `.github/workflows/renovate.yml`, `.github/workflows/stall.yml`,
  `.github/renovate/check-managers.js` and `.github/renovate/fixtures/{bad-manager.json,
  bad-custom-manager.json}` (copied from `~/projects/divbast/renovate-config`, keeping their
  own `BSD-2-Clause` SPDX headers, with `LICENSES/BSD-2-Clause.txt` added for `reuse`)
- Modify: `ci.yml` (`checks` gains the validator step), `kde/pins.toml` (none if Task 4 wrote the
  `# renovate:` comments)

**Interfaces:**
- `renovate.json` (`description` on every rule): `extends: ["config:recommended"]`;
  `prHourlyLimit: 0`; `semanticCommits: "disabled"`; `rebaseWhen: "behind-base-branch"`;
  `automerge: true`, `automergeType: "pr"`, `automergeStrategy: "squash"`,
  `platformAutomerge: false`; `minimumReleaseAge: "3 days"`,
  `minimumReleaseAgeBehaviour: "timestamp-optional"`; no `schedule`; commit message: a subject in
  the kernel's form (`build: update <dep> to <version>`, `ci:` for actions) and a `commitBody`
  ending `Developed-by: Aryan Ameri <github@aryan.ameri.coffee>` and
  `Assisted-by: Renovate:renovate-{{{renovateVersion}}}`; groups `KDE Frameworks` (the pin
  table's `frameworks/**`, Extra CMake Modules included), `Plasma` (`plasma/**`), `CXX-Qt`
  (`cxx-qt`, `cxx-qt-lib`, `cxx-qt-build`); `customManagers` (regex): the pin table's
  `version` lines (datasource `gitlab-tags`, `registryUrl` `https://invent.kde.org`,
  `extractVersion: "^v(?<version>.+)$"`), `ZGANDA_QT_VERSION` in `mise.toml` (datasource
  `github-tags`, `qt/qtbase`, `^v(?<version>\\d+\\.\\d+\\.\\d+)$`; owed: that the tags are there),
  and `MISE_VERSION` in workflows (`github-releases`, `jdx/mise`, `^v(?<version>.+)$`);
  `postUpgradeTasks` for the KDE group: `commands: ["bun tools/kde.ts pin"]`,
  `fileFilters: ["kde/pins.toml"]`, `executionMode: "update"`, `installTools: { "bun": {} }`.
- `renovate.yml`: shaped as divbast's `ci/.github/workflows/renovate.yml` with its caller,
  written inline for this repository: triggers every six hours, `cron: "41 */6 * * *"`
  (amended by the developer, 2026-12-08, at the checkpoint; first written daily,
  `cron: "41 4 * * *"`), `issues: edited`
  (the job runs only for the issue titled `Dependency Dashboard` edited by a user),
  `push` to `main`, `workflow_run` of `ci` completed on `renovate/**` branches, and
  `workflow_dispatch`; job in environment `renovate`, `concurrency: renovate` not cancelled,
  30 min; token from `actions/create-github-app-token` with `client-id: ${{
  vars.RENOVATE_APP_CLIENT_ID }}`, `private-key: ${{ secrets.RENOVATE_APP_PRIVATE_KEY }}`, this
  repository only, permissions checks, contents, issues, pull-requests, statuses, workflows
  write and vulnerability-alerts read; `renovatebot/github-action` with `renovate-image` the
  pinned image by digest; env `RENOVATE_REPOSITORIES`, `RENOVATE_ONBOARDING: "false"`,
  `RENOVATE_REQUIRE_CONFIG: required`, `RENOVATE_PLATFORM_COMMIT: enabled`,
  `RENOVATE_FORCE` = `{"automerge":false}` unless `vars.ZGANDA_AUTOMERGE == 'enabled'`,
  `RENOVATE_ALLOWED_COMMANDS: '["^bun tools/kde\\.ts pin$"]'`. A `workflow_run` trigger draws
  zizmor's `dangerous-triggers`; it is not ignored inline (`--no-ignores`): if zizmor fails on
  it, drop the trigger and record why (divbast ignores it; we cannot).
- `stall.yml`: daily `cron: "23 5 * * *"` and `workflow_dispatch`; permissions contents,
  pull-requests, actions, checks, issues read; one job, steps over `gh` and `jq`, each
  `if: ${{ !cancelled() }}` so all run: Renovate pull requests open more than 14 days; red or
  pending more than 24 hours; no successful `renovate.yml` run in 24 hours (amended,
  2026-12-08, from 48, since Renovate runs every six hours); a lookup failure on
  the Dependency Dashboard issue; an update pending more than 7 days; a job that failed and
  passed on one commit. Modelled on `~/projects/deerlab/.github/workflows/stall.yml`.
- `ci.yml` `checks` gains a step running, inside the pinned Renovate image (`docker run --rm
  --entrypoint …`), `renovate-config-validator --strict renovate.json`, then `node
  .github/renovate/check-managers.js renovate.json`, then requiring it to fail on each fixture.

- [ ] **Step 1: Failing check** — the validator step and check-managers over a `renovate.json`
  with an unknown option and a `matchManagers: ["github-action"]`. Expected: FAIL both (in CI on
  the pull request; on the host only if a container runtime is present — OrbStack's `docker` is,
  so run it there and record). Fix.
- [ ] **Step 2:** `just workflows` PASSES on all five workflows.
- [ ] **Step 3: Commit** (`ci: add Renovate and the stall check, switched off`).

## Phase D: Documents, evidence, checkpoint, delivery

### Task 15: The documents

**Files:**
- Create: `docs/STANDARDS.md` (the table of spec §20), `docs/PLATFORMS.md` (completed)
- Modify: `docs/ANALYZER-CONFIG.md` (completed to spec §18's list), `docs/REGISTER.md`
  (spec §18), `AGENTS.md` (canonical, under 200 lines: umbrella §4's rules, the architecture's
  principles, the commit rules), `CLAUDE.md` (becomes a symlink to `AGENTS.md`; today the link
  runs the other way: `git rm CLAUDE.md`, move content, `ln -s AGENTS.md CLAUDE.md`),
  `README.md` (prerequisites, recipes, platforms proven), `ARCHITECTURE.md` (status line and the
  sentence opening §17: the foundation exists; spec §19, "on the stage branch")

- [ ] **Step 1:** Write them. `docs/REGISTER.md`: the shim entry (Task 8); the KDE bindings entry
  re-checked against 6.32 and the latest `cxx-kde-frameworks`; issue 1508 entry: fix taken from
  CXX-Qt's git at `2e0365c` by the developer's decision, to be re-tested and removed when a
  release carries it (rule 23). `docs/ANALYZER-CONFIG.md` lists under "Not enforced" at least:
  that a new crate carries `forbid(unsafe_code)`; Clippy's banned lists are not a proof;
  CXX-Qt's generated C++; `qmllint` has no accessibility checks; Markdown wrapping.
- [ ] **Step 2:** `just reuse fmt-check suppressions` PASS. Commit (`docs: record the
  configuration, standards, platforms and register`).

### Task 16: The evidence sweep and the checkpoint

- [ ] **Step 1:** From a fresh clone of the branch on the host: `just setup && just kde && just
  ci`. Expected: PASS, worktree unchanged. In `zganda-linux` likewise, plus `just test-slow`.
- [ ] **Step 2:** Check every row of spec §21's planted-violation table and every question of
  spec §22 has its verification-log row; plant again any that has none.
- [ ] **Step 3: The checkpoint.** Bring to the developer, through the question tool, **one
  question at a time, each with its context**: each Clippy lint proposed off or found to be
  ceremony (with what it fired on); Oxlint's off rules; `qmllint` and the shim's settings;
  `deny.toml`'s licence list; each `allowed-duplicate-crates` name with the chain that brings it;
  the fast-group limits with the measured times on each machine; each spec §23 conflict that
  arose; the `print_stdout`/`print_stderr` question if it arose; whether to file the CXX-Qt issue
  for the shim. Rework what the developer changes; re-run Step 1.

### Task 17: Publication and the pull request

- [ ] **Step 1: Scan the history before anything is public.** `betterleaks git --redact .` over
  every ref of the local repository (the Nim era included). A finding stops here and goes to the
  developer (spec §23).
- [ ] **Step 2: The repository.** Ask the developer whether they create the public repository
  `zganda` under their account or an agent does with `gh repo create --public`; then push `main`
  alone, and wait for the developer's word before each push.
- [ ] **Step 3: The developer's settings** (spec §24): rule on `main` requiring `required`,
  signed commits and a pull request; squash merging; secret scanning with push protection;
  actions pinned to commits. List them for the developer; they set them.
- [ ] **Step 4: The pull request.** Push `stage-00-build-and-gate` once and open the pull
  request (description: Why, What changes, How it was tested; no AI attribution). Expected:
  `checks`, both `gate` jobs and `required` pass. A failure is fixed by new commits on the
  branch.
- [ ] **Step 5: CI is seen to fail.** Push one commit adding a wildcard arm on `Event`.
  Expected: both `gate` jobs and `required` FAIL. Push its revert. Expected: green. Record.
- [ ] **Step 6: Merge only when the developer says so.** After the merge: the developer creates
  the Renovate App, the `renovate` environment and `ZGANDA_AUTOMERGE`; an agent runs `slow.yml`
  once on both runners (`gh workflow run slow.yml`) and records the run for stage 1.
