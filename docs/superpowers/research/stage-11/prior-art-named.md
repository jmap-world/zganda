# The three named clients: eM Client, Spark, Notion Calendar

All URLs read 2027-01-02. "K:" is `references/ref-docs/kde/`, "Qt:" is `references/ref-docs/qt/`,
"HIG:" is `references/ref-docs/kde/develop-kde-org/content/hig/`. Thunderbird and the KDE mail
apps are in `prior-art.md`; which Addons modules load on macOS and Windows is in
`hig-and-components.md` §3.1.

## 1. eM Client

Version 11, released 2026-10-07; 11.1 was in beta on 2026-12-17
(<https://www.emclient.com/blog/em-client-11-has-been-released-842>,
<https://www.emclient.com/release-history>). The online manual is for 10.x, so some of what
follows may have moved in 11.

### Window

- Left panel of accounts, favourite folders, account groups, local folders and unified "Inboxes";
  below it a switcher for Mail, Calendar, Contacts, Tasks, Attachments, Notes, Widgets and Chat;
  a menu and "New" button, a central search field and a toolbar on top; a right sidebar
  (<https://www.emclient.com/webdocumentation/en/10.3/emclient/Content/Getting%20Started/Main%20screen%20Interface.htm>).
- The user can: put the message below, to the right or nowhere; have the sidebar expanded,
  minimised or hidden (<https://www.emclient.com/webdocumentation/en/10.3/emclient/Content/Settings/Layout.htm>);
  customise the toolbar, the switcher, columns, favourites and folder colours (first link above).
- Version 11 adds a command palette (Ctrl+K, or Menu > Tools), pinning, a compact message header
  that shortens recipient lists, and a customisable toolbar on the message itself (release blog).

### Message list

- Columns include flag, read mark, from, subject, dates, size, tags, priority, encrypted (lock),
  signed (seal), snoozed, tracking pixel, attachment, 1 to 3 preview lines and avatar
  (same interface page).
- Two layouts, multi-line "compact" and single-line, chosen by the list's width against a pixel
  threshold the user sets
  (<https://www.emclient.com/webdocumentation/en/10.0/emclient/Content/Settings/Read.htm>).
- No named density presets found. Row, group header and folder row heights are set in pixels, with
  fonts, alternating colours and grid lines
  (<https://www.emclient.com/webdocumentation/en/10.0/emclient/Content/Settings/Lists.htm>,
  <https://www.emclient.com/blog/how-to-customize-your-em-client-application-602>).

### Right sidebar

Contact details (the history of mail and chat with the sender, their attachments), agenda (tasks,
events, birthdays, flagged mail, quick add), invitations, a one-day calendar with a line for now,
and chat threads. F10 toggles it; Ctrl+Shift+1 to 5 pick a section
(<https://www.emclient.com/webdocumentation/en/10.3/emclient/Content/Getting%20Started/Sidebar.htm>).

### Composer, account set-up, settings

- The composer is a separate window with its own toolbar and shortcut set. Settings cover draft
  autosave, whether Cc and Bcc show, the preselected account and spell check before sending
  (<https://www.emclient.com/webdocumentation/en/10.3/emclient/Content/Settings/Compose.htm>).
- First run (<https://www.emclient.com/wizard-11>): choose "Full experience" (recommended;
  conversations, categories and AI on), "Simple mode" (those off, remote content blocked) or
  "Custom setup" (theme, layout, conversations, categories, AI, privacy), or sign in to sync
  settings. Privacy is three presets: Convenience, Balanced (recommended), Maximum. Import is
  offered only if another mail program is found. The theme previews live and the page says nothing
  is permanent.
- Automatic account set-up asks for the address, then signs in (a password, or the provider's
  OAuth window with no password asked in eM Client). It finds settings from a provider list,
  then Autodiscover, then guesses, and picks IMAP or Exchange itself. Then: account and display
  name, optional PGP set-up with "Continue without encryption", which services to enable (mail,
  calendar, contacts, chat), how much to synchronise. Manual set-up is seven steps with a test
  step (green tick, red cross, "Fix")
  (<https://www.emclient.com/webdocumentation/en/10.0/emclient/Content/Accounts/Create%20New%20Account.htm>,
  <https://www.emclient.com/blog/how-do-i-create-or-add-a-new-email-account-in-em-client-606>).
- Settings are one window: sections down the left, a search field, Apply and Save, and export
  (<https://www.emclient.com/webdocumentation/en/10.3/emclient/Content/Settings/Settings.htm>).

### Keyboard

- Single keys are on by default: G go to folder, B and F previous and next, P and N previous and
  next unread, R read or unread, S snooze, T tag, Q quick action, C quick copy, M quick move,
  A archive. Also Ctrl+R reply, Ctrl+E search, F9 folders, F10 sidebar, Ctrl+1 to 8 sections
  (<https://www.emclient.com/webdocumentation/en/10.3/emclient/Content/Shortcuts.htm>).
- Every shortcut can be changed or cleared, one at a time or all reset, under Settings > General
  > Shortcuts
  (<https://www.emclient.com/webdocumentation/en/10.0/emclient/Content/Settings/Shortcuts.htm>).
  Quick Actions are user-made multi-step commands with their own key
  (<https://www.emclient.com/blog/streamline-your-work-with-the-em-client-quick-actions-740>).
  The list has no key for moving between panes.

### Remote content, signing, errors

- A bar under the header says content was not downloaded to preserve privacy and offers to
  download once or always for the sender. Policy: block (with exceptions for safe senders or
  contacts, or block trackers only), show unless tracking is found, or show all, labelled unsafe.
  A found tracking pixel gets its own bar and a list icon
  (<https://www.emclient.com/external-content>, <https://www.emclient.com/email-tracking>).
- The composer has lock and stamp buttons; a verified message says "This message was signed"
  under its header; a missing recipient key warns before sending
  (<https://www.emclient.com/email-encryption>,
  <https://www.emclient.com/blog/pgp--encrypt---sign-emails-in-a-few-clicks-302>).
- A failed connection shows a red triangle; Menu > Operations lists errors and a log, and an
  option can open it by itself
  (<https://www.emclient.com/10-common-em-client-issues-and-their-solutions>,
  <https://forum.emclient.com/t/red-triangel-connection-failed/95974>). A user reported in 2025
  that the window opened although told not to
  (<https://forum.emclient.com/t/operations-error-windows-still-popping-open-though-set-not-to/108849>).

### What "polished" means in practice

What people name, concretely:

- Theming and dark mode: "dark mode very well done", crisp uncluttered labels
  (<https://www.33rdsquare.com/em-client-vs-thunderbird-which-email-client-is-best-for-you/>); a
  theme editor, and onboarding that lets features be hidden
  (<https://windowsforum.com/news/em-client-review-a-modern-productivity-focused-email-desktop-client-with-ai.400593/>).
- Ease of finding things and changing appearance
  (<https://www.techradar.com/reviews/em-client>).
- "UI looks neat and clean"
  (<https://forum.emclient.com/t/em-client-is-now-my-default-email-client-again/38150>);
  G2 review titles "Modern, Intuitive Interface" and "great design and layout, somewhat slow to
  sync" (<https://www.g2.com/products/em-client/reviews>, 4.0 from 61).

What users fault: too few boundary lines and column icons, so "more cluttered" than Spark, and
themes that change only colours (<https://forum.emclient.com/t/theme-gallery-skilled-themers/120259>);
an icon on every folder and weak indentation
(<https://forum.emclient.com/t/thoughts-on-version-8-tree-nav/63603>); a removed menu bar
(<https://forum.emclient.com/t/why-mess-with-a-good-user-interface/45067>); slow start and
clumsiness (<https://forum.emclient.com/t/worst-email-programme-ive-ever-used/64712>).

No source said anything specific about its spacing, empty states or progress reporting. The
evidence for those is what the set-up pages show: recommended defaults, presets instead of long
option lists, live preview, a reversible first run, and a test step that offers a fix.

## 2. Spark

Readdle's help pages are at <https://sparkmailapp.com/help>; release notes reach 3.27.5. "Look"
means layout and interaction a client can adopt; "feature" needs behaviour of its own. Readdle
lists what needs its servers as teams, shared mail and comments, shared drafts, shared links,
delegation, templates and Send Later; its servers hold login tokens or passwords and notification
snippets
(<https://sparkmailapp.com/help/privacy-data/spark-email-privacy-everything-you-need-to-know>).

| Innovation | What it is | Kind | Spark's servers |
| --- | --- | --- | --- |
| Smart Inbox | Three inbox forms: date list; cards (People, Notifications, Newsletters, with Seen below); grouped list (Priority, Pinned, Notifications, Newsletters, Invitations, Assigned). Batch "Done" per group; a sender can be moved, and later mail follows [1] | Grouping is look; sorting mail into kinds is a feature | Not listed; where it sorts is not stated |
| Home screen | What arrived while away, after 15 minutes idle or at three set times; can be off; paid [2] | Feature, small | Not listed |
| Gatekeeper | Mail from a new sender waits for accept or block (sender or domain), before or inside the inbox; senders are not told; paid [3] | Feature (state, and a rule) | Not stated |
| Priority | Mark a sender or thread; shown on top, tinted orange [4] | Feature (a mark) and look | Not listed |
| Pins | Pinned mail has its own group or sidebar entry [4] | Feature (a flag) and look | Not listed |
| Group by sender or domain | All mail of one sender folds into one line; domain grouping paid [5] | Look, over a query | Not listed |
| Done | E archives; five-second Undo; done mail can be shown greyed; bulk by date group [6] | Look (a name and Undo for archive) | No |
| Set Aside | G moves mail to a small stack in a corner, away from the list [7] | Look and a feature | Not stated |
| Snooze | S; presets or typed time; a reply cancels it; provider sees a "Later" folder [8] | Feature | Needed to sync between devices |
| Send Later | Up to six months; sent while the app is closed [9] | Feature, needs an always-on sender | Yes |
| Follow-up reminder | Returns to the inbox if no reply by a chosen time [10] | Feature | No: "work locally" |
| Command Center | ⌘K or Ctrl+K: every action with its shortcut, on the hovered or open mail; also behind "…" buttons [11]; recent ones rise to the top [15] | Look and interaction | No |
| Shared inbox | Assign with deadline, private comments, co-written drafts [12] | Feature | Yes |
| One view at a time | A collapsed sidebar opened by `/`; split view, or the message replacing the list [13] | Look | No |
| Shortcut sets | Spark, Apple Mail, Gmail, Superhuman, own [14] | Feature, small | No |

1. <https://sparkmailapp.com/help/manage-your-inbox/customize-your-inbox>,
   <https://sparkmailapp.com/features/smart_inbox>
2. <https://sparkmailapp.com/help/general/home-screen>
3. <https://sparkmailapp.com/help/set-up-focus/accept-or-block-new-senders>,
   <https://sparkmailapp.com/features/gatekeeper>
4. <https://sparkmailapp.com/help/set-up-focus/pin-and-priority>
5. <https://sparkmailapp.com/help/manage-your-inbox/group-emails-by-sender>
6. <https://sparkmailapp.com/help/set-up-focus/mark-as-done>
7. <https://sparkmailapp.com/help/set-up-focus/set-aside-vs-pin-vs-snooze>
8. <https://sparkmailapp.com/help/tips-tricks/snooze-emails>
9. <https://sparkmailapp.com/help/sending-emails/schedule-an-email-to-send-later>
10. <https://sparkmailapp.com/help/sending-emails/set-follow-up-reminders>
11. <https://sparkmailapp.com/help/general/spark-command-center>
12. <https://sparkmailapp.com/teams/shared_inboxes>,
    <https://sparkmailapp.com/help/spark-for-teams/shared-inboxes>
13. <https://sparkmailapp.com/help/tips-tricks/new-expanded-sidebar>,
    <https://sparkmailapp.com/help/tips-tricks/how-to-enable-split-view-in-spark>
14. <https://sparkmailapp.com/help/tips-tricks/use-keyboard-shortcuts>
15. Houston Chronicle, link below.

I found no vendor page that presents a wide reading column as a feature of its own; the single
view at a time (note 13) is what they describe.

### Objections to the Spark 3 redesign

- At release (October 2022): no visible folder pane and no reading pane, no Reply among the hover
  actions (only behind "…"), a sidebar that could not stay open, calendar, templates, printing and
  dark mode missing, a subscription. A co-founder apologised and Spark 2 stayed available
  (<https://www.houstonchronicle.com/business/tech/article/Something-has-gone-horribly-wrong-with-the-new-17507364.php>).
- May 2023 open letter: "done" prompts that cannot be turned off, no composing in a new window,
  To, subject and body not visibly separated, formatting tools only on selection, wasted space, a
  phone-like "…" menu, a tiny Send button, Reply only at the foot of the message
  (<https://www.reddit.com/r/SparkMail/comments/13ukud8/open_letter_to_spark_regarding_the_design_of_v3/>).
- Also: bugs, slowness, the removed third column (the vendor answers that it has since returned)
  (<https://www.producthunt.com/products/spark/reviews>).

## 3. Notion Calendar (Cron)

- One grid; a calendar list on the left, hidden by a key, and a "context panel" on the right that
  edits what is selected and can be hidden
  (<https://www.notion.com/help/manage-your-calendars-and-events>,
  <https://www.notion.com/releases/2026-01-20>). With nothing selected the panel showed useful
  shortcuts and the next meeting
  (<https://www.cron.com/changelog/2021-03-08-context-panel-zero-state>).
- Command menu on ⌘K or Ctrl+K: actions and settings, go to date, search; commands that do not
  apply are hidden (<https://www.cron.com/changelog/2021-01-11-cron-menu>,
  <https://www.cron.com/changelog/2021-06-14-search>,
  <https://www.notion.com/help/notion-calendar-settings>). A design critique of the product's own
  first-run picture shows each command with its key
  (<https://www.timothyyang.dev/methods/design-critiques/notion-calendar>).
- Single keys: T today, J and K next and previous period, N next event, `.` go to date, `/`
  search, S share availability; two-key sequences such as E then Y to answer yes
  (<https://www.notion.com/help/guides/getting-started-with-notion-calendar>,
  <https://www.cron.com/changelog/2021-05-31-context-menu-chip-coloring-and-time-suggest>).
- Taught by: `?` opens a searchable list of all shortcuts
  (<https://www.notion.com/help/notion-calendar-keyboard-shortcuts>); tooltips name the key
  ("Show/hide Cron menu" with the backtick); right-click menus show some sequences; holding ⌘
  showed hints (all <https://www.cron.com/changelog>).
- Fields and focus: Esc leaves a field or control; Ctrl/⌘+Return and ⌘+comma work while a field
  has focus; suggestions are preselected and taken by Return or Tab; fixes for focus and for
  input methods recur (same changelog).
- Speed: a release cut a keystroke in the panel from up to 200 ms to 16 ms with thousands of
  contacts (<https://www.cron.com/changelog/2021-07-28-performance-and-reliability>); held
  navigation keys repeat smoothly; search answers as you type.
- Menu bar item: upcoming events, countdown, join, write to participants; system-wide keys to show
  it and to join, both changeable (<https://www.notion.com/help/notion-calendar-settings>,
  <https://www.cron.com/changelog/2021-04-19-settings>).

### The same model in mail

- Superhuman: ⌘K or Ctrl+K holds every action, shows each shortcut so it is learned, matches
  loosely with synonyms, ranks by a default score, manual order and recent use, boosts what fits
  the context and hides what cannot apply; the same key closes it and restores focus; in the
  editor the first press inserts a link
  (<https://blog.superhuman.com/how-to-build-a-remarkable-command-palette/>). Buttons show their
  key on hover; shortcuts cannot be changed
  (<https://help.superhuman.com/hc/en-us/articles/46005701270541-Keyboard-Shortcuts-in-Superhuman-Mail>).
- Open source: Velo (Tauri, Apache-2.0) has a palette on `/` or Ctrl+K, changeable shortcuts and a
  right, bottom or hidden reading pane (<https://github.com/avihaymenahem/velo>). Mailspring has
  changeable shortcut sets and chords; its documentation shows no palette
  (<https://www.getmailspring.com/docs/learn-and-customize-keyboard-shortcuts>). KDE's Merkuro
  Mail and Tokodon get a command bar from Addons' `StatefulWindow` (below); NeoChat has a room
  switcher.

Moves to mail directly: one palette for every action with its key shown; `?` for the key list;
keys in tooltips and menus; single keys that yield to text fields; Esc always steps out; hiding
what cannot apply; answering each keystroke within a frame; go-to by typing (a folder, as a date
there). Does not move directly: the grid's hidden chrome (mail needs Reply visible, as Spark's
users said), and a menu-bar item (a calendar has a "next thing", mail mostly a count).

## 4. What the KDE stack offers

### Command palette

| Component | Import and source | Needs | What it does |
| --- | --- | --- | --- |
| `SearchDialog` | `org.kde.kirigami`; K:`kirigami/src/dialogs/SearchDialog.qml` | Kirigami only | A modal dialog with a search field and list: arrows and Page keys, Enter emits `accepted`, empty text. Model, filtering, ranking and shortcut column are ours |
| Addons command bar | `org.kde.kirigamiaddons.statefulapp` (new name `actions`); K:`kirigami-addons/src/actions/private/KQuickCommandBarPage.qml` | Addons `delegates`, so KItemModels; `KConfig`; actions made in a C++ subclass of `AbstractKirigamiApplication` | `SearchDialog` with fuzzy match (`KFuzzyMatcher`), "Group: Action", the shortcut at the right, enabled actions only; Ctrl+Alt+I by default |
| `ActionsExplorer` | `org.kde.kirigami.actioncollection`, new library `kirigami-app-components` | KItemModels (QML and CMake), KConfig, KGuiAddons, KI18n | Actions declared in QML; substring match, alphabetical in sections, primary and second shortcut, visible and enabled only; "Find Action…" on Ctrl+Alt+I |
| `KCommandBar` | KConfigWidgets, Qt Widgets | — | Not for a QML window |

- The Addons bar reads a recent-use list and sets a sort role, but I found no `sort()` call and no
  caller of `actionTriggered` on its model (K:`kirigami-addons/src/actions/
  abstractkirigamiapplication.cpp:95-115`, `actionsmodel.cpp`). By reading, it lists in the order
  of registration and does not learn. Not run.
- `kirigami-app-components` 1.0.0 came out 2026-05-14, 1.1.1 on 2026-10-06
  (<https://download.kde.org/stable/kirigami-app-components/>). Its author means it to move into
  Frameworks, and calls Addons' `statefulapp` too tied to C++
  (<https://notmart.org/blog/2026/05/kirigami-app-components/>). It is not in
  `references/kde.toml`, not in the macOS platform build (`qml/org/kde/kirigami` has no
  `actioncollection`), and I found it nowhere in KDE's Flatpak SDK manifest, which does carry
  `kitemmodels` and `kirigami-addons` 1.16.2
  (<https://invent.kde.org/packaging/flatpak-kde-runtime/-/raw/qt6.12/org.kde.Sdk.json.in>). The
  source read here is its `master`
  (<https://invent.kde.org/libraries/kirigami-app-components>). So it is a new dependency on every
  platform.
- What KDE apps do: NeoChat's room switcher is a bare `SearchDialog` with its own model
  (<https://invent.kde.org/network/neochat/-/raw/master/src/app/qml/QuickSwitcher.qml>), and its
  `master` already takes actions from `kirigami.actioncollection`
  (`…/src/app/qml/Main.qml`). Tokodon (60f70c7, <https://invent.kde.org/network/tokodon>) and
  Merkuro (a9fbad1, <https://invent.kde.org/pim/merkuro>) use Addons' `StatefulWindow`.

### Shortcuts the user can change

- Addons `ShortcutsEditor`
  (K:`kirigami-addons/src/actions/private/ShortcutsEditor.qml`), shown directly or as
  `ShortcutsConfigurationModule` (`org.kde.kirigamiaddons.settings`): filter, record, alternates,
  reset, saved through KConfig. Imports KItemModels and FormCard.
- App-components has its own `ShortcutsEditor`, with sections and a check against the
  application's own shortcuts. Needs KItemModels.
- **Single letters:** `KKeySequenceRecorder.modifierlessAllowed` is false by default
  (K:`kguiaddons/src/recorder/kkeysequencerecorder.h`). Addons' editor never sets it, so a user
  could not record plain `A` there. App-components' editor has `allowModifierlessShortcuts`,
  false by default.
- Without either library: `Kirigami.Action.shortcut` or `QtQuick.Shortcut`, with the recorder in
  `org.kde.guiaddons` (in the platform build) and a page of our own.

### Showing the shortcut

- Menus: the desktop style's `MenuItem` prints `action.shortcut` in native form at the trailing
  edge (K:`qqc2-desktop-style/org.kde.desktop/MenuItem.qml`). Nothing to do.
- Toolbars: Kirigami's `ActionToolBar` appends it to the tooltip, "Archive (A)"; a button that
  shows its text and has no tooltip gets "Trigger this action with A"
  (K:`kirigami/src/controls/private/PrivateActionToolButton.qml:106-132`). On hover only, not on
  keyboard focus. A plain `ToolButton` of ours gets nothing unless we write the tooltip.

### Details panel on the trailing side

- `Kirigami.ContextDrawer` (`org.kde.kirigami`, K:`kirigami/src/controls/ContextDrawer.qml`) is a
  list of actions, not a panel for content, and disables itself when the global toolbar shows
  them.
- `Kirigami.OverlayDrawer` (K:`kirigami/src/controls/OverlayDrawer.qml`), trailing edge,
  `modal: false` when wide, takes any content; NeoChat's room panel is built so (its `Main.qml`).
- Or a further column in `pageStack` or `Controls.SplitView`. All three need Kirigami or Qt only.

### What the HIG says

- Command palettes: nothing. Density or compactness: nothing (searched all of HIG:).
- Single-key shortcuts: not named. HIG:`layout_and_nav.md` says "Set shortcuts using modifier and
  alphanumeric keys; never just a function key", written against function keys; read strictly it
  expects a modifier.
- HIG:`powerful_when_needed.md`: shortcuts are accelerators, never the only way; give or allow a
  shortcut for every action; `KStandardShortcut` for standard ones; no Meta.
- HIG:`simple_by_default.md`: do not hide what matters behind menus, hover, shortcuts or
  gestures.

### Single keys and text fields in Qt

An editable text item claims plain and Shift key presses before any shortcut sees them
(Qt:`qtdeclarative/src/quick/items/qquicktextinput.cpp` near line 1737,
`qquicktextcontrol.cpp:757`, `qtbase/src/gui/text/qinputcontrol.cpp:57`). So a single-letter
`Shortcut` does not fire while the user types, and still fires over a read-only reading pane. No
focus code of ours is needed. Not tested here, and not with an input method composing.

## 5. Ideas worth taking

"Supports" means a guideline or component helps; "silent" neither; "against" a guideline cuts
across it.

| Idea (from) | Kind | KDE | Pick |
| --- | --- | --- | --- |
| Palette with every action and its key (all three) | Look and interaction | HIG silent; `SearchDialog` supports | Take |
| `?` key list (Notion) | Look | Silent; editor components need KItemModels | Take |
| Keys in tooltips and menus (Notion, Superhuman) | Look | Supports | Take |
| Single keys on by default (eM, Notion, Spark) | Interaction | HIG leans against unless modified | Take, with menu and modified keys too; all changeable |
| Changeable shortcuts (eM, Spark) | Feature | Supports | Take |
| Two-key "go to" sequences (Notion) | Interaction | Silent | Leave until the single keys settle |
| Trailing details panel: sender, their mail, agenda (eM, Notion) | Look; the data is a feature | Supports | Take, closed by default |
| Width-driven one-line or multi-line rows (eM) | Look | Silent | Take |
| Row height settings in pixels (eM) | Feature | Against ("sensible defaults") | Leave; two densities at most |
| First run: recommended defaults, privacy in plain words, reversible (eM) | Look | Supports, but keeps wizards for the mandatory | Address then sign-in; no choice screens before mail |
| Connection test that says what to fix (eM) | Look | Supports | Take |
| Done with Undo (Spark) | Look | Undo supported | Take the Undo; call it Archive |
| Grouped inbox by kind (Spark) | Feature | Silent | Later; keep the date list as default |
| Group by sender (Spark) | Look over a query | Silent | Take as a view |
| Screen new senders (Spark) | Feature | Silent | Later, off by default |
| Pins and priority (Spark, eM) | Feature | Silent | One mark only, on a server-visible flag |
| Snooze, send later, reminders (Spark, eM) | Feature; send later needs the server | Silent | Plan as features; leave room in menus |
| Home screen (Spark) | Feature | Against (launch view is the first entry) | Leave |
| One view, hidden folders, hover-only actions (Spark) | Look | Against | Leave |
| Menu-bar or tray item (Notion) | Feature | Against (tray is a last resort) | Leave |
| Each action answers at once (Notion) | Quality | Supports | Take, as a measured budget |

## Not confirmed

- eM Client: how it shows an invalid, untrusted or mismatched signature; where 11 differs from
  the 10.x manual; how its palette ranks. Nothing was run.
- Spark: where categories and Gatekeeper are computed; whether its helpers run on the desktop
  without an account.
- Notion Calendar: how the command menu ranks; whether rows show shortcuts, beyond the one
  critique; whether single keys can be changed (its guide mentions changing shortcuts only for
  the menu-bar ones).
- KDE: that the Addons bar does not learn, and that single keys yield to text fields, are from
  source, not from a run; whether `kirigami-app-components` releases differ from its `master`;
  whether a Linux distribution's SDK elsewhere ships it.

## What this means for the stage

1. **Palette.** Open: `SearchDialog` with our model; Addons' bar; `kirigami-app-components`.
   Pick: principles that require a palette with shortcut, fuzzy match, recent use first and only
   what applies, built on `SearchDialog`. It needs no new library, and neither library bar ranks
   by use. Re-read app-components when the implementing stage starts; adopting it, or KItemModels,
   is the developer's decision.
2. **Palette key.** Open: Ctrl+K (all four products) or Ctrl+Alt+I (KDE's). Pick Ctrl+K, ⌘K on
   macOS, as NeoChat does for its switcher, with insert-link taking it inside the composer's body.
3. **Single keys.** Open: on or off by default. Pick on, never the only way, shown in menus and
   tooltips, listed on `?`, changeable. The shortcut page must allow modifierless keys. Record the
   HIG sentence as the point of tension.
4. **One action table.** Pick one declaration per action (name, icon, keys, enablement) that
   menu, toolbar, palette, key list and command line all read; the principles should require it
   whichever library is used.
5. **Details panel.** Pick an `OverlayDrawer` or column, closed by default, opening beside the
   message when the window is wide.
6. **Spark's features.** Pick: the principles cover look and interaction only, and name snooze,
   send later, reminders, screening and categories as later features that need their own stages.
7. **"Polished".** Open: what can be checked. Pick a checklist: every list has an empty,
   loading and error state; every error names a next step; recommended defaults with no required
   choices; one spacing and icon scale (`Kirigami.Units`); light, dark and high contrast looked
   at; each keystroke answered within one frame.
8. **Visible core actions.** Pick Reply, Archive and Delete always visible on the open message;
   the complaints against Spark are the evidence.
