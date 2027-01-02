# What classic Outlook's accessibility concretely is

All web pages were read on 2027-01-02. `qt/` means `references/ref-docs/qt/` and `kde/` means
`references/ref-docs/kde/`. "Classic" is the Win32 Outlook for Windows. "Not confirmed" marks what
could not be checked. Nothing was run: no Outlook, no screen reader, none of our code.

## Sources and their weight

| Tag | Page |
| --- | --- |
| KS | Microsoft Support, [Keyboard shortcuts for Outlook][ks], Classic tab |
| EX | Microsoft Support, [Use a screen reader to explore and navigate Outlook Mail][ex], Classic |
| BT | Microsoft Support, [Basic tasks using a screen reader with email][bt], Classic |
| AC | Microsoft Support, [Make your Outlook email accessible][ac] |
| FC | Microsoft Support, [Feature comparison, new and classic][fc] (updated 14 October 2026) |
| NA | Microsoft Support, [Narrator with Outlook][na] |
| NV | NVDA's source, [`appModules/outlook.py`][nv], `master` |
| OX | The NVDA add-on [Outlook Extended][ox] |
| WS | [Outlook without sight][ws], a 2026 course, lessons 02, 03, 22, 23 |
| NFB | National Federation of the Blind, [Resolution 2026-10][nfb], copied to a mailing list |

WS is secondary: one publisher, heavily hedged, and partly generic. It is used only where Microsoft
says nothing. No AFB or RNIB guidance on Outlook was found (searched lightly). WebAIM's
[survey #11][wa] (July and August 2026, 1780 replies) has no email client question; it shows JAWS 55 %
and NVDA 33 % as primary desktop screen readers, and Windows 91 %.

## 1. Keyboard

### Regions, modules, commands

- **F6 / Shift+F6** cycle regions. EX gives the order: message list, status bar, ribbon tabs,
  navigation bar, folder pane. It omits the reading pane; WS 02 gives folder pane, message list,
  reading pane if open, To-Do Bar. The exact classic order is **not confirmed**.
- **Ctrl+1 to Ctrl+8** switch modules. KS now lists Mail, Calendar, Copilot, People, To Do, Org
  Explorer, Loop, Tasks, and says they depend on configuration. WS 23 gives the long-standing
  classic set (3 People, 4 Tasks, 5 Notes, 6 Folder List, 7 Shortcuts). **Ctrl+Y** goes to a
  folder, **Ctrl+Shift+I** to the Inbox, **Ctrl+Shift+O** to the Outbox (KS).
- **Ribbon**: Alt shows KeyTips; Alt+H Home, Alt+F File, Alt+V View, Alt+O Folder; arrows move
  between tabs, Tab into the ribbon; **Alt+Q** is Tell Me; Alt+Down opens a split button (KS, EX).
- **Tab / Shift+Tab** move through the controls of a region; above the message list they reach the
  Focused and Other switches and the sort and filter button (EX, BT).

### Folder pane (KS, EX)

- Up and Down move; Right expands, Left collapses; a first letter jumps to a folder, repeated to
  cycle; F2 renames; Shift+F10 opens the menu (N new folder, D delete); Ctrl+Shift+E new folder.
- **Moving does not open.** Enter or Space opens the folder and moves to the message list; EX
  says Tab also reaches the list.

### Message list (KS, WS 02)

- Up and Down move and select; Page Up and Page Down by screen; Shift+arrows extend; Ctrl+arrows
  move without selecting; Ctrl+Space toggles; Ctrl+A selects all; Shift+Home and End extend to an
  end.
- Enter or Ctrl+O opens the message in its own window.
- Group headers (Today, Yesterday, or per sender) are rows: Left collapses, Right expands.
- A conversation is one collapsed row with a count; Right expands it in place into indented rows
  that can be read, flagged and deleted one by one (WS 02).
- Sorting and grouping: Shift+F10 on a message, then "Arrange By" (WS 02).
- **Type-ahead** in the message list and what **Space** does there: **not confirmed** on any
  Microsoft page. KS gives Space and Shift+Space only for paging in the reading pane.

### Reading pane and message window (KS, BT, EX, WS 03)

- F6 enters the pane. Space and Shift+Space page; Tab and Shift+Tab move between fields and links;
  Alt+Up or Ctrl+comma goes to the previous message; Alt+R jumps to Reply.
- The pane follows the list's focus and can mark mail read on its own. Microsoft's screen reader
  pages **recommend turning the reading pane and conversation view off** (EX, new and web
  sections); WS 02 says the same for classic.
- In a message window focus starts at the top of the body. Shift+Tab reaches the header, read as
  one block, and the attachments (name and type); Enter opens one; Alt+Down opens its menu;
  Esc returns to the same row; Ctrl+period and Ctrl+comma step to the next and previous (KS, BT,
  EX, WS 03).
- Reading by line, and moving by link (K) and heading (H), is the screen reader's browse mode over
  the message document, which is rendered by Word (WS 22; NV `MailViewerTreeInterceptor`). NVDA
  also makes Tab move between links and cells and speak them (NV).

### Composer, search, context menus

- Ctrl+N or Ctrl+Shift+M new; Tab goes To, Cc, Bcc, Subject, body; Alt+P, B shows Bcc; Ctrl+K
  checks names; Alt+N, A, F attaches a file; **Alt+S or Ctrl+Enter** sends; Ctrl+S saves (KS, BT).
- Address autocomplete: a suggestion list under the field, moved with arrows while focus stays in
  the field; NVDA speaks the selected entry (NV `AutoCompleteListItem`).
- Attaching and removing files by ordinary copy and paste works in classic (NFB).
- Search: **Ctrl+E or F3** goes to the box; arrows browse suggestions; Enter runs it; results fill
  the message list; Esc clears; Ctrl+Shift+F is Advanced Find; F4 finds in an open item (KS, BT).
- **Shift+F10 or the Menu key** opens the context menu of any row, folder, link or attachment
  (WS 02, WS 03, KS).

### Message commands (KS)

| Command | Keys |
| --- | --- |
| Reply, reply all, forward, forward as attachment | Ctrl+R, Ctrl+Shift+R, Ctrl+F, Ctrl+Alt+F |
| Delete | Delete (Shift+Delete permanently, WS 23) |
| Move, copy to folder | Ctrl+Shift+V, Ctrl+Shift+Y |
| Quick flag, custom flag | Insert, Ctrl+Shift+G |
| Mark read, unread | Ctrl+Q, Ctrl+U |
| Blocked content menu, message banner (InfoBar) | Ctrl+Shift+W |
| MailTip while composing | Ctrl+Alt+P |
| Send and receive | F9 or Ctrl+M |

### What can be customised

- Classic **cannot remap its keyboard shortcuts** (a [Microsoft Q&A answer][qa], user forum).
- It lets the user assign Ctrl+Shift+1 to 9 to Quick Steps and Ctrl+F2 to F12 to categories, and
  add commands to the Quick Access Toolbar, reached by Alt+digit (WS 23; Freedom Scientific's
  [2021 webinar][fs]; the Alt+digit behaviour **not confirmed** on a page).

## 2. Screen readers

### What is spoken

- **A message row is one announcement**, not a set of stops. Its content is the view's columns, in
  the view's order. The user chooses both in View Settings, Columns (Add, Remove, Move Up, Move
  Down); JAWS and NVDA have no order of their own (WS 02, WS 22).
- **NVDA builds the row name** as: expanded or collapsed (conversations, groups); "unread";
  "replied", "replied all" or "forwarded"; "has attachment"; "high" or "low importance"; "meeting
  request"; then each column, prefixed by its header when NVDA's header reporting is on. A set flag
  goes first. "Unflagged" and "no categories" are **left out on purpose** (NV `UIAGridRow`). Read
  messages say nothing.
- NVDA gives conversation rows **level 1 (header) and 2 (item)** (NV `_get_positionInfo`).
- **Narrator** speaks status, sender, subject and what is "important or unique" (flagged, not
  unflagged), skips empty columns, leaves column headers off, and toggles them with Narrator+H. It
  ships an Outlook extension, and reads an opened message from the top by itself (NA).
- **Microsoft's description** for any screen reader: unread if unread, then sender, subject,
  received date and time, a short preview (BT, EX). The number of attachments is announced (BT).
- Folder pane: the name and, for parents, expanded or collapsed (EX). Status bar: "Status bar"
  (EX).
- **"3 of 120" in the message list** and a folder's level and position: **not confirmed** in any
  source. Unread counts show as a number after the folder name (WS 22).

### New mail, status, errors, banners

- New mail: a sound, and a Windows desktop alert that NVDA reads if "Report notifications" is on
  (BT, WS 22).
- The banner inside a message (blocked pictures, meeting conflicts) and MailTips in the composer
  are **reached on request**: Ctrl+Shift+W (KS). Outlook Extended adds a key to read them and a
  sound when the recipient notification area appears or changes (OX), so stock NVDA evidently does
  not announce that change. Whether JAWS speaks banners by itself: **not confirmed**.
- Confirmation after move, delete or flag, and how send failures are spoken: **not confirmed**.

### What each screen reader adds

- **JAWS**: Outlook scripts maintained for over twenty years; Quick Settings (Insert+V) for
  whether flags, categories, attachments and header detail are spoken; header reading keys
  (Alt+1 onwards, [JAWS 16 notes][j16]); automatic reading of an opened message (configurable,
  [JAWS 2021 notes][jw]); a header summary command (WS 22; key **not confirmed**).
- **NVDA**: the app module above. The add-on Outlook Extended (v3.4, August 2026) adds Alt+1 to
  Alt+= to read, focus or copy header fields, commands for attachments, banner, notification area
  and body, and Ctrl+Q and Ctrl+U feedback (OX). WS 22 says NVDA has no such add-on; that is
  **wrong**.
- **Narrator**: the extension above (NA).

### What users value, and what they compare it with

- **Classic**: native Win32 controls that screen readers have known for decades, dense keyboard
  routes, copy and paste of attachments, quick meeting responses (NFB, WS 23).
- **New Outlook**: NFB's resolution of 7 July 2026 records that blind testers go back to classic
  for everyday work, and names: attachments can be added but not copied out by keyboard; spell
  check does not say which word is wrong; focus is often lost; Esc on a message window can close
  the application silently; accepting a meeting takes several Tabs; no copying into old archive
  files. It asks that classic stay until new Outlook is as good. WS 22 adds unlabelled buttons and
  rows read as generic web content. Opinion is not uniform: one NVDA list [message][nl] (2025)
  says the early preview's faults are long gone.
- **The pressure is lower now**: message centre [MC1594989][mc] (16 December 2026) extends classic
  support to at least 2035 and drops the March 2027 switch. Microsoft Learn's [migration page][mg]
  still says 2029.
- **Thunderbird**: a [2025 study][tb] by its own team (7 participants, JAWS, NVDA, Narrator, voice
  control, magnification) found 41 bugs. Its usability scores, read off a chart, were about 30
  (JAWS), 44 (NVDA), 65 (Narrator), 35 (voice control). Complaints: Escape and shortcuts not
  behaving as usual, search trapping focus, missing labels, no confirmation after moving mail,
  the reading pane disrupting Narrator, unclear folder tree labels. Version 115's new message list
  broke NVDA and JAWS commands ([bug 1844254][bz]); participants asked for real table views.
- **Web clients**: Microsoft's pages need Ctrl+F6 for regions and landmark navigation there (EX).
  WS 22 finds Outlook on the web steadier than new Outlook desktop. No user study comparing it
  with classic was found.

## 3. Vision and motor

| Behaviour | Finding |
| --- | --- |
| Contrast themes | Microsoft documents Windows contrast themes for its 365 apps ([page][cc]); what classic draws under each was **not confirmed** |
| Reading zoom | A zoom control for message content only, with "Remember my preference" ([Q&A][zm], forum) |
| Text scaling of lists | Per-view fonts in View Settings: **not confirmed** on a page |
| Density | "Use Tighter Spacing", off for the roomier default ([page][ts]) |
| Reading pane | Right, bottom or off (WS 02) |
| Colour not the only cue | Unread and flags are spoken as words; how they look was **not confirmed**. Categories are colours with names |
| Focus indicator | Native; hard to see on folder rows under magnification (WS 22) |
| Target sizes | **Not confirmed** |
| Timing | Marking read from the reading pane is a setting (WS 02, [page][mr]). No undo-send window (FC) |
| Dictation, voice | "Dictate" in the composer (Microsoft 365, online, [page][dc]); Windows [Voice access][va] |

## 4. Cognitive and authoring

- **Accessibility Checker** runs while composing and raises a MailTip before sending; Review,
  Check Accessibility opens it. The user chooses: warn while working; only in cases (a recipient
  prefers accessible content, a large audience, someone outside the organisation, high importance,
  a dark background); or only on request (AC).
- **Alt text** on pictures in the composer; the checker finds missing ones (AC).
- **"Ask senders to send content that's accessible"** is a recipient-side setting (AC).
- **Immersive Reader** and Read Aloud, also offered as a way to check one's own message (AC, FC).
- **Reading as plain text**, a Trust Center setting for all mail ([page][pt]).
- **MailTips**: automatic replies, large audience, external recipient and others, from Exchange
  ([Learn][mt]).
- **Tell Me** (Alt+Q) finds a command by name (KS).
- **Focused Inbox** can be switched off, Alt+V, W (BT). WS 02 warns it hides mail silently.
- **Undo**: classic has **no undo send** and has a delay-send rule instead (FC). Ctrl+Z after
  delete or move: **not confirmed** on a page.

## 5. Behaviours worth matching

SC is a WCAG 2.2 success criterion; EN 301 549 V4.1.1 clause 11 carries the same number as
11.x.y.z. "None" means a usability habit no criterion asks for. **As is**: Qt Quick or Kirigami
gives it. **Ours**: QML of ours. **Cannot**: toolkit gap.

| # | Behaviour | SC / clause | Qt 6.12.1 | How, or why not |
| --- | --- | --- | --- | --- |
| 1 | F6, Shift+F6 between named regions | 2.1.1 | Ours | `Shortcut`, `forceActiveFocus`; a `Grouping` with `Accessible.name` |
| 2 | Keys to switch modules, go to folder, Inbox | 2.1.1 | Ours | `Shortcut` |
| 3 | Every command from a menu with access keys | 2.1.1 | As is, not macOS | `&` mnemonics; Qt turns them off on macOS |
| 4 | Tab order within a region; Esc backs out | 2.4.3, 2.1.2 | Ours | `activeFocusOnTab`, `KeyNavigation`, `Keys` |
| 5 | Folder arrows, expand, collapse, Enter, F2 | 2.1.1 | Ours | `Keys` on the `ListView` |
| 6 | First-letter jump in folders | none | Ours | `ListView` has no key search |
| 7 | Moving over folders does not open them | 3.2.1 | Ours | Current item apart from opened item |
| 8 | Folder says expanded, unread count | 4.1.2 | Ours | `Accessible.expandable`, `expanded`, name |
| 9 | Folder level and position | 1.3.1, 11.5.2.9 | Cannot | Register: no level, position or size |
| 10 | Multiple selection by keyboard | 2.1.1 | Ours | Own selection model; `Accessible.selected` per row |
| 11 | Selection queried from the list by AT | 11.5.2.14 | Cannot | No selection interface on Quick items |
| 12 | Row spoken once, status words first, absent states silent | 1.3.1, 1.4.1 | Ours | `Accessible.name` and `description` |
| 13 | User chooses and orders what is spoken | none | Ours | Compose those strings from view settings |
| 14 | Column headers, cell navigation | 11.5.2.6 | Cannot | Register: no table |
| 15 | "n of m" and a true count | 11.5.2.9 | Cannot | Register. A "where am I" key could `announce` it |
| 16 | Group headers that collapse | 1.3.1 | Ours | A row with `expandable`, `expanded` |
| 17 | Conversation row: count, expand in place | 4.1.2 | Ours | As 16; the depth level cannot be given |
| 18 | New mail announced; sound and notification | 4.1.3 | Ours | `Accessible.announce`; `org.kde.notification` |
| 19 | Moved, deleted, flagged, sent, failed announced | 4.1.3 | Ours | `announce`, `Assertive` only for failures |
| 20 | Banner announced, and a key to reach it | 4.1.3 | Ours | `announce` on showing; `Shortcut` to focus it |
| 21 | Plain text body read by line, selected, copied | 11.5.2.11 to .15 | As is | Read-only `TextArea`: text interface and caret |
| 22 | Links reached and opened by keyboard | 2.1.1 | Ours | Own Tab handling or a link list; **not confirmed** |
| 23 | Headings, lists, tables in a message (H, K, T) | 1.3.1 | Cannot | Text attributes are empty; Blitz exposes nothing |
| 24 | Header as one stop, attachments after it | 1.3.2, 2.4.3 | Ours | Focusable header item and list |
| 25 | Attachment count, names, types, menu | 1.1.1, 4.1.2 | Ours | Names on list items |
| 26 | Message window; next, previous; Esc to same row | 2.4.3, 2.4.2 | Ours | `Window` title, `Shortcut`, focus restore |
| 27 | Reading pane can be off | none | Ours | Setting |
| 28 | Context menu by Menu key, Shift+F10 | 2.1.1 | As is, partly | `ContextMenu` takes the platform's event; macOS has no key; not run |
| 29 | Autocomplete entry spoken, focus stays | 4.1.3, 4.1.2 | Ours | `announce` the highlighted suggestion |
| 30 | Spelling error identified in the composer | 3.3.1 | Cannot in text | Offer a list or dialog that names each word |
| 31 | Send by key; attach by paste, remove by key | 2.1.1 | Ours | `Shortcut`; clipboard file URLs need a check |
| 32 | Search key, arrow suggestions, Esc clears | 2.1.1 | Ours | As 29 |
| 33 | User-assignable keys (beyond classic) | 2.1.4 | Ours | Addons' editor does not import on macOS, Windows |
| 34 | Command finder (Tell Me) | none | Ours | See `hig-and-components.md` on `KItemModels` |
| 35 | Follows contrast theme | 1.4.3, 11.7 | As is, partly | Platform palette; not run |
| 36 | Message zoom, remembered | 1.4.4 | Ours | Our setting, also for Blitz |
| 37 | Tighter and roomier density | none (2.5.8 floor) | Ours | Setting |
| 38 | Unread, flag, error not by colour alone | 1.4.1 | Ours | Weight, icon and word |
| 39 | Focus always drawn | 2.4.7, 1.4.11 | Ours on rows | Controls have it from the style |
| 40 | Nothing timed: mark-read delay set or off | 2.2.1 | Ours | Setting |
| 41 | Delayed send, undo | 3.3.4, 2.2.1 | Ours | Outbox delay, Undo action |
| 42 | Dictation and voice control work | 2.5.3 | As is | OS feature; needs visible label in name; not run |
| 43 | Authoring checker, alt text, warning at send | EN 5.10 | Ours | Core logic; applies once HTML is composed |
| 44 | Read as plain text | none | Ours | Setting |

Toolkit evidence beyond the register:

- `Accessible.announce(message, politeness)` exists since 6.8
  (`qt/qtdeclarative/src/quick/items/qquickaccessibleattached.cpp:651`). Bridges: macOS posts an
  announcement on the application (`qcocoaaccessibility.mm`, `case QAccessible::Announcement`);
  Windows calls `UiaRaiseNotificationEvent` (`qwindowsuiamainprovider.cpp:233`); AT-SPI sends it
  only if a client registered (`atspiadaptor.cpp`, see `accessibility-and-languages.md` B4). That
  each screen reader speaks it was not run. There is no live-region property.
- `QAccessibleQuickItem::attributes()` returns an empty string
  (`qt/qtdeclarative/src/quick/accessible/qaccessiblequickitem_p.h:107`), so no spelling, heading
  or formatting attribute reaches a screen reader from any Quick text item.
- Mnemonics are off by default on macOS only (`qt/qtbase/src/gui/kernel/qkeysequence.cpp:29,121`).
- `QQuickContextMenu` handles `QEvent::ContextMenu`, which keyboard requests raise
  (`qquickcontextmenu.cpp:222`; `qguiapplication.cpp`, `processContextMenuEvent`).

Not confirmed, in one place: the F6 order with the reading pane; type-ahead and Space in the
message list; any "n of m" or folder level in classic; how banners, send errors and action results
are spoken by default; classic's drawing under contrast themes, its unread cue, focus indicator,
list font settings and target sizes; Ctrl+Z after delete; and every Qt behaviour marked "not run".

## What this means for the stage

1. **Say what "Outlook-level" means.** Pick these six as the bar: every function by keyboard with
   F6 regions; one well-composed announcement per row, configurable; state changes announced; a
   message window as a simple reading surface with Esc back to the row; a plain-text path; an
   authoring check with the composer. Rows 9, 11, 14, 15, 23 and 30 are what cannot be matched;
   name them in the principles.
2. **Row wording.** Pick: status words first ("unread", "replied", "flagged", "has attachment"),
   then sender, subject, date; say nothing for the normal state; conversation count when above
   one. Today `MessageDelegate.qml:72` puts sender and subject in the name and the rest in the
   description; whether each screen reader speaks the description on arrow movement needs a run.
3. **Configurable reading order.** Pick: one setting orders both the visible fields and the spoken
   ones, later than stage 12. It replaces what table columns give classic, without a table.
4. **Shortcuts.** Classic's keys clash with `StandardKey` habits (Ctrl+F forwards there, finds
   elsewhere). Pick: platform and KDE standard keys by default, F6 and the arrow model as above,
   and an optional "Outlook keys" set only if the developer wants it. Ask.
5. **Macs.** F6 and Shift+F10 are poor there and mnemonics are off. Pick: a second binding and a
   menu item for each, decided with the keyboard model.
6. **Position and count.** Pick: never in every row; one "where am I" command that announces
   folder, level, position and total from our own model. It uses only `announce`, but it stands
   in for a registered gap, so the developer decides first.
7. **Reading pane.** Pick: on by default, one key to turn it off, never mark read on focus alone
   without a delay the user can set to never.
8. **Spelling.** Pick: a keyboard command that steps through errors, selects the word and
   announces it with suggestions. It is the fault NFB names in new Outlook.
9. **Testing.** Classic users are on JAWS and NVDA. Pick: list NVDA as a hand check once Windows
   has a window, and do not claim JAWS or Narrator without a run.

[ks]: https://support.microsoft.com/en-us/accessibility/outlook/keyboard-shortcuts-for-outlook
[ex]: https://support.microsoft.com/en-us/accessibility/outlook/use-a-screen-reader-to-explore-and-navigate-outlook-mail
[bt]: https://support.microsoft.com/en-us/accessibility/outlook/basic-tasks-using-a-screen-reader-with-email-in-outlook
[ac]: https://support.microsoft.com/en-us/accessibility/outlook/make-your-outlook-email-accessible-to-people-with-disabilities
[fc]: https://support.microsoft.com/en-us/outlook/getstarted/feature-comparison-between-new-outlook-and-classic-outlook
[na]: https://support.microsoft.com/en-us/accessibility/windows/narrator/appendix-e-narrator-with-outlook
[nv]: https://github.com/nvaccess/nvda/blob/master/source/appModules/outlook.py
[ox]: https://github.com/CyrilleB79/outlookExtended
[ws]: https://withoutsight.co.uk/windows-without-sight/outlook/
[nfb]: http://www.nfbnet.org/pipermail/trainer-talk_nfbnet.org/2026-September/007478.html
[wa]: https://webaim.org/projects/screenreadersurvey11/
[qa]: https://learn.microsoft.com/en-us/answers/questions/4627876/outlook-keyboard-shortcuts
[fs]: https://www.freedomscientific.com/webinars/outlook-tips-and-tricks-from-power-users/
[jw]: https://support.freedomscientific.com/downloads/jaws/PreviousFeatures?version=2021
[j16]: https://support.freedomscientific.com/downloads/jaws/JAWSWhatsNew?version=16
[nl]: https://nvda.groups.io/g/nvda/message/123325
[mc]: https://mc.merill.net/message/MC1594989
[mg]: https://learn.microsoft.com/en-us/microsoft-365-apps/outlook/get-started/guide-product-availability
[tb]: https://blog.thunderbird.net/files/2025/09/ThunderbirdCommunityHoursAccessibilityReport-compressed.pdf
[bz]: https://bugzilla.mozilla.org/show_bug.cgi?id=1844254
[cc]: https://support.microsoft.com/en-us/accessibility/windows/use-color-and-contrast-for-accessibility-in-microsoft-365
[zm]: https://learn.microsoft.com/en-us/answers/questions/5899454/the-zoom-control-in-microsoft-outlook-is-not-worki
[ts]: https://support.microsoft.com/en-us/outlook/prefer-tighter-spacing
[mr]: https://support.microsoft.com/en-us/outlook/mark-a-message-as-read-or-unread-in-outlook
[dc]: https://support.microsoft.com/en-us/accessibility/outlook/dictate-your-emails-in-outlook
[va]: https://support.microsoft.com/en-us/accessibility/windows/voice-access/dictate-text-with-voice
[pt]: https://support.microsoft.com/en-us/outlook/read-email-messages-in-plain-text-in-classic-outlook
[mt]: https://learn.microsoft.com/en-us/exchange/clients-and-mobile-in-exchange-online/mailtips/mailtips
