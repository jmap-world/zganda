# Stage 12: Application shell

**Status:** approved on 2027-01-02. Names of modules, types, events and files are provisional; the
PLAN may rename them, but not change what they hold.

This document designs stage 12 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.12 there). Stage 10 left a window that shows the store's views and nothing else: a fixed tree,
a list, and one Quit action written twice. Stage 11 decided how zganda looks and behaves. This
stage builds the frame that design describes, with nothing about mail in it: the panes, the
actions with their menus, palette and shortcuts, faults that reach the user as words with a code,
the first log, and the checks of language and accessibility as tests.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§13 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- [`docs/INTERFACE-PRINCIPLES.md`](../../INTERFACE-PRINCIPLES.md), "the principles" below: the
  design this stage builds, its action table, its components table and its checklist.
- The SPEC of [stage 10](2027-01-02-stage-10-runtime-and-shell-objects-design.md), whose window,
  runtime and shell objects this stage extends.
- The strategy files [`Error_Handling.md`](../../Error_Handling.md),
  [`Diagnostics.md`](../../Diagnostics.md) and [`TESTING.md`](../../TESTING.md), and
  [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md),
  [`docs/PLATFORMS.md`](../../PLATFORMS.md) and [`docs/REGISTER.md`](../../REGISTER.md).

The stage realises §13 (QML, and the Rust side's shell objects) and §16 (codes, the log) of the
architecture, and two rows of its §17: "The interface behaves", and the checks of "Accessibility"
and "Languages and scripts". The changes it proposes are in §7.

The research is in [`research/stage-12/`](../research/stage-12/):
[`frame-and-actions.md`](../research/stage-12/frame-and-actions.md),
[`diagnostics-and-crash.md`](../research/stage-12/diagnostics-and-crash.md),
[`language-and-accessibility-checks.md`](../research/stage-12/language-and-accessibility-checks.md)
and [`desktops-and-measurements.md`](../research/stage-12/desktops-and-measurements.md). What
stage 11's checklist found in today's window is in
[`research/stage-11/trial/result.md`](../research/stage-11/trial/result.md).

## 1. Intent

Every later stage puts a feature into a window. This stage makes that window, so that a later
stage adds a pane's content, an action or a banner and reshapes nothing. It is also where the
rules on language and accessibility stop being a design and become tests that fail.

## 2. Goals, non-goals and anti-goals

### Goals

- The main window is arranged as the principles decide: four panes, movable dividers, the narrow
  forms, focus regions, and each pane's empty, loading and failed state.
- An action is declared once. The menus, the toolbar, the palette and the shortcut editor show
  that one declaration.
- The frame's state is the core's: a test drives it with no Qt, and each window has its own.
- A fault reaches the user as plain words, a code and a next step, and reaches the log once.
- The program is a good citizen of each desktop: the platform's menu bar where one exists, the
  platform's habit when the last window closes.
- A string that skips translation, a label that is cut and a control without a name each fail a
  test, in every window, under a pseudo-locale, Persian and Japanese.
- Nothing is built that nothing in the program uses yet.

### Non-goals

- Anything about mail. The tree and the list hold the fixture views; the reading pane and the
  details panel hold a stand-in.
- Saving any state. Settings and their pages are stage 13's; here state lives while the program
  runs.
- The actions of features that do not exist: the Edit and Message menus, New Message, search,
  Next Unread, Go to Mailbox, Compact Rows and the message's own text size come with their
  stages.
- Several selected rows (stage 27), a message's own window and Enter on a row (stage 23), the
  switcher at the tree's foot (stage 47, the first second destination).
- A dialog driven by the view model (stage 27, the first decision needed now), a file dialog
  (stage 26) and a link from a message (stage 25).
- A notice for a request to the store that fails after start. The core makes no such request
  yet; the stage that adds one adds its notice.
- Crash handling of our own. The platform's reporter is what the user sees.
- Translations. The stage builds the machinery and a pseudo-locale, and ships no language.
- Testing with a screen reader. The principles leave it until after 1.0.

### Anti-goals

The stage has failed, even if every test passes, when:

- a later stage must rearrange the window, or rewrite the menus, to add its feature;
- QML holds a fact another window or the core needs, or decides anything;
- a fault is shown without its code, or a code is shown that the log does not hold;
- the log can hold a string the program did not write;
- a check passes on a window it never loaded, or under a locale that was never in force.

## 3. Decisions

D1 to D14 were made by the developer on 2027-01-02, while this document was designed. D15 is this
document's proposal, approved with it.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | All four panes are built, with widths, dividers, narrow forms and focus regions. Only actions that work now are declared; each later stage adds its own | The hard layout is proven now, and no action exists that nothing performs |
| D2 | The frame's state lives in the core's model: the reading pane's place, whether the tree and the details panel show, the widths, the text size, and whether single keys are on. QML owning it until stage 13 was rejected | §13 of the architecture. Headless tests drive the frame; stage 13 only adds saving |
| D3 | After a crash the user sees what the platform shows. No marker, no panic hook, no crash library, and KCrash stays unlinked | The developer's choice among four; nothing new is linked and nothing is sent |
| D4 | The user reaches the log by one action, Open Log Folder. A log window and a copy action were rejected | One action on an effect the stage builds anyway; the program itself shares nothing |
| D5 | The log file holds the program's own events only. They also go to Qt's message output. Qt's and KDE's own messages stay out of the file | The file is then safe to share by type (rule 10); Qt's free text can name paths and content |
| D6 | `file-rotate` is adopted to write the log file (§6) | Rule 3. It bounds the file by size and takes the mode the file is created with |
| D7 | On macOS the program keeps running when its last window closes, and a click on its Dock icon opens a window. On Linux and Windows it ends, until stage 32 decides about a tray | What each platform's users expect |
| D8 | The developer looks at the shell on macOS, on GNOME on the Linux amd64 desktop, and on KDE Plasma in Fedora KDE 45 for arm64 under UTM's QEMU mode on the host | No set-up for GNOME; one virtual machine for KDE. Apple's own virtualisation gives a Linux guest no 3D |
| D9 | The menus are written once and shown through the platform's menu bar where the desktop has one (macOS; Plasma with its global menu), and in the window elsewhere | What NeoChat and Merkuro do. A good citizen of macOS and Plasma, and on macOS each entry states its role |
| D10 | A pane's divider takes focus and moves by the arrow keys. It is a separator named for its pane, and the program announces the pane's new width after a move. That Qt Quick gives a separator no value goes in the register | The role the ARIA pattern asks for; the user still hears the result |
| D11 | Every test that opens a window is in the slow group, the new checks included. The principles' "in the gate" is reworded | The developer's testing rule; the gate stays fast and free of timing failures |
| D12 | On macOS `xgettext`, `msgen` and `msgfilter` come from `zganda-platform`, beside `msgfmt`. Windows keeps MSYS2's gettext | One source of gettext on each platform, with Qt and the KDE libraries |
| D13 | The Persian, Japanese and tall-script test runs use fonts fetched at pinned hashes, which the test program registers | The same glyphs on every machine, so a result repeats |
| D14 | Of the shell's effects, only opening the log folder is built. The file dialog moves to stage 26 and a link from a message to stage 25 | No code without a user; each is designed with its real need in front of it |
| D15 | The design of §5, the calls of §9.4, and the changes to the architecture, the umbrella and the principles of §7 | Rule 4 |

## 4. Approaches considered

### Where the frame's state lives

The core's model (D2), against properties of each QML window until stage 13. In QML it would be
built twice, no Rust test could see it, and a second window would need code to get its own. The
cost of the core's way is more events, fields and properties now.

### How the menus reach each desktop

Three ways were read in KDE's own programs and in Qt
([`frame-and-actions.md`](../research/stage-12/frame-and-actions.md), 5;
[`desktops-and-measurements.md`](../research/stage-12/desktops-and-measurements.md), "What a full
session must provide").

- **Qt Quick Controls' menu bar alone.** Native on macOS only. Plasma's global menu stays empty,
  and on macOS Qt guesses each entry's role from its English text, which would move "Configure
  Keyboard Shortcuts…" into the application menu.
- **Kirigami Addons' generated platform menu bar.** It reads the action collections of Addons'
  application class, which stage 11 rejected.
- **One list of menus, two renderers (D9).** The platform's menu bar through `Qt.labs.platform`
  where `Kirigami.Settings.hasPlatformMenuBar` is true, and a Controls menu bar in the window
  elsewhere. NeoChat and Merkuro do this, writing each menu twice; here both renderers read one
  list. Qt calls the module experimental. Whether a platform menu bar exists is read once at
  start, so switching Plasma's global menu on needs a restart of the program.

### How panes are laid out

`Controls.SplitView` against `Kirigami.ColumnView`. `ColumnView` mirrors by itself and has a
one-column form, but it cannot put the reading pane below the list and has no order in which
panes give up width. `SplitView` shrinks panes in the principles' order with no code of ours, and
its handle is a component we write, so it can take focus and keys. It does not mirror, so the
panes are put in reverse order in a right-to-left window by us.

### What is shown after a crash, and how the log is seen and written

The options and their figures are in
[`diagnostics-and-crash.md`](../research/stage-12/diagnostics-and-crash.md), 3 to 5. D3 to D6
choose among them.

## 5. What the stage delivers

### 5.1 The pieces

| Piece | Where | What it is |
| --- | --- | --- |
| The platform's libraries | `platform.toml`, `tools/`, the shell's build | New pins with KItemModels, `kirigami-app-components` and Qt's translations loaded; on Linux a build step for the library |
| The frame's state | `zganda-app` | Fields of the model and the view model, with their events |
| Codes | `zganda-app`, `zganda-runtime` | A stable name for every code; notices; asking again for a failed view |
| The log | `zganda-runtime`, `zganda-shell` | The first events, two sinks, a bounded file |
| The open effect | `zganda-runtime`, `zganda-shell` | Opens the log folder |
| The window | `crates/shell/qml/` | Panes, dividers, narrow forms, regions, states, stand-ins |
| Actions and menus | `crates/shell/qml/` | One declaration each; two menu renderers; toolbar; palette; shortcut editor; About |
| The checks | `crates/shell/src/testing/`, `crates/shell/tests/` | The catalogue, the pseudo-locale, the walks, the planted faults |
| Measurements | `benchmarks/`, `justfile` | Cold start and memory; the second window |

### 5.2 The platform's libraries

- **The pins move first.** `platform.toml` takes the variants of `zganda-platform` that hold
  KItemModels, `kirigami-app-components` at commit `f5fc86e`, and the fix that keeps KI18n's
  loader of Qt's translations in a static link. Without that fix a Persian window does not
  mirror on macOS: Qt takes the layout direction from its own translation.
- **The probe** names the packages `KF6ItemModels`, `KF6KirigamiAppComponents` and
  `KF6CoreAddons`; the import scan links the plugins of the modules the QML imports, among them
  `Qt.labs.platform`.
- **On Linux the library is built by us,** since KDE's Flatpak SDK does not carry it: inside the
  SDK, as a shared library, into a prefix under `build/platform/`, from the archive of the same
  commit, checked by its hash and pinned in `platform.toml`. `just platform` runs the step and
  refuses a stale one, as it does for the SDK. The program adds the prefix's QML directory to its
  import path, and `qmllint` gets it too.
- **Qt's and KDE's catalogues** must be found by a program run from `target/`: the build gives
  the program the directories, as it gives it the QML directories today. Shipping them is
  packaging's.
- **Every test program gets a configuration directory of its own,** so that the library's
  shortcut file is never written into the developer's.

### 5.3 The frame's state, in the core

The view model gains what the principles list under "State", as far as this stage has a use for
it. Nothing is saved (stage 13).

| State | Holds | Kept for |
| --- | --- | --- |
| Reading pane's place | beside, below or hidden | each window |
| Whether the mailbox tree shows | yes or no | each window |
| Details panel | automatic, open or closed. Automatic, the start, means open when it fits as a column beside panes of their default widths, which is from 77 grid units | each window |
| Widths | the tree's and the list's width beside, and the list's height below, in tenths of a grid unit. Widths are held within the principles' smallest and largest. The height starts at half of what is there; the list and the reading pane each keep at least 8 grid units | each window |
| Notices | the faults that belong to no pane (§5.4), at most four | each window |
| Text size | a step between 80 and 200 percent | the program |
| Single keys | on or off; off at start | the program |

- **Each action posts one event** (reading pane placed, tree shown, details opened, a divider
  moved, zoom in, out or reset, single keys toggled), and the window is written from the change
  in the view model, as stage 10's properties are. A divider posts its width when the drag or
  the key ends, not while it moves.
- **A new window starts from the defaults,** not from the window it was asked in.
- **The open mailbox stays as stage 10 has it. The current row of the list stays in QML:**
  nothing outside the list needs it until a message is shown (stage 23).
- **What is narrow is QML's to work out,** from the window's width in grid units: the core says
  what the user chose, and the window shows as much of it as fits. A drawer being open is QML's
  state.
- **Where a pane can only be a drawer,** its action opens and closes the drawer and posts
  nothing, so the core's choice for the wide form stays. The action's check mark shows whether
  the pane is on screen now, as a column or a drawer. A drawer never opens by itself when a
  window narrows; it closes when the window widens, and the column then shows by the core's
  choice.
- **Where the reading pane below the list has no room for both smallest heights,** it leaves, as
  it does in a window below 50 units wide.

### 5.4 Codes, notices and asking again

- **Every code has a name:** a `const fn` beside each failure enum of `zganda-app` gives a short
  ASCII name, such as `TooManyViews`, that is never translated and does not change when a variant
  is renamed. The shell shows it in brackets after the words; the log holds the same name.
- **A start-up failure is a code too.** A store that cannot be opened, a missing data directory
  and a thread that cannot start show the start window with words, the code and a next step,
  where today the program prints a line and ends. A second instance is one of them: the store's
  lock is held, and the window says that zganda is already running. Only a wrong style still ends
  the program with a line on standard error, since the window then cannot be trusted (§13 of the
  architecture).
- **When the runtime cannot start there is no core.** The shell then loads the start window
  alone, from the failure's code, and performs its two actions itself: Quit, and Open Log Folder
  where the log's folder exists. No root object, model or main window is made. When the runtime
  started and one of its two requests at start fails, the same window shows from the core's
  phase, as today. Its menus are File, with Quit, and Help, with Open Log Folder and About
  zganda.
- **A notice** is a fault that belongs to no pane. This stage has one: the log folder could not
  be opened. It is a closed enum of the core, shown in the window it arose in as a banner in the
  row above the panes, with its words, its code, at most one action, and a close button that
  posts its dismissal.
- **Asking again.** The action Reconnect asks the core to open again every failed view of its
  window. It is the one action of a failed pane, as the principles' picture 12 has it, and is
  enabled only while a pane of the window has failed in a way that asking again can mend.

| Code | Words | Next step |
| --- | --- | --- |
| A view's store fault | This list could not be read. | Reconnect |
| Too many views, or too many held | Too many lists are open. | Close a window, then Reconnect |
| Too many rows | This list is too long to show. | Open another mailbox |
| The store is closing | zganda is closing. | None: the window is about to go |
| At start: the store's file could not be read or written, or a request failed | zganda could not read its data. | Open Log Folder; Quit |
| At start: the store is locked | zganda is already running. | Switch to it; Quit |
| At start: the store was written by a newer zganda | This data was written by a newer version of zganda. | Install that version; Quit |
| At start: the file is not zganda's, has another layout, or is too old | zganda cannot use the data it found. | Open Log Folder; Quit |
| At start: no data directory | zganda found no place to keep its data. | Quit |
| At start: a thread could not start | zganda could not start. | Open Log Folder; Quit |
| The log folder could not be opened (notice) | The log folder could not be opened. | The folder's path, in a plain label under the banner |

These eleven are the set of codes. Their names and exact sentences are the PLAN's, within the
principles' "Words".

### 5.5 The log

- **Who emits:** `zganda-runtime` and `zganda-shell`. The store returns its faults and logs
  nothing; the pure crates cannot depend on `tracing`.
- **What is logged:** start and stop; each fault at the place it becomes a code, with the code's
  name, the view's identifier and, for a database fault, SQLite's class and code, which stage 10
  dropped; a start-up failure; a failed effect; a row that could not be read, once for each
  view. Every field is an identifier, a number or a closed enum (`Diagnostics.md`, rule 4).
- **Two sinks.** A layer hands each event to Qt's message output, which `cxx-qt-lib` binds, so a
  developer's terminal shows one stream. A second layer writes the file.
- **The file** is `zganda.log` in a `log` directory of the data directory, with one older file
  beside it. `file-rotate` swaps them when the current one passes a size the PLAN fixes, so the
  two never hold more than twice that. Both are created readable by the user only (ST-02). The
  data directory is made first, by the store's own code and with its mode, then the log, then
  the store is opened, so that a store that cannot be opened is in the log. Where the data
  directory cannot be made there is no log file. Writes block: faults are rare, and
  a line must be on disk when the program aborts.
- **A start-up failure** appends one line and never rotates, so a second instance does not
  swap the files under the first.
- **No panic is logged.** A panic's message can hold what a dependency put in it. The platform
  keeps its own report (D3).
- **Open Log Folder,** in the Help menu, posts an event; the core returns an effect that names
  the log folder as a closed choice, not a path; the shell opens it through
  `QDesktopServices::openUrl`, declared in Rust. A refusal comes back as an event and becomes a
  notice. QML opens nothing (P-24).

### 5.6 The window

The main window is the principles' "Windows, pages and panes". What this stage builds of it:

- **Panes.** One `SplitView` holds the tree, the list, the reading pane and the details panel;
  when the reading pane is below the list, those two sit in an inner vertical `SplitView`. The
  widths and the order in which panes give up width are the principles' "Widths". In a
  right-to-left window the panes are in reverse order.
- **Dividers.** Two: between tree and list, and between list and reading pane. Each is dragged,
  and takes focus by Tab: Left and Right (Up and Down for the horizontal one) move it by one
  grid unit, Home and End to the pane's smallest and largest width (D10). In a right-to-left
  window Left and Right swap.
- **Narrow forms,** by the window's width in grid units, as the principles' "When the window is
  narrow": below 66 the details panel is a drawer; below 50 the reading pane leaves; below 26 the
  tree leaves and Show Mailboxes shows it as a drawer over the list, which closes when a mailbox
  is opened. The smallest window is 320 by 256 px. Showing a message as a page over the list
  comes with the message (stage 23).
- **The reading pane and the details panel hold a stand-in:** a placeholder message that says no
  message is shown. Stage 23 deletes both stand-ins and the placeholder's words.
- **Focus regions.** F6 and Shift+F6 move through the banner row when it shows, the tree, the
  list, the reading pane and the details panel when open, in reading order; ⇧⌘] and ⇧⌘[ on macOS
  as well. Each region has a name.
- **Pane states.** The tree and the list each show an empty, a loading and a failed state, from
  Kirigami's placeholders; the failed one carries the code and Reconnect (§5.4). When a pane
  fails or a list is reset, focus goes to the pane itself and is drawn there.
- **The toolbar** holds Show Mailboxes at its leading end and Show Details Panel at its trailing
  end. Later stages add the rest.
- **Text size.** Zoom In, Zoom Out and Reset Zoom change the core's step; the shell scales the
  application's font, and Kirigami's units follow it. Row heights come from a measured sample
  that holds Latin, CJK, Thai and emoji, rounded up to a multiple of 16 px.
- **The title** is the open mailbox's name, isolated; the account's name joins it with accounts
  (stage 18). The start window's title is the program's name.
- **Announcements.** Opening a mailbox announces its name and the number of messages. Where Am I
  announces the region, the mailbox and the current row's place among the rows. A notice and a
  pane's failure are announced, assertively. Unread counts join when a mailbox's row carries
  them (stage 19).
- **Reduced motion.** Every animation of ours, and the page row's scroll, takes no time when
  Qt reports that the system asks for less motion. Kirigami's own animations on macOS stay a
  registered gap.
- **The start window** shows a progress indicator while starting, and a failure with its code
  and next step (§5.4).
- **When the last window closes** (D7): on macOS the program stays, with its menus (§5.7). A
  click on the Dock icon with no window open asks the core for a window; while the program has
  none to give, it shows the start window again. Quit stops the runtime as today. Elsewhere
  Qt's default ends the program.
- **A second window** is asked for by New Window, which posts stage 10's event. Parts that are
  not shown at once (the palette, the settings window, the About page, a drawer) are created
  when first asked for.

What stage 11's checklist found in stage 10's window is answered row by row in §9.5.

### 5.7 Actions and menus

- **One declaration each,** in a QML singleton of `ActionCollection`s, with its name, icon and
  default keys for the platform, as the principles' action table gives them. Each window holds
  one `Kirigami.Action` bound to each declaration, which carries what differs by window: enabled,
  checked, and the event it posts.
- **On macOS the menu bar is the program's,** not a window's: one platform menu bar, whose
  entries act on the active window. With no window open, New Window, Open Log Folder, the two
  entries that open the settings window, About zganda and Quit work, and the rest are disabled.
  On Plasma, as in the window elsewhere, each window has its own.
- **The actions of this stage,** twenty-three:

| Menu | Actions |
| --- | --- |
| File | New Window; Reconnect; Close; Quit |
| View | Reading Pane: Beside the List, Below the List, Hidden; Show Mailboxes; Show Details Panel; Zoom In; Zoom Out; Reset Zoom |
| Go | Next Message; Previous Message; Next Pane; Previous Pane; Where Am I |
| Settings | Single-Key Shortcuts; Configure Keyboard Shortcuts… |
| Help | Keyboard Shortcuts; Find Action…; Open Log Folder; About zganda |

  Open Log Folder is new to the action table: Alt+Shift+L, ⌃⌘L on macOS, icon
  `document-open-folder`. On macOS a Window menu is added, with Minimize, Zoom and the open
  windows.
- **The menus are one list** of titles, actions and separators. Two renderers read it (D9): a
  `Qt.labs.platform` menu bar where the desktop has a platform menu bar, each entry with its role
  stated (Quit, About, and later Settings… go to the macOS application menu by role; every other
  entry has none, so none is moved by its text); and a Controls menu bar in the window elsewhere,
  with access keys. An in-window menu bar wider than the window gives way to one menu button at
  the toolbar's trailing end, which holds the same menus.
- **Kirigami's own Quit shortcut is switched off** in each window, so that Ctrl+Q has one owner.
- **The palette** is the library's `ActionsExplorer`, opened by Find Action…; it acts on the
  window it was opened in.
- **The settings window** is ours, not modal, on the library's `SettingsView`, as the
  principles' picture 16 draws it. It has two pages here: Shortcuts and About. Stage 13 adds the
  others and the action that opens the window at its first page.
- **The shortcut editor** is the library's, with bare letters allowed. Both Configure Keyboard
  Shortcuts… and Keyboard Shortcuts open the settings window at it.
- **Single keys.** Three actions of this stage have one: Next Message (J), Previous Message (K)
  and Keyboard Shortcuts (?). They act only while single keys are on, which the Settings menu's
  entry toggles. A test shows that a single key does not act while an input method composes.
- **About zganda** opens the settings window at its About page: `Kirigami.AboutPage` with the
  program's name, version, licence and address.

### 5.8 The checks

All are Qt Quick tests in the slow group (D11), run once at the stage's end and weekly.

- **The catalogue.** A recipe extracts the template from the QML with `xgettext` and KDE's
  keywords, and `msgfmt --check` checks every placeholder. No language is shipped.
- **The pseudo-locale** is made from the template by `msgen` and `msgfilter`: each string
  wrapped in ⟦ and ⟧ and padded by half its length, never edited inside, so placeholders, markup
  and plural forms survive. It is installed for the tests as the language `x-test`.
- **Every window, three locales.** One list names each window with the fixture it needs, and a
  test fails when a QML file with a window at its root is not on it. Each is loaded under
  `x-test`, Persian and Japanese, at the default text size and at twice it, in Breeze's light and
  dark schemes.
- **The walks,** each a function over a window's items and its accessibility tree, with
  accessibility switched on first, since Qt Quick Controls give their roles only then:
  - every string of ours is bracketed under `x-test` (an untranslated string);
  - no text is cut without its full text in a tooltip and the spoken name, none overflows its
    box, and none is clipped by an ancestor (a clipped label);
  - every control has a role and a name (an unnamed control);
  - every pointer target is at least 24 by 24 px; the focus chain visits an expected list and
    returns; F6 visits every region; no two actions share a key.
- **Under Persian** the layout direction is right-to-left without being forced, the panes are in
  reverse order, and a Latin string from the fixture stays at the left. **Under Japanese** and
  with the tall-script sample, a row's height is the measured one.
- **Fonts** for those runs are fetched at pinned hashes and registered by the test program
  (D13): Noto's Japanese, Thai and Arabic-script faces.
- **Markup.** A test feeds markup, a local `file:` image among it, to every delegate and view,
  and sees it shown as plain text (MD-10).
- **Contrast** is computed from the colour pairs the window uses, in each scheme; the look by
  eye stays with the developer (checklist F4).
- **Once, on the Linux desktop:** the pass over AT-SPI for states and actions, by hand with the
  tool stage 6 used. **By hand on macOS:** the same walk through System Events.

### 5.9 Measurements

- **Cold start and memory,** by a recipe that stays: the release program, over a store of a
  million messages and over an empty one, timed from its start to the first frame of a window
  with rows; memory 2 and 5 seconds after. Warm runs and one first run after the QML cache is
  emptied, on the host and on the Linux amd64 desktop. A record goes in `benchmarks/`. No figure
  fails it.
- **The second window.** The limit of 150 ms for the longest turn stays, and stage 10's slow
  test holds the new window to it. Before anything is changed, one profile on the amd64 desktop
  says which turn is the long one.
- **The budgets of §17 of the architecture** are held by the tests that hold them today, over
  the new window: 16 ms for a turn, 50 ms for a switch between mailboxes.

### 5.10 What is removed

- The two `Controls.MenuBar`s with their Quit, in `ClientWindow.qml` and `StartWindow.qml`.
- The fixed width of the tree and the separator beside it.
- The `FailureMessage` component's words without a code.
- The line on standard error for a start-up failure that now has a window.

The stage leaves two stand-ins, each named with the stage that deletes it (§5.6).

### 5.11 Documents

`ARCHITECTURE.md` and the umbrella as §7 says; the principles as §7 says; `docs/Diagnostics.md` (the two sinks, and what the file holds);
`docs/DEPENDENCIES.md` (`file-rotate`, the three libraries now in the lock, the fonts);
`docs/PLATFORMS.md` (§13); `docs/REGISTER.md` (§12); `docs/STANDARDS.md` (§8);
`docs/THREAT-MODEL.md` (§10); `docs/TESTING.md` (the checks, and where they run);
`docs/ANALYZER-CONFIG.md` (the new recipes and planted violations). Each stays brief and states
what is, not what changed.

## 6. Survey, and what is adopted or written

Figures were read on 2027-01-02; the research gives each source.

### Adopted here

| Library | Figures | For | Why this one |
| --- | --- | --- | --- |
| `file-rotate` 0.9.0 (2026-11-23), MIT | 7.1 million downloads, 1.4 million in ninety days; 31 dependent crates, among them `aws-sdk-s3` and `lambda_runtime`; 43 stars | The log file, in `zganda-runtime` alone | It bounds by bytes and by the number of files and takes the open options, so the mode can be set. `tracing-appender` (185 million downloads) has no size limit, sets no mode, and its non-blocking writer loses the last lines on an abort. `logroller` has four dependent crates. A writer of our own, about sixty lines, was the other choice |

It brings `flate2` and `jiff` into the lock. Its first user adds the edge in `deny.toml` that
lets only the runtime depend on it, its row in `docs/DEPENDENCIES.md`, and a check of the lock
for second versions.

| Fonts | Figures | For |
| --- | --- | --- |
| Noto Sans CJK JP, Noto Sans Thai, Noto Naskh Arabic; SIL Open Font Licence | Google's Noto, packaged by every distribution | The language tests alone (D13); nothing is shipped |

### Decided earlier, first used here

| Library | Decided | What its first use owes |
| --- | --- | --- |
| `tracing`, `tracing-subscriber` | Stage 1 | The `deny.toml` edges; the four planted violations of `docs/DEPENDENCIES.md`; the versions moved to 0.1.45 and 0.3.24 |
| KItemModels, `kirigami-app-components` | Stage 11 | The packages on macOS and Windows; the Linux build step; the imports under `qmllint` and the QML compiler; a look at the palette and the editor with the keyboard alone |
| `Qt.labs.platform`, a module of Qt | Here (D9) | Its import; the trial of §18 |

### Tools

| Tool | For | From |
| --- | --- | --- |
| `xgettext`, `msgen`, `msgfilter`, `msgfmt` (GNU gettext 1.0) | The template and the pseudo-locale | The Flatpak SDK on Linux; `zganda-platform` on macOS (D12); MSYS2 on Windows, where the step does not run |
| UTM 5.0.9, Apache-2.0, 37.7 thousand stars, installed on the host | The Fedora KDE 45 guest (D8) | The developer's machine; nothing in the repository depends on it |

### Not adopted

KCrash and the crash crates (D3); `tracing-appender` and a log window (D4, D6); KIO's job for
opening a link, which the variants do not carry; translate-toolkit's `podebug`, which does not
lengthen a string and brings Python; `dogtail` and KDE's WebDriver for AT-SPI, which need a
compositor the SDK does not have; Kirigami Addons' application class and its generated menu bar
(stage 11); Kirigami's `WindowStateSaver`, the KDE stack's means for a window's state, which
writes to KConfig where the principles keep a window's state in the core.

### Written here, and why no existing library serves

| What | Why |
| --- | --- |
| The two menu renderers over one list | Controls' menu bar is native on macOS only, and the platform module takes no action object; KDE's programs write each menu twice |
| The divider's keys and the reverse order of panes | `SplitView` has neither; `ColumnView` cannot put a pane below another |
| The menu button for a narrow window | Neither Controls nor Kirigami folds a menu bar |
| The filter that makes the pseudo-locale | A few lines under `msgfilter`; no tool both brackets and lengthens a `.po` file |
| The walks | Nothing checks a Qt Quick window for cut text, untranslated strings or contrast (stage 11's survey) |
| The code's name | One `const fn` for each enum; a derive crate would be a dependency for a handful of arms |

### Platforms not yet in the gate

| Added | Linux on amd64 | Windows |
| --- | --- | --- |
| `file-rotate` | As Linux on arm64 | Builds on `std` alone; file modes are Unix's, and the access list there is stage 62's |
| The library's build step | The same step; the amd64 commit of the SDK | Not used: the variant carries the library |
| The platform menu bar | The same code; shown on the KDE guest | The in-window bar; stage 62 shows it |
| The language tests | Run on the amd64 desktop | Not run before stage 62 |

## 7. Changes to `ARCHITECTURE.md`, the umbrella and the principles

Each is made in place, briefly, when its task lands.

| Where | Change |
| --- | --- |
| Architecture §13, Rust side | `main` shows the start window for a store that cannot be opened, with its code; only a wrong style ends the program with one line |
| Architecture §13, QML | The menus are written once and shown through the platform's menu bar where one exists; the sentence on Qt moving "Quit" by its name goes |
| Architecture §16 | A code has a stable name, shown and logged; the log file holds the program's events only; what the user is shown after a panic is the platform's own report |
| Architecture §17 | "To be measured: cold start" is replaced by the figure; the rows this stage owns name their tests |
| Umbrella §6.12 | The file dialog, the link from a message and dialogs move to stages 26, 25 and 27, each by a clause; "what the user is shown after a crash" names the platform's reporter |
| Umbrella §10, §11 | The two desktops are the amd64 desktop's GNOME and Fedora KDE under UTM; OrbStack 2.3 shows windows but no session |
| Principles, "The checks every window passes" | "In the gate" becomes the slow group (D11) |
| Principles, "macOS and Windows", and the action table | The platform's menu bar and the roles (D9); Open Log Folder's row; the sentence on "Configure Keyboard Shortcuts…" goes |
| Principles, "Widths", "Regions", components table | The divider's keys and announcement (D10); the banner row is the region "Status" and also holds notices; the tree's showing joins a window's state; the list's height when the reading pane is below; what a pane's action does where the pane is a drawer |
| Principles, "Wireframes" | The pictures and notes that show the narrow window, the regions and the account banner follow the region's new name and the dividers |

## 8. Standards

| Standard | How it is met |
| --- | --- |
| EN 301 549 V4.1.1 and WCAG 2.2, level A and AA | The version in force stays the one the principles name. This stage gives the first evidence from a running window: the walks of §5.8 answer 1.1.1, 1.3.1, 1.4.3, 1.4.4, 1.4.10, 1.4.11, 2.1.1, 2.1.2, 2.4.3, 2.4.7, 2.5.8 and 4.1.2 for the frame |
| WAI-ARIA Authoring Practices, window splitter, tree view, listbox | The divider's role and keys (D10); the keys of stage 10 stay. The splitter's value cannot be given (§12). Joins `docs/STANDARDS.md` |
| UAX #9, isolates | One function isolates a string the program did not write, in labels, spoken names and the title |
| GNU gettext's PO and MO formats, with KDE's keywords | The template and the pseudo-locale |
| KDE Human Interface Guidelines | The principles apply them; "Menus" asks a menu bar, not a hamburger menu, of a program with more than about fifteen menu actions |
| freedesktop's portals (OpenURI) | Qt calls them inside Flatpak to open the log folder; nothing of ours speaks to them |

## 9. Interface

### 9.1 Pictures

Drawn by the principles' conventions, in
[`2027-01-02-stage-12-application-shell/`](2027-01-02-stage-12-application-shell/). The
principles' pictures 1, 2, 5, 6, 7, 8, 12 and 16 stay the design of the whole window; these three
show what this stage builds of it and what it adds.

| # | Picture | File |
| --- | --- | --- |
| S1 | The main window as this stage builds it, with a notice and a focused divider | [`01-main-window.svg`](2027-01-02-stage-12-application-shell/01-main-window.svg) |
| S2 | States: the start window starting, with no account and failed; a list that failed, is empty, is loading | [`02-states.svg`](2027-01-02-stage-12-application-shell/02-states.svg) |
| S3 | The window at 320 px with the tree over the list; the same at twice the text size, with the menu button; the five menus | [`03-narrow-and-menus.svg`](2027-01-02-stage-12-application-shell/03-narrow-and-menus.svg) |

### 9.2 Notes on the pictures

In every table "—" means the part shows its own text, so its spoken name is that text.

**S1. The main window**

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `menu-bar` | Menu bar | — | None | F10; Alt with a letter on Linux and Windows. Not in the window where the platform has a menu bar |
| `toolbar` | Toolbar | The first button: "Show Mailboxes". The last: "Show Details Panel" | None | Tab; each action's shortcut |
| `notice` | Banner, and a plain label under it | The region: "Status". The close button: "Close" | The label: the log folder's path, isolated. The banner itself holds none | F6 reaches it first; Tab to Close. Closing returns focus to the region that had it |
| `mailbox-tree` | Mailbox tree and its row | A row: its name, and "expanded" or "collapsed" | The mailboxes' names | Up, Down, Left, Right, Home, End; Enter or Space opens |
| `divider-tree` | Divider between panes | "Mailboxes width" | None | Tab reaches it; Left and Right move it; Home and End; the new width is announced |
| `message-list` | Message list and its row | A row: as the principles' "What a row says", without "Replied", "Forwarded" and a count | Sender and subject of every row | Up, Down, Home, End, Page Up, Page Down; J and K when single keys are on |
| `divider-list` | Divider between panes | "Messages width" | None | As the other divider |
| `reading-pane` | A pane that is empty | — | None | F6 reaches it |
| `details-panel` | Details panel; a pane that is empty | — | None | F6 reaches it; Show Details Panel closes it and focus goes to the list |

Icons: Show Mailboxes `sidebar-expand-left`; Show Details Panel `documentinfo`; the notice
`dialog-error`; mailboxes by role as the principles' picture 1; unread a
filled dot; the flag `flag-red`; the attachment mark `mail-attachment`. The notice reads "The log
folder could not be opened. [OpenRefused]", with the folder's path in a plain label under it. The
divider between tree and list has keyboard focus. A row has two lines: the fixture's rows carry
no preview. The user has opened the details panel: at 1280 px, 71 grid units, it is closed until
asked for, and open it leaves the list its smallest width. The title is "Inbox".

**S2. States**

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `start-starting` | Loading placeholder | "Starting" | None | None |
| `start-no-account` | Placeholder message | — | None | None |
| `start-failed` | Placeholder message; a control by itself | — | None | Tab to Open Log Folder and to Quit; focus starts on the first |
| `list-failed` | Placeholder message | — | None | Tab to Reconnect; focus is on the pane when it fails |
| `list-empty` | Placeholder message | — | None in the placeholder | None |
| `list-loading` | Loading placeholder | "Loading messages" | None | None |

Icons: `dialog-error` on both failures, `mail-folder-inbox` in the empty list. Each failure shows
its words, its code in brackets and its next step. The start window's title is "zganda". A
loading list shows its placeholder only when it has nothing stored to show.

**S3. The narrow window and the menus**

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `narrow-menu-bar` | Menu bar | — | None | As in S1; the five menus fit at 320 px |
| `narrow-toolbar` | Toolbar | The button: "Show Mailboxes" | None | Tab |
| `narrow-drawer` | Mailbox tree when narrow | As the tree | The mailboxes' names | Focus moves into it when it opens. Enter or Space opens the mailbox and closes the drawer; Escape closes it; focus then goes to the list |
| `large-toolbar` | Toolbar | The first button: "Show Mailboxes". The last: "Menu" | None | Tab; F10 opens the menu button |
| `large-list` | Message list and its row | As in S1 | Sender and subject of every row | As in S1 |
| `menus` | Menu bar | — | None | Each entry's key, as drawn |

Icons: the menu button `application-menu`. At twice the text size the five menus are wider than
320 px, so the menu button holds them. The sheet of menus lists all twenty-three actions with
their keys for Linux and Windows; the macOS keys are the action table's. In the View menu the
three places of the reading pane are one exclusive group; Show Mailboxes, Show Details Panel and
Single-Key Shortcuts are checked when on.

### 9.3 Components

Every part is a row of the principles' components table. What this stage adds to that table: the
divider's keys and its announcement; the menu button; the platform menu bar beside the Controls
one. Nothing else of our own is new.

### 9.4 Calls this document makes

Each follows from a decision above or from the rule that nothing is built without a user; each is
approved with this document (D15) and can be changed before it is.

1. Show Mailboxes shows and hides the tree in a wide window, and that choice is a window's state.
2. The banner row's region is named "Status", not "Account status", since a notice is not about
   an account.
3. Dialogs driven by the view model go to stage 27, by the reasoning of D14.
4. The Edit menu comes with the first text of our own that is selected or edited (stage 23);
   until then the system's keys work in the library's fields.
5. "Configure zganda…" comes with stage 13's settings pages. Until then the settings window has
   two pages and no Settings… entry in the macOS application menu.
6. Compact Rows comes with the row's preview line (stage 20): with two lines there is nothing
   to compact.
7. The switcher comes with the second destination (stage 47).
8. Where a platform menu bar exists, the platform module's bar is used on macOS too, so that
   roles are stated. If the trial of §18 shows a shortcut firing twice there, macOS keeps
   Controls' native bar and the question returns to the developer.
9. This stage has one notice, the log folder that could not be opened, and it is the planted
   fault of the closing evidence. The core makes no request to the store after start, so a
   notice for one has no user yet.
10. When the runtime cannot start, the shell shows the start window by itself, with no core
    (§5.4).
11. Start-up failures have six codes, so that a store from a newer zganda and a file that is
    not zganda's each get their own words.
12. On macOS the menu bar is the program's and serves the active window; with no window open
    only the entries that need none work (§5.7).
13. About zganda is a page of the settings window.
14. A pane's action in a narrow window moves only the drawer, and the list's height below the
    reading pane starts at half, with 8 grid units as each pane's smallest (§5.3).

### 9.5 What stage 11's checklist found, and where it is answered

| Finding | Here | Later |
| --- | --- | --- |
| A1: toolbar, reading pane, details panel; fixed tree | Built | Search field: 33. Switcher: 47 |
| A3: narrow forms, smallest size | Built | The message as a page: 23 |
| A4: a main action visible | Show Mailboxes and Show Details Panel | New Message: 28 |
| A5: empty and loading states | Built | |
| K1, K2: actions declared once, Quit's key, the palette | Built | Enter on a row: 23. Shift with an arrow, Select All: 27 |
| K4, K5: F6; focus after a failure and a reset | Built | |
| X3: focus drawn on the list | Built | |
| X4: the row's spoken name; the mailbox row | Status words first, the date in the name, "Has attachment" | "Replied", "Forwarded": 27. The count: 34. A mailbox's unread count: 19 |
| X5: announcements | Opening a mailbox; Where Am I; failures | New mail: 31 |
| X6, X10: text size; titles | Built | The account in the title: 18 |
| L1 to L5: alignment, isolates, tooltips for cut text, measured heights, contexts | Built | |
| S3: codes and next steps | Built (§5.4) | |
| W3: the unread dot, `flag-red`, mailbox icons | Built | |
| F3, F4, F5: progress while starting; contrast of the selected mailbox; placeholders' icons, the row's icon size | Built | |

### 9.6 Evidence of accessibility and language

The walks of §5.8 over every window; the pass over AT-SPI and the macOS walk, by hand; the
checklist of the principles applied to the pictures above when this document is reviewed, and to
the built window when the stage closes.

## 10. Threats

| Requirement | How this stage meets it |
| --- | --- |
| LG-05: errors carry codes and words, never internal detail | §5.4; the walk finds a failure shown without brackets; no path or result code is shown, but for the log folder's own path |
| LG-06: sharing a log shows what will leave, and nothing leaves without the user's act | The program shares nothing: it opens the folder, and the file is plain text (D4). A test shows that Open Log Folder is the only thing the action does |
| LG-01, LG-02: nothing private is logged; fields are identifiers and closed sets | Review of every new `tracing` call; a test that a planted private value prints as `<private>` in the file |
| ST-02: every file is readable by the user only from its creation | A test of the log files' modes after creation and after a rotation |
| MD-10: a string the program did not write is shown plain | The markup test of §5.8 |
| LI-06: QML opens no link or file | The open effect is Rust's, for one closed choice; Kirigami's About page opens the program's own address, which is not mail |

**Added by the stage:**

- **The shortcut file.** The library reads and writes `zgandarc` in the user's configuration
  directory. It is the user's own file; a damaged one must not stop the program. A test starts
  the program over a file of rubbish.
- **The platform menu bar** hands menu titles and entries to another process on Plasma. They
  are our own words. The one string from mail in a menu is a window's title, a mailbox's name,
  in the macOS Window menu: it is isolated, and a native menu shows plain text.
- **The crash reporter.** KCrash is not linked, so the threat model's open item on a crash
  handed to another program closes as "not linked". The platform's report may hold memory; that
  is the threat model's accepted row.

No outbound connection is added (LG-08).

## 11. Rule conflicts foreseen, for the developer

None is certain. In each the agent stops and reports (rule 2).

| Where | What may happen | What would be asked |
| --- | --- | --- |
| Rule 12, one pull request for a stage | The stage is large | That it lands as about four pull requests at the PLAN's points, each green, as the developer allowed in stage 10 |
| `qmllint` on the library's attached properties and on `Qt.labs.platform` | A warning on a type it cannot resolve | Nothing if an import path mends it; else the narrowest setting, put to the developer |
| The QML compiler on Linux | CXX-Qt gives `qmlcachegen` no import path, so files that use the library may compile fewer functions, and the test that counts them may fail for those files | Whether that test names the files it holds to a count |
| `tracing`'s macros under the lint table | A lint fires inside a macro's expansion | Nothing expected: stage 1 tried them; else the standing question |
| `file-rotate` in `cargo deny` | A second version of a crate, or a licence not yet allowed, through `flate2` or `jiff` | The licence is added silently; a duplicate is reported |
| A shim file for the composing test | `cxx` alone may not build a `QInputMethodEvent` | A test-only file in the shim, entered in the register (§12) |
| The new bridges | Style lints in generated code | Nothing: the standing grant |

## 12. Register

Expected entries, each read from source and to be seen on a build:

| Entry | Consequence |
| --- | --- |
| Qt Quick gives a separator no value (`qaccessiblequickitem.cpp`) | A divider's width is announced after a move and cannot be asked for (D10) |
| Whether the desktop has a platform menu bar is read once, at start (`Kirigami.Settings`) | Switching Plasma's global menu on or off takes effect at the next start |
| `Qt.labs.platform` is experimental in Qt's own words | The platform menu bar rests on it, as KDE's programs do |
| The library's palette and module name use a translation domain with no catalogue | "No results found" stays English |
| No high-contrast colour scheme ships, and a test cannot ask for more contrast | The high-contrast look is by eye only |

A shim file is added only if the composing test needs one (§11). The pins of Qt and the KDE
libraries move with the new variants, so every entry of the register that names a version is read
again (rule 23).

## 13. Platforms

| What differs | macOS | Linux | Windows, on paper |
| --- | --- | --- | --- |
| The menu bar | The platform's | The platform's on Plasma with the global menu; in the window elsewhere | In the window |
| The last window closes | The program stays; the Dock opens a window | The program ends | The program ends |
| Keys | The action table's macOS column; a second binding for the panes | The Linux column | The Linux column; stage 62 |
| Where the log is | `~/Library/Application Support/zganda/log` | Under the data directory; in the sandbox, under `~/.var/app/<id>/data` | Under the local application data folder |
| Where changed shortcuts are | `~/Library/Preferences/zgandarc` | `~/.config/zgandarc`; in the sandbox, its own | `%LOCALAPPDATA%\zgandarc` |
| `kirigami-app-components` | In the variant | Built by `just platform` | In the variant |
| gettext | `zganda-platform` | The SDK | MSYS2; the step does not run |
| Reduced motion | Ours only; Kirigami's stays registered | Ours, and Kirigami's on Plasma | Ours and Kirigami's |
| What a crash leaves | The system's dialog and report | The core pattern's | Windows Error Reporting |

## 14. Evidence that closes the stage

| The umbrella asks | Shown by |
| --- | --- |
| Headless tests drive the shell by keyboard alone | Qt Quick tests that, with keys only, open a mailbox, move through every region by F6, move a divider, open the palette and run an action, open a menu and the settings window, and close each |
| A second window opens and closes without disturbing the first | A test: the first window's layout, open mailbox, current row and focus are the same after; the core's test shows each window its own state |
| A planted fault reaches the user as a banner | A shell that refuses to open the log folder: the banner shows its words and code, is announced, and the log holds the code. A store that fails a view shows the failed pane with its code the same way |
| A planted untranslated string, a clipped label and an unnamed control each fail a test | Three planted QML files, each reported by its walk; they stay in the suite |
| The developer has looked at the shell on macOS and on both Linux desktops | D8; recorded in the pull request |

**The architecture's rows.** "The interface behaves": the tests above. "Accessibility" and
"Languages and scripts", the checks: §5.8.

**New gates, each shown once to fail on a planted violation:** the four of `tracing` and
`tracing-subscriber`; `file-rotate` used by another crate; a window that is not on the list of
windows; a single key that acts while text is composed; a log file created readable by others; a
failure shown without its code.

**Measured:** cold start and memory (§5.9); the second window within 150 ms; the budgets of §17.

**Removed:** the items of §5.10, shown by a search.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Every test that opens a window: the keys, the regions, the dividers, the menus, the palette, the states, the walks under each locale and scheme, the planted QML files | Table tests of the core for every new event; the laws of the view model's comparison over the new fields; the runtime's tests of a notice, of asking again and of the open effect's reply, with a recording shell and no Qt |
| The measurements | Nothing: no figure fails them |
| The log file under a real subscriber, with rotation | The writer's bound and modes, on a small size; each logged fault seen by a recording subscriber |

## 16. Test servers

None. The stage reaches no server.

## 17. What the stage needs from the developer

- Approval of this SPEC, with the changes of §7 and the calls of §9.4.
- `file-rotate` is approved (D6). No other dependency is proposed.
- The platform session's new digests, before the first task.
- The word to set up the Fedora KDE 45 guest in UTM, when the PLAN reaches it.
- A decision under §11, only if one comes true.
- At the stage's end: the look on the three desktops, the slow group on the Linux amd64
  desktop, and the Windows workflow on request.

## 18. Left to the PLAN

- The order of tasks and the points at which a pull request is raised. Seven trials come first,
  since each can change this design: the new variants and the Linux build step under the whole
  gate; an action of the library bound in two windows under `qmllint` and the QML compiler; a
  platform menu entry whose shortcut does not fire twice, and one menu bar that serves every
  window and none, on macOS; a single key that is off
  while single keys are off, which the library has no switch for; saving in the shortcut editor
  as a page of our window, where the library's own save expects a dialog; and the application's
  font changed while a window is open, with Kirigami's units following.
- The names of every type, event, property and file.
- The exact sentences and the code names of §5.4.
- The size at which the log file rotates, and the fields of each logged event.
- The steps of the text size, and the sample string the row height is measured from.
- How the shell objects carry the layout, the notices and the text size to QML.
- How a window learns the open mailbox's name for its title.
- The list of Kirigami's and Qt's own strings that the untranslated-string walk lets through,
  each with its origin.
- How the test program chooses a language, a direction, a colour scheme and a font before a
  window loads, and how it fetches the pinned fonts.
- How the composing test sends its event, with or without a shim file.
- The recipe that measures start-up, and what marks the first frame of a window with rows.
- Which of stage 10's Qt Quick tests are kept, and which are rewritten over the new window.
