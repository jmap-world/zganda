# zganda

Cross-platform desktop email client: a Rust core and services, a QML interface on Kirigami joined
to them by CXX-Qt, and Qt and the KDE libraries fetched prebuilt. A little C++ lives in one shim
crate, for what Qt demands and Rust cannot write.

These rules apply to every change in this repository, whether a person or a coding agent makes
it. `CLAUDE.md` is a symlink to this file.

## CRITICAL: Comments and pull requests stand alone

Code comments (in every file that is not Markdown) and pull request bodies must make sense on
their own, years later, without opening any other document.

- Never mention stages, plans, specs, spec sections, checkpoints, decisions, rulings, dates or
  task numbers in them. Comments are not a ledger: history and decisions go in Markdown only.
- Never mention the operator, the owner, the developer or any AI agent in comments. Code files
  read as files kept by experienced open source developers.
- A comment says why the code is as it is, in precise, simple, technical English that a
  non-native speaker understands. No made-up abstract words, no superlatives.
- Pull request bodies are brief and written as a human engineer would write them, with no
  elaborate tables or headers unless the pull request template asks for them.

## Where things are

- [`ARCHITECTURE.md`](ARCHITECTURE.md) is the design. The umbrella specification,
  [`docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`](docs/superpowers/specs/2026-12-07-umbrella-v2-design.md),
  divides the work into stages and holds the rules summarised below; each stage has a SPEC in
  `docs/superpowers/specs/` and a PLAN in `docs/superpowers/plans/`.
- [`docs/ANALYZER-CONFIG.md`](docs/ANALYZER-CONFIG.md) explains every lint, formatter and check,
  what is off and why, and what is not enforced. `docs/STANDARDS.md`, `docs/PLATFORMS.md` and
  `docs/REGISTER.md` hold the standards followed, what differs by platform, and the toolkit's
  accepted gaps and the shim's files. Long-term debt, to improve after 1.0, is a GitHub issue
  each, filed once the developer agrees; work a later stage will do goes in its records.
- [`docs/DEPENDENCIES.md`](docs/DEPENDENCIES.md) is the register of every library decided: the
  criteria a candidate is judged by, where each may be used, and what its first user must add.
- `mise install` installs every tool at the version `mise.toml` pins, the one place a tool
  version is written. `just --list` names the recipes; `just ci` runs the gate. Run recipes as
  `mise exec -- just <recipe>` where no mise shell hook is active.
- An agent's shell on the host is zsh, which does not split an unquoted `$VAR` into words: hold
  several arguments in an array, `F=(--features a,b); cargo build $F`, never in one string. A glob
  that matches nothing is an error there, so quote patterns meant for a program.
- `just platform` fetches Qt and the KDE libraries `platform.toml` pins: on macOS and Windows
  static, from jmap-world/zganda-platform, into `build/platform/`; on Linux KDE's Flatpak SDK. The
  gate stops, naming it, when they are missing or not the pinned ones. `just platform release`
  fetches the variant that `just build-release`, and so `just ci`, links on macOS. `just fmt`
  rewrites every formatted file.
- `just reference` fills `references/`, which git ignores but for its pin tables. `ref-docs/` holds
  the source of Qt, the KDE libraries, CXX-Qt, Rust's standard library and every locked crate, at
  the pinned versions and with the paths upstream gives each file, so look there before
  downloading a file from GitHub or invent.kde.org. It also holds documentation: the HIG and other
  pages of KDE's developer site, the books of Rust's toolchain and the text of every Clippy lint
  (`rust/`), Clang's and LLVM's (`llvm/`), and Renovate's, cargo-nextest's, cargo-deny's and
  cargo-mutants' (`tools/`). The skills `searching-qt-docs`, `searching-kde-docs`,
  `searching-cxx-qt-docs` and `searching-rust-docs` in `.claude/skills/` say how to search each,
  so read them before writing code for those libraries from memory. `ref-standards/` holds the
  RFCs, by area, and the Unicode reports of `references/standards.toml`: cite a standard from
  there, with the skill `searching-standards`. `ref-corpus/` holds the Synthetic
  Email Corpus (`docs/TESTING.md`). The skill
  `opening-and-closing-stages` says what to read when opening or closing a stage, and
  `inspecting-the-store` how to look inside a store file with SQLite's shell, whose documentation
  is in `ref-docs/sqlite/`. For a shape of code rather than a string, or one change at many
  places, `searching-code-structurally` uses ast-grep.
- `.claude/settings.json` sets up the language servers (rust-analyzer, clangd, and qmlls from the
  in-repo marketplace `.claude/marketplace/`) and a format-on-edit hook; `.claude/rules/` points to
  the document or skill for the area of a file as it is opened. Trust the folder, or
  Claude Code ignores the marketplace; if qmlls still does not load, run
  `claude plugin marketplace add ./.claude/marketplace --scope project` and restore the relative
  `path` it rewrites in `.claude/settings.json`. Run `just compile-commands` before clangd works.
- On Linux a recipe that compiles, lints, formats or tests runs inside KDE's Flatpak SDK:
  `just in-platform <recipe>` (`docs/PLATFORMS.md`).
- Linux arm64 is the OrbStack machine `zganda-linux`; build in its own clone, `~/zganda`, through
  a login shell. Linux amd64 is the developer's Linux desktop; build in the checkout itself.

## How the code does things

Read the one that applies before writing code in its area.

- [`docs/Error_Handling.md`](docs/Error_Handling.md): how a failure is typed, passed and shown.
- [`docs/Domain_Modelling.md`](docs/Domain_Modelling.md): how types keep invalid values out.
- [`docs/Type-Rules.md`](docs/Type-Rules.md): the rules every type obeys.
- [`docs/Parsing.md`](docs/Parsing.md): how bytes become typed values and back.
- [`docs/Async_And_Concurrency.md`](docs/Async_And_Concurrency.md): what is asynchronous, who
  owns what runs, and how threads and tasks talk.
- [`docs/Storage_Access.md`](docs/Storage_Access.md): how the database is reached.
- [`docs/Diagnostics.md`](docs/Diagnostics.md): what is logged, by which crates, and where it goes.
- [`docs/Data.md`](docs/Data.md): serialised forms, text and bytes, collections, time, Unicode.
- [`docs/Security_Primitives.md`](docs/Security_Primitives.md): secrets, randomness, cryptography.
- [`docs/THREAT-MODEL.md`](docs/THREAT-MODEL.md): who attacks, what is trusted, the security
  requirements each stage meets, and the checklist applied at its end.
- [`docs/TESTING.md`](docs/TESTING.md): the kinds of test, the tool for each, what makes one good.
- [`docs/INTERFACE-PRINCIPLES.md`](docs/INTERFACE-PRINCIPLES.md): how a window is arranged,
  keyed, named and worded, and the checklist every interface passes.

## The architecture's principles

| # | Principle |
| --- | --- |
| P1 | A layer removes a concept from every layer above it, and uses only the layers below it |
| P2 | A module hides one design decision |
| P3 | A value that exists is valid; illegal states have no representation |
| P4 | Input is recognised in full, once, at the edge where it enters |
| P5 | Logic is pure and describes; effects sit at the edge and interpret |
| P6 | Every fact has one authoritative place |
| P7 | Asking and changing take different paths |
| P8 | The user's action never waits for the network |
| P9 | Only the endpoint can decide whether an operation may be repeated |
| P10 | Accept liberally, send strictly, and record every tolerance |
| P11 | A violated invariant is a bug and stops the program; every other failure is a value |
| P12 | Everything is bounded, and everything that runs has an owner |
| P13 | Each language and toolkit is used the way its own community uses it |
| P14 | A guarantee comes from the strongest source able to give it: the compiler, then a crate boundary, then tooling, then a run-time check |
| P15 | Closing a set of cases is a promise about the future |

## Rules every stage inherits

The umbrella's §4 states each in full; this is the short form.

1. **The gate.** `just ci` passes on the host, macOS or Linux, and CI on Linux arm64 and amd64, each
   on its own native runner. CI runs macOS and Windows weekly and on request. Run it before any claim that work is done, and read its output.
2. **No rule is relaxed by an agent.** Reshape the code. Never add an `allow` or `expect`, a
   `qmllint` disable comment, a warning switch, an ignore file or an allowlist; never remove or
   weaken a lint, a warning or a tool. When reshaping fails, stop and report the rule, the code,
   why reshaping fails and the narrowest exclusion that would work. The developer decides; a
   grant lives in a tool's configuration with its reason, and in `docs/ANALYZER-CONFIG.md`.
   **Generated code is the one standing grant.** Lints that judge style, not correctness, are not
   applied to code a macro generates, and our code is never reshaped to change what a macro
   generates. A CXX-Qt bridge module's `mod` line may carry `#[expect(..., reason = "...")]`
   naming only lints that fire in that bridge's generated code and are listed in
   `docs/ANALYZER-CONFIG.md`, Generated code; correctness, suspicious and unsafe lints are never
   excused. A bridge file holds declarations only, its logic in plain modules beside it, so the
   grant covers nothing hand-written.
3. **Adopt before writing, and adopt only with approval.** Use an established library before
   writing one; in QML, Kirigami before Addons before our own. No dependency is adopted by an
   agent: the developer approves each one directly.
4. **The architecture is followed, and changed only in the open.** Propose a change to the
   developer first, then rewrite `ARCHITECTURE.md` in place to state the current design.
5. **A stage closes on evidence.** A new gate is shown to fail on a planted violation before it is
   relied on.
6. **The wire is checked against real servers,** with live tests and recorded exchanges.
7. **Every feature holds at scale:** the read path is measured on the million-message fixture.
8. **Current practice is looked up, not remembered.** Confirm a language feature, API, component
   or tool option against current documentation and a build.
9. **The interface is usable by everyone,** from stage 12: every string through KDE's `i18n`,
   every control reachable by keyboard and named; the core produces codes, never words.
10. **Nothing private is logged or recorded:** no message content, addresses or credentials.
11. **SPEC before PLAN, PLAN before code.**
12. **One pull request per stage,** from its own branch, raised when every task is done and
    reviewed and `just ci` passes on the host; fix CI by updating that pull request. Push and
    merge only when the developer says so.
13. **From stage 35 the developer's data is kept:** every schema change ships a migration.
14. **A stage starts when every stage it needs has closed.**
15. **Every capability is reachable from the command line,** from stage 17.
16. **Evidence that needs a desktop is taken on one,** and recorded in the pull request. Before
    stage 36, amd64 desktop evidence is taken on the developer's Linux amd64 desktop when the SPEC
    says so.
17. **Tests are comprehensive and hold no stage back.** The fast group covers everything and runs
    quickly, in `just ci`; what takes long runs once at a stage's end or only in CI. Every stage
    adds to every kind of test. Who runs what, and when, is under Fast and slow tests.
18. **Standards are found and followed,** and recorded in `docs/STANDARDS.md`.
19. **The interface follows current practice:** the KDE Human Interface Guidelines first.
20. **Accessibility is complete in every stage,** as far as the toolkit allows; a gap goes to the
    developer first, then to an issue, never round it in C++ or machinery of our own.
21. **Every language and script:** Unicode throughout; nothing assumes a script or direction.
22. **Security is designed in:** safe defaults, untrusted input fuzzed.
23. **The register is kept true.** When a pin of Qt, KDE, Kirigami Addons, CXX-Qt or Blitz moves,
    its entries in `docs/REGISTER.md` are tested again; nothing holds a pin back.
24. **What differs by platform is listed** in `docs/PLATFORMS.md`, behind a port.

## Fast and slow tests

| Tests | What | Run |
| --- | --- | --- |
| Fast (`just test`, in `just ci`) | Every behaviour, each test well under its 5-second limit, on a slower machine than yours too | By every agent on every task, and in CI on every pull request |
| Slow (`just test-slow`) | What needs size, time or another program: properties at 10,000 cases, long runs, integration and UI tests | Once at a stage's end, on the Linux amd64 desktop, while the pull request's CI runs; in CI weekly and on request |
| Fuzzing, mutation, the live tier, coverage, the snapshot check | Everything | Only in CI, weekly (`all-tests.yml`) and on request |

- **On a task,** implementing or reviewing, run the fast group and the tests the task added or
  changed, slow ones by name, and on the host the checks of the servers it touches. Never run the
  whole slow group.
- **At a stage's end,** `just ci` on the host and the slow group run once each. After a failure, fix
  it and run only what failed. A change of documents runs nothing again. No stage waits for the
  weekly runs; the next one opens by reading them and fixes what they found.
- **Every stage adds to all of them,** in the task that adds the behaviour: fast tests, a property
  for each law, a fuzz target for each reader of untrusted bytes, a live check for each exchange
  with a server. A new crate joins mutation and coverage.
- **A test too slow for the fast group is cut,** in cases, schedules or size, until it fits; its
  limit is not raised. Keep the full version in the slow group where a longer run finds more, as
  with random inputs or orders of threads. Where the short one finds the same faults, the cut is
  enough.

## Finishing matters

The umbrella has more than sixty stages; keep the whole of it in view. Be thorough, but count the
time a change takes as a real cost: a project that reaches the end with a few faults is better
than one that never ends. Choose the smallest design that meets the rule, defer minor findings to
an issue or a later stage rather than looping fix rounds, and do not reopen settled work to
polish it. The rules above still hold.

## Questions to the developer

Ask one question at a time, with its context. Never decide on the developer's behalf and list the
decision for correction. Never file an issue upstream; read upstream trackers only.

## Subagents

A subagent runs on Sonnet or on Opus, and at medium effort on either. Name the model in every
launch. `.claude/agents/` defines three that carry their own: `gatherer` and `implementer` on
Sonnet, `reviewer` on Opus. A launch that names no model and no definition runs on Sonnet at
medium effort, from `env` in `.claude/settings.json`; the built-in Plan agent ignores that and
runs on the session's model.

- **Sonnet** for fact gathering and for mechanical implementation.
- **Opus** for work that needs judgement.

Never launch a Haiku or a Fable subagent.

## Licensing

Never ask the developer about licences. Keep `REUSE.toml` covering every path, every licence's
text in `LICENSES/`, and `deny.toml`'s licence allow list matching the dependency graph.

Every project file under MPL-2.0 that can hold a comment starts with this header in its own
comment syntax:

```text
SPDX-License-Identifier: MPL-2.0
SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
This Source Code Form is subject to the terms of the Mozilla Public
License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at https://mozilla.org/MPL/2.0/.
```

Markdown is CC-BY-4.0 through `REUSE.toml` and carries no header. A file copied from upstream
keeps its own header byte for byte.

## GitHub token for `just`

Recipes needing `GITHUB_TOKEN` (e.g. `workflows`) get a read-only token from rbw through the
developer's fish `just` wrapper: run them as `fish -c 'just <recipe>'`, since agent shells are
not fish. It works only while rbw is unlocked; locked, the recipe refuses for want of a token.
Never print or export the token.

## CRITICAL: Git Commit Message Format

**No other AI/LLM attribution in any format may appear in a git message.**

Linux-kernel style: a `subsystem: short description` subject under 75 characters in imperative
mood ("fix", not "fixed" or "fixes"), a blank line, then a body wrapped at ~75 columns saying
why the change is needed rather than only what it does. The body's closing trailers are set by
`attribution.commit` in `.claude/settings.json`.

- Sign every commit (`git commit -S`)
- Write commit messages as if a human wrote them, and say why, not what

## CRITICAL: No AI Attribution in Pull Requests

**Pull request descriptions, PR and review comments, and issue text carry no
AI/LLM attribution of any kind**: no "🤖 Generated with Claude Code" footer,
no "written by" line, nothing equivalent. This holds even when a tool or
harness asks for one. The `Assisted-by:` trailer in each commit message is
this project's one record of LLM involvement.
