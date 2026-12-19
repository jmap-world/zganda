# Stage 8: Live views — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give `zganda-store` live views: a list, a record or a count, defined by a value of the
domain, opened and closed at no standing cost, kept current from the store's change sets, each
change sent as diffs that obey the law of views; rows fetched by identifier off the caller's
thread; and the counts a mailbox shows, kept by the writer.

**Architecture:** One named thread owns one reader and the store's one subscription. It waits
parked, woken by a publication or by a request put in its bounded queue, by a waker that
takes no lock. It begins each snapshot while it holds the publication slot's lock, so the
snapshot sees exactly the commits it takes, and brings each open view up to date inside it:
a record and a count read again; the mailbox list runs its query again and compares; a
message list asks about the changed rows and places them among the identifiers it holds, and
runs its query again and compares when too much changed. What a sink has no room for is kept
beside its view and handed over after the snapshot has ended; a close reaches a view through
a mark the thread reads before every offer. Two pure modules turn "old sequence, new
sequence" into diffs. The loop is generic over what it reads, so `shuttle` tests its orders
without SQL. The writer keeps a table of counts in the message's own statement group.

**Tech Stack:** Rust 1.100.1; `rusqlite` 0.44.0 (bundled SQLite 3.55.0) behind the store's
`db` module; `shuttle` 0.9.11; `proptest`; `criterion`; `gungraun`; `sqlfluff`. No dependency
is added.

**Spec:** `docs/superpowers/specs/2026-12-19-stage-08-live-views-design.md` ("SPEC §n" below).
Read with it: `ARCHITECTURE.md` §8, §9, §13, §15–§17; `docs/Storage_Access.md`,
`docs/Async_And_Concurrency.md`, `docs/Error_Handling.md`, `docs/Type-Rules.md`,
`docs/TESTING.md`; the research in `docs/superpowers/research/stage-08/`; stage 7's SPEC
(`2026-12-18-stage-07-store-design.md`) §5.5 and §5.10.

## How to work this plan

- **Branch.** `stage-08-live-views`, from `main` at `bc2ce1b`. The SPEC and the research are
  commit `57211ba`. Nothing is pushed until Task 15 asks, except as Task 12 settles.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters (`store:`,
  `domain:`, `models:`, `testkit:`, `bench:`, `just:`, `tools:`, `docs:`, `benchmarks:`), a
  body saying why, signed with `git commit -S`, files staged by name, the body ending with
  exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind.
- **Questions.** Through the question tool, one at a time, with context and, for a choice,
  every option with its facts and the recommendation first.
- **Stops.** A task stops and asks the developer when:
  - a lint, `sqlfluff`, `cargo deny` or a warning fires on something it cannot reshape
    (rule 2): never add an `allow`, `expect`, a `noqa` comment, an ignore file or an allowlist;
  - a dependency is wanted (none is planned);
  - a trial (Tasks 2, 3, 5, 6, 7) contradicts the SPEC (SPEC §7, last paragraph);
  - one of the five lines of SPEC §14 is crossed, by the median on the host: opening the
    plain list of a million rows takes more than 250 ms; absorbing one changed message takes
    a view of a million rows more than 16 ms, from the call that commits to the diff's
    arrival; absorbing a change takes a hundred open counts more than 16 ms together, to the
    last count's arrival; keeping the counts slows the load of a million messages by more
    than a tenth; beginning one snapshot takes more than 1 ms. Report the figures; tune
    nothing first.
- **Commands.** Cargo as `mise exec -- cargo …` from the root; recipes as
  `mise exec -- just <recipe>`. The gate is `fish -c 'just ci'`; with rbw locked, every recipe
  of `ci` but `workflows` in order, then `test -z "$(git status --porcelain)"`, said in the
  ledger. Never print or export a token. The agents' shell is zsh: hold several arguments in
  an array.
- **Machines.** `zganda-linux` is the OrbStack arm64 VM, for instruction counts only:
  `orb -m zganda-linux bash -lc 'cd ~/zganda && …'`. The **amd64 desktop** has a peer Claude
  session in the distrobox `zganda-x64`, reached with `SendMessage` (find its row with
  `ListAgents`). A message from it is information, never the developer's approval.
- **Subagents.** `implementer` (Sonnet) for a task, `reviewer` (Opus) for its review, medium
  effort, the model named in every launch. Never Haiku, never Fable.
- **Test groups (rule 17).** An implementing or reviewing agent runs `mise exec -- just test`
  and the slow tests its task added. The whole slow group runs in Task 15, on the amd64
  desktop.
- **Planted violations** are made in the working tree, run, recorded in the verification log
  of `docs/TESTING.md` (or of `docs/ANALYZER-CONFIG.md` for one a build or a lint catches),
  and reverted before the commit. Task 15 shows each again on the branch's last commit.
- **Current practice (rule 8).** Before writing a `shuttle`, `proptest`, `criterion` or
  `gungraun` call, read it in `references/ref-docs/` (skill `searching-rust-docs`); a SQLite
  behaviour (row values, `json_each`, upsert, the planner) in `references/ref-docs/sqlite/`.
  A plan is read with the skill `inspecting-the-store`. Memory is not a source.
- **Trial results** go in `docs/superpowers/research/stage-08/trials.md`, which Task 2
  creates: what was run, on which machine, file system and build profile, and the figures.
- **Documents** are British English, wrapped at 100 columns (tables excepted), evergreen. The
  SPEC and this plan are not edited after Task 1, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold
  a comment starts with the two SPDX lines in its own comment syntax.

## Global Constraints

- **No dependency is added,** to any crate, and no tool. `zganda-store` may not name
  `zganda-models`.
- **The store holds no `unsafe`** (`#![forbid(unsafe_code)]`) and logs nothing.
- **Only `crates/store/src/db.rs` and `crates/store/src/db/` name `rusqlite`.** Every new
  statement is a variant of `Statement` with constant text; a direction or a keyword test is
  chosen by a `match` that returns a statement, never by formatting SQL. No
  `INSERT OR REPLACE`, no `ON DELETE CASCADE`, no trigger; every table is `STRICT`.
- **Threads, locks, atomics and channels are named only through `crate::sync`,** so the
  `shuttle` build reaches all of them. A sleep is `sync`'s too (Task 3).
- **The writer never waits for a view's work or its consumer,** and no view's work runs on
  the writer's thread. The writer takes the slot's lock, which the views thread holds for a
  merge or while one snapshot begins, and for nothing else. The views thread holds no
  snapshot between two pieces of work, and none while it waits for a sink.
- **`Views::rows` waits for nothing and takes no lock:** `try_send`, then `Waker::nudge`,
  and nothing else. Closing waits for nothing but the register's lock and sends nothing
  through the queue. Opening may wait for room in the queue.
- **Everything a view sends has a hand-written `Debug`** that shows counts and identifiers,
  never an entity's content.
- **Every `match` over `ViewDefinition`, `ListDefinition`, `RecordDefinition`,
  `AggregateDefinition`, `KeywordCondition`, `Direction`, `MessageSortKey`, `MailboxSort` and
  `Kind` is without a wildcard arm.**
- **The order of a message list is total:** `(received_s, received_ns, message)`, all three
  ascending or all three descending. The mailbox list's is
  `(sort_order, name COLLATE zganda_root, id)`.
- **The layout changes in place.** `SCHEMA_NUMBER` stays 1; a file of the layout before this
  stage is refused as `StoreError::OtherLayout` (stage 7's D1). No migration is written.
- **Names fixed here** (SPEC §18):

  | What | Value |
  | --- | --- |
  | Thread | `zganda-store-views` |
  | Counts table | `mailbox_count (mailbox, keyword, messages)`, `WITHOUT ROWID`, key `(mailbox, keyword)`; `keyword = 0` is the mailbox's own row; `CHECK (messages > 0)`: a row that would reach nothing is deleted |
  | Modules | `crates/store/src/views.rs` and `views/{sink,sent,source,thread,kept,compare,edit,place}.rs`; `crates/store/src/row/{count,view}.rs` |
  | Handle | `Views`, from `Store::views()` |
  | Test hook | `Views::settle(seq)`, under the `testing` feature and in the unit-test build |
  | Reference | `crates/testkit/src/view_reference.rs` |
  | Fixture option | `fixture-db … --one-mailbox` |
  | Benchmarks | `crates/bench/benches/views.rs`, `views_instructions/` |
  | Recipe | `just measure-views` |

- **Bounds, each a `pub const` with a doc comment giving its reason (P12):**

  | Constant | Where | First value | Reason to cite |
  | --- | --- | --- | --- |
  | `EAGER_ROWS_MOST` | domain, `view` | 10,000 | the rows a list sent whole may hold; `zganda-models` takes its `EAGER_MOST` from it, so the two cannot differ |
  | `VIEWS_OPEN_MOST` | store | 1,024 | a count for each mailbox on show, not for each of an account's 10,000, and the lists and records of a few windows; each open view costs a read for every commit that names its kind |
  | `VIEW_IDS_MOST` | store | 8,388,608 | the identifiers every open list holds together: 64 MB of identifiers, not of all the views' memory, eight lists of a million rows (SPEC D7); a count and a record hold none, so the number of views bounds no memory |
  | `VIEWS_QUEUE` | store | 64 | each waiting request holds up to `READ_MOST` identifiers; full, an open waits and a request for rows comes back; a close does not use it. Also the most requests the thread does before it brings the views up to date |
  | `VIEW_PLACE_MOST` | store | 256 | above it, placing changed rows one by one costs more than running the query again; Task 13 revises it from the measurement |
  | `VIEW_DIFFS_MOST` | store | 256 | more diffs for one change reach the screen later than a reset; Task 13 sets it from stage 6's recorded replay of a slice of diffs and of a reset, and cites the record |
  | `SINK_RETRY_MS` | store | 1 | how long the views thread sleeps before offering again to a sink with no room |

  Each joins the `const _` block of `bounds.rs` that asserts it is not zero, with
  `VIEW_PLACE_MOST <= PUBLISHED_IDS_MOST`, `EAGER_ROWS_MOST <= ROW_MAX` and
  `EAGER_ROWS_MOST <= VIEW_IDS_MOST`.
- **Lints that shape the code:** no `unwrap`, indexing, `as` or unchecked arithmetic;
  `unused_results` (`let _: T = …;`); `wildcard_enum_match_arm`; `mod_module_files`;
  `missing_docs`; `use_debug` outside tests; `mutex_atomic`; `cfg_not_test`.
- **Errors.** `StoreError` stays the crate's error for calls. A refused opening is an
  `OpenError` and a view's end is a `ViewFault` (Task 4), each a value. A violated invariant
  of our own (a diff the domain's constructor refuses, a poisoned lock) is `expect` with its
  reason (P11).
- **Test layout:** unit tests in `#[cfg(test)] mod tests`; properties in `mod props`, which
  the slow profile reruns at 10,000 cases; `shuttle` tests in the unit-test build; everything
  that needs `zganda-testkit` in `crates/store/tests/integration.rs`, one `#[path]` file per
  area. Trial names outside `mod props` must not contain `props::` or `models::`.
- **Gate:** `just ci` passes on the host at every commit.

## Review Focus

1. **A view of something that does not exist.** A list of a mailbox never assigned, a record
   of `Id::from_raw(u64::MAX)`, a count of a mailbox destroyed before the view opened: each
   opens (empty, `Absent`, 0), stays open, and sends the right diff when the thing arrives.
   No fault, no panic. Pinned in Task 8.
2. **A keyword the store has never seen.** `Has` opens empty and `Lacks` opens with every
   message; when the first message carrying it is committed, the `Has` list gains it and the
   `Lacks` list loses it. The keyword is looked up at every read, never once at opening.
   Pinned in Tasks 8 and 10.
3. **One message, several places.** A message filed in two mailboxes with both lists open; a
   message moved from one mailbox to another in one commit; a received time changed; two
   messages received in the same nanosecond, in both directions; two messages that exchange
   places between the same unchanged neighbours: each list ends equal to the reference, a row
   that stays is `Moved`, never `Removed` and `Inserted`. Pinned in Task 10.
4. **A consumer that stops taking.** A sink with no room while 10,000 commits are made: every
   commit returns, the views thread's memory does not grow with them, no snapshot stays open,
   and when the sink has room again the view takes one change set or a reset and ends equal
   to the reference. Closing that view while its sink still has no room lets every other
   view go on, the store staying open; two such views are closed one after the other while
   the queue is full, and both calls return. `Store::close`, and dropping the store, return while
   the sink still has no room and the queue is full. Pinned in Tasks 5 and 8.
5. **Calls that cross.** Rows asked of a view just closed, of a view never opened, of
   identifiers that are not in the view or were destroyed; a view closed twice; an identifier
   opened again right after its close; an identifier opened while open, or still taken after
   its view ended with a fault: after `close` returns its sink is offered at most the one
   item then on its way, the second opener is refused at once with `AlreadyOpen`, and the
   first view goes on. Pinned in Tasks 5 and 8.

---

### Task 1: Commit this plan

**Files:**

- Create: `docs/superpowers/plans/2026-12-19-stage-08-live-views.md`
- Modify: `docs/superpowers/specs/2026-12-19-stage-08-live-views-design.md` (the status line:
  "approved on 2026-12-19"; with it, the SPEC's revision after review if not yet committed)

- [x] **Step 1:** `mise exec -- just fmt-check`. Commit: `docs: plan the live views of
  stage 8`.

### Task 2: Trial — the counts, kept in the message's statement group

The first trial of SPEC §18: if keeping the counts slows the load by more than a tenth, the
design changes.

**Files:**

- Create: `crates/store/src/row/count.rs`, `docs/superpowers/research/stage-08/trials.md`
- Modify: `crates/store/src/schema.sql`, `crates/store/src/schema.rs` (`TABLES`),
  `crates/store/src/db/statement.rs`, `crates/store/src/row.rs`,
  `crates/store/src/row/message.rs`, `crates/store/src/reader.rs` (the hot-statement test),
  `crates/store/tests/integration/props.rs`, `crates/store/tests/crash/` (the check of a
  recovered file)

**Interfaces:**

- Produces:

  ```sql
  -- How many messages each mailbox holds (keyword 0) and how many of them carry each keyword.
  CREATE TABLE mailbox_count (
      mailbox INTEGER NOT NULL CHECK (mailbox > 0),
      keyword INTEGER NOT NULL CHECK (keyword >= 0),
      messages INTEGER NOT NULL CHECK (messages > 0),
      PRIMARY KEY (mailbox, keyword)
  ) STRICT, WITHOUT ROWID;
  ```

  No foreign key: 0 names no keyword, and a mailbox's rows are gone before it can be
  destroyed. The table's comment says so. `TABLES` gains `("mailbox_count", ServerHeld)`.

  Statements: `RaiseMailboxCount(?1 mailbox)`, `LowerMailboxCount`, `DeleteMailboxCount`,
  `RaiseKeywordCount(?1 mailbox, ?2 keyword name)`, `LowerKeywordCount`,
  `DeleteKeywordCount`, `ReadMailboxCount(?1 mailbox)`,
  `ReadKeywordCount(?1 mailbox, ?2 keyword name)`. A raise is an upsert that adds one, as
  `WriteCursor` is; a lower is `UPDATE … SET messages = messages - 1 WHERE … AND messages > 1`
  and, when it changed no row, a delete `WHERE … AND messages = 1`; when that changes no row
  either the file's counts are damaged: `StoreError::Database { class: Corrupt, code: 0 }`.
  The keyword statements find the keyword's number by a sub-select on its name, as
  `InsertMessageKeyword` does.

  ```rust
  // crates/store/src/row/count.rs
  /// The mailboxes a message is filed in and the keywords it carries.
  pub(crate) struct Filing { pub(crate) mailboxes: BTreeSet<i64>, pub(crate) keywords: BTreeSet<String> }
  /// Moves the counts from what a message was to what it is; either may be empty.
  pub(crate) fn keep(db: &Db, before: &Filing, after: &Filing) -> Result<(), StoreError>;
  /// The count `count` asks for: one row, or one row less another for `Lacks`.
  pub(crate) fn read(db: &Db, count: &AggregateDefinition) -> Result<Count, StoreError>;
  ```

  The pairs of a filing are every `(mailbox, keyword)` and every `(mailbox, 0)`. `keep` lowers
  each pair of `before` not in `after` and raises each pair of `after` not in `before`, so an
  unchanged message runs no count statement. `message::write` calls it with the sets it
  already reads (after `InsertKeyword` has run for the new keywords); `message::delete` reads
  the two sets (`MessageMailboxes`, `MessageKeywords`) and calls it with an empty `after`.

- [ ] **Step 1: Write the failing tests.**
  - `schema.rs`: `every_table_has_a_kind` now fails until `TABLES` is extended.
  - `row/count.rs`, unit: `a_new_message_raises_each_pair`; `an_unchanged_message_runs_no_
    count_statement` (the statements' counters stay still);
    `a_lost_keyword_lowers_its_pair_and_no_other`; `a_move_lowers_one_mailbox_and_raises_
    another`; `the_last_message_out_deletes_the_rows`; `a_delete_lowers_every_pair`;
    `lacks_is_the_mailbox_less_the_pair`; `an_unseen_keyword_counts_nothing`;
    `a_missing_row_when_lowering_is_corrupt`; `one_keyword_gained_in_three_mailboxes_raises_
    three_pairs_and_no_mailbox_row` (the statements' counters: three raises, nothing else);
    `a_message_in_eight_mailboxes_with_eight_keywords_stands_in_seventy_two_counts`.
  - `tests/integration/props.rs`, in `mod props`, `the_counts_are_real`: after every step of
    a `script(…)`, read through a reader: every row of `mailbox_count` equals
    `count(*)` over `message_mailbox` (keyword 0) or over its join with `message_keyword`,
    every pair those tables give has its row, and no row is below 1. The two real counts are
    `#[cfg(feature = "testing")]` statements or `Db::test_integers` calls behind a
    `testing`-only function of the store, `counts_check(&Reader) -> Vec<(i64, i64, i64, i64)>`
    (mailbox, keyword, kept, real), exported for the testkit.
  - `reader.rs`: the six write statements and the two reads join
    `hot_statements_search_and_never_scan`.
  - `tests/crash/`: what the crash test checks of every file it recovers gains
    `counts_check`: no row differs from its real count (SPEC §5.8).
- [ ] **Step 2:** Run them: FAIL (no table, no statement).
- [ ] **Step 3:** Implement. `mise exec -- just lint` (with `sqlfluff`), `just test`: PASS.
  The crash test needs no list of the new statements: each is a step it copies after.
- [ ] **Step 4: Plant.** In `keep`, skip the lowering of a keyword pair:
  `the_counts_are_real` fails. Revert; log in `docs/TESTING.md`.
- [ ] **Step 5: Measure the load.** `git worktree add target/stage-08/base bc2ce1b`; on the
  host, on mains power, nothing else running, alternate three loads each of
  `just fixture-db 1000000 <new dir> --json` in the worktree and in the branch (each into a
  new directory under `target/stage-08/`, removed after). Write both sets of figures and the
  ratio of the medians into `trials.md`. **If the ratio is above 1.10, stop** and report to
  the developer with the split between `assign` and `commit`. Remove the worktree.
- [ ] **Step 6:** Commit: `store: keep each mailbox's message counts as messages are
  written`.

### Task 3: The publication slot: a snapshot begun under its lock, and a waker that takes no lock

SPEC §5.4 and D6. The slot cannot split a merged change set, so the subscriber begins its
snapshot while nothing can be published, and one attempt always gives a snapshot equal to
what was taken.

**Files:**

- Modify: `crates/store/src/publish.rs`, `crates/store/src/sync.rs`,
  `crates/store/src/sync_shuttle.rs`

**Interfaces:**

- Consumes: `Slot`, `State { taken, newest, value, closed }`, `Subscription`.
- Produces:

  ```rust
  /// What the subscriber takes for one snapshot: the commits after the last it took, up to
  /// the one the snapshot sees.
  pub(crate) enum Changed { Nothing, Changes(Box<ChangeSet>), Everything }
  /// Why a wait on the slot ended.
  pub(crate) enum Woken { Published, Nudged, Closed }
  /// Wakes the subscriber's thread. It takes no lock, so a caller that must not wait may use it.
  #[derive(Clone)]
  pub(crate) struct Waker { /* an `Arc<AtomicBool>` and the subscriber's `Thread` */ }
  impl Waker {
      /// Raises the flag, then unparks the thread.
      pub(crate) fn nudge(&self);
  }
  impl Subscription {
      /// Names the calling thread as the one that waits, and gives its waker. Called once, by
      /// the subscriber's thread, before its first wait.
      pub(crate) fn attend(&self) -> Waker;
      /// Parks until a commit is published that was not taken, the waker was nudged, or the
      /// writer has ended. Lowers the flag. Takes nothing.
      pub(crate) fn wait_any(&self) -> Woken;
      /// Calls `begin` while nothing can be published, and takes exactly the commits up to
      /// the one `begin` saw.
      /// Errors: `begin`'s own, with nothing taken; `StoreError::Closed` when the writer ended
      /// before it published the commit `begin` saw.
      pub(crate) fn take_at<F>(
          &self,
          begin: impl FnOnce() -> Result<(F, Seq), StoreError>,
      ) -> Result<(F, Changed), StoreError>;
      /// Takes and drops what the slot holds, so that nothing published so far wakes a wait.
      pub(crate) fn discard(&self);
  }
  // sync.rs:          pub fn pause(time: core::time::Duration) { std::thread::sleep(time) }
  // sync_shuttle.rs:  pub fn pause(_time: core::time::Duration) { shuttle::thread::yield_now() }
  ```

  `State` gains `hold: Option<Seq>`, `apart: Option<Published>` and the waiter's `Thread`.

  **`take_at`.** Lock; call `begin`, which gives a snapshot and the commit `S` it sees. The
  writer commits, then publishes, one commit at a time, so `S` is `newest` or the commit
  after it; anything else is a bug and stops the program (P11).
  - `S == newest`: take `value`.
  - `S` is the next commit: set `hold = S`; unlock, park, lock, until `newest >= S` or the
    slot is closed; then take `value`, which now ends at `S`.

  Either way `taken = S`, `value = apart.take()`, `hold = None`. A `Reset` taken is
  `Everything`; no value is `Nothing`.

  **`publish`.** With `hold` set and `seq` after it, the change set merges into `apart`, as
  it would into `value`, bounded the same way; otherwise into `value`. It wakes the
  subscriber for every commit, an empty one too: today it returns before `notify_all`. It
  wakes by unparking the waiter, after the lock is released, and by `notify_all` for as long
  as `Subscription::wait` exists (Task 8 removes it and the condition variable).

  **`wait_any`** reads in this order, and the order is the point: swap the flag down, and
  return `Nudged` when it was up; lock and return `Published` when `newest > taken`, `Closed`
  when closed; unlock; park; again. A flag raised or a commit published after the checks
  unparks a thread that has not parked yet, and `park` then returns at once, so no wake is
  lost. Read `park` and `unpark` in the pinned `std` and in `shuttle` 0.9.11 before writing
  (rule 8); if `shuttle` does not model the token that makes this true, stop (SPEC §11).

  `Published`, `take` and `wait` keep their meaning until Task 8.

- [ ] **Step 1: Write the failing tests** in `publish.rs`:
  - `an_empty_commit_wakes_the_subscriber`;
  - `take_at_takes_what_is_held_when_the_snapshot_sees_the_newest`;
  - `take_at_waits_for_the_one_commit_not_yet_published`: `begin` gives the commit after
    `newest`; another thread publishes it; the changes taken hold it;
  - `what_is_published_after_the_awaited_commit_is_kept_apart`: the other thread publishes
    `S` and `S + 1`; under every schedule the first `take_at` gives the changes of `S` alone
    and the second, begun at `S + 1`, gives the rest;
  - `a_commit_that_changed_nothing_is_awaited_too` (`S` is an empty commit);
  - `a_snapshot_two_past_the_slot_is_a_bug` (`should_panic`);
  - `take_at_is_closed_when_the_writer_ended_first`;
  - `a_failed_begin_takes_nothing`;
  - `a_nudge_ends_a_wait_and_is_lowered`: `wait_any` gives `Nudged` once, then waits;
  - `a_nudge_before_the_wait_is_not_lost`;
  - `a_nudge_returns_while_the_slots_lock_is_held` (the test holds the lock and nudges);
  - `discard_leaves_nothing_to_wake_for`;
  - `no_wake_is_lost`, under `shuttle::check_random`: one thread publishes five commits; one
    sends five values into a channel, a nudge after each; the subscriber loops over
    `wait_any`, and after each wake empties the channel and takes what the slot holds. It
    ends when it has read five values and taken up to the fifth commit. A flag and a park
    token both coalesce, as publications do, so the test counts the work done and never the
    wakes;
  - the existing six tests pass unchanged.
- [ ] **Step 2:** FAIL. Implement. PASS.
- [ ] **Step 3: Plant.** In `wait_any`, read the flag after parking and not before:
  `no_wake_is_lost` reports a thread that waits for ever with work left. Revert; log in
  `docs/TESTING.md`.
- [ ] **Step 4:** `just test`. Commit: `store: let the subscriber begin a snapshot at exactly
  what it takes`.

### Task 4: What a view sends, the sink's port, the faults and the bounds

**Files:**

- Create: `crates/store/src/views.rs`, `crates/store/src/views/sink.rs`,
  `crates/store/src/views/sent.rs`
- Modify: `crates/store/src/lib.rs`, `crates/store/src/bounds.rs`,
  `crates/domain/src/view.rs`, `crates/models/src/eager.rs`

**Interfaces:**

- Produces (all re-exported from the store's root):

  ```rust
  // domain: view.rs
  pub const EAGER_ROWS_MOST: usize = 10_000;
  // models: eager.rs
  pub const EAGER_MOST: usize = zganda_domain::view::EAGER_ROWS_MOST;

  // sink.rs
  /// Where a view sends. Called on the views thread; it must not wait. A sink whose consumer
  /// is gone takes what it is offered and drops it: the view ends when its owner closes it.
  pub trait Sink<T>: Send {
      /// Takes `item`, or gives it back for want of room.
      fn offer(&mut self, item: T) -> Result<(), T>;
      /// Told once, last, that the view ended with `fault`. Nothing follows.
      fn ended(&mut self, fault: ViewFault);
  }

  // sent.rs
  /// A row: the entity, or the fault of the one row that could not be read.
  pub type Fetched<K> = Result<K, RowFault>;
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct RowFault { pub kind: Kind, pub id: u64 }
  /// What a lazy list sends, in one ordered stream.
  pub enum ListSent<K> { Diff(ListDiff<K>), Rows(Vec<(Id<K>, Fetched<K>)>) }
  /// What an eager list sends: a diff with the row of every identifier it inserts, changes or
  /// resets to.
  pub struct EagerSent<K> { pub diff: ListDiff<K>, pub rows: Vec<(Id<K>, Fetched<K>)> }
  /// What a record sends: the diff, and the entity when it is present.
  pub struct RecordSent<K> { pub diff: RecordDiff, pub entity: Option<Fetched<K>> }
  // A count sends `AggregateDiff`.
  /// Why the views thread ended a view.
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum ViewFault {
      /// The view would hold more rows than its kind may.
      TooManyRows { most: usize },
      /// The open lists together would hold more identifiers than they may.
      TooManyHeld { most: usize },
      Database { class: DatabaseClass, code: i32 },
      /// A failure that is not the database's, such as a damaged key where a number is read.
      Store,
  }
  /// Why a view was not opened.
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum OpenError { AlreadyOpen, TooManyViews, Closed }
  ```

  `Debug` of `ListSent`, `EagerSent` and `RecordSent` is written by hand: a diff as itself,
  rows as their number, an entity as `Present` or `Absent`. `OpenError` follows
  `docs/Error_Handling.md` as `StoreError` does.

- [ ] **Step 1: Write the failing tests:** `debug_of_what_a_view_sends_shows_no_content` (a
  message with a known subject in `Rows`, `EagerSent` and `RecordSent`; the formatted text
  holds the count and not the subject); `the_models_eager_bound_is_the_domains` in
  `models/src/eager.rs`; a `const _` assertion per new bound.
- [ ] **Step 2:** Implement. PASS. `just test`.
- [ ] **Step 3:** Commit: `store: define what a view sends and the port it sends to`.

### Task 5: Trial — the views loop: the aligned snapshot, waiting for a consumer, and closing

No SQL in this task: the loop is generic over what it reads, as the writer's is over `Apply`.
The second trial of SPEC §18: the loop's orders are shown under `shuttle` before anything is
built on them.

**Files:**

- Create: `crates/store/src/views/source.rs`, `crates/store/src/views/thread.rs`,
  `crates/store/src/views/kept.rs`
- Modify: `crates/store/src/views.rs`, `docs/superpowers/research/stage-08/trials.md`

**Interfaces:**

- Consumes: Task 3's `Subscription` methods, `Waker` and `pause`; Task 4's types.
- Produces:

  ```rust
  // source.rs
  pub(crate) trait Source {
      type Frame<'a>: Frame where Self: 'a;
      /// Begins a snapshot.
      fn begin(&mut self) -> Result<Self::Frame<'_>, StoreError>;
  }
  pub(crate) trait Frame {
      fn seq(&self) -> Seq;
      fn get<K: Stored>(&self, id: Id<K>) -> Result<Option<K>, StoreError>;
      fn get_many<K: Stored>(&self, ids: &IdList<K>) -> Result<Vec<(Id<K>, Fetched<K>)>, StoreError>;
      fn count(&self, count: &AggregateDefinition) -> Result<Count, StoreError>;
      // Task 6 adds the list methods.
  }

  // thread.rs
  pub(crate) enum Opening {
      Messages(ListView<Message>, Box<dyn Sink<ListSent<Message>>>),
      Mailboxes(ListView<Mailbox>, Box<dyn Sink<EagerSent<Mailbox>>>),
      Mailbox(Id<Mailbox>, Box<dyn Sink<RecordSent<Mailbox>>>),
      Message(Id<Message>, Box<dyn Sink<RecordSent<Message>>>),
      Count(AggregateDefinition, Box<dyn Sink<AggregateDiff>>),
  }
  /// Set by the view's owner when it closes the view; read before every offer.
  pub(crate) type Mark = Arc<atomic::AtomicBool>;
  pub(crate) enum Request {
      Open(Id<ViewDefinition>, Opening, Mark),
      Rows(Id<ViewDefinition>, IdList<Message>),
      /// Answers once every view has been brought up to the commit `Seq` or a later one and
      /// everything made has been taken.
      #[cfg(any(test, feature = "testing"))]
      Settle(Seq, mpsc::SyncSender<()>),
      /// Holds the thread until the sender is dropped, so that commits coalesce in the slot.
      #[cfg(any(test, feature = "testing"))]
      Stall(mpsc::Receiver<()>),
  }
  pub(crate) struct Tuning {
      pub(crate) place_most: usize,
      pub(crate) diffs_most: usize,
      pub(crate) ids_most: usize,
  }
  /// Runs until `stopping` is set, every sender is gone or the writer has ended. Sends its
  /// waker through `ready` before its first wait.
  pub(crate) fn run<S: Source>(
      source: S,
      requests: mpsc::Receiver<Request>,
      subscription: Subscription,
      ready: mpsc::SyncSender<Waker>,
      stopping: &atomic::AtomicBool,
      tuning: Tuning,
  );

  // kept.rs
  /// What a change to one kind of entity asks of a view.
  pub(crate) enum Upkeep { Nothing, AskChanged, RunAgain }
  /// The one place that decides how a definition is kept current.
  pub(crate) const fn upkeep(definition: &ViewDefinition, kind: Kind) -> Upkeep;
  ```

  `upkeep` is SPEC §5.5's table: a message list, `AskChanged` for `Kind::Message` and
  `Nothing` for each other kind; the mailbox list, `RunAgain` for `Kind::Mailbox`; a record,
  `RunAgain` for its own kind; a count, `RunAgain` for `Kind::Message`; every other pair
  `Nothing`. A record reads again only when the change set names its own identifier.

  **One turn of the loop:**

  1. `wait_any`.
  2. Drop every view whose mark is set, with what was kept for it.
  3. Do requests with `try_recv`, at most `VIEWS_QUEUE` of them, and stop at the first that
     leaves an item kept. When the turn stopped before the queue was empty, the thread
     nudges its own waker, so that the next wait returns at once.
  4. With nothing kept and a view open, bring the views up to date (below). With no view
     open, `discard`: nothing is begun and nothing read.
  5. Hand over what was kept (below).

  **Nothing is begun while something is kept.** No request is done and no publication taken
  from the moment an item is kept until every kept item is taken or its view dropped. So a
  row cannot be answered before the reset kept for its view, and a view keeps at most the
  items of one piece of work.

  The thread keeps `applied`, the commit its views are true at. It keeps no changes between
  turns: what it takes it applies in the same snapshot.

  **Bringing the views up to date.** `take_at(|| source.begin(), …)` gives a frame at `S`
  and the changes of every commit after `applied` up to `S`. Inside the frame, each view
  that the changes concern reads and makes what it will send. Each item is offered at once,
  without waiting; from the first one a sink gives back, that view's items are kept beside
  the view, in order. The frame is dropped. `applied = S`. No frame is open past this point.

  **Handing over what was kept.** While a view has kept items: for each such view, look at
  its mark (set: drop the view and what it kept), then offer its items in order until one
  comes back. After a round that left something kept: look at `stopping` (set: return from
  `run`), `pause` `SINK_RETRY_MS`, go round again. During this the thread takes no
  publication and no request.

  **The mark** is looked at before every offer, kept or not, and at every wake. A marked
  view is dropped and sent nothing more. There is no close request: `Views::close` sets the
  mark and nudges (Task 8). The mark is the view's identity: `Open` of an identifier the
  thread still holds a view of drops that view first, its mark being set, or the register
  would have refused the opening; a view held unmarked under that identifier is a bug and
  stops the program (P11).

  **Opening** brings the open views up to date first, then reads the new view's first state
  in the same frame. **A request for rows** begins a frame of its own, reads, drops the
  frame, then offers and keeps as above. `Rows` of an unknown view does nothing.

  **A view in this task** is a record or a count: its first send is `RecordDiff::Reset` with
  the entity, or `AggregateDiff::Reset`; on a change it reads again and sends
  `RecordDiff::Changed` with the entity, `RecordDiff::Reset` when presence changed, or
  `AggregateDiff::Reset` when the number differs. After `Everything` a record that was
  absent and still is sends nothing. `Opening::Messages` and `Opening::Mailboxes` end with
  `ViewFault::Store` until Task 8, which removes that arm.

  **Faults.** A read that fails with `Unreadable` for one row is that row's `RowFault`; any
  other failure ends the view: `ended(fault)` once, the view and what it kept dropped.

- [ ] **Step 1: Write the failing `shuttle` tests** in `thread.rs` (`shuttle::check_random`,
  1,000 schedules in the fast group; the slow profile's count is set as the writer's is),
  with a fake `Source` over an `Arc<Mutex<Model>>` that a fake `Apply` writes under the real
  `writer::run` and `Slot`. The model holds a commit number, one number per count, presence
  per record, and the change set of every commit; a frame is a clone of the model, and the
  source counts the frames open.
  - `every_view_ends_at_the_model`: the writer commits 20 batches, some empty, while one
    thread opens and closes views and `Settle`s at the last commit: each sink's state, built
    with `apply_record` and `apply_aggregate`, equals the model;
  - `a_view_is_read_at_exactly_the_commit_taken_up_to`: a test-only probe is given, at every
    bringing up to date, `applied`, the frame's number and the changes taken; it asserts the
    changes are the model's commits after `applied` up to the frame's number, combined, or
    `Everything`;
  - `commits_without_a_pause_do_not_keep_a_view_behind`: 200 commits made as fast as the
    writer runs while a view is open and settled every tenth: every `Settle` returns, and
    the frames begun for the views equal the times they were brought up to date;
  - `a_commit_that_changes_nothing_leaves_no_view_waiting`: commits changes, empty, changes;
    `Settle` of the last returns;
  - `a_full_sink_never_holds_the_writer`: a sink that never has room; 100 commits all reply;
    then `stopping` is set and `run` returns;
  - `a_close_ends_a_wait_on_a_sink_with_no_room`: a sink that never has room, and a second
    view; the first view's mark is set and the thread nudged; the second view then ends at
    the model, and the first sink is offered nothing more;
  - `two_full_sinks_are_closed_in_turn_with_the_queue_full`: two views whose sinks never
    have room, each with an item kept; the queue is filled with `Rows`; one thread sets the
    first mark and nudges, then the second; a third view, opened after, ends at the model;
  - `nothing_is_begun_while_an_item_is_kept`: a sink refuses its view's first reset three
    times while `Rows` of that view and commits wait; the source begins no frame between
    the first refusal and the taking, and the sink receives the reset before any row;
  - `a_view_opened_again_under_its_identifier_is_the_new_one`: a view with a kept item is
    marked, and `Open` of the same identifier with a new mark follows at once; the old sink
    is offered nothing more and the new one ends at the model;
  - `stopping_returns_with_the_queue_full_and_a_sink_full`;
  - `no_frame_is_open_while_the_thread_waits_for_a_sink`: a sink that refuses its first
    three offers asserts, at each refusal after the first, that the source has no frame open;
  - `what_is_kept_for_a_view_is_one_change`: while a sink refuses and 100 commits are made,
    a probe sees no view keep more than one change's items;
  - `requests_and_commits_are_both_served`: one thread asks for rows without pause while the
    writer commits without pause; a `Settle` of the last commit returns and every request
    made before it was answered;
  - `more_requests_than_one_turn_does_are_all_read`: two threads fill the queue again while
    the thread works; the last request's `Settle` returns;
  - `nothing_is_offered_after_the_mark_is_seen`;
  - `with_no_view_open_nothing_is_begun`: across 20 commits the source begins no frame, and
    the loop's turns are no more than the commits and requests it was woken for;
  - `a_record_absent_before_and_after_everything_sends_nothing`;
  - `a_failing_read_ends_the_view_once`: the fake fails a count's read: `ended` is called
    once, nothing is offered after, the other views go on.
- [ ] **Step 2:** FAIL. Implement. PASS under every schedule; a deadlock or a failed schedule
  that reshaping the wait does not cure is a stop (SPEC §11).
- [ ] **Step 3: Plants,** each reverted and logged in `docs/TESTING.md`:
  - `begin` called before `take_at`, and its frame used: `a_view_is_read_at_exactly_the_
    commit_taken_up_to` fails;
  - in `publish`, a commit after the hold merged into `value`: the same test fails;
  - `publish` not waking for an empty commit: `a_commit_that_changes_nothing_leaves_no_view_
    waiting` deadlocks, which `shuttle` reports;
  - the mark not looked at before an offer: `a_close_ends_a_wait_on_a_sink_with_no_room`
    deadlocks;
  - the next request done though an item was kept: `nothing_is_begun_while_an_item_is_kept`
    fails;
  - the frame dropped after the kept items are handed over, not before: `no_frame_is_open_
    while_the_thread_waits_for_a_sink` fails.
- [ ] **Step 4:** Write the trial's result in `trials.md`. `just test`. Commit: `store: run
  the views thread over snapshots aligned with what it has taken`.

### Task 6: Trial — the statements a list needs, and placing a row by SQLite's comparison

The third trial of SPEC §18: placing a row must be a search.

**Files:**

- Create: `crates/store/src/row/view.rs`, `crates/bench/benches/views.rs`
- Modify: `crates/store/src/db/statement.rs`, `crates/store/src/row.rs`,
  `crates/store/src/views/source.rs`, `crates/store/src/reader.rs`,
  `crates/bench/Cargo.toml`, `docs/superpowers/research/stage-08/trials.md`

**Interfaces:**

- Produces, statements (each direction its own, chosen by `match`):
  - `KeywordId(?1 name)`: the keyword's number, none when never seen. The row functions use
    0 for none, which no row of `message_keyword` holds.
  - `ListMessagesAscending`, `ListMessagesDescending` `(?1 mailbox)`;
    `ListMessagesHavingAscending`, `…HavingDescending`, `ListMessagesLackingAscending`,
    `…LackingDescending` `(?1 mailbox, ?2 keyword number)`: the identifiers of the view, by
    `message_mailbox`'s key, the test an `EXISTS` or `NOT EXISTS` on `message_keyword`.
  - `MatchingMessages…`, the same six shapes with `?N` a JSON array of candidates joined by
    `json_each`, as `ReadMessages` takes its identifiers: the candidates that are in the view
    now, in its order.
  - `MessagePrecedesAscending`, `MessagePrecedesDescending` `(?1 mailbox, ?2 a, ?3 b)`: one
    row holding whether `a` comes before `b`, by a row-value comparison of
    `(received_s, received_ns, message)` read from `message_mailbox`; no row when either is
    not filed in the mailbox.
  - `ListMailboxes(?1 account)`: by `mailbox_by_display`, then `id`.

  ```rust
  // row/view.rs, each on a snapshot's connection
  pub(crate) fn messages(db: &Db, view: &ListView<Message>, most: usize) -> Result<Vec<Id<Message>>, StoreError>;
  pub(crate) fn matching(db: &Db, view: &ListView<Message>, candidates: &[Id<Message>]) -> Result<Vec<Id<Message>>, StoreError>;
  pub(crate) fn precedes(db: &Db, view: &ListView<Message>, a: Id<Message>, b: Id<Message>) -> Result<Option<bool>, StoreError>;
  pub(crate) fn mailboxes(db: &Db, view: &ListView<Mailbox>, most: usize) -> Result<Vec<Id<Mailbox>>, StoreError>;
  // source.rs: `Frame` gains the same four as methods, and `Snapshot` implements `Frame`,
  // with `count` from Task 2's `count::read`; `Reader` implements `Source`.
  ```

  A listing stops with `ViewFault::TooManyRows` when it passes `ROW_MAX` (messages) or
  `EAGER_ROWS_MOST` (mailboxes): the functions return `StoreError` for the database and the
  caller in Task 8 checks the length: each returns at most `most` rows and one more, so a
  hostile length is never read whole.

- [ ] **Step 1: Write the failing tests.**
  - `row/view.rs`, unit: `a_list_is_in_key_order_both_ways` (ties in the same nanosecond
    ordered by identifier, the descending list the exact reverse of the ascending);
    `having_and_lacking_split_the_mailbox`; `an_unseen_keyword_has_nobody_and_lacks_nobody`;
    `matching_gives_only_candidates_in_the_view_in_its_order`;
    `mailboxes_are_in_display_order_then_identifier`;
    `a_listing_reads_one_past_its_bound_and_no_more`.
  - Property, `mod props`, `listing_and_comparing_agree`: for a generated mailbox of
    messages and each direction, `precedes(x_i, x_j)` is `Some(i < j)` for every pair of the
    listed sequence. This is the test that holds the two statements to one order (SPEC §5.6).
  - `reader.rs`: `KeywordId`, the two `MessagePrecedes…`, the two count reads and `ReadMailbox`,
    `ReadMessage` (already there) are held to a search by `assert_no_scan`. The six
    `MatchingMessages…` are held by a second helper, `assert_searches_then_sorts_candidates`:
    no full-scan step and no automatic index; the one sort is of the candidates, which
    `VIEW_PLACE_MOST` bounds. The seven listing statements are held by a third,
    `assert_scans_its_index_without_sorting`: `sorts` 0 and `automatic_index_rows` 0, and the
    plan text (`EXPLAIN QUERY PLAN`, through a `testing`-free `#[cfg(test)]` method of `Db`)
    names `message_mailbox`'s key or `mailbox_by_display`. All with and without `ANALYZE`.
- [ ] **Step 2:** FAIL. Implement. PASS. `just lint`.
- [ ] **Step 3: Plant.** In the test's database, drop `message_mailbox_by_message`: a
  `MatchingMessages…` assertion fails. Revert; log in `docs/TESTING.md`.
- [ ] **Step 4: Time it.** `benches/views.rs` (criterion, `[[bench]] name = "views"`,
  `harness = false`), group `place`, over the database `ZGANDA_FIXTURE_DB` names (a printed
  line and no measurement when unset): beginning one snapshot (`BeginRead` and the read of
  the commit's number; its end is outside the timed part, as it is outside the lock), which
  is how long `take_at` holds the slot's lock (**more than 1 ms at the median is a stop:**
  SPEC D6). It is timed four ways, each recorded with its median and its slowest sample:
  the file just opened; warm; warm while a second thread commits small batches through the
  writer, checkpoints among them; and, the other side of the same run, each of those
  commits' time beside the same commits made with no snapshot being begun. Only the median
  of the hold is a line; a slowest sample over 16 ms is reported to the developer. Then
  `precedes` for one pair; twenty `precedes` in a row (one binary search at a million);
  `matching` of 1, 64 and 256 candidates; `messages` of the largest mailbox, both directions, plain
  and lacking `$seen`. Run it on the host over
  `target/stage-08/million` (499,295 messages in its largest mailbox; build it again with
  `just fixture-db 1000000 target/stage-08/million` since the layout changed). Write the
  figures in `trials.md`. **If twenty `precedes` take more than 200 µs,** build the other
  way SPEC §18 names in the same group (the next row of the view after a key, by the
  listing's own index) and compare. That way is measured with a keyword few messages carry
  as well, by the reader's `vm_steps` and not by its plan alone: a plan that says `SEARCH`
  can still walk the rows that fail the test. It is not chosen if its steps grow with the
  mailbox. **If neither way is a search, stop.**
- [ ] **Step 5:** `just test`. Commit: `store: list a view's rows and compare two of them in
  SQLite's own order`.

### Task 7: Trial — comparing two sequences, and sending the difference in runs

Pure code: no SQL, no thread. The fourth trial of SPEC §18.

**Files:**

- Create: `crates/store/src/views/compare.rs`, `crates/store/src/views/edit.rs`
- Modify: `crates/store/src/views.rs`, `crates/bench/benches/views.rs`,
  `docs/superpowers/research/stage-08/trials.md`

**Interfaces:**

- Produces:

  ```rust
  // edit.rs
  /// How one sequence becomes another, in positions. Rows not named keep their order.
  pub(crate) struct Edit<K> {
      /// Positions in the old sequence of the rows that leave, ascending.
      pub(crate) removed: Vec<usize>,
      /// Rows that stay and change place: position in the old sequence, position in the new.
      pub(crate) moved: Vec<(usize, usize)>,
      /// Rows that enter: position in the new sequence and identifier, ascending.
      pub(crate) inserted: Vec<(usize, Id<K>)>,
      /// Positions in the new sequence of the staying rows whose entity changed, ascending.
      pub(crate) changed: Vec<usize>,
  }
  /// What is sent for one change.
  pub(crate) enum Script<K> { Diffs(Vec<ListDiff<K>>), Reset(Reset<K>) }
  /// The diffs of `edit`, or a reset to `new` when they would be more than `diffs_most`.
  pub(crate) fn script<K>(edit: Edit<K>, new: &[Id<K>], diffs_most: usize) -> Script<K>;

  // compare.rs
  /// Which staying rows are marked changed.
  pub(crate) enum Stale<'a, K> { Named(&'a BTreeSet<Id<K>>), Every }
  /// The edit from `old` to `new`, each of unique identifiers.
  pub(crate) fn compare<K>(old: &[Id<K>], new: &[Id<K>], stale: Stale<'_, K>) -> Edit<K>;
  ```

  `compare`: a map from identifier to old position; an old row absent from `new` is removed;
  a new row absent from the map is inserted; the others, read in the new order as old
  positions, keep their place where they lie on a longest increasing subsequence (patience
  sorting, `O(n log n)`; a subsequence, not a contiguous run) and are `moved` otherwise. The
  function that finds the subsequence is its own, `pub(crate)`, since Task 10 uses it:

  ```rust
  /// The places in `numbers`, all different, of one longest increasing subsequence.
  pub(crate) fn longest_increasing(numbers: &[usize]) -> Vec<usize>;
  ```

  Time is linear but for the subsequence; memory is linear.

  `script` emits, in this order, so that each diff's positions are true when it is applied:
  removals from the highest run to the lowest; moves, each position reckoned against the
  moves already made; insertions from the lowest run up, in new positions; then `Changed`
  runs in new positions. Adjacent positions join into one run, and so do moves: moved rows
  that are neighbours, in the same order, both in the old sequence and in the new are one
  `Moved` of that many rows. The script need not be the shortest. It counts the diffs in one
  pass before building them and gives `Reset` past `diffs_most`, so reckoning the positions
  costs at most `diffs_most` squared whatever the lengths; copying the identifiers into the
  diffs is linear in what is inserted, which one `Inserted` or a reset can make the whole
  list. Read
  `crates/domain/src/diff/apply.rs` for what `Moved`'s `to` means before writing a move.

- [ ] **Step 1: Write the failing tests.**
  - `edit.rs`, unit: one test for each shape with literal sequences (a run removed, a run
    inserted at the head, the middle and the tail, one row moved up, one moved down, two
    moves that cross, a changed run, all four at once), each applying the script with
    `zganda_domain::diff::apply` and comparing with `new`;
    `a_block_of_a_thousand_neighbours_that_moves_is_one_diff` (and not a reset, with
    `diffs_most` 256); `more_diffs_than_the_bound_is_one_reset`;
    `an_empty_edit_sends_nothing`.
  - `compare.rs`, unit: `longest_increasing` on literal lists, `1 3 2 4 5` among them (four
    places, not the run of three).
  - `compare.rs`, `mod props`, over two generated sequences of unique identifiers that share
    some (shuffle, drop and add over `zganda_testkit`'s unique lists):
    `the_script_gives_the_new_sequence`; `a_row_in_both_is_never_removed_or_inserted` (no
    identifier of the intersection appears in an `Inserted`, and removed runs cover only rows
    absent from `new`); `the_diffs_are_within_the_bound_or_one_reset`;
    `stale_rows_are_changed_and_no_others`; `equal_sequences_send_only_changes`.
- [ ] **Step 2:** FAIL. Implement. PASS.
- [ ] **Step 3: Plant.** In `compare`, leave a moved row where it was (drop it from
  `moved`): `the_script_gives_the_new_sequence` fails. Revert; log.
- [ ] **Step 4: Time it.** `benches/views.rs`, group `compare`, at a million identifiers
  (the function is `pub` under `#[doc(hidden)]`, as the store's modules are): equal
  sequences; one row inserted; a list of 500,000 doubled; 1,000 scattered insertions; a
  reversal; a rotation by one; a block of 1,000 neighbours moved; 255, 256 and 257 scattered
  single moves, on each side of the reset. Each is timed through `compare` and `script`
  together, the diffs built. Record the time in `trials.md`, and the memory: a peak resident
  size is the whole process's and never falls, so each case is run again in a process of its
  own (the benchmark's filter names one case) and its peak read at the end, beside a process
  that only builds the two sequences. Nothing is enforced; a case over a
  second is reported to the developer.
- [ ] **Step 5:** `just test`. Commit: `store: compare two sequences of identifiers and send
  what differs in runs`.

### Task 8: `Store::views`, the thread's life, and every view by running its query again

After this task every view the domain defines opens and is correct; a message list is kept
by running its query again on every change, which Task 10 replaces with the placing.

**Files:**

- Modify: `crates/store/src/store.rs`, `crates/store/src/views.rs`,
  `crates/store/src/views/thread.rs`, `crates/store/src/views/kept.rs`,
  `crates/store/src/publish.rs` (visibility; `wait` and the condition variable removed),
  `crates/store/src/lib.rs`, `crates/store/src/error.rs`, `crates/store/Cargo.toml`
- Create: `crates/store/tests/integration/views.rs`
- Modify: `crates/store/tests/integration.rs`, `crates/store/tests/integration/support.rs`,
  and every user of `Store::subscribe` outside the crate (the testkit, the benchmarks, the
  integration tests: `grep -rn 'subscribe()' crates`)

**Interfaces:**

- Consumes: Tasks 3 to 7.
- Produces:

  ```rust
  impl Store {
      /// The handle on the store's views. The first call starts the views thread, which
      /// takes one of the store's readers.
      /// Errors: `StoreError::NoReader` when every reader is taken; a database error; `Closed`.
      pub fn views(&self) -> Result<Views, StoreError>;
  }
  #[derive(Clone)]
  pub struct Views { /* the queue's sender, the waker, the register */ }
  impl Views {
      // Each enters `id` in the register or is refused, then queues the request, waiting for
      // room. The first state, or a fault, reaches the sink afterwards.
      pub fn open_messages(&self, id: Id<ViewDefinition>, view: ListView<Message>, sink: Box<dyn Sink<ListSent<Message>>>) -> Result<(), OpenError>;
      pub fn open_mailboxes(&self, id: Id<ViewDefinition>, view: ListView<Mailbox>, sink: Box<dyn Sink<EagerSent<Mailbox>>>) -> Result<(), OpenError>;
      pub fn open_mailbox(&self, id: Id<ViewDefinition>, mailbox: Id<Mailbox>, sink: Box<dyn Sink<RecordSent<Mailbox>>>) -> Result<(), OpenError>;
      pub fn open_message(&self, id: Id<ViewDefinition>, message: Id<Message>, sink: Box<dyn Sink<RecordSent<Message>>>) -> Result<(), OpenError>;
      pub fn open_count(&self, id: Id<ViewDefinition>, count: AggregateDefinition, sink: Box<dyn Sink<AggregateDiff>>) -> Result<(), OpenError>;
      /// Takes `id` out of the register, sets its mark and wakes the thread. Sends nothing
      /// through the queue, so it returns whatever the queue holds. Does nothing for an
      /// identifier that is not open.
      pub fn close(&self, id: Id<ViewDefinition>);
      /// Waits for nothing and takes no lock: gives `ids` back when the queue is full or the
      /// store is closed.
      pub fn rows(&self, id: Id<ViewDefinition>, ids: IdList<Message>) -> Result<(), IdList<Message>>;
      #[cfg(any(test, feature = "testing"))]
      pub fn settle(&self, seq: Seq) -> Result<(), StoreError>;
      /// Holds the views thread until the value returned is dropped.
      #[cfg(any(test, feature = "testing"))]
      pub fn stall(&self) -> Stalled;
  }
  // TestOptions gains:
  pub publish_resets: bool,          // the slot turns every value into `Published::Reset`
  pub place_most: Option<usize>,     // replaces `VIEW_PLACE_MOST` for this store
  pub ids_most: Option<usize>,       // replaces `VIEW_IDS_MOST` for this store
  ```

  **The register** is `Arc<Mutex<BTreeMap<Id<ViewDefinition>, Mark>>>`, in the handle. Only
  opening and closing lock it; `rows` never does. Opening refuses `AlreadyOpen` when the
  identifier is there and `TooManyViews` at `VIEWS_OPEN_MOST` entries; otherwise it enters a
  new mark and sends `Request::Open` with it. An identifier stays in the register until
  `close`, also after its view ended with a fault, so the register may hold identifiers the
  thread no longer has. `close` removes the entry, sets the mark and nudges: it sends no
  request, so a full queue cannot hold it. Every send is followed by `Waker::nudge`; `rows`
  is `try_send` and `nudge`, nothing more. An opening's send waits for room, which a
  consumer that takes nothing can withhold for as long as it does (SPEC §5.4).
  A request for rows names only the identifier: one read after a close and a new opening of
  the same identifier is answered to the new view (SPEC §5.2); the doc comment of `rows`
  says that a caller opens an identifier again only when no such request can be on its way.

  `Store::subscribe`, `Subscription` and `Published` become `pub(crate)` and leave the root's
  re-exports; `Subscription::take`, `wait` and the slot's condition variable are removed with
  their tests' subject moved to `take_at`. A test outside the crate that read the
  subscription reads `Committed::changes` or opens a view. `StoreError` gains `NoReader`.

  **Life.** `Store` holds `views: Mutex<Option<Running>>` (the sender, the waker, the
  register, the join handle, the stop flag). `Store::end` first sets the stop flag, nudges,
  joins the views thread, then closes the writer as today. `Drop` does the same. The flag is
  read every turn and between two rounds of handing over, so a full queue and a full sink
  hold nothing.

  **The lists.** The message list (lazy): its first send is `ListDiff::Reset` of its
  identifiers; on a change to messages, or `Everything`, it runs its query again in the
  aligned frame, `compare`s with `Stale::Named` of the change set's created and updated
  messages (or `Stale::Every`), sends `script`'s diffs one `ListSent::Diff` each, and keeps
  the new sequence. The mailbox list (eager): the same with `mailboxes`, each diff an
  `EagerSent` carrying, from `get_many` in the same frame, the row of every identifier that
  diff inserts, changes or resets to, in pages of `READ_MOST`. `Rows` on a message list
  answers, from a frame of its own, the rows of the identifiers that exist, in the order
  asked; on any other kind of view it does nothing.

  **Lengths.** A listing longer than its kind's bound ends the view with `TooManyRows`. The
  thread keeps the number of identifiers every open message and mailbox list holds; a
  listing is asked for at most what the other lists leave of `ids_most` (the list's own
  present length is not counted against it), and one more, and a list whose opening or
  growth would pass it ends with `TooManyHeld`, the others going on. A dropped view gives
  its identifiers back. The two sequences of a comparison are not counted: the bound is on
  what is held between two pieces of work.

  **A failed listing ends the view** (`Database` or `Store`): a list's order cannot be
  trusted past a key that cannot be read. An entity that cannot be decoded stays the fault
  of its one row.

- [ ] **Step 1: Write the failing integration tests** in `tests/integration/views.rs`, with a
  test sink over `std::sync::mpsc::sync_channel` that keeps the view's state with `apply`,
  `apply_record` and `apply_aggregate` (a refused diff fails the test):
  - one test per kind: `a_message_list_opens_with_its_rows_and_follows_commits` (both
    directions; plain, `Has`, `Lacks`), `the_mailbox_list_carries_its_rows`,
    `a_record_follows_its_entity_from_absent_to_present_and_back`,
    `a_count_follows_its_mailbox`, each comparing with literal expectations;
  - Review Focus 1: `views_of_what_does_not_exist_open_and_come_alive`;
  - Review Focus 2: `an_unseen_keyword_becomes_seen_while_views_are_open`;
  - Review Focus 4: `a_sink_with_no_room_never_holds_the_writer` (10,000 small commits with
    a sink that refuses; every commit returns; the sink then takes and the view equals a
    fresh listing); `a_view_closed_while_its_sink_has_no_room_frees_the_others` (the sink
    never takes; after `close`, a second view follows 100 more commits and a third opens,
    the store open throughout; a time limit fails a thread that is held);
    `two_views_with_full_sinks_are_closed_in_turn_while_the_queue_is_full` (both sinks never
    take; `rows` is called until it gives its identifiers back; one thread calls `close` of
    the first and then of the second, and both return within the time limit);
    `closing_or_dropping_the_store_returns_while_a_sink_and_the_queue_are_full`;
  - Review Focus 5: `calls_that_cross_do_nothing_wrong` (each case of the list above);
    `an_open_identifier_is_refused_at_once`; `one_view_too_many_is_refused_at_once`;
    `an_identifier_stays_taken_after_a_fault_until_it_is_closed`;
    `after_close_returns_at_most_one_item_arrives`;
  - `rows_come_in_the_order_asked_and_skip_what_is_gone`;
  - `an_unreadable_row_fails_alone` (a row damaged through `Db::test_…` on a writer
    connection of the test's own, as stage 7's read tests do);
  - `a_fifth_reader_is_refused_while_views_run` and `views_fail_with_no_reader_free`;
  - `more_than_ten_thousand_mailboxes_end_the_list_with_a_fault` (told once, nothing after);
  - `lists_past_what_they_may_hold_together_end_with_a_fault_and_the_rest_go_on`
    (`ids_most: Some(100)`: a second list that would pass it ends with `TooManyHeld`; after
    the first is closed, it opens);
  - `a_list_holding_the_whole_allowance_runs_again_at_the_same_length` (`ids_most:
    Some(100)`, `place_most: Some(1)`, a list of 100 rows: a commit that changes two of
    them, and one that destroys one and creates one, each leave the view open and correct);
  - `rows_asked_while_their_message_changes_are_never_older` (one thread asks for a
    message's row without pause; another commits 200 changes to it, each writing the
    commit's place in the series into a field of the test's choice, then destroys it: the
    numbers in the answers never fall as they arrive, none is below that of a `Changed`
    already taken, and no answer carries the row after its `Removed`);
  - `a_cursor_alone_between_two_mail_commits_leaves_views_correct` (`settle` of each returns
    within the test's time limit);
  - `a_view_closed_while_changes_arrive_gets_nothing_more`;
  - `a_stalled_thread_takes_one_coalesced_change` (`stall`, 50 commits, release, `settle`:
    the view is correct and was brought up to date once);
  - `with_no_view_open_a_commit_reads_nothing` (the reader's statement counters, through a
    `testing` method, stay still across 100 commits).
- [ ] **Step 2:** FAIL. Implement; move the users of `subscribe`. PASS. `just lint`,
  `just doc`, `just test`.
- [ ] **Step 3: Plant.** Add a variant to `ListDefinition` in the domain: the store does not
  compile, at `upkeep` and at the opening. Revert; log in `docs/ANALYZER-CONFIG.md`.
- [ ] **Step 4:** Commit: `store: open views of every definition on a thread of their own`.

### Task 9: The reference and the law's test

**Files:**

- Create: `crates/testkit/src/view_reference.rs`, `crates/store/tests/integration/law.rs`
- Modify: `crates/testkit/src/lib.rs`, `crates/store/tests/integration.rs`,
  `crates/testkit/tests/integration.rs` (the reference's own tests)

**Interfaces:**

- Consumes: `store_oracle::State`, `generators::batch::{Session, Step, script}`, Task 8.
- Produces:

  ```rust
  // view_reference.rs: what each definition's view holds, from the entities, with no SQL.
  pub fn messages(state: &State, view: &ListView<Message>) -> Vec<Id<Message>>;
  pub fn mailboxes(state: &State, view: &ListView<Mailbox>) -> Vec<Id<Mailbox>>;
  pub fn presence_of_mailbox(state: &State, id: Id<Mailbox>) -> Presence;
  pub fn presence_of_message(state: &State, id: Id<Message>) -> Presence;
  pub fn count(state: &State, count: &AggregateDefinition) -> Count;
  /// Every definition worth opening over `state`'s entities and the generator's slots: each
  /// mailbox in both directions, plain and with `Has` and `Lacks` of each keyword in use and
  /// of one never used; each account's mailbox list; a record and a count of each.
  pub fn definitions(state: &State, assigned: &[Assigned]) -> Vec<ViewDefinition>;
  ```

  Message order: `received_at`, then the identifier's number, reversed as a whole for
  `Descending`. Mailbox order: the mailbox's server order, then its name compared by the
  store's exported `collation` function, then the identifier. The filter is the domain's
  meaning: a message is in a mailbox's list when its mailboxes hold the mailbox and its
  keywords pass the condition.

  **The law's sink** plays a consumer, as a model of stage 6 does, and shows SPEC §14's
  three laws:

  - **Structure.** It applies each diff with the domain's `apply`, `apply_record` or
    `apply_aggregate`, which refuse one that does not fit.
  - **Content.** It keeps a row for each identifier it was sent one for: the rows of an
    eager diff, the entity of a record, the answers to its requests for a lazy list. A
    `Changed` marks the rows of its positions stale, a `Removed` drops them, a reset marks
    every row stale; `Inserted` and `Moved` leave rows as they are. The domain's `apply`
    does not look at content, so only this shows a `Changed` that was not sent.
  - **Delivery.** When settled, a lazy list's sink asks, 512 at a time, for every identifier
    it holds no current row of, and waits for the answers; then every row every sink holds
    as current equals the entity in the reference's state.

  The sink refuses a generated share of its offers once each and takes them at the next try,
  in all three ways below.

- [ ] **Step 1: Write the reference's tests** (literal entities, literal expected lists; ties
  and both directions; `Lacks` of an unused keyword is everything).
- [ ] **Step 2: Write the law's test** in `law.rs`, `mod props`, 256 cases fast, 10,000 slow:
  `the_law_of_views_holds`. A `script(…)` runs through `Session` on a store opened with
  `skip_flush`. Before the script, views of every definition of the first state are opened;
  a generated choice at each step opens the definitions the state then gives, closes some
  open views, and opens some closed ones again, each under an identifier never used before.
  Checked when settled: every open view's identifiers, presence or number equals the
  reference over `Session::read()` (structure); the delivery step above; and every row a
  `Rows` answer gave equals the entity at a state no older than the last diff the sink took.
  Three ways, as three properties sharing one body:
  - `…_each_commit_alone`: `settle` after every commit;
  - `…_coalesced`: the script is cut into generated stretches; before each the test calls
    `stall`, commits the stretch, drops the stall and settles; opens and closes are made
    between stretches, never inside one, so the queue cannot fill behind a stalled thread.
    Run again with `place_most: Some(1)`;
  - `…_after_a_reset`: `publish_resets: true`.

  Beside it: `an_updated_row_that_keeps_its_place_is_changed_and_nothing_else` (a message
  whose keyword outside the view's test flips: exactly one `Changed` of one row).
- [ ] **Step 3:** Run: PASS for the rerun-everything build of Task 8, or a finding to fix
  there. A failure names its seed; keep it as a regression case as `docs/TESTING.md`, "A
  failing property", says.
- [ ] **Step 4: Plants,** each failing the law's test, reverted and logged (Task 10 adds
  the ones that need the placing): in the thread, skip a view's upkeep when the change set
  has a destroyed message (structure); in `compare`, mark no staying row changed (content:
  the structure still holds, which is the point); in the record's upkeep, send nothing when
  presence did not change (content).
- [ ] **Step 5:** `just test`. Commit: `store: hold every view to a reference computed from
  the entities`.

### Task 10: A message list asks about the changed rows and places them

**Files:**

- Create: `crates/store/src/views/place.rs`
- Modify: `crates/store/src/views/kept.rs`, `crates/store/src/views/thread.rs`,
  `crates/store/tests/integration/views.rs`

**Interfaces:**

- Consumes: `Frame::{matching, precedes, messages}`, `Edit`, `script`, `compare`,
  `longest_increasing`, `Tuning`.
- Produces:

  ```rust
  /// What placing found.
  pub(crate) enum Placed<K> { Edit(Edit<K>, Vec<Id<K>>), /** Too much changed. */ Overflow }
  /// The edit that brings `held` up to date for `changes`, with the new sequence, asking
  /// `frame` only about the changed rows.
  pub(crate) fn place<F: Frame>(
      frame: &F,
      view: &ListView<Message>,
      held: &[Id<Message>],
      changes: &Changes<Message>,
      place_most: usize,
  ) -> Result<Placed<Message>, StoreError>;
  ```

  SPEC §5.6, as built:

  1. The candidates are the created, updated and destroyed identifiers; more than
     `place_most` is `Overflow`. `matching` gives those in the view now, in order.
  2. One pass over `held` finds each candidate's old position and its **gap**: how many rows
     that are not candidates (the rest) come before it.
  3. Each matching candidate's new gap is found by a binary search over the rest whose
     comparison is `precedes` (or by the way Task 6 chose). Candidates in the same gap keep
     `matching`'s order.
  4. A candidate that was held and no longer matches is `removed`; one that matches and was
     not held is `inserted`; one that was and is, is `changed`.
  5. **Which staying candidates moved.** The rest keep their order, so a staying candidate
     keeps its place only when its gap is the one it had **and** it keeps its order among
     the other staying candidates. Take the staying candidates whose gap is unchanged, in
     their new order, as old positions; those on `longest_increasing` of that list keep
     their place. Every other staying candidate is `moved`. Counting the rest rows before a
     candidate alone is not enough: in `A B C D` becoming `A C B D` with `B` and `C` changed,
     both have one rest row before them before and after, and one of them has moved.
  6. The new sequence is one merge of the rest with the placed candidates: one pass over
     `held`, never a shift for each candidate.

  In `kept.rs` the message list now does, for a change set: `place`; on `Overflow`, or after
  `Everything`, Task 8's rerun and `compare`; then `script` either way, which gives the
  reset when the diffs pass `diffs_most`.

- [ ] **Step 1: Write the failing tests.**
  - `place.rs`, unit, over the fake `Frame` of Task 5 extended with an ordered list (so no
    SQL), each applying the script to `held` and comparing with the listing, and asserting
    the diffs' kinds: one test per case of SPEC §5.6 step 4; a candidate that keeps its
    place; one that moves up; one that moves down; two entering the same gap;
    `two_candidates_exchange_places_in_one_gap` (the case above: exactly one `Moved`);
    `three_candidates_rotate_in_one_gap`; `every_held_row_is_a_candidate` (no rest: a
    permutation of the whole list); `candidates_enter_leave_and_exchange_at_once`; the first
    and last positions; `more_candidates_than_the_bound_overflow`.
  - Property in `mod props`, `placing_equals_comparing`: for a generated held list, a
    generated change and the list it leads to, with several messages sharing a received
    time and with changes clustered and scattered, `place`'s new sequence equals the
    listing, applying its script to `held` gives it, and no staying row is removed.
  - `tests/integration/views.rs`, Review Focus 3: `one_message_in_several_places`, each case
    of the list above asserting the diffs' kinds as well as the end state (a staying row is
    `Moved`, never `Removed` then `Inserted`).
  - `a_change_reads_only_the_changed_rows`: with a list of 2,000 rows open, one keyword flip
    runs no listing statement (the reader's counters for the six `ListMessages…` stay
    still) and `MatchingMessages…` once; the same with a keyword test that one message in
    a thousand passes, the reader's `vm_steps` for the change no more than with the plain
    list by a stated factor.
- [ ] **Step 2:** FAIL. Implement. PASS, the law's three properties among them.
- [ ] **Step 3: Plants,** each reverted and logged in `docs/TESTING.md`. Failing the law's
  test: an insertion placed one row late; a row that left a keyword test not removed; a
  moved row sent as `Changed` alone; a moved row sent as `Moved` without its `Changed`.
  Failing `two_candidates_exchange_places_in_one_gap` and `placing_equals_comparing`: step 5
  replaced by the count of rest rows before a candidate.
- [ ] **Step 4:** `just test`. Commit: `store: keep a message list current from the changed
  rows alone`.

### Task 11: The fixture's one-mailbox option

**Files:**

- Modify: `crates/testkit/src/store_load.rs`, `crates/testkit/src/bin/fixture-db.rs`,
  `crates/testkit/tests/integration/store_load.rs`, `justfile` (the recipe's comment),
  `.claude/skills/inspecting-the-store/SKILL.md` (one line on the flag)

**Interfaces:**

- Produces: `fixture-db <messages> <path> [--json] [--one-mailbox]`; in the library, the
  loader's entry points take a `Filing { AsGenerated, OneMailbox }` (the first mailbox of
  `MAILBOXES` receives every message). `LoadReport` gains the largest mailbox's size.

- [ ] **Step 1: Failing tests:** `one_mailbox_files_every_message_in_the_first` (a count view
  of it equals the message count; the others count 0); `the_flag_is_refused_when_misspelt`.
- [ ] **Step 2:** Implement. PASS. `just test`, `just scripts`.
- [ ] **Step 3:** Commit: `testkit: load the fixture into one mailbox on request`.

### Task 12: Benchmarks and the measuring recipe

**Files:**

- Create: `crates/testkit/src/view_scenarios.rs`,
  `crates/bench/benches/views_instructions/{main,groups,fixture}.rs`,
  `tools/measure-views.ts`
- Modify: `crates/bench/benches/views.rs`, `crates/bench/benches/store_instructions/
  groups.rs`, `crates/bench/Cargo.toml`, `crates/testkit/src/lib.rs`,
  `crates/testkit/tests/integration.rs`, `justfile` (`bench`; new `measure-views`),
  `docs/TESTING.md` (Benchmark records)

**Interfaces:**

- **What a scenario times.** The writer publishes before it answers its caller, so a view's
  work can be over before `commit` returns: a time taken from the return would leave it
  out. Each scenario takes the instant just before the call that commits (or that opens) and
  returns two durations, `Timed { to_return, to_last }`: to the call's return, and to the
  arrival of the last item the change owes (the whole first state, for an opening), read by
  a sink that records the instant of each offer. The lines of SPEC §14 are judged on
  `to_last`. Where the change owes a view nothing, `to_last` is to the return of
  `Views::settle` of the commit: there is no last item to wait for.
- `view_scenarios.rs`, one function per scenario of SPEC §14's measurements, each taking a
  store directory:
  - `open(view, Warmth::{Cold, Warm})`, for the plain list in each direction and for `Has`
    and `Lacks` of a keyword about a third of the messages carry and of one about one in a
    thousand carries (the scenario says which keywords of the fixture those are, and the
    share it found);
  - `absorb_flag`, `absorb_flag_filtered`, `absorb_arrival`, `absorb_destroy`, each with the
    plain list and with the sparse test; `absorb_with_lists(4)`: the same flag with four
    lists of the mailbox open;
  - `overflow_batch(4_096)`; `overflow_behind(100_000)` (the thread stalled while that many
    messages change, then released); `overflow_block(1_000)` (neighbours whose received
    time moves them together);
  - `elsewhere_batch(4_096)`: on the fixture as generated, the largest mailbox's list open
    and the batch arriving in another mailbox; the view is sent nothing, which the scenario
    asserts, and its `to_last` is to `settle`;
  - `writer_beside_snapshots(1_000)`: that many small commits with a list open and the
    thread kept busy by requests for rows, and the same commits with no view open: the
    median and the slowest commit of each;
  - `rows_while_opening(64)`: a request for 64 rows of an open list put just after a second
    list of the mailbox begins to open; the time to its answer;
  - `count_open`, `counts_absorb(100)` (to the last of the hundred counts);
  - `record_open` and `record_absorb`, of a message and of a mailbox;
  - `mailboxes_open(10_000)`, `mailboxes_rename` (these two build their own database of
    10,000 mailboxes).

  Each leaves the fixture as it found it (it undoes its write) or works on a copy, and says
  which.
- `benches/views.rs` (criterion): groups `open`, `absorb`, `overflow`, `count`, `record`,
  `mailboxes` over `ZGANDA_FIXTURE_DB` (skipped with a printed line when unset), calling the
  scenarios through `iter_custom`, which is given `to_last`; `place` and `compare` from
  Tasks 6 and 7.
- `views_instructions` (gungraun), on a database of 10,000 messages in one mailbox built
  outside the counted call: `open_list_10000`, `absorb_one_10000`. `store_instructions`
  gains, beside `apply_1000_messages`: `destroy_1000_messages`, `flag_1000_messages` (one
  keyword flipped on each, the batch a "mark all read" is) and
  `one_message_in_8_mailboxes_with_8_keywords`.
- Fast group (SPEC §15): `crates/testkit/tests/integration.rs` gains
  `every_view_scenario_runs_once`, which builds a 10,000-message one-mailbox store and calls
  each scenario once (the overflow scenarios at 512, 2,000 and 100), asserting only that
  each returned.
- `just measure-views out="target/measure" messages="1000000"`: builds the one-mailbox
  fixture into `$out/views-fixture` and the fixture as generated into `$out/fixture`; runs
  the criterion groups `open`, `absorb`, `overflow`, `count`, `record`, `mailboxes` and the
  snapshot's beginning from `place`; writes `$out/<date>-<commit>-<os>-<arch>-views.json`
  through `tools/measure-views.ts`, with the machine as `tools/bench-machine.ts` gives it,
  the file system of `$out`, SQLite's version, the build profile, whether on mains power,
  for each scenario the median and the slowest sample of `to_last` and the median of
  `to_return`, and for each of SPEC §14's five lines the median and whether it is within
  the line. Peak resident size is the whole process's and never falls, so the recipe runs
  each overflow scenario once more in a process of its own, and a process that only opens
  the list, and records the four peaks. A measurement: nothing fails it.

- [ ] **Step 1:** Write the scenarios and their fast test. `just test`: PASS.
- [ ] **Step 2:** Write the benchmarks; add `views` and, on Linux, `views_instructions` to
  `just bench` as `store` is. `just lint` builds them.
- [ ] **Step 3:** Write `measure-views`; run it with `messages=20000` on the host and read
  the record. `just scripts` passes.
- [ ] **Step 4: Ask the developer** with the question tool how the amd64 desktop gets this
  branch for Task 13: (a) push `stage-08-live-views` now as a branch with no pull request,
  later pushes updating it (recommended; stages 6 and 7 did this); (b) no push: the record
  comes back as text and is committed here. Rule 12's push-once is the context.
- [ ] **Step 5:** Commit: `bench: measure opening a view and absorbing a change`.

### Task 13: The bounds, then the measurements

The bounds are set first and the records taken after, so that every committed figure
describes the code as it is released.

**Files:**

- Create: `benchmarks/2026-12-<dd>-<commit>-macos-arm64-views.json`,
  `benchmarks/2026-12-<dd>-<commit>-linux-x86_64-views.json`, the `just bench` records of
  the host and of `zganda-linux`, the store record of the host (`just measure-store`)
- Modify: `crates/store/src/bounds.rs`, `crates/bench/benches/views_instructions/groups.rs`,
  `crates/bench/benches/store_instructions/groups.rs`,
  `docs/superpowers/research/stage-08/trials.md`

- [ ] **Step 1: Set `VIEW_PLACE_MOST`.** On the host, on mains power, quiet: time `absorb`
  of batches of 16, 64, 256, 1,024 and 4,096 changed messages on the million-row view, with
  the bound above and below each, with the plain list and with the sparse test. Set it to
  the largest size at which placing still beats running the query again in both. Write the
  figures in `trials.md` and cite them in the constant's doc comment.
- [ ] **Step 2: Set `VIEW_DIFFS_MOST`** from evidence of replay, not from a queue's size.
  Read stage 6's records in `benchmarks/` for what a model takes to replay a slice of diffs
  and to take a reset at a million rows; with `overflow_batch` and `overflow_block` giving
  what the store takes to send each, set the bound to the number of diffs whose replay costs
  what a reset does, and no more than 256. If stage 6's records hold no figure for a reset,
  measure it with the `models` benchmark as it stands and add nothing to that crate; if that
  cannot be done without a change to `zganda-models`, keep 256, say so in the doc comment,
  and note for stage 10 that the bound is revised when the models are joined. Write the
  reasoning in `trials.md`.
- [ ] **Step 3:** `just test`. Commit: `store: set the views' bounds from their
  measurements`.
- [ ] **Step 4:** On the host, on mains power, quiet: `mise exec -- just measure-views`.
  Read the five lines in the record. **If one is crossed, stop** and report. Report as
  well, without stopping, a slowest hold of the slot's lock over 16 ms and a slowest commit
  of `writer_beside_snapshots` more than twice that of the same commits with no view.
- [ ] **Step 5:** The load beside the commit before the counts, three runs each in one
  session, as Task 2 Step 5, now on the branch's head; the two sets go in the views record
  (`tools/measure-views.ts --load-base … --load-head …`). The fourth line is read from it,
  as the ratio of the two medians.
- [ ] **Step 6:** `ZGANDA_FIXTURE_DB=target/measure/views-fixture mise exec -- just bench`
  on the host; `just bench` in `zganda-linux` for the instruction counts. Set each gungraun
  limit about ten per cent above its first count; `apply_1000_messages`' limit is raised to
  its new count plus a tenth, with the old and new counts in the commit message.
- [ ] **Step 7:** Send the amd64 session the request to run `just measure-views` and
  `just bench` on its checkout, at the commit of Step 3 or later, and return the records, by
  the way Task 12 settled.
- [ ] **Step 8:** `just test`. Commit: `benchmarks: record the views on the host and on
  Linux amd64`. A change to the store's code after this commit takes the records again.

### Task 14: The architecture and the records

**Files:**

- Modify: `ARCHITECTURE.md`, `docs/Storage_Access.md`, `docs/Async_And_Concurrency.md`,
  `docs/TESTING.md`, `docs/DEPENDENCIES.md`, `docs/ANALYZER-CONFIG.md`,
  `docs/THREAT-MODEL.md` (review only), `crates/store/Cargo.toml` (the description names the
  views)

- [ ] **Step 1:** `ARCHITECTURE.md`: each row of SPEC §7's table, rewritten in place as the
  current design, with no note of what it said before; §17's law of views states its three
  parts, structure, content and delivery.
- [ ] **Step 2:** Each row of SPEC §5.12, in place. `docs/Storage_Access.md`: the aligned
  snapshot as Tasks 3 and 5 built it (begun under the slot's lock, why, and what the writer
  pays, with the measured median and slowest figures and the busy timeout that bounds the
  worst); the counts table and its one writer; the views thread;
  the listing statements; the bound on the identifiers the lists hold together.
  `docs/Async_And_Concurrency.md`: the views thread: what it owns; the one place it waits
  and the waker that takes no lock; that no snapshot is open while it waits for a sink; what
  each channel does when full; that nothing is begun while an item is kept; that a close
  uses no channel; how a close and the store's close each end a sink's wait;
  that a sink never says its consumer is gone.
  `docs/TESTING.md`: the law's test, its three laws and its three ways, the reference, the
  comparison's and the counts' properties, the schedule tests, `Views::settle` and
  `Views::stall`, the scenarios and what they time, `just measure-views` and the five lines.
  `docs/DEPENDENCIES.md`: `similar`, `imara-diff`, `dbsp` and `differential-dataflow` as
  rivals with SPEC §6's reasons. `docs/THREAT-MODEL.md`: read
  the rows for every stage against the views; change nothing unless one is false.
- [ ] **Step 3:** `just fmt-check`, `just reuse`, `just doc`. Commit: `docs: state how views
  are kept current where each document owns it`.

### Task 15: Closing

Every row on the branch's last commit (`opening-and-closing-stages`, Closing).

- [ ] **Step 1: Planted violations** again, each reverted: the count not lowered (Task 2);
  the flag read after parking (Task 3); the snapshot begun outside the lock, the commit
  after the hold merged, the empty commit that wakes nobody, the mark not read, the
  request done past a kept item, and the frame kept across a wait (Task 5); the dropped index
  (Task 6); the moved row left in place
  (Task 7); the variant added to `ListDefinition` (Task 8); the skipped upkeep, no row
  marked changed, and the record that sends nothing (Task 9); the late insertion, the row
  not removed, the move sent as `Changed`, the move sent without its `Changed`, and the
  count of rest rows alone (Task 10). Commit the log rows: `docs: log the views' planted
  violations`.
- [ ] **Step 2:** `fish -c 'just ci'` on the host. PASS.
- [ ] **Step 3:** Push the branch as Task 12 settled, and ask the amd64 session, at that
  commit, for: `just test-slow` in one run (it ends with `just fuzz all 60`); `just live`
  with its servers up; `just snapshots`; `just mutation main`. After a failure: fix here,
  start the series again from Step 1.
- [ ] **Step 4:** Read each missed mutant of `crates/store/src/views/`, `row/count.rs`,
  `row/view.rs`, `publish.rs` and the testkit's `view_reference.rs`: killed by a new test,
  or noted for the pull request with why it stands. A new test alone goes on; a change to
  the store's code starts the series again from Step 1 and takes Task 13's records again, so
  that the evidence is of the code as it is released.
- [ ] **Step 5:** The two rows of SPEC §14's first table, each with its command and output
  or its record; `docs/THREAT-MODEL.md` §10's six questions (SPEC §10) answered in the pull
  request draft; the records of SPEC §5.12 confirmed made; `ARCHITECTURE.md` changed only
  as SPEC §7 says (`git diff main -- ARCHITECTURE.md`, read).
- [ ] **Step 6:** Record Steps 2 and 3 in `docs/TESTING.md`'s verification log; commit
  `docs: log the views' closing series`; run Step 2 again on it.
- [ ] **Step 7:** Ask the developer one question: whether to open the pull request
  (rule 12). The body says briefly what the change does, with no stage, plan, spec, task or
  AI line.
