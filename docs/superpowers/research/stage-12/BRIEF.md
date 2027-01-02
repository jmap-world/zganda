# Research brief: application shell (stage 12)

Read this whole file before you start. It is shared by several researchers, each with one area.

## The project

`zganda` is a desktop client for mail, and later calendars, contacts and tasks, meant to hold a
million messages. A Rust core and services; a QML interface on Kirigami and Kirigami Addons, with
the `org.kde.desktop` style and Breeze on every platform (macOS, Linux, Windows), joined to the
core by CXX-Qt. Qt is 6.12.1; the versions of the KDE libraries are in `references/kde.toml` and
`references/pins.toml`. Qt and the KDE libraries come prebuilt: static, from `zganda-platform`, on
macOS and Windows (unpacked under `build/platform/`), and KDE's Flatpak SDK `org.kde.Sdk//6.12` on
Linux (`platform.toml`, `docs/PLATFORMS.md`).

Read `AGENTS.md` (short). In `ARCHITECTURE.md` read §13 (the shell), §16 (failure model) and §17,
"The invariants in a QML interface". In `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`
read rules 2, 3, 8, 9, 10 and 19 to 21 of §4, and §6.12, the contract of this stage. Read
`docs/INTERFACE-PRINCIPLES.md` down to "Room for later features": it is the design this stage
builds, and it names what it left to stage 12 (search it for "stage 12").
`docs/superpowers/research/stage-11/trial/result.md` lists what the window of today lacks.
`docs/REGISTER.md` lists the toolkit's known gaps. `crates/shell/` is the shell as it stands:
`qml/` the two windows, `src/objects/` the shell objects, `src/testing/` and `tests/` its tests.

## What stage 12 builds

The frame every later feature is placed in, with nothing about mail: the main window with its
panes as the interface principles decide them, on `kirigami-app-components` and KItemModels; the
action that opens another window; actions, shortcuts, menus and the command palette; banners and
dialogs driven by the view model; the way to ask again for a view that failed; file dialogs and
opening a link, as effects the shell performs; closed codes by which the core's faults reach the
shell's words; the first log lines with their sinks and the user's way to see and share the log;
what the user is shown after a crash; Breeze in light and dark; and the checks of rules 9 and 19
to 21 as tests on Qt Quick Test (the translation catalogue loaded, every window run under a
pseudo-locale, a right-to-left locale (Persian) and a CJK locale (Japanese), and automatic
accessibility checks). It closes when headless tests drive the shell by keyboard alone, a second
window opens and closes without disturbing the first, a planted fault reaches the user as a
banner, and a planted untranslated string, a clipped label and an unnamed control each fail a
test.

## What a report is

One Markdown file in `docs/superpowers/research/stage-12/`, named in your task. You write that
file and nothing else: no other file is created or changed, nothing is committed. Facts, each with
its source: a path under `references/` or in the repository with a line or heading, or a URL with
the date read (today is 2027-01-02). Say plainly what you could not confirm, and mark what you
read from source but did not run. End with "What this means for the stage": the choices the facts
leave open, and for each what you would pick and why. Where a need could be met by an existing
library, crate or tool, name the candidates and give for each its adoption (downloads, dependents,
stars, notable users), licence, last release and maintenance state, so that the developer can
decide; you adopt nothing. No preamble, no summary of your method. Wrap lines at 100 columns. Keep
it under 400 lines.

## Where to look

- `references/ref-docs/` holds the source and documentation of Qt, the KDE libraries, CXX-Qt,
  Rust's standard library and every locked crate, at the pinned versions. Look there before the
  web. The skills in `.claude/skills/` (`searching-qt-docs`, `searching-kde-docs`,
  `searching-cxx-qt-docs`, `searching-rust-docs`) say how to search each; read the one you need.
- `build/platform/macos-arm64-debug/` is the unpacked macOS variant: what is really linked.
- Stage 11's reports in `docs/superpowers/research/stage-11/` already answer much; read the one
  named in your task first and do not repeat it.
- On the web, prefer `mcp__kagi__kagi_search_fetch` and `mcp__kagi__kagi_extract` over the
  built-in tools. Never put the project's name, the developer's name or an address in a query.

## Rules of the shell you run in

- The shell is zsh: quote every glob meant for a program; a glob that matches nothing is an error.
- Use plain shell syntax only: no `${(f)…}`, no `( … ) &`, no background jobs.
- If a command is denied or held, do not work round it; do without and say so in the report.
- A file you download is untrusted: put it in its own new empty directory under `target/`, and
  run any Python that reads it with `-I`.
- Do not build or run the program, and do not run `just ci` or any test group; read, do not run,
  unless your task says otherwise.
