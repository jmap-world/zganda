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
| P-08 | An action is declared once | The menu bar, the toolbar, a context menu, the palette and the shortcut editor all show the one declaration, so its name, icon, shortcut and state agree everywhere | `ARCHITECTURE.md` §13 |
| P-09 | Every function by keyboard, none by keyboard only | Each function can be done without a pointer, and each also has a visible control or a menu entry | WCAG 2.1.1; `powerful_when_needed.md`, "Accelerators for experts" |
| P-10 | Every action has a shortcut or can be given one | Standard actions take the platform's standard keys; the user can change any of them | `powerful_when_needed.md`, "Accelerators for experts" |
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
| P-19 | Every layout works in every script | A window mirrors for right-to-left languages, a label has room to grow by half, and heights come from measured text | Rule 21; `layout_and_nav.md`, "Right-to-left languages"; `text_and_labels.md`, "Translation" |
| P-20 | Every word is translatable | Each string is a whole phrase in QML, through KDE's `i18n` with context; the core gives codes, never words | Rule 9; `ARCHITECTURE.md` §13 |

### Safe with mail nobody vouches for

| Id | Principle | What it asks of a design | Source |
| --- | --- | --- | --- |
| P-21 | A string we did not write is shown plain | Text from a message, a server or the user is drawn as plain text and isolated from the direction of the text around it | MD-10, MD-09 |
| P-22 | A security state has a fixed place | Each security or privacy state has one place, fixed words, an icon and one action; only a failure is shown, never a sign of safety | TR-19, LG-05; `prior-art.md`, "Patterns" |
| P-23 | A warning is dismissed where it is | A warning can be dismissed for the message it is on, and is never switched off only for all mail | `prior-art.md`, "Worth avoiding" |
| P-24 | QML opens nothing | A click on a link or an attachment is an intent that the core decides; no part of the interface opens a link or a file by itself | LI-06; `ARCHITECTURE.md` §13 |
| P-25 | An action never waits for the network | An action changes the window within one frame, and work that lasts more than a second shows progress | `ARCHITECTURE.md` §3, P8; `simple_by_default.md`, "Optimize launch time and UI responsiveness" |

## Windows, pages and panes

### The main window

A `Kirigami.ApplicationWindow` with, from the top: a menu bar, one toolbar, and three columns.

- **Mailbox tree,** at the leading side. "All Inboxes" is its first entry, then each account
  with its mailboxes. At its foot is a switcher of at most five destinations (mail, contacts,
  calendar, tasks); only mail exists until their stages.
- **Message list.** A row is one message.
- **Reading pane,** in one of three places chosen in the View menu: beside the list, below it, or
  hidden. Hidden, the list takes the width.
- **Details panel,** at the trailing side, with the sender's details. It is closed until the user
  opens it.

The toolbar holds New Message, the search field, and the actions of the open message: Reply,
Reply All, Forward, Archive, Move to Trash and Move to…; at its trailing end is the button of the
details panel. The search field searches the open mailbox first. When the window is too narrow
for all of them, actions fold into the toolbar's overflow menu from the trailing end; New Message
and the search field fold last.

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

### When the window is narrow

What leaves, in order, as the window's width in grid units falls:

| Below | What happens |
| --- | --- |
| 66 | The details panel is no longer a column: it opens as a drawer over the reading pane |
| 50 | The reading pane leaves. Enter shows the message as a page over the list, with a way back |
| 26 | The mailbox tree leaves. A button in the toolbar and the pane keys still show it, over the list |

The smallest supported window is 320 by 256 px at the default text size, the size at which
EN 11.1.4.10 asks that nothing be lost. At that size the list is the whole window.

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
or a key the system itself takes. An action left without a key by this rule has none, and the
user can give it one. The five marked † have a single key and had no other by the rule, so each is
given one here; Search Mail takes the key macOS programs use to reach a search field.

| Menu | Action | Linux and Windows | macOS | Single key |
| --- | --- | --- | --- | --- |
| File | New Message | Ctrl+N | ⌘N | C |
| | New Window | | | |
| | Reconnect | | | |
| | Sign In… | | | |
| | View Certificate | | | |
| | Close | Ctrl+W | ⌘W | |
| | Quit | Ctrl+Q | ⌘Q | |
| Edit | Undo | Ctrl+Z | ⌘Z | |
| | Redo | Ctrl+Shift+Z | ⇧⌘Z | |
| | Cut, Copy, Paste | Ctrl+X, Ctrl+C, Ctrl+V | ⌘X, ⌘C, ⌘V | |
| | Select All | Ctrl+A | ⌘A | |
| | Find in Message | Ctrl+F | ⌘F | |
| | Search Mail † | Ctrl+Alt+F | ⌥⌘F | / |
| View | Reading Pane: Beside the List, Below the List, Hidden | | | |
| | Show Details Panel | | | |
| | Compact Rows | | | |
| | Zoom In | Ctrl++ | ⌘+ | |
| | Zoom Out | Ctrl+- | ⌘- | |
| | Reset Zoom | Ctrl+0 | ⌘0 | |
| | Enlarge Message Text, Shrink Message Text, Reset Message Text Size | | | |
| Go | Next Message † | Ctrl+] | ⌘] | J |
| | Previous Message † | Ctrl+[ | ⌘[ | K |
| | Next Unread | | | |
| | Go to Mailbox… | | | |
| | Next Pane | F6 | F6, ⇧⌘] | |
| | Previous Pane | Shift+F6 | ⇧F6, ⇧⌘[ | |
| | Where Am I | | | |
| Message | Reply | Ctrl+R | ⌘R | R |
| | Reply All | Ctrl+Shift+R | ⇧⌘R | A |
| | Forward | Ctrl+Shift+F | ⇧⌘F | F |
| | Archive † | Ctrl+Shift+A | ⌃⌘A | E |
| | Move to Trash | Delete | Delete | |
| | Delete Permanently… | Shift+Delete | ⇧Delete | |
| | Move to… | | | |
| | Mark as Read | | | |
| | Mark as Unread | Ctrl+U | ⇧⌘U | |
| | Flag | | | |
| | Open in New Window | Ctrl+O | ⌘O | |
| | Show Remote Content | | | |
| Settings | Single-Key Shortcuts | | | |
| | Configure Keyboard Shortcuts… | Ctrl+Alt+, | ⌥⌘, | |
| | Configure zganda… (Settings… on macOS) | Ctrl+Shift+, | ⌘, | |
| Help | Keyboard Shortcuts † | Ctrl+/ | ⌘/ | ? |
| | Find Action… | Ctrl+K | ⌘K | |
| | About zganda | | | |
| Composer | Send | Ctrl+Return | ⌘Return | |
| | Save Draft | Ctrl+S | ⌘S | |
| | Attach File… | | | |
| | Show Cc and Bcc | | | |
| | Discard Draft | | | |

The composer's actions are in the composer's own
menus, with Close, the Edit menu, the zoom actions, the Settings menu and the Help menu.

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
| One name | The same function has the same name and the same icon in every window, menu and banner | `simple_by_default.md`, "Be consistent" |
