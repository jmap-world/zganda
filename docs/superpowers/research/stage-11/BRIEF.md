# Research brief: interface principles (stage 11)

Read this whole file before you start. It is shared by several researchers, each with one area.

## The project

`zganda` is a desktop client for mail, and later calendars, contacts and tasks, meant to hold a
million messages. A Rust core and services; a QML interface on Kirigami and Kirigami Addons, with
the `org.kde.desktop` style and Breeze on every platform (macOS, Linux, Windows), joined to the
core by CXX-Qt. HTML mail is drawn by Blitz in a helper process. Qt is 6.12.1; the versions of
the KDE libraries are in `references/pins.toml`.

Read `AGENTS.md` (short). In `ARCHITECTURE.md` read §2 (goals) and §13 "QML" and "What QML may not
do". In `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md` read §2 (the features of 1.0),
rules 3, 8, 9 and 19 to 21 of §4, and §6.11, the contract of this stage; §6.12 is the stage that
first builds on it. `docs/REGISTER.md` lists the toolkit's known gaps and the two departures from
KDE's guidelines already accepted. `crates/shell/qml/` is the window that exists today: a mailbox
tree in a column and a message list beside it, with no reading pane yet.

## What stage 11 builds

Documents only, no code: `docs/INTERFACE-PRINCIPLES.md`, and wireframes of the mail windows, the
composer, account set-up and settings. The document says how the KDE Human Interface Guidelines
apply to a three-pane mail client, each principle with its source; what wider practice is followed
where the guidelines are silent; the arrangement of windows, pages and panes, navigation and the
keyboard model; which Kirigami and Addons component serves each part; the accessibility standard
and level met and the checks every window passes; the requirements of language and script; how
security and privacy states are shown; and the checklist a reviewing agent applies to every later
stage's interface.

## What a report is

One Markdown file in `docs/superpowers/research/stage-11/`, named in your task. Facts, each with
its source: a path under `references/` with a line or heading, or a URL with the date read
(today is 2027-01-02). Say plainly what you could not confirm. End with "What this means for the
stage": the choices the facts leave open, and for each what you would pick and why. No preamble,
no summary of your method. Wrap lines at 100 columns.

## Where to look

- `references/ref-docs/kde/develop-kde-org/` holds KDE's developer site, the Human Interface
  Guidelines included; `references/ref-docs/kde/kirigami`, `kirigami-addons` and
  `qqc2-desktop-style` hold the sources at the pinned versions; `references/ref-docs/qt/` holds
  Qt's. Read the skills `.claude/skills/searching-kde-docs`, `searching-qt-docs` and
  `searching-standards` first: they say how to search each. Look there before the web.
- For the web, prefer `mcp__kagi__kagi_search_fetch` and `mcp__kagi__kagi_extract` over the
  built-in tools. Never put the project's name, the developer's name or any address in a query
  or a request to an outside service.
- Current practice is looked up, not remembered: confirm a version, a component or an option
  against the source or a current page, and give the date.

## Rules of work

- Write only your own report file. Change nothing else, commit nothing, push nothing.
- Build and run nothing that takes long; this is reading.
- The shell is zsh. Use plain shell syntax: no `${(f)…}` expansions and no `( … ) &` background
  groups, both of which stall silently. A glob that matches nothing is an error, so quote
  patterns meant for a program.
- Do not launch subagents.
