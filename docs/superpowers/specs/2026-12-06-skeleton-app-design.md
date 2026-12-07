# zganda skeleton application: design

Date: 2026-12-06. Status: approved by the user on 2026-12-06, with the
change that `just` recipes are cross-platform and never call Homebrew.

## Intent

`zganda` is the seed repository for a desktop email client. This first step
contains no mail functionality. Its job is to prove the chosen stack end to end
on this Mac (macOS 26, arm64) and to put the project conventions in place, so
that real work starts from a repository that already builds, tests and lints.

The stack: Nim 2.4.2, Qt Widgets from Qt 6.12.1, and the nim-seaqt bindings
(`qt-6.12` branch).

## What the user sees

One native window titled "zganda" containing a single button.

```
┌──────────── zganda ────────────┐
│                                │
│   [        Press me        ]   │
│                                │
└────────────────────────────────┘

after three presses:  [ Pressed 3 times ]
```

Each press updates the button's own label with the running count. Closing the
window ends the process with exit code 0.

## Goals

1. On a fresh clone with the system prerequisites installed (Qt 6.12 or
   later, `pkg-config`, PCRE1), `mise install`, `just setup`, `just run`
   builds the application and shows the window above.
2. `just test` runs a headless test that builds the same window, presses the
   button from code, and checks the label changed.
3. `just ci` passes: REUSE check, format check, lint, static analysis, debug
   build, release build, test.
4. Every tool version is pinned in one place (`mise.toml`), and Nim package
   versions are fixed by `nimble.lock`.

## Non-goals

- Windows and Linux builds.
- A `.app` bundle, code signing, packaging or an application icon. The output
  is a plain executable, `bin/zganda`, started from the terminal.
- A devcontainer or GitHub Actions workflows.
- Mail, JMAP, KDE libraries, QML or WebEngine.
- Architecture or layering rules for the future client. `CLAUDE.md` carries
  only the commit-format section for now.

## Anti-goals

- Global changes to the Mac beyond the three approved Homebrew formulae. No
  writes to `~/.nimble`, `~/.config/mise` or shell profiles.
- Checks that are quietly weakened. Any compiler switch or analyser rule left
  out is listed in the config file with the reason, as `jmap-client` does.
- Edits to the generated bindings inside the package directory.

## Constraints

- Tooling comes from `mise.toml` in this directory. mise stores binaries under
  `~/.local/share/mise`, as it does for the user's other projects.
- Homebrew may be used for required packages (approved 2026-12-06).
- Licence: GPL-3.0-only for code, configuration and tooling.
- Commits follow the format in `CLAUDE.md` (Linux-kernel style, three fixed
  trailers, no other AI attribution).
- `just` recipes are cross-platform (user's change at approval). No recipe
  names Homebrew or any other system package manager, a Homebrew path, or a
  tool that exists on only one operating system. Where behaviour has to
  differ by platform, the recipe uses `just`'s own `os()` function or its
  `[macos]`, `[linux]` and `[windows]` attributes. Only macOS is exercised
  in this step; the recipes are written so the other two need no rewrite.

## Approaches considered

| | Approach | Trade-off |
|---|---|---|
| A | **Homebrew `qtbase` and `pkgconf`** (chosen) | Ships the `.pc` files nim-seaqt reads, so the fewest unknowns. Homebrew does not pin, so `brew upgrade` moves Qt, and this is not the Qt build a shipped app would bundle. |
| B | Official Qt in `./.qt` through `aqtinstall` | Pinned, project-local, the build one would ship. Official macOS builds have no `.pc` files, so a generator has to be written first. |
| C | conda-forge Qt through mise's conda backend | Pinned and has `.pc` files. Not the official build, and the backend's handling of Qt's dependency tree was not confirmed. Dropped. |

The user chose A. The repository never hard-codes where Qt lives: the build
finds it through whatever `pkg-config` on `PATH` reports, so moving to B
later, or building on another platform, changes the environment and not the
project files.

## Design

### Where things come from

| Thing | Source | Pin |
|---|---|---|
| Nim 2.4.2 (with nimble, testament, nimsuggest) | mise, prebuilt arm64 tarball from nim-lang.org | exact, in `[tools]` |
| just, uv, reuse, nimlangserver | mise | exact, latest at build time |
| nph (formatter), nimalyzer (static analysis) | built with nimble at versions held in `mise.toml` `[env]` | exact |
| Qt 6.12.1 (`qtbase`), `pkgconf`, `pcre` | system prerequisite; on macOS from Homebrew, recorded in `Brewfile` | floats with Homebrew |
| nim-seaqt | nimble, by URL and full commit of the `qt-6.12` branch (currently `03780b0b`) | exact, plus `nimble.lock` |

`pcre` is there because nimalyzer needs PCRE1 at run time. Homebrew marks that
formula deprecated but still installs it.

System prerequisites are installed by the developer, not by a recipe. The
README lists them per platform; on macOS that is one command, `brew bundle`,
reading the `Brewfile`. If Homebrew's `pkg-config` does not find Qt without
`PKG_CONFIG_PATH`, that variable goes in an untracked `mise.local.toml` and
the README says so; it does not go in the tracked `mise.toml`.

`mise.toml` `[env]` sets `NIMBLE_DIR` to `.nimble/` inside the project and puts
`.nimble/bin` on `PATH`, so Nim packages and the two nimble-built tools stay in
this directory. The Nim compile cache goes to `nimcache/` in the project.

### Files

```
mise.toml              tools, version registry, NIMBLE_DIR, PATH
Brewfile               macOS prerequisites: qtbase, pkgconf, pcre
zganda.nimble          package metadata, requires, bin = zganda
config.nims            compiler switches (see below)
nimble.lock
justfile
src/zganda.nim               entry point: create QApplication, show window, run
src/zganda/main_window.nim   builds the window and button, owns the press handler
tests/tmain_window.nim       headless test of main_window
nimalyzer.cfg  .nph.toml  .editorconfig  .gitignore  .gitattributes
REUSE.toml  LICENSE  LICENSES/GPL-3.0-only.txt  LICENSES/CC-BY-4.0.txt
README.md  CLAUDE.md  AGENTS.md -> CLAUDE.md
```

The window lives in its own module so the test can build it without going
through the entry point.

### just recipes

`default` (list), `versions`, `doctor`, `setup`, `lock`, `build`,
`build-release`, `run`, `test`, `fmt`, `fmt-check`, `lint`, `analyse`
(alias `analyze`), `reuse`, `check`, `ci`, `clean`.

- `setup` installs the Nim dependencies, writes `nimble.paths`, and builds
  nph and nimalyzer from an empty directory (the `jmap-client` lesson: inside
  the checkout nimble also resolves the project's own requirements). It does
  not install system packages.
- `doctor` fails if Nim is not the pinned version, if `pkg-config` is missing
  or cannot find `Qt6Widgets`, or if the Qt it finds is older than 6.12, and
  points at the README's prerequisites section. It asks `pkg-config` only, so
  it works the same on every platform, and it is the guard against a system
  package manager moving Qt.

### Compiler switches

The aim is `jmap-client`'s warnings-as-errors battery. Nim applies these
switches to every module it compiles, dependencies included, and nim-seaqt is
generated code that was not written against that battery. So the builder
enables the full battery, finds which switches the bindings cannot pass, and
leaves those out with a comment naming the offending module. Project code in
`src/` is still expected to be clean under the whole battery; a per-file
`lint` recipe over `src/` enforces whatever cannot be global.

Memory management is ORC (Nim's default), not ARC as in `jmap-client`. Button
handlers are closures kept alive by Qt, which can form reference cycles, and
this is an application, not a C library.

### Test

`tests/tmain_window.nim` sets `QT_QPA_PLATFORM=offscreen`, creates the
application and the window, calls the button's `click()`, and asserts the new
label. It runs through testament if the Nim tarball ships it, to match
`jmap-client`; otherwise through `nim c -r`.

### Licensing

GPL-3.0-only for code, configuration and tooling; CC-BY-4.0 for documentation;
REUSE-compliant from the first commit, with inline SPDX headers and
`REUSE.toml` for files that cannot carry one.

### Version control

`docs/superpowers/` follows `jmap-client`: plans are tracked, the rest is
ignored. Work is committed in small steps, each message in the `CLAUDE.md`
format.

## Calls made by Claude, not by the user

- Documentation under CC-BY-4.0, mirroring `jmap-client`.
- Button label shows the press count; window is a plain widget with one
  button, not a `QMainWindow` with menus.
- ORC instead of ARC.
- Nim packages and nimble-built tools inside the project via `NIMBLE_DIR`.
- nimlangserver included for editor support.
- A `Brewfile` as the macOS record of system prerequisites, run by hand.
- Design docs untracked, plans tracked.

## Not yet verified (the builder checks these first)

1. nim-seaqt `qt-6.12` compiles and links on macOS arm64 against Homebrew's
   framework build of Qt, under Nim 2.4.2. This is the main risk.
2. Whether Homebrew's `pkg-config` finds `qtbase`'s `.pc` files unaided,
   which decides whether an untracked `mise.local.toml` is needed.
3. nph and nimalyzer build and run under Nim 2.4.2 on macOS.
4. Homebrew's Qt includes the `offscreen` platform plugin.

## Stop and report, do not work around

- Item 1 fails in a way that needs changes to the bindings. The options (a
  fork pinned by commit, as `jmap-client` does for its dependencies, or an
  upstream fix) are the user's to choose.
- nimalyzer cannot be made to run. It is not dropped silently.
- Anything that would need a global change other than the three formulae.

## Left to the builder

Exact compiler and linker flags, which signal the handler connects to, recipe
bodies, the precise latest patch versions of the mise tools, and the
`nimalyzer.cfg` rule set (start from `jmap-client`'s).
