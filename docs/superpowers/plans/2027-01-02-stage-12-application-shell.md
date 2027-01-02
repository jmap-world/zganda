# Stage 12: Application shell — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the frame of the main window with nothing about mail in it: four panes with
movable dividers and narrow forms, actions declared once and shown in menus, palette and shortcut
editor, faults as words with a code, the first log, and the checks of language and accessibility
as tests that fail.

**Architecture:** The frame's state (the reading pane's place, which panes show, widths, notices,
text size, single keys) is fields of the core's model, changed by one event for each action and
written to the shell objects from the view model's changes. QML lays the panes out in a
`SplitView`, declares each action once in a singleton of `kirigami-app-components` collections,
and renders one list of menus through the platform's menu bar or a Controls one. The runtime and
the shell emit `tracing` events to Qt's message output and to a bounded file. Every window is
loaded by Qt Quick tests under a pseudo-locale, Persian and Japanese, and walked for untranslated
strings, cut text and unnamed controls.

**Tech Stack:** Rust 1.100.1; CXX-Qt at the pinned revision; Qt 6.12.1 (`SplitView`,
`Qt.labs.platform`, Qt Quick Test); Kirigami, KI18n, KItemModels and `kirigami-app-components` at
`f5fc86e`; `tracing` 0.1.45, `tracing-subscriber` 0.3.24, `jiff` 1.1.0 with `std`; GNU gettext
1.0; Bun for the tools. One dependency is added: `file-rotate` 0.9.0, in `zganda-runtime`.

**Spec:** `docs/superpowers/specs/2027-01-02-stage-12-application-shell-design.md` ("SPEC §n"
below). Read with it: `ARCHITECTURE.md` §13, §16, §17; `docs/INTERFACE-PRINCIPLES.md` ("the
principles"); `docs/Error_Handling.md`, `docs/Diagnostics.md`, `docs/TESTING.md`,
`docs/Type-Rules.md`; the four reports in `docs/superpowers/research/stage-12/`; the SPEC of
stage 10 for the objects extended here.

## How to work this plan

- **Order.** Tasks 1, 3 to 15, then 2, then 16 to 27. The SPEC puts the pin move (Task 2)
  first; the developer moved it, since the new variants take hours to build and nothing
  before Task 16 uses them on macOS. Until Task 2, what needs the action library or Persian
  runs on `zganda-linux`, where the library is built by Task 3 and Qt's translations load.
- **Branch.** `stage-12-application-shell`, on `main` once the change that shortens the slow
  fast-tests has landed there. The SPEC and the research are its first commit.
- **Pull requests.** Four, each raised when the tasks before it are done and reviewed and
  `just ci` passes on the host, and landed by a local fast-forward push to `main` when its CI is
  green (never squashed): after Task 8, Task 15, Task 19 and Task 27. The branch is rebased on
  `main` after each lands. A pull request's body says what the change does, with no stage, plan,
  spec, task or AI line.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters (`app:`,
  `runtime:`, `store:`, `shell:`, `shim:`, `platform:`, `tools:`, `just:`, `deny:`, `ci:`,
  `bench:`, `docs:`), a body saying why, signed with `git commit -S`, files staged by name, the
  body ending with exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

- **Questions.** Through the question tool, one at a time, with context and, for a choice, every
  option with its facts and the recommendation first.
- **Stops.** A task stops and asks the developer when:
  - a lint, `cargo deny`, `qmllint` or a warning fires on something it cannot reshape (rule 2).
    The one standing grant is the `#[expect(...)]` on a CXX-Qt bridge's `mod` line, for style
    lints in generated code, each listed in `docs/ANALYZER-CONFIG.md`;
  - a dependency or tool other than `file-rotate` and the three fonts is wanted;
  - a trial (Tasks 2 to 4) contradicts the SPEC: report the finding and the fallback this plan
    names; build nothing on it;
  - a file of C++ other than the composing sender of Task 16 is wanted;
  - an accessibility gap of the toolkit is found that SPEC §12 does not list (rule 20);
  - a wording differs from the KDE HIG (skill `searching-kde-docs`).
- **Commands.** Cargo as `mise exec -- cargo …` from the root; recipes as
  `mise exec -- just <recipe>`. The gate is `fish -c 'just ci'`. Never print or export a token.
  The agents' shell is zsh: hold several arguments in an array, quote a pattern meant for a
  program, and use neither `${(f)…}` nor `( … ) &`.
- **Subagents.** `implementer` (Sonnet) for a task, `reviewer` (Opus) for its review, medium
  effort, the model named in every launch. Tasks 6, 9, 12, 17 and 22 need judgement: launch their
  implementer on Opus. Never Haiku, never Fable.
- **Test groups (rule 17).** An agent runs `mise exec -- just test` and the slow tests its task
  added or changed, by name (`mise exec -- cargo nextest run --locked $F -p <crate> --profile
  slow -E 'test(<name>)'`, with `F` the array of `test_features` in the `justfile`). The whole
  slow group runs once, in Task 27, on the Linux amd64 desktop.
- **Machines.** The host runs `just ci` and everything that needs macOS. Linux arm64 is
  `zganda-linux`, in its own clone `~/zganda`, through a login shell. Linux amd64 is the
  developer's desktop, through its Claude session, which is sent the branch's name and what to
  run, and does not commit.
- **Planted violations** are made in the working tree, run, recorded in the verification log of
  `docs/TESTING.md` (or of `docs/ANALYZER-CONFIG.md` for one a build, a lint or `cargo deny`
  catches), and reverted before the commit. Each is shown once.
- **Current practice (rule 8).** Before a bridge, read the skill `searching-cxx-qt-docs`; before
  QML, `searching-qt-docs` and `searching-kde-docs`; before a crate's API, its source in
  `references/ref-docs/` (`just reference` brings a newly locked crate). Memory is not a source.
- **Trial results** go in `docs/superpowers/research/stage-12/trials.md`, which Task 3 creates:
  what was built, on which machine, the command, and what it showed.
- **Documents** are British English, wrapped at 100 columns (tables excepted), evergreen, brief:
  each states what is, not what changed. A document named in a task's Files is updated in that
  task. The SPEC and this plan are not edited after Task 1, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold a
  comment starts with the SPDX header of `AGENTS.md`. A stand-in's removal is recorded in
  `docs/PLATFORMS.md` or the umbrella, not in a comment.

## Global Constraints

- **One crate is added:** `file-rotate = "0.9.0"` in `zganda-runtime`'s `[dependencies]`.
  `tracing`, `tracing-subscriber` and `jiff` are first used as `docs/DEPENDENCIES.md` decided.
  Three fonts are fetched for tests only. Nothing else is adopted.
- **The crate graph.** `zganda-app` stays pure: no `tracing`, no clock, no Qt. `zganda-runtime`
  names no Qt. Only `zganda-runtime` depends on `file-rotate`; only `zganda-runtime` and
  `zganda-shell` emit `tracing` events; `tracing-subscriber` is the runtime's, the shell's and
  the command line's.
- **QML decides nothing and holds no fact another window or the core needs** (SPEC §2). It works
  out what fits (narrow forms, a drawer being open, the list's current row) and nothing else.
- **A shell object's property has `READ` and `NOTIFY` alone** (or `READ, CONSTANT`), is written
  only by the function that applies changes, through `write_if_differs`. An invokable method
  posts one event and returns. No identifier crosses into QML.
- **Every `match` over an enum of ours is without a wildcard arm.** A CXX shared enum
  (`#[qenum]`) is converted into and never matched on; a value QML hands back that no variant
  has is ignored.
- **A two-state fact of the domain is a two-variant enum,** not a `bool` (`docs/Type-Rules.md`,
  43). A QML property of it may be a `bool`.
- **A violated invariant stops the program** with `expect`, `assert!` or `unreachable!`; every
  other failure is a value: a closed code, never words. The core produces codes; QML holds every
  word, through KI18n with a context, as a whole phrase.
- **Nothing private is logged** (rule 10). A `tracing` field is an identifier, a number or a
  closed enum. No panic is logged. No path is logged or shown but the log folder's own.
- **A string the program did not write** (a mailbox's name, a sender, a subject, a path) is
  shown as plain text and isolated by `Bidi.isolate` in labels, spoken names and titles.
- **Nothing is built that nothing uses.** An item lands with its user. The two stand-ins
  (`EmptyPane` in the reading pane and the details panel) are recorded with stage 23.
- **No test opens the developer's directories.** Every child a test starts gets `HOME`,
  `XDG_DATA_HOME` and `XDG_CONFIG_HOME` in a temporary directory; an in-process test gives the
  runtime a temporary directory.
- **Every test that opens a window is in the slow group** (SPEC D11): under
  `crates/shell/tests/qml/` or `tests/slow/`. The fast group covers the same behaviour through
  the core's table tests, the runtime's tests with a recording shell, and the shell's
  `tests/item_models/` (an application object, no window).
- **Existing Qt Quick tests run under `LANGUAGE=en_US` and `LANG=en_US.UTF-8`,** which the
  runner sets from Task 8 on.
- **Lints that shape the code:** a pattern names every field; a function that can be `const`
  is; no shadowing; `Self` inside an `impl`; one inherent `impl` block for each type;
  `let _: T = …;` for a discarded result; no indexing, no `as`, checked arithmetic.
- **Gate:** `just ci` passes on the host at every commit.

### Bounds fixed here

| Name | Value | Reason |
| --- | --- | --- |
| `ROTATE_BYTES` | 1 MiB | Faults are rare; two files of this size hold months of them and fit an attachment |
| `NOTICES_MOST` | 4 | SPEC §5.3; a fifth replaces the oldest |
| Tree width | 100 to 250 tenths of a grid unit; starts at 150 | The principles' "Widths" |
| List width | 160 to 2,000 tenths; starts at 220 | Smallest from the principles; the largest only bounds the value, the window's width limits it first |
| List height (below) | 80 to 2,000 tenths; starts as "half" | SPEC §5.3 |
| Divider's key step | 10 tenths | SPEC §5.6: one grid unit |
| Text size steps | 80, 90, 100, 110, 125, 150, 175, 200 percent; starts at 100 | SPEC §5.3; the steps browsers use |
| Details fit from | 77 grid units | SPEC §5.3 |
| Narrow thresholds | 66, 50, 26 grid units | The principles |
| Smallest window | 320 by 256 px | The principles |
| Log level | `INFO` and above, both sinks | Nothing finer is emitted yet |

### Names fixed here

| What | Name |
| --- | --- |
| The frame's types | `zganda_app::{ReadingPane::{Beside, Below, Hidden}, TreePane::{Shown, Hidden}, Details::{Automatic, Open, Closed}, Divider::{Tree, List, ListBelow}, Span, Frame, Notice::{LogFolderNotOpened}, Folder::{Log}, TextSize, Zoom::{In, Out, Reset}, SingleKeys::{Off, On}}` |
| A width | `Span`: tenths of a grid unit; `Divider::clamp(self, tenths: u16) -> Span`, `Divider::start(self) -> Option<Span>`, `Span::tenths(self) -> u16` |
| A window's frame | `WindowView.frame: Frame { reading_pane, tree, details, tree_width: Span, list_width: Span, list_height: Option<Span>, notices: Vec<Notice> }` |
| The program's | `ViewModel.text_size: TextSize`, `ViewModel.single_keys: SingleKeys` |
| New events | `Event::{ReadingPanePlaced { window, place }, TreeShown { window, tree }, DetailsSet { window, details }, DividerMoved { window, divider, tenths: u16 }, Zoomed(Zoom), SingleKeysSet(SingleKeys), ReconnectAsked(WindowId), FolderAsked { window: Option<WindowId>, folder }, FolderNotOpened { window: Option<WindowId>, folder }, NoticeDismissed { window, notice }}` |
| New changes | `Change::{TextSize, SingleKeys}`; `WindowChange::{ReadingPane, Tree, Details, TreeWidth, ListWidth, ListHeight, Notices}` |
| The new effect | `Effect::OpenFolder(OpenFolder { window: Option<WindowId>, folder: Folder })` |
| A code's name | `ViewFailure::name`, `RequestFailure::name`, `StartFailure::name`, `Notice::name`: `const fn name(self) -> &'static str`; `ViewFailure::mendable(self) -> bool` |
| Start-up codes | `zganda_app::StartFailure::{Data, AlreadyRunning, TooNew, NotUsable, NoDataDirectory, Thread}`; `zganda_runtime::start_failure(&StartError) -> StartFailure` |
| The log | `zganda_runtime::log::{Log, FileLayer, open(data: &Path) -> Option<Log>, directory(data: &Path) -> PathBuf}`; `Log::layer(&self) -> FileLayer`, `Log::rotate(&self)`; the file `log/zganda.log`, the older `log/zganda.log.1` |
| The store's directories | `zganda_store::create_private_directory(&Path) -> Result<(), StoreError>` |
| The shell's new method | `Shell::open_folder(&mut self, window: Option<WindowId>, folder: Folder, path: &Path)` |
| The shell's sinks | `zganda_shell::log::install(file: Option<FileLayer>)` (module `log.rs`, layer `QtLayer`) |
| The opener | `zganda_shell::open::folder(path: &Path) -> bool` |
| The failure with no core | `ZgandaStartFailure` (`start_failure_object.rs`): `code`, `codeName`, `logFolder`; `openLogFolder()` |
| `ZgandaWindow` gains | Properties `readingPane`, `treeShown`, `details`, `treeWidth`, `listWidth`, `listHeight` (0 is "half"), `notices`, `canReconnect`, `mailboxesCode`, `messagesCode`; methods `placeReadingPane`, `showTree`, `setDetails`, `moveDivider`, `reconnect`, `openLogFolder`, `dismissNotice` |
| `ZgandaRoot` gains | Properties `textSize` (percent), `singleKeys`, `logFolder`, `failureCode`; methods `zoomIn`, `zoomOut`, `resetZoom`, `setSingleKeys`, `requestWindow`, `openLogFolder` |
| The tree model gains | The property `selectedName` |
| The enums QML names | `ZgandaWindow.Beside`, `.Below`, `.Hidden`; `.Automatic`, `.Open`, `.Closed`; `.TreeDivider`, `.ListDivider`, `.ListBelowDivider`; `.LogFolderNotOpened`; `ZgandaRoot.Data`, `.AlreadyRunning`, `.TooNew`, `.NotUsable`, `.NoDataDirectory`, `.Thread` |
| QML files | `Actions.qml`, `Bidi.qml`, `Failures.qml`, `Motion.qml`, `RowMetrics.qml` (singletons); `WindowActions.qml`, `MenuList.qml`, `PlatformMenuBar.qml`, `WindowMenuBar.qml`, `MenuButton.qml`, `Panes.qml`, `PaneDivider.qml`, `MailboxPane.qml`, `MessagePane.qml`, `EmptyPane.qml`, `PaneState.qml`, `NoticeRow.qml`, `SettingsWindow.qml`, `StartFailed.qml`; `ClientWindow.qml`, `StartWindow.qml` and `Main.qml` stay |
| Recipes | `just catalogue`, `just test-fonts`, `just measure-start` |
| Tools | `tools/pseudo.ts`, `tools/fonts.ts`, `tools/measure-start.ts` |

### Codes and words fixed here

The name is what is shown in brackets and logged. Each failure shows a heading, then one phrase
that holds the hint and the code, then its actions.

| Code | Name | Heading | Hint | Actions |
| --- | --- | --- | --- | --- |
| `ViewFailure::Store` | `ListUnreadable` | "This list could not be read." | none | Reconnect |
| `ViewFailure::TooManyViews` | `TooManyViews` | "Too many lists are open." | "Close a window, then reconnect." | Reconnect |
| `ViewFailure::TooManyHeld` | `TooManyHeld` | the same | the same | Reconnect |
| `ViewFailure::TooManyRows` | `TooManyRows` | "This list is too long to show." | "Open another mailbox." | none |
| `ViewFailure::Closed` | `Closing` | "zganda is closing." | none | none |
| `StartFailure::Data`, `RequestFailure::Store` | `DataUnreadable` | "zganda could not read its data." | none | Open Log Folder; Quit |
| `StartFailure::AlreadyRunning` | `AlreadyRunning` | "zganda is already running." | "Switch to the window that is open." | Quit |
| `StartFailure::TooNew` | `DataTooNew` | "This data was written by a newer version of zganda." | "Install that version." | Quit |
| `StartFailure::NotUsable` | `DataNotUsable` | "zganda cannot use the data it found." | none | Open Log Folder; Quit |
| `StartFailure::NoDataDirectory` | `NoDataDirectory` | "zganda found no place to keep its data." | none | Quit |
| `StartFailure::Thread` | `NoThread` | "zganda could not start." | none | Open Log Folder; Quit |
| `Notice::LogFolderNotOpened` | `OpenRefused` | "The log folder could not be opened." | none; the folder's path in a label under the banner | Close |

- With a hint: `KI18n.i18nc("@info a hint, then an error code", "%1 [%2]", hint, name)`.
  Without: `KI18n.i18nc("@info an error code", "[%1]", name)`. The banner:
  `KI18n.i18nc("@info a sentence, then an error code", "%1 [%2]", heading, name)`.
- `mendable` is true for `Store`, `TooManyViews` and `TooManyHeld`.
- Other words: the stand-in "No message is shown"; the loading list "Loading messages"; the
  empty list "No messages"; the start window "Starting" and "No account" as stage 10 has them.
  Regions: "Status", "Mailboxes", "Messages", "Message", "Details". Dividers: "Mailboxes width",
  "Messages width", "Messages height". The narrow menu button: "Menu".
- Announcements, each one phrase with plural forms where a number is in it: a mailbox opened
  ("%1, %2 messages"); a divider moved ("%1 grid units"); Where Am I ("%1, %2, message %3 of
  %4"); a failure and a notice, their heading, assertively.

### What is logged

One line for each event: `<RFC 3339 time, UTC, milliseconds> <LEVEL> <target> <message>
<key>=<value>…`. A `&'static str` is written bare, everything else by `Debug`.

| Message | Level | Fields | Where |
| --- | --- | --- | --- |
| `started` | info | `version` | the shell, once the store is open |
| `stopped` | info | none | the shell, after the runtime stopped |
| `start failed` | error | `code`; `class`, `sqlite` for a database fault; `found`, `known` for a version | the shell, at the `StartError` |
| `view not opened` | warn | `code`, `view` | `router::open` |
| `view failed` | warn | `code`, `view`; `class`, `sqlite` for a database fault | `Watched::ended` |
| `request failed` | warn | `code`; `class`, `sqlite` | `lookup::answer` |
| `effect failed` | warn | `code`, `folder` | the shell's opener |
| `row unreadable` | warn | `view` | the shell's message list, once for each view it is attached to |
| `first frame`, `rows shown` | info | none | the shell, once each in a run |

## Review Focus

1. **The user's shortcut file is rubbish, unreadable or read-only.** The program starts with the
   default keys, the editor opens, and a save that fails changes nothing and stops nothing.
   Pinned in Task 18.
2. **The log cannot be written.** The data directory is read-only, `log` is a file, or the disk
   is full: the program starts as it would, writes no file, and Open Log Folder then shows its
   notice. A second instance shows "already running" and does not swap the first one's files.
   Pinned in Tasks 6 and 8.
3. **Frame events for what is gone, or faster than the shell.** A divider moved, a pane placed or
   a notice dismissed in a window the core has closed changes nothing; a hundred divider moves
   in one turn end on the last; a width outside its bounds is held to them. Pinned in Tasks 9
   and 11.
4. **The window crosses a narrow threshold with a drawer open, or the text size doubles in a
   window of 320 px.** No pane overlaps another, the drawer closes, focus is on an item that is
   shown, and the core's choices are as they were. Pinned in Task 13.
5. **A mailbox's name is hostile or long.** Markup, bidi controls, a line break or two hundred
   characters, in the tree, the title, the announcement and the macOS Window menu: it is shown
   plain and isolated, cut with its full text in a tooltip, and breaks no layout. Pinned in
   Tasks 15 and 23.

---

### Task 1: Commit this plan

**Files:**
- Create: `docs/superpowers/plans/2027-01-02-stage-12-application-shell.md` (this file)

- [x] **Step 1:** `git add` the file by name and commit it as `docs: plan the application shell
  stage`, signed, with the two trailers.

---

### Task 2: The new variants, on macOS and Windows (trial)

The first trial of SPEC §18, its macOS half: the variants with KItemModels,
`kirigami-app-components` and KI18n's loader of Qt's translations, under the whole gate.

**Files:**
- Modify: `platform.toml` (the digests the platform session sent for its release that loads
  Qt's translations)
- Modify: `crates/shell/probe/CMakeLists.txt`, `crates/shell/probe/imports/imports.qml`
- Modify: `crates/shell/build.rs`, `crates/shell/src/lib.rs`, `crates/shell/src/kde.rs`
- Modify: `crates/shell/tests/slow.rs`, `crates/shell/tests/qml/tst_platform.qml`
- Modify: `docs/DEPENDENCIES.md`, `docs/PLATFORMS.md`, `docs/REGISTER.md`,
  `docs/superpowers/research/stage-12/trials.md`

**Interfaces:**
- Produces: `StartupPaths` gains `locale_paths: Vec<PathBuf>`, the directories of Qt's and KDE's
  catalogues; `StartupPaths::compiled_in()` fills it from the build.

- [ ] **Step 1:** If the platform session has not sent the digests, stop and ask the developer
  whether to wait. Read `docs/CONSUMING.md` of `../zganda-platform` at that release for what a
  consumer adds: the three packages, the catalogues, and the `qt.conf` a macOS program needs for
  now.
- [ ] **Step 2: Write the failing test** in `tst_platform.qml`:
  `test_persian_lays_out_right_to_left` (under `LANGUAGE=fa`,
  `Qt.application.layoutDirection === Qt.RightToLeft`, with nothing forcing it).
- [ ] **Step 3:** Run it and Task 3's `test_the_libraries_import` by name on the host; expect
  FAIL (left-to-right; module not found).
- [ ] **Step 4: Implement.** Move the pins and run `mise exec -- just platform` and `just
  platform release`. The probe gains `find_package` of `KF6ItemModels`,
  `KF6KirigamiAppComponents` and `KF6CoreAddons`; `imports.qml` gains the four imports, so the
  scanner links their plugins. The build gives the program the catalogue directories as it gives
  the QML directories, and the program hands them to Qt and KI18n as CONSUMING.md says, by
  declarations in `kde.rs`.
- [ ] **Step 5:** Run both tests; expect PASS. On macOS also under the release variant
  (`ZGANDA_TEST_QML_RELEASE`).
- [ ] **Step 6: What ran on Linux alone.** On the host: Task 4's Steps 1, 3 and 4 again, with
  `compiled_function_count` above zero for the file that binds a library action, and the
  right-to-left tests of Task 12. Record what differs from Linux.
- [ ] **Step 7: The register (rule 23).** Read every entry of `docs/REGISTER.md` that names a
  version of Qt, a KDE library or Kirigami against the new variants' versions, and test again
  what each says. Correct `docs/DEPENDENCIES.md` on what the variants carry.
- [ ] **Step 8: The whole gate.** `fish -c 'just ci'`. Ask for the Windows workflow
  (`gh workflow run`) and read its result. Record both in `trials.md`.
- [ ] **Step 9:** Commit: `platform: move to the variants with the action library`.

---

### Task 3: The library's build step on Linux (trial)

The first trial's Linux half. KDE's Flatpak SDK does not carry `kirigami-app-components`.

**Files:**
- Modify: `platform.toml` (a table `[app-components]`: `url`, `commit`, `sha256`)
- Modify: `tools/sdk.ts`, `tools/sdk-pins.ts`, and their tests beside them
- Modify: `crates/shell/build.rs`, `crates/shell/src/lib.rs`, `justfile` (`lint`'s second
  `-I`), `.github/workflows/ci.yml` (the cache key), `renovate.json` if it names the table
- Create: `crates/shell/tests/qml/tst_platform.qml`,
  `docs/superpowers/research/stage-12/trials.md`
- Modify: `docs/PLATFORMS.md`, `docs/ANALYZER-CONFIG.md`

**Interfaces:**
- Produces: `bun tools/sdk.ts fetch` builds the library inside the SDK, shared, with
  `-DBUILD_TESTING=OFF -DCMAKE_INSTALL_LIBDIR=lib`, into `build/platform/app-components/`, from
  the archive checked by its hash, and writes a stamp of the library's commit and the SDK's
  commit; `check` refuses a missing or stale stamp. On Linux `StartupPaths::compiled_in()` adds
  `<prefix>/lib/qml`, from `ZGANDA_SHELL_APP_COMPONENTS_QML`.

- [x] **Step 1: Write the failing tests** of the tool (Bun's runner, beside `tools/sdk.ts`): the
  table is read whole or refused with the key named; a stamp of another commit is stale. In
  `tst_platform.qml`: `test_the_libraries_import` (a component created from a string that
  imports `org.kde.kitemmodels`, `org.kde.kirigami.actioncollection`,
  `org.kde.kirigami.settings` and `Qt.labs.platform` has no error). It passes on macOS from
  Task 2 on.
- [x] **Step 2:** Run them; expect FAIL.
- [x] **Step 3: Implement,** downloading the archive into a new empty directory under `build/`.
- [x] **Step 4:** In `~/zganda` on `zganda-linux`: `just platform`, then `just in-platform ci`.
  `test_the_libraries_import` passes there.
- [x] **Step 5: The plant.** Change the stamp's commit by hand; `just build` must stop naming
  `just platform`. Record it; restore.
- [x] **Step 6:** Ask the amd64 desktop's session to run `just platform` and `just in-platform
  ci` on the branch. Record both machines in `trials.md`.
- [x] **Step 7:** Commit: `tools: build the action library inside the Linux SDK`.

---

### Task 4: Trials that leave no code

The other five trials of SPEC §18, and two facts the research read and did not run. Each is a
throwaway QML file under `target/trials/`, run with `zganda-test-qml` or `just shot`; nothing is
committed but `trials.md`. Steps 1, 3 and 4 use the action library, so they run on
`zganda-linux`, and Task 2 repeats them on the host; the others run on the host now.

**Files:**
- Modify: `docs/superpowers/research/stage-12/trials.md`

- [x] **Step 1: An action bound in two windows.** One `ActionCollection` in a singleton, one
  `Kirigami.Action` bound to it in each of two windows with its own `enabled`. Expected:
  `qmllint --max-warnings 0` passes with the gate's import paths; triggering one window's
  instance runs that window's handler only. Read `compiled_function_count` for the file: if
  no function compiles on Linux, record the figure and ask the developer whether the test that
  counts them names the files it holds to a count (SPEC §11). If `qmllint` cannot resolve the
  attached properties, report the warning and the narrowest setting.
- [x] **Step 2: A platform menu entry, on macOS, in a real window** (no `QT_QPA_PLATFORM`). A
  `Qt.labs.platform` `MenuBar` declared once at the program's level, its items' `shortcut`s
  set, beside window actions with the same keys. Expected: one key press runs the handler once;
  the bar serves two windows and stays when both are closed; Quit and About sit in the
  application menu by their `role`, and "Configure Keyboard Shortcuts…" stays where it is
  declared. Keys are sent through System Events; without that permission, ask the developer to
  press them. Decide from the result who owns a key where a platform bar exists: the menu item
  (expected), with the window's instances keeping no `Shortcut` there. If a key fires twice
  whatever is tried, macOS keeps Controls' native bar and the question returns to the developer
  (SPEC §9.4, 8).
- [x] **Step 3: A single key that is off.** The library has no switch. Try, in order: the
  instance's alternate `Shortcut` disabled while single keys are off and its sequence is a bare
  key; else the `ActionData`'s `defaultAlternateShortcut` bound before the collection is
  complete. Expected: J does nothing while off, acts while on, still shows in the editor and
  can be changed there. If neither works, ask the developer: a second `Shortcut` of ours is
  against the principles.
- [x] **Step 4: Saving in the editor as a page of our window.** A `SettingsView` in a non-modal
  `Kirigami.ApplicationWindow` with the library's shortcuts module, bare letters allowed.
  Expected by the research: Save stores the keys and then raises a TypeError for
  `closeDialog`. Confirm, then show that a module of ours whose page is the library's
  `ShortcutsEditor` with a `closeDialog` function saves without a warning. Drive the editor by
  keyboard alone and record what cannot be reached (the first use owes that look).
- [x] **Step 5: The application's font changed while a window is open.** Set the font to twice
  its size through `QGuiApplication::setFont`. Expected: `Kirigami.Units.gridUnit` doubles, and
  a label, a toolbar and a list row follow without a restart. If a Kirigami size does not
  follow, record which; the fallback is to apply the size to new windows only and ask.
- [x] **Step 6: `SplitView`.** Four panes with the principles' widths, the third filling.
  Record: the order in which panes give up width when the window narrows; whether closing the
  fourth returns the others' widths; where a focusable `handle` falls in the Tab order; what a
  handle with `Accessible.role: Accessible.Separator` gives the accessible tree.
- [x] **Step 7: The messages binding.** A Rust layer that calls `cxx-qt-lib`'s
  `qt_message_output` builds at the pinned revision, and a forwarded warning is seen by
  `ignoreWarning` in a Qt Quick test.
- [x] **Step 8:** Write each result in `trials.md`. Where a result changes a later task, say so
  there and in the ledger. Commit: `docs: record the application shell's trials`.

---

### Task 5: Every code has a name

**Files:**
- Modify: `crates/app/src/failure.rs`, `crates/app/src/lib.rs`
- Modify: `crates/runtime/src/failure.rs`, `crates/runtime/src/lib.rs`
- Modify: `docs/Error_Handling.md`

**Interfaces:**
- Produces: `StartFailure`, `Notice`, the four `name` functions, `ViewFailure::mendable`, and
  `zganda_runtime::start_failure(error: &StartError) -> StartFailure`, exhaustive over
  `StartError` and `StoreError`: `AlreadyOpen` gives `AlreadyRunning`; `TooNew` gives `TooNew`;
  `NotOurs`, `OtherLayout` and `TooOld` give `NotUsable`; `NoDataDirectory` and `Thread` their
  own; every other store error gives `Data`.

- [x] **Step 1: Write the failing tests.** In the core: `each_code_has_the_name_fixed_for_it`
  (a table of every variant of the four enums against the names of "Codes and words fixed
  here"), `no_two_codes_share_a_name`, `a_name_is_ascii_without_spaces`,
  `only_a_fault_asking_again_can_mend_is_mendable`. In the runtime:
  `each_start_error_has_its_code`, a table with one row for each `StoreError` variant.
- [x] **Step 2:** Run `mise exec -- cargo nextest run --locked -p zganda-app -p zganda-runtime
  failure`; expect a build failure.
- [x] **Step 3: Implement.** Each `name` is a `match` with the string written out, so that
  renaming a variant changes no name.
- [x] **Step 4:** Run; expect PASS. `docs/Error_Handling.md` gains one sentence on a code's name.
- [x] **Step 5:** Commit: `app: give every failure code a stable name`.

---

### Task 6: The log file, and what the runtime logs

**Files:**
- Modify: `crates/runtime/Cargo.toml` (`file-rotate = "0.9.0"`; `tracing = { version =
  "0.1.45", default-features = false, features = ["std"] }`; `tracing-subscriber = { version =
  "0.3.24", default-features = false, features = ["registry", "std"] }`; `jiff = { version =
  "1.1.0", default-features = false, features = ["std"] }`), `Cargo.lock`
- Create: `crates/runtime/src/log.rs`; Modify: `crates/runtime/src/lib.rs` (`pub mod log;`)
- Modify: `crates/runtime/src/router.rs`, `crates/runtime/src/lookup.rs`
- Modify: `crates/store/src/file.rs`, `crates/store/src/lib.rs`
- Create: `crates/runtime/tests/integration/log.rs`; Modify: `tests/integration.rs`
- Modify: `deny.toml`, the pure crates' `clippy.toml` (the nine `jiff` entries), `REUSE.toml`
  and `LICENSES/` as the new crates need
- Modify: `docs/DEPENDENCIES.md`, `docs/Diagnostics.md`, `docs/ANALYZER-CONFIG.md`,
  `docs/TESTING.md`

**Interfaces:**
- Consumes: Task 5's names.
- Produces: `zganda_store::create_private_directory`; `zganda_runtime::log` as "Names fixed
  here". `log::open` makes the data directory and `log` in it by the store's function, opens
  `zganda.log` for appending, created readable by the user only, and returns `None` when any of
  that fails. Until `Log::rotate` is called it only appends; after, `file-rotate` swaps the two
  files when the current one passes `ROTATE_BYTES`. `FileLayer` writes each event of `INFO` or
  above as one line, whole, with a blocking write.

- [x] **Step 1: Read first:** `file-rotate`'s constructor, suffix schemes and content limits,
  and how it takes the mode; `tracing-subscriber`'s `Layer::on_event` and `field::Visit`;
  `jiff::Timestamp`'s `Display`. All under `references/ref-docs/` after `just reference`.
- [x] **Step 2: Write the failing tests** in `log.rs` of the integration tests. Each installs
  its layer as the process's subscriber; nextest runs each test in a process of its own.
  - `a_line_holds_time_level_target_message_and_fields`: one `warn!` with `code`, `view`; the
    file's one line matches the format of "What is logged".
  - `a_private_value_prints_as_private`: a field `?Private::new("the secret")`; the file holds
    `<private>` and not `the secret`.
  - `both_files_are_the_users_alone` (Unix): modes `0o600` for `zganda.log` after creation and
    for both files after a rotation, `0o700` for `log`.
  - `the_two_files_never_pass_twice_the_bound`: with a bound of 1 KiB given to a test
    constructor, ten thousand lines leave two files and at most 2 KiB plus one line.
  - `nothing_rotates_before_the_word`: without `rotate`, the same lines leave one file.
  - `a_directory_that_cannot_be_made_gives_no_log_data`: the data directory's place is a
    file, the data directory is read-only, or `log` in it is a file; `open` is `None` and
    nothing panics.
  - `a_failed_view_is_logged_once_with_its_code`: a runtime on a real store whose view is made
    to fail by the testing hooks; a recording layer sees one `view failed` with
    `code="ListUnreadable"`, the view's number, and `class` and `sqlite` for a database fault.
  - `a_refused_opening_and_a_failed_request_are_logged`: the same for `view not opened` and
    `request failed`.
- [x] **Step 3:** Run them; expect a build failure.
- [x] **Step 4: Implement.** The log calls go at the three callers; the mapping functions of
  `failure.rs` stay pure. `deny.toml`: `tracing` may be depended on by `zganda-runtime`,
  `zganda-shell`, `tracing-subscriber` and the four `shuttle` crates; `tracing-subscriber` by
  `zganda-runtime`, `zganda-shell` and `zganda-cli`; `file-rotate` by `zganda-runtime`. The pure
  crates' `clippy.toml` gain `jiff`'s nine clock entries, which now name real paths.
- [x] **Step 5:** Run; expect PASS. `grep -c` the lock for a second version of any crate
  `file-rotate` brought; report a duplicate (SPEC §11).
- [x] **Step 6: The plants,** each recorded and reverted: the domain logs with `info!` and
  opens a span; the backend contract does the same; `zganda-domain` depends on `tracing`;
  `zganda-models` depends on `tracing-subscriber`; `zganda-cli` depends on `file-rotate`; a
  pure crate calls `Timestamp::now` and `in_tz`; the log file opened without its mode (the mode
  test fails).
- [x] **Step 7:** The records: `file-rotate`'s row and what lost to it; the versions of the two
  `tracing` crates; `jiff`'s first use of `std`; `Diagnostics.md`'s two sinks and what the file
  holds.
- [x] **Step 8:** Commit: `runtime: write the program's events to a bounded log file`.

---

### Task 7: The shell's sinks and the order of starting

**Files:**
- Create: `crates/shell/src/log.rs`; Modify: `crates/shell/src/lib.rs`,
  `crates/shell/Cargo.toml` (`tracing`, `tracing-subscriber`, as the runtime has them)
- Modify: `crates/shell/src/model/message_list.rs` (the row that could not be read)
- Modify: `crates/shell/src/testing/session.rs`, `crates/shell/tests/qml/tst_window.qml`
- Create: `crates/shell/tests/item_models/log.rs`
- Modify: `docs/PLATFORMS.md` (where the log is)

**Interfaces:**
- Consumes: `zganda_runtime::log`; Task 4's Step 7.
- Produces: `log::install(file: Option<FileLayer>)`, which sets the process's subscriber: a
  registry with `QtLayer`, which hands each event of `INFO` or above to Qt's message output in
  the category `zganda` (info as Qt's info, warn as a warning, error as critical), and the file
  layer when there is one. `run` starts in this order: the data directory's path; `log::open`;
  `install`; the store and the runtime; `Log::rotate` and `started` once the runtime is up;
  `stopped` after it stopped.

- [x] **Step 1: Write the failing tests** in `item_models/log.rs`: `a_warning_reaches_qts_output`
  (a message handler recorded through Qt Test's `ignoreMessage` or the existing spy sees
  `view failed code=ListUnreadable`); `a_row_that_cannot_be_read_is_logged_once_for_its_view`
  (two damaged rows in one view give one `row unreadable`; the next view gives another).
- [x] **Step 2:** Run them; expect a build failure.
- [x] **Step 3: Implement.** The test programs call `install(None)`, so a fault a test plants
  is a Qt warning that `failOnWarning` sees.
- [x] **Step 4:** In `tst_window.qml`, the tests that plant a fault name the warning they
  expect with `ignoreWarning(/code=…/)`: a test then fails when the log does not hold the code.
- [x] **Step 5:** Run the two fast tests and the changed QML tests by name; expect PASS.
- [x] **Step 6:** Commit: `shell: send the program's events to Qt's output and the log file`.

---

### Task 8: A start-up failure is a window with a code

**Files:**
- Create: `crates/shell/src/start_failure_object.rs`, `crates/shell/src/objects/start_failure.rs`,
  `crates/shell/src/open.rs`, `crates/shell/qml/StartFailed.qml`, `crates/shell/qml/Failures.qml`,
  `crates/shell/qml/Bidi.qml`
- Modify: `crates/shell/qml/StartWindow.qml`, `crates/shell/qml/Main.qml`,
  `crates/shell/src/lib.rs`, `crates/shell/src/objects.rs`, `crates/shell/src/kde.rs`,
  `crates/shell/src/root_object.rs`, `crates/shell/src/objects/apply.rs`, `crates/shell/build.rs`
- Modify: `crates/shell/tests/slow.rs`; Create: `crates/shell/tests/qml/tst_start.qml`
- Modify: `crates/shell/src/test_session.rs`, `crates/shell/src/testing/session.rs`
- Modify: `ARCHITECTURE.md` (§13 Rust side, §16), `docs/THREAT-MODEL.md`, `docs/PLATFORMS.md`

**Interfaces:**
- Consumes: `start_failure`, the names, the log.
- Produces: `open::folder`, over `QDesktopServices::openUrl` on a local file's URL, declared in
  `kde.rs`; `ZgandaStartFailure`, created by QML and taking the failure Rust left for it as the
  root takes its session; `ZgandaRoot.failureCode`, the same enum for a core whose start-up
  request failed; `Failures.heading(name)`, `Failures.hint(name)` and `Failures.shown(name)`,
  the words of "Codes and words fixed here"; `Bidi.isolate(text)`, which wraps a string in
  U+2068 and U+2069. `StartWindow` takes `starting`, `noAccount` or a failure's `code` and
  `codeName`, and emits `openLogFolderRequested` and `quitRequested`. Every child of
  `tests/slow.rs` runs with `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` in a directory made
  for that child, and with `LANGUAGE=en_US`, `LANG=en_US.UTF-8` unless the table of
  environments, which `slow.rs` gains, names another for a QML function.

- [x] **Step 1: Write the failing tests.**
  - `tst_start.qml`, through a new `TestSession.startFailed(code)` that leaves a failure as
    `run` does: `test_each_start_failure_shows_words_code_and_actions_data` (six rows: the
    heading, the bracketed name, and which of Open Log Folder and Quit show);
    `test_focus_starts_on_the_first_action`; `test_starting_shows_progress` (a busy indicator
    named "Starting"); `test_a_failed_request_shows_the_same_window` (a core whose request
    failed shows `DataUnreadable`);
    `test_open_log_folder_opens_the_folder_and_does_nothing_else` (a recording opener
    is asked once, for the log's folder; LG-06).
  - `slow.rs`, replacing `stops_when_the_store_cannot_be_opened`:
    `shows_a_window_when_the_store_cannot_be_opened` (the data directory holds a file that is
    not a store; after two seconds the program still runs, standard error holds no line of
    ours but the logged one, and `log/zganda.log` holds `start failed code=DataNotUsable`);
    `a_second_instance_says_so_and_leaves_the_log` (with one program running, a second logs
    `code=AlreadyRunning`, and the first's two files are the same files after).
- [x] **Step 2:** Run them by name; expect FAIL.
- [x] **Step 3: Implement.** When the runtime cannot start, `run` loads `StartFailed.qml`
  alone: no root object, no model, no main window. Its File menu holds Quit and its Help menu
  Open Log Folder; both are the plain menus this window has until Task 17. Open Log Folder
  shows only where the log's folder exists. A wrong style still ends the program with its line.
- [x] **Step 4:** Run; expect PASS.
- [x] **Step 5: The plant.** Show a failure without its name in `StartWindow`; the data test
  fails. Record; revert.
- [x] **Step 6: The removal.** `rg 'report\(&error' crates/shell/src` finds no line printed for
  a start-up failure that has a window.
- [x] **Step 7:** `ARCHITECTURE.md` §13 and §16 as SPEC §7 says; the threat model's rows LG-05
  and LI-06. `fish -c 'just ci'`.
- [x] **Step 8:** Commit: `shell: show a start-up failure as a window with its code`.
- [x] **Step 9: The first pull request.** Push the branch, raise it, and land it on green.

---

### Task 9: The frame's state in the core

**Files:**
- Create: `crates/app/src/frame.rs`
- Modify: `crates/app/src/lib.rs`, `event.rs`, `effect.rs`, `operation.rs`, `model.rs`,
  `view_model.rs`, `client.rs`, `crates/app/src/tests/table.rs`, `tests/models.rs`,
  `tests/support.rs`, `crates/app/tests/ui/` where a case names the changed types
- Modify: `docs/TESTING.md` ("The core")

**Interfaces:**
- Consumes: `Notice`, `ViewFailure::mendable`.
- Produces: everything under "The frame's types" to "The new effect" in "Names fixed here".
  `Frame::default()` is: beside, shown, automatic, the two starting widths, no height, no
  notice. `TextSize::larger` and `smaller` stop at the ends; `TextSize::percent(self) -> u16`.

- [ ] **Step 1: Write the failing table tests,** one for each row:

  | Event | In | Expect |
  | --- | --- | --- |
  | `ReadingPanePlaced` | a window | its `frame.reading_pane` is the place; no effect; the other window unchanged |
  | `TreeShown`, `DetailsSet` | a window | the field is the value given |
  | `DividerMoved` | `Tree`, 90 | `tree_width` is 100 tenths: held to the smallest |
  | `DividerMoved` | `List`, 300 | `list_width` is 300 |
  | `DividerMoved` | `ListBelow`, 120 | `list_height` is `Some` of 120 |
  | any of the five above | a window that is gone | nothing changes, no effect |
  | `Zoomed(In)` eight times | any | the text size stops at 200; `Out` stops at 80; `Reset` gives 100 |
  | `SingleKeysSet(On)` | any | `single_keys` is on; off at start |
  | `WindowRequested` | after the first window was changed | the new window has `Frame::default()` |
  | `ReconnectAsked` | a window whose messages failed with `Store` | `CloseView` of the old view, `OpenView` of a new one, the failure gone |
  | `ReconnectAsked` | both panes failed, one with `TooManyRows` | only the mendable one opens again |
  | `ReconnectAsked` | no pane failed, or the window gone | nothing |
  | `FolderAsked` | `Some` window, or `None` | one `Effect::OpenFolder` with the same window and `Folder::Log` |
  | `FolderNotOpened` | a window | `LogFolderNotOpened` joins its notices once; a second changes nothing |
  | `FolderNotOpened` | `None`, or a window that is gone | nothing |
  | `NoticeDismissed` | a window that shows it | the notice leaves; dismissing again changes nothing |
  | a fifth notice | a window with four | not reachable with one kind: the bound is shown by a unit test of the function that adds |

- [ ] **Step 2:** Extend the comparison's laws in `view_model.rs`: the generators make every
  new field, and `apply` takes every new change. Add to `changes_come_in_declared_and_key_order`
  the new changes' places.
- [ ] **Step 3:** Run `mise exec -- cargo nextest run --locked -p zganda-app`; expect a build
  failure.
- [ ] **Step 4: Implement.** One function for each event in `client.rs`, as stage 10's are; the
  window is looked up first, and a missing one gives `Command::none()`.
- [ ] **Step 5:** Run the crate's fast tests and its slow ones by name (`models`, `props`);
  expect PASS.
- [ ] **Step 6:** Commit: `app: hold the window frame's state in the model`.

---

### Task 10: The runtime routes the open effect

**Files:**
- Modify: `crates/runtime/src/shell.rs`, `router.rs`, `session.rs`, `core_thread.rs`,
  `crates/runtime/src/tests/stand_in.rs`
- Modify: `crates/runtime/tests/integration/recorder.rs`, `whole_core.rs`, `props.rs`
- Modify: `crates/cli/src/` (the command line's `Shell`, which opens nothing and sends the
  refusal)
- Modify: `crates/shell/src/objects/session.rs`, `objects/root.rs`;
  `crates/shell/tests/item_models/objects_shell.rs`
- Modify: `docs/TESTING.md` ("The runtime")

**Interfaces:**
- Consumes: `Effect::OpenFolder`.
- Produces: `Shell::open_folder` as "Names fixed here", called on the core's thread with the
  log's directory, returning without waiting. A shell that cannot open the folder sends
  `Event::FolderNotOpened` through its handle. The Qt shell sends `ToGui::OpenFolder` to the
  GUI thread, whose drain calls `open::folder`; a refusal logs `effect failed` and sends the
  event. A refusing opener sits behind the testing feature.

- [ ] **Step 1: Write the failing tests.** With the recording shell:
  `the_open_effect_reaches_the_shell_with_the_log_folder` (the path is `log` under the data
  directory); `a_refusal_becomes_a_notice_in_the_window_that_asked` (the shell answers with
  `FolderNotOpened`; the next changes hold `WindowChange::Notices`);
  `asking_again_opens_a_failed_view_again` (on a real store: a view is made to fail,
  `ReconnectAsked` follows, and rows arrive through the new view's outlet). The property over
  random events gains the new events. In the shell's `objects_shell.rs`:
  `a_refused_folder_sends_the_event_and_logs_one_line`, and
  `an_opened_folder_sends_nothing`.
- [ ] **Step 2:** Run them; expect a build failure.
- [ ] **Step 3: Implement.** `route`'s `match` gains its arm; `Services` gains the folder's path.
- [ ] **Step 4:** Run the runtime's and the shell's fast tests; expect PASS.
- [ ] **Step 5:** Commit: `runtime: hand the request to open a folder to the shell`.

---

### Task 11: The shell objects carry the frame

**Files:**
- Modify: `crates/shell/src/window_object.rs`, `root_object.rs`, `objects/window.rs`,
  `objects/root.rs`, `objects/apply.rs`
- Modify: `crates/shell/src/mailbox_tree_model.rs`, `model/mailbox_tree.rs` (`selectedName`)
- Modify: `crates/shell/tests/item_models/objects.rs`, `objects_shell.rs`, `mailbox_tree.rs`
- Modify: `docs/ANALYZER-CONFIG.md` if a bridge's generated code needs a listed style lint

**Interfaces:**
- Consumes: Tasks 9 and 10; Task 4's Step 5.
- Produces: the properties and methods of "`ZgandaWindow` gains", "`ZgandaRoot` gains" and the
  tree's `selectedName` in "Names fixed here". Widths cross as `int` tenths; `notices` as a list
  of the enum's values; `mailboxesCode` and `messagesCode` as the failure's name, empty when
  none. `moveDivider` takes a width of any size and holds it to `u16` before it posts. The root
  applies `Change::TextSize` by setting the application's font to the start-up font scaled by
  the percentage.

- [ ] **Step 1: Write the failing tests** in `item_models/`: each new change written once and
  signalled once, an equal value signalling nothing; each method posting its one event (read
  from a recording runtime handle or the view model that follows);
  `a_hundred_divider_moves_in_one_turn_end_on_the_last`; `a_width_beyond_an_int_is_held`;
  `a_refused_folder_becomes_a_notice_of_its_window`;
  `the_selected_name_follows_the_selection_and_a_rename`;
  `the_font_follows_the_text_size`.
- [ ] **Step 2:** Run them; expect a build failure.
- [ ] **Step 3: Implement.** Bridges hold declarations only; a method takes a `#[qenum]` value
  where CXX-Qt passes one, else an `int` converted by an exhaustive function.
- [ ] **Step 4:** Run the shell's fast tests; expect PASS.
- [ ] **Step 5:** Commit: `shell: give QML the frame's state and its methods`.

---

### Task 12: Four panes and two dividers

**Files:**
- Create: `crates/shell/qml/Panes.qml`, `PaneDivider.qml`, `MailboxPane.qml`,
  `MessagePane.qml`, `EmptyPane.qml`, `Motion.qml`
- Modify: `crates/shell/qml/ClientWindow.qml`, `crates/shell/build.rs` (the QML files; a
  singleton is marked so)
- Create: `crates/shell/tests/qml/tst_frame.qml`; Modify: `tests/qml/tst_window.qml`,
  `tst_lists.qml`, `tst_million.qml` where they name the old layout
- Modify: `docs/REGISTER.md` (the separator's value), `docs/STANDARDS.md` (the window splitter)

**Interfaces:**
- Consumes: Task 11's properties; Task 4's Step 6.
- Produces: `Panes`, one `SplitView` of the tree, the list, the reading pane (which fills) and
  the details panel, with `objectName`s `mailboxPane`, `messagePane`, `readingPane`,
  `detailsPanel`, `treeDivider`, `listDivider`; the list and the reading pane sit in an inner
  vertical `SplitView` when the place is below. A pane's preferred width is the core's tenths
  times the grid unit. `PaneDivider` takes focus by Tab, has the role of a separator and the
  name of its pane, moves by the arrows, Home and End, and posts `moveDivider` when a drag or a
  key ends. `Motion.duration(ms)` is 0 when the system asks for less motion.

- [ ] **Step 1: Write the failing tests** in `tst_frame.qml`, over a `TestSession` of three
  mailboxes and forty messages, with keys only unless a drag is named:
  - `test_the_panes_start_at_the_principles_widths` (15 and 22 grid units, the reading pane the
    rest);
  - `test_an_arrow_moves_the_focused_divider_one_grid_unit_data` (Right and Left; Home and End
    reach 10 and 25 units; the core's width follows when the key is released);
  - `test_a_drag_posts_one_width_when_it_ends`;
  - `test_the_reading_pane_goes_below_and_hides_data` (the three places; below, the list's
    height starts at half and each of the two keeps 8 units);
  - `test_hiding_the_tree_gives_its_width_to_the_others_and_back`;
  - `test_the_details_panel_opens_as_a_column_and_the_list_gives_way_first`;
  - `test_a_right_to_left_window_has_its_panes_in_reverse_order` (under `LANGUAGE=fa`: the
    tree's `x` is the greatest; Left and Right swap on a divider), run on `zganda-linux`
    until Task 2;
  - `test_a_divider_is_a_named_separator`;
  - `test_the_stand_ins_say_no_message_is_shown`.
- [ ] **Step 2:** Run them by name; expect FAIL.
- [ ] **Step 3: Implement.** The fixed width and `Kirigami.Separator` of the old row go. Stage
  10's tests keep their `objectName`s (`mailboxView`, `messageView`, `panes`).
- [ ] **Step 4:** Run `tst_frame`, `tst_window` and `tst_lists` by name; expect PASS.
- [ ] **Step 5: The removal.** `rg 'gridUnit \* 14|Kirigami.Separator' crates/shell/qml` finds
  nothing.
- [ ] **Step 6:** The register's entry on the separator's value, read on the build (the tree of
  Step 1's last-but-one test). Commit: `shell: lay the window out as four panes with movable
  dividers`.

---

### Task 13: Narrow forms

**Files:**
- Modify: `crates/shell/qml/Panes.qml`, `ClientWindow.qml`
- Modify: `crates/shell/tests/qml/tst_frame.qml`

**Interfaces:**
- Consumes: Task 12.
- Produces: `ClientWindow.widthUnits`, the window's width in grid units, from which `Panes`
  works out: below 66 the details panel is a drawer over the reading pane; below 50 the reading
  pane leaves; below 26 the tree leaves and is a drawer over the list; `Details.Automatic`
  shows the column from 77. The window's `minimumWidth` and `minimumHeight` are 320 and 256.
  `Panes.toggleTree()`, `Panes.toggleDetails()`: where the pane is a column they post the
  core's event, where it can only be a drawer they open or close the drawer and post nothing.
  `Panes.treeOnScreen` and `detailsOnScreen` say whether each is shown now.

- [ ] **Step 1: Write the failing tests,** each resizing the window by its width:
  `test_what_leaves_at_each_width_data` (rows at 80, 70, 60, 40 and 20 grid units against what
  is a column, a drawer or gone); `test_automatic_details_show_from_77_units`;
  `test_the_tree_drawer_opens_takes_focus_and_closes_on_a_choice` (Enter on a mailbox closes it
  and focus goes to the list; Escape closes it);
  `test_a_drawer_closes_when_the_window_widens_and_the_core_kept_its_choice`;
  `test_a_drawer_never_opens_by_itself`;
  `test_below_without_room_for_both_heights_hides_the_reading_pane`;
  `test_twice_the_text_size_at_320_px_loses_nothing` (no pane overlaps another, focus is on a
  visible item);
  `test_the_window_is_never_smaller_than_320_by_256`.
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.** The drawers are Kirigami's overlay drawer, created when first
  opened.
- [ ] **Step 4:** Run `tst_frame` by name; expect PASS.
- [ ] **Step 5:** Commit: `shell: fold the panes into drawers as the window narrows`.

---

### Task 14: Pane states and notices

**Files:**
- Create: `crates/shell/qml/PaneState.qml`, `NoticeRow.qml`
- Modify: `crates/shell/qml/ClientWindow.qml`, `MailboxPane.qml`, `MessagePane.qml`,
  `Failures.qml`, `MailboxDelegate.qml`, `MessageDelegate.qml`
- Modify: `crates/shell/tests/qml/tst_frame.qml`, `tst_window.qml`

**Interfaces:**
- Consumes: `mailboxesCode`, `messagesCode`, `notices`, `canReconnect`, `logFolder`,
  `Failures`.
- Produces: `PaneState`, a `Kirigami.PlaceholderMessage` or loading placeholder with
  `objectName` `paneState`, showing empty (icon `mail-folder-inbox`, "No messages"), loading
  ("Loading messages", only when the list has nothing stored to show) or failed (icon
  `dialog-error`, the heading, the hint with the code, and Reconnect where the fault is
  mendable). It emits `reconnectRequested`. `NoticeRow`, the row above the panes, one
  `Kirigami.InlineMessage` for each notice with its words and code, the log folder's path
  isolated in a label under it, and a close button that posts `dismissNotice`.

- [ ] **Step 1: Write the failing tests.**
  `test_a_failed_list_shows_heading_hint_code_and_reconnect_data` (one row for each
  `ViewFailure`, by the testing hooks that make a view fail; Reconnect shows only where
  mendable); `test_reconnect_brings_the_rows_back`;
  `test_an_empty_mailbox_says_so`;
  `test_a_loading_list_shows_its_placeholder_only_when_it_holds_nothing` (the views held, then
  released); `test_focus_goes_to_the_pane_that_failed_or_was_reset`;
  `test_a_refused_log_folder_shows_a_banner_with_its_code_and_the_path`;
  `test_closing_the_banner_returns_focus_to_the_region_that_had_it`;
  `test_the_flag_the_unread_dot_and_the_mailbox_icons` (W3 and F5: `flag-red`, a filled dot,
  icons by role, each at the size the principles give a row's icon).
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.** The inline `FailureMessage` component goes; `tst_window.qml`'s
  tests of a failed pane assert the new words and code.
- [ ] **Step 4:** Run `tst_frame` and `tst_window` by name; expect PASS.
- [ ] **Step 5: The plant.** Drop the code from `PaneState`'s phrase; the data test fails.
  Record; revert.
- [ ] **Step 6: The removal.** `rg 'FailureMessage' crates/shell` finds nothing.
- [ ] **Step 7:** Commit: `shell: show each pane's state and the window's notices`.

---

### Task 15: Regions, the title, announcements, text size

**Files:**
- Create: `crates/shell/qml/RowMetrics.qml`
- Modify: `crates/shell/qml/ClientWindow.qml`, `Panes.qml`, `MailboxPane.qml`,
  `MessagePane.qml`, `MessageDelegate.qml`, `MailboxDelegate.qml`, `NoticeRow.qml`
- Modify: `crates/shell/tests/qml/tst_frame.qml`, `tst_lists.qml`;
  `crates/shell/tests/slow/accessibility.rs`

**Interfaces:**
- Consumes: `selectedName`, `textSize`, `Bidi`, `Motion`.
- Produces: `ClientWindow.nextRegion()`, `previousRegion()` and `whereAmI()`, which the Go
  actions of Task 16 call; `ClientWindow.announce(text, assertive)`, the one place that calls
  `Accessible.announce`, with `lastAnnouncement` for a test to read; the window's `title`, the
  isolated `selectedName`, or the program's name when none is selected;
  `RowMetrics.lineHeight`, measured from the sample `"Ágjy 永あ ที่นี้ 😀"` in the application's
  font, and `RowMetrics.rowHeight(lines)`, rounded up to a multiple of 16 px.

- [ ] **Step 1: Write the failing tests.**
  `test_the_regions_in_reading_order_and_back` (by the two functions: Status when a notice
  shows, Mailboxes, Messages, Message, Details when open; the last returns to the first; each
  region has its name); `test_a_hidden_pane_is_not_a_region`;
  `test_focus_is_drawn_on_the_focused_list` (X3);
  `test_hiding_the_pane_that_has_focus_sends_it_to_the_list`;
  `test_the_title_is_the_open_mailbox_isolated_data` (a plain name; one with markup; one with a
  right-to-left override; one of two hundred characters);
  `test_opening_a_mailbox_announces_its_name_and_count`;
  `test_where_am_i_says_region_mailbox_and_row`;
  `test_a_failure_and_a_notice_are_announced_assertively`;
  `test_a_row_is_as_tall_as_the_measured_sample_data` (the default size, and twice it);
  `test_the_row_says_status_first_then_sender_subject_and_date` (X4; "Has attachment");
  `test_no_animation_of_ours_takes_time_when_less_motion_is_asked` (`Motion.duration`, with the
  hint read through a property the test can set).
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.** Row heights everywhere come from `RowMetrics`; the page row's
  scroll takes `Motion.duration`.
- [ ] **Step 4:** Run `tst_frame`, `tst_lists` and the four accessibility trials by name;
  expect PASS. `fish -c 'just ci'`.
- [ ] **Step 5:** Commit: `shell: name the regions and announce what changes`.
- [ ] **Step 6: The second pull request.** Push, raise it, land it on green.

---

### Task 16: Actions declared once

**Files:**
- Create: `crates/shell/qml/Actions.qml`, `WindowActions.qml`
- Modify: `crates/shell/qml/ClientWindow.qml`, `MessagePane.qml`, `crates/shell/build.rs`
- Create: `crates/shell/tests/qml/tst_actions.qml`
- Create, only if `cxx` alone cannot build the event: `crates/shim/cpp/compose.cpp`,
  `compose.h`; Modify: `crates/shim/src/lib.rs`, `crates/shim/build.rs`, `docs/REGISTER.md`
- Modify: `docs/INTERFACE-PRINCIPLES.md` (Open Log Folder's row)

**Interfaces:**
- Consumes: the window's and the root's methods; Task 15's functions; Task 4's Steps 1 to 3.
- Produces: the collections and names below, each `ActionData` with the text, icon and keys of
  the principles' action table (in Qt's strings: on macOS `Ctrl` is ⌘, `Meta` is ⌃, `Alt` is
  ⌥). `WindowActions`, one in each window, holds a `Kirigami.Action` for each, named as the
  property in camel case (`newWindow`, `readingPaneBeside`, …), with its `enabled`, `checked`
  and handler. `ClientWindow.actions` is that object.

  | Collection | Actions |
  | --- | --- |
  | `file` | `new-window`, `reconnect`, `close`, `quit` |
  | `view` | `reading-pane-beside`, `reading-pane-below`, `reading-pane-hidden`, `show-mailboxes`, `show-details`, `zoom-in`, `zoom-out`, `reset-zoom` |
  | `go` | `next-message`, `previous-message`, `next-pane`, `previous-pane`, `where-am-i` |
  | `settings` | `single-keys`, `configure-shortcuts` |
  | `help` | `keyboard-shortcuts`, `find-action`, `open-log-folder`, `about` |

- [ ] **Step 1: Write the failing tests** in `tst_actions.qml`:
  - `test_every_action_of_the_table_is_declared_once` (twenty-three; each has a text, and a key
    unless it is About);
  - `test_no_two_actions_share_a_key` (over both bindings of each, for this platform);
  - `test_each_key_runs_its_action_data` (one row for each action that changes the frame: the
    key pressed, the core's state or the focused region after);
  - `test_reconnect_is_enabled_only_while_a_pane_can_be_mended`;
  - `test_the_three_places_are_one_exclusive_group_and_the_toggles_show_their_state`;
  - `test_next_and_previous_message_move_the_list_from_any_region`;
  - `test_ctrl_q_has_one_owner` (Kirigami's own quit action is off; one handler runs);
  - `test_a_single_key_acts_only_while_single_keys_are_on_data` (J, K, ?);
  - `test_a_single_key_does_nothing_while_text_is_composed` (a focused text field holds a
    pre-edit string, asserted first; J then moves nothing);
  - `test_an_action_in_one_window_leaves_the_other_alone`.
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.** The composing event is sent by a test-only function: in Rust if
  `cxx` can build a `QInputMethodEvent` with its attribute list, else by the shim's file, which
  then gets its register entry. Our handlers of Escape, Return and modified keys check
  `inputMethodComposing` first.
- [ ] **Step 4:** Run `tst_actions` by name; expect PASS.
- [ ] **Step 5: The plant.** Remove the composing check; the composing test fails. Record;
  revert.
- [ ] **Step 6:** Commit: `shell: declare each action once and bind it in every window`.

---

### Task 17: One list of menus, two renderers

**Files:**
- Create: `crates/shell/qml/MenuList.qml`, `PlatformMenuBar.qml`, `WindowMenuBar.qml`,
  `MenuButton.qml`
- Modify: `crates/shell/qml/ClientWindow.qml`, `StartWindow.qml`, `StartFailed.qml`, `Main.qml`
- Create: `crates/shell/tests/qml/tst_menus.qml`
- Modify: `ARCHITECTURE.md` (§13, QML), `docs/INTERFACE-PRINCIPLES.md` ("macOS and Windows"),
  `docs/REGISTER.md`, `docs/PLATFORMS.md`

**Interfaces:**
- Consumes: `WindowActions`; Task 4's Step 2.
- Produces: `MenuList`, which takes a `WindowActions` (or none) and gives `menus`: a list of
  `{ title, entries }`, an entry being an action, a separator, or a group of exclusive actions,
  each with its macOS `role` (Quit, About, none). `PlatformMenuBar` renders it through
  `Qt.labs.platform`, `WindowMenuBar` through Controls with access keys, `MenuButton` as one
  button with the same menus. `ClientWindow` shows `WindowMenuBar` unless
  `Kirigami.Settings.hasPlatformMenuBar`, and `MenuButton` at the toolbar's trailing end in
  its place when the bar's implicit width passes the window's. The toolbar holds Show
  Mailboxes at its leading end and Show Details Panel at its trailing end.

- [ ] **Step 1: Write the failing tests** in `tst_menus.qml`:
  `test_the_list_holds_five_menus_and_every_action_once`;
  `test_the_in_window_bar_shows_the_list_and_f10_opens_it` (keys only: F10, the arrows, Enter
  runs Show Details Panel);
  `test_each_entry_shows_its_key_and_its_check_mark`;
  `test_roles_are_stated_and_nothing_else_has_one` (Quit and About; "Configure Keyboard
  Shortcuts…" has none);
  `test_a_bar_wider_than_the_window_becomes_the_menu_button` (at twice the text size and
  320 px; the button is named "Menu" and holds the five menus);
  `test_the_toolbar_holds_the_two_pane_buttons_named`;
  `test_the_start_window_has_file_and_help_alone`;
  `test_the_platform_bar_is_built_from_the_same_list` (the renderer created directly, its
  items' texts compared with the list's; the offscreen platform shows no bar).
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.** On macOS a Window menu joins the list, with Minimize, Zoom and the
  open windows by their titles, each isolated. Whether a platform bar exists is read once, at start.
- [ ] **Step 4:** Run `tst_menus`, `tst_start` and `tst_window` by name; expect PASS.
- [ ] **Step 5: The removal.** `rg 'Controls.MenuBar' crates/shell/qml` finds
  `WindowMenuBar.qml` alone.
- [ ] **Step 6:** On the host, in a real window: the menus are in the system's bar, Quit and
  About in the application menu, and each key runs its action once. Record it in `trials.md`.
  The register's two entries on the platform menu bar.
- [ ] **Step 7:** Commit: `shell: render one list of menus on every desktop`.

---

### Task 18: The palette, the settings window and the shortcut file

**Files:**
- Create: `crates/shell/qml/SettingsWindow.qml`
- Modify: `crates/shell/qml/ClientWindow.qml`, `WindowActions.qml`, `Main.qml`
- Create: `crates/shell/tests/qml/tst_settings.qml`; Modify: `crates/shell/tests/slow.rs`
- Modify: `docs/THREAT-MODEL.md` (the shortcut file), `docs/REGISTER.md` (the palette's
  untranslated string), `docs/DEPENDENCIES.md`

**Interfaces:**
- Consumes: the `find-action`, `configure-shortcuts`, `keyboard-shortcuts` and `about` actions;
  Task 4's Step 4.
- Produces: `SettingsWindow`, a non-modal `Kirigami.ApplicationWindow` on the library's
  `SettingsView` with two pages, Shortcuts (the library's editor, bare letters allowed) and
  About (`Kirigami.AboutPage`: the name, version, licence and address), with `openAt(page)`.
  One exists for the program, created when first asked for. The palette is the library's
  `ActionsExplorer`, one in each window, created when first opened.

- [ ] **Step 1: Write the failing tests,** with keys only:
  `test_find_action_opens_the_palette_and_runs_what_is_chosen` (Ctrl+K, typed letters, Enter:
  the reading pane goes below in this window and not in the other);
  `test_escape_closes_the_palette_and_focus_returns`;
  `test_both_shortcut_actions_open_the_settings_window_at_shortcuts`;
  `test_about_opens_it_at_about_with_the_program_s_name_and_version`;
  `test_the_settings_window_is_not_modal` (a key in the main window still acts);
  `test_a_changed_key_is_saved_and_acts` (without a warning: `failOnWarning` is on);
  `test_a_bare_letter_can_be_recorded`.
  In `slow.rs`: `starts_over_a_shortcut_file_of_rubbish` (the child's configuration directory
  holds a `zgandarc` of random bytes; the program shows its window and Ctrl+Q still quits) and
  `starts_over_a_shortcut_file_it_cannot_write`.
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run `tst_settings` and the two trials by name; expect PASS. After them, no
  `zgandarc` or `zganda-test-qmlrc` exists under the real `~/Library/Preferences` or
  `~/.config` that did not exist before.
- [ ] **Step 5:** Commit: `shell: add the command palette and the settings window`.

---

### Task 19: The last window, and a second one

**Files:**
- Modify: `crates/shell/qml/Main.qml`, `ClientWindow.qml`, `crates/shell/src/lib.rs`,
  `crates/shell/src/kde.rs`
- Modify: `crates/shell/tests/qml/tst_window.qml`, `tst_million.qml`;
  `crates/shell/tests/slow.rs`
- Modify: `docs/PLATFORMS.md`

**Interfaces:**
- Consumes: `ZgandaRoot.requestWindow`, the menus, the settings window.
- Produces: on macOS the program sets `quitOnLastWindowClosed` off and holds one
  `PlatformMenuBar` at the program's level, whose entries act on the active window; with none
  open, New Window, Open Log Folder, the two settings entries, About and Quit work and the
  rest are disabled. When the application becomes active with no window open, it asks the core
  for one; while the core has none to give, the start window shows again. Elsewhere the
  program ends with its last window. Quit stops the runtime as today.

- [ ] **Step 1: Write the failing tests.**
  `test_new_window_opens_a_second_with_the_default_frame`;
  `test_a_second_window_leaves_the_first_as_it_was` (the first's widths, place, open mailbox,
  current row and focused item are the same after the second opened and closed);
  `test_the_palette_the_drawers_and_the_settings_window_exist_only_once_asked_for`;
  in `tst_million.qml`, `test_opening` keeps its limit of 150 ms over the new window; in
  `slow.rs`, `the_program_ends_with_its_last_window` (Linux) and, on macOS,
  `the_program_stays_when_its_last_window_closes` (the child still runs two seconds after its
  window closed, and ends on Quit).
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run them by name; `test_opening` under the release test program on the host.
  If it passes 150 ms, stop: Task 25's profile comes first, and nothing is reshaped before it.
- [ ] **Step 5:** On the host, in a real window: close the last window, use the menus, click
  the Dock icon. Record it in `trials.md`. `fish -c 'just ci'`.
- [ ] **Step 6:** Commit: `shell: follow each platform when the last window closes`.
- [ ] **Step 7: The third pull request.** Push, raise it, land it on green.

---

### Task 20: The catalogue, the pseudo-locale and the fonts

**Files:**
- Modify: `platform.toml` (the digests of the release that carries `xgettext`, `msgen` and
  `msgfilter` on macOS)
- Create: `tools/pseudo.ts`, `tools/fonts.ts`, their tests, `crates/shell/tests/fonts.toml`
- Modify: `justfile` (`catalogue`, `test-fonts`; `test-slow` runs both first), `REUSE.toml`,
  `LICENSES/` (the fonts' licence), `.gitignore` if a new directory under `build/` needs it
- Modify: `docs/TESTING.md`, `docs/DEPENDENCIES.md`, `docs/ANALYZER-CONFIG.md`,
  `docs/STANDARDS.md`

**Interfaces:**
- Produces: `just catalogue`: `xgettext --c++ --kde --from-code=UTF-8 --add-comments=i18n` with
  KDE's keywords over `crates/shell/qml/*.qml` into `target/locale/zganda.pot`; `msgfmt
  --check` over it; `msgen` and `msgfilter --keep-header` through `tools/pseudo.ts` into
  `target/locale/x-test/LC_MESSAGES/zganda.mo`. `tools/pseudo.ts` reads one string and writes
  `⟦`, the string unchanged, padding of half its length made of spaces and tall letters, `⟧`.
  `just test-fonts`: fetches Noto Sans CJK JP, Noto Sans Thai and Noto Naskh Arabic, each into
  a new empty directory under `build/fonts/`, checked against the hash in `fonts.toml`.

- [ ] **Step 1:** If the platform session has not released the gettext tools for macOS, ask the
  developer whether to wait or to run this task's recipes on Linux only until it has.
- [ ] **Step 2: Write the failing tests** of `tools/pseudo.ts`: a plain string is bracketed and
  half as long again; `%1`, a KUIT tag, an `&` access key and both plural forms survive
  unchanged inside; an empty string stays empty. Of `tools/fonts.ts`: a file whose hash
  differs is refused and removed.
- [ ] **Step 3:** Run them (`bun test`); expect FAIL.
- [ ] **Step 4: Implement,** and find each font's release file and hash from Noto's own
  repositories (read-only), recording the source in `fonts.toml`.
- [ ] **Step 5:** Run the tests and both recipes on the host and on `zganda-linux`; the
  template holds every string of the QML, each with its context.
- [ ] **Step 6: The plant.** A string in QML whose placeholder the pseudo-locale would lose
  (`%1` written twice with one argument); `msgfmt --check` or the recipe fails. Record; revert.
- [ ] **Step 7:** Commit: `just: extract the catalogue and make the pseudo-locale`.

---

### Task 21: The test program chooses language, size, scheme and fonts

**Files:**
- Modify: `crates/shell/src/lib.rs` (`run_quick_tests`), `crates/shell/src/kde.rs`,
  `crates/shell/src/test_application.rs`, `crates/shell/src/testing/accessibility.rs`
- Modify: `crates/shell/tests/slow.rs`; Create: `crates/shell/tests/slow/windows.rs`,
  `crates/shell/tests/item_models/windows.rs`, `crates/shell/tests/qml/tst_every_window.qml`
- Modify: `docs/TESTING.md`

**Interfaces:**
- Consumes: the pseudo-locale and the fonts.
- Produces: the runner sets, for a child, `LANGUAGE` and `LANG=en_US.UTF-8`, and
  `ZGANDA_TEST_LOCALE` (`x-test`, `fa`, `ja`), `ZGANDA_TEST_TEXT` (`100`, `200`),
  `ZGANDA_TEST_SCHEME` (`BreezeLight`, `BreezeDark`). Before any window, the test program sets
  Qt's default locale, points KI18n at `target/locale`, registers every font under
  `build/fonts/`, scales the application's font, activates the scheme with saving off, and
  switches accessibility on (`QAccessible::setActive(true)`). `slow/windows.rs` holds
  `WINDOWS`, the one list of each window file with the fixture it needs (`ClientWindow.qml`;
  `StartWindow.qml` starting, with no account and failed; `StartFailed.qml`;
  `SettingsWindow.qml`), and makes one trial for each function of `tst_every_window.qml` under
  each of the twelve cells, named `qml::tst_every_window::<Case>::<function>[<locale>,<text>,
  <scheme>]`.

- [ ] **Step 1: Write the failing tests.** Fast, in `item_models/windows.rs`:
  `every_window_file_is_on_the_list` (each file of `crates/shell/qml/` whose root type is a
  window is named in `WINDOWS`). Slow, in `tst_every_window.qml`:
  `test_the_cell_is_in_force` (a known string of ours reads bracketed under `x-test`; the
  direction is right-to-left under `fa` and not otherwise; the font is twice its size at 200;
  the window's background is dark under `BreezeDark`; a Japanese and a Thai sample resolve to
  the registered fonts), run for each window of the list.
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run the fast test, and the slow one by name for one window under each locale;
  expect PASS.
- [ ] **Step 5: The plant.** Add a QML file with a window at its root and leave it off the
  list; the fast test fails. Record; revert.
- [ ] **Step 6:** Commit: `shell: load every window under each language, size and scheme`.

---

### Task 22: The walks

**Files:**
- Create: `crates/shell/tests/qml/checks/Checks.qml`, `crates/shell/tests/qml/tst_planted.qml`,
  `crates/shell/tests/qml/planted/Untranslated.qml`, `Clipped.qml`, `Unnamed.qml`,
  `SmallTarget.qml`
- Create: `crates/shell/src/test_checks.rs`, `crates/shell/src/testing/checks.rs`; Modify:
  `crates/shell/src/testing.rs`, `testing/accessibility.rs`, `crates/shell/build.rs`
- Modify: `crates/shell/tests/qml/tst_every_window.qml`, `justfile` (`qml_paths`)
- Modify: `docs/TESTING.md`, `docs/INTERFACE-PRINCIPLES.md` ("The checks every window passes")

**Interfaces:**
- Consumes: Task 21's cells and list.
- Produces: `Checks`, functions over a window's `contentItem` and overlay that return a list of
  findings, each naming the item: `untranslated(root, known)` (under `x-test`, every text,
  placeholder, title, tooltip and spoken name of ours is bracketed; `known` is the fixture's
  own strings), `clipped(root)` (cut text without its full text in a tooltip and the spoken
  name; text wider or taller than its box; an item outside a clipping ancestor that is not a
  flickable), `unnamedItems(root)` (an item that takes input without a role and a name),
  `smallTargets(root)` (a pointer target under 24 by 24 px), `focusChain(window)` (the
  `objectName`s the Tab chain visits until it repeats). `TestChecks` (a bridge, testing only):
  `unnamedControls()`, the nodes of the accessible tree with a control's role and no name,
  read before QML reads any `Accessible` property. `Checks.ALLOWED`, the strings of Kirigami
  and Qt the first walk lets through, each with the file it comes from.

- [ ] **Step 1: Write the failing tests** in `tst_planted.qml`: each planted file is reported
  by its walk, by the planted item's `objectName`, and by no other walk; a clean file beside
  it gives no finding.
- [ ] **Step 2:** Run them; expect FAIL.
- [ ] **Step 3: Implement the walks.**
- [ ] **Step 4:** Run `tst_planted`; expect PASS.
- [ ] **Step 5: Over every window.** `tst_every_window.qml` gains `test_nothing_is_untranslated`
  (under `x-test`), `test_nothing_is_cut`, `test_every_control_is_named`,
  `test_every_target_is_large_enough`, `test_the_tab_chain_visits_what_is_expected_and_returns`
  and `test_f6_visits_every_region`. Each opens the window's menus, drawers and palette before
  it walks. Run each under one cell first, then every cell; fix what they find in the QML.
- [ ] **Step 6:** `Checks.ALLOWED` holds only what a run showed, each entry with its origin; an
  entry for a string of ours is a fault of the QML, not an entry.
- [ ] **Step 7:** The principles' "in the gate" becomes the slow group. Commit: `shell: walk
  every window for untranslated, cut and unnamed parts`.

---

### Task 23: Direction, tall scripts, markup and contrast

**Files:**
- Modify: `crates/shell/tests/qml/tst_every_window.qml`, `checks/Checks.qml`
- Create: `crates/shell/tests/qml/tst_markup.qml`
- Modify: `crates/shell/src/testing/fill.rs`, `test_session.rs`, `testing/session.rs` (a
  fixture of hostile strings)
- Modify: `docs/THREAT-MODEL.md`, `docs/STANDARDS.md`

**Interfaces:**
- Consumes: the walks; `Bidi`; `RowMetrics`.
- Produces: `TestSession.startHostile()`, a store whose mailbox names, senders and subjects
  hold markup with a local `file:` image, a right-to-left override, a line break and two
  hundred characters; `Checks.contrast(pairs)`, the WCAG ratio of each pair of colours.

- [ ] **Step 1: Write the failing tests.**
  - Under `fa`: `test_the_window_mirrors_without_being_forced` (panes in reverse order; the
    unread dot and the date on swapped sides; a Latin subject stays at the left; directional
    icons resolve to their mirrored names).
  - Under `ja` and with the tall sample: `test_a_row_is_the_measured_height_and_holds_its_text`.
  - `tst_markup.qml`: `test_markup_is_shown_as_the_characters_it_is_data` (every delegate, the
    title, the tooltip and the spoken name: the text shown equals the source, its format is
    plain, and no image item exists under the window);
    `test_a_hostile_name_breaks_no_layout` (the walks of Task 22 give no finding but the cut
    text with its tooltip).
  - In each scheme: `test_the_colour_pairs_meet_their_ratios` (text, disabled text, a link and
    the selected row's text on their backgrounds at 4.5 to 1; the focus ring and a control's
    edge at 3 to 1).
- [ ] **Step 2:** Run them; expect FAIL where the QML is at fault. A pair of the theme's own
  that misses its ratio is a finding for the developer, not a change of the theme.
- [ ] **Step 3: Implement** the fixes in the QML.
- [ ] **Step 4:** Run them by name under their cells; expect PASS.
- [ ] **Step 5: The plant.** Set a delegate's text format to styled; the markup test fails.
  Record; revert.
- [ ] **Step 6:** Commit: `shell: check direction, tall scripts, markup and contrast`.

---

### Task 24: The closing tests, by keyboard alone

**Files:**
- Create: `crates/shell/tests/qml/tst_keyboard.qml`
- Modify: `crates/shell/tests/qml/tst_window.qml`, `crates/shell/tests/slow/accessibility.rs`
- Modify: `docs/TESTING.md` ("Item models and the event loop")

**Interfaces:**
- Consumes: everything built.
- Produces: the umbrella's first three items of evidence as named tests (SPEC §14).

- [ ] **Step 1: Write the tests,** each with key events alone and `failOnWarning` on:
  `test_a_whole_visit_by_keyboard` (Tab to the tree, arrows and Enter open a mailbox; F6
  through every region and back; Tab to a divider and an arrow moves it; Ctrl+K, letters and
  Enter run an action; F10 opens a menu and Escape closes it; the shortcut action opens the
  settings window and Ctrl+W closes it; focus is where "Where focus goes" says after each);
  `test_a_planted_fault_reaches_the_user_as_a_banner` (the opener refuses; the banner shows
  "The log folder could not be opened. [OpenRefused]", is announced, and the warning holds
  `code=OpenRefused`); `test_a_failed_view_shows_its_code_and_is_logged` (`ignoreWarning` of
  `code=ListUnreadable`).
- [ ] **Step 2:** Run them; fix what they find.
- [ ] **Step 3: Stage 10's tests.** Kept as they are: every test of `tst_lists.qml` and
  `tst_million.qml`, and the tests of `tst_window.qml` on keys, clicks, switches and commits.
  Rewritten over the new window in Tasks 7, 14 and 19: the failed pane, the failed tree, the
  empty store, the ready store and the second window. The four accessibility trials run with
  accessibility switched on, and gain `every_control_of_the_window_is_named`. Confirm that no
  test of stage 10 was deleted without one that covers it, and list the pairs in
  `docs/TESTING.md`'s verification log.
- [ ] **Step 4:** Commit: `shell: drive the window by keyboard alone in the closing tests`.

---

### Task 25: Cold start, memory and the second window

**Files:**
- Create: `tools/measure-start.ts` and its test; Modify: `justfile` (`measure-start`)
- Modify: `crates/shell/qml/ClientWindow.qml`, `StartWindow.qml`, `crates/shell/src/objects/`
  (the two marks)
- Create: `benchmarks/<date>-<commit>-<system>-start.json`, one for each machine
- Modify: `ARCHITECTURE.md` (§17), `docs/TESTING.md` (Benchmark records)

**Interfaces:**
- Produces: the program logs `first frame` when its first window of any kind has swapped a
  frame, and `rows shown` when a main window's list has swapped a frame with rows, once each.
  `just measure-start out="target/measure"` builds the release program and, for a store of a
  million messages and for an empty one, each in a scratch `HOME`, starts it five times, takes
  the time from the spawn to each mark's line on standard error, reads the resident size 2 and
  5 seconds after the second mark (`ps -o rss=`; `footprint` once on macOS), ends the program,
  and adds one run with `QML_DISK_CACHE_PATH` at an empty directory. It writes the medians,
  every run and the machine as the other records do.

- [ ] **Step 1: Write the failing test** of the tool's arithmetic: a median of five, and a
  record refused when a mark never came.
- [ ] **Step 2:** Implement; run on the host (quiet, on mains) and ask the amd64 desktop's
  session to run it. No figure fails it; each is measured once.
- [ ] **Step 3: The second window.** Ask the amd64 desktop's session for one profile of a
  second window opening (the render loop's log for each frame's polish, sync and render, and
  `perf` for the long turn). If the longest turn is within 150 ms, record the profile and
  change nothing. If not, in this order: what is not shown is created only when asked for;
  the panes load in separate asynchronous loaders; then ask the developer.
- [ ] **Step 4:** `ARCHITECTURE.md` §17: the cold-start sentence becomes the figure, and the
  rows "The interface behaves", "Accessibility" and "Languages and scripts" name their tests.
- [ ] **Step 5:** Commit: `bench: measure cold start, memory and the second window`.

---

### Task 26: The documents

**Files:**
- Modify: `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md` (§6.12, §10, §11, and a
  clause in the entries of stages 23, 25, 26 and 27)
- Modify: `docs/INTERFACE-PRINCIPLES.md` ("Widths", "Regions", the components table,
  "Wireframes" and the pictures it names), `docs/wireframes/` where a picture shows the
  region's old name or the dividers
- Modify: `docs/REGISTER.md`, `docs/PLATFORMS.md`, `docs/STANDARDS.md`, `docs/THREAT-MODEL.md`,
  `docs/TESTING.md`, `docs/ANALYZER-CONFIG.md`, `docs/DEPENDENCIES.md`, `docs/Diagnostics.md`,
  `ARCHITECTURE.md`, `README.md` if it names what the window shows

- [ ] **Step 1:** Read SPEC §7 row by row against each document; make what a task did not.
  The umbrella: the file dialog to stage 26, the link from a message to stage 25, dialogs to
  stage 27, the two stand-ins' removal in stage 23's entry, the platform's crash reporter, the
  two desktops and OrbStack.
- [ ] **Step 2:** The register holds the five entries of SPEC §12, each as read on a build,
  and the shim's file if Task 16 added one. `docs/PLATFORMS.md` holds the rows of SPEC §13.
  The threat model's open item on the crash handler closes as "not linked".
- [ ] **Step 3:** Each document is brief, states what is, and holds no log of this stage. Draw
  a changed picture with the principles' conventions, render it with `rsvg-convert` and look
  at it.
- [ ] **Step 4:** `mise exec -- just reuse` and `just fmt-check`. Commit: `docs: record the
  application shell`.

---

### Task 27: Close the stage

**Files:**
- Modify: `docs/TESTING.md`, `docs/ANALYZER-CONFIG.md` (the verification logs)

- [ ] **Step 1: One review of the whole branch** since the third pull request, by the
  `reviewer` on Opus, against the SPEC, this plan's Review Focus and `AGENTS.md`. Critical and
  important findings are fixed once, each with a test that failed first.
- [ ] **Step 2: The removals** (SPEC §5.10), each by a search of the tree: the two Quit menu
  bars; the fixed tree width and its separator; `FailureMessage`; the line on standard error
  for a start-up failure that has a window. Nothing is left that no code calls.
- [ ] **Step 3: The checklists.** The threat model's, for LG-01, LG-02, LG-05, LG-06, ST-02,
  MD-10 and LI-06, and the principles' checklist over the built window, row by row, with the
  finding or the test that answers each row.
- [ ] **Step 4:** `fish -c 'just ci'` on the host, once. Push and raise the fourth pull
  request.
- [ ] **Step 5: While its CI runs,** ask the amd64 desktop's session for the slow group once
  (`just in-platform test-slow`), and for the pass over AT-SPI by hand with the tool stage 6
  used: the states and actions of the tree, the list, a divider, a banner and a menu. On the
  host: the same walk through System Events (`ax-tree.applescript`). After a failure, fix it
  and run only what failed.
- [ ] **Step 6: The developer's look** (SPEC D8). Ask for the word to set up the Fedora KDE 45
  guest in UTM (QEMU mode, VirGL, dynamic resolution off), build the branch there as
  `docs/PLATFORMS.md` says, and ask the developer to look at the shell on macOS, on GNOME on
  the amd64 desktop and on Plasma in the guest: the menus in Plasma's global menu and in the
  window, the light and dark schemes, a high-contrast look, the narrow forms, the log folder
  opening. Ask for the Windows workflow and read it. Record all in the pull request.
- [ ] **Step 7:** Land on green by a fast-forward push to `main`; delete the branch. The
  weekly run of every test is not waited for.
