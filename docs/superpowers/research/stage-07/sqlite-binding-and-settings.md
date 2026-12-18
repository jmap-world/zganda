# Stage 7 research: the SQLite binding, and how SQLite is built, configured and shipped

Date of reading: 2026-12-18. Scratch notes and downloaded sources: `/tmp/zganda-stage07-binding`.

Marks: **verified** means I read the named URL or file, or ran the named command today.
**recalled** means memory, unchecked. A claim with no mark in the text is verified by the source
named in the same paragraph. Nothing was built and nothing was installed; the crate sources were
only unpacked and read.

## 1. What I would propose

**The binding.** Use `rusqlite` **0.44.0** (2026-12-10; the brief judged 0.43.0, which is
superseded; 0.44.0 passes the repository's 3-day minimum publish age). Depend on it with
`default-features = false` and the features `bundled`, `cache` and `collation`. Three more are
worth having and cost no new crate: `limits` (bound the length of any value), `extra_check` (a
read-only statement passed to `execute` is an error) and, only if wanted, `fallible_uint` (binds a
`NonZeroU64` identifier; the alternative is one private `i64::try_from` in the store). Do not
enable `hooks`, `preupdate_hook`, `session`, `backup`, `serialize`, `functions`, `vtab`, `blob`,
`trace`, `load_extension`, `bundled-full` or `buildtime_bindgen`. Every one of them either does
something the store does by itself (the change set), or is not needed by this stage, or drags in
`bindgen` and libclang (`session`, `preupdate_hook`).

**Bundled SQLite, not the system's.** `bundled` compiles SQLite 3.55.0 (2026-12-07). macOS 26.7.3
ships 3.51.0, Fedora 44 3.51.2, Debian 13 and Ubuntu 26.04 3.46.1, and SQLite's own page on the
"WAL-reset bug" says every release from 3.7.0 to 3.51.2 can, rarely, corrupt a WAL database with
two writing connections. No system library is on every platform we reach, none on Windows.
Add no compile-time flags. The bundled build already sets `SQLITE_THREADSAFE=1`,
`SQLITE_DEFAULT_FOREIGN_KEYS=1`, FTS5, JSON, R-tree, STAT4 and the DBSTAT table. What the project
needs beyond that is done at run time (DQS off, defensive mode, trusted schema off), so the build
needs no `LIBSQLITE3_FLAGS` and nothing in `.cargo/config.toml`.

**The settings** (details and reasons in §3):

| Setting | Value | Where |
| --- | --- | --- |
| `page_size` | 4096, set explicitly | once, before the first table |
| `auto_vacuum` | `INCREMENTAL` | once, before the first table |
| `journal_mode` | `WAL`, and check the answer is `wal` | writer, at creation |
| `application_id`, `user_version` | a project constant; the schema number | writer, in migrations |
| `synchronous` | `FULL` | writer |
| `checkpoint_fullfsync` | `ON` (a no-op off macOS) | writer |
| `fullfsync` | `OFF` (accepted gap, §3.3) | writer |
| `foreign_keys` | `ON` | every connection |
| `busy_timeout` | 5000 ms, written out | every connection |
| `wal_autocheckpoint` | 1000 (default, written out) | writer |
| `journal_size_limit` | 64 MiB (to be measured) | writer |
| `cache_size` | from the benchmark; start at -65536 (64 MiB) writer, -16384 readers | every connection |
| `mmap_size` | 0 (default) | every connection |
| `temp_store` | default (file; SQLite creates temp files with mode 0600) | every connection |
| `secure_delete` | off (default) | none |
| `trusted_schema` | `OFF` | every connection |
| `SQLITE_DBCONFIG_DEFENSIVE` | on | every connection |
| `SQLITE_DBCONFIG_DQS_DML` and `_DDL` | off | every connection |
| `PRAGMA optimize` | `0x10002` at open, plain `optimize` after a migration and daily | writer only |
| tables | `STRICT`; `WITHOUT ROWID` only for small composite-key link tables | schema |

**The one writer and the readers.** One `Writer` struct owns the one read-write `Connection`; it
has no `Clone` and no `Copy`, so it cannot be copied by the type system alone. Readers are
connections opened with `SQLITE_OPEN_READ_ONLY`. Every write is `BEGIN IMMEDIATE`. A reader that
needs a consistent view over several statements opens a deferred transaction and runs its first
`SELECT` at once; the snapshot starts at that first statement, not at `BEGIN`. Readers keep
their transactions short (live views read a page, then end the transaction), because a long
reader stops the checkpoint and the WAL grows.

**Permissions.** SQLite creates the main file with mode 0644 minus the umask (bundled default
`SQLITE_DEFAULT_FILE_PERMISSIONS`). The `-wal`, `-shm` and journal files copy the main file's
mode, and temp files are 0600. So create the database file first with `OpenOptions` and mode
0600 (an empty file is accepted as a new database), inside a 0700 directory, and SQLite does the
rest. A `VACUUM INTO` target must also be pre-created that way.

**Collation.** Keep the contract's collation, registered on every connection from `icu_collator`
with the root locale, plus a stamp in the database that names the collation's version, and a
`REINDEX` when the stamp differs. If the loader benchmark shows the Rust callback costs too
much, the fallback is a stored sort-key column. Both choices need the same rebuild after a
Unicode or CLDR update, so the decision is about speed and tooling, not about safety (§3.9).

**Four things that argue against the decisions already made** (§4.1): none reverses SQLite or
`rusqlite`. The first two bear on §8 of the architecture: a WAL database cannot live on a
network file system; and a long reader starves the checkpoint, so §9's live views must not hold
read transactions open. The third bears on rule 15 (command line): a second process that writes
needs `busy_timeout` and `BEGIN IMMEDIATE`, and the "one writer" holds only if the CLI goes through
the engine. The fourth: Zed, which the brief lists, does not use `rusqlite`.

## 2. The field

### 2.1 Binding and build

Figures read today from the crates.io API (`https://crates.io/api/v1/crates/<name>`); "recent" is
crates.io's `recent_downloads` (last 90 days, recalled).

| Candidate | Version, date | Licence | Downloads total / recent | Reverse deps | Verdict |
| --- | --- | --- | --- | --- | --- |
| `rusqlite` | 0.44.0, 2026-12-10 | MIT | 195.2 M / 86.4 M | 7,049 | **Recommended.** 4,621 stars, last push 2026-12-18 (GitHub API). MSRV 1.89 (project: 1.100.1). Releases 0.41 to 0.44 in under two months, each breaking; Renovate moves the pin |
| `libsqlite3-sys` | 0.41.0, 2026-12-10 | MIT | 387.3 M / 150.2 M | 300 | The FFI crate under `rusqlite`; arrives with it. Same repository |
| `hashlink` (for `cache`) | 0.12.3, 2026-12-09 | MIT OR Apache-2.0 | 529.9 M / 193.0 M | 151 | Needed for `prepare_cached`; its one dependency, `hashbrown` 0.17, is already locked (0.17.2) |
| `fallible-iterator` | 0.3.0, 2023-05-22 | MIT/Apache-2.0 | 414.3 M / 146.7 M | 179 | Required by `rusqlite`; new to the lock. Old but stable |
| `fallible-streaming-iterator` | 0.1.9, 2018-05-02 | MIT/Apache-2.0 | 213.0 M / 90.2 M | 53 | Required by `rusqlite`; new to the lock |
| `pkg-config`, `vcpkg` | 0.3.34, 0.2.15 | MIT OR Apache-2.0; MIT/Apache-2.0 | 1,099 M; 687 M | 1,317; 140 | Build-dependencies of `libsqlite3-sys` through its default feature `min_sqlite_version_3_45_3`, which `rusqlite` does not switch off. Compiled, not run, when `bundled` is on |
| `cc` | 1.13.0 (locked) | (locked) | | | `bundled` needs it; already in the lock for CXX-Qt |
| `bitflags`, `smallvec` | locked | | | | Required by `rusqlite`; already in the lock |
| `sqlx` | 0.9.1, 2026-11-18 | MIT OR Apache-2.0 | 221.9 M / 73.2 M | | Rejected: decided (async, query macros) |
| `diesel` | 2.4.1, 2026-12-04 | MIT OR Apache-2.0 | 51.9 M / 15.2 M | | Rejected: decided |
| `r2d2_sqlite` | 0.38.0, 2026-11-30 | MIT | 9.9 M / 2.6 M | | A pool; not needed for one writer and a few readers (§3.4) |
| `deadpool-sqlite` | 0.15.0, 2026-12-02 | MIT OR Apache-2.0 | 0.9 M / 0.2 M | | Async; rejected: decided |
| `libsql` | 0.10.0, 2026-10-13 | MIT | 3.0 M / 0.9 M | | A fork with other aims; rejected: decided SQLite |
| `turso` | 0.8.4, 2026-12-14 | MIT | 2.2 M / 1.2 M | | A rewrite in Rust, young; rejected: decided SQLite |

`rusqlite` has `unsafe` (544 occurrences of the word in `src/`, counted today); it is a binding
over C, and the store forbids `unsafe` in its own code, which it does not need. Windows: the README
(line 122 of `rusqlite-0.44.0/README.md`) names `bundled` as the good option "where linking to
SQLite is complicated, such as Windows"; with `vcpkg` as the alternative.

Notable users of `rusqlite`, from the reverse-dependency list and the projects' manifests:
`cargo`, `rustyline`, `hickory-server`, Deno (`deno_webstorage`, `denokv_sqlite`, `deno_cache`),
`matrix-sdk-sqlite` (Matrix Rust SDK, `rusqlite` 0.43 with `limits`, `fallible_uint`, `cache`),
`glean-core` (Mozilla), Mozilla's `application-services`, Delta Chat's core (`rusqlite` 0.43,
with SQLCipher), `refinery`, `rusqlite_migration`, `tokio-rusqlite`. Zed uses `libsqlite3-sys`
directly under its own `sqlez` crate (`crates/sqlez/Cargo.toml`, line 19).

### 2.2 `rusqlite` features

Read from `rusqlite-0.44.0/Cargo.toml` (`[features]`) and `README.md`, unpacked from the crate
file. "New crates" counts only what this feature adds beyond the base set.

| Feature | What it brings | New crates | Needed? |
| --- | --- | --- | --- |
| `bundled` | `libsqlite3-sys/bundled` (`cc`, the 9.8 MB `sqlite3.c`, pre-made bindings), `modern_sqlite` | `cc` (locked) | **Yes** |
| `cache` (default) | `prepare_cached`, an LRU of 16 statements per connection (`STATEMENT_CACHE_DEFAULT_CAPACITY`, `lib.rs:161`) | `hashlink` | **Yes**; the store's SQL is fixed text |
| `collation` | `create_collation`, `collation_needed`, `remove_collation` | none | **Yes** |
| `ffi-sqlite-wasm-rs` (default) | `libsqlite3-sys/bundled-wasm`; acts on wasm only | none on our targets | Off with `default-features = false` |
| `limits` | `Connection::limit` and `set_limit`; `Limit` has `SQLITE_LIMIT_CTES` (3.55) | none | Recommended, §3.10 |
| `extra_check` | `execute` fails for a read-only statement with columns | none | Optional guard |
| `fallible_uint` | `ToSql` and `FromSql` for `u64`, `NonZeroU64`, `usize` when at most `i64::MAX` | none | Optional |
| `hooks` (implies `wal`) | commit, rollback and update hooks, `wal_hook` | none | **No**, §3.7 |
| `wal` | `rusqlite::wal` module (`lib.rs:150`) | none | No |
| `preupdate_hook`, `session` | pre-update hook; changeset and patchset. Both force `buildtime_bindgen` | `bindgen`, needs libclang | **No** |
| `backup` | online backup API | none | No; `VACUUM INTO` does the job (§3.8) |
| `serialize` | `sqlite3_serialize`: a whole database as bytes in memory | none | No |
| `functions`, `window` | Rust closures as SQL functions | none | No; custom functions also need `trusted_schema` thought |
| `vtab`, `series`, `csvtab`, `array` | virtual tables in Rust | `csv` for `csvtab` | No |
| `blob` | `Read`, `Write`, `Seek` on a BLOB | none | No (blobs are files, stage 16) |
| `trace` | trace and profile callbacks | none | Later, if a statement-timing log is wanted; SQL text is private data (rule 10) |
| `unlock_notify` | compiles `SQLITE_ENABLE_UNLOCK_NOTIFY` | none | No (shared cache only) |
| `column_decltype`, `column_metadata` | declared types, column origin | none | No |
| `load_extension`, `loadable_extension` | load C extensions | none | No: a security surface for no use |
| `time`, `jiff`, `chrono` (deprecated in 0.44), `uuid`, `url`, `serde_json`, `i128_blob` | `ToSql` and `FromSql` for those types | the named crate | No: the domain has its own `Timestamp`; times are stored as integers |
| `bundled-full`, `modern-full` | everything above (list in `Cargo.toml`) | many | No |
| `bundled-windows` | `libsqlite3-sys/bundled-windows`: bundled on Windows targets only | `cc` | Not needed; `bundled` is on everywhere |
| `sqlcipher`, `bundled-sqlcipher*` | SQLCipher, needs a crypto library | `sqlcipher-src`, OpenSSL | No: decided, the OS encrypts the disk |
| `buildtime_bindgen` | runs `bindgen` at build time | `bindgen` (libclang) | No |

Dependencies, from the manifest. With `default-features = false` and `bundled`, `cache`,
`collation`: `rusqlite` needs `bitflags`, `fallible-iterator`, `fallible-streaming-iterator`,
`hashlink`, `libsqlite3-sys`, `smallvec`; `libsqlite3-sys` needs, at build time only, `cc`,
`pkg-config`, `vcpkg`. New to the lock: seven crates (`rusqlite`, `libsqlite3-sys`, `hashlink`,
`fallible-iterator`, `fallible-streaming-iterator`, `pkg-config`, `vcpkg`). Stage 1's probe counted
nine for 0.43.0; I have not re-resolved (no build allowed); `cargo tree` would settle it. Without
`cache` the set drops `hashlink`; the `bundled` feature adds only `cc`, which is locked.

### 2.3 Settings, techniques and rivals (summary)

| Need | Candidates | Verdict |
| --- | --- | --- |
| Journal | WAL; rollback (`DELETE`, `TRUNCATE`) | WAL (§3.1) |
| Durability | `synchronous` FULL; NORMAL; per-batch downgrade | FULL (§3.2) |
| macOS flush | `fullfsync`, `checkpoint_fullfsync`; leave off | checkpoint on, commit off (§3.3) |
| Readers | pool crate; hand-made fixed set | hand-made (§3.4) |
| Reader mode | `SQLITE_OPEN_READ_ONLY`; `query_only` | `READ_ONLY` (§3.5) |
| Change tracking | update hook; pre-update hook; session; explicit change set in Rust | explicit (§3.7) |
| Consistent copy | online backup API; `VACUUM INTO`; `serialize`; copy the files | `VACUUM INTO` (§3.8) |
| Display order | registered collation; sort-key column | collation + stamp; fallback sort key (§3.9) |
| Hostile input | `limits`; compile-time `SQLITE_MAX_*`; defensive mode | `limits` + defensive (§3.10) |

## 3. Reasoning per decision

### 3.1 Journal mode: WAL

Source: `https://sqlite.org/wal.html` (read today).

For: writers do not block readers and readers do not block writers; one writer at a time; fewer
`fsync` calls; "WAL is significantly faster in most scenarios". That is the architecture's model
(§8: one writer, many readers that see only committed states). A reader keeps an "end mark" for
the length of its transaction and sees one point in time (section 2.2 of the page).

Against, from the same page: all processes must be on one host (no network file system); no
`page_size` change after entering WAL; a `-wal` and a `-shm` file beside the database, which must
travel with it if the database is copied (a database separated from its WAL "might be corrupted
or lose committed transactions"); checkpointing is a thing to mind; "WAL works best with smaller
transactions" (over about 100 MB rollback may be faster; since 3.11 large transactions are as
efficient). The million-message loader must therefore commit in batches (a batch size to be
measured), not one transaction.

The strongest alternative is `journal_mode=TRUNCATE` or `DELETE`: one file to copy, works on
a network file system, no checkpoint. It loses reader and writer concurrency, which §9 needs.

Sketch (the writer, once, at creation; set `page_size` first because it cannot change in WAL):

```sql
PRAGMA page_size = 4096;
PRAGMA auto_vacuum = INCREMENTAL;
PRAGMA journal_mode = WAL;   -- returns the new mode; refuse to go on unless it is 'wal'
```

In `rusqlite`, `pragma_update_and_check` returns the answer. If the answer is not `wal` (a file
system without shared memory, for instance), refuse with a typed error. WAL mode persists in the
file (section 3.3 of the page), so readers set nothing.

### 3.2 `synchronous`: FULL for the writer

Source: `https://sqlite.org/pragma.html#pragma_synchronous` and the compile-options page.

What each loses on power failure, in SQLite's words: in WAL mode **NORMAL** "is always
consistent ... but WAL mode does lose durability. A transaction committed in WAL mode with
synchronous=NORMAL might roll back following a power loss or system crash." The database is not
corrupted. **FULL** is "atomic, consistent, isolated, and durable (ACID) in WAL mode": the WAL
is synced at every commit. Transactions are durable across an application crash whatever the
setting. "EXTRA" is the same as FULL in WAL mode. The documentation recommends NORMAL for WAL
("best balance ... for most applications") and its list of recommended compile-time options sets
`SQLITE_DEFAULT_WAL_SYNCHRONOUS=1` (NORMAL). The bundled build does not set it, so the default
is FULL (`DEFAULT_SYNCHRONOUS` 2; verified in `sqlite3.c` lines 18775 to 18778).

What decides it here: ARCHITECTURE §8 treats local-only data (outbox, unsent drafts, settings) as
irreplaceable. A draft saved a second before a power cut is lost under NORMAL. Server-held data
is rebuildable, and a lost cursor commits and rolls back together with its changes, so it costs
a repeated sync, not a wrong state. FULL costs one WAL sync per commit, which is small beside the
batch size the loader uses. Firefox, Mailspring, Zed, Akonadi and Delta Chat all chose NORMAL
(§3.11), but all of them have rebuildable data or accept the loss; `matrix-sdk-sqlite` defaults to
FULL and lets the caller lower it (`mx_lib.rs` of its crate).

The strongest alternative: NORMAL, plus one FULL commit after each local-only write. `synchronous`
may be changed between transactions on one connection, so a `Writer` could run server-held
batches at NORMAL and local-only commits at FULL. I would not start there ("smallest design");
measure the loader and the sync engine under FULL first, and lower the one batch path only if it
is bound by `fsync`.

### 3.3 macOS: what `fsync` promises, `F_FULLFSYNC`, Apple's SQLite

Apple's `fsync(2)` page (`developer.apple.com/library/archive/.../man2/fsync.2.html`, read today):
`fsync` moves data "from the host to the drive", but "the drive itself may not physically write
the data ... for quite some time and it may be written in an out-of-order sequence. ... if the
drive loses power or the OS crashes, the application may find that only some or none of their
data was written." "This is not a theoretical edge case." For "applications, such as databases,
that require a strict ordering of writes" Apple points to `F_FULLFSYNC`. The local `man fcntl`
(macOS 26.7.3, run today) says `F_FULLFSYNC` "asks the drive to flush all buffered data to the
permanent storage device", drains the device queue, and is implemented on HFS, FAT, UDF and APFS;
it "may take" a long time. `F_BARRIERFSYNC` exists too (an ordering barrier without a flush);
SQLite does not use it (no occurrence in `sqlite3.c`).

SQLite: `PRAGMA fullfsync` ("Only Mac OS X supports F_FULLFSYNC"; default off) makes every sync a
`F_FULLFSYNC`; `PRAGMA checkpoint_fullfsync` does so for checkpoints only (default off). In
`os_unix.c` (lines 45665 to 45745 of the bundled `sqlite3.c`) a failed `F_FULLFSYNC` falls back
to `fsync`.

So on macOS, `synchronous=FULL` alone orders the writes in the operating system but does not
make a commit durable across a power cut, and does not stop the drive reordering the WAL writes
and the database writes of a checkpoint. **Apple's own SQLite** (`/usr/bin/sqlite3`, version
3.51.0 on macOS 26.7.3; `PRAGMA compile_options`, run today) is built with `DEFAULT_CKPTFULLFSYNC`
(`PRAGMA checkpoint_fullfsync` returns 1, `fullfsync` returns 0), `DEFAULT_SYNCHRONOUS=2`,
`DEFAULT_WAL_SYNCHRONOUS=1`, `DEFAULT_JOURNAL_SIZE_LIMIT=32768`, `THREADSAFE=2`,
`OMIT_LOAD_EXTENSION`, `DQS=3` and `ENABLE_PREUPDATE_HOOK`/`ENABLE_SESSION`. That is: Apple
protects the integrity of checkpoints, and does not pay for a flush at every commit. (Whether the
shared library in the dyld cache equals this command line tool is not shown; they are normally the
same build, recalled.)

Recommendation: `checkpoint_fullfsync=ON` (cheap: checkpoints are rare; protects against
corruption), `fullfsync=OFF` (a commit is as durable as `fsync` is on macOS). Accept and record
the gap in `docs/PLATFORMS.md` (rule 24); it is the developer's call under rule 20's
"gap goes to the developer first". The strongest alternative is `fullfsync=ON`, which gives the
durability FULL promises on Linux, at a per-commit cost that I have not measured (only a
measurement can say: run the loader's batch commit and a single-row commit with each setting on
the Apple SSD). Both pragmas are no-ops off macOS, so one code path serves all platforms.

**Linux** (recalled, not checked this session): on ext4, XFS and Btrfs a successful `fsync`
flushes the drive's write cache unless the file system is mounted `nobarrier` or the drive lies;
SQLite's docs say it "assumes" the flush works (`atomiccommit.html`, section 2) and how to
find out a drive lies is in `howtocorrupt.html` (section 3). The bundled build does not define
`HAVE_FDATASYNC`, so SQLite uses `fsync` throughout (`sqlite3.c` lines 45651 to 45657: "We do not
trust systems to provide a working fdatasync()"). No Linux-specific pragma is needed.

### 3.4 One writer, many readers; no pool crate

`rusqlite::Connection` (read at `src/lib.rs:329-337`): it holds `db: RefCell<InnerConnection>` and
`unsafe impl Send for Connection {}`. So it is `Send` (it may move to the writer thread) and, by
the `RefCell`, not `Sync` (it cannot be shared by reference between threads). The default open
flags are `READ_WRITE | CREATE | NO_MUTEX | URI` (`lib.rs:1298`). `NO_MUTEX` is SQLite's
"multi-thread" mode: legal as long as no connection is used by two threads at once
(`c3ref/open.html`), which `Send` and not `Sync` enforce at compile time. The bundled library is
built `THREADSAFE=1`, which allows that mode.

Making the write handle uncopyable needs nothing special: a struct with the `Connection` as a
private field and no `Clone` or `Copy`. `Connection::transaction(&mut self)` takes `&mut`, so
two write transactions cannot overlap in safe code; `Transaction` rolls back on drop by default
(`transaction.rs`). A sketch:

```rust
pub struct Writer { conn: rusqlite::Connection }   // no Clone, no Copy
impl Writer {
    pub fn commit_with<T>(&mut self, f: impl FnOnce(&Tx<'_>) -> Result<T, StoreError>)
        -> Result<T, StoreError> { /* BEGIN IMMEDIATE, f, COMMIT, publish the change set */ }
}
```

Readers: a fixed, small set of read-only connections, each `Send`, held in a `Vec` behind a mutex
or handed out through a channel, written by hand (Delta Chat's `Pool` is 3 connections with a
semaphore; `matrix-sdk-sqlite` sizes its pool to the number of physical CPUs). `r2d2_sqlite`
(9.9 M downloads) would do the same and adds the `r2d2` crate and a thread pool; the store has
no use for its health checks or growth. Strongest alternative: `r2d2_sqlite`; its cost is two
more crates and a lifecycle owned by someone else's thread. Close the readers before the writer is
dropped, so that the writer is the last connection: "an automatic checkpoint also runs when the
last database connection on a database file closes" and a read-only connection cannot
checkpoint.

`BEGIN IMMEDIATE` for every write (`TransactionBehavior::Immediate`, or
`set_transaction_behavior`). SQLite: IMMEDIATE "starts a write transaction immediately"; it may
fail `SQLITE_BUSY` if another connection holds the write lock, and EXCLUSIVE equals IMMEDIATE in
WAL mode (`lang_transaction.html`, section 2.2). With one writer connection it never contends;
it matters the day another process writes (§4.1). A DEFERRED transaction that reads first and
writes later can fail with `SQLITE_BUSY_SNAPSHOT` ("tries to promote a read transaction into a
write transaction but finds that another database connection has already written", `rescode.html`);
IMMEDIATE avoids it.

### 3.5 Readers: `SQLITE_OPEN_READ_ONLY` against `query_only`

`SQLITE_OPEN_READ_ONLY` makes the connection read-only for good; no SQL can change it, and
`sqlite3_db_readonly` says so. `PRAGMA query_only` "prevents data changes ... However, the database
is not truly read-only. You can still run a checkpoint or a COMMIT" and it can be turned off by
SQL (`pragma.html`). Delta Chat uses `query_only` on pooled connections that can be turned into
the writer; we do not need that, because the writer is a different type.

Costs of `READ_ONLY` under WAL (`wal.html`, sections 1 and 5; `rescode.html`): the process still
needs write access to the `-shm` file or to the directory (it has both); a read-only connection
cannot run WAL recovery, and fails with `SQLITE_READONLY_RECOVERY` if the database "needs to be
recovered and recovery requires write access". So the writer opens first and recovers; readers
open after it. Readers cannot checkpoint, run `ANALYZE`, `PRAGMA optimize` or change a pragma
that writes; none of that is theirs.

Recommendation: `READ_ONLY | NO_MUTEX`, with `query_only` not needed. Strongest alternative:
read-write connections with `query_only=1`; costs: the type no longer proves a reader cannot write.

### 3.6 How a reader sees "only committed states"; a snapshot over several statements

Isolation is serialisable between connections; shared cache is off (`SQLITE_OPEN_SHARED_CACHE` is
not in the defaults, and `read_uncommitted` matters only with shared cache: `pragma.html`). In WAL
mode a read transaction "remembers the location of the last valid commit record" and "is
unchanged for the duration of the transaction" (`wal.html`, section 2.2), so a reader sees one
committed state. A single statement is already atomic that way. For several statements, wrap
them in one transaction:

```rust
let tx = reader.transaction()?;          // BEGIN DEFERRED: nothing is read yet
let a = tx.prepare_cached(Q1)?.query_map(..)?;   // the snapshot starts here, at the first read
let b = tx.prepare_cached(Q2)?.query_map(..)?;   // same snapshot
drop(tx);                                // ends the read; release it promptly
```

`BEGIN DEFERRED` "does not actually start until the database is first accessed"; the first
`SELECT` starts the read transaction. A reader never writes, so it cannot meet
`SQLITE_BUSY_SNAPSHOT`. A reader can still see `SQLITE_BUSY` in the rare cases `wal.html`
section 9 lists (another connection in exclusive locking mode; the last connection closing; crash
recovery); the busy timeout covers those. `Connection::transaction` needs `&mut Connection`;
rusqlite's `Transaction` rolls back on drop.

### 3.7 Change tracking: do not use the hooks

`hooks` gives `update_hook`, `commit_hook`, `rollback_hook`. The update hook
(`c3ref/update_hook.html`) fires per row with table name and rowid, but "is not invoked when WITHOUT ROWID tables are
modified", "when conflicting rows are deleted because of an ON CONFLICT REPLACE clause", nor "when
rows are deleted using the truncate optimization", and it may not touch the connection. It gives
no entity kind, no created-or-updated distinction for an upsert, and no identifiers of cascaded
rows. `preupdate_hook` and `session` give more (old and new values, changesets) but force
`buildtime_bindgen`, which needs libclang on every platform. The domain's `ChangeSet` (per kind:
created, updated, destroyed identifiers, delivered in commit order) is a domain value, and the
store knows what it wrote; build it in Rust inside the transaction and publish it after `COMMIT`
returns `Ok`. Strongest alternative: `session` (SQLite's own changeset record); costs libclang, no
domain meaning, and a second description of the same change. Rejected.

### 3.8 A consistent copy, and the backup

`VACUUM INTO 'file'` (`lang_vacuum.html`, section 2.1) is "transactional in the sense that the
generated output database is a consistent snapshot", runs as a read on the source (so a reader
connection can run it; "VACUUM (but not VACUUM INTO) is a write operation"), purges deleted
content, and syncs the output when `synchronous` is NORMAL or FULL. The target "must not
previously exist, or else it must be an empty file", so pre-create it with mode 0600 (ST-02).
The online backup API (`backup` feature, `rusqlite::backup`) copies page by page, uses fewer CPU
cycles and can be incremental, but a write by another connection during the copy can restart it
("may never finish", `backup.html`). `serialize` holds the whole database in memory: at a million
messages that is gigabytes. Copying the three files by hand is unsafe unless nothing is open
(`wal.html`, section 4). Recommendation: no `backup` feature; `VACUUM INTO` when a copy is asked
for. Note the local-only class: a copy for support or migration is of the whole file, both
classes.

### 3.9 Collation for display order

Facts, verified:

- `rusqlite` `collation` feature: `Connection::create_collation(name, Fn(&str, &str) -> Ordering +
  Send + 'static)`, registered with `SQLITE_UTF8` (`collation.rs`). It passes text through
  `String::from_utf8_lossy`, and **a panic in the closure is caught and turned into `-1`**
  (`return -1; // FIXME How ?`). SQLite says an inconsistent collation makes its "behavior ...
  undefined" (`c3ref/create_collation.html`). So a panicking comparison silently damages an index
  instead of stopping the program (P11). `icu_collator`'s compare does not panic as far as I can
  see, but I did not audit it.
- SQLite's rule: "A collating function must always return the same answer given the same inputs"
  and must be a total order. Indexes store entries in the collation's order. `REINDEX` "is useful
  when the definition of a collation sequence has changed" and `REINDEX collation-name` rebuilds
  every index that uses it (`lang_reindex.html`). Until then, an index built under the old order
  is wrong for the new comparison: lookups and ordered scans can miss or misplace rows, and
  `PRAGMA integrity_check` ("table or index entries that are out of sequence") reports it. The
  table rows stay intact. I did not run an experiment; the effect on lookups is my reading of
  the rule (recalled reasoning). A `REINDEX` of a `UNIQUE` index on a collated column can fail if
  two values that were different are now equal: never put `UNIQUE` or a key on a collated column.
  Equality is `MatchKey`'s job (`docs/Data.md` rule 17).
- A connection that has not registered the collation cannot run any statement that uses it ("no
  such collation sequence"); each of the writer and every reader must register it, the CLI
  and ad-hoc tools (`sqlite3`) cannot read ordered data.
- `icu_collator` 2.4.1 (read from the unpacked crate): `Collator::write_sort_key_to` exists
  (`comparison.rs:1871`), the sink trait is unstable but implemented for `Vec<u8>`. Its own
  warning (lines 1842 to 1850): "Sort keys, if stored durably, should be presumed to be invalidated
  by a CLDR update, a new version of Unicode, or an update to the ICU4X code" and one "should not
  expect ICU4X to support ... an older, frozen copy of the sort key generation algorithm". It adds
  that generating a key "is expensive relative to comparison". So a sort key column and a
  collated index have the same weakness: a new `icu_collator` release can change the order.
- Locale: a collator built for the user's locale changes the order when the user changes locale.
  An index needs an order that does not move. Use the root locale (`und`) at a fixed strength for
  anything stored in an index; a locale-tailored order, if wanted, is for small lists and is not
  indexed.

Design (needed whichever way):

1. A row in a `meta` table with the collation's identity: the `icu_collator` version, its
   strength and options, and a constant the store bumps by hand. Compute it at build time or from
   a constant plus `Cargo.lock`'s version through the build script; a test fails if the compiled
   data changes without the constant (a golden list of strings and their order).
2. At open, the writer compares the stamp with the running collation. If different: in one
   transaction, `REINDEX zganda_display` (or recompute the key columns), then write the stamp.
   Readers are opened after.
3. Readers refuse to open if the stamp differs (the writer has not rebuilt yet).

**Option A, a registered collation** (the contract's choice): `CREATE INDEX ... (name COLLATE
zganda_display)`, `ORDER BY name COLLATE zganda_display`, keyset paging `(name COLLATE ..., id)`.
For: no duplicated text, the index orders correctly under any query. Against: every index
comparison calls into Rust (the cost per insert and per `REINDEX` is for the benchmark to show);
every connection must register it; ad-hoc tools fail on collated columns; the panic mapping above.

**Option B, a sort-key column**: `name_key BLOB NOT NULL`, computed in Rust when a row is written,
indexed with the default `BINARY` collation (a `memcmp`), `ORDER BY name_key, id`. For: no
registration, no callback, every SQLite tool works, readers are simpler, and index order never
depends on code. Against: a second copy of each name (a key is not shorter than its text), the
write path must always compute the key (one place, the row mapping; a forgotten key is a bug the
type system can prevent only if the insert takes a `SortKey` newtype), and the same stamp and
rebuild (an `UPDATE` of every row, then index rebuild; at a million rows seconds to a minute, to
be measured).

Recommendation: A, as the stage contract and the stage-1 research say, with the stamp. Add the
decision rule: if the million-message loader, with its collated indexes in place, is more than a
stated factor slower than without them (the benchmark record decides the factor), or `REINDEX`
exceeds a bound, switch the message-list sort columns to option B and keep A for mailbox and
contact names, which are few. Which message columns need display order (subject, sender?) is a
stage 8 question; mailboxes, names and keywords are small and A costs nothing there. This is a
call for the developer, because B removes a registered callback from the architecture.

### 3.10 Hostile input and the connection's hardening

The store's SQL is fixed text with bound parameters (ST-05), so the attacker's reach is the
values: sizes, text, and what a stored value does later. Verified sources: `security.html`,
`c3ref/c_dbconfig_defensive.html`, `limits.html`, `releaselog/current.html`.

- **`SQLITE_DBCONFIG_DEFENSIVE` on.** It disables `writable_schema`, `journal_mode=OFF`,
  `schema_version=`, writes to `sqlite_dbpage` and direct writes to shadow tables. The store uses
  none; it costs nothing. rusqlite 0.44 has `DbConfig::SQLITE_DBCONFIG_DEFENSIVE` (`config.rs:38`)
  and `set_db_config`.
- **`trusted_schema=OFF`.** "All applications are encouraged to switch this setting off on every
  database connection as soon as that connection is opened." Without custom SQL functions or
  virtual tables it changes nothing today and keeps a future function from being run by a
  planted trigger. Via `PRAGMA` or `DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA`.
- **Double-quoted strings off.** `DbConfig::SQLITE_DBCONFIG_DQS_DML` and `_DDL` set to `false` (the
  bundled build leaves DQS at its default; `SQLITE_DQS=0` is the first recommended compile option).
  Delta Chat does exactly this at run time. A misspelt column name then fails instead of
  becoming a string literal.
- **Limits.** With `limits`: lower `SQLITE_LIMIT_LENGTH` (default one billion bytes) to the
  largest value the domain admits, so a larger value is refused where it is bound (0.44.0
  "respects `SQLITE_LIMIT_LENGTH` where possible", release notes). `SQLITE_LIMIT_VARIABLE_NUMBER`
  bounds batch inserts. 3.55 adds `SQLITE_LIMIT_CTES` and `PARSER_DEPTH`, `SCHEMA`,
  `TRIGGER_STEPS` came in 3.53 and 3.54; they guard hostile SQL, which the store never takes.
  Strongest alternative: compile-time `SQLITE_MAX_LENGTH` through `LIBSQLITE3_FLAGS`; it needs
  a build knob and is less visible. `limits` is a small, dependency-free choice.
- **`cell_size_check`, `quick_check` at open, `mmap_size`.** The security page lists these as
  extra layers "when particularly sensitive"; the file is in the user's own directory (own
  server trusted, security within reason). `cell_size_check` is a small extra cost per page read:
  leave off. `quick_check` is O(N) over a million messages: do not run it at every start; run it
  in tests, in a `doctor` command, and after a detected unclean shutdown (a measurement says how
  long it takes). `mmap_size=0` is both the default and the security page's advice.
- **`mmap_size`.** `mmap.html`: "An I/O error on a memory-mapped file cannot be caught ... causes
  a signal which, if not caught by the application, results in a program crash", and buggy
  unified-buffer-cache systems "can lead to corrupt databases". Leave at 0; revisit only with a
  measurement.
- **`secure_delete`.** Off by default; `ON` zeroes freed content, `FAST` does so only when no
  extra I/O is needed. The threat model has no reader of freed pages other than the same user, and
  the OS encrypts the disk. Delta Chat turns it on; Firefox, Mailspring and Zed do not. Leave off;
  `FAST` is the cheap choice if the developer wants it.
- **`cache_size`.** Default -2000 (2 MB per connection). Others chose: Panorama -200000 (200 MB,
  one connection), Akonadi 100000 pages, Mailspring 10000 pages, matrix-sdk-sqlite 2 MB. The cache
  is per connection, so memory is `cache_size × (readers + 1)` (P12: bounded). Start low and take
  the number from the million-message benchmark.
- **`temp_store`.** The default (file) keeps temp files in `SQLITE_TMPDIR`, `TMPDIR` or `/var/tmp`
  and creates them mode 0600 (`findCreateFileMode`, `sqlite3.c:48417`), so ST-02 holds. `MEMORY`
  (Firefox, Akonadi, Delta Chat) avoids the files but makes a large sort or index build use
  unbounded memory. I would keep the default; strongest alternative `MEMORY` plus
  `soft_heap_limit` (Delta Chat sets 8 MiB). A measurement of the biggest index build decides.
- **`foreign_keys=ON`** on every connection. The bundled build sets the default to ON, but the
  documentation says not to depend on the default. `PRAGMA foreign_keys` is a no-op inside a
  transaction, so a migration that rebuilds a table (the documented 12-step `ALTER`) runs
  with it off outside the transaction and finishes with `PRAGMA foreign_key_check`.

### 3.11 What comparable programs do

Read from source today unless marked.

| Program | Journal, synchronous | Writer and readers | A newer database |
| --- | --- | --- | --- |
| Delta Chat core (`src/sql.rs`, `sql/pool.rs`) | WAL; NORMAL ("Default synchronous=FULL is much slower. NORMAL is sufficient for WAL mode") | Pool of 3 connections; a write mutex allows one `query_only=0` connection, the rest are `query_only=1`; `busy_timeout` 0 (60 s on iOS); `foreign_keys`, `secure_delete`, `temp_store=memory`, `auto_vacuum=INCREMENTAL`, DQS off; manual `wal_checkpoint` to truncate, because of "checkpoint starvations ... a WAL file bigger than 200M" | Not found by search of `sql.rs` and `migrations.rs`; the version is a number in a config table (`DBVERSION` 68) |
| Mozilla `application-services` `sql-support` (`open_database.rs`) | WAL set by each component's `prepare` | One writable connection opens first and migrates inside a `BEGIN IMMEDIATE`; read-only connections (`SQLITE_OPEN_READ_ONLY`) only assert the version matches | **Refuses**: `current_version > END_VERSION` returns `Error::IncompatibleVersion` and a test proves the file is left alone ("we don't delete the database file when the schema is newer"). `user_version` holds the number. Corrupt files are deleted and recreated (a rebuildable cache) |
| Firefox Places (`Database.cpp`, `mozStorageConnection.cpp`) | WAL; `synchronous=NORMAL` set for every connection ("Normal is the suggested value for WAL journals"); `wal_autocheckpoint` about 2 MB of pages; `journal_size_limit` 4 MB; falls back to `TRUNCATE` + `FULL` if WAL fails | One main connection plus async connections; exclusive-locking VFS by default; `busy_timeout` 100 ms; `foreign_keys`, `temp_store=MEMORY`, `auto_vacuum=INCREMENTAL`; `PRAGMA optimize(0x12)` at the end of startup; installs an ICU collation on each connection (`AppCollator::InstallCallbacks`) | Does not refuse: "The only thing we will do for downgrades is setting back the schema version, so that next upgrades will run again the migration step" |
| Thunderbird Panorama (`mailnews/db/panorama`, still behind a preference) | WAL at creation; `synchronous` is mozStorage's NORMAL | One shared connection (mozStorage); `cache_size=-200000`; `foreign_keys=ON`; `PRAGMA optimize` at shutdown | No version check found in `DatabaseCore.cpp` (development code) |
| Zed (`crates/sqlez`, `crates/db`) | WAL; NORMAL; `busy_timeout=500`; `foreign_keys` | Own wrapper over `libsqlite3-sys`; a per-file write queue on one thread; a connection per thread for reads; migrations with `foreign_keys` off | Not examined |
| Akonadi (KDE, `dbconfigsqlite.cpp`) | WAL (checks the reply); `synchronous=1`; `page_size=4096`; `cache_size=100000` pages; `temp_store=MEMORY`; `foreign_keys` | Qt SQL connections; the default back end is MySQL or MariaDB and SQLite is the fallback (`dbconfig.cpp`) | Not examined |
| KDE Sink (Kube) | LMDB, not SQLite: "Key-Value store instead of relational" (KDE community wiki, 2018, outdated) | One synchroniser process per source writes; clients read | |
| Mailspring (`Mailspring-Sync/MailStore.cpp`) | WAL; `synchronous=NORMAL`; `page_size=4096`; `cache_size=10000`; `journal_size_limit=64 MiB` | The sync engine writes; the Electron client is read-only (`CLAUDE.md` of the client repository); `user_version` migrations | Migrates up from `user_version`; no refusal seen |
| `matrix-sdk-sqlite` (`rusqlite` 0.43) | `synchronous` configurable, default FULL; `journal_size_limit` 10 MB; `cache_size` 2 MB | `deadpool` pool sized to physical CPUs; incremental auto-vacuum opt-in | Not examined |
| Apple Mail | WAL: the `Envelope Index` file is accompanied by `-wal` and `-shm` (third-party pages, 2026: `kb.macfor.io`, `macmister.com`) | Not public | The index is a rebuildable cache: Mail "stores its primary copy of your message data elsewhere" (`c-command.com`, SpamSieve manual) |

What the table shows: every program here uses WAL. Of those whose `synchronous` I read, Delta Chat,
Firefox, Panorama (through mozStorage), Zed, Akonadi and Mailspring use NORMAL; `matrix-sdk-sqlite`
defaults to FULL and lets the caller change it. Most keep the schema number in `user_version` or a
config row; only `application-services` demonstrably refuses a newer database. Two found the
checkpoint starvation themselves (Delta Chat's comment, Mailspring's `journal_size_limit` comment).

### 3.12 The remaining pragmas, each in a line

- `wal_autocheckpoint`: default 1000 pages (about 4 MB), always PASSIVE. Keep; write it out so a
  change of default does not move us. A PASSIVE checkpoint "cannot run to completion" while a
  reader holds an old snapshot. `wal.html` section 6: "if a database has many concurrent
  overlapping readers ... no checkpoints will be able to complete and hence the WAL file will grow
  without bound"; avoid it by "reader gaps" and by an occasional `wal_checkpoint(TRUNCATE)`,
  which blocks readers while it runs. The writer should call it when idle (it returns `busy`,
  `log` and `checkpointed` counts; log them as numbers) and at close.
- `journal_size_limit`: default -1 (none): "the WAL file is not truncated following a
  checkpoint"; after a large loader transaction the file keeps its peak size. 64 MiB is
  Mailspring's number; Firefox uses 4 MB, matrix 10 MB, Apple's SQLite 32 KiB. The loader's WAL
  peak decides.
- `application_id` and `user_version`: both are 32-bit header fields; SQLite uses neither
  (`pragma.html`). `application_id` names the file (list in SQLite's `magic.txt`; I have not
  checked whether a number is free); `user_version` is the schema number. After opening, and before
  any write or `journal_mode` change, read both: a non-zero foreign `application_id`, or a
  `user_version` above the program's, is a refusal with a typed error (`application-services`'
  pattern). Writing `user_version` inside the migration's transaction makes number and schema
  commit together (recalled: the header is page 1, which is journalled with the transaction;
  the "stop the writer at every step" tests will show it).
- `auto_vacuum`: only changeable before the first table (or with a full `VACUUM`); `INCREMENTAL`
  keeps the ability to give space back after an account is removed without a long full
  `VACUUM`; Firefox, Delta Chat, `application-services` and `matrix-sdk-sqlite` chose it. The
  strongest alternative, `NONE` (the default), has less file overhead. It is a door that closes
  with the first schema: decide it now.
- `page_size`: default 4096 since 3.12; "assigned ... based on platform and filesystem". Pin it. A
  larger page (8 or 16 KiB) may help at a million rows: a measurement, not a guess, and it has to
  be chosen before the first table and cannot change in WAL.
- `PRAGMA optimize`: "run `PRAGMA optimize=0x10002` when the connection first opens, then run
  `PRAGMA optimize` ... once per day"; and "after schema changes, especially CREATE INDEX". It can
  run `ANALYZE`, so it is a write: writer only. STAT4 is compiled in by the bundled build.
- `integrity_check`, `quick_check`: `quick_check` is O(N), `integrity_check` O(N log N). 3.55
  makes both faster and finer (partial-index surplus entries; `WITHOUT ROWID` order). Use in
  tests and `doctor`, not at every start.
- `STRICT` (3.37.0): types limited to `INT`, `INTEGER`, `REAL`, `TEXT`, `BLOB`, `ANY`; a value that
  cannot be converted losslessly gives `SQLITE_CONSTRAINT_DATATYPE`. Use it for every table (P3);
  it complements, and does not replace, `CHECK` constraints for closed sets.
- `WITHOUT ROWID`: "likely helpful" for non-integer or composite keys and rows "less than about
  1/20th the size of a database page" (`withoutrowid.html`, section 4); worse for a single
  `INTEGER PRIMARY KEY` and for large rows. Candidates: small link tables, such as
  message-to-keyword.
  The update hook does not see them, which does not matter (§3.7). Start with ordinary tables and
  convert after measuring ("simply not worry about WITHOUT ROWID until near the end").

### 3.13 Compile-time options: what `bundled` sets, and what we would add

`libsqlite3-sys-0.41.0/build.rs`, `build_bundled` (read today): `SQLITE_CORE`,
`SQLITE_DEFAULT_FOREIGN_KEYS=1`, `SQLITE_ENABLE_API_ARMOR`, `_COLUMN_METADATA`, `_DBSTAT_VTAB`,
`_FTS3`, `_FTS3_PARENTHESIS`, `_FTS5`, `_JSON1`, `_LOAD_EXTENSION=1`, `_RTREE`, `_STAT4`,
`SQLITE_SOUNDEX`, `SQLITE_THREADSAFE=1`, `SQLITE_USE_URI`, `HAVE_USLEEP=1`, `HAVE_ISNAN`,
`HAVE_LOCALTIME_R` (not on Windows). Feature-driven: `unlock_notify`, `preupdate_hook`, `session`.
Environment-driven: `SQLITE_MAX_VARIABLE_NUMBER`, `SQLITE_MAX_EXPR_DEPTH`, `SQLITE_MAX_COLUMN`,
and `LIBSQLITE3_FLAGS` (any `-D...` or `SQLITE_...` words, space separated; unknown words panic).
Cargo passes them from `[env]` in `.cargo/config.toml` ("sets additional environment variables
for build scripts", Cargo reference), which does not override a value already in the environment
unless `force = true`. `rerun-if-env-changed` is set for each. If the environment variable
`LIBSQLITE3_SYS_USE_PKG_CONFIG` is set, `libsqlite3-sys` links a system library instead of
building (`build.rs:112`); the gate should make sure it is not.

SQLite's "Recommended Compile-time Options" (`compile.html`, section 2; read today) list
`SQLITE_DQS=0`, `SQLITE_THREADSAFE=0`, `SQLITE_DEFAULT_MEMSTATUS=0`,
`SQLITE_DEFAULT_WAL_SYNCHRONOUS=1`, `SQLITE_LIKE_DOESNT_MATCH_BLOBS`, `SQLITE_MAX_EXPR_DEPTH=0`,
`SQLITE_OMIT_DECLTYPE`, `SQLITE_OMIT_DEPRECATED`, `SQLITE_OMIT_PROGRESS_CALLBACK`,
`SQLITE_OMIT_SHARED_CACHE`, `SQLITE_OMIT_AUTOINIT`, `SQLITE_STRICT_SUBTYPE=1`; together "about 3%
smaller and about 5% fewer CPU cycles ... these options do not make a huge difference".
Verdict, one by one: `THREADSAFE=0` is unusable (several threads); `DEFAULT_WAL_SYNCHRONOUS=1`
contradicts §3.2; `MAX_EXPR_DEPTH=0` removes a guard; `OMIT_DEPRECATED`, `OMIT_DECLTYPE` and
`OMIT_PROGRESS_CALLBACK` can break `rusqlite` code paths (`column_decltype`, `hooks`, which I did
not test); `DQS=0` is done at run time. Net: no flags, and the build stays a plain `bundled`.

Also found, relevant to ST-02: the default file mode is `SQLITE_DEFAULT_FILE_PERMISSIONS 0644`
(`sqlite3.c:42081`). `-DSQLITE_DEFAULT_FILE_PERMISSIONS=0600` through `LIBSQLITE3_FLAGS` is an
alternative to pre-creating the file; I prefer the pre-created file because it also covers
`VACUUM INTO`, is a plain test, and does not depend on a build knob. The `-wal` file takes the main
file's mode (`findCreateFileMode`, `sqlite3.c:48375`); the `-shm` file is opened with
`st_mode & 0777` of the main file (`sqlite3.c:46951`). Both are verified in the bundled 3.55.0
source. Opening with `SQLITE_OPEN_URI` (the `rusqlite` default, and `SQLITE_USE_URI` is compiled
in) treats a path that starts with `file:` as a URI, with parameters such as `modeof=`; always
pass an absolute path from the program, never one built from a message or an account name.

### 3.14 Bundled against system SQLite

Versions (repology API, queried today; macOS from `/usr/bin/sqlite3 --version`):

| System | SQLite | Note |
| --- | --- | --- |
| macOS 26.7.3 | 3.51.0 | has the WAL-reset bug; `OMIT_LOAD_EXTENSION`, `THREADSAFE=2`, `DQS=3` |
| Fedora 45 / 44 / 43 | 3.54.1 / 3.51.2 / 3.50.2 | 44 has the bug |
| Debian 13, Ubuntu 26.04, CentOS Stream 10 | 3.46.1 | no 3.51.3 fix unless the distribution patched it (not checked) |
| Ubuntu 26.10 | 3.53.4 | |
| Arch, Fedora rawhide, Homebrew, Tumbleweed | 3.55.0 | |
| Windows | none we can rely on | `rusqlite` points to `bundled` or `vcpkg` |

SQLite's "WAL-reset bug" section (`wal.html` section 11): a data race "likely present in all
versions from 3.7.0 through 3.51.2", fixed in 3.51.3 (2026-03-13), with backports 3.44.6 and 3.50.7;
"only affects databases in WAL mode when there are two or more database connections open on the
same file ... and when those two connections attempt to write or checkpoint at the same
instant". Our design has one writer and read-only readers, so by SQLite's description it would
rarely meet it; but "unlikely" is not a reason to depend on a library nobody tested against our
SQL and settings.

Why a desktop program would link the system library: smaller binary, security fixes through the
distribution, shared pages. Why not here: five different versions across our platforms; behaviour
(DQS, thread mode, load-extension, default `synchronous`) differs by vendor; no Windows library;
the tests would need to cover each. `bundled` cost: a C compiler (the project already needs one
for CXX-Qt), the compile of a 9.8 MB `sqlite3.c`, and about 1 to 1.5 MB of object code
(recalled). I did not measure build time or binary size. The smallest experiment:
`cargo build -p zganda-store --timings` from cold with `bundled`, then `size` of the test binary
with and without it (against the system library via `LIBSQLITE3_SYS_USE_PKG_CONFIG=1`).

Network file systems: `wal.html` says WAL "does not work over a network filesystem"
because of the shared-memory index; the `useovernet.html` page says the simple remote-database
approach "often leads to various kinds of trouble". A user with a home directory on NFS (a
Linux desktop in an office) will meet this. `journal_mode=WAL` then returns another mode or an
error; the store must read the answer and refuse with a clear error, and say where the data
directory is expected to live. (Locking mode `EXCLUSIVE` would let WAL run without shared
memory, section 8 of `wal.html`, but then readers on other connections get `SQLITE_BUSY`; it does
not fit.)

## 4. Conflicts, pitfalls, measurements, the developer's choices, sources

### 4.1 Where a source argues against a decision or the architecture

1. **WAL and network file systems** (§3.14): a database in the user's home on NFS or SMB cannot use
   WAL. The architecture has no word on it. The store refuses; the developer should confirm.
2. **Long readers starve the checkpoint** (`wal.html` section 6). ARCHITECTURE §9's live views must
   read a page and end the transaction, never hold a cursor or a read transaction between
   updates. Say so in §9, or stage 8's views will grow the WAL without bound on a busy mailbox.
3. **A second process.** Rule 15 puts every capability on the command line. If the CLI is a separate
   process that opens the database to write, it is a second writer: it needs `BEGIN IMMEDIATE`, the
   busy timeout, and the "WAL-reset bug" (3.51.2 and earlier) is exactly the two-writer case. With
   bundled 3.55.0 it is fixed, and either way "the engine holds the only write handle" (§8)
   holds only if the CLI asks the engine, or the engine holds an exclusive lock file.
4. **Zed does not use `rusqlite`.** The brief lists it among programs on `rusqlite`; its `sqlez`
   crate depends on `libsqlite3-sys` directly (`crates/sqlez/Cargo.toml`).
5. **`rusqlite` 0.43.0 is no longer current**: 0.44.0 (2026-12-10) moves the bundled SQLite from
   3.54.1 to 3.55.0 and tightens memory-safety checks. `docs/DEPENDENCIES.md` should name 0.44.0.
6. **`rusqlite`'s collation hides a panic as `-1`** (§3.9). The store itself may not panic, so the
   only source is the comparison inside `icu_collator`; a test of the collation over the fixture
   strings is the guard.
7. **Sort keys or collation both go stale** with `icu_collator` updates; Renovate moves every pin
   (memory: "everything upgradeable"), so a pin move can change the order. The stamp and
   golden test of §3.9 are what keeps an update from silently corrupting an index; the architecture
   should say that an `icu_collator` bump is a schema event.
8. **Rule 2 and `rusqlite`'s own API.** Nothing I read needs `unsafe`, `unwrap`, indexing or `as`
   in the store: `Row::get(0)` takes an index and returns `Result`; `NonZeroU64` needs
   `fallible_uint` or one `i64::try_from`. I did not compile anything against the workspace
   lints; a spike should confirm (for instance that `prepare_cached` and `named_params!` raise
   no `clippy::arithmetic_side_effects` through macros).
9. **ST-02.** SQLite alone creates files with 0644 minus the umask. The pre-created file (§3.13) is
   a requirement, not a nicety, and the tests of modes must also cover the `-wal`, `-shm`, temp
   and `VACUUM INTO` files, and the directory.

### 4.2 Pitfalls

- `PRAGMA journal_mode=WAL` returns the mode as a row; ignoring the answer hides a refusal.
- `PRAGMA foreign_keys` is a no-op inside a transaction (set it before `BEGIN`).
- `page_size` and `auto_vacuum` must be set before the first table; WAL blocks `page_size`.
- `synchronous`, `cache_size`, `journal_size_limit`, `foreign_keys`, `busy_timeout` and the
  `DbConfig` flags belong to the connection, not to the file: set them on each open (the matrix
  crate's comment says the same). `journal_mode=WAL` and the header fields belong to the file.
- Reading the `-wal` or `-shm` files, copying only the main file, or deleting them by hand
  loses commits (`wal.html` section 4). Copy through `VACUUM INTO`.
- A read-only last connection cannot checkpoint or delete the WAL; drop the writer last.
- `busy_timeout`: `rusqlite` sets 5000 ms at open (`inner_connection.rs:91`, documented
  "subject to change"); write it out.
- `Connection::open` with a path that begins `file:` is read as a URI.
- The statement cache keys on the SQL text, 16 entries by default
  (`set_prepared_statement_cache_capacity` changes it); the store's fixed statement set decides
  the capacity. Statements cached on a connection pin its schema; after a migration the writer
  flushes (`flush_prepared_statement_cache`).
- `PRAGMA optimize` and `wal_checkpoint` are writer duties; a reader that calls them fails or
  does nothing.
- Hooks, `trace` and `serialize` read SQL text or data that may be private: rule 10.

### 4.3 What only a build or a measurement can settle

| Question | Smallest experiment |
| --- | --- |
| Build time and binary size of `bundled` | `cargo build --timings`, `size`, cold and warm, on each platform |
| `synchronous=FULL` against NORMAL on the loader and on a single commit | The stage's loader at 1 M messages with batch sizes 1, 100, 10 000; each setting; on macOS also `fullfsync=ON` |
| Cost of a Rust collation in an index | Load 1 M rows into a table with the collated index, and into one with a `BLOB` key index; time `REINDEX` of the first |
| Peak WAL size, and `journal_size_limit` | Run the loader; read `-wal` size and the `wal_checkpoint` row |
| `cache_size` and `page_size` | The read-path benchmark on the million-message fixture with 4 K, 8 K, 16 K and three cache sizes |
| `temp_store` | The biggest index build and sort; peak RSS with FILE and MEMORY |
| `quick_check` and `integrity_check` durations at 1 M | Run both on the fixture |
| Whether `bundled` + `extra_check`, `limits` pass the workspace lints | A spike crate |
| Whether the system `libsqlite3.dylib` on macOS 26.7.3 is the 3.51.0 of the CLI | `otool -L` and a tiny C or Python program against the library |
| Linux `fsync` durability on the two machines' drives | Out of scope: an `fio` or power-cut test; I would not claim it |

### 4.4 The developer's choices

1. `synchronous` FULL or NORMAL (§3.2), and on macOS `fullfsync` (§3.3): durability of a commit
   against speed, and whether to record the gap.
2. Registered collation or a sort-key column, and whether the collation is root-locale or
   locale-tailored (§3.9).
3. `auto_vacuum=INCREMENTAL` against the default, and the page size, because both close with the
   first schema (§3.12).
4. `temp_store`: file against memory (§3.10).
5. `secure_delete`: off, `FAST`, or on (§3.10).
6. Whether to refuse a database on a network file system outright (§3.14), and the `application_id`.
7. Whether `fallible_uint` or a hand-written conversion is used for identifiers (§1).
8. Whether the CLI may open the database itself (§4.1, item 3).

### 4.5 Where these choices would close a door for a later stage

- Stage 33 (full-text): the bundled build already has FTS5; no flag change is needed. ICU
  tokenisers need `SQLITE_ENABLE_ICU`, which is not set (the FTS5 `unicode61` tokenizer is built
  in; whether it is enough is stage 33's research). A contentless FTS table is a table in the
  same file, so the WAL and checkpoint advice stands.
- Stage 16 (blob files): `serialize`, `blob` and `backup` stay off, so nothing here would put
  blobs in the database.
- Stage 13 (outbox): FULL `synchronous` matters most there (§3.2).
- Stage 8 (live views): reader transactions must be short (§4.1, item 2); `hooks` stay off, so views
  are fed by the change set alone.

### 4.6 Sources

Read today (2026-12-18):

- SQLite: `https://sqlite.org/wal.html`, `/pragma.html`, `/compile.html`, `/lang_transaction.html`,
  `/rescode.html`, `/lang_reindex.html`, `/lang_vacuum.html`, `/c3ref/create_collation.html`,
  `/c3ref/update_hook.html`, `/c3ref/open.html`, `/c3ref/c_dbconfig_defensive.html`,
  `/c3ref/c_limit_attached.html`, `/security.html`, `/stricttables.html`, `/withoutrowid.html`,
  `/mmap.html`, `/useovernet.html`, `/howtocorrupt.html`, `/atomiccommit.html`, `/threadsafe.html`,
  `/backup.html`, `/releaselog/current.html` (3.55.0, 2026-12-07).
- Crate sources unpacked from `static.crates.io`: `rusqlite-0.44.0` (`Cargo.toml`, `README.md`,
  `src/lib.rs`, `collation.rs`, `cache.rs`, `config.rs`, `limits.rs`, `busy.rs`,
  `inner_connection.rs`, `transaction.rs`, `types/to_sql.rs`), `libsqlite3-sys-0.41.0`
  (`Cargo.toml`, `build.rs`, `sqlite3/sqlite3.c`, 3.55.0), `icu_collator-2.4.1`
  (`src/comparison.rs`). Release notes: `gh api repos/rusqlite/rusqlite/releases`.
- crates.io API for every crate in §2.1; GitHub API for `rusqlite` stars; repology API for the
  distribution versions; Cargo reference, `[env]`.
- Apple: `fsync(2)` man page (archive), local `man fcntl`, `/usr/bin/sqlite3` on macOS 26.7.3.
- Programs: `chatmail/core` `src/sql.rs` and `src/sql/pool.rs`; `mozilla/application-services`
  `components/support/sql/src/open_database.rs`; `mozilla-firefox/firefox`
  `toolkit/components/places/Database.cpp` and `storage/mozStorageConnection.cpp`;
  `mozilla/releases-comm-central` `mailnews/db/panorama/src/DatabaseCore.cpp`;
  `zed-industries/zed` `crates/sqlez` and `crates/db`; KDE `pim/akonadi`
  `src/server/storage/dbconfigsqlite.cpp`; `Foundry376/Mailspring-Sync` `MailSync/MailStore.cpp`;
  `matrix-org/matrix-rust-sdk` `crates/matrix-sdk-sqlite`; the KDE community wiki on Akonadi Next;
  third-party pages on Apple Mail's `Envelope Index`.

Recalled, not checked: crates.io's meaning of "recent downloads" (90 days); Linux `fsync` behaviour
on ext4, XFS and Btrfs; the size of the `bundled` object code; that Apple's `libsqlite3` equals its
command-line tool; that the `user_version` write is part of the transaction; that SQLite is in the
public domain (the repository's licence register covers it; not asked).
