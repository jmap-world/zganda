# Facts read a second time

Each fact the interface principles state was read again at its source on 2027-01-02. Paths are
under `references/ref-docs/` unless they begin with `docs/` or `build/`; Qt is 6.12.1, Kirigami
and KConfig 6.33.0, Kirigami Addons 1.16.2. Nothing here was run: "confirmed" means the source
says so.

| # | Claim | Result | Read in |
| --- | --- | --- | --- |
| 1 | `InlineMessage`, `PromptDialog.subtitle`, `PlaceholderMessage` and a passive notification read their text as markup, and none has a property to change that | Confirmed. Each shows its text in a `SelectableLabel`, whose format is `AutoText`, or in a `Label` with no format set; none passes a format through | `kde/kirigami/src/templates/InlineMessage.qml:364`; `dialogs/PromptDialog.qml:195`; `controls/PlaceholderMessage.qml:279` and `:294`; `controls/private/PassiveNotificationsManager.qml:238`; `controls/SelectableLabel.qml:256` |
| 2 | Neither `ColumnView` nor `SplitView` moves a divider by key | Confirmed. Neither file handles a key; the separator of `ColumnView` holds only a `MouseArea` | `kde/kirigami/src/layouts/columnview.cpp`; `layouts/ColumnViewSeparator.qml:62`; `qt/qtdeclarative/src/quicktemplates/qquicksplitview.cpp` |
| 3 | `Accessible.announce` exists in QML, with two politeness values, and each bridge passes it on | Confirmed. `announce(message, politeness)` since Qt 6.8; `Polite` and `Assertive`; macOS posts an announcement, Windows raises a UI Automation notification, AT-SPI sends it only when a client has registered for announcements | `qt/qtdeclarative/src/quick/items/qquickaccessibleattached_p.h:246`; `qt/qtbase/src/gui/accessible/qaccessible_base.h:391`; `qt/qtbase/src/plugins/platforms/cocoa/qcocoaaccessibility.mm:40`; `windows/uiautomation/qwindowsuiamainprovider.cpp:233`; `qt/qtbase/src/gui/accessible/linux/atspiadaptor.cpp:735` |
| 4a | Qt Quick text gives assistive technology no text attributes | Confirmed: `attributes()` returns an empty string | `qt/qtdeclarative/src/quick/accessible/qaccessiblequickitem_p.h:107` |
| 4b | A list's selection cannot be queried by assistive technology | Confirmed: no file of Qt Quick's accessibility names a selection interface | `qt/qtdeclarative/src/quick/accessible/` |
| 4c | Nothing in Kirigami reads Qt's reduced-motion preference | Confirmed: no file of Kirigami or of `qqc2-desktop-style` names `motionPreference` | `kde/kirigami/src/`; `kde/qqc2-desktop-style/` |
| 4d | The text-size setting of Windows does not reach Qt | Confirmed as far as a search shows: no file of Qt's GUI or platform plugins names `TextScaleFactor` | `qt/qtbase/src/gui/`; `qt/qtbase/src/plugins/platforms/` |
| 4e | Qt's announcements reach AT-SPI only for a registered client | Confirmed, as row 3 | `atspiadaptor.cpp:735` |
| 4f | Menu access keys are off on macOS | Confirmed: `qt_sequence_no_mnemonics` starts true on Apple systems only | `qt/qtbase/src/gui/kernel/qkeysequence.cpp:29` and `:121` |
| 5 | The settings window of Kirigami Addons is modal; the settings view of `kirigami-app-components` need not be | Confirmed. Addons' `ConfigurationView` opens `ConfigWindow`, window-modal, and application-modal on macOS. The library's `SettingsView` is a `Kirigami.Page` which the program shows itself; `pushDialogLayer` opens it in a window that is modal unless the caller passes another `modality` | `kde/kirigami-addons/src/settings/private/ConfigWindow.qml:47`; the library's `src/settings/SettingsView.qml`; `kde/kirigami/src/controls/PageRow.qml:265` |
| 6 | The library at commit `f5fc86e` of its main branch: modules and types | Confirmed. `org.kde.kirigami.actioncollection`: `ActionCollection` (with an attached type), `ActionData`, `ActionDataGroup`, `StandardActionData`, `ActionModel`, `KeySequenceHelper`, and in QML `ActionsExplorer` (the palette, a `Kirigami.SearchDialog`), `ShortcutsEditor` (a `Kirigami.ScrollablePage`), `ActionCollectionManager`, `KeySequenceItem`. `org.kde.kirigami.settings`: `SettingsView`, `SettingsModule`, `ShortcutsSettingsModule`, `SpellcheckingSettingsModule`. It needs Qt Quick, Widgets and Quick Controls, and KConfig, KGuiAddons, Kirigami's platform library, KItemModels and KI18n | <https://github.com/KDE/kirigami-app-components> at `f5fc86e86c3ae30dc94e13f6f5c6470d10d9a8d0`, whose archive has the SHA-256 the platform pins |
| 7 | `Kirigami.forms`: the module and its types | Confirmed. `org.kde.kirigami.forms`: `Form`, `FormGroup`, `GridFormGroup`, `FormEntry`, `FormAction`, `FormSeparator` | `kde/kirigami/src/forms/CMakeLists.txt:86`; `forms/templates/` |
| 8 | `Kirigami.NavigationTabBar` can stand at the foot of a column | Confirmed. It is a `ToolBar` which takes the footer position when it is a footer of its window, its parent or its parent's parent; the guidelines give it for five destinations or fewer and allow it above or below its view | `kde/kirigami/src/templates/NavigationTabBar.qml:279`; `layout_and_nav.md`, "Navigation"; `displaying_content.md`, "Tabbed views" |
| 9 | Qt's `StandardKey` | Confirmed, table below | `qt/qtbase/src/gui/kernel/qplatformtheme.cpp:187` to `:364` |
| 10 | `KStandardShortcut` | Confirmed, table below | `kde/kconfig/src/gui/kstandardshortcut.cpp` |
| 11 | What KMail, Thunderbird, Apple Mail and classic Outlook bind | Read, table below. Several keys the first reading gave were not found on the vendor's page and are marked so | The pages named under the table |
| 12 | Gmail's single keys | Confirmed: c compose, r reply, a reply all, f forward, e archive, j older and k newer, / search, ? the key list. Also # delete, s star, v move to, z undo, Shift+i and Shift+u read and unread. The page says the keys work only once switched on in settings | <https://support.google.com/mail/answer/6594> |
| 13 | What macOS does with ⌃Tab, ⌃F6, F6, ⌘K and ⌘, | **Contradicts a proposal of the plan.** ⌃Tab and ⌃⇧Tab are the system's own keys for moving keyboard focus, so they cannot be the second binding for panes. ⌃F6 moves focus to a floating window; ⌃F2, ⌃F5, ⌃F7 and ⌃F8 are the system's too. F6 alone is not listed. ⌘K and ⌘, are conventions of programs (a link, or Finder's Connect to Server; the program's settings). ⌘` switches windows of the program; ⌥⌘F goes to the search field | <https://support.apple.com/en-us/102650>; <https://support.apple.com/guide/mac-help/use-full-keyboard-access-mchlc06d1059/mac> |
| 14 | EN 301 549 V4.1.1 and W3C's note | Confirmed, notes below | ETSI's document and W3C's note, addresses below |
| 15 | A `Shortcut` on a bare letter does not fire while an editable text has focus | Confirmed for a key press: an editable text accepts the shortcut-override event of every key pressed alone or with Shift, so no shortcut sees it; a read-only text does not, so the key acts over the reading pane. While an input method composes: **not confirmed**. No file of the shortcut map names composing; the keys then reach the text as input-method events, which no shortcut receives, but this was not run | `qt/qtdeclarative/src/quick/items/qquicktextcontrol.cpp:757`; `qquicktextinput.cpp:1706`; `qt/qtbase/src/gui/text/qinputcontrol.cpp:57` |
| 16 | Every heading of KDE's guidelines | Read, list below | `kde/develop-kde-org/content/hig/` |
| 17 | Breeze icon names | Read, list below. A right-to-left form exists for 62 icons only, and for none of reply, reply all or forward | `build/platform/macos-arm64-debug/lib/libKF6BreezeIcons.a`, searched for each file name |

## Row 9: Qt's standard keys

Ctrl is ⌘ on macOS and Meta is ⌃ there. The first key of each platform is given; "Win" is
Windows, "X11" every Unix desktop.

| Key | Linux | macOS | Windows |
| --- | --- | --- | --- |
| New | Ctrl+N | ⌘N | Ctrl+N |
| Close | Ctrl+W | ⌘W | Ctrl+F4, Ctrl+W |
| Quit | Ctrl+Q | ⌘Q | none |
| Preferences | Ctrl+Shift+, on KDE | ⌘, | none |
| Find | Ctrl+F | ⌘F | Ctrl+F |
| FindNext | F3 (Ctrl+G on GNOME) | ⌘G | F3, Ctrl+G |
| FindPrevious | Shift+F3 | ⇧⌘G | Shift+F3 |
| Undo, Redo | Ctrl+Z, Ctrl+Shift+Z | ⌘Z, ⇧⌘Z | Ctrl+Z, Ctrl+Y |
| Cut, Copy, Paste, SelectAll | Ctrl+X, C, V, A | ⌘X, C, V, A | Ctrl+X, C, V, A |
| Print | Ctrl+P | ⌘P | Ctrl+P |
| ZoomIn, ZoomOut | Ctrl++, Ctrl+- | ⌘+, ⌘- | Ctrl++, Ctrl+- |
| Refresh | F5 (Ctrl+R on GNOME) | ⌘R | F5 |
| Delete | Delete | Delete | Delete |
| HelpContents | F1 | ⌘? | F1 |
| FullScreen | F11, Ctrl+Shift+F on KDE | ⌃⌘F | F11 |
| NextChild, PreviousChild | Ctrl+Tab, Ctrl+Shift+Tab | ⌘}, ⌘{ | Ctrl+Tab, Ctrl+F6 and with Shift |
| Back, Forward | Alt+Left, Alt+Right | ⌘[, ⌘] | Alt+Left, Alt+Right |
| DeleteEndOfLine | Ctrl+K, in a line of text only | none | none |

F6 alone is in no row. Ctrl+K is taken on Linux only inside a text field, as Emacs's key.

## Row 10: KDE's standard shortcuts

Those with a default key: Open Ctrl+O; New Ctrl+N; Close Ctrl+W and Ctrl+Esc; Save Ctrl+S;
Print Ctrl+P; Quit Ctrl+Q; Undo Ctrl+Z; Redo Ctrl+Shift+Z; Cut Ctrl+X and Shift+Delete; Copy
Ctrl+C and Ctrl+Insert; Paste Ctrl+V and Shift+Insert; SelectAll Ctrl+A; Deselect Ctrl+Shift+A;
Find Ctrl+F; FindNext F3; FindPrev Shift+F3; Replace Ctrl+R; Home Alt+Home; Up Alt+Up; Back
Alt+Left; Forward Alt+Right; Reload F5; GotoLine Ctrl+G; AddBookmark Ctrl+B; ZoomIn Ctrl++ and
Ctrl+=; ZoomOut Ctrl+-; ActualSize Ctrl+0; FullScreen Ctrl+Shift+F; ShowMenubar Ctrl+M; Help F1;
WhatsThis Shift+F1; TextCompletion Ctrl+E; SubstringCompletion Ctrl+T; SaveAs Ctrl+Shift+S;
DocumentBack and DocumentForward Alt+Shift+Left and Right; KeyBindings Ctrl+Alt+,; Preferences
Ctrl+Shift+,; DeleteFile Shift+Delete; RenameFile F2; MoveToTrash Delete; ShowHideHiddenFiles
Ctrl+H; CreateFolder Ctrl+Shift+N; OpenMainMenu F10; OpenContextMenu Menu and Shift+F10;
TabNext Ctrl+PageDown and Ctrl+]; TabPrev Ctrl+PageUp and Ctrl+[. The keys of moving and
deleting in text are left out. Mail, Goto, Zoom, Clear, Spelling and the rest have no default.

## Row 11: what four mail clients bind

"—" means the vendor's page lists no key; "(1)" marks a single key.

| Action | KMail | Thunderbird | Apple Mail | Classic Outlook |
| --- | --- | --- | --- | --- |
| New message | Ctrl+N | Ctrl+N | ⌘N | Ctrl+N |
| Reply | R (1) | Ctrl+R | ⌘R | Ctrl+R |
| Reply all | A (1) | Ctrl+Shift+R | ⇧⌘R | Ctrl+Shift+R |
| Forward | F (1) | Ctrl+L | ⇧⌘F | Ctrl+F |
| Archive | none | A (1) | ⌃⌘A | — |
| Move to trash | Delete | Delete | — | Delete |
| Delete permanently | Shift+Delete | Shift+Delete | — | — |
| Mark as read | Ctrl+R | M (1), a toggle | ⇧⌘U, a toggle | Ctrl+Q |
| Mark as unread | Ctrl+U | M (1) | ⇧⌘U | Ctrl+U |
| Flag | none | S (1) | — | Insert |
| Next, previous message | N, P (1) | F, B (1) | — | Ctrl+. and Ctrl+, for the open message |
| Next unread | + (1) | N (1) | — | — |
| Search mail | S (1) | Ctrl+K | — | Ctrl+E, F3 |
| Find in a message | Ctrl+F | Ctrl+F | — | F4 |
| Send | Ctrl+Return | Ctrl+Enter | ⇧⌘D | Ctrl+Enter, Alt+S |
| Move to a mailbox | M (1) | — | ⌃⌘M, to the predicted mailbox only | Ctrl+Shift+V |
| Get mail | Ctrl+L | F5, F9 | ⇧⌘N | F9, Ctrl+M |
| Open in its own window | Enter | Enter, Ctrl+O | — | Enter, Ctrl+O |
| Zoom | Ctrl++, Ctrl+-, Ctrl+0 | the same | — | — |

Read in: KMail's handbook (<https://docs.kde.org/stable_kf6/en/kmail/kmail2/keyboard-shortcuts.html>,
a revision of 2020) and, where it is silent, KMail's source at its main branch
(`src/kmmainwidget.cpp`, `src/messageactions.cpp`);
<https://support.mozilla.org/en-US/kb/keyboard-shortcuts-thunderbird>, which prints the keys of
Windows and Linux only;
<https://support.apple.com/guide/mail/keyboard-shortcuts-mlhlb94f262b/mac>;
<https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd>,
the part on classic Outlook.

Two or more agree, with a modifier, on: New message (Ctrl+N), Reply (Ctrl+R), Reply all
(Ctrl+Shift+R), Delete permanently (Shift+Delete), Mark as unread (Ctrl+U), Send (Ctrl+Enter),
Open in its own window (Ctrl+O), Find in a message (Ctrl+F) and the zoom keys. On no other action
do two agree.

## Row 14: the standard

- ETSI EN 301 549 V4.1.1 (2026-09), a published harmonised European standard, not a draft
  (<https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf>).
  Whether the EU's Official Journal cites it yet is not confirmed; in September 2026 it did not,
  and V3.2.1 was still the edition cited.
- Clause 11, "Non-web software", has no one sentence that applies WCAG 2.2 at levels A and AA:
  it restates or points to each criterion in a clause of its own, and marks the level AAA numbers
  void. So "clause 11 applies WCAG 2.2 level AA to software" is true criterion by criterion, and
  the document says it that way.
- Void at levels A and AA: 2.4.1, 2.4.5, 3.1.2, 3.2.3 and 3.2.6. (4.1.1 is void too, and is no
  longer a criterion of WCAG 2.2.) That leaves fifty of fifty-five.
- 11.5 Interoperability with keyboards and assistive technology; 11.6 Documented accessibility
  features; 11.7 User preferences; 5.10 Authoring tools; 12.3 Accessibility and compatibility
  features.
- 11.1.4.4, Resize text, as restated: "Except for captions and images of text, text can be
  resized without loss of content or functionality and without assistive technology either up to
  200 percent or, if the platform provides text resizing capabilities but it does not reach 200
  percent for all text, up to the text sizing capabilities of the platform." A note accepts a
  means of the program's own.
- 11.1.4.10, Reflow: no scrolling in two directions at a width equal to 320 CSS pixels for
  content that scrolls vertically, or a height equal to 256 for content that scrolls
  horizontally, but for parts that need two dimensions; its notes name "interfaces where it is
  necessary to keep toolbars in view" among those parts, say a mode that reflows is enough, and
  say that where the platform cannot present that size the nearest size is judged.
- W3C, "Guidance on Applying WCAG 2 to Non-Web Information and Communications Technologies
  (WCAG2ICT)", a Group Note of 2025-12-11 (<https://www.w3.org/TR/wcag2ict-22/>). Its wording for
  1.4.4 is the standard's; 1.4.10 applies as written.

## Row 16: the guidelines' headings

- `simple_by_default.md`: Be welcoming, not demanding or baffling; Optimize common workflows;
  Show the most important UI elements; Optimize launch time and UI responsiveness; Be
  consistent; Use sensible defaults; Maximize safety; Remember history.
- `powerful_when_needed.md`: Customization increases reach; Accelerators for experts;
  User-driven extensibility.
- `status_changes.md`: an opening paragraph with no heading; Errors and failures; Color; In-app
  notifications; System notifications; On-screen displays; Task Manager badges and progress
  bars; System Tray icons.
- `layout_and_nav.md`: Positioning; Grouping; Spacings and sizes; Common layouts and
  responsiveness; Menus; Navigation; Tools and functionality; Right-to-left languages.
- `displaying_content.md`: Lists and grids; Page vs Dialog vs OverlaySheet; Tabbed views; Tables
  and tree views; Inline help and tooltips.
- `getting_input.md`: Initiating actions; Choosing between 2 obvious states or settings;
  Choosing between non-obvious states or settings; Gross and fine input; Getting text input;
  Interrupting the user to ask for input; Signaling interactivity.
- `text_and_labels.md`: an opening list with no heading; Capitalization and punctuation; Mood
  and tone; Word ordering and length; Acronyms; Ellipses; Window titles; Placeholders;
  Translation; Brand names; Symbols; Units.
- `accessibility.md`: Accessibility (Keyboard; Pointing device; Touchscreen; Color; Text size;
  Audio; Screen Reader; Animations); Inclusiveness (Assumptions; Negative language).
- `icons/localization/index.md`: Icons Representing Forward Motion (Skeumorphism; Icon
  Handedness; Circular Time); Icons Representing Writing; Composite Icons.

Two sentences that rows of the principles lean on, as written: "Set shortcuts using modifier and
alphanumeric keys; never just a function key" (`layout_and_nav.md`, "Common layouts and
responsiveness"), and "Use the word “Delete” for actions that remove files on disk"
(`text_and_labels.md`, the opening list).

## Row 17: Breeze icons

Present: `mail-message-new`, `mail-reply-sender`, `mail-reply-all`, `mail-forward`,
`archive-insert`, `trash-empty`, `user-trash`, `edit-delete`, `mail-mark-unread`,
`mail-mark-read`, `flag`, `flag-red`, `mail-mark-important`, `mail-attachment`, `search`,
`edit-find`, `network-offline`, `network-disconnect`, `dialog-warning`, `dialog-error`,
`data-warning`, `data-error`, `certificate-server`, `view-certificate`,
`application-certificate`, `image-missing`, `view-hidden`, `view-visible`, `settings-configure`,
`configure`, `configure-shortcuts`, `document-send`, `mail-send`, `edit-undo`, `go-jump`,
`view-refresh`, `mail-receive`, `window-new`, `documentinfo`, `view-right-new`,
`view-right-close`, `sidebar-expand-left`, `sidebar-collapse-right`, `view-split-left-right`,
`view-split-top-bottom`, `view-pim-mail`, `view-pim-contacts`, `view-pim-calendar`,
`view-pim-tasks`, `mail-signed`, `mail-encrypted`, `mail-replied`, `mail-forwarded`, `folder`,
`folder-mail`, `mail-folder-inbox`, `mail-folder-sent`, `mail-folder-outbox`, `folder-templates`,
`go-next`, `go-previous`, `go-down`, `go-up`, `zoom-in`, `zoom-out`, `zoom-original`,
`document-print`, `help-about`, `help-contents`, `list-add`, `list-remove`, `edit-clear`,
`dialog-close`, `user-identity`, `im-user`, `open-menu-symbolic`, `application-menu`,
`overflow-menu`, `input-keyboard`, `tag`.

Absent: `mail-archive`, `mail-move`, `folder-move`, `mail-draft`, `folder-drafts`,
`sidebar-show`, `sidebar-show-right`, `help-keyboard-shortcuts`, `snooze`.

With a right-to-left form (`-rtl`): `go-next-symbolic`, `go-previous-symbolic`,
`go-first-symbolic`, `go-last-symbolic`, `edit-undo-symbolic`, `edit-redo-symbolic`,
`edit-clear-symbolic`, `edit-clear-locationbar`, `document-send`, `document-send-symbolic`,
`document-revert-symbolic`, `format-indent-less-symbolic`, `format-indent-more-symbolic`,
`format-text-direction`, `open-link`, `pan-start-symbolic`, `pan-end-symbolic`,
`view-table-of-contents`, and the audio and rating icons. None of `mail-reply-sender`,
`mail-reply-all`, `mail-forward`, `go-next` or `go-previous` has one.
