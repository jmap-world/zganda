# The checklist tried on planted faults

Tried on 2027-01-02. Three pictures were copied from the document's own, with ten faults planted
and nothing else changed by intent: [`a-main-window.svg`](a-main-window.svg),
[`b-composer-rtl.svg`](b-composer-rtl.svg) and
[`c-settings-and-states.svg`](c-settings-and-states.svg), with [`notes.md`](notes.md). A fresh
reviewer was given `docs/INTERFACE-PRINCIPLES.md`, the three pictures and the notes, told that
they might hold faults and not which or how many, and told to read nothing else of
`docs/superpowers/`. A second fresh reviewer applied the checklist to the window as stage 10
built it.

## The planted faults

All ten were found at the first run, each under the question it was planted against. No question
was reworded for a miss, and no second run was needed.

| Picture | Planted fault | Planted against | Found under | Run |
| --- | --- | --- | --- | --- |
| a | Unread shown by the accent colour alone, no bold and no dot | X3 | X3 | 1 |
| a | The banner's words hold the sender's name | C3 | C3, and S1 for words that are not the fixed ones | 1 |
| a | An icon button whose notes give no spoken name | X1 | X1 | 1 |
| a | A padlock and "Secure connection" in the header | S2 | S2 | 1 |
| b | The toolbar and the attachment keep their left-to-right sides | L1 | L1, once for each part | 1 |
| b | The offline banner is a component of our own, with no row in the components table | C2 | C2, C1, and S1 for the state's place | 1 |
| c | Snooze for a selected row, by the key H only, with no menu entry | K3, K1 | K3, K1, and K6 for a bare key outside the set | 1 |
| c | Settings drawn as a modal dialog over the main window | A2 | A2 | 1 |
| c | A failed list that says "Something went wrong", with no code and no next step | S3 | S3 | 1 |
| c | "Delete" on the control that moves to Trash | W2 | W2, and W3 for two names of one function | 1 |

## What else the reviewer reported

- **A fault of the document's own picture.** The close button of a recipient chip had no spoken
  name in picture 13's notes. Its row now gives one.
- **Not planted, made by the trial's notes:** K2, twice, for keys the copied notes left out.
- **Questions it could not answer from a picture and its notes.** The checklist's opening now
  says three things that answer most of them: a question that needs the built window does not
  apply to a picture; the pictures of one window are judged together, so a state or a narrow form
  drawn in one of them is drawn (A3, A5); and notes say what is particular to a picture, so a rule
  the document gives for every window need not be repeated (K4, K5, X5, L2, F1). Three questions
  changed where they are checked from: X7, pointer targets, to the built window, since a picture
  draws marks without their pointer areas; X9 and F5 name the register, which they are read
  against; X10 adds the notes, and picture 1's notes now give the main window's title. L3, L4, L5
  and F3 stay as they are: a picture shows them in part, and the built window settles them.

## The window stage 10 built

`crates/shell/qml/`, as it stands before the application shell is written. There is no pass mark:
the window predates the rules, and this is the list stage 12 opens with. Lines are those of
2027-01-02.

| Id | File and line | What is missing or wrong |
| --- | --- | --- |
| A1 | `ClientWindow.qml`:57-92 | Only a tree and a list: no toolbar, search field, reading pane, details panel or switcher |
| A1 | `ClientWindow.qml`:77, 80 | The tree is fixed at 14 grid units, and a plain separator stands where a movable divider belongs |
| A3 | `ClientWindow.qml`:71-90 | The layout is the same at every width: the tree never leaves, and no smallest size is set |
| A4 | `ClientWindow.qml`:46-59 | No main action is visible; the only action, Quit, is in the File menu |
| A5 | `ClientWindow.qml`:156-208, 222-277 | Both panes have a failed state and neither an empty or a loading one |
| K1 | `ClientWindow.qml`:46-55; `StartWindow.qml`:27-36 | Quit is declared in each window, not once; no palette; every other action is absent |
| K2 | `ClientWindow.qml`:50-53; `StartWindow.qml`:31-34 | Quit has no shortcut |
| K2 | `ClientWindow.qml`:266-270; `ListKeys.qml`:120-128 | In the list Enter opens nothing, Shift with an arrow extends nothing, and there is no Select All |
| K4 | `ClientWindow.qml`:74-89 | No F6 or Shift+F6, and no second binding on macOS |
| K5 | `ClientWindow.qml`:164-166, 231-232 | When a pane fails its focused list is hidden, and nothing says where focus goes |
| K5 | `ClientWindow.qml`:261-263 | A model reset clears the current row, and nothing says where focus goes |
| X3 | `ClientWindow.qml`:243-247 | The list opens with focus and no current row, and nothing draws focus on the list itself |
| X4 | `MessageDelegate.qml`:54-63, 72-73 | The spoken name is sender and subject; the date and the status words follow in the description, where status comes first |
| X4 | `MessageDelegate.qml`:43-47, 61 | "Replied", "Forwarded" and the conversation count are missing; the words are "Has attachments" |
| X4 | `MailboxDelegate.qml`:29-36, 56 | A mailbox row has no unread count, shown or spoken |
| X5 | `ClientWindow.qml`:191, 199, 258-264 | Opening a mailbox announces nothing, nor do changes to the list |
| X6 | `ClientWindow.qml`:34-35, 71-90 | No text-size control, and no pane leaves at twice the text size |
| X10 | `ClientWindow.qml`:33, 58 | The title is always "zganda", not "mailbox — account" |
| X10 | `StartWindow.qml`:23 | The start window has the main window's title |
| L1 | `MailboxDelegate.qml`:93 | `horizontalAlignment: undefined` aligns a mailbox's name by its own first strong character, where the rule keeps it beside its icon. The same setting on a sender and a subject (`MessageDelegate.qml`:96, 119) is what the rule asks |
| L2 | `MessageDelegate.qml`:72 | Sender and subject are joined into the spoken name without isolates |
| L2 | `MailboxDelegate.qml`:56, 94; `MessageDelegate.qml`:97, 120 | No isolating function exists in the QML |
| L3 | `MailboxDelegate.qml`:91-99; `MessageDelegate.qml`:93-102, 116-125 | Text that is cut has no tooltip, on hover or on focus |
| L4 | `ClientWindow.qml`:153-154, 219-220 | Row heights come from `gridUnit`, not from a measured sample |
| L5 | `ClientWindow.qml`:33, 48, 51; `StartWindow.qml`:23, 29, 32 | "zganda", "File" and "Quit" use `i18n` without a context |
| L5 | `MessageDelegate.qml`:54-63 | The description is built by joining with a repeated "%1, %2" |
| S3 | `ClientWindow.qml`:107-132; `StartWindow.qml`:58-59, 68-69 | No failure shows a code |
| S3 | `ClientWindow.qml`:109-110, 114-115, 124-130; `StartWindow.qml`:68-69 | Three failures give no next step |
| W3 | `MessageDelegate.qml`:87, 129 | Unread is an envelope icon where the design has a dot, and the flag is `flag`, not `flag-red` |
| W3 | `MailboxDelegate.qml`:86 | Drafts, sent and trash lack their own icons |
| F3 | `StartWindow.qml`:54-55, 75-81 | "Starting" shows words only, with no progress indicator |
| F4 | `MailboxDelegate.qml`:97 | In the light scheme the selected mailbox's name on the highlight is about 2.5 to 1 in the render |
| F5 | `ClientWindow.qml`:136-142; `StartWindow.qml`:75-81 | Placeholders have no icon and no helpful action, and the register does not hold this |
| F5 | `MailboxDelegate.qml`:87-88 | The row's icon is `iconSizes.small` where the guideline asks `smallMedium`, and the register does not hold this |

Not applying to this window yet: X8, S1, S4, W2, F1.

Answered only in part, since `ClientWindow.qml` needs a live window object that `just shot`
cannot give: F4 in the dark and the high-contrast scheme and on a selected message row; F3 for
the mailbox's highlight; X3 for the focus frame on a highlighted row; X6 and L1 for the window as
a whole.
