# Stage 7: Store

**Status:** approved by the developer on 2026-12-18. Names of crates, modules, types, tables and
files are provisional; the PLAN may rename them, but not change what they hold.

This document designs stage 7 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.7 there). The stage builds durability, and the one place SQL lives. Today `zganda-store`
holds one placeholder number. After this stage it holds one SQLite database for every account,
with its settings and its numbered migrations; one writer thread that takes batches of typed
operations, commits each as one transaction and publishes its change set with the commit's
number; readers that see only committed states; the sync cursor committed with the changes it
covers; a first schema for the mail entities of stage 5; and a loader that fills a database
with a million synthetic messages, measured.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§8 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- The strategy files: [`Storage_Access.md`](../../Storage_Access.md),
  [`Error_Handling.md`](../../Error_Handling.md), [`Data.md`](../../Data.md),
  [`Async_And_Concurrency.md`](../../Async_And_Concurrency.md),
  [`Type-Rules.md`](../../Type-Rules.md) and [`TESTING.md`](../../TESTING.md).
- [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md)
  and [`docs/PLATFORMS.md`](../../PLATFORMS.md).

The stage realises these sections of the architecture: §8 (the whole of it but blob files), §7
where it says the store assigns local identifiers and builds values through the domain's
constructors, §15 (the store writer's and the store readers' rows), §16 ("start-up is
recovery"), and the rows "The store survives a crash" and "Every past schema opens" of §17, the
second as far as the mechanism. The changes it proposes to them are in §7.

The research is in [`research/stage-07/`](../research/stage-07/):
`sqlite-binding-and-settings.md`, `migrations-and-queries.md` and `writer-crash-and-load.md`.
All of it is reading: nothing was built. A claim below that rests on reading says so, and §18
gives the PLAN's first tasks the job of building it.

## 1. Intent

The local store is the one truth of the program: everything shown comes from it, and every
action is recorded in it before the network is involved. What is built on it (live views, the
outbox, the engine) relies on four promises: a commit is all or nothing, a commit is announced
exactly once and in order, a cursor never says more or less than the data beside it, and the
file a crash leaves behind is one the program already knows how to open. This stage makes
those promises true in one crate, proves each by a test that can fail, and measures what a
million messages cost to write, before anything depends on them.

## 2. Goals, non-goals and anti-goals

### Goals

- Every write is one transaction made from a batch of typed operations; the sync cursor is a
  field of the batch, so it cannot be committed apart from its changes.
- Every commit publishes one change set, with the commit's number, after the commit has
  returned, in commit order. The change set is exactly the entities whose value differs.
- A database copied at any moment of a write reopens to the state before the batch or the
  state after it.
- A database that is not ours, is newer than the program, or (before the first release) has
  an older layout is refused with a typed error and left untouched.
- A million synthetic messages load through the ordinary writer, and the time, the commit
  costs and the file's size are recorded with the hardware.
- SQL appears in `zganda-store` alone, is compile-time constant text, and every statement is
  prepared by a fast test.
- One durability policy on every platform, chosen by the kind of data and never by the
  operating system.

### Non-goals

- Live views and how a view is kept current (stage 8). The store publishes change sets and
  answers reads by identifier; it runs no view.
- The outbox, commands and pending state (stage 13); blob files (stage 16); full-text search
  (stage 33); removing an account with everything in it (stage 18).
- The backend contract and the engine's translation of server references (stage 14). The
  store gives the engine what it will need for that, and its only callers in this stage are
  the loader and the tests.
- Migrations of real data. Until stage 35 a layout change rewrites the schema in place (D1).
- A locale-tailored display order. The collation is the root one; a later stage may tailor it.
- Logging. The store returns what it did as values.

### Anti-goals

The stage has failed, even with every test passing, if:

- a caller can write a cursor in one transaction and its changes in another, or can run SQL
  of its own;
- a change set is published before its commit returns, twice, out of order, or names an
  entity whose value did not change;
- an identifier is ever given to a second entity;
- a queue, a batch or a published change set has no bound;
- the GUI thread, or any caller, waits on a reader of the published change sets;
- a durability or file-permission decision is made by an `if` on the platform in our code;
- stage 8 or stage 14 has to reshape the writer, the batch or the published value to do its
  work;
- a figure is recorded without the machine, the file system and the build profile.

## 3. Decisions

Made by the developer on 2026-12-18, while this document was designed.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | Until stage 35, a stage that changes the table layout rewrites the schema in place, and a database with an older layout is refused, to be deleted and filled again. No upgrade script is written before stage 35. Stage 7 still builds and tests the migration mechanism | Rule 13: before the pre-release a database may be discarded. An upgrade script per change through twenty-eight stages buys nothing while the data is synthetic or can be fetched again |
| D2 | Writes are described as data: a batch is a sequence of typed operations from a closed set, interpreted by the writer. Closures over a transaction, and change sets read from SQLite's hooks, were rejected (§4) | The store's invariants stay in the store (P2); a write that is a value can be generated, compared and covered completely (P5, P15) |
| D3 | `rusqlite` 0.44.0, for `zganda-store` alone, with default features off and `bundled`, `cache`, `collation`, `limits` and `extra_check` on | §6. The version judged at stage 1, 0.43.0, is superseded; the system libraries are in the range SQLite says can corrupt a WAL database |
| D4 | The migration loop is written in the store, about 45 lines, and no migration crate is adopted | §6. The established crate does not accept `rusqlite` 0.44 and has followed each release days to weeks late, which would hold `rusqlite`'s pin back |
| D5 | `sqlfluff` checks and formats the `.sql` files, in the gate | Every other language in the repository has a formatter and a linter; it is the established tool with the fuller SQLite dialect |
| D6 | One durability policy on every platform, by kind of data: a commit that writes local-only data the user made is forced to the disk by the strongest flush the platform has; a commit of server-held data is not. Integrity holds always | A power cut may then lose the last fetched batches, which are fetched again; it never loses what only this machine holds. No platform is given a weaker promise |
| D7 | The three changes to §8 of the architecture in §7 below | Rule 4 |
| D8 | Server-held and local-only data are kept apart by classification inside one file: a closed list names every table's kind | A transaction across two database files is not atomic under WAL, which would break "the cursor commits with its changes" |
| D9 | A stored row that does not pass its domain constructor is a typed fault naming the kind and the identifier, not a panic | The file is input (P4): a damaged disk or another version of the program can change it, and one unreadable message must not end the process (§16: a failure is contained in the smallest unit) |
| D10 | Display order is a collation from `icu_collator`, of the root locale, registered on every connection, used in this stage for mailbox names | `Data.md` rule 18. An index needs an order that does not move when the user's language does |

## 4. Approaches considered

How a write reaches the database decides the rest. Three ways were laid out.

| Approach | What it is | Trade-off |
| --- | --- | --- |
| **Operations as data** (chosen, D2) | A caller sends the writer thread a batch: an ordered list of operations from a closed `enum`, plus the cursors they bring the store up to. The writer runs it as one transaction and records the change set from what each statement changed | Every kind of write that must read and then decide needs an operation whose meaning the store defines. In return the set of transactions is closed: property tests generate batches, the crash test covers every operation, and no caller can split a cursor from its changes |
| Closures | A caller sends a closure that receives the store's transaction object and calls typed methods on it | No new operation is ever needed. But the set of transactions is open, tests cover only the closures they run, a caller's logic runs on the writer's thread, and nothing can be generated or inspected |
| SQLite reports the changes | Free-form SQL in the store; the change set comes from the update hook, the pre-update hook or the session extension | The update hook does not see `WITHOUT ROWID` tables, rows deleted by `REPLACE` or whole-table deletes; the other two need `bindgen` and libclang on every build machine. And a changed row is not yet "this message changed": that mapping is ours to write in any case |

What other programs show (read from their source; `writer-crash-and-load.md` §3 and
`sqlite-binding-and-settings.md` §3.11):

- Firefox 3 synchronised SQLite from its interface thread and froze for seconds on ext3: one
  writer, on a thread of its own.
- Thunderbird's search index beside its per-folder files drifts and is rebuilt by hand; its
  new database replaces both with one: what must agree commits together.
- Nylas N1 let any component write through closures in the interface process; Mailspring, its
  successor, lets only the sync engine write: the store's invariants live in one place.
- Android's Room records which tables changed and re-runs every query on them; Akonadi
  collects typed notifications during a transaction and emits them after its commit: the code
  that knows what a change means reports it, once, after the commit.
- KDE's Sink numbers every change and lets a client read "since revision N": the commit
  number of §5.5.

The asymmetry that settled it: under the chosen approach the typed methods the closures would
call exist anyway, inside the store, where the interpreter calls them. A later stage that
truly needs a closure can be given one without rework; the other direction rewrites every
caller.

## 5. What the stage delivers

### 5.1 The pieces

```text
engine (stage 14), router (stage 13); in this stage the loader and the tests
   │ assign identifiers        │ Batch = operations + cursors
   ▼ bounded, waits            ▼ bounded, waits
writer thread                         owns the one write connection
   │ one transaction per batch        │ after COMMIT returns
   ▼                                  ▼
SQLite file (WAL)               Published { seq, ChangeSet }  bounded: coalesce, then reset
   ▲                                  │
   │ read-only connections            ▼
readers: snapshot, seq, rows by id    subscriber (stage 8's views)
```

Everything is in `zganda-store` but two things: the cursor's types, which go in
`zganda-domain` because the engine and the backend contract will name them; and the loader,
which goes in `zganda-testkit` because only it may use the mail generator.

### 5.2 The file and its settings

One file, `zganda.sqlite3` in a directory the caller names (the runtime chooses the data
directory at stage 10; tests use a temporary one). SQLite adds `-wal` and `-shm` beside it.

**Creation (threat ST-02).** The store creates the directory with mode 0700 and the empty
database file with mode 0600, exclusively, before SQLite opens it; SQLite accepts an empty file
as a new database and gives its `-wal`, `-shm` and journal files the database's mode (read,
`sqlite-binding-and-settings.md` §1). The store opens the file without SQLite's create flag,
so SQLite never creates the main file itself. Modes are set at creation and not corrected
later: a user who loosens them has chosen to.

**Settings.** Set in code, each written out even where it equals the default, and asserted by
a test that reads every one back:

| Setting | Value | Where | Why |
| --- | --- | --- | --- |
| `page_size` | 4096 | once, before the first table | The default, fixed so that it cannot move under a pin |
| `auto_vacuum` | `INCREMENTAL` | once, before the first table | Cannot be turned on later without a full rebuild; lets a later stage return space after a large deletion |
| `journal_mode` | `WAL`, and the reply checked | at creation | Readers never block the writer nor it them |
| `application_id` | a constant of ours | at creation | A SQLite file of another program is refused, not migrated |
| `user_version` | the schema's number | by the migration loop | §5.9 |
| `synchronous` | `NORMAL` or `FULL`, per batch | writer, between transactions | D6, §5.6 |
| `fullfsync`, `checkpoint_fullfsync` | on | writer | SQLite then uses the strongest flush the platform has wherever it synchronises; a platform whose ordinary flush is already the strongest ignores both. This is a setting, not a branch of ours |
| `foreign_keys` | on, and asserted | every connection | The schema relies on them (§5.7) |
| `busy_timeout` | 5,000 ms | every connection | A reader meeting a checkpoint waits and does not fail |
| `wal_autocheckpoint` | 1,000 pages | writer | The default |
| `journal_size_limit` | 64 MiB | writer | Bounds the log file after a large batch (P12); measured in §14 |
| `cache_size` | from the measurement; first value 64 MiB writer, 16 MiB a reader | every connection | |
| `trusted_schema` | off | every connection | The schema of a file is not trusted to call functions |
| defensive mode | on | every connection | SQL cannot write the schema's own tables or the file's pages directly |
| double-quoted strings | off, for data and schema statements | every connection | A misspelt column is an error, not a string |
| the length limit of a value | 16 MiB | every connection | No row the store writes is near it; a damaged file cannot make a read allocate without bound |
| `mmap_size`, `temp_store`, `secure_delete` | defaults (0, file, off) | | No measurement asks for more; temporary files are created by SQLite with mode 0600; the disk's encryption is the operating system's (§21 of the architecture) |

`PRAGMA optimize` runs on the writer at open and when the store closes.

**A WAL database cannot live on a network file system** (SQLite's own documentation). The
program does not try to detect one; `docs/PLATFORMS.md` says so.

### 5.3 Opening

`Store::open(directory)` does, on the write connection, in this order, and returns a value
saying what it did (created, migrated from and to, reindexed) for its caller to log:

1. Create the directory and the file if absent (§5.2), open, apply the per-connection
   settings and register the collation (§5.8): the schema names it, and SQLite refuses a
   statement that touches an index whose collation it does not know.
2. If the file is not initialised, initialise it: page size, vacuum mode, WAL, then one
   transaction that writes the application id, the schema, its number and its text. A file is
   not initialised when it holds no table and its application id is zero, which is also what
   a first open interrupted before that transaction leaves, so start-up is recovery (§16 of
   the architecture).
3. Otherwise check the application id, the schema number and, until stage 35, the schema's
   text, against the refusals below.
4. Run the pending migrations (§5.9).
5. If the collation's stamp in the database differs from the program's, reindex and write the
   stamp, in one transaction (§5.8).
6. Start the writer thread. Readers are opened only after this, and only check.

| Refusal | When | The file |
| --- | --- | --- |
| `NotOurs` | The file is initialised and its application id is not ours | untouched |
| `TooNew { found, known }` | The schema number is higher than the program's | untouched |
| `TooOld { found, oldest }` | The schema number is lower than the oldest the program can migrate from | untouched |
| `OtherLayout` | Until stage 35 only: the schema text the file was created from is not the program's (D1, §5.9) | untouched |

Each is a variant of the crate's one error type (§5.10). A test opens a file of each kind and
compares its bytes before and after.

### 5.4 Identifiers and server references

- **The store assigns every local identifier,** and no identifier is ever given to a second
  entity. For each kind there is an identifier table: `id INTEGER PRIMARY KEY AUTOINCREMENT`,
  the account, and a nullable server reference, unique within its account and kind. SQLite's
  `AUTOINCREMENT` never hands out a number twice, even after the highest row is deleted.
- **`assign`** is the engine's translation step (§11 of the architecture) as one call: given an
  account and a list of server references of one kind, it returns the identifier of each,
  inserting a row for every reference not seen before. It is one transaction, bounded like a
  batch, and it publishes nothing and does not advance the commit number, because no entity
  changed. A second call with the same references returns the same identifiers, so a first
  synchronisation that is interrupted and started again makes no duplicates. A reader's
  lookup (§5.11) answers the same question without inserting, for a reference the server
  says is gone.
- **`assign_local`** returns fresh identifiers with no server reference, for what is made on
  this machine: an account now, a draft later. Binding a reference to such an identifier when
  a push returns one is an operation the stage that first pushes a creation adds.
- **An entity's row refers to its identifier row by foreign key,** checked at once and not
  at commit. So a `Put` of an identifier the store never assigned, or of one that was
  destroyed, fails in the database itself (P14), at its own operation.
- **What an entity names is an identifier, not a row.** A mailbox's parent, a message's
  thread and mailboxes, and an identity's account are foreign keys to identifier rows,
  checked at commit: the identifier must have been assigned, and the row it stands for may
  arrive in a later batch or never. Mailboxes arrive in any order, and a server may name a
  parent it does not list (§9 of the architecture shows such a row at the top level).
- **An entity and everything it names are of one account.** A `Put` whose account is not the
  one its identifier was assigned under is refused, and the foreign keys above are on the
  account and the identifier together, so a message cannot be filed in another account's
  mailbox (P3).
- **Destroying an entity deletes its identifier row with it.** A server reference seen again
  after that is a new entity with a new identifier, which is what §7 of the architecture
  asks: a disappearance and an arrival is a new message.
- **Identifier rows nothing uses are swept at open.** A row with no entity is left when a
  caller was assigned an identifier and never put it. At open no caller holds one, so every
  such row with no server reference is deleted; one with a server reference stays, since the
  next synchronisation will ask for it again.
- **Identifier tables are local-only data** (§5.7): a rebuild from the server keeps them, so
  an entity met again keeps its identifier, and whatever local-only data names it stays
  right.

### 5.5 The writer, batches and publication

**The thread.** One named thread owns the write connection, as §15 of the architecture and
`Storage_Access.md` rule 2 already say. Callers hold a clonable sender to a bounded
`std::sync::mpsc::sync_channel`; a request carries a reply channel of one slot. A full channel
makes the caller wait, which §15 allows: the caller is a blocking-pool thread or the core's
thread, and the wait is bounded by the disk. A caller that was cancelled drops only its reply;
the batch still commits (`Storage_Access.md` rule 4). The thread ends when every sender is
gone or the store is closed; closing waits for it, runs `PRAGMA optimize` and a checkpoint,
and is where §15's "the writer commits and closes" happens. The loop that takes requests,
replies and publishes is written apart from the SQL, over the crate's `sync` module, so that
`shuttle` tests its orders as `docs/TESTING.md`, Schedule tests, describes.

**Operations.** A closed `enum`, matched without a wildcard arm wherever one is interpreted,
classified or generated:

| Operation | Meaning | Refused when |
| --- | --- | --- |
| `Put` of an account, a mailbox, a thread, a message or an identity | The entity now has this value; its row is created if absent | Its identifier was never assigned, was destroyed, or belongs to another account; it names an identifier that is not assigned at commit; or, for a mailbox, its parents would form a cycle |
| `Destroy` of each kind, by identifier | The entity and its identifier row are gone. Destroying what is already gone does nothing and records nothing: a server may report as destroyed what this machine never saw (RFC 8620 §5.2) | Something still names its identifier at commit |

- **An operation carries a whole domain value,** built by its caller through the domain's
  constructors. One invalid message therefore fails in the engine, alone, and never fails its
  batch.
- **A batch names each entity at most once,** enforced by its constructor. Each operation is
  then compared with the state before the batch, so what the writer records is the net
  difference and not a history.
- **Operations apply in order; what they name is checked at commit.** Those foreign keys are
  deferred, so a batch may put a message before it destroys the mailbox the message left.
- **No table cascades a delete.** A mailbox that a message or a child mailbox still names, a
  thread a message still names, an account anything still names, cannot be destroyed: the
  batch is refused. Every destroyed identifier therefore passes through code that records
  it. A server's mailbox change and message change that depend on each other go in one batch,
  which is why a batch may hold several cursors. Removing an account with all it holds is
  stage 18's.
- **The store prevents a cycle of parents,** as stage 6 relies on: at commit, the chain of
  parents of each mailbox the batch put is walked, and a batch that would close a cycle is
  refused. Mailboxes are hundreds; the walk is a recursive query over them.
- **No `INSERT OR REPLACE`,** which deletes rows no code named.
- **A batch holds at most 4,096 operations,** enforced by its constructor, so a transaction
  and its change set are bounded (P12). The loader uses 1,000 messages.
- **A refused batch changes nothing** and is answered with a typed reason, and with the index
  of the operation where it is known: a reference checked at commit names no operation.

**The cursor.** `zganda-domain` gains `Cursor`, one to 4,096 opaque octets, built and compared
like `ServerRef` and never interpreted, and `CursorKey`: an account, a `Service` and a scope
of one to 1,024 opaque octets, which the backend that issues the cursor chooses (a JMAP data
type, an IMAP mailbox, a DAV collection). A batch holds up to sixteen `(CursorKey, Cursor)`
pairs with distinct keys, written last in its transaction: a JMAP server has one state for
each data type, and a mailbox's destruction and its messages' moves must commit together
under both. The store has no other call that writes a cursor. A server
whose state does not fit the bound is a tolerance for the stage that meets one.

**The change set.** The writer records it as each operation runs:

- **Created:** a `Put` inserted the entity's row.
- **Updated:** a `Put` changed it. The update statement compares every column
  (`WHERE id = ? AND (a IS NOT ? OR …)`), and a message's mailboxes and keywords are compared
  as sets before they are rewritten, so a `Put` that changes nothing is not published. A pull
  that sends unchanged objects again is common, and each published identifier makes every
  view fetch its row.
- **Destroyed:** a `Destroy` deleted it.
- **A thread is updated when a message joins or leaves it,** since `Thread` holds no field
  that could differ, and a view of a conversation needs to know. Only a thread whose row
  exists is recorded.
- **The three sets are made disjoint at commit:** an entity created or destroyed by the
  batch is not also updated, whatever order its operations and its messages' came in.

**The commit number.** `store_meta` has one row. Every batch's transaction begins with
`BEGIN IMMEDIATE` and increments its `seq`; the commit's number is that value. A reader reads
`seq` inside its snapshot, so it knows exactly which commits its snapshot includes. Stage 8's
rule follows: subscribe, then open a snapshot and read `seq = S`, drop published change sets
up to `S`, apply the rest in order, reset on a gap. Nothing is persisted for a subscriber:
after a restart no view exists, and each opens from a query.

**Publication.** After `COMMIT` returns, and only then, the writer puts `Published::Changes {
from, to, changes }` into a mailbox of one slot that the subscriber empties, where `from` is one
more than the last number the subscriber took and `to` is this commit's. If the slot still holds
a value, the writer merges the commit into it with `ChangeSet::then`; when the merged change set
names more than 8,192 identifiers it becomes `Published::Reset { at }`. A subscriber waiting on
an empty slot is woken. So the writer never waits for a subscriber (§15), nothing is held back
until a later commit, and the slot is bounded: of §15's three answers to "full", this is
coalesce, then drop and reset. The slot is a lock and a condition inside the store, held for one
merge; nothing outside the crate sees it. `then` refusing a combination would mean an identifier
was reused: a bug, and a panic (P11). An empty change set is not published by itself: its number
is inside the next published range, so the ranges a subscriber receives are contiguous. This
stage has one subscriber; stage 8 fans out inside the store.

### 5.6 Durability

- **A batch is forced when any of its operations writes local-only data the user made:** in
  this stage, a `Put` or `Destroy` of an account. The closed `match` that classifies an
  operation is in the store, so a caller cannot choose and cannot forget. Stages 13 and 28
  add the outbox and drafts to the forced side.
- **Forced** means `synchronous = FULL` for that transaction: the log is flushed before the
  commit returns. Because the log is one sequential file, a forced commit also makes every
  earlier commit durable.
- **Unforced** means `synchronous = NORMAL`: the commit survives a crash of the program, and
  the log is flushed at the next checkpoint. After a power cut the last unforced commits may
  be gone, each whole, with its cursor: the mail is fetched again.
- **`assign` is unforced.** An identifier row lost with the batch that used it is assigned
  again.
- **The file is never corrupted** by a crash or a power cut under either level; that is
  SQLite's guarantee for WAL with synchronised checkpoints, which `fullfsync` strengthens to
  the platform's strongest flush.
- The level is changed between transactions on the one write connection. That a change of
  level between transactions is honoured is from reading; §18 builds it first.

### 5.7 The first schema

Every table is `STRICT`. The schema is one file, `schema.sql`, read with `include_str!`.

| Table | Holds | Kind |
| --- | --- | --- |
| `store_meta` | One row: the commit number, the collation's stamp, the schema text the file was created from | local-only |
| an identifier table per kind (§5.4) | The identifier, its account, its server reference | local-only |
| `account` | Name and services | local-only |
| `mailbox` | Parent, name, role, order, rights, subscription | server-held |
| `thread` | Its account | server-held |
| `message` | Account, thread, size, received time, attachments, preview, and the envelope | server-held |
| `message_mailbox` | (mailbox, received time, message), `WITHOUT ROWID`, and its reverse index | server-held |
| `keyword`, `message_keyword` | Each keyword's text once; (message, keyword), `WITHOUT ROWID` | server-held |
| `identity` | Account, name, address, reply-to, bcc, removal | server-held |
| `cursor` | (account, service, scope), value, `WITHOUT ROWID` | server-held |

- **Kinds.** A closed list in the store gives every table its kind, and a test reads the
  database's own list of tables and fails when one is missing from ours (D8). What the kind
  decides: a server-held table may be emptied and filled again from the server; a local-only
  table is never dropped, by a migration or by a rebuild. The first use of that rule beyond
  the test is stage 35's migrations.
- **The envelope.** What the list shows or sorts by is in columns: the subject, the sent
  time, the message identifier, each with its `Header` form (absent, unreadable, present) in
  a small code column. Each address list (`from`, `sender`, `reply_to`, `to`, `cc`, `bcc`) and
  each identifier list (`in_reply_to`, `references`) is one JSON text column, written and
  read back through private typed structs with `deny_unknown_fields`, since it is a format we
  write and read ourselves (`Data.md` rule 3). The decoder is total: any text gives a value
  or a typed fault.
- **`message_mailbox` carries the received time,** so that a mailbox's messages in the one
  order the domain defines today (`MessageSortKey::ReceivedAt`) are an index scan that touches
  no message row. The time is one fact in two places (P6), kept in step by the one statement
  group that writes a message; it is there so the recorded load time includes the index a
  list needs. Stage 8 owns the views and may reshape it, which D1 makes free.
- **Times** are stored as integers that hold the domain's value exactly; **open registries**
  (keywords, roles) as the raw text the domain keeps; **closed sets** as small integer codes
  written by an exhaustive `match` in each direction.
- **`CHECK` constraints** state what the store would otherwise only hope: an identifier is
  positive, a code is in its range, the single row of `store_meta` is single.
- **Rows become values through the domain's constructors,** in functions local to the store:
  the orphan rule forbids implementing `rusqlite`'s conversion traits for the domain's types,
  and the domain does not depend on `rusqlite`. A row that fails is `Unreadable { kind, id }`
  (D9). An identifier crosses as `i64`, converted with `try_from` in both directions.

### 5.8 Display order

- One collation, registered under one name on the writer and on every reader, comparing with
  `icu_collator` at the root locale and a fixed strength (D10). In this stage it orders
  mailbox names, in an index on (account, server order, name).
- **No unique index and no key uses it.** Equality of names is `MatchKey`'s (`Data.md`
  rule 17); a collation whose order moved could otherwise make a rebuild fail.
- **The stamp.** `store_meta` holds the collation's identity: a constant of the store, which
  a golden test ties to `icu_collator`'s compiled data (a list of strings in many scripts and
  their expected order; a new Unicode or CLDR version that reorders them fails the test until
  the constant is raised). When the stamp differs at open, the writer runs `REINDEX` for the
  collation and writes the stamp, in one transaction, before any reader opens.
- **The comparison never panics.** `rusqlite` turns a panic inside it into "less than", which
  would damage an index silently (read, `collation.rs`). The closure calls the collator's
  total comparison and nothing else.
- **Sorting a million messages by a text column** is not built here: the domain has no such
  sort key yet. The stage that adds one measures a collated index against a stored sort key
  and puts the choice to the developer.

### 5.9 Migrations

- **The loop.** A list of migrations, each a number and a script. The loop reads
  `user_version`, and for the pending ones: turns foreign keys off (they cannot be turned off
  inside a transaction, and a table rebuild with them on deletes child rows), begins an
  immediate transaction, runs the scripts, runs `PRAGMA foreign_key_check`, writes
  `user_version`, commits, turns foreign keys on and asserts they are on. Schema statements
  are transactional in SQLite, so a crash half way leaves the old version, which the next
  start migrates again.
- **Until stage 35 the list is empty,** the schema number stays 1, and `schema.sql` is the
  layout. A stage that changes the layout edits `schema.sql` and nothing else (D1).
- **An older layout cannot be opened by mistake.** Initialising a file stores the text of
  `schema.sql` in `store_meta`; opening compares it with the program's own text and refuses
  with `OtherLayout` when they differ. Nothing has to be remembered when the schema is
  edited: no number to raise, no snapshot to accept. A change of white space refuses old
  files too, which costs a deletion and nothing more while the data can be discarded. Stage
  35 freezes the text as the first released layout, removes the comparison and the column,
  and from then on a change is a numbered migration.
- **The mechanism is proven on a fixture.** A test-only list of two migrations, one adding a
  column and one rebuilding a table by SQLite's documented twelve steps, is run over a
  fixture database loaded from a `.sql` text file in the repository that holds rows of both
  kinds. The result is compared with a database created fresh at the target layout, by
  structure (`pragma_table_xinfo`, `pragma_index_xinfo`, `pragma_foreign_key_list`), then
  checked with `foreign_key_check` and `integrity_check`, and its rows are compared. The
  crash-image technique of §5.11 is applied to the migration too. That is the umbrella's "a
  fixture database migrates in CI"; fixtures of real released layouts begin at stage 35.

### 5.10 SQL, statements and errors

- **Only one module touches the connection.** A private type wraps `rusqlite::Connection`;
  its field is private, so no other module of the store can call `rusqlite` to run SQL. Its
  methods take a `Statement`, never text.
- **`Statement` is a closed `enum`** of every statement the store runs, and its SQL comes
  from a `const fn` over it. A `const fn` can neither format text nor read a value made at
  run time, so SQL built with `format!` does not compile, which is threat ST-05 held by the
  compiler and not by review. The schema number, which SQLite takes only as part of a
  `PRAGMA`'s text, is written through `rusqlite`'s `pragma_update` with an integer, in that
  one module.
- **Values are bound, always.** A name that cannot be bound (a sort direction) is chosen by a
  `match` over a closed `enum` that returns one of several statements. A list of identifiers
  is bound as one JSON array and read with `json_each`.
- **Every statement is prepared by a fast test** against a freshly created database, by
  iterating the `enum`: a misspelt column fails there.
- **The hot statements scan no table.** A fast test runs each read by identifier and by a
  list of identifiers, each lookup by server reference and the cursor's read on a seeded
  database and asserts,
  through `rusqlite`'s statement counters, zero full-scan steps, zero sorts and no automatic
  index. `EXPLAIN QUERY PLAN` text is not compared: SQLite says it is not stable.
- **Statements are cached** by `rusqlite`'s statement cache, sized to hold every `Statement`.
- **One error type, `StoreError`,** closed, as `Error_Handling.md` shapes it: the four
  refusals of §5.3; `BatchRefused { index, reason }` with an optional index and a closed reason
  (never assigned, another account's, names nothing assigned, still named, a cycle of
  parents); `Unreadable { kind, id }`; `Closed`; and `Database { class,
  code }`, where `class` is a closed set (busy, full, I/O, corrupt, not a database,
  permission, constraint, other) made from SQLite's result code and `code` is that number.
  No variant holds SQLite's message text, which can quote a schema name or a value.

### 5.11 Reading

- **A `Reader`** owns one connection opened read-only, with the collation registered and the
  per-connection settings applied. The store opens at most four; who owns them is stage 8's.
- **A snapshot** is a read transaction held for one call's work: it begins, reads `seq` at
  once (under WAL the snapshot is taken by the first read, not by `BEGIN`), and ends when
  the call returns. A reader never holds a transaction open between calls: a long reader
  stops SQLite reclaiming its log, which Delta Chat and Mailspring each found as a log of
  hundreds of megabytes.
- **What a snapshot answers in this stage:** its commit number; an entity by identifier, and up
  to 512 by a list of identifiers (the number a model asks for at once, §9 of the architecture),
  with one answer for each, so that an unreadable row fails alone (D9); the identifier of a
  server reference and the reverse; a cursor by key; and, for the tests' oracle, the identifiers
  of one kind in pages. Listing and counting for views are stage 8's.

### 5.12 The loader and the fixture

- **In `zganda-testkit`,** which alone may depend on `zganda-mailgen`. It reads the
  generator's records and writes through the store's public interface: `assign`, then one
  batch per 1,000 messages. So the time it records is what a first synchronisation of a real
  account costs, and the change-set recording is exercised at scale.
- **What it makes up,** since the generator gives none of it: one account with a mail
  service; a mailbox for each of the generator's six roles; a thread for each reply chain's
  root; stable server references made from each record's index; the received time, from the
  record's date; a preview; `Attachments::Present` when a part has a file name; one identity.
- **Only the store's calls are timed.** The loader generates a page of messages, then times
  `assign` and the batch, and adds the times up, so the generator's cost is outside the
  figure. `zganda-mailgen` is not changed, unless generating a million bodies makes the
  fixture recipe impractical; a records-only path added then returns exactly the records the
  full path does, a record's size included.
- **`just fixture-db <messages> <path>`** writes a database for later stages' benchmarks and
  for the window of stages 12 to 16.
- **The store's tests that use the testkit are integration tests,** since the testkit
  depends on the store, and a unit-test build would hold two copies of it
  (`docs/DEPENDENCIES.md`, pitfalls).

### 5.13 The gate's own additions

- **`sqlfluff`** (D5), pinned in `mise.toml` through the `pipx` backend, with the SQLite
  dialect: `just lint` checks the `.sql` files and `just fmt` rewrites them. Its row and its
  planted fault go in `docs/ANALYZER-CONFIG.md`.
- **`shellcheck`,** pinned in `mise.toml`, approved by the developer on 2026-12-18 at the
  close of stage 6: `actionlint` uses whichever `shellcheck` is on the path, so the gate
  differed between machines. With its row in `docs/ANALYZER-CONFIG.md` and a planted shell
  fault in a workflow shown to fail the gate. It is this stage's first task.
- **`deny.toml`:** `rusqlite` and `icu_collator` named for `zganda-store` alone;
  `zganda-store` gains `zganda-testkit` and `zganda-bench` among its wrappers, and
  `zganda-testkit` gains `zganda-store` and `zganda-bench`.

### 5.14 Documents

| Document | Change |
| --- | --- |
| `ARCHITECTURE.md` | §7 of this document |
| `docs/Storage_Access.md` | Rewritten in place: the features chosen, the migration loop, operations as data, constant SQL, durability by kind, the layout policy before the first release, short reader transactions |
| `docs/Error_Handling.md` | The `StoreError` of its example follows §5.10 |
| `docs/Data.md` | Rule 18 gains: the collation is the root locale's, stamped, and no key uses it |
| `docs/DEPENDENCIES.md` | `rusqlite`'s row at 0.44.0 with its features; `icu_collator`, `serde`, `serde_json` and `tempfile` with the store among their users; the migration crates and the pools under the table as rivals, with why not |
| `docs/TESTING.md` | The crash-image test, the change-set oracle, the migration fixture, the statement tests, the loader and `just fixture-db`; the verification log |
| `docs/ANALYZER-CONFIG.md` | `sqlfluff`, `shellcheck`, the new `deny.toml` edges, the store's `clippy.toml` entries, the verification log of the planted violations |
| `docs/THREAT-MODEL.md` | ST-02 and ST-05 marked met at stage 7, with how |
| `docs/PLATFORMS.md` | §13 of this document |
| `docs/STANDARDS.md` | The rows of §8 |
| `benchmarks/` | The records of §14 |

## 6. Survey, and what is adopted or written

Figures were read on 2026-12-18 from crates.io, PyPI and the projects' repositories; the
research files give each source.

### Adopted here

| Tool | Used for | Judged | Owed at first use |
| --- | --- | --- | --- |
| `sqlfluff` 4.6.1 (2026-12-17), MIT (D5) | Linting and formatting `.sql` files | 10,062 stars; 12 million downloads in the last month; its SQLite dialect reads `STRICT`, `WITHOUT ROWID`, upsert and `RETURNING`. The rival, `sqruff` 0.44.0 (one Rust binary, 1,436 stars, 98 thousand downloads), has two open faults in its SQLite dialect | A pin in `mise.toml`; a configuration file; recipes in `just lint` and `just fmt`; a row and a planted fault in `docs/ANALYZER-CONFIG.md`. If it cannot read the real schema without a rule switched off, the agent stops and reports (rule 2) |

### Decided in stage 1, first used here

| Library | Used for | Owed at first use |
| --- | --- | --- |
| `rusqlite` 0.44.0 (2026-12-10), MIT (D3) | The binding. 195 million downloads, 86 million recent; 7,049 dependent crates, `cargo`, Deno, Mozilla's `application-services` and Glean, the Matrix SDK and Delta Chat among them; 4,621 stars. New to the lock: `rusqlite`, `libsqlite3-sys`, `hashlink`, `fallible-iterator`, `fallible-streaming-iterator`, and at build time `pkg-config` and `vcpkg`. It holds `unsafe`, as a binding over C must; the store's own code holds none | The `deny.toml` edge naming the store alone, with another crate depending on it shown to fail; its row in `docs/DEPENDENCIES.md` rewritten |
| `icu_collator` 2.4.1 | §5.8 | Its `deny.toml` edge; the golden order test |
| `serde`, `serde_json` | The JSON columns of §5.7 | The store among their users; `serde_json`'s `Value` and `json!` banned in the store's `clippy.toml`, as `Data.md` rule 4 asks |
| `tempfile` | The store's tests | Nothing new |
| `shuttle` | The writer loop's schedule tests | The store's `sync` module, as the runtime has one |

**`rusqlite`'s features.** `bundled` compiles SQLite 3.55.0 into the program: macOS 26 ships
3.51.0, Fedora 44 3.51.2, Ubuntu 26.04 3.46.1, all in the range SQLite's page on the WAL-reset
fault names, and Windows ships none. `cache` is the statement cache, and what brings
`hashlink`. `collation` registers §5.8's; `limits` sets the length limit of §5.2; `extra_check`
makes a read passed to `execute` an error. Left off: `hooks`, `preupdate_hook` and `session`
(the change set is recorded by the writer; the last two need libclang), `backup`, `blob`,
`serialize`, `functions`, `vtab`, `trace`, `load_extension` and the conversion features. No
compile-time flag is added: what the bundled build lacks is set at run time (§5.2).

### Written here, and why no existing library serves

| What | Why |
| --- | --- |
| The migration loop (D4) | `rusqlite_migration` 2.9.0 (5.8 million downloads, 83 dependent crates, 119 stars) requires `rusqlite` `^0.43.0`, and two copies of `rusqlite` cannot link; over eight releases it followed `rusqlite` 2 to 30 days late, and `rusqlite` has released five times in seven weeks. `refinery` (14.5 million downloads, 1,723 stars) is capped at 0.43 too, followed 23 to 129 days late, keeps its version in a table and brings `regex`, `walkdir` and `time`. Either would hold `rusqlite`'s pin back at every release. The loop is about 45 lines, as Mozilla's `application-services` writes it |
| The writer thread and its channel | A thread, a bounded channel and a loop. `r2d2` brings `parking_lot`, which `Async_And_Concurrency.md` rules out, and pools a thing there is one of; `tokio-rusqlite`, `async-sqlite` and `deadpool-sqlite` are async and use unbounded channels |
| The change-set recording | It is this design's own (§4) |
| The typed rows | The one generator of typed bindings for SQLite and Rust, a `sqlc` plug-in, has 46 stars and maps to primitive types, not to validating constructors |

### Platforms not yet in the gate

`rusqlite`'s own README names `bundled` as the route on Windows. `icu_collator`, `hashlink`
and the two iterator crates are pure Rust. `sqlfluff` is Python and a tool of
the gate alone, run on the host and in CI and never shipped; its documentation lists Windows
among its platforms (not read here). Nothing here was built on Windows;
`docs/DEPENDENCIES.md` records "not read" or what was read for each. Linux on amd64 builds
them as the arm64 machines do.

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Approved by the developer (D7, rule 4; the rows not marked with this SPEC on 2026-12-18), and
made in place by the PLAN.

| Where | Change |
| --- | --- |
| §8, "There is one writer" (approved) | "The engine holds the only write handle, and the type cannot be copied" becomes: one writer thread owns the only write connection, whose type cannot be copied; the engine and the router send it batches of typed operations through bounded channels |
| §8, new point (approved) | Every commit has a number, published with its change set and readable inside a reader's snapshot, so a view knows which commits its snapshot includes |
| §8, new point (approved) | A commit that writes local-only data the user made is forced to the disk by the strongest flush the platform has; a commit of server-held data is not, and a power cut may undo the last of those, each whole. The policy is the same on every platform |
| §8, "Every write is a transaction…" | Gains: a write is a batch of operations from a closed set, and a change set names exactly the entities whose value differs |
| §8, "Readers are many…" | Gains: a reader holds a read transaction for one call's work and never between calls |
| §8, "The schema changes by numbered, forward-only migrations" | Gains: a file that is not the program's own is refused too; and until the first release an older layout is refused and not migrated |
| §8, "Two classes of data are kept apart" | Gains: by a closed list that gives every table its class, in the one file; identifier tables are local-only, so an entity fetched again keeps its identifier |
| §7, "One type per identifier kind" | Gains: the store assigns an identifier when a server reference is first seen or a local object is first made, and deletes it with its entity |
| §17, "The store survives a crash" | The evidence gains what the enumeration is: an image of the files after every statement of every kind of operation, each reopened |

In the umbrella: nothing. Rule 13 already says a database may be discarded before the
pre-release, and §6.7 is met as written.

**If a trial build of §18 contradicts this design** (a level of `synchronous` that cannot
change between transactions, a read-only connection that cannot read beside the writer, an
image that does not reopen), the finding goes to the developer before anything is built on
it.

## 8. Standards

Cited from `references/ref-standards/`.

| Standard | How it is met here |
| --- | --- |
| RFC 8620 §1.2, §5.1, §5.2 | A server's `Id` fits `ServerRef`; a `state` string, which has no stated bound, is a `Cursor` of at most 4,096 octets, one per account and data type |
| RFC 7162 (`HIGHESTMODSEQ`) and RFC 9051 (`UIDVALIDITY`, `UIDNEXT`) | Fit a `Cursor` scoped to one mailbox; the IMAP stage chooses the octets |
| RFC 6578 §3.2 | A `DAV:sync-token` fits a `Cursor` scoped to one collection |
| RFC 8621 §4.1 | The stored columns of a message are the properties stage 5's `Message` holds; nothing is added or interpreted here |
| Unicode Technical Standard #10, at the version `icu_collator` implements, with CLDR's root collation | §5.8: the root order, stamped, with a golden test |

The store reads no wire format and writes none. SQLite's file format is the library's, not a
standard we implement.

## 9. Interface

None. The stage adds no window, page, control or string, and the window of stage 6 is
unchanged. It gives no accessibility or language evidence, having nothing to show; the
collation of §5.8 is its one decision that bears on languages (rule 21), and it assumes no
script and no direction.

## 10. Threats

The six questions of `docs/THREAT-MODEL.md` §10:

- **Connect, Secret, Show.** Nothing new. The store reaches no network, and no credential is
  written to the database (ST-01 is stage 18's to show).
- **File.** ST-02 is met here for the database, its log files and their directory (§5.2):
  owner-only from creation, shown by a test of each mode on macOS and Linux and by a planted
  loose mode.
- **Parse.** ST-05 is met here, by the compiler (§5.10), with SQL built by `format!` planted
  and seen not to compile. The stored JSON columns are the store's one decoder: it is total,
  it has a fuzz target, and its saved inputs replay in the fast group.
- **Log.** The store logs nothing. Its errors hold kinds, identifiers, counts and SQLite's
  result codes only, never SQLite's message text or a value; rows and envelopes are the
  domain's types, whose `Debug` prints no private content.

A database file changed by someone else needs write access to the user's own directory, which
the threat model places outside what the program defends. The hardening of §5.2 (defensive
mode, an untrusted schema, a length limit, typed faults for unreadable rows) is there for a
damaged file, and no new row is proposed.

Fixtures, snapshots and benchmark records hold synthetic mail only (rule 10).

## 11. Rule conflicts foreseen, for the developer

None is certain. In each the agent stops and reports (rule 2):

| Where | What may happen | What would be asked |
| --- | --- | --- |
| `sqlfluff` on `schema.sql` | It may not read `STRICT`, a collation name or a deferred foreign key without a rule switched off | Reshaping the SQL first; then the developer chooses between a named exclusion in its configuration and `sqruff` |
| The lint table on `rusqlite` calls | `unused_results`, `as_conversions` and the arithmetic lints shape the row code; the research expects each to be met by reshaping | Nothing, unless a build shows one cannot be |
| The store's `clippy.toml` | A banned leak function may be named by a dependency's macro expanded in the store | Reshaping; a grant only if that fails |

## 12. Register

None. `docs/REGISTER.md` holds the toolkit's accepted gaps and the shim's files; the stage
touches neither Qt, KDE, CXX-Qt nor the shim, and no pin of theirs moves.

## 13. Platforms

| What differs | macOS | Linux | Windows, not yet in the gate |
| --- | --- | --- | --- |
| What a forced commit does | `F_FULLFSYNC`, through SQLite's `fullfsync` | `fsync` | `FlushFileBuffers`. Chosen inside SQLite's own platform layer by one setting; no code of ours differs |
| Owner-only files | Modes 0700 and 0600 at creation | The same | An access-control list on the directory, which needs calls the store may not make (`unsafe`); on paper, for stage 62 to place behind a port |
| Where the database may live | A local file system | A local file system | The same. A WAL database on a network file system is not supported anywhere |
| Building SQLite | The C compiler CXX-Qt already needs | The same | MSVC, as Qt's binaries expect |

The measurements of §14 name the file system each was taken on, since a flush costs what the
file system and the drive make it cost.

## 14. Evidence that closes the stage

| Closes when (§6.7 of the umbrella) | Shown by |
| --- | --- |
| Tests that stop the writer at every step of a transaction reopen to a committed state | The crash-image test below, in the fast group for every kind of operation and in the slow group for generated batches |
| A fixture database migrates in CI | §5.9's fixture test, in the fast group |
| A million-message fixture loads within a recorded time | The loader's measurement below, committed under `benchmarks/` |

**The crash-image test.** In test builds the writer calls a hook after every statement it
executes, with the statement's name; the hook copies the database and its `-wal` file. Each
copy is opened by the ordinary `Store::open` and read in full. A copy taken before `COMMIT`
returned must equal the state before the batch; one taken after, the state after; nothing
else is accepted. The list of steps is the writer's own, since every statement passes through
the one module of §5.10, so a statement added to any operation is a step without anyone
listing it. The kinds of operation come from the closed `enum`, through a sample builder that
matches it without a wildcard. The test runs with a small page cache so that uncommitted
pages reach the log file mid-transaction. It models a killed process. That a power cut in the
middle of a write is survived is SQLite's own guarantee, tested by SQLite, and is not shown
again here.

**The rows of §17 of the architecture this stage owns,** each shown to fail on the branch's
last commit (rule 5). Rule 7's stall detector has nothing to watch here: the stage adds no
read to the GUI thread, and the detector meets the store when stage 10 joins the views to
the models.

| Row | Planted violation |
| --- | --- |
| The store survives a crash | The cursor written in a second transaction after the batch's: an image between the two equals neither state, and the test fails |
| Every past schema opens (the mechanism) | A migration that drops a column the fresh schema has: the comparison with the fresh database fails |

**Other gates, each with its plant:**

| Gate | Planted violation |
| --- | --- |
| The change set is exact | An operation that changes a row and records nothing; and an update that records an unchanged row: the oracle fails on each |
| Every table has a kind | A table added to `schema.sql` and not to the list |
| An older layout is refused | A file initialised from a `schema.sql` with one column more: opening it gives `OtherLayout`, and the file's bytes are unchanged |
| A cycle of parents is refused | The walk at commit left out: the property below fails |
| SQL is constant | A statement built with `format!` in a second module: it does not compile |
| Only the store names `rusqlite` | `zganda-engine` depending on it: `cargo deny` fails |
| Files are owner-only | The database created with mode 0644: the mode test fails |
| Hot statements scan nothing | A lookup by server reference with its index removed |
| `sqlfluff`, `shellcheck` | A badly formed statement in `schema.sql`; an unquoted variable in a workflow's script |

**Properties,** at 256 cases in the fast group and 10,000 in the slow, over generated
batches against a temporary database:

- the published change set of every batch equals the difference between every entity read
  before it and after it, each rebuilt through its constructor, a thread's value being the
  thread together with the set of its messages (the oracle shares nothing with the writer but
  the readers);
- applying the published change sets in order with `ChangeSet::then` never fails, every
  batch's commit number is one more than the last, and the published ranges are contiguous;
- a refused batch leaves every entity, every cursor and the commit number as they were;
- after any sequence of batches no mailbox is its own ancestor, every identifier an entity
  names is assigned, and an entity and what it names are of one account;
- a cursor read back is the last one written for its key, by a batch that committed;
- `assign` returns the same identifier for the same reference, and no identifier is ever
  returned for two entities, across any sequence of assignments, puts and destroys;
- a subscriber, however slow, receives contiguous ranges whose combination equals the
  combination of what was committed, or a reset; the last commit reaches it with no further
  write; and the writer never waits for it (also under `shuttle`);
- every stored JSON column decodes to the value that was encoded.

**Measurements,** each with the machine, the file system, the SQLite version and the build
profile:

| What | How | Where |
| --- | --- | --- |
| The load of a million messages: wall time, messages a second, the file's and the log's size | The loader through the ordinary writer, three runs | The host, on mains power, as `docs/TESTING.md` asks of a wall time; and the Linux amd64 desktop, for the record of a second file system |
| The cost of one forced and one unforced commit | A benchmark committing a one-message batch at each level | The same two machines |
| The read path on the million-message database (rule 7): 512 rows by a list of identifiers, one row by identifier and one lookup by server reference, each with the file just opened and again warm | A benchmark over the file `just fixture-db` wrote | The same two machines |
| Applying a batch of 1,000 messages, and reading 512 rows by identifier, on a database of 10,000 messages | Instruction counts by `gungraun` | `zganda-linux` |
| The same load with the indexes created afterwards, and with every commit forced | One run each, for information: how far a bulk path would go, and what D6 saves | The host |

**Budgets.** The instruction counts of the two `gungraun` benchmarks are set as limits about
ten per cent above the first measurement, as stage 6's were. The load's wall time is recorded,
not enforced. One line is fixed in advance: if a million messages take more than 60 s on the
host, the stage stops and the finding goes to the developer before anything is tuned.
`cache_size` and `journal_size_limit` are set from these measurements and recorded with their
reason.

**Also shown:** `just ci` on the host; the slow group; `just fuzz all 60` on Linux, with the
new target; `just live`; `just snapshots`; `just mutation main`, with `zganda-store` in it
and each missed mutant read. Rule 16 asks nothing: there is no interface.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Every property at 10,000 cases | The same at 256 |
| The crash-image test over generated batches | The same over one sample of every kind of operation |
| The fuzz target for the stored JSON decoder, on Linux | Its seeds, corpus and past crashes replayed |
| The million-message load | Nothing: it is a measurement taken at the stage's end, not a test. A load of 10,000 messages through the same loader is in the fast group |

## 16. Test servers

None. The stage reaches no server; its data is synthetic.

## 17. What the stage needs from the developer

- Approval of this SPEC, with the changes to the architecture of §7: given on 2026-12-18.
- `rusqlite` 0.44.0 (D3) and `sqlfluff` (D5) are approved; `shellcheck`'s pin was approved on
  2026-12-18. No other dependency is proposed.
- One run of the load and the commit-cost measurements on the Linux amd64 desktop, by the
  session there.
- A decision under §11, only if one of its rows comes true, and under §14's 60 s line, only
  if it is crossed.

## 18. Left to the PLAN

- The order of tasks. `shellcheck`'s pin is first. Then the trial builds, since each can
  change this design: `rusqlite` 0.44.0 under the lint table with the collation, the limits
  and the connection settings of §5.2 set through its safe interface; a read-only connection
  reading beside the writer in one process; `synchronous` changed between transactions and
  read back; an image of the files reopening to the earlier state on macOS and Linux; the
  statement counters of §5.10 on a query that scans and one that does not; and `sqlfluff` on
  a first `schema.sql`.
- The names of modules, types, tables, columns and statements, and whether the identifier
  tables are one per kind or one with a kind column.
- The integer form of each stored time and code, and the `CHECK` each column carries.
- The first value of every bound that §5 gives as a number, each with the sentence that
  gives its reason, and the capacity of each channel.
- The Cargo feature or `cfg` that carries the crash hook, so that no released build holds it.
- The form of the fixture `.sql` file.
- The shape of the foreign keys that hold an entity and what it names to one account.
- The form of the benchmark records, within `docs/TESTING.md`'s rules for them, and how the
  Linux amd64 results reach the branch.
- The generators of batches in `zganda-testkit`, built from stage 5's generators of domain
  values.
