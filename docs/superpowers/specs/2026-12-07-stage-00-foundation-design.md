# Stage 0: Foundation

**Status:** proposed on 2026-12-07. Names of crates, recipes, presets and jobs are provisional.

This document designs stage 0 of the [umbrella specification](2026-12-07-umbrella-design.md)
(§6.0 there). The stage replaces the Nim skeleton with the Rust and Qt repository every later
stage builds in, and decides how the project is configured, tested and supplied with libraries.
It adds no mail behaviour.

Two documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md): the design. "§6 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 2" below is rule 2 of its §4.

**How claims are marked.** The stage was researched before this document was written, and a
throwaway build was made on the developer's Mac (macOS 26, arm64) on 2026-12-07.

| Mark | Meaning |
| --- | --- |
| (seen) | Observed on that throwaway build. True of one machine on one day. |
| (read) | Taken from current documentation or source that day, not tried. |
| (owed) | Not known. The stage measures it (§19). |

The findings are kept, outside version control, in `docs/superpowers/research/stage-00/`:
`spike.md`, `rust-config.md`, `cpp-qt-config.md`, `testing.md`, `libraries.md` and
`repo-ci.md`. The PLAN reads them. Nothing from the throwaway build is copied into the
repository.

## 1. Intent

Every later stage must be able to run the whole gate from its first commit, and trust it. Today
the repository holds a one-button Nim program. It has no Rust, no CMake, no workflow and no
remote, and it has been run on one machine.

The stage makes four things true:

1. **A thread crosses every unit.** A press of a button in a C++ window reaches Rust through
   the bridge and comes back, in a workspace that holds every crate the architecture names.
2. **The configuration is strict and practical.** It was chosen for this code, each choice has a
   reason, and it never asks for code that Rust, C++ or Qt programmers would not write.
3. **The project knows how it tests and what it stands on.** The test methods and the
   foundational libraries are decided once, before any layer grows habits of its own.
4. **A gate is trusted only once it has been seen to fail.** The stage closes on planted
   violations, not on a green run.

## 2. Goals, non-goals and anti-goals

### Goals

- The Nim skeleton is gone, and with it every Nim tool and file.
- A Cargo workspace holds the eleven crates of §6 of the architecture, and a CMake top-level
  build links the bridge into a C++ program with one window.
- The configuration of both languages is measured on four platforms and recorded in
  `docs/ANALYZER-CONFIG.md`.
- `just ci` runs every check on the macOS host. CI runs the same checks on Linux and macOS,
  each on x64 and arm64, on GitHub's native runners.
- `docs/TESTING.md` says how every test in the project is written, and each tool it names has
  been seen working on the stage's own code.
- `docs/DEPENDENCIES.md` records each foundational library the developer adopted or refused, and
  how any later library is judged.
- Each gate has been seen to catch the violation it exists for.

### Non-goals

- Mail, a store, session logic, or any type the architecture names. Stage 4 begins those.
- Windows. It joins at its own stage; until then a dependency's fitness for Windows is a
  recorded claim (rule 3).
- The test harnesses (stage 1), the test servers (stage 2), the threat model and hardened build
  flags (stage 3).
- Packaging, signing, installers, reproducible release builds (stage 63).
- Translation machinery and accessibility checks (stage 10). The placeholder window has
  one button and carries no design.
- A Markdown linter, a CMake formatter, pre-commit hooks, a second C++ analyser beyond
  clang-tidy and clazy.

### Anti-goals

- A rule that makes idiomatic Rust, C++ or Qt code carry ceremony. Such a rule is dropped, not
  obeyed.
- Machinery of our own written only to enforce a lint: a search of the source, a wrapper, a
  layer that routes flags into code a tool does not reach.
- A gate that exists but has not been seen to fail.
- A check that passes on the host and is skipped, weakened or emulated in CI.
- A part written by hand that an established, maintained library does well.
- Code from the throwaway build carried into the repository.

## 3. Decisions

"Owner" marks what the developer decided. "Proposed" marks this document's call, open to
challenge. Each proposal has its reason in the section named.

| Topic | Decision | Settled by |
| --- | --- | --- |
| Scope | One stage and one pull request, holding everything §6.0 of the umbrella lists | Owner |
| Lints and warnings | A curated strict set (§7.2, §8.3). It replaces "every lint of every adopted tool starts on" | Owner |
| The test | A lint or flag stays if it catches real defects in idiomatic code. One that adds unidiomatic ceremony is dropped. | Owner |
| Enforcement | Each tool is used as it comes. What no adopted tool can enforce is recorded as not enforced. | Owner |
| macOS compilers | Homebrew's clang on arm64, Apple's clang on x64 | Owner |
| Grounding | Research and a throwaway build before this document | Owner |
| Linux compiler | GCC builds the gate; clang builds once more, on x64, for the analysers (§8.2) | Proposed |
| Where analysers run | Once in CI, on Linux x64, and on the host. Builds and fast tests run on all four platforms. | Proposed |
| Rust toolchain | The current stable release, pinned in `mise.toml` and nowhere else; edition 2024. A dated nightly serves fuzzing only. | Proposed |
| Warnings as errors | In the gate, for both languages. Outside it a warning is a warning. | Proposed |
| `unsafe` | `#![forbid(unsafe_code)]` at the root of every crate but the bridge | Proposed |
| Pure crates | Kept free of effects by what they may depend on, plus Clippy's list of banned entry points. `no_std` was rejected (§7.4). | Proposed |
| Logging | `domain` and `session` do not log. `runtime` logs every message and effect. | Proposed |
| C++ standard | C++20 | Proposed |
| Generated code | Left exactly as CXX-Qt builds it, and kept out of every lint by build settings alone (§8.5) | Proposed |
| Test runner | cargo-nextest for Rust, Qt Test under CTest for C++ | Proposed |
| Slow tests | In test targets of their own. A test that creates a window is slow (rule 17). | Owner (the rule), Proposed (the mechanism) |
| Libraries | Decided on paper, proven by one trial build, entered in a manifest by the stage that first uses each (§11) | Proposed |
| Conventions | Those of the developer's .NET repository, the newest: `AGENTS.md` canonical, the two-line header, a minimal `REUSE.toml`, the mirror check, one `required` job | Proposed |
| Renovate | A workflow in this repository, after the developer's `deerlab` | Proposed |
| C++ formatter and clang-tidy | Pinned in `mise.toml`, so the same binaries on the host and in CI (§8.4, §8.6) | Proposed |
| Qt in CI | The exact version, from Qt's download server, by the installer tool pinned to a commit until a release supports Qt 6.12 (§14) | Owner |
| Qt on the host | Homebrew's, at or above the minimum (§8.1) | Proposed |
| The design documents | `ARCHITECTURE.md` and the umbrella are committed on `main` before the stage branch is cut (§21) | Owner |
| Tokio | Not in stage 0 (§11.2) | Proposed |
| Approvals | One checkpoint before the push. Approving this document admits only the libraries the stage's code cannot start without (§11.2, §21). | Proposed |
| Early answers from CI | Scratch branches under `probe/`, pushed to the probe workflow before the pull request (§14) | Proposed |
| Delivery | Work is committed on a stage branch, pushed once, at the end, as the pull request. A CI failure is fixed by updating it (rule 12). | Owner |

## 4. Approaches considered

**How lints are chosen.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| A. Everything on, then subtract | Strictest on paper. On about a hundred lines of hand-written code, Clippy gave 24 findings of which about four were real, and clang-tidy gave 61 of which 36 came from checks written for LLVM's C library and the Fuchsia operating system (seen). Clippy itself warns against enabling its `restriction` group whole (seen), and one of its lints cannot pass at all with CXX-Qt in the graph (seen). | Rejected by the developer: it fights the language. |
| B. A curated strict set | The general-purpose groups of each tool are on, minus named lints. Narrow lints are added one at a time, each for a purpose. A useful lint may stay off until someone proposes it. | Chosen. |
| C. Tool defaults | No friction. The architecture's guarantees (closed sets, no `unwrap`, no effects in pure crates) would rest on review alone. | Rejected. |

**When the configuration is measured.** The developer's .NET project measured its configuration
in a scratch directory first, so its foundation document could say "measured" beside each
decision. Here the measuring is the stage's own work (umbrella §6.0), so this document comes
first. A throwaway build narrowed the gap: its results are the "(seen)" claims.

**How CMake drives Cargo.** CXX-Qt documents one path for a C++ program with a CMake top level:
`cxx_qt_import_crate`, from its own CMake package, which wraps Corrosion (read). It built and
ran with both compilers (seen). Corrosion alone would lose the plumbing that exports the
generated headers; a Cargo-only build contradicts §14 of the architecture. Neither was tried.

## 5. Repository layout

```text
.cargo/config.toml             build settings shared by every cargo invocation
.clang-format  .clang-tidy
.config/nextest.toml           the fast and slow profiles, and their time limits
.github/workflows/             ci.yml, probe.yml, renovate.yml, stall.yml
AGENTS.md  CLAUDE.md           CLAUDE.md is a symlink to AGENTS.md
ARCHITECTURE.md  README.md
Brewfile                       what Homebrew provides on macOS: Qt, LLVM, clazy
Cargo.toml  Cargo.lock         the workspace, its lint table and its profiles
CMakeLists.txt  CMakePresets.json
clippy.toml  deny.toml  rustfmt.toml
justfile  mise.toml
REUSE.toml  LICENSE  LICENSES/
crates/
  domain/  session/  store/  backend/  imap/  smtp/  jmap/  engine/  runtime/
  bridge/                      the only crate that names CXX-Qt
  cli/                         a binary; links no Qt
fuzz/                          fuzz targets, outside the workspace's default members
ui/                            C++: main, the window, and their tests
docs/
  ANALYZER-CONFIG.md  TESTING.md  DEPENDENCIES.md  STANDARDS.md
  superpowers/specs/  superpowers/plans/
```

Every Nim file goes: `src/`, `tests/`, `scripts/`, `config.nims`, `zganda.nimble`,
`nimble.lock`, `nimalyzer.cfg`, `.nph.toml`, the Nim entries of `mise.toml`, `.gitignore` and
`REUSE.toml`, and the old skeleton's design and plan under `docs/superpowers/`.

## 6. The thread

### 6.1 Crates

The workspace holds the eleven crates of §6 of the architecture. Each declares only dependencies
its table allows, and of those only what its placeholder uses. Each holds the least that builds
and one real fast test.

| Crate | Holds in stage 0 |
| --- | --- |
| `domain` | One placeholder value with a parsing constructor that returns `Result` |
| `session` | A placeholder `Msg`, `Model` and `update`: a press adds one to a count |
| `store`, `backend`, `imap`, `smtp`, `jmap`, `engine` | One placeholder item each |
| `runtime` | The composition root: it owns the session placeholder and hands a front end a handle |
| `bridge` | One `QObject` with one property (the count) and one invokable (the press) |
| `cli` | A binary that prints the placeholder through `runtime` |

- **A placeholder's name says it is one.** It is not a type the architecture names and decides
  nothing about the design. The stage that owns a crate deletes its placeholder.
- **The session loop does not exist yet.** The invokable calls `runtime` directly. Threads, the
  queue to the GUI thread and item models arrive in stages 7 and 8.
- **Package names are `zganda-<name>`, except `zganda_bridge`.** CXX-Qt's CMake package and its
  build script disagree about a hyphen in the package name; the headers are then not exported
  and the C++ fails with "file not found" (seen). The underscore is the workaround, recorded as
  a pitfall, and reported upstream by the stage.

### 6.2 The C++ side

`ui/` holds `main`, one `QMainWindow` with one button and one label, and the bridge object bound
to both. It is built by the top-level CMake project, which builds the Rust crates as a static
library through CXX-Qt's CMake package and links them in (§14 of the architecture).

The `cli` crate builds with plain `cargo build` and links only the system library (seen).

## 7. Rust configuration

### 7.1 Toolchain

- **The current stable Rust, pinned to an exact version in `mise.toml`.** mise installs it
  through rustup. No `rust-toolchain.toml` is kept: mise sets `RUSTUP_TOOLCHAIN`, which rustup
  ranks above that file (read), so a second file would be a second pin that could disagree. If a
  CI runner proves unable to take Rust from mise, a second pin is added for it, and `versions`
  checks it against `mise.toml` (§13).
- **Edition 2024, resolver 3.**
- **The gate needs no nightly** (read). One dated nightly is installed for cargo-fuzz alone and
  is used only by the slow group. Its date is written once, in `mise.toml`.

### 7.2 Lints

**The rule.** A lint is on when it catches real defects in idiomatic Rust. It is off when
satisfying it means writing Rust its own community would not write. Each choice is recorded in
`docs/ANALYZER-CONFIG.md` with its reason, in one of three lists: on, on for a purpose, left out.

**Levels.** The lints sit in `[workspace.lints]` at `warn`, and every crate inherits the one
table. The gate turns every warning into an error through Cargo's own `build.warnings` setting,
which fails `check`, Clippy and documentation builds alike and does not disturb the build cache
(read). `forbid` is not used for groups: it clashes with attributes CXX-Qt generates, nine of
them on the throwaway build (seen).

**On as groups.**

| Group | Why |
| --- | --- |
| rustc's default warnings, and its `future-incompatible`, `nonstandard-style`, `rust-2018-idioms`, `rust-2024-compatibility`, `unused`, `let-underscore` and `keyword-idents` groups | The compiler's own judgement of sound, current Rust |
| Clippy's `all` (correctness, suspicious, style, complexity, perf) | Clippy's default set |
| Clippy's `pedantic` | Stricter and occasionally wrong; a lint here that proves wrong for this code is moved to the left-out list |
| Clippy's `nursery` | Newer lints; the same treatment |
| Clippy's `cargo` | Manifest hygiene |

**On for a purpose.** Clippy's `restriction` group is off, as Clippy's documentation asks (read).
Lints from it, and rustc lints that are allowed by default, are switched on one at a time. The
starting list:

| Purpose | Lints |
| --- | --- |
| A closed set is handled in full (P15) | `wildcard_enum_match_arm`, `rest_pat_in_fully_bound_structs` |
| A failure is a value, not a crash (P11) | `unwrap_used`, `unwrap_in_result`, `get_unwrap` |
| Text is not cut in the middle of a character (rule 21) | `string_slice` |
| Nothing unfinished or left over from debugging ships | `todo`, `unimplemented`, `dbg_macro` |
| Output goes through the front end or the log | `print_stdout`, `print_stderr` |
| Nothing is suppressed in source (rule 2) | `allow_attributes`, `allow_attributes_without_reason` |
| `unsafe` in the bridge explains itself | `undocumented_unsafe_blocks`, `multiple_unsafe_ops_per_block` |
| A value that must be used is used | `let_underscore_must_use`, `unused_result_ok` |
| Ownership mistakes | `mem_forget`, `rc_mutex`, `clone_on_ref_ptr` |
| Tests stay in test code | `tests_outside_test_module` |
| What a crate exports is deliberate | rustc's `unreachable_pub`, `missing_docs`, `missing_debug_implementations`, `unnameable_types` |
| Leftovers | rustc's `unused_qualifications`, `unused_lifetimes`, `trivial_casts`, `trivial_numeric_casts`, `single_use_lifetimes` |

**Left out, with the reason.**

| Lint | Why it is out |
| --- | --- |
| `implicit_return` | Demands `return` on every tail expression; contradicts `needless_return` (seen) and idiomatic Rust |
| `question_mark_used` | Bans the `?` operator |
| `shadow_reuse`, `shadow_same`, `shadow_unrelated` | Ban `let x = x?;`, an everyday idiom |
| `expect_used`, `panic`, `indexing_slicing` | An invariant stated with `expect`, `assert!` or an index is how Rust writes P11: a violated invariant stops the program |
| `as_conversions`, `arithmetic_side_effects`, `float_arithmetic` | `pedantic` already covers the lossy casts; overflow is caught by `overflow-checks` in every profile (§7.6) |
| `missing_docs_in_private_items`, `missing_inline_in_public_items`, `min_ident_chars`, `single_char_lifetime_names`, `absolute_paths`, `arbitrary_source_item_ordering`, `default_numeric_fallback`, `module_name_repetitions`, `single_call_fn`, `pub_use`, `missing_trait_methods` | Ceremony with no defect behind it; five of them fired on the throwaway build's few lines (seen) |
| `exhaustive_enums`, `exhaustive_structs` | Protect a published library's users. Here they would force the wildcard arms P15 refuses. |
| `std_instead_of_core`, `std_instead_of_alloc`, `alloc_instead_of_core` | Useful only in `no_std` crates, and there are none |
| `non_ascii_literal` | A mail client's tests need Unicode text |
| `redundant_pub_crate` (`nursery`) | Contradicts rustc's `unreachable_pub` (seen by the research); the rustc lint is the one the architecture wants |
| `multiple_crate_versions` (`cargo`) | Cannot pass: CXX-Qt and cxx bring `syn` 2 and `syn` 3 (seen). cargo-deny reports duplicates instead. |
| rustc's `unused_results`, `missing_copy_implementations`, `unused_crate_dependencies` | The first demands `let _ =` on ordinary calls; the second is advice; the third misfires on crates with several targets, and Cargo's own unused-dependency lint replaces it |

The lists above are the proposal. The stage tries each on real code and settles the rest of
`pedantic` and `nursery` the same way; the developer approves the three lists as they stand in
`docs/ANALYZER-CONFIG.md`. After that, only the developer changes them (rule 2).

**Tests.** Clippy's own settings relax `unwrap_used` and its relatives inside tests
(`allow-unwrap-in-tests` and its siblings). They are configuration, not suppression in source,
and they let a test read as a Rust test.

### 7.3 `unsafe`

- **Every crate but the bridge begins with `#![forbid(unsafe_code)]`,** as §17 of the
  architecture already says. It held on the throwaway build (seen).
- **The bridge cannot carry it.** CXX-Qt's generated code needs `unsafe` in ten places for one
  property and four invokables, and no hand-written line did (seen). Cargo will not let one
  crate inherit the workspace table and override a part of it (seen), which is why the lint is
  an attribute per crate and not a line in the shared table.
- **Hand-written `unsafe` will appear in the bridge** when item models arrive: CXX-Qt declares
  the base-class calls as `unsafe fn` (read). The two `unsafe` lints of §7.2 govern it.
- **Not enforced:** that a new crate carries the attribute. Crates are added by stages, each
  with a SPEC that lists them, and the planted violation of §18 shows the attribute works where
  it is present.

### 7.4 The pure crates

`domain` and `session` perform no I/O, read no clock and start no thread (§6 of the
architecture). Two things hold that:

1. **What they may depend on.** Neither may depend on an async runtime, a database or Qt. The
   crate-edge rules of §7.5 enforce it, and they are the strong guarantee.
2. **Clippy's banned lists.** `disallowed-methods` and `disallowed-types` name the entry points
   a crate could reach with no dependency at all: opening a file, connecting a socket, reading
   the clock or the environment, spawning a thread or a process. They also ban the standard
   `HashMap` and `HashSet`, whose iteration order differs on every run and would break the
   session's promise that the same messages give the same state (read). Ordered maps serve.

Clippy matches exact items, not modules (read), so the list catches the common entry points and
is not a proof. `docs/ANALYZER-CONFIG.md` says so under "Not enforced".

A crate's own `clippy.toml` replaces the root file; it does not add to it (read). `domain` and
`session` therefore each carry a complete file. The three are short and are kept alike by hand.

**`no_std` was considered and rejected.** It would make the standard library's effects
impossible to name in the two crates. It would also put `alloc` imports at the top of every file
in the crates that hold most of the logic, and it would not close the gap it is meant to close:
a dependency built with its `std` feature by another crate still offers its clock (read).

### 7.5 Dependencies and crate edges

**cargo-deny is the one tool**, configured in `deny.toml`, which the developer owns (rule 3).

| Check | What it holds |
| --- | --- |
| Licences | Every crate in the graph carries a licence on the allowed list. The list is the developer's; the PLAN proposes it from what the first graph contains. |
| Advisories | No known vulnerability; a crate declared unmaintained is reported |
| Sources | crates.io only |
| Bans | No wildcard version; a duplicate version is reported, not refused |
| Edges | Each crate that §6 restricts names the crates allowed to depend on it directly |

The edge rules use cargo-deny's `deny` entries with `wrappers`: a crate so marked may be a direct
dependency only of the crates its entry names. The tool applies this to workspace members as well
as to outside crates (read, from its source; the first run is owed). The whole table of §6 of the
architecture is stated this way, turned round:

| Crate | May be a direct dependency of |
| --- | --- |
| `domain` | Any of ours |
| `session` | `runtime`, `bridge`, `cli` |
| `store` | `engine`, `runtime` |
| `backend` | `imap`, `smtp`, `jmap`, `engine`, `runtime` |
| `imap`, `smtp`, `jmap` | `runtime` |
| `engine` | `runtime` |
| `runtime` | `bridge`, `cli` |
| `bridge`, `cli` | Nothing |
| CXX-Qt's crates and cxx | `bridge`, and each other |
| Tokio, once a stage brings it | The crates that stage names; never `domain`, `session` or `backend` |

- **This gives every rule under the table in §6.** `engine` cannot name a protocol. A protocol
  cannot reach `store`. `cli` cannot reach the bridge, and so links no Qt. `domain` and `session`
  can reach nothing of ours but `domain`.
- **An outside crate that depends on a restricted one is named in the entry.** CXX-Qt's own
  crates depend on cxx (read), and a later HTTP client will depend on Tokio. Each such name
  arrives with a library the developer approves, so `deny.toml` grows only by the developer's
  decision.
- **Tokio does not enter in stage 0.** Its entry is written all the same, and a planted
  violation shows it works. Whether `store` may use Tokio's channels is stage 5's question.

Builds and tests run `--locked`. Cargo's own unused-dependency lints are on (read; owed). New
versions are held back for a cooling-off period before they can enter the lock file, by
Renovate and, if Cargo's own setting proves to work as documented, by Cargo too (owed).

### 7.6 Panics and profiles

- **`panic = "abort"` in the development and release profiles.** On the throwaway build a panic
  inside a call from C++, and inside a closure queued to the Qt thread, ended the process with
  an abort signal. Without the setting, a panic on a thread Rust had spawned was survived: the
  program carried on and exited normally (seen). The setting is what makes P11 true.
- **The bridge aborts by itself.** cxx turns a panic in any Rust function called from C++ into
  an abort, whatever the profile says (read, and seen).
- **Unit tests cannot show any of this.** Cargo builds tests to unwind and ignores the setting
  (seen). The slow group therefore holds one test that runs a small program built with the
  workspace's profiles, makes it panic on a thread it spawned, and checks how it died. The
  bridge's behaviour is measured on each platform as a planted violation (§18).
- **`overflow-checks = true` in every profile,** so that an arithmetic overflow is a panic and
  not a silent wrap. The stage measures what it costs.
- **Other profile settings** (link-time optimisation, debug information, stripping) wait for a
  measurement; stage 63 owns the release build's final shape.

### 7.7 Formatting and documentation

- **rustfmt on stable, with the 2024 style edition** and no option that needs nightly.
- **`cargo doc` is in the gate** with warnings as errors, so a broken link in a documentation
  comment fails. Documentation examples are run as tests.

## 8. C++ and Qt configuration

### 8.1 Language and Qt

- **C++20**, required, without compiler extensions. Qt 6.12 needs only C++17 and gains
  comparison and calendar support at C++20 (read). C++23 offers this layer nothing yet.
- **Qt 6.12 is a long-term-support release** (read). `mise.toml` holds two values: the minimum
  the build accepts, and the exact version CI installs.
- **The host uses Homebrew's Qt,** which moves on its own. It must meet the minimum, and
  `doctor` says when it differs from CI's. The verification log records the version each
  measurement ran on.
- **CXX-Qt compiles its own generated C++ as C++17,** whatever the project says (read).

### 8.2 Compilers

| Platform | Builds the gate | Why |
| --- | --- | --- |
| Linux x64 and arm64 | GCC, as the runner image provides it | Qt's own Linux binaries are built and tested with GCC (read) |
| macOS arm64, and the host | Homebrew's clang | The developer's choice |
| macOS x64 | Apple's clang | Homebrew ships no Intel builds since September 2026 (read), so that runner has no other |

- **Every configure names its compiler.** Homebrew's LLVM ships `clang` and `clang++` but no
  `cc` or `c++`, so a build that names nothing picks Apple's (seen). The presets name it, and
  pass the same choice to Cargo's build scripts.
- **The macOS arm64 runner carries an older LLVM** (read), so its job installs Homebrew's
  `llvm` in a step of its own. Homebrew's version moves on its own; §20 says what follows.
- **Both compilers built, linked and ran the program,** with Homebrew's Qt and the Rust static
  library (seen).
- **Linux x64 builds a second time with clang,** in the job that runs the analysers, because
  they need a compile database from a clang build.

### 8.3 Warnings

- **`-Wall -Wextra -Wpedantic`, plus named warnings** chosen as §7.2 chooses lints: conversion
  and sign conversion, shadowing, old-style casts, a missing `override`, a non-virtual
  destructor, implicit fall-through, format strings, null used as zero. Hand-written code was
  clean under the first three with both compilers (seen); the named ones are owed.
- **Not `-Weverything`.** Clang's own manual advises against it (read).
- **A warning is an error in the gate's presets only.** A packager who builds the source with a
  newer compiler is not broken by a warning that did not exist when the code was written.
- **Qt's strictness.** `QT_ENABLE_STRICT_MODE_UP_TO` for 6.12 switches on seventeen of Qt's
  stricter settings (read), and `QT_NO_CAST_FROM_ASCII` is added by hand, which makes every
  string literal say what it is. Both compiled, in hand-written and generated code (seen).
- **Left out:** `QT_NO_KEYWORDS`, which replaces `signals`, `slots` and `emit` with macros Qt's
  own documentation does not use; `QT_USE_QSTRINGBUILDER`, which changes what `auto` deduces;
  `QT_NO_DEBUG_STREAM`, which breaks a CXX-Qt header (seen).

### 8.4 Analysers

**clang-tidy**, pinned in `mise.toml`, run over the hand-written translation units of a clang
build, with every finding an error. It is published as a Python package with binaries for all
four platforms (read), which mise installs: the host and CI then run the same analyser.

| | Groups |
| --- | --- |
| On | `bugprone`, `cert`, `clang-analyzer`, `concurrency`, `cppcoreguidelines`, `misc`, `modernize`, `performance`, `portability`, `readability` |
| Off | Groups written for other code bases: `abseil`, `altera`, `android`, `boost`, `darwin`, `fuchsia`, `google`, `linuxkernel`, `llvm`, `llvmlibc`, `mpi`, `objc`, `openmp`, `zircon`; and `hicpp`, which repeats checks that are already on |
| Left out of the groups that are on | `modernize-use-trailing-return-type` (Qt code declares return types first); others as the stage finds them on Qt code, each with its reason |

**clazy**, the only analyser that understands Qt, at levels 0, 1 and 2. Manual checks are added
one at a time for a purpose.

- **It comes from each platform's packages:** Homebrew on the host, Ubuntu's on the Linux
  runner, each built on that platform's LLVM (read). No pinned binary of it is published.
  The two may differ, and the verification log records both versions.
- **It ran against LLVM 23,** though its latest release names no support for it (seen, read).
- **It needs the compiler's resource directory passed to it;** without that it analyses nothing
  and says so only in an error about a missing header (seen).
- **One manual check, `compare-member-check`, crashes it on every run** (seen). It stays off.

**Not adopted:** cppcheck, include-what-you-use, GCC's analyser (its own notes call it unfit for
C++ (read)), and a CMake formatter.

**Not enforced:** `NOLINT` comments and compiler pragmas that silence a finding. No option of
either analyser forbids them (read). Rule 2 and review hold that line.

### 8.5 Generated code

CXX-Qt generates headers that hand-written C++ includes, and sources that it compiles itself.

- **Headers:** the bridge's CMake target is marked `SYSTEM`. Its include directory then reaches
  the compiler as a system directory, which removed every generated-header finding from the
  strict warnings and cut clang-tidy's findings from 729 to 118 (seen). What remained was
  hand-written code and the `moc` output of hand-written classes.
- **Sources:** the build script compiles them through the `cc` crate, inside Cargo, never
  through CMake (seen). They are left as CXX-Qt builds them. Reaching them would need an
  `unsafe` call in the build script and a hand-made copy of Qt's include paths (seen): the
  machinery §2 rules out.
- **Rust:** the generated Rust is macro output inside the bridge crate. Clippy skips it (seen).
- **`moc` output of our own classes** is compiled with our flags. Whether the named warnings
  fire there is owed.

### 8.6 Formatting and sanitizers

- **clang-format,** pinned in `mise.toml` in the same way as clang-tidy, starting from the style
  Qt publishes.
- **AddressSanitizer and UndefinedBehaviorSanitizer on the C++ side,** for the C++ tests, in
  the slow group. The program linked and ran under both with both compilers (seen). The Rust
  side is not instrumented: that needs nightly and a rebuilt standard library (read).

## 9. The build

- **CMake is the top level** and Ninja the generator. `CMakePresets.json` names the builds the
  gate uses: a development build and a release build with warnings as errors, and a sanitizer
  build for the slow group.
- **`cxx_qt_import_crate`** builds the bridge crate as a static library and exports its headers.
  CXX-Qt's CMake package fetches a pinned Corrosion at configure time unless one is installed
  (read). The stage pins both by commit.
- **Qt is found by CMake.** On the host it is Homebrew's. In CI it comes from Qt's own download
  server (§14), because no runner image carries Qt and Ubuntu's packaged Qt is older than 6.12
  (read).
- **A clean development build took about six seconds** and an incremental one about one (seen).
  No compile cache is added until a build is slow enough to need one.

**Three warnings come from the toolchain, not from our code** (seen). Each must be removed at
its cause or put to the developer, because the gate allows no warning:

| Warning | Seen when | First thing to try |
| --- | --- | --- |
| A mismatch of macOS deployment targets between CMake's objects and Cargo's | Linking | Set the target once and hand it to both |
| `ignoring duplicate libraries: '-lSystem'` | Every link on macOS | Find which side adds the second |
| `rust-objcopy` failing | Release builds, when Cargo is called without rustup's proxy | Point the CMake package at the proxy |

## 10. Testing

`docs/TESTING.md` is written by the stage, to the standard of the configuration document. This
section fixes what it decides; the research is in `testing.md`.

### 10.1 The two groups

| | Fast | Slow |
| --- | --- | --- |
| Holds | In-process tests: no network, no container, no window, no waiting on real time | Long tests, fuzzing, integration tests, any test that creates a window, benchmarks |
| Rust | Every test that is not in a slow target | Test targets named `slow`, one per crate that needs one, which the fast run does not build |
| C++ | CTest label `fast` | CTest label `slow` |
| Run by | `just ci`, CI, and every agent that implements or reviews a task | One agent, once, at the end of a stage; and on request |

**The budget is enforced by the runners' own limits.**

- **One test.** cargo-nextest stops a fast Rust test that runs too long, and CTest gives each
  fast C++ test a timeout. This limit does not depend on the machine's speed, and it catches the
  usual cause: a test that waits on real time.
- **The Rust group.** nextest stops the whole run at a wall-clock limit. One figure serves every
  machine, sized for the slowest runner once the stage has measured them.
- **The C++ group.** CTest has no limit for a whole run. In CI the step's own time limit serves.
  On the host the group's limit is not enforced, and is recorded so.
- **Starting figures:** five seconds for one test and two minutes for the Rust group. The
  developer sets them, with the measured times in hand, when approving `docs/TESTING.md`.

**A flaky test is a defect.** A test is retried once, and one that passes only on the retry
fails the run. There is no list of excused tests.

### 10.2 Tools

| Kind of test | Rust | C++ and Qt |
| --- | --- | --- |
| Runner | cargo-nextest; documentation examples by `cargo test --doc` | Qt Test under CTest |
| Examples and tables | Plain `#[test]` with a table in the body | Qt Test's data-driven tests |
| Properties | proptest; failing cases kept as committed regression files | None: the layer holds no logic |
| Against a reference model | proptest-state-machine (stage 1 builds the harness) | `QAbstractItemModelTester` (stage 7) |
| Fuzzing | cargo-fuzz, on the dated nightly. Each target's body is an ordinary function that a fast test also runs over the stored corpus, so a crash once found stays a test on every platform. | None |
| Golden files | insta | None yet |
| Time | A clock passed in; Tokio's paused clock for timers, from the stage that brings Tokio | None yet |
| Network and servers | Hand-written fakes behind the backend contract. No mocking library. | Not applicable |
| Signals and properties | Not applicable | `QSignalSpy`; a Qt warning fails the test |
| Coverage | cargo-llvm-cov, reported, never a threshold | The same report, merged |
| Strength of the tests | cargo-mutants, on request and at a stage's end | None |
| Benchmarks | criterion, results kept with the hardware they ran on | None yet |

- **Nothing here is a gate except the fast tests.** Coverage and mutation testing say where the
  tests are thin; they do not pass or fail a change.
- **Left to later stages:** crash injection in the store (stage 5), compile-failure tests, the
  window tests' accessibility checks (stage 10), a command-line snapshot tool (stage 15).
- **Considered and not adopted:** Hegel for properties (better shrinking, but in beta and
  changing weekly (read)); rstest; a mocking library; Miri, which cannot run calls into C++
  (read).

### 10.3 Method

`docs/TESTING.md` also fixes how each kind of test is applied. The figures are the developer's,
set when the document is approved.

- **What a test asserts.** Behaviour through a crate's public surface: values in, values and
  effects out. Its author can name the change to the code that would make it fail.
- **Randomness.** No code in the core draws from a global generator. A seeded generator is
  passed in, and a failing test prints its seed.
- **Files.** A test that needs a disk uses a real temporary directory. Nothing simulates a file
  system.
- **Properties.** Generators live beside the types they build. The fast group runs proptest's
  default number of cases; the slow group runs more, set through the environment. A failure
  prints its seed, and its shrunk case is committed as a regression file that every later run
  replays first.
- **Fuzzing.** Every function that turns bytes from outside into a value gets a target: the
  wire, files, and what the user types. The slow group runs each target for a short, fixed time
  under libFuzzer's default sanitizer; longer runs are on request. A crash becomes a corpus
  file, and the fast replay keeps it fixed.
- **Faults and crashes.** The code under test names its own steps, and a test stops it at each
  one and checks what a restart finds. The store's writer is the first user (stage 5). The
  network's equivalent is the fault-injecting proxy (stage 2). No global failpoint library is
  adopted.
- **Doubles.** A fake implements the real contract and is itself tested against it. No test
  asserts on the calls that were made.

**Behaviours only the slow group covers** (rule 17 asks that they be named):

| Behaviour | Why it is not fast | What the fast group covers in its place |
| --- | --- | --- |
| A click on the button changes the label | It creates a window | The bridge object's invokable, property and signal, with no window |
| The program aborts on a panic | Cargo builds tests to unwind, so it needs a second process | Nothing: no in-process test can show it |

The sanitizer run adds no behaviour: it is the C++ tests again, instrumented.

### 10.4 What the stage shows working

The umbrella asks that each tool be shown by one real test on the stage's own code:

| Tool | Shown by |
| --- | --- |
| cargo-nextest, fast | A test in every crate |
| A table test | `session`: presses in, count and effects out |
| proptest | `domain`: parsing what the placeholder prints gives the placeholder back |
| cargo-fuzz, and the corpus replay | `domain`: any bytes give a value or an error |
| insta | `cli`: what the binary prints |
| Qt Test, fast | The bridge object: the invokable changes the property and emits its signal, with no window |
| Qt Test, slow | The window, on Qt's offscreen platform: a click on the button changes the label |
| The slow group | The abort test of §7.6, and a sanitizer run of the C++ tests |
| criterion, cargo-llvm-cov, cargo-mutants | One run each on `domain`, recorded in the verification log |

## 11. Foundational libraries

`docs/DEPENDENCIES.md` is written by the stage. It holds the criteria, one record per decision,
and the survey's findings for later stages. The research is in `libraries.md`.

### 11.1 How a candidate is judged

Each is a pass, a fail or a note for the developer:

1. **Need.** The standard library, Qt or an adopted crate does not already meet it.
2. **Fit.** It is allowed in the crates that would use it: no I/O, clock, thread or runtime in a
   pure crate; no hidden thread anywhere; no Qt type below the bridge.
3. **Maintenance.** A release in the past year or a stated finished state; more than one person
   or an organisation able to publish; no notice that it is unmaintained.
4. **Safety.** How much `unsafe` and foreign code; open advisories; fuzzing, for a parser.
5. **Weight.** The crates it adds to the graph; build scripts and toolchain needs.
6. **Licence.** Compatible with GPL-3.0-only and on the allowed list.
7. **Platforms.** The six targets, by its own documentation and CI: a claim until Windows is
   reached.
8. **Exit.** Whether it can be replaced behind our own types, or shows in our signatures.

A record names the decision and its date, the version and features, the crates that use it, the
figures behind each criterion, what was rejected and why, and when to look again.

### 11.2 What the stage proposes

The developer decides each line (rule 3). Approving this document admits only what the stage's
own code cannot start without: CXX-Qt's crates and cxx, which the architecture already chose;
`thiserror`; and the test libraries of §10.2 (proptest, insta, criterion, and libFuzzer's
bindings with `arbitrary`). Each still gets its record. Every other line is decided at the
checkpoint of §21, with the trial build's figures in hand.

| Need | Proposal | Used by |
| --- | --- | --- |
| Error types | `thiserror` | Every crate |
| Reporting errors in the binaries | Nothing: the front end turns codes into words (§16) | |
| Logging | `tracing`; its subscriber in `runtime` only. In the GUI, events go to Qt's logger and so to each platform's log. | `store`, `engine`, protocols, `runtime` |
| Secrets in memory | `secrecy` | `engine`, protocols |
| Serialisation | `serde`, `serde_json` | Protocol crates only |
| Time | `jiff` | All; the pure crates never ask it the time |
| Sorting, normalising and case-folding text | ICU4X | `store`, `domain` |
| Formatting dates, numbers and plurals for display | Qt | `ui` |
| Internationalised addresses and URLs | `url` | `domain`, protocols |
| Identifiers | Nothing: newtypes over integers the store assigns (§7) | |
| Maps and sets | The standard ordered ones; `indexmap` where insertion order matters | All |
| Channels and locks | The standard library; `tokio::sync` where async meets sync | |
| Owning and cancelling tasks | `tokio-util` | `engine`, protocols |
| TLS | `rustls` with its default provider and the platform's certificate verifier. Stage 3 may revise it. | Protocols |
| Data parallelism, future combinators, small vectors, interning | Nothing yet | |
| Qt modules | Core, Gui, Widgets, Test. Network, Sql and Concurrent stay out: the core owns those concerns. | `ui`, `bridge` |
| KDE Frameworks and other C++ libraries | None yet (§14) | |

**Proven by one trial build.** The stage builds a throwaway crate that depends on every proposed
library and uses each in a line or two. It runs on the four platforms through the probe workflow,
under the configuration and cargo-deny. Its figures fill the records. It is not merged.

**A library enters a manifest in the stage that first uses it.** Stage 0's own code uses only
those named above, and they enter now. Tokio does not. An unused dependency would fail the gate,
and rightly.

### 11.3 Recorded for the stages that own them

| Stage | Front-runner |
| --- | --- |
| 5, store | `rusqlite` with its bundled SQLite; `rusqlite_migration`; `tempfile` |
| 15, command line | `clap`; `indicatif`, in `cli` only and only on a terminal; `directories`; `interprocess` |
| 16, credentials | `keyring-core` |
| 17, JMAP | `reqwest` |
| 19, MIME | `encoding_rs`, `bstr`, `base64` |
| 30 and 42, search and filters | `miette`, only if reports that point into the user's text are wanted |

**Refused, with the reason recorded:** `anyhow` and `eyre` (they erase the types the front end
must match on); `eros` (errors as untyped or tuple unions with text context: the opposite of a
closed enum per crate, and young); `snafu` and `error-stack`; `chrono` (declared unmaintained in
September 2026 (read)); the `ring` provider for rustls (deprecated (read)); `rayon` (a thread
pool with no owner); `parking_lot`; `uuid`; a mocking library.

## 12. Tools

`mise.toml` is the one place a tool version is written, each pinned exactly, the latest stable
when the PLAN is written.

| Tool | For |
| --- | --- |
| Rust, with Clippy and rustfmt | Everything Rust |
| CMake, Ninja | The build |
| just | The recipes |
| uv, reuse | REUSE compliance (already pinned) |
| actionlint, zizmor, pinact, betterleaks | Workflow lint and audit, action pins, the secrets scan |
| clang-format, clang-tidy | Formatting and analysing C++, with the same binaries on the host and in CI |
| cargo-nextest, cargo-deny | The fast tests; the dependency policy |
| cargo-fuzz, cargo-insta, cargo-llvm-cov, cargo-mutants | The slow group and the on-request runs |

Written in `mise.toml` as values, because mise does not install them: the Qt version CI installs
and the minimum the build accepts, and the date of the nightly.

The `Brewfile` lists what Homebrew provides on the developer's Mac: `qtbase`, `llvm` and `clazy`.
The last two were installed on 2026-12-07. No recipe installs anything from it. In CI, the macOS
arm64 job installs `llvm` from Homebrew in a step of its own (§8.2).

## 13. `just ci`

| Recipe | Does | Runs in CI on |
| --- | --- | --- |
| `reuse` | `reuse lint` | Linux x64 |
| `workflows` | actionlint; zizmor at its strictest; pinact checks every action is pinned to a commit | Linux x64 |
| `secrets` | Scans every commit of every ref | Linux x64, with full history |
| `versions` | Fails unless every other pin agrees with `mise.toml` | Linux x64 |
| `mirror` | Fails unless every recipe `ci` runs appears in `ci.yml` as a step of the right job | Linux x64 |
| `deny` | cargo-deny: licences, advisories, sources, bans and edges | Linux x64 |
| `fmt-check` | rustfmt and clang-format, checking only | Linux x64 |
| `analyse` | clang-tidy and clazy over the hand-written C++ | Linux x64 (the clang build) |
| `doc` | `cargo doc`, warnings as errors | Linux x64 |
| `build` | The development build of both languages, locked, warnings as errors | All four |
| `build-release` | The release build, the same | All four |
| `lint` | Clippy over every target, warnings as errors | All four |
| `test` | The fast group: nextest, documentation examples, `ctest -L fast` | All four |
| `ci` | All of the above, then fails if any of them changed the worktree | The host |

- **The first nine are the repository checks,** which do not vary by platform. The last four are
  the platform gate.
- **Outside `ci`:** `fmt`, `test-slow`, `test-all`, `fuzz`, `coverage`, `mutants`, `bench`,
  `doctor`.
- **`versions` and `mirror` are the developer's own conventions,** scripted in the .NET
  repository, and the umbrella asks for both. They are repository checks, not lints. `versions`
  compares the Qt minimum in CMake and the mise version the workflows install with `mise.toml`,
  and CXX-Qt's CMake package with the `cxx-qt` crate in the lock file.
- **No check has an ignore file.** `deny.toml` holds the licence list and the edge entries. The
  developer approves it whole at the checkpoint (§21), and only the developer changes it after.

## 14. CI

| Workflow | When | Jobs |
| --- | --- | --- |
| `ci.yml` | Every push and pull request | `checks` on Linux x64: the repository checks. `gate`: the platform gate on four runners in parallel, one failing not cancelling the others. `required`: fails unless every job above succeeded. |
| `probe.yml` | On a push to a branch named `probe/…`, and on request | The platform gate on the same four runners, for a scratch branch. Never a required check. No secrets. |
| `renovate.yml`, `stall.yml` | On a schedule | Renovate as a workflow, and the daily check that it has not stalled, after `deerlab` |

- **Runners:** the current Ubuntu on x64 and arm64, and the current macOS on Intel and arm64, by
  the labels the .NET repository proved.
- **`required` is the one check a branch rule names.** A skipped or cancelled job counts as a
  failure.
- **Actions are pinned to a commit.** Permissions are empty at the top and granted per job.
  Checkouts do not keep credentials. Every job ends by checking the worktree is unchanged.
- **Tools come from `mise.toml`** through the mise action, itself pinned.
- **Qt comes from Qt's download server,** at the version `mise.toml` names, through the
  community's installer action. The installer tool's last release cannot fetch Qt 6.12; support
  is merged but unreleased (read). CI therefore runs the installer from a pinned commit of its
  repository until a release carries the support, as the developer decided.
- **Why the probe also runs on a push.** GitHub is understood to offer a run on request only for
  a workflow already on the default branch (owed), and until this stage merges, that branch
  holds the Nim tree. Pushing a scratch branch under `probe/` is the request. A scratch branch
  is deleted once its question is answered.
- **Renovate cannot run before the merge:** a scheduled workflow runs only from the default
  branch. The stage's evidence for it is that its workflows pass `workflows`. The developer
  enables it after the merge, and stage 1 begins by reading its first run.
- **The slow group does not run in CI** in this stage. It runs on the host (rules 12 and 17).

## 15. Licence headers and REUSE

The header is two comment lines in the file's own comment syntax, as the repository already
writes it:

```text
SPDX-License-Identifier: GPL-3.0-only
Copyright (c) 2026 Aryan Ameri
```

- **Every file that can hold a comment carries it:** Rust, C++, CMake, TOML, the `justfile`, the
  workflows, the dot-files.
- **`REUSE.toml` stops covering code by glob.** It lists only what cannot hold a comment
  (`Cargo.lock`, JSON files, snapshot and corpus files) and the documents, which stay under
  CC-BY-4.0 by annotation. A code file without a header then fails `reuse lint`.

## 16. Documents

| Document | The stage |
| --- | --- |
| `docs/ANALYZER-CONFIG.md` | Writes it: decisions, versions, the files, what is on and why, what was left out and why, generated code, the gate, what is not enforced, pitfalls, and a verification log with a row per measurement and per planted violation |
| `docs/TESTING.md` | Writes it (§10), with the method beside the tools: what a test must assert, when a fake is allowed, how tests are named and placed |
| `docs/DEPENDENCIES.md` | Writes it (§11) |
| `docs/STANDARDS.md` | Starts the register (rule 18) with the standards this stage meets: the REUSE specification, SPDX licence expressions, ISO C++20, the Rust 2024 edition, EditorConfig |
| `AGENTS.md` | Rewrites it as the canonical agent file, under two hundred lines: the rules of §4 of the umbrella, the principles of the architecture, the commit rules it holds today. `CLAUDE.md` becomes a symlink to it. |
| `README.md` | Rewrites it to describe what is there: prerequisites, the recipes, the platforms proven |

**Changes to `ARCHITECTURE.md` (rule 4),** made on the stage branch, so that the pull request
shows them as changes:

- §17: the two bullets that begin "Two rules carry over unchanged" and "'Every rule' is meant
  literally" give way to the rule of §7.2 here: a curated strict set, each choice with a reason,
  a lint that fights idiomatic code dropped, nothing suppressed in source, the lists changed
  only by the owner.
- §21: "Every lint of every adopted tool starts on, `restriction` and `nursery` included"
  becomes "The lint configuration is a curated strict set: strict, practical, and never at the
  cost of idiomatic code", still the owner's.
- §6: the bridge's package is written `zganda_bridge`, with the reason.
- §17: the row for layer direction names cargo-deny where it says "a recipe".
- The status line, and the sentence that opens §17, say that nothing is built. Both are brought
  up to date when the stage lands: the foundation exists, and the four rows this stage owns
  have their evidence.

**Changes to the umbrella:** §6.0 says "every Clippy group" and "each lint group and analyser
check, one conflict at a time"; both are reworded to the curated set.

## 17. Standards, interface and security

- **Architecture realised (umbrella §8).** §6, the crates and their edges; §14, the build; §16,
  the abort on a panic; §17, the two companion documents and four rows of its table. Those rows
  are: layer direction (§7.5 here); no `unsafe` outside the bridge (§7.3); the C++ is sound
  (§8.3, §8.4, §8.6); dependencies are known and licensed (§7.5, §15).
- **Test servers.** None is involved.
- **Standards (rule 18).** Those of §16's register. The stage invents no format: licence
  information follows REUSE, versions are pinned in the tools' own files, and the workflows
  follow GitHub's documented hardening.
- **Interface (rules 19 to 21).** None is designed. The placeholder window exists to prove the
  toolchain and is deleted by stage 10.
- **Security (rule 22).** The threat model is stage 3's. This stage gives it the supply-chain
  controls to describe: locked dependencies, the licence, advisory and source policy, a
  cooling-off period for new versions, actions pinned to commits, workflows without standing
  permissions, a secrets scan over the whole history, and `unsafe` confined to one crate.

The stage also adds things to defend. It hands each to stage 3 with the control chosen here:

| Added | Risk | Control now |
| --- | --- | --- |
| CI workflows | A workflow or an action changed to run someone else's code | Actions pinned to commits; no standing permissions; no secret in a job that builds a pull request or a scratch branch |
| Renovate's GitHub App | A credential that can open pull requests | A workflow of its own, the narrowest permissions the App allows, switched off until the developer supplies the credential |
| Code fetched at build time: the Qt installer, CXX-Qt's CMake package, Corrosion | A download that has changed | Each pinned to a commit |
| Data fetched by the gate: the advisory database | A gate whose result depends on the network | A failure to fetch fails the check; nothing passes unseen |

## 18. Evidence

The stage closes when all of these hold:

1. `just ci` passes on the host from a clean clone.
2. `ci.yml` passes on the stage's pull request: `checks`, the four `gate` jobs, and `required`.
3. `docs/ANALYZER-CONFIG.md` describes four platforms as measured, with a verification-log row
   for each measurement of §19, and the developer has approved its three lists.
4. The developer has approved `docs/TESTING.md` and its budgets, and each row of §10.4 is in the
   verification log.
5. The developer has decided each line of §11.2, and the trial build of the adopted ones passed
   on the four platforms.
6. The whole slow group has passed on the host.
7. Each planted violation below fails where the table says.

A planted violation is a probe: made in a working tree or on a local throwaway branch, observed,
recorded in the verification log, and discarded. None is merged.

| Planted | Expected to fail |
| --- | --- |
| An unused variable in Rust | `build`, by a rustc warning |
| A wildcard arm on one of our enums; an `unwrap`; a `dbg!` | `lint`, by the Clippy lint for each |
| An `#[allow]` attribute in hand-written Rust | `lint`, by `allow_attributes` |
| An `unsafe` block in `domain` | `build`, by `forbid(unsafe_code)` |
| A file opened, the clock read, and a `HashMap` used, in `session` | `lint`, by Clippy's banned lists |
| `domain` depending on Tokio; `jmap` depending on `store`; `engine` depending on `jmap`; `cli` depending on the bridge | `deny`, by the edge rules |
| A dependency under a licence that is not allowed; one from a git URL | `deny` |
| A dependency no code uses | `build` or `lint`, by Cargo's lint |
| A dependency changed without the lock file | `build`, by `--locked` |
| A Rust file and a C++ file laid out differently from the formatters' output | `fmt-check` |
| A broken link in a documentation comment | `doc` |
| An implicit narrowing conversion in C++; a `QString` built from a bare literal | `build`, by the warning and by Qt's macro |
| A clang-tidy finding and a clazy finding in hand-written C++ | `analyse` |
| A failing assertion in Rust and in C++ | `test` |
| A fast test that sleeps past its limit | `test`, by nextest's limit |
| The whole-run limit set below the time the fast group takes | `test`, by nextest's limit |
| A test that fails once and passes on retry | `test` |
| A panic in the invokable, with the program running | The process aborts (measured on each platform; not a recipe) |
| A code file without the header | `reuse` |
| An action referenced by tag | `workflows` |
| A fabricated credential committed on a local throwaway branch | `secrets` |
| A recipe added to `ci` with no step in `ci.yml` | `mirror` |
| A recipe that rewrites a tracked file | `ci`, by the worktree check |

Every violation is planted on the host. One is also shown in CI, because a workflow that has
only ever passed is unproven: once the pull request is green, the wildcard arm is pushed to it
as one commit, the four `gate` jobs and `required` are seen to fail, and the commit is reverted. The fabricated credential is never pushed.

## 19. Measurements the stage owes

Each is answered on a build or a run and entered in the verification log. Where an answer blocks
the design, the agent stops and reports to the developer; it does not work around it.

| Question | Where |
| --- | --- |
| Does everything marked (seen) hold on Linux, on both architectures, and on Intel macOS? | CI |
| Does CXX-Qt build and run on Linux arm64 and with Qt 6.12? Its own CI covers neither (read). | CI |
| Does mise install Rust, CMake and Ninja on each runner? | CI |
| Does Qt's download server give a working Qt 6.12 to each of the four runners through the installer tool? | CI |
| Does the runner image's GCC build Qt 6.12 code as C++20 without warnings under §8.3? | CI |
| How long do a clean build and the fast group take on each runner? | CI |
| Do cargo-deny's `wrappers` refuse a planted edge between two workspace crates? | Host |
| Does an entry that names no wrapper keep `bridge` and `cli` from being depended on, without refusing the crates themselves? | Host |
| Does the pinned clang-tidy read the compile database of Homebrew's clang, and of the Linux runner's? | Host and CI |
| Does Homebrew's clang build against Qt's own binaries on the macOS arm64 runner? | CI |
| Do Cargo's `build.warnings` setting, its unused-dependency lints and its cooling-off setting behave as documented? | Host |
| What does each lint of `pedantic` and `nursery` do on the stage's code? | Host |
| How does `wildcard_enum_match_arm` treat a foreign enum that is marked non-exhaustive, where a wildcard arm is compulsory? | Host |
| Which of the named C++ warnings fire in `moc` output or in Qt's headers? | Host and CI |
| Which checks of the clang-tidy groups that are on misfire on Qt code (parent ownership, `signals` and `slots` sections, the generated header)? | Host |
| Does clazy on Linux need the resource-directory argument, and does `compare-member-check` crash there too? | CI |
| How does nextest exit when the whole-run limit fires? | Host |
| What does `overflow-checks` cost in the release build? | Host |
| What do the proposed libraries add to the graph, in crates and in `unsafe`? | Host |
| Can each of the three toolchain warnings of §9 be removed at its cause? | Host |

The questions marked CI that could reshape the design are answered early, on scratch branches
through the probe workflow: whether CXX-Qt builds on Linux arm64, and whether mise and Qt reach
each runner. The rest are answered by the pull request's own runs.

## 20. Foreseen conflicts

For the developer's decision if they arise (rule 2):

- **A toolchain warning that cannot be removed** (§9). The gate allows none, so one that stays
  needs a granted exclusion for that warning alone.
- **The pinned commit of Qt's installer tool stops working.** The alternatives are building Qt
  from source with a cache, or waiting for the release.
- **Homebrew's LLVM moves to a new major version.** The host and the macOS arm64 runner then
  build with a compiler the configuration was not measured on, and a new warning may fail the
  gate with no change of ours. The fix is a pull request; a warning that cannot be met comes
  to the developer.
- **clazy on the host and on the Linux runner disagree.** The choice is which one the gate
  trusts.
- **Runner labels actionlint does not know.** Its current release predates the current Ubuntu
  labels (read). The .NET repository was granted a two-line `actionlint.yaml` for this; the
  same grant is needed here.
- **`wildcard_enum_match_arm` on foreign enums.** If it cannot be satisfied where a wildcard is
  compulsory, the choice is a style rule (compare instead of match at the edge) or leaving the
  lint out and relying on `match_wildcard_for_single_variants`.
- **clazy and the current LLVM.** If it proves unreliable, the choice is an older LLVM for clazy
  alone, or clazy off until it releases.
- **CXX-Qt on a platform its own CI does not cover.** If Linux arm64 fails, the platform cannot
  be proven as the umbrella requires.
- **The Intel macOS runner.** Its image is no longer refreshed (read). If a tool stops installing
  there, the choice is a narrower gate on that platform.
- **cargo-deny unable to express an edge.** A check of our own is not written; the edge is put
  to the developer.

## 21. What the stage needs from the developer

- **A commit on `main` before the stage begins,** as the developer decided: `ARCHITECTURE.md`,
  the umbrella, the old skeleton's design and the change to `.gitignore`. The stage branch is
  cut from it and holds this document, the PLAN and the work (rule 12). The commit is made when
  the developer says so.
- **A remote, early.** None exists, and the first probe needs one, well before the pull request.
  A public repository costs nothing on the standard runners. `main` is pushed as the base, then
  scratch branches under `probe/`. The stage branch is pushed once, at the end, and opened as
  the pull request. Nothing is pushed before the developer says so.
- **One checkpoint,** before the stage branch is pushed. Work up to it proceeds on this
  document's proposals, and whatever the developer changes is reworked before the push. Brought
  once, as a batch: the three lint lists and the C++ equivalents; `deny.toml` with its licence
  list; each library of §11.2, with the trial build's figures; `docs/TESTING.md` and its
  budgets; any conflict of §20 that has arisen.
- **The merge.** An agent merges the pull request only when the developer says so.
- **Renovate, after the merge:** a GitHub App and its key, as `deerlab` has. Until they exist
  the two workflows are present and switched off.
- **A branch rule** that requires the `required` check, if wanted. It is a repository setting,
  outside the stage.

## 22. Left to the PLAN

- The order of work, and how it is split into commits.
- Exact tool, library and Qt versions, and the commits that pin CXX-Qt's CMake package,
  Corrosion and the installer tool.
- Every placeholder's name and content.
- The rest of the `pedantic` and `nursery` decisions, the named C++ warnings and the clang-tidy
  options, as the measurements settle them.
- The contents of `clippy.toml`'s banned lists and of `deny.toml`.
- How Rust's profiles map onto CMake's presets, and where build output goes.
- How `mirror` and `versions` are written, and whether `versions` is needed at all.
- The workflow's triggers, concurrency group and cache settings.
- The sections and wording of `AGENTS.md`, `README.md` and the four documents.
- How the trial build of §11.2 and the abort test of §7.6 are laid out.
