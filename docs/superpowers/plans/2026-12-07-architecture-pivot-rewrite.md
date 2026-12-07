# ARCHITECTURE.md Pivot Rewrite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rewrite `ARCHITECTURE.md` so that it describes the approved pivot (QML shell, a core
in Crux's shape, the full KDE stack, Blitz, a shim crate), and create the register the design
calls for.

**Architecture:** This is document work. `ARCHITECTURE.md` keeps its 22 numbered sections so
that every existing cross-reference keeps its number; three sections are renamed and rewritten,
the rest are amended in place. Each task writes its checks first (shell commands over the
file), sees them fail, edits, and sees them pass. One fresh reviewer reads the whole result at
the end.

**Tech Stack:** Markdown; `awk`, `grep`, `diff` for the checks; `reuse` and `git` at the end.

**Spec:** `docs/superpowers/specs/2026-12-07-pivot-qml-crux-kirigami-design.md` ("the design").
Its §16 is the change list. Section numbers written "design §N" are the design's; a bare "§N"
is `ARCHITECTURE.md`'s.

## Global Constraints

- British English. Lines at most 100 columns, table rows excepted.
- Keep the document's manner: a bold lead sentence, then the reason; tables for sets; principle
  tags `P1` to `P15`; sources as `[Name]` with an entry under References.
- Nothing is built. Write the design in the present tense, as the document already does.
- Section numbers 1 to 22 do not change. Renamed: §12 "The core", §13 "The shell", §14 "The
  shim and the HTML helper".
- Say only what the design says. Where the design marks something unbuilt, unverified or seen
  on one Mac only, the rewrite carries that mark. Do not turn a measurement owed into a fact.
- Keep who decided what: "Owner", "Accepted" and "Proposed" as in design §3.
- The old words go: "widget" (except where §20 records the rejected approach), "bridge" as a
  layer or crate, "session" as a layer, crate or loop (the phrase "session state" stays),
  "the umbrella", "stage 0 of the umbrella", `tr()`, "[KDAB25]". "View-model" with a hyphen
  (the Qt object of the old design) becomes "shell object"; "view model" in two words is the
  core's projection and stays.
- Crate names are the design's (design §7): `zganda-kit`, `zganda-app`, `zganda-runtime`,
  `zganda-shell`, `zganda-shim`, `zganda-cli`, `zganda-render`, and the unchanged
  `zganda-domain`, `zganda-store`, `zganda-backend`, `zganda-imap`, `zganda-smtp`,
  `zganda-jmap`, `zganda-engine`.
- Do not touch `CLAUDE.md`, `AGENTS.md`, the three superseded documents, the research reports,
  or the design.
- Commit nothing and push nothing until the owner says so (Task 8). `ARCHITECTURE.md` has never
  been committed, so Task 1 keeps a copy to compare against.
- Questions for the owner go through AskUserQuestion.

**Helpers,** pasted once into the shell and used by every task's checks:

```bash
cd /Users/admin/projects/jmap-world/zganda
A=ARCHITECTURE.md
sec()   { awk -v n="$1" '/^## /{p=($0 ~ "^## "n"\\. ")} p' "$A"; }   # one numbered section
front() { awk '/^## 1\. /{exit} {print}' "$A"; }                     # text before §1
wide()  { awk 'length > 100 && $0 !~ /^\|/ {print FILENAME": "FNR}' "$@"; }
```

## Review Focus

1. **A cross-reference that now points at the wrong thing.** A reader following "(§13)" expects
   the shell, "(§14)" the shim and the helper, "(§12)" the core. Checked in Task 8, Step 1.
2. **An old word left in a section this plan calls unchanged.** §9, §10, §11 and §16 mention the
   session loop, the bridge and widgets in passing. A reader expects one vocabulary throughout.
   Checked in Task 5 and again over the whole file in Task 8.
3. **A term used before it is explained.** "Kit", "shell", "services", "router" and "register"
   are new. A reader with only this file expects each defined at or before first use. Checked
   in Task 2 (the vocabulary table) and Task 8.
4. **An unbuilt claim written as fact.** The spike ran on one Mac; declarations from Rust, the
   macOS menu bar and the network refusal inside rich text are not proven. A reader expects
   the document to say so. Checked in Task 4 and Task 6.
5. **A decision that changed hands.** A "Proposed" row copied as "Owner", or a superseded Owner
   row left in §21, misstates what the owner decided. Checked in Task 7.

---

### Task 1: Baseline, front matter, §1 to §3, References

**Files:**
- Create: `/private/tmp/claude-501/s/713062087652/scratchpad/ARCHITECTURE.before.md` (a copy)
- Modify: `ARCHITECTURE.md` (the text before §1; §1; §2; §3; References)

**Interfaces:**
- Produces: the baseline copy later tasks and the reviewer diff against; reference tags
  `[Crux]`, `[Blitz]`, `[KDE-HIG]`.

- [ ] **Step 1: Keep the baseline**

Run: `cp ARCHITECTURE.md /private/tmp/claude-501/s/713062087652/scratchpad/ARCHITECTURE.before.md`

- [ ] **Step 2: Write the checks and see them fail**

```bash
front | grep -c 'umbrella'                               # expect 0
front | grep -c '2026-12-07-pivot-qml-crux-kirigami'     # expect 1
sec 1 | grep -c 'Widgets'                                # expect 0
sec 1 | grep -c 'QML'                                    # expect >= 1
sec 1 | grep -c 'helper process'                         # expect 1
sec 1 | grep -c '6\.12'                                  # expect 0
sec 2 | grep -c 'KDE Human Interface Guidelines'         # expect >= 1
sec 2 | grep -c 'as far as Qt Quick supports'            # expect 1
sec 2 | grep -ci 'widget'                                # expect 0
sec 3 | grep -c 'KDAB25'                                 # expect 0
grep -c '^- \[Crux\]\|^- \[Blitz\]\|^- \[KDE-HIG\]' $A   # expect 3
grep -c '^- \[KDAB25\]' $A                               # expect 0
```

Expected now: most lines differ from the stated value.

- [ ] **Step 3: Rewrite the front matter**

Status: approved 2026-12-06; revised 2026-12-07 by the pivot design, named by path. Keep
"Nothing described here is built" and "names are provisional". Replace the sentence about
stage 0 of the umbrella with: the configuration is found by measurement in the first
construction stage and recorded in `docs/ANALYZER-CONFIG.md` (§17). The one-rule quotation
stays word for word.

- [ ] **Step 4: Rewrite §1 Scope**

Rows that change (the others stay):

| Aspect | New decision |
| --- | --- |
| Runs on | Linux and macOS on x64 and arm64, and Windows on x64. On Windows on ARM everything that links no Qt is built; the Qt shell waits (design §12, D6). "Built natively, never by emulating" stays. |
| Languages | A Rust core and services. A QML interface on Kirigami. CXX-Qt joins them. |
| Process | One process, and a helper process that only draws HTML mail (§14). The core has no interface code and can run without one. |
| Toolkit | Qt, with KDE Frameworks, Kirigami, Kirigami Addons and the Breeze style. Qt's version follows the window KDE Frameworks supports (design D17). |
| Out of scope | Plugins and scripting, a web interface, serving other applications' data. (QML is removed from this row.) |
| Deferred | As before, and add: a phone or tablet interface (§18). |

- [ ] **Step 5: Rewrite §2 Goals**

Apply design §2: the three amended goals replace their originals inside the Goals paragraph;
the non-goals gain the design's five; the anti-goals keep the original five with "widget"
changed to "QML item", and gain the design's six.

- [ ] **Step 6: Amend §3 and References**

P13's source becomes `[KDE-HIG]` and its "Applied in" stays §12, §13, §14. Under References add
`[Crux]`, `[Blitz]` and `[KDE-HIG]` exactly as the design's References give them, in
alphabetical place, and delete `[KDAB25]`.

- [ ] **Step 7: Run the checks of Step 2 and `wide $A`**

Expected: every line prints its stated value; `wide` prints nothing.

### Task 2: §4 Shape, §5 Layers, §6 Crates

**Files:**
- Modify: `ARCHITECTURE.md` (§4, §5, §6)

**Interfaces:**
- Consumes: nothing from Task 1.
- Produces: the vocabulary every later section uses: core, kit, shell, services, runtime,
  effect, router; the crate names of Global Constraints.

- [ ] **Step 1: Write the checks and see them fail**

```bash
sec 4 | grep -c 'router'                                  # expect >= 2
sec 4 | grep -c '| Kit \|| Shell \|| Services \|| Router ' # expect 4
sec 4 | grep -ci 'widget\|session loop\|bridge'           # expect 0
sec 5 | grep -c '^| Core \|^| Shell \|^| Shim '           # expect 3
sec 5 | grep -c '^| Session \|^| Bridge \|^| Interface '  # expect 0
for c in kit app runtime shell shim cli render; do sec 6 | grep -c "zganda-$c\`"; done  # each >= 1
sec 6 | grep -c 'zganda-session\|zganda-bridge\|ui/'      # expect 0
sec 6 | grep -c 'stage 0\|umbrella'                       # expect 0
```

- [ ] **Step 2: Rewrite §4**

The diagram of design §5, the vocabulary table of design §5 without its third column, and the
paragraph on what Crux says about effects done in Rust. Keep the two-paths paragraph and the
six-step walk-through of marking a message read, changing only: "widget" to "QML item",
"view-model" object to "shell object", "session loop" to "core", "the bridge emits" to "the
item model emits".

- [ ] **Step 3: Rewrite §5**

Keep the table's shape and the rows Domain, Store, Backends, Engine and Runtime. Replace the
last rows with:

| Layer | Removes from the layers above | Holds on exit | Effects |
| --- | --- | --- | --- |
| Kit | The mechanics of events, effects and pending replies | The same events and replies, in order, give the same model, effects and view models | None |
| Core | The sequencing of intent | Events are handled one at a time; only `update` changes the model | None |
| Shim | The C++ that Qt demands and Rust cannot write | A shim class forwards or returns a constant; it decides nothing | Qt |
| Shell | Rust, and Qt's threads | Every change reaches QML on the GUI thread, as a standard Qt notification; what is on screen is what the shell objects and item models say | Qt |

Keep the closing sentence, with "Session" read as "Core": the core is pure and uses only the
kit and Domain; Runtime is where it meets the engine.

- [ ] **Step 4: Rewrite §6**

The table of design §7 with every unchanged crate written out as its own row (copy those rows
from the baseline). The rules list becomes the design's seven rules followed by the baseline
rules that still hold (the engine names no protocol; no protocol crate depends on the store;
asynchronous code runs in the protocol crates and the engine only; the runtime is the only
composition root; a further protocol is a further crate). The closing paragraph on third-party
crates stays, with "stage 0 of the umbrella" replaced by "the first construction stage", and
the committed set extended: SQLite, CXX-Qt, Tokio (proposed), Kirigami with its KDE stack, and
Blitz.

- [ ] **Step 5: Run the checks of Step 1 and `wide $A`**

Expected: stated values; nothing wide.

### Task 3: §12 The core

**Files:**
- Modify: `ARCHITECTURE.md` (§12)

**Interfaces:**
- Consumes: the vocabulary of Task 2.
- Produces: §12's sub-headings, which §13, §17 and §20 cite: "The trait", "Effects,
  operations and commands", "Routing", "The view model", "Where ours differs from Crux",
  "Where Elm stops".

- [ ] **Step 1: Write the checks and see them fail**

```bash
grep -c '^## 12\. The core$' $A                           # expect 1
sec 12 | grep -c 'pub trait App'                          # expect 1
sec 12 | grep -c 'Notify\|Request\|Stream'                # expect >= 3
sec 12 | grep -c 'no executor'                            # expect >= 1
sec 12 | grep -c 'Clone + PartialEq + Debug + Send'       # expect 1
sec 12 | grep -c 'identifiers'                            # expect >= 1
sec 12 | grep -c '^| Matter | Crux 0.20 | Ours |$'        # expect 1
sec 12 | grep -c 'Vec<Effect>'                            # expect 0
sec 12 | grep -ci 'widget'                                # expect 0
```

- [ ] **Step 2: Rewrite §12**

Open with one paragraph: the core is the Elm architecture [Czaplicki12] in the shape Crux gives
it [Crux], kept to what the user is doing right now; the project writes its own kit and does
not depend on Crux (§20). Then, as `###` sub-sections in this order, the content of design
§6.1 to §6.6 under the headings listed in Interfaces, with design §6.5 (threads) folded into
"Routing" as its last bullets and design §6.7 (testing) left for §17. From the baseline §12
keep, reworded to the new vocabulary: what `Model` holds (the first bullet), what `Event` is
(was `Msg`), "There is one loop for the whole process", and the whole of "Where Elm stops" with
"widget" changed to "QML item" and "Widgets are built once" to "QML items are declared once".

- [ ] **Step 3: Run the checks of Step 1 and `wide $A`**

Expected: stated values; nothing wide.

### Task 4: §13 The shell, §14 The shim and the HTML helper

**Files:**
- Modify: `ARCHITECTURE.md` (§13, §14)

**Interfaces:**
- Consumes: §12's headings; the register's name, `docs/REGISTER.md` (created in Task 8).
- Produces: §13 and §14 as the targets of every "(§13)" and "(§14)" in the file.

- [ ] **Step 1: Write the checks and see them fail**

```bash
grep -c '^## 13\. The shell$' $A                          # expect 1
grep -c '^## 14\. The shim and the HTML helper$' $A       # expect 1
sec 13 | grep -c 'i18n'                                   # expect >= 1
sec 13 | grep -c 'layoutChanged'                          # expect 1
sec 13 | grep -c 'plain text'                             # expect >= 1
sec 13 | grep -c 'checks that the style'                  # expect 1
sec 13 | grep -c 'cxx-kde-frameworks'                     # expect 1
sec 13 | grep -c 'C++ and Qt Widgets\|member pointer\|tr()' # expect 0
sec 14 | grep -c 'zganda-shim'                            # expect >= 1
sec 14 | grep -c 'zganda-render'                          # expect >= 1
sec 14 | grep -c 'Flectar'                                # expect 1
sec 14 | grep -c 'docs/REGISTER.md'                       # expect >= 1
sec 13 | grep -c 'not yet seen\|proven only when\|one Mac' # expect >= 2
sec 13 | grep -c '^### Build$'                            # expect 1
sec 13 | grep -c 'tarballs'                               # expect >= 1
sec 13 | grep -c 'CMake is the top-level build'           # expect 0
```

The last line pins Review Focus 4: §13 must carry the design's marks on what is unproven.

- [ ] **Step 2: Rewrite §13**

Four `###` sub-sections taking design §8.1 to §8.4 in order: "Rust side", "QML", "What QML may
not do", "The command line". From the baseline §13 keep, in "Rust side": deliveries to the GUI
thread are coalesced; shell objects are touched on the GUI thread only; Qt's types stop here;
CXX-Qt is before 1.0 and the risk is contained by the shell being thin. Delete the fallback of
plain `cxx` with hand-written `QObject`s. Add from design §12.1 the start-up check of the
style, and say what the spike showed and where (one Mac), in two sentences with a pointer to
the design.

- [ ] **Step 3: Add "Build" to §13**

A fifth `###` sub-section, "Build", from design §12 without its §12.1: Cargo builds everything
of ours; the KDE libraries come from pinned release tarballs, built as shared libraries into a
prefix; where Qt comes from; the Qt version rule; the platforms; the CXX-Qt ahead-of-time
fault. It replaces the baseline §14 bullet "`main` is C++, and CMake is the top-level build".
Close with one sentence pointing at design §12.1 for what the spike showed on one Mac.

- [ ] **Step 4: Rewrite §14**

Two `###` sub-sections: "The shim" (design §10, whole) and "HTML mail" (design §11, whole,
with the accepted gaps pointing at `docs/REGISTER.md`). The baseline §14's last bullet on KDE
Frameworks is replaced by one sentence under §13 "QML": the KDE stack is required, and is used
in the shell only.

- [ ] **Step 5: Run the checks of Step 1 and `wide $A`**

Expected: stated values; nothing wide.

### Task 5: §7, §9, §11, §15, §16, §18, §22

**Files:**
- Modify: `ARCHITECTURE.md` (those seven sections; §8 and §10 hold no old word and stay)

**Interfaces:**
- Consumes: the vocabulary of Task 2; §12 to §14 as written.
- Produces: sections free of the old words.

- [ ] **Step 1: Write the checks and see them fail**

```bash
for n in 7 9 11 15 16 18 22; do sec $n | grep -c 'widget\|bridge\|Session\|session loop\|umbrella\|stage 0'; done  # each 0
sec 9  | grep -c 'one height'                             # expect 1
sec 9  | grep -c 'stream'                                 # expect >= 1
sec 15 | grep -c '^| Core '                               # expect 1
sec 15 | grep -c 'helper'                                 # expect >= 1
sec 16 | grep -c 'helper'                                 # expect >= 1
sec 18 | grep -c 'Swift or Kotlin'                        # expect 1
sec 22 | grep -c 'Rendering HTML mail'                    # expect 0
sec 22 | grep -c 'phone or tablet'                        # expect 1
```

- [ ] **Step 2: Amend each section**

| Section | Change |
| --- | --- |
| §7 | One line: "so that Session can name them" becomes "so that the core can name them" |
| §9 | Add the two points of design §9. "The bridge's model arranges them as a tree" becomes "the shell's item model". "The bridge stage of the umbrella measures" becomes "the first construction stage measures". "Views are opened and closed by the session loop" becomes "by the core, with a notify effect" |
| §11 | "The session loop receives these as messages" becomes "The core receives these as events, through a stream" |
| §15 | The thread table's "Session" row becomes "Core", owning the model and the inbox; the GUI row owns the QML engine, the shell objects and their row caches. Add below the table: the HTML helper is a separate process with its own threads; the program talks to it only by messages |
| §16 | In the Bug row add: a panic in the HTML helper ends that process and one message view (§14). "No panic unwinds into C++" stays, with "measured in the first construction stage" and "the shell's to provide" |
| §18 | "A further front end" becomes "A further shell holds the same runtime handle; the command line is the first". Add a bullet from design §9 and §6.2: a Swift or Kotlin shell needs a bridge that parses what crosses it; events, operations, outputs and view models are plain data and a live view is a stream of diffs, so nothing below the shell changes. "CXX-Qt may change or be replaced without touching anything below the shell (§13)" |
| §22 | Delete the row "Rendering HTML mail". "Notifications, the tray, platform integration" becomes effects the shell performs for the core. Replace "Accessibility and translation beyond `tr()`" with two rows: "Accessibility beyond what Qt Quick supports: the register (`docs/REGISTER.md`)" and "A phone or tablet interface: the same shell on Kirigami, or a native shell over the same core (§18)" |

- [ ] **Step 3: Run the checks of Step 1 and `wide $A`**

Expected: stated values; nothing wide.

### Task 6: §17 Verification

**Files:**
- Modify: `ARCHITECTURE.md` (§17)

**Interfaces:**
- Consumes: §12 to §14; design §13, §14 and Appendix A.
- Produces: the lint rule later stages configure from.

- [ ] **Step 1: Write the checks and see them fail**

```bash
sec 17 | grep -c 'qmllint'                                # expect >= 2
sec 17 | grep -c 'Qt Quick Test'                          # expect 1
sec 17 | grep -c 'on unless it has a stated reason'       # expect 1
sec 17 | grep -c 'Appendix A'                             # expect >= 1
sec 17 | grep -c 'indexing_slicing'                       # expect 1
sec 17 | grep -c 'Every rule of every adopted tool starts switched on\|meant literally' # expect 0
sec 17 | grep -c 'static analysers for C++\|sanitizers'   # expect 0
sec 17 | grep -c 'stage 0\|umbrella'                      # expect 0
sec 17 | grep -c 'Not enforced'                           # expect >= 2
sec 17 | grep -c 'first build\|on trial'                  # expect >= 2
```

- [ ] **Step 2: Rewrite the evidence table**

Keep every baseline row except "Session logic is right", "Item models obey Qt's contract" and
"The C++ is sound"; add the eleven rows of design §13's table in their place and after "No
`unsafe` outside the bridge", which becomes "No `unsafe` outside the shell and the shim".

- [ ] **Step 3: Rewrite the text under the table**

- `docs/TESTING.md` and `docs/ANALYZER-CONFIG.md` stay as described, as deliverables of the
  first construction stage. `docs/ANALYZER-CONFIG.md` now covers: rustc's lints, Clippy, the
  formatter and the dependency checks; `qmllint` and `qmlformat`; the shim's compiler warnings
  and formatter; and the `just ci` gate with its CI mirror. Its sections stay those of its
  .NET sibling.
- Replace the two bullets "Two rules carry over unchanged" and "'Every rule' is meant
  literally" with the lint rule of design §13.1, in its words: the rule, the four reasons, the
  counts (84 on, 6 on trial, 45 off), the principle that every place the program can stop says
  why, and a pointer to Appendix A of the design as the list the first stage starts from.
  Keep "nothing is suppressed in source" and "measured, not assumed".
- Add three sub-sections, each a short paragraph from the design: "QML" (design §13.2),
  "The shim" (design §13.3), and "The invariants in a QML interface", which carries design
  §14.1 to §14.5 as five bold-lead bullets (performance, security, accessibility, languages
  and scripts, desktop behaviour), each keeping the design's "to be measured", "not defended"
  and "accepted and recorded" wording and pointing at `docs/REGISTER.md`.

- [ ] **Step 4: Run the checks of Step 1 and `wide $A`**

Expected: stated values; nothing wide.

### Task 7: §19, §20, §21

**Files:**
- Modify: `ARCHITECTURE.md` (§19, §20, §21)

**Interfaces:**
- Consumes: everything before.
- Produces: the decision record.

- [ ] **Step 1: Write the checks and see them fail**

```bash
sec 19 | grep -c 'umbrella\|stage 0\|Nim code'            # expect 1 (only "removes the Nim code")
sec 19 | grep -c 'staged plan'                            # expect 1
sec 20 | grep -c 'crux_core'                              # expect >= 1
sec 20 | grep -c '90 %'                                   # expect 1
sec 20 | grep -c 'Qt WebEngine'                           # expect >= 1
sec 20 | grep -c 'HTML helper'                            # expect 1
sec 21 | grep -c '| Owner |'                              # expect 20 (13 - 5 removed + 10 + 2)
sec 21 | grep -c '| Accepted |'                           # expect 6
sec 21 | grep -c '| Proposed |'                           # expect 23 (15 - 2 removed + 8 + 2)
sec 21 | grep -c 'C++ Qt Widgets\|hand-written session loop\|Every lint of every adopted tool' # expect 0
```

- [ ] **Step 2: Rewrite §19**

Keep the six numbered principles. Point 1: the first stage replaces the Nim skeleton with a
workspace in which a thread crosses every unit, the shell included, and finds the
configuration on it. Point 3 adds the measurements of design §17 to the list of what is
measured. Point 4 stays (it is why `CLAUDE.md` is not changed now). Replace the opening
paragraph: the order of construction is set by a staged plan that is still to be written,
after this revision; what it must keep from this document is the six points.

- [ ] **Step 3: Rewrite §20**

Keep "Where the truth lives" as it is. Replace "The stack" and "The session loop" with the
five approach tables of design §4, in its order and with its paragraph on the independent
review. Before them, two sentences of history: the first design chose C++ Qt Widgets and a
hand-written loop that borrowed Crux's vocabulary; on 2026-12-07 the owner replaced both, for
the reasons of design §1. "One process or several" keeps its text and gains one sentence: the
HTML helper is the one exception, because the engine that draws untrusted HTML can panic (§14).

- [ ] **Step 4: Rewrite §21**

One table. Remove the superseded rows: "Rust core, C++ Qt Widgets interface, CXX-Qt between
them", "A hand-written session loop", "Every lint of every adopted tool starts on", "Six
platforms, built natively; Windows joins the gate at the umbrella's Windows stage", "The pure
session crate is separate from the runtime that drives it", "The session loop runs on its own
thread", "The linter and analyser configuration is found by measurement in stage 0". Add the
24 rows D1 to D24 of design §3 with their markers, without the D numbers, and these four
restated rows: "The configuration is found by measurement in the first construction stage"
(Owner); "Windows joins the gate at a later stage" (Owner); "The pure core crate is separate
from the runtime that drives it" (Proposed); "The core runs on its own thread" (Proposed).
Reword three rows that stay: "Published standards are implemented, not reinvented; every
language and script; a high security bar" (Owner; interface practice and accessibility are now
the rows for Breeze and the accessibility ceiling); "One process, with a core that has no
interface code, and a helper process for HTML" (Proposed); "Mailbox hierarchy as a flat view
arranged into a tree by the shell" (Proposed).
If a design row says the same thing as a row that stays, keep one and lower the expected count
by one. Under the table explain the three markers as design §3 does.

- [ ] **Step 5: Run the checks of Step 1 and `wide $A`**

Expected: stated values; nothing wide.

### Task 8: The register, whole-file checks, review, hand-over

**Files:**
- Create: `docs/REGISTER.md`
- Modify: `.gitignore` (one line), `ARCHITECTURE.md` (only what the checks find)

**Interfaces:**
- Consumes: the finished `ARCHITECTURE.md`.

- [ ] **Step 1: Whole-file checks**

```bash
grep -n -i 'widget' $A            # expect: lines inside §20's history only
grep -n 'umbrella\|KDAB25\|tr()\|zganda-session\|zganda-bridge\|Msg\b' $A   # expect nothing
grep -n -i 'session' $A           # expect: only the phrase "session state"
grep -n -i 'bridge' $A            # expect: only "a bridge" for a native shell (§12, §18) and Crux's
grep -o '§[0-9]*' $A | sort | uniq -c    # every number is between 1 and 22
grep -n '(§1[234])' $A            # read each: §12 the core, §13 the shell, §14 shim and helper
grep -o '\[[A-Za-z][A-Za-z-]*[0-9]*\]' $A | sort -u   # each tag has an entry under References
grep -n -i 'kit\b\|router\|services\|register' $A | head -5   # first uses fall in §4 or later, after its table
grep -n 'view-model' $A           # expect nothing
wide $A docs/REGISTER.md
```

Fix what they find, then run them again.

- [ ] **Step 2: Write `docs/REGISTER.md`**

A title, two sentences from design §15 on what the file is for and when an entry leaves, and
three tables with the columns design §15 names. Entries, each with the version it was seen on
and the report that shows it:

| List | Entries |
| --- | --- |
| Accepted gaps | Qt Quick table and tree views expose no table or tree to a screen reader, and the list view's interface is a preview (Qt 6.12.1). KDE tests Kirigami with Orca only (Frameworks 6.32). Blitz, one entry each: quirks mode not applied; tables emulated; no find; no printing; partial right-to-left; nothing for a screen reader in a drawn message (0.3.0-beta.6). CXX-Qt runs the QML ahead-of-time compiler in the wrong order, issue 1508 (0.10.0). Kirigami's own QML is not compiled ahead of time on desktop (Frameworks 6.32). Qt and KDE trust their environment variables and plugin paths: not defended (Qt 6.12.1). No Qt shell on Windows on ARM (Craft; Frameworks 6.32). `cxx-kde-frameworks` does not build unpatched off Linux, so start-up functions are declared by us (0.1.0). Printing has no QML interface; rich-text editing in QML is limited (Qt 6.12.1) |
| Departures from the KDE guidelines | Mail folders are a tree in a column, not a drawer |
| Shim files | Planned, not yet written: the network factory that refuses every request (`QQmlNetworkAccessManagerFactory` is not a `QObject`, so CXX-Qt cannot subclass it) |

- [ ] **Step 3: Let the cited research be tracked**

The design and `ARCHITECTURE.md` cite `docs/superpowers/research/pivot/` as evidence, and
`.gitignore` ignores it. Add `!docs/superpowers/research/` after the line
`!docs/superpowers/specs/`.

Run: `git check-ignore docs/superpowers/research/pivot/crux.md; echo $?`
Expected: `1` (not ignored).

Run: `just reuse`
Expected: compliant (documents and images under `docs/` are covered by `REUSE.toml`).

- [ ] **Step 4: Compare with the baseline**

Run: `diff <(grep '^## ' /private/tmp/claude-501/s/713062087652/scratchpad/ARCHITECTURE.before.md) <(grep '^## ' $A)`
Expected: only the headings of §12, §13 and §14 differ.

Run: `for n in 8 10; do diff <(awk -v n=$n '/^## /{p=($0 ~ "^## "n"\\. ")} p' /private/tmp/claude-501/s/713062087652/scratchpad/ARCHITECTURE.before.md) <(sec $n) >/dev/null && echo "§$n unchanged"; done`
Expected: `§8 unchanged` and `§10 unchanged`.

- [ ] **Step 5: Fresh review of the whole file**

Dispatch one reviewer (Opus, effort medium; never Fable or Haiku) with: the design, the new
`ARCHITECTURE.md`, the baseline copy, `docs/REGISTER.md`, and the Review Focus section of this
plan verbatim. Ask for contradictions between sections, statements the design does not
support, and each Review Focus line checked by name. Fix what is real in one pass and re-run
Step 1.

- [ ] **Step 6: Hand over and ask about committing**

Tell the owner what changed and what the reviewer found. Ask, through AskUserQuestion, whether
to commit, and whether the three superseded documents are committed with the rest, left
untracked, or deleted. If the owner says to commit: on `main` (the owner's standing choice for
design documents), stage files by name, `git commit -S`, kernel-style subject
`docs: revise the architecture for the QML pivot`, a body that says why, ending with
`Developed-by: Aryan Ameri <github@aryan.ameri.coffee>` and
`Assisted-by: Claude:<the model actually running>`. No other attribution. Push nothing.
