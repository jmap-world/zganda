# Prior art: KDE applications and established mail clients

All web pages and sources were read on 2027-01-02. Source citations are `repository@commit path`,
with line numbers where a line carries the fact. Nothing below was run: behaviour taken from source
is what the code says, not what was observed.

Source repositories:

| Name | URL | Commit |
| --- | --- | --- |
| merkuro | <https://invent.kde.org/pim/merkuro> | a9fbad1 |
| kmail | <https://invent.kde.org/pim/kmail> | 128bdf4 |
| messagelib | <https://invent.kde.org/pim/messagelib> | bca194b |
| akonadi | <https://invent.kde.org/pim/akonadi> | ce8b6c9 |
| neochat | <https://invent.kde.org/network/neochat> | 8438b75 |
| tokodon | <https://invent.kde.org/network/tokodon> | 60f70c7 |
| kasts | <https://invent.kde.org/multimedia/kasts> | b041f4b |
| geary | <https://gitlab.gnome.org/GNOME/geary> | 316a3ea |
| evolution | <https://gitlab.gnome.org/GNOME/evolution> | 2453c83 |
| mailspring | <https://github.com/Foundry376/Mailspring> | 6c0c671 |

## KMail (Widgets)

**Arrangement.** Folder list on the left, message list upper right, preview lower right (<https://docs.kde.org/stable_kf6/en/kmail/kmail2/using-kmail.html>, revision 2020-09-12). The
preview can be below the list (default), beside it, or hidden: `readerWindowMode`
(kmail `src/settings/kmail.kcfg:315`). The message list has tabs, one per folder. Enter opens the
message in its own reader window (kmail `src/kmmainwidget.cpp:3426`, `:2707`). The composer is its
own window. Settings are a dialog with pages; account set-up is a wizard
(<https://docs.kde.org/stable_kf6/en/kmail/kmail2/index.html>).

**Keyboard.**

- Folder tree: the current row changing opens the folder at once (kmail `src/kmmainwidget.cpp:1099`;
  akonadi `src/widgets/entitytreeview.cpp:216`).
- A second set of keys moves focus without selecting: Ctrl+Left/Right/Home/End over folders with
  Ctrl+Space to select; Alt with the same keys over messages
  (kmail `src/kmmainwidget.cpp:3636-3700`).
- Single keys, on by default: R reply, A reply all, L reply to list, F forward, E redirect, T edit
  as new (kmail `src/messageactions.cpp:114-170`, `:609`); N or Right and P or Left next and
  previous, + and - next and previous unread, Space scroll then next unread text
  (`kmmainwidget.cpp:3430-3491`); M move, J jump to folder, S search.
- Archive has no default key that I found (`src/messageactions.cpp:207`).

**Row.** Themes, not one layout: "Classic" (one line, sortable columns) and "Smart" (multi-line
with status icons), plus a theme editor (handbook, above). The editor offers sender, receiver,
subject, date, size, folder, tags and icons for read, replied, attachment, signature and encryption
(messagelib `messagelist/src/utils/themeeditor.cpp:187-362`).

**Security states.**

- HTML is off by default and remote content is not loaded (messagelib
  `messageviewer/src/settings/messageviewer.kcfg:110-117`). The message carries a note with a link
  to show HTML or load external references
  (`messageviewer/src/messagepartthemes/default/templates/htmlmessagepart.html`).
- Scam detection is on by default: "This message may be a scam. (Details...)", with "I confirm it's
  not a scam" and "Disable scam detection for all messages"
  (`messageviewer/src/scamdetection/scamdetectionwarningwidget.cpp:36-54`). It flags link text that
  differs from the target, and forms.
- Encrypted and signed parts are framed in the message body, with "decryption not possible" and
  "No secret key found" states and a show or hide details link (`encryptedmessagepart.html`,
  `signedmessagepart.html`).
- Composer warnings are inline bars: missing attachment, near-expiry key, too many recipients,
  wrong identity, possible phishing addresses (kmail `src/editor/warningwidgets/`,
  `src/editor/potentialphishingemail/`).
- Offline is a "Work Offline" toggle and an offline page in the reader
  (`src/kmmainwidget.cpp:2549`, `:2587-2602`).

**Complaints.** Users describe the default layout as cluttered and old-fashioned and blame Akonadi
for failures (forum posts, weak evidence:
<https://www.reddit.com/r/kde/comments/qef7pf/how_make_kmail_look_simple/>,
<https://www.reddit.com/r/kde/comments/tm15te/is_kmail_abandoned_project/>). Merkuro's author calls
mail "always the most fragile part" (blog below).

## Merkuro Mail (Kirigami)

State: 26.12 added reply, forward, scheduled send and invitations; the author calls it "now fully
usable" and lists onboarding, rich text and mobile as missing
(<https://carlschwan.eu/2026/12/27/merkuro-testing-welcome/>, dated 2026-12-27).

**Arrangement.** The folder tree is a 16-grid-unit `OverlayDrawer` with a search field above it,
modal only when narrow (`src/mail/qml/MailSidebar.qml:25`, `:36`). The list is the first page; the
viewer is pushed as a second column, and covers the list when there is no room for two
(`FolderView.qml:33-43`, `:494`). No "reading pane below" option. Composer, folder chooser and
Sieve editors use `pushDialogLayer` (`FolderView.qml:45`), which on a desktop opens a new
window (`references/ref-docs/kde/kirigami/src/controls/PageRow.qml`, `pushDialogLayer`). Settings
use Addons' `ConfigurationView` (a window on desktop); set-up opens the PIM account wizard window
(`AccountWizardLoader.qml`).

**Keyboard.** When columns are side by side, a change of the list's current row shows the message
at once (`FolderView.qml:470`), and the first message is selected when a folder loads (`:260`).
Folder rows trigger on click; the state saver appears to trigger on any current-row change too
(`mailboxselector/MailBoxList.qml:34-63`; not run). Shortcuts
(`src/mail/mailapplication.cpp`): R, A, F, M move, C copy, N/Right, P/Left, +, -, Del trash,
Shift+Del delete, Ctrl+N new, Ctrl+L check mail, **Ctrl+R mark read**, Ctrl+U mark unread. No
archive action. Shortcuts are disabled while another page covers the list (`FolderView.qml:108`).

**Row** (`qml/private/MailDelegate.qml`). Avatar, then sender with unread-count badge, star and
time; then subject. No preview line, no attachment or encryption mark. Unread is bold. A checkbox
replaces the avatar during multi-selection. Threads are on by default (`mailconfig.kcfg`).

**Security states.** HTML is preferred by default (`mailconfig.kcfg`, `preferHtml`). The viewer
is the shared `org.kde.pim.mimetreeparser` `MailViewer`; I did not read its remote-content or
signature display. The composer has "Sign message" and "Encrypt message" checks and asks before
saving an encrypted draft unencrypted (`MailComposer.qml`). Closing a changed draft asks with
"Save Draft" and "Keep Editing", the latter focused (`:425-443`).

## Kirigami desktop applications

| | NeoChat | Tokodon | Kasts |
| --- | --- | --- | --- |
| Columns | Rooms, timeline, context drawer | Sidebar and one column | Same |
| Narrow | Single column with back button | Drawer | Drawer |
| Composer | Inline under the timeline | `pushDialogLayer` (a window) | n/a |
| Settings | Addons `ConfigurationView` | Same | Same |
| Keys | Ctrl+K switch, Alt+Up/Down rooms | Little beyond standard | Space, N |

Sources: neochat `src/app/qml/Main.qml:164`, `:243`, `ActionCollectionManager.qml:19-63`; tokodon
`src/qml/Main.qml:52`, `:456`, `:619`; kasts `src/qml/Main.qml:58`, `:315-325`,
`Settings/SettingsView.qml`. NeoChat switches `columnResizeMode` between `DynamicColumns` and
`SingleColumn` by width. I did not read Dolphin.

## Thunderbird (Supernova and later)

**Arrangement** (<https://support.mozilla.org/en-US/kb/getting-started-thunderbird-main-window-supernova>).
Spaces toolbar, unified toolbar, folder pane, message list, message pane. Classic, Wide and
Vertical layouts; table view or card view, independently. F8 hides the message pane. Tabs appear
only when there are two or more; a message opens in a tab or window; settings are a Space. The
composer is a window. New account set-up is the "Account Hub", opened at first run
(<https://support.mozilla.org/en-US/kb/account-hub-thunderbird-desktop>,
<https://support.mozilla.org/en-US/kb/new-thunderbird-desktop>).

**Keyboard** (<https://support.mozilla.org/en-US/kb/keyboard-shortcuts-thunderbird>). F6 and
Shift+F6 move between folder pane, list, message pane and spaces toolbar. Enter or Ctrl+O opens a
message. Single keys, on by default: A archive, M read/unread, S star, J junk, N/P next and
previous unread, F/B next and previous, Space scroll then next unread, 1-9 tags. Reply is Ctrl+R,
reply all Ctrl+Shift+R, forward Ctrl+L, search Ctrl+K.

Folder pane: arrows open each folder as they pass. From 115 key repeat froze the pane, because
every repeat loaded a folder; the fix (target 155) moves the highlight on each repeat and loads only
on key release (<https://bugzilla.mozilla.org/show_bug.cgi?id=1883816>).

**Row.** Table view is columns chosen by the user. Card view is two or three lines: sender and
time; subject; since 128 a third line with thread count, tags and star (getting-started article).
Three densities: compact, default, relaxed.

**Security states.**

- Remote content is blocked with a bar, "To protect your privacy, Thunderbird has blocked remote
  content in this message", with choices per message, per site, per sender; the page warns that
  sender addresses are easy to spoof
  (<https://support.mozilla.org/en-US/kb/remote-content-in-messages>).
- Scam detection is a red bar, "This message may be a scam", with an option to ignore. Users report
  false positives and no way to teach it
  (<https://support.mozilla.org/en-US/questions/1224547>).
- OpenPGP: a signature counts as valid only from a key the user has accepted; sending encrypted is
  blocked when a recipient's key is missing, with the choice to drop encryption or recipients
  (<https://support.mozilla.org/en-US/kb/openpgp-thunderbird-howto-and-faq>).
- A status-bar button switches online and offline (getting-started article).

**Complaints.** The Supernova FAQ
(<https://support.mozilla.org/en-US/kb/thunderbird-115-supernova-faq>) answers: fonts too large or
too small; why system accent colours are not followed; broken user customisation. The new card and
vertical layout was not forced on many upgraders. Users of 128's cards report wasted height (a star
alone on the third line), visual noise and no clear focal point
(<https://connect.mozilla.org/t5/discussions/thunderbird-128-redesigned-card-view-feedback/m-p/71287>).

## Apple Mail

**Arrangement.** Sidebar (hide with Control+Command+S), list, message. The Viewing settings name
a "column layout"; I did not confirm what the other one is. New viewer windows and tabs; settings
are a window with panes (<https://support.apple.com/guide/mail/change-settings-mlhl075989ef/mac>,
<https://support.apple.com/guide/mail/keyboard-shortcuts-mlhlb94f262b/mac>).

**Keyboard.** Every listed mail shortcut has a modifier: Command+R reply, Shift+Command+R reply
all, Shift+Command+F forward, Control+Command+A archive, Shift+Command+U read/unread,
Shift+Command+J junk. No single-letter keys are listed (shortcuts page).

**Row.** Preview-line count is a setting; unread can be bold in column layout; conversations are
grouped (<https://support.apple.com/guide/mail/change-viewing-settings-cpmlprefview/mac>).

**Security states.** "Protect Mail Activity" downloads remote content privately in the background;
with "Block All Remote Content", a banner in the message offers the download. Signed shows a check
mark and encrypted a closed lock; the lock opens when a recipient has no certificate
(<https://support.apple.com/guide/mail/protect-email-privacy-mlhlp1205/mac>). Blocked senders and
mailing lists get banners, the latter with "Unsubscribe"
(<https://support.apple.com/guide/mail/reduce-junk-mail-mlhlp1065/mac>). Phishing, certificate and
offline presentation: not confirmed from an Apple page.

**Complaints.** Automatic inbox categories, on by default, confused users; guides to return to
"List View" followed (<https://www.heise.de/en/news/Redesign-of-Apple-Mail-Automatic-categories-cause-confusion-10336514.html>,
<https://www.macrumors.com/how-to/turn-off-apple-mail-categories/>).

## Outlook (new)

**Arrangement.** Reading pane right, bottom or off; off means the message fills the window or opens
only in a separate window
(<https://support.microsoft.com/en-us/outlook/use-and-configure-the-reading-pane-to-preview-messages-in-outlook>).

**Keyboard** (<https://support.microsoft.com/en-us/accessibility/outlook/keyboard-shortcuts-for-outlook>,
new Outlook tab). Ctrl+R reply, Ctrl+Shift+R reply all, Ctrl+F forward, Delete, Insert flag,
Ctrl+Q/U read/unread, Ctrl+Y folder pane, type-ahead on folder names, Shift+Enter open in a window,
? shows shortcuts. F6 and Shift+F6 reach the message list
(<https://support.microsoft.com/en-us/office/basic-tasks-using-a-screen-reader-with-email-in-outlook-3fe74ea4-b512-490f-bb42-95fdeb722b9e>).
The web version lets the user choose Outlook, Outlook.com, Gmail or Yahoo key sets.

**Row.** Density Roomy, Cozy, Compact; conversations optional
(<https://support.microsoft.com/en-us/outlook/change-the-look-of-your-mailbox-in-outlook-com-and-outlook-on-the-web>).

**Security states.** A "?" in the sender picture when authentication fails; a "via" tag when the
authenticated domain differs from the From address; hovering a sender shows the address
(<https://support.microsoft.com/en-us/outlook/mail/phishing-and-suspicious-behavior-in-outlook>).

**Complaints.** Enterprise migration was postponed to March 2027 with classic Outlook still
available (secondary source:
<https://windowsforum.com/news/new-outlook-enterprise-opt-out-starts-march-2027-after-delay.440508/>).

## Geary

**Arrangement.** Folder list, conversation list, conversation view as nested adaptive split views
(geary `ui/application-main-window.ui:163-180`). The composer is embedded in the conversation view
and can be detached to a window, Ctrl+D (`src/client/composer/composer-widget.vala:171`,
`application-main-window.vala:747-771`). Account editor and preferences are dialogs
(`ui/accounts_editor.ui:3`, `ui/components-preferences-dialog.ui:3`).

**Keyboard.** Gmail-like single keys are **off by default** (schema key `single-key-shortcuts`):
r, a, f, e archive, s star, # delete, ! junk, j/k, / find (`ui/single-key-shortcuts.css`). Alt+1-9
select inboxes; Ctrl+I shows remote images (`application-main-window.vala:75-96`).

**Row.** Participants, subject, optional preview, date, flag, message count; unread by style
(`ui/conversation-list-row.ui`, `conversation-list-row.vala:148`).

**Security states.** Info bars: "Working offline", "Login problem" with a "Login" button,
"Security problem" (`application-main-window.vala:426-450`). A dialog "Untrusted Connection" lists
the certificate faults in words and offers trust once or always
(`src/client/dialogs/certificate-warning-dialog.vala:40-86`). Remote images ask with "Don't ask me
again" (`application-main-window.vala:2495`). I found no signing or encryption strings.

## Evolution and GNOME

**Arrangement.** "Classic" (preview below, default) or "Vertical" (beside, with two-line rows);
the preview can be hidden
(<https://help.gnome.org/users/evolution/stable/mail-vertical-view.html.en>; evolution
`data/org.gnome.evolution.mail.gschema.xml.in`, key `layout`). Ctrl+1-5 switch mail, contacts,
calendars, tasks, memos.

**Keyboard** (<https://help.gnome.org/evolution/intro-keyboard-shortcuts.html>). F6 cycles panes;
Return or Ctrl+O opens a window; . and , next and previous unread; Space pages then crosses to the
next unread message and folder; Ctrl+R, Ctrl+L list, Ctrl+Shift+R; shortcuts are editable.

**Security states.** "Remote content download had been blocked for this message", allow per sender
or site (evolution `src/mail/e-mail-remote-content-popover.c`). Signatures have distinct worded
states: unsigned, valid, valid but sender and signer addresses differ, invalid, valid but sender
unverifiable, public key not in keyring; encryption likewise
(`src/em-format/e-mail-formatter-secure-button.c:37-64`).

**GNOME HIG.** F9 side pane, F10 menu, Ctrl+? shortcuts, Ctrl+, preferences
(<https://developer.gnome.org/hig/reference/keyboard.html>). That page names no pane-cycling key.

## Mailspring

Single panel, two panels, or list above conversation; double-click opens a window
(<https://www.getmailspring.com/docs/changing-the-layout-and-sort-order>). Shortcut sets for Gmail
(the default), Inbox, Outlook and Apple Mail; the docs warn that Delete may then mean archive
(<https://www.getmailspring.com/docs/learn-and-customize-keyboard-shortcuts>). Phishing hint: "This
message looks suspicious!" when Reply-To's registered domain differs from From's (mailspring
`app/internal_packages/phishing-detection/lib/main.tsx:74`). Offline: "<address> is offline".

## Fastmail and Gmail (web)

**Arrangement.** Fastmail: folders, list, reading pane whose place can be changed or disabled;
previews, avatars, hover actions optional
(<https://www.fastmail.com/help/articles/15986160914319/>); messages and replies can open in a
pop-out window (keyboard page below). Gmail: the reading pane is off until enabled, then right of
the inbox or below
(<https://support.google.com/mail/answer/9259769>); settings are a full page with tabs.

**Keyboard.** Fastmail
(<https://www.fastmail.com/help/articles/360058753534/>): j/k move focus only, o or Enter opens;
while reading, j/k open next and previous; r, a, f, y archive, d delete, ! spam, z undo, c compose,
g go to folder by typing, ? help; can be disabled. Gmail: single keys must be switched on in
settings (<https://support.google.com/mail/answer/6594>).

**Security states.** Fastmail: remote images shown, shown for contacts, or always asked, with a
banner (<https://www.fastmail.com/help/articles/1500000278102/>). Gmail: "?" by an unauthenticated
sender, with a note that this is not necessarily spam
(<https://support.google.com/mail/answer/180707>); an open red lock for mail without TLS
(<https://support.google.com/mail/answer/7039474>). Phishing banners: not confirmed.

**Complaints.** Gmail's 2013 pop-up composer was criticised as cramped, with recipients collapsed
into one line and little writing height (<https://news.ycombinator.com/item?id=5468837>).

## Patterns

### Common to nearly all: a user will expect them

| Convention | Seen in |
| --- | --- |
| Folder tree, list, message; list beside or above the message | all mail clients |
| User can move or hide the reading pane | all except Merkuro, Geary (as read) |
| Moving the list cursor shows the message | desktop clients (not Fastmail's j/k) |
| Enter or double-click opens a window or tab | KMail, TB, Evolution, Outlook, Mailspring |
| Composer is or can be a separate window | all where confirmed |
| Unread is bold or weighted; conversations optional | all read |
| Remote content blocked or privately fetched; bar above message | all that said |
| Security and account states are inline banners, not dialogs | TB, Geary, KMail, Apple |
| Ctrl/Cmd+R reply, Shift adds "all"; Delete trashes; Ctrl/Cmd+N new | TB, Evo, Outlook, Apple |
| F6 cycles panes | TB, Outlook, Evolution |

### Where they split

| Question | Choices |
| --- | --- |
| Single-key shortcuts | On: KMail, Merkuro, TB, Mailspring. Opt-in: Geary, Gmail. None: Apple |
| Which letters | A is reply all (KMail, Merkuro, Gmail) or archive (TB) |
| | F is forward (KMail, Gmail) or next message (TB) |
| Default layout | Below (KMail, Evolution classic) or beside (Merkuro, Geary) |
| Composer default | Window; inline (Geary); overlay or pop-out (web) |
| Row | User columns or themes (KMail, TB table) or fixed cards |
| Key sets | Fixed, editable, or selectable from other clients (Mailspring, Outlook web) |
| Settings | Window, dialog, tab or full page |

### Worth avoiding

| Pattern | Reason |
| --- | --- |
| Loading a folder on every arrow repeat | TB's freeze, bug 1883816; worse at a million |
| Ctrl+R meaning "mark read" | Reply in every other client here and in habit (Merkuro) |
| Redesign that changes density or layout on upgrade | TB 115 and Apple categories backlash |
| Rows with a line spent on one icon | TB 128 card feedback |
| Own colours over the system's | TB FAQ; users on themed desktops complain |
| Scam heuristic with only "off for all" | TB and KMail; false positives teach users to ignore |
| A cramped overlay composer as the only form | Gmail 2013 |
| Trust "always" for a bad certificate one click away | Geary's dialog |
| Selecting (and so marking read) on folder load | Merkuro `onCountChanged`; effect not verified |
| Very deep theme and option systems | KMail clutter complaints |

## Not confirmed

- Apple Mail: phishing, certificate, offline and sign-in failure presentation.
- Outlook (new): composer placement, tabs, row marks, certificate, encryption and offline states.
- Gmail and Fastmail: phishing banner wording; sign-in and offline states.
- Thunderbird: current certificate, sign-in failure and signature indicators; tree behaviour before
  the linked bug beyond what the bug says.
- Merkuro: the shared viewer's remote content, signature and phishing display.
- GNOME: any pane-cycling key in the HIG beyond the reference page read.

## What this means for the stage

1. **Layout.** Choices: beside only, or beside and below. I would design beside (three columns) as
   the default, collapsing by width as Merkuro does, and state "below" as a later option or not at
   all. Every established client offers it, so leaving it out is a decision to record; Kirigami's
   `PageRow` gives columns, not a vertical split.
2. **Folder selection by keyboard.** Arrows move the highlight, and the folder loads when the key
   rests (on release) or on Enter. I would pick load on release: it keeps the convention of
   immediate opening without Thunderbird's fault.
3. **Message opening.** Cursor movement shows the message, with the same rule for key repeat; Enter
   opens a window. Do not select a message on folder load, and mark read after a delay or on
   interaction, not on passing.
4. **Pane focus.** F6 and Shift+F6 between tree, list, message and any bar, plus Tab order. It is
   the one convention three major clients share, and none contradicts.
5. **Shortcuts.** Modified keys (Ctrl/Cmd+R, Shift for all, KStandardShortcut elsewhere) always.
   Single keys: on or opt-in. I would pick on, KDE's own set (R, A, F, M, N, P, +, -), since
   KMail and Merkuro do so, active only in the list and message, plus a single archive key decided
   by the stage; all editable, and switchable off (WCAG 2.1.4 asks for that; check with the
   accessibility researcher).
6. **Composer.** A separate window, which `pushDialogLayer` already gives on desktop. I would not
   do inline reply in 1.0. Note the register's known Escape connection on layers (Merkuro
   `MailComposer.qml:74`): the wireframe must say what Escape and close do with a draft.
7. **Row.** Fixed rows of two or three lines at a multiple of 16 px (register, float grid), one
   density choice at most. I would pick sender and date; subject and marks; optional preview line.
   Attachment and flag marks belong on an existing line. No theme editor.
8. **Security states.** Inline banner in the message's header for remote content, suspicion,
   signature and encryption, each with words and an icon; page-level banner for offline, sign-in and
   certificate, each with one action. Take Evolution's list of signature states as the checklist,
   and keep scam warnings dismissible per message or sender, never only globally.
9. **Settings and set-up.** Addons `ConfigurationView` for settings, as all four Kirigami
   applications read here do; account set-up as its own window, first run included.
