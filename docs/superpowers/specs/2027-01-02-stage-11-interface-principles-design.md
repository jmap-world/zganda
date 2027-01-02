# Stage 11: Interface principles

**Status:** approved by the developer on 2027-01-02. Names of files and headings are provisional.

This document designs stage 11 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.11 there). The stage decides how zganda looks and behaves before a real window is built, in a
form the developer judges by looking. It writes documents and pictures only: the interface
principles, the wireframes, and the checklist a reviewing agent applies to every later stage's
interface. It adds no program code and no gate.

Three documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§13 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 20" below is rule 20 of its §4.
- [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), whose rows MD-09, MD-10, TR-19, LG-05 and LI-06
  name this stage.

The stage realises §13 of the architecture, "QML" (KDE's guidelines as the authority, Kirigami
used as KDE uses it, every word through `i18n`, text from mail shown plain), and the rows
"Accessibility" and "Languages and scripts" of its §17, as the bar; stage 12 owns their checks.
§7 lists the changes it proposes to them.

The research is in [`docs/superpowers/research/stage-11/`](../research/stage-11/), seven reports:

| Report | Holds |
| --- | --- |
| [`hig-and-components.md`](../research/stage-11/hig-and-components.md) | KDE's guidelines that bear on a mail client, where they are silent, and the Kirigami or Addons component for each part |
| [`prior-art.md`](../research/stage-11/prior-art.md) | KDE's applications and established mail clients: arrangement, keys, rows, security states |
| [`prior-art-named.md`](../research/stage-11/prior-art-named.md) | eM Client, Spark and Notion Calendar, and what the KDE stack offers for their ideas |
| [`outlook-accessibility.md`](../research/stage-11/outlook-accessibility.md) | What classic Outlook's accessibility is, and which of it Qt Quick can carry |
| [`accessibility-and-languages.md`](../research/stage-11/accessibility-and-languages.md) | The standard in force, what Qt Quick exposes, the tools that inspect it, and language and script |
| [`app-components.md`](../research/stage-11/app-components.md) | `kirigami-app-components`: standing, needs, fit, a build trial on Linux |
| [`wireframes.md`](../research/stage-11/wireframes.md) | Ways of making and keeping wireframes |

Two statements in them were corrected after they were written, and the corrections stand:
Addons' modules do import without KItemModels (a note at the head of §3.1 of the first report),
and KGuiAddons offers QML no key recorder (§7 of `app-components.md`).

## 1. Intent

Rules 19 to 21 say the interface follows current practice, is accessible in every stage and works
in every language and script. More than forty later stages build interface. If each worked out its
own layout, keys and wording, the program would not feel like one program, and a fault of
direction would be found in code, where it costs a rewrite, and not in a picture.

Stage 11 writes the principles once and draws the windows, so that a later stage opens one
document, designs against it, and is reviewed against its checklist.

The developer set the bar on 2027-01-02: the features and power of Thunderbird, the polish of eM
Client, the design ideas of Spark, the keyboard speed of Notion Calendar, and the accessibility of
classic Outlook on Windows as far as Qt Quick allows, all inside KDE's guidelines; powerful for
professional users, simple and pleasant for everyone else. KDE's guidelines have the same two
halves, "simple by default" and "powerful when needed", and the principles are organised on that
pair: a calm default window, with the power reached by keyboard, a command palette and settings,
not by more controls on screen.

## 2. Goals, non-goals and anti-goals

### Goals

- One document, `docs/INTERFACE-PRINCIPLES.md`, that the developer approves, in which every
  principle cites its source.
- Wireframes of the mail windows, the composer, account set-up and settings, which the developer
  approves by looking.
- A checklist with which an agent can fail a design: each item is a yes-or-no question with the
  way to check it.
- The decisions later stages depend on, made once: arrangement, keyboard model, components,
  the accessibility standard, and how security and privacy states are shown.

### Non-goals

- Any program code, QML, test or gate. Stage 12 builds the frame and the checks.
- Contacts, calendar and tasks: designed in their own stages, under these principles.
- The design of a feature the umbrella does not have. §5.8 leaves room for some and adds none.
- Imitating Breeze in the pictures. A wireframe shows arrangement, content and states.
- Testing with a screen reader (the umbrella's non-goal until after 1.0).

### Anti-goals

- A principle with no source, or one an agent cannot check.
- A document that reads as a log of this stage's decisions, or that repeats KDE's guidelines
  where a pointer serves.
- A picture that promises what Qt Quick cannot do.
- Another mail client's design reproduced in place of KDE's guidelines (the umbrella's
  anti-goal); prior art is evidence for a choice, not a template.
- A departure from the guidelines that the developer has not approved.

## 3. Decisions

Made by the developer on 2027-01-02 unless marked "proposed", which the developer judges in the
finished document.

| Topic | Decision |
| --- | --- |
| The bar | As §1 states it |
| Arrangement | Three columns: mailbox tree, message list, reading pane beside it. The View menu can put the reading pane below the list or hide it |
| Mailbox tree keys | Arrows move the cursor only; Enter or Space opens the mailbox, as stage 10 built it and as classic Outlook does. A click opens at once |
| Single-key shortcuts | Off until the user switches them on. Every action always has a menu entry, a shortcut with a modifier and a place in the command palette |
| Actions, palette, shortcut editor | KDE's `kirigami-app-components`, adopted (§6). Built at a version that carries the two palette fixes found missing in 1.1.1. Shortcuts live in its KConfig file, a stated exception to the store (§7) |
| KItemModels | Adopted (§6) |
| Departures from KDE's guidelines | Five, each entered in the register (§12): bold marks unread; no remove button on each message row; no alternating row colours in the message list; bare-letter shortcuts once switched on; F6 and Shift+F6, a bare function key, move between panes |
| Pane focus | F6 and Shift+F6 move between mailbox tree, message list, reading pane and any banner, with a second binding on macOS, where function keys need Fn |
| Text size | A control of our own scales the whole interface (View: Zoom In, Zoom Out, Reset), and the reading pane has its own zoom |
| Position for a screen reader | Spoken once when a mailbox opens or a search finishes, and on demand by a "Where am I" command. Not on every row |
| Sign of a secure connection | None. Only failures are shown |
| Later features | The design leaves room for them; none is added to the umbrella (§5.8) |
| Wireframes | Hand-written SVG, one file per picture, no new tool |
| Review | One look by the developer, at the end |
| Accessibility standard | Proposed: EN 301 549 V4.1.1 (2026-09), clause 11 with 11.5 to 11.7, 5.10 and 12.3, which applies WCAG 2.2 level AA to software; worded as "met as far as Qt Quick allows", with the gaps listed, never as a claim of conformance |
| A message in its own window | Proposed: Enter or a double click opens the message in a window of its own. No tabs |
| Composer, settings, account set-up | Proposed: each a window of its own, not modal |
| Menu bar | Proposed: a full menu bar on every platform, in the system's bar on macOS (a mail client has more than the fifteen entries the guidelines allow a hamburger menu) |
| Palette key | Proposed: Ctrl+K, and ⌘K on macOS, in every window, the composer included; inserting a link gets its own shortcut when stage 30 adds it |
| Single keys, once on | Proposed: Gmail's letters (R reply, A reply all, F forward, E archive, C compose, J and K next and previous, / search, ? the key list), the set the research found most widely known, each changeable |
| Marking read | Proposed: a message is marked read once it has been shown for a short time, which the user can set, down to at once and up to never; never by the cursor passing over it |
| Conversations | Proposed: a row is one message. With conversation view on (stage 34), a row stands for a conversation, shows its count, and expands in place; the reading pane then shows its messages one under another |
| Several rows selected | Proposed: the reading pane shows how many are selected and the actions that apply to all |
| Search and the unified inbox | Proposed: one search field in the toolbar, which searches the open mailbox first; "All Inboxes" is the first entry of the mailbox tree |
| Calendar, contacts, tasks | Proposed: a switcher of at most five destinations at the foot of the leading column, as KDE's guidelines give for up to five. Only its place is drawn; those windows are their stages' |
| When narrow | Proposed: the details panel leaves first, then the reading pane, after which Enter shows the message as a page over the list with a way back; last the tree, which a button and F6 still reach. The document states the smallest supported window, to meet the reflow criterion as it applies to software |
| Composer in the pictures | Proposed: drawn as plain text, as stage 28 builds it, with the place marked where stage 30's formatting controls go |
| Message row | Proposed: two or three lines (sender and date; subject and marks; an optional preview), at most two densities, heights measured and not assumed (§5.6) |
| Details panel | Proposed: a panel at the trailing side with the sender's details, closed by default |

## 4. Approaches considered

How the wireframes are made and kept
([`wireframes.md`](../research/stage-11/wireframes.md)).

| Approach | For | Against | Outcome |
| --- | --- | --- | --- |
| Hand-written SVG, one file per picture | No tool; GitHub shows it inline with picture diffs; an agent writes and changes it as text; a trial rendered Arabic and Japanese correctly | A mirrored picture is a second drawing; a moved column changes many coordinates | **Chosen** |
| Typst source with the SVG committed | Shared parts written once; real text layout; one source may give both directions | A new tool; two files per picture that can drift; mirroring untried | Not chosen |
| Box drawings in Markdown | Nothing to render | Cannot show right-to-left, CJK, spacing or states | Not chosen |
| A running QML prototype | The real style and focus order | It is code, which this stage writes none of | Out of scope |

Where actions, the command palette and the shortcut editor come from
([`app-components.md`](../research/stage-11/app-components.md)).

| Approach | For | Against | Outcome |
| --- | --- | --- | --- |
| `kirigami-app-components` | Actions declared in QML with no C++ of ours; records a bare letter today; ships in NeoChat, Koko and KeepSecret; headed for KDE Frameworks | Young, no stability promise; 1.1.1's palette has two faults fixed only on its main branch; shortcuts in KConfig; the first KDE library the Linux build makes itself; palette in declared order | **Chosen** |
| The library, with a palette of ours | Ranking by recent use from the start | 250 to 400 lines of ours beside the library's costs | Not chosen; open again if ranking is wanted |
| Kirigami's parts assembled by us | One place for settings; no new library | 600 to 1,000 lines with tests and a C++ bridge to KDE's key recorder, thrown away on a later move to the library | Not chosen |
| Kirigami Addons' application class | Ready-made; used by Merkuro and Tokodon | Actions in a C++ subclass; its editor records no bare letter | Not chosen |

How the developer reviews: three looks, one look at the end, or picture by picture. One look at
the end was chosen, for pace, accepting that a wrong main window means redrawing what builds on
it.

How the document is organised: one file with the principles, the component table, the keyboard
model and the checklist, and the pictures beside it, so that a stage opens one document. Splitting
the checklist into a file of its own was not chosen: a reviewer would read both.

## 5. What the stage delivers

### 5.1 `docs/INTERFACE-PRINCIPLES.md`

A living document: current design, stated briefly, rewritten in place by later stages, never a
record of how it was decided. Its sections:

1. **How to use it:** who reads it when, and how a later stage adds a window.
2. **Principles.** A table: the principle, what it asks of a design, its source. Sources are a
   heading of KDE's guidelines, a criterion of the accessibility standard, a row of the threat
   model, a rule of the umbrella, or, where the guidelines are silent, the wider practice followed
   with the research report that shows it.
3. **Windows, pages and panes** (§5.2 here).
4. **Keyboard** (§5.3).
5. **Components** (§5.4).
6. **Accessibility** (§5.5).
7. **Language and script** (§5.6).
8. **Security and privacy states** (§5.7).
9. **Words:** capitalisation, mood, the names of the standard actions ("Move to Trash", not
   "Delete", unless removal is permanent), window titles, and that every string goes through
   KDE's `i18n` with context.
10. **Finish:** what "polished" means as checks: every list has an empty, a loading and a failed
    state; every error names a next step; defaults need no choice from the user; spacing and
    sizes come from `Kirigami.Units` only; light, dark and high contrast are looked at; an action
    answers within one frame.
11. **Room for later features** (§5.8).
12. **Wireframes:** the list, each picture linked, and the conventions of §5.9.
13. **Checklist** (§5.10).

The document points to the register for departures and gaps and does not repeat them.

### 5.2 Windows, pages and panes

- The main window: a `Kirigami.ApplicationWindow` with a menu bar, one toolbar, the mailbox tree
  at the leading side, the message list, and the reading pane in one of three places (beside,
  below, hidden). Reply, Archive and Move to Trash stay visible for the open message; nothing
  needed daily is reachable only by hover, gesture or shortcut.
- How it adapts when narrow: the details panel goes first, then the reading pane, then the tree.
- A second window of the same kind; a message in its own window; the composer; account set-up,
  which is also the first run; settings. Which is modal: none.
- Minimum widths, which divider the user can move, and that a divider is moved by keyboard too.
  Neither `ColumnView` nor `SplitView` moves a divider by key: the document states the need and
  stage 12 settles the means.
- State that belongs to a window (arrangement, widths, what is open) and state that belongs to
  the program.

### 5.3 Keyboard

- Every function by keyboard alone, and no function only by keyboard.
- Focus regions and their order; F6 and Shift+F6; Tab within a region; where focus goes after a
  message is removed, a dialog closes or a pane is hidden.
- The mailbox tree and the message list: the keys stage 6 took from the WAI-ARIA patterns stay;
  in the tree Enter or Space opens; in the list moving the cursor shows the message, with the
  rule that a held key loads nothing until it rests, and that nothing is marked read in passing.
- One table of actions: each action's name, its standard shortcut from Qt's and KDE's sets, and
  its single key. Menus, the toolbar, the palette and the shortcut editor all read the one
  declaration of an action.
- Single keys: off by default, active only where no text is typed, each changeable, listed by a
  key, and each such action undoable (WCAG 2.1.4).
- The command palette: what it lists (every action that applies now, with its shortcut), that it
  acts on the window it was opened in, and what it does not yet do (rank by recent use).
- macOS: what differs (⌘ for Ctrl, the menu bar's own rules, no menu access keys).

### 5.4 Components

A table: each part of the interface, the Kirigami, Addons or `kirigami-app-components` component
that serves it, what the component gives by itself (keys, accessible name and role, mirroring),
what we add in QML, and where a component of our own is needed and why (rule 3). From the
research, ours are: the mailbox row and message row (exist), the reading pane's header and
attachment list, the recipient field, and the arrangement of panes. Forms use `Kirigami.forms`.
Kirigami's banner, a prompt dialog's subtitle, a placeholder message and a passive notification
read their text as markup, so they carry only our own words; a string from mail is shown beside
them in a plain label (MD-10). A notification of the system, which must name a sender and a
subject, carries them escaped, as the threat model decided for stage 32.

### 5.5 Accessibility

- The standard and level of §3, with the table of criteria that apply to desktop software and
  what each asks of a mail window.
- What "as accessible as classic Outlook" means here, as the six things the research names: every
  function by keyboard with F6 regions; one well-composed announcement for a row, status words
  first and the normal state unsaid, in an order the user can set (the setting is a later
  stage's, and orders the visible fields too); changes of state announced; a message window that
  is a simple reading surface, with Escape back to the row; a plain-text reading path; and help
  with writing an accessible message. Of the last, the composing stages owe that a message sent
  as HTML keeps alternative text and lets the user set it; a checker like Outlook's is a
  candidate feature (§5.8), since no stage of the umbrella holds one.
- Where am I: the announcement on opening and the command (§3).
- What Qt Quick cannot expose at the pinned version, pointing to the register; and what is
  honoured of the system's settings (colour scheme, contrast, reduced motion) and how, with our
  own text-size control where the system's does not arrive.
- The checks every window passes, in three layers: in the gate, a walk of the window's own
  accessibility tree for role and name, with checks of focus order, clipped text and target size;
  once a stage on the Linux desktop, a pass over AT-SPI for states and actions; by hand at a
  stage's end, the walk on macOS. Stage 12 builds them; the tools are its SPEC's to propose.
- Colour is never the only cue; contrast against both colour schemes; motion can be reduced.

### 5.6 Language and script

- Mirroring: what reverses in a right-to-left window and what does not, with the usual mistakes.
- A string the program did not write is isolated from the text around it (MD-09), in labels,
  accessible names and window titles, by one function.
- Room for text half as long again; no fixed width for a label; elision with the full text
  reachable.
- Row heights come from the measured height of text in Latin, CJK, Thai and emoji, never from the
  primary font alone, and stay a multiple of 16 px (the register's float-grid entry).
- Input methods: composing text is never cut off, and a single key never fires while one
  composes.
- Fonts: the system's first; what is bundled and when it is used.
- The three locales every window is run under from stage 12: a pseudo-locale that lengthens and
  brackets every string, a right-to-left one and a CJK one.

### 5.7 Security and privacy states

From the threat model, each state with where it is shown, its words, its icon and its one action:

- In the message's header: remote content blocked; a sender that fails the confusable checks
  (MD-08); and, left as named places for stages 59 and 60, signature and encryption states.
- On the account, as a banner in the main window: offline; sign-in failed; a TLS or certificate
  failure with its typed code and the certificate chain to view (TR-19). No exception can be
  granted from it (the threat model's decision).
- No sign of a secure connection (§3).
- Every error carries a code and plain words, never internal detail (LG-05).
- A warning is dismissed for the one message it is on, and is never switched off only for all
  mail. Whether a choice may be remembered for a sender is stage 25's, since the message chooses
  the name it would be keyed on (the threat model's M2); the pictures show one action and leave
  that place unfilled.

### 5.8 Room for later features

The developer's bar names ideas that are features the umbrella does not have. The document lists
them as candidates and the wireframes show where each would sit, so that adding one later redraws
nothing: an inbox grouped by kind; screening of new senders; snooze; send later; follow-up
reminders; pins or priority senders; tabs for messages; a choice of shortcut sets; a check of a message's
accessibility before it is sent. Each is a
later decision of the developer's and needs its own stage or a change to one.

### 5.9 The wireframes

In `docs/wireframes/`, one SVG each, linked from the document:

| # | Picture |
| --- | --- |
| 1 | Main window, reading pane beside |
| 2 | The same, mirrored for right-to-left |
| 3 | Main window, reading pane below |
| 4 | Main window with the reading pane hidden, and a message in its own window |
| 5 | Main window when narrow |
| 6 | Main window at 200% text size |
| 7 | Focus regions and their order, drawn on the main window |
| 8 | The command palette |
| 9 | The message row: unread, flagged, attachment, conversation, selected, focused, in both densities |
| 10 | The reading pane's header with its banners and attachments |
| 11 | Account states: offline, sign-in failed, certificate failure with the chain |
| 12 | Panes that are empty, loading or failed; several rows selected; a confirmation; Undo after an action |
| 13 | The composer |
| 14 | The composer, mirrored |
| 15 | Account set-up: address, confirmation of a host outside the domain typed, result |
| 16 | Settings: general, accounts and shortcuts pages |
| 17 | A settings page, mirrored |

Each picture has a short table of notes beside it in the document, for what a picture cannot
show: the component behind each part, the spoken name of every control that shows no text, and
which strings come from mail. A later stage's SPEC draws its pictures with the same notes, and the
checklist is applied to the picture and its notes together.

Conventions: a fixed canvas and a white background; greys and one accent; real strings, some of
them Arabic and Japanese; `font-family="sans-serif"`; one element per line, grouped by pane; no
text that overflows its box; the licence header as a comment. Each picture is rendered and looked
at by its writer before it is committed, with `rsvg-convert` already on the host; nothing in the
repository depends on that program.

### 5.10 The checklist

A list of yes-or-no questions in groups (arrangement, keyboard, components, accessibility,
language, security states, words, finish), each with its source and how a reviewer checks it from
a SPEC's pictures or from the built window. A reviewing agent applies it at the SPEC and at the
close of every stage with interface work, as the skill `opening-and-closing-stages` already asks.
It is short enough to apply in one pass: the aim is about forty questions.

### 5.11 Other documents

- `docs/REGISTER.md`: the five departures; the gaps the research found and the developer accepts
  at the final look (§12); the entry on Addons' delegates rewritten to what is now known.
- `docs/STANDARDS.md`: the accessibility standards and how far each is met (§8).
- `docs/THREAT-MODEL.md`: its rows naming this stage, and the question of a secure sign, as that
  document's own rule for a closing stage says.
- `docs/DEPENDENCIES.md`: KItemModels and `kirigami-app-components`, with what their first user,
  stage 12, owes.
- `AGENTS.md`: the document under "Where things are", and a rule file in `.claude/rules/` that
  points to it when a QML file is opened.

## 6. Survey, and what is adopted or written

### Adopted, by the developer's approval of each

- **KItemModels** (KDE Frameworks). It needs only Qt, ships with every Frameworks release, and is
  in KDE's Flatpak SDK already; `zganda-platform` adds it to the macOS and Windows variants. It
  has no download registry, so no figures exist. Addons' shortcut editor and tree parts, and
  `kirigami-app-components`, need it.
- **`kirigami-app-components`.** Five releases since 2026-05-14, the latest 1.1.1 of 2026-10-06;
  written by Kirigami's maintainer, who asked on 2026-08-28 to move it into Frameworks; used in
  the released NeoChat, Koko and KeepSecret; packaged by Arch, Fedora, Alpine, NixOS and others,
  not by Debian or Ubuntu; 0 stars and 6 forks on KDE's GitLab; no download figures exist. It
  built and passed its tests inside the SDK on Linux arm64. Its claim for platforms not in the
  gate: upstream lists macOS and Windows as supported, and `zganda-platform` builds it for them;
  neither has been seen working.

Stage 12 is the first user of both and owes what `docs/DEPENDENCIES.md` will list: the Linux
build step and its pin, the same version and patches on every platform, the import under
`qmllint` and the QML compiler, and a look at the palette and editor with keyboard alone.

### Written here, and why no existing thing serves

- The document and the checklist: KDE's guidelines are the authority and are pointed to, but they
  say nothing of three panes, a composer, a message row, security indicators, macOS, or an
  accessibility level ([`hig-and-components.md`](../research/stage-11/hig-and-components.md), §2).
- The wireframes: KDE publishes no current wireframe kit.

### Not adopted

- Typst, and every other drawing tool surveyed (§4).
- A tool to render SVG in the repository: the pictures are viewed by GitHub or a browser.
- Kirigami Addons' application class and its shortcut editor (§4).
- A checker for contrast or clipped text: none exists for Qt Quick; stage 12's own tests check
  both.

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed here (rule 4). A change that rests on a decided row of §3 is made in place when this SPEC
is approved; one that rests on a proposed row (the accessibility standard's version, in the
architecture's §17, the umbrella's rule 20 and its §11), or that points to the document (the
third item below), is made when the developer approves the document at the final look. The writer draws and writes on the proposed rows as they stand; that
is what the final look judges.

`ARCHITECTURE.md`, kept brief:

- §13, QML: the KDE stack gains `kirigami-app-components` and KItemModels; an action is declared
  once in QML through the library; the library keeps changed shortcuts in its KConfig file, the
  one setting outside the store. §21 gains the decision.
- §17, Accessibility: "Whether a row's description says its position is stage 11's to decide"
  becomes the decision of §3.
- §13, QML: "The stage that designs the main window finds the rest" becomes a pointer to
  `docs/INTERFACE-PRINCIPLES.md`.
- §17, Accessibility: the standard and level are named.

The umbrella, kept brief:

- §6.12 names the document and the two libraries.
- Rule 20 and §11: "stage 11 confirms the versions" becomes the versions of §3.

## 8. Standards

| Standard | How it is met |
| --- | --- |
| KDE Human Interface Guidelines, as held in `references/ref-docs/kde/develop-kde-org/` | The authority; each principle cites its heading; five departures registered |
| EN 301 549 V4.1.1 (2026-09), clause 11 and the clauses §3 names; WCAG 2.2, level A and AA; W3C's note on applying WCAG to software that is not web | The target. The document lists each criterion that applies and what it asks; stage 12 onward shows it. Stated as met as far as Qt Quick allows |
| WAI-ARIA Authoring Practices, the listbox and tree view patterns | Already followed for keys (stage 6); kept |
| UAX #9, and UTS #39 §3.3 | Isolation of strings from mail (MD-09); the tests are stages 12 and 20's |
| Unicode CLDR's plural rules and locale formats | Through KDE's `i18n`, never rules of our own |

EN 301 549 V3.2.1 is still the edition cited in the EU's Official Journal; V4.1.1 contains it for
our purposes. The standards are web documents and are cited by address with the date read, as
`docs/STANDARDS.md` already does for the Authoring Practices.

## 9. Interface

The whole stage is interface design: §5.2 to §5.9, with the pictures of §5.9. The accessibility
and language evidence it gives is the document's tables of §5.5 and §5.6 and the mirrored and
enlarged pictures; evidence from a running window begins at stage 12.

## 10. Threats

None added. The stage designs how existing rows are shown: MD-09 and MD-10 (§5.6, §5.4), TR-19 and
LG-05 (§5.7), LI-06 (nothing in a picture asks QML to open a link or a file), and it answers the
threat model's open question of a secure sign (§3). One fact from the research becomes a checklist
item under MD-10: Kirigami's banner, prompt dialog, placeholder message and notifications
interpret markup.

## 11. Rule conflicts foreseen, for the developer

- Rule 3 against rule 20's "no machinery of our own": the announcement on opening and the "Where
  am I" command stand in for a toolkit gap. Decided by the developer (§3); they use Qt's own
  announcement call.
- P6 (one place for a fact) against rule 3 (adopt a library): shortcuts in KConfig. Decided (§3,
  §7).
- Rule 20's "no machinery of its own" against the text-size control of our own. Decided (§3):
  the system's setting does not arrive on two platforms.
- §13 of the architecture, "QML performs no I/O", against a library that writes its KConfig file
  from the GUI thread. Decided with the adoption (§7).
- Rule 15, every capability reachable from the command line: changing a shortcut is not, since
  the command line has no shortcuts and does not read that file. Stated as inherently visual.
- The guidelines' "never just a function key" against F6. Decided (§3), a registered departure.
- None with rule 2: the stage adds no code and no lint.

## 12. Register

Departures, approved: bold marks unread (guideline: bold marks the selected item); no remove
control on a message row (guideline: visible on each item); no alternating row colours in the
message list; bare-letter shortcuts once switched on (guideline: a modifier and a key); F6 and Shift+F6 between
panes (guideline: never just a function key).

Gaps the research found, put to the developer at the final look before any is entered: Qt Quick
text exposes no text attributes, so a spelling error or a heading does not reach a screen reader;
a list's selection cannot be queried by assistive technology; nothing in Kirigami reads Qt's
reduced-motion preference on macOS; the Windows text-size setting does not reach Qt; Qt's
announcements reach AT-SPI only for a registered client; menu access keys are off on macOS. Each
was read from source and not run; an entry says so.

Rewritten: the entry on Addons' delegates, whose claim that a missing dependency fails the import
is contradicted by `zganda-platform`'s smoke test.

No shim file is added.

## 13. Platforms

The document says what differs on macOS: the system menu bar and its rules for Quit, Settings and
About, ⌘ for Ctrl, no menu access keys, F6's second binding. On Windows, which is not in the gate,
the same design would hold with the menu bar in the window, access keys on, F6 as written, our
own text-size control in place of the system's setting, which Qt does not read, and the system's
contrast themes through Qt; none of it has been run, and stage 62 shows it.
`docs/PLATFORMS.md` changes at stage 12, when `kirigami-app-components` is first built: on Linux by
our own step inside the SDK, on macOS and Windows from `zganda-platform`.

## 14. Evidence that closes the stage

| Closes when (§6.11) | Shown by |
| --- | --- |
| The developer approves the document and the wireframes | The developer's answer at the final look, recorded in the PLAN's closing log |
| Every principle cites its source | A reviewing agent reads every row of the principles, the component table and the checklist and reports any with no source or a source that does not say what the row claims |
| The checklist is specific enough for an agent to fail a design with it | A trial: a reviewing agent, given only the document, is handed three pictures each with planted faults (a state shown by colour alone, a mail string inside a banner, an action reachable only by a single key, an icon button with no name, a layout that does not mirror) and stage 10's window, and must name each planted fault by the checklist item it breaks. The planted pictures carry their notes (§5.9), so a fault of naming or of a string's source can be planted there. A fault it misses means the checklist is rewritten and the trial run again on that item. Stage 10's window has no planted fault and no pass mark: what the checklist finds in it is recorded for stage 12 |

No gate is added, so no planted violation of a gate. No budget is measured. `just ci` passes on
the host once, for the documents' own checks (formatting, links, licences).

## 15. Slow tests

None: the stage adds no test. What the fast and slow groups will hold for the interface is stage
12's.

## 16. Test servers

None: nothing here speaks to a server.

## 17. What the stage needs from the developer

- Approval of this SPEC, which carries the changes of §7.
- At the final look: approval of the document and the wireframes, the proposed rows of §3, and
  the gaps of §12.

## 18. Left to the PLAN

- The order of writing and drawing, and which parts are written by which agent.
- The exact wording of each principle and checklist item, and the final count of pictures.
- The planted faults of the trial.
- Which passages of the research the document cites, and any fact to confirm by a second read.
