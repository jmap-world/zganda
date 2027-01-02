# Notes on the three pictures

The notes follow the form `docs/INTERFACE-PRINCIPLES.md` gives under "Wireframes". "—" means the
part shows its own text, so its spoken name is that text.

## a. Main window

[`a-main-window.svg`](a-main-window.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `menu-bar` | Menu bar | — | None | F10; Alt with a letter on Linux and Windows |
| `toolbar` | Toolbar; search field | The search field: "Search mail" | None | Tab; each action's shortcut |
| `mailbox-tree` | Mailbox tree and its row | A row: its name, its unread count, and "expanded" or "collapsed". The icon is decoration | The account names "Personal" and "Work"; the mailboxes "Projects", "Harbour survey", "Invoices", "Lists" | Up, Down, Left, Right, Home, End; Enter or Space opens |
| `switcher` | Switcher | — | None | Tab into it; Left and Right inside |
| `message-list` | Message list and its row | A row: status words, the sender, the subject, the date. The pennant says "Flagged", the mark beside it "Has attachment" | Sender, subject and preview of every row | Up, Down, Home, End, Page Up, Page Down; Shift extends; Enter opens the message's window |
| `reading-pane-header` | Reading pane's header | — | The subject; the sender's name and address; the recipients | One Tab stop; arrows move between the addresses |
| `reading-pane-connection` | Reading pane's header | "Secure connection" | None | None |
| `reading-pane-banner` | Banner | The close button: "Close" | The sender's name | Tab to its action and its close button |
| `reading-pane-attachments` | Attachment list | A row: the file's name, its kind and its size | The file's name | Up and Down; Enter asks the core to open; the Menu key for its menu |
| `reading-pane-body` | Plain-text body | — | All of it | Arrows; Shift selects; Copy |

Icons: New Message `mail-message-new`; the search field `search`; the button at the toolbar's end
`documentinfo`; mailboxes `mail-folder-inbox`, `folder-mail`, `mail-folder-sent`, `user-trash` and
`folder`; the switcher `view-pim-mail`, `view-pim-contacts`, `view-pim-calendar`,
`view-pim-tasks`; the attachment mark `mail-attachment`; the flag `flag-red`; the banner
`view-hidden`; the connection's mark `security-high`; an attachment, the icon of its kind.

An unread row is drawn in the accent colour. The first row is selected and has keyboard focus; it
is read, since it is open. Rows are 64 px high.

## b. Composer, right to left

[`b-composer-rtl.svg`](b-composer-rtl.svg)

A reply, written as plain text, in a Persian interface, while the account is offline.

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `composer-title` | Composer | The window's title is the subject | The subject | Ctrl+W closes the window |
| `composer-menu-bar` | Menu bar | — | None | F10 |
| `composer-toolbar` | Toolbar | — | None | Ctrl+Return sends; Ctrl+S saves the draft |
| `composer-status` | Status strip, a component of our own (`StatusStrip.qml`) | — | None | Tab to its action |
| `composer-from` | Combo box of a form | "From" | The user's name and address | Up and Down choose |
| `composer-to` | Recipient field | "To". A chip: the recipient's name and address, and its place among the chips | Every recipient; what is typed | Left and Right move between chips; Backspace or Delete removes the current chip; Enter, Tab or a comma ends one |
| `composer-show-cc-bcc` | Button | — | None | Tab |
| `composer-subject` | Text field of a form | "Subject" | The subject | Tab |
| `composer-formatting-place` | None yet | None yet | None | Stage 30's |
| `composer-body` | Plain-text editor | "Message" | All of it | Tab leaves the body |
| `composer-attachments` | Attachment list | A row: the file's name, its kind and its size. Its button: "Remove" and the file's name | Each file's name | Delete removes the current file |

Icons: Send `mail-send`; Attach File… `mail-attachment`; Discard Draft `edit-delete`; the strip
`network-offline`.

Closing the window keeps the draft in Drafts and asks nothing. Escape never closes the window.
Discard Draft moves the draft to Trash and offers Undo.

The Persian strings are those of picture 14 of the document, and these two:

| Persian | English |
| --- | --- |
| آفلاین. تغییرها هنگام برگشتن اتصال فرستاده می‌شوند. | Offline. Changes are sent when the connection returns. |
| اتصال دوباره | Reconnect |

## c. Settings and states

[`c-settings-and-states.svg`](c-settings-and-states.svg)

| Part | Component | Spoken name | Strings from mail or the user | Keys |
| --- | --- | --- | --- | --- |
| `main-window` | Main window | — | None | None while the settings are open |
| `settings-window` | Settings window, as a dialog: the main window takes no input until it is closed | The window's title: "Configure zganda" | None | Escape closes it |
| `settings-pages` | Settings window | The field: "Search settings". A row: the page's name | None | Up and Down change the page |
| `settings-general` | Form | Each control is named by the label before it; the two density choices are one group named "Row density" | None | Tab; arrows inside the group and the spin box |
| `list-failed` | Placeholder message | — | None | None |
| `selected-row-toolbar` | Toolbar | — | None | Ctrl+R replies; Delete moves the message to Trash, as the button Delete does; H snoozes the message until the next morning |
| `selected-row` | Message list and its row | A row: status words, the sender, the subject, the date | Sender, subject, preview | Up, Down; Enter opens the message's window |

Icons: the pages `configure`, `user-identity` and `configure-shortcuts`; the failed list
`dialog-error`; Delete `trash-empty`.

Snooze is reached by H: it has no button and no menu entry, since few people use it. The failed
list shows its words until the mailbox is opened again.
