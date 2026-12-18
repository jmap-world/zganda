# Stage 7 research: schema migrations, and how SQL is written and checked

Written on 2026-12-18. Marks: **verified** means I read the source named or ran the command today;
**recalled** means memory, unchecked. Figures from crates.io are from its API today ("recent" is
crates.io's own 90-day count). Scratch files are in `/tmp/zganda-stage07-migrations`.

## 1. What I would propose

**Migrations.** Use `rusqlite_migration` 2.9.0 (Apache-2.0, 83 reverse dependencies, 1.6 million
recent downloads, `unsafe` forbidden, two required dependencies: `rusqlite` and `log`). Migrations are
`.sql` files read with `include_str!` into one `const` slice of `M::up(...)`; no `include_dir`. It
keeps the version in `PRAGMA user_version`, runs every pending migration in one transaction, and
refuses a database whose version is higher than the list. Around it, the store writes the rest in
plain code: an `application_id` check before anything is written, a typed "database too new" error
that carries both numbers, `foreign_keys` switched off before the transaction and
`PRAGMA foreign_key_check` before it commits, and an `IMMEDIATE` transaction.
The strongest rival is the **hand-written loop over `user_version`** as Mozilla's
`application-services` does it: about 45 lines of logic (verified), no dependency, no lag behind
`rusqlite`. The crate's one real cost is that it lags `rusqlite`: today `rusqlite` is 0.44.0
(released 2026-12-10, after the brief's 0.43 judgement) and `rusqlite_migration` still needs
`^0.43.0`. Two `rusqlite` copies cannot be linked, so each `rusqlite` release waits for the crate,
2 to 30 days in the past eight releases (median about a week). If the developer will not accept that
wait, the hand-written loop is the answer, and it is a small one.

**Testing a migration.** Keep one fixture per released schema version as a `.sql` file in git (not
a binary `.db`), load it into a temporary file database, migrate it, then compare it with a freshly
created database by structure (`pragma_table_xinfo`, `pragma_index_xinfo`,
`pragma_foreign_key_list`, and normalised `sqlite_schema` text for views and triggers only), run
`foreign_key_check` and `integrity_check`, and check the data. Mozilla does exactly this (verified).
`sqldiff` is not suited (it ignores triggers and views and is "forgiving" about column definitions).

**SQL written and kept.** Schema and migrations as `.sql` files; queries as `const &str` beside the
Rust that binds them, in a closed list so one test can prepare every statement against a freshly
migrated database. No generator: the only SQLite one for Rust, a `sqlc` plugin, is 46 stars, version
0.1.15, and maps to primitive types, not to validating constructors.

**Checking SQL.** Prepare every statement in the fast test group (a misspelt column fails in
`prepare`, verified). Assert "no full scan, no sort" with `Statement::get_status`
(`FullscanStep`, `Sort`, `AutoIndex`), not by snapshotting `EXPLAIN QUERY PLAN`, whose text SQLite
documents as unstable. Use `STRICT` tables and `CHECK (id > 0)`-style structural constraints.
A SQL linter is optional; if wanted, `sqlfluff` with `dialect = sqlite` on the `.sql` files, rival
`sqruff`.

**Parameters.** `&'static str` for every SQL argument in the store's own thin wrappers makes
`format!` SQL a compile error (the compiler, P14), with `clippy.toml` `disallowed-methods` closing
the direct `rusqlite` calls. Names that cannot be bound come from a closed `enum` and a `match`
returning one of several constants. Variable-length `IN` lists use `json_each(?)`.

**Rows to domain values.** Convert in store-local functions or a store-local trait; the orphan rule
forbids `impl FromSql for Id<K>` in the store. A stored row that fails its constructor is a typed
fault (a `RowRejected` variant naming table and column), not a panic: the file is input that other
versions of the program, a user or a damaged disk can change (P4).

**Identifiers.** `INTEGER PRIMARY KEY AUTOINCREMENT`, because blob files (stage 16), the outbox
(stage 13) and the user interface all hold identifiers that must never name a different row later.
Convert with `i64::try_from` / `u64::try_from`; do not enable `rusqlite`'s `fallible_uint`.

## 2. The field

### 2.1 Migration tools

Figures: crates.io API, GitHub API, 2026-12-18. "Rusqlite" is the version range its manifest
accepts today.

| Candidate | Version, date | Licence | Downloads (total / recent) | Reverse deps | Stars | Last commit | Rusqlite accepted | Version record | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `rusqlite_migration` | 2.9.0, 2026-11-23 | Apache-2.0 | 5.76 M / 1.61 M | 83 | 119 | 2026-12-09 | `^0.43.0` | `user_version` | Recommended |
| `refinery` (+ `refinery-core`, feature `rusqlite`) | 0.10.0, 2026-10-02; core 0.10.2, 2026-12-08 | MIT (core: MIT OR Apache-2.0) | 14.5 M / 4.28 M | 68 (core 13) | 1,723 | 2026-12-08 | `>=0.23, <=0.43` | table `refinery_schema_history` | Rejected: wrong shape for SQLite, many dependencies, long lag |
| `schemerz` + `schemerz-rusqlite` (zcash fork of `schemer`) | 0.371.0, 2026-10-15 | MIT OR Apache-2.0 | 0.42 M / 0.18 M | 2 | not read | 2026 | `^0.37` | table, dependency graph of migrations | Rejected: six `rusqlite` versions behind |
| `schemer-rusqlite` (original) | 0.2.2, 2023-04-18 | MIT/Apache-2.0 | 0.11 M / 0.02 M | 4 (`schemer`) | 6 | 2023-08-19 | old | table | Rejected: unmaintained |
| `migratio` | 0.4.4, 2026-09-24 | MIT | 2.9 k / 197 | 1 | 5 | 2026-09-24 | not read | not read | Rejected: no adoption |
| `migrant_lib` | 1.0.0-rc.6, 2026-12-17 | MIT | 97 k / 1.2 k | not read | not read | 2026-12-17 | not read | not read | Rejected: release candidate, small use |
| `rusqlite_migration` with feature `from-directory` | same | same | same | same | same | same | same | same | Rejected as a mode: pulls `include_dir` 0.7.4 (a proc macro, last release 2024-06-17, 98 M downloads, 399 stars, last commit 2024-07-05) for what `include_str!` does |
| Hand-written loop over `user_version` | none | none | none | none | none | none | any | `user_version` | Strongest rival; see 3.1 |
| Delta Chat's own chain (`if dbversion < N`) | `src/sql/migrations.rs`, 2,863 lines | not read | n/a | n/a | n/a | n/a | n/a | `config` table, key `dbversion` | Not a model: no refusal of a newer database found |
| `sqlx` migrations, `sea-orm-migration`, `diesel_cli` | | | | | | | | | Excluded by the decisions already taken |
| `sqlite3def` (sqldef, declarative schema diff; mise registry `aqua:sqldef/sqldef/sqlite3def`) | not read | not read | n/a | n/a | not read | not read | n/a | none | Not examined beyond its existence; declarative diffing does not fit numbered forward-only migrations |

Sources (verified): crates.io API for each crate; `gh api repos/...` for stars and push dates;
`rusqlite_migration` and `refinery` source cloned at their heads (2026-11-23 and 2026-12-08).

Other facts per crate, all verified from the source cloned:

- **`rusqlite_migration`.** `unsafe` forbidden (README badge). Dependencies: `log`, `rusqlite` (no
  default features), optional `include_dir`. Windows: the README is silent and its CI runs on
  `ubuntu-24.04` only (`.github/workflows/ci.yml`); the crate is plain Rust over `rusqlite`, so it
  inherits `rusqlite`'s Windows story (`bundled`, README line 122 of `rusqlite` 0.44.0). It has
  `unreachable!`/`expect` inside (`lib.rs`, `fk_check.rs`): they are in a dependency, not our code.
- **`refinery`.** No `unsafe`. `refinery-core` pulls `regex`, `walkdir`, `time` (parsing and
  formatting), `siphasher`, `thiserror` 2, `log`, and with `rusqlite` also `cfg-if` and `url`
  (feature `config`). Its SQLite driver `unwrap`s and `expect`s on stored rows
  (`drivers/rusqlite.rs`). Rust migrations return a `String` of SQL only. It checks checksums of
  applied migrations ("divergent") and refuses missing ones ("abort_missing").

### 2.2 How a past `rusqlite` release was followed

`rusqlite` release dates are crates.io's `created_at`; the "accepts" column is the dependency
requirement of the release that first accepted it.

| `rusqlite` | Released | `rusqlite_migration` accepting it | Lag | `refinery-core` accepting it | Lag |
| --- | --- | --- | --- | --- | --- |
| 0.36.0 | 2025-05-26 | 2.2.0, 2025-06-02 | 7 days | 0.8.16 (up to 0.33): never in a release before 0.9.0 | not met |
| 0.37.0 | 2025-07-06 | 2.3.0, 2025-07-09 | 3 days | 0.9.0, 2025-10-10 | 96 days |
| 0.38.0 | 2025-12-20 | 2.4.0, 2026-01-19 | 30 days | 0.9.1, 2026-04-15 | 116 days |
| 0.39.0 | 2026-03-15 | 2.5.0, 2026-03-21 | 6 days | 0.9.2, 2026-06-10 | 87 days |
| 0.40.0 | 2026-05-26 | 2.6.0, 2026-05-28 | 2 days | 0.10.0, 2026-10-02 | 129 days |
| 0.41.0 | 2026-10-24 | 2.7.0, 2026-11-10 | 17 days | 0.10.1, 2026-10-26 | 2 days |
| 0.42.0 | 2026-11-11 | 2.8.0, 2026-11-23 | 12 days | 0.10.2, 2026-12-08 | 27 days |
| 0.43.0 | 2026-11-15 | 2.9.0, 2026-11-23 | 8 days | 0.10.2, 2026-12-08 | 23 days |
| 0.44.0 | 2026-12-10 | none yet | 8 days and counting | none yet | 8 days and counting |

Verified from crates.io (versions and `/dependencies` endpoints). `refinery-core` writes its range
as `>=0.23, <=N`, which is a wide lower bound but still an upper cap. `rusqlite_migration` has an
open pull request, "support wider range of rusqlite versions" (#377, opened 2026-11-21), which would
remove the lag if merged; I read it only by title.

`rusqlite` has released five times from 2026-10-24 to 2026-12-10 (0.41.0, 0.41.1, 0.42.0, 0.43.0,
0.44.0). Any crate whose manifest names a `rusqlite` range is a gate on every one of them.

### 2.3 SQLite features and techniques

SQLite 3.55.0 is current (2026-12-07; `https://www.sqlite.org/changes.html`, verified). `rusqlite`
0.44.0 bundles 3.55.0 (its Release notes: "Bump bundled SQLite version to 3.55.0"; and the
`libsqlite3-sys` 0.41.0 header says `SQLITE_VERSION "3.55.0"`); `rusqlite` 0.43.0 uses
`libsqlite3-sys` 0.40.0, which bundles 3.54.1 (all verified).

| Need | Option | Verdict |
| --- | --- | --- |
| Version record | `PRAGMA user_version` (4-byte integer at offset 60) | Use: transactional (verified by experiment, 3.1) |
| Own-file mark | `PRAGMA application_id` (4-byte integer at offset 68) | Use; value `0x5A474E44` ("ZGND") is not in SQLite's `magic.txt` (verified) |
| Version record | a `schema_migrations` table | Rejected: parsed with the schema on every open, and the migration tool is then what knows the table; no gain over the integer |
| Add column | `ALTER TABLE ... ADD COLUMN` | Use where its limits allow (3.2) |
| Rename column, table | `RENAME COLUMN`, `RENAME TO` | Use; they rewrite the schema text and reparse all of it |
| Drop column | `DROP COLUMN` | Use only where allowed; rewrites every row, so time grows with the table |
| Anything else | The twelve-step rebuild | Use, with `foreign_keys` off (3.2) |
| Check after a change | `PRAGMA foreign_key_check`, `integrity_check`, `quick_check` | Use |
| Compare schemas | `pragma_table_xinfo` and friends | Use |
| Compare schemas | `sqldiff` (in `sqlite-tools-*` zips for macOS, Linux amd64 and Windows; no `sqlite-tools` zip for Linux arm64 on the download page I read; not in the mise registry) | Rejected (3.4) |
| Compare schemas | `.schema` text diff of `sqlite3` CLI | Rejected: text differs after `ALTER` |
| Stable query check | `EXPLAIN QUERY PLAN` text | Use with care, or not at all: format "may change between SQLite releases" |
| Stable query check | `sqlite3_stmt_status` via `Statement::get_status` | Use |
| Strict types | `STRICT` tables | Use |
| Variable `IN` list | `json_each(?)` (built in since 3.38.0) | Use |
| Variable `IN` list | `rusqlite` feature `array` (`rarray`) | Rejected as a second choice: a virtual table whose parameter is an `Rc<Vec<Value>>`, so one more feature and no planner statistics |

### 2.4 Row mapping and SQL generation

| Candidate | Version, date | Licence | Downloads (total / recent) | Reverse deps | Stars | Last commit | Takes rusqlite | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `rusqlite` itself: `Row::get`, `FromSql`, `ToSql`, `params!`, `named_params!`, `prepare_cached`, `TryFrom<&Row>` | 0.44.0, 2026-12-10 | MIT | 195 M / 86.4 M | 7,049 | 4,621 | 2026-12-18 | n/a | Use |
| `serde_rusqlite` | 0.46.0, 2026-12-13 | MIT OR Apache-2.0 | 2.63 M / 1.20 M | 22 | 103 | 2026-12-13 | `^0.44` (followed in 3 days) | Rejected: rows become structs by `Deserialize` and skip our constructors, unless every field is `#[serde(try_from)]`, which is more code than direct reads |
| `rusqlite_from_row` | 0.2.5, 2026-11-21 | MIT (crates.io says "non-standard"; GitHub reads `MIT`) | 20 k / 335 | 0 | 16 | 2026-11-21 | `^0` | Rejected: derives from column names onto plain field types |
| `turbosql` | 0.14.0, 2025-08-14 | MIT OR Apache-2.0 OR CC0-1.0 | 57 k / 706 | 3 | 247 | 2025-08-14 | `^0.37.0` | Rejected: schema generated from Rust structs (SQL not written out), stale |
| `cornucopia` | 1.1.0, 2026-12-17 | MIT/Apache-2.0 | 271 k / 107 k | 0 | 1,185 | 2026-12-17 | none | Rejected: PostgreSQL only (its README, verified) |
| `sqlc` (the tool) with `sqlc-gen-rust` (tunamaguro) | `sqlc` MIT, 18,623 stars; plugin v0.1.15, 2026-12-08, Apache-2.0 | | n/a (plugin is a WASM file) | n/a | plugin 46 | 2026-12-08 | `rusqlite` among its targets | Rejected for now: see 3.5 |
| `easeq/sqlc-rust` | v0.4.0 | not read | n/a | n/a | 6 | 2025-07-28 | not read | Rejected: stale |
| `rusqlite-model` | 0.1.0, 2021-03-01 | MIT | 1.6 k / 2 | not read | not read | none | old | Rejected |
| `sqlx` offline macros | | | | | | | | Excluded by the decisions already taken |
| Raw `const &str` beside the binder | none | none | none | none | none | none | any | Use |
| `.sql` files read with `include_str!` | none | none | none | none | none | none | any | Use for schema and migrations; see 3.5 |

### 2.5 SQL linters and formatters

| Candidate | Version | Licence | Adoption | Last activity | SQLite dialect | Runs from `just`, pinned by `mise` | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `sqlfluff` | 4.6.1 (PyPI, 2026-12-17) | MIT | 10,062 stars; 12.0 M downloads last month (pypistats) | 2026-12-18 | yes, `dialect_sqlite.py`; grammar covers `WITHOUT ROWID`, `STRICT`, upsert, `RETURNING`, generated columns (source grep) | yes, `pipx:sqlfluff`, the same backend the repository already uses for `reuse` and `clang-format` | Recommended if a SQL style tool is wanted |
| `sqruff` | 0.44.0 (2026-10-30) | Apache-2.0 | 1,436 stars; crates.io 98 k / 7.5 k; 0 reverse deps | 2026-12-14 | yes, `sqlite.rs` (same coverage by grep). Open issues: column named `before` or `after` unparsable (#5249); fix for rule AM02 adds `UNION DISTINCT`, which SQLite rejects (#5291) | yes, release binaries for macOS arm64, Linux arm64 and amd64 (musl) and Windows amd64; an `aqua` package exists | Strongest rival: faster, one binary, less mature on SQLite |
| `sqlfmt` (`shandy-sqlfmt` 0.32.0) | 0.32.0 | not stated by PyPI | 550 stars; 1.37 M downloads last month | 2026-12-18 | none; "polyglot", formats only `select`, `delete`, `grant`, `revoke`, `create function` (its README) | yes, `pipx:` | Rejected: does not format `CREATE TABLE`, `INSERT` or `PRAGMA` |
| `sql-formatter` (npm) | 15.10.1 | MIT | 2,902 stars; 9.1 M downloads last week | 2026-12-14 | yes, language `sqlite` listed | through the Bun flow already in `just` (`bun install --frozen-lockfile`) | A formatter only, no linter; Rejected unless the developer wants format-only |
| `sqlformat` (Rust crate) | 0.5.1 | MIT OR Apache-2.0 | 69.6 M / 5.7 M; 58 reverse deps; 163 stars | 2026-11-30 | generic | a library, not a tool | Rejected |
| `squawk` | | | | | PostgreSQL only (the brief) | | Rejected |

## 3. Reasoning per decision

### 3.1 Which migration mechanism

What the mechanism must do, from the architecture (§8) and the brief: numbered, forward-only;
refuse a newer database; atomic; tested with a fixture; Rust code allowed.

**What `rusqlite_migration` does, read in `rusqlite_migration/src/lib.rs` at its head**

- `Migrations::to_latest` (line 817) calls `goto`. `goto` reads `user_version`; when the database's
  number is higher than the list's length it returns
  `MigrationDefinitionError::DatabaseTooFarAhead` (lines 714 to 722). It does not write.
- `goto_up` (lines 619 to 651) opens one `conn.transaction()`, runs each pending migration's SQL
  with `execute_batch`, then (if asked) a `foreign_key_check`, then an optional Rust hook
  `Fn(&Transaction) -> HookResult`, then writes `user_version` once, then commits. All pending
  migrations are therefore one atomic step, and a failure of any rolls back all of them.
- The transaction uses `rusqlite`'s default behaviour (`DEFERRED` unless
  `Connection::set_transaction_behavior` was called). The crate's own text says a later minor
  version may ignore that setting. `user_version` is read before the transaction begins.
- It does not read `application_id`. It does not record checksums, so an edited released migration
  is not noticed. Its own documentation warns that if the program or another library changes
  `user_version`, behaviour is unspecified.
- `M::foreign_key_check()` runs `PRAGMA foreign_key_check` before the transaction closes. The crate
  says plainly it cannot turn `foreign_keys` off, because each migration is inside a transaction
  where that pragma is a no-op (`lib.rs` lines 300 to 312; and `pragma.txt`, below).
- `Migrations::validate()` (line 927) runs all migrations on an in-memory database. This is the
  smallest mechanism test.
- `Migrations::current_version` returns `SchemaVersion::Outside(n)` for a newer database, so the
  store can produce its own typed error with both numbers before calling `to_latest`.

**What the Mozilla loop is** (`components/support/sql/src/open_database.rs`, cloned 2026-12-17,
verified). `do_open_database_with_flags` (lines 140 to 189, 45 lines that are not blank or comment)
opens, calls the program's `prepare` (pragmas), then in an `IMMEDIATE` transaction either `init`s an
empty database to the latest schema or reads `user_version`, returns
`IncompatibleVersion(current)` if it is above the end version, and otherwise calls
`upgrade_from(tx, version)` once per step; then `finish`, then it writes the version and commits.
The whole open file is 769 lines, of which about 470 are test helpers and tests. A new database is
created by one `init` (the full current schema), not by replaying every migration. The test helper
`MigratedDatabaseFile` (lines 426 to 500) is the fixture machinery of 3.4.

**Other projects**

- Signal Desktop (`ts/sql/migrations/index.node.ts`, 153 migration files, verified): `user_version`;
  throws `DBVersionFromFutureError` when the database is newer (lines near 1772 to 1784); runs the
  migrations in one transaction, except that a migration that needs `VACUUM` ends the transaction,
  vacuums, and continues. The main process shows "Database Error: The version of your database does
  not match this version of Signal. Make sure you are opening the newest version of Signal on your
  computer." and a single "copy error and quit" button; its code comment says the delete-data
  option is withheld in this case "because they would almost never want to delete their data"
  (`app/main.main.ts` line 2044; `_locales/en/messages.json`).
- Delta Chat (`src/sql/migrations.rs`, 2,863 lines, `DBVERSION = 68`): a `config` row `dbversion`;
  each migration runs in its own transaction that first checks `curr_version < version`. I found no
  refusal of a newer database in `migrations.rs` or `sql.rs` (grep for `newer`, `downgrade`,
  `DBVERSION`).
- Firefox Places (`toolkit/components/places/Database.cpp`, lines 1190 to 1235): `user_version`
  equals `DATABASE_SCHEMA_VERSION` or migrates up in one transaction; it **does not refuse a newer
  database**: "The only thing we will do for downgrades is setting back the schema version, so that
  next upgrades will run again the migration step." Databases older than version 52 are replaced.
  This is a source that argues against §8's "refused, not opened" rule, for a program that
  cannot lose a profile and whose old versions cannot know new ones; Signal's source argues for it,
  and so do the architecture's local-only data (the outbox) and the developer's rules.
- Thunderbird Panorama: I found no schema version in `DatabaseCore.cpp` or `DatabaseUtils.cpp`
  (the schema is created in code with `CREATE TABLE`; the "migration" there means from the old
  Mork files, in savepoints). It is not live, so it is no model.

**The hand-written rival, costs and benefits.** For: 45 lines of logic, no dependency, no
`rusqlite` lag (the `links` rule in 3.5 of the pitfalls), the `application_id` and "too new" checks
in the same place, one test file. Against: Rule 3 (an established library first), and we would
write and test code the crate already has tested, under strict lints (`as` casts, `unwrap` and
indexing are forbidden, so even the read of `user_version` must be written without them).
The decision for the developer is the lag. A fair summary: the crate saves about a day of work
once and costs a wait of up to a month per `rusqlite` release, now and every time; the crate has
one maintainer (the owner is the only name on crates.io).

**Rust migrations.** Both ways can: `rusqlite_migration` by `M::up_with_hook(sql, |tx| ...)`, where
the hook runs after the SQL in the same transaction; the hand-written loop by calling any function.
Refinery's "Rust migration" can only return a SQL `String`.

**Migrations as files.** `M::up(include_str!("../migrations/0001-accounts.sql"))`, files named by
number. Every `.sql` file carries the two licence comment lines (`--` syntax); SQLite skips them.

**Pre-stage-35 edits.** Until the developer's data is kept, a schema change need not ship a
migration, so migration 1 may be edited in place. Neither the crate nor the loop forbids this
(no checksum). The cost is a development database that looks current and is not; deleting the file
is the cure. A checksum tool such as `refinery` would complain at every in-place edit, which is
another reason it fits badly here.

### 3.2 What SQLite can change in place, and keeping a migration safe

All from `https://www.sqlite.org/lang_altertable.html` read today (3.55.0 docs) unless marked.

- **`ADD COLUMN`**: appended at the end only; no `PRIMARY KEY` or `UNIQUE`; no default of
  `CURRENT_TIME`, `CURRENT_DATE`, `CURRENT_TIMESTAMP` or a parenthesised expression; `NOT NULL`
  needs a non-`NULL` default; a column with `REFERENCES` needs a default of `NULL` while foreign
  keys are enabled; no `GENERATED ALWAYS ... STORED` (virtual is allowed). With a `CHECK`, or a
  `NOT NULL` generated column, existing rows are tested (since 3.37.0). Otherwise it only edits the
  schema text, so it takes the same time on 10 million rows as on one.
- **`RENAME COLUMN` and `RENAME TO`** rewrite every reference in the schema text and fail without
  changes if a view or trigger would turn ambiguous. Since 3.26.0 foreign key references to a
  renamed table are always rewritten unless `PRAGMA legacy_alter_table=ON`.
- **`DROP COLUMN`** fails if the column is a primary key, is `UNIQUE`, is indexed, appears in a
  partial index `WHERE`, in a `CHECK` of another column or of the table, in a foreign key, in a
  generated column, in a trigger or a view; and rewrites every row.
- **The rebuild** (section 8 of that page, twelve steps): (1) `PRAGMA foreign_keys=OFF` if on;
  (2) start a transaction; (3) note the indexes, triggers and views of the table; (4) `CREATE TABLE
  new_X`; (5) `INSERT INTO new_X SELECT ... FROM X`; (6) `DROP TABLE X`; (7) `ALTER TABLE new_X
  RENAME TO X`; (8) recreate indexes, triggers and views; (9) recreate affected views; (10) if
  keys were on, `PRAGMA foreign_key_check`; (11) commit; (12) turn keys back on. The page says to
  create the new table under a new name and rename it into place; the other order (rename the old
  table away first) "does not always work" and can corrupt references in triggers, views and foreign
  keys. With the right order `legacy_alter_table` is not needed.
- **Why `foreign_keys` must be off.** `PRAGMA foreign_keys` "is a no-op within a transaction"
  (`pragma.txt`), so the migrator sets it before it begins. With keys on, `DROP TABLE` "performs an
  implicit DELETE" which can fire foreign key actions (`foreignkeys.html`). I ran it:
  `PRAGMA foreign_keys=ON; ... c.p REFERENCES p(id) ON DELETE CASCADE; BEGIN; DROP TABLE p; COMMIT;`
  leaves `count(*) FROM c` at 0. A rebuild of `mailboxes` or `messages` with keys on would delete
  their children silently. This is the strongest reason to give the migrator its own pragma
  handling, since the crate cannot do it.
- **DDL is transactional (verified today).** `sqlite3` 3.51.0:
  `PRAGMA user_version=1; BEGIN; CREATE TABLE a(x); ALTER TABLE a ADD COLUMN y INTEGER; PRAGMA
  user_version=2; ROLLBACK;` leaves `0` tables in `sqlite_schema` and `user_version` at 1. So the
  schema change and the version change commit or vanish together.
- **Crash half way.** One transaction around all pending steps and the version write; SQLite's own
  commit protocol does the rest. After a crash the file is at the old version or the new, never
  between. In WAL with `synchronous=NORMAL` a committed transaction "might roll back following a
  power loss", never corrupt (`pragma.txt`): a migration that vanished that way simply runs again,
  which is safe because it started from the old state. Things that cannot be in the transaction:
  `VACUUM`, `journal_mode`, `foreign_keys`, a change of `auto_vacuum`, and any file work. Signal splits
  its batch around `VACUUM` (verified). The file work of later stages (blobs) must not be put in a
  migration, or must be idempotent.
- **Cost on a million messages.** `ADD COLUMN` is instant. A rebuild copies the table and rebuilds
  its indexes in one transaction, so in WAL mode the write-ahead log grows by about the size of the
  table before a checkpoint can reclaim it, and the disk needs room for both. That is my
  expectation, not a measurement: see 4.3.

### 3.3 `application_id` and `user_version`

- Both are 4-byte big-endian integers in the file header: `user_version` at offset 60,
  `application_id` at 68 (`fileformat2.html` 1.3.14 and 1.3.15, verified). SQLite makes no use of
  either (`pragma.html`). `application_id` is meant "so that utilities such as file(1) can
  determine the specific file type"; SQLite's `magic.txt` lists the assigned ones (Fossil, GeoPackage,
  MBTiles, Esri, Bentley and others); Monotone used `user_version` before `application_id` existed.
- Probes I ran (3.51.0): a text file named `fake.db` gives "file is not a database (26)"
  (`SQLITE_NOTADB`) on `PRAGMA application_id`; a zero-byte file gives 0 and 0 and no error.
  `rusqlite` reports the first as `SqliteFailure` with `ErrorCode::NotADatabase`, which Mozilla's
  code maps to a "corrupt" error (`open_database.rs` lines 52 to 60, verified).
- A program's open sequence, before any write (none of these probes writes):
  1. `PRAGMA application_id`. A failure with `NotADatabase`: not an SQLite file, refuse.
  2. `application_id` is ours: go on. It is 0 and the file has no schema (`SELECT count(*) FROM
     sqlite_schema` is 0 and `user_version` is 0): a new file, ours to initialise. Anything else
     (0 with tables, or a different id): another program's file, refuse, name nothing in the text.
  3. `PRAGMA user_version` above the program's last migration: too new, refuse and report both
     numbers.
  4. Only then set `journal_mode`, `synchronous` and the other pragmas (setting `journal_mode=WAL`
     writes the header, so it must follow the checks), then migrate.
  A crash between creating a file and committing the first migration leaves an empty file, which
  the next start treats as new (start-up is recovery, §16).
- Setting the id: put `PRAGMA application_id = 1514032708;` (that is `0x5A474E44`) at the head of
  migration 1. It runs inside the migration's transaction; I verified that `user_version` rolls
  back with the transaction, and `application_id` is a header field written the same way (recalled,
  to be checked by the same three-line experiment).
- What comparable programs show when the file is newer: Signal, a dialogue with a title, one
  sentence, a single quit button and no reset (verified). Firefox says nothing: it opens it. I did
  not examine others. For zganda the core produces a code, never words (§16): a
  `StoreTooNew { found, supported }` fault becomes a `Code` and the shell words it. Offer no
  "delete and start again" for this case, and say which program to open it with (the newer one).
- SQLite files made with `STRICT` tables cannot be read by SQLite before 3.37.0
  (`stricttables.html`); with the bundled library that is not a risk to us, but it is another way
  in which "a database newer than the program" can be unreadable by an older program of ours.

### 3.4 Testing a migration

What projects do (verified unless marked):

| Project | Fixture form | How it is migrated | How compared |
| --- | --- | --- | --- |
| `application-services` (autofill, places) | `.sql` files of `CREATE` and `INSERT` text, `autofill/sql/tests/create_v0_db.sql` to `v4` (79 to 107 lines each); `places/sql/tests/create_v15_db.sql`, `create_v17_db.sql` | `MigratedDatabaseFile::new(initializer, CREATE_V3_DB)` runs the text into a temporary file, `upgrade_to(n)` or `run_all_upgrades()` | per-version tests assert on columns and data; `assert_schema_matches_new_database` compares `sqlite_master` text of every table, index and trigger with a fresh database after a `normalize` of whitespace and comments; `test_all_upgrades` in `places/src/db/schema.rs` also compares `pragma_table_info` rows per table, user versions, and `foreign_key_check` |
| Firefox Places | 19 binary files `places_v52.sqlite` to `places_v89.sqlite` in `toolkit/components/places/tests/migration/`, one `test_current_from_vNN.js` per file | the browser opens the file with its current code | assertions per version in JavaScript |
| Signal Desktop | none: a test creates `:memory:`, runs the real migrations up to version N-1 with `updateToVersion`, inserts rows with SQL, then migrates to N (`ts/test-node/sql/helpers.node.ts`, `migration_1000_test.node.ts` and others) | the real migration chain | assertions per migration; no schema comparison seen |
| Delta Chat | a test hook `STOP_MIGRATIONS_AT` stops the chain at a version; `src/sql/migrations/migrations_tests.rs` | real chain | per-migration assertions |
| Thunderbird Panorama | none found (not live) | | |

**Recommendation.** `.sql` text, not binary, because:
a diff of a `.sql` fixture is reviewable and a binary `.db` is not; a `.sql` file carries the two
licence lines our rule requires of every file that can hold a comment, whereas a binary needs a
`REUSE.toml` entry; `CREATE` text is stored in `sqlite_schema` exactly as given, so schema
fidelity is the same; and a fixture is made once from the then-current schema text and frozen.
What a binary keeps and `.sql` loses: header fields, page size, free-list state, and the
`sqlite_schema` text that older `ALTER` statements or an older SQLite wrote. For stage 7 there is no
released version, so the fixture is a frozen copy of version 1 plus a few rows, and one real
migration 2 to exercise the path. Pitfalls, verified:

- `sqlite3 file .dump` output does not contain `user_version` or `application_id` (I ran it);
  write those `PRAGMA` lines by hand in the fixture.
- `.dump` begins with `PRAGMA foreign_keys=OFF; BEGIN TRANSACTION;`; fixtures loaded with
  `execute_batch` need nothing more.

**The comparison.** Mozilla's text comparison needs a `normalize` function (about 40 lines) because
`ALTER` edits text (`ADD COLUMN` appends text to the `CREATE TABLE`; I ran it: after `ADD COLUMN c
INTEGER NOT NULL DEFAULT 0` the stored text ends `, c INTEGER NOT NULL DEFAULT 0) STRICT`, so a
fresh `CREATE` written with a different layout differs). I would compare by structure, since it is
what the program depends on and needs no normaliser:

```sql
-- tables and columns (including hidden and generated columns)
SELECT m.name, c.cid, c.name, c.type, c."notnull", c.dflt_value, c.pk, c.hidden
  FROM sqlite_schema m, pragma_table_xinfo(m.name) c
 WHERE m.type = 'table' AND m.name NOT LIKE 'sqlite\_%' ESCAPE '\' ORDER BY 1, 2;
-- indexes and their columns, with order and collation
SELECT m.name, il.name, il."unique", il.partial, ix.seqno, ix.name, ix.desc, ix.coll, ix.key
  FROM sqlite_schema m, pragma_index_list(m.name) il, pragma_index_xinfo(il.name) ix
 WHERE m.type = 'table' ORDER BY 1, 2, 5;
-- foreign keys
SELECT m.name, f.* FROM sqlite_schema m, pragma_foreign_key_list(m.name) f WHERE m.type = 'table';
-- STRICT, WITHOUT ROWID, CHECK constraints and the triggers and views: only in the text
SELECT type, name, tbl_name, sql FROM sqlite_schema WHERE type IN ('trigger', 'view') ORDER BY 2;
```

Rust runs both queries on both databases and asserts equality of the rows. `CHECK` text and the
`STRICT` option appear only in `sqlite_schema.sql` (`pragma_table_list` shows `strict` and
`wr` (without rowid) as columns in 3.37 and later: recalled, check). `ALTER` does not rewrite a
`CHECK` text except for renames, so keep `CHECK`s out of ad-hoc `ALTER`s and use the rebuild when a
check changes, which makes the text equal.

**`sqldiff`** is rejected: its page says it "does not (currently) display differences in TRIGGERs
or VIEWs", is "not designed to support schema migrations and is forgiving with respect to differing
column definitions", and needs `--lib` for "application-defined collating sequences that are
required by the schema", which ours is. It is shipped in `sqlite-tools` zips, not pinned by mise.

**What else the migration test checks.** After migration: `PRAGMA integrity_check` and
`foreign_key_check` return nothing; row counts equal; a sample row reads through the real domain
constructors. A crash test (the stage's own harness that stops the writer at each step): abort inside
migration 2 (after each statement), reopen, assert the file is at version 1 with the old schema, then
migrate again and compare with a fresh database.

### 3.5 How SQL is written and kept

**Options**

1. `const` strings beside the Rust that binds them. The statement and its parameter order are on one
   screen; no extra files; each constant is private to its module; unused ones are `dead_code`
   warnings. Cost: no SQL tool sees it.
2. `.sql` files read with `include_str!`. Editors and a SQL linter see them; a missing file fails
   the build. Cost: a file of three lines carries two licence comment lines and a name; indirection
   between binder and text.
3. A generator. See below.

**Recommendation:** schema and migrations (long, DDL, worth a linter and a `sqlite3` session) as
files; queries (short, tied to their binders) as constants. Keep every query constant in a list the
test can walk. A declarative `macro_rules!` that defines the constants and the list together keeps
the two from drifting; ordinary Rust, not lint machinery. Alternatively, put query text as files and
have the test read the directory, which also catches a file that no code names (the `include_str!`
constant would be a `dead_code` warning too).

**Generators, fairly.** `sqlc` (18.6 k stars, MIT, in the mise registry as `aqua:sqlc-dev/sqlc`) is the
leading schema-first generator. Its SQLite engine plus `tunamaguro/sqlc-gen-rust` v0.1.15 (46 stars,
Apache-2.0, created 2025-06-29, last release 2026-12-08) lists `rusqlite` among its crates (its README,
verified). Reasons I would not adopt it now: (a) it generates types from SQLite's declared column
types, so an identifier arrives as `i64` and a mailbox name as `String`; the store would still need
the conversion layer to constructors, so the saving is the binding boilerplate only; (b) its example
output begins `#[allow(warnings)] mod queries;` (the `examples/authors/rusqlite/src/lib.rs` in its
repository), which rule 2 forbids and which the "generated code" grant, written for CXX-Qt bridge
modules, does not cover; (c) its README warns that SQLite's dynamic typing makes `NUMERIC` columns
fail at run time ("decoding can fail with a type mismatch"); (d) a WASM plugin fetched by URL and hash
is one more thing to pin; (e) 46 stars and a version below 1.0 against rule 3's "established".
`cornucopia` (1,185 stars, 1.1.0 released yesterday) generates only for PostgreSQL. I found no
maintained SQLite equivalent of it. `serde_rusqlite` is the most used helper (1.2 M recent downloads)
and a fair choice for a program that trusts its rows; ours does not (3.7).

**Does each survive the rules?** `serde_rusqlite`, `rusqlite_from_row`: no builder, SQL written out,
no `sqlx`; but they put raw field types in the middle and bypass P3 unless wrapped. `turbosql`: SQL
is generated, not written out: fails. `sqlc`: SQL written out, passes the letter; fails rule 2 as
generated today.

**Where this closes a door.** Full-text search (stage 33) adds `fts5` virtual tables and triggers
in `.sql` migrations: files handle that better than constants. Live views (stage 8) need the
query text of each view; a list of constants is easy to extend.

### 3.6 How SQL is checked without running the program

**Prepare every statement in a fast test.** `sqlite3 :memory: "CREATE TABLE a(x); SELECT zz FROM
a;"` fails with "in prepare, no such column: zz" (ran today): names are resolved at prepare, so a
misspelt column or table fails without a row. The test opens a database migrated to the latest
version (the same function production uses), and calls `prepare` on each constant, then checks
`parameter_count()` against what the binder binds and, for reader statements, `readonly()` is
true (`Statement::readonly` exists in `rusqlite`; recalled, check the name). This is the biggest
return for the least code. `Connection::prepare_cached` in production then reuses the same text.
Note: `prepare` compiles only the first statement of a string and, since 0.43, rejects empty or
comment-only SQL (0.43.0 release notes, verified), so give it one statement per constant.
`rusqlite`'s `prepare_and_bind!` macro (feature `rusqlite-macros`) checks at build time that named
parameters in a string literal match local variables; it needs the literal in the macro call,
which conflicts with a constant beside it. Not adopted.

**Query plans.** Facts: SQLite's page says `EXPLAIN QUERY PLAN` output "is intended for interactive
debugging only. The output format may change between SQLite releases. Applications should not
depend on the output format"; it changed in 3.24.0 and again in 3.36.0 (verified). Today's 3.51.0
output for a search on an indexed column is `SEARCH a USING COVERING INDEX a_y (y=?)`; a query with
`ORDER BY y` over the whole table reads `SCAN a USING COVERING INDEX a_y`: "SCAN" appears for a
good ordered read too, so "no `SCAN`" would reject the main windowed-list query.
Options:

| Check | Stability | Catches | Cost |
| --- | --- | --- | --- |
| `insta` snapshot of the EQP text per query | breaks when `rusqlite` bumps SQLite (3.54.1 in 0.43, 3.55.0 in 0.44), reviewed by hand | any change | churn at each bump |
| Assert the EQP text contains `USING INDEX name` or `SEARCH` | text-dependent but loose | a lost index | still format-dependent |
| `Statement::get_status(StatementStatus::FullscanStep)`, `Sort`, `AutoIndex` after running the query on a fixture of a few thousand rows | counters of the engine, documented as such (`sqlite3_stmt_status`: "number of times that SQLite has stepped forward in a table as part of a full table scan"; "number of sort operations"); the enum exists in `rusqlite` 0.44.0 (`statement.rs` line 821) | a query that visits many rows or sorts | needs data; the bound must be set per query (for a `LIMIT 50` window over an index, steps stay near 50) |

Recommendation: the counter test as the rule ("a read path never sorts and never visits more than
its window plus a small constant"), with the EQP text printed in the failure message and optionally
one `insta` snapshot kept for the few queries where the developer wants to see the plan. I did not
run the counters: whether an index-ordered `SCAN ... LIMIT` counts its steps in `FullscanStep` is for
an experiment (4.3).

**`STRICT` and `CHECK`.** `STRICT` (3.37.0 and later) allows only `INT`, `INTEGER`, `REAL`, `TEXT`,
`BLOB`, `ANY`; a value that cannot be converted losslessly raises `SQLITE_CONSTRAINT_DATATYPE`;
`PRIMARY KEY` columns are implicitly `NOT NULL`; `integrity_check` and `quick_check` check column
types in `STRICT` tables (`stricttables.html`, verified). Without it SQLite stores a text in an
`INTEGER` column when it cannot convert (the page's own example). Use `STRICT` on every table.
`CHECK` constraints are worth having for what is structural and cannot change without a migration:
`CHECK (id > 0)` is not needed for a rowid alias that `AUTOINCREMENT` never makes zero, but a
`CHECK (length(...) > 0)` or `CHECK (kind IN (...))` repeats what a Rust constructor says, which is a
second authority (P6) and a closed set written twice (P15). I would keep `CHECK` for: non-negative
counts and sizes, boolean columns `IN (0, 1)`, and a closed set of kinds *where the kind is stored as
a small integer the store itself assigns*. Let the Rust constructors own everything about text.

**Linters and formatters.** None can lint SQL held in Rust strings, so they see only the `.sql` files
(schema, migrations, any query files). For that small set the value is style only: SQLite's own
`prepare` is the authority on syntax. If the developer wants a style gate:
`sqlfluff` (MIT, 10 k stars, 12 M monthly downloads, the reference tool; its `sqlite` dialect lists
`STRICT`, `WITHOUT ROWID`, upsert, `RETURNING` and generated columns in its source) pinned as
`"pipx:sqlfluff"` beside the existing `pipx:reuse` and `pipx:clang-format`. Its default rule set is
large and opinionated; each rule switched off would carry its reason in its config file, which is
where this repository keeps such grants. Rival `sqruff`: faster, one binary, an `aqua` package, and
binaries for the five platforms; younger on SQLite (two open issues above, both from this
November). I ran neither tool (running means installing a binary, which the brief forbids): whether
either accepts our schema files unchanged is for the experiment in 4.3. A formatter with no linter
(`sql-formatter`, `sqlfmt`) buys little; `sqlfmt` does not even format `CREATE TABLE`.

### 3.7 Bound parameters only (ST-05) and names that cannot be bound

How `rusqlite` binds (verified in the 0.44.0 source): `params![a, b]` and tuples of `ToSql` for
positional parameters (`?1`), `named_params!{":id": id}` for named; `execute`, `query_map`,
`query_and_then` and `prepare_cached` take them. In 0.44.0 `ToSql::to_sql` was changed to
`fn to_sql(&self, a: Assign) -> Result<()>` (release note "Refactor ToSql trait #1896"): an
implementation calls `a.assign_int(...)` and the like. `serde_rusqlite` 0.46.0 already follows 0.44.

What catches SQL built with `format!`:

1. **The compiler, by type (P14).** The store has one module that touches `rusqlite`; its
   wrappers take `sql: &'static str`. A `format!` result is a `String`; `&format!(..)` is not
   `'static`, so it does not compile. The only ways round are `Box::leak` / `String::leak`, which are
   banned by `disallowed-methods` in the store's `clippy.toml`. (A crate's own `clippy.toml` replaces
   the root's, and `crates/mailgen/clippy.toml` already does this with `disallowed-methods`,
   `disallowed-types` and `disallowed-macros`, verified.) The same file bans the direct
   `rusqlite::Connection::{execute, execute_batch, prepare, prepare_cached, query_row}` so that only
   the wrappers are callable: that is a lint, in tooling, with no custom machinery.
2. **Review**, as the threat model says ("Review"): the module boundary makes it a one-file review.
3. Clippy has no lint for "SQL from `format!`"; I found none in its list and I know of no Rust
   community lint for it (recalled).

**Names that cannot be bound** (a table, a column, `ASC`/`DESC`, a limit that is part of the plan):
decide them by a closed `enum` and give each case its own constant, never by text:

```rust
enum Direction { Ascending, Descending }
const LIST_ASC: &str = "SELECT ... ORDER BY display_key ASC, id ASC LIMIT ?1";
const LIST_DESC: &str = "SELECT ... ORDER BY display_key DESC, id DESC LIMIT ?1";
fn list_sql(d: Direction) -> &'static str { match d { Direction::Ascending => LIST_ASC, Direction::Descending => LIST_DESC } }
```

A table name never varies: the store has one function per entity kind, which is the architecture's
own shape. `LIMIT` and `OFFSET` can be bound (`LIMIT ?1`). For a list of identifiers of unknown
length (a ChangeSet read-back, "these 300 messages") use
`WHERE id IN (SELECT value FROM json_each(?1))` with one JSON text parameter, built from numbers the
store itself formatted; the JSON functions are built in since 3.38.0 (`json1.html`, verified). The
usual alternative, building `?,?,?` placeholders, needs `format!` or a string join; it is safe in
fact (only `?` and commas) but it defeats the rule above and the prepared-statement list.

### 3.8 Rows to domain values

**Orphan rule.** `Id<K>` lives in `zganda-domain`, which must not depend on `rusqlite`; `FromSql`
and `ToSql` live in `rusqlite`. In `zganda-store`, neither is local, so `impl FromSql for Id<K>`
is refused by the compiler. Three ways that compile:

1. Free functions in the store: `fn id<K>(row: &Row<'_>, i: usize) -> Result<Id<K>, StoreError>`
   reading an `i64`, `u64::try_from`, `Id::from_raw`. Simple; no new type.
2. A store-local trait (`trait Column: Sized { fn read(...) -> ...; fn write(...) }`) implemented
   for the domain types (a local trait for a foreign type is allowed). Composes with a macro or
   generics for `Id<K>`, names and timestamps.
3. A store-local wrapper `struct Col<T>(T)` with `ToSql`/`FromSql`. Works with `params!` but wraps
   every value and, since 0.44, must implement the new `to_sql(&self, a: Assign)`.

I would take (2) for types with constructors and plain `i64`/`&str` for the rest. Reading a row:

```rust
const MESSAGE_COLUMNS: &str = "id, mailbox_id, received_at, ...";   // one place for the order
fn message(row: &Row<'_>) -> Result<Message, StoreError> {
    let id = Id::<MessageKind>::read(row, 0)?;     // consts, not literals: default_numeric_fallback
    ...
}
```

**By index or by name.** `row.get("name")` calls `Statement::column_index`, which is a linear scan
over the column names with a case-insensitive compare, once per call (`column.rs` line 164,
verified). For a list that is read a window at a time that is nothing; on a million-row load or a
full scan, use indexes, and keep the column order in one constant beside the `SELECT` list, or call
`column_index` once before the loop. Indexing is lint-clean (`usize` constants; `row.get`'s index is
not slice indexing). The workspace's `default_numeric_fallback` makes `0` a lint, so name the
columns as `const ID: usize = 0;`.

**A row that fails its constructor.** P11 says a violated invariant is a bug that stops the program;
every other failure is a value (§16). The constructor's invariant is not violated by the code of
this process: the data came from a file. That file was written by earlier versions of the program
(a migration bug), by a newer one (we refuse those), by the user with a tool, or by a damaged disk.
P4 puts recognition at the edge where input enters; the database is such an edge. And §16 asks for
the smallest enclosing unit of failure (one message, else one mailbox). My recommendation is a
typed fault `StoreError::RowRejected { table: Table, column: Column }` (closed enums, no value and
no string, since values may be private), returned for that row, which the engine can contain at
one message. A panic would take a million-message account down for one bad row. The **writer**
side is the opposite: a value the store itself is about to write that its constructor would
refuse cannot exist, since the type is already valid (P3). To make a bad row rare, `STRICT` and a
few `CHECK`s keep the database from holding what the type cannot (3.6). Whether a repeat of the bad
row at start-up should be a "repair" job or a message in the log is for the developer; the
architecture has no repair path by design (§16).

`rusqlite::Error` carries strings (`SqliteFailure(_, Option<String>)`) that can include table and
column names and sometimes values from a failed constraint. The architecture says no fault is a
string and `Debug` of a type that can hold content prints none of it. The store maps `rusqlite::Error`
into its own closed enum by `ErrorCode` and `extended_code` at the one module that sees it, and never
wraps the original as a `#[source]` that is formatted.

**Integers.** SQLite's `INTEGER` is a signed 64-bit value; `u64` and `NonZeroU64` are not storable
above `i64::MAX`. In `rusqlite` 0.44.0 and 0.43.0 `ToSql` and `FromSql` for `u64`, `usize`,
`NonZeroU64` exist **only with the feature `fallible_uint`** (`to_sql.rs` line 217 onwards, `from_sql.rs`
lines 144 and 162, both `#[cfg(feature = "fallible_uint")]`; `Cargo.toml` line 111; verified). With
it, a value above `i64::MAX` fails at bind time with `ToSqlConversionFailure`, and a zero or a
negative fails at read time with `FromSqlError::OutOfRange`. I would not turn it on: the store
converts by hand, `i64::try_from(id.get().get())` and `u64::try_from(raw)`, which also keeps the
workspace's `as_conversions` lint satisfied and puts the range rule in one place. The Thunderbird
Panorama design note says the same in other words: SQLite "only supports signed integers", so "set
and read values using the same types", and its team chose 64-bit identifiers because 32 bits
roll over in a global database (`source-docs.thunderbird.net/panorama`, verified).

A lookup by an `Id` above `i64::MAX` can be asked (a command-line argument parses as `u64`); it
cannot exist in the store, so convert with `i64::try_from(...).ok()` and answer "missing", not a
fault.

**`AUTOINCREMENT` or not.** (`autoinc.html`, verified.) `INTEGER PRIMARY KEY` alone gives "one more
than the largest rowid currently in use", so after the newest row is deleted its number is given
again. `AUTOINCREMENT` gives a number larger than any that ever existed in the table, kept in
`sqlite_sequence`, at the price of "extra CPU, memory, disk space, and disk I/O overhead". Rolled
back numbers are reused either way. With the largest value reached, plain rowid picks random free
numbers and `AUTOINCREMENT` fails with `SQLITE_FULL`; at 2^63 that is not a concern.
Here the identifier leaves the store: it names a blob file (stage 16), is stored on an outbox entry
(stage 13), is held by a live view and by a selection in the interface. If a server expunges the
newest message and the next sync inserts another, plain rowid hands the new message the old
number: a stale blob file, a stale selection or an outbox entry now names a different message. That
is the failure the brief states ("an identifier must never be reused"). I recommend `AUTOINCREMENT`
on every table whose identifiers leave the store, and measuring its cost on the million-message
loader (4.3). Alternatives: an own counter table per kind updated in the same transaction (more code,
same cost, no gain). Two details: use `INSERT ... ON CONFLICT DO UPDATE` and not `INSERT OR REPLACE`,
because `REPLACE` deletes and reinserts and so changes the identifier; and `sqlite_sequence` is
written in the transaction that inserts, so it is covered by the commit and the change set.
`NOT NULL` is implied for `INTEGER PRIMARY KEY` in a `STRICT` table.

## 4. Conflicts, pitfalls, what only a measurement settles, the developer's choices, sources

### 4.1 Conflicts with the rules or the architecture

1. **`rusqlite` has moved past the version the brief judged.** 0.44.0 is out since 2026-12-10, with
   a new `ToSql` signature and SQLite 3.55.0 bundled. The migration crate and `refinery` do not yet
   accept it (2.9.0 needs `^0.43.0`; `refinery-core` 0.10.2 is capped at `<=0.43`). The Renovate rule
   ("everything upgradeable, nothing holds a pin back") meets a real wait. It is not a conflict if the
   developer accepts that `rusqlite` and its adopted helper move together, one to a few weeks late.
2. **Firefox Places does not refuse a newer database** (`Database.cpp` lines 1216 to 1219: a downgrade
   "sets back the schema version"). This argues against §8's "refused, not opened", for a program
   with a different problem (old and new versions of a browser share a profile; its schema is
   mostly rebuildable). Signal refuses and shows a dialogue. I do not think the evidence
   disfavours §8; the developer should know the field is not uniform.
3. **Rule 2 against the generators**: `sqlc-gen-rust`'s sample output carries `#[allow(warnings)]`.
4. **Rule 2 and `rusqlite_migration`'s documentation**: the crate warns that `PRAGMA` inside a
   migration is discouraged; `application_id` and `user_version` pragmas are inside the migration
   transaction here and are fine, but `foreign_keys` and `journal_mode` are not and are handled
   outside. No lint conflict.
5. **Lints on the store's own code**: `unused_results` needs `let _: usize = conn.execute(...)?`;
   `default_numeric_fallback` and `as_conversions` shape the row code as shown; none blocks anything.
   The crate's own source has `expect`/`unreachable!`, which is a dependency, not ours.

### 4.2 Pitfalls

- **A collation registered on the connection that migrates.** `sqldiff`'s page says a schema can
  "require application-defined collating sequences", and `ALTER TABLE` "attempt[s] to reparse the
  entire schema". So the display-order collation (§5.5 of the earlier research) must be registered
  before the migrator's first statement, and on every connection that opens the file, including a
  test that compares schemas. What exactly SQLite does with an unknown collation in an index at
  open time I did not test (4.3).
- **One writer and the migration.** The migration runs on the writer's connection, before any reader
  is opened (readers must not open a database whose version they do not know). Open order: writer
  checks and migrates, then readers open and only check.
- **`foreign_keys` is per connection**: after the migrator turns it off and on again, assert it is on
  (`PRAGMA foreign_keys` returns 1) before handing the connection to the writer.
- **`INSERT OR REPLACE`** changes identifiers (above).
- **Editing a released migration** is not detected by `rusqlite_migration`; the fixture-versus-fresh
  comparison is what notices.
- **WAL growth** during a rebuild (above) and the second copy of the table on disk.
- **A sync cursor** is in the same transaction as the changes it covers; a migration that rebuilds
  `messages` and drops the cursor table's content would break that; migrations of server-held data
  may rebuild from the server, local-only data (outbox, drafts, settings) must be copied, never
  dropped (§8).
- **Leaving `application_id` out.** Without it a SQLite file of another program in the same
  directory is migrated as if ours.

### 4.3 What only a build or a measurement can settle, and the smallest experiment

1. Does `rusqlite_migration` 2.9.0 work with `rusqlite` 0.44 if cargo is allowed to override its
   requirement (it will not, while `links` is single-copy); `[patch]` of a fork is out of the question
   by Rule 3. Smallest experiment: none needed; wait or hand-write.
2. Cost of `AUTOINCREMENT` on the loader: insert a million `messages` rows in batches of 10,000 with
   and without it; compare time and file size. Expected small; not measured.
3. Cost and WAL growth of a twelve-step rebuild of `messages` with its indexes on the million-row
   database, with `synchronous=NORMAL`, WAL: time, peak `-wal` size, peak disk.
4. Whether an index-ordered `SCAN ... LIMIT n` counts toward `FullscanStep`, and whether the counter
   test stays stable across SQLite 3.54.1 and 3.55.0 (a ten-line test on both bundled versions).
5. What SQLite does when it opens (and parses the schema of) a database whose index names a
   collation that the connection has not registered, with and without a statement that touches the
   index; and what `PRAGMA application_id` does on such a file.
6. That `PRAGMA application_id = N` inside a rolled-back transaction rolls back (a three-line
   `sqlite3` run).
7. Whether `sqlfluff` and `sqruff` parse our real `CREATE TABLE ... STRICT` schema with its
   collation, partial indexes and triggers, and with which rules off.
8. The columns of `pragma_table_list` (recalled); confirm in `pragma.html`.
9. Whether `migrations` list `const` construction (`Migrations::from_slice` in a `const`) compiles
   under the repository's lints (README shows it compiling in an example).

### 4.4 Choices that are the developer's

1. **Crate or loop for migrations**: `rusqlite_migration` with the lag, or about 45 hand-written
   lines with none. This is the main one.
2. **Whether to pin `rusqlite` at 0.43 until the migration crate follows**, or go to 0.44 now with
   the hand-written loop.
3. **`AUTOINCREMENT` on every entity table** (my recommendation) or only some.
4. **`STRICT` on every table** (my recommendation) and which `CHECK`s the database may hold.
5. **Whether a row that fails its constructor is a fault in one unit** (my recommendation) or a
   panic.
6. **A SQL style tool or none**, and which.
7. **Whether to enable `fallible_uint`** (I would not).
8. **Whether a backup copy (`VACUUM INTO`, which writes a compacted copy to a new file; verified in
   `lang_vacuum.html`) is made before a migration** once the developer's data is kept (from stage 35).
   None of the programs I read does it in the code I read; I did not search for it.

### 4.5 Sources

Read today (2026-12-18) unless stated.

- crates.io API: `rusqlite`, `rusqlite_migration`, `refinery`, `refinery-core`, `migratio`,
  `schemer`, `schemerz`, `schemerz-rusqlite`, `migrant_lib`, `serde_rusqlite`, `rusqlite_from_row`,
  `turbosql`, `cornucopia`, `sqruff`, `sqlformat`, `include_dir`, `libsqlite3-sys`, with their
  `/dependencies` and `/reverse_dependencies` endpoints.
- GitHub API: stars, push dates, releases of `rusqlite/rusqlite` (release notes of v0.43.0 and
  v0.44.0), `cljoly/rusqlite_migration` (pull requests #376 to #383), `rust-db/refinery` (pull
  requests #464 to #468), `quarylabs/sqruff`, `sqlfluff/sqlfluff`, `tconbeer/sqlfmt`,
  `sql-formatter-org/sql-formatter`, `tunamaguro/sqlc-gen-rust`, `sqlc-dev/sqlc`,
  `cornucopia-rs/cornucopia`, `zcash/schemerz`.
- Source read: `rusqlite_migration` at its head (`rusqlite_migration/src/lib.rs`, `fk_check.rs`,
  `errors.rs`, `Cargo.toml`, `README.md`); `refinery` at its head (`refinery_core/Cargo.toml`,
  `src/runner.rs`, `src/drivers/rusqlite.rs`, `README.md`); `rusqlite` 0.44.0 and 0.43.0 crate
  tarballs (`src/types/to_sql.rs`, `from_sql.rs`, `statement.rs`, `row.rs`, `column.rs`, `lib.rs`,
  `Cargo.toml`); `libsqlite3-sys` 0.40.0 and 0.41.0 (`sqlite3/sqlite3.h`);
  `mozilla/application-services` (`components/support/sql/src/open_database.rs`,
  `components/autofill/src/db/schema.rs`, `components/places/src/db/schema.rs`, `sql/tests/*.sql`);
  `chatmail/core` (`src/sql/migrations.rs`, `src/sql.rs`); Signal-Desktop
  (`ts/sql/migrations/index.node.ts`, `ts/test-node/sql/helpers.node.ts`, `app/main.main.ts`,
  `_locales/en/messages.json`); Firefox (`toolkit/components/places/Database.cpp` and the listing of
  `tests/migration/`, on hg.mozilla.org); Thunderbird
  (`mailnews/db/panorama/src/DatabaseCore.cpp`, `DatabaseUtils.cpp`;
  `https://source-docs.thunderbird.net/en/latest/panorama/index.html`); `sqlfluff`'s
  `dialect_sqlite.py`; `sqruff`'s `sqlite.rs` and issues #5249 and #5291; `sqlfmt`'s README;
  `tunamaguro/sqlc-gen-rust`'s README and `examples/authors/rusqlite/src/lib.rs`.
- SQLite documentation: `lang_altertable.html`, `pragma.html`, `foreignkeys.html`,
  `stricttables.html`, `autoinc.html`, `eqp.html`, `fileformat2.html`, `sqldiff.html`, `json1.html`,
  `lang_vacuum.html`, `c3ref/c_stmtstatus_counter.html`, `download.html`,
  `changes.html`, and `magic.txt` from the SQLite repository.
- Commands run: `sqlite3` 3.51.0 (macOS system) for the rollback, `.dump`, `NOTADB`, `ALTER`,
  `EXPLAIN QUERY PLAN`, missing-column and `DROP TABLE ... CASCADE` experiments; `mise registry`
  (read only); `gh api`; `curl` of the sources above. No binary was installed or run apart from
  `sqlite3`, `mise registry` and `gh`.
- PyPI (`sqlfluff`, `shandy-sqlfmt`), pypistats and npm registry for the formatter figures.
- Recalled, not checked: that Clippy has no lint for SQL built by `format!`;
  `pragma_table_list` columns; that `application_id` rolls back with its transaction.
