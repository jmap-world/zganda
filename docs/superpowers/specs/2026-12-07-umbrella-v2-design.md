# Umbrella specification

**Status:** approved by the project owner on 2026-12-07; stage 0 split in two, and every later
stage renumbered, on 2026-12-08. Stage names and numbers are provisional.

**Supersedes:** [`2026-12-07-umbrella-design.md`](2026-12-07-umbrella-design.md), which divided the
C++ Qt Widgets design into 64 stages. On 2026-12-07 the owner asked for that document to be
carried forward, adapted to the pivot
([`2026-12-07-pivot-qml-crux-kirigami-design.md`](2026-12-07-pivot-qml-crux-kirigami-design.md)).
Its finish line, rules, delivery method and stage list stand wherever the pivot does not touch
them; §3 of this document lists what changed.

This document divides the construction of zganda into 68 stages, numbered 0 to 67. It fixes each
stage's purpose, boundary, order and closing evidence, and the rules every stage inherits. It does
not design any stage: each stage gets a SPEC and a PLAN of its own (§8), and is implemented only
after both.

[`ARCHITECTURE.md`](../../../ARCHITECTURE.md) is the design and is not repeated here. Section
references such as "§9" point into it unless they name this document. Stages 0 and 1 produce
three more authoritative documents: `docs/ANALYZER-CONFIG.md` (stage 0), and `docs/TESTING.md`
and `docs/DEPENDENCIES.md` (stage 1).

## 1. Intent

A fast desktop client for mail, calendar, contacts and tasks, on macOS, Linux and Windows, that
keeps a local replica of each account and works without a connection. It speaks JMAP and IMAP with
SMTP for mail, and JMAP, CalDAV and CardDAV for the rest. The core and the services are Rust, the
interface is QML on Kirigami, and CXX-Qt joins them. The same core also runs headless, driven
from a command line.

The work is large, will take years, and will be carried out mostly by coding agents directed by one
person who is new to Rust and to interface programming. The umbrella exists so that:

- each stage is small enough for one SPEC and one PLAN;
- each stage depends only on stages already closed, and leaves the program working;
- each stage closes on evidence, not on the existence of code;
- the hard, shared machinery is built once, before the features that lean on it;
- by the last stage every feature of §2 is delivered.

## 2. Goals, non-goals and anti-goals

### Goals

The umbrella ends with version 1.0 of a client that has all of the following.

| Area | Delivered |
| --- | --- |
| Accounts | JMAP, and IMAP with SMTP; autodiscovery; password and OAuth2 sign-in; secrets in the system's credential store |
| Reading | Mailbox tree, unified inbox, a message list that stays fast at a million messages, conversations, plain and HTML mail with remote content blocked, attachments, raw source, printing |
| Writing | Plain and rich-text composing, reply and forward, drafts, attachments, identities and signatures, address completion, spell checking, undo send |
| Organising | Flags and keywords, move, copy, archive, junk, delete, mailbox management, local and server search |
| Staying current | Push (JMAP event stream, IMAP IDLE), notifications, tray, unread badge, a policy for which bodies are downloaded |
| Filters | Sieve scripts and vacation replies on the server; rules that run in the client |
| Security | OpenPGP and S/MIME: sign, encrypt, verify, decrypt |
| Contacts | Address books, contacts and groups, over JMAP and CardDAV |
| Calendar | Calendars, events, recurrence, time zones, reminders and invitations, over JMAP and CalDAV |
| Tasks | To-do lists, over JMAP and CalDAV |
| Platform | Packages for macOS on arm64, for Linux on x64 and arm64, and for Windows on x64; on Windows on ARM, the command line and the headless mode (§1); accessibility as far as Qt Quick supports; translation; `mailto:` handling; `.eml` and mbox import and export |
| Headless | A headless mode with no window, and a command-line interface to every capability that is not inherently visual |

Throughout: the architecture is followed as written; the analyser configuration passes as
measured; no handler on the GUI thread runs longer than 16 ms; published standards are
implemented, never reinvented; the interface follows the KDE Human Interface Guidelines and
current practice, is accessible as far as Qt Quick supports, and works in every language and
script; and the program holds a high security bar.

Three of these features meet a known limit of the toolkit: printing (Qt Quick has no printing
interface and Blitz does not print), rich-text composing (Qt Quick's editing is limited), and
the screen-reader's view of a message Blitz drew (§14, §17). Each stays in the finish line. The
stage that builds it delivers what the toolkit allows and enters the rest in the register
(rule 23).

### Non-goals

- POP3, Microsoft Exchange protocols, newsgroups and feeds, notes, chat.
- Plugins and scripting, a web interface (§1).
- A phone or tablet interface, a Swift or Kotlin shell, and anything built for either. The
  architecture keeps both possible (§18); no stage spends work on them.
- A native look on Windows or macOS. Breeze is the look everywhere (§2).
- Closing a gap in Qt Quick, Kirigami or Blitz with code of our own (§2).
- Importing another client's profile. Plain `.eml` and mbox files are imported.
- Automatic updates. Each platform's own package channel carries updates.
- Testing with screen readers before 1.0. The program is built to be read by one as far as Qt
  Quick allows (rule 20); the testing itself follows the release.
- Managing shared mailboxes and access rights. Shared data a server presents is read and written
  like any other.
- macOS on x64. The owner dropped it on 2026-12-07: the platform is on its way out, and the
  complexity is not worth it.
- Building for one processor by emulating it on another. Every binary is built natively: on the
  macOS host, on a CI runner, or in an arm64 virtual machine.

### Anti-goals

Each of these makes a stage a failure even when its code works:

- a lint, warning or analyser rule excluded, relaxed or silenced without the developer's approval
  of that one case;
- a dependency adopted without the developer's approval of that one dependency;
- a part written by hand that an established, maintained library, or a Kirigami or Addons
  component, already does well;
- a stage closed on code that exists but without its evidence;
- a stage that leaves `just ci` failing, or the program unable to start;
- a behaviour left to the slow tests that a fast test could have covered;
- a feature built by reaching round a mechanism (§9 to §12) instead of through it: a QML item
  that queries the store, a backend that writes to it, a list sorted in a Qt proxy model, mail
  content in the core's model;
- a handler on the GUI thread that waits for disk or network;
- QML that decides something about mail, or holds a fact about it that the store does not;
- C++ of ours outside the shim crate, or logic inside it;
- a gap in the toolkit closed by code of our own, or left unrecorded;
- another mail client's design reproduced in place of the architecture;
- a format, a protocol or a convention of our own where a published standard exists;
- a window that cannot be operated by keyboard alone, that hides from assistive technology a
  control Qt Quick is able to expose, or that breaks in a right-to-left or CJK locale;
- a default that trades the user's safety or privacy for convenience.

## 3. Decisions

"Owner" marks what the developer decided. "Proposed" marks a default of this document, open to
challenge. "Kept" in the last column means the row stands as the superseded umbrella had it;
"Changed" and "New" mark what the pivot or the owner's answers of 2026-12-07 altered.

| Topic | Decision | By | |
| --- | --- | --- | --- |
| This document | The superseded umbrella is carried forward, adapted to the pivot | Owner | New |
| Finish line | Mail, calendar, contacts and tasks on every kind of account, with OpenPGP, S/MIME, Sieve and client-side rules (§2 of this document) | Owner | Kept |
| Stage cut | Foundation; then each generic mechanism once, on a fake backend; then features as slices across every layer | Owner | Kept |
| Stage 0 | Holds the measured compiler, linter and analyser configuration and the repository set-up, aligned with the developer's other projects and with current Rust and Qt practice | Owner | Changed: no C++ practice to align with |
| First backend | JMAP, against a self-hosted server | Owner | Kept |
| Libraries | Each stage assesses the existing tools and libraries for its own needs. Tokio, CXX-Qt, SQLite, Qt, the KDE stack of §13 and Blitz are already accepted. | Owner | Changed: the KDE stack and Blitz join the accepted list |
| Foundational libraries | Stage 1 settles a strategy for each area that crosses the crates (errors, domain modelling, parsing, async and concurrency, storage access, diagnostics, data, security primitives, testing) and every library with a material effect on the application. Each strategy is a living document in `docs/`. A library joins a manifest when a stage first uses it. | Owner | Changed: was stage 0's, before the split |
| Adopt before writing | An established library is preferred to code of our own. Rewriting what already exists is a failure to be avoided, not a virtue (rule 3). | Owner | Kept |
| Stage documents | Every stage gets its own SPEC, then PLAN, then implementation | Owner | Kept |
| Headless mode and command line | The application has a headless mode and a command-line interface | Owner | Kept |
| Testing methodology | Designed in stage 1 to current practice and tried on a build: the kinds of test, the tool for each, how properties are tested, where and how fuzzing is applied, and the rest of `docs/TESTING.md`. Stage 0 already chooses the runner and the two groups, because its gate runs them. The harnesses, recipes and workflows are stage 2's. | Owner | Changed: was stage 0's, before the split |
| Standards | Each stage identifies the standards that bear on it and implements them; nothing of our own is invented where one exists (rule 18) | Owner | Kept |
| Interface practice | The design follows current interface practice. The KDE Human Interface Guidelines are the authority (§13); where they are silent, wider current practice is cited (rule 19). | Owner | Changed: one authority instead of four desktops' guidelines |
| Accessibility | Full accessibility, as far as the toolkit allows (rule 20). Testing with screen readers is deferred until after 1.0. | Owner | Changed: the toolkit is the ceiling |
| Languages | Every language and script, right-to-left and CJK included (rule 21) | Owner | Kept |
| Security | A high security bar, aligned with OWASP where it applies (rule 22) | Owner | Kept |
| Platforms in the gate | Linux on arm64 and on x64, side by side, built natively on GitHub's runners, which also run the lints and the fast tests. macOS passes the same gate on the developer's host for every stage, and in CI weekly and on request. Windows joins at stage 62, once every feature exists; until then CI only builds, links and starts the program there, weekly and on request. | Owner | Changed: was four platforms from stage 0 and Windows at the half-way point |
| macOS on x64 | Not built, at any stage: "it's on the way out. the complexity is not worth it" | Owner | New |
| Hands-on evidence | Virtual machines on the host, arm64 only, with no processor emulation: for Linux, a Fedora-based machine with KDE Plasma and a Debian-based machine with GNOME, both on Wayland; and, from stage 62, one Windows machine. OrbStack is the developer's choice of tool. x64 is proven by CI; before stage 36, a stage may also take desktop evidence on the developer's Linux amd64 desktop, and says so in its SPEC (stage 6 did). | Owner | Kept |
| Command line's place | A second shell on the runtime handle with no Qt in it, built at stage 17, as soon as the mechanisms exist. Every later stage adds its verbs (rule 15). | Proposed | Kept |
| Skeleton | No separate walking-skeleton stage. Stage 0's workspace lays one thread through every unit, the QML shell included, because the configuration can only be measured on real code of each kind; stages 5 to 16 widen it. | Proposed | Kept |
| Reference server | Stalwart, which speaks every protocol in §2 of this document. Stage 3 chooses the further servers. | Proposed | Kept |
| Development platform | The macOS host, natively. Servers for tests run in OrbStack's containers there. | Proposed | Kept |
| First use | Stage 35 ends with an unsigned pre-release the developer uses daily on JMAP | Proposed | Kept |
| Dependencies | The developer approves each direct dependency, one at a time. The licence, advisory and source checks run mechanically over the whole dependency graph (rule 3). | Proposed | Kept |
| DAV | CalDAV and CardDAV share one WebDAV layer, built in stage 49 | Proposed | Kept |
| Delivery | One pull request per stage, raised when the work is reviewed and `just ci` passes on the host, and merged when CI is green and the one slow run has passed (rule 12) | Owner | Kept |
| Tests | Two groups and a live tier. The fast group covers everything and runs quickly: `just ci`, CI, and every agent implementing or reviewing a task run it. The slow group holds every long test, integration tests of more than one process and interface tests, and runs once at a stage's end. The live tier holds every test that needs a real server or the fault-injecting proxy. It, fuzzing and mutation run only in CI, weekly and on request, and hold no stage back (rule 17). | Owner | Kept |
| What makes a test fast | It runs in-process, with no network, no container, no window and no waiting on real time, and the whole group stays within a budget stage 0 sets and the gate checks | Proposed | Kept |
| Slow group on other platforms | The run at a stage's end is on the Linux amd64 desktop, once. Workflows run the slow group and the live tier on the CI platforms, on request and weekly, never on a pull request or a merge. | Proposed | Kept |
| How the five bars are held | As rules every stage inherits (18 to 22), with evidence in each stage, and three stages of their own: a security baseline (4), interface principles (11) and a security audit (66). Stages 63 and 64 are the final accessibility audit and the proof with real translations. | Proposed | Kept |
| Accessibility target | WCAG 2.2 at level AA, as EN 301 549 V4.1.1 applies it to desktop software, for everything our own QML controls. A failure the toolkit causes is not a failed stage: it is entered in the register with the version it was seen on (rule 23). | Proposed | Changed |
| Text | The core produces codes, never words; the shell owns every word the user reads, through KDE's `i18n` functions (rule 9) | Proposed | Changed: KI18n, not Qt's `tr()` |
| Kept data | A database may be discarded until stage 35, and is migrated from then on (rule 13) | Proposed | Kept |
| Providers | The large providers are in scope for mail (stage 44), and for contacts, calendars and tasks wherever they offer CardDAV or CalDAV (stage 58) | Proposed | Kept |
| The register | A stage that meets a gap in the toolkit, departs from the KDE guidelines or adds a shim file enters it in `docs/REGISTER.md`; entries are tested again when the toolkit moves, before the next stage closes, and nothing holds a pin back to spare the test (rule 23) | Owner | Changed on 2026-12-08 |
| Item models first | The list model in QML (stage 6) is proven on synthetic diffs before the store and live views (stages 7 and 8) are built to feed it | Proposed | New |
| Pure core before threads | The kit and the core (stage 9) are built and proven before the runtime and the shell objects (stage 10) | Proposed | New |
| The HTML helper has a stage | The helper process that runs Blitz (stage 24) is built and proven alone before the reading pane uses it (stage 25) | Proposed | New |
| Stage 0 split | Stage 0 builds and proves the gate; a new stage 1 decides the testing method and the foundational libraries under it. Every later stage moved up one number. | Owner, 2026-12-08 | New |
| Qt and the KDE libraries | Prebuilt and pinned in `platform.toml`: on macOS and Windows static, from `zganda-platform`; on Linux shared, from KDE's Flatpak SDK. None is built here. | Owner | New |
| The scripts' tooling | Bun alone as the JavaScript runtime, with no Node; Oxfmt formats and Oxlint lints and checks types, used directly | Owner, 2026-12-08 | New |
| Repository checks | Four short Bun scripts, each shown to fail: a version written twice is the same in both places; CI mirrors `just ci`; no C++ outside the shim; no suppression in source | Owner, 2026-12-08 | New |
| Upgrades | Renovate moves every pin, the toolkit's included, and merges what CI passes; a breaking upgrade shows red in CI instead of being held back | Owner, 2026-12-08 | New |

### Approaches considered

**How to arrive at this document.** Three ways were put to the developer on 2026-12-07.

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Carry the superseded umbrella forward, adapted | Nothing already decided is asked again; each change is shown. Inherits the old order's assumptions unless they are checked. | Chosen |
| Keep its goals, decisions and rules; redraw the stages | Might find a better path. A longer conversation about an order the pivot mostly leaves alone. | Rejected |
| Clean sheet from `ARCHITECTURE.md` | No inherited assumption. Every settled matter is asked again. | Rejected |

**How to cut the work.** Decided with the superseded umbrella, and kept (§21).

| Cut | How it runs | Trade-off | Verdict |
| --- | --- | --- | --- |
| A. Layer by layer | Each layer of the architecture finished before the next begins | Firm evidence per layer. Nothing on screen until the last third; the shell, the least-proven part, is met last; lower layers are designed without their consumer. | Rejected |
| B. Feature by feature | After stage 0, every stage is a visible capability, building the machinery it needs as it goes | Own mail is readable soonest. Live views, the outbox and synchronisation are discovered inside features and reshaped repeatedly. | Rejected |
| C. Mechanisms, then features | Each generic mechanism built once on a fake backend; features then arrive as slices across every layer; a second protocol replays the same evidence | First real mail arrives a few stages later than under B. Every feature stage is thin, because the hard parts exist. | Chosen |

**When the other platforms enter.** Put to the developer on 2026-12-07, after the developer
said the early stages should cover macOS and Linux on arm64 only. The developer then dropped
macOS on x64 altogether, so "x64" below means Linux.

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| x64 and Windows both after the JMAP pre-release | A real program to port, and thirty stages built with every platform in the gate | Rejected |
| Both after all of mail | Mail is complete on two platforms first. A bigger port. | Rejected |
| x64 after the JMAP pre-release; Windows once every feature exists | x64 is mostly CI time, so it enters early. Windows is the cheapest to carry until then, and the largest port: every dependency's claim for Windows is tested at once (rule 3). | Chosen |
| Both at the end | Fastest to a complete client on the developer's machines. The largest and riskiest port. | Rejected |

What the pivot changed in the stage list:

| Superseded umbrella | This document | Why |
| --- | --- | --- |
| 0 Foundation, with CMake, a C++ `main` and the C++ analysers | 0 Foundation, with Cargo alone, a Rust `main`, Qt and the KDE libraries pinned, and `qmllint` and `qmlformat` | §13, §17 |
| 5 Store; 6 Live views; 7 Bridge and item models | 5 Item models in QML; 6 Store; 7 Live views | The list is a Qt Quick `ListView` over a Rust-defined model (§9, §13), the least-proven part, so it is proven first, on synthetic diffs |
| 8 Session and runtime | 8 Kit and core; 9 Runtime and shell objects | The pure half is proven before threads and Qt can hide a fault (§12) |
| 9 Interface principles, from four desktops' guidelines | 10 Interface principles, from the KDE guidelines | §13 |
| 22 Reading: HTML, which chose the engine | 23 HTML helper; 24 Reading: HTML | Blitz is chosen (§14); the helper process is new machinery |
| 33 Windows, on both architectures | 35 x64 on Linux; 61 Windows; macOS on x64 dropped | The owner's answers of 2026-12-07 |

Every other stage keeps its purpose and moves to a new number.

## 4. Rules every stage inherits

1. **The gate.** `just ci` passes on the host, macOS or Linux, and CI passes on Linux, on
   arm64 and on x64, each on its own native runner, and from stage 62 on Windows. CI runs the gate
   on macOS weekly and on request, and no pull request waits for it. The gate is what stage 0 measures and
   `docs/ANALYZER-CONFIG.md` records: locked dependencies; a build of the Rust, the QML and the
   shim with no warnings; every lint (rustc, Clippy, `qmllint`); formatting (`rustfmt`,
   `qmlformat`, `clang-format` for the shim); the dependency policy; and the fast tests
   (rule 17). The repository checks, which do not vary by platform, run once.
2. **No rule is relaxed by an agent.** Code is reshaped to satisfy a rule. An agent never adds an
   `allow`, a `qmllint` disable comment, a warning switch, an ignore file or an allowlist, and
   never removes or weakens a lint, a warning or a tool. When reshaping fails, the agent stops
   and reports the rule, the code, why reshaping fails and the narrowest exclusion that would
   work. The developer decides. A granted exclusion is recorded with its reason in the
   configuration and in `docs/ANALYZER-CONFIG.md`. Nothing a tool cannot enforce is enforced by
   a script of our own; it is listed under "Not enforced" there (§17). One exclusion stands
   granted: lints that judge style, not correctness, are not applied to code a macro generates,
   and code is never reshaped to change what a macro generates. A CXX-Qt bridge module's `mod`
   line may carry an `expect` naming only such lints that fire in its expansion and that
   `docs/ANALYZER-CONFIG.md` lists; a bridge file holds declarations only.
3. **Adopt before writing, and adopt only with approval.** A need that an established,
   maintained library meets well is met by that library. In QML, a component Kirigami provides
   is used before one from Addons, and one from Addons before one of our own (§13). A stage SPEC
   looks for what exists before it designs anything of its own, and code of our own is the
   exception: the SPEC must show what is wrong with every candidate, and "it is small enough to
   write" is not a reason. What fits is judged by the criteria of `docs/DEPENDENCIES.md`
   (stage 1): maintenance, the amount of `unsafe` and of transitive dependencies, a clean build
   under the configuration on every platform reached, and fitness for the architecture (no
   hidden threads, no hidden I/O in a pure crate). No dependency is adopted by an agent: the
   SPEC proposes each direct dependency with what it found, and the developer approves each one
   directly; approving a SPEC does not approve the dependencies it names. Each adoption, and
   each decision to write our own, is recorded in `docs/DEPENDENCIES.md` with its reason and
   what was rejected. The licence, advisory and source policy is a configuration file the
   developer owns, enforced over the whole graph by the gate. The KDE libraries follow §13. Until
   a platform joins the gate, a dependency's fitness for it, a KDE library's included, is
   assessed from its own documentation and CI and recorded as a claim; stage 36 tests every
   claim recorded for x64 and stage 62 every claim recorded for Windows, and a dependency that
   fails there is replaced there. To try a candidate on the platforms reached before proposing
   it, a SPEC may use the on-request probe workflow of stage 0 on a scratch branch.
4. **The architecture is followed, and changed only in the open.** A stage that finds the design
   must change proposes the change to the developer first. `ARCHITECTURE.md` is then rewritten in
   place so that it states the current design and nothing else. A measurement that contradicts
   it changes it (§19).
5. **A stage closes on evidence.** Its rows of §17 pass. A new gate is shown to catch a planted
   failure before it is relied on. A stage that adds a parser adds its totality property and fuzz
   target; a stage that adds a view adds the law of views for it; a stage that adds an operation
   adds its three ends to the convergence harness; a stage that adds an effect adds its
   performer and its table tests of `update`. Every test is written the way `docs/TESTING.md`
   says (stage 1); a stage that needs a kind of test the document lacks proposes the addition to
   the developer first.
6. **The wire is checked against real servers.** A stage that adds or changes anything sent or
   received adds live tests against the servers of stage 3, and against the providers its stage
   names, with recorded exchanges from each, and enters every tolerance in the deviations
   register. A server is excused from a live test only by a recorded limitation: its own answer,
   kept in the corpus. Where a stage must break an exchange with a real server, it does so through
   the fault-injecting proxy of stage 3.
7. **Every feature holds at scale.** A stage that touches the read path runs the stall detector and
   the million-message fixture, and records its measurements with the hardware they were taken on.
8. **Current practice is looked up, not remembered.** Rust, Qt Quick, CXX-Qt, Kirigami, Kirigami
   Addons and Blitz move quickly; CXX-Qt is before 1.0, Blitz is a beta, and Addons promises no
   stability. A stage that leans on a language feature, an API, a component or a tool option
   confirms it against current documentation and a build.
9. **The interface is usable by everyone from the start.** From stage 12, every string the user
   sees goes through KDE's `i18n` functions, every control is reachable by keyboard and carries an
   accessible name and role, and no meaning is carried by colour alone. The core never produces
   text for the user: a fault, a refusal, an account's condition and a notification each reach
   the shell as a closed code with typed parameters, and the shell owns every word.
10. **Nothing private is logged or recorded.** Error text and logs never hold message content,
    addresses or credentials (§16). A corpus holds only synthetic material, published test
    material, and exchanges recorded from accounts created for testing, with secrets removed. A
    malformed message met in real use enters a corpus as a synthetic reproduction of its defect.
11. **SPEC before PLAN, PLAN before code.** A stage starts when the stages it needs have closed.
12. **One pull request per stage.** A stage's SPEC, PLAN and work are committed on its own
    branch. When every task has been implemented, reviewed and verified, `just ci`
    runs once on the host. Then the branch is pushed and the pull request raised, and the
    slow group runs once while CI does. A CI failure is
    fixed by updating that pull request. It is merged when CI is green, and the stage closes
    with it.
13. **From stage 35 the developer's data is kept.** Until the pre-release, a database may be
    discarded when its schema changes. From stage 35, every schema change ships a migration and a
    fixture database of the schema it leaves behind, and local-only data is never lost (§8).
14. **A stage starts when every stage in its Needs column has closed** (§5 of this document), not
    merely when its number comes up. From stage 62, Windows is in
    every stage's gate.
15. **Every capability is reachable from the command line.** From stage 17, a stage that adds
    something the user can do adds it to the command-line interface in the same stage, unless it
    is inherently visual, and tests it end to end through the command line, with no Qt present.
16. **Evidence that needs a desktop is taken on one.** What a CI runner cannot show (the
    credential store, notifications, the tray, sleep and wake, how a window looks, installing a
    package) is shown on the macOS host and in arm64 virtual machines, and recorded in the
    stage's pull request as what was done and what was seen. Linux is shown twice wherever the
    desktop matters: on a Fedora-based machine with KDE Plasma and on a Debian-based machine with
    GNOME, both on Wayland. Windows evidence begins at stage 62. x64 is proven by CI; before stage
    36, a stage may also take desktop evidence on the developer's Linux amd64 desktop, and
    says so in its SPEC.
17. **Tests are in two groups, and a live tier.**
    - *The fast group covers everything.* Every crate has fast tests, and a behaviour that only
      a slow test covers is an exception the stage's SPEC names. A fast test runs in-process,
      with no network, no container, no window and no waiting on real time. The whole group
      stays within the budget stage 0 sets.
    - *The slow group holds the rest that needs no server:* any test that takes long,
      integration tests of more than one process, interface tests (anything that creates a
      window), benchmarks and soak runs.
    - *The live tier holds every test that needs a real server or the fault-injecting proxy.*
      Locally only the parts a task touched run, against containers on the host.
    - *`just ci` and CI run the fast group.* On a pull request and on a merge CI runs `ci.yml`
      alone; every other test workflow runs on request and weekly.
    - *An agent implementing or reviewing a task* runs the tests that task added or changed, and
      the whole fast group. It does not run the slow group. It starts on the host the
      servers its task touches and runs their checks, but not the whole live tier.
    - *The slow group runs once per stage,* at its end, on the Linux amd64 desktop, and in CI weekly
      and on request. After a failure only what failed runs again.
    - *The live tier, fuzzing and mutation run only in CI,* weekly and on request, where they cover
      everything. No stage waits for them; what they find is fixed in the work under way.
    - *Every stage adds to all of them,* in the task that adds the behaviour: fast tests, the full
      version of each test cut short for the fast group, a property for each law, a fuzz target for
      each reader of untrusted bytes, and a live check for each exchange with a server. A new crate
      joins mutation and coverage. A stage opens by reading the last weekly runs, and takes their
      failures and real gaps into its work.
18. **Standards are found and followed.** A stage's SPEC names every published standard that
    bears on its work: RFCs, ISO and IEC standards, W3C and Unicode specifications, the
    freedesktop.org specifications, and each platform's own guidelines. The stage implements what
    they say. Nothing of our own is invented where a standard exists. Where the project must
    depart from one, the departure is put to the developer and entered in `docs/REGISTER.md`
    with its reason; the deviations register records the servers' departures, not ours. `docs/STANDARDS.md` records each standard, the stage that implements it and
    how far; texts whose licence allows it are kept in the repository.
19. **The interface follows current practice.** The KDE Human Interface Guidelines are the
    authority on design (§13). From stage 12, a stage with interface work designs it against
    `docs/INTERFACE-PRINCIPLES.md` (stage 11) and the guidelines as they then stand; where they
    are silent, it cites the wider current practice it follows. A departure from the guidelines
    is put to the developer and entered in the register with its reason. The stage's SPEC shows
    the design in pictures before it is built, and the developer looks at what was built, on
    macOS and on both Linux desktops, before the stage closes.
20. **Accessibility is complete in every stage, as far as the toolkit allows, and is not added
    at the end.** The target is the current Web Content Accessibility Guidelines at level AA, as
    EN 301 549 applies them to desktop software: WCAG 2.2 and EN 301 549 V4.1.1. A stage with
    interface work closes only when its windows are operated by keyboard alone, give every
    control of ours a name, a role and a state that assistive technology can read, honour the
    system's text size, contrast and motion settings, and pass the automatic checks, which
    inspect what is exposed without a screen reader. Where a Kirigami or Addons component leaves
    a control unnamed and QML can name it, the stage names it. Where Qt Quick, Kirigami or Blitz
    cannot meet the target, the stage does not work round it in C++ or with machinery of its
    own: the gap is put to the developer and entered in the register (rule 23). Testing with
    screen readers themselves is deferred until after 1.0; nothing may be built in a way that
    such testing would have to undo.
21. **Every language and script.** Text is Unicode from the wire to the screen. Nothing assumes a
    script, a direction, a word boundary or a length. Right-to-left and mixed-direction text, CJK
    text and its input methods, combining sequences and emoji are handled by design. Sorting,
    searching, dates, numbers and plurals follow the user's locale through the Unicode standards
    and KDE's translation system, not rules of our own. From stage 12, the slow group runs every
    window under a pseudo-locale, a right-to-left locale and a CJK locale.
22. **Security is designed in.** `docs/THREAT-MODEL.md` (stage 4) says what is protected and from
    whom. A stage's SPEC adds its threats and how each is met, drawing on OWASP's verification
    standard and its guidance for desktop applications where they apply, and on the security
    considerations of the standards it implements. Every default is the safe one; a weaker
    setting is the user's explicit choice. Whatever reads untrusted bytes is fuzzed. No string
    the program did not write itself reaches a QML item that interprets rich text (§13). The run at a stage's end (rule 12) includes a review of the stage's changes
    against the threat model.
23. **The register is kept true.** `docs/REGISTER.md` holds the accepted gaps in the toolkit,
    the departures from the KDE guidelines and the shim's files (§4). A stage that meets a gap,
    proposes a departure or needs a shim file brings it to the developer and, once accepted,
    enters it with the version it was seen on, what the user loses and what would close it. When
    a pin of Qt, KDE Frameworks, Kirigami Addons, CXX-Qt or Blitz moves, whether by Renovate or by
    a stage, every entry tied to that library is tested again before the next stage closes, and
    the entries whose cause has gone are removed, with any work-around or shim file they
    justified. Nothing holds a pin back so that the register need not be tested.
24. **What differs by platform is listed.** A stage that adds something whose mechanism differs
    by platform (a path, a durable write, a credential store, a notification, the confinement of
    the helper, a browser redirect) puts it behind a port (§18). Its SPEC says how each platform
    not yet in the gate would implement it, on paper, so that no mechanism is designed for
    Unix-like systems alone. `docs/PLATFORMS.md` lists each port with the stage that added it
    and what each platform uses; stages 36 and 62 work through that list.

## 5. Stage map

"Owns" names the rows of the architecture's verification table (§17) a stage first makes pass, or
the feature area of §2 of this document it delivers.

| # | Stage | Needs | Owns |
| --- | --- | --- | --- |
| | **Foundation** | | |
| 0 | Build and gate | — | Layer direction; no `unsafe`, Qt or C++ outside their crates; QML is sound; the shim is sound; the QML engine has no network; dependencies are known and licensed |
| 1 | Testing method and foundational libraries | 0 | — |
| 2 | Verification toolkit | 1 | The mechanisms for properties, fuzzing, golden files, benchmarks and synthetic mail |
| 3 | Test servers | 2 | Backends read real servers (the harness and the corpus) |
| 4 | Security baseline | 0 | Security (the bar) |
| | **Mechanisms, on a fake backend** | | |
| 5 | Domain | 2, 4 | Domain has no effects; closed sets are handled exhaustively |
| 6 | Item models in QML | 5 | Item models obey Qt's contract; the GUI thread never waits (the detector) |
| 7 | Store | 5 | The store survives a crash; every past schema opens |
| 8 | Live views | 7 | The law of views |
| 9 | Kit and core | 5 | The core is right; the core is deterministic; nothing but plain data crosses the core's edge; kit and core have no effects |
| 10 | Runtime and shell objects | 6, 8, 9 | Every effect has a performer |
| 11 | Interface principles | 4 | Interface practice, accessibility and languages (the bar) |
| 12 | Application shell | 10, 11 | The interface behaves; interface practice, accessibility and languages (the checks) |
| 13 | Commands and pending state | 12 | — |
| 14 | Backend contract and pulling | 13 | The engine converges (pulling) |
| 15 | Outbox replay | 14 | The engine converges (pushing); a message is never sent twice (the harness) |
| 16 | Blobs | 15 | The store survives a crash (files) |
| 17 | Headless mode and command line | 16 | Headless |
| | **Mail on JMAP** | | |
| 18 | Accounts and credentials | 17 | Accounts (credential store) |
| 19 | JMAP: connection and mailboxes | 3, 18 | Backends read real servers (first use) |
| 20 | JMAP: message list | 19 | The GUI thread never waits (a million real rows) |
| 21 | MIME | 5 | Parsers are total |
| 22 | Message generation | 21 | Parsers are total (round trips) |
| 23 | Reading: plain text | 20, 21 | Reading |
| 24 | HTML helper | 4, 10 | A panic in the HTML engine is contained |
| 25 | Reading: HTML | 23, 24 | Reading (HTML, remote content) |
| 26 | Attachments | 23 | Reading (attachments) |
| 27 | Organising | 23 | Organising |
| 28 | Composing and drafts | 22, 27 | Writing |
| 29 | Sending | 28 | A message is never sent twice (JMAP) |
| 30 | Rich-text composing | 25, 29 | Writing (rich text, spell checking) |
| 31 | Staying current | 27 | Staying current (push, the download policy) |
| 32 | Notifications and tray | 31 | Staying current (the desktop) |
| 33 | Search | 23 | Organising (search) |
| 34 | Conversations | 27 | Reading (conversations) |
| 35 | JMAP compatibility pass and pre-release | 25–34 | Backends read real servers (JMAP, complete) |
| | **A second architecture** | | |
| 36 | x64 on Linux | 35 | Platform (x64) |
| | **IMAP and SMTP** | | |
| 37 | IMAP: connection and mailboxes | 36 | Backends read real servers (IMAP) |
| 38 | IMAP: synchronising messages | 37 | The engine converges (IMAP) |
| 39 | IMAP: writes | 38 | Organising (IMAP) |
| 40 | SMTP submission | 39 | A message is never sent twice (SMTP) |
| 41 | IMAP: staying current | 38 | Staying current (IDLE) |
| 42 | IMAP: search and conversations | 38 | Organising and reading (IMAP) |
| 43 | OAuth2 and autodiscovery | 40 | Accounts (complete) |
| 44 | Provider compatibility pass | 39–43 | Backends read real servers (IMAP and SMTP, complete) |
| | **Filters** | | |
| 45 | Server-side filters and vacation | 44 | Filters (server) |
| 46 | Client-side rules | 45 | Filters (client) |
| | **Contacts, calendar and tasks** | | |
| 47 | Contacts: the family | 36 | Contacts |
| 48 | Contacts over JMAP | 47 | Contacts (JMAP) |
| 49 | DAV and CardDAV | 48 | Contacts (CardDAV) |
| 50 | Contacts in mail | 48 | Writing (address completion) |
| 51 | Calendar: events, recurrence and time | 36 | Calendar (data) |
| 52 | Calendar: views and editing | 51 | Calendar (interface) |
| 53 | Calendar over JMAP | 52 | Calendar (JMAP) |
| 54 | Calendar over CalDAV | 49, 53 | Calendar (CalDAV) |
| 55 | Invitations | 54 | Calendar (invitations) |
| 56 | Reminders and availability | 54 | Calendar (reminders, free and busy) |
| 57 | Tasks | 54 | Tasks |
| 58 | Collaboration compatibility pass | 44, 50, 55–57 | Backends read real servers (contacts, calendar and tasks, complete) |
| | **Security** | | |
| 59 | OpenPGP | 44 | Security (OpenPGP) |
| 60 | S/MIME | 59 | Security (S/MIME) |
| | **The last features and the last platform** | | |
| 61 | Import, export and printing | 44 | Platform (files, printing, `mailto:`) |
| 62 | Windows | 46, 58, 60, 61 | Platform (Windows) |
| | **Release** | | |
| 63 | Accessibility | 62 | Platform (accessibility) |
| 64 | Translation | 63 | Platform (translation) |
| 65 | Performance and robustness pass | 64 | The GUI thread never waits (the whole program); every past schema opens (complete) |
| 66 | Security audit | 65 | Security (complete) |
| 67 | Packaging and 1.0 | 66 | Platform (packages) |

**Milestones.** What the developer can do once the named stage closes.

| After | The program |
| --- | --- |
| 0 | Opens a Kirigami window from a Rust `main` on macOS and Linux, with the whole gate running |
| 6 | Scrolls a million synthetic rows in a Qt Quick list |
| 12 | Shows the application's frame, driven by the core, on a fixture |
| 16 | Shows a fake account of a million messages, changed by commands, online and offline |
| 17 | Does the same from a terminal, with no window |
| 23 | Reads the developer's own mail from a JMAP server |
| 29 | Sends mail |
| 35 | Is in daily use on JMAP, on the developer's own machine |
| 36 | Is built and tested on Linux on x64 as well |
| 44 | Does all of the above on IMAP and SMTP accounts, the large providers included |
| 58 | Holds contacts, calendars and tasks, on every kind of account |
| 62 | Runs on Windows |
| 67 | Is released as 1.0 |

## 6. Stages

Each entry says what the stage is for, what it delivers, what its SPEC must assess among existing
tools and libraries, where it stops, and when it closes. "Closes when" adds to rule 1; it never
replaces it. "Assesses" names questions, not answers. An entry may have a line "Removes", which
names each placeholder and scaffold the stage deletes; a stage does not close while one it owns
remains in the tree.

### Foundation

#### 6.0 Build and gate

Designed in `2026-12-08-stage-00-build-and-gate-design.md`.

- **For:** a repository in which every later stage can run the whole gate from its first commit,
  and the proof that the pivot's stack stands up on both platforms.
- **Delivers:**
  - the Nim skeleton removed, and with it every Nim tool and file; in the same change, the
    principles moved into `AGENTS.md`, with `CLAUDE.md` a link to it (§19);
  - a Cargo workspace holding the crates of §6, each with the minimum that builds; the protocol
    crates arrive with their stages. One thread crosses every unit: a QML item calls a shell object,
    which sends an event to one plain thread; the core returns effects; the router hands them to a
    service and to the render helper, started and answered over its pipe without Blitz in it yet;
    the fields that changed return to the GUI thread through CXX-Qt's queue and reach QML. The
    command line drives the same handle with no Qt linked;
  - the build of §13: Cargo alone for our code; Qt and the KDE libraries pinned, and refused when
    they are not the pinned ones;
  - a Rust `main` that performs the start-up sequence of §13 and stops with a clear error when
    the style it asked for is not in force; each KDE function it needs declared in Rust and
    called on both platforms; one `Kirigami.ApplicationWindow`;
  - the shim crate with its one expected file, the network factory that refuses every request,
    entered in the register, and the test that the QML engine has no network, from an image item
    and from rich text;
  - the measured configuration: rustc's lints and Clippy's groups, starting from Appendix A of
    the pivot design with the six lints on trial first; the formatter; the documentation lints
    and the dependency policy; `qmllint` with its warnings as errors, against Kirigami's and
    Addons' imports and our own types, and `qmlformat`; the shim's compiler warnings as errors
    and `clang-format`; Oxlint, with its type check, and Oxfmt for the scripts; what is
    excluded for CXX-Qt's generated code, and how narrowly;
  - `docs/ANALYZER-CONFIG.md`, to the standard of the .NET project's: decisions, versions, the
    files, each exclusion with its reason, the gate, what is not enforced, pitfalls, and a
    verification log;
  - the guarantees the build can already give: the dependency graph checked against §6,
    `unsafe` forbidden outside the shell and the shim, Qt and CXX-Qt absent outside those two,
    the effectful standard-library APIs banned in the pure crates, wildcard arms on our own
    enums refused, no suppression in source, our QML compiled into the binary, the QML debugger
    absent from release builds, and the program built to abort on panic;
  - the measurements §19 assigns to the first stage: what a panic does at the boundary CXX-Qt and
    the shim draw; cold start to first frame, and memory, with the KDE stack loaded; the macOS menu
    bar and light mode, seen by eye; each recorded with the hardware it was taken on;
  - `mise.toml` as the one place a tool version is written, with every other pin checked against
    it; a `Brewfile` for what Homebrew provides; locked dependencies;
  - the test runner and the two test groups of rule 17: how a test is marked slow, recipes that
    run the fast group, the slow group and both, and time limits the runner enforces;
  - a `justfile` whose `ci` recipe is mirrored job for job by a CI workflow on macOS and Linux,
    both on arm64; a workflow that runs the slow group on request; and an on-request probe
    workflow that builds a scratch branch on the same two, for later stages;
  - REUSE compliance with an inline SPDX header on every code file; workflow linting and pinning;
    a secrets scan over the whole history; Renovate, moving every pin and merging what CI
    passes, and a daily check that it has not stalled;
  - `docs/STANDARDS.md`, the register of every standard the project implements, with the stage
    that implements it and how far (rule 18);
  - `docs/PLATFORMS.md`, the list of everything that differs by platform, begun with what
    stage 0 itself meets (rule 24);
  - `AGENTS.md` carrying the rules of §4 of this document, and a README that describes what is
    there.
- **Assesses:** the Rust edition and toolchain policy; how Qt and the KDE libraries reach each CI
  runner and the host, and how all are kept on one version; how Cargo finds them; KDE's Rust
  bindings against declarations of our own (§13); which of the accepted libraries the thread needs
  this early; each lint, one conflict at a time; `qmllint`'s own options for the two findings of the
  spike (§17); how far a window can be tested with no display; the dependency-policy tool; the test
  runner.
- **Stops at:** no mail, no store schema, no real core; no library beyond those approved with
  its design. The window proves the stack and nothing else. x64 and Windows are not built.
- **Closes when:** `docs/ANALYZER-CONFIG.md` describes both platforms as measured; a planted
  violation of each kind (a Rust lint, a `qmllint` warning, an unformatted file in each
  language, a dependency against the policy, a crate edge against §6, `unsafe` or Qt outside its
  crates, a C++ file outside the shim, a suppression in source, a missing licence header, an
  unpinned action, a secret, a fast test over its limit) fails the gate; the program starts with
  the Breeze style in force on both platforms and refuses to start without it; CI is green on
  both. The Linux evidence is taken without a display, by the slow group in a plain arm64 Linux
  machine on the host and by the gate on the Linux runner; a Linux desktop is first looked at in
  stage 12.

#### 6.1 Testing method and foundational libraries

- **For:** deciding once, under a gate already trusted, how the project does what every crate
  does, before any layer grows habits of its own.
- **Delivers:**
  - a strategy for each area that crosses the crates, as a short living document in `docs/`
    linked from `AGENTS.md`: errors, domain modelling, parsing, async and concurrency, storage
    access, diagnostics, data, security primitives and testing; each with its rules, the shape
    of the code, the libraries it stands on and what is not used;
  - `docs/TESTING.md`, the testing strategy, tried on a build: the kinds of test and the tool
    for each, in Rust and for QML; how a property is written, reproduced and kept; where
    fuzzing applies and how; how time, randomness, the file system and the network are
    controlled; what makes a test good here; and how the strength of the tests is measured;
  - `docs/DEPENDENCIES.md`: the criteria rule 3 judges a candidate by; every library decided,
    with where it may be used and what its first user must add and prove; the shell's Qt
    modules and KDE libraries, each with its purpose; and how a later stage records what it
    adopts.
- **Assesses:** for each area, the libraries the Rust and Qt communities have settled on,
  judged against the architecture and by a trial build under the gate, not by popularity. It
  begins by reading Renovate's first run.
- **Stops at:** the harnesses, recipes and workflows, which are stage 2's, and at the
  manifests: a test tool is shown by one real test on stage 0's code, and every other library
  joins a manifest when a stage first uses it.
- **Closes when:** the developer has decided each library; each test tool with code to test
  in stage 0's crates is shown working under the configuration by one real test; the developer
  approves `docs/TESTING.md` and `docs/DEPENDENCIES.md`.

#### 6.2 Verification toolkit

- **For:** the mechanisms `docs/TESTING.md` designs, built once and proven before the layers
  rely on them.
- **Delivers:** on the libraries stage 1 chose:
  - property-based testing in two groups, few cases in the fast group and many in the slow
    one;
  - coverage-guided fuzzing on Linux, with its own recipe and on-request workflow, its corpus
    and its past crashes kept in the repository and replayed on the stable toolchain in the
    fast group;
  - a test-support crate for what several crates' tests share: one test per file of a
    directory, shared generators, and the runner of the foreign oracle;
  - golden-file comparison, for text a person reads and for bytes that must be exact;
  - a deterministic generator of synthetic mail, structured and well-formed, up to a million
    messages, which depends on no crate of ours: each message as raw bytes and as the plain
    record of metadata it was made from, so that the store can be loaded before a MIME parser
    exists and stage 21 has an oracle;
  - a check of generated mail by a parser from outside Rust, run as a separate program in the
    slow group, which stages 21 and 22 reuse;
  - a benchmark harness that records each result with the machine, toolchain and commit it
    was taken on, and compares two records;
  - recipes for coverage and mutation, mutation of a stage's own changes at its end, and a
    scheduled workflow that runs both as measurements.
- **Assesses:** what each mechanism needs beyond stage 1's tools. Where building a harness
  shows a choice of stage 1 to be wrong, the change is proposed to the developer and
  `docs/TESTING.md` is rewritten in place.
- **Stops at:** the mechanisms and one real use of each. The Qt-side mechanisms belong to
  stages 6 and 12, and the controllable clock to stage 14.
- **Closes when:** each mechanism catches a planted defect of the kind it exists for.

#### 6.3 Test servers

- **For:** real servers to test against, and a corpus of what they actually send.
- **Delivers:**
  - six servers in containers at pinned releases that Renovate moves: Stalwart, Cyrus, Apache
    James, Dovecot, Radicale and Baikal, with a sink that holds every message they send;
  - the same seeded accounts on each: generated mail, a calendar, an address book and a Sieve
    script, written through the protocols;
  - recipes to start, stop, reset and inspect each, and a file per server that tells a test
    its addresses and credentials;
  - a corpus of recorded exchanges in WARC, one to a file, naming the server and release each
    came from, taken again and compared by the live tier, with a reader for tests;
  - the deviations register, as data, tied to the corpus in both directions by a fast test;
  - a fault-injecting proxy, shown to break an exchange before, during and after each
    direction of it;
  - an account of a million messages on Stalwart, seeded from stage 2's generator, on the
    macOS host;
  - the live tier: its recipe, and a workflow that runs it on request and weekly.
- **Assesses:** which servers stand beside Stalwart for each protocol; existing
  fault-injecting proxies; formats for a recorded exchange.
- **Stops at:** no client code, and no Rust that reaches a server. The servers are exercised
  with plain protocol tools.
- **Closes when:** from a clean machine, one recipe brings every server up and each answers a
  seeded account over every protocol it is listed for.

#### 6.4 Security baseline

- **For:** the security bar, set before anything is built that must meet it (rule 22).
- **Delivers:**
  - [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md): what is protected, who attacks (a hostile
    message, the network, another user's program on the machine, a compromised dependency), who
    is trusted (the user's own servers among them), where the trust boundaries lie, and what is
    stated as not defended;
  - in the same document, the security requirements later stages are held to, each naming its
    stage, drawn from OWASP's verification standard and its standard for thick clients where
    they apply, and from the security considerations of the protocols' own standards;
  - the decisions later stages depend on: transport security and certificate handling, what
    rests where, where a secret may exist, what may be logged, and what the QML engine and the
    HTML helper are each denied;
  - `SECURITY.md`, saying how a vulnerability is reported;
  - the review checklist an agent applies at each stage's end.
- **Assesses:** published threat models and past vulnerabilities of mail clients and of QML
  applications, as input.
- **Stops at:** mitigations that belong to later stages; and hardened builds, the bill of
  materials and vulnerability checks on the native libraries, which a later stage owes before
  the 1.0 release (below).
- **Closes when:** the developer approves the threat model, and every requirement names a stage.

#### Owed by a later stage, before the 1.0 release

A separate project, `zganda-platform`, builds the Qt and the KDE libraries that macOS and Windows
link, and publishes them with a software bill of materials. What zganda itself still owes is four
items, none of them done:

- hardened builds, measured into `docs/ANALYZER-CONFIG.md`, and a check that hardening took effect;
- a software bill of materials;
- known-vulnerability checks on the Qt and KDE pins;
- two planted failures, a dependency with a known vulnerability and a build with hardening removed,
  each failing the gate.

All four stay zganda's. The stage that does them is given its place here when it is written, before
the 1.0 release.

### Mechanisms, on a fake backend

These stages build what §7 to §13 describe, once, with no real server. Each widens the thread
stage 0 laid through the units.

#### 6.5 Domain

- **For:** the vocabulary every other crate speaks (§7).
- **Delivers:** identifier types and `ServerRef`; the notion of an entity kind; change sets, view
  definitions and diffs; commands and operations as plain values; open registries with the raw
  value kept; distinct forms for absent, empty and unknown; the first mail entities (account,
  mailbox, message metadata, keyword, thread, identity); the two strictness paths, for what the
  user typed and for what a server sent; text as Unicode, compared, normalised and segmented by
  the Unicode standards' rules; internationalised addresses and domain names.
- **Assesses:** small pure helper libraries (dates, Unicode text, collections) against the
  standard library.
- **Stops at:** message bodies and MIME (stage 21); contacts, calendar and tasks (stages 47 to 57).
- **Closes when:** properties hold for every parser and constructor; an invalid value cannot be
  built from outside the crate; the crate has no effectful dependency.

#### 6.6 Item models in QML

- **For:** carrying views to Qt Quick as ordinary item models (§9, §13). A million rows in a Qt
  Quick list over a Rust-defined model is the least-proven part of the stack, so it is proven
  first, on synthetic diffs, before the store and the live views are built to feed it.
- **Delivers:** a Rust-defined list model that replays diffs between Qt's begin and end calls,
  never emits `layoutChanged`, and answers `data()` without waiting; the bounded row cache and
  placeholder rows; the model that arranges flat rows naming their parent into a tree; record
  and aggregate objects; coalesced delivery to the GUI thread; Qt's model tester, declared from
  Rust; the 16 ms stall detector in test builds; a generator of diff sequences that obey the
  law of views (§9), which stage 8 reuses as its reference; a `ListView` whose delegate, of one
  height, the desktop style draws, over a million rows, and the view that shows the tree, each
  measured: scrolling, jumping to a row, the frame times of both, what the view keeps per row,
  and what the desktop style costs when it paints a delegate.
- **Assesses:** what CXX-Qt's current release offers for item models and threading, and what, if
  anything, would need a shim entry; Kirigami's and Addons' delegates and list components
  against the measured budget; how Qt Quick exposes a list and a tree to assistive technology
  at the pinned version (§17).
- **Stops at:** the store and live views (stages 7 and 8); the core and its view model (stages 9
  and 10). The window shows a synthetic list and a synthetic tree only.
- **Closes when:** the model tester passes under random diffs; a million rows scroll and jump
  with no stall reported; `ARCHITECTURE.md` records the measured costs, and the register records
  what assistive technology is and is not given. If the measurements contradict §9, the design
  changes here (rule 4), before anything is built on it.

#### 6.7 Store

- **For:** durability, and the one place SQL lives (§8).
- **Delivers:** the database, its settings and numbered forward-only migrations; the single writer
  and the readers; transactions that publish one change set each, in commit order; the sync cursor
  committed with the changes it covers; server-held and local-only data kept apart; refusal of a
  database newer than the program; a loader that fills a database from the metadata records of
  stage 2's synthetic mail, for the benchmarks of later stages.
- **Assesses:** the SQLite binding and how SQLite itself is built and shipped; how queries are
  written and checked.
- **Stops at:** live views (stage 8), the outbox (stage 13) and blob files (stage 16).
- **Closes when:** tests that stop the writer at every step of a transaction reopen to a committed
  state; a fixture database migrates in CI, which proves the mechanism (the fixtures that are
  kept begin at stage 35, rule 13); a million-message fixture loads within a recorded time.

#### 6.8 Live views

- **For:** the only way the interface reads data (§9).
- **Delivers:** list, record and aggregate views defined by values; diffs (inserted, removed,
  moved, changed, reset); the way a view is kept current, chosen and measured; rows fetched by
  identifier off the caller's thread; opening and closing at no standing cost; a flat view whose
  rows name their parent, for small hierarchies.
- **Assesses:** incremental maintenance against re-running and comparing; what SQLite offers for
  noticing changes.
- **Stops at:** Qt. Views are exercised from Rust tests; stage 10 joins them to the models of
  stage 6.
- **Closes when:** the law of views holds under property tests of random change sequences; a
  million-row view opens, and absorbs one change, within recorded budgets.

#### 6.9 Kit and core

- **For:** the pure half of the Elm loop (§12), proven before a thread or a Qt object exists
  that could hide a fault in it.
- **Delivers:** `zganda-kit`: `App`, `Command` as data, the three operation kinds, pending
  replies kept under identifiers, streams that end explicitly from either side, `map_event` and
  `map_effect`, the trait bounds that keep everything at the core's edge plain data, and the
  test helpers. `zganda-app`: the first `Event`, `Model`, `ViewModel` and `Effect`, those the
  fixtures need; `view` after every `update`, with the comparison that yields the changed
  fields; one flow of several steps written as states in the model.
- **Assesses:** whether writing `Effect` and the test helpers by hand proves heavy enough to
  want a macro, and what exists for it; how the view model's comparison is written without
  repetition.
- **Stops at:** threads, the router and Qt (stage 10). Nothing here performs an effect.
- **Closes when:** table tests of `update` pass with no thread, no mock and no clock; one
  recorded sequence replayed twice gives the same models, effects and view models; an event
  holding a closure or a lock is refused by the compiler; neither crate has an effectful
  dependency, and the kit does not depend on the domain.

#### 6.10 Runtime and shell objects

- **For:** the composition root, and the view model's way to the screen (§12, §13, §15).
- **Delivers:** the core's thread and its inbox; the router as one exhaustive `match`; the trait a
  shell implements, to take the view model's changes and to give each view its outlet; the lookup
  thread, which answers the core's questions to the store, and the store's read of an account's
  mailbox by role; the runtime that starts, connects and stops every part in order, and the handle a
  shell holds; the data directory; the store's form for Windows, where CI builds and starts the
  programs; shell objects whose properties are written only from a difference in the view model, and
  whose invokable methods post one event and return; live views opened and closed by notify effects,
  and an item model joined to a view's outlet when the change that names the view arrives; the
  measured delay of the hop between the GUI thread and the core's thread; switching the message list
  between mailboxes in a window within 16 ms at every pixel ratio, where stage 6's synthetic page
  took up to 27 ms to open in a window at high pixel ratios (its records in `benchmarks/`, marked
  `over_budget`); and two figures stage 8 left to the stage that joins the views to the models, each
  at a million messages: the time from asking for rows to their arrival while another list opens,
  which the one views thread makes wait (46.8 ms in stage 8's record, on the store alone), and what
  a `Changed` that covers a whole list costs in `zganda-models`, which looks at every identifier of
  the range.
- **Assesses:** channel and thread primitives; how a property set from the view model is
  declared through CXX-Qt without repetition.
- **Removes:** the placeholder core of `zganda-app` with its tests; the loop in `zganda-runtime`
  that runs it; `PlaceholderService` in `zganda-engine`; the placeholder page, its shell object's
  press and answers, and their tests in `zganda-shell`; the command line's placeholder exchange;
  `synthetic.rs` and `synthetic_views.rs` in the shell, which stand where the store's readers will;
  the words "still a placeholder" from `zganda-runtime`'s description; those on the placeholder core
  in `zganda-app`'s; the command line's description in `crates/cli/Cargo.toml`; `zganda-app`'s
  `insta` entry; the runtime's call to the helper; and the check that the helper is beside the
  program, with the functions that find it.
- **Stops at:** real features. The events are those the fixture list and tree need.
- **Closes when:** a whole-core test drives the handle with no Qt present; a commit in the store
  repaints one row of the list on screen; an effect added without a performer fails the build; a
  property set to an equal value emits no signal; start-up and shutdown leave no thread behind, in
  the order §15 fixes.

#### 6.11 Interface principles

- **For:** deciding how zganda looks and behaves before a window is built, in a form the developer
  can judge by looking (rules 19 to 21).
- **Delivers:**
  - `docs/INTERFACE-PRINCIPLES.md`: how the KDE Human Interface Guidelines apply to a three-pane
    mail client, each principle with its source; where the guidelines are silent, the wider
    current practice followed, with its source; each departure, proposed to the developer and
    entered in the register;
  - the arrangement of windows, pages and panes, navigation, and the keyboard model, with it whether
    moving in the mailbox tree selects (in stage 10's window the arrows move the cursor, and Enter
    and Space select);
  - which Kirigami and Addons components serve each part, and where one of our own would be
    needed and why (rule 3);
  - the accessibility standard and level the program meets, the checks every window passes, and
    what Qt Quick cannot expose at the pinned version;
  - the requirements of language and script: mirroring for right-to-left, CJK text and input
    methods, text that grows in translation, fonts and their fallbacks;
  - how security and privacy states are shown, from stage 4's model;
  - wireframes of the mail windows, the composer, account set-up and settings;
  - the checklist a reviewing agent applies to every later stage's interface.
- **Assesses:** the guidelines themselves, and how far Kirigami and Addons carry them without
  help; KDE's own applications and established mail clients, for what to keep and what to
  avoid; tools that inspect what Qt Quick exposes to assistive technology; a way of making and
  keeping wireframes.
- **Stops at:** no code. Contacts, calendar and tasks are designed in their own stages, under these
  principles.
- **Closes when:** the developer approves the document and the wireframes; every principle cites
  its source; the checklist is specific enough for an agent to fail a design with it.

#### 6.12 Application shell

- **For:** the frame every later feature is placed in (§13).
- **Delivers:** the main window as a `Kirigami.ApplicationWindow`, with its pages and panes, as
  `docs/INTERFACE-PRINCIPLES.md` (stage 11) decides them, on `kirigami-app-components` and
  KItemModels, starting from what its checklist found in stage 10's window
  (`docs/superpowers/research/stage-11/trial/result.md`); the user's way to ask for another
  window, over the windows the shell already
  shows, and another look at the opening of a second window, which holds the loop for up to 122 ms on the Linux amd64
  desktop, within the limit of 150 ms; actions, shortcuts and menus, with the macOS menu bar
  confirmed by eye; state that only a QML item needs, kept there; banners and dialogs driven by the
  view model; the user's way to ask again for a view that failed; the effects only the shell can
  perform (file dialogs, opening a link); the closed codes by which the core's faults and conditions
  reach the shell's own words; the user's way to see and share the log, on the library stage 1
  chose, with the first log lines, each fault logged where it becomes a code, and their sinks; what
  the user is shown after a crash; Breeze in light and dark; the conventions of rules 9 and 19 to
  21, with their checks as tests on Qt Quick Test: the translation catalogue loaded, every window
  run under a pseudo-locale, a right-to-left locale and a CJK locale, and the automatic
  accessibility checks; cold start and memory measured again.
- **Assesses:** Kirigami's and Addons' components for each part of the frame; what the KDE stack
  offers for window state and crash reports against small additions.
- **Stops at:** anything about mail. Panes hold the fixture views.
- **Closes when:** headless tests drive the shell by keyboard alone; a second window opens and
  closes without disturbing the first; a planted fault reaches the user as a banner; a planted
  untranslated string, a clipped label and an unnamed control each fail a test; the developer
  has looked at the shell on macOS and on both Linux desktops.

#### 6.13 Commands and pending state

- **For:** the local half of every change (§10).
- **Delivers:** accepting a command as one transaction, submitted by the core as a request;
  application settings as the first local-only data, changed by the first command, with their
  settings pages; the outbox as
  local-only data; the pure expansion of a command into operations; what the user sees computed
  as the server's last known state with pending operations on top, in every view; operations
  that refer to content and never own it.
- **Assesses:** Addons' components for settings pages. Nothing else external is expected; the
  SPEC confirms it.
- **Stops at:** carrying operations to a server (stage 15).
- **Closes when:** a command changes the fixture views with no backend present, survives a
  restart, and the law of views still holds with pending operations in play.

#### 6.14 Backend contract and pulling

- **For:** the seam protocols plug into, and the engine's reading half (§11).
- **Delivers:** one trait per kind of service; a scriptable fake backend; the engine's task tree per
  account; scheduled pulls applied with their checkpoint in one transaction; the translation between
  server references and local identifiers; each account's condition as a value, reaching the core
  through a stream, whose performer takes one of a fixed number of permits before it sends to the
  core's inbox; the clock port with its system implementation, its hand-advanced fake and the
  contract suite both pass; the secrets port; back-off and concurrency limits.
- **Assesses:** how asynchronous traits are best written in current Rust; what of Tokio's
  ecosystem the engine needs beyond Tokio itself.
- **Removes:** `PlaceholderBackend` in `zganda-backend`; the words "still a placeholder" from the
  backend's description.
- **Stops at:** pushing (stage 15) and blobs (stage 16).
- **Closes when:** under scripted and generated server histories with injected faults and a
  controlled clock, the store converges on the fake server; one account failing never stops
  another.

#### 6.15 Outbox replay

- **For:** the engine's writing half (§10, §11).
- **Delivers:** operations replayed in order per account; the three ends (applied, refused,
  unknown); an applied entry kept until the store holds server state that includes it; dependent
  operations refused or held with the one they depend on; unknown ends settled by evidence or by
  the user; the delay that makes undo possible.
- **Assesses:** nothing external is expected; the SPEC confirms it.
- **Stops at:** any real protocol's evidence for an unknown end.
- **Closes when:** the harness breaks the exchange at every point of every operation and the
  visible state never steps back, nothing is lost, and a send is never repeated on a guess.

#### 6.16 Blobs

- **For:** bodies and attachments as files beside the database (§8).
- **Delivers:** blob files named by the store, durable before the row that names them; the sweep
  of unnamed files; "not yet local" as a state in record views; fetching through the contract,
  streamed to disk; the first download policy; local-only blobs for content the user wrote.
- **Assesses:** how durable file writes are done correctly on each platform.
- **Stops at:** interpreting a blob's content.
- **Closes when:** crash tests at every step leave no row naming a missing file and no file that
  survives a sweep unnamed; a blob larger than any buffer is fetched with bounded memory.

#### 6.17 Headless mode and command line

- **For:** a second shell, which proves that the core needs no interface (§6), and a way to
  drive every later feature end to end without Qt.
- **Delivers:** `zganda-cli` on the runtime handle, with no Qt linked, implementing the shell's
  effects as a terminal can; a headless mode that keeps accounts synchronised with no window;
  the way a second invocation reaches the instance that holds the store, whether that instance
  is headless or has windows; output for people and for scripts; exit codes; verbs for
  everything stages 5 to 16 can do.
- **Assesses:** argument-parsing and output libraries; local inter-process mechanisms on each
  platform; how each platform's service manager starts and stops a headless instance.
- **Removes:** the command line's one exchange, which prints the phase and the number of windows.
- **Stops at:** anything the mechanisms cannot yet do. Later stages add their verbs (rule 15).
- **Closes when:** the fake account is synchronised, listed and changed from a terminal with no
  display present; a command issued while another instance runs reaches that instance, and the
  store still has one writer; scripted output is locked by golden files.

### Mail on JMAP

Each stage from here adds one capability across every layer it needs, against the developer's own
kind of server.

#### 6.18 Accounts and credentials

- **For:** accounts the user can add, change and remove.
- **Delivers:** the account model and its services as local-only data; the account pages; the
  secrets port implemented on the credential store of macOS and of Linux; the "needs
  credentials" condition and its prompt, in a window and in a terminal; an account added while
  the program runs shown by the core, and its inbox once known, with no restart.
- **Assesses:** a credential-store library, KDE's among the candidates, against direct platform
  calls; it must serve the command line, which links no Qt.
- **Stops at:** any real protocol. The stage is proven on the fake backend.
- **Closes when:** a secret is shown never to reach the database, a log or an error; removing an
  account removes its data and its secret.

#### 6.19 JMAP: connection and mailboxes

- **For:** the first real backend, at its narrowest.
- **Delivers:** the JMAP crate: the session resource, discovery from a domain, authentication,
  request and response handling with its limits; mailboxes pulled and kept current; the mailbox
  tree, arranged from a flat view; unread counts as aggregate views, the first shown by stage 6's
  count object.
- **Assesses:** the HTTP and TLS stack, which every later HTTP protocol will share; JSON handling;
  how much of JMAP Core is written here against taken from a library.
- **Removes:** the Qt shell's outlet for a count, which takes what it is offered and drops it.
- **Stops at:** messages.
- **Closes when:** the mailboxes of a seeded account on each JMAP test server appear and follow
  changes made on the server; recorded exchanges replay in CI.

#### 6.20 JMAP: message list

- **For:** the message list, at full size.
- **Delivers:** message metadata synchronised, the first time and incrementally, with a strategy
  that keeps a large mailbox usable while it fills; the list with its delegate and sort orders;
  the unified inbox; the selection held in `Model` as identifiers; and the cost of keeping a
  message's counts, which stage 8 measured only at eight mailboxes and eight keywords: the
  writer keeps a count for every pair of a mailbox and a keyword a message has, and the domain
  allows 1,024 of each. It is measured at the numbers real mail has and at the domain's bounds,
  and the bounds are lowered if the writer's work at them is too long.
- **Assesses:** nothing new is expected beyond stage 19's choices.
- **Stops at:** bodies; conversations (stage 34); changing anything (stage 27).
- **Closes when:** a million-message account on a test server synchronises, scrolls and re-sorts
  with no stall reported; an interrupted first synchronisation resumes from its cursor.

#### 6.21 MIME

- **For:** turning raw messages into domain values, in one pure place (§22).
- **Delivers:** parsing of message and MIME structure, headers in their decoded forms, character
  sets and transfer encodings; body-part selection; every tolerance entered in the deviations
  register.
- **Assesses:** existing Rust mail parsers against the architecture's totality and purity rules.
- **Stops at:** generating messages (stage 22); rendering (stages 23 to 25).
- **Closes when:** fuzzing shows any bytes in, a value or an error out; a corpus of real-world
  malformed messages parses; no parse of a message of bounded size exceeds a recorded time.

#### 6.22 Message generation

- **For:** stage 21's mirror: domain values to a well-formed message, in one pure place.
- **Delivers:** generation of headers, bodies, alternatives and attachments; encodings chosen by
  content; output that is strict, whatever stage 21 tolerates on input (P10).
- **Assesses:** generation by the parser's library first, then other libraries; our own only under
  rule 3.
- **Stops at:** any interface. Composing (stage 28), sending (stages 29 and 40), encryption (stages
  59 and 60) and export (stage 61) all call this.
- **Closes when:** every generated message parses back to the values it was made from, and passes
  an independent validator.

#### 6.23 Reading: plain text

- **For:** opening a message.
- **Delivers:** the reading pane as a record view, the first shown by stage 6's record object;
  headers; the plain-text body, shown as plain text and never given to an item that interprets rich
  text; bodies fetched on demand and by policy; the raw source; the current message found again by
  its identifier after a reset of its list, which the store sends for a change of more than 256
  separate runs (`VIEW_DIFFS_MOST`); the SPEC's decision on what is taken from the server's parsed
  form and what is parsed locally. This is the view every message always has (§14): the fallback
  when Blitz fails, and what a screen reader reads.
- **Removes:** the Qt shell's outlets for a record, which take what they are offered and drop it.
- **Stops at:** HTML (stages 24 and 25) and attachments (stage 26); changing anything, marking as
  seen included (stage 27).
- **Closes when:** every message of the corpus opens or shows a located error; a message whose
  body is not yet local opens offline in its honest state; a message that has only an HTML part
  still has a plain-text view.

#### 6.24 HTML helper

- **For:** the process that draws HTML (§14), proven alone before the reading pane leans on it.
  Blitz is a beta and can panic; this stage is where the project learns what it can be trusted
  with.
- **Delivers:** `zganda-render` with Blitz in it: a helper that receives a prepared document and the
  resources the parent chose to give it, and returns pixels, the positions of links, and text for
  selection; no network and no files, enforced by confinement on each platform reached; the parent's
  side, which finds the helper beside the program, starts it, bounds its time and memory, and
  replaces it when it dies; how pixels cross the process edge, chosen and measured through to the
  screen: a minimal Rust-defined painted item shows one frame from the helper, timed under the stall
  detector; the licences of Blitz's whole graph confirmed against GPL-3.0-only; a corpus of real
  HTML mail with what Blitz makes of each; the helper's fuzz target; Blitz's gaps as the stage finds
  them, entered in the register.
- **Assesses:** Blitz's current release and its API for a caller that supplies every resource;
  the ways to move pixels between processes on each platform; each platform's own means of
  confining a child process; how the helper is found and started from a bundle.
- **Removes:** the placeholder body of `zganda-render`, which counts bytes.
- **Stops at:** the reading pane, sanitising and remote content (stage 25). The helper is driven
  from tests and from one test window.
- **Closes when:** a document that makes Blitz panic ends the helper and nothing else, and the
  parent reports it as a value; a test shows the helper can open neither a socket nor a file; the
  cost of a frame's pixels, from the helper to the screen, is recorded with no stall; the corpus
  renders, falls back or is listed.

#### 6.25 Reading: HTML

- **For:** HTML mail, safely.
- **Delivers:** the document prepared by the parent, parsed and reduced once at the edge (P4);
  a Rust-defined painted item that shows the helper's pixels; scrolling and tiling of a long
  message, zoom, dark mode, selection and copying; links opened through the shell's effect;
  remote content blocked until allowed, per message and per sender, and then fetched by the
  parent through the engine; inline images; the fall back to the plain-text view, saying why;
  what the rendered message cannot do (find, print, a screen reader's access, full
  right-to-left) confirmed at the pinned Blitz and kept in the register.
- **Assesses:** HTML sanitising libraries; how other clients decide what remote content is.
- **Stops at:** composing HTML (stage 30).
- **Closes when:** a test shows that displaying any message of a hostile corpus causes no network
  request and no file access, in the helper or in the QML engine; the first paint of a large
  message is within a recorded budget, and scrolling it reports no stall; a message Blitz cannot
  draw is readable as plain text.

#### 6.26 Attachments

- **For:** what a message carries.
- **Delivers:** the attachment list; saving, opening and dragging out; previews of image
  attachments; size and type shown before download. Images an HTML message refers to belong to
  stage 25.
- **Assesses:** file-type detection; safe handling of names and paths on each platform; how an
  image from a message is shown in QML without an image provider in the shim, or the case for
  one.
- **Closes when:** a hostile file name cannot write outside the folder the user chose; a large
  attachment saves with bounded memory.

#### 6.27 Organising

- **For:** the first real writes.
- **Delivers:** flags and keywords, with marking as seen on opening; move, copy, archive, junk and
  delete; creating, renaming and removing mailboxes; drag and drop; multiple selection; undo; each
  as a command, expanded to JMAP operations.
- **Stops at:** creating messages.
- **Closes when:** each operation reaches each of its three ends against the JMAP test servers,
  with the exchange broken at every point by stage 3's proxy; a flag never flips back.

#### 6.28 Composing and drafts

- **For:** writing a message.
- **Delivers:** the composer window, with the QML item's document as the buffer and the store as
  the draft's home (§12); reply and forward with quoting; identities and signatures, held by the
  server where it holds them and locally where it does not; attachments; drafts as local
  entities that reach the server.
- **Stops at:** sending (stage 29); rich text (stage 30).
- **Closes when:** a draft survives a crash at any moment; a refused draft operation never
  destroys the text; a reply to each message of the corpus quotes it correctly.

#### 6.29 Sending

- **For:** sending, exactly once.
- **Delivers:** the send command and its expansion on JMAP; undo send; the sent copy; failures
  reported without hiding that a message was sent; the outbox shown to the user.
- **Closes when:** the harness of stage 15, on real JMAP servers, breaks a send at every point and
  no message arrives twice; a message sent through each test server arrives.

#### 6.30 Rich-text composing

- **For:** the rest of writing.
- **Delivers:** rich-text editing, sent as HTML with a plain-text alternative; inline images; spell
  checking through KDE's Sonnet; what Qt Quick's editing cannot do, entered in the register.
- **Assesses:** Qt Quick's text editing against the HTML mail clients accept; how Sonnet is
  reached from QML, and its dictionaries on each platform; how a rich-text reply or forward
  quotes HTML that came from a message, when §13 gives no mail-derived string to an item that
  interprets rich text. This is the stage's central question, and its answer may be a change
  to §13 put to the developer (rule 4), or a quote kept as plain text and a register entry.
- **Closes when:** what is composed is displayed the same by stage 25's renderer and passes its
  sanitiser unchanged.

#### 6.31 Staying current

- **For:** learning of changes without polling.
- **Delivers:** waiting for the server's announcements through the contract; JMAP's event stream;
  reconnection, back-off, and reaction to the network and to sleep and wake; the user's policy
  for which bodies and attachments are downloaded ahead of need, by account and by mailbox, on
  the mechanism of stage 16.
- **Assesses:** how network and power changes are observed on each platform, from Rust and with
  no Qt.
- **Closes when:** a change made on a test server appears without a pull being scheduled; a
  dropped connection is noticed and resumed without loss or duplication.

#### 6.32 Notifications and tray

- **For:** the desktop's attention.
- **Delivers:** new-mail notifications; the tray icon; the unread badge; running with no window;
  each as an effect the shell performs for the core.
- **Assesses:** what the KDE stack and Qt offer for notifications and the tray on each platform
  and on both Linux desktops, against platform calls; what the headless mode can notify without
  Qt.
- **Closes when:** a notification never shows content the user has set to private; the effects are
  covered by tests of `update` alone.

#### 6.33 Search

- **For:** finding mail.
- **Delivers:** a local full-text index behind the store; a search as a view definition; search on
  the server for what is not local; the search field and quick filters.
- **Assesses:** SQLite's own full-text search against a separate index, by size, speed and
  language handling.
- **Closes when:** a search over a million messages answers within a recorded budget; local and
  server results merge without duplicates.

#### 6.34 Conversations

- **For:** the threaded message list (§22).
- **Delivers:** a list view whose rows are threads, computed by the store; the conversation in the
  reading pane; commands that act on a whole conversation.
- **Closes when:** the law of views holds for thread rows; a million-message mailbox opens threaded
  with no stall reported.

#### 6.35 JMAP compatibility pass and pre-release

- **For:** one deliberate sweep, and the first use in earnest.
- **Delivers:** the full live suite on the newest release of each JMAP server; a refreshed corpus
  and a complete deviations register; an unsigned build for macOS and Linux on arm64 that
  carries Qt and the KDE libraries with it, their translations included, and runs from wherever it
  is put, checked in Persian where the build directory does not exist (`docs/PLATFORMS.md`), which
  the developer installs and uses daily; the first kept schema fixture of rule 13, that of the
  pre-release; the most resident memory with as many identifiers held as the views allow
  while lists are compared, which stage 8 recorded at up to 234 MiB with one list of a million
  messages open; a list of what daily use finds,
  each item assigned to a stage.
- **Assesses:** how a program on the KDE stack is made to find its plugins, styles and QML
  modules inside its own installation (the spike's notes in the pivot design, §12.1).
- **Stops at:** signing and distribution (stage 67).
- **Closes when:** every live test passes or is tied to a recorded server limitation, and the
  developer has used the build for their own mail for an agreed period. The period is the
  developer's to set and may be short: daily use goes on after the stage closes, and what it
  finds is assigned to stages as before.

### A second architecture

#### 6.36 x64 on Linux

- **For:** the second processor architecture, taken when it costs little: there is a program in
  daily use, and nothing in it is specific to arm64.
- **Delivers:** the configuration measured on x64, which is in the gate already, with any difference recorded; every
  dependency claim recorded for x64 under rule 3 tested, and every entry of `docs/PLATFORMS.md`
  checked there (rule 24); the pre-release build of stage 35 for Linux on x64.
- **Assesses:** whether anything measured on arm64 needs measuring again.
- **Stops at:** Windows (stage 62). macOS on x64 is not built. x64 is proven by CI; desktop
  evidence, where a stage needs it, is taken on the developer's Linux amd64 desktop (§10).
- **Closes when:** CI is green on both architectures; the slow group passes on x64 wherever the
  on-request workflow can run it; `docs/ANALYZER-CONFIG.md` records x64 as measured.

### IMAP and SMTP

The contract is now tested by a second, very different protocol. Each stage replays the evidence
of its JMAP counterpart.

#### 6.37 IMAP: connection and mailboxes

- **For:** the second mail backend, at its narrowest.
- **Delivers:** the IMAP crate: connection, TLS, capabilities, password authentication; the
  mailbox list with roles and namespaces; a pool of connections.
- **Assesses:** existing IMAP parsers and clients, by how well each can sit behind a pure protocol
  core; one of our own only under rule 3.
- **Closes when:** the mailboxes of a seeded account on each IMAP test server appear and follow
  changes; a fuzzer shows the response parser total.

#### 6.38 IMAP: synchronising messages

- **For:** IMAP's data in the JMAP-shaped model (§7).
- **Delivers:** metadata and flags synchronised by the best extension a server offers, and
  correctly by the least; identity by the server's own proof only; bodies fetched as blobs; the
  rule for flags that differ between two copies of one message.
- **Closes when:** the convergence harness passes against IMAP servers with and without each
  extension; a million-message mailbox synchronises and resumes.

#### 6.39 IMAP: writes

- **For:** organising, on IMAP.
- **Delivers:** every operation of stage 27 expanded to IMAP; drafts saved to the server; mailbox
  management; the evidence IMAP offers for settling an unknown end.
- **Closes when:** stage 27's evidence, and stage 28's for drafts, holds on the IMAP test servers.

#### 6.40 SMTP submission

- **For:** sending, on IMAP accounts.
- **Delivers:** the SMTP crate: submission with authentication; the three-operation send (submit,
  file the copy, remove the draft); providers that file the copy themselves; identities and
  signatures kept locally, as stage 28 provides for a server that holds none.
- **Assesses:** existing SMTP client libraries; one of our own only under rule 3.
- **Closes when:** stage 29's evidence holds: no message arrives twice, and a failure to file the
  copy never hides that the message was sent.

#### 6.41 IMAP: staying current

- **For:** push, on IMAP.
- **Delivers:** IDLE and its relatives across the mailboxes that matter, within the connection
  limits servers impose.
- **Closes when:** stage 31's evidence holds on the IMAP test servers.

#### 6.42 IMAP: search and conversations

- **For:** stages 33 and 34, on IMAP.
- **Delivers:** server search for what is not local; conversations computed locally where the
  server offers none.
- **Assesses:** the threading algorithms in use, and what servers provide.
- **Closes when:** the same corpus gives the same conversations on a JMAP and an IMAP account,
  apart from differences the deviations register names.

#### 6.43 OAuth2 and autodiscovery

- **For:** accounts at the large providers, and set-up from an address alone.
- **Delivers:** OAuth2 sign-in through the system browser, with token refresh through the secrets
  port, for IMAP, SMTP and JMAP; discovery of an account's servers from its address.
- **Assesses:** OAuth2 client libraries; the discovery mechanisms in use and which databases they
  consult; what each large provider requires of a registered client, which is the developer's to
  arrange.
- **Closes when:** an account at each targeted provider is added from its address alone; a revoked
  token leads to the "needs credentials" condition, not to a failure.

#### 6.44 Provider compatibility pass

- **For:** IMAP and SMTP as the world runs them.
- **Delivers:** the full live suite against the test servers and the targeted providers; each
  provider's departures (labels presented as mailboxes, copies filed by the server, limits)
  handled and entered in the deviations register.
- **Closes when:** every live test passes or is tied to a recorded limitation; every mail feature
  delivered by stages 18 to 34 works on an IMAP and SMTP account.

### Filters

#### 6.45 Server-side filters and vacation

- **For:** rules the server runs.
- **Delivers:** a filter service in the contract; Sieve scripts managed over ManageSieve and over
  JMAP; an editor for common rules that writes Sieve, and a raw editor; vacation replies.
- **Assesses:** Sieve parsers and generators.
- **Closes when:** a rule made in the editor round-trips through each test server and is not
  damaged by a script the editor cannot represent.

#### 6.46 Client-side rules

- **For:** accounts whose server has no filters.
- **Delivers:** rules evaluated when mail arrives, as a pure function from a message to commands;
  the editor of stage 45, shared. The SPEC proposes where rules sit in the architecture.
- **Closes when:** rules are covered by tests with no I/O; a rule never runs twice on one message,
  across restarts and several devices as far as the server lets the client know.

### Contacts, calendar and tasks

Each family is built first on the fake backend, then on JMAP, then on its DAV protocol. This is
where §18's claim, that a new kind of data needs no new mechanism, is tested.

#### 6.47 Contacts: the family

- **For:** a second entity family (§18).
- **Delivers:** contacts, groups and address books in Domain and Store; their views; the address
  book window with list, card and editor.
- **Assesses:** the standard data models for contacts as the shape of the domain's; Kirigami's
  and Addons' components for a card and its form.
- **Closes when:** the family works on the fake backend with no change to the generic parts of
  the store, the engine, the kit or the shell; any change that was needed is proposed under
  rule 4.

#### 6.48 Contacts over JMAP

- **Delivers:** the contacts service on the JMAP backend.
- **Closes when:** contacts round-trip against each JMAP test server that offers them, with every
  operation reaching its three ends.

#### 6.49 DAV and CardDAV

- **For:** contacts on accounts without JMAP, and the WebDAV layer calendars will reuse.
- **Delivers:** a WebDAV layer (discovery, collections, synchronisation, conditional writes); the
  CardDAV backend; conversion between vCard and the domain.
- **Assesses:** WebDAV, XML and vCard libraries.
- **Closes when:** stage 48's evidence holds on each CardDAV test server; conversion in both
  directions loses nothing the deviations register does not name.

#### 6.50 Contacts in mail

- **Delivers:** address completion in the composer; the sender shown as a contact; adding a sender
  to an address book.
- **Closes when:** completion over a large address book answers within a recorded budget, on the
  GUI thread's terms.

#### 6.51 Calendar: events, recurrence and time

- **For:** the hardest pure logic in the program.
- **Delivers:** calendars and events in Domain and Store; recurrence expansion; time zones and
  their database; alarms as data; views over a range of time.
- **Assesses:** recurrence and time-zone libraries, and how the time-zone database is shipped and
  updated on each platform.
- **Closes when:** property tests agree with an independent reference on recurrence and zone
  transitions; a calendar of many years opens within a recorded budget.

#### 6.52 Calendar: views and editing

- **Delivers:** day, week, month and agenda views; creating and editing events, with recurrence
  and exceptions; several calendars overlaid.
- **Assesses:** the calendar components Kirigami, Addons and KDE's own applications offer, by
  licence, stability and what each exposes to assistive technology; our own, on Qt Quick's
  views, only under rule 3.
- **Closes when:** the views are driven headless by keyboard alone; editing one occurrence, this
  and following, or all, each gives the data the reference expects.

#### 6.53 Calendar over JMAP

- **Delivers:** the calendar service on the JMAP backend. The specification was still an
  Internet-Draft when this document was written; the SPEC states the revision it implements.
- **Closes when:** events round-trip against each JMAP test server that offers calendars.

#### 6.54 Calendar over CalDAV

- **Delivers:** the CalDAV backend on stage 49's layer; conversion between iCalendar and the
  domain.
- **Assesses:** iCalendar libraries.
- **Closes when:** stage 53's evidence holds on each CalDAV test server; conversion loses nothing
  the deviations register does not name.

#### 6.55 Invitations

- **Delivers:** invitations recognised in mail and answered from the reading pane; invitations
  sent; updates and cancellations applied; scheduling left to the server where it offers to do
  it.
- **Closes when:** an invitation exchanged between two test accounts, with the calendars on JMAP
  and on CalDAV in each pairing, ends with both calendars agreeing.

#### 6.56 Reminders and availability

- **Delivers:** reminders as notifications, through stage 32's effects; snoozing and dismissal that
  reach the server; free and busy times when a time for an event is chosen.
- **Closes when:** under a controlled clock a reminder fires once, across restarts; a reminder
  dismissed on another device does not fire here.

#### 6.57 Tasks

- **For:** a fourth family, and a last test of §18.
- **Delivers:** task lists and tasks in Domain and Store; their views and editor; the task service
  over CalDAV and over JMAP where a server offers it.
- **Closes when:** tasks round-trip on each test server that offers them.

#### 6.58 Collaboration compatibility pass

- **For:** contacts, calendars and tasks as the world runs them.
- **Delivers:** the sign-in and discovery of stage 43 extended to the DAV services; the full live
  suite against the test servers and the targeted providers; invitations exchanged with mail on
  IMAP and SMTP; each provider's departures handled and entered in the deviations register.
- **Stops at:** providers that offer these only through protocols outside §2 of this document.
- **Closes when:** every live test passes or is tied to a recorded limitation; every contact,
  calendar and task feature of §2 of this document works on a JMAP account and on a DAV account.

### Security

#### 6.59 OpenPGP

- **Delivers:** key storage through the secrets port; key discovery; signing, encrypting,
  verifying and decrypting as pure transformations at the engine's edges; their state shown in
  the reading pane and the composer; search and conversations over decrypted mail by policy.
- **Assesses:** OpenPGP libraries, by audit history, licence and platform reach; the conventions
  for key discovery and for protected headers.
- **Closes when:** messages interoperate in both directions with two other implementations;
  plaintext of an encrypted message is shown never to reach a server, a log, the HTML helper's
  disk or an unintended file.

#### 6.60 S/MIME

- **Delivers:** certificates from each platform's store; signing, encrypting, verifying and
  decrypting; trust shown honestly.
- **Assesses:** cryptographic-message libraries and each platform's certificate store.
- **Closes when:** stage 59's evidence holds for S/MIME.

### The last features and the last platform

#### 6.61 Import, export and printing

- **Delivers:** `.eml` and mbox import and export; printing and saving as PDF; `mailto:` links and
  registration as the system's mail program.
- **Assesses:** how a message is printed when Qt Quick has no printing interface and Blitz does
  not print: what can be produced in Rust and handed to the system, what Qt's printing support
  gives when called from Rust, and what must be left in the register. This is the stage's
  central question.
- **Closes when:** an exported mailbox re-imports to equal messages; a hostile `mailto:` link
  cannot attach a file or send without the user; a message is printed, or the limit is recorded
  and the developer has accepted it.

#### 6.62 Windows

- **For:** the last platform, once every feature exists, so that each is ported once.
- **Delivers:** Windows builds on native runners, and the gate extended to it: on x64, everything;
  on arm64, everything that links no Qt (§1); Qt and the KDE libraries from `zganda-platform`, as
  CI's builds already take them, and every start-up call and Rust-side declaration built and called;
  an owner-only access list on the store's directory and files, and the store's tests; the
  configuration measured for Windows; every entry of `docs/PLATFORMS.md` implemented for Windows
  (paths, durable writes, the credential and certificate stores, notifications, tray, network and
  power events, the headless instance, the HTML helper's confinement and pixels, the browser
  redirect of OAuth2, dictionaries, the time-zone database, `mailto:` registration, printing); every
  dependency claim recorded for Windows under rule 3 tested; the machine for hands-on evidence; a
  runnable package; whether the Qt shell ships on Windows on ARM, tried and recorded.
- **Assesses:** the Windows toolchain; the Windows interface or library behind each port; how
  hands-on evidence for an x64 shell is taken when the developer's virtual machines are arm64.
- **Stops at:** an installer (stage 67). New features.
- **Closes when:** CI is green on every platform; the slow group passes on Windows wherever it
  can run there; an agreed list of tasks is carried out by hand on the Windows machine;
  `docs/ANALYZER-CONFIG.md` records the Windows configuration as measured.

### Release

#### 6.63 Accessibility

- **For:** the whole program at once. Every stage since 11 has passed rule 20 for its own windows;
  this stage checks that they add up.
- **Delivers:** an audit of every window, and of every journey between windows, against the
  standard of rule 20: by keyboard alone, at large text sizes, in high-contrast and
  reduced-motion settings, and by inspecting what each platform's accessibility interface
  exposes; every accessibility entry of the register tested again on the releases of Qt and KDE
  then current, and closed where the toolkit has moved; a conformance statement in the
  standard's own form, which lists the toolkit's remaining gaps and records screen-reader
  testing as not yet done.
- **Assesses:** audit and inspection tools for each platform.
- **Stops at:** testing with screen readers, and with people who rely on them, which follows 1.0.
- **Closes when:** each task of an agreed list is completed by keyboard alone on each platform,
  and the conformance statement has no failure that is neither fixed nor in the register.

#### 6.64 Translation

- **For:** real languages. The machinery has run since stage 12 (rule 21); this stage proves it
  with translators' work.
- **Delivers:** the translators' workflow on KDE's catalogue format; complete translations into
  at least one right-to-left language and one CJK language, beside a second left-to-right one; a
  review of dates, numbers, plurals, sorting and searching in each; fonts and fallbacks checked
  on each platform; Kirigami's and Addons' own catalogues shipped with ours.
- **Assesses:** translation platforms, and how translations are reviewed.
- **Closes when:** every window is used in each proof language with no untranslated, clipped or
  misdirected text, and input methods work in every text field.

#### 6.65 Performance and robustness pass

- **For:** the whole program, held to the architecture's claims at once.
- **Delivers:** the million-message budgets re-measured across every feature; cold start and memory
  measured and bounded; long soak runs with injected faults; a fuzzing campaign over every parser
  and the HTML helper; a fixture database for every schema version released to the developer's
  own installs; database upkeep.
- **Closes when:** every budget recorded by an earlier stage still holds, or is changed in the
  open; no stall is reported in a scripted day of use on a million-message account.

#### 6.66 Security audit

- **For:** one deliberate, adversarial pass over the finished program.
- **Delivers:** the threat model walked again against the code; every requirement of stage 4
  shown met, or accepted as a risk by the developer in writing; each trust boundary attacked (a
  hostile corpus of messages, a hostile network, a hostile local program); the
  QML engine and the HTML helper each shown unable to reach the network or the disk; the
  dependency graph, the pinned Qt and KDE releases and the build audited; every finding of
  stage 65's fuzzing triaged.
- **Assesses:** tools for each attack; an independent review, which is the developer's to arrange.
- **Stops at:** new features.
- **Closes when:** no finding above an agreed severity is open, and every fixed finding has a
  test that fails without the fix.

#### 6.67 Packaging and 1.0

- **Delivers:** signed packages for macOS on arm64, for Linux on x64 and arm64 and for Windows on
  x64, each carrying Qt, the KDE libraries, their translations and the HTML helper, and checked in
  Persian as `docs/PLATFORMS.md` says; on Windows on ARM, the command line
  and the headless mode, and the Qt shell too if stage 62 found it possible; a release workflow that
  builds them from a tag; third-party licence notices and a software bill of materials; the user's
  manual; the register as it stands, published with the release; version 1.0.
- **Assesses:** package formats and channels for each platform; what signing requires, which is
  the developer's to arrange.
- **Closes when:** on a clean machine of each platform, both Linux desktops included, the package
  installs, runs, adds an account and passes a smoke suite; the developer releases 1.0.

## 7. Order

Stages run in number order by default. Where a stage needs only stages that have closed (§5 of
this document), it may run beside another:

- 1, 2 and 3, each once the one before has closed, beside 4;
- 6 beside 7 and 8, 9 beside 6 to 8, and 11 beside 5 to 10;
- 21 and 22 at any time after 5, and 24 at any time after 10;
- 25, 26, 27 and 33 beside each other once 23 has closed, and 31 and 34 once 27 has;
- 47 to 57 beside 37 to 46;
- 59 and 61 at any time after 44.

Stages 62 to 67 need every stage before them.

**Why this order.**

- Mechanisms come before features because every feature needs all of them, and a mechanism
  reshaped under ten features costs ten times.
- Stage 0 carries more than it did: it is where the pivot's stack (a Rust `main`, the KDE libraries,
  CXX-Qt, QML) is first built on Linux, and where the configuration is first measured on each kind
  of code. Nothing else can be trusted before it. The testing method and the foundational libraries
  are therefore a stage of their own (stage 1), decided under a gate already seen to fail.
- Item models (stage 6) come before the store and the live views that will feed them. A million
  rows in a Qt Quick list over a Rust-defined model is the least-proven part of the stack. If
  the design of §9 has to change, it changes while only the domain's diff type depends on it.
- The kit and the core (stage 9) are pure, so they are proven without a thread; the runtime and
  the shell objects (stage 10) then add threads and Qt to something already known to be right.
- The security baseline (stage 4) comes before the domain, because what is trusted decides how
  strictly input is read and what may be stored.
- The interface principles (stage 11) come before the first real window, while changing the design
  costs a picture and not a program.
- The shell (stage 12) comes before commands and the engine, so that those stages are seen working
  and not only tested.
- JMAP comes before IMAP because the domain is shaped on it; IMAP then tests the contract hardest.
- Reading comes before writing, so that the outbox meets a real server only after pulling is
  trusted.
- The HTML helper (stage 24) is separate from the reading pane and may start once the runtime
  exists. Blitz is the
  youngest thing the program depends on; the later the helper is built the more of Blitz there
  is, and the earlier it is built the sooner its limits are known. The SPEC of stage 24 is
  written against the release then current (rule 8).
- The command line comes at stage 17, as soon as the mechanisms exist, so that every feature is
  tested end to end without Qt from its first stage.
- Linux on x64 is in the gate beside arm64, as it is CI time and little else; stage 36 tests what
  was only claimed for it and ships it. macOS on x64 never comes.
- Windows comes at stage 62, by the developer's decision: it is not carried while features are
  built, and each feature is ported once. The price is the largest single port in the plan.
  Rule 3 keeps it from being a surprise: every dependency's claim for Windows is recorded when
  the dependency is adopted, so the port begins from a list. The architecture keeps the core
  free of anything specific to a platform (§18), and stage 62 is the test of that.
- Each further family goes fake backend, then JMAP, then DAV, so that a fault is known to be in the
  family, the mapping or the protocol.
- Encryption comes after both mail backends, because it touches reading, composing, search and
  storage on each.

**Merges rejected.**

- 0 with 1: stage 0 builds the gate and shows it failing; stage 1 decides, under that gate, how
  the project tests and what it stands on. Kept apart, each is reviewed on its own, and no
  library is adopted under a gate not yet seen to fail.
- 1 with 2: stage 1 chooses the test tools and writes down how they are used; stage 2 builds the
  harnesses on them. Kept apart, a failure of the method is not mistaken for a failure of a
  harness.
- 6 with 8: the list model is proven on synthetic diffs and the law of views in Rust, each
  before the other can obscure a failure.
- 9 with 10: the core is proven as a pure function before a thread can obscure a failure.
- 11 with 12: the design is agreed in pictures before code makes it expensive to change.
- 13 with 15: what the user sees is settled before the network can disturb it.
- 22 with 28: generation is proven as pure logic before a window depends on it.
- 24 with 25: the helper's containment is proven before a pane depends on it.
- 28 with 29: a draft must be safe before anything is sent.
- 51 with 52: recurrence and time zones are proven as pure logic before a view depends on them.
- 36 with 62: x64 is cheap and Windows is not; joined, the cheap one would wait for the dear one.

## 8. Stage documents

| Document | Path | Holds |
| --- | --- | --- |
| SPEC | `docs/superpowers/specs/YYYY-MM-DD-stage-NN-<name>-design.md` | The stage's design |
| PLAN | `docs/superpowers/plans/YYYY-MM-DD-stage-NN-<name>.md` | The stage's tasks |

Both are committed. A stage SPEC states:

- the sections of `ARCHITECTURE.md` it realises, and any change to them it proposes (rule 4);
- every standard that bears on it, and how each is met (rule 18);
- its interface design, in pictures, with the Kirigami and Addons components it uses and the
  accessibility and language evidence it will give (rules 19 to 21);
- the threats it adds to the threat model, and how each is met (rule 22);
- a survey of the existing tools and libraries for each of its needs, made before anything is
  designed; every dependency it proposes for the developer's approval with its claim for the
  platforms not yet in the gate; what a library decided in stage 1 owes at its first use, as
  `docs/DEPENDENCIES.md` lists it; and for anything it proposes to write itself, why no existing
  library or component serves (rule 3);
- every rule conflict it foresees, for the developer's decision (rule 2);
- every gap, departure or shim file it expects to enter in the register (rule 23);
- everything it adds that differs by platform, and how each platform not yet in the gate would
  implement it (rule 24);
- the evidence that closes it, the planted failures that prove each new gate, and the budgets it
  will measure;
- which of its tests are slow, and what the fast group covers in their place (rule 17);
- what each test server is known to do differently.

The SPEC and PLAN of the superseded stage 0
(`2026-12-07-stage-00-foundation-design.md` and its plan) were written for the C++ design. They
are a record, and the research under `docs/superpowers/research/stage-00/` remains usable for
what did not change: the repository conventions, the Rust lints and the test libraries. Stage 0
has a new SPEC, `2026-12-08-stage-00-build-and-gate-design.md`, which split the old stage in two
on 2026-12-08.

## 9. Changes this umbrella makes to `ARCHITECTURE.md`

Made in place when this document is approved (rule 4).

| Where | Change |
| --- | --- |
| Status line, §6, §9, §16, §17 | "The first construction stage" becomes the stage of this umbrella that does the work: 0 for the configuration and the panic measurement; 1 for the foundational libraries and the testing method; 6 for the cost per row |
| §1 Scope, §13 Build | macOS is built for arm64 only: "Linux and macOS on x64 and arm64" becomes "macOS on arm64, Linux on x64 and arm64" |
| §13 Build | The route is proven on macOS and Linux on arm64 at stage 0, on Linux on x64 at stage 36 and on Windows at stage 62; "on Linux and Windows the route is proven only when the first construction stage builds it there" goes |
| §14 HTML mail | "Left to the stage that builds the reading pane" names its stages: pixels, confinement and Blitz's licences at 24; tiling, scrolling, selection, zoom and dark mode at 25 |
| §19 Construction order | Replaced by a pointer to this document, keeping its six principles. Its list of measurements stays, each with the stage that takes it: the panic at the boundary, the KDE build and its cold time, the start-up calls and declarations, the lints, `qmllint`, cold start and memory, the macOS menu bar, light mode, the style check and the refusal inside rich text at 0 (the calls, the build and the configuration again at 36 and 62); the list, its frame times and costs per row at 6; the hop delay at 10; the HTML helper's panic and the cost of pixels at 24 |
| §21 Decisions | "Platforms built natively; Windows joins the gate at a later stage" becomes: macOS and Linux on arm64 first; Linux on x64 after the JMAP pre-release; Windows once every feature exists; macOS on x64 is not built. The owner's decision to carry the superseded umbrella forward is added. |
| §22 Deferred | "Packaging, and building for Windows" names stages 62 and 67 |

Nothing else in the architecture changes. Apart from macOS on x64, its §1 keeps the list of
platforms: that is what the product runs on at 1.0, and this document only orders their arrival.

## 10. Inputs and the developer's actions

| Input | Where |
| --- | --- |
| The standard for the configuration document; its compiler, analyser and formatter settings are adopted for the C# of the test oracle, by the developer's decision at stage 2 | `~/projects/jmap-world/dotNet-jmap-client-library/docs/ANALYZER-CONFIG.md` |
| Repository conventions (`mise.toml`, `justfile`, CI mirror, REUSE, workflow linting, secrets scan, Renovate) | The same project, and `~/projects/divbast/pisati/` |
| Three-server container set-up, seed scripts and known deviations; its container set-up is the model for stage 3's, by the developer's decision, adapted to this repository | `~/projects/jmap-client/` |
| The pivot's research, the spike's notes and the lint classification | `docs/superpowers/research/pivot/`, and §12.1 and Appendix A of the pivot design |
| Research for the superseded stage 0 | `docs/superpowers/research/stage-00/` |
| Containers and virtual machines | OrbStack on the macOS host; its container engine runs the test servers of stage 3. A plain arm64 Linux machine with no desktop is used from stage 0. The two Linux desktop machines (Fedora with KDE Plasma, Debian with GNOME, both on Wayland) are first needed at stage 12 and the Windows machine at stage 62, each arm64 and created for this project. Two things are unverified as of 2026-12-07: OrbStack 2.2.5 lists only Linux distributions, and its machines have no display of their own, so how a full Wayland session and a Windows machine are provided is settled by the stages that first need them. |
| The Linux amd64 desktop | The developer's own amd64 machine: Bluefin, GNOME on Wayland, with KDE's Flatpak SDK installed for the user and a session of its own that builds and measures there (`docs/PLATFORMS.md`). First used at stage 6, for its desktop evidence and measurements |

These are taken as conventions and as facts about servers. No design and no code is taken from
them, but for the container set-up stage 3 adapts, and none of them becomes a dependency.

Only the developer can do the following, each before the stage named closes:

| Action | Before |
| --- | --- |
| Create the remote repository and its branch rules | 0 |
| Create Renovate's GitHub App and enable Renovate | 1 |
| Run `brew bundle` for what stage 0 adds to the `Brewfile` | 0 |
| Approve the threat model | 4 |
| Switch on private vulnerability reporting in the repository's settings | 4 |
| Approve the interface principles and the wireframes | 11 |
| Look at what each interface stage built, on macOS and on both Linux desktops (rule 19) | 12 onwards |
| Decide how long the pre-release is used before the umbrella moves on | 35 |
| Register the client with each provider that requires it for OAuth2 | 43 |
| Provide the Windows machine, should OrbStack prove unable to host one | 62 |
| Arrange an independent security review, if wanted | 66 |
| Obtain signing identities for macOS and Windows | 67 |

## 11. Left to the stage SPECs

- Every library and tool particular to a stage (each stage). The foundational ones are stage 1's.
- The Rust edition and toolchain policy; how Qt and the KDE libraries reach each machine; whether
  KDE's Rust bindings or declarations of our own are used at start-up (stage 0).
- Which servers stand beside Stalwart (stage 3).
- Which Kirigami delegate and which Qt Quick view show a list and a tree (stage 6); how a view
  is kept current (stage 8).
- Whether `Effect` and the test helpers are written by hand or generated (stage 9).
  Decided: by hand.
- The versions of the accessibility standard in force, and the tools that check it (stages 11
  and 12).
- How a full KDE and a full GNOME Wayland session are provided in virtual machines on the host
  (stage 12).
- How a second invocation reaches the running instance, and what "one process" (§1) then means
  (stage 17). Whether the headless mode must run where there is no desktop session, and what
  serves as the secrets port there: a question stage 17 puts to the developer, answered before
  stage 18 is designed.
- What is read from a JMAP server's parsed form of a message and what is parsed locally
  (stage 23).
- How pixels cross the process edge, and how the helper is confined on each platform (stage 24);
  tiling, scrolling, selection, zoom and dark mode in the rendered message (stage 25).
- How far rich-text composing goes on Qt Quick, and how it quotes HTML from a message (stage 30).
- How the program is bundled with Qt and the KDE libraries for the pre-release (stage 35), and
  packaged for release (stage 67).
- Which providers are targeted by name (stages 43 and 44).
- Where client-side rules sit in the architecture (stage 46).
- Whether a family's conversion code (vCard, iCalendar) lives in its DAV crate or is shared with
  import and export (stages 49, 54 and 61).
- How a message is printed (stage 61).
- The Windows toolchain, how the Windows machine is provided, how an x64 shell is tried by hand
  on arm64 hardware, and whether the Qt shell ships on Windows on ARM (stage 62).
- The proof languages for translation (stage 64).
- Package formats and channels (stage 67).
- Final names of crates, types and files (each stage).
- Whether a stage, once specified, proves too large and is split in two. A split is proposed to the
  developer and this document is renumbered in place.
