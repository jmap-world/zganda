# Umbrella specification

**Status:** superseded on 2026-12-07 by [`2026-12-07-umbrella-v2-design.md`](2026-12-07-umbrella-v2-design.md),
after the pivot to QML. Kept as a record. It was approved by the project owner on 2026-12-07.

This document divides the construction of zganda into 64 stages, numbered 0 to 63. It fixes each
stage's purpose, boundary, order and closing evidence, and the rules every stage inherits. It does
not design any stage: each stage gets a SPEC and a PLAN of its own (§8), and is implemented only
after both.

[`ARCHITECTURE.md`](../../../ARCHITECTURE.md) is the design and is not repeated here. Section
references such as "§9" point into it unless they name this document. Stage 0 produces three more
authoritative documents: `docs/ANALYZER-CONFIG.md`, `docs/TESTING.md` and `docs/DEPENDENCIES.md`.

## 1. Intent

A fast desktop client for mail, calendar, contacts and tasks, on macOS, Linux and Windows, that
keeps a local replica of each account and works without a connection. It speaks JMAP and IMAP with
SMTP for mail, and JMAP, CalDAV and CardDAV for the rest. The core is Rust, the interface is C++
Qt Widgets, and CXX-Qt joins them. The same core also runs headless, driven from a command line.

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
| Platform | Packages for macOS, Linux and Windows, each on x64 and arm64; accessibility; translation; `mailto:` handling; `.eml` and mbox import and export |
| Headless | A headless mode with no window, and a command-line interface to every capability that is not inherently visual |

Throughout: the architecture is followed as written; the analyser configuration passes as
measured; no handler on the GUI thread runs longer than 16 ms; published standards are
implemented, never reinvented; the interface follows current practice on each desktop, is fully
accessible, and works in every language and script; and the program holds a high security bar.

### Non-goals

- POP3, Microsoft Exchange protocols, newsgroups and feeds, notes, chat.
- Plugins and scripting, QML, a mobile or web interface (§1 of the architecture).
- Importing another client's profile. Plain `.eml` and mbox files are imported.
- Automatic updates. Each platform's own package channel carries updates.
- Testing with screen readers before 1.0. The program is built to be read by one (rule 20); the
  testing itself follows the release.
- Managing shared mailboxes and access rights. Shared data a server presents is read and written
  like any other.
- Building for one processor by emulating it on another. Every binary is built natively: on the
  macOS host, on a CI runner, or in an arm64 virtual machine.

### Anti-goals

Each of these makes a stage a failure even when its code works:

- a lint, warning or analyser rule excluded, relaxed or silenced without the developer's approval
  of that one case;
- a dependency adopted without the developer's approval of that one dependency;
- a part written by hand that an established, maintained library already does well;
- a stage closed on code that exists but without its evidence;
- a stage that leaves `just ci` failing, or the program unable to start;
- a behaviour left to the slow tests that a fast test could have covered;
- a feature built by reaching round a mechanism (§9 to §11 of the architecture) instead of through
  it: a widget that queries the store, a backend that writes to it, a list sorted in a Qt proxy;
- a handler on the GUI thread that waits for disk or network;
- another mail client's design reproduced in place of the architecture;
- a format, a protocol or a convention of our own where a published standard exists;
- a window that cannot be operated by keyboard alone, that hides a control from assistive
  technology, or that breaks in a right-to-left or CJK locale;
- a default that trades the user's safety or privacy for convenience.

## 3. Decisions

"Owner" marks what the developer decided. "Proposed" marks a default of this document, open to
challenge.

| Topic | Decision | By |
| --- | --- | --- |
| Finish line | Mail, calendar, contacts and tasks on every kind of account, with OpenPGP, S/MIME, Sieve and client-side rules (§2) | Owner |
| Stage cut | Foundation; then each generic mechanism once, on a fake backend; then features as slices across every layer | Owner |
| Stage 0 | Holds the measured compiler, linter and analyser configuration and the repository set-up, aligned with the developer's other projects and with current Rust, C++ and Qt practice | Owner |
| First backend | JMAP, against a self-hosted server | Owner |
| Libraries | Each stage assesses the existing tools and libraries for its own needs. Tokio, CXX-Qt, SQLite and Qt are already accepted. | Owner |
| Foundational libraries | Stage 0 decides which foundational libraries, if any, the project adopts: those that fit the architecture and serve a good purpose across it | Owner |
| Adopt before writing | An established library is preferred to code of our own. Rewriting what already exists is a failure to be avoided, not a virtue (§4, rule 3). | Owner |
| Stage documents | Every stage gets its own SPEC, then PLAN, then implementation | Owner |
| Headless mode and command line | The application has a headless mode and a command-line interface | Owner |
| Testing methodology | Designed in stage 0 to current practice: which libraries, how properties are tested, where and how fuzzing is applied, and the rest of `docs/TESTING.md` | Owner |
| Standards | Each stage identifies the standards that bear on it and implements them; nothing of our own is invented where one exists (§4, rule 18) | Owner |
| Interface practice | The design follows current interface practice on each desktop (§4, rule 19) | Owner |
| Accessibility | Full accessibility (§4, rule 20). Testing with screen readers is deferred until after 1.0. | Owner |
| Languages | Every language and script, right-to-left and CJK included (§4, rule 21) | Owner |
| Security | A high security bar, aligned with OWASP where it applies (§4, rule 22) | Owner |
| Platforms | Linux, Windows and macOS, each on x64 and arm64, built natively on GitHub's runners, which also run the lints and the fast tests | Owner |
| Hands-on evidence | Virtual machines on the host, arm64 only, with no processor emulation: for Linux, a Fedora-based machine with KDE Plasma and a Debian-based machine with GNOME, both on Wayland; and one Windows machine. OrbStack is the developer's choice of tool. x64 is proven by CI alone. | Owner |
| Command line's place | A second front end on the runtime handle with no Qt in it, built at stage 15, as soon as the mechanisms exist. Every later stage adds its verbs (§4, rule 15). | Proposed |
| Windows | Enters the gate at stage 33, on both architectures, once mail on JMAP works. Linux and macOS, on both architectures, are in the gate from stage 0. | Owner |
| Skeleton | No separate walking-skeleton stage. Stage 0's workspace crosses the bridge once, because exclusions for generated code can only be measured on generated code; stages 4 to 14 widen it. | Proposed |
| Reference server | Stalwart, which speaks every protocol in §2. Stage 2 chooses the further servers. | Proposed |
| Development platform | The macOS host, natively. Servers for tests run in OrbStack's containers there. | Proposed |
| First use | Stage 32 ends with an unsigned pre-release the developer uses daily on JMAP | Proposed |
| Dependencies | The developer approves each direct dependency, one at a time. The licence, advisory and source checks run mechanically over the whole dependency graph (§4, rule 3). | Proposed |
| DAV | CalDAV and CardDAV share one WebDAV layer, built in stage 46 | Proposed |
| Delivery | One pull request per stage, raised only after every test, fast and slow, passes on the host, and merged when CI is green (§4, rule 12) | Owner |
| Tests | Two groups. The fast group covers everything and runs quickly: `just ci`, CI, and every agent implementing or reviewing a task run it. The slow group holds every long test, fuzzing, integration tests and interface tests, and runs in full once per stage, at its end (§4, rule 17). | Owner |
| What makes a test fast | It runs in-process, with no network, no container, no window and no waiting on real time, and the whole group stays within a budget stage 0 sets and the gate checks | Proposed |
| Slow group on other platforms | The run at a stage's end is on the macOS host. An on-request workflow runs what it can of the slow group on the CI platforms. | Proposed |
| How those five are held | As rules every stage inherits, with evidence in each stage, and three stages of their own: a security baseline (3), interface principles (9) and a security audit (62). Stages 59 and 60 become the final accessibility audit and the proof with real translations. | Proposed |
| Accessibility target | The current WCAG at level AA, as EN 301 549 applies it to desktop software | Proposed |
| Text | The core produces codes, never words; the interface owns every word the user reads (§4, rule 9) | Proposed |
| Kept data | A database may be discarded until stage 32, and is migrated from then on (§4, rule 13) | Proposed |
| Providers | The large providers are in scope for mail (stage 41), and for contacts, calendars and tasks wherever they offer CardDAV or CalDAV (stage 55) | Proposed |

### Approaches considered

Three ways of cutting the work were put to the developer.

| Cut | How it runs | Trade-off | Verdict |
| --- | --- | --- | --- |
| A. Layer by layer | Each layer of the architecture finished before the next begins | Firm evidence per layer. Nothing on screen until the last third; the bridge, the least-proven part, is met last; lower layers are designed without their consumer. | Rejected |
| B. Feature by feature | After stage 0, every stage is a visible capability, building the machinery it needs as it goes | Own mail is readable soonest. Live views, the outbox and synchronisation are discovered inside features and reshaped repeatedly. | Rejected |
| C. Mechanisms, then features | Each generic mechanism built once on a fake backend; features then arrive as slices across every layer; a second protocol replays the same evidence | First real mail arrives a few stages later than under B. Every feature stage is thin, because the hard parts exist. | Chosen |

C follows the architecture's own claim that change sets, synchronisation, the outbox and live
views are generic over the kind of data (§7), and it is the cut the developer's .NET library
used.

## 4. Rules every stage inherits

1. **The gate.** `just ci` passes on the macOS host, and CI passes on every platform the umbrella
   has reached, each on its own native runner: Linux and macOS, on x64 and arm64, from stage 0,
   and Windows on both from stage 33. The gate is what stage 0 measures and
   `docs/ANALYZER-CONFIG.md` records: locked dependencies, a build of both languages with no
   warnings, every lint and analyser, formatting, and the fast tests of both languages (rule 17).
   The repository checks, which do not vary by platform, run once.
2. **No rule is relaxed by an agent.** Code is reshaped to satisfy a rule. An agent never adds an
   `allow`, a `NOLINT`, a warning switch, an ignore file or an allowlist, and never removes or
   weakens a lint, a warning or a tool. When reshaping fails, the agent stops and reports the rule,
   the code, why reshaping fails and the narrowest exclusion that would work. The developer
   decides. A granted exclusion is recorded with its reason in the configuration and in
   `docs/ANALYZER-CONFIG.md`.
3. **Adopt before writing, and adopt only with approval.** A need that an established,
   maintained library meets well is met by that library. A stage SPEC looks for what exists
   before it designs anything of its own, and code of our own is the exception: the SPEC must
   show what is wrong with every candidate, and "it is small enough to write" is not a reason.
   What fits is judged by the criteria of `docs/DEPENDENCIES.md` (stage 0): maintenance, the
   amount of `unsafe` and of transitive dependencies, a clean build under the configuration on
   every platform reached, and fitness for the architecture (no hidden threads, no hidden I/O in
   a pure crate). No dependency is adopted by an agent: the SPEC proposes each direct dependency
   with what it found, and the developer approves each one directly; approving a SPEC does not
   approve the dependencies it names. Each adoption, and each decision to write our own, is
   recorded in `docs/DEPENDENCIES.md` with its reason and what was rejected. The licence,
   advisory and source policy is a configuration file the developer owns, enforced over the
   whole graph by the gate. KDE Frameworks follow §14 of the architecture. Before stage 33 a
   dependency's fitness for Windows, a KDE Framework's included, is assessed from its own
   documentation and CI and recorded as a claim; stage 33 tests every recorded claim, and a
   dependency that fails there is replaced there. To try a candidate on the platforms reached
   before proposing it, a SPEC may use the on-request probe workflow of stage 0 on a scratch
   branch.
4. **The architecture is followed, and changed only in the open.** A stage that finds the design
   must change proposes the change to the developer first. `ARCHITECTURE.md` is then rewritten in
   place so that it states the current design and nothing else.
5. **A stage closes on evidence.** Its rows of §17 pass. A new gate is shown to catch a planted
   failure before it is relied on. A stage that adds a parser adds its totality property and fuzz
   target; a stage that adds a view adds the law of views for it; a stage that adds an operation
   adds its three ends to the convergence harness. Every test is written the way
   `docs/TESTING.md` says (stage 0); a stage that needs a kind of test the document lacks
   proposes the addition to the developer first.
6. **The wire is checked against real servers.** A stage that adds or changes anything sent or
   received adds live tests against the servers of stage 2, and against the providers its stage
   names, with recorded exchanges from each, and enters every tolerance in the deviations
   register. A server is excused from a live test only by a recorded limitation: its own answer,
   kept in the corpus. Where a stage must break an exchange with a real server, it does so through
   the fault-injecting proxy of stage 2.
7. **Every feature holds at scale.** A stage that touches the read path runs the stall detector and
   the million-message fixture, and records its measurements with the hardware they were taken on.
8. **Current practice is looked up, not remembered.** Rust, Qt, CXX-Qt and the C++ tooling move
   quickly, and CXX-Qt is before 1.0. A stage that leans on a language feature, an API or a tool
   option confirms it against current documentation and a build.
9. **The interface is usable by everyone from the start.** From stage 10, every string the user sees
   goes through `tr()`, every control is reachable by keyboard and carries an accessible name, and
   no meaning is carried by colour alone. The core never produces text for the user: a fault, a
   refusal, an account's condition and a notification each reach the interface as a closed code
   with typed parameters, and the interface owns every word.
10. **Nothing private is logged or recorded.** Error text and logs never hold message content,
    addresses or credentials (§16). A corpus holds only synthetic material, published test
    material, and exchanges recorded from accounts created for testing, with secrets removed. A
    malformed message met in real use enters a corpus as a synthetic reproduction of its defect.
11. **SPEC before PLAN, PLAN before code.** A stage starts when the stages it needs have closed.
12. **One pull request per stage.** A stage's SPEC, PLAN and work are committed on its own
    branch. When every task has been implemented, reviewed and verified, one agent runs every
    test, fast and slow, on the host, fixes what the run finds, and runs them all again until
    every one passes. Only then is the branch pushed and the pull request raised. A CI failure is
    fixed by updating that pull request. It is merged when CI is green, and the stage closes
    with it.
13. **From stage 32 the developer's data is kept.** Until the pre-release, a database may be
    discarded when its schema changes. From stage 32, every schema change ships a migration and a
    fixture database of the schema it leaves behind, and local-only data is never lost (§8).
14. **A stage starts when every stage in its Needs column has closed** (§5 of this document), not
    merely when its number comes up. From stage 33, Windows is in every stage's gate.
15. **Every capability is reachable from the command line.** From stage 15, a stage that adds
    something the user can do adds it to the command-line interface in the same stage, unless it
    is inherently visual, and tests it end to end through the command line, with no Qt present.
16. **Evidence that needs a desktop is taken on one.** What a CI runner cannot show (the
    credential store, notifications, the tray, sleep and wake, installing a package) is shown on
    the macOS host and in arm64 virtual machines, and recorded in the stage's pull request as what
    was done and what was seen. Linux is shown twice wherever the desktop matters: on a
    Fedora-based machine with KDE Plasma and on a Debian-based machine with GNOME, both on
    Wayland. Windows evidence begins at stage 33. x64 is proven by CI alone.
17. **Tests are in two groups.**
    - *The fast group covers everything.* Every crate and every C++ unit has fast tests, and a
      behaviour that only a slow test covers is an exception the stage's SPEC names. A fast test
      runs in-process, with no network, no container, no window and no waiting on real time. The
      whole group stays within the budget stage 0 sets.
    - *The slow group holds the rest:* any test that takes long, fuzzing, integration tests
      (real servers, the fault-injecting proxy, more than one process), interface tests (anything
      that creates a window), benchmarks and soak runs.
    - *`just ci` and CI run the fast group.*
    - *An agent implementing or reviewing a task* runs the tests that task added or changed, and
      the whole fast group. It does not run the slow group.
    - *The slow group runs in full once per stage,* at its end (rule 12), and on request.
18. **Standards are found and followed.** A stage's SPEC names every published standard that
    bears on its work: RFCs, ISO and IEC standards, W3C and Unicode specifications, the
    freedesktop.org specifications, and each platform's own guidelines. The stage implements what
    they say. Nothing of our own is invented where a standard exists. Where the project must
    depart from one, the departure is put to the developer and entered in the deviations register
    with its reason. `docs/STANDARDS.md` records each standard, the stage that implements it and
    how far; texts whose licence allows it are kept in the repository.
19. **The interface follows current practice.** From stage 10, a stage with interface work designs
    it against `docs/INTERFACE-PRINCIPLES.md` (stage 9) and the current guidelines of each desktop
    it runs on. Its SPEC shows the design in pictures before it is built, and the developer looks
    at what was built before the stage closes.
20. **Accessibility is complete in every stage, not added at the end.** The target is the current
    Web Content Accessibility Guidelines at level AA, as EN 301 549 applies them to desktop
    software; stage 9 confirms the versions. A stage with interface work closes only when its
    windows are operated by keyboard alone, give every control a name, a role and a state that
    assistive technology can read, honour the system's text size, contrast and motion settings,
    and pass the automatic checks, which inspect what is exposed without a screen reader.
    Testing with screen readers themselves is deferred until after 1.0, by the developer's
    decision; nothing may be built in a way that such testing would have to undo.
21. **Every language and script.** Text is Unicode from the wire to the screen. Nothing assumes a
    script, a direction, a word boundary or a length. Right-to-left and mixed-direction text, CJK
    text and its input methods, combining sequences and emoji are handled by design. Sorting,
    searching, dates, numbers and plurals follow the user's locale through the Unicode standards,
    not rules of our own. From stage 10, the slow group runs every window under a pseudo-locale,
    a right-to-left locale and a CJK locale.
22. **Security is designed in.** `docs/THREAT-MODEL.md` (stage 3) says what is protected and from
    whom. A stage's SPEC adds its threats and how each is met, drawing on OWASP's verification
    standard and its guidance for desktop applications where they apply, and on the security
    considerations of the standards it implements. Every default is the safe one; a weaker
    setting is the user's explicit choice. Whatever reads untrusted bytes is fuzzed. The run at a
    stage's end (rule 12) includes a review of the stage's changes against the threat model.

## 5. Stage map

"Owns" names the rows of the architecture's verification table (§17) a stage first makes pass, or
the feature area of §2 it delivers.

| # | Stage | Needs | Owns |
| --- | --- | --- | --- |
| | **Foundation** | | |
| 0 | Foundation | — | Layer direction; no `unsafe` outside the bridge; the C++ is sound; dependencies are known and licensed |
| 1 | Verification toolkit | 0 | The mechanisms for properties, fuzzing, benchmarks and controlled time |
| 2 | Test servers | 0 | Backends read real servers (the harness and the corpus) |
| 3 | Security baseline | 0 | Security (the bar) |
| | **Mechanisms, on a fake backend** | | |
| 4 | Domain | 1, 3 | Domain has no effects; closed sets are handled exhaustively |
| 5 | Store | 4 | The store survives a crash; every past schema opens |
| 6 | Live views | 5 | The law of views |
| 7 | Bridge and item models | 6 | Item models obey Qt's contract; the GUI thread never waits (the detector) |
| 8 | Session and runtime | 7 | Session logic is right; Session has no effects |
| 9 | Interface principles | 3 | Interface practice, accessibility and languages (the bar) |
| 10 | Application shell | 8, 9 | Interface practice, accessibility and languages (the checks) |
| 11 | Commands and pending state | 10 | — |
| 12 | Backend contract and pulling | 11 | The engine converges (pulling) |
| 13 | Outbox replay | 12 | The engine converges (pushing); a message is never sent twice (the harness) |
| 14 | Blobs | 13 | The store survives a crash (files) |
| 15 | Headless mode and command line | 14 | Headless |
| | **Mail on JMAP** | | |
| 16 | Accounts and credentials | 15 | Accounts (credential store) |
| 17 | JMAP: connection and mailboxes | 2, 16 | Backends read real servers (first use) |
| 18 | JMAP: message list | 17 | The GUI thread never waits (a million real rows) |
| 19 | MIME | 4 | Parsers are total |
| 20 | Message generation | 19 | Parsers are total (round trips) |
| 21 | Reading: plain text | 18, 19 | Reading |
| 22 | Reading: HTML | 21 | Reading (HTML, remote content) |
| 23 | Attachments | 21 | Reading (attachments) |
| 24 | Organising | 21 | Organising |
| 25 | Composing and drafts | 20, 24 | Writing |
| 26 | Sending | 25 | A message is never sent twice (JMAP) |
| 27 | Rich-text composing | 22, 26 | Writing (rich text, spell checking) |
| 28 | Staying current | 24 | Staying current (push) |
| 29 | Notifications and tray | 28 | Staying current (the desktop) |
| 30 | Search | 21 | Organising (search) |
| 31 | Conversations | 24 | Reading (conversations) |
| 32 | JMAP compatibility pass and pre-release | 22–31 | Backends read real servers (JMAP, complete) |
| | **Three platforms** | | |
| 33 | Windows | 32 | Platform (Windows) |
| | **IMAP and SMTP** | | |
| 34 | IMAP: connection and mailboxes | 33 | Backends read real servers (IMAP) |
| 35 | IMAP: synchronising messages | 34 | The engine converges (IMAP) |
| 36 | IMAP: writes | 35 | Organising (IMAP) |
| 37 | SMTP submission | 36 | A message is never sent twice (SMTP) |
| 38 | IMAP: staying current | 35 | Staying current (IDLE) |
| 39 | IMAP: search and conversations | 35 | Organising and reading (IMAP) |
| 40 | OAuth2 and autodiscovery | 37 | Accounts (complete) |
| 41 | Provider compatibility pass | 36–40 | Backends read real servers (IMAP and SMTP, complete) |
| | **Filters** | | |
| 42 | Server-side filters and vacation | 41 | Filters (server) |
| 43 | Client-side rules | 42 | Filters (client) |
| | **Contacts, calendar and tasks** | | |
| 44 | Contacts: the family | 33 | Contacts |
| 45 | Contacts over JMAP | 44 | Contacts (JMAP) |
| 46 | DAV and CardDAV | 45 | Contacts (CardDAV) |
| 47 | Contacts in mail | 45 | Writing (address completion) |
| 48 | Calendar: events, recurrence and time | 33 | Calendar (data) |
| 49 | Calendar: views and editing | 48 | Calendar (interface) |
| 50 | Calendar over JMAP | 49 | Calendar (JMAP) |
| 51 | Calendar over CalDAV | 46, 50 | Calendar (CalDAV) |
| 52 | Invitations | 51 | Calendar (invitations) |
| 53 | Reminders and availability | 51 | Calendar (reminders, free and busy) |
| 54 | Tasks | 51 | Tasks |
| 55 | Collaboration compatibility pass | 41, 47, 52–54 | Backends read real servers (contacts, calendar and tasks, complete) |
| | **Security** | | |
| 56 | OpenPGP | 41 | Security (OpenPGP) |
| 57 | S/MIME | 56 | Security (S/MIME) |
| | **Release** | | |
| 58 | Import, export and printing | 41 | Platform (files, printing, `mailto:`) |
| 59 | Accessibility | 43, 55, 57, 58 | Platform (accessibility) |
| 60 | Translation | 59 | Platform (translation) |
| 61 | Performance and robustness pass | 60 | The GUI thread never waits (the whole program); every past schema opens (complete) |
| 62 | Security audit | 61 | Security (complete) |
| 63 | Packaging and 1.0 | 62 | Platform (packages) |

**Milestones.** What the developer can do once the named stage closes.

| After | The program |
| --- | --- |
| 14 | Shows a fake account of a million messages, changed by commands, online and offline |
| 15 | Does the same from a terminal, with no window |
| 21 | Reads the developer's own mail from a JMAP server |
| 26 | Sends mail |
| 32 | Is in daily use on JMAP, on the developer's own machine |
| 33 | Runs on Windows |
| 41 | Does all of the above on IMAP and SMTP accounts, the large providers included |
| 55 | Holds contacts, calendars and tasks, on every kind of account |
| 63 | Is released as 1.0 on six platforms |

## 6. Stages

Each entry says what the stage is for, what it delivers, what its SPEC must assess among existing
tools and libraries, where it stops, and when it closes. "Closes when" adds to rule 1; it never
replaces it. "Assesses" names questions, not answers.

### Foundation

#### 6.0 Foundation

- **For:** a repository in which every later stage can run the whole gate from its first commit.
- **Delivers:**
  - the Nim skeleton removed, and with it every Nim tool and file;
  - a Cargo workspace holding the units of §6, each with the minimum that builds, and a
    CMake top-level build with a C++ `main`, one window and one bridge object that calls Rust;
  - the measured configuration: the Rust compiler's lints, every Clippy group, the formatter, the
    documentation lints and the dependency policy; the C++ compilers' warnings, the static
    analysers for C++ and for Qt usage, the formatter, Qt's strictness macros and the sanitizers;
    what is excluded for CXX-Qt's generated code, and how narrowly;
  - `docs/ANALYZER-CONFIG.md`, to the standard of the .NET project's: decisions, versions, the
    files, each exclusion with its reason, the gate, what is not enforced, pitfalls, and a
    verification log;
  - the guarantees the build can already give: the dependency graph checked against §6,
    `unsafe` forbidden outside the bridge, the effectful standard-library APIs banned in the pure
    crates, wildcard arms on our own enums refused, and the program built to abort on panic;
  - the measurement of what a panic does at the bridge (§16);
  - `mise.toml` as the one place a tool version is written, with every other pin checked against
    it; a `Brewfile` for what Homebrew provides; locked dependencies for both languages;
  - a `justfile` whose `ci` recipe is mirrored job for job by a CI workflow on Linux and macOS,
    each on x64 and arm64, and an on-request probe workflow that builds a scratch branch on the
    same four;
  - `docs/TESTING.md`, the testing methodology, to the same standard as the configuration
    document and found the same way, by trying each choice on a build:
    - the kinds of test and what each is for: example and table-driven tests, properties,
      model-based tests against a reference, fuzzing, golden files, fault and crash injection,
      integration tests, interface tests, benchmarks;
    - the runner and libraries chosen for each kind, in Rust and in C++ with Qt;
    - how a property is written: generators, case counts, shrinking, seeds that reproduce a
      failure, and how a failing case becomes a permanent test;
    - where fuzzing applies and how: which boundaries get a target, how corpora and crashes are
      kept, how long each target runs, and which sanitizers run with it;
    - how time, randomness, the file system and the network are controlled, so that no test
      depends on the machine or the moment;
    - what makes a test good here: what it must assert, when a test double is allowed, how
      tests are named and placed, and that a flaky test is a defect;
    - how the strength of the tests is measured, by coverage and by planted or generated
      defects, and what those measurements are used for;
  - the two test groups of rule 17: how a test is marked slow in each language, recipes that run
    the fast group, the slow group and both, a time budget for the fast group, and a check that
    fails when the group exceeds it;
  - REUSE compliance with an inline SPDX header on every code file; workflow linting and pinning;
    a secrets scan over the whole history; Renovate;
  - `docs/STANDARDS.md`, the register of every standard the project implements, with the stage
    that implements it and how far (rule 18);
  - `docs/DEPENDENCIES.md`, the project's foundational libraries, decided before any layer is
    built on habits of its own:
    - for each need that crosses the crates (errors, logging and diagnostics, serialisation,
      time, Unicode text, identifiers, collections, concurrency beyond the async runtime,
      cryptography and transport security, and whatever else the survey finds), the library
      adopted, or the finding that the standard library or Qt already serves, with the reason
      and what was rejected;
    - the same for the C++ side: which Qt modules are used, and which needs a KDE Framework or
      another library would meet;
    - the criteria rule 3 judges a candidate by, and how a later stage records what it adopts;
  - `AGENTS.md` and `CLAUDE.md` carrying the rules of §4, and a README that describes what is
    there.
- **Assesses:** the Rust edition and toolchain policy; the C++ standard; which compilers the gate
  uses on each platform; each lint group and analyser check, one conflict at a time; how CMake
  drives Cargo; the dependency-policy tool; how Qt reaches CI runners; for each kind of test,
  the runners and libraries current in each language (property testing, fuzzing, golden files,
  coverage, mutation testing, Qt's own test support); the libraries the Rust and Qt communities
  have settled on for each foundational need, judged against the architecture and not by
  popularity alone.
- **Stops at:** no mail, no store, no session logic. The window proves the toolchain and nothing
  else.
- **Closes when:** `docs/ANALYZER-CONFIG.md` describes four platforms as measured; the developer
  has decided each library `docs/DEPENDENCIES.md` proposes, and each one adopted builds clean
  under the configuration; the developer approves `docs/TESTING.md`, and each tool it names is
  shown working under the configuration by one real test on stage 0's code; a planted violation
  of each kind (a lint in each language, an analyser finding, an unformatted file, a
  dependency against the policy, a crate edge against §6, `unsafe` outside the bridge, a missing
  licence header, an unpinned action, a secret, a fast group over its budget) fails the gate; CI
  is green on all four platforms.

#### 6.1 Verification toolkit

- **For:** the harnesses `docs/TESTING.md` designs, built once and proven before the layers rely
  on them.
- **Delivers:** on the libraries stage 0 chose: property-based testing; coverage-guided fuzzing
  with its own recipe and on-request workflow; a benchmark harness that records results with
  their hardware; a controllable clock;
  golden-file comparison; a deterministic generator of synthetic mail as raw messages, up to a
  million of them, which depends on no crate of ours. Each is placed in its group: a property
  runs few cases in the fast group and many in the slow one; fuzzing and benchmarks are slow.
- **Assesses:** nothing new is expected. Where building a harness shows a choice of stage 0 to be
  wrong, the change is proposed to the developer and `docs/TESTING.md` is rewritten in place.
- **Stops at:** the mechanisms and one real use of each. The Qt-side mechanisms belong to stage 7.
- **Closes when:** each mechanism catches a planted defect of the kind it exists for.

#### 6.2 Test servers

- **For:** real servers to test against, and a corpus of what they actually send.
- **Delivers:** Stalwart and the further servers the SPEC chooses, in containers at pinned
  releases, with seeded accounts, mail, calendars and contacts; recipes to start, stop, reset and
  inspect each; a corpus of recorded exchanges naming the server and release each came from; the
  deviations register; a fault-injecting proxy that can break an exchange before, during and
  after each direction of it; an account of a million messages seeded from stage 1's generator;
  an on-request workflow that runs the live suite.
- **Assesses:** which servers stand beside Stalwart for each protocol; existing fault-injecting
  proxies.
- **Stops at:** no client code. The servers are exercised with plain protocol tools.
- **Closes when:** from a clean machine, one recipe brings every server up and each answers a
  seeded account over every protocol it is listed for.

#### 6.3 Security baseline

- **For:** the security bar, set before anything is built that must meet it (rule 22).
- **Delivers:**
  - `docs/THREAT-MODEL.md`: what is protected, who attacks (a hostile message, a hostile or
    compromised server, the network, another program on the machine, a compromised dependency),
    and where the trust boundaries lie;
  - the security requirements later stages are held to, each naming its stage, drawn from OWASP's
    verification standard and its guidance for desktop applications where they apply, and from
    the security considerations of the protocols' own standards;
  - the decisions later stages depend on: transport security and certificate handling, what is
    encrypted at rest, where a secret may exist, what may be logged;
  - hardened builds of both languages, measured into `docs/ANALYZER-CONFIG.md`;
  - known-vulnerability checks on dependencies in the gate, and a software bill of materials;
  - `SECURITY.md`, saying how a vulnerability is reported;
  - the review checklist an agent applies at each stage's end.
- **Assesses:** tools for vulnerability scanning, bills of materials and checking that hardening
  took effect; published threat models and past vulnerabilities of mail clients, as input.
- **Stops at:** mitigations that belong to later stages. This stage sets the bar and the checks.
- **Closes when:** the developer approves the threat model; every requirement names a stage; a
  planted dependency with a known vulnerability, and a build with hardening removed, each fail
  the gate.

### Mechanisms, on a fake backend

These stages build what §7 to §13 describe, once, with no real server. Each widens the thread
stage 0 laid through the units.

#### 6.4 Domain

- **For:** the vocabulary every other crate speaks (§7).
- **Delivers:** identifier types and `ServerRef`; the notion of an entity kind; change sets, view
  definitions and diffs; commands and operations as plain values; open registries with the raw
  value kept; distinct forms for absent, empty and unknown; the first mail entities (account,
  mailbox, message metadata, keyword, thread, identity); the two strictness paths, for what the
  user typed and for what a server sent; text as Unicode, compared, normalised and segmented by
  the Unicode standards' rules; internationalised addresses and domain names.
- **Assesses:** small pure helper libraries (dates, Unicode text, collections) against the
  standard library.
- **Stops at:** message bodies and MIME (stage 19); contacts, calendar and tasks (stages 44 to 54).
- **Closes when:** properties hold for every parser and constructor; an invalid value cannot be
  built from outside the crate; the crate has no effectful dependency.

#### 6.5 Store

- **For:** durability, and the one place SQL lives (§8).
- **Delivers:** the database, its settings and numbered forward-only migrations; the single writer
  and the readers; transactions that publish one change set each, in commit order; the sync cursor
  committed with the changes it covers; server-held and local-only data kept apart; refusal of a
  database newer than the program; a loader that turns stage 1's synthetic mail into a database,
  for the benchmarks of later stages.
- **Assesses:** the SQLite binding and how SQLite itself is built and shipped; how queries are
  written and checked.
- **Stops at:** live views (stage 6), the outbox (stage 11) and blob files (stage 14).
- **Closes when:** tests that stop the writer at every step of a transaction reopen to a committed
  state; a fixture database of the first schema version migrates in CI; a million-message fixture
  loads within a recorded time.

#### 6.6 Live views

- **For:** the only way the interface reads data (§9).
- **Delivers:** list, record and aggregate views defined by values; diffs (inserted, removed,
  moved, changed, reset); the way a view is kept current, chosen and measured; rows fetched by
  identifier off the caller's thread; opening and closing at no standing cost.
- **Assesses:** incremental maintenance against re-running and comparing; what SQLite offers for
  noticing changes.
- **Stops at:** Qt. Views are exercised from Rust tests.
- **Closes when:** the law of views holds under property tests of random change sequences; a
  million-row view opens, and absorbs one change, within recorded budgets.

#### 6.7 Bridge and item models

- **For:** carrying views to Qt as ordinary item models (§13).
- **Delivers:** a list model that replays diffs between Qt's begin and end calls; the bounded row
  cache and placeholder rows; record and aggregate objects; coalesced delivery to the GUI thread;
  Qt's model tester and the 16 ms stall detector in test builds; the Qt view class chosen by its
  measured cost per row.
- **Assesses:** what CXX-Qt's current release offers for item models and threading, and where
  plain `cxx` or hand-written C++ serves better.
- **Stops at:** view-models and session state (stage 8). The window shows a fixture table only.
- **Closes when:** the model tester passes under random diffs; a million rows scroll with no stall
  reported; `ARCHITECTURE.md` records the measured per-row cost.

#### 6.8 Session and runtime

- **For:** the Elm loop and the composition root (§12, §15).
- **Delivers:** `Msg`, `Model`, `update` and `Effect`; view-models projected from `Model` and
  compared before notifying; the loop on its own thread; the runtime that starts, connects and
  stops every part in order, and the handle a front end holds; view-model objects in the bridge;
  views opened and closed as effects; the measured delay of the hop between the GUI and session
  threads.
- **Assesses:** channel and thread primitives; how view-model comparison is written without
  repetition.
- **Stops at:** real features. The messages are those the fixture table needs.
- **Closes when:** table-driven tests of `update` pass with no thread and no mock; the same
  messages always give the same model and effects; start-up and shutdown leave no thread behind.

#### 6.9 Interface principles

- **For:** deciding how zganda looks and behaves before a window is built, in a form the developer
  can judge by looking (rules 19 to 21).
- **Delivers:**
  - `docs/INTERFACE-PRINCIPLES.md`: the principles of interaction, each with its source in the
    current guidelines of the desktops zganda runs on (Apple's, GNOME's, KDE's and Microsoft's),
    and what zganda does where they differ;
  - the arrangement of windows and panes, navigation, and the keyboard model;
  - the accessibility standard and level the program meets, and the checks every window passes;
  - the requirements of language and script: mirroring for right-to-left, CJK text and input
    methods, text that grows in translation, fonts and their fallbacks;
  - how security and privacy states are shown, from stage 3's model;
  - wireframes of the mail windows, the composer, account set-up and settings;
  - the checklist a reviewing agent applies to every later stage's interface.
- **Assesses:** the current guidelines themselves, and how far Qt Widgets follows each without
  help; established mail clients, for what to keep and what to avoid; a way of making and keeping
  wireframes.
- **Stops at:** no code. Contacts, calendar and tasks are designed in their own stages, under these
  principles.
- **Closes when:** the developer approves the document and the wireframes; every principle cites
  its source; the checklist is specific enough for an agent to fail a design with it.

#### 6.10 Application shell

- **For:** the frame every later feature is placed in (§14).
- **Delivers:** the main window and its panes; several windows over one loop; menus, actions and
  shortcuts; window state that only the widgets need, kept by Qt; banners and dialogs driven by
  `Model`; the effects only the interface can perform (file dialogs, opening a link); the closed
  codes by which the core's faults and conditions reach the interface's own words; logging that
  is safe to share; what the user is shown after a crash; platform look, light and dark; the
  conventions of rules 9 and 19 to 21, with their checks as tests: translations loaded, every
  window run under a pseudo-locale, a right-to-left locale and a CJK locale, and the automatic
  accessibility checks.
- **Assesses:** Qt's own facilities for window state, actions and theming against small additions;
  a logging library.
- **Stops at:** anything about mail. Panes hold the fixture views.
- **Closes when:** headless Qt tests drive the shell by keyboard alone; a second window opens and
  closes without disturbing the first; a planted fault reaches the user as a banner; a planted
  untranslated string, a clipped label and an unlabelled control each fail a test.

#### 6.11 Commands and pending state

- **For:** the local half of every change (§10).
- **Delivers:** accepting a command as one transaction; application settings as the first
  local-only data, changed by the first command; the outbox as local-only data; the pure
  expansion of a command into operations; what the user sees computed as the server's last known
  state with pending operations on top, in every view; operations that refer to content and never
  own it.
- **Assesses:** nothing external is expected; the SPEC confirms it.
- **Stops at:** carrying operations to a server (stage 13).
- **Closes when:** a command changes the fixture views with no backend present, survives a
  restart, and the law of views still holds with pending operations in play.

#### 6.12 Backend contract and pulling

- **For:** the seam protocols plug into, and the engine's reading half (§11).
- **Delivers:** one trait per kind of service; a scriptable fake backend; the engine's task tree
  per account; scheduled pulls applied with their checkpoint in one transaction; the translation
  between server references and local identifiers; each account's condition as a value; the clock
  and secrets ports; back-off and concurrency limits.
- **Assesses:** how asynchronous traits are best written in current Rust; what of Tokio's
  ecosystem the engine needs beyond Tokio itself.
- **Stops at:** pushing (stage 13) and blobs (stage 14).
- **Closes when:** under scripted and generated server histories with injected faults and a
  controlled clock, the store converges on the fake server; one account failing never stops
  another.

#### 6.13 Outbox replay

- **For:** the engine's writing half (§10, §11).
- **Delivers:** operations replayed in order per account; the three ends (applied, refused,
  unknown); an applied entry kept until the store holds server state that includes it; dependent
  operations refused or held with the one they depend on; unknown ends settled by evidence or by
  the user; the delay that makes undo possible.
- **Assesses:** nothing external is expected; the SPEC confirms it.
- **Stops at:** any real protocol's evidence for an unknown end.
- **Closes when:** the harness breaks the exchange at every point of every operation and the
  visible state never steps back, nothing is lost, and a send is never repeated on a guess.

#### 6.14 Blobs

- **For:** bodies and attachments as files beside the database (§8).
- **Delivers:** blob files named by the store, durable before the row that names them; the sweep
  of unnamed files; "not yet local" as a state in record views; fetching through the contract,
  streamed to disk; the first download policy; local-only blobs for content the user wrote.
- **Assesses:** how durable file writes are done correctly on each platform.
- **Stops at:** interpreting a blob's content.
- **Closes when:** crash tests at every step leave no row naming a missing file and no file that
  survives a sweep unnamed; a blob larger than any buffer is fetched with bounded memory.

#### 6.15 Headless mode and command line

- **For:** a second front end, which proves that the core needs no interface (§6), and a way to
  drive every later feature end to end without Qt.
- **Delivers:** a command-line program on the runtime handle, with no Qt linked; a headless mode
  that keeps accounts synchronised with no window; the way a second invocation reaches the
  instance that holds the store, whether that instance is headless or has windows; output for
  people and for scripts; exit codes; verbs for everything stages 4 to 14 can do.
- **Assesses:** argument-parsing and output libraries; local inter-process mechanisms on each
  platform; how each platform's service manager starts and stops a headless instance.
- **Stops at:** anything the mechanisms cannot yet do. Later stages add their verbs (rule 15).
- **Closes when:** the fake account is synchronised, listed and changed from a terminal with no
  display present; a command issued while another instance runs reaches that instance, and the
  store still has one writer; scripted output is locked by golden files.

### Mail on JMAP

Each stage from here adds one capability across every layer it needs, against the developer's own
kind of server.

#### 6.16 Accounts and credentials

- **For:** accounts the user can add, change and remove.
- **Delivers:** the account model and its services as local-only data; the account dialogs; the
  secrets port implemented on the credential store of macOS and of Linux; the "needs credentials"
  condition and its prompt, in a window and in a terminal.
- **Assesses:** a credential-store library for both languages' sides, against direct platform
  calls.
- **Stops at:** any real protocol. The stage is proven on the fake backend.
- **Closes when:** a secret is shown never to reach the database, a log or an error; removing an
  account removes its data and its secret.

#### 6.17 JMAP: connection and mailboxes

- **For:** the first real backend, at its narrowest.
- **Delivers:** the JMAP crate: the session resource, discovery from a domain, authentication,
  request and response handling with its limits; mailboxes pulled and kept current; the mailbox
  tree, arranged from a flat view; unread counts.
- **Assesses:** the HTTP and TLS stack, which every later HTTP protocol will share; JSON handling;
  how much of JMAP Core is written here against taken from a library.
- **Stops at:** messages.
- **Closes when:** the mailboxes of a seeded account on each JMAP test server appear and follow
  changes made on the server; recorded exchanges replay in CI.

#### 6.18 JMAP: message list

- **For:** the message list, at full size.
- **Delivers:** message metadata synchronised, the first time and incrementally, with a strategy
  that keeps a large mailbox usable while it fills; the list with its columns, delegates and sort
  orders; the unified inbox; selection held in `Model`.
- **Assesses:** nothing new is expected beyond stage 17's choices.
- **Stops at:** bodies; conversations (stage 31); changing anything (stage 24).
- **Closes when:** a million-message account on a test server synchronises, scrolls and re-sorts
  with no stall reported; an interrupted first synchronisation resumes from its cursor.

#### 6.19 MIME

- **For:** turning raw messages into domain values, in one pure place (§22).
- **Delivers:** parsing of message and MIME structure, headers in their decoded forms, character
  sets and transfer encodings; body-part selection; every tolerance entered in the deviations
  register.
- **Assesses:** existing Rust mail parsers against the architecture's totality and purity rules.
- **Stops at:** generating messages (stage 20); rendering (stages 21 and 22).
- **Closes when:** fuzzing shows any bytes in, a value or an error out; a corpus of real-world
  malformed messages parses; no parse of a message of bounded size exceeds a recorded time.

#### 6.20 Message generation

- **For:** stage 19's mirror: domain values to a well-formed message, in one pure place.
- **Delivers:** generation of headers, bodies, alternatives and attachments; encodings chosen by
  content; output that is strict, whatever stage 19 tolerates on input (P10).
- **Assesses:** generation by the parser's library first, then other libraries; our own only under
  rule 3.
- **Stops at:** any interface. Composing (stage 25), sending (stages 26 and 37), encryption (stages
  56 and 57) and export (stage 58) all call this.
- **Closes when:** every generated message parses back to the values it was made from, and passes
  an independent validator.

#### 6.21 Reading: plain text

- **For:** opening a message.
- **Delivers:** the reading pane as a record view; headers; the plain-text body; bodies fetched on
  demand and by policy; the raw source; the SPEC's decision on what is taken from
  the server's parsed form and what is parsed locally.
- **Stops at:** HTML (stage 22) and attachments (stage 23); changing anything, marking as seen
  included (stage 24).
- **Closes when:** every message of the corpus opens or shows a located error; a message whose
  body is not yet local opens offline in its honest state.

#### 6.22 Reading: HTML

- **For:** HTML mail, safely.
- **Delivers:** an HTML renderer in the reading pane; sanitising in the core; remote content
  blocked until allowed, per message and per sender; inline images; links opened through the
  interface effect; dark mode.
- **Assesses:** the rendering engines available to a Qt Widgets application, by safety, size,
  start-up cost and fidelity. This is the stage's central decision.
- **Stops at:** composing HTML (stage 27).
- **Closes when:** a test shows that displaying any message of a hostile corpus causes no network
  request, no script execution and no file access; the first paint of a large message is within a
  recorded budget.

#### 6.23 Attachments

- **For:** what a message carries.
- **Delivers:** the attachment list; saving, opening and dragging out; inline display of images;
  size and type shown before download.
- **Assesses:** file-type detection; safe handling of names and paths on each platform.
- **Closes when:** a hostile file name cannot write outside the folder the user chose; a large
  attachment saves with bounded memory.

#### 6.24 Organising

- **For:** the first real writes.
- **Delivers:** flags and keywords, with marking as seen on opening; move, copy, archive, junk and
  delete; creating, renaming and removing mailboxes; drag and drop; multiple selection; undo; each
  as a command, expanded to JMAP operations.
- **Stops at:** creating messages.
- **Closes when:** each operation reaches each of its three ends against the JMAP test servers,
  with the exchange broken at every point by stage 2's proxy; a flag never flips back.

#### 6.25 Composing and drafts

- **For:** writing a message.
- **Delivers:** the composer window, with the widget's document as the buffer; reply and forward
  with quoting; identities and signatures, held by the server where it holds them and locally
  where it does not; attachments; drafts as local entities that reach the server.
- **Stops at:** sending (stage 26); rich text (stage 27).
- **Closes when:** a draft survives a crash at any moment; a refused draft operation never
  destroys the text; a reply to each message of the corpus quotes it correctly.

#### 6.26 Sending

- **For:** sending, exactly once.
- **Delivers:** the send command and its expansion on JMAP; undo send; the sent copy; failures
  reported without hiding that a message was sent; the outbox shown to the user.
- **Closes when:** the harness of stage 13, on real JMAP servers, breaks a send at every point and
  no message arrives twice; a message sent through each test server arrives.

#### 6.27 Rich-text composing

- **For:** the rest of writing.
- **Delivers:** rich-text editing, sent as HTML with a plain-text alternative; inline images; spell
  checking.
- **Assesses:** Qt's rich-text editor against the HTML mail clients accept; spell-checking
  libraries, KDE's tier 1 framework among them.
- **Closes when:** what is composed is displayed the same by stage 22's renderer and passes its
  sanitiser unchanged.

#### 6.28 Staying current

- **For:** learning of changes without polling.
- **Delivers:** waiting for the server's announcements through the contract; JMAP's event stream;
  reconnection, back-off, and reaction to the network and to sleep and wake.
- **Assesses:** how network and power changes are observed on each platform.
- **Closes when:** a change made on a test server appears without a pull being scheduled; a
  dropped connection is noticed and resumed without loss or duplication.

#### 6.29 Notifications and tray

- **For:** the desktop's attention.
- **Delivers:** new-mail notifications; the tray icon; the unread badge; running with no window;
  each as an effect the interface performs for the session.
- **Assesses:** Qt's own notification and tray support on each platform against platform calls.
- **Closes when:** a notification never shows content the user has set to private; the effects are
  covered by tests of `update` alone.

#### 6.30 Search

- **For:** finding mail.
- **Delivers:** a local full-text index behind the store; a search as a view definition; search on
  the server for what is not local; the search bar and quick filters.
- **Assesses:** SQLite's own full-text search against a separate index, by size, speed and
  language handling.
- **Closes when:** a search over a million messages answers within a recorded budget; local and
  server results merge without duplicates.

#### 6.31 Conversations

- **For:** the threaded message list (§22).
- **Delivers:** a list view whose rows are threads, computed by the store; the conversation in the
  reading pane; commands that act on a whole conversation.
- **Closes when:** the law of views holds for thread rows; a million-message mailbox opens threaded
  with no stall reported.

#### 6.32 JMAP compatibility pass and pre-release

- **For:** one deliberate sweep, and the first use in earnest.
- **Delivers:** the full live suite on the newest release of each JMAP server; a refreshed corpus
  and a complete deviations register; an unsigned build for macOS and Linux, which the developer
  installs and uses daily; the first schema fixture of rule 13; a list of what daily use finds,
  each item assigned to a stage.
- **Stops at:** signing and distribution (stage 63).
- **Closes when:** every live test passes or is tied to a recorded server limitation, and the
  developer has used the build for their own mail for an agreed period.

### Three platforms

#### 6.33 Windows

- **For:** the third platform, before the code base grows further.
- **Delivers:** Windows builds on native x64 and arm64 runners, and the gate extended to all six
  platforms; the configuration measured for Windows; every platform port (paths, credential
  store, notifications, tray, network and power events, the headless instance) implemented for
  Windows; every dependency claim recorded under rule 3 tested; the Windows virtual machine for
  hands-on evidence; a runnable package.
- **Assesses:** the Windows toolchain for each language; how Qt is obtained there; the Windows
  interface or library behind each port; how the arm64 Windows machine is provided.
- **Stops at:** an installer (stage 63).
- **Closes when:** CI is green on six platforms; the slow group passes on Windows
  wherever it can run there; an agreed list of tasks is carried out by hand in the virtual machine;
  `docs/ANALYZER-CONFIG.md` records the Windows configuration as measured.

### IMAP and SMTP

The contract is now tested by a second, very different protocol. Each stage replays the evidence
of its JMAP counterpart.

#### 6.34 IMAP: connection and mailboxes

- **For:** the second mail backend, at its narrowest.
- **Delivers:** the IMAP crate: connection, TLS, capabilities, password authentication; the
  mailbox list with roles and namespaces; a pool of connections.
- **Assesses:** existing IMAP parsers and clients, by how well each can sit behind a pure protocol
  core; one of our own only under rule 3.
- **Closes when:** the mailboxes of a seeded account on each IMAP test server appear and follow
  changes; a fuzzer shows the response parser total.

#### 6.35 IMAP: synchronising messages

- **For:** IMAP's data in the JMAP-shaped model (§7).
- **Delivers:** metadata and flags synchronised by the best extension a server offers, and
  correctly by the least; identity by the server's own proof only; bodies fetched as blobs; the
  rule for flags that differ between two copies of one message.
- **Closes when:** the convergence harness passes against IMAP servers with and without each
  extension; a million-message mailbox synchronises and resumes.

#### 6.36 IMAP: writes

- **For:** organising, on IMAP.
- **Delivers:** every operation of stage 24 expanded to IMAP; drafts saved to the server; mailbox
  management; the evidence IMAP offers for settling an unknown end.
- **Closes when:** stage 24's evidence, and stage 25's for drafts, holds on the IMAP test servers.

#### 6.37 SMTP submission

- **For:** sending, on IMAP accounts.
- **Delivers:** the SMTP crate: submission with authentication; the three-operation send (submit,
  file the copy, remove the draft); providers that file the copy themselves; identities and
  signatures kept locally, as stage 25 provides for a server that holds none.
- **Assesses:** existing SMTP client libraries; one of our own only under rule 3.
- **Closes when:** stage 26's evidence holds: no message arrives twice, and a failure to file the
  copy never hides that the message was sent.

#### 6.38 IMAP: staying current

- **For:** push, on IMAP.
- **Delivers:** IDLE and its relatives across the mailboxes that matter, within the connection
  limits servers impose.
- **Closes when:** stage 28's evidence holds on the IMAP test servers.

#### 6.39 IMAP: search and conversations

- **For:** stages 30 and 31, on IMAP.
- **Delivers:** server search for what is not local; conversations computed locally where the
  server offers none.
- **Assesses:** the threading algorithms in use, and what servers provide.
- **Closes when:** the same corpus gives the same conversations on a JMAP and an IMAP account,
  apart from differences the deviations register names.

#### 6.40 OAuth2 and autodiscovery

- **For:** accounts at the large providers, and set-up from an address alone.
- **Delivers:** OAuth2 sign-in through the system browser, with token refresh through the secrets
  port, for IMAP, SMTP and JMAP; discovery of an account's servers from its address.
- **Assesses:** OAuth2 client libraries; the discovery mechanisms in use and which databases they
  consult; what each large provider requires of a registered client, which is the developer's to
  arrange.
- **Closes when:** an account at each targeted provider is added from its address alone; a revoked
  token leads to the "needs credentials" condition, not to a failure.

#### 6.41 Provider compatibility pass

- **For:** IMAP and SMTP as the world runs them.
- **Delivers:** the full live suite against the test servers and the targeted providers; each
  provider's departures (labels presented as mailboxes, copies filed by the server, limits)
  handled and entered in the register.
- **Closes when:** every live test passes or is tied to a recorded limitation; every mail feature
  of §2 works on an IMAP and SMTP account.

### Filters

#### 6.42 Server-side filters and vacation

- **For:** rules the server runs.
- **Delivers:** a filter service in the contract; Sieve scripts managed over ManageSieve and over
  JMAP; an editor for common rules that writes Sieve, and a raw editor; vacation replies.
- **Assesses:** Sieve parsers and generators.
- **Closes when:** a rule made in the editor round-trips through each test server and is not
  damaged by a script the editor cannot represent.

#### 6.43 Client-side rules

- **For:** accounts whose server has no filters.
- **Delivers:** rules evaluated in the core when mail arrives, as a pure function from a message
  to commands; the editor of stage 42, shared. The SPEC proposes where rules sit in the
  architecture.
- **Closes when:** rules are covered by tests with no I/O; a rule never runs twice on one message,
  across restarts and several devices as far as the server lets the client know.

### Contacts, calendar and tasks

Each family is built first on the fake backend, then on JMAP, then on its DAV protocol. This is
where §18's claim, that a new kind of data needs no new mechanism, is tested.

#### 6.44 Contacts: the family

- **For:** a second entity family (§18).
- **Delivers:** contacts, groups and address books in Domain and Store; their views; the address
  book window with list, card and editor.
- **Assesses:** the standard data models for contacts as the shape of the domain's.
- **Closes when:** the family works on the fake backend with no change to the store's, the
  engine's or the bridge's generic parts; any change that was needed is proposed under rule 4.

#### 6.45 Contacts over JMAP

- **Delivers:** the contacts service on the JMAP backend.
- **Closes when:** contacts round-trip against each JMAP test server that offers them, with every
  operation reaching its three ends.

#### 6.46 DAV and CardDAV

- **For:** contacts on accounts without JMAP, and the WebDAV layer calendars will reuse.
- **Delivers:** a WebDAV layer (discovery, collections, synchronisation, conditional writes); the
  CardDAV backend; conversion between vCard and the domain.
- **Assesses:** WebDAV, XML and vCard libraries.
- **Closes when:** stage 45's evidence holds on each CardDAV test server; conversion in both
  directions loses nothing the register does not name.

#### 6.47 Contacts in mail

- **Delivers:** address completion in the composer; the sender shown as a contact; adding a sender
  to an address book.
- **Closes when:** completion over a large address book answers within a recorded budget, on the
  GUI thread's terms.

#### 6.48 Calendar: events, recurrence and time

- **For:** the hardest pure logic in the program.
- **Delivers:** calendars and events in Domain and Store; recurrence expansion; time zones and
  their database; alarms as data; views over a range of time.
- **Assesses:** recurrence and time-zone libraries, and how the time-zone database is shipped and
  updated on each platform.
- **Closes when:** property tests agree with an independent reference on recurrence and zone
  transitions; a calendar of many years opens within a recorded budget.

#### 6.49 Calendar: views and editing

- **Delivers:** day, week, month and agenda views; creating and editing events, with recurrence
  and exceptions; several calendars overlaid.
- **Assesses:** existing Qt calendar widgets and components; our own, on Qt's item views, only
  under rule 3.
- **Closes when:** the views are driven headless by keyboard alone; editing one occurrence, this
  and following, or all, each gives the data the reference expects.

#### 6.50 Calendar over JMAP

- **Delivers:** the calendar service on the JMAP backend. The specification was still an
  Internet-Draft when this document was written; the SPEC states the revision it implements.
- **Closes when:** events round-trip against each JMAP test server that offers calendars.

#### 6.51 Calendar over CalDAV

- **Delivers:** the CalDAV backend on stage 46's layer; conversion between iCalendar and the
  domain.
- **Assesses:** iCalendar libraries.
- **Closes when:** stage 50's evidence holds on each CalDAV test server; conversion loses nothing
  the register does not name.

#### 6.52 Invitations

- **Delivers:** invitations recognised in mail and answered from the reading pane; invitations
  sent; updates and cancellations applied; scheduling left to the server where it offers to do
  it.
- **Closes when:** an invitation exchanged between two test accounts, with the calendars on JMAP
  and on CalDAV in each pairing, ends with both calendars agreeing.

#### 6.53 Reminders and availability

- **Delivers:** reminders as notifications, through stage 29's effects; snoozing and dismissal that
  reach the server; free and busy times when a time for an event is chosen.
- **Closes when:** under a controlled clock a reminder fires once, across restarts; a reminder
  dismissed on another device does not fire here.

#### 6.54 Tasks

- **For:** a fourth family, and a last test of §18.
- **Delivers:** task lists and tasks in Domain and Store; their views and editor; the task service
  over CalDAV and over JMAP where a server offers it.
- **Closes when:** tasks round-trip on each test server that offers them.

#### 6.55 Collaboration compatibility pass

- **For:** contacts, calendars and tasks as the world runs them.
- **Delivers:** the sign-in and discovery of stage 40 extended to the DAV services; the full live
  suite against the test servers and the targeted providers; invitations exchanged with mail on
  IMAP and SMTP; each provider's departures handled and entered in the register.
- **Stops at:** providers that offer these only through protocols outside §2 of this document.
- **Closes when:** every live test passes or is tied to a recorded limitation; every contact,
  calendar and task feature of §2 works on a JMAP account and on a DAV account.

### Security

#### 6.56 OpenPGP

- **Delivers:** key storage through the secrets port; key discovery; signing, encrypting,
  verifying and decrypting as pure transformations at the engine's edges; their state shown in
  the reading pane and the composer; search and conversations over decrypted mail by policy.
- **Assesses:** OpenPGP libraries, by audit history, licence and platform reach; the conventions
  for key discovery and for protected headers.
- **Closes when:** messages interoperate in both directions with two other implementations;
  plaintext of an encrypted message is shown never to reach a server, a log or an unintended file.

#### 6.57 S/MIME

- **Delivers:** certificates from each platform's store; signing, encrypting, verifying and
  decrypting; trust shown honestly.
- **Assesses:** cryptographic-message libraries and each platform's certificate store.
- **Closes when:** stage 56's evidence holds for S/MIME.

### Release

#### 6.58 Import, export and printing

- **Delivers:** `.eml` and mbox import and export; printing and saving as PDF; `mailto:` links and
  registration as the system's mail program.
- **Closes when:** an exported mailbox re-imports to equal messages; a hostile `mailto:` link
  cannot attach a file or send without the user.

#### 6.59 Accessibility

- **For:** the whole program at once. Every stage since 10 has passed rule 20 for its own windows;
  this stage checks that they add up.
- **Delivers:** an audit of every window, and of every journey between windows, against the
  standard of rule 20: by keyboard alone, at large text sizes, in high-contrast and
  reduced-motion settings, and by inspecting what each platform's accessibility interface
  exposes; a conformance statement in the standard's own form, which records screen-reader
  testing as not yet done.
- **Assesses:** audit and inspection tools for each platform.
- **Stops at:** testing with screen readers, and with people who rely on them, which follows 1.0.
- **Closes when:** each task of an agreed list is completed by keyboard alone on each platform,
  and the conformance statement has no unexplained failure.

#### 6.60 Translation

- **For:** real languages. The machinery has run since stage 10 (rule 21); this stage proves it
  with translators' work.
- **Delivers:** the translators' workflow and its file formats; complete translations into at
  least one right-to-left language and one CJK language, beside a second left-to-right one; a
  review of dates, numbers, plurals, sorting and searching in each; fonts and fallbacks checked
  on each platform.
- **Assesses:** translation platforms and formats, and how translations are reviewed.
- **Closes when:** every window is used in each proof language with no untranslated, clipped or
  misdirected text, and input methods work in every text field.

#### 6.61 Performance and robustness pass

- **For:** the whole program, held to the architecture's claims at once.
- **Delivers:** the million-message budgets re-measured across every feature; cold start and memory
  measured and bounded; long soak runs with injected faults; a fuzzing campaign over every parser;
  a fixture database for every schema version released to the developer's own installs; database
  upkeep.
- **Closes when:** every budget recorded by an earlier stage still holds, or is changed in the
  open; no stall is reported in a scripted day of use on a million-message account.

#### 6.62 Security audit

- **For:** one deliberate, adversarial pass over the finished program.
- **Delivers:** the threat model walked again against the code; every requirement of stage 3
  shown met, or accepted as a risk by the developer in writing; each trust boundary attacked (a
  hostile corpus of messages, a hostile server, a hostile network, a hostile local program); the
  dependency graph and the build audited; every finding of stage 61's fuzzing triaged.
- **Assesses:** tools for each attack; an independent review, which is the developer's to arrange.
- **Stops at:** new features.
- **Closes when:** no finding above an agreed severity is open, and every fixed finding has a
  test that fails without the fix.

#### 6.63 Packaging and 1.0

- **Delivers:** signed packages for the six platforms; a release workflow that builds them from a
  tag; third-party licence notices and a software bill of materials; the user's manual; version
  1.0.
- **Assesses:** package formats and channels for each platform; what signing requires, which is
  the developer's to arrange.
- **Closes when:** on a clean machine of each platform, both Linux desktops included, the package
  installs, runs, adds an account and passes a smoke suite; the developer releases 1.0.

## 7. Order

Stages run in number order by default. Where a stage needs only stages that have closed (§5), it
may run beside another:

- 1, 2 and 3 beside each other;
- 9 beside 4 to 8;
- 19 and 20 at any time after 4;
- 22, 23, 24 and 30 beside each other once 21 has closed, and 28 and 31 once 24 has;
- 44 to 54 beside 34 to 43;
- 56 and 58 at any time after 41.

Stages 59 to 63 need every stage before them.

**Why this order.**

- Mechanisms come before features because every feature needs all of them, and a mechanism
  reshaped under ten features costs ten times.
- The bridge (stage 7) comes as early as the store allows. It is the least-proven part of the
  stack, and the stage at which CXX-Qt would have to be replaced if it had to be.
- The security baseline (stage 3) comes before the domain, because what is trusted decides how
  strictly input is read and what may be stored.
- The interface principles (stage 9) come before the first real window, while changing the design
  costs a picture and not a program.
- The shell (stage 10) comes before commands and the engine, so that those stages are seen working
  and not only tested.
- JMAP comes before IMAP because the domain is shaped on it; IMAP then tests the contract hardest.
- Reading comes before writing, so that the outbox meets a real server only after pulling is
  trusted.
- The command line comes at stage 15, as soon as the mechanisms exist, so that every feature is
  tested end to end without Qt from its first stage.
- Windows comes at stage 33: late enough that there is a program worth porting, early enough that
  half the stages are built with it in the gate. Until then rule 3 records what each dependency
  claims for Windows, so that the port begins from a list and not from a surprise.
- Each further family goes fake backend, then JMAP, then DAV, so that a fault is known to be in the
  family, the mapping or the protocol.
- Encryption comes after both mail backends, because it touches reading, composing, search and
  storage on each.

**Merges rejected.**

- 0 with 1: stage 0 chooses the test tools and writes down how they are used; stage 1 builds the
  harnesses on them. Kept apart, a failure of the configuration is not mistaken for a failure of
  a harness.
- 6 with 7: the law of views is proven in Rust before Qt can obscure a failure.
- 9 with 10: the design is agreed in pictures before code makes it expensive to change.
- 11 with 13: what the user sees is settled before the network can disturb it.
- 20 with 25: generation is proven as pure logic before a window depends on it.
- 25 with 26: a draft must be safe before anything is sent.
- 48 with 49: recurrence and time zones are proven as pure logic before a view depends on them.

## 8. Stage documents

| Document | Path | Holds |
| --- | --- | --- |
| SPEC | `docs/superpowers/specs/YYYY-MM-DD-stage-NN-<name>-design.md` | The stage's design |
| PLAN | `docs/superpowers/plans/YYYY-MM-DD-stage-NN-<name>.md` | The stage's tasks |

Both are committed. A stage SPEC states:

- the sections of `ARCHITECTURE.md` it realises, and any change to them it proposes (rule 4);
- every standard that bears on it, and how each is met (rule 18);
- its interface design, in pictures, with the accessibility and language evidence it will give
  (rules 19 to 21);
- the threats it adds to the threat model, and how each is met (rule 22);
- its assessment of existing tools and libraries, every dependency it proposes for the
  developer's approval, and for anything it proposes to write itself, why no existing library
  serves (rule 3);
- every rule conflict it foresees, for the developer's decision (rule 2);
- the evidence that closes it, the planted failures that prove each new gate, and the budgets it
  will measure;
- which of its tests are slow, and what the fast group covers in their place (rule 17);
- what each test server is known to do differently.

## 9. Changes this umbrella makes to `ARCHITECTURE.md`

Made in place when this document is approved (rule 4).

| Where | Change |
| --- | --- |
| Status line, §9, §16, §17, §21 | "The skeleton" becomes the stage of this umbrella that does the work: 0 for the configuration and the panic measurement, 7 for the cost per row, 8 for the hop delay |
| §19 Construction order | Replaced by a pointer to this document, keeping its principles: measure what the design assumes; design each layer before widening it; a layer is complete when its evidence passes |
| §2 Goals | Published standards, current interface practice, full accessibility, every language and script, and a high security bar are named as goals |
| §1 Scope | Tasks join calendar and contacts. CalDAV, CardDAV and ManageSieve join the protocols. A headless mode and a command line join the product. The six platforms are named. |
| §6 Crates | Protocol crates are added by the stages that need them (DAV, CalDAV, CardDAV, Sieve), under the same rules as the first three. A command-line front end joins as a tenth unit, on the runtime handle. |
| §11 | An account's services gain filters and tasks |
| §12, §16 | The core gives the interface codes with typed parameters; every word the user reads is the interface's |
| §21 Decisions | The owner's decisions of §3 of this document are added |
| §22 Deferred | "The first real backend" is settled as JMAP. Client-side rules are added, their seam left to stage 43. |

## 10. Inputs and the developer's actions

| Input | Where |
| --- | --- |
| The standard for the configuration document | `~/projects/jmap-world/dotNet-jmap-client-library/docs/ANALYZER-CONFIG.md` |
| Repository conventions (`mise.toml`, `justfile`, CI mirror, REUSE, workflow linting, secrets scan, Renovate) | The same project, and `~/projects/divbast/pisati/` |
| Three-server container set-up, seed scripts and known deviations | `~/projects/jmap-client/` |
| Containers and virtual machines | OrbStack on the macOS host. The two Linux desktop machines (Fedora with KDE Plasma, Debian with GNOME, both on Wayland) are first needed at stage 16 and the Windows machine at stage 33, each arm64 and created for this project. Two things are unverified as of 2026-12-07: OrbStack 2.2.5 lists only Linux distributions, and its machines have no display of their own, so how a full Wayland session and a Windows machine are provided is settled by the stages that first need them. |

These are taken as conventions and as facts about servers. No design and no code is taken from
them, and none of them becomes a dependency.

Only the developer can do the following, each before the stage named closes:

| Action | Before |
| --- | --- |
| Create the remote repository and its branch rules; enable Renovate | 0 |
| Approve the threat model | 3 |
| Approve the interface principles and the wireframes | 9 |
| Run `brew bundle` for the analysers stage 0 adds to the `Brewfile` | 0 |
| Provide the Windows arm64 virtual machine, should OrbStack prove unable to host one | 33 |
| Decide how long the pre-release is used before the umbrella moves on | 32 |
| Register the client with each provider that requires it for OAuth2 | 40 |
| Arrange an independent security review, if wanted | 62 |
| Obtain signing identities for macOS and Windows | 63 |

## 11. Left to the stage SPECs

- Every library and tool particular to a stage (each stage). The foundational ones are stage 0's.
- The Rust edition and toolchain policy, the C++ standard and the compilers in the gate (stage 0).
- Which servers stand beside Stalwart (stage 2).
- What is encrypted at rest, and the transport-security policy (stage 3).
- The versions of the accessibility standard in force, and the tools that check it (stages 9 and
  10).
- How a view is kept current (stage 6), and which Qt view class shows a list (stage 7).
- What is read from a JMAP server's parsed form of a message and what is parsed locally (stage 21).
- The HTML rendering engine (stage 22).
- How a second invocation reaches the running instance, and what "one process" (§1 of the
  architecture) then means (stage 15).
- How a full KDE and a full GNOME Wayland session are provided in virtual machines on the host
  (stage 16).
- The Windows toolchain for each language, and how the Windows arm64 virtual machine is provided
  (stage 33).
- Which providers are targeted by name (stages 40 and 41).
- Where client-side rules sit in the architecture (stage 43).
- Whether a family's conversion code (vCard, iCalendar) lives in its DAV crate or is shared with
  import and export (stages 46, 51 and 58).
- Final names of crates, types and files (each stage).
- Whether a stage, once specified, proves too large and is split in two. A split is proposed to the
  developer and this document is renumbered in place.
