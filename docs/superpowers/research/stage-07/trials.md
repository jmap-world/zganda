# Stage 7 trial builds

What the trial builds of the store's PLAN found, each against the SPEC
(`docs/superpowers/specs/2026-12-18-stage-07-store-design.md`). Host: Mac17,7, macOS 26.7.3,
Apple M5 Max, Rust 1.100.1.

## `rusqlite` under the lints, the settings, a reader, the counters

Built in `crates/store/src/db.rs`: `Db`, holding the `rusqlite::Connection` as a private field,
with `open_writer` (read and write, no create, no mutex) and `open_reader` (read-only, no create,
no mutex). Each applies the per-connection settings of SPEC §5.2 and registers the collation
`zganda_root`; the writer also sets the file's settings (page size, vacuum mode, WAL) and its own
(`synchronous`, the two `fullfsync` settings, `wal_autocheckpoint`, `journal_size_limit`). Both
read back the journal mode and `foreign_keys` and refuse a connection on which either did not
take. A failure keeps SQLite's extended result code and drops its message.

**SQLite version.** `rusqlite::version()` returned `3.55.0` at run time, the version the bundled
`libsqlite3-sys` 0.41.0 compiles in (`SQLITE_VERSION` in its `sqlite3.h`).

**New to `Cargo.lock`** (eleven crates): `rusqlite` 0.44.0, `libsqlite3-sys` 0.41.0, `hashlink`
0.12.3, `fallible-iterator` 0.3.0, `fallible-streaming-iterator` 0.1.9, `pkg-config` 0.3.34 and
`vcpkg` 0.2.15 (the seven SPEC §6 names for `rusqlite`), and through `icu_collator` 2.4.1:
`icu_collator`, `icu_collator_data` 2.4.0, `icu_locale_fallback` 2.4.0 and
`icu_locale_fallback_data` 2.4.0. `cargo deny` accepts every licence already on the allow list.

### The tests, each through `rusqlite`'s safe interface

| Test | What it showed |
| --- | --- |
| `every_setting_reads_back` | After `open_writer` on an empty file made first: `page_size` 4096, `auto_vacuum` 2, `journal_mode` `wal`, `foreign_keys` 1, `busy_timeout` 5000, `trusted_schema` 0, `fullfsync` 1, `checkpoint_fullfsync` 1, `wal_autocheckpoint` 1000, `journal_size_limit` 67108864, `Connection::limit(SQLITE_LIMIT_LENGTH)` 16777216, `db_config` defensive on, DQS for DML and DDL off. SQLite accepts the text values `FULL`, `INCREMENTAL` and `WAL` that `pragma_update` writes |
| `a_reader_sees_only_what_is_committed` | A writer inside `BEGIN IMMEDIATE` with a row inserted; a read-only connection in the same process counts 0, and 1 after `COMMIT`. Neither read returns busy |
| `the_level_changes_between_transactions` | `synchronous` set to 2, a transaction, read back 2; set to 1, a transaction, read back 1. The level changes between transactions on one connection, as D6 needs |
| `a_collation_orders_an_index` | `zganda_root`, registered from a closure over `icu_collator`'s root collator, orders `["b", "A", "a", "ä", "Z"]` as `["a", "A", "ä", "b", "Z"]`, equal to the collator's own sort, read through the index with the statement's sort counter at 0. A connection that has not registered it fails to insert into the table, whose statement names no collation, with extended code 257 (`SQLITE_ERROR_MISSING_COLLSEQ`) |
| `counters_tell_a_scan_from_a_search` | A `SELECT` by primary key reports 0 for `FullscanStep`, `Sort` and `AutoIndex`; a `SELECT` on an unindexed column reports full-scan steps above 0 |

The first and the collation test failed before the settings and the collation were written
(`auto_vacuum` read 0; the index's collation was unknown); the other three exercise SQLite's own
behaviour through `Db` and passed once `Db` opened a connection.

### Lints that shaped the code

| Lint | What it did to the code |
| --- | --- |
| `clippy::redundant_pub_crate` with `unreachable_pub` | `pub(crate)` inside a private module is refused by the first and `pub` by the second, so `db` and `error` are `#[doc(hidden)] pub mod`, as in `zganda-mailgen`, and `Db` stays `pub(crate)` |
| `clippy::unwrap_in_result` | The root collator, whose compiled data cannot be missing, is built by `expect` in a function of its own that returns no `Result` |
| `clippy::needless_pass_by_value` | The error mapping takes `&rusqlite::Error` |
| `clippy::default_numeric_fallback` | Literals compared with `get_status`, `limit` and the error code carry `_i32`, and column indexes `_usize` |
| `unused_results` | The previous values `set_db_config` and `set_limit` return are discarded as `let _: bool` and `let _: i32` |
| `let_underscore_drop` | The test's empty file is bound and dropped by name |
| `dead_code` | Not met by reshaping: the `mod` lines of `db` and `error` carry the developer's temporary grant, `#[cfg_attr(not(test), expect(dead_code, reason = …))]` (`docs/ANALYZER-CONFIG.md`, The store's temporary grant), until the store's public type uses them |

No lint fired on code `rusqlite`'s macros generate, and `as`, indexing and unchecked arithmetic
were not needed.

### Findings

1. **No SPEC contradiction.** The level of `synchronous` changes between transactions, a
   read-only connection reads beside the writer and sees only committed rows, and the counters
   tell a scan from a search.
2. **`dead_code` refuses the trial's code in the gate.** Nothing outside the tests uses `Db` until
   `Store::open` does, so the library build (`just build`, `just lint`, `just build-release`)
   reports `Db`, its functions, constants and helpers as never used (18 warnings), and the gate
   denies warnings. Reachability alone does not settle it: with `Db` and its two functions `pub`
   in the hidden module, the connection field is still never read. The developer granted a
   temporary `#[expect(dead_code, reason = …)]` on the `mod` line of each store module not used
   yet; the first task whose code uses a module removes its line. A plain `expect` is unfulfilled
   in the unit-test build, where the tests use the module, so the line is
   `#[cfg_attr(not(test), expect(dead_code, reason = …))]`.
3. **A refusal with no variant.** The journal mode not becoming `wal`, or `foreign_keys` not
   reading 1, has no variant in the error the PLAN gives; it is `Database { class: Other, code: 0
   }` here, accepted for now. For Task 7: decide whether the error type needs a variant for it.
4. **The placeholder.** Removing the store's placeholder number left the engine's placeholder
   service without its answer; the service now answers 42 itself and the engine no longer depends
   on the store, so `deny.toml`'s `zganda-engine` wrapper of `zganda-store` is unmatched (a
   warning) until the engine uses the store. The developer accepted this.

## A copy of the files reopens to a committed state

Built in `crates/store/src/db.rs`, test `a_copy_taken_mid_transaction_opens_to_the_state_before`:
a writer with `cache_size` of 8 pages commits 100 rows, then in one `BEGIN IMMEDIATE` inserts 5,000
rows of 200 octets. After every 500th insert the test copies the database file and its `-wal`
(never the `-shm`) into a new directory, and once more after `COMMIT`. Each copy is opened by
`Db::open_writer`, passes `PRAGMA integrity_check` (`ok`) and counts 100 rows, the last copy 5,100.
The test also asserts that the `-wal` grew during the transaction, so that uncommitted pages were
in it when the first copies were taken.

| Machine | File system | Result |
| --- | --- | --- |
| Host, Mac17,7, macOS 26.7.3 (`stat -f`, `diskutil`) | APFS | 11 copies reopen: 10 to 100 rows, 1 to 5,100 rows; PASS |
| `zganda-linux`, OrbStack arm64 VM (`findmnt -T`, `df -T`) | btrfs on `/dev/vdb1` | the same 11 copies; PASS |

Finding: no SPEC contradiction. A copy of the database file and its log, taken while the writer
is inside a transaction large enough to spill uncommitted pages into the log, opens on both
systems to the last committed state, with no shared-memory file.

The commit also reads back the writer's `cache_size` and the reader's settings, pins the extended
code 257 for a connection without the collation, and shows that neither open creates a file.

## `sqlfluff` on the first schema

`sqlfluff` 4.6.1, through mise's `pipx` backend, with `.sqlfluff` setting the `sqlite` dialect,
a line length of 100, the raw templater and no size skip, and every rule of its default set on.
Run as `sqlfluff lint crates/store` on `crates/store/src/schema.sql`: fifteen `STRICT` tables,
three of them `WITHOUT ROWID` (written `STRICT, WITHOUT ROWID`), `AUTOINCREMENT`, table-level
`UNIQUE`, composite foreign keys with `DEFERRABLE INITIALLY DEFERRED`, column `CHECK`s that name
other columns, and an index with `name COLLATE zganda_root`.

| What | What it did |
| --- | --- |
| `STRICT`, `STRICT, WITHOUT ROWID` | Parsed; no finding |
| `DEFERRABLE INITIALLY DEFERRED` | Parsed; no finding. On a line of its own it must sit at the indent of the `FOREIGN KEY` it ends: one indent deeper fails `LT02` and `sqlfluff fix` moves it back |
| `COLLATE zganda_root` in an index | Parsed; no finding |
| A column named `text` | `RF04`, "Keywords should not be used as identifiers", unfixable. Reshaped: the keyword table's column is `name` |
| `sqlfluff fix` on the passing file | Changed nothing, so `just fmt` and `just fmt-check` agree with `just lint` |
| A trailing comma in a column list of `CREATE TABLE` | Not a rule's finding but a parse failure (`PRS`), which fails the lint as well |

Findings: no SPEC contradiction, and no rule had to be switched off: the one finding was met by
renaming a column. The planted fault for `just lint` is therefore a statement that parses, a
`CREATE VIEW` with a lower-case `create` and a trailing comma before `FROM`, which fails `CP01`
and `CV03`.

`the_schema_creates_and_is_strict` in `crates/store/src/db.rs` runs the whole file on a new
database opened by `Db::open_writer`, which registers the collation: `integrity_check` is `ok`,
`foreign_key_check` returns no row, and `pragma_table_list` lists exactly the fifteen tables, each
with `strict` 1. Before `schema.sql` held anything the test failed on the list of tables.
