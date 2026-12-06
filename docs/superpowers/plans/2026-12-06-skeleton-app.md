# zganda Skeleton Application Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A one-button Qt Widgets window written in Nim 2.4.2 with nim-seaqt, in a repository that builds, tests, formats, lints and analyses itself through `just ci`.

**Architecture:** A pure label function, a window module that owns the Qt objects behind a small Nim interface, and a three-line entry point. All logic that recipes need lives in NimScript under `scripts/`, so `just` recipes are single tool invocations that any shell can run. Qt is found only through `pkg-config`.

**Tech Stack:** Nim 2.4.2, nim-seaqt (`qt-6.12` branch), Qt 6.12.1, mise, just, nph, nimalyzer, reuse, testament.

**Spec:** `docs/superpowers/specs/2026-12-06-skeleton-app-design.md` (untracked by design; read it before starting).

**Reference project:** `/Users/admin/projects/jmap-client` is the model for file style (`mise.toml`, `justfile`, `config.nims`, `nimalyzer.cfg`, `REUSE.toml`, `.gitignore`). Copy its conventions, not its content.

## Global Constraints

- Platform exercised: macOS 26 arm64 only. Nothing may be written that needs a rewrite for Linux or Windows.
- **Recipes are cross-platform.** A recipe body is one or more plain tool invocations (`nim`, `nimble`, `testament`, `nph`, `nimalyzer`, `reuse`, `just`). No pipes, `&&`, `$(...)`, globs, `rm`, `mkdir`, `cd`, environment prefixes or `set shell`. No recipe or tracked file names Homebrew, a Homebrew path, or any system package manager, except `Brewfile` and the README's prerequisites section. Anything needing logic is a NimScript file run with `nim e scripts/<name>.nims`.
- **No global changes** except `brew bundle --no-upgrade` for `qtbase`, `pkgconf`, `pcre` (approved by the user). Never write to `~/.nimble`, `~/.config/mise` or shell profiles. If a step seems to need another global change, stop and ask.
- Versions: Nim exactly `2.4.2`; Qt `>= 6.12`; nim-seaqt at commit `03780b0b9624bdf94cab23a30edad239365ca4ba`; every other mise tool pinned to the exact latest release at build time.
- Licence: code, configuration and tooling are GPL-3.0-only; documentation (`docs/**`, `**/*.md`) is CC-BY-4.0. Every new file carries the two-line header used in `jmap-client` (licence identifier line, then `Copyright (c) 2026 Aryan Ameri`) or is covered by `REUSE.toml`. Do not spell a literal licence tag in prose in any Markdown file, including this one: REUSE parses it as a real tag.
- Every `src/` module starts with `{.push raises: [].}` after its header and doc comment.
- Commits: format in `CLAUDE.md`. Subject `component: imperative description` under 75 characters, body wrapped at 75 columns explaining why, then exactly the three trailer lines from `CLAUDE.md`. No other AI attribution, so no `Co-Authored-By` line.
- Run every command through the mise environment (`mise exec -- <cmd>` or an activated shell).
- **Stop and report, do not work around:** nim-seaqt needs changes to compile; nimalyzer cannot be made to run; anything in the two bullets above.

## Review Focus

1. **One press reads "Pressed 1 time", not "1 times".** Pinned by `tests/unit/tbutton_label.nim` (Task 2).
2. **Closing the window ends the process with exit code 0.** Pinned by the last assertion of `tests/gui/tmain_window.nim` (Task 2).
3. **Keyboard activation counts once, the same as a mouse click.** The handler connects to `clicked`, not `pressed`; the GUI test drives it through `QAbstractButton.click()` (Task 2).
4. **Running outside the mise environment must not write to `~/.nimble`.** `scripts/setup.nims` refuses when `NIMBLE_DIR` is unset or outside the project (Task 2, Step 9).
5. **Qt missing, or older than 6.12, gives one clear line, and 6.9 is older than 6.12.** `scripts/doctor.nims` compares versions numerically; checked with a fake `pkg-config` (Task 5, Step 3).

---

## File Structure

```
mise.toml                    tools; [env] version registry, NIMBLE_DIR, PATH
Brewfile                     macOS prerequisites only
zganda.nimble                package metadata and requires
config.nims                  nimble paths, nimcache, compiler battery
nimble.lock
justfile
scripts/setup.nims           guard NIMBLE_DIR; install deps; build nph, nimalyzer
scripts/lint.nims            strict nim check, filtered to project files
scripts/doctor.nims          environment checks; `--versions` prints versions
scripts/clean.nims           remove bin/, nimcache/, testresults/
src/zganda.nim               entry point
src/zganda/button_label.nim  pure: press count -> label text
src/zganda/main_window.nim   the window; only module that touches Qt widgets
tests/unit/tbutton_label.nim
tests/gui/tmain_window.nim
nimalyzer.cfg  .nph.toml  .editorconfig  .gitignore  .gitattributes
REUSE.toml  LICENSE  LICENSES/
README.md  CLAUDE.md  AGENTS.md -> CLAUDE.md   (the last two already exist)
```

`button_label.nim` is an addition to the spec's file list: it lets the label rule be tested without compiling Qt.

---

### Task 1: Repository foundations and toolchain

**Files:**
- Create: `.gitignore`, `.editorconfig`, `.gitattributes`, `mise.toml`, `Brewfile`, `REUSE.toml`, `LICENSE`, `LICENSES/GPL-3.0-only.txt`, `LICENSES/CC-BY-4.0.txt`, `justfile`
- Existing, to be committed: `CLAUDE.md`, `AGENTS.md`, `docs/superpowers/plans/2026-12-06-skeleton-app.md`

**Interfaces:**
- Produces: on `PATH` inside mise: `nim`, `nimble`, `just`, `uv`, `reuse`, `nimlangserver`. Environment: `NIMBLE_DIR=<project>/.nimble`, `QT_MIN_VERSION=6.12`, with `<project>/.nimble/bin` on `PATH`. Recipes: `default`, `reuse`.

- [ ] **Step 1: Write `.gitignore`, `.editorconfig`, `.gitattributes`**

`.editorconfig`: copy `jmap-client`'s. `.gitattributes`: `* text=auto eol=lf` plus `*.png binary`. `.gitignore`: take the generic sections from `jmap-client`'s (OS files, editors, credentials, AI tools, logs) and these project lines: `.nimble/`, `nimcache/`, `nimble.paths`, `nimble.develop`, `bin/`, `testresults/`, `outputGotten.txt`, `tests/megatest*`, `tests/*/megatest*`, `mise.lock`, `mise.local.toml`, `.remember/`, `.claude/settings.local.json`, `docs/superpowers/*` followed by `!docs/superpowers/plans/`, and the compiled-test-binary rules (`tests/*/t[a-z]*` then `!tests/*/t*.nim`).

- [ ] **Step 2: Write `mise.toml`**

`[tools]`: `nim = "2.4.2"`, and the exact latest versions (find with `mise ls-remote <tool>`) of `just`, `uv`, `"pipx:reuse"`, `"github:nim-lang/langserver"`. `[env]`: `NIMBLE_DIR = "{{config_root}}/.nimble"`, `_.path = ["{{config_root}}/.nimble/bin"]`, `QT_MIN_VERSION = "6.12"`. Comment each group the way `jmap-client`'s file does. No Qt or Homebrew path.

- [ ] **Step 3: Write `Brewfile`** with `brew "qtbase"`, `brew "pkgconf"`, `brew "pcre"` and a comment saying it is the macOS prerequisite record and that no recipe reads it.

- [ ] **Step 4: Install the toolchain**

Run: `mise trust` then `mise install`, then `HOMEBREW_NO_AUTO_UPDATE=1 brew bundle --no-upgrade`.

- [ ] **Step 5: Verify the toolchain**

Run: `mise exec -- nim --version` → first line contains `2.4.2`.
Run: `mise exec -- pkg-config --modversion Qt6Widgets` → `6.12.1` or later.
Run: `mise exec -- testament --help` → usage text. If `testament` is not in the tarball, note it; Task 2 Step 8 has the fallback.
If `pkg-config` cannot find `Qt6Widgets`, find the directory holding `Qt6Widgets.pc`, put `PKG_CONFIG_PATH` in an untracked `mise.local.toml`, and record that for the README (Task 5).

- [ ] **Step 6: Add licensing**

Run: `mise exec -- reuse download GPL-3.0-only CC-BY-4.0`, then copy the GPL text to `LICENSE`. Write `REUSE.toml` modelled on `jmap-client`'s two annotation blocks: code and configuration globs (add `Brewfile`, `scripts/**`, `nimble.lock`) under GPL-3.0-only, `docs/**` and `**/*.md` under CC-BY-4.0, copyright `2026 Aryan Ameri <github@aryan.ameri.coffee>`.

- [ ] **Step 7: Write the first `justfile`** with the header comment block, `default` (`@just --list`) and `reuse` (`reuse lint`).

- [ ] **Step 8: Verify**

Run: `mise exec -- just reuse` → "Congratulations! Your project is compliant".

- [ ] **Step 9: Commit on `main`, then branch**

```bash
git add -A
git commit   # subject: "build: add toolchain, licensing and repository conventions"
git switch -c skeleton/one-button-app
```
This is the root commit. Tasks 2 to 5 commit on the branch.

---

### Task 2: The one-button application, test first

This task carries the main risk (spec, "Not yet verified", item 1). If the bindings will not compile or link without being changed, stop and report.

**Files:**
- Create: `zganda.nimble`, `config.nims`, `nimble.lock`, `scripts/setup.nims`, `src/zganda/button_label.nim`, `src/zganda/main_window.nim`, `src/zganda.nim`, `tests/unit/tbutton_label.nim`, `tests/gui/tmain_window.nim`
- Modify: `justfile`

**Interfaces:**
- Consumes: Task 1's environment.
- Produces:
  - `button_label.nim`: `func buttonLabel*(presses: Natural): string`
  - `main_window.nim`: `type MainWindow* = ref object` (all fields private); `proc newMainWindow*(): MainWindow`; `proc show*(w: MainWindow)`; `proc close*(w: MainWindow)`; `proc press*(w: MainWindow)`; `proc buttonText*(w: MainWindow): string`; `proc windowTitle*(w: MainWindow): string`; `func pressCount*(w: MainWindow): Natural`
  - Recipes: `setup`, `lock`, `build`, `build-release`, `run`, `test`. Executable at `bin/zganda`.

- [ ] **Step 1: Write `zganda.nimble` and `config.nims`**

`zganda.nimble`: `version = "0.1.0"`, author, description "Cross-platform desktop email client", `license = "GPL-3.0-only"`, `srcDir = "src"`, `bin = @["zganda"]`, `binDir = "bin"`, `requires "nim >= 2.4.2"`, `requires "https://github.com/seaqt/nim-seaqt#03780b0b9624bdf94cab23a30edad239365ca4ba"`.
`config.nims`: the "begin Nimble config (version 2)" block from `jmap-client`, `--path` to `src`, `--nimcache` to `<project>/nimcache/$projectName`, `--mm:orc`, `--threads:on`. Nothing else yet; Task 3 adds the battery.

- [ ] **Step 2: Write `scripts/setup.nims`** (dependency half)

Fail with "run through mise: NIMBLE_DIR must point inside the project" unless `getEnv("NIMBLE_DIR")` is non-empty and lies under the project directory. Then `exec "nimble install -d --accept"` and `exec "nimble setup"`. Add recipe `setup` (`nim e scripts/setup.nims`) and `lock` (`nimble lock`).

- [ ] **Step 3: Install dependencies**

Run: `mise exec -- just setup` then `mise exec -- just lock`.
Expected: `.nimble/pkgs2/` contains a `seaqt-…` directory, `nimble.paths` and `nimble.lock` exist, and `~/.nimble` does not exist (`ls ~/.nimble` fails).

- [ ] **Step 4: Write the failing unit test** `tests/unit/tbutton_label.nim`

```nim
import zganda/button_label

doAssert buttonLabel(0) == "Press me"
doAssert buttonLabel(1) == "Pressed 1 time"
doAssert buttonLabel(2) == "Pressed 2 times"
doAssert buttonLabel(3) == "Pressed 3 times"
```

- [ ] **Step 5: Write the failing GUI test** `tests/gui/tmain_window.nim`

Testament spec at the top: `joinable: false` (two `QApplication`s must never share a process). Before creating the application, `putEnv("QT_QPA_PLATFORM", "offscreen")`. Assertions, in order:

```nim
let w = newMainWindow()
doAssert w.windowTitle == "zganda"
doAssert w.buttonText == "Press me"
doAssert w.pressCount == 0
w.press()
doAssert w.buttonText == "Pressed 1 time"
w.press()
w.press()
doAssert w.buttonText == "Pressed 3 times"
doAssert w.pressCount == 3
w.show()
# close the window from a zero-delay single-shot timer, then:
doAssert QApplication.exec() == 0
```

- [ ] **Step 6: Run both to verify they fail**

Run: `mise exec -- nim c -r tests/unit/tbutton_label.nim` → FAIL, cannot open `zganda/button_label`.
Run: `mise exec -- nim c -r tests/gui/tmain_window.nim` → FAIL, cannot open `zganda/main_window`.

- [ ] **Step 7: Implement the three source files**

- `buttonLabel`: the four cases the unit test fixes.
- `MainWindow`: a plain `QWidget` titled `zganda` holding a `QVBoxLayout` with one `QPushButton`. The count lives in the Nim object, and the handler sets the button text from `buttonLabel`. Connect to the `clicked` signal. `press` calls the button's `click()`. Every widget handed to a Qt parent or layout gets its Nim ownership flag cleared straight after the call (the generator names it `owned`; the README says `owner`; use what the pinned commit has), or it is deleted twice.
- `src/zganda.nim`: create the `QApplication`, `newMainWindow().show()`, `quit QApplication.exec().int`.
- Every public symbol gets a `##` doc comment (nimalyzer's `hasDoc`, Task 4).
- If linking fails on C++ standard-library symbols, add the C++ runtime link flag in `config.nims` under a `when defined(macosx)` guard with a comment; that is configuration, not a change to the bindings.

- [ ] **Step 8: Add `build`, `build-release`, `run`, `test` recipes and run the tests**

`build`: `nim c -o:bin/zganda src/zganda.nim`. `build-release`: the same with `-d:release`. `run`: depends on `build`, body `bin/zganda`. `test`: `testament --backendLogging:off all`. If Task 1 found no `testament`, `test` is `nim e scripts/test.nims`, a script that compiles and runs every `tests/*/t*.nim` and fails on the first non-zero exit.
Run: `mise exec -- just test` → both tests PASS.
If the offscreen platform plugin is missing from Homebrew's Qt, try `minimal`; if neither exists, stop and report.

- [ ] **Step 9: Verify the guard and the real window**

Run: `mise exec -- env -u NIMBLE_DIR just setup` → non-zero exit with the "run through mise" message; `ls ~/.nimble` still fails.
Run: `mise exec -- just run` → a window titled "zganda" with a "Press me" button appears. Take a screenshot for the user, then quit it; the process exits 0.

- [ ] **Step 10: Commit** — subject: "app: add one-button window on nim-seaqt"

---

### Task 3: Compiler battery and lint

**Files:**
- Modify: `config.nims`, `justfile`, `zganda.nimble`
- Create: `scripts/lint.nims`

**Interfaces:**
- Consumes: Task 2's sources and recipes.
- Produces: recipe `lint`. `config.nims` honours `-d:zgandaStrict`.

- [ ] **Step 1: Port the battery into `config.nims`**

Copy every switch from `jmap-client`'s `config.nims` except `mm:arc` and its test-harness guards (`nimMegatest`, `jmapLiveShard`, `probeImplicitRange`): `panics:on`, `strictDefs`, `strictEffects`, the whole `warningAsError` and `hintAsError` list, the runtime checks, and the debug-build block. Add `InvalidCmpOp` and anything else new and on by default in Nim 2.4 (`nim --fullhelp`, warning list).

- [ ] **Step 2: Find what the bindings cannot pass**

Run: `mise exec -- just build`. For each failure whose file is under `.nimble/pkgs2/`, move that one switch out of the global list into a second list, `srcOnly`, with a comment naming the seaqt module and the diagnostic. Repeat until the build passes. Failures in `src/` or `tests/` are fixed in the code, never moved.
In `config.nims`: when `zgandaStrict` is defined, turn every `srcOnly` entry on as a plain warning or hint (not an error), plus `--styleCheck:hint`.

- [ ] **Step 3: Write `scripts/lint.nims` and the `lint` recipe**

The script runs `nim check -d:zgandaStrict --hints:on` on `src/zganda.nim` and on every `src/**/*.nim` and `tests/*/t*.nim` as its own entry point, collects the output with `gorgeEx`, and fails, printing the lines, if any warning or style hint is attributed to a file under the project's `src/` or `tests/`. A non-zero `nim check` exit also fails. Recipe: `nim e scripts/lint.nims`.

- [ ] **Step 4: Prove the lint bites**

Temporarily add `var unused_thing = 1` to `src/zganda/button_label.nim`.
Run: `mise exec -- just lint` → FAIL naming that line. Remove it. Run again → PASS.

- [ ] **Step 5: Mirror the switches in `zganda.nimble`**, as `jmap-client` does, with its comment explaining that the compiler reads `config.nims` and not the `.nimble` file.

- [ ] **Step 6: Verify and commit**

Run: `mise exec -- just build`, `just build-release`, `just test`, `just lint` → all pass.
Commit — subject: "build: enable the strict compiler battery and lint"

---

### Task 4: Formatting and static analysis

**Files:**
- Modify: `mise.toml`, `scripts/setup.nims`, `justfile`
- Create: `.nph.toml`, `nimalyzer.cfg`

**Interfaces:**
- Consumes: `NIMBLE_DIR` and `.nimble/bin` on `PATH` (Task 1).
- Produces: `nph` and `nimalyzer` in `.nimble/bin`; `NPH_VERSION`, `NIMALYZER_VERSION` in `mise.toml` `[env]`; recipes `fmt`, `fmt-check`, `analyse`, `analyze`.

- [ ] **Step 1: Pin the versions** in `mise.toml` `[env]`: the latest nph and nimalyzer releases that build under Nim 2.4.2 (start from nph `0.7.0` and nimalyzer `0.12.2`, the versions `jmap-client` pins, and move up if newer ones exist).

- [ ] **Step 2: Extend `scripts/setup.nims`** (tool half)

After the dependency half: create a fresh temporary directory, and from inside it run `nimble install nph@$NPH_VERSION --accept` and the same for nimalyzer; fail with a clear message if either variable is unset. The empty directory matters: inside the checkout nimble also resolves the project's own requirements.
nimalyzer loads PCRE1 by name at run time. On arm64 macOS the Homebrew library directory is not on the default search path, and `DYLD_*` variables do not survive `/bin/sh`. If `nimalyzer --help` cannot load PCRE, build it linked against PCRE instead: pass Nim `--dynlibOverride:pcre` and the link flags from `pkg-config --libs libpcre` (read with `gorge`, so nothing platform-specific is written down). This paragraph is from memory, not tested: verify it. If nimalyzer still cannot run, stop and report.

- [ ] **Step 3: Install and verify**

Run: `mise exec -- just setup`, then `mise exec -- nph --version` and `mise exec -- nimalyzer --help` → both run, and `which nph` is under `.nimble/bin`.
If nph will not build under 2.4.2, use mise's `"github:arnetheduck/nph"` entry instead, after checking with `file` that the macOS asset is arm64.

- [ ] **Step 4: Write `.nph.toml` and `nimalyzer.cfg`**

`.nph.toml`: exclude `nimcache`, `bin`, `\\.nimble`. `nimalyzer.cfg`: directories `src`, `tests`, `scripts` and the enabled-rule set from `jmap-client`'s file; keep its "disabled, with justification" comments only for rules that are actually disabled here.

- [ ] **Step 5: Add the recipes**

`fmt`: `nph src tests scripts`. `fmt-check`: `nph --check src tests scripts`. `analyse`: `nimalyzer nimalyzer.cfg`. `analyze`: alias.

- [ ] **Step 6: Run them and fix the code, not the rules**

Run: `mise exec -- just fmt`, then `just fmt-check` → PASS.
Run: `mise exec -- just analyse` → PASS. Restructure code to satisfy a rule. A rule is disabled only when it is a false positive, with the reason written in `nimalyzer.cfg`.
Run: `mise exec -- just test` and `just lint` → still pass.

- [ ] **Step 7: Commit** — subject: "build: add nph formatting and nimalyzer analysis"

---

### Task 5: Doctor, CI recipe and README

**Files:**
- Create: `scripts/doctor.nims`, `scripts/clean.nims`, `README.md`
- Modify: `justfile`

**Interfaces:**
- Consumes: every recipe from Tasks 1 to 4; `QT_MIN_VERSION`.
- Produces: recipes `doctor`, `versions`, `check`, `ci`, `clean`.

- [ ] **Step 1: Write `scripts/doctor.nims`**

Checks, each printing one `ok`/`FAIL` line, exit non-zero if any fails: `nim` is exactly the version pinned in `mise.toml`; `pkg-config` runs; `pkg-config --modversion Qt6Widgets` succeeds; that version is `>= QT_MIN_VERSION`, compared as integers component by component; `nph`, `nimalyzer`, `reuse` run; `NIMBLE_DIR` is inside the project. Any failure ends with "see README.md, Prerequisites". With `--versions` it prints the versions and checks nothing.

- [ ] **Step 2: Write `scripts/clean.nims` and the remaining recipes**

`clean.nims` removes `bin/`, `nimcache/`, `testresults/`, `outputGotten.txt` if present. Recipes: `doctor` (`nim e scripts/doctor.nims`), `versions` (same with `--versions`), `clean`, `check` (depends on `fmt-check lint analyse`), `ci` (depends on `reuse fmt-check lint analyse build build-release test`, in that order).

- [ ] **Step 3: Verify the doctor with a fake `pkg-config`**

In the scratch directory make three executable scripts named `pkg-config`, each in its own folder, that print `6.9.0`, print `6.13.0`, and exit 1. Put each folder first on `PATH` in turn.
Run: `just doctor` → FAIL for `6.9.0` (older than 6.12), PASS for `6.13.0`, FAIL with the prerequisites pointer for the failing one. With the real `pkg-config` → PASS.

- [ ] **Step 4: Write `README.md`**

Sections, in `jmap-client`'s order and tone: early-prototype warning; one-paragraph description; Status; Prerequisites (Qt 6.12 or later with its `pkg-config` files, `pkg-config`, PCRE1, a C++ compiler; then per platform: macOS `brew bundle`, Linux and Windows "not yet exercised"; the `mise.local.toml` note if Task 1 Step 5 needed one); Building (`mise install`, `just setup`, `just run`, `just test`, `just ci`); AI/LLM disclosure (copy `jmap-client`'s wording, adjusted to this project); Licence table.

- [ ] **Step 5: Full pipeline**

Run: `mise exec -- just ci` → every recipe passes.

- [ ] **Step 6: Fresh-clone check**

Clone the repository into a new folder in the scratch directory, then there: `mise trust`, `mise install`, `mise exec -- just setup`, `mise exec -- just ci` → passes, and that clone's `.nimble/` is the only place packages were written.

- [ ] **Step 7: Check the recipes against the cross-platform rule**

Read the final `justfile` once against the first Global Constraints bullet: no shell syntax, no package manager, no absolute path. Fix anything found.

- [ ] **Step 8: Commit** — subject: "build: add doctor, ci recipe and README"

---

## After the last task

Report to the user: the screenshot from Task 2, the `just ci` output, the list of battery switches that had to move to `srcOnly` and why, and how each of the spec's four unverified items turned out. Then use superpowers:finishing-a-development-branch to ask how `skeleton/one-button-app` should reach `main`.
