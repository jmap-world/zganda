# Trials of the application shell

What was built to settle a question of the design: on which machine, by which command, and what it
showed.

## The action library on Linux

KDE's Flatpak SDK does not carry `kirigami-app-components`, so `just platform` builds it inside the
SDK, as a shared library, into `build/platform/app-components/`, from the archive `platform.toml`
pins at commit `f5fc86e`. The archive GitHub serves for that commit and the one invent.kde.org
serves are the same bytes (SHA-256 `ce85df55…`), which is also the pin in `zganda-platform`.

Command, on each machine: `just platform`, then `just in-platform ci`; and for the imports alone,
`just in-platform build` and `target/debug/zganda-test-qml -input
crates/shell/tests/qml/tst_platform.qml`, inside the SDK, offscreen.

| Machine | Result |
| --- | --- |
| `zganda-linux` (OrbStack on Mac17,7, Ubuntu 26.04, arm64), SDK 6.12 | Before the build step, the test fails: `org.kde.kirigami.actioncollection` and `org.kde.kirigami.settings` are not installed, while `org.kde.kitemmodels` and `Qt.labs.platform` import from the SDK. With it, the library builds with no patch and installs three QML modules (`actioncollection`, `settings`, `settings.private`); `libKirigamiActionCollection.so` and both plugins carry a `RUNPATH` to the prefix's `lib`, so no `LD_LIBRARY_PATH` is needed; `test_the_libraries_import` passes. Every recipe of `ci` passes but `workflows`, which was not run: the machine has no GitHub token |
| The Linux amd64 desktop, SDK 6.12, GCC 16.2.0 | The library builds in `just platform` (15 s in all), and a second run builds nothing; `just in-platform ci` passes whole (1215 passed, 6 skipped); `test_the_libraries_import` passes |

## Qt, Kirigami and the action library in use

Each was a throwaway file, kept out of Git. "Linux" is `zganda-linux` as above, in the SDK,
offscreen, with Qt 6.12.1; "the host" is Mac17,7, macOS 26.7.3, arm64, with the pinned debug variant
(Qt 6.12.1, static). Every program ran with its home, data and configuration directories in a
temporary directory; nothing appeared in `~/Library/Preferences`. The command was `zganda-test-qml
-input target/trials/<name>`, with `QT_QPA_PLATFORM=offscreen`, unless one is named. What uses the
action library ran on Linux here; the next part repeats it on macOS.

| Question | Answer |
| --- | --- |
| An action bound in two windows | Works; two conditions on how it is declared and linted |
| A platform menu entry on macOS | One key press runs it once; the menu item owns the key |
| A single key that is off | The instance's alternate `Shortcut`, disabled, works |
| Saving in the editor as a page | Confirmed broken, and mended by our module; the editor has other faults |
| The font changed while a window is open | **Contradicts the design:** `gridUnit` is always 18 |
| `SplitView` | Gives up width in the principles' order; dividers come last in the Tab order |
| The messages binding | Builds and is seen by `ignoreWarning`; an error is not |

### An action bound in two windows

Linux, `actions`: a singleton with one `ActionCollection`, and two windows that each hold
`Kirigami.Action`s bound to it.

- **Each window has its own instance.** Triggering one, or pressing its key in the active window,
  ran that window's handler alone. With `enabled` false in one window, the key did nothing there and
  still worked in the other.
- **The singleton must exist before the first window.** With an instance whose `shortcut` binding
  read the singleton, and nothing that had made the singleton first, the program aborted:
  `collection name message already present`. Naming the singleton before a window was made cured it.
  The likely cause, read from the source and not traced: declaring a collection updates the
  instances bound to it at once, so such a binding asks for the singleton while it is still being
  made, and it is made twice.
- **`qmllint` resolves the attached properties** with the gate's import paths: no warning names
  them. It does not see that a QML file of ours is a singleton: `Type Actions not declared as
  singleton in qmldir but using pragma Singleton [import]`. It compares a file by its path, and the
  module's `qmldir` lists the copies CXX-Qt exports, not the sources. No lint setting is needed for
  either of these, each of which passes:
  - lint the exported copies, by absolute path (`<gate
    export>/qml_modules/org/zganda/shell/qml/*.qml`). A planted unqualified name was caught. The
    root's `.qmllint.ini` then applies in place of the window's, which adds `Shadow`;
  - a `qmldir` beside the sources with the singletons in it, and the sources by absolute path. It
    keeps the window's settings, and lists the singletons twice.

  `qmllint -M org.zganda.shell` is no answer: it passed with the planted fault. A file that uses a
  singleton must import `org.zganda.shell`.
- **No function compiles on Linux** in either file (`compiled_function_count` is 0 for both), so
  `every_file_has_functions_in_cpp` fails for them; the six files of today have 1 to 31. Run by hand
  with the library's import path, which CXX-Qt cannot give, `qmlcachegen` compiled 10 functions of
  the singleton and still none of the window, whose neighbours it could not find in that run.

Changes Task 12 (the first singleton: how `lint` names the files) and Task 16 (the order of making;
the test that counts functions).

### A platform menu entry, on macOS

The host, real windows: `target/trials/menus/drive.sh both` and `… menu`, which start the shell's
program on a file of its own, with `setQuitOnLastWindowClosed(false)`. One `Qt.labs.platform`
`MenuBar` belongs to the program; keys were sent through System Events only while the trial was in
front.

- **A key fires once,** both where the window's action has the same key and where it has none: ⌃⌘A
  and F6 each gave one call of the menu item and, through it, one of the active window's action. The
  window's own shortcut for the key did not run beside it.
- **The menu item owns the key.** The window's instances need no `Shortcut` there. A bare J, which
  is in no menu, still reached the window's own `Shortcut`.
- **One bar serves both windows,** acting on the active one, and stays when both are closed. Entries
  that need a window were then disabled and their key did nothing; ⌘N made a new window.
- **Roles hold.** About and Quit were in the application menu and worked there; "Configure Keyboard
  Shortcuts…", with `NoRole`, stayed in Settings. A menu left with no entry, as Help with About
  alone, is not shown.
- **Not tried:** whether the shortcut editor can record a key that a menu item owns, since the menu
  sees it first. It needs the action library on macOS.

Task 17 is built as planned.

### A single key that is off

Linux, `actions`. The first way works, so the second was not tried:

```qml
alternateShortcut.enabled: next.enabled && (singleKeys
        || !next.alternateShortcut.sequences.some(sequence => String(sequence).length === 1))
```

J did nothing while off and acted while on; the primary key, and an alternate with a modifier, acted
in both states. The editor shows J while off. Changed to N through the editor's model, N obeyed the
switch and J stopped; changed to a key with a modifier, it acted at once.

**A bare letter recorded as the primary key acts while single keys are off.** The same condition on
the instance's `shortcut` holds from the next change of the switch and in windows made later, but
not in a window that is open when the editor saves, since the library writes the property itself.
Changes Task 16, and Task 18 if the developer wants this closed.

### Saving in the editor as a page of our window

Linux, `settings`: a `SettingsView` in a `Kirigami.ApplicationWindow` that is not modal, with bare
letters allowed.

- **The library's module:** Save stored the key, then `ShortcutsEditor.qml:264: TypeError: Property
  'closeDialog' … is not a function`.
- **A module of ours,** whose page is the library's editor with a `closeDialog` function, saved with
  no such error.
- **`SettingsView` itself raises a `TypeError` each time it opens,** whichever module it holds:
  `SettingsView.qml:307`, `scrollablePageData` is not a property of a `Page`. The view is drawn
  complete.

By keyboard alone:

| Part | Reached |
| --- | --- |
| List of actions, filter, Save, Reset | By Tab. Up and Down move in the list; Space opens a row, Return does not |
| List of settings pages | **Not by Tab, nor by Down from the search field,** which raises a `TypeError`. Typing a page's name in the search field and pressing Return opens it |
| The dialog of a key that was changed before | The recorder and Clear, by Tab; a bare K was recorded and saved |
| The dialog of a key at its default | **Close and Reset only.** "Default" and "Custom" are radio delegates, which take no focus, and the recorder is disabled until "Custom" is chosen: the key cannot be changed without a pointer |

Changes Task 18, after the developer's answer. The gap is not in SPEC §12.

### The application's font changed while a window is open

The host, offscreen, `font`: the application's font from 9 to 18 points through
`QGuiApplication::setFont`, and back.

| Followed in the open window | Did not |
| --- | --- |
| `Theme.defaultFont`; the font of a Controls label and of a Kirigami heading; `iconSizes.sizeForLabels` (14 to 22 px) | The font of a button, a tool button, a text field, a list row, a menu bar, a menu item and anything in a popup; a plain `Text` |

- **`Kirigami.Units.gridUnit` stayed 18,** in the open window and in one made later: Kirigami sets
  it to a constant (`src/platform/units.cpp`), and nothing in QML can set it. The spacings and the
  other icon sizes are constant too. So widths and narrow thresholds in grid units do not grow with
  the text, which the principles and SPEC §5.6 take for granted; making new windows does not help.
- **One binding mends the controls:** `font: Kirigami.Theme.defaultFont` on the window. Every item
  in the right column but the plain `Text` then followed without a restart (a row from 36 to 43 px),
  and came back.
- **`Theme.smallFont` does not follow** the application's font, in any window.
- `cxx-qt-lib` has `set_application_font` and no setter of a font's size in points. The font's text
  form (`to_string`, `from_string`) holds it as the second field, a fraction allowed: 9.9 was kept.

Changes Tasks 12, 13 and 15, after the developer's answer.

### `SplitView`

The host, offscreen, `split`: four panes with the principles' widths, the third filling (px, at 18
px to the unit).

| Window | Tree | List | Reading pane | Details |
| --- | --- | --- | --- | --- |
| 1500 | 270 | 396 | 534 | 288 |
| 1380 | 270 | 378 | 432 | 288 |
| 1280 | 260 | 288 | 432 | 288 |
| 1200 | 180 | 288 | 432 | 288 |
| 1280, details closed | 270 | 396 | 606 | — |

- **Panes give up width in the principles' order:** the reading pane to its smallest, then the list,
  then the tree. Below the sum of the smallest widths the last pane runs out of the window.
- **Closing the fourth pane returns the others' widths,** and so does widening the window: the
  preferred widths are never written by the shrinking. A drag and a key do write them.
- **Handles come last in the Tab order,** after the content of all four panes, not between the panes
  they part.
- **There are three handles,** the third between the reading pane and the details panel, whose width
  is fixed. It must take no focus and give no name.
- **A handle with `Accessible.Separator`** is a node of that role with its name, beside the panes
  and after them, and with an empty value.

Changes Task 12: the third handle, and the place of the dividers in the Tab order.

### The messages binding

The host, `messages`: a `tracing_subscriber` layer that calls `cxx-qt-lib`'s `qt_message_output`,
with `tracing` 0.1.44 and `tracing-subscriber` 0.3.23 added for the trial only.

It builds at the pinned revision. A forwarded warning is matched by `ignoreWarning` and by
`failOnWarning`, and its target is the message's category. **An error forwarded as critical is not
matched by `ignoreWarning`,** which takes warnings alone, and Qt Quick Test has no other way to
expect one; it does make a test with a matching `failOnWarning` fail. Changes Task 7's tests: an
expected error is checked otherwise, as from a child's standard error.

## The static variants with the action library, on macOS

The host as above, with the variants of `zganda-platform`'s commit `fbaf49d` (Qt 6.12.1, Frameworks
6.33.0, `kirigami-app-components` at `f5fc86e` without our patch), debug and release.

| Question | Answer |
| --- | --- |
| The libraries import | Yes: `test_the_libraries_import` fails with the older variant, whose modules are not installed, and passes with these, in debug and in release |
| A Persian program is laid out from right to left | Yes, with `LANGUAGE=fa` alone: `test_persian_lays_out_right_to_left` fails with the older variant and passes with these, in debug and in release |
| The loaders of the KDE libraries' Qt catalogues are in the program | All six the link line names: KArchive, KConfig, KCoreAddons, KWindowSystem, Kirigami and qqc2-desktop-style (`nm`). With `locale/` beside the program Kirigami's words are German under `LANGUAGE=de` |
| An action bound in two windows, and a single key that is off | As on Linux (`actions`, 5 passed) |
| The editor as a page, by keyboard | The same faults as on Linux (`settings`, 11 passed): the two `TypeError`s, the list of pages out of reach, and Close and Reset alone in the dialog of a key at its default |
| A key of a menu item, with the action library | One press gives one call of the menu item and, through it, one of the active window's action |
| **Whether the editor can record a key a menu item owns** | **No.** While the library's recorder waited, ⌃⌘A, which a `Qt.labs.platform` menu item held, ran the menu item and was not recorded; ⌃⌘K, in no menu, was recorded |
| **Functions compiled in a file that binds a library action** | **None when the action is a `Kirigami.Action`,** as on Linux; the singleton that declares the actions has 5. `qmlcachegen --verbose` says why: the type's base, `QQC2.Action`, is of a style chosen at run time. With a `Controls.Action` bound in the same way, every binding of the trial's file compiled |

The menu trial opened real windows, by `target/trials/menus2/drive.sh`, and sent its keys only while
the trial was in front.

On `zganda-linux`, `test_persian_lays_out_right_to_left` fails while Flatpak holds the SDK's
catalogues for English alone, so `/usr/translations/qtbase_fa.qm` is a link to nothing. The same
program passed there when a `qt.conf` beside it named the Persian catalogues of the macOS variant.

Two consequences for what is built on this: the menu's items must give up their keys while the
editor records, or a key in use in the menus cannot be given to another action; and
`every_file_has_functions_in_cpp` fails for a file whose bindings all go through `Kirigami.Action`,
on macOS too.
