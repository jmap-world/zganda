# The window frame and its actions, from what exists

Read 2027-01-02. Nothing was built or run: every fact is from source or documents. Short paths:
**AC:** `kirigami-app-components` at `f5fc86e`, `src/`; it is in neither `references/` nor
`build/platform/`, so it was read from the invent.kde.org archive of that commit, whose SHA-256
(`ce85df55…`) equals the one `zganda-platform` pins (`pins/kde.toml`). **Qt:**
`references/ref-docs/qt/`; **K:** `references/ref-docs/kde/`; **P:**
`build/platform/macos-arm64-debug/`; **ZP:** the sibling checkout `../zganda-platform/`.

## Findings that change the plan

1. **The pinned macOS variant has neither library.** P: has no `org/kde/kitemmodels`, no
   `kirigami/actioncollection`, no `kirigami/settings`, no `KF6ItemModels` package. ZP's main
   builds both (`pins/kde.toml`), so `platform.toml` must move to newer variants.
2. **Kirigami's window already binds Quit.** `ApplicationWindow` has an application-wide
   `Shortcut` on `StandardKey.Quit` that closes the window (K: `kirigami/src/controls/
   AbstractApplicationWindow.qml:176`, `:285`). A second Quit action on Ctrl+Q makes the key
   ambiguous. Each window needs `quitAction.enabled: false`.
3. **`SplitView` does not mirror.** `qquicksplitview.cpp` never reads a mirrored state.
4. **Saving in the settings view's shortcut page looks broken** (section 1).
5. **macOS menu roles by text only work in English and where Qt's own translation matches**
   (section 5).

## 1. `kirigami-app-components`

**Declare.** `import org.kde.kirigami.actioncollection as AC`. `ActionCollection` has `name`,
`text` (the section heading) and `ActionData` children. `ActionData` is a `QAction`: `name`,
`text`, `icon.*`, `toolTip`, `checkable`, `actionGroup`, `data`, `defaultShortcut`,
`defaultAlternateShortcut`, `action` (AC: `actioncollection/actiondata_p.h`). A second collection
of one name is `qFatal`; a destroyed one is removed; the registry is process-wide
(AC: `actioncollections.cpp`).

**Bind.** The attached properties `AC.ActionCollection.collection` and `.action`, on a
`Kirigami.Action`. The instance takes text, icon, tooltip, checkable, checked, enabled, visible,
the primary shortcut and, through its own `Shortcut`, the alternate (K: `kirigami/src/controls/
Action.qml`). The attached object is not bound to a window: a window's instance is the one
declared inside it, and the palette finds the window by walking the instance's QObject parents
(AC: `actionmodel.cpp`, `ActionInstancesRole`). The menu bar, toolbar and context menu all take
that one instance.

Use `Kirigami.Action`, never `Controls.Action`: the library writes a plain action's primary
shortcut only (no alternate), and the palette's filter asks for `visible`, which a plain action
lacks, so it would never list it (AC: `actiondata.cpp` `syncDown`; `qml/ActionsExplorer.qml`).

**Worked example** (not run). `Actions.qml`, a QML singleton so that each engine declares the
collections once (CXX-Qt's `QmlFile` has `.singleton(true)`,
`cxx-qt/crates/qt-build-utils/src/qml/qmlfile.rs:31`):

```qml
pragma Singleton
import QtQuick
import org.kde.kirigami.actioncollection as AC
import org.kde.ki18n

QtObject {
    readonly property AC.ActionCollection message: AC.ActionCollection {
        name: "message"
        text: KI18n.i18nc("@title:group", "Message")
        AC.ActionData {
            name: "archive"
            text: KI18n.i18nc("@action", "Archive")
            icon.name: "archive-insert"
            defaultShortcut: Qt.platform.os === "osx" ? "Meta+Ctrl+A" : "Ctrl+Shift+A"
            defaultAlternateShortcut: "E"
        }
    }
}
```

The window, instantiated once per window, so that two windows have two instances:

```qml
Kirigami.ApplicationWindow {
    id: window
    quitAction.enabled: false

    Kirigami.Action {
        id: archive
        AC.ActionCollection.collection: "message"
        AC.ActionCollection.action: "archive"
        enabled: window.canArchive          // per-window state stays on the instance
        onTriggered: window.archiveRequested()
    }
    menuBar: Controls.MenuBar {
        Controls.Menu {
            title: KI18n.i18nc("@title:menu", "Message")
            Controls.MenuItem { action: archive }
        }
    }
    header: Controls.ToolBar {
        contentItem: Kirigami.ActionToolBar { actions: [archive] }
    }
    Controls.Menu { id: rowMenu; Controls.MenuItem { action: archive } }   // rowMenu.popup()
    AC.ActionsExplorer { id: palette }                                     // palette.open()
}
```

Something must reference `Actions` (e.g. `readonly property var declared: Actions.message`):
the attached property knows only the string and does not create the singleton. Instances rebind
when a collection appears later (AC: `qmlactioncollection.cpp`).

Per-window state (`enabled`, `checked`, `checkable` of the reading pane's place) goes on the
instance. A `checkable` `ActionData` shares one `checked` across windows.

**Defaults by platform.** No per-platform property: bind the string on `Qt.platform.os`, as
above. In strings `Ctrl` is ⌘ and `Meta` is ⌃ on macOS. A `StandardKey` value is accepted but
gives Qt's *first* binding only (`QKeySequence(StandardKey)`), which for Close on Windows is
Ctrl+F4, not the Ctrl+W of the principles (`stage-11/second-read.md`, row 9).

**Two bindings.** `defaultShortcut` and `defaultAlternateShortcut`; there is no third. Next Pane
on macOS is `"F6"` plus `"Ctrl+Shift+]"`. A change of `defaultAlternateShortcut` after start is
not applied to the live shortcut (`actiondata.cpp`, `setDefaultAlternateShortcut`), so the
"single keys on" setting cannot be done by binding it. See the choices at the end.

**Palette.** `AC.ActionsExplorer` (a `Kirigami.SearchDialog`); `open()`. Its `actionWindow`
defaults to the window it is declared in.

**Shortcut editor.** Three ways:
- `pageStack.pushDialogLayer(Qt.createComponent("org.kde.kirigami.actioncollection",
  "ShortcutsEditor"), {allowModifierlessShortcuts: true}, {modality: Qt.NonModal})`. The
  default is window-modal, application-modal on macOS (K: `kirigami/src/controls/PageRow.qml:330`).
- `org.kde.kirigami.settings`: a `SettingsView` with `modules: [ShortcutsSettingsModule {
  allowModifierlessShortcuts: true }]`, as `pageStack.initialPage` of our own non-modal
  `Kirigami.ApplicationWindow` (its `window` is `Window.window`).
- `ActionCollectionManager`: not wanted (stage 11).

`allowModifierlessShortcuts` (default false) is on `ShortcutsEditor` and on the module. Without
it a bare letter does not finish a recording.

**Fault read in the second way.** The editor's Save calls `root.model.save()` then
`root.closeDialog()`. Kirigami defines `closeDialog` only on pages opened by `pushDialogLayer`
(K: `PageRow.qml:307-365`); a module's page is pushed on the view's page stack. Save would store
the keys and then raise a TypeError. A module of ours whose `page` is a `ShortcutsEditor` with a
`function closeDialog()` added would cover it. Confirm by a run.

Also: the module's `name` and the palette's "No results found" use the translation domain
`kirigami-actioncollection`, which has no catalogue, so they stay English (set `name`
ourselves; the palette text cannot be set). The editor itself uses the right domain.

**Storage.** `KSharedConfig::openConfig()`, file `<applicationName>rc`, groups
`[Shortcuts][collection][action]`, keys `Shortcut`, `AlternateShortcut`, removed when equal to
the default (`actiondata.cpp`). The shell sets no application name, so it is the program's name.

| System | Place (Qt `GenericConfigLocation`) |
| --- | --- |
| Linux | `~/.config/zgandarc` |
| Flatpak | `~/.var/app/<app id>/config/zgandarc` (<https://docs.flatpak.org/en/latest/sandbox-permissions.html>) |
| macOS | `~/Library/Preferences/zgandarc` |
| Windows | `%LOCALAPPDATA%\zgandarc` |

Sources: Qt: `qtbase/src/corelib/io/qstandardpaths_{unix,mac.mm,win}`. It is written when the
application object goes (`qAddPostRoutine`, K: `kconfig/src/core/ksharedconfig.cpp:45`).
**Tests** write their own `zganda-test-qmlrc` in the user's real place unless they set
`XDG_CONFIG_HOME` (Linux) or `QStandardPaths::setTestModeEnabled` (macOS `~/.qttest`); nothing in
the shell does either today.

## 2. The Linux build step

- **Needs** (AC: `CMakeLists.txt`): CMake, ECM ≥ 6.20, Qt ≥ 6.8 Quick, Widgets,
  QuickControls2; KF6 ≥ 6.29 Config, GuiAddons, KirigamiPlatform, ItemModels, I18n; the QML
  modules `org.kde.ki18n` and `org.kde.kitemmodels`. All in `org.kde.Sdk//6.12`: stage 11 built
  and tested it there (`stage-11/app-components.md`, sections 2 and 6).
- **Build** inside the sandbox, through `bun tools/sdk.ts run --`: `cmake -G Ninja
  -DBUILD_SHARED_LIBS=ON -DBUILD_TESTING=OFF -DCMAKE_INSTALL_PREFIX=<repo>/build/platform/...`,
  build, install. The checkout is visible inside, so a prefix under `build/` works.
- **Where:** in `tools/sdk.ts fetch` (what `just platform` runs on Linux): fetch the pinned
  archive, check the SHA-256, build, stamp with the library's commit and the SDK's commit;
  `check` refuses a stale stamp, so `_platform-current` covers it. CI needs it in its cache key.
  Neither ZP's patch is needed for a shared build into its own prefix.
- **Run time:** `StartupPaths::compiled_in` gives one QML directory, Qt's
  (`crates/shell/src/lib.rs:91`, `ZGANDA_SHELL_QT_QML` from `build.rs` `link_shared`). It needs
  the prefix's `lib/qml` too. The plugin carries a `RUNPATH` to the prefix's `lib` (stage 11).
- **`qmllint`:** one more `-I <prefix>/lib/qml` in the `lint` recipe (`justfile:220`).
- **QML compiler:** CXX-Qt runs `qmlcachegen` with `-i <qmldir>` and `--resource` only, with the
  environment cleared (`cxx-qt/crates/qt-build-utils/src/tool/qmlcachegen.rs`). It offers no
  import path, so on Linux bindings that need the library's types are likely left to the JIT.
  On macOS and Windows the module is under Qt's own `qml/` and resolves. Not confirmed; the
  shell's `compiled_function_count` would show it.
- Packaging later: a module in the Flatpak manifest, as NeoChat has (stage 11, section 5).

## 3. KItemModels and the probe on macOS

Not in the unpacked variant (finding 1). ZP names: package `KF6ItemModels` (6.33.0), QML module
`org.kde.kitemmodels`, plugin target `KF6::itemmodelsplugin` (ZP's patch). ZP's consumer notes
(`docs/CONSUMING.md:344-355`) and its smoke probe ask for, in `crates/shell/probe/CMakeLists.txt`:

```cmake
find_package(KF6ItemModels REQUIRED)
find_package(KF6KirigamiAppComponents REQUIRED)
find_package(KF6CoreAddons REQUIRED)   # a module its QML imports
```

with `find_package(KF6Kirigami)` and `KF6Sonnet`, which are there. No `target_link_libraries`
line: the import scanner links the plugins of the modules our QML imports once their packages are
found. ZP's patches make the static package find Qt Quick, QuickControls2, KConfig, GuiAddons
and I18n itself. A `QtQuick.Dialogs` import is picked up by the same scan (module in P:).

## 4. Panes and dividers

**`Controls.SplitView`** (Qt: `qtdeclarative/src/quicktemplates/qquicksplitview.cpp`):
- One `handle` component between panes; `SplitHandle.hovered`/`.pressed`. The desktop style's is
  a painted splitter with a wider hit area (K: `qqc2-desktop-style/org.kde.desktop/SplitView.qml`).
- Per pane `minimum`, `maximum` and `preferred` width and height, one `fillWidth` pane.
- **It shrinks for us:** when the panes do not fit, after the fill pane has reached its minimum it
  reduces the others "from right to left" to their minima (`limitAndApplySizes`), without
  overwriting preferred sizes. For a flat `[tree, list, reading (fill), details]` that is the
  principles' order (details is fixed, then the list, then the tree) with no code, and widths
  return when the panel closes. Not run.
- `saveState()`/`restoreState()` hold preferred sizes in pixels as CBOR. The principles keep
  widths in grid units in the store, so save `preferredWidth / gridUnit` instead.
- `orientation` switches an inner split between "beside" and "below".
- **No mirroring** (finding 3). Right-to-left needs the children in reverse order, which also
  reverses the shrink order, so that needs a few lines of ours.
- **Keys:** none built in, but `handle` is our component, so `activeFocusOnTab: true` and
  `Keys.onLeftPressed`/`Right`/`Home`/`End` can set the neighbour's `preferredWidth`. The handle
  is not told its index; it finds its pane by comparing positions (about 15 lines). Where the
  handles fall in Tab order is not confirmed.

**WAI-ARIA window splitter** (<https://www.w3.org/WAI/ARIA/apg/patterns/windowsplitter/>; not
under `references/ref-standards/`): focusable `separator` named as the primary pane, with value,
minimum and maximum; arrows move it; Enter collapses and restores; Home, End and F6 optional.
The page says the pattern's review is unfinished. Qt: `Accessible.Separator` becomes a splitter
on macOS, a separator on Windows and AT-SPI (the `Splitter` role is worse on all three:
`qcocoaaccessibility.mm:123,149`, `qwindowsuiautils.cpp:112,153`). Qt Quick gives a value only
to Slider, SpinBox, Dial, ScrollBar and ProgressBar (`qaccessiblequickitem.cpp:731`), so the
splitter's value cannot be given under the separator role.

**`Kirigami.ColumnView`** (K: `kirigami/src/layouts/`): columns with min, max, preferred width,
pointer resize, `savedState`, Fixed/Dynamic/Single modes with a ready one-column page for narrow
windows, and right-to-left by the application's layout direction. No keys
(`ColumnViewSeparator.qml` is a `MouseArea`), columns are side by side only, so "reading pane
below the list" cannot be done, and there is no shrink order.

**KDE programs** (master archives, 2027-01-02): NeoChat uses `ColumnView` `DynamicColumns` with
`interactiveResizeEnabled`; Merkuro Mail uses the page stack and its `defaultColumnWidth`;
Tokodon a resizable drawer and a single column; Kasts a single column. None uses `SplitView`.

**Fit:** `SplitView`, with the tree and the details panel as drawers when narrow and the
message-as-a-page below 50 units ours (hide the reading pane, show it over the list).
`ColumnView` gives that last part free but fails "below" and the shrink order.

## 5. Menus

**Roles** (Qt: `qtbase/src/plugins/platforms/cocoa/qcocoamenuitem.mm:180-300`). Every native Quick
menu item is given `TextHeuristicRole` (`qquicknativemenuitem.cpp:192`), and neither `MenuItem`
nor `Action` has a role property. Matched without case, after removing `&`: starts or ends
"About"; starts "Config", "Preference", "Options", "Setting", "Setup" (Preferences); starts
"Quit", "Exit"; equals "Cut", "Copy", "Paste", "Select All". Each word is tried untranslated and
through Qt's `QCocoaMenuItem` translation. **Only direct items of a menu-bar menu are looked at**
(depth test in `sync()`): an item in a submenu is never moved.

- "Settings…" (starts "Setting"), "About zganda" and "Quit" move as wanted, in English.
- "Configure Keyboard Shortcuts…" would be taken. Either put it in a submenu, or word it
  differently on macOS ("Customize Keyboard Shortcuts…").
- **In other languages** the item moves only if our text starts with Qt's translation of the
  word. KI18n loads Qt's `qtbase_` catalogues at start (K: `ki18n/src/i18n/main.cpp`); whether a
  static build finds them, and whether they match KDE translators' wording, is not confirmed.
- `Qt.labs.platform` `MenuItem` has a `role` (`PreferencesRole`, `NoRole`, …) and is in P:, but
  it is a second menu API with its own `MenuBar` and takes no `Action`. It is not needed for
  English. A labs menu bar only on macOS would mean writing every menu twice.

**Window menu:** an ordinary `Controls.Menu` titled "Window" before Help, with Minimize, Zoom and
the windows from an `Instantiator`. Qt registers a hidden menu of its own as `NSApp.windowsMenu`
(`qcocoamenubar.mm:345-375`), so AppKit's automatic entries go there, not into ours.

**Too wide a menu bar:** neither `Controls.MenuBar` (no overflow in `qquickmenubar.cpp`) nor
Kirigami turns one into a button. `Kirigami.GlobalDrawer` with `isMenu: true` is a hamburger fed
by actions, a second listing of the menus. Less code: a `ToolButton` with a `Menu`, and move the
same `Menu` objects between them (`MenuBar.takeMenu`, `Menu.addMenu`) when
`menuBar.implicitWidth` exceeds the window. Not run. macOS never needs it.

## 6. The last window

- Qt: `quitOnLastWindowClosed` is true on every platform (`qguiapplication.cpp:210`, `:3937`).
  The shell relies on it (`ClientWindow.qml`, `onClosing`).
- macOS: AppKit asks the delegate `applicationShouldTerminateAfterLastWindowClosed`, and a false
  answer keeps the program running
  (<https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminateafterlastwindowclosed(_:)>);
  Mail and other document-less Mac programs stay. That last is common knowledge, not read here.
- KDE's Kirigami programs: no macOS case. NeoChat's function of that name only manages the tray
  icon (`src/app/controller.cpp:261`); Kasts quits on close (`Main.qml:331`); Tokodon's
  `applicationStateChanged` handler is Android-only.
- **Re-opening from the Dock needs no C++.** `applicationShouldHandleReopen` calls
  `handleApplicationStateChanged(ApplicationActive, forcePropagate)`
  (`qcocoaapplicationdelegate.mm:293`), which emits `applicationStateChanged` even when already
  active (`qguiapplication.cpp:4072`); QML sees it as `Application.onStateChanged`
  (`qquickapplication.cpp:225`). Open a window when the state is active, none is open and one was
  closed before. Cmd+Tab to the program looks the same from QML. Not run.
- To stay running: `QGuiApplication::setQuitOnLastWindowClosed(false)` on macOS, declared in a
  bridge like `QApplication::setStyle` (cxx-qt-lib does not bind it). With no window the menu bar
  is the system's bare one, so the Dock is the way back, and Quit must still stop the runtime.

## 7. Reduced motion

| Source | macOS | Windows | Linux |
| --- | --- | --- | --- |
| `Qt.styleHints.accessibility.motionPreference` (6.12) | yes, `qcocoatheme.mm:536` | yes, `qwindowstheme.cpp:683` | portal, through the GNOME and KDE themes |
| `Kirigami.Units` durations (desktop style's plugin) | **no** | yes, `SPI_GETCLIENTAREAANIMATION` | `AnimationDurationFactor` from KConfig |

Sources: Qt: `qtbase/src/gui/platform/unix/qgnomeportalinterface.cpp`, `qkdetheme.cpp`; K:
`qqc2-desktop-style/kirigami-plasmadesktop-integration/{animationspeedprovider,
plasmadesktopunits}.cpp`. `Kirigami.Settings` has nothing for it, and nothing in Kirigami reads
Qt's hint (stage 11). The property is in P:'s `qmltypes`.

How far QML reaches: `Units.*Duration` are **read-only** in QML (`platform/units.h:185-227`).
`pageStack.columnView.scrollDuration` is writable; our own animations can read the hint. Dialog,
drawer, popup, passive-notification and page transitions cannot be covered from QML. The plugin's
Unix path reads `[KDE] AnimationDurationFactor` of the application's config or `kdeglobals` once
at start, so on macOS the shell could write 0 there when Qt reports reduced motion; that needs a
KConfig write (no Rust binding), leaves the value in the file and does not follow a live change.
Whether the host's `kdeglobals` reaches a Flatpak was not confirmed; GNOME's setting does not
reach `Units`.

## 8. Opening a link; file dialogs

| Way | Callable from | Notes |
| --- | --- | --- |
| `Qt.openUrlExternally` | QML | Against §13 |
| `QDesktopServices::openUrl` | Rust | cxx-qt-lib does not bind it; one bridge declaration, as in `kde.rs`. No shim C++ |
| KIO `OpenUrlJob` | C++ | Not in the variant; large dependency chain (K: `kio/CMakeLists.txt`). Drop |

- **Qt refuses no scheme**, only an invalid URL (`qdesktopservices.cpp`). On Windows it is
  `ShellExecute` (`qwindowsservices.cpp:188`), so a `file:` URL of a program would run it; macOS
  hands any URL to `NSWorkspace`. The core must allow-list (`https`, `http`, `mailto`).
- **Flatpak:** Qt calls the OpenURI portal (`mailto` goes to the Email portal), local files
  through `OpenFile`; the portal refuses `file:` in `OpenURI`
  (<https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.OpenURI.html>).
  Qt falls back to launching a program if the portal call fails
  (`qdesktopunixservices.cpp:558-575`).
- **File dialog:** `QtQuick.Dialogs` `FileDialog` is in P: (with its Qt Quick fallback,
  `quickimpl`) and in Qt in the SDK. Native on macOS and Windows; in Flatpak Qt puts the
  `xdgdesktopportal` theme first (`qguiapplication.cpp:1383`). Offscreen gets the fallback.
  From Rust, `QFileDialog`'s static calls block in a nested event loop and the object form needs
  signals (shim). So QML shows it, on a request from the view model, and returns the URL as an
  intent. It opens no file, so §13 holds.

## 9. Breeze light and dark

- **Today:** `KColorSchemeManager::instance()` at start (`crates/shell/src/lib.rs:189`). Off
  Plasma it applies `BreezeLight` or `BreezeDark` after `QStyleHints::colorScheme`, and follows
  changes (K: `kcolorscheme/src/kcolorschememanager.cpp:140-260`). Both are embedded in the
  library as Qt resources (`src/CMakeLists.txt:20`), so no file need be installed.
- **Switching in a test:** there is no environment variable. `QStyleHints::setColorScheme` is a
  request to the platform theme, which the base theme, so offscreen, ignores. Use
  `KColorSchemeManager::activateSchemeId("BreezeDark")` from a testing bridge, after
  `setAutosaveChanges(false)`, else it writes `[UiSettings] ColorScheme` into the rc file.
- **High contrast:** no high-contrast scheme file ships (only Breeze Light, Dark, Classic). With
  the system asking for more contrast the manager activates none and `KColorScheme` takes the
  system palette (`kcolorschemehelpers_p.h:27`). A test cannot set that preference from QML; how
  to fake it was not found.

## Not confirmed

Everything marked "not run"; the editor's TypeError; focus order of split handles; `qmllint`'s
view of the attached properties; QML compilation on Linux; Qt catalogues in a static build; the
keyboard inside the shortcut editor; whether newer platform variants are published.

## What this means for the stage

| Open choice | Pick, and why |
| --- | --- |
| Where actions are declared | One QML singleton. Survives several windows and test programs; the library aborts on a second declaration |
| Panes | `SplitView`, flat `[tree, list, reading, details]`, inner split for "below". Shrink order is free; `ColumnView` cannot do "below". Ours: handle keys, widths in grid units, right-to-left order, narrow page |
| Splitter's accessibility | `Accessible.Separator`, named for the pane. No value can be given: ask the developer about a register entry. A Slider role would give one but be announced wrongly |
| Single keys on or off (P-11) | Keep the letter as the declared alternate and gate the instance's `alternateShortcut.enabled` on the setting when the sequence is a bare key. Needs a spike (readonly grouped property; native menu). Otherwise a second `Shortcut` of ours, which the editor cannot change, against the principles |
| Shortcut editor's window | `pushDialogLayer` with `Qt.NonModal` for stage 12: the library's own path, Save works. `SettingsView` when settings pages exist, after a run shows the Save fault |
| "Configure Keyboard Shortcuts…" on macOS | Other wording on macOS: flat menu kept, one line. Rewrite the passage in the principles |
| "Settings…" in the application menu in other languages | Accept the heuristic and test it under each proof language; if it fails, ask before adding a shim entry or `Qt.labs.platform` |
| Last window on macOS | Stay running, reopen through `Application.onStateChanged`; quit on Linux and Windows. It is what Mac users expect and costs a few lines |
| Reduced motion | Set `columnView.scrollDuration` and our own durations from Qt's hint; Windows and Plasma are covered. macOS's Kirigami animations: ask the developer, register rather than write KConfig |
| Link and file | Rust-declared `QDesktopServices::openUrl` behind a core allow-list; QML `FileDialog` on request |
| Colour scheme tests | A testing bridge for `activateSchemeId` |

Work the stage must carry besides: move the platform pin; the Linux build step and second import
path; `quitAction.enabled: false`; an isolated config directory for every test program; Rust
declarations for `setQuitOnLastWindowClosed` and `openUrl`. No new library beyond the two
already approved is needed.
