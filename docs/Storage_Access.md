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
   refused with `StoreError::AlreadyOpen` and changes nothing. The lock is held until the store's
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
8. **A reader's transaction lasts one call.** A `Snapshot` begins a read transaction, reads the
   commit number at once, and ends when the call returns. A transaction held between calls
   would stop SQLite reclaiming its log.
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

## Known limits and costs

- **The open sweep scans the identifier tables at every open,** to delete identifiers that were
  assigned but never used by a batch.
- **A WAL file belonging to another program may be checkpointed** when the store refuses its
  database: SQLite reads the log to answer the store's first question about the file.
- **A stored cursor that the domain refuses reads as `Database { class: Corrupt }`,** not as
  `Unreadable`, since a cursor is no entity and has no identifier to name.
- **`get_many` costs two queries per message,** one for its mailboxes and one for its keywords,
  beside the one query that reads every message row of the list.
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
