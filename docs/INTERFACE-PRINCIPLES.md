# Interface principles

How zganda's windows are arranged, keyed, named and worded, and the checklist every interface
passes. The window is calm by default: it shows mail and few controls. The power is reached by
the keyboard, the menu bar, a command palette and settings, not by more controls on screen.

The [KDE Human Interface Guidelines](https://develop.kde.org/hig/) are the authority; this
document says what they leave open for a mail client and points to them for the rest. Their pages
are cited by file and heading, as held under `references/ref-docs/kde/develop-kde-org/content/hig/`.
Where we depart from them, and what the toolkit cannot do, is in
[`REGISTER.md`](REGISTER.md) and is not repeated here.

## How to use it

- A stage that builds interface designs against this document. Its SPEC draws each new window as
  a wireframe with the conventions and the notes of [Wireframes](#wireframes), and a reviewing
  agent applies the [Checklist](#checklist) to the pictures and their notes.
- When the stage closes, the checklist is applied again, to the built window.
- A stage that changes the design rewrites the passage here in place, and redraws the pictures
  the change touches.
- Contacts, calendar and tasks are designed in their own stages, under the same principles.

Sources are cited as: a page and heading of KDE's guidelines; "WCAG" with a criterion of the Web
Content Accessibility Guidelines 2.2; "EN" with a clause of EN 301 549 V4.1.1; a row of
[`THREAT-MODEL.md`](THREAT-MODEL.md); a rule of the
[umbrella specification](superpowers/specs/2026-12-07-umbrella-v2-design.md), §4; a section of
[`ARCHITECTURE.md`](../ARCHITECTURE.md); or, where the guidelines are silent, a report under
[`superpowers/research/stage-11/`](superpowers/research/stage-11/), named by file and section.

## Principles

### Simple by default

| Id | Principle | What it asks of a design | Source |
| --- | --- | --- | --- |
| P-01 | The window shows mail and few controls | A control is on screen only if it is used daily; everything else is in the menu bar, the palette or settings | `simple_by_default.md`, "Show the most important UI elements" |
| P-02 | Nothing needed daily is hidden | Reply, Archive and Move to Trash are visible for the open message, and no daily function is reached only by hover, gesture, context menu or shortcut | The same heading; `prior-art-named.md`, "Objections to the Spark 3 redesign" |
| P-03 | Defaults need no choice | The program works as installed, and set-up asks only what it cannot find out | `simple_by_default.md`, "Be welcoming, not demanding or baffling" and "Use sensible defaults" |
| P-04 | Removal can be undone | A removed message goes to Trash and the action offers Undo; only permanent deletion asks first | `simple_by_default.md`, "Maximize safety"; WCAG 3.3.4 |
| P-05 | The change is its own report | Success is shown by the thing changing, not by a message; a failure is never silent and says what the user can do | `status_changes.md`, its opening paragraph and "Errors and failures" |
| P-06 | The look is Kirigami's | Components, colours, icon sizes, spacing and durations come from Kirigami; a component of our own is the exception and has a stated reason | `simple_by_default.md`, "Be consistent"; rule 3 |
| P-07 | A window comes back as it was left | Size, arrangement, open mailbox and selected message are kept for each window | `simple_by_default.md`, "Remember history" |

### Powerful when needed

| Id | Principle | What it asks of a design | Source |
| --- | --- | --- | --- |
| P-08 | An action is declared once | The menu bar, the toolbar, a context menu, the palette and the shortcut editor all show the one declaration, so its name, icon, shortcut and state agree everywhere | `ARCHITECTURE.md` §13; `app-components.md`, 3 |
| P-09 | Every function by keyboard, none by keyboard only | Each function can be done without a pointer, and each also has a visible control or a menu entry | WCAG 2.1.1; `powerful_when_needed.md`, "Accelerators for experts" |
| P-10 | Every action has a shortcut with a modifier | Standard actions take the platform's standard keys; the user can change any of them | `powerful_when_needed.md`, "Accelerators for experts" |
| P-11 | Single keys are a choice | A shortcut of one letter works only after the user switches single keys on, only where no text is typed, and can be changed or removed | WCAG 2.1.4; [`REGISTER.md`](REGISTER.md), Departures |
| P-12 | The menu bar holds every action | An action that does not apply now is disabled, never hidden, so the menus do not change shape | `layout_and_nav.md`, "Menus" |
| P-13 | A setting is a valid other way of working | A setting exists to serve a real second habit, not to avoid a design choice or to switch a feature off; no page or group is called "Advanced" | `powerful_when_needed.md`, "Customization increases reach" and "User-driven extensibility" |

### For everyone

| Id | Principle | What it asks of a design | Source |
| --- | --- | --- | --- |
| P-14 | Every control is named | Each control gives assistive technology a name, a role and its state, as far as Qt Quick allows; what it cannot give is registered, never worked round | Rule 20; WCAG 4.1.2 |
| P-15 | Colour is never the only cue | Every state is also shown by weight, shape, an icon or words, and text and controls keep their contrast in every colour scheme | WCAG 1.4.1, 1.4.3, 1.4.11; `status_changes.md`, "Color" |
| P-16 | The user's settings are followed | The system's colour scheme, contrast and motion settings are honoured, and text size has a control of our own | EN 11.7; WCAG 1.4.4 |
| P-17 | A change is announced, not shown only | A change of state that a sighted user sees is also announced, without moving focus | WCAG 4.1.3 |
| P-18 | Focus is visible and stays put | The focused item is always drawn, focus moves only when the user moves it, and after a close or a removal it returns to a stated place | WCAG 2.4.7, 2.4.3, 3.2.1 |
| P-19 | Every layout works in every script | A window mirrors for right-to-left languages, a label has room to grow by half, and heights come from measured text | Rule 21; `layout_and_nav.md`, "Right-to-left languages"; `text_and_labels.md`, "Translation"; `accessibility-and-languages.md`, C7 |
| P-20 | Every word is translatable | Each string is a whole phrase in QML, through KDE's `i18n` with context; the core gives codes, never words | Rule 9; `ARCHITECTURE.md` §13; ki18n's `programmers-guide.md`, "No word puzzles" |

### Safe with mail nobody vouches for

| Id | Principle | What it asks of a design | Source |
| --- | --- | --- | --- |
| P-21 | A string we did not write is shown plain | Text from a message, a server or the user is drawn as plain text and isolated from the direction of the text around it | MD-10, MD-09; `accessibility-and-languages.md`, C9 |
| P-22 | A security state has a fixed place | Each security or privacy state has one place, fixed words, an icon and one action; only a failure is shown, never a sign of safety | TR-19, LG-05; `THREAT-MODEL.md` §5.1; `prior-art.md`, "What this means for the stage" |
| P-23 | A warning is dismissed where it is | A warning can be dismissed for the message it is on, and is never switched off only for all mail | `prior-art.md`, "Worth avoiding" |
| P-24 | QML opens nothing | A click on a link or an attachment is an intent that the core decides; no part of the interface opens a link or a file by itself | LI-06; `ARCHITECTURE.md` §13 |
| P-25 | An action never waits for the network | An action changes the window within one frame, and work that lasts more than a second shows progress | `ARCHITECTURE.md` §3, P8, and §17; `simple_by_default.md`, "Optimize launch time and UI responsiveness" |

## Windows, pages and panes

### The main window

A `Kirigami.ApplicationWindow` with, from the top: a menu bar, one toolbar, and three columns.

- **Mailbox tree,** at the leading side. "All Inboxes" is its first entry, then each account
  with its mailboxes. At its foot is a switcher of at most five destinations (mail, contacts,
  calendar, tasks); only mail exists until their stages.
- **Message list.** A row is one message.
- **Reading pane,** in one of three places chosen in the View menu: beside the list, below it, or
  hidden. Hidden, the list takes the width.
- **Details panel,** at the trailing side, with the sender's details. It is open when the window
  has room for it as a column beside panes of their default widths, and closed otherwise. Once
  the user opens or closes it, that choice is kept.

The toolbar holds New Message, the search field, and the actions of the open message: Reply,
Reply All, Forward, Archive, Move to Trash and Move to…; at its trailing end is the button of the
details panel. The search field searches the open mailbox first. When the window is too narrow
for all of them, actions fold into the toolbar's overflow menu. Reply All, Forward and Move to…
fold first. New Message, the search field, Reply, Archive and Move to Trash stay, each marked
`Kirigami.DisplayHint.KeepVisible`; when the message is a page over the list, the toolbar is the
message's, and New Message and the search field are the list's.

With several rows selected, the reading pane shows how many are selected and the actions that
apply to all of them.

### Widths

Widths are in grid units (`Kirigami.Units.gridUnit`), so they grow with the text size.

| Pane | Default | Smallest | Largest |
| --- | --- | --- | --- |
| Mailbox tree | 15 | 10 | 25 |
| Message list | 22 | 16 | what is left |
| Reading pane | what is left | 24 | what is left |
| Details panel | 16 | 16 | 16 |

The user moves two dividers: between tree and list, and between list and reading pane. Each is
moved by pointer and by keyboard. Neither `ColumnView` nor `SplitView` moves a divider by key, so
stage 12 settles the means.

The details panel opens as a column when the reading pane keeps its smallest width beside it. To
make room the message list gives up width first, down to its smallest, and then the tree; both
take their widths back when the panel closes. Where that is not enough, the panel is a drawer
over the reading pane.

### When the window is narrow

What leaves, in order, as the window's width in grid units falls:

| Below | What happens |
| --- | --- |
| 66 | The details panel is no longer a column: it opens as a drawer over the reading pane |
| 50 | The reading pane leaves. Enter shows the message as a page over the list, with a way back |
| 26 | The mailbox tree leaves. A button in the toolbar and the pane keys still show it, over the list |

The smallest supported window is 320 by 256 px at the default text size, the size at which
EN 11.1.4.10 asks that nothing be lost. At that size the list is the whole window; the toolbar
keeps the tree's button, New Message and the overflow menu, and the search field is reached by
its key or from that menu. A menu bar inside the window that is wider than the window gives way
to one menu button at the toolbar's trailing end, which holds the same menus.

The same rule serves large text: at twice the text size a grid unit is twice as large, so a
window of 1280 px has about 36 units and shows the tree and the list.

### Other windows

| Window | Opens by | Notes |
| --- | --- | --- |
| A second main window | New Window | The same kind; each has its own state |
| A message | Enter or a double click on a row; Open in New Window | A reading surface: the message's toolbar, header and body. Escape closes it and returns to its row. There are no tabs |
| The composer | New Message, Reply, Reply All, Forward | One window for each draft |
| Account set-up | First run, when no account exists; the settings' accounts page | Asks for the address, then only what cannot be found out |
| Settings | The program's settings action | A list of pages at the leading side |

None of them is modal: the main window stays usable behind each. A dialog is used only for a
decision that is needed now, which here is the confirmation of permanent deletion
(`getting_input.md`, "Interrupting the user to ask for input").

### State

- **A window keeps:** the reading pane's place, the widths, the open mailbox, the selected
  message, and whether the details panel is open.
- **The program keeps:** the accounts, the text size, the row density, the delay before a message
  is marked read, and whether single keys are on.

Both are kept through the shell objects, in the store (`ARCHITECTURE.md` §13). Changed shortcuts
are the one exception: `kirigami-app-components` keeps them in its own KConfig file. Kirigami's
`WindowStateSaver` writes to KConfig too, and is not used.

### macOS and Windows

On macOS the menus are in the system's menu bar. Quit, Settings… and About are in the application
menu, where macOS expects them, and a Window menu is added. Qt moves into the application menu
any entry whose text begins with "Config", "Setting", "Setup", "Preference" or "Options", as if it
were the program's settings; "Configure Keyboard Shortcuts…" must stay in the Settings menu, and
stage 12 settles the means. ⌘ stands for Ctrl and ⌥ for Alt. Menus have no access keys there.

On Windows the same design holds with the menu bar in the window and access keys on. None of it
has been run there; stage 62 shows it.

## Keyboard

Every function can be done by keyboard alone, and none by keyboard only (P-09).

### Regions

F6 moves focus to the next region and Shift+F6 to the previous one, in this order, which is the
reading order and so reverses on screen in a right-to-left window:

1. the account banner, when one shows;
2. the mailbox tree;
3. the message list;
4. the reading pane;
5. the details panel, when open.

The toolbar and the search field are not regions. They come first in the Tab order, before the
first region. Inside a region Tab moves between its parts: in the reading pane, the header, the
banners of the message, the attachments and the body.

On macOS the function keys need Fn on most keyboards, so the two actions have a second binding
there: ⇧⌘] and ⇧⌘[, Qt's standard keys for the next and previous child.

### The mailbox tree and the message list

The keys follow the tree view and listbox patterns of the WAI-ARIA Authoring Practices
([`STANDARDS.md`](STANDARDS.md)).

- **In the tree** the arrows move the cursor only. Enter or Space opens the mailbox under it. A
  click opens at once.
- **In the list** moving the cursor shows the message in the reading pane, once the key rests: a
  held key loads nothing until it is released. Enter opens the message in its own window.
- **Marking read.** A message is marked read when it has been shown for two seconds. The delay is
  a setting, from none to never. The cursor passing over a row marks nothing.
- **Selection.** Shift with an arrow extends the selection; Select All selects every row.

### Where focus goes

| After | Focus goes to |
| --- | --- |
| A message is removed from the list | The row that takes its place, or the row before when it was the last |
| A dialog or a window closes | The control that opened it |
| A pane is hidden | The message list |
| A message's own window closes | The message's row in the list it was opened from |
| A banner is dismissed | The region that had focus before the banner |

Moving focus alone changes nothing but what the list shows in the reading pane (WCAG 3.2.1).

### Actions

One table of every action. The menu bar, the toolbar, context menus, the palette and the shortcut
editor read the one declaration of each (P-08). A button that completes a form or a dialog, such
as Continue or Cancel, is not an action in this sense.

A shortcut with a modifier is chosen by the first of these that gives one:

1. Qt's `StandardKey` for the action.
2. KDE's `KStandardShortcut` for it.
3. The key on which at least two of KMail, Thunderbird, Apple Mail and classic Outlook agree.
4. Apple Mail's key, with ⌘ read as Ctrl and ⌥ as Alt elsewhere.

No default takes a key that Qt's or KDE's standard sets give to another action this program has,
or a key the system itself takes, and none is Ctrl+Alt with a letter, digit or sign, which
Windows reads as AltGr on many keyboards; Search Mail and KDE's own key for the shortcut editor
are the two that were kept. An action the rule leaves without a key is given one here, by what
one of the four programs uses or by a letter of its name, so that every action has a default the
user can change. About zganda alone has none, as KDE's standard set gives About none. The five
marked † also have a single key; Search Mail takes the key macOS programs use to reach a search
field.

| Menu | Action | Linux and Windows | macOS | Single key | Icon |
| --- | --- | --- | --- | --- | --- |
| File | New Message | Ctrl+N | ⌘N | C | `mail-message-new` |
| | New Window | Ctrl+Shift+N | ⌥⌘N | | `window-new` |
| | Add Account… | Alt+Shift+N | ⌃⌘N | | `list-add` |
| | Reconnect | F5 | ⇧⌘N | | `view-refresh` |
| | Sign In… | Alt+Shift+I | ⌃⌘I | | `dialog-password` |
| | View Certificate | Alt+Shift+C | ⌃⌘C | | `view-certificate` |
| | Close | Ctrl+W | ⌘W | | `window-close` |
| | Quit | Ctrl+Q | ⌘Q | | `application-exit` |
| Edit | Undo | Ctrl+Z | ⌘Z | | `edit-undo` |
| | Redo | Ctrl+Shift+Z | ⇧⌘Z | | `edit-redo` |
| | Cut, Copy, Paste | Ctrl+X, Ctrl+C, Ctrl+V | ⌘X, ⌘C, ⌘V | | `edit-cut`, `edit-copy`, `edit-paste` |
| | Select All | Ctrl+A | ⌘A | | `edit-select-all` |
| | Find in Message | Ctrl+F | ⌘F | | `edit-find` |
| | Search Mail † | Ctrl+Alt+F | ⌥⌘F | / | `search` |
| View | Reading Pane: Beside the List, Below the List, Hidden | Ctrl+Shift+1, Ctrl+Shift+2, Ctrl+Shift+3 | ⌥⌘1, ⌥⌘2, ⌥⌘3 | | `view-split-left-right`, `view-split-top-bottom`, none |
| | Show Mailboxes | Ctrl+Shift+B | ⌃⌘S | | `sidebar-expand-left` |
| | Show Details Panel | Ctrl+Shift+D | ⌥⌘I | | `documentinfo` |
| | Compact Rows | Ctrl+Shift+H | ⇧⌘H | | |
| | Zoom In | Ctrl++ | ⌘+ | | `zoom-in` |
| | Zoom Out | Ctrl+- | ⌘- | | `zoom-out` |
| | Reset Zoom | Ctrl+0 | ⌘0 | | `zoom-original` |
| | Enlarge Message Text, Shrink Message Text, Reset Message Text Size | Alt++, Alt+-, Alt+0 | ⌃⌘+, ⌃⌘-, ⌃⌘0 | | `format-font-size-more`, `format-font-size-less`, none |
| Go | Next Message † | Ctrl+] | ⌘] | J | `go-down` |
| | Previous Message † | Ctrl+[ | ⌘[ | K | `go-up` |
| | Next Unread | Ctrl+J | ⌘J | | |
| | Go to Mailbox… | Ctrl+L | ⌘L | | `go-jump` |
| | Next Pane | F6 | F6, ⇧⌘] | |  |
| | Previous Pane | Shift+F6 | ⇧F6, ⇧⌘[ | |  |
| | Where Am I | Ctrl+Shift+W | ⌃⌘W | | |
| Message | Reply | Ctrl+R | ⌘R | R | `mail-reply-sender` |
| | Reply All | Ctrl+Shift+R | ⇧⌘R | A | `mail-reply-all` |
| | Forward | Ctrl+Shift+F | ⇧⌘F | F | `mail-forward` |
| | Archive † | Ctrl+Shift+A | ⌃⌘A | E | `archive-insert` |
| | Move to Trash | Delete | Delete | | `trash-empty` |
| | Delete Permanently… | Shift+Delete | ⇧Delete | | `edit-delete` |
| | Move to… | Ctrl+Shift+M | ⌃⌘M | | `edit-move` |
| | Mark as Read | Ctrl+M | ⌥⌘U | | `mail-mark-read` |
| | Mark as Unread | Ctrl+U | ⇧⌘U | | `mail-mark-unread` |
| | Flag | Ctrl+Shift+L | ⇧⌘L | | `flag-red` |
| | Open in New Window | Ctrl+O | ⌘O | |  |
| | Show Remote Content | Ctrl+Shift+I | ⇧⌘I | | `view-visible` |
| | Open Attachment | Ctrl+Shift+O | ⇧⌘O | | `document-open` |
| | Save Attachment As… | Ctrl+Shift+S | ⇧⌘S | | `document-save-as` |
| | Save All Attachments… | Alt+Shift+S | ⌥⌘S | | `document-save-all` |
| | Copy Address | Ctrl+Shift+C | ⇧⌘C | | `edit-copy` |
| Settings | Single-Key Shortcuts | Alt+Shift+K | ⌃⌘K | | |
| | Configure Keyboard Shortcuts… | Ctrl+Alt+, | ⌥⌘, | | `configure-shortcuts` |
| | Configure zganda… (Settings… on macOS) | Ctrl+Shift+, | ⌘, | | `configure` |
| Help | Keyboard Shortcuts † | Ctrl+/ | ⌘/ | ? | `input-keyboard` |
| | Find Action… | Ctrl+K | ⌘K | |  |
| | About zganda | | | | `help-about` |
| Composer | Send | Ctrl+Return | ⌘Return | | `mail-send` |
| | Save Draft | Ctrl+S | ⌘S | | `document-save` |
| | Attach File… | Ctrl+Shift+A | ⇧⌘A | | `mail-attachment` |
| | Show Cc and Bcc | Ctrl+Shift+B | ⌥⌘B | | |
| | Discard Draft | Ctrl+Shift+Delete | ⌥⌘⌫ | | `trash-empty` |

The composer's actions are in the composer's own
menus, with Close, the Edit menu, the zoom actions, the Settings menu and the Help menu. An icon
is the action's in every menu, toolbar and palette row; an action with none shows none. The three
attachment actions and Copy Address are also the menu of an attachment and of an address.

### Single keys

Off until the user switches them on, in the Settings menu or in settings. Once on:

- a single key acts only where no text is typed. An editable text takes every key pressed alone or
  with Shift before a shortcut sees it, so no code of ours decides this; over the reading pane,
  which is read-only, the key acts;
- a single key never acts while an input method composes. Stage 12 shows this by a test, since it
  was read from Qt's source and not run;
- each can be changed or removed in the shortcut editor, and the list is one key away (?);
- each such action can be undone or is harmless to repeat (WCAG 2.1.4).

### The command palette

Find Action… opens the palette in any window, the composer included. It lists every action that
applies now, each with its shortcut, in the order the actions are declared, and filters as the
user types. The chosen action acts on the window the palette was opened in. It does not rank by
recent use.

Inside a text field on Linux, Qt gives Ctrl+K to deleting to the end of the line; the palette's
shortcut takes precedence there. On macOS ⌘K is the key many programs give to adding a link;
stage 30 gives that its own shortcut.

## Components

Kirigami first, then Kirigami Addons, then a component of our own (rule 3). "Kirigami" is
`org.kde.kirigami`; "Controls" is `QtQuick.Controls` in KDE's desktop style; "the library" is
`kirigami-app-components`. The survey behind each row is `hig-and-components.md`, "3.2 Part by
part" and "4. What needs a component of our own", and `app-components.md`, "3. What it gives".

| Part | Component | What it gives | What we add | Source |
| --- | --- | --- | --- | --- |
| Window frame | `Kirigami.ApplicationWindow` | Mirroring of the whole tree, passive notifications, drawers | The arrangement of panes, with the keys that move focus between them and move a divider: neither `ColumnView` nor `SplitView` has keys (`second-read.md`, row 2) | `hig-and-components.md`, 3.2 and 4 |
| Menu bar | Controls `MenuBar`, `Menu` | The system's menu bar on macOS; access keys on Linux and Windows | The menus, filled from the declared actions | `hig-and-components.md`, 3.2; `layout_and_nav.md`, "Menus" |
| Toolbar | `Kirigami.ActionToolBar` | The overflow menu, mirroring, the button role, a tooltip from the action's text | The display hints that say which actions stay when the window is narrow | `hig-and-components.md`, 3.2 |
| An action | The library's `ActionCollection` and `ActionData` | One declaration with name, icon, shortcut and state, read by the palette and the editor (`second-read.md`, row 6) | The declarations, and in each window one `Kirigami.Action` bound to each, for the menu bar, the toolbar and context menus, which the library does not build | `app-components.md`, 3; `ARCHITECTURE.md` §13 |
| Command palette | The library's `ActionsExplorer` | A search dialog over the declared actions, with each shortcut | Nothing | `app-components.md`, 3 |
| Shortcut editor | The library's `ShortcutsEditor`, as the page `ShortcutsSettingsModule` | Recording of a key; clash warnings; KConfig storage | `allowModifierlessShortcuts` set, so that a bare letter can be recorded | `app-components.md`, 3; `second-read.md`, row 6 |
| Mailbox tree and its row | `ListView` with a Controls `ItemDelegate`; a row of our own | Up and Down; the delegate's style, focus frame and hover | The row's content, the tree keys, and the states "expandable" and "expanded". No library tree serves a model of ours ([`REGISTER.md`](REGISTER.md)) | `hig-and-components.md`, 3.2 and 4 |
| Message list and its row | `ListView` with a Controls `ItemDelegate`; a row of our own | The same | The row's content and its spoken name. Kirigami's delegates hold too few fields | `hig-and-components.md`, 3.2 and 4; `displaying_content.md`, "Lists and grids" |
| A pane that is empty, loading or failed | `Kirigami.PlaceholderMessage`, `Kirigami.LoadingPlaceholder` | Icon, text, one helpful action; the text is announced when shown | Our own words only; a code beside a failure | `hig-and-components.md`, 3.2; `text_and_labels.md`, "Placeholders" |
| Search field | `Kirigami.SearchField` | Name, clear button, a key that focuses it, mirrored padding | The placeholder "Search mail", and Search Mail's key in place of its default, which is Find's | `hig-and-components.md`, 3.2 |
| Reading pane's header | Ours, from `Kirigami.Heading`, `Kirigami.SelectableLabel` set to plain text, `Kirigami.Chip` | The parts' own roles | The block itself: nothing exists. One Tab stop, with the addresses inside it | `hig-and-components.md`, 4 |
| Attachment list | Ours: a `GridView` with a Controls `ItemDelegate` | Cells of one width that wrap onto further lines; the four arrow keys; the delegate's style and role | The cell: name, type and size, and its menu. Nothing exists | `hig-and-components.md`, 4 |
| Plain-text body | A read-only Controls `TextArea`, format plain | Selection, copying, a caret and the text interface for a screen reader | Nothing. It is the accessible way to read every message | `outlook-accessibility.md`, 5, row 21 |
| HTML body | Ours: the surface Blitz draws | Nothing: it exposes no text to a screen reader ([`REGISTER.md`](REGISTER.md)) | Stage 25 builds it | `hig-and-components.md`, 4 |
| Banner | `Kirigami.InlineMessage` | The alert role, a type icon, actions, a close button | Our own words only. A string from mail goes in a plain label beside it | `hig-and-components.md`, 3.2; `status_changes.md`, "In-app notifications" |
| Passive notification | `showPassiveNotification` of the window | Text, one action, a timeout | Our own words only; Undo as its action | `simple_by_default.md`, "Maximize safety" |
| Confirmation | `Kirigami.PromptDialog` | A modal prompt; Escape closes | Our own words only, in title and subtitle | `getting_input.md`, "Interrupting the user to ask for input" |
| File dialog | `QtQuick.Dialogs` `FileDialog` | The system's dialog | Nothing. The chosen path goes to the core (P-24) | The same heading |
| Details panel | `Kirigami.OverlayDrawer` at the trailing edge, or a column of the window when wide | A drawer that takes any content, on demand | Its content | `prior-art-named.md`, "Details panel on the trailing side" |
| Switcher | `Kirigami.NavigationTabBar` | Up to five destinations; takes the footer position (`second-read.md`, row 8) | Its place at the foot of the mailbox tree | `layout_and_nav.md`, "Navigation" |
| Mailbox tree when narrow | `Kirigami.OverlayDrawer` at the leading edge | The drawer and its shade; Escape or a press outside closes it | The tree as its content | [When the window is narrow](#when-the-window-is-narrow) |
| Divider between panes | The handle of a Controls `SplitView` | Dragging with the pointer | Movement by key, which it lacks; stage 12 settles the means | [Widths](#widths) |
| Message window | A second `Kirigami.ApplicationWindow` | The window's own menu bar and toolbar | The reading pane's parts as its one page; Escape closes it | [Other windows](#other-windows) |
| Certificate window | A window of ours, from a banner, a `ListView` of labels and a form | The parts' own roles | The chain, the details, the failure's code and what the user can do; one button, Close | TR-04 |
| A control by itself | Controls `Button`, `Label`, `TextField`, `ComboBox`, `CheckBox`, `RadioButton`, `SpinBox` | The desktop style's look, keys and role | A name where the control shows no text | Rule 3 |
| Composer window | A second `Kirigami.ApplicationWindow`; Controls `TextArea` with `Kirigami.SpellCheck` | Text editing, spelling, the window's own menu bar and toolbar | The fields' arrangement; stage 28 builds it | `hig-and-components.md`, 3.2 |
| Recipient field | Ours, from `Kirigami.Chip` and a text field | The chip's look and close button | Keys, names, completion and the announcement of a suggestion. `Chip` has no key handling of its own | `hig-and-components.md`, 4 |
| A form | `Kirigami.forms`: `Form`, `FormGroup`, `FormEntry`, `FormAction` | Label and control in pairs, aligned; each label tied to its control | The entries (`second-read.md`, row 7), and the input hints that say what a sign-in field holds | `hig-and-components.md`, 3.1; Kirigami's `src/forms/flat/FormEntry.qml` |
| Account set-up | Pages on the window's page stack, with `Kirigami.forms`, `Kirigami.PasswordField`, `Kirigami.InlineMessage` | Forms, a password field, a way back | The steps. Neither library has a wizard | `hig-and-components.md`, 3.2; `simple_by_default.md`, "Be welcoming, not demanding or baffling" |
| Settings window | The library's `SettingsView` with `SettingsModule` pages, in a window of ours | The list of pages, a search over them, the shortcuts page | The window, so that it is not modal: Addons' settings window always is (`second-read.md`, row 5) | `second-read.md`, rows 5 and 6; the library's `src/settings/SettingsView.qml` |
| About | `Kirigami.AboutPage` | The standard layout and the licences | The program's data | `hig-and-components.md`, 3.2 |
| A notification of the system | None yet | | Stage 32 proposes its library. It shows the least content by default, and a sender or a subject it shows is escaped | MD-18, MD-20 |

Four Kirigami components read their text as markup and have no property to change that: the
banner, a prompt dialog's subtitle, a placeholder message and a passive notification
(`second-read.md`, row 1). They carry only our own words. A string from mail or from the user is
shown beside them in a label whose format is plain (MD-10), and the notes of a picture say which
strings those are.

An icon is a Breeze icon by name (`icons/_index.md`, "Implementation details"). An icon that
shows a direction takes its `-rtl` form in a right-to-left window. Breeze has that form for some
icons and not for reply, reply all and forward, so three icons are bundled, and no others:
mirrored copies of Breeze's own, in the program's icon folder under the names Breeze would give
them (`mail-reply-sender-rtl`, `mail-reply-all-rtl`, `mail-forward-rtl`). They go when Breeze has
its own.

Tooltips and the way a control is pressed are the desktop style's. A tooltip shows while the
pointer is over its control, with no time limit, and closes when the pointer leaves
(`qqc2-desktop-style`, `org.kde.desktop/ToolTip.qml`). A control acts when the press is released,
and a component of our own does the same.

## Accessibility

The target is EN 301 549 V4.1.1 (2026-09): clause 11, which asks of software the level A and AA
criteria of WCAG 2.2, with clauses 11.5 to 11.7, 5.10 and 12.3. It is met as far as Qt Quick
allows. That is not a claim of conformance: what Qt Quick cannot give is listed in
[`REGISTER.md`](REGISTER.md), and a design never rests on it.

### The criteria

Fifty of the fifty-five criteria apply to software; the standard voids 2.4.1, 2.4.5, 3.1.2, 3.2.3
and 3.2.6 (`accessibility-and-languages.md`, A2). "Checklist" names the item of the
[Checklist](#checklist) that asks it.

| Criterion | What it asks of a mail window | Answered by |
| --- | --- | --- |
| 1.1.1 Non-text content | A name for every icon button, mark and picture | Checklist X1; [What a row says](#what-a-row-says) |
| 1.2.1 to 1.2.5 Audio and video | Nothing: the program presents no media of its own | Nothing in a mail window |
| 1.3.1 Info and relationships | Labels, headings, groups and lists reach assistive technology, not only the eye | P-14; checklist X1, X9 |
| 1.3.2 Meaningful sequence | The order assistive technology reads is the reading order | Checklist K4 |
| 1.3.3 Sensory characteristics | No text points to a control by its place, shape or colour | [Words](#words) |
| 1.3.4 Orientation | Nothing: no hardware we run on is meant to be turned | Nothing in a mail window |
| 1.3.5 Identify input purpose | The fields of signing in say what they hold, where the toolkit can | [Components](#components), a form |
| 1.4.1 Use of colour | Unread, flagged, selected, focused and failed are not shown by colour alone | Checklist X3 |
| 1.4.2 Audio control | Nothing: no sound of ours lasts three seconds | Nothing in a mail window |
| 1.4.3 Contrast | Text at 4.5 to 1, large text at 3 to 1, in every colour scheme | Checklist F4 |
| 1.4.4 Resize text | Text to twice its size with nothing lost | Checklist X6 |
| 1.4.5 Images of text | No text is drawn as a picture | [Finish](#finish) |
| 1.4.10 Reflow | Nothing lost at 320 by 256 px | Checklist A3 |
| 1.4.11 Non-text contrast | Icons, control edges and the focus frame at 3 to 1 | Checklist F4 |
| 1.4.12 Text spacing | Nothing in our own windows; an HTML message's text is stage 25's | Nothing in a mail window |
| 1.4.13 Content on hover or focus | A tooltip stays while the pointer is over its control. The toolkit's tooltip cannot be closed by a key without moving the pointer, nor hovered itself: a gap | [Components](#components), under the table; [The bar](#the-bar) |
| 2.1.1 Keyboard | Every function by keyboard | Checklist K2 |
| 2.1.2 No keyboard trap | Focus can leave every pane, editor and message | Checklist K4 |
| 2.1.4 Character key shortcuts | A single key can be switched off and changed | [Single keys](#single-keys); checklist K6 |
| 2.2.1 Timing adjustable | A time limit can be lengthened or switched off | Checklist X8 |
| 2.2.2 Pause, stop, hide | Nothing moves by itself but a progress indicator. New mail joins the list as it arrives, which is what the list is for, and the current row stays where it is | This row |
| 2.3.1 Three flashes | Nothing flashes | Nothing in a mail window |
| 2.4.2 Titled | Every window has a title that says what it is | Checklist X10 |
| 2.4.3 Focus order | Tab order keeps meaning; a closed dialog gives focus back | Checklist K5 |
| 2.4.4 Link purpose | Nothing of ours: the only links are a message's own | Nothing in a mail window |
| 2.4.6 Headings and labels | A heading or label says what it is for | [Words](#words) |
| 2.4.7 Focus visible | The focused item is always drawn | P-18; checklist X3 |
| 2.4.11 Focus not obscured | A banner or a notification never covers the focused item | Checklist S1 |
| 2.5.1 Pointer gestures | No function needs a path or several fingers | Checklist K3 |
| 2.5.2 Pointer cancellation | A control acts on release | [Components](#components), under the table: the desktop style's controls |
| 2.5.3 Label in name | A spoken name holds the visible label | Checklist X2 |
| 2.5.4 Motion actuation | Nothing: no function is driven by moving the device | Nothing in a mail window |
| 2.5.7 Dragging movements | Moving mail to a mailbox and moving a divider also work without dragging | Checklist K3 |
| 2.5.8 Target size | A pointer target is at least 24 by 24 px | Checklist X7 |
| 3.1.1 Language | The interface's language is the locale's, and the platform can tell which | [Language and script](#language-and-script) |
| 3.2.1 On focus | Focus alone changes no context | Checklist K7 |
| 3.2.2 On input | Changing a setting or a field moves nothing else | [Finish](#finish) |
| 3.2.4 Consistent identification | The same function has the same name and icon everywhere | Checklist W3 |
| 3.3.1 Error identification | An error says in words what is wrong, and where | Checklist S3 |
| 3.3.2 Labels or instructions | Every input has a visible label | [Components](#components), a form |
| 3.3.3 Error suggestion | An error says how to go on | Checklist S3 |
| 3.3.4 Error prevention | Removing can be undone, or is confirmed | Checklist F1 |
| 3.3.7 Redundant entry | Set-up does not ask the same thing twice | P-03 |
| 3.3.8 Accessible authentication | Signing in sets no puzzle, and accepts pasting and a password manager | [Components](#components), account set-up; the notes of picture 15 |
| 4.1.2 Name, role, value | Every control gives its name, role, state and value | Checklist X1, X9 |
| 4.1.3 Status messages | A change of status is announced without moving focus | Checklist X5 |

What the standard asks beyond those criteria:

- **11.5,** interoperability with assistive technology: roles, states, names, values, text,
  actions, focus and selection reach the platform's accessibility service. Qt Quick gives most;
  the register lists what it does not.
- **11.6.2:** nothing of ours disrupts an accessibility feature of the platform.
- **11.7,** user preferences: see [The system's settings](#the-systems-settings).
- **5.10,** authoring tools, which covers the composer: a message sent as HTML keeps alternative
  text and lets the user set it. Stages 28 and 30 owe it.
- **12.3:** the program's help names its accessibility features. Stage 63 writes it.

### The bar

The bar is classic Outlook on Windows, as six things (`outlook-accessibility.md`, "5. Behaviours
worth matching"):

1. every function by keyboard, with F6 between named regions;
2. one well-composed announcement for a row;
3. changes of state announced;
4. a message's own window as a simple reading surface, with Escape back to the row;
5. a plain-text way to read every message;
6. help with writing an accessible message (5.10 above).

What classic Outlook gives and Qt Quick cannot: a mailbox's level and position in the tree; the
list's selection, asked for by assistive technology; column headers and movement by cell; a true
"n of m" on each row; headings, lists and tables inside a message; and a spelling error marked in
the text. Each is a gap the register holds or would hold, never worked round with machinery of
our own. One more is the toolkit's own and not a matter of Outlook: a tooltip cannot be closed
by a key while the pointer stays, nor hovered itself, which WCAG 1.4.13 asks
(`qquicktooltip.cpp`, `qquickpopup.cpp`).

### What a row says

A message row has one spoken name, composed in this order:

1. status words, only for a state that is not the normal one: "Unread", "Flagged", "Has
   attachment", "Replied", "Forwarded";
2. the sender;
3. the subject;
4. the date;
5. for a conversation of more than one message, the count.

It says no position. The sender and the subject are isolated (P-21). The order is the order of
the visible fields; a setting that reorders both is a later stage's.

A mailbox row says its name, its unread count when above zero, and whether it can be expanded and
is.

### Where am I

A row does not say its position, since it would be said on every row. Instead:

- when a mailbox opens or a search finishes, the program announces once the mailbox, its account,
  the number of messages and the number unread;
- the action Where Am I announces, on demand, the region that has focus, the mailbox, and the
  current row's place among the rows.

Both use Qt's `Accessible.announce`, politely; only a failure is announced assertively
(`second-read.md`, row 3).

### What is announced

| Change | Announcement |
| --- | --- |
| A message is moved, archived, trashed, flagged or marked | The action's result, in a few words |
| A banner appears | Its words |
| A pane becomes empty or fails | Its placeholder's words |
| New mail arrives in the open mailbox | The number of new messages |
| An action fails | Its words and code, assertively |

None of them moves focus.

### The system's settings

- **Colour scheme and contrast** are the platform's, through Kirigami's theme; no colour is our
  own (P-06).
- **Motion.** Every animation of ours is shortened to nothing when the system asks for reduced
  motion. Kirigami's own durations do not read that preference on every platform; stage 12
  settles how far they can be covered.
- **Text size.** Zoom In, Zoom Out and Reset Zoom scale the whole interface, since the system's
  text-size setting does not reach Qt on every platform. The reading pane has its own zoom beside
  it, for the message alone. Both are kept (P-07).

### The checks every window passes

Stage 12 builds them, and proposes their tools:

1. **In the gate:** a walk of the window's own accessibility tree for a role and a name on every
   control, with checks of focus order, cut text and target size.
2. **Once a stage, on the Linux desktop:** a pass over AT-SPI for states and actions.
3. **By hand, at a stage's end:** the same walk on macOS.

Testing with a screen reader itself is not done before 1.0.

## Language and script

Nothing assumes a script or a direction (rule 21).

### Mirroring

In a right-to-left window these reverse:

- the order of the columns, the menu bar and the toolbar;
- the side of every mark in a row: the unread dot, the flag, the attachment mark, the date;
- the tree's indent and every disclosure arrow and chevron;
- the alignment of every label of ours, and of a mailbox's name, which stays beside its icon;
- an icon that shows forward or backward motion, which takes its `-rtl` form.

These never reverse (`icons/localization/index.md`, "Icons Representing Forward Motion" and its
asides; `layout_and_nav.md`, "Right-to-left languages"):

- the direction of a string's own text: a Latin or Japanese subject reads left to right inside
  the mirrored row;
- the alignment of a string from mail, which follows the string and not the window: a sender, a
  subject, a preview and a file's name each start at the side their own text starts from, inside
  the place the row gives them. A Persian subject is at the right in an English window, and an
  English one at the left in a Persian window. Qt's text items do this when no alignment is set
  (`qquicktext.cpp`), so such a label sets none;
- numbers, times, dates and sizes;
- a clock, a media control, a progress bar, a picture, a check mark;
- an icon that shows handedness, such as the magnifying glass;
- a slash or emblem laid over an icon.

The usual mistakes: an item placed by `x`, which mirroring does not move; a label with an explicit
left alignment; a label of a string from mail with any explicit alignment; a component of our own
that does not look at its `mirrored` state; and two strings joined into one, which reorder each
other (`accessibility-and-languages.md`, C6 and C9).

### Strings we did not write

A string from a message, a server or the user is isolated from the text around it with the
Unicode isolates (UAX #9), by one function, wherever it is joined with other text: in a label, a
spoken name and a window title (MD-09).

### Room to grow

- A label has room for text half as long again, and no label has a fixed width
  (`text_and_labels.md`, "Translation").
- Text that is cut ends in "…", and its full text is reachable: in a tooltip that also shows on
  keyboard focus, and in the spoken name.
- A row's height comes from the measured height of a sample that holds Latin, CJK, Thai and
  emoji, never from the primary font alone, and is a multiple of 16 px
  ([`REGISTER.md`](REGISTER.md), the entry on Qt Quick's float grid).

### Input methods

Composing text is never cut off: Enter, Escape and shortcuts are not commands while an input
method composes, and a search that filters as the user types waits for the composed text.

### Fonts

The system's fonts come first. The fonts the platform bundles are fallbacks for a script the
system lacks.

### Dates and calendars

A date is shown in the calendar the locale's readers use, where Qt has it: the Jalali calendar
for Persian and Dari, and the Gregorian one otherwise (`QCalendar`, `qcalendar.h`). A setting
lets the user choose the Gregorian calendar. Qt has no Thai Buddhist calendar, so a Thai window
shows Gregorian years, a gap the register holds. The words of a date, their order and the digits
come from the locale through `QLocale`, which takes the calendar; nothing of ours formats a date
by hand.

### Chinese, Japanese, Korean and Thai

A window in one of these languages is arranged as the English one: nothing is mirrored. What
their readers expect comes from Qt and from the translation, and the rule is to add nothing of
our own on top (picture 18):

- **Fonts.** No font is named. Qt takes the system's font for each script, and the form of a Han
  character is the one that font gives for the window's language.
- **Emphasis** is by weight, with a mark beside it: unread is bold and a dot. Nothing is set in
  italics or underlined for emphasis, and no meaning rests on capital letters, which these
  scripts do not have.
- **Line breaks** are Qt's, by the Unicode line-breaking rules: between characters in Chinese and
  Japanese, at spaces in Korean, and inside Thai, which writes no spaces between words, where the
  system gives Qt a Thai word breaker (`qunicodetools.cpp`). No code of ours splits or joins text
  to fit it.
- **Text that is cut** ends in "…" and is cut by Qt (`Text.elide`), never by counting characters,
  so that a character is not parted from the marks above and below it.
- **Heights** are measured, as [Room to grow](#room-to-grow) says: Thai stacks marks above and
  below a line, and a Han character is taller than a Latin letter of the same size.
- **Names** are shown as the message gives them. The program does not reorder a family name and
  a given name, and puts no comma between them.
- **Dates, times and numbers** come from the locale through Qt
  ([Dates and calendars](#dates-and-calendars)).
- **Words** are the translation's: the order of a count and its noun, the access key of a menu,
  and the one plural form these languages have all come through `i18n`.

### The locales every window is run under

From stage 12, every window is run under three: a pseudo-locale that lengthens each string by
half and brackets it, a right-to-left locale (Persian), and a CJK locale (Japanese).

The interface's language is the system locale's, through KDE's `i18n`. A program that follows the
platform's language setting in this way is how WCAG2ICT reads criterion 3.1.1 for software.

## Security and privacy states

Each state has one place, fixed words, an icon and one action (P-22). A banner takes a row of its
own and covers nothing.

| State | Where | Words | Icon | The one action | Source |
| --- | --- | --- | --- | --- | --- |
| Remote content blocked | The message's header, a banner | "Remote content is not shown." | `view-hidden` | Show Remote Content | MD-03 |
| The sender's address fails the confusable checks | The message's header, a warning banner; the address in its revealing form in a plain label under the banner | "This address may imitate another." | `dialog-warning` | Show Details Panel | MD-08, MD-10 |
| Signature | The message's header, a named place at the trailing side of the sender's line | Stage 59 and 60 | `mail-signed` | Stage 59 and 60 | `THREAT-MODEL.md` §7.9 |
| Encryption | The message's header, beside the signature's place | Stage 59 and 60 | `mail-encrypted` | Stage 59 and 60 | `THREAT-MODEL.md` §7.9 |
| Offline | The main window, the account banner above the columns; one banner, whatever the number of accounts | "Offline. Changes are sent when the connection returns." | `network-offline` | Reconnect | `ARCHITECTURE.md` §3, P8 |
| Sign-in failed | The account banner; the account's name in a plain label under it | "Sign-in failed." and the code | `dialog-error` | Sign In… | LG-05 |
| Set-up finds the settings on a server outside the address's domain | Account set-up, a page of its own before any sign-in; a warning banner, with the address and the server's name in plain labels under it | "The settings for this address come from another server." | `dialog-warning` | Continue | AU-13 |
| The server's certificate is not trusted, or TLS fails | The account banner; the account's name in a plain label under it | "The server's certificate could not be verified." and the code | `dialog-error` | View Certificate | TR-19, TR-04 |

- **No sign of safety.** Nothing shows that a connection is secure: no padlock, no shield, no
  "secure" word. Every connection uses TLS, so a sign would say nothing, and its absence would
  never be noticed.
- **No exception.** View Certificate opens a window with the certificate chain, the failure's
  code and what the user can do: check the computer's date and time, then ask the mail provider.
  Nothing in it, or anywhere, lets the user continue past the failure (TR-04).
- **An error** gives plain words, then its code in brackets, then what the user can do; never a
  path, a host's answer or other internal detail (LG-05).
- **Dismissal.** A warning on a message can be closed for that message. Show Remote Content
  shows it for that message. Nothing switches a warning off for all mail only (P-23). Whether a
  choice may be remembered for a sender is stage 25's to settle, since a message chooses the name
  such a choice would be kept under; the header leaves room for that second action and does not
  show one.
- **Account banners** stay while their state holds and are the first focus region. Offline is
  the state of the network, so it has one banner and names no account. Sign-in and certificate
  failures have one banner for each account in that state, with the account's name under it.

## Words

Every string is in QML, through KDE's `i18n` functions with a context, as a whole phrase: none is
built by joining parts, and a phrase with a number uses the plural form (`text_and_labels.md`,
"Translation").

| Rule | What it asks | Source |
| --- | --- | --- |
| Capitals | Title case for actions, buttons, menu entries, window and page titles; sentence case for a sentence, a label before a control, a tooltip, a placeholder and a status message | `text_and_labels.md`, "Capitalization and punctuation" |
| Mood | A label for an action begins with a verb, as a command; longer text is impersonal and avoids "you" | `text_and_labels.md`, "Mood and tone" |
| Length | The important word first; no label on a control longer than "Configure Keyboard Shortcuts" | `text_and_labels.md`, "Word ordering and length" |
| Ellipsis | "…" ends an action's name only when the action always needs more input before it completes; never a placeholder | `text_and_labels.md`, "Ellipses" and "Placeholders" |
| Acronyms | Words before acronyms; TLS, JMAP, IMAP and OAuth appear only in account set-up and in an error's code, in capitals | `text_and_labels.md`, "Acronyms" |
| Placeholders | A search field's placeholder is a short command, "Search mail"; a field with a label shows an example or nothing | `text_and_labels.md`, "Placeholders" |
| Window titles | The main window is "mailbox — account"; a message's window is its subject; the composer is the subject, or "New Message" while it has none. A mailbox's name, an account's name and a subject are strings we did not write, and are isolated (P-21) | `text_and_labels.md`, "Window titles" |
| Dialog titles | A dialog's title repeats the name of the action that opened it | `text_and_labels.md`, "Window titles" |
| Removal | "Move to Trash", with the icon `trash-empty`, for removal that can be undone. "Delete Permanently…", with `edit-delete`, only when nothing can bring the message back. "Delete" alone names neither | `text_and_labels.md`, its opening list; `simple_by_default.md`, "Maximize safety" |
| Reference | Text names a control by its label, never by its place, shape or colour | WCAG 1.3.3 |
| One name | The same function has the same name and the same icon in every window, menu and banner | `simple_by_default.md`, "Be consistent" |

## Finish

What "polished" means, as things a reviewer can check:

- Every list and pane has an empty, a loading and a failed state, each with words and, where one
  helps, an action (`simple_by_default.md`, "Be welcoming, not demanding or baffling").
- Every error names what the user can do next (`status_changes.md`, "Errors and failures").
- Every removal offers Undo, and no action reports its own success (P-04, P-05).
- Defaults need no choice from the user (P-03).
- A setting applies at once, and changing it moves nothing else (`powerful_when_needed.md`,
  "Customization increases reach"; WCAG 3.2.2).
- Spacing, sizes and durations come from `Kirigami.Units` only (`layout_and_nav.md`, "Spacings
  and sizes").
- The window is looked at in the light, the dark and a high-contrast colour scheme
  (`accessibility.md`, "Color").
- An action answers within one frame; work past one second shows progress (P-25).
- No text is drawn as a picture: a label is text, and an icon holds no words (WCAG 1.4.5).

## Room for later features

These are ideas, not features: the umbrella has none of them, and each needs its own stage or a
change to one. The design leaves each a place, so that adding it redraws nothing.

| Candidate | The place it would take |
| --- | --- |
| An inbox grouped by kind | Section headings in the message list |
| Screening of new senders | An entry of the mailbox tree under "All Inboxes", and the second action of a header banner |
| Snooze | An action of the Message menu and the toolbar; an entry of the mailbox tree; a mark at the trailing side of a row |
| Send later | A menu on the composer's Send button; the Outbox's entry of the tree |
| Follow-up reminders | A mark at the trailing side of a row; a banner in the message's header |
| Pins or priority senders | A section at the head of the message list; a mark beside the unread dot |
| Tabs for messages | A tab bar between the toolbar and the columns |
| A choice of shortcut sets | A control above the editor on the settings' shortcuts page |
| A check of a message's accessibility before it is sent | A banner at the head of the composer, and an action of its menus |

## Wireframes

A wireframe shows arrangement, content and states. It does not imitate Breeze. Each is one SVG
file in [`wireframes/`](wireframes/), written by hand, and each has a table of notes here for
what a picture cannot show.

| # | Picture | File |
| --- | --- | --- |
| 1 | Main window, reading pane beside the list | [`01-main-beside.svg`](wireframes/01-main-beside.svg) |
| 2 | The same, mirrored | [`02-main-beside-rtl.svg`](wireframes/02-main-beside-rtl.svg) |
| 3 | Main window, reading pane below the list | [`03-main-below.svg`](wireframes/03-main-below.svg) |
| 4 | Main window with the reading pane hidden, and a message in its own window | [`04-main-hidden-and-message-window.svg`](wireframes/04-main-hidden-and-message-window.svg) |
| 5 | Main window when narrow | [`05-main-narrow.svg`](wireframes/05-main-narrow.svg) |
| 6 | Main window at twice the text size | [`06-main-large-text.svg`](wireframes/06-main-large-text.svg) |
| 7 | Focus regions and their order | [`07-focus-regions.svg`](wireframes/07-focus-regions.svg) |
| 8 | The command palette | [`08-command-palette.svg`](wireframes/08-command-palette.svg) |
| 9 | The message row in every state, in both densities | [`09-message-row.svg`](wireframes/09-message-row.svg) |
| 10 | The reading pane's header, with its banners and attachments | [`10-reading-pane-header.svg`](wireframes/10-reading-pane-header.svg) |
| 11 | Account states: offline, sign-in failed, certificate failure | [`11-account-states.svg`](wireframes/11-account-states.svg) |
| 12 | Panes that are empty, loading or failed; several rows selected; a confirmation; Undo | [`12-pane-states.svg`](wireframes/12-pane-states.svg) |
| 13 | The composer | [`13-composer.svg`](wireframes/13-composer.svg) |
| 14 | The composer, mirrored | [`14-composer-rtl.svg`](wireframes/14-composer-rtl.svg) |
| 15 | Account set-up | [`15-account-setup.svg`](wireframes/15-account-setup.svg) |
| 16 | Settings: general, accounts and shortcuts | [`16-settings.svg`](wireframes/16-settings.svg) |
| 17 | A settings page, mirrored | [`17-settings-rtl.svg`](wireframes/17-settings-rtl.svg) |
| 18 | The main window in Chinese, Japanese, Korean and Thai | [`18-main-cjk-thai.svg`](wireframes/18-main-cjk-thai.svg) |

### Conventions

A later stage's SPEC draws its windows the same way, so that one checklist reads them all.

- **File.** `NN-what.svg`, one picture a file. It begins with the licence comment of the other
  pictures (CC-BY-4.0 and the copyright line) and one line saying what it shows.
- **Canvas.** A window is `viewBox="0 0 1280 800"`; a sheet of parts is 1280 wide and a multiple
  of 16 high. The root element carries `font-family="sans-serif" font-size="13" fill="#232629"`,
  and the background is white. No `<style>`, script, image, embedded font or outside reference.
- **Colours.** Text `#232629`; lesser text `#7f8c8d`; a window's edge `#9a9ea1`; lines `#c4c7c9`
  and `#e3e5e7`; bars `#eff0f1`; side panes `#f7f7f7`; the accent `#3daee9` and its highlight
  `#d6ecf8`, which also tints a notice; an action written as text `#2980b9`; a warning `#fdf3d8`
  edged `#f6c443`; a failure `#fbe3e4` edged `#da4453`. A tint never stands alone: words and an
  icon go with it.
- **Geometry of the main window.** Menu bar to y 29, toolbar to y 74, mailbox tree to x 280,
  message list to x 680, reading pane beyond. A row is 64 high with three lines and 48 with two.
- **Strings.** A string that begins with right-to-left text is wrapped in the isolates U+2067
  and U+2069, written as character references, so that it is drawn as the program draws it
  ([Strings we did not write](#strings-we-did-not-write)). Strings that the program shows apart
  are separate elements.
- **Marks.** An icon is an outlined square of 16 by 16, and its Breeze name is in the notes or,
  for an action, in the action table. A toolbar button of a message's actions is drawn with its
  words only; the program shows the action's icon before them.
  Keyboard focus is an accent outline 2 px wide. Selection is the highlight. Unread is bold text
  and a filled dot. A flag is a pennant, so that it differs from the other marks by shape.
- **Structure.** Every part is a `<g>` with an `id`; one element a line. Text ends at least 8 px
  before the edge of its box, and a string too long for it is cut by hand and ends in "…".
- **Strings.** Real ones, with the same people and mailboxes in every picture, Persian and
  Japanese among them. A mirrored picture has its interface in Persian, and picture 18 shows
  Chinese, Japanese, Korean and Thai.
- **Notes.** A table under the picture's link, with one row for each part: Part (the `id`),
  Component (a row of [Components](#components)), Spoken name (for a control that shows no
  text), Strings from mail or the user, and Keys.
- **Looking.** The writer renders each picture and looks at it before it is committed. Nothing
  in the repository depends on the program used.

### Notes on the pictures

In every table "—" means the part shows its own text, so its spoken name is that text. Where
focus goes and what is announced are as [Keyboard](#keyboard) and
[Accessibility](#accessibility) say, unless a row says otherwise.

#### 1. Main window, reading pane beside the list

[`01-main-beside.svg`](wireframes/01-main-beside.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `menu-bar` | Menu bar | — | None | F10; Alt with a letter on Linux and Windows |
| `toolbar` | Toolbar; search field | The button at the trailing end: "Show Details Panel". The search field: "Search mail" | None | Tab; each action's shortcut |
| `mailbox-tree` | Mailbox tree and its row | A row: its name, its unread count, and "expanded" or "collapsed". The icon is decoration | The account names "Personal" and "Work"; the mailboxes "Projects", "Harbour survey", "Invoices", "Lists" | Up, Down, Left, Right, Home, End; Enter or Space opens |
| `switcher` | Switcher | — | None | Tab into it; Left and Right inside |
| `message-list` | Message list and its row | A row: as [What a row says](#what-a-row-says). The dot says "Unread", the pennant "Flagged", the mark beside it "Has attachment" | Sender, subject and preview of every row | Up, Down, Home, End, Page Up, Page Down; Shift extends; Enter opens the message's window |
| `reading-pane-header` | Reading pane's header | — | The subject; the sender's name and address; the recipients | One Tab stop; arrows move between the addresses |
| `reading-pane-banner` | Banner | The close button: "Close" | None | Tab to its action and its close button |
| `reading-pane-attachments` | Attachment list | An item: the file's name, its kind and its size | The file's name | The four arrow keys; Enter is Open Attachment; the Menu key opens its menu, which holds the three attachment actions |
| `reading-pane-body` | Plain-text body | — | All of it | Arrows; Shift selects; Copy |

Icons: New Message `mail-message-new`; the search field `search`; the details panel's button
`documentinfo`; mailboxes `mail-folder-inbox`, `folder-mail`, `mail-folder-sent`, `user-trash` and
`folder`; the switcher `view-pim-mail`, `view-pim-contacts`, `view-pim-calendar`,
`view-pim-tasks`; the attachment mark `mail-attachment`; the flag `flag-red`; the banner
`view-hidden`; an attachment, the icon of its kind.

The three destinations beside Mail are drawn faint: they are their own stages'. The first row is
selected and has keyboard focus; it is read, since it is open. Rows are 64 px high. The window's
title is "Inbox — Personal"; the pictures leave the title bar of a main window out.

#### 2. The same window in a right-to-left language

[`02-main-beside-rtl.svg`](wireframes/02-main-beside-rtl.svg)

Picture 1 mirrored: the parts, components, spoken names and keys are picture 1's, with Left and
Right changing places in the tree and the switcher.

Changed sides: the three columns and their dividers; the menu bar and the toolbar's order; the
tree's icons, indent, arrows and counts; in a row the unread dot, the date, the flag and the
attachment mark; the header's date; the banner's icon, action and close button; the switcher's
order. Every label of ours starts at the right, and so do the English mailboxes.

Not changed: the direction of each string's own text, so the Latin and Japanese strings read left
to right, and the senders, subjects, previews and the file's name among them start at the left of
their places; the order of the digits in a number, a time and a size, which are written with the
locale's digits; the shape of the flag; the message's body, whose paragraphs each follow their own
text and so start at the left here. The account names are the user's, and
this user wrote them in Persian.

The Persian strings are samples for the picture; the translation is a later stage's.

| Persian | English |
| --- | --- |
| پرونده | File |
| ویرایش | Edit |
| نما | View |
| رفتن | Go |
| پیام | Message |
| تنظیمات | Settings |
| راهنما | Help |
| پیام جدید | New Message |
| جستجوی نامه‌ها | Search mail |
| پاسخ | Reply |
| پاسخ به همه | Reply All |
| بازارسال | Forward |
| بایگانی | Archive |
| انتقال به زباله‌دان | Move to Trash |
| انتقال به… | Move to… |
| همهٔ صندوق‌های ورودی | All Inboxes |
| شخصی | Personal |
| صندوق ورودی | Inbox |
| پیش‌نویس‌ها | Drafts |
| فرستاده‌شده | Sent |
| بایگانی | Archive, the mailbox |
| هرزنامه | Junk |
| زباله‌دان | Trash |
| کاری | Work |
| نامه | Mail |
| مخاطبان | Contacts |
| تقویم | Calendar |
| کارها | Tasks |
| ۱۲ خوانده‌نشده | 12 unread |
| دیروز | Yesterday |
| ۱۰ دی | 31 Dec, which is 10 Dey in the Jalali calendar |
| امروز، ۱۰:۴۲ | Today, 10:42 |
| به: | To: |
| محتوای راه‌دور نشان داده نمی‌شود. | Remote content is not shown. |
| نمایش محتوای راه‌دور | Show Remote Content |
| ۱٫۴ مگابایت | 1.4 MB |

#### 3. Main window, reading pane below the list

[`03-main-below.svg`](wireframes/03-main-below.svg)

The parts, names, strings and keys of picture 1. Only the places differ.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `message-list` | Message list and its row | As picture 1 | As picture 1 | As picture 1 |
| `divider` | Divider between panes | "Divider between the messages and the message" | None | Dragged with the pointer, and moved by keyboard by the means stage 12 settles; the place of the reading pane is a menu entry |
| `reading-pane` | Reading pane's header; banner; attachment list; plain-text body | As picture 1 | As picture 1 | As picture 1 |

The F6 order does not change: mailbox tree, message list, reading pane.

#### 4. Main window, reading pane hidden, and a message in its own window

[`04-main-hidden-and-message-window.svg`](wireframes/04-main-hidden-and-message-window.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `message-list` | Message list and its row | As picture 1 | As picture 1 | Enter opens the message's window |
| `message-window-title` | Message window | The window's title is the subject | The subject | Escape or Ctrl+W closes the window; focus returns to the message's row |
| `message-window-menu-bar` | Menu bar | — | None | As picture 1 |
| `message-window-toolbar` | Toolbar | — | None | Tab; each action's shortcut |
| `message-window-message` | Reading pane's header; banner; attachment list; plain-text body | As picture 1 | As picture 1 | Tab moves between the parts; focus starts in the body |

The window does not block the main window, and it has the main window's menu bar where the
platform gives each window one. The row behind it is selected but no longer has focus. A second
Enter on the same row raises the window that is open; it does not open another.

#### 5. Main window when narrow

[`05-main-narrow.svg`](wireframes/05-main-narrow.svg)

Three frames, each 400 px wide, of one window below 26 grid units.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `frame-a-toolbar` | Toolbar; search field | The first button: "Show Mailboxes", the action of that name. The last: "More Actions" | None | Tab; F6 also shows the tree |
| `frame-a-message-list` | Message list and its row | As picture 1 | As picture 1 | Enter shows the message as a page |
| `frame-b-toolbar` | Toolbar | The first button is the way back and carries the mailbox's name: "Back to Inbox" | The mailbox's name, when the user made the mailbox | Escape goes back; focus returns to the message's row |
| `frame-b-message` | Reading pane's header; banner; attachment list; plain-text body | As picture 1 | As picture 1 | As picture 1 |
| `frame-c-mailbox-tree` | Mailbox tree and its row; mailbox tree when narrow | As picture 1 | As picture 1 | Enter or Space opens the mailbox and closes the drawer; Escape closes it; focus then goes to the list |
| `frame-c-scrim` | Mailbox tree when narrow | None: it is decoration | None | A press closes the drawer |

Icons: the tree's button `sidebar-expand-left`; the way back `go-previous`; the overflow
`overflow-menu`. The actions the toolbar has no room for are in the overflow menu and in the menu
bar, so none is lost. The message as a page keeps its whole header and its banner; the banner's
action takes a line of its own where the words leave it no room. While the drawer is open, focus
stays inside it.

#### 6. Main window at twice the text size

[`06-main-large-text.svg`](wireframes/06-main-large-text.svg)

Picture 1's window, 1280 by 800, with the text size doubled. A grid unit is then 36 px and the
window is 35 units wide: below 50, so the reading pane has left, and above 26, so the tree stays.
A message opens as a page, as in picture 5b.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `toolbar` | Toolbar; search field | The last button: "More Actions" | None | Tab |
| `mailbox-tree` | Mailbox tree and its row | As picture 1 | As picture 1 | As picture 1 |
| `message-list` | Message list and its row | As picture 1 | As picture 1 | As picture 1 |

Rows are 128 px high and icons 32 px. Nothing is cut and nothing overlaps: the tree scrolls, the
message's actions move to the overflow menu, and a string too long for its line ends in "…" and
is whole in the spoken name.

#### 7. Focus regions and their order

[`07-focus-regions.svg`](wireframes/07-focus-regions.svg)

Picture 1, faint, with an account banner showing and the details panel open, so that all five
regions are there. Each region is outlined and numbered in F6 order; the dashed boxes are the Tab
stops inside the reading pane, which has no banner here. With the panel open as a column the
list is at its smallest width and the reading pane keeps its own.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `account-banner` | Banner | The region: "Account status" | None | F6 reaches it first; Tab to its action |
| `regions` | Window frame | Each region has a name: "Account status", "Mailboxes", "Messages", "Message", "Details" | None | F6 forward, Shift+F6 back; ⇧⌘] and ⇧⌘[ on macOS |
| `tab-stops` | Reading pane's header; attachment list; plain-text body | — | As picture 1 | Tab and Shift+Tab |
| `details-panel` | Details panel | — | The sender's name and address | Tab inside |

#### 8. Command palette

[`08-command-palette.svg`](wireframes/08-command-palette.svg)

The palette over picture 1, after "message" was typed.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `palette-field` | Command palette | "Find action" | What the user types, in the field only | Ctrl+K or ⌘K opens it with focus here; Escape closes it and focus returns to where it was |
| `palette-list` | Command palette | A row: the action's name, then its shortcut | None | Up and Down move while focus stays in the field; Enter runs the current row |

The rows are the actions that apply now and match, in the order of the action table: no row for
an action that cannot run, and no ranking by use. The first row is current. The number of rows is
announced when it changes. Each row's icon is its action's, as the action table names it.

#### 9. Message row

[`09-message-row.svg`](wireframes/09-message-row.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `three-read` and the rest | Message list's row | As [What a row says](#what-a-row-says) | Sender, subject, preview | As picture 1 |
| `three-conversation-closed`, `three-conversation-open` | Message list's row | The row's name, then the count: "3 messages", and "collapsed" or "expanded" | Sender, subject, preview | Stage 34 settles them |
| `two-read` and the rest | Message list's row, compact | The same names: the preview is not part of a row's name | Sender, subject | As picture 1 |

Each state differs by more than colour: unread by weight and a dot; a flag, an attachment, a reply
and a forwarding each by a mark of its own shape (`flag-red`, `mail-attachment`, `mail-replied`,
`mail-forwarded`); selection by the highlight and focus by an outline, which are drawn together and
apart. A conversation keeps the leading edge of its second line for its mark and a count at the
trailing side; its messages are indented under it. A sender and a subject written right to left
read right to left and start at the right of their places; the date and the marks stay where they
are. A string too long for its line ends in "…" and is whole in the spoken name. Rows are drawn 290
px wide, the least width of the list.

#### 10. Reading pane's header

[`10-reading-pane-header.svg`](wireframes/10-reading-pane-header.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `header-fields` | Reading pane's header | — | The subject; the sender's name and address; every recipient; nothing else. "To:", "Cc:" and the date's words are ours | One Tab stop; arrows move between the addresses; the Menu key opens an address's menu, which holds Copy Address |
| `signature-place`, `encryption-place` | Reading pane's header | Nothing until stages 59 and 60 | None | None yet |
| `banner-remote-content` | Banner | The close button: "Close" | None | Tab to Show Remote Content and to the close button |
| `banner-address` | Banner, and a plain label under it | The close button: "Close" | The label: the sender's address in the form that shows the difference. The banner itself holds none | Tab to Show Details Panel and to the close button |
| `attachment-list` | Attachment list | An item: the file's name, its kind and its size | Each file's name | As picture 1 |
| `header-plain` | Reading pane's header; plain-text body | — | Subject, sender, recipient, body | As picture 1 |

Icons: `view-hidden` on the notice, `dialog-warning` on the warning, `mail-signed` and
`mail-encrypted` for the two places. In frame a the sender's address holds a Cyrillic letter in
place of a Latin one; the label under the warning shows it as the domain's encoded form. A
message with nothing to report shows no banner and no mark, as frame b does.

#### 11. Account banner and the certificate window

[`11-account-states.svg`](wireframes/11-account-states.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `state-offline-banner` | Banner | — | None | F6 reaches it first; Tab to Reconnect |
| `state-sign-in-banner` | Banner, and a plain label under it | — | The label: the account's name | Tab to Sign In… |
| `state-certificate-banner` | Banner, and a plain label under it | — | The label: the account's name | Tab to View Certificate |
| `certificate-failure` | Certificate window; banner | — | None | None |
| `certificate-chain` | Certificate window | A row: the certificate's name and its place in the chain | Every name: the server sent them | Up and Down |
| `certificate-details` | Certificate window | Each value is named by the label before it | Every value: the server sent them | Tab; the text can be selected and copied |
| `certificate-buttons` | Certificate window | — | None | Focus starts on Close; Enter and Escape close the window |

Icons: `network-offline` on the first banner, `dialog-error` on the others and in the window. The
banners have no close button: each stays while its state holds, and is announced once when it
appears. The offline banner names no account: it is the network's state. The words in brackets
are the failure's code, as the runtime names it. The window says what the user can do, has one
button, and that button closes it. The chain's last row is current and is not focused.

#### 12. Pane states

[`12-pane-states.svg`](wireframes/12-pane-states.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `list-empty` | Placeholder message | — | None in the placeholder; the mailbox's name above it | None |
| `list-loading` | Loading placeholder | "Loading messages" | None | None |
| `list-failed` | Placeholder message | — | None | Tab to Reconnect |
| `several-selected` | Message list; placeholder message; a control by itself | — | None in the placeholder | Tab to the buttons, which are the actions that apply to every selected row; the toolbar's act on them too |
| `confirmation` | Prompt dialog | — | None: it names no subject and no sender | Focus starts on Cancel; Escape cancels; Tab reaches Delete Permanently |
| `undo-notification` | Passive notification | — | None | Ctrl+Z undoes while it shows and after it has gone |

Icons: `mail-folder-inbox` in the empty list, `dialog-error` in the failed one, `edit-delete` on
Delete Permanently, and none on the count of selected messages. The dialog's title is its action's
name. After a removal the row that took the message's place is selected and focused. A list that is
loading shows its placeholder only when it has nothing stored to show. The placeholder's words are
announced when it appears. The notification leaves after its time, and Undo stays in the Edit menu.

#### 13. Composer

[`13-composer.svg`](wireframes/13-composer.svg)

A reply, written as plain text, with a third recipient being typed.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `composer-title` | Composer window | The window's title is the subject, or "New Message" | The subject | Ctrl+W closes the window |
| `composer-toolbar` | Toolbar | — | None | Ctrl+Return sends; Ctrl+S saves the draft |
| `composer-from` | A form | "From" | The user's name and address | Up and Down choose; shown as a label when there is one address only |
| `composer-to` | Recipient field | "To". A chip: the recipient's name and address, and its place among the chips. A chip's button: "Remove" and the name | Every recipient; what is typed | Focus starts here in a new message. Left and Right move between chips; Backspace or Delete removes the current chip; Enter, Tab or a comma ends one |
| `composer-show-cc-bcc` | A control by itself | — | None | Tab |
| `composer-subject` | A form | "Subject" | The subject | Tab |
| `composer-formatting-place` | None yet | None yet | None | Stage 30's |
| `composer-body` | Composer window | "Message" | All of it | Focus starts here in a reply. Tab leaves the body, since nothing in plain text needs a tab character |
| `composer-attachments` | Attachment list | A row: the file's name, its kind and its size. Its button: "Remove" and the file's name | Each file's name | Delete removes the current file |

Icons: Send `mail-send`; Attach File… `mail-attachment`; Discard Draft `trash-empty`. A list of
suggestions opens under the recipient field as the user types; each suggestion is announced, and
Down enters the list. The draft is kept as it is written. Closing the window keeps the draft in
Drafts and asks nothing. Escape closes a list of suggestions and never the window. Discard Draft
moves the draft to Trash and offers Undo. Send closes the window; the message waits in the outbox
when the account is offline.

#### 14. The composer, mirrored

[`14-composer-rtl.svg`](wireframes/14-composer-rtl.svg)

Picture 13 mirrored: its parts, components, spoken names and keys, with Left and Right changing
places between the chips.

Changed sides: the menu bar; the toolbar, with Send at the right and Discard Draft at the left;
the form's labels, which are now at the right of their fields; the first chip, which is at the
right, and each chip's close button; the combo box's arrow; the attachment and its close button.

Not changed: the direction of the names, the address, the subject and the body, all written left
to right; the subject and the file's name start at the left of their places, and the body's
paragraphs start at the left, since each follows its own text.

| Persian | English |
| --- | --- |
| پرونده | File |
| ویرایش | Edit |
| نما | View |
| پیام | Message |
| تنظیمات | Settings |
| راهنما | Help |
| ارسال | Send |
| پیوست پرونده… | Attach File… |
| دور انداختن پیش‌نویس | Discard Draft |
| از: | From: |
| به: | To: |
| نمایش رونوشت و رونوشت پنهان | Show Cc and Bcc |
| موضوع: | Subject: |
| کنترل‌های قالب‌بندی (مرحلهٔ ۳۰) | Formatting controls (stage 30) |
| ۸۸ کیلوبایت | 88 kB |

#### 15. Account set-up

[`15-account-setup.svg`](wireframes/15-account-setup.svg)

Four pages of one window, each 300 px wide, and what the user sees when set-up has ended. The
window's title is "Add Account"; each page's own title is drawn at its top.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `setup-address` | Account set-up; a form | The field is named by its label | The address typed | Enter continues |
| `setup-confirm-host` | Account set-up | The button at the top: "Back" | None in the banner | Focus starts on Cancel; Escape goes back |
| `setup-confirm-host-banner` | Banner | — | None | None |
| `setup-confirm-host-labels` | A control by itself | Each value is named by the label before it | The address; the server's name, which the network supplied | The text can be selected and copied |
| `setup-sign-in` | Account set-up; a form; password field | The field is named by its label; its button: "Show Password" | The address | Enter continues; pasting works, and a password manager can fill the field |
| `setup-failed` | Banner; a form; password field | As the page before | None in the banner | Focus returns to the field |
| `setup-done` | Mailbox tree | As picture 1 | The account's name; until the user gives one it is the address's domain | Focus is on the new account's Inbox |

Icons: the way back `go-previous`; the banners `dialog-warning` and `dialog-error`; the
password's button is the password field's own. Page b shows only when the settings come from a
server outside the domain of the address, and no credential is sent before the user continues. A
provider that signs in through its own page opens that page in the system's browser in place of
page c. Set-up reports success by closing: the account is then in the tree. The failure's words
are announced when they appear.

#### 16. Settings

[`16-settings.svg`](wireframes/16-settings.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `settings-title` | Settings window | The window's title: "Configure zganda"; "Settings" on macOS | None | Ctrl+W or Escape closes the window |
| `settings-pages` | Settings window | The field: "Search settings". A row: the page's name | None | Up and Down move; Enter opens the page, as the library has it; F6 moves between the list and the page |
| `settings-general` | A form | Each control is named by the label before it; the two density choices are one group named "Row density" | None | Tab; arrows inside the group and the spin box |
| `settings-accounts` | Settings window; a control by itself | A row: the account's name, its address, and its state when it is not the normal one | Each account's name and address | Up and Down; Enter opens the account's page |
| `settings-shortcuts` | Shortcut editor | The library's | None | The library's |

The choice of calendar joins the General page in a locale that has a calendar of its own; it is
not drawn.

Icons: the pages `configure`, `user-identity` and `configure-shortcuts`; Add Account… `list-add`,
the action of that name; a failed account `dialog-error`. Reset is off while the text size is the
default. The shortcut editor is drawn as the library gives it, its own "Filter…" included;
nothing in it is ours.

#### 17. Settings, mirrored

[`17-settings-rtl.svg`](wireframes/17-settings-rtl.svg)

The window of picture 16 on its General page, mirrored: its parts, components, spoken names and
keys.

Changed sides: the list of pages, which is at the right; each page's icon; the form's labels and
controls; the spin box's buttons; the radio buttons and the check box, each at the right of its
words; the combo box's arrow.

Not changed: the order of the number's digits; the program's name inside the window's title.

| Persian | English |
| --- | --- |
| پیکربندی zganda | Configure zganda |
| جستجوی تنظیمات | Search settings |
| عمومی | General |
| حساب‌ها | Accounts |
| میان‌برها | Shortcuts |
| ظاهر | Appearance |
| اندازهٔ متن: | Text size: |
| ۱۰۰٪ | 100 % |
| بازنشانی | Reset |
| تراکم ردیف‌ها: | Row density: |
| راحت | Comfortable |
| فشرده | Compact |
| خواندن | Reading |
| علامت‌گذاری پیام به‌عنوان خوانده‌شده: | Mark a message as read: |
| پس از ۲ ثانیه | After 2 seconds |
| صفحه‌کلید | Keyboard |
| میان‌برهای تک‌کلیدی | Single-key shortcuts |
| حروف روی پیام برگزیده عمل می‌کنند. | Letters act on the selected message. |

#### 18. Main window in Chinese, Japanese, Korean and Thai

[`18-main-cjk-thai.svg`](wireframes/18-main-cjk-thai.svg)

Four frames, each the list and the reading pane of picture 1 in one language, with mail written
in that language. The parts, components, spoken names and keys are picture 1's; a part's `id`
begins with the language's name.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `chinese-menu-bar` and the other three | Menu bar | — | None | As picture 1 |
| `chinese-toolbar` and the other three | Toolbar; search field | As picture 1 | None | As picture 1 |
| `chinese-message-list` and the other three | Message list and its row | As picture 1 | Sender, subject and preview of every row | As picture 1 |
| `chinese-reading-pane` and the other three | Reading pane's header; banner; plain-text body | As picture 1 | The subject, the sender, the recipient and the body | As picture 1 |

Nothing has changed sides. Each frame shows a subject too long for its line, cut with "…"; an
unread row, bold with its dot; dates as the language writes them; and a body whose lines break
where that script breaks them. The banner's action is under its words, since the frames are
narrow. The strings are samples for the picture; the translation is a later stage's.

| English | Chinese | Japanese | Korean | Thai |
| --- | --- | --- | --- | --- |
| File, Edit, View | 文件, 编辑, 视图 | ファイル, 編集, 表示 | 파일, 편집, 보기 | แฟ้ม, แก้ไข, มุมมอง |
| Go, Message | 转到, 邮件 | 移動, メッセージ | 이동, 메시지 | ไป, ข้อความ |
| Settings, Help | 设置, 帮助 | 設定, ヘルプ | 설정, 도움말 | ตั้งค่า, ช่วยเหลือ |
| New Message | 新邮件 | 新規メッセージ | 새 메시지 | ข้อความใหม่ |
| Search mail | 搜索邮件 | メールを検索 | 메일 검색 | ค้นหาจดหมาย |
| Reply | 回复 | 返信 | 답장 | ตอบกลับ |
| Archive | 归档 | アーカイブ | 보관 | เก็บถาวร |
| Move to Trash | 移到回收站 | ごみ箱に移動 | 휴지통으로 이동 | ย้ายไปถังขยะ |
| Inbox | 收件箱 | 受信トレイ | 받은 편지함 | กล่องขาเข้า |
| 12 unread | 12 封未读 | 未読 12 件 | 읽지 않음 12개 | ยังไม่อ่าน 12 ฉบับ |
| To: | 收件人： | 宛先: | 받는 사람: | ถึง: |
| Remote content is not shown. | 未显示远程内容。 | リモートコンテンツは非表示です。 | 원격 콘텐츠가 표시되지 않습니다. | ไม่แสดงเนื้อหาระยะไกล |
| Show Remote Content | 显示远程内容 | リモートコンテンツを表示 | 원격 콘텐츠 표시 | แสดงเนื้อหาระยะไกล |
| Today, 10:42 | 今天 10:42 | 今日 10:42 | 오늘 오전 10:42 | วันนี้ 10:42 |
| Yesterday | 昨天 | 昨日 | 어제 | เมื่อวาน |

## Checklist

A reviewing agent applies it to a stage's pictures and their notes when the SPEC is written, and
to the built window when the stage closes, in one pass. Each question is answered yes, no, or
"does not apply" with the reason. A "no" fails the design, and is reported with the question's
identifier and the part it was found in.

"Picture" means the wireframe; "notes" its table of notes; "built window" the running program,
for what a picture cannot show. A question that needs the built window does not apply to a
picture. The pictures of one window are judged together: a state or a narrow form drawn in one of
them is drawn. Notes say what is particular to a picture; where this document already gives the
answer for every window, they need not repeat it.

### Arrangement

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| A1 | Does the window use the arrangement of [Windows, pages and panes](#windows-pages-and-panes), or say which other kind of window it is? | P-01; `layout_and_nav.md`, "Common layouts and responsiveness" | Picture |
| A2 | Is every new window not modal, and a dialog used only for a decision needed now? | `getting_input.md`, "Interrupting the user to ask for input" | Picture and notes |
| A3 | Is the narrow form drawn or stated, and does what leaves follow the order given? | WCAG 1.4.10 | Picture |
| A4 | Are the window's main actions visible without hover, menu or shortcut? | P-02 | Picture |
| A5 | Does each list and pane show its empty, loading and failed state? | `simple_by_default.md`, "Be welcoming, not demanding or baffling" and "Optimize launch time and UI responsiveness"; `status_changes.md`, "Errors and failures" | Picture |

### Keyboard

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| K1 | Is every action in the picture a row of the action table, with a menu entry and a place in the palette? | P-08, P-12 | Picture and notes |
| K2 | Do the notes give the keys for every function? | P-09; WCAG 2.1.1 | Notes |
| K3 | Is no function reached only by a single key, a gesture, hover or dragging? | P-09; WCAG 2.5.1, 2.5.7 | Notes |
| K4 | Are the focus regions named, in reading order, each reached and left by F6? | WCAG 1.3.2, 2.1.2 | Notes |
| K5 | Do the notes say where focus goes after each removal, close and hide? | P-18; WCAG 2.4.3 | Notes |
| K6 | Does no shortcut take a key the action table gives to another action, and is no bare letter, digit or sign outside the single-key set? | P-10, P-11; WCAG 2.1.4 | Notes |
| K7 | Does moving focus alone change only what [Keyboard](#keyboard) allows? | WCAG 3.2.1 | Notes |

### Components

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| C1 | Do the notes name, for every part, a component of the components table? | P-06; rule 3 | Notes |
| C2 | Is each component of our own a row of that table, with why nothing else serves? | P-06; rule 3 | Notes |
| C3 | Does no string from mail or from the user enter a banner, a prompt's subtitle, a placeholder message or a passive notification? | P-21; MD-10 | Picture and notes |
| C4 | Is every icon a Breeze icon by name, with none bundled but the three mirrored reply icons? | P-06; `icons/_index.md`, "Implementation details" | Notes |

### Accessibility

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| X1 | Does every control, mark and picture that shows no text have a spoken name in the notes, or is it named there as decoration? | P-14; WCAG 1.1.1, 4.1.2 | Picture and notes |
| X2 | Does each spoken name hold the visible label, its distinctive part first? | WCAG 2.5.3; `accessibility.md`, "Keyboard" | Notes |
| X3 | Is every state (unread, flagged, selected, focused, failed) shown by something besides colour? | P-15; WCAG 1.4.1 | Picture |
| X4 | Is a row's spoken name composed as [What a row says](#what-a-row-says), with no position in it? | WCAG 1.3.1; `accessibility-and-languages.md`, "What this means for the stage", 6 | Notes |
| X5 | Is every change of state listed with its announcement, and does none move focus? | P-17; WCAG 4.1.3 | Notes |
| X6 | At twice the text size, is no text cut or overlapping and nothing lost? | P-16; WCAG 1.4.4 | Picture at twice the size, or built window |
| X7 | Is every pointer target at least 24 by 24 px? | WCAG 2.5.8 | Built window |
| X8 | Can the user lengthen or switch off every time limit? | WCAG 2.2.1 | Notes |
| X9 | Does the design rest on nothing the register lists as a gap? | P-14; rule 20; [`REGISTER.md`](REGISTER.md) | Picture and notes, against the register |
| X10 | Has every window and dialog a title that says what it is? | WCAG 2.4.2; `text_and_labels.md`, "Window titles" | Picture and notes |

### Language

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| L1 | Is the window drawn mirrored, or its mirroring stated part by part, with everything reversed that must be and nothing that must not? | P-19; `layout_and_nav.md`, "Right-to-left languages" | Picture |
| L2 | Is every string the program did not write isolated, in labels, spoken names and titles? | P-21; MD-09; `accessibility-and-languages.md`, C9 | Notes |
| L3 | Has every label room for text half as long again, no fixed width, and its full text reachable when cut? | P-19; [Room to grow](#room-to-grow); `text_and_labels.md`, "Translation" | Picture and notes |
| L4 | Do row heights come from measured text, and stay a multiple of 16 px? | P-19; `accessibility-and-languages.md`, C7; [`REGISTER.md`](REGISTER.md) | Notes |
| L5 | Is every string a whole phrase with context, its plural through `i18n`, and none built by joining? | P-20; `text_and_labels.md`, "Translation"; ki18n's `programmers-guide.md`, "No word puzzles" | Picture and notes |

### Security and privacy

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| S1 | Is each security or privacy state in its place of [Security and privacy states](#security-and-privacy-states), with its words, an icon and one action, and does no banner or notification cover the item that has focus? | P-22; WCAG 2.4.11 | Picture |
| S2 | Is no sign of a secure connection, or of safety, shown? | P-22 | Picture |
| S3 | Does every error say in plain words what is wrong and where, with its code and a next step, and no internal detail? | LG-05; WCAG 3.3.1, 3.3.3 | Picture |
| S4 | Is a warning dismissed only for the message it is on? | P-23 | Notes |
| S5 | Does nothing ask QML to open a link or a file, and does no TLS failure offer a way to continue? | P-24; LI-06; TR-04 | Picture and notes |

### Words

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| W1 | Do capitals, mood and length follow [Words](#words), with no "you" in a label? | `text_and_labels.md`, "Capitalization and punctuation", "Mood and tone" and "Word ordering and length" | Picture |
| W2 | Do removal's two actions carry their fixed names, and does "…" end only an action that always needs more input? | `text_and_labels.md`, "Ellipses"; `icons/_index.md`, "Icons for destructive actions"; `simple_by_default.md`, "Maximize safety" | Picture |
| W3 | Has the same function the same name and icon as in the action table and in every other window? | WCAG 3.2.4; `simple_by_default.md`, "Be consistent" | Picture and notes |

### Finish

| Id | Question | Source | Checked from |
| --- | --- | --- | --- |
| F1 | Is there Undo for every removal, and no message that only reports success? | P-04, P-05; WCAG 3.3.4 | Picture and notes |
| F2 | Do the notes name no fixed size or spacing outside `Kirigami.Units`? | P-06; `layout_and_nav.md`, "Spacings and sizes" | Notes |
| F3 | Does each action answer at once without the network, with progress past one second? | P-25 | Notes, then built window |
| F4 | Was the window looked at in the light, the dark and a high-contrast scheme, with contrast kept? | P-15; WCAG 1.4.3, 1.4.11 | Built window |
| F5 | Is every departure from KDE's guidelines one the register holds? | Rule 19; [`REGISTER.md`](REGISTER.md) | Picture and notes, against the register |
