---
name: inspecting-the-store
description: "Use when looking inside a zganda store file (zganda.sqlite3): reading its schema or rows, checking which plan SQLite picks for one of the store's statements, asking which index would serve a new query, or checking a file for damage, and when a store query looks slow"
---

# Inspecting a store with SQLite's shell

## Overview

`sqlite3` in `mise.toml` is SQLite's shell at the version the store bundles through
`libsqlite3-sys`, so the plans it shows are those the program gets; the host's own `sqlite3` is
another version and can plan differently. `references/ref-docs/sqlite/` holds SQLite's
documentation at that version (`bun tools/reference.ts check`; `just reference` if stale).
`docs/Storage_Access.md` says how the store reaches the database; this skill only looks.

## A store to look at

Only generated mail, never a real mailbox (rule 10: nothing private is recorded).

- `mise exec -- just fixture-db 2000 target/inspect-store` writes `target/inspect-store/zganda.sqlite3`
  from the first 2,000 generated messages in seconds; a million takes minutes. The directory must
  not exist yet. Add `--one-mailbox` to file every message in the first mailbox; without it the
  largest mailbox holds about half.
- `just measure-store` keeps its last load as `target/measure/fixture/`.

Open it read-only, so that looking changes nothing: `mise exec -- sqlite3 -readonly <file>`. This
works while the program has the store open too: what keeps a second store out is a lock on
`zganda.lock`, another file, which the shell does not ask for.

## Commands

| To | Run |
| --- | --- |
| List tables, read one's schema | `.tables`, `.schema message` |
| See the plan of a statement | `.eqp on`, then the statement with literal values for `?1`; `.eqp full` adds the bytecode |
| Ask which index would serve a query | `.expert`, then the query; it suggests `CREATE INDEX` lines and creates nothing |
| Check a table for damage | `PRAGMA integrity_check(message);` |
| See the file's size | `PRAGMA page_count;` and `PRAGMA page_size;` |

The store's statements are constants in `crates/store/src/db/statement.rs` and the files of
`crates/store/src/db/statement/`, one per variant of `Statement` or of a group's enum; copy one
from there rather than writing it
again.

## Common mistakes

- **`no such collation sequence: zganda_root`.** The program registers that collation; the shell
  has none. `mailbox_by_display` uses it, so a whole-file `PRAGMA integrity_check` or
  `quick_check`, and a query ordering mailboxes by name, fail in the shell. Check the other tables
  one by one, as above.
- **Taking a plan from the shell as the proof.** The test
  `hot_statements_search_and_never_scan` in `crates/store/src/reader.rs` is what holds every hot
  statement to a search, with and without `ANALYZE`'s statistics; a new statement is added there.
  The shell is for finding out why, not for showing that it is so.
- **Running `ANALYZE` on a store and reading plans after.** A store gathers no statistics, so
  plans after `ANALYZE` are not the program's. The test checks both states; in the shell, use a
  copy for that.
- **`.scanstats`.** conda-forge's build has no `SQLITE_ENABLE_STMT_SCANSTATUS`, so it reports
  "not available in this build"; time a read with `just bench` instead.
- **`.dbinfo`.** It needs `sqlite_dbpage`, which this build leaves out; use the size pragmas.
