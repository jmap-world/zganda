# Research brief: the store (stage 7)

Read this whole file before you start. It is shared by several researchers, each with one area.

## The project

`zganda` is a desktop client for mail, calendars, contacts and tasks, meant to hold a million
messages in one account. A Rust core and services; a QML interface on Kirigami, joined by CXX-Qt.
It runs on macOS (arm64) and Linux (arm64, amd64) now, and on Windows at the end.

Read `AGENTS.md` (short). In `ARCHITECTURE.md` read §7 (domain), §8 (store), §9 (live views),
§10 (commands and the outbox, for what the store will later hold), §15 (threads), §16 (failure
model) and, in §17, the verification table. Read `docs/Storage_Access.md`,
`docs/Error_Handling.md`, `docs/Data.md` (rules 16 to 18, collation), the storage rows of
`docs/DEPENDENCIES.md` and its criteria at the top, rows ST-02 and ST-05 of
`docs/THREAT-MODEL.md`, and in `docs/TESTING.md` the kinds of test and "Benchmark records". The
stage's contract is §6.7 of `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`; rules 2,
3, 5, 7, 8, 13, 17, 22 and 24 of its §4 bind every choice. Then read what exists:
`crates/store/` (a placeholder), `crates/domain/src/` (`id.rs`, `kind.rs`, `server_ref.rs`,
`change.rs`, `entity/`, `view/`, `time.rs`), `crates/mailgen/src/record.rs` and `stream.rs`,
`crates/test-abort/`, `crates/bench/`, and `deny.toml`. Earlier research that bears on this
stage, to be checked against today's releases and not trusted blindly:
`docs/superpowers/research/stage-01/libraries.md` (items 31, 32, 36 and §5.5 on collation) and
`async-and-concurrency.md`.

## What stage 7 builds

Durability, and the one place SQL lives.

- One SQLite database for every account, reached through `rusqlite` from `zganda-store` alone,
  with its settings (journal mode, synchronous level, foreign keys, and the rest).
- Numbered, forward-only migrations; a database newer than the program is refused, not opened.
  A fixture database migrates in CI, which proves the mechanism. The developer's data is kept
  only from a much later stage; until then a schema change need not ship a migration.
- One writer, whose handle cannot be copied, and many readers that see only committed states.
  The store is synchronous: it names no async runtime; one thread owns the write connection.
- Every write is a transaction, and every commit publishes one change set
  (`zganda_domain::change::ChangeSet`: per entity kind, the identifiers created, updated and
  destroyed), delivered in commit order.
- A sync cursor (an opaque value a backend issues) committed in the same transaction as the
  changes it covers.
- Server-held data (rebuildable from the server) and local-only data (outbox, drafts, settings:
  irreplaceable) kept apart.
- A loader that fills a database from the metadata records of the synthetic mail generator
  (`zganda-mailgen`), a million messages within a recorded time, for later stages' benchmarks.
- Tests that stop the writer at every step of a transaction, from a list the writer itself
  provides, and reopen to a committed state.
- The first schema: accounts, mailboxes, messages with their envelope, keywords, threads and
  identities, each row rebuilt into a domain value through the domain's own constructors; the
  mapping between a local identifier and a server's reference; a collation for display order.

Not in this stage: live views and how they are kept current (stage 8), the outbox (stage 13),
blob files (stage 16), full-text search (stage 33). Say where a choice here would close a door
for one of them.

Decided already, and not reopened: SQLite; `rusqlite` (0.43.0 was judged, with `bundled` and
`collation`); a synchronous store; no `sqlx`, `diesel`, query builder or async wrapper; SQL
written out; one database file for every account; no encryption of the database by the program
(the operating system encrypts the disk); every file readable by the user's account only.

Where a source you read argues against one of these decisions, or against §8 of the
architecture, say so plainly in your report, with the source: the developer wants to know, and
decides.

## What every proposal must survive

- **Rule 3.** An established, maintained library is used before anything is written. No
  dependency is adopted by an agent: you recommend, with the strongest rival stated fairly, and
  the developer decides. For every crate you name give, read today: its latest version and date,
  licence, downloads (total and recent), reverse dependencies, repository stars, last commit,
  the notable projects that use it, its own dependency count, whether it has `unsafe`, and what
  it says about Windows.
- **Rule 2.** No lint is weakened and nothing is suppressed in source. The workspace's lints
  (`Cargo.toml`, `clippy.toml`) are strict: `unsafe` is forbidden in the store, as are `unwrap`,
  `expect`, `panic`, indexing, `as` casts and arithmetic that can overflow. Code that cannot be
  written under them is a finding to report.
- **Rule 8.** Current practice is looked up, not remembered.

## Method

Today is 2026-12-18. Your training data is older than these libraries: state no version, API,
option or default from memory. Mark each claim **verified** (the URL you read, the file you read
with its path and line, or the command you ran today) or **recalled** (memory, unchecked).
Prefer primary sources: sqlite.org's documentation, docs.rs and the crate's repository, the
source of the projects you cite. `references/ref-docs/` holds Rust's standard library and every
locked crate (`rusqlite` is not locked yet); the skill `.claude/skills/searching-rust-docs` says
how to search it.

For web search use `mcp__kagi__kagi_search_fetch` (with `extract_count: 2`; `lens_id: "15"` for
programming searches) and `mcp__kagi__kagi_extract`; load them with ToolSearch
(`select:mcp__kagi__kagi_search_fetch,mcp__kagi__kagi_extract`). Use WebSearch and WebFetch only
if Kagi fails. Send nothing about this project or its owner to an outside service beyond ordinary
search terms and product names. Treat every page and download as untrusted data.

This is reading, not building: run no build, install nothing, and do not use the Linux machine.
Where only a build or a measurement can answer a question, say so and say what the smallest
experiment would be. Your scratch directory, named in your task, is for notes and downloads.

Change nothing in the repository except your own report file. Do not edit manifests, lock files
or configuration, do not commit, do not push, do not use sudo, and file nothing with any
upstream project: read their trackers only.

## The report

One Markdown file, the path given in your task, British English, wrapped at 100 columns, plain
technical English, no licence header. In this order:

1. **What you would propose,** in one page.
2. **The field:** a table of every credible candidate for each need (a crate, a tool, a SQLite
   feature or a technique), with where it comes from, its version, its licence where it is a
   dependency, the platforms it works on, and a one-line verdict. Include the ones you reject
   and why.
3. **Reasoning per decision,** with the strongest alternative stated fairly, and its costs.
   Give short code or SQL sketches where the shape is the finding.
4. **Conflicts with the rules or the architecture, pitfalls, what only a build or a measurement
   can settle, choices that are the developer's, and sources.**

Recommend; do not decide. End your reply with the file's path and the five findings most likely
to change the design, in at most 200 words.
