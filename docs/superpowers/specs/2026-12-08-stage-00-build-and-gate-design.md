# Stage 0: Build and gate

**Status:** approved by the project owner on 2026-12-08. Names of crates, recipes, scripts and
jobs are provisional. Amended in place during the stage, on 2026-12-08, by the owner's decisions
as the work met them; each amended passage is marked "amended" with the decision's date, and the
grants are recorded with their reasons in `docs/ANALYZER-CONFIG.md`.

This document designs stage 0 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.0 there). The stage replaces the Nim skeleton with the Rust, QML and KDE repository that
every later stage builds in, and proves on macOS and Linux, both on arm64, that the stack
`ARCHITECTURE.md` chose stands up and that the gate holding it can be trusted. It adds no mail
behaviour.

It supersedes the C++ design's stage 0,
[`2026-12-07-stage-00-foundation-design.md`](2026-12-07-stage-00-foundation-design.md).
Much of that document carries over (the Rust toolchain, the repository conventions, the
supply-chain controls); what is taken from it is restated here, so that it need not be read.

**The stage was split on 2026-12-08.** The umbrella's stage 0 held two kinds of work: building
and proving the gate, and deciding how the project tests and which foundational libraries it
stands on. The owner chose to split them. This stage is the first; a new stage 1, "Testing
method and foundational libraries", is the second, and every later stage moves up by one
number. Appendix A gives the umbrella's new entries for both stages and the renumbering, made in
place when this document is approved. Stage numbers below are the new ones.

Two documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§6 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 2" below is rule 2 of its §4.

**How claims are marked.** The stage leans on earlier research and on two throwaway builds made
on the developer's Mac (macOS 26, arm64): the C++ stage 0 spike and the KDE spike of the pivot
(`docs/superpowers/research/pivot/spike-kde.md`).

| Mark | Meaning |
| --- | --- |
| (seen) | Observed on one of those throwaway builds. True of one machine on one day. |
| (read) | Taken from current documentation or source, not tried. |
| (owed) | Not known. The stage measures it (§22). |

## 1. Intent

Every later stage must be able to run the whole gate from its first commit, and trust it. Today
the repository holds a one-button Nim program. It has no Rust, no QML, no KDE library, no
workflow and no remote, and the stack the architecture chose has been started once, on one Mac.

The stage makes four things true:

1. **The stack stands up on both platforms.** A Rust `main` starts a Kirigami window in the
   Breeze style, over KDE libraries built from pinned tarballs, on macOS and on Linux, both on
   arm64, and refuses to start when the style is not in force.
2. **A thread crosses every unit.** A press in QML reaches the core through a shell object,
   comes back through the router, a service and the HTML helper's pipe, and reaches QML as a
   changed field of the view model; the command line drives the same handle with no Qt linked.
3. **The configuration is measured on that code.** Each lint, formatter and check is tried on
   real code of each kind (Rust, QML, the shim's C++, the repository's scripts) and recorded,
   with its reason, in `docs/ANALYZER-CONFIG.md`.
4. **A gate is trusted only once it has been seen to fail.** The stage closes on planted
   violations, not on a green run.

## 2. Goals, non-goals and anti-goals

### Goals

- The Nim skeleton is gone, and with it every Nim tool and file.
- A Cargo workspace holds every crate of §6 of the architecture except the protocol crates,
  which arrive with their stages. Placeholder code carries one thread through all of them.
- The KDE libraries are built from pinned, checksum-verified tarballs on the host and on both
  CI runners, by one driver, and cached in CI.
- `just ci` runs every check on the macOS host; CI runs the same checks on macOS and Linux, both
  on arm64, on GitHub's runners.
- The configuration of Rust, QML, the shim and the scripts is measured on both platforms and
  recorded in `docs/ANALYZER-CONFIG.md`.
- The architecture's start-up measurements owed to this stage (§19 of the architecture) are
  taken and recorded with the hardware they ran on.
- `docs/STANDARDS.md` and `docs/PLATFORMS.md` are begun; `docs/REGISTER.md` is brought up to
  date with what the stage meets.
- Each gate has been seen to catch the violation it exists for.

### Non-goals

- Mail, a store schema, a real core, or any type the architecture names. Stage 5 begins those.
- `docs/TESTING.md`, `docs/DEPENDENCIES.md`, and every library beyond those already accepted
  (stage 1). Stage 0's code uses the standard library, CXX-Qt and its own crates, Qt and the KDE
  libraries, and nothing else.
- The test harnesses (stage 2), the test servers (stage 3), the threat model and hardened builds
  (stage 4).
- Linux on x64 (stage 36), Windows (stage 62), macOS on x64 (never).
- A Linux desktop session. Linux is shown without a display here; a desktop is first looked at
  in stage 12.
- Interface design, translations, accessibility checks. The window exists to prove the stack and
  carries no design; stage 11 designs the interface.
- Packaging, signing, bundles (stages 35 and 67).

### Anti-goals

- A rule that makes idiomatic Rust, QML, C++ or TypeScript carry ceremony. Such a rule is brought
  to the owner to be dropped, not obeyed.
- Machinery of our own written to enforce a lint: a search of the source, a wrapper, a layer that
  routes flags into code a tool does not reach. The four repository checks of §15 are the
  owner's own exceptions, and they check the repository, not code style.
- A gate that exists but has not been seen to fail.
- A check that passes on the host and is skipped, weakened or emulated in CI.
- A part written by hand that an existing tool does well.
- Code from either throwaway build carried into the repository.
- A placeholder that decides something a later stage owns.

## 3. Decisions

"Owner" marks what the developer decided. "Architecture" marks what `ARCHITECTURE.md` already
fixes, repeated here because the stage builds it.

| Topic | Decision | By |
| --- | --- | --- |
| Scope | The umbrella's stage 0 is split. This stage builds and proves the gate; stage 1 writes `docs/TESTING.md` and `docs/DEPENDENCIES.md`. The test runner and the two test groups stay here, because the gate runs them. | Owner, 2026-12-08 |
| Platforms in the gate | macOS and Linux, both on arm64 | Owner (umbrella) |
| The KDE build | One driver, written in TypeScript and run by Bun, using Bun Shell, over a table of pins (§7) | Owner, 2026-12-08 |
| The scripts' tooling | Bun alone as the runtime and package manager, with no Node. What Bun lacks comes from the tools Vite+ is built on, used directly through Bun: Oxfmt formats; Oxlint lints and checks types, with `tsrs` for type information (§12) | Owner, 2026-12-08 |
| Repository checks | `versions`, `mirror`, "no C++ outside the shim" and "no suppression in source" are short Bun scripts, each shown to catch its planted failure (§15) | Owner, 2026-12-08 |
| Rust lints | On unless a stated reason puts them off; Appendix A of the pivot design is the starting classification (§9.2) | Owner (architecture §17) |
| macOS compiler | Homebrew's clang, for every C++ compile on macOS: the KDE libraries, the shim, and what CXX-Qt and cxx generate (§7.1) | Owner, 2026-12-07 and 2026-12-08 |
| Linux compiler | GCC, as the runner image provides it, because Qt's own Linux binaries are built with it (§8) | Owner, 2026-12-08 |
| Qt | Homebrew's on the host; Qt's own binaries in CI, pinned, through the installer tool. The host's Qt must be exactly the pinned version (§7.3). | Owner, 2026-12-07 and 2026-12-08 |
| Rust toolchain | The current stable release, pinned in `mise.toml` and nowhere else; edition 2024. No nightly in this stage. | Owner, 2026-12-08 |
| Warnings | Errors in the gate, for every language; outside it a warning is a warning (§9.1) | Owner, 2026-12-08 |
| `unsafe` | Forbidden in every crate but `zganda-shell` and `zganda-shim` | Architecture |
| The thread | One plain thread owned by the placeholder runtime; the press reaches it as an event, and the result returns to the GUI thread through CXX-Qt's queue. Stage 10 replaces it with the core's real thread (§4, §6). | Owner, 2026-12-08 |
| The KDE prefix | Built inside the checkout, under a git-ignored directory named by a key of every input that can change the result (§7) | Owner, 2026-12-08 |
| Extra CMake Modules | Built from its tarball with the rest, not taken from a package manager (§7) | Owner, 2026-12-08 |
| Test runner | cargo-nextest; slow tests in targets of their own; starting limits of five seconds a test and two minutes for the fast group; one retry, and a test that passes only on it fails the run (§13) | Owner, 2026-12-08 |
| Slow-group limits | Amended: ten minutes a test and two hours for the whole slow run, superseding the same day's "no limit" (§13) | Owner, 2026-12-08 |
| Remote | Amended: the public GitHub repository `jmap-world/zganda`, outside divbast, created empty in Git's SHA-256 object format, which the local repository already uses, to receive the whole existing history; the history is scanned for secrets on the host before the first push (§24) | Owner, 2026-12-08 |
| Conventions | `AGENTS.md` canonical and `CLAUDE.md` a symlink to it, as in the .NET repository. Workflows, recipes, Renovate and the stall check written to divbast's conventions, for this repository alone; nothing consumed from divbast's shared workflows or presets (§15 to §17). | Owner, 2026-12-08 |
| Renovate | A workflow of this repository under a GitHub App of the developer's own, switched off until its credential exists. It moves every pin, Qt, the KDE libraries and CXX-Qt included, and merges its own pull requests when CI passes; CI catches an upgrade that breaks. Rule 23 is reworded so that re-testing the register follows a moved pin instead of preventing it (§17, Appendix A). | Owner, 2026-12-08 |
| Renovate's policy | Majors merge like every other update; Frameworks (with Extra CMake Modules), Plasma and CXX-Qt's crates each move as one group; its configuration is checked in CI inside Renovate's own image by its validator and by divbast's manager-name check, copied (§17) | Owner, 2026-12-08 |
| The stall check | Steps over GitHub's command line, as `deerlab` writes it (§17) | Owner, 2026-12-08 |
| Daily CI | `ci.yml` also runs daily on `main`, restoring no cache (§16) | Owner, 2026-12-08 |
| Supply-chain age | Three days, for Renovate, Bun's `minimumReleaseAge` and Cargo's cooling-off alike (§9.5, §12, §17) | Owner, 2026-12-08 |
| Duplicate crates | `multiple_crate_versions` stays on; each unavoidable duplicate is named in `clippy.toml`, granted at the checkpoint (§9.5) | Owner, 2026-12-08 |
| Unmaintained crates | An advisory declaring a crate unmaintained fails `deny`, like a vulnerability (§9.5) | Owner, 2026-12-08 |
| Profiles | Amended, superseding "overflow checks on in every profile": development builds keep overflow checks; the release build is optimised in every sense, with overflow checks off; `panic = "abort"` in both (§9.6) | Owner, 2026-12-08 |
| Linux display support | The KDE libraries are built for Wayland only; X11 support is off (§7.1) | Owner, 2026-12-08 |
| The shim's layout | clang-format with the style Extra CMake Modules publishes (§11) | Owner, 2026-12-08 |
| The scripts' tests | None of their own in this stage; each is proven by what it does (§12) | Owner, 2026-12-08 |
| Renumbering | The umbrella's and `ARCHITECTURE.md`'s changes land on `main` with this document, before the stage (§19, §24) | Owner, 2026-12-08 |
| Licence header | Two lines, `SPDX-License-Identifier` and `SPDX-FileCopyrightText`, the form `REUSE.toml` and divbast already use (§17) | Owner, 2026-12-08 |
| Dependencies | Approved with this design, by name, and no others: the crates `cxx-qt`, `cxx-qt-lib`, `cxx-qt-build` and `cxx`, and `cc` should the shim need it (§11); Bun's development packages `oxlint`, `oxfmt`, `tsrs` and `@types/bun` (§12). Anything further the build turns out to need stops the work and comes to the developer first (rule 3). | Owner, 2026-12-08 |
| Approvals | One checkpoint, before the stage branch is pushed (§24) | Owner, 2026-12-08 |
| Early answers | No probe branches in this stage: CI first runs on the stage's pull request. The Linux arm64 unknowns are answered first on a plain Linux machine in OrbStack, which the agent creates (§22, §24). The stage still ships a probe workflow, run by hand, for later stages (§16). | Owner, 2026-12-08 |
| Delivery | One branch, pushed once as the pull request; a CI failure is fixed by updating it (rule 12) | Owner |
| `tsrs` | Pinned at its beta, there being no stable release; Renovate moves it to the release candidate and the release (§12) | Owner, 2026-12-08 |
| CXX-Qt's source | Its three crates from git at the merge of the issue 1508 fix, the one git source `deny.toml` allows, until a release carries the fix (§9.5) | Owner, 2026-12-08 |
| The abort program | Amended: in a test-only crate, `zganda-test-abort`, with its own copy of the lint table less `clippy::panic`, so that nothing test-only ships in the window (§6.1, §9.3) | Owner, 2026-12-08 |
| C++ | Amended: the shim's and the shell's C++, what CXX-Qt generates included, compiled as C++20, with Qt's headers as system headers (§11) | Owner, 2026-12-08 |
| Exclusions granted | Amended: `syn` as an allowed duplicate; `multiple_unsafe_ops_per_block`, `unnecessary_box_returns`, `missing_safety_doc` and rustc's `linker_messages` off workspace-wide; the shell's library without a test harness (§9.2, §9.5) | Owner, 2026-12-08 |
| Caches in CI | Amended: mise's tools, Rust among them, cached by GitHub's cache action under the KDE prefix's rules and keyed by the runner image; the mise action's own cache off (§16) | Owner, 2026-12-08 |
| Lints at the checkpoint | Amended: the six on trial on for good; Clippy's `let_underscore_untyped`, `else_if_without_else`, `shadow_reuse`, `shadow_same`, `panic_in_result_fn`, `default_numeric_fallback` and `integer_division`, and rustc's `unused_results`, turned on; every other lint of the off list kept off with its reason, `expect_used`, `unreachable`, rustc's `missing_copy_implementations` and `unused_crate_dependencies` among them (§9.2) | Owner, 2026-12-08 |
| The shim's `call_rust` | Amended: it takes an opaque Rust type, `Callback`, whose method the C++ calls, instead of a `fn` pointer, whose cxx wrapper tripped `shadow_reuse` (§11) | Owner, 2026-12-08 |
| The scripts at the checkpoint | Amended: Oxlint's two rules stay off; `skipLibCheck` is `false`; Node is hidden from the checkout by mise's `disable_tools` (§12) | Owner, 2026-12-08 |
| `qmllint`'s settings | Amended: `.qmllint.ini` raises eight categories (ten settings, counting the two `Quick.` variants) to warnings everywhere and `Shadow` for the window's QML only; `CompilerWarnings` stays off; the shim's settings are unchanged (§10) | Owner, 2026-12-08 |
| Fast-group limits | Amended: the starting figures kept, five seconds a test and two minutes for the group (§13) | Owner, 2026-12-08 |
| The installer | Amended: aqtinstall's release 3.3.0 in place of the pinned commit, moved by Renovate (§7.3) | Owner, 2026-12-08 |
| Renovate's schedule | Amended: every six hours instead of daily, still without the `workflow_run` trigger; the stall check's "Renovate silent" window 24 hours (§16, §17) | Owner, 2026-12-08 |
| The workflows' set-up | Amended: kept written out in each workflow; a local composite action met the refusals a reusable workflow met (§16) | Owner, 2026-12-08 |
| Grants at the checkpoint | Amended: `.github/actionlint.yaml`'s runner label; `deny.toml`'s settings beyond §9.5; Cargo's `unused_dependencies` reporting only in the release build; the `postUpgradeTasks` rule for `libraries/**` (§9.5, §17, §23) | Owner, 2026-12-08 |
| X11 on Linux | Amended: the X11 libraries Qt's own prebuilt binaries load are accepted, unused under Wayland (§7.1) | Owner, 2026-12-08 |
| Merge methods | Amended: squash and rebase only, merge commits off; the squash message at GitHub's default (§24) | Owner, 2026-12-08 |

## 4. Approaches considered

**How the umbrella's stage 0 is cut.** Put to the owner on 2026-12-08.

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Keep it whole | One design, one pull request, nothing renumbered. The design and plan are long, and every judgement comes to the owner at one checkpoint at the end. | Rejected |
| Split in two: build and gate, then testing method and foundational libraries | Two smaller reviews; a trusted gate before any library is adopted under it. The umbrella is renumbered. | Chosen |
| Move only the testing method into the verification toolkit's stage | Nothing renumbered, but that stage grows, and the reason the umbrella keeps configuration and harnesses apart has to be reworded | Rejected |

**What runs the KDE build.** Rule 3 asks for an existing tool first. None fits:

| Candidate | Why it does not serve |
| --- | --- |
| vcpkg | Has ports for Kirigami and the Breeze icons, but none for Kirigami Addons, the desktop style or the Breeze style, and it builds its own Qt from source, which the architecture rules out (read) |
| kde-builder | Builds from KDE's git repositories, not release tarballs; on macOS KDE points to Craft instead (read) |
| Craft | Rejected by the architecture (§13): it chooses the Qt version and has no Windows on ARM |
| A CMake superbuild | A CMake file of ours, which the architecture forbids |

So the driver is ours, and CMake does the work inside it. Put to the owner on 2026-12-08:

| Language | Trade-off | Verdict |
| --- | --- | --- |
| Bash in `just` recipes, as the .NET repository writes its checks | Least code, no new tool. Weak at errors; Windows later through Git Bash. | Rejected |
| A Rust `xtask` crate | Under the same lints, with tests, native on Windows. Several hundred lines, and libraries for TOML, hashing and perhaps HTTP to approve before stage 1 has chosen any. | Rejected |
| Python through uv | Readable, cross-platform. A further language with its own tools to configure. | Rejected |
| TypeScript on Bun, with Bun Shell | Cross-platform by design, Windows included (read); TOML, SHA-256 and HTTPS are built into Bun, so the driver needs no package; interpolated arguments are escaped. Brings Bun, Oxlint and Oxfmt into the repository, configured the way carscale configures their equivalents. | Chosen by the owner |

**The repository checks no tool performs.** Put to the owner on 2026-12-08: write all three
(`versions`, `mirror`, no C++ outside the shim), write only the first two, or write none and list
all three under "Not enforced". The owner chose all three, as Bun scripts, and on the same day
added a fourth, refusing any suppression in source, as divbast's pisati refuses them.

**Where the thread runs.** Put to the owner on 2026-12-08, after the design's review found that
running the placeholder synchronously would have the press wait on the helper's pipe on the GUI
thread, which the architecture forbids (§12, §15 there). Chosen: the placeholder runtime owns one
plain thread. The invokable sends the press to it as an event and returns at once; `update`, the
router, the placeholder service and the helper's exchange all run on that thread; and the fields
that changed return to the GUI thread through CXX-Qt's queue, where the shell object sets its
properties. It is the architecture's shape at its smallest, with no executor and no design of the
core's own thread, which stage 10 builds and with which it replaces this one. The rejected
alternative kept the press synchronous and took the helper off its path, leaving the window
unable to prove the whole route. What a panic does inside a closure queued to the GUI thread is
measured on this path (§22).

## 5. Repository layout

```text
.cargo/config.toml          build settings every cargo invocation shares
.config/nextest.toml        the fast and slow profiles and their time limits
.github/workflows/          ci.yml, probe.yml, slow.yml, renovate.yml, stall.yml
.github/actionlint.yaml     the Linux arm64 runner label, which actionlint does not yet know
.github/renovate/           divbast's manager-name check and its two bad fixtures (§17)
renovate.json               Renovate's configuration (§17)
AGENTS.md  CLAUDE.md        CLAUDE.md is a symlink to AGENTS.md
ARCHITECTURE.md  README.md  SECURITY.md is stage 4's
Brewfile                    what Homebrew provides on the host
Cargo.toml  Cargo.lock      the workspace, its lint table and its profiles
clippy.toml  deny.toml  rustfmt.toml  .clang-format
justfile  mise.toml  mise.macos.env (macOS: Homebrew's clang, the deployment target)
package.json  bun.lock  bunfig.toml  tsconfig.json  .oxlintrc.json  .oxfmtrc.json
REUSE.toml  LICENSE  LICENSES/
kde/pins.toml               the KDE tarballs: name, version, SHA-256, CMake options
kde/linux-packages.txt      the Ubuntu packages the Linux build needs
build-support/qmake.rs      CXX-Qt's way of finding qmake, included by three build scripts
crates/
  domain/  kit/  app/  store/  backend/  engine/  runtime/
  shell/                    main, the shell object, the QML, the KDE declarations
  shim/                     the only C++: the refusing network factory
  cli/                      a binary; links no Qt
  render/                   the HTML helper's binary, without Blitz
  test-abort/               test-only: the program that panics at each boundary (§9.6)
tools/                      the TypeScript scripts: kde.ts, versions.ts, mirror.ts, ...
docs/
  ANALYZER-CONFIG.md  STANDARDS.md  PLATFORMS.md  REGISTER.md
  superpowers/specs/  superpowers/plans/  superpowers/research/
build/                      git-ignored: the KDE downloads, sources, builds and prefixes
```

Every Nim file goes: `src/`, `tests/`, `scripts/`, `config.nims`, `zganda.nimble`,
`nimble.lock`, `nimble.paths`, `nimalyzer.cfg`, `.nph.toml`, the Nim entries of `mise.toml`,
`.gitignore` and `REUSE.toml`, and the untracked `.nimble/`, `nimcache/`, `testresults/` and
`outputGotten.txt`. The skeleton's design and plan, and the superseded stage 0 design and plan,
stay under `docs/superpowers/` as a record.

## 6. The thread

### 6.1 Crates

The workspace holds eleven crates, and a twelfth that is test-only (amended, owner, 2026-12-08):
`zganda-test-abort`, the abort program of §9.6, which no crate may depend on. Package names are
`zganda-<name>`. Each declares only the
dependencies the table in §6 of the architecture allows, and of those only what its placeholder
uses. Each holds the least that builds and, but for `shell` and `shim`, one real fast test; those
two need a QML engine and are tested in the slow group (§13).

| Crate | Holds in stage 0 |
| --- | --- |
| `domain` | One placeholder value with a parsing constructor that returns `Result` |
| `kit` | One placeholder item; the `App` trait and `Command` are stage 9's |
| `app` | A placeholder `Event`, `Model`, `ViewModel`, `Effect`, an `update` that turns a press into two effects and their replies into fields, and a `view` |
| `store`, `backend`, `engine` | One placeholder item each; `engine` holds the placeholder service the router calls, which asks `store`'s placeholder for a number |
| `runtime` | The composition root: it owns the placeholder model and its one thread, runs `update` and `view` there, routes each effect by an exhaustive `match`, starts the helper, and hands each front end the same handle, which takes a callback for the fields that changed |
| `shell` | `main` (§8); one CXX-Qt object with one invokable (the press) and two properties (the fields); the QML, compiled in; the KDE declarations |
| `shim` | The network factory that refuses every request (§11) |
| `cli` | A binary that sends the press through the same handle and prints the two fields |
| `render` | A binary that reads its standard input to the end and writes back how many bytes it read |

- **The route.** A press in QML calls the invokable, which sends the placeholder event to the
  runtime's thread and returns. On that thread `update` asks for two effects: one the router
  hands to the placeholder service in `engine`, and one it hands to the helper, which it starts
  as a child process and answers over its pipes. Each reply becomes an event, `update` records
  it, and `view` produces the view model. The fields that changed are queued to the GUI thread
  through CXX-Qt, the shell object sets its two properties there, and QML shows them. The GUI
  thread never waits.
- **A placeholder's name says it is one.** It is not a type the architecture names and decides
  nothing about the design. The stage that owns a crate deletes its placeholder.
- **The helper's exchange is not a protocol.** Bytes in, a length out, then the process ends. It
  proves that the helper is built, found beside the program and started on each platform. Stage
  24 designs the real exchange.
- **The command line** builds with `cargo build` alone, links no Qt (§9.5 holds it), and prints
  the same two fields.

## 7. The KDE stack and Qt

### 7.1 What is built

The libraries the KDE spike built, unpatched, on the host (seen), from KDE's release tarballs:
Extra CMake Modules, and KConfig, KCoreAddons, KGuiAddons, KI18n, KColorScheme, KArchive,
KWidgetsAddons, the Breeze icons, KIconThemes, KCrash, Sonnet, Kirigami, the desktop style
(`qqc2-desktop-style`), KWindowSystem and KCodecs and KConfigWidgets from Frameworks; the Breeze
style from Plasma; and Kirigami Addons. At the time of writing these are Frameworks 6.32.0,
Plasma 6.8.4 and Addons 1.16.2 (read).

- **Two of the spike's libraries may go.** KCodecs and KConfigWidgets were built for the patched
  KDE bindings, which this design does not use (§8). The stage drops each that nothing else
  needs, and records which.
- **Extra CMake Modules is built from its tarball,** not taken from Homebrew as on the spike, so
  that its version moves with the Frameworks pin on every machine.
- **On Linux, the libraries are built for Wayland only** (owner, 2026-12-08): each library's
  X11 support is switched off by its own CMake option, kept in the pin table. What Wayland adds
  (system development packages, and any further KDE tarball such as the Plasma Wayland
  protocols) is found on the first Linux build, in OrbStack, and listed in `docs/PLATFORMS.md`
  (owed). A library that cannot build without X11 comes to the developer (§23). Amended (owner,
  2026-12-08, at the checkpoint): Qt's own prebuilt binaries load `libX11` and `libxcb` all the
  same, through `libQt6Gui` and the `offscreen` platform plugin; accepted, since under Wayland
  they are loaded but unused, and dropping them needs a Qt built without xcb.
- **On macOS every C++ compile uses Homebrew's clang** (owner, 2026-12-07): the KDE libraries
  through the driver, and the shim and what CXX-Qt and cxx generate through the `CC` and `CXX`
  variables `mise.toml` sets on macOS. The spike used Apple's clang throughout (seen), so this
  combination is untried. Homebrew's clang brings its own C++ library while Homebrew's Qt links
  the system's; which one each part links, and that one program links only one, is answered on
  the first build (owed, §22). Should the two not mix, it comes to the developer (§23).
- **Shared libraries, release builds, no tests, documentation, examples or designer plugins,**
  and no translation catalogues: building them needs Qt's tools package, and translation is a
  later stage's (seen). The options per library are the spike's, kept in the pin table.

### 7.2 The pin table and the driver

- **`kde/pins.toml` holds one entry per tarball:** its name, version, download address, the
  SHA-256 checksum, and the CMake options it needs. The order of the table is the build order.
- **The checksum is the one in the table,** never one fetched beside the tarball. It was taken
  from KDE's published checksum file when the pin was written. KDE also signs every tarball,
  with keys kept per release manager (read); verifying those signatures when a pin moves is
  handed to stage 4 (§20).
- **`tools/kde.ts`** downloads each tarball once into `build/kde/downloads/`, checks it against the
  table, unpacks it, and configures, builds and installs it with CMake and Ninja into
  `build/kde/prefix/`, in order. `just kde` runs it.
- **The prefix carries a stamp:** a hash of the pin table, the exact Qt version and where it
  lives, the compiler's identity and the platform. The driver rebuilds the whole prefix when the
  stamp differs, and does nothing when it matches. The host's Homebrew Qt moving is therefore a
  rebuild, not a silent mismatch: Kirigami and the desktop style compile against Qt's private
  interfaces, which carry no compatibility promise between versions (owed: which libraries do).
- **The build points at the prefix through one variable,** set in `mise.toml`. The shell's build
  script reads it, and stops with a message naming `just kde` when the prefix is missing or its
  stamp does not match.
- **Development builds find the libraries by their install names and run paths,** which point
  into the prefix (seen on the spike). A packaged program finds them otherwise; that is stage
  35's.
- **In CI, the prefix is cached** under a key made of the same inputs as the stamp, plus the
  runner's image. A changed pin, Qt or image misses the cache and rebuilds. The cold build's
  time on each runner is one of the stage's measurements.

### 7.3 Qt

- **The pinned Qt is the newest that the pinned Frameworks release supports and CXX-Qt builds
  against** (§13 of the architecture). At the time of writing that is Qt 6.12.1, the current
  long-term release; Frameworks 6.32 requires 6.10 or later (read).
- **On the host, Qt is Homebrew's, and it must be exactly the version `mise.toml` names**
  (owner, 2026-12-08). The shell's build script refuses any other, and `just doctor` names both
  versions. Homebrew cannot hold an older Qt, and Renovate moves the pin when a release is three
  days old, so the two will sometimes disagree: the host's gate then fails until the other side
  catches up, which is the intended signal, not a defect. The stamp of §7.2 forces the rebuild
  that follows.
- **In CI, Qt comes from Qt's own binaries,** at the version `mise.toml` names, through the
  community's installer tool (aqtinstall) or the action that wraps it. Qt publishes Linux arm64
  binaries for 6.12.1 (read). Whether the installer's latest release, from 2025, can fetch 6.12.1
  for each runner is owed; the owner decided for the C++ design that the installer may be run
  from a pinned commit until a release can, and that decision carries over. Amended (owner,
  2026-12-08, at the checkpoint): the release 3.3.0 fetched Qt 6.12.1 on the host and in
  OrbStack, so CI installs it through the release (`aqtversion: "==3.3.0"`), and Renovate moves
  it; through the action on the runners it is owed to CI's first run.
- **The Qt modules used:** Core, Gui, Widgets (for the `QStyle` only), Qml, Quick, Quick Controls,
  Svg and Shader Tools as the KDE libraries need them, and Quick Test. Network enters only as
  what the QML engine requires and the shim refuses; Sql and Concurrent stay out.

## 8. Start-up

`main` is Rust, in `zganda-shell`. Before any QML loads it does what KDE's own applications do
off Plasma (§13 of the architecture), each step through a function declared in Rust against the
library's own header, or one CXX-Qt's library already offers:

1. initialise the icon theme (KIconThemes);
2. create the `QApplication`, and set the application's plugin paths itself, to the prefix's
   and Qt's own plugin directories and to nothing taken from the environment (amended, below);
3. set the Breeze `QStyle` and the `org.kde.desktop` Qt Quick style;
4. start the colour-scheme manager (KColorScheme);
5. set the translation domain and set up KDE's localised context on the engine, which also
   serves the `org.kde.ki18n` module (KI18n);
6. set the engine's import paths itself, to our compiled QML and the prefix, and to nothing taken
   from the environment;
7. install the refusing network factory from the shim;
8. check that the `QStyle` in force is Breeze and the Qt Quick style is `org.kde.desktop`, and
   stop with a clear error, naming what was found, if either is not (P11); the spike showed a
   wrong plugin path otherwise starting the program in the platform's style, silently (seen);
9. load our QML from the binary.

- **The plugin paths come before the style** (amended, owner, 2026-12-08). The order first
  written set them at step 6. `QApplication::setStyle` finds the Breeze plugin only on the
  plugin path and falls back to the platform's style silently when it is not there, so in that
  order step 8 would always refuse.
- **Declarations of our own, not KDE's bindings.** `cxx-kde-frameworks` is still git-only at
  0.1.0 and still requires KCMUtils, and so KIO, unconditionally (read): the two faults the spike
  met. The register entry stands. The declarations for the icon theme and the translation
  context, which the spike took from the patched crate, are written here for the first time.
  A function that cannot be reached by a declaration becomes a shim entry (§14 of the
  architecture), brought to the owner first.
- **Each declaration is built and called on both platforms** before it is trusted (§19 of the
  architecture).
- **The window** is one `Kirigami.ApplicationWindow` with one page: a button, two labels bound
  to the shell object's properties, and one menu with one action, so that where the menu bar is
  drawn on macOS can be seen. Its words go through `i18n` (§10). It carries no design.
  Amended (owner, 2026-12-08, at the checkpoint): the menu is in the system menu bar. Qt moves
  the "Quit" action into the application menu, which then ends with "Quit zganda", and macOS
  hides the emptied "File" menu. The owner saw the menu in the system menu bar during the
  start-up measurement runs, and the controller read the menu bar through System Events for the
  debug and the release build, correcting the stage's first record that the menu was drawn
  nowhere.
- **How a binary reports a failure.** The start-up error and the command line's output are
  written to the standard streams through locked handles, which return an error instead of
  panicking when a pipe closes. Whether `print_stdout` and `print_stderr` accept that as
  intended, or count it as evasion, is brought to the owner if it arises (§23).

## 9. Rust configuration

### 9.1 Toolchain and warnings

- **The current stable Rust, pinned to an exact version in `mise.toml`.** mise installs it
  through rustup. No `rust-toolchain.toml` is kept: mise sets `RUSTUP_TOOLCHAIN`, which rustup
  ranks above that file (read), so a second file would be a second pin that could disagree.
- **Edition 2024, resolver 3.** No nightly: fuzzing is stage 1's choice and stage 2's harness.
- **Lints sit in `[workspace.lints]` at `warn`,** and every crate inherits the one table. The gate
  makes every warning an error through Cargo's own `build.warnings` setting, which fails `check`,
  Clippy and documentation builds alike without disturbing the build cache (read; owed).
  `forbid` is not used for groups: it clashed with attributes CXX-Qt generates, nine of them on
  the C++ spike (seen).

### 9.2 Lints

The rule is the architecture's (§17): **a lint in an adopted group is on unless it has a stated
reason to be off.** Four reasons count: it contradicts a lint that is kept; it bans what
idiomatic Rust writes every day; it covers a situation this project does not have; or Clippy's
own documentation calls it unreliable. "Not considered" is not a reason.

- **Groups on:** rustc's default warnings and its `future-incompatible`, `nonstandard-style`,
  `rust-2018-idioms`, `rust-2024-compatibility`, `unused`, `let-underscore` and
  `keyword-idents` groups; Clippy's `all`, `pedantic`, `nursery` and `cargo`.
- **Clippy's `restriction` lints** are listed one by one, as Clippy asks (read). Appendix A of the
  pivot design classifies the 135 of Clippy 0.1.100: 84 on, 6 on trial, 45 off, each off with its
  reason. It is the starting list. A lint Clippy has added since is classified by the same rule
  before the gate is trusted, and brought to the owner with the rest.
- **The six on trial** (`arithmetic_side_effects`, `use_debug`, `rest_pattern_accessible_field`,
  `multiple_inherent_impl`, `inline_modules`, `definition_in_module_root`) are on at the first
  build. One that proves to be ceremony on the stage's code is brought to the owner with what it
  fired on.
- **At the checkpoint** (amended, owner, 2026-12-08), the off list was reviewed group by group
  under the rule "turn on anything that legitimately makes the code more correct, even if it is
  not idiomatic". The six on trial are on for good. `let_underscore_untyped`,
  `else_if_without_else`, `shadow_reuse`, `shadow_same`, `panic_in_result_fn`,
  `default_numeric_fallback` and `integer_division` are turned on, and rustc's `unused_results`;
  their findings in our code were fixed, none suppressed. Every other lint stays off with its
  reason: `expect_used` and `unreachable` because they are how an invariant is stated (P11),
  rustc's `missing_copy_implementations` (advice, and a promise once given) and
  `unused_crate_dependencies` (Cargo's `unused_dependencies` replaces it), and the rest as the
  appendix gives them. 96 of the 135 `restriction` lints are on and 39 off.
- **rustc's allow-by-default lints** of the same appendix are on, each first confirmed to exist on
  stable; one that exists only on nightly cannot be used.
- **Contradicting pairs** are settled as the appendix settles them; one met that it does not
  name is brought to the owner.
- **Tests read as Rust tests.** Clippy's own settings relax `unwrap_used`, `panic` and
  `indexing_slicing` inside tests (`allow-unwrap-in-tests` and its siblings). They are
  configuration, not suppression in source.
- **Nothing is suppressed in source.** `allow_attributes` and `allow_attributes_without_reason`
  are on, and the `suppressions` check refuses the `expect` attribute, which neither catches
  (§15). A granted exclusion is written in the configuration
  with its reason and recorded in `docs/ANALYZER-CONFIG.md` (rule 2).
- **Generated code.** The Rust that CXX-Qt's macros generate is macro output inside
  `zganda-shell`, which Clippy did not lint on the C++ spike (seen); whether that still holds with
  the restriction lints of the appendix, `undocumented_unsafe_blocks` among them, is owed. Should
  a lint fire on generated code, the narrowest exclusion is brought to the owner; no generated
  code is edited.
- **Granted during the stage** (amended, owner, 2026-12-08), each for code that cxx and CXX-Qt
  generate and no attribute of ours reaches, and each recorded with its reason in
  `docs/ANALYZER-CONFIG.md`: `multiple_unsafe_ops_per_block`, `unnecessary_box_returns` and
  `missing_safety_doc` off workspace-wide, and rustc's `linker_messages` allowed, because CXX-Qt
  passes Qt's run path twice and Apple's linker warns about it. The shell's library has no test
  harness (`test = false`), so `build` and `lint` name their targets one by one instead of
  passing `--all-targets`.

### 9.3 `unsafe`

- **Every crate but `zganda-shell` and `zganda-shim` begins with `#![forbid(unsafe_code)]`,**
  but for the library of the test-only `zganda-test-abort` (amended, below). Cargo will not let
  one crate inherit the workspace table and override part of it (seen), which
  is why the lint is an attribute per crate and not a line in the shared table.
- **`zganda-shell` cannot carry it.** CXX-Qt's generated code needs `unsafe`, ten times for one
  property and four invokables on the C++ spike (seen). Hand-written `unsafe` appears there with
  the declarations of KDE functions (§8), and `undocumented_unsafe_blocks` governs it
  (`multiple_unsafe_ops_per_block` is off, §9.2).
- **`zganda-test-abort` is the one exception** (amended, owner, 2026-12-08). It holds the abort
  program of §9.6, whose probe is a CXX-Qt object, and it panics on purpose with `panic!`, which
  `clippy::panic` refuses wherever it is written. Its library carries CXX-Qt's `unsafe` (the
  attribute, planted, fails in the generated code), its program carries the attribute, and its
  manifest holds a copy of the workspace's lint table without `clippy::panic`, kept in step by
  hand. `deny.toml` lets no crate depend on it, so nothing test-only ships in the window.
- **Not enforced:** that a new crate carries the attribute. Crates are added by stages whose SPECs
  list them, and the planted violation of §21 shows the attribute works where it is present.

### 9.4 The pure crates

`zganda-domain`, `zganda-kit` and `zganda-app` perform no I/O, read no clock and start no thread
(§6 of the architecture). Two things hold that:

1. **What they may depend on.** None may depend on an async runtime, a database or Qt; the edge
   rules of §9.5 refuse it. This is the strong guarantee.
2. **Clippy's banned lists.** `disallowed-methods` and `disallowed-types` name the entry points a
   crate can reach with no dependency at all: opening a file, connecting a socket, reading the
   clock or the environment, spawning a thread or a process. They also ban the standard
   `HashMap` and `HashSet`, whose iteration order differs on every run and would break the
   core's promise that the same events give the same model (§12 of the architecture).

Clippy matches exact items, not modules (read), so the list catches the common entry points and is
not a proof; `docs/ANALYZER-CONFIG.md` says so under "Not enforced". A crate's own `clippy.toml`
replaces the root file rather than adding to it (read), so each pure crate carries a complete
file, kept alike by hand. `no_std` was rejected: it would put `alloc` imports at the top of every
file in the crates that hold most of the logic, and a dependency built with its `std` feature by
another crate would still offer its clock (read).

### 9.5 Dependencies and crate edges

**cargo-deny is the one tool**, configured in `deny.toml`, which the developer owns (rule 3).

| Check | What it holds |
| --- | --- |
| Licences | Every crate in the graph carries a licence on the allowed list. The list is the developer's; the PLAN proposes it from what the first graph contains. |
| Advisories | No known vulnerability, and no crate an advisory declares unmaintained (owner, 2026-12-08). An advisory published overnight can turn `main` red with no change of ours; that is the intended signal. |
| Sources | crates.io only, but for the one git source the developer granted: CXX-Qt's repository, at the commit of the issue 1508 fix, until a release carries it |
| Bans | No wildcard version; a duplicate version is reported here and refused by Clippy's `multiple_crate_versions` (below) |
| Edges | Each crate §6 of the architecture restricts names the crates allowed to depend on it directly |

The edges use cargo-deny's `deny` entries with `wrappers`: a crate so marked may be a direct
dependency only of the crates its entry names (read; whether it applies to workspace members is
owed, §22). The table of §6 of the architecture, turned round:

| Crate | May be a direct dependency of |
| --- | --- |
| `zganda-domain` | Every crate of ours but `zganda-kit` and `zganda-shim` (§6 of the architecture) |
| `zganda-kit` | `zganda-app`, `zganda-runtime` |
| `zganda-app` | `zganda-runtime`, `zganda-shell`, `zganda-cli` |
| `zganda-store` | `zganda-engine`, `zganda-runtime` |
| `zganda-backend` | `zganda-engine`, `zganda-runtime`, and each protocol crate as it arrives |
| `zganda-engine` | `zganda-runtime` |
| `zganda-runtime` | `zganda-shell`, `zganda-cli` |
| `zganda-shim` | `zganda-shell`, `zganda-test-abort` |
| `zganda-shell`, `zganda-cli`, `zganda-render`, `zganda-test-abort` | Nothing; written as a wrapper list naming only a crate that does not exist, `zganda-no-dependents` (amended, owner, 2026-12-08) |
| CXX-Qt's crates and cxx | `zganda-shell`, `zganda-shim`, `zganda-test-abort`, and each other |
| Tokio, once a stage brings it | The crates that stage names; never a pure crate or `zganda-backend` |
| Blitz, once stage 24 brings it | `zganda-render` |

- **This gives every rule under the table in §6 of the architecture** that a graph can express:
  `zganda-engine` cannot name a protocol, a protocol cannot reach `zganda-store`,
  `zganda-cli` cannot reach the shell and so links no Qt, and Qt reaches only the shell and the
  shim.
- **An outside crate that depends on a restricted one is named in its entry.** Each such name
  arrives with a library the developer approves, so `deny.toml` grows only by the developer's
  decision.
- **Tokio does not enter in stage 0.** Its entry is written all the same, and a planted violation
  shows it works.

Builds and tests run `--locked`. Cargo's own unused-dependency lint is on (read; owed). A new
version is held back for three days before it can enter the lock file (owner, 2026-12-08), by
Renovate and, if Cargo's own setting works as documented, by Cargo too (owed).

**Duplicate versions.** Clippy's `cargo` group is on, so `multiple_crate_versions` refuses any
crate present at two versions. CXX-Qt and cxx brought `syn` at two major versions on the C++
spike (seen), which no code of ours can change. Clippy's own setting,
`allowed-duplicate-crates` in `clippy.toml`, names such a crate in configuration; each name is
the developer's grant, brought at the checkpoint (§24) with the chain that brings it, and
recorded in `docs/ANALYZER-CONFIG.md`. The lint stays on for every other crate.

### 9.6 Panics and profiles

- **`panic = "abort"` in the development and release profiles** (§16 of the architecture). On the
  C++ spike, a panic inside a call from C++ and inside a closure queued to the Qt thread each
  ended the process with an abort signal; without the setting, a panic on a thread Rust had
  spawned was survived and the program exited normally (seen).
- **cxx turns a panic in any Rust function called from C++ into an abort,** whatever the profile
  says (read, and seen).
- **Unit tests cannot show any of this:** Cargo builds tests to unwind and ignores the setting
  (seen). The slow group therefore holds the abort tests of §21, which run small programs built
  with the workspace's profiles and check how each died.
- **Overflow checks in development builds, and a release build optimised in every sense**
  (amended, owner, 2026-12-08, superseding "`overflow-checks = true` in every profile" once the
  stage had measured its cost). `[profile.dev]` keeps `overflow-checks = true`, so an overflow is
  a panic wherever code is developed and tested, the slow group included. `[profile.release]`
  turns them off and sets `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `debug = false`
  and `strip = "symbols"`. No `target-cpu=native`: the binaries must run on any arm64 machine of
  the platform. Stage 67 still owns the release build's final shape.

### 9.7 Formatting and documentation

- **rustfmt on stable, with the 2024 style edition** and no option that needs nightly.
- **`cargo doc` is in the gate** with warnings as errors, so a broken link in a documentation
  comment fails. Documentation examples run as tests.

## 10. QML configuration

- **`qmllint`, with every warning an error,** run over our QML against Kirigami's and Addons'
  imports from the prefix and against the type descriptions CXX-Qt generates for our own types.
  The spike saw it resolve all three (seen).
- **The two findings of the spike are settled by the tools' own means,** not by a script
  (§17 of the architecture).
  - *KDE's `i18n` functions reported as unqualified names.* They arrived as a context property.
    Since Frameworks 6.21, KI18n also provides a QML module, `org.kde.ki18n`, whose `KI18n`
    type carries the same functions, and KDE's documentation says the context property hides
    them from `qmllint` (read). Our QML imports the module and calls `KI18n.i18n()`, and the
    lint resolves it from the prefix's import path (owed: that the installed module carries the
    type description the lint reads). Should it not, Qt's own file for declaring context
    properties to `qmllint` (`.contextProperties.ini`, since Qt 6.11) is the fallback (read).
    Switching the warning category off is the last resort, brought to the owner and, once
    granted, entered under "Not enforced" with its reason.
  - *The base class of a Rust-defined list model left unresolved.* Stage 0 has no list model.
    If the finding does not arise here, it is left to stage 6 and recorded so.
- **The window's words go through KI18n,** although rule 9 binds only from stage 12, so that
  the first finding is met and settled now.
- **`qmllint`'s settings files** (amended, owner, 2026-12-08, at the checkpoint): a root
  `.qmllint.ini` raises to warnings the eight categories `qmllint` leaves off or at info by
  default (ten settings, counting the two `Quick.` variants of attached-property reuse), and
  `crates/shell/qml/.qmllint.ini` repeats them and adds `Shadow` for the window's QML; the
  Qt Quick tests keep `Shadow` off, since they override `TestCase`'s hooks by name.
  `CompilerWarnings` stays off. The shim's settings are unchanged.
- **`qmlformat`** checks layout in the gate and rewrites it outside the gate, at its defaults.
- **`qmllint` has no accessibility checks.** Entered under "Not enforced".
- **Our QML is compiled into the binary** through CXX-Qt's QML module support and loaded from
  there only (§13 of the architecture). While CXX-Qt's issue 1508 stands, it may be compiled
  ahead of time in the wrong order and compiled again at first run (register; whether a release
  has fixed it is checked when the PLAN is written).
- **The QML debugger is absent from release builds.** Nothing of ours enables it. The evidence is
  a release build started with Qt's debugger argument, refusing it (owed).
- **Imports are found by paths the program sets,** not by the environment (§8).

## 11. The shim

- **One file pair:** the network factory that refuses every request. A subclass of
  `QQmlNetworkAccessManagerFactory` whose manager answers every request with an error and sends
  nothing. Its header states why Rust could not write it: the factory is not a `QObject`, so
  CXX-Qt cannot subclass it. It is already in the register, as planned; the entry is completed
  with the CXX-Qt issue to watch. Amended (owner, 2026-12-08): nothing is filed upstream; where
  no issue is open, the register says so.
- **A second pair, `call_rust`,** calls a Rust function from C++ for the abort test of a panic in
  Rust called from the shim (§9.6), and for nothing else. Amended (owner, 2026-12-08): it takes
  `&Callback`, an opaque Rust type holding the function, whose `run` method the C++ calls,
  instead of a `fn` pointer, because the wrapper cxx generates for a `fn` pointer argument
  rebinds the argument under its own name and trips `shadow_reuse`.
- **`zganda-shim` is built by Cargo,** through the `cc` crate in its build script or CXX-Qt's own
  build crate, whichever builds a non-`QObject` Qt subclass with fewer moving parts (owed); the
  shell installs the factory through one declared function.
- **Its checks are the compiler's and a formatter's** (§17 of the architecture): `-Wall -Wextra
  -Wpedantic` and warnings as errors in the gate's builds, and `clang-format`, pinned in
  `mise.toml`, with the style KDE's Extra CMake Modules publish, since the shim subclasses Qt
  in KDE's company. No analyser set and no Qt strictness macros (§17 of the architecture).
- **CXX-Qt's generated C++ is inside these checks** (amended on 2026-12-08, as the build found it;
  the two decisions below are the owner's). The design expected it outside them, compiled by
  CXX-Qt's build crate with its own flags. CXX-Qt's build crate offers its `cc` builder to the build
  script, and the same flags reach the shim's own C++ and everything CXX-Qt generates for the shim,
  the shell and the abort program, the code `qmlcachegen` writes included; no machinery of ours
  routes them. Two decisions followed:
  - *C++20,* the standard KDE Frameworks 6 build with. Under C++17, `-Wpedantic` fails on the code
    `qmlcachegen` writes for a QML module. CXX-Qt sets C++17 itself after the build script's
    flags are added; the later flag wins.
  - *Qt's headers as system headers* (`-isystem`, and `-iframework` on macOS), as CMake treats an
    imported target's headers. Under `-Wpedantic`, Homebrew's forwarding headers raise thousands
    of warnings that cannot be removed at their cause; as system headers they raise none, and no
    warning in our C++ or the generated C++ is hidden.
- **The test** (§13): the QML engine asked for a remote image, once from an `Image` item and once
  from rich text in a `Text` item, and the refusal observed at the factory, with nothing sent.
  The rich-text case answers the architecture's open question (§19 there).

## 12. The scripts

The scripts the gate and the KDE build need are TypeScript, run by Bun, using Bun Shell for the
commands they run (owner, 2026-12-08). They live in `tools/`, one file per job, and each `just`
recipe that needs one is a single line that runs it.

- **Bun is the only JavaScript runtime.** No Node is installed (owner, 2026-12-08). Bun runs the
  scripts, installs their development packages from `package.json` into `bun.lock`, and runs
  the tools those packages provide. Amended (owner, 2026-12-08, at the checkpoint): `mise.toml`
  sets `disable_tools = ["node"]`, so that a Node a developer's own mise configuration provides
  is not put on the checkout's `PATH`, and Oxlint and Oxfmt are started with `bunx --bun`.
- **What Bun lacks comes from the tools Vite+ is built on, used directly** (owner, 2026-12-08),
  each a native binary installed as a development package by Bun and run through it:
  - *Oxfmt* formats, checking in the gate and rewriting outside it. It formats natively, in
    Rust, everything this repository holds but Rust, QML and C++: TypeScript, JSON, TOML and
    YAML (read; only Svelte, Astro, MDX, Handlebars and MJML need Node, and none is used here).
    So it formats the scripts, every TOML file (Cargo's, mise's, `deny.toml`, the pin table) and
    the workflows. Markdown is left out (owner, 2026-12-08): the documents stay wrapped by hand
    at 100 columns, a convention held by review.
  - *Oxlint* lints, with its type-aware rules, and checks types in the same run
    (`--type-aware --type-check`). Its type information comes from `tsrs`, the Rust port of the
    TypeScript compiler that Vite+ itself uses; Oxlint takes it automatically when it is
    installed (read) (owner, 2026-12-08). `tsgolint`, the Go backend, is not used. That Oxlint,
    Oxfmt and `tsrs` all run under Bun with no Node present is owed.
  - Oxlint's categories are taken whole or named rule by rule, under the same rule as Rust's
    lints: on unless a stated reason puts them off, each reason recorded.
- **TypeScript's strict family is on,** as carscale sets it: `strict`,
  `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`, `noPropertyAccessFromIndexSignature`,
  `noImplicitOverride`, `noImplicitReturns`, `noFallthroughCasesInSwitch`, `noUnusedLocals`,
  `noUnusedParameters`, `verbatimModuleSyntax`, `isolatedModules` and `erasableSyntaxOnly`.
  Amended (owner, 2026-12-08, at the checkpoint): `skipLibCheck` is `false`, so the type check
  reads every declaration file, the packages' and ours. The two Oxlint rules that are off stay
  off.
- **The packages** are Oxlint, Oxfmt, `tsrs` and the type declarations for Bun's own
  interfaces, approved by name with this design (owner, 2026-12-08; §3).
- **Supply chain**, as in carscale, each by Bun's own setting (read): a minimum age before a new
  version can be resolved (`minimumReleaseAge` in `bunfig.toml`, three days, the figure Renovate
  uses; owner, 2026-12-08); no install script of any dependency run (`trustedDependencies` written
  as an empty list, because leaving it out lets a built-in list of popular packages run theirs);
  and the lock frozen in the gate (`bun install --frozen-lockfile`).
- **No package is needed by the scripts themselves.** Bun reads TOML, computes SHA-256 and fetches
  over HTTPS by itself (read). A script that wants a package brings it to the owner first.
- **No interpolated value is trusted.** Bun Shell escapes interpolated values (read); no script
  hands a string to another shell.
- **The scripts are proven by what they do,** not by unit tests of their own: the KDE driver by
  the prefix it builds on three machines, each check by the planted failure it catches (§21).
  Stage 1 may add tests for them if it finds them worth their cost.

## 13. Tests in stage 0

The method, the libraries for each kind of test and the rules for writing them are stage 1's
(`docs/TESTING.md`). The gate cannot exist without a runner and the two groups of rule 17, so
those are decided here, and stage 1 may revise them.

### 13.1 The two groups

| | Fast | Slow |
| --- | --- | --- |
| Holds | In-process tests: no network, no container, no window, no waiting on real time | Anything that creates a window or a second process, the abort tests, the measurements |
| Rust | Every test outside a slow target | Test targets named `slow`, one per crate that needs one |
| QML | None in stage 0 | Qt Quick Test, on Qt's `offscreen` platform |
| Run by | `just ci`, CI, and every agent that implements or reviews a task | One agent, once, at the end of the stage; `just test-slow`; in OrbStack's Linux machine before the merge; in CI, `slow.yml` on request after it |

- **The runner is cargo-nextest,** with a fast profile and a slow profile in
  `.config/nextest.toml`. Documentation examples run through `cargo test --doc` beside it,
  because nextest does not run them (read).
- **The budget is enforced by the runner's own limits.** A fast test is stopped at a per-test
  limit; the fast group is stopped at a whole-run limit (nextest's `global-timeout`, which ends
  the run's tests as it ends a single slow one; read), one figure sized for the slower runner
  once the stage has measured both. Starting
  figures: five seconds a test and two minutes for the group. The developer sets the final
  figures, with the measured times, at the checkpoint (§24). Amended (owner, 2026-12-08, at the
  checkpoint): the starting figures stay, against a fast group measured at 0.067 s on the host
  and 0.008 s in OrbStack; the runners' times are owed to CI's first run.
- **The slow group has limits of its own** (amended, owner, 2026-12-08, superseding the same
  day's "no limit"): a slow test is reported every minute and stopped at ten, and the whole slow
  run at two hours. nextest's profiles inherit the default's limits, so the slow profile sets
  both.
- **A flaky test is a defect.** A failed test is retried once, and one that passes only on the
  retry fails the run (nextest's `flaky-result = "fail"`; read). There is no list of excused tests.

### 13.2 What exists at the end

| Test | Group | Shows |
| --- | --- | --- |
| One test in every crate but `shell` and `shim` | Fast | The crate builds and its placeholder behaves |
| `update` and `view` of the placeholder core, by a table of events | Fast | The core's half of the thread, with no thread and no Qt |
| The runtime handle driven by the press, with the helper started | Slow | The router, the service and the helper's pipe; it starts a process |
| The command line's output | Slow | The second shell, with no Qt linked; it starts a process |
| The window under Qt Quick Test: a press changes both fields | Slow | The whole thread, QML included |
| The refusing factory, from an image item and from rich text | Slow | The QML engine has no network (§11) |
| The program refuses to start without the Breeze style | Slow | The start-up check (§8) |
| The abort tests | Slow | A panic ends the process at each boundary (§21) |

Qt Quick Test is run from Rust. Its entry point is a function in Qt's own library, declared in
`zganda-shell` like any other Qt function, and started from a test binary with the engine set up
as `main` sets it up, the factory included (owed: that the declaration works on both platforms).
No CMake and no C++ of ours is involved.

**Behaviours only the slow group covers** (rule 17 asks that they be named): the window, the
helper's process, the command line's process, the start-up check, the factory and the abort. Each
needs a window, a QML engine or a second process. In their place the fast group covers the
placeholder core's table and each crate's own logic. The shell object itself is not exercised
without a QML engine in stage 0; whether CXX-Qt's objects can be tested with no application
object is owed, and stage 10 relies on the answer.

## 14. Tools

`mise.toml` is the one place a tool version is written, each pinned exactly, the latest stable
when the PLAN is written, under a quoted backend key where mise needs one, with a comment saying
why the tool is there (divbast's convention). Renovate moves every one (§17).

| Tool | For |
| --- | --- |
| Rust, with Clippy and rustfmt | Everything Rust; rustup's own home, as already approved. Amended (owner, 2026-12-08): installed with rustup's minimal profile and the components Clippy, rustfmt and the standard library's source, so that no offline documentation enters CI's cache |
| cargo-nextest, cargo-deny | The test runner; the dependency policy and the crate edges |
| Bun | The scripts, and the packages they need (§12) |
| CMake, Ninja | The KDE build, inside the driver |
| clang-format | The shim's layout, the same binary on the host and in CI |
| just | The recipes |
| uv, reuse | REUSE compliance (already pinned) |
| actionlint, zizmor, pinact, betterleaks | Workflow lint and audit, action pins, the secrets scan |

Written in `mise.toml`'s environment, because mise does not install them: the Qt version CI
installs and the host must match, and the variable that points the build at the KDE prefix
(§7.2). The mise version CI installs is written once, in the workflows, as divbast writes it.

The testing libraries and the slow group's further tools (fuzzing, snapshots, coverage,
mutation) are stage 1's.

The `Brewfile` lists what Homebrew provides on the developer's Mac: Qt's modules (`qtbase`,
`qtdeclarative`, `qtshadertools`, `qtsvg`) and `llvm` for its clang. No recipe installs from it.
`clazy`, installed on 2026-12-07 for the C++ design, is no longer used; removing it is the
developer's. In CI the macOS job installs `llvm` from Homebrew in a step of its own.

## 15. `just ci`

The `justfile` follows divbast's conventions: every recipe runs under
`mise exec -- bash -euo pipefail`, a recipe longer than a line or two is a Bun script in
`tools/`, private recipes begin with `_`, and every recipe has the comment line `just --list`
shows.

| Recipe | Does | Runs in CI on |
| --- | --- | --- |
| `reuse` | `reuse lint` | Linux, once |
| `workflows` | actionlint; zizmor at its strictest, with neither a configuration nor inline ignores (`--no-config --no-ignores`); pinact, checking every action is pinned to a commit and its comment names that commit's tag (`--check --verify-comment`; pinact has no `--verify`) | Linux, once |
| `secrets` | betterleaks over every commit of every ref, ignoring inline allow comments (amended: `--ignore-gitleaks-allow`, since betterleaks 1.10.1 has no `--no-allow-signatures`), redacting what it prints | Linux, once, with full history |
| `suppressions` | Fails on any suppression in a tracked file (below) | Linux, once |
| `versions` | Fails unless every other pin agrees with `mise.toml` | Linux, once |
| `mirror` | Fails unless every recipe `ci` runs appears in `ci.yml` as a step of the right job | Linux, once |
| `no-cpp` | Fails on any C or C++ source or header outside `crates/shim/` | Linux, once |
| `deny` | cargo-deny: licences, advisories, sources, bans and the crate edges | Linux, once |
| `scripts` | Oxlint over the scripts, with type-aware rules and the type check | Linux, once |
| `fmt-check` | rustfmt, `qmlformat`, clang-format and Oxfmt, checking only | Both |
| `doc` | `cargo doc`, warnings as errors | Both |
| `build` | The development build, locked, warnings as errors | Both |
| `build-release` | The release build, the same | Both |
| `lint` | Clippy over every target, warnings as errors; `qmllint`, warnings as errors | Both |
| `test` | The fast group: nextest's fast profile and the documentation examples | Both |
| `ci` | All of the above, then fails if any of them changed the worktree | The host |

- **The first nine are the repository checks,** which need neither Qt nor the KDE prefix and run
  once; the rest are the platform gate. `fmt-check` and `doc` belong with the gate although
  their answers do not vary by platform: `qmlformat` is Qt's, and `cargo doc` runs the shell's
  build script, which needs Qt and the prefix, which only the gate's jobs have. `qmllint` sits
  in `lint` for the same reason.
- **`doc`, `build`, `lint` and `test` need the KDE prefix.** They stop with a message naming
  `just kde` when it is missing or stale (§7.2); `ci` does not build it, because a cold build
  takes far longer than the gate should.
- **Outside `ci`:** `setup` (Bun's packages, from the frozen lock), `kde`, `fmt` (every
  formatter, rewriting), `test-slow`, `doctor` (says what on the host differs from what the
  repository pins).
- **The four repository scripts** are the owner's choice (§4). Each is short, reads only
  tracked files and prints one line per finding: the file, the line where there is one, and
  what was found.
  - *`versions`* compares with `mise.toml` the Qt version the workflows install, the mise
    version written in each workflow, and the Qt version the shell's build script requires.
  - *`mirror`* reads the `ci` recipe and `ci.yml`, and fails on a recipe with no step, or a step
    in the wrong job.
  - *`no-cpp`* fails on any file with a C or C++ source or header extension outside the shim's
    crate. CXX-Qt's generated C++ is written under the build directory, which is not tracked.
  - *`suppressions`*, as pisati has one (owner, 2026-12-08), fails on any comment or attribute
    that silences a finding, and on any file a tool reads to pass over findings: Rust's `allow`
    and `expect` attributes, written directly or under `cfg_attr`, and `rustfmt`'s skip
    attribute; `qmllint`'s disable comments; Oxlint's and Oxfmt's ignore comments, and
    TypeScript's `@ts-ignore`, `@ts-expect-error` and `@ts-nocheck`; clang-format's off
    comments; REUSE's ignore markers; zizmor's and ShellCheck's inline ignores; and the allow
    comments betterleaks honours, its ignore file, and any configuration file of betterleaks or
    gitleaks, tracked anywhere. Oxlint has no setting that forbids its own disable comments
    (read), which is why this check covers them. The exact
    form each tool honours is taken from its documentation when the PLAN is written. Its
    patterns are written so that the script never matches itself. It has no allowlist: an
    exclusion the owner grants lives in a tool's configuration, never in source (rule 2).
- **No check has an ignore file.** `deny.toml` holds the licence list and the edge entries.
  The developer approves it whole at the checkpoint (§24), and only the developer changes it
  after.

## 16. CI

The workflows follow divbast's conventions, written for this repository alone (owner,
2026-12-08): nothing is consumed from divbast's shared workflows or presets.

| Workflow | When | Jobs |
| --- | --- | --- |
| `ci.yml` | Every push to `main`, every pull request, a daily run, and on request | `checks`: the repository checks, on Linux. `gate`: the platform gate on both runners, one failing not cancelling the other. `required`: fails unless every job above succeeded. |
| `probe.yml` | On request, against a named branch | The platform gate on both runners, and the slow group too when asked, for a later stage's scratch branch (umbrella, rule 3). Never a required check. No secrets. Usable only once on `main`; this stage does not use it. |
| `slow.yml` | On request | The slow group on both runners, under Qt's `offscreen` platform |
| `renovate.yml` | Every six hours (amended, owner, 2026-12-08, in place of daily), when the dependency dashboard is ticked, on a push to `main`, and on request; the trigger on `ci` finishing was dropped (below) | Renovate itself (§17) |
| `stall.yml` | Daily, and on request | Fails when updates have stopped without anything failing loudly (§17) |

- **Runners:** `ubuntu-26.04-arm` and `macos-26`, arm64 both. The repository checks run on the
  Linux one. Each tool the checks install publishing a Linux arm64 build is owed.
- **`required` is the one check a branch rule names,** so the jobs can change without touching
  the rule. A skipped or cancelled job counts as a failure.
- **Every workflow** has empty permissions at the top and grants each job only what it uses, with
  a comment on each grant above reading the contents. Actions are pinned to a commit with the
  tag as a comment. Checkouts keep no credentials. An expression reaches a shell only through
  an environment variable. Every job has a name and a time limit. A run on a pull request is
  cancelled by a newer one on the same pull request; other runs are not. Each `gate` job ends by
  checking the worktree is unchanged.
- **Tools come from `mise.toml`,** through the mise action at the pinned mise version, with
  retries on download, as divbast installs them.
- **Qt comes from Qt's own binaries** at the version `mise.toml` names, through the installer
  (§7.3).
- **Caches.** The KDE prefix is cached under the key of §7.2. Whether Cargo's downloads and build
  output are worth caching is measured, and only GitHub's own cache action is used. A cache saved
  on a pull request is seen by that pull request alone (read), so the runs on `main` save the
  caches pull requests restore, and a pull request that changes a key builds cold. The daily run
  restores nothing, though it saves, so that a broken cold build cannot hide behind a cache; its
  failure is what tells the developer that an upgrade nobody pinned (a runner image, a Homebrew
  package in CI) has broken the build.
- **mise's tools are cached too** (amended, owner, 2026-12-08), by the same action and under the
  same rules: mise's data directory and the rustup and Cargo homes its Rust lives in, without
  Cargo's downloads, keyed by the operating system, the architecture, the runner image, the mise
  version and the files that pin tools. The mise action's own cache is off, so that only GitHub's
  cache action is used.
- **The gate is written twice and its set-up three times.** A reusable workflow cannot be
  called from this repository under the workflow checks: zizmor's `self-repository` audit
  refuses the `./` form and actionlint refuses the `$/` form zizmor asks for. So `ci.yml` and
  `probe.yml` each write the gate's steps, and `slow.yml` repeats their set-up; `mirror` checks
  that both gates run every gate recipe, and the set-up is kept alike by hand. This is brought to
  the owner at the checkpoint (§24). Amended (owner, 2026-12-08, at the checkpoint): a local
  composite action under `.github/actions/` was tried and meets the same two refusals, zizmor's
  `self-repository` audit on the `./` form and actionlint 1.7.12 on the `$/` form, so the owner
  kept the copies.
- **Renovate does not start when `ci` finishes.** zizmor's dangerous-triggers audit refuses the
  `workflow_run` trigger, which divbast passes over with an inline ignore that this repository
  does not allow. A green Renovate pull request therefore merges at the next run: the next
  scheduled one, every six hours (amended, owner, 2026-12-08, in place of daily), or the one
  after a push to `main`. This is brought to the owner at the checkpoint (§24). Amended (owner,
  2026-12-08, at the checkpoint): kept so.
- **No probe branches in this stage** (owner, 2026-12-08). CI first runs on the stage's pull
  request. The unknowns that could reshape the design on Linux arm64 are answered first in
  OrbStack (§22). The probe workflow is shipped all the same, for later stages (owner,
  2026-12-08); its evidence here is that it passes `workflows`.
- **Renovate and the stall check cannot run before the merge,** because a scheduled workflow runs
  only from the default branch. The stage's evidence for them is that they pass `workflows` and
  that Renovate's configuration passes its validator. The developer enables Renovate after the
  merge, once its credential exists (§24), and stage 1 begins by reading its first run.
- **The slow group does not run on every push** in this stage. It runs on the host (rules 12 and
  17) and in OrbStack's Linux machine before the merge (owner, 2026-12-08). `slow.yml` can be
  run on request only once it is on `main` (read); it is run once on both runners after the
  merge, and stage 1 begins by reading that run.

## 17. Licences, secrets and Renovate

**Licence headers.** Two comment lines in the file's own comment syntax, the form `REUSE.toml`
already uses and divbast writes:

```text
SPDX-License-Identifier: GPL-3.0-only
SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
```

- **Every file that can hold a comment carries it:** Rust, C++, QML, TypeScript, TOML, YAML, the
  `justfile`, the dot-files. The older `Copyright (c)` form in today's files goes with them.
- **`REUSE.toml` stops covering code by glob.** It lists only what cannot hold a comment
  (`Cargo.lock`, `bun.lock`, the JSON files) and the documents, which stay under CC-BY-4.0 by
  annotation. A code file without a header then fails `reuse`.

**Secrets.** betterleaks scans the history; nothing may tell it to pass over a finding (§15).
CI checks out the full history for that job alone.

**Renovate** runs as a workflow of this repository, under a GitHub App of the developer's own,
as `deerlab` runs it, shaped after divbast's shared workflow and preset.

- **The App's token** is created per run for this repository only, with the permissions Renovate
  needs to open, update and merge its pull requests and nothing more. Its key and identifier live
  in an environment named `renovate` that only `main` can use. Renovate commits through the
  platform, so its commits are signed by the App; its merges are squashes through the platform,
  signed by GitHub.
- **It moves every pin** (owner, 2026-12-08): the tools in `mise.toml`, the Qt version, the mise
  version in the workflows, the actions, the crates, Bun's packages and the KDE tarballs. CI on
  its pull request is the test; an upgrade that breaks the build waits, red, until someone
  fixes it or the stall check says it has waited too long.
- **It merges its own pull requests** once `required` passes, squashing them; GitHub's own
  automatic merge is off. A repository variable is the kill switch: unless it says `enabled`,
  the workflow forces merging off.
- **A release must be three days old** before Renovate proposes it, the same figure as Bun's and
  Cargo's own (owner, 2026-12-08). Nothing else holds a pin back: no schedule but the workflow's
  own, every six hours (amended, owner, 2026-12-08, in place of daily), and no approval on the
  dashboard, majors included (owner, 2026-12-08).
- **Related pins move together** (owner, 2026-12-08): the KDE Frameworks tarballs, Extra CMake
  Modules among them, as one; Plasma's as one; CXX-Qt's crates as one, matched by their names as
  dependencies, since all three come from one repository. Qt and everything else move alone.
  Plasma's patch levels from 80 up are betas, which KDE's stable download area does not carry,
  so Renovate is not allowed them.
- **What its own managers cannot see** is described to it by patterns in its configuration: the
  KDE pin table, the Qt version and the mise version in the workflows, and (amended, owner,
  2026-12-08) the aqtinstall release each workflow's Qt step names. A moved KDE pin is
  followed by a command that writes the new tarball's checksum into the table from KDE's
  published checksum file; Renovate may run only the commands the workflow lists, each written
  as a pattern anchored at both ends. KDE's versions are read from the tags of its GitLab, which
  Renovate's GitLab tag lookup reaches when pointed at KDE's server, and KDE publishes a SHA-256
  file beside each tarball (read; seen for Frameworks 6.32 and Kirigami Addons 1.16). The
  command runs Bun, which Renovate installs for it.
- **Its commits follow this repository's rules:** a subject in the kernel's form, and the two
  trailers, with Renovate named in `Assisted-by:`.
- **Every rule in its configuration carries a description,** and the configuration passes
  Renovate's validator in its strict mode. The validator needs Node, so CI runs it inside the
  pinned Renovate image, where Renovate's own Node already lives; nothing installs Node in the
  repository. It is the one step of `checks` with no recipe, because the host may have no
  container runtime; `mirror` checks only that every recipe has its step. divbast's check that
  every manager its rules name exists is copied (owner, 2026-12-08): the validator accepts a
  misspelt manager name, and the rule then silently never applies. It runs in the same image,
  with divbast's two bad fixtures to show it fails. The copy keeps divbast's BSD-2-Clause header
  and is converted to an ECMAScript module (amended, owner, 2026-12-08), so that it needs no
  package file of its own.
- **The stall check** runs daily and fails, so GitHub tells the developer, when updates stop
  without anything failing loudly: a Renovate pull request open more than fourteen days, one red
  or waiting more than a day, no successful Renovate run in 24 hours (amended, owner, 2026-12-08,
  from two days, as Renovate runs every six hours), a lookup failing on the dashboard for a day,
  an update starved behind pending checks for a week, or a job that both failed and passed on
  one commit. It is written as steps over GitHub's command line, as
  `deerlab` writes it, with no program of ours.

## 18. Documents

| Document | The stage |
| --- | --- |
| `docs/ANALYZER-CONFIG.md` | Writes it, to the standard of the .NET repository's: decisions, versions, the files, what is on and why, what is off and why, generated code, the gate, what is not enforced, pitfalls, and a verification log with a row per measurement and per planted violation. It covers Rust, QML, the shim, the scripts and the repository checks, on both platforms. |
| `docs/STANDARDS.md` | Begins the register of rule 18 with the standards this stage meets (§20), each with the stage that implements it and how far |
| `docs/PLATFORMS.md` | Begins the list of rule 24 with what this stage meets that differs by platform (§20), and how Linux on x64 and Windows would meet each, on paper |
| `docs/REGISTER.md` | Brought up to date: the shim's file written (no longer planned), with its CXX-Qt issue; the KDE bindings entry and the issue 1508 entry re-checked against the versions the stage builds; any gap or departure the stage meets, brought to the owner first (rule 23) |
| `AGENTS.md` | Rewritten as the canonical agent file, under two hundred lines: the rules of §4 of the umbrella, the principles of the architecture, the commit rules it holds today. `CLAUDE.md` becomes a symlink to it; today the link runs the other way. |
| `README.md` | Rewritten to describe what is there: prerequisites, the recipes, the platforms proven |

`docs/TESTING.md` and `docs/DEPENDENCIES.md` are stage 1's.

## 19. Changes to `ARCHITECTURE.md` and the umbrella

**To the umbrella, when this document is approved** (Appendix A): stage 0's entry is replaced by
this stage's; a new stage 1 is inserted; every later stage moves up one number, with every
reference to it; rule 23 is reworded so that re-testing the register follows a moved pin; the
decisions of §3 that are the owner's are added to its §3.

**To `ARCHITECTURE.md`, in the same change** (rule 4):

- Every stage number moves up by one: 5 to 6, 9 to 10, 23 and 24 to 24 and 25, 35 to 36, 61 to 62,
  66 to 67; and §6 and §17 say that the foundational libraries and `docs/TESTING.md` are stage
  1's.
- §13, Build: the KDE libraries are built by a script of ours that drives CMake over a table of
  pins, Extra CMake Modules among them. Stage 0 writes it.
- §13, QML: our QML reaches KDE's translation functions through KI18n's QML module, so that
  `qmllint` can see them (§10).
- §17: the configuration document also covers the scripts' Oxfmt and Oxlint and the four
  repository checks; the row for layer direction names cargo-deny where it says "a recipe".
- §21: the owner's decisions of §3 here are added.

**On the stage branch, when the stage lands:** the status line and the sentence that opens §17
say that nothing is built. Both are brought up to date: the foundation exists, and the rows of
§17 this stage owns have their evidence.

## 20. Standards, interface, security and platforms

**Architecture realised** (umbrella §8): §6, the crates and their edges; §13, the Rust side's
start-up, what QML may not do, and the build; §14, the shim; §16, the abort on a panic; §17, the
configuration document and the rows this stage owns (layer direction; no `unsafe`, Qt or C++
outside their crates; QML is sound; the shim is sound; the QML engine has no network;
dependencies are known and licensed).

**Standards** (rule 18). The stage invents no format. `docs/STANDARDS.md` begins with:

| Standard | How far |
| --- | --- |
| The REUSE specification and SPDX licence expressions, at the versions `reuse lint` implements | In full: every file's licence is known (§17) |
| The Rust 2024 edition | The language the workspace is written in |
| ECMAScript and TypeScript as Bun and the type checker implement them | The scripts' language |
| TOML, YAML and JSON (RFC 8259), at the versions the tools that read them implement | The configuration files |
| EditorConfig | The repository's existing `.editorconfig`, kept |
| Semantic Versioning 2.0 | How every version the stage pins is read |
| SHA-256 (FIPS 180-4) | The checksums of the KDE tarballs |

The C++ of the shim and of what CXX-Qt generates is C++20 (ISO/IEC 14882:2020), the standard KDE
Frameworks 6 build with (amended, owner, 2026-12-08; §11).

**Interface** (rules 19 to 21). None is designed. The window proves the stack and is replaced in
stage 12. Its words go through KI18n so that the lint question is settled (§10), and nothing
more is claimed for it.

**Security** (rule 22). The threat model is stage 4's. This stage gives it supply-chain controls
to describe, and adds things to defend, each handed over with the control chosen here:

| Added | Risk | Control now |
| --- | --- | --- |
| CI workflows | A workflow or an action changed to run someone else's code | Actions pinned to commits; no standing permissions; no secret in a job that builds a pull request or a scratch branch |
| KDE tarballs fetched by the driver | A tarball that has changed | A SHA-256 written in the repository, checked before unpacking; nothing fetched beside the tarball is trusted. Signature checking is stage 4's. |
| Qt fetched in CI | A download that has changed | The installer pinned to a commit; whether it checks Qt's published checksums is owed |
| Packages Bun installs | A compromised release | A minimum age, no install scripts, a frozen lock |
| Crates | A compromised or unlicensed crate | Locked, crates.io only, advisories and licences checked by cargo-deny |
| Renovate's GitHub App | A credential that can open pull requests | Its own workflow, the narrowest permissions the App allows, switched off until the developer supplies it |
| Renovate merging its own pull requests | An upgrade merged that should not have been | Only once `required` passes, only for a release three days old, and stopped by one repository variable |
| Advisory data fetched by the gate | A gate whose result depends on the network | A failure to fetch fails the check; nothing passes unseen |
| The QML engine | A request reaching the network | The refusing factory, tested from an image item and from rich text |

**Platforms** (rule 24). `docs/PLATFORMS.md` begins with what this stage meets:

| What differs | macOS | Linux | Linux on x64 and Windows, on paper |
| --- | --- | --- | --- |
| Where Qt comes from | Homebrew on the host; Qt's binaries in CI | Qt's binaries | Qt's binaries, by the same installer |
| The compiler | Homebrew's clang | GCC | GCC on x64; MSVC on Windows, as Qt's Windows binaries expect (to be confirmed at stage 62) |
| How the program finds the KDE libraries in development | Install names into the prefix | Run paths into the prefix | Run paths on x64; on Windows, the prefix's `bin` directory on the search path, since Windows has no run path |
| What the KDE libraries need from the system | Nothing beyond Qt (seen) | The development packages the first Linux build finds, for Wayland only (owed) | The same list on x64; on Windows, what the source build finds |
| Where the helper is found | Beside the program | Beside the program | Beside the program, with the `.exe` suffix on Windows |
| What the scripts need | Bun | Bun | Bun, which publishes builds for both (read) |

## 21. Evidence

The stage closes when all of these hold:

1. `just ci` passes on the host from a clean clone.
2. `ci.yml` passes on the stage's pull request: `checks`, both `gate` jobs, and `required`.
3. The KDE driver has built the prefix from nothing on the host, in OrbStack's Linux machine and
   on each runner.
4. `docs/ANALYZER-CONFIG.md` describes both platforms as measured, with a verification-log row
   for each measurement of §22, and the developer has approved its three lists.
5. The whole slow group has passed on the host and in OrbStack's Linux machine. Its first CI
   run, through `slow.yml` after the merge, is stage 1's to read (§16).
6. Each planted violation below fails where the table says.

A planted violation is a probe: made in a working tree or on a local throwaway branch, observed,
recorded in the verification log, and discarded. None is merged.

| Planted | Expected to fail |
| --- | --- |
| An unused variable in Rust | `build`, by a rustc warning |
| A wildcard arm on one of our enums; an `unwrap`; a `dbg!` | `lint`, by the Clippy lint for each |
| An `#[allow]` attribute in hand-written Rust | `lint`, by `allow_attributes`, and `suppressions` |
| An `#[expect]` attribute | `suppressions` |
| An `unsafe` block in `zganda-domain` | `build`, by `forbid(unsafe_code)` |
| A file opened, the clock read, and a `HashMap` used, in a pure crate | `lint`, by Clippy's banned lists |
| `domain` depending on Tokio; `app` depending on `store`; `cli` depending on `shell` | `deny`, by the edge rules |
| A dependency under a licence that is not allowed; one from a git URL | `deny` |
| A dependency no code uses | `build` or `lint`, by Cargo's lint |
| A dependency changed without the lock file | `build`, by `--locked` |
| A Rust, QML, C++, TypeScript and TOML file each laid out differently from its formatter's output | `fmt-check` |
| A broken link in a documentation comment | `doc` |
| An unqualified name in our QML; a `// qmllint disable` comment | `lint`, by `qmllint`; `suppressions` |
| A warning in the shim's C++ | `build`, by the compiler |
| A C++ file under `crates/shell/` | `no-cpp` |
| A type error in a script; an Oxlint finding; an Oxlint disable comment | `scripts`; `scripts`; `suppressions` |
| A package added to `package.json` without the lock | `setup`, by the frozen lock |
| A KDE pin whose checksum is wrong | `just kde`, before anything is unpacked |
| A failing assertion in Rust | `test` |
| A fast test that sleeps past its limit | `test`, by nextest's limit |
| The whole-run limit set below the time the fast group takes | `test`, by nextest's limit |
| A test that fails once and passes on retry | `test` |
| A panic at each boundary of §22, with the program running | The process aborts (measured on each platform; not a recipe) |
| A remote image asked for from QML | The factory's test, by a request seen leaving the engine |
| The Breeze style missing | The start-up check's test |
| A code file without the header | `reuse` |
| An action referenced by tag; a workflow granting permissions at the top | `workflows` |
| A fabricated credential committed on a local throwaway branch | `secrets` |
| A `.betterleaksignore` file | `suppressions` |
| The Qt version in a workflow differing from `mise.toml` | `versions` |
| A recipe added to `ci` with no step in `ci.yml` | `mirror` |
| A recipe that rewrites a tracked file | `ci`, by the worktree check |
| A Renovate rule with an unknown option; a rule naming a manager that does not exist | The validator's step in `checks`; the manager check beside it |

Every violation is planted on the host but the last, which only CI runs. One is also shown in
CI, because a workflow that has only ever passed is unproven: once the pull request is green, the
wildcard arm is pushed to it as one commit, both `gate` jobs and `required` are seen to fail,
and the commit is reverted. The fabricated credential is never pushed.

## 22. Measurements owed

Each is answered on a build or a run and entered in the verification log of
`docs/ANALYZER-CONFIG.md` with the hardware it ran on. Where an answer blocks the design, the agent
stops and reports to the developer; it does not work around it. Those that could reshape the
design are answered first, in OrbStack's Linux machine, before the rest of the stage builds on
them; CI first answers on the pull request (owner, 2026-12-08).

**Asked by the architecture (§19 there):**

| Question | Where |
| --- | --- |
| What a panic does at each boundary CXX-Qt and the shim draw: in an invokable called from QML, in a closure queued to the GUI thread through CXX-Qt's queue, on a thread Rust spawned, and in Rust called from the shim | Host and CI, both platforms |
| The KDE libraries built from tarballs on both platforms, and how long that takes cold | Host and CI |
| Every call `main` makes at start-up and each declaration of a Qt or KDE function, built and called on both platforms | Host and CI |
| Every lint of Appendix A of the pivot design, and every one Clippy has added since, on real code; the six on trial first | Host |
| `qmllint` against Kirigami's and Addons' imports, KI18n's module and our own types | Host and CI |
| Cold start to first frame, and memory, with the KDE stack loaded, including Kirigami's own QML, which is not compiled ahead of time on desktop | Host; Linux under the offscreen platform, recorded as such |
| The macOS menu bar under the desktop style, seen by eye; light mode, seen by eye | Host |
| The start-up check refusing a missing Breeze style | Host and CI |
| That the refusing factory also stops an image named inside rich text | Host and CI |

**Asked by this design:**

| Question | Where |
| --- | --- |
| Does CXX-Qt 0.10 build and run on Linux arm64? Its own CI covers only x64 Linux (read). | OrbStack, first |
| Does the installer fetch Qt 6.12.1 for Linux arm64 and macOS, from its release or only from a commit? | OrbStack and the host, first; CI on the pull request |
| What does the KDE build need from the system on Linux, for Wayland only? | OrbStack, first; the runner on the pull request |
| With Homebrew's clang for every C++ compile on macOS, which C++ library does each part link, and does the program link only one? The spike used Apple's clang (seen). | Host and the macOS runner, first |
| Does the history hold anything betterleaks reports? | Host, before the first push |
| Do Oxlint, Oxfmt and `tsrs` run under Bun with no Node present? | Host, then CI |
| Does Renovate's own mise manager see every tool in `mise.toml`? It cannot read aqua packages fetched by plain address or filtered by version (read); any such tool needs a pattern of its own. | First Renovate run, after the merge (stage 1) |
| Does cargo-deny's `wrappers` refuse a planted edge between two workspace crates? Its source says so (read). | Host |
| Does Cargo's `build.warnings` setting, its unused-dependency lint and its cooling-off setting behave as documented? | Host |
| Does Clippy leave the code CXX-Qt's macros generate alone under the restriction lints? | Host |
| Does the installed `org.kde.ki18n` module carry the type description `qmllint` reads? | Host |
| Which of the spike's libraries are needed once KDE's bindings are not used? Which compile against Qt's private interfaces? | Host |
| Does Qt Quick Test's entry point, declared from Rust, run our QML with the engine set up as `main` sets it up? | Host and CI |
| Can a CXX-Qt object be exercised with no application object, for a fast test? (Stage 10 relies on the answer.) | Host |
| Is the QML debugger refused by a release build? | Host |
| What exit status does nextest give when its whole-run limit ends a run? How long do a clean build, a cached build and the fast group take on each runner? | Host and CI |
| What does `overflow-checks` cost in the release build? | Host |

## 23. Foreseen conflicts

For the developer's decision if they arise (rule 2):

- **CXX-Qt does not build on Linux arm64.** The platform could not then be proven as the umbrella
  requires; the choices are a fix upstream, or a change to the umbrella.
- **The installer cannot fetch Qt 6.12.1 for a runner.** The choices are the installer from a
  pinned commit (the decision carried over), or Qt built from source with a cache, which the
  architecture rules out today. Amended (owner, 2026-12-08): not met; the release 3.3.0 fetches
  Qt 6.12.1 for macOS and Linux arm64 (seen on the host and in OrbStack), so CI uses the
  release; through the action on the runners it is owed to CI's first run.
- **Homebrew's clang and Homebrew's Qt do not mix,** because they link different C++ libraries.
  The choices are Apple's clang for the parts that must match Qt, or for all of them; the owner
  decided Homebrew's, so it comes back to the owner.
- **The history holds something betterleaks reports.** Nothing is pushed until the developer
  has seen it; the choices are rewriting the history before it is public, or a granted
  exclusion, which the no-allowlist rule otherwise forbids.
- **A duplicate crate that `allowed-duplicate-crates` cannot express,** or one brought by our
  own choice of crate. It comes to the developer with the chain that brings it.
- **A KDE library that cannot be built without X11.** The owner chose Wayland only; the choices
  are X11 support for that library alone, or doing without the library.
- **A warning from the toolchain or from Qt's or KDE's headers that cannot be removed at its
  cause.** The gate allows none, so one that stays needs a granted exclusion for that warning
  alone.
- **A lint that fires on CXX-Qt's generated code.** The narrowest exclusion is proposed.
- **`print_stdout` and `print_stderr` against a binary's own output.** Writing through a locked
  handle is how a Rust program reports without panicking on a closed pipe; if the lints count
  it as evasion, the choice is between a granted exclusion in the two binaries and another way
  to report.
- **`qmllint` cannot see KI18n's module, and Qt's context-property file does not help.** The
  choice is the warning category off, under "Not enforced", or the context property left and its
  warnings granted one by one.
- **Oxlint, Oxfmt or `tsrs` will not run without Node.** The owner has ruled Node out; the
  choices are another tool for that job, or Node for that tool alone.
- **cargo-deny cannot express an edge between workspace crates.** A check of our own is not
  written; the edge is put to the developer.
- **Homebrew's LLVM or Qt moves on the host between measurements.** The host then builds with
  something the configuration was not measured on. The fix is a measurement; a new warning that
  cannot be met comes to the developer.
- **Runner labels actionlint does not know.** The .NET repository and divbast each carry a short
  `actionlint.yaml` declaring them; the same grant would be needed here. Amended (owner,
  2026-12-08, at the checkpoint): granted, for `ubuntu-26.04-arm`.


## 24. What the stage needs from the developer

- **The umbrella's and the architecture's changes on `main` before the stage begins** (§19,
  Appendix A), in one commit with this document, when the developer says so. They renumber
  every later stage, so they cannot wait for this stage's pull request. The stage branch is cut
  from that commit and holds the PLAN and the work (rule 12).
- **A repository of the developer's own,** public, named `zganda`, with the whole existing
  history (owner, 2026-12-08), needed only once the stage's work is ready for its pull request.
  Amended: the developer created it as `jmap-world/zganda`, empty, in Git's SHA-256 object
  format, and it is the local repository's `origin`. Before the first push,
  betterleaks scans the whole history on the host; a finding comes to the developer before
  anything is public (§23). The standard runners, macOS and arm64 included, cost nothing on a
  public repository. `main` is pushed as the base, then the stage branch, once, as the pull
  request. Nothing is pushed before the developer says so.
- **Its settings,** by hand, since no infrastructure code manages this repository: a rule on
  `main` requiring the `required` check, signed commits and a pull request; squash merging;
  secret scanning with push protection; actions required to be pinned to a commit. They are
  the developer's to set, and the PLAN lists them as divbast's infrastructure sets them.
  Amended (owner, 2026-12-08): the merge methods are squash and rebase, with merge commits
  turned off, applied on `jmap-world/zganda`; the squash commit message is left at GitHub's
  default ("Default message"), which keeps a one-commit pull request's message and its trailers.
- **A plain Linux arm64 machine in OrbStack,** of the Ubuntu release the Linux runner uses, for
  the Linux arm64 answers before CI (§22), the KDE driver's third build and the slow group
  (§21). The agent creates it (owner, 2026-12-08); the existing machine belongs to another
  project and is not used.
- **One checkpoint,** before the stage branch is pushed. Work up to it proceeds on this
  document's decisions, and whatever the developer changes is reworked before the push.
  Brought once, as a batch: Clippy's three lists, Oxlint's categories and rules, `qmllint`'s and
  the shim's settings; `deny.toml` with its licence list; the test budgets with the measured
  times; any conflict of §23 that has arisen. Amended: held on 2026-12-08. Its outcomes are in
  §3 and the passages amended "at the checkpoint" above, and under "Settled at the checkpoint"
  in `docs/ANALYZER-CONFIG.md`; nothing was left open.
- **The merge.** An agent merges the pull request only when the developer says so.
- **Renovate, after the merge:** a GitHub App of the developer's own, its key and identifier in
  the `renovate` environment, and the kill-switch variable, as `deerlab` has. Until they exist
  the two workflows are present and switched off.

## 25. Left to the PLAN

- The order of work, and how it is split into commits.
- Exact versions of every tool, crate and package, and the commits that pin the installer and
  the actions.
- Every placeholder's name and content.
- The rest of the `pedantic`, `nursery` and Oxlint decisions, as the measurements settle them.
- The contents of `clippy.toml`'s banned lists, `deny.toml`, `.oxlintrc.json` and the Renovate
  configuration.
- Where build output goes, and the exact form of the KDE stamp and cache key.
- How the abort tests, the measurement programs and the Qt Quick Test binary are laid out.
- The wording of `AGENTS.md`, `README.md` and the three documents.

## Appendix A. The umbrella's new entries

Made in place in the umbrella, with this document, on 2026-12-08 (the umbrella states the
current plan and nothing else). The umbrella's own entries are fuller; these are the record of
what changed.

**Renumbering.** Every stage from the old stage 1 onwards moves up one number, as do every
reference to it in the umbrella, in `ARCHITECTURE.md` and in the stage documents still to be
written. There are then 68 stages, numbered 0 to 67. The old stage 1, now stage 2, needs the new
stage 1 in place of stage 0. The parallel runs of the umbrella's §7 gain one: stage 1 beside the
security baseline, now stage 4. The umbrella's reason for keeping configuration and harnesses
apart ("0 with 1" under "Merges rejected") is restated for stages 1 and 2.

**Rule 23, reworded.** "A stage that moves a pin of Qt, KDE Frameworks, Kirigami Addons, CXX-Qt
or Blitz tests again every entry tied to that library" becomes: "When a pin of Qt, KDE
Frameworks, Kirigami Addons, CXX-Qt or Blitz moves, whether by Renovate or by a stage, every
entry tied to that library is tested again before the next stage closes, and the entries whose
cause has gone are removed, with any work-around or shim file they justified. Nothing holds a
pin back so that the register need not be tested."

**The umbrella's §3 gains these rows,** each the owner's on 2026-12-08: the split of stage 0;
the KDE build driven by a TypeScript script on Bun; Bun as the only JavaScript runtime, with
Oxfmt and Oxlint used directly; the four repository checks written as Bun scripts; every pin
moved by Renovate, the toolkit's included.

**6.0 Build and gate** replaces the old entry:

- **For:** a repository in which every later stage can run the whole gate from its first
  commit, and the proof that the pivot's stack stands up on both platforms.
- **Delivers:** what this document designs: the Nim skeleton removed; the workspace and its
  thread; the KDE libraries built from pinned tarballs by a script of ours and cached in CI; the
  Rust `main` and its start-up check; the shim and the test that the QML engine has no network;
  the measured configuration of Rust, QML, the shim and the scripts in `docs/ANALYZER-CONFIG.md`;
  the guarantees the build can give; the measurements §19 of the architecture assigns to stage 0;
  the test runner and the two groups of rule 17; `mise.toml`, the `Brewfile`, the `justfile` and
  its CI mirror, the probe, slow-group, Renovate and stall workflows; REUSE, workflow linting and
  pinning, the secrets scan and Renovate; `docs/STANDARDS.md` and `docs/PLATFORMS.md` begun;
  `AGENTS.md`, `CLAUDE.md` and the README.
- **Assesses:** what the old entry named, less the test libraries and the foundational
  libraries, which are stage 1's.
- **Stops at:** no mail, no store schema, no real core; no library beyond those already accepted.
  x64 and Windows are not built.
- **Closes when:** as §21 of this document says.

**6.1 Testing method and foundational libraries** is new:

- **For:** deciding once, under a gate already trusted, how the project tests and what it stands
  on, before any layer grows habits of its own.
- **Delivers:**
  - `docs/TESTING.md`, the testing methodology, to the standard of the configuration document
    and found the same way, by trying each choice on a build: the kinds of test and what each
    is for; the runner and libraries for each kind, in Rust and for QML; how a property is
    written; where fuzzing applies and how; how time, randomness, the file system and the
    network are controlled; what makes a test good here; how the strength of the tests is
    measured. Stage 0's runner and test groups are confirmed or revised.
  - `docs/DEPENDENCIES.md`: for each need that crosses the crates (errors, logging and
    diagnostics, serialisation, time, Unicode text, identifiers, collections, channels and
    concurrency beyond the async runtime, cryptography and transport security, and whatever else
    the survey finds), the library adopted, or the finding that the standard library or Qt
    already serves, with the reason and what was rejected; the same for the shell's Qt modules
    and KDE libraries; the criteria rule 3 judges a candidate by, and how a later stage records
    what it adopts.
- **Assesses:** for each kind of test, the runners and libraries current in Rust and for Qt
  Quick; the libraries the Rust and Qt communities have settled on for each foundational need,
  judged against the architecture and not by popularity alone.
- **Stops at:** the harnesses, which are stage 2's. Each tool is shown by one real test on stage
  0's code, no more.
- **Closes when:** the developer approves `docs/TESTING.md`, and each tool it names is shown
  working under the configuration by one real test; the developer has decided each library
  `docs/DEPENDENCIES.md` proposes, and each one adopted builds clean under the configuration on
  both platforms.

**The stage map's rows** for stages 0 and 1:

| # | Stage | Needs | Owns |
| --- | --- | --- | --- |
| 0 | Build and gate | — | Layer direction; no `unsafe`, Qt or C++ outside their crates; QML is sound; the shim is sound; the QML engine has no network; dependencies are known and licensed |
| 1 | Testing method and foundational libraries | 0 | — |
