# Stage 7 research: the writer and the readers, change sets, crash tests, a million rows

Researched 2026-12-18. Each claim is marked **verified** (with the source read today) or
**recalled** (memory, not checked). Scratch notes and downloads are in
`/tmp/zganda-stage07-writer`.

## 1. What I would propose

**The writer is a dedicated thread that owns the one write `rusqlite::Connection`, fed by a
bounded `std::sync::mpsc::sync_channel` of command values: a closed `enum` of typed write
operations, each carrying its reply channel.** Closures cannot be the message: a closure that
receives a `&Transaction` would put `rusqlite` in the caller's crate, which §8 forbids. The type
that cannot be copied is the `Writer` the thread owns; the engine and the core hold clonable,
bounded senders to it. The engine already calls the store from `spawn_blocking`, so a blocking
send and a blocking wait for the reply sit where the docs put them. No pool crate: readers are a
small fixed number of `Reader` values, each owning one read-only connection and owned by one
long-lived thread (stage 8's view threads), which is what §15's table describes.

**The change set is recorded by the writer's own typed operations as they run (option a).** Each
operation knows which entity it touched; an `UPDATE` carries `WHERE id = ? AND (col IS NOT ? OR
...)`, and only a statement that reports one changed row adds the identifier to `updated`, so an
update that changed nothing is never published. It needs no hook, no `unsafe`, no non-default
build of SQLite. It is made checkable by a property test whose oracle reads every entity before
and after each commit, rebuilds them through the domain's constructors and diffs them: the diff
is the true change set, and must equal the recorded one. SQLite's hooks are not the oracle: the
update hook is blind to `WITHOUT ROWID` tables, `REPLACE` deletes and the truncate optimisation,
and the pre-update hook and the session extension need `bindgen` and `libclang` at build time.

**Every write transaction starts by incrementing a commit counter row and ends with `COMMIT`;
only after `commit()` returns does the writer publish `(seq, ChangeSet)`.** A reader opens its
snapshot with `BEGIN; SELECT seq FROM store_meta;`, so a live view knows exactly which commit
its snapshot includes, ignores published change sets at or below it, and resets on a gap. No
persisted change log is needed: after a crash no view exists, and every view starts from a
query. Publication goes to one bounded subscriber slot that coalesces with `ChangeSet::then` when
full and turns into a reset above a size limit, so the writer never waits for a reader.

**The sync cursor is a field of the batch, written last in the batch's transaction,** in a table
keyed by account, service and scope (a JMAP data type, an IMAP mailbox, a DAV collection), as an
opaque bounded `BLOB`. There is no store call that writes a cursor alone, so the planted
violation has to be written on purpose.

**The crash test takes a crash image after every statement the writer executes,** by copying the
database and its `-wal` (and `-journal`, if any) from the writer thread between statements, then
opens each copy with the store's ordinary open and asserts that it equals the state before the
operation or the state after it, never anything else. The list of steps is not written by hand:
every statement goes through one private `execute` path, which counts and labels the steps, so a
statement added to any transaction is a step automatically. The transaction kinds come from the
closed operation `enum`, whose sample builder in the test matches it without a wildcard. The
planted violation: commit the cursor in a second transaction; the image between the two commits
matches neither state and the test fails.

**The loader goes through the ordinary writer, in batches of 1,000 messages per transaction,**
so the recorded time is what a first synchronisation costs and every change set stays bounded.
It lives where `deny.toml` lets it see `zganda-mailgen` (today only `zganda-testkit`), and it must
make up what the generator does not give: an account, six mailboxes, threads from the reply
chains, server references, previews and received times.

**Files are created by the store before SQLite opens them:** the directory with
`DirBuilder::mode(0o700)`, the database with `OpenOptions::create_new(true).mode(0o600)`; SQLite
then gives `-wal`, `-shm` and `-journal` exactly the database's mode. Windows needs an explicit
security descriptor, which needs `unsafe` Win32 calls the store may not make.

## 2. The field

### 2.1 Crates

Figures read today from the crates.io API and the GitHub API (**verified**, 2026-12-18).

| Crate | Version, date | Licence | Downloads (all, 90 days) | Rev. deps | Stars, last push | Deps (normal) | `unsafe` | Windows | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `rusqlite` | **0.44.0**, 2026-12-10 | MIT | 195.2 M, 86.4 M | 7,049 | 4,621, 2026-12-18 | bitflags, fallible-iterator, fallible-streaming-iterator, libsqlite3-sys, smallvec (+ optional) | yes (FFI) | `bundled-windows` feature | Decided. Note 0.44.0 supersedes the 0.43.0 judged; it bundles SQLite 3.55.0 |
| `r2d2` | 0.8.10, 2022-06-21 | MIT/Apache-2.0 | 46.5 M, 10.3 M | 469 | 1,660, 2026-10-26 | log, **parking_lot**, scheduled-thread-pool | none in `lib.rs` | generic | Reject: a request-style pool for long-lived owner threads, and it brings `parking_lot`, which `docs/Async_And_Concurrency.md` lists as not used |
| `r2d2_sqlite` | 0.38.0, 2026-11-30 | MIT | 9.9 M, 2.6 M | 170 | 137, 2026-11-30 | r2d2, rusqlite, uuid | not checked | generic | Reject with `r2d2` |
| `deadpool-sqlite` | 0.15.0, 2026-12-02 | MIT OR Apache-2.0 | 0.9 M, 0.17 M | 24 | 1,341 (deadpool), 2026-12-18 | deadpool, deadpool-sync, rusqlite | not checked | generic | Reject: async. Inside, a pool of connections each behind `Arc<Mutex<Option<T>>>`, used through a runtime's `spawn_blocking` (`deadpool-sync/src/lib.rs`) |
| `tokio-rusqlite` | 0.11.0, 2026-12-17 | MIT | 3.2 M, 1.1 M | 66 | 133, 2026-12-17 | crossbeam-channel, rusqlite, tokio | not checked | generic | Reject: async. Inside, one thread per connection fed by an **unbounded** crossbeam channel of closures (`src/lib.rs` lines 376-377) |
| `async-sqlite` | 0.8.0, 2026-12-05 | MIT | 0.47 M, 0.10 M | 9 | 23, 2026-12-14 | crossbeam-channel, futures-channel, futures-util, rusqlite | not checked | generic | Reject: async. A `Client` is "a single background sqlite3 connection", a pool is several (README) |
| `fail` (TiKV) | 0.5.1, 2022-10-08 | Apache-2.0 | 27.4 M, 5.9 M | 83 | 378, 2026-11-17 | log, once_cell, rand | none found | generic | Reject: fail points named by strings in a process-global registry (`src/lib.rs` line 527, `cfg(name: S, ...)` line 672); the set is not closed and not checked by the compiler |
| `fail-parallel` | 0.6.0, 2026-07-10 | Apache-2.0 | 3.8 M, 2.2 M | 3 | 4, 2026-07-10 | log, once_cell, rand, **tokio** | not checked | generic | Reject: as `fail`, and it brings Tokio into the store |
| `failpoints` | 0.2.0, 2022-01-17 | Apache-2.0 OR MIT | 4,324, 291 | 0 | 5, archived | – | – | – | Reject: archived |
| `sqlite-vfs` | 0.2.0, 2022-07-08 | MIT OR Apache-2.0 | 0.21 M, 0.14 M | 2 | 103, 2026-04-14 | log, time | yes, "hasn't been peer-reviewed" | tests Unix only | Reject: "a prototype", "WAL is not supported" (README) |
| `sqlite-plugin` | 0.11.0, 2026-07-21 | MIT OR Apache-2.0 | 68 k, 40 k | 11 | 26, 2026-07-27 | not checked | yes (a VFS is FFI) | not checked | Reject: a fault-injecting VFS needs `unsafe` in the test code and buys power-loss simulation the application cannot act on |

### 2.2 Techniques and SQLite features

| Need | Candidate | Source | Verdict |
| --- | --- | --- | --- |
| One writer | Dedicated thread, channel of command values | Zed's `sqlez` (closures), Akonadi, `tokio-rusqlite` inside | **Recommend**, with a closed `enum` and a bounded channel |
| | `Mutex<Connection>` | application-services `SharedPlacesDb` | Reject: the connection moves between the threads that lock it, against "one thread owns the write connection" |
| | Move-only writer handle passed to whoever writes | – | Reject: the engine and the core both write (§10, §15); a handle moved between blocking-pool threads is not owned by one thread |
| | Pool that hands out at most one writer | Delta Chat `src/sql/pool.rs` | Reject for us: built on Tokio's mutex and semaphore |
| Readers | Fixed set of `Reader` values, one per owner thread | §15 | **Recommend** |
| Change set | (a) Typed operations record | Thunderbird Panorama listeners, Delta Chat events | **Recommend** |
| | (b) `update_hook` + `commit_hook` (`hooks` feature) | sqlite.org | Optional cross-check only; blind spots below |
| | (c) `preupdate_hook` feature | sqlite.org; rusqlite | Reject: needs `SQLITE_ENABLE_PREUPDATE_HOOK` and `buildtime_bindgen` |
| | (d) Session extension (`session` feature) | sqlite.org | Reject: same build cost; a good oracle in principle |
| | (e) Triggers into a change-log table | – | Reject: doubles row writes during a load, SQL logic in the schema |
| | Oracle: read every entity before and after, diff | – | **Recommend** for property tests |
| Commit order | Counter row bumped in every write transaction | Sink's revisions (by analogy) | **Recommend** |
| | `PRAGMA data_version` | sqlite.org | Reject: says that something changed, not which commit; per connection only |
| | `sqlite3_snapshot_*` | sqlite.org | Reject: needs `SQLITE_ENABLE_SNAPSHOT`, which rusqlite's bundled build does not set, and FFI |
| Crash test | (d) Crash image after every statement | SQLite's TH3 does the same at the VFS level | **Recommend** |
| | (a) Named fail points | `fail`, enum of steps | The enum is kept, generated by the execute path rather than written |
| | (b) Abort the process at a step, reopen in the parent | `crates/test-abort` pattern | Optional: one slow test to show images agree with a real process death |
| | (c) Fault-injecting VFS | SQLite's own, `sqlite-vfs` | Reject: `unsafe`, tests SQLite rather than us |
| | (e) Drop the connection without commit | – | Weaker than (d): exercises rollback on close, not recovery |
| File modes | Create file and directory first with modes | `std::os::unix::fs` | **Recommend** |
| | `SQLITE_DEFAULT_FILE_PERMISSIONS=0600` via `LIBSQLITE3_FLAGS` | libsqlite3-sys `build.rs` | Possible belt-and-braces; a build environment variable is easy to lose |

## 3. Reasoning per decision

### 3.1 One writer, many readers

**What the documents already imply.** `docs/Storage_Access.md` rule 2: "One thread owns the write
connection; readers have their own connections." Rule 4: "The engine calls the store from the
blocking pool ... A call that has started finishes; when its caller was cancelled, only the reply
is dropped." `docs/Async_And_Concurrency.md` rule 10: "Between two synchronous threads, `std`'s
`sync_channel`", rule 11: "The engine calls the synchronous store through `spawn_blocking`."
`ARCHITECTURE.md` §15 lists "Store writer | The write connection | Disk" as a thread, and the core
"may wait for ... the writer accepting a command"; "Async wrappers around `rusqlite`: the writer
thread already is one" (Storage_Access, Not used). All **verified** by reading the files. Together
they describe a dedicated writer thread, not a lock and not a handle moved between threads.

**Who holds the write handle.** §8 says "The engine holds the only write handle, and the type
cannot be copied"; §10 and §15 say the core's command is accepted by the writer in a local
transaction. Both write. The shape that satisfies both is: the non-copyable `Writer` (it owns the
`Connection`) lives on the writer thread; the engine and the core hold a `WriteSender` each, a
bounded `SyncSender<Request>`. This is a reading of the architecture the developer should confirm
(section 4).

**Commands, not closures.** Zed's `sqlez` sends `Box<dyn FnOnce()>` to a per-file writer thread
over an unbounded `std::sync::mpsc::channel` (`crates/sqlez/src/thread_safe_connection.rs`,
`background_thread_queue`, **verified**); `tokio-rusqlite` does the same over an unbounded
crossbeam channel (**verified**). Both let the caller write any SQL. Here a closure would have to
take a `&rusqlite::Transaction`, so `rusqlite` would appear in the engine, against §8 and
`deny.toml`'s rule that only the store depends on it. A closed `enum` of operations is also what
P15 asks for and what the crash test needs (3.5).

```rust
/// What the writer can be asked to do. Each request carries where its answer goes.
pub enum Request {
    Apply { batch: Batch, reply: SyncSender<Result<CommitSeq, StoreFault>> },
    // AcceptCommand { .. } arrives with the outbox; CreateAccount, RemoveAccount, ...
}

/// The writer's side: owns the one write connection, lives on one thread, cannot be copied.
pub struct Writer { connection: rusqlite::Connection, seq: CommitSeq, publish: Publisher }
```

The request channel is bounded (P12) and its "full" behaviour is "wait": the waiter is a
blocking-pool thread or the core thread, and the wait is bounded by the disk, as §15 allows. The
reply is a `sync_channel(1)`. A cancelled engine task drops only its receiver; the writer still
commits, which is rule 4.

**Readers.** §15: "Store readers | Read connections and live views". Readers are long-lived
owners, not requests, so a pool adds nothing. `Store::open` returns the `Writer` thread's sender
and lets the owner open at most N `Reader`s (N fixed, small, say 2 to 4), each a connection opened
read-only with `PRAGMA query_only = 1`. In WAL mode a read transaction sees one snapshot (sqlite.org
`isolation.html`, **verified**: "When a read transaction starts, that reader continues to see an
unchanging snapshot").

**What others do.**

- **Delta Chat** (`chatmail/core`, `src/sql/pool.rs`, **verified**): a stack of 3 connections
  (`N_DB_CONNECTIONS = 3`, `src/sql.rs` line 179); "Pool returns at most one write connection
  (with `PRAGMA query_only=0`)", guarded by a Tokio mutex, readers `query_only=1`; WAL,
  `synchronous=NORMAL` ("NORMAL is sufficient for WAL mode"), `busy_timeout(ZERO)` except on iOS;
  work runs in `tokio::task::block_in_place`. Notification: the code that wrote emits typed events
  (`EventType::MsgsChanged` in `src/events/payload.rs`), that is option (a).
- **mozilla application-services** (`components/places/src/db/db.rs`, **verified**):
  `SharedPlacesDb { db: Mutex<PlacesDb> }` ("PlacesDB that's behind a Mutex so it can be shared
  between threads"), connection types `ReadWrite` and `ReadOnly`, a `coop_tx_lock`, interrupt
  handles; `sql-support`'s `open_database` runs migrations on the first writable connection and
  refuses read-only ones while an upgrade is pending. No change notification in the store
  (recalled).
- **Zed** (`crates/sqlez`, **verified**): one writer thread per database file fed by closures;
  readers are thread-local connections (`ThreadLocal<Connection>`); `unsafe impl Send/Sync`.
- **Thunderbird Panorama** (`mailnews/db/panorama/src/DatabaseCore.cpp`, **verified**): one
  connection on the main thread, `journal_mode=WAL`, `foreign_keys=ON`, `cache_size=-200000`,
  `PRAGMA optimize` at shutdown; the docs page says it "is not live" (source-docs.thunderbird.net).
  `MessageDatabase.cpp` calls `listener->OnMessageAdded` / `OnMessageRemoved` from the write
  methods: option (a).

**Strongest alternative:** a `Mutex<Writer>` inside the store, called from whatever
blocking-pool thread holds it. Simpler (no thread to own and stop), but the connection is used by
many threads over time, the core and the engine contend on a lock instead of a queue that states
its full behaviour, and §15's shutdown step "the writer commits and closes" has no thread to do
it.

### 3.2 Making the change set

`ChangeSet` (`crates/domain/src/change.rs`, **verified**) holds per kind `created`, `updated`,
`destroyed` as disjoint `BTreeSet<Id<K>>`, and `then` combines: created+updated is created,
created+destroyed is nothing, reuse is refused. Its five kinds are Account, Mailbox, Message,
Thread, Identity.

| | What it sees | What it misses | Cost per row in a bulk load | Build, `unsafe` | No-op update |
| --- | --- | --- | --- | --- | --- |
| (a) Typed operations record | Whatever the code says it touched | Whatever the code forgets: the risk is a bug in our code | One `BTreeSet` insert per touched entity | none | Excluded by `WHERE ... IS NOT` and the changed-row count |
| (b) `update_hook` | Every row insert, update, delete in a rowid table, with table name and rowid (sqlite.org `c3ref/update_hook.html`, **verified**) | `WITHOUT ROWID` tables; rows deleted by `REPLACE`; the truncate optimisation; `sqlite_sequence` (**verified**, same page and `lang_conflict.html`) | One callback, a table-name compare, a push, per row; the rusqlite closure must be `Send + 'static`, so the buffer is an `Arc<Mutex<..>>` (**verified**, `src/hooks/mod.rs`) | `hooks` feature, default SQLite build, safe API | Reported as an update (recalled) |
| (c) Pre-update hook | Real tables incl. `WITHOUT ROWID` (key arguments undefined there, values readable), old and new values, trigger depth (`c3ref/preupdate_blobwrite.html`, **verified**) | Virtual and system tables | One callback and value reads per row | `SQLITE_ENABLE_PREUPDATE_HOOK`; rusqlite's `preupdate_hook` feature turns on `libsqlite3-sys/buildtime_bindgen` (**verified**, `libsqlite3-sys/Cargo.toml`), so `bindgen` and `libclang` on every build machine | Detectable by comparing old and new |
| (d) Session extension | Tables with a declared primary key, rowid or not; coalesces within a session (`sessionintro.html`, **verified**) | Rows with NULL in the primary key; virtual tables | The primary key of every inserted row and the old values of every updated row held in memory until extraction, then a read of each row | `SQLITE_ENABLE_SESSION` + pre-update hook: same `bindgen` cost | **Omitted**: "If the row does exist but none of the non-PRIMARY KEY fields have been modified, no change is added" (**verified**) |
| (e) Triggers into a log table | Every change incl. those of foreign-key actions (recalled) | `REPLACE` deletes unless `recursive_triggers` (**verified**, `lang_conflict.html`) | One extra insert per changed row, then a read and delete of the log per commit; a table with triggers loses the truncate optimisation (**verified**, `lang_delete.html`) | none | Fires unless the trigger has a `WHEN` comparing old and new |

**Cascading deletes.** A foreign-key `ON DELETE CASCADE` deletes child rows the code never named.
Under (a) the code must name them; the simplest rule is that the store declares no cascade on an
entity table and deletes children explicitly, so every destroyed identifier passes through code
that records it. (Cascades on non-entity rows, such as a cursor row of a removed account, carry no
identifier and are harmless.)

**`REPLACE`.** The store should never write `INSERT OR REPLACE`: it deletes the conflicting row
without the update hook and without delete triggers, and recreates it (**verified**). Use the
server-reference map to decide insert or update in code, or `INSERT ... ON CONFLICT DO UPDATE`.

**No-op updates.** A pull that re-sends unchanged objects is common (an IMAP resync, a JMAP
`/changes` with `updated` ids whose properties did not change). Publishing them makes every view
refetch rows for nothing. Write each update as

```sql
UPDATE message SET size = ?2, preview = ?3, ...
 WHERE id = ?1 AND (size IS NOT ?2 OR preview IS NOT ?3 OR ...);
```

and add the identifier to `updated` only when `execute` returns 1 (rusqlite's `execute` returns
the number of changed rows: recalled). Membership and keyword rows are compared as sets before
they are rewritten.

**Which makes a wrong change set least likely, and which makes it checkable.** None of (b) to (e)
removes the risk: each sees rows, and the mapping from rows to "an entity of kind K changed" (a
keyword row changed, so the message is updated; a membership row was inserted, so the message is
updated; the last message of a thread left, so the thread is destroyed) is code we write anyway.
(a) puts that mapping in the operation that knows the meaning. What makes it checkable is an
oracle that shares nothing with the writer:

```rust
// In a property test: random operations against a temporary database.
let before = snapshot(&reader);          // every entity, rebuilt through its constructor
let published = writer.apply(op)?;       // the change set the writer recorded
let after = snapshot(&reader);
prop_assert_eq!(published.changes, diff(&before, &after));
```

The diff defines "updated" as "its domain value differs", which is what live views need, catches
forgotten cascades and spurious updates alike, and needs no SQLite feature. Its cost grows with
the database, which in a property test is small. (b) can be added as a second, cheap check if the
entity tables are rowid tables whose `INTEGER PRIMARY KEY` is the local identifier: every hook
event on an entity table must be in the recorded set. It adds the `hooks` feature and nothing
else; I would not add it unless the diff oracle proves too slow.

**A gap in the domain this exposes.** `Thread` holds only its identifier and its account
(`entity/thread.rs`, **verified**: "Which messages it holds is a relation ... which the store
keeps"), so under "its value differs" a thread is never updated, even when a message joins it.
Whether a change of membership updates the thread is a definition stage 8 needs; the developer
should settle it now, because it decides what the writer records.

### 3.3 Publishing in commit order

**Publish after `commit()` returns, from the writer thread.** The commit hook runs before the
commit completes: "If the commit hook returns non-zero, then the COMMIT is converted into a
ROLLBACK" (`c3ref/commit_hook.html`, **verified**), so publishing from it can announce a commit
that then fails. One thread publishes, in a loop, so order is the order of commits.

**Durability.** With `synchronous=NORMAL` in WAL mode, "Transactions are durable across
application crashes ... A transaction committed in WAL mode with synchronous=NORMAL might roll
back following a power loss or system crash" (`pragma.html`, **verified**). A change set
published for such a commit is harmless (views are rebuilt at start), but the outbox (stage 13)
should decide whether accepting a command needs `FULL`. That is a door this stage should leave
open: `synchronous` can be changed on the writer's connection per transaction (recalled).

**A crash between commit and publication.** Nothing persists views, so after a restart every view
opens from a query and has missed nothing. A persisted change log would only matter to a
subscriber outside the process or one that must act once per commit (a "new mail" notification
in a later stage); that stage can add a log table then. What is needed now is a **commit
sequence number** so that a subscriber can tell it missed nothing while the process lives:

```sql
CREATE TABLE store_meta (only INTEGER PRIMARY KEY CHECK (only = 1), seq INTEGER NOT NULL);
-- First statement of every write transaction (BEGIN IMMEDIATE):
UPDATE store_meta SET seq = seq + 1 RETURNING seq;
```

**A reader opening its snapshot between the commit and the publication.** The reader reads `seq`
in the same read transaction as its query, so it knows its snapshot includes every commit up to
that number. The protocol stage 8 then follows: subscribe first, then open the snapshot and read
`seq = S`, discard published change sets with `seq <= S`, apply the rest in order, reset on a gap.
`PRAGMA data_version` cannot do this: it changes "if changes were committed to the database by any
other connection", is "a local property of each database connection", and names no commit
(**verified**, `pragma.html`). `sqlite3_snapshot_get` would, but needs `SQLITE_ENABLE_SNAPSHOT`
(**verified**, `c3ref/snapshot_get.html`), which rusqlite's bundled build does not set
(**verified**, the flag list in `libsqlite3-sys/build.rs` at v0.44.0), and FFI.

**A slow subscriber and bounded queues.** The writer must not wait for a reader (§15: the writer
waits for disk). With `std`'s `SyncSender::try_send`, a full channel returns the value, which the
writer merges into a pending slot with `ChangeSet::then`; when the pending slot holds more than a
limit of identifiers, it becomes `Reset { at: seq }`. What crosses is

```rust
pub enum Published {
    Changes { from: CommitSeq, to: CommitSeq, changes: ChangeSet }, // one commit, or coalesced
    Reset { at: CommitSeq },
}
```

This is "coalesce, or drop and reset", two of §15's three permitted behaviours, and uses the
domain's `then`, which exists for this. Stage 7 needs only one subscriber; stage 8 fans out.

**How others notify.** Delta Chat: events emitted by the writing code (**verified**). Akonadi: the
server's `NotificationCollector` "collects change notifications and emits them after the current
transaction has been successfully committed. Where possible, notifications are compressed"
(`src/server/storage/notificationcollector.h`, **verified**), connected to `transactionCommitted`
and `transactionRolledBack` (`notificationcollector.cpp` lines 35, 40, **verified**): the same
design as proposed. Sink: entities carry revisions; the store keeps `maxRevision()` and
`readRevisions(baseRevision, ...)` (`common/storage/entitystore.h`, **verified**), and the
notification `RevisionUpdate` carries only that a new revision exists (`common/notification.h`,
**verified**): a client pulls since its last revision, which is the commit-counter idea taken to a
persisted log. application-services: no store-level notification (recalled).

### 3.4 The sync cursor

What each protocol needs, from `references/ref-standards/` (**verified**):

- **JMAP** (RFC 8620, `jmap/rfc8620.txt`): `state` is a `String` "representing the state on the
  server for *all* the data of this type in the account" (§5.1); `/changes` takes `sinceState`
  and returns `newState`, possibly an intermediate state with `hasMoreChanges` (§5.2). No length
  bound is given for a state string (unlike `Id`, 1 to 255 octets, §1.2). So one cursor per
  account and per data type (Email, Mailbox, Thread, Identity, later EmailSubmission and the
  calendar and contact types), plus `queryState` per query if query caching is ever used.
- **IMAP** (RFC 7162 and RFC 9051, `imap/`): per mailbox, `UIDVALIDITY` (an `nz-number`, 32-bit),
  and `HIGHESTMODSEQ`, a `mod-sequence-value` "Positive unsigned 63-bit integer" (RFC 7162
  line 2551); a backend will want `UIDNEXT` too. So one cursor per mailbox, about 20 octets.
- **WebDAV sync** (RFC 6578, `dav/rfc6578.txt`): `DAV:sync-token` is a URI per collection
  ("a numeric counter ... appended to a 'base' URI", §3.2 example); truncation returns a token to
  continue from. No length bound. One cursor per collection.

So the column is an opaque `BLOB`, bounded, keyed by account, service and a scope that is either
account-wide for one data type or one collection:

```sql
CREATE TABLE sync_cursor (
  account INTEGER NOT NULL REFERENCES account(id) ON DELETE CASCADE,
  service INTEGER NOT NULL,                -- a closed code: mail store, submission, ...
  scope   BLOB    NOT NULL,                -- data type, or a collection's local identifier
  value   BLOB    NOT NULL CHECK (length(value) BETWEEN 1 AND 4096),
  PRIMARY KEY (account, service, scope)
) WITHOUT ROWID;
```

The domain has no `Cursor` type yet (`grep` over `crates/domain/src` finds none, **verified**),
though `docs/Async_And_Concurrency.md` sketches one. Stage 7 should add `Cursor` (opaque bytes, one
to a bound, like `ServerRef` with its `SERVER_REF_MAX_OCTETS = 1_024`) and a closed `CursorScope`
to the domain, and the store's batch type should carry `Option<(CursorScope, Cursor)>` so that a
cursor cannot be written apart from its changes. The bound (4 KiB here) is the developer's: a
server whose state string exceeds it can only be synchronised from scratch each time, which is a
tolerance to enter in the deviations register. When the scope is a collection, its row should
reference the collection so that removing the mailbox removes its cursor.

### 3.5 Testing a crash

**What can and cannot be proved.** SQLite's own crash tests run an operation in a child process
that "randomly crashes somewhere in the middle of a write operation", with a VFS that "randomly
reorders and corrupts the unsynchronized write operations to simulate the effect of buffered
filesystems"; TH3 takes "a snapshot of the entire filesystem after a set number of I/O
operations", advancing the point until the operation completes, then adds power-loss damage and
checks that "the transaction either ran to completion or was completely rolled back" ("How SQLite
Is Tested", §3.3, `testing.html`, updated 2026-04-21, **verified**). That covers a crash inside any
statement and a power failure, for SQLite's atomic commit. What an application adds, and can only
get wrong itself, is where its transaction boundaries are: that the cursor and the changes it
covers, the batch's rows and the counter, are in one transaction. A test at statement boundaries
is therefore the right grain, and power loss is left to SQLite and to the `synchronous` setting.

**The options.**

- (a) **Named fail points** (`fail`): names are strings in a global registry, configured at run
  time; nothing tells the test that a new point exists. Nextest runs each test in its own process,
  so the global registry would not race, but the list is still not closed (P15) and not the
  compiler's (P14). An enum of steps written by hand is closed, but someone must remember to add a
  step for each new statement.
- (b) **End the process at a point** and reopen from the parent, as `crates/test-abort` does
  (its slow test runs `CARGO_BIN_EXE_zganda-test-abort` per mode and checks for `SIGABRT`,
  **verified**, `crates/test-abort/tests/slow.rs`). The truest process crash; one process per step,
  a binary target or a re-run of the test binary with an argument, and Unix-only signal checks.
- (c) **Fault-injecting VFS**: tests SQLite, needs `unsafe` (`sqlite-vfs`: "It uses `unsafe` Rust,
  which hasn't been peer-reviewed yet", **verified**), and the crates are prototypes.
- (d) **Crash images**: after step k, copy `db`, `db-wal`, and `db-journal` if present, to a fresh
  directory. A process crash leaves the files as the operating system holds them, which is what
  `read` returns, so a copy taken by the writer thread between two statements is the state a
  crash at that point leaves. Uncommitted frames already in the WAL are copied too, and recovery on
  open must ignore them, so the copy exercises recovery. SQLite warns that copying while a
  transaction is active "might contain some old and some new content", and that "Copying a
  database file without also copying its journal" corrupts (`howtocorrupt.html`, **verified**):
  both are avoided because the copier is the writer itself, between statements, and takes the WAL
  or journal with the file. The `-shm` file need not be copied: a first connection rebuilds the
  WAL index (recalled).
- (e) **Drop the connection without commit**: shows rollback on close, not recovery from a hot
  WAL; weaker than (d) and subsumed by it.

**How the list stays complete.** Every statement the writer runs goes through one private method,
the only holder of the `Transaction`:

```rust
impl Writer {
    fn execute(&mut self, tx: &Transaction<'_>, step: Step, sql: &str, params: impl Params)
        -> Result<usize, StoreFault> {
        let changed = tx.execute(sql, params)?;
        self.after_step(step);            // in tests: take a crash image; otherwise nothing
        Ok(changed)
    }
}
```

`after_step` is a field set only by the store's own unit tests (a `#[cfg(test)]` field, which no
lint forbids; `cfg_not_test` concerns `cfg(not(test))`). A first run of each sample operation
records the steps it passed; the test then replays the operation once per step from the same
starting database and takes the image there (or takes all images in one run). A statement added
to any transaction is a step without anyone listing it: the guarantee comes from module privacy,
a crate boundary in P14's order. The operation kinds come from the closed `Request` enum; the
test's sample builder matches it without a wildcard, so a new kind does not compile until it has a
sample. `Step` labels make a failure say where.

**The assertion.** Each image is opened by the store's ordinary `open` (settings, migration
check), passes `PRAGMA integrity_check` and `PRAGMA foreign_key_check`, and its full snapshot of
domain values, cursors and `seq` equals the snapshot before the operation or the one after it.

**The planted violation.** Commit the batch, then write the cursor in a second transaction. The
image after the first commit holds the new rows with the old cursor: neither state, so the test
fails. A second plant: bump `seq` in a transaction of its own.

**Recommendation and the strongest alternative.** (d) in the fast group, over every operation kind
on a small database. The strongest alternative is (b): one slow test that runs a child at a few
steps, aborts it there and reopens in the parent, showing that an image and a real death agree.
It costs a binary target or a self-re-run and gains a check of the image method itself; worth one
test, not the enumeration.

### 3.6 File creation and permissions (ST-02)

ST-02: "Every file and directory the program creates is readable by the user's account only, from
the moment it is created" (`docs/THREAT-MODEL.md` line 223, **verified**).

- **Unix default.** SQLite creates a new database with `SQLITE_DEFAULT_FILE_PERMISSIONS`, 0644 by
  default, "as modified by the system umask" (`compile.html` and `os_unix.c`, **verified**). So
  letting SQLite create the file gives 0644 under the usual umask: world-readable.
- **Journal files follow the database.** `os_unix.c` `robust_open`: "The m parameter will be
  non-zero only when creating -wal, -journal, and -shm files. We want those files to have
  *exactly* the same permissions as their original database, unadulterated by the umask"; it
  `fchmod`s a new, empty file to that mode; `findCreateFileMode` reads the mode from the database
  file named by the journal's path (**verified**). Temporary files are created 0600 (SQLite forum,
  **verified** as quoted there; recalled from source).
- **So:** create the directory with `std::fs::DirBuilder::new().recursive(true).mode(0o700)`
  (`DirBuilderExt`), then the database with `OpenOptions::new().write(true).create_new(true)
  .mode(0o600)` (`OpenOptionsExt`), close it, and let SQLite open the empty file, which it treats
  as a new database (recalled). `mode` is masked by the umask, which can only remove bits from
  0600 (recalled). On every open, check the directory and file modes and tighten them with
  `set_permissions` if a user loosened them; whether to refuse or tighten is the developer's.
  Clippy's `create_dir` lint (on, `crates/bench/Cargo.toml` copy of the table, **verified**) flags
  `std::fs::create_dir`, not `DirBuilder`.
- **Belt and braces:** `libsqlite3-sys`'s build reads `LIBSQLITE3_FLAGS` and passes `SQLITE_*`
  words as `-D` flags (`build.rs` lines 378-389, **verified**), so
  `SQLITE_DEFAULT_FILE_PERMISSIONS=0600` could be set in `.cargo/config.toml`'s `[env]`. A build
  that forgets it still works, so a test must check the mode either way; I would not rely on it.
- **Windows, on paper.** A new file inherits its parent's ACL. A Microsoft answer on per-user
  storage says to create the folder under `FOLDERID_LocalAppData` "with an explicit security
  descriptor with the owner you want and a protected DACL. If you skip that, the folder just
  inherits its parent's permissions, so being inside LocalAppData alone won't meet an owner-only
  policy" (learn.microsoft.com/answers/a/13094443, **verified**; a forum answer, not reference
  documentation). Rust's `std` has no way to pass a security descriptor, so this needs
  `windows-sys` and `unsafe`, which cannot be in the store. It belongs in the runtime's
  data-directory code or the shim, at the Windows stage, and is a `docs/PLATFORMS.md` entry.

### 3.7 Loading a million rows

**Published figures.** avi.im, "Towards Inserting One Billion Rows in SQLite Under A Minute",
2021-07-17, MacBook Pro 2019 (2.4 GHz quad-core i5, 8 GB, SSD) (**verified**): one table of four
small columns, no index, `journal_mode=OFF`, `synchronous=0`, `locking_mode=EXCLUSIVE`; rusqlite
with a reused prepared statement inserting one row per call took about a minute for 100 M rows;
batches of 50 rows per statement, 34.3 s; prepared statements were the largest single gain; "99%
of time is being spent in generating and adding rows". The repository's later run reached 23.8 s
(README, 2021-11-22, **verified** from the search snippet). voidstar.tech's "Batch size one
billion" (2023-09-26) covers the same ground for integers (title and HN thread read; figures not
read). SQLite's forum, asked whether indexes should be built after the load: "Maybe ... the number
of pages to be updated decreases as the size of the batch increases" (forum post b8770e83b1,
**verified** snippet). No published figure matches our shape: about six rows per message across
tables with one to three indexes each, in WAL with durable settings. A guess of 50,000 to 200,000
messages per second, so 5 to 20 s for a million, is recalled reasoning, not a measurement.

**Through the ordinary writer.** The stage contract says the loader fills a database "for the
benchmarks of later stages" and closes when "a million-message fixture loads within a recorded
time". If it goes through `Writer::apply` with production settings, that time is the cost of a
first synchronisation of a large account, which later stages will want to know, and it exercises
the change-set recording at scale. The structure enforces it anyway: `deny.toml` lets only
`zganda-testkit` depend on `zganda-mailgen` (line 95, **verified**), so the loader lives outside
the store and can reach only its public API.

The strongest alternative is a bulk path: drop the secondary indexes, `synchronous=OFF`, one
transaction, rebuild indexes, `ANALYZE`. Probably several times faster, but it measures something
no user ever runs, and a second write path needs its own crash and change-set story. If the
fixture's build time becomes a nuisance, the answer is to build it once and copy the file
(`VACUUM INTO`), not a second writer.

**Batch size and P12.** A change set of a million identifiers is tens of megabytes of `BTreeSet`
nodes (recalled estimate) and one commit that holds the write lock for seconds. Batches of 1,000
messages match the page sizes a JMAP client asks for and keep each change set to a few thousand
identifiers. The writer should refuse a batch above a stated maximum (a value of the batch type's
constructor, so a caller cannot build one). Intermediate batches of a first synchronisation commit
without a cursor; only the last carries it. A crash in between restarts the synchronisation, which
must therefore be idempotent through the server-reference map: worth stating in the SPEC.

**Settings during the load.** Through the ordinary writer, the load runs with what production
runs: WAL; `synchronous` as decided (NORMAL syncs only at checkpoints in WAL, recalled); the
default automatic checkpoint every 1,000 pages (recalled), which a million rows will trigger many
times; a larger `cache_size` on the writer helps index maintenance (Panorama uses
`cache_size=-200000`, about 200 MB, **verified**). `PRAGMA optimize` after the load.

**Indexes for the message list.** Today the only sort key is `MessageSortKey::ReceivedAt`
(`crates/domain/src/view/filter.rs` lines 76-79, **verified**); sender, subject and size do not
exist yet, so their indexes belong to the stage that adds them, each costing another index write
per message. A message is in one or more mailboxes (`MessageMailboxes = NEBTreeSet<Id<Mailbox>>`,
**verified**), and a list view holds identifiers only (§9). So the index a view needs is the
membership table itself, ordered:

```sql
CREATE TABLE message_mailbox (
  mailbox     INTEGER NOT NULL,
  received_at INTEGER NOT NULL,   -- copied from the message: the server's receipt time
  message     INTEGER NOT NULL,
  PRIMARY KEY (mailbox, received_at, message)
) WITHOUT ROWID;
```

An index-only scan then yields a mailbox's identifiers in order. `WITHOUT ROWID` suits a composite
key with small rows ("likely to be helpful for tables that have non-integer or composite
(multi-column) PRIMARY KEYs", rows under about 200 bytes at 4 KiB pages, `withoutrowid.html`,
**verified**), and is the reason the update hook could not serve as the change-set oracle. Copying
`received_at` puts one fact in two places (P6); it is defensible only because a receipt time does
not change. The keyword condition of the filter is the schema researcher's question.

**What the loader must map from `mailgen`.** `Record` (`crates/mailgen/src/record.rs`,
**verified**) gives `index`, `from`, `to`, `cc`, `subject`, `date` (Unix seconds of the `Date`
header), `message_id`, `in_reply_to`, `references`, one `mailbox` role, `keywords`, `size`, and the
MIME tree. Mapping:

| Store needs | `mailgen` gives | The loader must |
| --- | --- | --- |
| Account | nothing | create one, with a name and a mail-store service |
| Mailboxes | a role per message (six roles) | create six mailboxes with those roles |
| Server references | nothing | invent stable ones, such as `m{index}` and `b{role}` |
| Thread | `thread::parent` and `chain` (`thread.rs`, **verified**) | assign a thread per root: the last of the chain, or the message itself |
| Received time | `date`, the sent time | use `date` as received time too (state it), and as `sent_at` |
| Envelope `sender`, `reply_to`, `bcc` | nothing | `Absent` |
| Preview | nothing in the record | derive from the first text leaf, or a fixed text |
| Attachments | the MIME tree | `Present` when a leaf has a file name |
| Identities | nothing | create one from the account's address |
| Keywords | six fixed keywords | map to the domain's `Keyword` |

**Generator cost.** `Corpus::message(index)` always builds the full bytes and every leaf's decoded
content (`message.rs`, **verified**: `Message { bytes, record, leaves }`), including base64
attachments. A million of them costs far more than the records, and would be inside the timed
region unless the records are generated first. Either a `Corpus::record(index)` that skips the
body, or generate outside the timer; that is a change to `zganda-mailgen` the developer should
approve.

## 4. Conflicts, pitfalls, open questions and sources

### 4.1 Conflicts with the rules or the architecture

1. **Who holds the write handle.** §8 gives "the only write handle" to the engine; §10 and §15
   have the core's commands accepted by the writer. The proposal resolves it by making the
   non-copyable value the writer thread's own `Writer` and giving both callers bounded senders.
   §8's sentence would then be rewritten; the developer decides.
2. **"After the commit is durable".** With `synchronous=NORMAL` in WAL, a commit is durable
   across application crashes but may roll back after a power loss (**verified**). If the stage
   settles on NORMAL, the change set is published for a commit that is not yet power-safe; the
   architecture's wording should say which durability it means.
3. **Local identifiers are never reused (§7).** SQLite gives a new row "one larger than the
   largest ROWID in the table", so deleting the largest row and inserting reuses its number
   (`autoinc.html`, **verified**). `AUTOINCREMENT` prevents it at "extra CPU, memory, disk space,
   and disk I/O overhead" (**verified**); a counter kept by the writer in `store_meta` is the
   alternative. Without one, `ChangeSet::then` will refuse real sequences.
4. **`rusqlite` moved.** 0.44.0 (2026-12-10, SQLite 3.55.0) supersedes the 0.43.0 judged in
   `docs/DEPENDENCIES.md`. Its default features are `cache` (pulls `hashlink`) and
   `ffi-sqlite-wasm-rs` (wasm only) (**verified**, `Cargo.toml` at v0.44.0); the bundled build
   sets `SQLITE_DEFAULT_FOREIGN_KEYS=1`, FTS5, `ENABLE_LOAD_EXTENSION=1` and `THREADSAFE=1`
   (**verified**, `build.rs`). Choosing `default-features = false` is the developer's.
5. **`r2d2` brings `parking_lot`**, which `docs/Async_And_Concurrency.md` names as not used.
6. **Where the loader lives.** `deny.toml` allows only `zganda-testkit` to use `zganda-mailgen`,
   and only domain, app, models and shell to use `zganda-testkit` (lines 88-95, **verified**). The
   loader in testkit needs `zganda-store` and `zganda-bench` added to testkit's wrappers: a
   `deny.toml` change the developer must make.
7. **`Thread` cannot be updated** under a value-diff definition (3.2).
8. **Windows owner-only files need `unsafe`** outside the store (3.6).

### 4.2 Pitfalls

- The update hook's closure must not touch the connection, and neither may the commit hook's:
  "running any other SQL statements, including SELECT statements ... will modify the database
  connections" (**verified**). Any hook use stays a recorder only.
- `INSERT OR REPLACE` silently deletes; never use it in the store.
- A cascade on an entity table destroys identifiers no code recorded.
- A live view that opens its snapshot before it subscribes can miss a commit; subscribe first.
- A crash image without its `-wal` is a different, older database, not a crash state.
- `PRAGMA data_version` does not change for commits on the same connection (**verified**); a
  reader cannot use it to learn about its own process's writer without a separate connection,
  which it has, but it still names no commit.
- `fail` points are global: a test binary that runs tests in threads would race (`fail-rs`'s own
  docs: "Fail points are global resources, and Rust tests run in parallel", **verified**).
- `async-sqlite` and `tokio-rusqlite` use unbounded channels internally (**verified** for the
  latter), against P12, besides being async.

### 4.3 What only a build or a measurement can settle

- The million-message load time, on the host, through the writer with batches of 1,000: the
  smallest experiment is the loader itself with three runs: indexes present from the start; the
  same with `synchronous=OFF`; indexes built after. Only the first is the recorded figure; the
  other two say how far a bulk path would go.
- The memory of a 1,000-message change set, and the cost of the diff oracle per property case.
- That a crash image with uncommitted WAL frames reopens to the earlier state on both macOS and
  Linux (expected from SQLite's design; one test shows it).
- That a connection opened with `SQLITE_OPEN_READ_ONLY` works as a WAL reader while the writer
  lives in the same process (recalled that it does when `-shm` exists).
- The cost per row of the update hook, if it is ever added as a second check.

### 4.4 Choices that are the developer's

1. The writer-handle reading of §8 against §10 and §15 (4.1, item 1).
2. Whether a change of thread membership updates the thread.
3. `AUTOINCREMENT` or a writer-kept counter for never-reused identifiers.
4. The cursor's size bound (4 KiB proposed) and what happens above it.
5. Batch maximum and the coalescing limit above which a subscriber gets a reset.
6. Whether to add the one slow abort test beside the crash-image enumeration.
7. On open: refuse or tighten a database whose mode a user loosened.
8. A records-only path in `zganda-mailgen`.
9. `synchronous` NORMAL or FULL, here and for the outbox later.

### 4.5 Doors this stage could close

- **Live views (stage 8):** without a commit sequence in the published value and readable in a
  read transaction, a view cannot place its snapshot among change sets. Add `seq` now.
- **Outbox (stage 13):** the `Request` enum must take new operations; keep it in one module with
  the writer, and keep `synchronous` settable per transaction.
- **Blob files (stage 16):** "a blob file is complete and durable before the row that names it
  commits" fits the writer thread: the file is written and synced before the request is sent.
- **Full-text search (stage 33):** an FTS5 table kept in step by triggers would make the truncate
  optimisation and trigger behaviour matter; option (a) is unaffected. FTS5 is already in the
  bundled build (**verified**).

### 4.6 Sources

SQLite (all read 2026-12-18):

- <https://sqlite.org/c3ref/update_hook.html>
- <https://www.sqlite.org/c3ref/commit_hook.html>
- <https://www.sqlite.org/c3ref/preupdate_blobwrite.html>
- <https://www.sqlite.org/sessionintro.html> (updated 2025-05-31)
- <https://www.sqlite.org/lang_delete.html> (truncate optimisation)
- <https://www.sqlite.org/lang_conflict.html> (REPLACE)
- <https://www.sqlite.org/withoutrowid.html> (updated 2026-10-09)
- <https://www.sqlite.org/autoinc.html>
- <https://www.sqlite.org/pragma.html> (`synchronous`, `data_version`)
- <https://sqlite.org/isolation.html>
- <https://www.sqlite.org/c3ref/snapshot_get.html>
- <https://www.sqlite.org/testing.html> (updated 2026-04-21)
- <https://www.sqlite.org/howtocorrupt.html> (updated 2026-04-13)
- <https://sqlite.org/compile.html>, <https://sqlite.org/src/doc/b1be2259/src/os_unix.c>
- <https://sqlite.org/forum/info/87824f1ed837cdbb>, <https://sqlite.org/forum/info/b8770e83b1e011d4>

rusqlite at tag v0.44.0: `Cargo.toml`, `src/hooks/mod.rs`, `src/hooks/preupdate_hook.rs`,
`libsqlite3-sys/Cargo.toml`, `libsqlite3-sys/build.rs`, `libsqlite3-sys/sqlite3/sqlite3.h`
(raw.githubusercontent.com/rusqlite/rusqlite/v0.44.0/...).

Projects: chatmail/core `src/sql/pool.rs`, `src/sql.rs`, `src/events/payload.rs`;
mozilla/application-services `components/places/src/db/db.rs`,
`components/support/sql/src/open_database.rs`; zed-industries/zed
`crates/sqlez/src/thread_safe_connection.rs`; mozilla/releases-comm-central
`mailnews/db/panorama/src/DatabaseCore.cpp`, `MessageDatabase.cpp`,
<https://source-docs.thunderbird.net/en/latest/panorama/index.html>; invent.kde.org pim/akonadi
`src/server/storage/notificationcollector.{h,cpp}`; pim/sink `common/storage/entitystore.h`,
`common/notification.h`; programatik29/tokio-rusqlite `src/lib.rs`; ryanfowler/async-sqlite
README; deadpool-rs/deadpool `crates/deadpool-sync/src/lib.rs`; tikv/fail-rs `src/lib.rs`;
rkusa/sqlite-vfs README; orbitinghail/sqlite-plugin README.

Measurements: <https://avi.im/blag/2021/fast-sqlite-inserts/>,
<https://github.com/avinassh/fast-sqlite3-inserts>, <https://voidstar.tech/sqlite_insert_speed/>
(not read beyond its title).

Windows: <https://learn.microsoft.com/answers/a/13094443>.

Standards: `references/ref-standards/rfc/jmap/rfc8620.txt`, `imap/rfc7162.txt`,
`imap/rfc9051.txt`, `imap/rfc3501.txt`, `dav/rfc6578.txt`.

Repository: `ARCHITECTURE.md` §7, §8, §10, §11, §15, §16, §17; `docs/Storage_Access.md`;
`docs/Async_And_Concurrency.md`; `docs/THREAT-MODEL.md` ST-02; `docs/DEPENDENCIES.md` line 109;
`docs/TESTING.md`; the umbrella §6.7; `crates/domain/src/{change.rs, kind.rs, id.rs,
server_ref.rs, entity/*.rs, view/filter.rs}`; `crates/mailgen/src/{record.rs, stream.rs,
message.rs, thread.rs}`; `crates/test-abort/`; `crates/bench/`; `crates/testkit/Cargo.toml`;
`deny.toml`.
