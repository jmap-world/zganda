# The KDE HIG, and how far Kirigami and Addons carry it

Sources, read 2027-01-02. "HIG:" paths are under
`references/ref-docs/kde/develop-kde-org/content/hig/` (the commit in `references/pins.toml`);
"K:" under `references/ref-docs/kde/kirigami/src/` (6.33.0); "A:" under
`references/ref-docs/kde/kirigami-addons/src/` (1.16.2); "Qt:" under `references/ref-docs/qt/`;
"P:" under `build/platform/macos-arm64-debug/` (the pinned macOS debug variant).

## 1. Guidelines that bear on a mail client

### Layout, panes, navigation (HIG: `layout_and_nav.md`)

- Positioning: importance follows reading order (top leading first). "Positioning".
- Grouping: related items and opposite actions sit together; spacing and separators show it.
  "Grouping".
- Spacing and sizes: `Kirigami.Units` only; 0 padding round frameless views, `largeSpacing`
  elsewhere; window sizes in `gridUnit`; a table of icon sizes. "Spacings and sizes".
- Common layouts: toolbar above content; sidebar leading; "contextual preview/tool view"
  trailing; menu bar above toolbar; status bar below content; narrow windows must adapt.
  "Common layouts and responsiveness".
- Laptops: pixel scrolling for touchpads; no shortcut on a bare function key. Same heading.
- Menus: a hamburger menu only if about 15 items or fewer, else a real menu bar; contents static,
  disabled not hidden; no Quit or Minimize in a hamburger. "Menus".
- Navigation: minimise it; up to five destinations a `NavigationTabBar`, more a `GlobalDrawer`;
  the launch view is the first entry. "Navigation". (Departure already registered: folder tree.)
- Secondary toolbar under the main one for view-specific controls. "Tools and functionality".
- Right-to-left: layouts and text alignment reverse; `-rtl` icons; images not mirrored; check
  custom controls. "Right-to-left languages".

### Lists, trees, tabs, dialogs, help (HIG: `displaying_content.md`)

- Give the main content the space; no needless frames. Opening paragraph.
- Lists use `ListView` with Qt Quick Controls delegates, then Kirigami delegates, then a custom
  `contentItem`. "Lists and grids".
- "Add" controls go on an `InlineViewHeader`; "remove" controls sit visibly on each item, not on
  hover. Same heading.
- Bold text for the selected or actively used item. Same heading.
- Alternating row colours where items have extra content at the trailing side. Same heading.
- Page for full-view content; `OverlaySheet` only for scrollable read-only content;
  `Kirigami.Dialog` for all else; outline overlays. "Page vs Dialog vs OverlaySheet".
- Tabs: mutable ones reorderable with close buttons above content; immutable ones are
  `NavigationTabBar`; hide a single tab; poor beyond 4 or 5. "Tabbed views".
- Table only for three or more comparable, sortable fields, else a list; minimise trees.
  "Tables and tree views". (Departure already registered.)
- Help inline when short, tooltip where no room, never important text in a hover tooltip,
  `ContextualHelpButton` for longer. "Inline help and tooltips".

### Input, forms, dialogs (HIG: `getting_input.md`)

- `ToolButton` in toolbars, `Button` elsewhere. "Initiating actions".
- `Switch` applies at once; `CheckBox` otherwise; avoid checkable buttons; labels do not change
  with state. "Choosing between 2 obvious states or settings".
- Radio buttons up to 3 options, `ComboBox` up to 10, a list beyond. "Choosing between
  non-obvious states or settings".
- Validate text input; show invalidity with `InlineMessage` and disable Send/OK; autocomplete if
  possible; `SearchField`, `ActionTextField`, `PasswordField`. "Getting text input".
- Dialogs only for a decision needed now or blocking progress; else inline. System
  `FileDialog`; one dialog at a time; no dialog from a dialog. "Interrupting the user to ask
  for input".
- Keep standard hover feedback; custom controls override `contentItem` only; links underlined and
  only for URLs. "Signaling interactivity".

### Status (HIG: `status_changes.md`)

- No success messages; show the change itself. Opening paragraph.
- Errors: prevent or recover first; every message says what the user can do; never silent;
  name a third party's fault as theirs. "Errors and failures".
- Colour sparingly, from `Kirigami.Theme` neutral/negative roles, never colour alone. "Color".
- In-app: passive notification for ignorable, `InlineMessage` for attention, `Header` position
  for page or app scope; no system notification while the window is foreground. "In-app
  notifications".
- System notification when in the background (incoming mail is named), with urgency; sparingly;
  never advertising. "System notifications".
- No OSD from a window app. "On-screen displays".
- Badge may show unread count (actionable only). "Task Manager badges and progress bars".
- Tray icon: last resort, opt-in, shown only on abnormal status. "System Tray icons".

### Simplicity, first run, safety (HIG: `simple_by_default.md`)

- Empty first view: a `PlaceholderMessage` that introduces the service and asks for the account;
  credentials kept (KWallet is named) and automatic log-in after. "Be welcoming, ...". The text
  names email clients.
- Wizard only for mandatory set-up or skippable teaching; no optional preferences in it. Same.
- Prefill To from an address on the clipboard. "Optimize common workflows" (named example).
- Nothing important only behind menus, hover, shortcuts or gestures; few visible controls.
  "Show the most important UI elements".
- Progress indicator past one second; determinate when known. "Optimize launch time...".
- Standard colours, icon sizes, spacings, durations; few custom components. "Be consistent".
- Main window large enough to show labels without elision or overflow; no tray lingering.
  "Use sensible defaults".
- Undo for every removal not trivial to redo (passive notification, or `InlineMessage` when
  truly destructive); confirm or hide destructive features; trash rather than delete.
  "Maximize safety".
- Remember window size and position, and where sensible view and scroll. "Remember history".

### Settings, power use (HIG: `powerful_when_needed.md`)

- Settings only for valid alternative workflows; build pages with `FormLayout`; apply at once on
  save; do not override platform style. "Customization increases reach".
- Shortcuts and context menus are accelerators, never the only way; a shortcut (or assignable)
  for every action; `KStandardShortcut` for standard ones; no `Meta`. "Accelerators for experts".
- No page called "Advanced"; progressive disclosure. Alert under "User-driven extensibility".

### Text (HIG: `text_and_labels.md`)

- Short, plain, neutral; "Delete" for removing files. Opening list.
- `Label` and `Heading`, never bare `Text`; manual accelerators on buttons and check controls;
  icon-only buttons keep their text, with a tooltip on hover and on `visualFocus`. Same section.
- Title case, but sentence case for sentences, subtitles, tooltips, placeholders, radio, check,
  combo and form labels; serial comma. "Capitalization and punctuation".
- Imperative labels; avoid "you". "Mood and tone".
- No label longer than "Configure Keyboard Shortcuts"; lines of at most 85 characters; full
  `Accessible.name` when shortening. "Word ordering and length".
- Avoid acronyms. "Acronyms". (Bears on TLS, JMAP, IMAP, OAuth in account set-up.)
- "…" when more input is always needed. "Ellipses".
- Distinct short window titles, the example being "Inbox — address"; dialog titles echo the
  action. "Window titles". (Today's window title is "zganda", `crates/shell/qml/ClientWindow.qml`.)
- Placeholders: an example beside a label, else an imperative; no ellipsis. "Placeholders".
- Room for 50% longer strings; locale formats; `i18nc`, `i18ncp`, KUIT. "Translation".
- Typographic Unicode symbols. "Symbols". Whole words for units. "Units".

### Icons, colour, accessibility

- Theme icons only, no bundled ones; universal with a label, specific to disambiguate; red
  `edit-delete` for destroying, black `trash-empty` for "Move to Trash"; icon-only buttons only
  for universal images; an icon on every button and menu item; at most two inline buttons per
  list item; do not give nearly every item the same leading icon; `-symbolic` when small; only
  `emblem-` overlays. HIG: `icons/_index.md`, headings of those names.
- RTL icons: mirror direction and writing, not media controls, handedness or clocks.
  HIG: `icons/localization/index.md`.
- Manual checks: keyboard only, pointer only (drag previews), touch, other colour scheme, font
  size 14, muted audio, Orca says label and type, animations off. HIG: `accessibility.md`,
  "Accessibility". No WCAG or any conformance level is named.
- Put the distinctive part of a name first. Same file, "Keyboard".
- Inclusive wording; neutral terms. "Inclusiveness".

### Multiple windows

Nothing beyond "Window titles" and "Remember history". KDE apps and HIG scope: familiar users
(`kde_app_design.md`, "Philosophy and target user groups").

### HIG rules a mail client's habits collide with

1. Bold = selected/active item. Mail convention uses bold for unread.
2. Remove controls visible on each item. A Delete button on every message row of a million is
   noise, and the delegate has three fields already.
3. Alternating row colours for items with trailing content (dates, marks).
4. Every message row with the same envelope icon would break "vary the icons": use none.
5. "Delete" for files on disk and `trash-empty` for trash: mail "Delete" usually moves to Trash.
6. Toolbar/menus "disabled rather than hidden", against contextual toolbars that hide.
7. Folder tree and drawer rule: already in `docs/REGISTER.md`.

## 2. Silences

The HIG says nothing, or only a line, on:

1. Three panes: only "sidebar leading, contextual preview trailing". No rule for two stacked
   against three across, pane minimum widths, resizing, or collapse order when narrow.
2. A reading pane as primary content; headers, quoting, remote-content blocking, zoom.
3. A composer: window or page, drafts, discard, send undo, attachments, address tokens.
4. A message list row: field order, unread, flags, threads, dates, density.
5. Selection: multi-select, anchor, bulk actions, checkbox mode.
6. The keyboard model of a list beside a tree: focus order between panes, F6, whether arrows
   select, single-letter keys, type-ahead.
7. Security indicators: signature, encryption, sender authentication, suspicious links,
   certificate errors. (Only colour roles and "not colour alone" apply.)
8. macOS and Windows: no HIG page mentions macOS (`grep -i macos` is empty). Nothing on the
   global menu bar, app menu, sheets, ⌘ conventions or window buttons. `_index.md` only asks to
   "work well outside" Plasma.
9. Context menus: one line (accelerators). Drag and drop: one line (preview and cursor).
10. Settings window structure: pages, sidebar, search, window against layer.
11. Account set-up beyond the placeholder and wizard rules: autodiscovery, errors, OAuth.
12. Offline, sync and pending state; outbox.
13. About page, shortcut list, command bar: only alias names, no guidance.
14. Screen-reader naming of composite rows, live announcements, focus after delete.
15. CJK text, input methods, bidirectional user content in lists, fonts and fallback.
16. Accessibility level (no WCAG), contrast ratios, high-contrast, reduced transparency.

## 3. Components

### 3.1 Which Addons modules can be imported

**Corrected 2027-01-02, after this section was written.** The session that builds
`zganda-platform` reports that its smoke test imports every QML module of the prefix at run time,
`delegates`, `formcard`, `settings`, `statefulapp`, `actions`, `dateandtime` and `sounds` included,
and passes on all seven variants without KItemModels, and shows a window with a `FormCardPage`.
Qt's engine does not act on a `qmldir`'s `depends` lines at run time; only tools read them. What
needs KItemModels is a file that imports it itself, and only when that file is loaded:
`statefulapp/private/ShortcutsEditor.qml` (which `StatefulWindow` and the settings module's
`ShortcutsConfigurationModule` open), `delegates/RoundedTreeDelegate.qml` and
`treeview/TreeViewDecoration.qml`. So the list "Not importable" below is wrong as a statement
about the running program; whether `qmllint` and the QML compiler accept those imports in our
gate is untested. The developer approved adopting KItemModels on 2027-01-02 and the platform is
adding it.

On macOS and Windows KItemModels is absent (`P:qml/org/kde/` has no `kitemmodels`). The
`depends` lines of each `qmldir` (`P:qml/org/kde/kirigamiaddons/**/qmldir`) follow. That an
unresolved `depends` fails the whole import is from
`docs/superpowers/research/stage-06/views-and-delegates.md` (lines 26 to 28, 523 to 528) and
`docs/REGISTER.md`; I built and ran nothing to confirm it.

Importable with Kirigami, KI18n, KCoreAddons, KConfig, KIconThemes and qqc2-desktop-style:

- `private` (KI18n).
- `components.templates`.
- `components` (also `Qt.labs.qmlmodels`, which is there). Two of its types import what does not
  load: `SegmentedButton.qml` imports `delegates`; `ConvergentContextMenu.qml` (and its
  `private/ContextMenuPage.qml`) imports `formcard`. Do not use those two.
- `formcard.templates`.
- `tableview` (Kirigami only).
- `onboarding` (also `QtQuick.Effects`, which is there).
- `treeview` loads (`QtQuick` only), but `TreeViewDecoration.qml` imports `org.kde.kitemmodels`.
- `labs.components` also needs `QtMultimedia`, which is in `P:qml/`.

Not importable, all through `delegates` -> `org.kde.kitemmodels`:

- `delegates`, `dateandtime`, `sounds`.
- `formcard`, including FormCard's `AboutPage`.
- `settings` and `settings.private` (so `ConfigurationView`, shortcuts and spelling modules).
- `statefulapp.private`, hence `statefulapp`, `statefulapp.labs`, `actions`, `actions.labs`
  (so command bar, shortcut editor, standard actions, `ActionMenuBar`).

No module needs a further KDE library by `qmldir`. The C++ of `statefulapp` also links
`KF6::ConfigGui` (`A:actions/CMakeLists.txt`) and is used by subclassing a C++ class.
`MessageDialog` uses KConfig (`A:components/messagedialoghelper.cpp`). Sonnet, needed by the
settings spelling module, is in the variant.

On Linux the picture differs: the `qt6.12` branch of KDE's runtime manifest builds both
`kitemmodels` and `kirigami-addons` 1.16.2 into the SDK
(<https://invent.kde.org/packaging/flatpak-kde-runtime/-/raw/qt6.12/org.kde.Sdk.json.in>, read
2027-01-02; branch head, not the commit pinned in `platform.toml`). So one QML file could work
on Linux and fail to load on macOS. Adding KItemModels to `zganda-platform` would unlock every
module above.

Kirigami itself now has `org.kde.kirigami.forms` (`Form`, `FormGroup`, `FormEntry`,
`FormAction`, `FormSeparator`, since 6.24; `GridFormGroup` since 6.33; `K:forms/`), in the
pinned variant. It covers much of what FormCard was wanted for. The HIG still names `FormLayout`.

### 3.2 Part by part

Imports: "Kirigami" = `org.kde.kirigami`; "Controls" = `QtQuick.Controls` in the desktop style.

Main window frame
- `Kirigami.ApplicationWindow` (`K:controls/ApplicationWindow.qml`, `AbstractApplicationWindow.qml`)
  with `pageStack` (`K:controls/PageRow.qml`, `K:layouts/columnview.{h,cpp}`).
- Gives: mirroring for the whole tree (`LayoutMirroring` follows `layoutDirection`), a quit
  shortcut (`StandardKey.Quit`), passive notifications, drawers, `wideScreen` at 60 gridUnits,
  column collapse by width, mouse resize of columns, `savedState`.
- Lacks: keyboard resize of columns and any key to move between panes (no key handling in
  `columnview.cpp` or `ColumnViewSeparator.qml`). `Controls.SplitView` is the other choice
  (`saveState`/`restoreState`; also no key handling in `qquicksplitview.cpp`).
- Window geometry: `WindowStateSaver`, `org.kde.config` (`kconfig/src/qml/`).

Mailbox tree column
- Nothing in either library serves it: `ListView` with `Controls.ItemDelegate`, as now.
  Addons' tree delegate is typed to KItemModels' proxy (`docs/REGISTER.md`).
- Gives: Up/Down from `ListView`; `Kirigami.ListSectionHeader` (role Heading) for account
  headings.
- Lacks: Home, End, Page keys, Left/Right (`crates/shell/qml/ListKeys.qml`), tree accessibility.

Message list
- `ListView` and `ItemDelegate` with our `contentItem`; `Kirigami.PlaceholderMessage`
  (announces its text when shown, `K:controls/PlaceholderMessage.qml:250`),
  `LoadingPlaceholder`, `InlineViewHeader`.
- `Kirigami.SubtitleDelegate`/`IconTitleSubtitle` hold too few fields (`ARCHITECTURE.md` §13).
- `Kirigami.SwipeListItem` has inline actions with Left/Right and mirroring, but replaces our
  delegate's shape; not measured for this list.
- Addons `tableview` (`ListTableView`, roles Table/Row/Cell/ColumnHeader) is importable, but Qt
  Quick exposes no usable table (`docs/REGISTER.md`), and I did not check its sorting or keys.

Reading pane
- No component. Pieces: `Kirigami.Heading`, `SelectableLabel` (`K:controls/SelectableLabel.qml`;
  set `textFormat: TextEdit.PlainText`, the default is `AutoText`), `Chip`, `Separator`,
  `InlineMessage`, `Controls.ScrollView`, `PlaceholderMessage`, Addons `Avatar`
  (`components`; role Graphic and name) or `Kirigami.Avatar`.
- Lacks: header block, address chips with menus, attachment strip, HTML body view (ours, Blitz).

Toolbar and actions
- `Kirigami.Action`, `Page.actions`, `Kirigami.ActionToolBar` (`K:controls/ActionToolBar.qml`,
  `K:layouts/toolbarlayout.cpp`), `org.kde.kirigami`.
- Gives: overflow menu, mirroring, button role (`private/PrivateActionToolButton.qml:136`),
  icon-only tooltip from the text, shortcuts on actions.
- Lacks: that tooltip shows on hover only (`PrivateActionToolButton.qml:107`), not on
  `visualFocus` as the HIG asks. User customisation of the toolbar: none.

Menu bar
- `Controls.MenuBar`, `Menu`, `Action`. Native on macOS since Qt 6.8
  (`Qt:qtdeclarative/src/quicktemplates/qquickmenubar.cpp:47`); in the desktop style on Linux and
  Windows, with mnemonics (`qqc2-desktop-style/org.kde.desktop/MenuBarItem.qml:28`).
- macOS pitfall: native items get `TextHeuristicRole`
  (`qquicknativemenuitem.cpp:192`), and Cocoa moves any item *starting* "Config", "Setting",
  "Setup", "Preference" or "Options" into the app menu as Preferences, "Quit"/"Exit" as Quit
  (`Qt:qtbase/src/plugins/platforms/cocoa/qcocoamenuitem.mm:184`). It matches English and Qt's
  own translations, not necessarily ours. "Configure Filters…" would be misplaced.
  `QtQuick.Controls` menu items have no role property; `Qt.labs.platform` `MenuItem` does.
- Lacks: hamburger-beside-menu-bar helper; `KStandardAction` from QML (Addons `actions` only).

Search field
- `Kirigami.SearchField` (`K:controls/SearchField.qml`). Gives: name, `searchEdit`, clear
  button, `StandardKey.Find` to focus, RTL padding. Lacks: its placeholder is "Search…",
  against the HIG's own ellipsis rule; `Find` is taken, which collides with find-in-message.
  Suggestions: `Kirigami.SearchDialog` (`K:dialogs/SearchDialog.qml`, arrow and page keys);
  Addons `SearchPopupField` is deprecated. No token or filter-chip search field.

Banners and inline messages
- `Kirigami.InlineMessage` (`K:templates/InlineMessage.qml`): role AlertMessage, named type
  icon, actions with overflow, Header/Footer position, close button. Addons `Banner`
  (`components`) is the alternative; Kirigami first.
- **Security:** its text is a `SelectableLabel` with no `textFormat` set, so `AutoText`, and
  `InlineMessage` exposes no property to change it. The same holds for
  `PromptDialog.subtitle` (`K:dialogs/PromptDialog.qml:195`), `PlaceholderMessage`
  (`K:controls/PlaceholderMessage.qml:294`) and passive notifications (a `Label`, no format set,
  `K:controls/private/PassiveNotificationsManager.qml:238`). A subject or sender put there is
  read as markup, against `ARCHITECTURE.md` §13. Page titles and `DialogHeader` are plain.
- Passive notification: `showPassiveNotification` (one optional action, for Undo).

Dialogs
- `Kirigami.PromptDialog`, `Dialog`, `MenuDialog` (`K:dialogs/`): modal, Esc closes.
  Addons `MessageDialog` adds typed icons and "Do not show again".
- `QtQuick.Dialogs` `FileDialog` (in `P:qml/QtQuick/Dialogs`).
- `PageRow.pushDialogLayer` opens a real window on desktop, application-modal on macOS
  (`K:controls/PageRow.qml:265`, and the macOS branch below it).

Composer window
- A second `Kirigami.ApplicationWindow` (not `pushDialogLayer`, which is modal).
- Pieces: `Controls.TextArea` with `Kirigami.SpellCheck` and Sonnet; `Kirigami.Chip` (close
  button); `ActionTextField`; `ActionToolBar`; `FileDialog`; Qt `DropArea`; `InlineMessage`.
- Lacks: recipient token field with completion, attachment list, rich-text editor (register).
  `Chip` has no accessibility or key handling of its own in its source.

Account set-up
- `PlaceholderMessage` with `helpfulAction`; pages on a `PageRow`; `Kirigami.forms` or
  `FormLayout` (role Form; labels with mnemonics, `labelledBy`); `PasswordField`;
  `InlineMessage`; `LoadingPlaceholder`.
- Lacks: a wizard component (none in either), step indicator. Addons `onboarding`
  (`OnboardToolTip`) is a coach-mark tour, not set-up.

Settings window
- Addons `ConfigurationView` is not importable on macOS/Windows. With Kirigami alone: our own
  window (or `pushDialogLayer`) with a page list and `Kirigami.forms`/`FormLayout` pages.
- Lacks then: category sidebar, settings search, shortcuts page, spelling page.

About page
- `Kirigami.AboutPage` (`K:controls/AboutPage.qml`), `org.kde.kirigami`; data from
  `Core.AboutData` (`org.kde.coreaddons`) or a plain object. Gives the standard layout and
  licence display. Its keyboard and roles I did not check. No need for FormCard's.

Notifications
- `org.kde.notification` `Notification` with `NotificationAction`, reply action and
  `NotificationPermission` (`knotifications/src/`); in `P:qml/`. Body may be read as markup
  where the server advertises it (`knotification.h:277`): escape mail text. Behaviour on macOS
  and Windows not checked here. The unread badge has no QML type in these libraries
  (`QGuiApplication::setBadgeNumber` is C++).

Keyboard shortcut list
- Addons has it (`ShortcutsConfigurationModule`, `statefulapp` models) but neither imports on
  macOS/Windows. Kirigami has none.

## 4. What needs a component of our own

1. Mailbox tree row and tree keys: exists; no tree in Kirigami, Addons' needs KItemModels' proxy.
2. Message row: no library delegate holds its fields.
3. Reading-pane header and attachment list: nothing exists.
4. Recipient field (chips plus completion): `Chip` and `SearchDialog` are parts only.
5. Pane arrangement with keyboard focus movement and resize: neither `ColumnView` nor
   `SplitView` has keys.
6. HTML body view: Blitz's surface.
7. A plain-text-safe banner and confirmation: either `InlineMessage`/`PromptDialog` receive only
   our own words (mail strings shown in a plain `Label` added as a child), or we wrap them.
8. Settings shell and shortcut list, only if KItemModels is not adopted.

## What this means for the stage

1. **KItemModels.** Open: adopt it in `zganda-platform`, or build settings, shortcut list and
   command bar ourselves. Pick: propose adopting it (a Qt-Core-only framework already in the
   Linux SDK), before the principles name components; rule 3 says library before our own.
   The developer decides.
2. **Forms.** Pick `Kirigami.forms` for settings and account set-up: core, importable, newer
   than `FormLayout` and FormCard. Record that the HIG text still says `FormLayout`.
3. **Mail text.** Pick a checklist rule: no mail-derived string in `InlineMessage`,
   `PromptDialog.subtitle`, `PlaceholderMessage`, passive or system notification unescaped.
4. **Main window.** Pick three columns with reading pane trailing (the HIG's "contextual
   preview"), collapsing by width; decide `ColumnView` against `SplitView` by a spike, since
   neither resizes by keyboard.
5. **Menu bar.** Pick a full menu bar on all platforms (a mail client exceeds 15 items), and a
   checklist rule on macOS role heuristics.
6. **Unread.** Pick bold for unread, highlight for selected, as a registered departure, with a
   non-weight cue too.
7. **Row actions.** Pick no inline delete on rows: toolbar, menu, context menu, shortcut, with
   Undo. Departure from "Lists and grids".
8. **Delete.** Pick "Move to Trash" (`trash-empty`) and red `edit-delete` only for permanent.
9. **Composer, settings.** Pick separate non-modal windows.
10. **Accessibility level.** The HIG names none; the stage must take one from elsewhere.
11. **Shortcuts.** Use Qt `StandardKey` from QML; `KStandardShortcut` is not reachable without
    Addons `actions`.

Not confirmed: that the failing imports fail in a run of ours; Addons' presence in the pinned
SDK commit; toolbar Tab order; keyboard and roles of `AboutPage`, `MenuDialog`, `tableview`;
notifications on macOS and Windows; whether the Cocoa heuristic misfires on our translations.
