# Stage 11: Interface principles — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Write `docs/INTERFACE-PRINCIPLES.md` and seventeen wireframes, enter what they decide
in the project's records, show that every row has a true source and that the checklist can fail
a design, and close on the developer's one look.

**Architecture:** The text comes first, in three parts, so that every picture is drawn against
a written rule. The pictures follow in five groups on one geometry and one set of conventions,
each group reviewed with the document's own checklist, which is the checklist's first use. Then
the evidence: a check of every source, and a trial in which a reviewer holding only the document
must find planted faults. The developer looks once, at the end; the changes that rest on
proposed rows are made after that look.

**Tech Stack:** Markdown and hand-written SVG. `xmllint` and `rsvg-convert`, already on the
host, let a writer look at a picture; nothing in the repository depends on them. No code, test,
gate, tool or dependency is added.

**Spec:** `docs/superpowers/specs/2027-01-02-stage-11-interface-principles-design.md` ("SPEC §n"
below). Read with it: `ARCHITECTURE.md` §13 and §17; `docs/REGISTER.md`; `docs/THREAT-MODEL.md`
§7.4 and §8; the seven reports of `docs/superpowers/research/stage-11/`.

## How to work this plan

- **Branch.** `stage-11-interface-principles`, from `main` at `fccbcd3`. The research is commit
  `3432382`, the SPEC `8964d7f`. What the last run of every test found is fixed on a branch of
  its own, `fix-all-tests`, which lands on `main` by itself; Task 14 brings this branch onto
  `main`.
- **Commits.** One per task unless a task says otherwise: `docs: imperative subject` under 75
  characters, a body saying why, signed with `git commit -S`, files staged by name, ending with
  exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

- **Subagents.** Medium effort, the model named in every launch, never Haiku or Fable. Writing
  and drawing need judgement: Tasks 3 to 9 are written on Opus. Tasks 2, 10, 11 and the planting
  of Task 13 are mechanical: `gatherer` or `implementer` (Sonnet). Every review, and Tasks 12 and
  13's trial, is the `reviewer` (Opus). Say in every dispatch: plain shell syntax only, no
  `${(f)…}` and no `( … ) &`; zsh does not split an unquoted variable; quote a glob.
- **Questions** go to the developer through the question tool, one per call, with context and
  each option's pros and cons.
- **Stops.** A task stops and reports when: a fact of Task 2 contradicts a decided row of SPEC
  §3; a sixth departure from KDE's guidelines seems needed; a toolkit gap is found that SPEC
  §12 does not list (rule 20: the developer first, never registered unasked); a picture cannot
  show a decided row without a component no table row covers.
- **Current practice (rule 8).** KDE's guidelines are read from
  `references/ref-docs/kde/develop-kde-org/content/hig/`, Qt and Kirigami from
  `references/ref-docs/` (skills `searching-kde-docs`, `searching-qt-docs`), never from memory. A
  read of the web carries no name, address or detail of this project or its developer.
- **Checks a task runs.** A change of documents runs no test. Each task runs what its steps
  name: `mise exec -- just reuse` when it adds a file; for the document, the link and wording
  checks of Task 3, Step 6; for a picture, the three commands of Task 6, Step 3. The gate runs
  once, in Task 14.
- **Proposed rows.** The writer writes and draws every "proposed" row of SPEC §3 as it stands.
  This plan adds proposals of its own, each marked "proposed by this plan"; the developer judges
  all of them at the final look (Task 14).

## Global Constraints

- No program code, QML, test, gate, tool or dependency (SPEC §2).
- `docs/INTERFACE-PRINCIPLES.md` states the current design, briefly, and is never a record of
  how it was decided: no date, no "decided", no mention of this stage, no developer or agent.
  It may name the later stage that builds or owes a thing. It points to the register for
  departures and gaps and to KDE's guidelines for their text, and repeats neither.
- Every row of the principles, the components table, the criteria table and the checklist names
  its source: a heading of KDE's guidelines (file and heading, as written), a criterion of WCAG
  2.2 by number, a clause of EN 301 549 V4.1.1, a row of the threat model, a rule of the
  umbrella, a section of `ARCHITECTURE.md`, or, where the guidelines are silent, a section of a
  research report.
- The accessibility claim is worded "met as far as Qt Quick allows", with the gaps listed, never
  as conformance (SPEC §3).
- The five approved departures are the only ones (SPEC §12).
- No string from mail or typed by the user sits inside a banner, a prompt dialog's subtitle, a
  placeholder message or a passive notification, in the text or in any picture (MD-10).
- No picture shows what Qt Quick cannot do at the pinned version (`docs/REGISTER.md`): no
  position in a set, no tree level, no table, no text attribute reaches a screen reader.
- Headings of the document carry no number and are cited by name. Lines wrap at 100 columns.
- Say "amd64" and "host". Code comments and pull request text never name stages or agents; the
  comment at the head of an SVG is a code comment.

## Review Focus

The five faults most likely to reach a later stage through these documents. Each is pinned to
the task that checks it.

1. **A picture promises what no component gives.** Every part of every picture has a row in
   its notes naming a component of the components table (Tasks 6 to 10, Step 4).
2. **A mirrored picture mirrors wrongly:** a Latin string, a number, a clock or a media control
   reversed, or a chevron, a progress direction or a trailing mark left as it was (Task 10,
   Step 3).
3. **A checklist question cannot be answered from a picture and its notes** (Task 5, Step 4;
   Task 13).
4. **A source does not say what its row claims** (Task 12).
5. **Our own pictures break our own rules:** a state shown by the accent colour alone, a sender's
   name inside a banner, text that leaves its box at twice the size (the review of Tasks 6 to 10
   applies the whole checklist).

---

### Task 1: Commit this plan

**Files:**
- Create: `docs/superpowers/plans/2027-01-02-stage-11-interface-principles.md` (this file)

- [x] **Step 1:** `git add` the file by name and commit it as `docs: plan the interface
  principles`, signed, with the two trailers.

---

### Task 2: Facts read a second time

The research was read once, some of it from memory of the web and none of it run. The document
states these facts, so each is read again at its source (SPEC §18).

**Files:**
- Create: `docs/superpowers/research/stage-11/second-read.md`

**Interfaces:**
- Produces: one table row per fact: the claim, then "confirmed", "contradicted" or "not
  confirmed", then the file and line or the address and the date read. Tasks 3 to 5 cite it.

- [x] **Step 1: Read each fact at its source** and fill the table.

| # | Claim | Read in |
| --- | --- | --- |
| 1 | `InlineMessage`, `PromptDialog.subtitle`, `PlaceholderMessage` and a passive notification read their text as markup, and none has a property to change that | Kirigami at the pinned version; the files `hig-and-components.md` §3.2 names |
| 2 | Neither `ColumnView` nor `SplitView` moves a divider by key | `columnview.cpp`, `ColumnViewSeparator.qml`, `qquicksplitview.cpp` |
| 3 | `Accessible.announce` exists in QML, its politeness values, and what the macOS, Windows and AT-SPI bridges do with it | `outlook-accessibility.md` §5, "Toolkit evidence", and the files it names |
| 4 | The six gaps of SPEC §12, each with its file and line | `accessibility-and-languages.md` B4; `outlook-accessibility.md` §5 |
| 5 | The settings window of Kirigami Addons (`ConfigurationView`) and of `kirigami-app-components` (`org.kde.kirigami.settings`): the window each opens on a desktop, whether it is modal, and what each needs | Addons' `settings` module; the library at the commit below |
| 6 | `kirigami-app-components` at the commit `zganda-platform` pins (`f5fc86e` of its main branch, which carries the palette fixes): the QML modules and the type names of an action, the collection, the palette and the shortcut editor | `app-components.md` §3; upstream at that commit, read only |
| 7 | `Kirigami.forms`: the module and its types | Kirigami at the pinned version |
| 8 | `Kirigami.NavigationTabBar` can stand at the foot of a column | Its source and the guidelines' "Navigation" |
| 9 | What Qt's `StandardKey` binds on KDE, macOS and Windows for New, Close, Quit, Preferences, Find, FindNext, FindPrevious, Undo, Redo, Cut, Copy, Paste, SelectAll, Print, ZoomIn, ZoomOut, Refresh, Delete, HelpContents, FullScreen, NextChild, PreviousChild, Back, Forward | `qplatformtheme.cpp` |
| 10 | `KStandardShortcut`'s list with each default | KConfig's `kstandardshortcut.cpp` |
| 11 | What KMail, Thunderbird, Apple Mail and classic Outlook bind, with a modifier, to: new message, reply, reply all, forward, archive, move to trash, mark read and unread, flag, next and previous message, next unread, search mail, find in a message, send, move to a mailbox, get mail | `prior-art.md`; `outlook-accessibility.md` §1; each client's published key list |
| 12 | Gmail's single keys for the nine actions of SPEC §3 | Google's help page |
| 13 | What macOS itself does with ⌃Tab, ⌃F6, F6, ⌘K and ⌘, | Apple's page of keyboard shortcuts |
| 14 | EN 301 549 V4.1.1: its date; clauses 11, 11.5 to 11.7, 5.10 and 12.3; the restated wording and figures of 11.1.4.4 and 11.1.4.10. The date of W3C's note on applying WCAG 2.2 to software | ETSI's document; W3C |
| 15 | Whether a `Shortcut` on a bare letter fires while a text input has focus, and while an input method composes | `prior-art-named.md` §4, "Single keys and text fields in Qt"; `qquickshortcut.cpp`, `qshortcutmap.cpp` |
| 16 | Every heading of every page of KDE's guidelines, as written | `grep -n '^#'` over `references/ref-docs/kde/develop-kde-org/content/hig/` |
| 17 | Which Breeze icon names exist for: new message, reply, reply all, forward, archive, move to trash, delete, mark unread, flag, attachment, search, offline, warning, error, certificate, remote content hidden, settings, and the `-rtl` forms of those with a direction | The icon theme of the fetched platform (`build/platform/`) |

- [x] **Step 2: Report a contradiction** to the controller before committing: the fact, the row
  of SPEC §3 it touches, and what the source says.
- [x] **Step 3: Commit** as `docs: read the interface facts a second time`.

---

### Task 3: The document, part one: principles, windows, keyboard, words

**Files:**
- Create: `docs/INTERFACE-PRINCIPLES.md`

**Interfaces:**
- Consumes: `second-read.md` rows 2, 9 to 13, 15, 16.
- Produces: the headings "How to use it", "Principles", "Windows, pages and panes",
  "Keyboard" and "Words", in that order; the principle identifiers `P-01` to `P-25`; the action
  table, whose action names every picture and the checklist use.

- [x] **Step 1: Write "How to use it"** in at most fifteen lines: a stage with interface work
  designs against this document, draws its windows with the same conventions and notes, and is
  reviewed with the checklist at its SPEC and at its close; KDE's guidelines stay the authority
  and the register holds departures and gaps; a stage that changes the design rewrites the
  passage in place.

- [x] **Step 2: Write "Principles"** as one table with the columns Principle, What it asks of a
  design, Source, under four sub-headings. The set below is fixed; the wording is the writer's,
  one sentence a cell. Open each cited heading in the guidelines and copy its name as written
  (`second-read.md` row 16); where the heading does not say it, change the source, not the
  claim, and tell the controller.

| Id | Principle | Source |
| --- | --- | --- |
| | **Simple by default** | |
| P-01 | The window shows mail and few controls; power is in the menu bar, the palette and settings | `simple_by_default.md`, "Show the most important UI elements" |
| P-02 | Nothing needed daily is reached only by hover, gesture, context menu or shortcut; Reply, Archive and Move to Trash are visible for the open message | Same heading; `prior-art-named.md` §2, "Objections to the Spark 3 redesign" |
| P-03 | Defaults need no choice; set-up asks only what cannot be found out | `simple_by_default.md`, "Be welcoming…" and "Use sensible defaults" |
| P-04 | Removal goes to Trash and can be undone; only permanent deletion is confirmed | `simple_by_default.md`, "Maximize safety"; WCAG 3.3.4 |
| P-05 | The change itself is shown, not a message of success; a failure is never silent and says what the user can do | `status_changes.md`, opening and "Errors and failures" |
| P-06 | Components, colours, sizes and durations are Kirigami's; a component of our own is the exception | `simple_by_default.md`, "Be consistent"; rule 3 |
| P-07 | A window comes back as it was left | `simple_by_default.md`, "Remember history" |
| | **Powerful when needed** | |
| P-08 | An action is declared once; the menu bar, toolbar, context menu, palette and shortcut editor show that one action | `ARCHITECTURE.md` §13; `powerful_when_needed.md`, "Accelerators for experts" |
| P-09 | Every function by keyboard, and none by keyboard only | WCAG 2.1.1; "Accelerators for experts" |
| P-10 | Every action has a shortcut or can be given one; standard keys are the platform's | "Accelerators for experts" |
| P-11 | Single keys are off until switched on, work only where no text is typed, and can each be changed | WCAG 2.1.4; `docs/REGISTER.md` |
| P-12 | The menu bar holds every action; an action that does not apply is disabled, not hidden | `layout_and_nav.md`, "Menus" |
| P-13 | A setting exists only for a valid other way of working; nothing is called "Advanced" | `powerful_when_needed.md`, "Customization increases reach" and "User-driven extensibility" |
| | **For everyone** | |
| P-14 | Every control has a name, a role and a state that assistive technology reads, as far as Qt Quick allows; a gap is registered, never worked round | Rule 20; WCAG 4.1.2 |
| P-15 | No state is shown by colour alone, and contrast holds in every colour scheme | WCAG 1.4.1, 1.4.3, 1.4.11; `status_changes.md`, "Color" |
| P-16 | The system's colour scheme, contrast and motion settings are followed; text size has a control of our own | EN 301 549 11.7; WCAG 1.4.4 |
| P-17 | A change of state is announced without moving focus | WCAG 4.1.3 |
| P-18 | Focus is always drawn, moves only when the user moves it, and returns where it was | WCAG 2.4.7, 2.4.3, 3.2.1 |
| P-19 | Every layout mirrors; text has room to grow by half; heights come from measured text | Rule 21; `layout_and_nav.md`, "Right-to-left languages"; `text_and_labels.md`, "Translation" |
| P-20 | Every word is in QML through `i18n` with context; the core gives codes | Rule 9; `ARCHITECTURE.md` §13 |
| | **Safe with mail nobody vouches for** | |
| P-21 | A string the program did not write is shown plain and isolated from the text around it | MD-10, MD-09 |
| P-22 | A security or privacy state has a fixed place, words, an icon and one action; only failure is shown, never a sign of safety | TR-19, LG-05; `prior-art.md`, "Patterns" |
| P-23 | A warning is dismissed for the message it is on, never switched off only for all mail | `prior-art.md`, "Worth avoiding" |
| P-24 | QML opens no link and no file; a click is an intent the core decides | LI-06; `ARCHITECTURE.md` §13 |
| P-25 | An action answers within one frame and never waits for the network; work past one second shows progress | P8 of `ARCHITECTURE.md`; `simple_by_default.md`, "Optimize launch time…" |

- [x] **Step 3: Write "Windows, pages and panes"** from SPEC §5.2 and the rows of SPEC §3 on
  arrangement, windows, the menu bar, search, the switcher, the details panel and the narrow
  form. State, proposed by this plan:
  - widths in grid units, so that they grow with text: mailbox tree 15 (10 to 25), message list
    22 (at least 16), reading pane at least 24, details panel 16. The reading pane leaves below
    50, the tree below 26; the details panel is a column only from 66 and a drawer below it;
  - the smallest supported window: the figure of EN 301 549 11.1.4.10 as `second-read.md` row
    14 gives it, at the default text size, with the toolbar's actions folding into its overflow
    menu;
  - the two dividers the user moves (tree and list, list and reading pane), by pointer and by
    keyboard, the means being stage 12's (`second-read.md` row 2);
  - a window's state (arrangement, widths, open mailbox, selected message, details panel) and
    the program's (accounts, text size, density, single keys, shortcuts), all kept through the
    shell objects and the store but the shortcuts (`ARCHITECTURE.md` §13); Kirigami's
    `WindowStateSaver` writes KConfig and is not used;
  - macOS: the system's menu bar with its own places for Quit, Settings and About, and that a
    menu entry of ours never begins with a word Qt moves into the application menu
    (`hig-and-components.md` §3.2, "Menu bar"); Windows in one sentence, as SPEC §13 has it,
    said as not yet run.

- [x] **Step 4: Write "Keyboard"** from SPEC §5.3.
  - Regions, in F6 order: the account banner when one shows, the mailbox tree, the message
    list, the reading pane (header, attachments, body by Tab), the details panel when open. The
    toolbar and the search field are in the Tab order before the first region. Proposed by this
    plan for macOS's second binding: ⌃Tab and ⌃⇧Tab, unless `second-read.md` row 13 shows the
    system takes them.
  - Where focus goes: after a message is removed, to the row that takes its place, or the one
    before when it was last; after a dialog or a window closes, to what opened it; after a pane
    is hidden, to the message list; Escape in a message's own window closes it.
  - The list: moving the cursor shows the message once the key rests; a message is marked read
    after it has been shown for two seconds (proposed by this plan as the default of the
    setting SPEC §3 names).
  - The action table, grouped by menu (File, Edit, View, Go, Message, Settings, Help; on macOS
    also the application menu and Window): the action's name, its shortcut on Linux and
    Windows, on macOS, and its single key. It holds at least: New Message, New Window, Close,
    Quit; Undo, Redo, Cut, Copy, Paste, Select All, Find in Message, Search Mail; the three
    places of the reading pane, Zoom In, Zoom Out, Reset Zoom, the message's own zoom, Show
    Details Panel, density; Next and Previous Message, Next Unread, Go to Mailbox…, Next Pane,
    Previous Pane, Where Am I; Reply, Reply All, Forward, Archive, Move to Trash, Delete
    Permanently…, Move to…, Mark as Read, Mark as Unread, Flag, Open in New Window, Show Remote
    Content; Configure Keyboard Shortcuts…, the program's settings, Single-Key Shortcuts;
    Keyboard Shortcuts (the key list), Find Action… (the palette), About. No action of a
    feature the umbrella does not have.
  - The rule by which a shortcut with a modifier is chosen, in this order, written into the
    document with the table: Qt's `StandardKey`; `KStandardShortcut`; the key on which at least
    two of KMail, Thunderbird, Apple Mail and classic Outlook agree (`second-read.md` row 11);
    Apple Mail's. No default takes a key that rows 9, 10 or 13 give to something else on any
    platform. An action with no key by this rule has none and can be given one. The palette is
    Ctrl+K and ⌘K; single keys are Gmail's nine (row 12).
  - Single keys, the palette and macOS as SPEC §5.3 has them; what row 15 found of text inputs
    and input methods.

- [x] **Step 5: Write "Words"** from SPEC §5.1, item 9, each rule citing its heading of
  `text_and_labels.md`: capitalisation, mood, length, ellipses, acronyms (TLS, JMAP, IMAP and
  OAuth in account set-up), placeholders, window titles ("mailbox — account", and the subject
  for a message's window, each isolated), and the fixed names: "Move to Trash" and the
  `trash-empty` icon unless removal is permanent, then "Delete Permanently…" and `edit-delete`.

- [x] **Step 6: Check.** Each prints nothing:

  ```sh
  grep -o '](\([^)#]*\)' docs/INTERFACE-PRINCIPLES.md | cut -c3- | grep -v '^http' | sort -u \
    | while read -r p; do test -e "docs/$p" || echo "missing: $p"; done
  grep -n -i 'stage 11\|decided\|the developer' docs/INTERFACE-PRINCIPLES.md
  awk 'length > 100 && !/^\|/ { print FILENAME ": " FNR }' docs/INTERFACE-PRINCIPLES.md
  ```

- [x] **Step 7: Commit** as `docs: state the interface's principles, windows and keys`.

---

### Task 4: The document, part two: components, accessibility, language, states, finish

**Files:**
- Modify: `docs/INTERFACE-PRINCIPLES.md`

**Interfaces:**
- Consumes: `second-read.md` rows 1, 3 to 8, 14, 17; the headings and action names of Task 3.
- Produces: the headings "Components", "Accessibility", "Language and script" and "Security
  and privacy states", placed after "Keyboard", and "Finish" and "Room for later features",
  placed after "Words". The security states' words are what the pictures show.

- [x] **Step 1: Write "Components"** (SPEC §5.4) as one table: Part, Component, What it gives,
  What we add, Source. One row for each of: window frame; menu bar; toolbar; an action; command
  palette; shortcut editor; mailbox tree and its row; message list and its row; a pane that is
  empty, loading or failed; search field; reading pane's header; attachment list; plain-text
  body; HTML body; banner; passive notification; confirmation; file dialog; details panel;
  switcher; composer window; recipient field; a form; account set-up; settings window; About;
  window state. Components of our own are only those SPEC §5.4 names, each with why nothing
  serves. The settings window takes whichever of the two of `second-read.md` row 5 opens a
  window that is not modal, the library's before Addons'; if neither does, a window of ours
  with `Kirigami.forms` pages, said with the reason. The system's notification is a row that
  says stage 32 proposes its library. Under the table, the markup rule of row 1 and how a
  string from mail is shown beside such a component.

- [x] **Step 2: Write "Accessibility"** (SPEC §5.5): the standard and level as SPEC §3 words
  them; the table of the fifty criteria that apply, from `accessibility-and-languages.md` A2,
  with a third column naming the part of this document or the checklist item that answers each
  (a criterion nothing here touches says "nothing in a mail window"); what EN 301 549 asks
  beyond WCAG (11.5 to 11.7, 5.10, 12.3); the six-point bar and what cannot be matched, by
  pointer to the register; the row's announcement (status words first, the normal state
  unsaid, then sender, subject, date, and the count of a conversation above one); Where am I;
  the system's settings and our text-size control; the three layers of checks, which stage 12
  builds.

- [x] **Step 3: Write "Language and script"** (SPEC §5.6), with a list of what reverses and a
  list of what never does (`layout_and_nav.md`, "Right-to-left languages";
  `icons/localization/index.md`; `accessibility-and-languages.md` C6 to C9).

- [x] **Step 4: Write "Security and privacy states"** (SPEC §5.7) as one table: State, Where,
  Words, Icon, The one action, Source. The words below are the start; finish them by the rules
  of "Words". An icon is a name `second-read.md` row 17 found.

| State | Where | Words | Action |
| --- | --- | --- | --- |
| Remote content blocked | Message header, banner | "Remote images are not shown." | Show Images |
| Sender fails the confusable checks (MD-08) | Message header, banner; the address in its revealing form in a plain label beside it | "This address may imitate another." | Details |
| Signature, encryption | Message header | Two named places, empty until stages 59 and 60 | — |
| Offline | Main window, account banner | "Offline. Changes are sent when the connection returns." | Try Again |
| Sign-in failed | Main window, account banner; the account in a plain label beside it | "Sign-in failed." with the code | Sign In… |
| Certificate or TLS failure (TR-19) | Main window, account banner | "The server's certificate could not be verified." with the code | View Certificate… |

  Below it: no sign of a secure connection; no exception is granted from a TLS failure; an
  error carries a code and plain words (LG-05); a warning's dismissal (P-23), with the choice
  for a sender left to stage 25.

- [x] **Step 5: Write "Finish"** (SPEC §5.1, item 10) and **"Room for later features"** (SPEC
  §5.8: the nine candidates, each with the place it would take in a picture).

- [x] **Step 6: Run the three checks** of Task 3, Step 6, and **commit** as `docs: state
  components, accessibility, scripts and security states`.

---

### Task 5: The checklist and the wireframes' conventions

**Files:**
- Modify: `docs/INTERFACE-PRINCIPLES.md`

**Interfaces:**
- Consumes: every heading and identifier of Tasks 3 and 4.
- Produces: the headings "Wireframes" and "Checklist", last in the document. The checklist's
  identifiers are what reviews, the trial and later stages cite. The conventions bind Tasks 6
  to 10 and 13.

- [x] **Step 1: Write "Wireframes":** the list of the seventeen pictures of SPEC §5.9, each to
  be linked by its task, and the conventions:
  - one file a picture in `docs/wireframes/`, named `NN-what.svg`; the head of
    `docs/superpowers/research/stage-11/sample-main-window.svg` as its comment (CC-BY-4.0, the
    copyright line), with one line saying what the picture shows;
  - a window is `viewBox="0 0 1280 800"`; a sheet of parts is 1280 wide and a multiple of 16
    high. Root attributes `font-family="sans-serif" font-size="13" fill="#232629"`; a white
    background; no `<style>`, script, image, embedded font or outside reference;
  - colours: text `#232629`, lesser text `#7f8c8d`, lines `#c4c7c9` and `#e3e5e7`, bars
    `#eff0f1`, side panes `#f7f7f7`, the accent `#3daee9` with its highlight `#d6ecf8`, an
    action in text `#2980b9`, a warning `#fdf3d8` edged `#f6c443`, a failure `#fbe3e4` edged
    `#da4453`. A tint never stands alone: words and an icon go with it;
  - the main window's geometry: menu bar to y 29, toolbar to 74, mailbox tree to x 280,
    message list to 680, reading pane beyond; a row is 64 high with three lines, 48 with two;
  - an icon is a 16 by 16 outlined square, its Breeze name in the notes; focus is a 2 px accent
    outline, selection the highlight, unread bold with a filled dot;
  - every part is a `<g>` with an `id`; one element a line; at least 8 px after every text; a
    long string cut by hand with "…";
  - real strings, the sample's people and mailboxes in every picture, with Arabic and Japanese
    among them; a mirrored picture has its interface in Arabic;
  - each picture's notes, a table under its link: Part (the `id`), Component, Spoken name where
    no text shows, Strings from mail or the user, Keys.

- [x] **Step 2: Write "Checklist"** as tables by group: Id, Question, Source, Checked from. A
  question is answered yes or no; "no" fails the design. "Checked from" is "picture and notes",
  or "built window" where a picture cannot show it. The set below is fixed; two may be merged,
  no subject dropped. Each source is a principle's identifier and what that principle cites.

| Id | Question | From |
| --- | --- | --- |
| A1 | Does the window use the arrangement of "Windows, pages and panes", or say what other kind of window it is? | Picture |
| A2 | Is every new window not modal, and a dialog used only for a decision needed now? | Picture |
| A3 | Is the narrow form drawn or stated, and does what leaves follow the order given? | Picture |
| A4 | Are the window's main actions visible without hover, menu or shortcut? | Picture |
| A5 | Does each list and pane show its empty, loading and failed state? | Picture |
| K1 | Is every action in the picture a row of the action table, with a menu entry and a place in the palette? | Notes |
| K2 | Do the notes give the keys for every function? | Notes |
| K3 | Is no function reached only by a single key, a gesture, hover or dragging? | Notes |
| K4 | Are the focus regions named, in reading order, and reached by F6? | Notes |
| K5 | Do the notes say where focus goes after each removal, close and hide? | Notes |
| K6 | Does no shortcut take a key the action table gives to another action, and is no bare key outside the single-key set? | Notes |
| K7 | Does moving focus alone change only what "Keyboard" allows? | Notes |
| C1 | Do the notes name, for every part, a component of the components table? | Notes |
| C2 | Is each component of our own a row of that table, with why nothing serves? | Notes |
| C3 | Does no string from mail or from the user enter a banner, a prompt's subtitle, a placeholder message or a passive notification? | Notes |
| C4 | Is every icon a theme icon by name, with none bundled? | Notes |
| X1 | Does every control that shows no text have a spoken name in the notes? | Notes |
| X2 | Does each spoken name hold the visible label, its distinctive part first? | Notes |
| X3 | Is every state (unread, flagged, selected, focused, failed) shown by something besides colour? | Picture |
| X4 | Is a row's announcement composed as "Accessibility" says, with no position in it? | Notes |
| X5 | Is every change of state listed with its announcement, and does none move focus? | Notes |
| X6 | At twice the text size, is no text cut or overlapping and nothing lost? | Picture at 200%, or built window |
| X7 | Is every pointer target at least 24 by 24? | Picture |
| X8 | Is every time limit one the user can lengthen or switch off? | Notes |
| X9 | Does the design rest on nothing the register lists as a gap? | Notes |
| X10 | Has every window and dialog a title that says what it is? | Picture |
| L1 | Is the window drawn mirrored, or its mirroring stated part by part, with nothing reversed that must not be? | Picture |
| L2 | Is every string the program did not write isolated, in labels, spoken names and titles? | Notes |
| L3 | Has every label room for text half as long again, no fixed width, and its full text reachable when cut? | Picture |
| L4 | Do row heights come from measured text and stay a multiple of 16 px? | Notes |
| L5 | Is every string a whole phrase with context, its plural through `i18n`, none built by joining? | Notes |
| S1 | Is each security or privacy state in its place of "Security and privacy states", with words, an icon and one action? | Picture |
| S2 | Is no sign of a secure connection or of safety shown? | Picture |
| S3 | Does every error give its code, plain words and a next step, and no internal detail? | Picture |
| S4 | Is a warning dismissed only for the message it is on? | Notes |
| S5 | Does nothing ask QML to open a link or a file, and no TLS failure offer an exception? | Notes |
| W1 | Does capitalisation follow "Words"? | Picture |
| W2 | Do the standard actions carry their fixed names, and ellipses only where more input is always needed? | Picture |
| W3 | Has the same function the same name and icon in every window? | Picture |
| F1 | Is there Undo for every removal, and no message of success? | Picture |
| F2 | Do the notes name no fixed size or spacing outside `Kirigami.Units`? | Notes |
| F3 | Does each action answer at once without the network, with progress past one second? | Notes, then built window |
| F4 | Was the window looked at in the light, dark and high-contrast schemes? | Built window |
| F5 | Is every departure from KDE's guidelines one the register holds? | Picture |

- [x] **Step 3: Say how it is applied:** by a reviewing agent at a stage's SPEC and at its
  close, in one pass, each "no" reported with the identifier and the part.
- [x] **Step 4: Try every question** on `sample-main-window.svg`, which has no notes: a
  question that cannot be answered even with notes is reworded. The sample's known faults are
  found by it ("Delete" for a move to Trash; "you" in a label).
- [x] **Step 5: Run the three checks** of Task 3, Step 6, and **commit** as `docs: add the
  interface checklist and the wireframes' conventions`.

---

### Task 6: Pictures 1 and 7: the main window, and its focus regions

**Files:**
- Create: `docs/wireframes/01-main-beside.svg`, `docs/wireframes/07-focus-regions.svg`
- Modify: `docs/INTERFACE-PRINCIPLES.md` ("Wireframes": the two links and notes)

**Interfaces:**
- Consumes: the conventions and the action names of the document.
- Produces: picture 1, whose geometry and strings Tasks 7, 8 and 10 copy.

- [x] **Step 1: Draw picture 1** from the sample, changed to the design: the menu bar File,
  Edit, View, Go, Message, Settings, Help; the toolbar with New Message, a search field
  ("Search mail"), Reply, Reply All, Forward, Archive, Move to Trash, Move to…, and at the
  trailing end the details panel's button; "All Inboxes" first in the tree; the switcher at
  the tree's foot with Mail current and the three others marked as their stages'; an unread row
  bold with its dot, a flagged row, a row with an attachment mark; the reading pane with its
  header, the remote-content banner in the document's words, an attachment, a plain body. No
  "you" in a label.
- [x] **Step 2: Draw picture 7:** picture 1 in lesser contrast, each region outlined and
  numbered in F6 order, the Tab stops inside the reading pane marked, with a legend.
- [x] **Step 3: Look at each.** Both commands succeed; then open the PNG and look for text
  that leaves its box, overlaps or is missing:

  ```sh
  xmllint --noout docs/wireframes/01-main-beside.svg
  mkdir -p target/wireframes
  rsvg-convert -o target/wireframes/01-main-beside.png docs/wireframes/01-main-beside.svg
  ```

- [x] **Step 4: Write the notes** of each under its link: every `id`, its component from the
  components table, the spoken name of every icon button, which strings come from mail, the
  keys.
- [x] **Step 5:** `mise exec -- just reuse`, then **commit** as `docs: draw the main window and
  its focus regions`.

The task's review applies every checklist question that a picture answers, and reports each
"no" by identifier. So do the reviews of Tasks 7 to 10.

---

### Task 7: Pictures 3 to 6: the other arrangements

**Files:**
- Create: `docs/wireframes/03-main-below.svg`,
  `docs/wireframes/04-main-hidden-and-message-window.svg`, `docs/wireframes/05-main-narrow.svg`,
  `docs/wireframes/06-main-large-text.svg`
- Modify: `docs/INTERFACE-PRINCIPLES.md` (links and notes)

- [x] **Step 1: Draw picture 3:** the list above the reading pane, the tree beside both.
- [x] **Step 2: Draw picture 4:** the tree and a wide list, and in front a message's own
  window with its title, its toolbar, the header and the body; the notes say Enter opens it and
  Escape closes it to its row.
- [x] **Step 3: Draw picture 5:** three frames 400 wide on one canvas: the list alone with the
  button that shows the tree; the message as a page over the list with its way back; the tree
  shown over the list.
- [x] **Step 4: Draw picture 6:** picture 1's window at twice the text size on the same canvas.
  By the widths of "Windows, pages and panes" the reading pane has left; the tree and the list
  remain, rows twice as high, nothing cut.
- [x] **Step 5:** Look at each (Task 6, Step 3), write the notes, `mise exec -- just reuse`,
  **commit** as `docs: draw the main window's other arrangements`.

---

### Task 8: Pictures 8 to 12: the palette, rows, header and states

**Files:**
- Create: `docs/wireframes/08-command-palette.svg`, `docs/wireframes/09-message-row.svg`,
  `docs/wireframes/10-reading-pane-header.svg`, `docs/wireframes/11-account-states.svg`,
  `docs/wireframes/12-pane-states.svg`
- Modify: `docs/INTERFACE-PRINCIPLES.md` (links and notes)

- [x] **Step 1: Draw picture 8:** the palette over picture 1: its field, the actions that
  apply now in declared order, each with its shortcut, one row current. No ranking by use.
- [x] **Step 2: Draw picture 9,** a sheet: a read row, unread, flagged, with an attachment, a
  conversation closed with its count and open with its messages, selected, focused and not
  selected, selected and focused, a right-to-left sender, a subject cut with "…"; then the same
  in the two-line density.
- [x] **Step 3: Draw picture 10,** a sheet: the header (subject, sender's name and address,
  recipients, date); the two banners of the message; the two named places for stages 59 and
  60; the attachment list. The notes mark every string from mail.
- [x] **Step 4: Draw picture 11:** the top of the main window three times, with the offline,
  the sign-in and the certificate banner, and the window that shows the certificate chain with
  the failure's code. No way to continue past the failure.
- [x] **Step 5: Draw picture 12,** a sheet: a list that is empty, loading, and failed with its
  code and next step; the reading pane with three rows selected; the confirmation of Delete
  Permanently…, in our words only; the passive notification with Undo after a move to Trash.
- [x] **Step 6:** Look at each, write the notes, `mise exec -- just reuse`, **commit** as
  `docs: draw the palette, the rows, the header and the states`.

---

### Task 9: Pictures 13, 15 and 16: composer, account set-up, settings

**Files:**
- Create: `docs/wireframes/13-composer.svg`, `docs/wireframes/15-account-setup.svg`,
  `docs/wireframes/16-settings.svg`
- Modify: `docs/INTERFACE-PRINCIPLES.md` (links and notes)

- [x] **Step 1: Draw picture 13:** a window with its menu bar and toolbar (Send, Attach…,
  Discard), From, To as recipient chips with one being typed, the control that shows Cc and
  Bcc, Subject, a plain-text body, the attachment list, and a marked place for stage 30's
  formatting controls. The notes say what closing and Escape do with a draft.
- [x] **Step 2: Draw picture 15,** three frames: the address alone with Continue; the
  confirmation when the settings are served by a host outside the domain typed, the host's
  name in a plain label and not in the banner; the result, and the failure with its code and
  next step.
- [x] **Step 3: Draw picture 16,** the settings window with its list of pages and three pages:
  General (text size, density, the delay before a message is marked read, single keys),
  Accounts, and Shortcuts, which is the library's editor.
- [x] **Step 4:** Look at each, write the notes, `mise exec -- just reuse`, **commit** as
  `docs: draw the composer, account set-up and settings`.

---

### Task 10: Pictures 2, 14 and 17: the mirrored windows

**Files:**
- Create: `docs/wireframes/02-main-beside-rtl.svg`, `docs/wireframes/14-composer-rtl.svg`,
  `docs/wireframes/17-settings-rtl.svg`
- Modify: `docs/INTERFACE-PRINCIPLES.md` (links and notes)

- [x] **Step 1: Mirror pictures 1, 13 and the General page of 16:** every x becomes 1280 less
  itself, `text-anchor` start and end change places, the interface's strings are Arabic. The
  notes give each Arabic string with its English.
- [x] **Step 2: Restore what never mirrors,** from "Language and script": Latin and Japanese
  strings keep their own direction inside the mirrored row; numbers, times and sizes keep
  theirs; a clock and a media control are not reversed.
- [x] **Step 3: Check the reverse:** every chevron, every mark at a row's end, the unread dot,
  the tree's indent, the toolbar's order and the dividers have changed sides.
- [x] **Step 4:** Look at each, write the notes, `mise exec -- just reuse`, **commit** as
  `docs: draw the mirrored windows`.

---

### Task 11: The records that rest on decided rows

**Files:**
- Modify: `docs/REGISTER.md`, `docs/DEPENDENCIES.md`, `docs/THREAT-MODEL.md`, `AGENTS.md`,
  `.claude/rules/qml.md`

- [x] **Step 1: `docs/REGISTER.md`, departures.** Five rows, each: the guideline with its
  heading as written, what we do, why, the report.

| Guideline | What we do | Report |
| --- | --- | --- |
| Bold text marks the selected or used item (`displaying_content.md`, "Lists and grids") | Bold marks an unread message, with a dot that is not weight; the highlight marks selection | `hig-and-components.md` §1; `prior-art.md`, "Patterns" |
| A remove control is visible on each item (same heading) | A message row has none: Move to Trash is in the toolbar, the menus, the context menu and on a key, with Undo | The same |
| Alternating row colours where items have content at the trailing side (same heading) | None in the message list | `hig-and-components.md` §1 |
| A shortcut is a modifier and a key (the sentence `prior-art-named.md` §4, "What the HIG says", quotes) | A bare letter acts, once the user has switched single keys on, where no text is typed | `prior-art-named.md` §4 |
| No shortcut on a bare function key (`layout_and_nav.md`, "Common layouts and responsiveness") | F6 and Shift+F6 move between panes, with a second binding on macOS | `prior-art.md`, "Patterns"; `outlook-accessibility.md` §1 |

- [x] **Step 2: `docs/REGISTER.md`, the entry on Addons' delegates,** rewritten to what is
  known: the modules import without KItemModels; three files need it
  (`statefulapp/private/ShortcutsEditor.qml`, `delegates/RoundedTreeDelegate.qml`,
  `treeview/TreeViewDecoration.qml`); the tree delegate serves only KItemModels' proxy, so our
  tree keeps its own row. Its report gains `hig-and-components.md` §3.1.
- [x] **Step 3: `docs/DEPENDENCIES.md`,** under "KDE libraries", a table "Decided, first used
  by the application shell": KItemModels and `kirigami-app-components`, each with its purpose,
  the version and date judged (SPEC §6), and what stage 12 adds: the Linux build step and its
  pin, which follows the commit of the library's main branch that `zganda-platform` pins, so
  that every platform runs the same source with the palette fixes; the packages to find
  (`KF6KirigamiAppComponents`, `KF6ItemModels`); the import under `qmllint` and the QML
  compiler; a look at the palette and the editor by keyboard alone; the pins in
  `platform.toml`. One line under it: what was not chosen and why (SPEC §4).
- [x] **Step 4: `docs/THREAT-MODEL.md`.** §5.1 gains the decision, dated 2027-01-02: no sign of
  a secure connection is shown, only a failure. Its question leaves §8.
- [x] **Step 5: `AGENTS.md`,** under "How the code does things", one line:
  ``[`docs/INTERFACE-PRINCIPLES.md`](docs/INTERFACE-PRINCIPLES.md): how a window is arranged,
  keyed, named and worded, and the checklist every interface passes.`` And in
  `.claude/rules/qml.md` one line pointing to the document and its checklist.
- [x] **Step 6: Commit** as `docs: record the interface's departures and libraries`.

---

### Task 12: Every row's source, checked

**Files:**
- Modify: `docs/INTERFACE-PRINCIPLES.md` (fixes only)

- [x] **Step 1: The `reviewer` opens the source of every row** of the principles, the
  components table, the criteria table, the security states and the checklist, and reports each
  row with no source, and each whose source does not say what the row claims, with what the
  source does say.
- [x] **Step 2: Fix each row:** a better source, or a changed claim. A claim that no source
  supports and that rests on a decided row goes to the controller.
- [x] **Step 3: The reviewer reads the fixed rows again,** those only.
- [x] **Step 4: Commit** as `docs: correct the sources of the interface principles`; with
  nothing to fix, no commit, and the closing log says so.

---

### Task 13: The trial of the checklist

**Files:**
- Create: `docs/superpowers/research/stage-11/trial/a-main-window.svg`,
  `.../trial/b-composer-rtl.svg`, `.../trial/c-settings-and-states.svg`, each with its notes in
  `.../trial/notes.md`; `.../trial/result.md`
- Modify: `docs/INTERFACE-PRINCIPLES.md` (a checklist question that missed its fault)

- [x] **Step 1: Plant.** An `implementer` copies pictures 1, 14 and parts of 12 and 16 with
  their notes and plants these faults, and nothing else:

| Picture | Planted fault | Breaks |
| --- | --- | --- |
| a | Unread shown by the accent colour alone, no bold and no dot | X3 |
| a | The banner's words hold the sender's name | C3 |
| a | An icon button whose notes give no spoken name | X1 |
| a | A padlock and "Secure connection" in the header | S2 |
| b | The toolbar and the attachment marks keep their left-to-right sides | L1 |
| b | The offline banner is a component of our own, with no row in the components table | C2 |
| c | Snooze for a selected row, by the key H only, with no menu entry | K3, K1 |
| c | Settings drawn as a modal dialog over the main window | A2 |
| c | A failed list that says "Something went wrong", with no code and no next step | S3 |
| c | "Delete" on the control that moves to Trash | W2 |

- [x] **Step 2: Run.** A fresh `reviewer` is given only `docs/INTERFACE-PRINCIPLES.md`, the
  three pictures and `notes.md`, told that they may hold faults and not which or how many, and
  told to read nothing else of `docs/superpowers/`. It reports every fault by checklist
  identifier and part.
- [x] **Step 3: Score** against the table. For each fault missed or named under a question
  that does not fit, reword that question, and give the same picture to another fresh
  `reviewer`; repeat for that question until it is found.
- [x] **Step 4: Stage 10's window.** The same brief, on `crates/shell/qml/` (with
  `mise exec -- just shot <file>` where a look is needed): every "no", by identifier and file.
  There is no pass mark.
- [x] **Step 5: Write `result.md`:** each planted fault, found at which run and under which
  identifier; each question reworded; the findings in stage 10's window, as the list stage 12
  opens with.
- [x] **Step 6: Commit** as `docs: try the interface checklist on planted faults`.

---

### Task 14: The developer's look, and closing

**Files:**
- Modify: `ARCHITECTURE.md`, `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`,
  `docs/STANDARDS.md`, `docs/REGISTER.md`, `docs/THREAT-MODEL.md`, this file (the closing log)

- [x] **Step 1: One review of the whole branch** by the `reviewer` against the SPEC, this plan
  and `AGENTS.md`; one wave of fixes.
- [x] **Step 2: Show the work.** Push the branch, so that GitHub shows the pictures; render the
  seventeen to `target/wireframes/` and send them with the document's address.
- [x] **Step 3: Ask about the proposed rows,** one question per call, each row with the picture
  that shows it and the alternative the research gives:
  1. windows: a message in its own window and no tabs; composer, settings and set-up each a
     window that is not modal; the full menu bar; the details panel closed by default;
  2. keys: the palette on Ctrl+K; Gmail's letters; the shortcuts the rule of Task 3 gave the
     mail actions; macOS's second binding for the panes;
  3. the list: when a message is marked read, and the two seconds; conversations; several rows
     selected; the row's lines and densities;
  4. places: the search field and "All Inboxes"; the switcher; the narrow form with its widths
     and the smallest window; the composer drawn plain;
  5. the accessibility standard and its wording.
- [x] **Step 4: Ask about the six gaps of SPEC §12,** in two questions of three: which the
  developer accepts into the register. Each was read from source and not run, and its entry
  says so.
- [x] **Step 5: Ask for approval** of the document and the wireframes. A change asked for is
  made, looked at, and shown again by itself.
- [x] **Step 6: Make the changes that waited,** each one clause or one row:
  - `ARCHITECTURE.md` §17, Accessibility: the standard and level named; §13: "The stage that
    designs the main window finds the rest" becomes a pointer to the document, and the clause
    on Addons' delegates follows the rewritten register entry;
  - the umbrella: rule 20 and §11 name the versions; §6.12 gains a clause pointing to
    `trial/result.md` for what the checklist found in stage 10's window;
  - `docs/STANDARDS.md`: a short paragraph and the rows of SPEC §8, cited by address with the
    date read; "which one is in force is stage 11's to name" goes;
  - `docs/REGISTER.md`: the gaps accepted in Step 4;
  - `docs/THREAT-MODEL.md` §7: MD-09, MD-10, TR-19, LG-05 and LI-06 gain "11 (design)" under
    Met, and Shown by names the document's heading and checklist question.
- [x] **Step 7: The closing log** below: the developer's answers; the source check's count;
  the trial's result; that the stage adds no test, gate, benchmark or pin, so the slow group
  has nothing to run (SPEC §15).
- [x] **Step 8: Commit** as `docs: close the interface principles stage`; bring the branch onto
  `main` if `main` moved; `fish -c 'just ci'` on the host, once, read to its end.
- [x] **Step 9: Open the pull request,** its body saying briefly what the change does, and land
  it on green by a fast-forward push to `main`. Delete the branch.

## Closing log

**The source check (Task 12).** A reviewer opened the source of 153 rows; 27 were fixed and read
again, one of them twice (tooltips).

**The trial (Task 13).** Ten of ten planted faults were found at the first run, so no question
was reworded for a miss. The checklist's opening gained three sentences, and four questions
changed what they are checked from. On stage 10's window the checklist answered "no" 34 times:
`docs/superpowers/research/stage-11/trial/result.md`, which stage 12 starts from.

**The whole-branch review (Task 14, Step 1).** 1 Critical, 22 Important, 7 Minor. One pass fixed
the Important ones and three Minors; the Critical one, actions without a key, went to the
developer. Left as they are: the clash rule does not say Shift+Delete is also KDE's Cut;
pictures 1 and 2 draw no divider between the list and the reading pane; picture 8 lists Previous
Message with the first message open; picture 14's caret is at the start of the Latin word being
typed.

**The developer's answers (2027-01-02).**

| Asked | Answer |
| --- | --- |
| Windows: a message in its own window; composer, settings and set-up not modal; a full menu bar | Accepted |
| The details panel | Open when the window has room for it beside the panes, closed otherwise |
| Keys: the palette on Ctrl+K and ⌘K; Gmail's single letters; the modified shortcuts; ⇧⌘] and ⇧⌘[ for panes on macOS | Accepted |
| Actions the key rule left without a key | A default key for every action; the list of 25 approved as written; About alone has none |
| The list: read after 2 seconds; a row is one message; several selected show a count and actions; rows of 3 lines and of 2 | Accepted |
| A string from mail in a window of the other direction | Aligned by its own direction inside its place, everywhere |
| Right-to-left samples | Persian, not Arabic |
| Other scripts | A picture in Chinese, Japanese, Korean and Thai was asked for: picture 18, with its rules, following Qt's defaults |
| Places: one search field and All Inboxes first; the switcher at the tree's foot; the narrow form and its widths; the composer drawn plain | Accepted |
| The standard: EN 301 549 V4.1.1 with WCAG 2.2 at level AA, "met as far as Qt Quick allows" | Accepted |
| Gaps: text attributes; a list's selection; reduced motion on macOS; Windows' text size; announcements on AT-SPI; menu access keys on macOS; the tooltip (WCAG 1.4.13) | Accepted into the register, each read from source and not run |
| Breeze has no right-to-left reply, reply-all and forward icons | Not a gap: three mirrored copies are bundled until Breeze has its own |
| Calendars | The locale's own where Qt has it (Jalali for Persian and Dari), with a setting for Gregorian; the Thai Buddhist calendar, which Qt lacks, is a gap in the register |
| The document and the wireframes | Approved |

The SPEC and this plan say seventeen pictures; the document has eighteen.

**Left for the stages that build.** Whether sending is undone or delayed (stage 28); the
library's "Filter…" placeholder and where "Configure Keyboard Shortcuts…" goes on macOS (stage
12); the Persian, Chinese, Japanese, Korean and Thai strings in the pictures are samples, and the
translation is a later stage's.

**Tests.** The stage adds no test, gate, benchmark or pin, so the slow group has nothing to run
(SPEC §15). `just ci` was run once on the host, on the closing commit.

**For stage 12's opening.** The pull request's amd64 gate failed once on a slow runner: two tests
of `crates/store/src/views/thread/tests.rs`, `a_full_sink_never_holds_the_writer` and
`a_record_sends_each_change_and_its_presence_changes`, passed five seconds and then passed on
the second try. Five tests of that file took 3.3 to 4.2 s there, against 1.5 to 1.7 s on the same
runner type two hours earlier and 0.8 s on the host. The developer left cutting them to stage 12's
opening.
