# Architecture

**Status:** approved by the project owner on 2026-12-06, and revised on 2026-12-07 by the [pivot
design](docs/superpowers/specs/2026-12-07-pivot-qml-crux-kirigami-design.md). The store with its
live views, the list and tree models, the kit, the core, the runtime and the shell's objects are
built: the window shows what the store holds. Nothing puts an account there yet, and there is no
mail behaviour. Crate, type and file names are provisional.

A mail client is a local replica of several servers, with a window on it. One rule drives the
design:

> The local store is the one truth. The interface reads it through views that keep themselves
> current, and changes it only by sending commands.

## 1. Scope

| Aspect | Decision |
| --- | --- |
| Product | A desktop mail client, with a headless mode and a command-line interface. Calendar, contacts and tasks follow, on the same foundations. |
| Runs on | macOS on arm64, Linux on x64 and arm64, and Windows on x64. On Windows on ARM everything that links no Qt is built; `zganda-platform` publishes Qt and the KDE libraries for it too, and whether the Qt shell ships there is decided at stage 62 (§13). Every binary is built natively, never by emulating a processor. |
| Protocols | For mail: JMAP, and IMAP with SMTP, behind one account model. For filters: Sieve, managed over JMAP and ManageSieve. For calendar, contacts and tasks: JMAP, CalDAV and CardDAV. Further protocols plug in below the engine. |
| Working mode | Offline-first: everything shown comes from the local store, and every action works without a connection. |
| Languages | A Rust core and services. A QML interface on Kirigami. CXX-Qt joins them. A little C++ in one shim crate, for what Qt demands and Rust cannot write (§14). |
| Process | One process, and a helper process that only draws HTML mail (§14). The core has no interface code and can run without one. |
| Design target | A million messages in one account, with nothing on the GUI thread waiting for disk or network. |
| Toolkit | Qt, with KDE Frameworks, Kirigami, Kirigami Addons and the Breeze style. Qt's version follows the window KDE Frameworks supports (§13). |
| Licence | MPL-2.0 for code and CC-BY-4.0 for documents, as the repository already declares. |
| Out of scope | Plugins and scripting, a web interface, serving other applications' data. |
| Deferred | Listed in §22, each with the seam this design leaves for it; among them a phone or tablet interface (§18). |

## 2. Goals

- **Goals.** Fast at any mailbox size. Memory-safe wherever the language can give it. Built on
  large, living ecosystems. Foundations that can be maintained for many years by one person.
  Idiomatic in each language, so that Rust reads as Rust and QML as QML, and a Kirigami
  application is written as KDE writes one. Built on published standards, never on inventions
  of our own where one exists. An interface that follows the KDE Human Interface Guidelines
  [KDE-HIG] on every desktop, with the Breeze look, and uses the platform's own facilities
  wherever the KDE stack provides them; the owner accepts Breeze everywhere "for now. we can
  customise later". Accessible as far as Qt Quick supports, and no further (§17); the owner's
  rule is "accessible, as well as qt quick/qml supports, not beyond it". An interface that works
  in every language and script. Secure against a hostile message, the network and another
  user's program, within reason for a general-purpose client; the user's own server is trusted
  (`docs/THREAT-MODEL.md`).
- **Non-goals.** Reproducing Elm's `view` function over QML items. Sharing one code base between
  the core and the interface. Being a groupware server for other programs. Depending on the Crux
  crates. Building a Swift or Kotlin shell. A native look on Windows or macOS. Closing gaps in Qt
  Quick, Kirigami or Blitz with code of our own.
- **Anti-goals**, any of which makes the design a failure even if the program works:
  - the interface freezes while the disk or the network is busy;
  - a QML item holds a fact about mail that the store does not;
  - a Qt type appears in the core, or a wire format above a backend;
  - a message is sent twice, or a local change is lost, because of a retry or a crash;
  - a rule exists only by convention when a compiler or a tool could have enforced it;
  - QML decides something about mail;
  - the QML engine, or the HTML engine, reaches the network;
  - a panic in the HTML engine ends the program;
  - C++ of ours appears outside the shim crate, or logic appears inside it;
  - the core, or anything it names, could not be handed to a shell written in another language;
  - a lint is off because nobody considered it.

## 3. Principles

| # | Principle | Source | Applied in |
| --- | --- | --- | --- |
| P1 | A layer removes a concept from every layer above it, and uses only the layers below it | [Dijkstra68], [Parnas79] | §5, §6 |
| P2 | A module hides one design decision | [Parnas72] | §6 |
| P3 | A value that exists is valid; illegal states have no representation | [Minsky10], [King19] | §7 |
| P4 | Input is recognised in full, once, at the edge where it enters | [Sassaman13] | §7, §11, §12, §14, §18 |
| P5 | Logic is pure and describes; effects sit at the edge and interpret | [Moseley06], [Bernhardt12] | §11, §12 |
| P6 | Every fact has one authoritative place | [Hunt99] | §8, §12, §14 |
| P7 | Asking and changing take different paths | [Meyer88], [Young10] | §4, §9, §10 |
| P8 | The user's action never waits for the network | [Kleppmann19] | §10 |
| P9 | Only the endpoint can decide whether an operation may be repeated | [Saltzer84] | §10 |
| P10 | Accept liberally, send strictly, and record every tolerance | [RFC 1122], [RFC 9413] | §7, §11 |
| P11 | A violated invariant is a bug and stops the program; every other failure is a value | [Meyer92], [Candea03] | §13, §16, §17 |
| P12 | Everything is bounded, and everything that runs has an owner | [Nygard07], [Smith18] | §15 |
| P13 | Each language and toolkit is used the way its own community uses it | [KDE-HIG] | §12, §13, §14 |
| P14 | A guarantee comes from the strongest source able to give it: the compiler, then a crate boundary, then tooling, then a run-time check | project rule | §6, §17 |
| P15 | Closing a set of cases is a promise about the future | [Wadler98] | §12, §18 |

## 4. Shape

```
           events                              effects
 QML ────────────▶ shell objects ──▶ core ───────────────▶ router ──▶ services (store, engine)
  ▲                 (CXX-Qt)      (pure update)                 └───▶ shell (dialogs, links, tray)
  │ Qt notifications     ▲             │ view
  │                      └── changed fields of the view model
  └── item models ◀── diffs ◀── live views ◀── change sets ── store
```

The words this document uses for the parts:

| Word | Meaning here |
| --- | --- |
| Core | The pure application: `Event`, `Model`, `ViewModel`, `Effect`, `update`, `view` (§12) |
| Kit | The small generic crate that gives the core its shape and runs it (§12) |
| Shell | What shows the view model, sends events and performs the effects only a front end can (§13) |
| Services | The store, the engine and the backends: Rust that performs I/O |
| Runtime | Composition: the core's thread, the router, starting and stopping the services |
| Effect | A typed request leaving the core, of one of three kinds (§12) |
| Router | The one place that decides whether a service or the shell performs an effect (§12) |
| Register | `docs/REGISTER.md`: accepted gaps in the toolkit, departures from the KDE guidelines, and the shim's files; an entry leaves when its cause does. Separate from the deviations register of a backend (§7) |

The core is shaped after Crux [Crux], which says the shell performs every effect. Here the
services perform most of them, and they are Rust. Crux provides for that as an exception: since
0.19 its effect router can send an effect to "Rust code running alongside the core", and the core
"doesn't know which lane handles them" [Crux]. Here the exception is the normal case, and the
core is equally ignorant (§12).

There are two paths, and they never merge (P7).

- **The read path** runs from the store to the screen. A committed change produces a change set;
  each live view turns it into a diff; the item model replays the diff as ordinary Qt model
  notifications; the QML item repaints the rows that changed.
- **The write path** runs from the screen to the store. A QML item reports what the user did; the
  core decides what that means and emits an effect; the engine records it in the store, which
  starts the read path, and later carries it to the server.

Marking a message read, step by step:

1. The user presses a key. The QML item calls one method on its shell object, which posts an
   event to the core and returns at once.
2. The core's `update` asks for the effect "submit the command *mark these messages seen*".
3. The engine commits one transaction that records the command as a pending operation.
4. The store publishes a change set. The message-list view emits "row 41 changed", and the
   unread-count view emits a new number.
5. The item model emits `dataChanged` for row 41 on the GUI thread. The row repaints as read.
6. When a connection allows, the engine sends the operation to the server and marks it applied.

Steps 1 to 5 use no network (P8). Nothing in them is specific to IMAP or JMAP.

## 5. Layers

A layer is defined by the concept it removes from the layers above it, not by the kind of code it
holds (P1).

| Layer | Removes from the layers above | Holds on exit | Effects |
| --- | --- | --- | --- |
| Domain | Invalid values | Every value that exists is valid | None |
| Store | SQL, files and durability | One writer. Every read sees a committed state. Every commit is announced once, in order. | Disk |
| Backends | Wire protocols and server identifiers | Server data arrives as domain values or a classified fault | Network |
| Engine | The network, time, retries and scheduling | The store converges on each server. Every local operation ends applied, refused or unknown. | Time, tasks |
| Kit | The mechanics of events, effects and pending replies | The same events and replies, in order, give the same model, effects and view models | None |
| Core | The sequencing of intent | Events are handled one at a time; only `update` changes the model | None |
| Runtime | Threads and wiring | The parts start, connect and stop in a fixed order | Threads |
| Shim | The C++ that Qt demands and Rust cannot write | A shim class forwards or returns a constant; it decides nothing | Qt |
| Shell | Rust, and Qt's threads | Every change reaches QML on the GUI thread, as a standard Qt notification; what is on screen is what the shell objects and item models say | Qt |

The core does not sit on top of the engine. It is pure and uses only the kit and Domain; Runtime
is where the two meet.

## 6. Crates

Cargo's dependency graph is the strongest boundary Rust offers below the type system, so a crate is
spent wherever the kind of guarantee changes (P14): pure against effectful, protocol against
protocol-neutral, Qt against everything else.

| Crate | Holds | Depends on | Effects |
| --- | --- | --- | --- |
| `zganda-domain` | Entities, identifiers, commands, view definitions and diffs, change sets | nothing of ours | None |
| `zganda-kit` | `App`, `Command`, the operation kinds, test helpers, and the driver, which owns the model and pending replies and runs `update`, `view` and the comparison | nothing of ours | None |
| `zganda-app` | The core: `Event`, `Model`, `ViewModel`, `Effect`, `update`, `view` | kit, domain | None |
| `zganda-store` | Schema, migrations, the writer, readers, live views, blob files | domain | Disk |
| `zganda-backend` | The backend contract: traits and their value types | domain | None |
| `zganda-imap`, `zganda-smtp`, `zganda-jmap` | One protocol each | backend, domain | Network |
| `zganda-engine` | Accounts, scheduling, outbox replay, reconciliation | domain, store, backend | Time, tasks |
| `zganda-runtime` | Composition, the core's thread, the router, the lookup thread, the data directory, the handle a shell holds | all of the above | Threads |
| `zganda-models` | The Qt-free state of the item models: the row cache and the asked-for set, the plan that turns a diff into Qt's calls, the tree arrangement and the delivery mailbox | domain | None |
| `zganda-shell` | `main`, the Qt objects and item models through CXX-Qt, the QML | runtime, app, models, domain, shim | Qt |
| `zganda-shim` | The C++ Qt demands and Rust cannot write (§14) | nothing of ours | Qt |
| `zganda-cli` | The command-line shell and the headless mode | runtime, app, domain | Terminal |
| `zganda-render` | The helper process that draws HTML with Blitz (§14) | domain | None beyond its pipe |
| `zganda-bench` | The benchmarks: wall times with criterion, instruction counts with gungraun | domain and models, for its benchmarks alone | None |
| `zganda-testkit` | What tests share: one test per file of a directory, generators, golden files, the runner of the foreign oracle, the reader of recorded exchanges and of the deviations register, and the program that writes generated mail for a test server's seed | `zganda-mailgen`, and the crates whose values it generates | None beyond reading test files, starting the oracle and writing generated mail to files |
| `zganda-mailgen` | The generator of synthetic mail | nothing of ours | None |
| `zganda-fileapi`, in `build-support/` | What the shell's build script uses to read a CMake target's link line and compile settings (§13) | nothing of ours | Disk, during a build |

Rules the graph enforces:

- **Only `zganda-shell` and `zganda-shim` depend on CXX-Qt or Qt.** `unsafe` appears only in
  those two. Every other crate forbids it outright. The one exception is test-only:
  `zganda-test-abort` holds a program that panics on purpose at each boundary CXX-Qt and the
  shim draw, to show that the panic aborts (§16). Its library is a CXX-Qt bridge, so it links Qt
  and carries CXX-Qt's `unsafe`; no crate may depend on it, and nothing of it ships.
- **The benchmarks live in `zganda-bench`, outside the crates they measure.** Rust inlines within
  a crate but not across one, so a benchmark in another crate measures what a caller gets; and a
  benchmark harness reads its arguments and the environment, which the pure crates forbid in
  every target. It holds benchmark targets only; no crate may depend on it, and nothing of it
  ships.
- **`zganda-testkit` and `zganda-mailgen` exist for tests alone.** No shipped crate depends on
  either, which the dependency check enforces over normal dependencies. `zganda-mailgen` depends
  on no crate of ours, in its tests either, so that it can be an oracle for them.
- **Only `zganda-shim` holds a C++ file.**
- **`zganda-models` holds what the item models decide, and links no Qt.** The shell is outside
  the fast group, coverage and mutation testing, so the logic that joins the domain's diffs to
  Qt's model contract lives below it, where all three reach it (P14). It forbids `unsafe`; only
  the shell and the benchmarks depend on it, and only it may depend on `lru`, its row cache.
- **`zganda-domain`, `zganda-kit`, `zganda-app` and `zganda-models` depend on nothing effectful:**
  no async runtime, no database, no Qt. Tooling bans the standard library's file, network, clock,
  thread and environment APIs in them (§17).
- **`zganda-kit` knows nothing of mail.** It does not depend on `zganda-domain`.
- **`zganda-cli` links no Qt,** and uses the same runtime handle as the Qt shell. It is the
  standing proof that the core and the services need no Qt.
- **Only `zganda-render` depends on Blitz,** and it depends on no service.
- **Only `zganda-runtime` depends on `dirs`,** which names the base of the data directory on each
  system. Every shell asks the runtime for that directory, so all open the same store.
- **`zganda-engine` depends on no protocol crate.** It cannot name IMAP, SMTP or JMAP.
- **No protocol crate depends on `zganda-store`.** A backend cannot write to the database.
- **Asynchronous code runs in the protocol crates and the engine only.** `zganda-backend` declares
  asynchronous traits but holds no executor and performs no I/O. A method of such a trait returns
  `impl Future + Send`, and the engine is generic over the trait: no backend is a `dyn` object.
  Domain, kit, core and store are synchronous.
- **`zganda-domain`, `zganda-kit`, `zganda-app`, `zganda-models` and `zganda-backend` depend on
  neither `serde` nor `tracing`.** A wire form is a private type of the crate that owns the wire
  (§12), and only a crate that acts on the world logs.
- **One cryptography family is linked:** `aws-lc-rs`, which `rustls` uses for TLS and our code
  uses for digests, key derivation and random bytes.
- **`zganda-runtime` is the only composition root.** The command-line shell and a whole-core test
  use the same handle the Qt shell does.
- **A further protocol is a further crate** under the rules above: CalDAV, CardDAV, the WebDAV
  layer they share, and ManageSieve are added by the stages that need them.

This document commits to SQLite for the store, reached through `rusqlite` (§8); CXX-Qt for the
shell; Tokio for the engine, as a multi-thread runtime with a small fixed number of named workers
and a capped blocking pool, built and owned by `zganda-engine`; Kirigami with its KDE stack for
the interface (§13); and Blitz for HTML mail (§14).

How every crate handles errors, models its domain, parses, runs concurrent work, logs, carries
data, reaches the database, holds secrets and is tested is stated in the strategy documents that
`AGENTS.md` lists, one for each. The libraries they stand on are recorded in
`docs/DEPENDENCIES.md`, and each joins a manifest when a stage first uses it. A library
particular to one stage is chosen in that stage's design (§19), which begins by surveying what
exists: an established library is preferred to code of our own (P13). What the dependency graph
must never allow is fixed by the rules above.

## 7. Domain

- **The model is shaped on JMAP's** [RFC 8621]: a message may be in several mailboxes, and threads,
  keywords and identities are first-class. A model shaped on IMAP could not hold what a JMAP server
  holds. IMAP maps onto this one for the most part; where it does not (flags that differ between
  two copies of one message), the IMAP backend's design states the rule.
- **Mail, calendar and contacts are separate families of typed entities.** There is no generic
  "item with a content type". What the families share is mechanism: change sets, sync cursors, the
  outbox and live views are generic over the entity kind.
- **One type per identifier kind.** Local identifiers are assigned by the store, are never reused
  and never leave the machine. The store assigns one when a server reference is first seen or a
  local object is first made, and deletes it with its entity. A server's identifier is a
  `ServerRef`: opaque bytes that Domain, Store and Engine carry and compare but never interpret.
  Only the backend that issued one can parse it, because only that crate holds the parser.
- **Identity comes from the server.** Two server objects are one local message only when the server
  says so: a JMAP id, an IMAP object identifier [RFC 8474], or the UIDs an IMAP server returns for
  a copy, move or append [RFC 4315]. Without such proof each server object is its own local
  message, and a move seen only as a disappearance and an arrival is a new message. The client
  never infers from headers that two server objects are one.
- **An object created locally has a local identifier first.** Its `ServerRef` is bound when the
  push that creates it returns one (§11).
- **Construction is the only proof of validity (P3).** Fields are private; a value comes from a
  constructor that returns `Result`. The store builds its values through the same constructors.
- **A type that holds private content writes `Debug` by hand and prints none of it:** an address,
  a name, text from a message (§16).
- **Provenance decides strictness (P10).** What the user typed is checked in full. What a server
  sent is checked for what later code relies on, and each tolerance is entered in the deviations
  register, `servers/deviations.toml`, with the data that motivated it. A typed and a received
  value are one type, with one invariant; the typed path adds the standard's strict rules to it.
  A parser returns the tolerances it applied as data, beside the value, so the register is filled
  from values and not from log lines.
- **A point in time has a type per meaning:** received, sent, modified. A time zone is a value
  handed to pure code, never a name it looks up.
- **Absent, empty and unknown never share a representation.**
- **A registry the outside world extends is an open type** with known members and the raw value
  kept: keywords, mailbox roles. A set of such members is an ordered set of the open type. A set
  this design fixes is a closed `enum`, matched without a wildcard arm.
- **Commands, view definitions and change sets are plain values defined here,** so that the core can
  name them without depending on anything that acts on them.

## 8. Store

- **One SQLite database holds every account,** beside one directory of blob files. A unified inbox
  and a search across accounts are then ordinary queries. The database is reached through
  `rusqlite`.
- **There is one writer.** One writer thread owns the only write connection, whose type cannot be
  copied; the engine and the router send it batches of typed operations through bounded channels.
- **Readers are many and see only committed states.** A reader holds a read transaction for one
  call's work and never between calls.
- **Every write is a transaction, and every commit publishes one change set:** for each entity
  kind, the identifiers created, updated and destroyed. Change sets are delivered in commit order.
  A write is a batch of operations from a closed set, and a change set names exactly the entities
  whose value differs.
- **Every commit has a number,** published with its change set and readable inside a reader's
  snapshot, so a view knows which commits its snapshot includes.
- **Durability follows the class of the data.** A commit that writes local-only data the user made
  is forced to the disk by the strongest flush the platform has; a commit of server-held data is
  not, and a power cut may undo the last of those, each whole. The policy is the same on every
  platform.
- **A sync cursor is committed in the same transaction as the changes it covers.** A crash between
  the two is therefore impossible, and a restart resumes from the last cursor without loss.
- **The database holds what listing, sorting, threading, searching and counting need.** In the
  transaction that writes a message the writer keeps how many messages each mailbox holds and how
  many of them carry each keyword. Bodies and attachments are blobs: fetched according to a
  policy, kept as files, and named by the store. A blob that is not yet local is a state the model
  represents, not an error.
- **A blob file is complete and durable before the row that names it commits.** A file no row
  names is garbage, and the store sweeps it. That ordering is what lets files sit outside the
  database's transactions.
- **Two classes of data are kept apart,** by a closed list that gives every table its class, in
  the one file. Server-held data can be rebuilt from the server. Local-only data cannot: the
  outbox, unsent drafts, settings, accounts. Migrations, and any rebuild from the server, treat the
  second class as irreplaceable. Identifier tables are local-only, so an entity fetched again
  keeps its identifier.
- **The schema changes by numbered, forward-only migrations.** A database newer than the program
  understands is refused, not opened, and so is a file that is not the program's own. Until the
  first release an older layout is refused and not migrated.
- **SQL appears in no other crate,** and no other crate names `rusqlite`.

## 9. Live views

A live view is a query that stays answered. It is the only way the interface reads mail.

- **A view is defined by a value:** an entity kind, a filter and a sort order.
- **A view holds the ordered identifiers that match,** and reports each change as a diff: rows
  inserted, removed, moved or changed at a position, or a reset. These map one-to-one onto Qt's
  model signals. An identifier appears at most once in a view.
- **A view of many rows sends identifiers and is asked for content; a view small by its nature
  sends content with its diffs.** The message list is of the first kind. The mailbox tree, a
  record and an aggregate are of the second, eager, kind, bounded at 10,000 rows. Diffs and row
  content for one view reach its model in one ordered stream, so an answer read before a change
  arrives before that change, which marks the row stale and asks again.
- **The law of views:** applying a view's diffs, in order, to its previous sequence gives exactly
  its current sequence. A reset is always a legal diff.
- **Row contents are fetched by identifier,** on demand. A store reader loads them off the GUI
  thread and sends them to the item model, which keeps them in a bounded cache of its own. A row not
  yet loaded is shown as a placeholder and announced as changed when it arrives. The model keeps the
  row of each identifier it has asked for current as diffs apply, so an answer is placed without
  searching the list; an answer whose ask was dropped, once 512 newer asks came after it, is dropped
  too, and a row still on screen is asked for again when its delegate is next created.
- **Memory does not grow with the mailbox,** apart from the identifiers themselves (eight bytes a
  row in the view, and again in the model that mirrors it). While a view compares two sequences it
  holds both, and a map between them, for that moment. The `ListView` keeps nothing per row beyond
  the delegates it has created. Scrolling over more than 16,000 rows of a million, eight times the
  model's row cache, it created 11 to 16 delegates and reused them for every other row. On the Linux
  amd64 desktop, idle, resident memory grew by 5 to 17 MiB in that scroll at pixel ratios 2, 3 and
  4, after a first scroll of the same length over a hundred thousand rows had grown it by 33 to 70
  MiB (the records of 2027-01-02 in `benchmarks/`). The mailbox tree's `ListView` was not measured
  on its own: its rows are eager and bounded, and it reuses no delegate (§13).
- **A list view is flat.** A small hierarchy, such as the mailbox tree, is a flat view whose rows
  name their parent; `zganda-models` arranges them in tree order with a depth, and a `ListView`
  shows them. A row whose parent is missing, or which is part of a cycle, is shown at the top level,
  and the cycle is reported. The threaded message list is deferred (§22).
- **Sorting and filtering happen here.** A Qt proxy model never sorts or filters a store-backed
  list, because doing so would load every row.
- **There are three kinds:** a list (the message list), a record (the message in the reading pane),
  and an aggregate (an unread count). All obey the same law. A count is read from the counts the
  writer keeps (§8), and is never a scan.
- **A view's definition says what a change to each kind of entity means for the view:** nothing, a
  question about the changed rows, or the query run again. The set is closed (P15). A view asks
  about changed rows only where a row's place and membership depend on stored data of its own
  entity, since the change set then names every row that enters, leaves or moves.
- **Views are opened and closed by the core, with a notify effect** (§12). A closed view costs
  nothing.
- **A list in QML is a `ListView` over an item model, with rows of one height in each view.**
  Qt Quick estimates the height of what it has not laid out, so rows of differing heights make
  the scroll bar jump in a long list. The height is one whole number of pixels, set explicitly,
  and a multiple of 16, and a list has no sections. Qt's scene graph places items on a 32-bit
  float grid (QTBUG-43193), so a row is drawn in place only when its height is a multiple of the
  grid's step at that depth: a multiple of 16 holds to 2^28 pixels of content, 5.6 million rows
  of 48 px. Deep in a million rows the content still scrolls in steps of 2 px and then 4 px.
  Measured on the macOS host and the Linux amd64 desktop (`docs/REGISTER.md`).
- **A live view is expressible as a stream.** A view's diffs are plain data and obey one law,
  and row contents are fetched by identifier. A Swift or Kotlin shell would receive the same
  diffs through a stream operation and the same rows through requests. Nothing is built for
  that; the store's view interface simply holds nothing only Qt could consume.

A long list is kept current from the changed rows alone: the view asks the database which of them
belong to it now, and places each among the identifiers it holds, the database comparing the sort
keys. When too many of its rows changed, or a change is one that no question about single rows
answers, it runs its query again and compares the two sequences. A view small by its nature runs
its query again on every change to its kind. Either way a row that stays is moved or changed, never
removed and inserted again. Once a list is open, it sends a reset only when what differs is larger
than a reset. The law above is what the rest of the program relies on.

## 10. Commands and the outbox

- **A command is a value** naming what the user wants: mark seen, move, delete, save a draft, send.
- **Accepting a command is one local transaction** that records it in the outbox. No network is
  involved (P8), and the outbox survives a restart.
- **A command expands into one or more operations, each addressed to one service** (§11). The
  expansion is a pure function of the command and the account's services. Sending on an IMAP and
  SMTP account is three operations: submit, file the copy, remove the draft. The message is sent
  when the first is applied; a failure to file it is reported separately and never hides that.
- **An operation refers to what the user wrote; it never owns it.** A draft is a local entity that
  exists before any operation and outlives a refused or unknown one. Refusal removes the
  operation, never the content.
- **What the user sees is the server's last known state with the pending operations applied on
  top.** A pull changes the first; the outbox holds the second. A pull that arrives before its push
  therefore cannot flip a flag back.
- **An operation ends in one of three ways:**

  | End | Meaning | Consequence |
  | --- | --- | --- |
  | Applied | The server accepted it | The entry is removed in the same transaction that records the server's resulting state |
  | Refused | The server rejected it | The entry is removed, what the user sees returns to the server's state, and the user is told why |
  | Unknown | The exchange broke after the request may have been received | See below |

- **An applied entry stays until the store holds server state that includes it,** whether the push
  returned that state or a later pull brought it. What the user sees therefore never steps back
  between the two.
- **An operation is repeated only when repeating it is harmless or the server can show it did not
  happen (P9).** An unknown operation is settled by evidence from the server where the protocol
  offers any, and otherwise by the user. Sending a message is never repeated on the client's own
  guess. Until it is settled, what the user sees keeps the operation applied and marks it as
  unconfirmed.
- **Operations of one account are replayed in order.** An operation that depends on a refused one
  is refused with it, and one that depends on an unknown one waits for it. Independent operations
  proceed.

## 11. Backends and the engine

- **An account is an identity and a set of services:** a mail store, a submission service, and
  later filters, an address book, a calendar and task lists. Each service is bound to a backend.
  An IMAP account binds two backends; a JMAP account binds one to several services.
- **The backend contract has one trait per kind of service.** Each lets the engine pull changes
  since a cursor, push one operation, fetch a blob, and wait for the server to announce a change.
  Exact signatures belong to the sync design.
- **A pull returns domain changes and a checkpoint.** The checkpoint is the cursor to store once
  every change before it has been applied.
- **A push returns the operation's end,** the references of anything it created, and the server's
  resulting state where the protocol gives it.
- **A backend knows server references, never local identifiers, and never touches the store.** The
  engine translates between the two.
- **Bytes are recognised once, inside the backend (P4).** Nothing above it sees a wire format.
- **A backend performs its own network exchanges, when the engine tells it to.** Inside, the
  decisions (what to ask next, what a response means) are pure functions over protocol values (P5).
  How far a backend goes towards a fully I/O-free protocol core is its own design's decision.
- **The engine owns when things happen.** It holds the async runtime, one tree of tasks per account,
  the schedule of pulls, the replay of the outbox, back-off, and the limits on concurrency.
- **Only the engine spawns.** A backend returns futures and starts no task, so every task belongs
  to its account's tree (P12).
- **A pull may be dropped at any point; a push is never raced against cancellation.** A push is
  awaited to an end under its own time limit, and one that cannot end is recorded as unknown
  (§10).
- **The engine applies each pulled batch and its checkpoint in one transaction** (§8).
- **The engine reports each account's condition as a value:** up to date, syncing, offline, needs
  credentials, failing. The core receives these as events, through a stream.
- **Time and secrets are ports.** The engine reads the clock and the user's credentials through
  interfaces it is given, so tests control the first and the second never reaches the database or
  a log.

## 12. The core

The core is the Elm architecture [Czaplicki12] in the shape Crux gives it [Crux], kept to the
part of the program where it fits: what the user is doing right now. The project writes its own
kit in Crux's shape and does not depend on the Crux crates (§20).

### The trait

```rust
pub trait App {
    type Event: Plain;
    type Model;
    type ViewModel: Compare;
    type Effect: Plain;

    fn update(&self, event: Self::Event, model: &mut Self::Model)
        -> Command<Self::Effect, Self::Event>;
    fn view(&self, model: &Self::Model) -> Self::ViewModel;
}
```

This is Crux's `App`, name for name.

- **`Model` is session state only:** each account's condition, the open windows, the selected
  mailbox and messages, the open composers, banners and dialogs. It holds no mail. Mail is in the
  store (P6).
- **`Event` is everything that can happen:** something the user did, something a service
  reports, a reply to an effect, a timer firing.
- **`update` is the only place the model changes.** It performs no I/O, reads no clock and
  starts nothing. Changing a value through an exclusive borrow is how Rust writes this; the
  function is as deterministic as one that returned a new model (P13).
- **`view` is a pure projection** of the model into the view model.

### Effects, operations and commands

- **An effect is a value naming one operation.** `Effect` is a closed `enum` with one variant
  for each operation type: submit a command, open or close a view, ask the shell for something
  only it can do (a file dialog, opening a link), start a timer, quit.
- **An operation has one of Crux's three kinds,** named by its trait, so asking a notify for a
  reply does not compile:

  | Kind | Reply | Example |
  | --- | --- | --- |
  | Notify | None | Open a link; close a view |
  | Request | Exactly one | Submit a command to the store; ask for a file name; ask the store which accounts exist |
  | Stream | Any number, until closed | An account's condition; a timer that repeats |

- **The core asks a service a question only for identifiers the model must hold,** such as the
  accounts and the inbox, by a request. Content reaches the screen through views alone (§9).
- **A `Command` is data:** the effects `update` asks for, and for each request or stream the
  function that turns its reply into an event. The kit keeps that function under an identifier and
  calls it on the core's thread; what leaves the core is the identifier and the operation, and what
  returns is the identifier and the output. The only other code in a command makes an effect once
  its identifier is issued. There is no executor, no future and no task inside the kit. Commands
  are combined, never sequenced.
- **Two things are called "command".** A command in the domain's sense (§10) is the user's
  intent, recorded in the outbox: "mark these messages seen". The kit's `Command` is the value
  `update` returns. The first travels inside the second, as a request to submit it.
- **A flow of several steps is written as states in the model.** One step's reply is an event;
  `update` moves the state on and asks for the next step. Crux's free-form `async` blocks are
  the one thing given up, deliberately: the result is deterministic, and the class of executor
  faults Crux has open cannot occur.
- **A stream ends explicitly, from either side.** The core closes it with a notify; the
  performer ends it with a final reply. Neither side is left guessing, which Crux's are today. The
  core closes a stream by naming its operation, so no two open streams have equal operations. An
  item that arrives after the close is dropped.
- **Everything that crosses the core's edge is plain, owned data:** events, operations, outputs
  and the view model hold no closure, channel, lock, handle or Qt type. The kit's `Plain` asks for
  `Clone + PartialEq + Debug + Send + 'static` on them, which a closure or a lock cannot meet. A
  reply is built only from the typed request it answers, and the kit stops on an output of another
  type. A shell cannot build an event that only a reply raises. No wire format is chosen and no
  serialiser is derived here: a value that crosses a process edge is input, and input is parsed
  (P4), which is the work of a shell in another language if one is ever built (§18). Elsewhere a
  serialiser is derived only on a private wire type, in the crate that owns that wire or file
  format.
- **Composition is Crux's:** a child core's events and effects are wrapped by its parent, with
  `map_event` and `map_effect` on the child's command.

### Routing

- **The router is one exhaustive `match` over `Effect`,** in the runtime. Adding an effect
  breaks the build there until it is given a performer (P15).
- **A performer is a service or the shell.** The core cannot tell which. A shell implements one
  trait, which has two duties: to take the changes of the view model, and to give each view the core
  opens the outlet its rows go to. An effect only a front end can perform, such as a file dialog, is
  a further method of it. The Qt shell and the command line each have an implementation.
- **Tokio lives in the engine,** which wraps the channel types it hands out, so that no other
  crate names Tokio. A performer replies by sending the kit an identifier and an output from
  whatever thread it runs on.
- **One thread owns the core.** It takes events and replies from one inbox, in order, and calls
  `update` and `view`. Nothing else touches the model, so there is no lock to document.
- **There is one core for the whole process,** whatever the number of windows.
- **The same events and replies, in the same order, give the same model, effects and view
  models.** This is the property the tests rely on (§17).

### The view model

- **`view` runs after every `update`, and the result is compared with the last,** as the view
  model's `Compare` says. Only fields that differ are forwarded to the shell, as a list of changes:
  a field or an opened window with its new value, or a closed window. There is no "render" effect
  to forget. Comparing before notifying also stops the update cycles that Qt bindings otherwise
  cause by signalling changes that did not change anything.
- **The view model names live views; it never carries their rows** (§9). The core opens a view with
  a notify naming an identifier and a definition, and closes it the same way. The view model carries
  the identifier. The runtime asks the shell for the view's outlet when the core opens it, and the
  shell joins the outlet's other end to an item model when the change that names the view arrives.
- **The model holds identifiers, never content.** The selected messages are identifiers. An
  unread count is mail, so it is an aggregate view the shell shows directly, not a number in
  the model.

### Where ours differs from Crux

| Matter | Crux 0.20 | Ours |
| --- | --- | --- |
| Threads | Locks inside the core; safety from any thread is not documented | One owner thread and an inbox |
| Async | Its own executor in the core, driven by the shell | None in the core; Tokio in the engine |
| Rendering | An explicit `Render` effect, then the whole view model | `view` after every update, compared, changed fields only |
| Large lists | Nothing | Live views named by the view model |
| Effects done in Rust | Effect router, as an exception | The router, the normal case |
| Stream end | The performer is not told | Explicit both ways |
| Foreign shells | Bridge and generated types | Not built; plain data kept so one can be |
| `async` in commands | Yes | No; states in the model |
| Macros | `#[effect]` generates the enum and test helpers | Written by hand; tests match effects with patterns, and the helpers are generic over the operation |

Crux's names are used wherever the thing is the same: app, core, shell, event, model, view
model, effect, operation, command, request, stream, notify, resolve.

### Where Elm stops

- **`view` produces data, never a tree of items.** QML items are declared once and bound to
  shell objects and item models. Rebuilding or diffing an item tree would fight Qt (P13).
- **State stays in a QML item only when nothing outside that item needs it:** scroll position,
  keyboard focus, the cursor, text half typed. The selection is needed by the reading pane, so
  the item reports it and `Model` holds it.
- **In the composer, the QML item's document is the buffer and the store is the draft's home.**
  The text reaches the store by command, not keystroke by keystroke through the core.

## 13. The shell

The shell shows the view model, sends events and performs the effects only a front end can. The
Qt shell is `zganda-shell`: Rust on one side of CXX-Qt, QML on Kirigami on the other.

### Rust side

- **Shell objects are Rust `QObject`s declared through CXX-Qt,** with properties, signals and
  invokable methods: one for each window, and a root object that holds the phase and a list model of
  the windows, from which QML creates each window. CXX-Qt generates the C++ side from the Rust
  declarations.
- **A pane's item model lives as long as its window.** When the pane's view changes the model is
  emptied and attached to the new view, so a `ListView` keeps one model.
- **They hold no logic.** An invokable method posts one event and returns. A property is written
  only from a difference in the view model; QML can read it and not write it, and an equal value
  emits no signal.
- **No identifier crosses into QML.** A method takes a row, and what is selected reaches a delegate
  as a role of its row.
- **Item models replay live-view diffs** between Qt's begin and end calls, and answer `data()`
  from the model's own row cache, which only the GUI thread touches. `data()` never waits: for
  a row not there it returns a placeholder and requests the row. An item model never emits
  `layoutChanged`, because Qt Quick treats one without hints as a full reset, and it emits a
  reset only where the law of views allows one (§9). A reset destroys every delegate and returns
  the view to the top, so a view sends one only when nothing smaller is true. The plan of which
  Qt call each diff becomes is made in `zganda-models`; the shell holds no borrow of a model's
  state while it calls Qt, because Qt reads the model from inside its begin and end calls.
- **A record or an aggregate is a `QObject` with one `changed` signal,** emitted once after
  every property is written, so a binding never sees half of an update.
- **Shell objects are touched on the GUI thread only.** CXX-Qt's generated objects carry no lock;
  every other thread hands the GUI thread a closure through CXX-Qt's queue.
- **Deliveries to the GUI thread are coalesced.** Qt's event queue has no bound, so the bound is
  kept by the senders: the root object and each item model have at most one delivery queued at a
  time, and whatever accumulates meanwhile travels with the next. A drain takes at most 64 items and
  then queues itself again, so that input and painting take their turn.
- **Qt's types stop here.** `QString`, `QDateTime`, `QModelIndex` and their relatives are converted
  at this boundary and appear in no crate but this one and the shim.
- **`main` is Rust.** It starts the runtime first. When the store cannot be opened, or the runtime
  cannot start for another reason, `main` shows the start window alone, with the failure's words,
  its code and what the user can do; the program ends when that window closes. Before any QML loads
  it does what KDE's own applications do off Plasma: initialises the icon theme, creates a
  `QApplication`, sets the Breeze style and the `org.kde.desktop` Qt Quick style, starts the
  colour-scheme manager, installs the translation context, and installs the refusing network factory
  (§14), which does nothing where Qt has no QML networking. It then checks that the style it asked
  for is in force, and ends the program with one line on standard error if not, the one failure with
  no window of its own (P11): a throwaway spike on one Mac showed that a wrong plugin path otherwise
  starts the program in the platform's style, silently.
- **Each KDE function `main` needs is declared in Rust against KDE's header.** Stage 0 declared
  each one, the icon theme and the translation context included, and built and called them on
  macOS and on Linux, both on arm64. KDE's own Rust bindings (`cxx-kde-frameworks`, version
  0.1.0, tested on Linux only)
  replace ours when they build unpatched on every platform; we carry no patched copy. A
  declaration is proven only when it is built and called on each platform (§19), and a function
  that cannot be reached that way becomes a shim entry (§14).
- **Qt Widgets is linked and never used by us.** The desktop style paints through a `QStyle`,
  which needs a `QApplication`. No widget is created by our code.
- **CXX-Qt is before its 1.0 release and its API still changes.** The risk is contained by this
  crate being thin and being the only one, with the shim, that names it.

The spike is recorded in the pivot design, §12.1: what was built, what it measured and what it
left undone. Everything it showed was seen on one Mac and nowhere else.

### QML

- **QML lays out, binds and forwards intent.** It holds no fact about mail, makes no decision
  about mail, performs no I/O and starts no thread. JavaScript is limited to bindings and
  handlers of a few lines; anything longer is an event to the core.
- **State stays in QML only when nothing outside that item needs it:** scroll position, focus,
  the cursor, text half typed (§12).
- **The KDE stack is required, and is used in the shell only:** Kirigami, Kirigami Addons,
  `kirigami-app-components`, KItemModels, the `org.kde.desktop` style with the Breeze `QStyle`,
  Breeze icons, KDE's colour schemes, KI18n and Sonnet.
- **An action is declared once, in QML, through `kirigami-app-components`,** which gives the
  command palette and the shortcut editor; the menus and toolbars are bound to the same
  declarations. The library keeps changed shortcuts in its KConfig file: the one setting outside
  the store (§8).
- **Kirigami is used the way KDE uses it.** A component Kirigami provides is used before one
  from Addons, and one from Addons before one of our own. The window is a
  `Kirigami.ApplicationWindow`; pages, actions, toolbars, dialogs, forms and settings come from
  Kirigami and Addons.
- **A list row is a Qt Quick Controls `ItemDelegate`, which the desktop style draws,** with a
  content item of ours. Kirigami's `SubtitleDelegate` and `IconTitleSubtitle` hold one title, one
  subtitle and one icon, where a message row needs three fields and up to three marks, and
  `SubtitleDelegate` leaves its text in Qt's automatic format, which would render a subject as
  markup. Kirigami Addons' tree delegate serves only KItemModels' proxy (`docs/REGISTER.md`). A
  page holding two lists is a `Kirigami.Page` with a `ScrollView` for each, as a `ScrollablePage`
  holds one. QML's `Instantiator` creates each window asynchronously, and the window's page its
  panes with an asynchronous `Loader`, which spreads their creation over several turns of the event
  loop.
- **The mailbox tree's `ListView` reuses no delegate.** Qt Quick clears a pooled delegate's
  accessible flag and sets it again only on the rows a layout touches, so after a collapse reused
  rows reached AT-SPI as bare labels. The tree holds few rows, so creating them afresh costs little.
  Rows created off screen during an expand still reach it so
  ([#18](https://github.com/jmap-world/zganda/issues/18)).
- **The KDE Human Interface Guidelines are the authority on design** [KDE-HIG]. Where they do not
  fit a three-pane mail client, the departure is recorded in the register, `docs/REGISTER.md`,
  with its reason. One is known already: mail folders are a tree in a column, where the
  guidelines suggest a drawer for more than five destinations. `docs/INTERFACE-PRINCIPLES.md`
  holds the design of every window and names the rest.
- **Addons has no stability promise** and parts of it are moving into Kirigami. Each use of it
  is ordinary QML and is expected to change with it.
- **Every word the user reads is in QML, through KDE's `i18n` functions,** reached through
  KI18n's QML module (`org.kde.ki18n`), so that `qmllint` can see them. The core produces
  codes, never words (§16).
- **Mail-derived text is shown as plain text.** No string that came from a message, a server or
  an address book is given to an item that interprets rich text, because Qt's rich text fetches
  images.
- **On macOS the window's menus are in the system menu bar,** where Qt puts them under the
  desktop style. Qt moves an action named "Quit" into the application menu, as macOS expects,
  and macOS hides a menu the move leaves empty: stage 0's one menu, File with Quit, shows as
  "Quit zganda" at the end of the application menu. At stage 0's checkpoint the owner saw the
  menu in the system menu bar, and the coordinating agent read the menu bar through System
  Events for the debug and the release build.

### What QML may not do

- **Our QML is compiled into the binary** and loaded from there only. On macOS and Windows the QML
  modules and plugins of Qt and the KDE libraries are linked into the program too, which loads none
  from disk. On Linux they are installed files, loaded from the directories the build found, which
  the program sets as its import and plugin paths itself. That Qt also trusts its environment for
  such paths is entered under "Not defended" (§17). Qt's
  QML compiler turns what it can of our files into C++: a static build, which links one style,
  compiles the controls' bindings too, through the import of that style (`docs/PLATFORMS.md`).
- **The QML engine has no network.** On macOS and Windows Qt is built without QML networking, so
  the engine has no way to the network. On Linux a network factory that refuses every request is
  installed before the first component loads; it is a C++ subclass, and lives in the shim (§14). A
  test asks for a remote image from an image item and from rich text (§17).
- **QML opens no link and no file.** A click on a link is an event; the core decides; opening
  it is an effect the shell performs.
- **A string the program did not write** (a subject, a sender's name, a file name) is shown only
  by an item whose text format is plain.
- **The QML debugger is absent from release builds.**

### The command line

`zganda-cli` is a second shell: it sends events, performs the shell effects a terminal can, and
prints from view models and live views. It links no Qt. How an invocation reaches a running
instance stays with the stage that builds it (§20).

### Build

- **Cargo builds everything of ours,** the shim included. Qt and the KDE libraries are not built
  here: they come prebuilt, pinned in `platform.toml`, and `just platform` fetches them.
- **On macOS and Windows they are static libraries from `zganda-platform`,** a repository of its own
  that builds Qt, the KDE libraries, the media libraries and the fonts, and on macOS the LLVM
  toolchain that compiles our C++. Each variant, one platform built one way, is an OCI index on
  GitHub's registry, pinned by its digest. `tools/platform.ts` verifies the index's build
  provenance, unpacks its layers under `build/platform/` and writes the variant's build environment
  to a file that mise loads. The debug variant serves daily work and the gate; a release build that
  links Qt runs with the release variant's environment.
- **On Linux they are the shared libraries of KDE's Flatpak SDK,** `org.kde.Sdk`, pinned by the
  commit of each architecture. The SDK is used as a shell: `just in-platform` runs a recipe inside
  its sandbox, where GCC, Qt and the KDE libraries are; the other tools come from mise.
- **What to link statically is asked of CMake.** The static libraries the window needs, their
  resources and the objects that import Qt's plugins and the QML modules are more than can be
  written by hand. `crates/shell/probe/` is a small CMake project whose `linkset` target links what
  the shell uses. The shell's build script configures it, never builds that target, reads its link
  line, objects, include directories and definitions through CMake's file API with the crate
  `zganda-fileapi`, and gives them to rustc. KDE's Qt plugins, which nothing on the link line
  imports, are named in an object the project generates. The shim and the abort test's program link
  Qt through CXX-Qt alone.
- **A recipe refuses libraries that are not the pinned ones:** every recipe that needs Qt first
  checks the unpacked variant or the installed SDK against its pin. On macOS it also refuses a
  rustc whose LLVM is newer than the variant's.
- **Qt's version follows KDE Frameworks,** which supports the last three Qt minor releases. It is
  the one the variant and the SDK carry, and CXX-Qt must build against it.
- **Platforms:** macOS on arm64, Linux on x64 and arm64, and Windows on x64. macOS on x64 is not
  built. On Windows, x64 and arm64, CI builds, links and starts the program and runs no test group
  yet. Whether the Qt shell ships on Windows on ARM is decided at stage 62; everything that links
  no Qt (the core, the services, the command line) is built and tested there as soon as Windows
  joins the gate.
- **CXX-Qt 0.10.0 runs the QML ahead-of-time compiler in the wrong order** (its issue 1508). The
  fix is merged but in no release, so CXX-Qt's crates are taken from its git repository at the
  fix's commit, by the owner's decision, until a release carries it. Entered in the register.
- **Packaging** is a later stage's. What the spike learned about what the running program needs
  to find is recorded for it in the pivot design, §12.1.

KDE's Rust bindings needed patches on the spike (pivot design, §12.1). Linux on x64 is built on the
developer's desktop, where the interface was seen and measured (`docs/PLATFORMS.md`); it joins the
gate, and is proven there, at stage 36, and Windows at stage 62 (§19).

## 14. The shim and the HTML helper

### The shim

- **`zganda-shim` is the only place C++ of ours may exist.** It holds subclasses that Qt
  requires to be written in C++ and that CXX-Qt cannot express: classes that are not `QObject`s,
  or whose methods Qt calls from its own threads.
- **It holds no logic.** A shim class forwards to Rust or returns a constant.
- **Each file states at its top why Rust could not do this,** naming the CXX-Qt issue where
  there is one, and is entered in the register, `docs/REGISTER.md`. When CXX-Qt can express it,
  the file is deleted.
- **What is expected in it, and nothing else without a new entry:** the network factory that refuses
  everything (§13), compiled only where Qt has QML networking, which is on Linux. Image providers,
  request interceptors and custom scene-graph items are the other cases the research found; none is
  needed by this design as it stands.
- **What is not shim work:** calling an existing Qt or KDE function. That is a declaration in a
  Rust file in `zganda-shell`.
- **Its checks are the compiler's and a formatter's** (§17), not an analyser set.

### HTML mail

- **Blitz draws it** [Blitz]: Servo's style engine, its own layout, no script interpreter.
- **Blitz runs in `zganda-render`, a helper process.** Blitz panics on some input, and this
  program ends on a panic (§16). In a helper, a panic ends one message view, which then shows
  the plain-text form and says why.
- **The helper has no network and no files.** It receives a document and the resources the
  parent chose to give it, and returns pixels, the positions of links, and text for selection.
  Remote content is fetched by the parent, through the engine, only when the user asks.
- **The parent bounds every wait for the helper and every read from it,** and kills and reaps a
  helper it gives up on (P12).
- **The parent prepares the document.** Mail is parsed and reduced once, at the edge (P4),
  before the helper sees it.
- **The pixels are painted by a Rust-defined painted item,** which CXX-Qt can express, so this
  needs nothing from the shim.
- **A plain-text view of every message always exists.** It is ordinary QML text. It is the
  fallback when Blitz fails, and it is how a screen reader reads a message.
- **Accepted with Blitz as it is today,** and entered in the register, `docs/REGISTER.md`: some
  mail is laid out wrongly (quirks mode, tables); no find in the rendered message; no printing
  of it; partial right-to-left; nothing in the rendered message for a screen reader.
- **Patches go upstream first.** A patch we must carry is ours or upstream's. Flectar Mail's
  patch series is AGPL and is not taken.
- **Left to stages 24 and 25 (§19).** Stage 24 builds the helper: it decides how pixels cross
  the process edge and how the helper is confined on each platform, and confirms that Blitz's
  licences combine with MPL-2.0. Stage 25 builds the reading pane: tiling and scrolling,
  selection, zoom and dark mode.

## 15. Threads

| Thread | Owns | May wait for |
| --- | --- | --- |
| GUI | Qt's event loop, the QML engine, the shell objects, the item models and their row caches | Nothing, while the event loop runs |
| Core | `Model` and the inbox | Its inbox, the writer accepting a command, and room in the store's queues, which a GUI thread that has fallen behind can delay through a view's full outlet |
| Lookup | One read connection, for the core's questions to the store | Disk |
| Store writer | The write connection | Disk |
| Store readers | Read connections and live views | Disk |
| Engine workers | Network tasks | Network |
| The command line's main thread, in place of the GUI thread | The receiving end of the changes | The changes, for a bounded time; standard output; at the end, the runtime's threads, which `stop()` joins |

- **The GUI thread never waits:** no disk, no network, no lock another thread may hold, no blocking
  receive. A delivery to it is an atomic flag and a channel, from which it only takes with
  `try_recv`. The channel of an item model is bounded; the thread that finds it full sleeps and
  tries again, and never blocks inside the channel, since a sender blocked there makes the receiver
  take a lock.
- **Layers communicate by messages.** No lock is shared across a crate boundary.
- **Every channel is bounded and states what happens when it is full:** wait, coalesce, or drop and
  reset. Two kinds have no bound of their own, because no sender may wait on them, and what is sent
  is bounded instead; a channel that carries one item needs none:
  - *The core's inbox* is one channel, which no sender waits on. Each sender is bounded by what it
    is: a shell by the speed of its user, a performer by the requests in flight, a view by its one
    end. A sender that nothing else bounds takes one of a fixed number of permits before it sends.
  - *A shell's delivery from the core's thread* carries the view model's changes: to the Qt shell's
    root object, with the outlets' other ends, and to the command line. The core's thread sends at
    most one batch of changes and a few ends for each item of its inbox.
- **Back-pressure may slow the core's thread; it never reaches the GUI thread.** A command is
  never dropped or coalesced, so the core waits for the writer to accept it. That wait is
  bounded by the disk, never by the network.
- **Blocking disk calls never run on the engine's async workers.**
- **Every thread and task has an owner that stops it and waits for it** [Smith18]. Shutdown runs in
  a fixed order: the shell closes, the core stops, the lookup thread ends, the engine cancels its
  tasks, the views thread ends, the writer commits and closes. Once Qt's event loop has ended,
  `main` waits for that sequence, for a bounded time.
- **The HTML helper is a separate process with its own threads** (§14). The program talks to it
  only by messages.

## 16. Failure model

| Channel | Meaning | Form |
| --- | --- | --- |
| Bug | An invariant was violated (P11) | A panic on any thread or task ends the process; it does not continue in an unknown state. A panic in the HTML helper ends that process and one message view (§14). |
| Fault | An operation could not complete: network, disk, protocol, credentials | A `Result` carrying a closed error `enum`, one per crate, whose variants carry typed data and never a string |
| Outcome | The server answered and refused | Data on the outbox entry (§10) |
| Cancellation | The user or shutdown withdrew | The task ends; no transaction is left half applied |

- **Start-up is recovery** [Candea03]. Every change to the database is a transaction and every
  blob precedes its row (§8), so the state after a crash is one the program already knows how to
  open. Sweeping unnamed blob files is routine housekeeping; there is no separate repair path to
  keep correct.
- **The program is built to abort on panic.** Rust's default ends only the panicking thread, and
  under it an async runtime catches a panicking task; neither is acceptable here (P11). Under
  abort nothing can catch a panic, so no code relies on `catch_unwind`.
- **No fault is a string, and none is swallowed.** A fault crosses each crate boundary as that
  crate's error type and reaches the core as an event, where it becomes something the user can
  see.
- **The core produces codes, never words.** A fault, a refusal, an account's condition and a
  notification each reach a shell as a closed code with typed parameters. Every word the user reads
  belongs to the shell, which is what lets it be translated. A fault becomes a code in one function
  for each fault type, in `zganda-runtime`, by an exhaustive `match`.
- **A code has a stable name.** The user is shown it beside the words, and the log holds the same
  name, so what someone reports can be found there.
- **The log file holds the program's own events only.** Qt's messages and those of the libraries go
  to standard error or the system's log ([Diagnostics](docs/Diagnostics.md)).
- **Only the runtime and the command line describe a failure in its context,** as a report for
  the log and the terminal. What the user is shown always comes from the typed fault.
- **A failure is contained in the smallest unit that encloses it** [Nygard07]: one message, else one
  mailbox, else one account. One account failing never stops another.
- **Error text and logs are safe to share:** they never contain message content, addresses or
  credentials. This is held by type: a value that may hold any of them has a type whose `Debug`
  prints none of it and which has no `Display`.
- **No panic unwinds into C++.** That aborting holds at the boundary CXX-Qt and the shim draw is
  measured in stage 0 (§19); what the user is shown afterwards is the platform's own report of a
  program that ended, and nothing of ours.

## 17. Verification

The compiler proves what it can; every other guarantee has a named substitute (P14). A row's
evidence exists once the stage that owns the row has closed (§19), and each gate has been seen to
fail on a planted violation: "Every effect has a performer", for one, by an effect and by a kind of
view added without a performer, each of which stopped the build.

| Guarantee | Evidence |
| --- | --- |
| Layer direction | Cargo's dependency graph, checked against the table in §6 by cargo-deny |
| Domain, kit and core have no effects | Their dependencies (§6), and banned-API lints on the standard library |
| No `unsafe` outside the shell and the shim | `#![forbid(unsafe_code)]` in every other crate, but the library of the test-only `zganda-test-abort` (§6) |
| No Qt outside the shell and the shim; no C++ outside the shim | The dependency graph, checked as above |
| Closed sets are handled exhaustively | `match` without wildcard arms on our own enums, enforced by lint |
| The core is right | Table tests of `update` in Crux's style: a model and an event in, the command's effects asserted, each resolved by hand and the resulting event fed back. No mock, no thread, no clock. |
| The core is deterministic | A test that replays one recorded sequence twice and compares models, effects and view models |
| Every effect has a performer | The router's `match` over the effects has no wildcard arm, nor has the one over the kinds of view it opens |
| Nothing but plain data crosses the core's edge | The kit's trait bounds (§12), and programs that must fail to compile |
| The law of views (§9), in three parts. Structure: the diffs, applied in order, give the view's membership, positions and order. Content: every row whose content changed is named. Delivery: a row is never older than the diffs sent before it | Property-based tests: random change sequences, diffs applied to a copy, compared with a reference computed from the entities, which shares no SQL with the views; the counts compared with a real count |
| Item models obey Qt's contract | Qt's `QAbstractItemModelTester`, declared from Rust and run headless against the shell's models |
| QML is sound | `qmllint` with its warnings as errors, and `qmlformat` |
| The interface behaves | Qt Quick Test, headless |
| The QML engine has no network | A test that asks it for a remote image, once from an image item and once from rich text, and sees that no request leaves |
| The shim is sound | Compiler warnings as errors, and a formatter |
| A panic in the HTML engine is contained | A test that feeds the helper a document that makes it panic |
| The store survives a crash | An enumeration: an image of the files after every statement of every kind of operation, taken from a hook the writer itself calls, each of which opens to the state before its transaction or the state after it |
| Every past schema opens | A fixture database per released schema version, migrated in CI |
| The engine converges | A model test: fake backends driven by scripted and generated sequences and compared with a reference, with injected faults and a controlled clock |
| A message is never sent twice | An enumeration: the same harness, breaking the exchange at every point of a send that the sender itself lists |
| Backends read real servers | Recorded exchanges, and live tests against real servers in a separate tier |
| Parsers are total | Fuzzing: any bytes in, a value or an error out; every saved input and every past crash is replayed in the fast group |
| The GUI thread never waits | A stall detector in test builds, set at one 60 Hz frame (16 ms), and benchmarks on a million-message fixture |
| Dependencies are known and licensed | Lock files, a licence and advisory check, REUSE |

**`docs/TESTING.md` says how the evidence above is written:** the kinds of test, the libraries
for each, how properties and fuzzing are applied, and what makes a test good here. It is designed
in stage 1 (§19), its mechanisms are built in stage 2, and, like the configuration document, it
is tried on a build before it is trusted. Stage 0 already chooses the test runner and the two
test groups, because its gate runs them. Test and benchmark builds unwind on panic, which the
property and compile-fail tools rely on; the development and release profiles abort (§16).

**`docs/ANALYZER-CONFIG.md` is the companion to this document.** It records the compiler, linter,
formatter and analyser configuration, and it is measured, not assumed: every claim in it is
observed on a build, and every gate is shown to fail on a planted violation before it is
trusted. It too is a deliverable of stage 0.

- **It covers** rustc's lints, Clippy, the formatter and the dependency checks; `qmllint` and
  `qmlformat`; the shim's compiler warnings and formatter; and the `just ci` gate with its CI
  mirror.
- **It has the sections its .NET sibling has:** decisions, versions, the files, exclusions each
  with its reason, the gate, what is not enforced, pitfalls, and a verification log.

### Rust lints

The rule: **a lint in an adopted group is on unless it has a stated reason to be off.** Four
reasons count: it contradicts a lint that is kept; it bans what idiomatic Rust writes every day;
it covers a situation this project does not have; or Clippy's own documentation calls it
unreliable. "Not considered" is not a reason.

- Clippy's `all`, `pedantic`, `nursery` and `cargo` groups are on, and rustc's groups.
- Of the 135 `restriction` lints of Clippy 0.1.100: 95 on and 40 off, each off with its reason.
  Appendix A of the pivot design classifies all 135 (84 on, 6 on trial, 45 off); it is the list
  stage 0 started from. During the stage one lint of its on list was turned off for code cxx and
  CXX-Qt generate, and at the stage's checkpoint the owner made the six on trial permanent and
  turned seven more on, with rustc's `unused_results`. At stage 2's checkpoint the owner turned
  `unneeded_field_pattern` off, the losing side of its pair with `rest_pattern_accessible_field`.
  What is measured on the build is what `docs/ANALYZER-CONFIG.md` records.
- The principle behind the largest additions: **every place the program can stop says why.**
  `unwrap_used`, `indexing_slicing`, `panic` and `missing_assert_message` are on; `expect` with
  a reason, `unreachable!` and `assert!` with a message are how an invariant is stated (P11).
- Everything is tried on real code at the first build. Nothing is suppressed in source.
- No home-made script enforces anything a tool cannot, but for four repository checks the owner
  chose, short Bun scripts each shown to fail: every pin agrees with `mise.toml`; CI mirrors
  `just ci`; no C++ outside the shim; no suppression in source. What a tool cannot hold is
  listed under "Not enforced" in `docs/ANALYZER-CONFIG.md`.

### QML

`qmllint` and `qmlformat` are used as they come, `qmllint` configured only by its own settings
files: eight categories it leaves off or at info by default (ten settings, counting the two
`Quick.` variants) are warnings, and `Shadow` too for the window's QML; `CompilerWarnings` stays
off. `qmllint` reads the type descriptions CXX-Qt
generates, so it sees the Rust-defined types. Two things found by the spike are settled at
stage 0, by the tool's own options and not by a script: KDE's `i18n` functions are reported
as unqualified names, and the base class of a Rust-defined list model is not resolved. If the
only way to quiet the first is to switch a warning category off, that category goes under
"Not enforced" with its reason. `qmllint` has no accessibility checks; that is entered there too.

### The shim

The C++ compiler's warnings as errors and `clang-format`. No analyser set, no Qt strictness
macros and no special builds are kept for a crate meant to hold a handful of forwarding classes
(§14). If the shim grows past that, this is revisited.

### The scripts

The build's and the gate's scripts are TypeScript run by Bun, the only JavaScript runtime; there
is no Node, and mise hides any Node a developer's own configuration provides. Oxfmt formats them,
and the repository's TOML, JSON and YAML; Oxlint lints them and checks their types, every
declaration file included, under the same rule as Rust's lints.

### The invariants in a QML interface

- **Performance.** Unchanged: a million messages in one account, nothing on the GUI thread waiting,
  no handler on it longer than 16 ms. QML holds no logic (§13), so JavaScript is not where time
  goes. Lists are virtual: Qt Quick creates items for visible rows only, and the item model keeps a
  bounded cache (§9). Rows are of one height (§9), model signals are exact and `layoutChanged` is
  never emitted (§13). The desktop style painting a list delegate through `QStyle` costs nothing
  that can be measured: the styled delegate, one with a plain background and one bare scrolled with
  the same frame times at every scale factor, on both machines (`benchmarks/`, 2026-12-18). The loop
  may be held for up to 150 ms in any turn while a window opens, the first or a later one: Qt
  creates and lays out its items there, and in a process's first window also fills its font
  database, loads the style and looks up fallback fonts for the first text of each script, inside
  the creation or layout of one item, and documents no way to split that work. Every other turn
  keeps 16 ms. Both budgets fail the slow test of a million rows off screen, in the release build,
  past their limit, but for the first turn of a jump or of a key press that moves far, which builds
  a screen of new rows and is recorded. A switch between mailboxes, which builds such a screen in
  one turn, may hold the loop for up to 50 ms there, and took 16.4 and 17.4 ms on the Linux amd64
  desktop. In a window on the Linux amd64 desktop, idle, at pixel ratios
  2, 3 and 4 (the records of 2027-01-02 in `benchmarks/`), the longest turn was 81 to 97 ms as the
  first window opened and 63 to 122 ms as a second did, and wheel, flick and jumps over a million
  rows held the loop for at most 9.9 ms. The switch to a list of a million rows, which fails past 16
  ms, held it for 10.3, 13.5 and 15.7 ms. Three things passed 16 ms and are recorded as
  `over_budget`, not failed: a thousand selections in a row, with a longest turn of 14.4, 16.8 and
  17.8 ms; rows asked for while a list of a million rows opens in another window, 17.9 ms at ratio 4
  and at most 11.4 ms at the others; and a scroll over a hundred thousand rows, 18.0 ms at ratio 4
  and at most 7.3 ms at the others. To be measured, because nobody has: cold start with the KDE
  stack loaded, Kirigami's own QML included. A measurement that contradicts this document changes
  it.
- **Security.** Unchanged in aim. A hostile message meets no script interpreter anywhere: none in
  Blitz, and QML never evaluates mail (§13, §14). Neither the QML engine nor the HTML helper can
  reach the network; stage 0's test asks the QML engine for a remote image from an image item and
  from rich text, and sees no request leave on either platform. The HTML engine is memory-safe Rust
  in a separate process. **Not defended:** what `docs/THREAT-MODEL.md` lists, with its reasons.
  Among them, Qt and the KDE libraries trust their environment variables and plugin paths, so a
  program able to set this program's environment can load code into it; Qt states as much, and it is
  entered in the register, `docs/REGISTER.md`. More code runs in the program than our own: Qt, Qt
  Widgets among it, and the KDE libraries, whose configuration files are read from the user's own
  directories.
- **Accessibility.** The target is EN 301 549 V4.1.1, which applies WCAG 2.2 at level AA to
  software, met as far as Qt Quick supports and no further. Every item of ours has a name and
  a role; everything is reachable by keyboard; where a Kirigami or Addons component leaves a control
  unnamed and QML can name it, we name it. Accepted and recorded in the register, each with the
  version it was seen on, to be picked up when the toolkit moves: at Qt 6.12.1 a list reaches a
  screen reader as its created rows only, with no count and no position, since no bridge on macOS or
  Linux reads the list view's range interface, which is a preview; the mailbox tree is a list whose
  rows say whether they can be expanded and whether they are (`AXExpanded` on macOS, the expandable
  and expanded states on AT-SPI), with no level and no place among their siblings on any bridge; KDE
  tests Kirigami with Orca only; nothing in a message drawn by Blitz is exposed (the plain-text view
  is). A row's description does not say its position: the program announces it once when a
  mailbox opens, and on request. What was seen and is
  left for after 1.0 is a GitHub issue each: on macOS rows arrive as static text with no selection
  ([#16](https://github.com/jmap-world/zganda/issues/16)), VoiceOver reads a row's date twice
  ([#13](https://github.com/jmap-world/zganda/issues/13)) and says nothing on expand or collapse
  ([#14](https://github.com/jmap-world/zganda/issues/14)), the tree reads as a flat list
  ([#15](https://github.com/jmap-world/zganda/issues/15)), no row is read when the list takes focus
  ([#17](https://github.com/jmap-world/zganda/issues/17)). No C++ and no machinery of ours is
  written to close such a gap.
- **Languages and scripts.** KDE's translation system throughout: plural forms, context and its
  catalogue format. Kirigami's own strings ship with it. Right-to-left layout is mirrored by
  Kirigami's application window without work of ours. Text shaping, bidirectional text and
  input methods are Qt's. Blitz's right-to-left support is partial (§14).
- **Desktop behaviour.** Qt Quick lacks some things Widgets had. Each is used where the KDE stack
  gives it and recorded in the register where it does not: on macOS the window's menus go to the
  system menu bar (§13); spell checking comes from KDE's Sonnet; printing has no QML interface;
  rich-text editing in the composer is limited. Each belongs to the stage that builds the feature.

## 18. Evolution

- **A new protocol is a new crate on the backend contract.** Nothing above the contract changes.
- **A new kind of data is a new entity family** through Domain, Store and the contract, with its
  own views and QML. The mechanisms (§7) are already generic over the kind.
- **A further shell holds the same runtime handle.** The command line is the first to prove it.
- **A Swift or Kotlin shell needs code at the language boundary that parses what crosses it**
  (P4). Events, operations, outputs and view models are plain data (§12), and a live view is a
  stream of diffs (§9), so nothing below the shell changes. Nothing for it is built.
- **CXX-Qt may change or be replaced** without touching anything below the shell (§13).
- **The database outlives every release.** Server-held data may be dropped and fetched again when a
  migration is not worth writing; local-only data is always migrated (§8).
- **A closed set that the interface or the store matches on is extended deliberately (P15):** adding
  a case must break the build at every place that has to handle it.
- **Nothing in the core is specific to a platform.** Paths, the credential store and notifications
  enter through ports, so Windows support is work at the edges.

## 19. Construction order

The order of construction is set by the umbrella specification,
[`docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`](docs/superpowers/specs/2026-12-07-umbrella-v2-design.md).
It divides the work into 68 stages, numbered 0 to 67, each with a design of its own; a stage
number in this document is one of its stages. What it keeps from this document:

1. **A thread through every unit comes first** [Cockburn04]. Stage 0 replaces the Nim skeleton
   with a workspace in which a thread crosses every unit, the shell included, and finds the
   configuration on it: `docs/ANALYZER-CONFIG.md` and the `just ci` gate are deliverables with
   the same weight as code.
2. **Mechanisms come before features.** The item models, the store, live views, the kit and the
   core, the shell, the outbox and the engine are each built once against a fake backend
   [Dijkstra68]. Features then arrive as slices that cross every layer.
3. **What this document assumes is measured,** each by the stage named:
   - *stage 0:* how a panic behaves at the boundary CXX-Qt and the shim draw; every call `main`
     makes at start-up and each Rust-side declaration of a Qt or KDE function, built and called on
     macOS and Linux on arm64; every lint of the pivot design's Appendix A on real code, the six it
     put on trial first; `qmllint` against Kirigami's and Addons' imports and our own types; cold
     start to first frame, and memory, with the KDE stack loaded, including Kirigami's own QML;
     the macOS menu bar under the desktop style, seen by eye, light mode, and the start-up check
     that the Breeze style is in force; and that the QML engine's lack of a network also stops
     images named inside rich text;
   - *stage 6:* scrolling a million-row model in a list whose delegate the desktop style draws,
     jumping to a row, the frame times of both, what each Qt Quick view costs per row, and the
     cost of the desktop style painting through `QStyle` in a list delegate. Measured, on the
     macOS host and the Linux amd64 desktop: the records of 2026-12-18 in `benchmarks/`, and §9
     and §17 above;
   - *stage 10:* the delay the hop between the GUI thread and the core's thread adds, from a
     selection to its change applied; a switch of the message list to a mailbox of a million
     messages, within 16 ms; rows asked for in one window while such a list opens in another; and a
     change of a whole list. Measured on the Linux amd64 desktop, idle, at pixel ratios 2, 3 and 4
     (the records of 2027-01-02 in `benchmarks/`): the hop took a median of 9.0, 13.8 and 15.1 ms
     and 18.9 ms at worst; the rows arrived after about 50 ms, where the store alone took 46.8 ms;
     the longest turn of the switch was 10.3, 13.5 and 15.7 ms. The macOS host, in use by other
     work, passed 16 ms in one full run of the switch, with 29.1 ms, and not in a run alone. A
     change that covers a million rows took the list's model 3.0 ms on the desktop;
   - *stage 24:* the HTML helper given a document that panics Blitz, and the cost of moving
     pixels;
   - *stages 36 and 62:* the build, the start-up calls and the configuration again, on Linux
     on x64 and on Windows.

   One budget is fixed in advance: no handler on the GUI thread runs longer than 16 ms, except while
   a window opens or switches mailboxes, when each turn may take up to 150 ms and 50 ms (§17). The others are set from first
   measurements and recorded with the hardware they were taken on. A measurement that contradicts
   this document changes this document.
4. **The principles move into `CLAUDE.md` and `AGENTS.md`** in the same change that removes the Nim
   code, so the agent instructions never describe a code base that is not there.
5. **Each stage is designed before it is built,** in its own document.
6. **A layer is complete when its evidence in §17 passes,** not when its code exists.

## 20. Approaches considered

The first design chose a C++ Qt Widgets interface and a hand-written loop that borrowed Crux's
vocabulary. On 2026-12-07 the owner replaced both: one language to maintain, Rust with
declarative QML; phones or tablets later, with the choice between the same shell and native
shells left open; Crux's discipline in place of a loop that only borrowed its words; Kirigami's
ready-made parts and its written guidelines; and, in the owner's words, "QML is clearly the
future of Qt, all new effort is going into it". The pivot design records the conversation.

**Where the truth lives.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| A. Store-centred with live views | The database is the truth; the core stays small. Needs the view machinery of §9. | Chosen. It is what a large mailbox requires, and what KDE's Akonadi and Sink, Thunderbird's new database layer and Delta Chat's core each arrived at. |
| B. One in-memory model | Closest to Elm. A large mailbox cannot live in memory, and start-up must load all of it. | Rejected |
| C. Event log as the truth | Gives history and replay. Event formats must stay readable for ever, and IMAP's reconcile-with-the-server model fits it badly. | Rejected |

**The core.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Our own core in Crux's shape | A small crate, no dependency. We own threading, Tokio and large lists. A native shell later needs a bridge we write, or a port to Crux that matching names keeps mechanical. | Chosen |
| Depend on `crux_core` 0.20 | Its bridge and type generation come free later. Four breaking releases in 2026 and another planned; one committer wrote 285 of the last 300 commits; open bugs in its executor and its streams; its executor "will appear to somewhat work" beside Tokio; nothing for large lists, so the message list sits outside it anyway. | Rejected |
| Fork Crux | Keeps its generators. We would maintain all of its machinery alone. | Rejected |

**Kirigami.** The research found no reason against Kirigami itself. The question was how much of
the KDE stack to take.

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Full KDE stack | The route KDE's own applications ship off Linux, so the one other people test. Breeze look, Addons' forms and settings pages. About 15 libraries to build; Qt Widgets is linked for the style; KDE's Rust bindings are version 0.1.0; KDE's build tool has no Windows on ARM. | Chosen |
| Kirigami alone over a Qt style | One small build; all six platforms. Not Breeze, no Addons, and a combination nobody upstream tests: Kirigami's fallback theme hard-codes light colours for warnings. | Rejected |
| No Kirigami | Exact Qt behaviour. Loses the window frame, the units, the guidelines and the mobile path. | Rejected |

An independent review (`docs/superpowers/research/pivot/kirigami-verdict.md`) judged the full stack
wrong for this project, at about 90 % confidence, on four grounds: KDE's tooling has no Windows on
ARM; the libraries must be built by Craft or by hand; KDE's Rust bindings are too young for the
start-up path; and the result looks like Plasma on Windows and macOS. It recommended Kirigami alone,
at about 60 % confidence over no Kirigami. The owner chose the full stack with all four grounds and
that confidence stated, and confirmed the choice. The look and the Windows on ARM wait are accepted.
The other two are costs this design carries: §13 builds the libraries from source, and states what
replaces the bindings where they fall short. Both are unproven until built (§19).

**The message list.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Live views beside the view model | The view model names a view; rows and diffs go from the store to the item model. Scrolling never passes through the core, and Qt receives exact insert, move and remove signals. Not everything on screen comes from the view model. | Chosen |
| A window of rows in the core's model | Closest to Crux: everything on screen is in the view model. Every scroll passes through `update`, and the shell has to guess row moves by comparing windows. | Rejected |

**HTML mail.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Blitz | Rust, no script interpreter, reaches the network only through a provider we supply. Beta (0.3.0-beta.6): quirks mode is not applied, tables are emulated, no find, no print, partial right-to-left, nothing for screen readers, and it can panic. | Chosen |
| Qt WebEngine | KMail's route, complete today. Chromium: hundreds of megabytes, security fixes arrive late, a Windows on ARM build is unverified. | Rejected for now |
| Servo | Script cannot be compiled out; five high-severity advisories in November 2026; no sandbox on ARM or Windows. | Rejected |
| Decide at the reading-pane stage by a measured comparison | Postpones the choice to when Blitz is older. | Offered, declined |

**The C++ rule.** Never a C++ file; or no Rust-side declarations either; or one shim crate. The
owner chose the shim crate: it unblocks what CXX-Qt cannot yet express (§14) at the price of a
little C++ to keep.

**One process or several.** Akonadi and Sink split the store, the synchronisers and the clients
into separate processes, and Sink's own design notes name the resulting complexity as a risk. This
design keeps one process and one store, and keeps the option open by giving the core no interface
code (§6). The HTML helper is the one exception, because the engine that draws untrusted HTML can
panic, and a panic must end one message view rather than the program (§14). A command-line
invocation made while an instance is running reaches that instance, so that the store keeps its
one writer; how it does so is decided by the stage that builds the command line.

## 21. Decisions

"Owner" marks what the project owner decided. "Accepted" marks a proposal the owner saw and
accepted. "Proposed" marks a call the owner first saw listed with a design document and approved
with it; each remains open to challenge.

| Decision | Settled by |
| --- | --- |
| Rust and CXX-Qt stay. The interface is QML only | Owner |
| The project's own core in Crux's shape, not the Crux crates and not a fork | Owner |
| Mobile later: build the QML shell, keep a native shell possible, build nothing for it | Owner |
| Kirigami as the full KDE stack: Kirigami, Kirigami Addons, the `org.kde.desktop` style with Breeze, and the KDE Frameworks they need | Owner |
| Breeze on every platform for now | Owner |
| Windows on ARM waits until KDE's tooling or our own source build covers it | Owner |
| Generated C++ and Rust-side declarations of existing C++ are allowed; what Rust cannot reach goes in one small shim crate | Owner |
| HTML mail is drawn by Blitz from the start, with its gaps accepted | Owner |
| Accessibility reaches as far as Qt Quick supports. A gap in the toolkit is accepted and recorded | Owner |
| Actions, the command palette and the shortcut editor come from KDE's `kirigami-app-components`, which keeps changed shortcuts in KConfig, outside the store | Owner |
| A Clippy `restriction` lint is on unless it has a stated reason to be off (§17) | Owner |
| Offline-first; several protocols behind one account model; calendar and contacts to follow | Owner |
| No plugins or scripting | Owner |
| Store-centred with live views (approach A) | Owner |
| The configuration is found by measurement in stage 0, and documented to the standard of the .NET project's | Owner |
| Stage 0 is split: it builds and proves the gate; stage 1 decides the testing method and the foundational libraries (umbrella) | Owner |
| Qt and the KDE libraries come prebuilt: static from `zganda-platform` on macOS and Windows, shared from KDE's Flatpak SDK on Linux, each pinned | Owner |
| Bun is the only JavaScript runtime, with no Node; Oxfmt and Oxlint are used directly | Owner |
| Four repository checks are short Bun scripts: pins agree, CI mirrors the recipe, no C++ outside the shim, no suppression in source | Owner |
| Renovate moves every pin, the toolkit's included; CI shows an upgrade that breaks | Owner |
| Mail, calendar, contacts and tasks on every kind of account, with OpenPGP, S/MIME, Sieve and client-side rules | Owner |
| JMAP is the first real backend | Owner |
| Construction by stages: foundation, then mechanisms on a fake backend, then features | Owner |
| A headless mode and a command-line interface | Owner |
| Platforms built natively: macOS and Linux on arm64 first, Linux on x64 after the JMAP pre-release, Windows once every feature exists; macOS on x64 is not built | Owner |
| The superseded umbrella is carried forward, adapted to the pivot, as the staged plan (§19) | Owner |
| Published standards are implemented, not reinvented; every language and script; a high security bar | Owner |
| The core holds session state only; the store and engine are reached only through routed effects; the message list is fed by live views that bypass the view model; the command line is a second shell | Accepted |
| QML holds no logic and has no network; our QML is compiled into the binary | Accepted |
| `qmllint`, `qmlformat` and Qt Quick Test replace the C++ analysers. Cargo builds all of our code | Accepted |
| Departures from the KDE guidelines are recorded, not hidden | Accepted |
| Blitz runs in a helper process of ours | Accepted |
| Commands are data, with no executor in the core; multi-step flows are states in the model | Accepted |
| KDE's translation system (KI18n) is used for every string, not Qt's | Proposed |
| Qt's version follows the window KDE Frameworks supports, not a fixed floor | Proposed |
| The shim crate holds only subclasses Qt demands, each with its reason, and no logic | Proposed |
| No mail content enters the core's model: it holds identifiers and names of views | Proposed |
| The view model is produced after every update and compared; there is no separate "render" effect | Proposed |
| Accepted gaps, guideline departures and shim files are kept in one register, `docs/REGISTER.md` | Proposed |
| KDE functions needed at start-up are declared from Rust by us until KDE's Rust bindings build unpatched off Linux (§13) | Proposed |
| The core produces codes, never words | Proposed |
| One process, with a core that has no interface code | Proposed |
| A million messages in one account as the design target | Proposed |
| The domain model is shaped on JMAP's; identity comes only from the server | Proposed |
| One database for all accounts, with blobs as files | Proposed |
| Typed entity families sharing one sync mechanism | Proposed |
| What the user sees is server state with pending operations on top; three ends for an operation | Proposed |
| The pure core crate is separate from the runtime that drives it | Proposed |
| Backends perform their own network exchanges; the engine decides when | Proposed |
| A command expands into operations, one service each; an operation never owns the user's content | Proposed |
| Without proof from the server, each server object is its own local message | Proposed |
| Mailbox hierarchy as a flat view arranged into a tree by the shell | Proposed |
| The program aborts on panic | Proposed |
| The core runs on its own thread | Proposed |
| Tokio as the async runtime: multi-thread, a few fixed workers, owned by the engine, which alone spawns | Owner |
| A strategy for each area that crosses the crates, each a living document in `docs/`; a library joins a manifest at its first use | Owner |
| One closed error `enum` per crate; privacy held by type | Owner |
| Asynchronous traits return `impl Future + Send` and are used generically | Owner |
| `rusqlite` for the store, which stays synchronous | Owner |
| One cryptography family, `aws-lc-rs` through `rustls`, with trust taken from the operating system | Owner |
| The user's own servers are trusted, not attackers; a malformed reply is an error value; content a third party wrote stays untrusted | Owner |
| Credentials, tokens and private keys rest only in the operating system's keychain; the store is plain files readable by the user only, and disk encryption is the operating system's | Owner |
| A certificate the operating system does not trust is refused, with no exception and no pinning | Owner |
| The shipped program never connects without TLS and has no setting for it; tests build their own transport from test-support code | Owner |


## 22. Deferred

Each of these gets its own design. The seam is what this document already fixes for it.

| Topic | Seam |
| --- | --- |
| MIME parsing | A pure function from bytes to domain values (P4), used wherever raw messages enter |
| Full-text search | A search is a view definition (§9); the index lives behind the store |
| Threading in the message list | A list view whose rows are threads; the tree is the store's to compute |
| Encryption and signing | Pure transformations at the edges of the engine; keys through the secrets port (§11) |
| Credential storage | The secrets port (§11): the operating system's keychain, and nowhere else |
| Calendar, contacts and tasks | New entity families (§18) |
| Client-side rules | Proposed by the stage that builds them |
| Which bodies are downloaded, and when | The blob policy (§8) |
| Undo | A delay before an outbox entry is sent (§10) |
| Notifications, the tray, platform integration | Effects the shell performs for the core (§12) |
| Packaging, and building for Windows | Outside the core (§18); stages 67 and 62 of the umbrella (§19) |
| A phone or tablet interface | The same shell on Kirigami, or a native shell over the same core (§18) |

## References

- [Bernhardt12] G. Bernhardt, "Boundaries", SCNA 2012.
- [Blitz] Dioxus Labs, *Blitz*, github.com/DioxusLabs/blitz, 0.3.0-beta.6
  (`docs/superpowers/research/pivot/html-rendering.md`).
- [Candea03] G. Candea, A. Fox, "Crash-Only Software", HotOS IX, 2003.
- [Cockburn04] A. Cockburn, *Crystal Clear*, 2004.
- [Crux] Red Badger, *Crux*, github.com/redbadger/crux; the book and source at `crux_core`
  0.20.0, read on 2026-12-07 (`docs/superpowers/research/pivot/crux.md`).
- [Czaplicki12] E. Czaplicki, "Elm: Concurrent FRP for Functional GUIs", 2012.
- [Dijkstra68] E. W. Dijkstra, "The Structure of the 'THE'-Multiprogramming System", CACM, 1968.
- [Hunt99] A. Hunt, D. Thomas, *The Pragmatic Programmer*, 1999.
- [KDE-HIG] KDE, *Human Interface Guidelines*, develop.kde.org/hig.
- [King19] A. King, "Parse, Don't Validate", 2019.
- [Kleppmann19] M. Kleppmann et al., "Local-First Software", Onward! 2019.
- [Meyer88] B. Meyer, *Object-Oriented Software Construction*, 1988.
- [Meyer92] B. Meyer, "Applying 'Design by Contract'", IEEE Computer, 1992.
- [Minsky10] Y. Minsky, "Effective ML", 2010.
- [Moseley06] B. Moseley, P. Marks, "Out of the Tar Pit", 2006.
- [Nygard07] M. Nygard, *Release It!*, 2007.
- [Parnas72] D. L. Parnas, "On the Criteria To Be Used in Decomposing Systems into Modules", CACM,
  1972.
- [Parnas79] D. L. Parnas, "Designing Software for Ease of Extension and Contraction", IEEE TSE,
  1979.
- [RFC 1122] R. Braden, "Requirements for Internet Hosts", 1989.
- [RFC 4315] M. Crispin, "Internet Message Access Protocol (IMAP) - UIDPLUS extension", 2005.
- [RFC 8474] B. Gondwana, "IMAP Extension for Object Identifiers", 2018.
- [RFC 8621] N. Jenkins, C. Newman, "The JSON Meta Application Protocol (JMAP) for Mail", 2019.
- [RFC 9413] M. Thomson, D. Schinazi, "Maintaining Robust Protocols", 2023.
- [Saltzer84] J. Saltzer, D. Reed, D. Clark, "End-to-End Arguments in System Design", ACM TOCS,
  1984.
- [Sassaman13] L. Sassaman et al., "Security Applications of Formal Language Theory", IEEE Systems
  Journal, 2013.
- [Smith18] N. J. Smith, "Notes on Structured Concurrency", 2018.
- [Wadler98] P. Wadler, "The Expression Problem", 1998.
- [Young10] G. Young, "CQRS Documents", 2010.
