# What assistive technology gets from the message list and the mailbox tree

Taken on 2026-12-18 at Qt 6.12.1, Kirigami 6.32.0, against the synthetic source: every name and
subject below is made up, and nothing private is recorded. Three readings, from Qt inward to what
a person hears:

| Reading | Where | How |
| --- | --- | --- |
| What Qt computes | Host, `offscreen` platform | The slow trial `accessibility::the_lists_expose_their_roles_and_names` (`crates/shell/tests/slow/accessibility.rs`), which loads the window in-process and walks `QAccessibleInterface` |
| What macOS is given | Host: Mac17,7, Apple M5 Max, macOS 26, debug build | `ax-tree.applescript` beside this file, through System Events |
| What AT-SPI is given, and what Orca says | Linux x64: Fedora 45 distrobox on GNOME Wayland, AT-SPI2 2.60.7, Orca 50.3, debug build at `cc5f08e` | `pyatspi` on the host side of the distrobox; Orca with `--debug-file`, keys sent with `ydotool` |

The host readings were taken after two QML changes made for what the Linux pass found (below,
"Changed after the Linux pass"); the Linux readings before them.

## The in-process tree

The in-process route worked: `QAccessible::queryAccessibleInterface`, and `role`, `text`,
`childCount` and `child` of `QAccessibleInterface`, are declared in a test-only bridge
(`crates/shell/src/accessible.rs`), with `QAccessible::Role` and `QAccessible::Text` as trivial
`ExternType`s. A node's state is not read: `QAccessible::State` is a `struct` of bit-fields that
cxx cannot declare, so selected, expandable and expanded are read only from the platforms.

The trial runs in the slow group: loading the window builds the synthetic source, which takes 2 to
8 seconds in a debug build on a loaded host, more than the fast group's 5-second limit.

What it read (role in Qt's numbers: `0x21` List, `0x22` ListItem, `0x29` StaticText):

```text
0x21 "Mailboxes" ""
  0x22 "أرشيف" ""
    0x29 "أرشيف" ""
  0x22 "ארכיון" ""
    0x29 "ארכיון" ""
  0x22 "Receipts 2026" ""
    0x29 "Receipts 2026" ""
  ...                                     14 rows, the delegates that exist
0x21 "Messages" ""
  0x22 "ليلى منصور: اجتماع الفريق يوم الأحد" "2026-11-28 12:01"
  0x22 "王小明: Release 2.1 ships עם תיקונים" "2026-11-28 15:04, Unread"
  0x22 "김민준: ब\u{948}ठक का सारा\u{902}श" "2026-11-28 18:07, Has attachments"
  0x22 "Alex Morgan: <b>Monthly report</b> <img src=\"http://example.com/x.png\">" "2026-11-28 19:08, Unread"
  ...                                     15 rows, of 1,000,000
```

- Both lists have the list role and their names; each row that exists has the list item role and
  a name, and each message row a description of its date and states.
- Only rows that exist are in the tree: 14 mailbox rows and 15 message rows, the visible rows and
  the cache.
- A message row has no children: its labels are hidden, as its name and description carry their
  text. A mailbox row keeps its name label as a child.
- The trial checks all of this. Planted: with one label's `Accessible.ignored` removed it fails
  with "15 children of message rows repeat their text".

## The macOS tree

`osascript ax-tree.applescript zganda`, trimmed to the lists:

```text
AXList  title="Mailboxes"
  AXStaticText  title="أرشيف"
    AXStaticText  value="أرشيف"
  AXStaticText  title="ארכיון"
    AXStaticText  value="ארכיון"
  AXStaticText  title="Receipts 2026"
    AXStaticText  value="Receipts 2026"
  ...                                     16 rows
AXScrollBar  value="0"
AXList  title="Messages"
  AXStaticText  title="ليلى منصور: اجتماع الفريق يوم الأحد" description="2026-11-28 12:01"
  AXStaticText  title="王小明: Release 2.1 ships עם תיקונים" description="2026-11-28 15:04, Unread"
  AXStaticText  title="Alex Morgan: <b>Monthly report</b> <img src="http://example.com/x.png">" description="2026-11-28 19:08, Unread"
  ...                                     11 rows
AXScrollBar  value="0"
```

The attributes of the first mailbox row and of the list, read through System Events:

- the row: `AXRole` `AXStaticText` (role description "text"), `AXTitle` its name, `AXExpanded`
  `true`; a leaf row's `AXExpanded` has no value. No `AXSelected`, no `AXDisclosureLevel`.
- the list: `AXRole` `AXList`, `AXTitle` "Mailboxes"; `AXRows` and `AXSelectedChildren` have no
  value.

So on macOS:

- the list's name and each row's name and description arrive;
- Qt's list item role arrives as static text, not as a row of the list;
- `Accessible.expanded` does reach macOS, as `AXExpanded`;
- a row's selection does not arrive, and the list names no selected child;
- there is no count and no position: the list has no `AXRows`, and only rows that exist are
  children.

## The AT-SPI tree

Read at `cc5f08e`, with `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`, as GNOME's screen-reader setting was
off. Path: frame "zganda" > filler > filler > panel > panel "Messages".

Mailbox tree:

- `[list] 'Mailboxes'`, 21 children (visible rows and cache). Interfaces Accessible, Action,
  Collection, Component; no Selection, Table or Text.
- Object attributes are empty: no `level`, `posinset` or `setsize`. The role is list and list
  item, not tree and tree item.
- Rows are not focusable; the `focused` state follows the current row, and the first row is
  `selected`.
- An expandable row has the states expandable and expanded or collapsed, and two children: a
  `[button 'Collapse']` and a `[label]` with its name. A leaf row has the label only.
- After a collapse and an expand, the "Collapse" buttons of delegates the view had recycled
  appeared as direct children of the list (child count 52, then 57, then 52).

Message list:

- `[list] 'Messages'`, 15 children (10 shown, 5 cache), the same interfaces, empty attributes.
- A row is a `[list item]` named "sender: subject", with the description "date[, states]" (for
  example "28/11/26 3:04 pm, Unread"), and three focusable read-only `[label]` children: sender,
  date and subject.

## Changed after the Linux pass

Two of the gaps the Linux pass found were closed in QML with Qt's own `Accessible.ignored`, whose
documentation describes this use (labels whose text a parent item carries):

- The mailbox row's expand and collapse button is ignored. It takes no keyboard focus; Left and
  Right expand and collapse the current row, and the row states whether it is expanded. Orca read
  "Collapse button" on every move.
- The message row's three labels are ignored. Orca read the sender twice, from the row's name and
  then from the first label.

The host and in-process readings above were taken after the change; the Orca pass was not
repeated.

## Gaps

| Gap | Host (macOS) | Linux (AT-SPI) |
| --- | --- | --- |
| The tree is a flat list: list and list item roles, no tree role | Yes | Yes |
| A tree row's level, position in its set and set size | Absent | Absent |
| A tree row's expanded state | Reaches (`AXExpanded`) | Reaches (states expandable, expanded) |
| A row's position in the list ("5 of 1,000,000") | Absent | Absent |
| The list's count | Absent | The realised rows ("List with 10 items"), not the model's |
| Which row is selected | Absent | Reaches (`selected`, `focused`) |
| Rows beyond those realised | Unreachable | Unreachable |
| Recycled delegates' children left in the list after a collapse or expand | Not seen | Seen, before the button was ignored; not read again since |
| Qt's list item role | Static text | List item |

Whether a row's description should carry its position is open for stage 11 (D6): Qt gives no
bridge on macOS or Linux the list's range and total, so the position would have to be written
into each row's description, and a screen reader would then say it on every row.

## Screen readers

### Orca, on the Linux x64 desktop

Orca 50.3, at `cc5f08e`, before the changes above:

| Action | Orca said |
| --- | --- |
| Shift+Tab to the mailbox tree | "Mailboxes" / "List with 14 items" / "أرشيف." / "expanded" / "Collapse" / "button." |
| Down or Up on the tree | "\<name\>" / "expanded" / "Collapse" / "button.", on every move |
| Left (collapse) | "collapsed" / "expanded". The row was collapsed; the second word looks like a recycled row's change of state |
| Right (expand) | "expanded" / "expanded" |
| Tab to the message list | "Messages" / "List with 10 items". No row is read: no row is current until an arrow key is pressed |
| Down | "ليلى منصور: اجتماع الفريق يوم الأحد." / "ليلى منصور." / "28/11/26 12:01 pm." |
| End | "Alex Morgan: اجتماع الفريق يوم الأحد." / "Alex Morgan." / "2/12/24 3:40 am." |

Not reached in this pass: whether the states in a description ("Unread") are read, a row arriving
while read, and scrolling past the last row that exists.

### VoiceOver, on the host

By the developer, at `4edd710`, debug build:

- A message row is read as its sender, subject and date, but the date twice.
- VoiceOver says a position, such as "13 of 19", counting the rows that exist, not the model's.
- On the mailbox tree it says nothing when a row is expanded or collapsed, and never says
  "expanded" or "collapsed", although the row's `AXExpanded` is set.

Why, from Qt's Cocoa bridge at 6.12.1 (`qtbase/src/plugins/platforms/cocoa/`):

- Expanding: Qt Quick sends a state change event when `Accessible.expanded` changes
  (`STATE_PROPERTY` in `qquickaccessibleattached_p.h`), and our row binds it. The bridge turns
  every state change into `NSAccessibilityValueChangedNotification` (`qcocoaaccessibility.mm`),
  and posts no `NSAccessibilityRowExpandedNotification` or `RowCollapsedNotification` anywhere;
  and the row reaches macOS as static text, not as a row of an outline, which is where VoiceOver
  reads an expanded state. Nothing in our QML is missing; Qt gives no way to raise it.
- The date twice: the bridge gives the row's description as its `accessibilityLabel`
  (`qcocoaaccessibilityelement.mm`), the name as its title, and no help or value; the row has no
  children since its labels are ignored. Which second attribute VoiceOver reads the date from was
  not found without VoiceOver at hand.

## Mailbox rows that become bare labels

The Linux re-check at `4edd710` found that collapsing a mailbox row turned the mailbox list's 21
list items into 1 list item and 20 bare labels; after an expand, 14 list items and 27 labels.
Rows on screen were exposed as their name label, with no list item, until focus reached them. The
message list kept its 15 list items throughout. The host showed the same once, at start-up with no
key pressed: 27 children of the mailbox list, 12 of them bare labels.

The likely cause, from Qt Quick's source at 6.12.1: when a view puts a delegate in its pool of
reused items, `QQuickItemViewFxItem::setVisible(false)` (`qquickitemviewfxitem.cpp`) culls it and
clears its `isAccessible` flag, and the flag is set again only when the list's layout calls
`setVisible(true)` for it, which `QQuickListView` does for items from the first changed index on
(`qquicklistview.cpp`). A row left with the flag cleared is skipped by
`accessibleUnignoredChildren` (`qaccessiblequickitem.cpp`), which then lists the row's own
accessible children in its place: the mailbox row's name label. The message rows' labels are
ignored, which may be why that list looked whole.

Not confirmed by a change: key presses did not reach the window in the in-process trial on the
`offscreen` platform, nor through System Events on the host, so no collapse could be driven from a
test in the time given. The narrowest option is `reuseItems: false` on the mailbox list, which is
small, so that no delegate goes through the pool.
