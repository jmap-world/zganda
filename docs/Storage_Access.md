# Storage access

How zganda reaches its database. `ARCHITECTURE.md` §8 gives the store's design; this says which
library carries it, who may call it, and how the store uses it.

## Rules

1. **SQLite is reached through `rusqlite`,** at the version [`DEPENDENCIES.md`](DEPENDENCIES.md)
   pins, with its default features off and five on: `bundled`, which compiles SQLite into the
   program so that every platform runs one version, newer than the systems' own and outside the
   range SQLite's page on the WAL-reset fault names; `cache`, the statement cache, sized to hold
   every statement the store runs; `collation`, for the display order; `limits`, for the length
   limit of a value; and `extra_check`, which makes a statement that returns rows an error when it
   is passed to `execute`. Every other feature, and every compile-time option of SQLite, is off:
   what the bundled build lacks is set at run time.
2. **The store is synchronous.** It names no async runtime. One thread, `zganda-store-writer`,
   owns the write connection; each reader has its own read-only connection, and the store opens
   at most `READERS_MOST` of them. One store at a time has a directory open: before it touches
   the database, an opening takes an exclusive lock on `zganda.lock`, an empty file beside it, with
   the standard library's `File::try_lock`. A second opening, in the same process or in another, is
   refused with `StoreError::AlreadyOpen` and changes nothing: the views are told of commits by
   their own store's writer, and would miss another's. The lock is held until the store's
   threads and their connections have ended, after `close` or a drop, and the system lets it go
   when the process dies. The file is never deleted: two stores could then lock two different
   files. A reader that outlives its store only reads, and does not hold the lock.
3. **All SQL lives in `zganda-store`.** No other crate names `rusqlite`, which `deny.toml`
   enforces, and inside the store only `db.rs` and the modules under `db/` name it.
4. **The engine calls the store from the blocking pool,** never from an async worker
   ([Async and concurrency](Async_And_Concurrency.md), rule 11). A call that has started
   finishes; when its caller was cancelled, only the reply is dropped, so no transaction is left
   half applied.
5. **SQL is constant.** A private type wraps the connection, its field private, and its methods
   take a `Statement`, never text. `Statement` is a closed `enum` of every statement the store
   runs, and its SQL comes from a `const fn` over it, so SQL built with `format!` does not
   compile. Values are always bound; a list of identifiers is bound as one JSON array and read
   with `json_each`. The schema number, which SQLite takes only inside a `PRAGMA`'s text, is
   written with `pragma_update` and an integer.
6. **A write is data.** The writer takes a `Batch` of operations from a closed set, `Put` and
   `Destroy` of each entity kind, with up to sixteen sync cursors written last in the same
   transaction. A batch names each entity at most once and holds at most `BATCH_OPERATIONS_MOST`
   operations. Operations apply in order; what they name is checked at commit, through deferred
   foreign keys. No table cascades a delete, no statement is `INSERT OR REPLACE`, and the schema
   has no trigger, so every row deleted passes through code that records it in the change set.
   A refused batch changes nothing and says why.
7. **Durability follows the class of the data.** A batch that writes local-only data the user
   made, today an account, commits with `synchronous = FULL`; every other batch, and every
   assignment of identifiers, with `NORMAL`. The level changes between transactions on the one
   write connection. `fullfsync` and `checkpoint_fullfsync` are on, so SQLite uses the
   strongest flush the platform has wherever it synchronises.
8. **A reader's transaction lasts one piece of work.** A `Snapshot` begins a read transaction,
   reads the commit number at once, and ends when the call returns. On the views thread it ends
   when the views are up to date or the rows asked for are read, before the thread waits for any
   sink. A transaction held longer would stop SQLite reclaiming its log.
9. **Each connection is hardened against a damaged file:** foreign keys on and read back,
   `trusted_schema` off, defensive mode on, double-quoted strings refused, a length limit of
   `VALUE_LENGTH_MOST` on a value, and a busy timeout of `BUSY_TIMEOUT_MS`. A row that does not
   make a valid domain value is `StoreError::Unreadable`, never a panic.
10. **The schema migrates by a loop of our own.** Numbered scripts run in one immediate
    transaction with foreign keys off, then `foreign_key_check`, `user_version` and the commit;
    foreign keys are turned on again and read back. Until the first release the list is empty:
    a file stores the text of the schema it was made from, and opening refuses a file whose text
    differs, with `OtherLayout`, rather than migrating it. A file of another program, or of a
    newer or a too-old schema, is refused and left as it was.
11. **The live views read on one thread,** `zganda-store-views`, which the first call of
    `Store::views` starts. It keeps one of the `READERS_MOST` readers and the store's one
    subscription until the store closes; with no reader free the call is refused with `NoReader`
    ([Async and concurrency](Async_And_Concurrency.md), The store's views thread).
12. **A view reads a snapshot aligned with what it was told.** The writer publishes each commit's
    change set into a slot, which holds one value: later commits merge into it, and past
    `PUBLISHED_IDS_MOST` identifiers it says only that everything may have changed. The views
    thread begins its snapshot while it holds the slot's lock. The writer commits, then publishes,
    one commit at a time, so the snapshot sees the newest commit published or the one after it. In
    the second case the thread lets the lock go and waits for that one publication, and the slot
    keeps later ones apart for the next time. What is taken then covers exactly the commits up to
    the one the snapshot sees: no row is placed against a change the view was not told of, and one
    attempt is always enough, however closely commits follow each other. A request for rows is
    answered from a snapshot of its own: a row may be newer than the last diff sent, never older.
13. **The writer keeps the counts.** `mailbox_count` has a row for each mailbox, with keyword 0,
    that says how many messages it holds, and one for each mailbox and keyword that says how many
    of those carry the keyword. The statement group that writes or deletes a message is its one
    writer and writes only the difference, so a change of content alone writes no count. A count
    that would reach zero loses its row. Reading a count is one row, or two for the messages that
    lack a keyword.
14. **A change to a list is a search; only listing scans.** A list is ordered by the key of
    `message_mailbox` after the mailbox: the received time, then the message's identifier. Listing
    reads that key in order, with a probe of `message_keyword` for each row when there is a keyword
    test, and sorts nothing; the mailbox list reads `mailbox_by_display` the same way. For a change
    that names messages, one statement picks those that are in the list now, through
    `message_mailbox_by_message`, and a binary search over the identifiers held places each, SQLite
    comparing two rows by the same key. The order therefore has one authority. When more than
    `VIEW_PLACE_MOST` of the messages named are in the list or were, or when everything may have
    changed, the list is read again and compared with the identifiers held. More than
    `VIEW_DIFFS_MOST` diffs are sent as one reset.
15. **What the views hold is bounded.** A list holds eight bytes for each row, and the open lists
    hold at most `VIEW_IDS_MOST` identifiers together; a list that would pass it ends with
    `ViewFault::TooManyHeld`, and the others go on. A list ends with `TooManyRows` past `ROW_MAX`
    rows, or past `EAGER_ROWS_MOST` when it is sent whole. A count and a record hold no
    identifiers, and `VIEWS_OPEN_MOST` bounds the number of views. `bounds.rs` gives each value
    and its reason.

## Known limits and costs

- **The open sweep scans the identifier tables at every open,** to delete identifiers that were
  assigned but never used by a batch.
- **A WAL file belonging to another program may be checkpointed** when the store refuses its
  database: SQLite reads the log to answer the store's first question about the file.
- **A stored cursor that the domain refuses reads as `Database { class: Corrupt }`,** not as
  `Unreadable`, since a cursor is no entity and has no identifier to name.
- **`get_many` costs two queries per message,** one for its mailboxes and one for its keywords,
  beside the one query that reads every message row of the list.
- **The writer can wait for a snapshot to begin.** Its publication, made after the commit, takes the
  slot's lock, which the views thread holds while it begins one snapshot: a `BEGIN` and the read of
  one row. Beginning a read can itself wait for a lock of SQLite's, while the log is recovered or
  a checkpoint restarts it, for at most `BUSY_TIMEOUT_MS`; a slow file system can delay it too.
  The [trials](superpowers/research/stage-08/trials.md) record the median and the slowest hold,
  and the commits made beside it. A snapshot that cannot begin ends every open view with a
  fault, or, when it was for a request for rows, the view that asked.
- **Opening a long list holds the views thread** while the list is read, and the rows other views
  ask for wait that long.
- **Keeping the counts makes a load slower;** the same trials record by how much: 3.9 % on the
  host, and 17.9 % on the desktop in a session whose runs drifted, which is over a tenth.
- **`JOURNAL_SIZE_LIMIT` has no effect during a load:** the log of a million-message load stays
  under about 6 MB, below the limit.
- **Building the indexes after a bulk load is not faster.** The checks at each commit scan their
  tables without the indexes, so a load with them dropped is far slower.
- **A cold read's time is mostly opening the store,** about 560 µs on the host against a few
  microseconds warm (`benchmarks/2026-12-18-5336c1c-macos-arm64-store.json`).

## Not used

`sqlx`: it is built for a store that is asynchronous throughout, and would put the runtime
inside the store. `diesel` and query builders: the schema is fixed and the SQL is written out.
The pools, the async wrappers around `rusqlite` and the migration crates lost to the writer
thread and a loop of our own; [`DEPENDENCIES.md`](DEPENDENCIES.md) gives each one's reason.
