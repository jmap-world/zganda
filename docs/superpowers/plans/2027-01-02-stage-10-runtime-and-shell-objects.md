# Stage 10: Runtime and shell objects — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make `zganda-runtime` the composition root that opens the store, runs stage 9's core
on a thread of its own and routes every effect, and make the Qt shell and the command line show
what the store holds through that one handle, with every placeholder gone.

**Architecture:** The core's thread takes events, replies and the word to stop from one inbox
that no sender waits on, calls the kit's driver, routes the effects through one exhaustive
`match`, and hands the changes to a `Shell`. A view's rows go from the store's views thread
through an outlet the shell gives, wrapped by the runtime so that a fault returns to the core as
a code. The two questions the core asks the store are answered by a lookup thread with one
reader. In the Qt shell a root object holds the phase and a list model of windows; QML's
`Instantiator` creates one window for each row, and each window object owns a tree model and a
list model that are attached again when the pane's view changes.

**Tech Stack:** Rust 1.100.1; the standard library's channels and threads; `shuttle` for the
runtime's schedule tests; CXX-Qt at the pinned revision, Qt 6.12.1, Kirigami, KI18n; `proptest`,
`libtest-mimic`, Qt Quick Test. One dependency is added: `dirs` 7.0.0, in `zganda-runtime`.

**Spec:** `docs/superpowers/specs/2027-01-02-stage-10-runtime-and-shell-objects-design.md`
("SPEC §n" below). Read with it: `ARCHITECTURE.md` §6, §12, §13, §15, §16;
`docs/Async_And_Concurrency.md`, `docs/Error_Handling.md`, `docs/Storage_Access.md`,
`docs/TESTING.md`; `docs/superpowers/research/stage-10/libraries.md`; the SPECs of stages 6, 8
and 9 for the parts joined here.

## How to work this plan

- **Branch.** `stage-10-runtime-and-shell-objects`, from `main` at `cef9284`. The SPEC and the
  research are commit `6c4b32a`. Nothing is pushed until a task asks the developer.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters (`runtime:`,
  `store:`, `models:`, `shell:`, `cli:`, `app:`, `engine:`, `bench:`, `just:`, `deny:`, `docs:`),
  a body saying why, signed with `git commit -S`, files staged by name, the body ending with
  exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind.
- **Questions.** Through the question tool, one at a time, with context and, for a choice,
  every option with its facts and the recommendation first.
- **Stops.** A task stops and asks the developer when:
  - a lint, `cargo deny`, `qmllint` or a warning fires on something it cannot reshape (rule 2):
    never add an `allow`, an `expect` attribute, a disable comment, an ignore file or an
    allowlist. The one standing grant is the `#[expect(...)]` on a CXX-Qt bridge's `mod` line,
    naming only style lints that fire in the generated code, each listed in
    `docs/ANALYZER-CONFIG.md`, Generated code;
  - a dependency other than `dirs` is wanted, or a file of C++ (SPEC §12);
  - a trial (Tasks 2 and 3) contradicts the SPEC (SPEC §7, last paragraph): report the finding
    and the known fallback; build nothing on it;
  - a switch of the message list takes a frame longer than 16 ms at any scale factor
    (SPEC §5.15): report the finding and the frame's profile before anything is reshaped;
  - an accessibility gap is found (rule 20).
- **Commands.** Cargo as `mise exec -- cargo …` from the root; recipes as
  `mise exec -- just <recipe>`. The gate is `fish -c 'just ci'`; with rbw locked, every recipe
  of `ci` but `workflows` in order, then `test -z "$(git status --porcelain)"`, said in the
  ledger. Never print or export a token. The agents' shell is zsh: hold several arguments in an
  array, and quote a pattern meant for a program.
- **Subagents.** `implementer` (Sonnet) for a task, `reviewer` (Opus) for its review, medium
  effort, the model named in every launch. Tasks 7 and 11 join several threads or objects and
  need judgement: launch their implementer on Opus. Never Haiku, never Fable.
- **Test groups (rule 17).** An implementing or reviewing agent runs `mise exec -- just test`
  and the slow tests its task added or changed, by name
  (`mise exec -- cargo nextest run --locked $F -p <crate> --profile slow -E 'test(<name>)'`, with
  `F` the array of `test_features` in the `justfile`). The whole slow group runs in Task 17, on
  the Linux amd64 desktop.
- **Planted violations** are made in the working tree, run, recorded in the verification log of
  `docs/TESTING.md` (or of `docs/ANALYZER-CONFIG.md` for one a build, a lint or `cargo deny`
  catches), and reverted before the commit. Task 17 shows each again on the branch's last commit.
- **Current practice (rule 8).** Before writing a bridge, read the skill
  `searching-cxx-qt-docs`; before QML, `searching-qt-docs` and `searching-kde-docs`; before a
  standard-library item (`thread::park`, `OnceLock`, `File::try_lock`, `mpsc`), its source in
  `references/ref-docs/` (skill `searching-rust-docs`). Memory is not a source.
- **Trial results** go in `docs/superpowers/research/stage-10/trials.md`, which Task 2 creates:
  what was built, on which machine and toolchain, the command, and what it showed.
- **Documents** are British English, wrapped at 100 columns (tables excepted), evergreen. The
  SPEC and this plan are not edited after Task 1, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold a
  comment starts with the SPDX header of `AGENTS.md`, Licensing, in its own comment syntax.

## Global Constraints

- **One dependency is added:** `dirs = "7.0.0"` in `zganda-runtime`'s `[dependencies]`, and
  nothing else in any crate's `[dependencies]`. No tool is added.
- **The crate graph** (SPEC §2, §5.5): `zganda-runtime` depends on `zganda-kit`, `zganda-app`,
  `zganda-domain`, `zganda-store` and `dirs`, and names neither Qt nor `zganda-models`.
  `zganda-shell` and `zganda-cli` depend on the runtime and never on the store: the store's
  types a shell needs come from `zganda_runtime::view`, and the store itself, for tests, from
  `zganda_runtime::testing`. `zganda-runtime` keeps `#![forbid(unsafe_code)]`.
- **No sender to the core's inbox waits or takes a lock another thread may hold.** The GUI
  thread never waits: sending an event, asking for rows and draining a delivery take no lock
  and block in no channel.
- **The core's thread waits for the store only** (room in the views' queue, room in the lookup
  queue), never for a shell: `Shell` methods return without waiting.
- **Every `match` over an enum of ours is without a wildcard arm:** `Effect`, `ViewDefinition`
  and its three inner enums, `Change`, `WindowChange`, `Phase`, `ViewFailure`, `ViewFault`,
  `OpenError`, `StoreError`. A CXX shared enum (`#[qenum]`) is converted into and never matched
  on.
- **A violated invariant stops the program** with `expect`, `assert!` or `unreachable!`, each
  with its message; never `panic!` or `unwrap`. Every other failure is a value: a closed code,
  never words. Only the two shells turn a `StartError` into a line of text.
- **Nothing is logged** (SPEC §6). The detail a code leaves out is dropped.
- **A shell object's property has `READ` and `NOTIFY` alone** (or `READ, CONSTANT`), is written
  only by the function that applies changes, through `write_if_differs`, and an equal value
  emits no signal. An invokable method posts one event and returns.
- **No identifier crosses into QML.** A method takes a row; what is selected is a role.
- **A bridge file holds declarations only** and sits in `crates/shell/src/`; its code is a plain
  module beside it, as `model.rs` arranges today.
- **No test opens the developer's data directory.** A test that starts `zganda` or `zganda-cli`
  sets `HOME` and `XDG_DATA_HOME` of the child to a temporary directory. Every other test gives
  the runtime a temporary directory, or the million-message store under `target/`.
- **A `pub(crate)` item with no user in the library build is dead code, which the gate
  refuses:** each task lands an item with its user. Until Task 14 the placeholder runtime stays
  beside the new one, in `crates/runtime/src/lib.rs` as it is.
- **Lints that shape the code** (as stage 9 found): a pattern names every field (`name: _`, not
  `..`); a function that can be `const` is; a binding is not shadowed; a type is `Self` inside
  its own `impl`; one inherent `impl` block for each type; `let _: T = …;` for a discarded
  result; no indexing, no `as`, checked arithmetic.
- **Test layout.** Runtime: unit tests in `#[cfg(test)] mod tests` of each module, which see
  `crate::sync` as `shuttle`'s and so run every thread and channel inside
  `shuttle::check_random`; tests on a real store in `crates/runtime/tests/integration.rs`.
  Shell: fast Rust trials in `crates/shell/tests/item_models/` (an application object, no QML
  engine, no window); QML tests in `crates/shell/tests/qml/`, run by `tests/slow.rs`. A module
  named `props`, `models` or `slow` is rerun by the slow profile.
- **Gate:** `just ci` passes on the host at every commit.
- **Bounds fixed here** (SPEC §18):

  | Name | Value | Reason |
  | --- | --- | --- |
  | `LOOKUP_QUEUE` | 16 | The first core has at most two questions in flight; a full queue makes the core's thread wait for the disk, which is the intended brake |
  | The root's delivery | No bound; drained `DRAIN_SLICE` (64) at a time | SPEC §5.9 |
  | `STOP_BOUND` (Qt program) | 10 s | Closing waits for at most one view's read and one copy of a log of at most 64 MiB |
  | `PHASE_BOUND` (command line) | 30 s | The bound the placeholder exchange had |

- **Names fixed here** (SPEC §18):

  | What | Name |
  | --- | --- |
  | Starting the runtime | `zganda_runtime::start(directory: &Path, shell: Box<dyn Shell>) -> Result<Runtime, StartError>` |
  | The value that owns the parts | `Runtime`: `handle(&self) -> Handle`, `stop(self)`; dropping it stops it |
  | What sends and asks; `Clone` | `Handle`: `send(&self, Event)`, `rows(&self, Id<ViewDefinition>, RowIds) -> Result<(), RowIds>` |
  | Why starting failed | `StartError::{NoDataDirectory, Store(StoreError), Thread}` |
  | The data directory | `zganda_runtime::data_directory() -> Result<PathBuf, StartError>` |
  | The shell's trait | `zganda_runtime::Shell`: `changes`, `messages`, `mailboxes`, `mailbox`, `message`, `count` |
  | What a view sends, handed on | `zganda_runtime::view::{ListSent, EagerSent, RecordSent, Fetched, RowFault, RowIds, Outlet, Discard}` |
  | The inbox | `inbox::{Item, Sender, Receiver}` |
  | The port over the store | `port::{ViewsPort, ReadPort, StorePort}` |
  | Fault to code | `failure::{view_failure, open_failure, request_failure}` |
  | The router | `router::route(effect, &Services, &mut dyn Shell)` |
  | The threads | `zganda-core`, `zganda-lookup` |
  | The delivery with no bound | `zganda_models::delivery::unbounded() -> (Unbounded<T>, Inbox<T>)` |
  | The store's new read | `Snapshot::mailbox_of_role(account, &MailboxRole) -> Result<Option<Id<Mailbox>>, StoreError>` |
  | The shell's rows | `model::row::{MessageRow, MailboxRow}` |
  | The conversions | `model::convert::{list_arrival, eager_diff, record_arrival}` |
  | The new roles | `selected` (tree), `damaged` (tree and list) |
  | The shell objects | `ZgandaRoot` (`phase`, `windows`), `WindowsModel` (role `windowObject`), `ZgandaWindow` (`mailboxes`, `messages`, `mailboxesFailure`, `messagesFailure`; `selectMailbox(row)`, `close()`) |
  | The enums QML names | `ZgandaRoot.Starting`, `.Ready`, `.NoAccount`, `.Failed`; `ZgandaWindow.NoFailure`, `.TooManyRows`, `.TooManyHeld`, `.TooManyViews`, `.Store`, `.Closed` |
  | The tests' QML type | `TestSession` |

- **Words fixed here** (SPEC §18), each through KI18n with the context `@info`; the wording is
  checked against the KDE HIG (skill `searching-kde-docs`) and a finding goes to the developer:

  | For | Title | Text |
  | --- | --- | --- |
  | Phase starting | "Starting" | none |
  | Phase no account | "No account" | "zganda has no account yet." |
  | Phase failed, store | "Could not start" | "zganda could not read its data." |
  | Pane: too many rows | "Too long to show" | "This list holds more rows than zganda can show." |
  | Pane: too many held, too many views | "Too many lists are open" | "Close a window and try again." |
  | Pane: store | "Could not read this list" | none |
  | Pane: closed | "zganda is closing" | none |

  The command line writes `phase=starting`, `phase=ready`, `phase=no-account` or
  `phase=failed-store`, then `windows=<number>`. `StartError` displays as "no data directory
  could be found", "the store could not be opened: <the store's error>" and "a thread could not
  be started".

## Review Focus

1. **The data directory cannot be used.** It is a file, it is read-only, or another zganda has
   it open. Each program writes one line to standard error and exits with a failure; the Qt
   program opens no window. Pinned in Tasks 8, 9 and 12.
2. **A selection made faster than views open.** Fifty selections posted in one turn of the event
   loop, alternating between mailboxes: the list ends on the last one selected and shows no row
   of an earlier view; every earlier view is closed in the store. Pinned in Tasks 8 and 12.
3. **A window closed while its views still send.** Closing just after a window opened, or twice
   in one turn: nothing stops, the other window's lists and selection are as they were, and the
   second close changes nothing. Pinned in Tasks 8 and 12.
4. **The selected mailbox is removed by a commit.** Its row leaves the tree, no row is shown
   selected, the message list empties as the view's diff says, and no pane fails. Pinned in
   Task 12.
5. **A relative or missing `XDG_DATA_HOME`, and a first start.** A relative value is ignored and
   the store is made under the home directory; a data directory that does not exist yet is
   created, owner-only, and the program says "no account". Pinned in Task 9.

---

### Task 1: Commit this plan

**Files:**
- Create: `docs/superpowers/plans/2027-01-02-stage-10-runtime-and-shell-objects.md` (this file)

- [x] **Step 1:** `git add` the file by name and commit it as `docs: plan the runtime and the
  shell objects`, signed, with the two trailers.

---

### Task 2: `dirs` and the data directory (trial)

The first trial of SPEC §18: `dirs` under the whole gate. What it builds stays.

**Files:**
- Modify: `crates/runtime/Cargo.toml` (`dirs = "7.0.0"` under `[dependencies]`), `Cargo.lock`
- Create: `crates/runtime/src/directory.rs`, `crates/runtime/src/error.rs`
- Modify: `crates/runtime/src/lib.rs` (`mod directory; mod error;` and the two `pub use`)
- Modify: `deny.toml` (`{ crate = "dirs", wrappers = ["zganda-runtime"] }`, with its reason)
- Modify: `docs/DEPENDENCIES.md`, `docs/STANDARDS.md`, `docs/PLATFORMS.md`,
  `docs/ANALYZER-CONFIG.md`
- Create: `docs/superpowers/research/stage-10/trials.md`

**Interfaces:**
- Produces: `pub enum StartError { NoDataDirectory }` (`Debug`, hand-written `Display` and
  `Error`; Task 7 adds its other two variants) and
  `pub fn data_directory() -> Result<PathBuf, StartError>`.

- [x] **Step 1: Write the failing tests** in `directory.rs`, on the pure half
  `fn under(base: Option<PathBuf>) -> Result<PathBuf, StartError>`:
  `the_directory_is_zganda_under_the_base` (`under(Some("/base".into()))` is
  `Ok("/base/zganda")`) and `no_base_is_the_typed_error` (`under(None)` is
  `Err(StartError::NoDataDirectory)`, which displays as "no data directory could be found").
- [x] **Step 2:** Run `mise exec -- cargo nextest run --locked -p zganda-runtime directory`;
  expect a build failure.
- [x] **Step 3: Implement.** `data_directory` is `under(dirs::data_local_dir())`. Read
  `dirs::data_local_dir` in `references/ref-docs/` first (`just reference` brings a newly locked
  crate).
- [x] **Step 4:** Run the two tests; expect PASS.
- [x] **Step 5: The records.** `docs/DEPENDENCIES.md`: the row for `dirs`, and `etcetera`,
  `directories`, `xdg` and "by hand" each with why it lost (SPEC §6). `docs/STANDARDS.md`: the
  four rows of SPEC §8. `docs/PLATFORMS.md`: the data directory for each system (SPEC §5.8).
  Keep `REUSE.toml`, `LICENSES/` and `deny.toml`'s licence list complete for the three new
  crates.
- [x] **Step 6: The lock.** `grep -c '^name = "windows-sys"' Cargo.lock` prints 1. If it prints
  2, stop and report (SPEC §6).
- [x] **Step 7: The plant.** Add `dirs = "7.0.0"` to `crates/cli/Cargo.toml`; `mise exec -- just
  deny` must fail naming `dirs`. Record it in `docs/ANALYZER-CONFIG.md`; revert.
- [x] **Step 8: The whole gate.** `fish -c 'just ci'`. Write the result in `trials.md`. If the
  gate refuses `dirs` for a reason that cannot be met, stop and report with the fallback (the 25
  lines by hand).
- [x] **Step 9:** Commit: `runtime: find the data directory with dirs`.

---

### Task 3: Trials that leave no code

The other three trials of SPEC §18. Each is built in the working tree, run, written up in
`trials.md` and removed; only `trials.md` is committed.

**Files:**
- Modify: `docs/superpowers/research/stage-10/trials.md`
- Scratch, removed before the commit: a test in `crates/runtime/src/lib.rs`;
  `crates/shell/src/trial_windows.rs`, `crates/shell/qml/TrialWindows.qml`,
  `crates/shell/tests/qml/tst_trial.qml`, and their lines in `crates/shell/build.rs`

- [x] **Step 1: A thread that parks under the scheduler.** In the runtime's unit tests, inside
  `shuttle::check_random(.., 1_000)`: a spawned thread loops on `try_recv` of a
  `shuttle::sync::mpsc::channel` and calls `shuttle::thread::park()` when it is empty; the first
  thread sends 7 and calls `unpark()` on the spawned thread's `thread()`; the join gives 7. Then
  the same without the `unpark`: the scheduler must report a deadlock, which shows that `park`
  is modelled and not a no-op. Record both results. If `shuttle` has no `park`, or treats it as
  a no-op, stop and report with the fallback (a bounded wait in the test build alone).
- [x] **Step 2: Windows from a model's rows, and an enum.** A scratch bridge behind the feature
  `testing`: an object `TrialWindow` with `#[qenum(TrialWindow)] enum State { Idle, Busy }` and
  a property of that type with `READ` and `NOTIFY`; a `QAbstractListModel` of two rows whose one
  role, `windowObject`, gives `QVariant::from(&QObjectMutPtr)` of a `TrialWindow` that Rust owns
  in a `UniquePtr`; an invokable that removes row 0 (`beginRemoveRows`, `endRemoveRows`, then
  drops the object). `TrialWindows.qml`, in the module's `QML_FILES`: an `Instantiator` over the
  model whose delegate is a `Kirigami.ApplicationWindow` with
  `required property TrialWindow windowObject` and a title bound to
  `windowObject.state === TrialWindow.Busy`.
- [x] **Step 3: Run the trial.** Four results, each recorded:
  1. `mise exec -- just lint`: `qmllint` resolves the enum and the role's type with no warning;
  2. the release build of `zganda-test-qml` (`just test-slow`'s second line): the QML compiler
     compiles the binding that names the enum to native code, shown by the check of
     `crates/shell/src/testing/compiled.rs` on `TrialWindows`;
  3. `tst_trial.qml`: two windows are visible; after row 0 is removed one is, and the other's
     `windowObject` is the same object as before;
  4. the same test ends with no crash and no Qt warning on standard error, which shows that the
     `Instantiator` deleted its window before Rust dropped the object.
- [x] **Step 4:** If any result contradicts SPEC §4 or §5.9, stop and report with the fallback of
  SPEC §7. Otherwise remove every scratch file and line (`git status` shows `trials.md` alone).
- [x] **Step 5:** Commit: `docs: record the trials of the shell objects`.

---

### Task 4: The store's read of an account's mailbox by role

**Files:**
- Modify: `crates/store/src/db/statement.rs` (a variant `MailboxOfRole` and its SQL, where the
  other mailbox statements keep theirs)
- Modify: `crates/store/src/reader.rs` (the method, and the statement in
  `hot_statements_search_and_never_scan`)
- Modify: `docs/Storage_Access.md` if it lists the reads

**Interfaces:**
- Produces: `impl Snapshot<'_> { pub fn mailbox_of_role(&self, account: Id<Account>, role:
  &MailboxRole) -> Result<Option<Id<Mailbox>>, StoreError> }`: the first mailbox of `account`
  whose stored role is `role.as_str()`, in the order `mailbox_by_display` gives
  (`sort_order`, then `name COLLATE zganda_root`).

- [x] **Step 1: Write the failing tests** in `reader.rs`'s tests, on a filled database:
  - `the_mailbox_of_a_role_is_the_first_in_display_order`: two mailboxes of one account with the
    role inbox, sort orders 2 and 1; the answer is the one with sort order 1;
  - `an_account_without_the_role_has_none`: `Ok(None)`;
  - `another_account_s_mailbox_is_not_found`: the role exists only in account 2; asked for
    account 1 the answer is `Ok(None)`;
  - in `assert_reads_search`: `assert_no_scan(db, &[Statement::MailboxOfRole], "the mailbox of a
    role", ..)`.
- [x] **Step 2:** Run `mise exec -- cargo nextest run --locked $F -p zganda-store mailbox`;
  expect a build failure.
- [x] **Step 3: Implement.** One statement, `SELECT id FROM mailbox WHERE account = ?1 AND role =
  ?2 ORDER BY sort_order, name COLLATE zganda_root LIMIT 1`, written as the file's other
  statements are and linted by `sqlfluff`. The schema does not change. If the plan is a scan
  with or without `ANALYZE`'s statistics, use the skill `inspecting-the-store` to find why
  before changing the statement.
- [x] **Step 4:** Run the tests; expect PASS. Run `mise exec -- just lint`.
- [x] **Step 5:** Commit: `store: read an account's mailbox of a role`.

---

### Task 5: The store builds on Windows

**Files:**
- Modify: `crates/store/src/lib.rs` (`mod file;` without `#[cfg(unix)]`)
- Modify: `crates/store/src/file.rs`
- Create: `crates/store/src/file/unix.rs`, `crates/store/src/file/windows.rs`
- Modify: `docs/PLATFORMS.md`, `docs/THREAT-MODEL.md`

**Interfaces:**
- Produces: nothing new. `DirectoryLock::take` and `create_private` keep their signatures.
  Each platform file gives two functions: `pub(super) fn private_directory(builder: &mut
  DirBuilder)` and `pub(super) fn private_file(options: &mut OpenOptions)`. On Unix they set
  the modes 0700 and 0600; on Windows they do nothing.

- [x] **Step 1:** Move the two uses of `std::os::unix` from `file.rs` into `file/unix.rs` behind
  the two functions; `file.rs` chooses the platform file with `#[cfg(unix)]` and
  `#[cfg(windows)]` on two `mod` lines with `#[path]`, both named `platform`. `file.rs` itself
  then uses the standard library's portable items only (`DirBuilder`, `OpenOptions`,
  `File::try_lock`).
- [x] **Step 2:** Run `mise exec -- cargo nextest run --locked $F -p zganda-store file`; the two
  existing tests pass unchanged (they check the modes, on Unix).
- [x] **Step 3:** Search the store for anything else Unix-only outside its tests:
  `rg -n 'os::unix|cfg\(unix\)' crates/store/src`. Each hit outside `file/unix.rs` and outside
  `#[cfg(test)]` is reported in the ledger and given a Windows form or moved behind the port.
- [x] **Step 4: The records.** `docs/PLATFORMS.md`: who may read the store's files on each
  system (SPEC §13). `docs/THREAT-MODEL.md`: the note on Windows beside ST-02 (SPEC §10).
- [x] **Step 5:** `mise exec -- just test` and `mise exec -- just lint`; commit: `store: build the
  file module on Windows`. The Windows build itself is shown by the workflow (Task 9, Step 8).

---

### Task 6: A delivery with no bound

**Files:**
- Modify: `crates/models/src/delivery.rs`, `crates/models/src/lib.rs` (its opening comment)

**Interfaces:**
- Produces: `pub fn unbounded<T: Send>() -> (Unbounded<T>, Inbox<T>)` and
  `impl<T> Unbounded<T> { pub fn send(&self, item: T, wake: impl FnOnce()) }`. `Unbounded` is
  not `Clone`, has a hand-written `Debug` as `Deliverer` has, and shares the `queued` flag and
  the `Inbox` type with the bounded delivery. `send` never waits and returns quietly when the
  inbox is gone.

- [x] **Step 1: Write the failing tests** in `delivery.rs`:
  - `an_unbounded_send_never_waits`: 10,000 sends with nothing drained all return; a drain of
    `usize::MAX` then gives them in order;
  - `an_unbounded_send_wakes_once_until_drained`: three sends call `wake` once; after a drain the
    next send calls it again;
  - `an_unbounded_send_to_a_dropped_inbox_is_quiet`.
- [x] **Step 2:** Run `mise exec -- cargo nextest run --locked -p zganda-models delivery`; expect
  a build failure.
- [x] **Step 3: Implement** over `std::sync::mpsc::channel`. Before writing, read
  `library/std/src/sync/mpmc/list.rs` and `waker.rs` of the pinned standard library and state in
  the doc comment of `unbounded`, as `Inbox::drain` does for the bounded channel, why neither
  `send` nor `try_recv` takes a lock when the receiver never blocks. If one does, stop and
  report.
- [x] **Step 4:** Run the tests; expect PASS.
- [x] **Step 5:** Commit: `models: add a delivery with no bound`.

---

### Task 7: The runtime, on its port, under the scheduler

The largest task. It writes the new runtime beside the placeholder's, which Task 14 removes.
Launch the implementer on Opus.

**Files:**
- Modify: `crates/runtime/Cargo.toml` (`zganda-kit`, `zganda-domain`, `zganda-store`)
- Modify: `crates/runtime/src/lib.rs` (modules and `pub use`), `src/sync.rs`,
  `src/sync_shuttle.rs`, `src/error.rs`
- Create: `crates/runtime/src/view.rs`, `shell.rs`, `inbox.rs`, `port.rs`, `failure.rs`,
  `router.rs`, `lookup.rs`, `core_thread.rs`, `session.rs`, and for the tests
  `src/tests/stand_in.rs` (the stand-in for the store and the recording shell)

**Interfaces:**
- Consumes: `zganda_kit::{Core, Input, Step, Reply, Request}`; `zganda_app::{Client, Model,
  Effect, Event, Change, OpenView, CloseView, ListAccounts, FindMailbox, ViewFailure,
  RequestFailure}`; the store's `Store`, `Views`, `Reader`, `Sink`, `ViewFault`, `OpenError`,
  `StoreError`, `IdList`, and the sent types; `Snapshot::mailbox_of_role` (Task 4).
- Produces, public:

  ```rust
  // view.rs
  pub use zganda_store::{EagerSent, Fetched, ListSent, RecordSent, RowFault};
  pub type RowIds = zganda_store::IdList<Message>;
  pub trait Outlet<T>: Send {
      /// Takes `item` without waiting, or gives it back when there is no room now.
      fn offer(&mut self, item: T) -> Result<(), T>;
  }
  /// An outlet that takes everything and keeps nothing.
  #[derive(Debug, Clone, Copy, Default)]
  pub struct Discard;
  impl<T> Outlet<T> for Discard { /* Ok(()) */ }

  // shell.rs: every method is called on the core's thread and returns without waiting.
  pub trait Shell: Send {
      fn changes(&mut self, changes: Vec<Change>);
      fn messages(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<ListSent<Message>>>;
      fn mailboxes(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<EagerSent<Mailbox>>>;
      fn mailbox(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Mailbox>>>;
      fn message(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<RecordSent<Message>>>;
      fn count(&mut self, view: Id<ViewDefinition>) -> Box<dyn Outlet<AggregateDiff>>;
  }

  // session.rs
  pub fn start(directory: &Path, shell: Box<dyn Shell>) -> Result<Runtime, StartError>;
  impl Runtime { pub fn handle(&self) -> Handle; pub fn stop(self); }   // and Drop, which stops
  impl Handle {                                                          // Clone
      pub fn send(&self, event: Event);
      pub fn rows(&self, view: Id<ViewDefinition>, ids: RowIds) -> Result<(), RowIds>;
  }
  ```

  `StartError` gains `Store(StoreError)` and `Thread`.
- Produces, inside the crate:

  ```rust
  // inbox.rs
  pub(crate) enum Item { Event(Event), Reply(Reply), Stop }
  pub(crate) fn open() -> (Unwoken, Receiver);
  impl Unwoken { pub(crate) fn waking(&self, core: Thread) -> Sender; }
  impl Sender { pub(crate) fn send(&self, item: Item); }       // Clone; never waits
  impl Receiver { pub(crate) fn take(&self) -> Option<Item>; } // parks when empty; None once
                                                               // every sender is gone
  // port.rs
  // The five openings, `close` and `rows`, with the signatures `Views` gives them.
  pub(crate) trait ViewsPort: Send + Sync { /* … */ }
  pub(crate) trait ReadPort: Send {
      fn accounts(&mut self) -> Result<Vec<Id<Account>>, StoreError>;
      fn mailbox_of_role(&mut self, account: Id<Account>, role: &MailboxRole)
          -> Result<Option<Id<Mailbox>>, StoreError>;
  }
  pub(crate) trait StorePort: Send { fn close(self: Box<Self>) -> Result<(), StoreError>; }
  // failure.rs
  pub(crate) const fn view_failure(fault: ViewFault) -> ViewFailure;
  pub(crate) fn open_failure(error: OpenError) -> ViewFailure;
  pub(crate) const fn request_failure(error: &StoreError) -> RequestFailure;
  // router.rs
  pub(crate) struct Services { views: Arc<dyn ViewsPort>, lookup: lookup::Queue, inbox: Sender }
  pub(crate) fn route(effect: Effect, services: &Services, shell: &mut dyn Shell);
  // lookup.rs
  pub(crate) const LOOKUP_QUEUE: usize = 16;
  pub(crate) enum Question { Accounts(Request<ListAccounts>), Mailbox(Request<FindMailbox>) }
  pub(crate) fn start(reader: Box<dyn ReadPort>) -> Result<(Queue, JoinHandle<()>), StartError>;
  impl Queue { pub(crate) fn ask(&self, question: Question, reply_to: Sender); }
  // session.rs
  pub(crate) fn start_on(store: Box<dyn StorePort>, views: Arc<dyn ViewsPort>,
      reader: Box<dyn ReadPort>, shell: Box<dyn Shell>) -> Result<Runtime, StartError>;
  ```

**Decisions the signatures do not carry:**
- **The inbox.** `Receiver::take` loops: `try_recv`; on empty, `park`; on disconnected, `None`.
  `Sender::send` puts the item and unparks the core's thread; when the receiver is gone the item
  is dropped. A `Sender` is made with the `Thread` it wakes: the core's thread makes its own
  from `thread::current()` (for the router's sinks and the lookup's replies), and `start_on`
  makes the handle's from the join handle. So no sender exists before the thread it wakes.
- **The core's thread** makes `Core::new(Client, Model::default())`, drops the first view model
  (a shell starts from the same known state: phase starting, no window), and for each item
  calls `handle`, routes the effects in order, and then calls `shell.changes` when the list is
  not empty. `Item::Stop` ends the loop, and nothing behind it is handled.
- **The router.** `OpenView` matches the definition to the innermost variant and, for each of the
  five kinds, asks the shell for that kind's outlet, wraps it in a sink, and opens the view
  under the core's identifier. The sink's `offer` is the outlet's; its `ended` sends
  `Event::ViewFailed` with `view_failure(fault)` and tells the outlet nothing. A refused opening
  sends `Event::ViewFailed` with `open_failure(error)`. `CloseView` closes. The two requests go
  to `Queue::ask` with a clone of the inbox's sender.
- **The codes.** `view_failure`: `TooManyRows` and `TooManyHeld` to their namesakes, `Database`
  and `Store` to `ViewFailure::Store`. `open_failure`: `TooManyViews` and `Closed` to their
  namesakes; `AlreadyOpen` is `unreachable!("the core uses no view identifier twice")`.
  `request_failure`: every variant of `StoreError`, named one by one, to `RequestFailure::Store`.
- **The lookup thread** answers each question from one snapshot and sends
  `Item::Reply(request.resolve(..))` to `reply_to`. The accounts are read with `Snapshot::ids`
  in pages of `PAGE_MOST` to the first empty page. It ends when its queue is closed.
- **Starting** (`start`): `Store::open`, `views()`, `reader()` (none is `StoreError::NoReader`),
  then `start_on`. `start_on`: the lookup thread, the core's thread, then `Event::Started`. An
  error ends what was started, in the order of stopping, before it returns.
- **Stopping:** send `Item::Stop`; join the core's thread, which drops its `Services` and so
  closes the lookup queue; join the lookup thread; close the store and drop its error. Dropping
  a `Runtime` that was not stopped does the same.
- **The store's types implement the port** in `port.rs`. If `Views` is not `Sync`, the port gains
  `fn clone_port(&self) -> Box<dyn ViewsPort>` and `Handle` holds a box of its own; say which in
  the ledger.
- **The stand-in** (`tests/stand_in.rs`) records every call in one shared list, keeps each sink
  it is given so that a test can offer to it or end it, and records `ReaderDropped` when its
  reader is dropped and `Closed` when it is closed. The recording shell records `ShellDropped`
  when the core's thread drops it. So the order of stopping reads off the end of the list.

- [x] **Step 1: The codes.** Write `failure.rs` with its tests: one table for each function, every
  variant against its code (`Database` with two classes, to show that the class is dropped), and
  `an_identifier_already_open_stops_the_program` (`#[should_panic(expected = "no view identifier
  twice")]`). Run them; expect PASS.
- [x] **Step 2: The inbox.** Write `inbox.rs` and its tests, each inside
  `shuttle::check_random(.., 500)`: `items_arrive_in_the_order_sent`;
  `a_parked_receiver_is_woken_by_a_send` (the receiver's thread takes one item that another
  thread sends later); `take_gives_none_once_every_sender_is_gone`;
  `a_send_to_a_receiver_that_is_gone_is_dropped`.
- [x] **Step 3: The router's tests,** on the stand-in and the recording shell:
  - `each_kind_of_view_gets_its_outlet_and_is_opened_with_it`: for each of the five kinds, the
    shell is asked once for that kind and no other, the port's matching opening is called with
    the effect's identifier and definition, and an item offered to the sink the port was given
    reaches the shell's outlet;
  - `a_refused_opening_comes_back_as_view_failed`: the port answers `TooManyViews` and the inbox
    holds `Event::ViewFailed { view, failure: ViewFailure::TooManyViews }`;
  - `a_view_that_ends_sends_view_failed_once`: ending the kept sink with
    `ViewFault::TooManyRows { most: 10_000 }` puts one `ViewFailed` with `TooManyRows` in the
    inbox;
  - `closing_closes_in_the_store`; `a_question_goes_to_the_lookup_queue`.
- [x] **Step 4: The lookup's tests:** `the_accounts_are_read_to_the_end` (the stand-in gives
  three pages); `a_mailbox_of_a_role_is_answered`; `a_read_that_fails_is_the_request_s_code`
  (`StoreError::Closed` gives `Err(RequestFailure::Store)` in the reply);
  `the_thread_ends_when_its_queue_closes`.
- [x] **Step 5:** Run the tests of Steps 2 to 4; expect build failures. Implement `view.rs`,
  `shell.rs`, `port.rs`, `router.rs`, `lookup.rs`, `core_thread.rs` and `session.rs` until they
  pass.
- [x] **Step 6: The order tests,** in `session.rs`, on `start_on` with the stand-in:
  - `start_then_stop_keeps_the_order_and_leaves_nothing` (200 schedules): the stand-in answers
    one account and an inbox, so that the core opens a window and its two views. After `stop`
    the list ends with `ShellDropped`, `ReaderDropped`, `Closed` in that order, and holds no
    call after `Closed`;
  - `stop_keeps_the_order_whatever_is_in_flight` (200 schedules): while one thread stops, another
    sends `WindowRequested` five times through a cloned handle and a third ends a kept sink. The
    same ending, and the sends and a later `rows` return;
  - `a_sender_never_waits` (200 schedules): the recording shell's `changes` holds the core's
    thread until told; ten `send`s and a `rows` return while it is held. Under the scheduler a
    send that waited is a deadlock, which fails the test;
  - `slow::stop_keeps_the_order_over_many_schedules`: the second test at 10,000 schedules.
- [x] **Step 7: The plants.**
  1. Add a variant `Effect::Planted` in `crates/app/src/effect.rs`: the build must fail at
     `router::route`.
  2. Add a variant to `ListDefinition`: the build must fail at the router's second `match`.
  3. In `Runtime::stop`, close the store before joining the core's thread: the order test fails.
  4. Make the inbox a `sync_channel(1)` whose `send` blocks: `a_sender_never_waits` fails.
  Record 1 and 2 in `docs/ANALYZER-CONFIG.md`, 3 and 4 in `docs/TESTING.md`; revert each.
- [x] **Step 8:** `mise exec -- just test`, `mise exec -- just lint`, and the slow test of Step 6
  by name. Commit: `runtime: run the core on its own thread and route its effects`.

---

### Task 8: The runtime's `testing` feature and its tests on a real store

**Files:**
- Modify: `crates/runtime/Cargo.toml`: `[features] testing = ["zganda-store/testing"]`;
  dev-dependencies `zganda-testkit`, `proptest`; `[[test]] name = "integration"`,
  `required-features = ["testing"]`
- Create: `crates/runtime/src/testing.rs`; `crates/runtime/tests/integration.rs` and
  `tests/integration/{recorder.rs, whole_core.rs, start.rs, props.rs}`
- Modify: `crates/runtime/src/session.rs` (the handle's test hooks), `src/lib.rs`
- Modify: `deny.toml` (`zganda-runtime` and `zganda-cli` join the wrappers of `zganda-testkit`)
- Modify: `justfile` (`zganda-runtime/testing` in `test_features` and in the coverage recipe's
  second feature list)
- Modify: `docs/ANALYZER-CONFIG.md`, `docs/TESTING.md`

**Interfaces:**
- Produces, under the feature alone:

  ```rust
  // zganda_runtime::testing
  pub use zganda_store::{AssignList, Batch, Committed, Operation, Seq, Stalled, Store,
      StoreError, Writer, bounds};
  impl Handle {
      pub fn writer(&self) -> Writer;                           // commits while the runtime runs
      pub fn stall(&self) -> Stalled;                           // holds the views thread
      /// Waits until the views have seen `seq`.
      pub fn settle(&self, seq: Seq) -> Result<(), StoreError>;
  }
  ```

  The three methods stop the program on a runtime started on the stand-in, with "a runtime on a
  real store".
- Produces, for the tests: `recorder::Recorder`, a `Shell` that keeps the changes in order, and
  for each view the kind of outlet asked for and the items it was offered; its outlets'
  receiving ends can be dropped by the test.

- [x] **Step 1: The recorder and the written sequence.** `whole_core::the_written_sequence`, on a
  temporary store filled with `zganda_testkit::store_load::load_fixture(.., Filing::AsGenerated,
  2_000)` and closed before `start`:
  1. the changes reach `Phase::Ready` and one `WindowOpened`;
  2. the window's mailbox view was given a mailbox-list outlet and received a reset with its
     rows; its message view a message-list outlet and a reset;
  3. `Event::WindowRequested`: a second `WindowOpened`, with two further outlets;
  4. `Event::MailboxSelected` for a mailbox the first outlet named: a `Selected` change with a
     new view, a new outlet, and the old view offered nothing more after `settle`;
  5. a commit through `handle.writer()` that puts one message of the selected mailbox with a
     changed keyword: after `settle(committed seq)` the selected view alone was offered a
     `Changed`;
  6. `Event::WindowClosed`: a `WindowClosed` change;
  7. `stop` returns.
- [x] **Step 2: Starting.** In `start.rs`:
  - `an_empty_store_says_no_account`: a fresh temporary directory; the changes reach
    `Phase::NoAccount`, and the directory now holds the store's files;
  - `a_directory_that_is_a_file_is_the_typed_error`: `Err(StartError::Store(_))`;
  - `a_second_runtime_on_one_directory_is_refused`:
    `Err(StartError::Store(StoreError::AlreadyOpen))` while the first runs, and `Ok` after it
    stopped;
  - `nothing_is_left_after_stop_or_a_failed_start`: on Linux, after each of the three cases, no
    thread of the process has a name that starts with `zganda-` (`/proc/self/task/*/comm`); on
    macOS the joins in `stop` are the evidence and the test says so in a comment;
  - `the_order_with_real_threads`: the recorder notes when it is dropped; after `stop` the
    recorder was dropped, a `rows` through a kept handle gives its identifiers back, and a new
    `Store` opens the directory.
- [x] **Step 3: The edges.**
  - `stop_with_the_front_end_gone`: every receiving end dropped, then 200 commits through the
    writer from another thread while `stop` is called; `stop` returns;
  - `fifty_selections_in_a_row_end_on_the_last` (Review Focus 2): fifty `MailboxSelected`
    alternating between two mailboxes, sent without waiting. The last `Selected` change names
    the fiftieth; after `settle` only that view and the two windows' mailbox views are open,
    shown by offering nothing to the others after a further commit;
  - `a_window_closed_twice_changes_nothing_more` (Review Focus 3): `WindowClosed` twice for one
    window gives one `WindowClosed` change, and the other window's views go on receiving.
- [x] **Step 4: The generated sequences.**
  `props::any_sequence_keeps_the_views_and_the_model_in_step`: sequences of up to 40 of {request a
  window, close the n-th window, select the m-th mailbox in
  the n-th window, commit a keyword change}. After each sequence and a `settle`: the view model
  rebuilt from the changes names only views whose outlet the shell was asked for; no
  `ViewFailed`-born failure is set; `stop` returns. 256 cases in the fast group, 10,000 in the
  slow.
- [x] **Step 5:** Run `mise exec -- cargo nextest run --locked $F -p zganda-runtime`; expect
  failures for want of the feature. Implement `testing.rs` and the hooks; run again; expect PASS,
  each test well under 5 s. A test that is not is cut in rows or cases.
- [x] **Step 6: The rules.** `deny.toml` as above; `mise exec -- just deny` passes. Plant: add
  `zganda-store = { path = "../store" }` to `crates/shell/Cargo.toml`; `just deny` must fail.
  Record; revert.
- [x] **Step 7:** `mise exec -- just test`, `just lint`, and `props` under the slow profile.
  Commit: `runtime: test the whole core on a real store`.

---

### Task 9: The command line

**Files:**
- Modify: `crates/cli/src/main.rs` (rewritten), `crates/cli/Cargo.toml` (description;
  dev-dependencies `zganda-runtime` with `testing`, `zganda-testkit`, `tempfile`),
  `crates/cli/tests/slow.rs`

**Interfaces:**
- Consumes: `zganda_runtime::{start, data_directory, Shell, view::Discard}`,
  `zganda_app::{Change, Phase}`.
- Produces: the program's output (Global Constraints, Words).

**Decisions:** The shell of the command line sends each batch of changes into a channel and
gives `Discard` for every outlet. The program folds the changes into a phase and a count of
windows (`WindowOpened` adds one, `WindowClosed` takes one), waits until the phase is not
`Starting` and, when it is `Ready`, until a window is counted, within `PHASE_BOUND`, writes the
two lines, stops the runtime and exits. A failure is `zganda-cli: <message>` on standard error
and a failing status.

- [x] **Step 1: Write the failing unit tests** in `main.rs`:
  `the_changes_fold_into_a_phase_and_a_count` (a list with `Phase(Ready)`, two `WindowOpened` and
  one `WindowClosed` gives ready and 1);
  `each_phase_has_its_word` (the four words); `the_wait_is_bounded` (a zero bound on an empty
  channel gives "no answer within 0 s"); `the_two_lines_are_written` (`phase=no-account\n` then
  `windows=0\n`).
- [x] **Step 2: Rewrite the slow tests.** Each starts `zganda-cli` with `HOME` and
  `XDG_DATA_HOME` set to a temporary directory; the data directory under it is
  `<XDG_DATA_HOME>/zganda` on Linux and `<HOME>/Library/Application Support/zganda` on macOS:
  - `an_empty_data_directory_says_no_account`: the output is the two lines, the status is
    success, and the directory was created with mode 0700 (Review Focus 5);
  - `a_filled_store_says_ready_and_one_window`: the directory filled first with
    `load_fixture(.., 200)` through `zganda_runtime::testing::Store`;
  - `a_relative_xdg_data_home_is_ignored` (Linux only): `XDG_DATA_HOME=relative`; the store is
    made under `<HOME>/.local/share/zganda` (Review Focus 5);
  - `a_data_directory_that_is_a_file_stops_with_one_line`: one line on standard error that starts
    with "zganda-cli: the store could not be opened", a failing status, nothing on standard
    output (Review Focus 1);
  - `a_second_program_is_refused`: the test holds a `Store` on the directory; the program writes
    one line and fails (Review Focus 1);
  - `closed_stdout_exits_cleanly` and `links_no_qt`: kept. `prints_both_fields` and
    `stops_without_its_helper` go.
- [x] **Step 3:** Run the unit tests and, by name, the slow ones; expect failures. Implement;
  run again; expect PASS.
- [x] **Step 4:** `mise exec -- just test`, `just lint`, `just deny`. Commit: `cli: print the phase
  and the windows through the runtime`.
- [x] **Step 5: Ask the developer one question:** whether to push the branch now, without a pull
  request, and run the Windows workflow on it (the first evidence that the store, the runtime
  and `zganda-cli` build and start there), or to leave that run to Task 17. If it runs and
  fails, the fix is a task of its own before Task 10.

---

### Task 10: The shell's models: rows that may be damaged, conversions, attaching again

The models change what they take and gain what the window objects need. The synthetic source
and the page that shows it keep working until Task 14; they are adapted, not removed.

**Files:**
- Create: `crates/shell/src/model/row.rs`, `crates/shell/src/model/convert.rs`
- Modify: `crates/shell/src/model.rs` (the two `mod` lines), `model/message_list.rs`,
  `model/mailbox_tree.rs`, `model/shown_tree.rs`, `model/roles.rs`, `model/tree_roles.rs`,
  `model/record.rs`, and the bridge `mailbox_tree_model.rs` if a method of the tree is declared
  there
- Modify: `crates/shell/src/synthetic/source.rs`, `crates/shell/src/synthetic_views.rs` (what
  they send and how they connect)
- Modify: `crates/shell/qml/MailboxDelegate.qml`, `MessageDelegate.qml` (the new roles)
- Modify: `crates/shell/tests/item_models/{message_list.rs, mailbox_tree.rs, objects.rs}`; create
  `tests/item_models/convert.rs` and name it in `tests/item_models.rs`

**Interfaces:**
- Consumes: `zganda_runtime::view::{ListSent, EagerSent, RecordSent, Fetched, RowFault}`.
- Produces:

  ```rust
  // model/row.rs
  pub struct MessageRow(pub Fetched<Message>);
  /// Implements `Parented<Mailbox>`: a damaged row has no parent.
  pub struct MailboxRow(pub Fetched<Mailbox>);
  // model/convert.rs: one function for each kind, with no decision in it
  pub fn list_arrival(sent: ListSent<Message>) -> Arrival<Message, MessageRow>;
  pub fn eager_diff(sent: EagerSent<Mailbox>) -> EagerDiff<Mailbox, MailboxRow>;
  pub fn record_arrival(sent: RecordSent<Message>) -> RecordArrival<MessageRow>;
  // a count's `AggregateDiff` is what the count object takes already: it has no conversion

  impl qobject::MessageListModel {
      pub fn attach(self: Pin<&mut Self>, inbox: Inbox<ListSent<Message>>,
          requests: Box<dyn RequestSink<Message>>);
      pub fn detach(self: Pin<&mut Self>);
  }
  impl qobject::MailboxTreeModel {
      pub fn attach(self: Pin<&mut Self>, inbox: Inbox<EagerSent<Mailbox>>);
      pub fn detach(self: Pin<&mut Self>);
      pub fn set_selected(self: Pin<&mut Self>, mailbox: Option<Id<Mailbox>>);
      pub fn mailbox_at(&self, row: i32) -> Option<Id<Mailbox>>;
  }
  impl qobject::RecordObject {
      pub fn connect(self: Pin<&mut Self>, inbox: Inbox<RecordSent<Message>>);
  }
  ```

  `attach` replaces `connect` on the two models: there is one way to join a model to a view.

**Decisions:**
- **Each model's inbox carries what the view sends,** and the model converts as it drains. An
  outlet can then give an item back unchanged when the delivery is full.
- **`attach`** empties the model inside one reset (`beginResetModel`, a new state, and for the
  list no row asked for, `endResetModel`), takes the new inbox, drains once, and for the list
  sends the request of what is asked for. **`detach`** empties the model the same way and drops
  the inbox and the request sink.
- **A damaged row:** every role but `damaged` gives the value an empty row would, and `damaged`
  is true. A damaged record is present with empty values. `Role::ALL` and `TreeRole::ALL` grow,
  and `dataChanged` for a row names the new roles too.
- **`set_selected`** keeps the identifier and emits `dataChanged` with the role `selected` alone
  for the row that held the old one and the row that holds the new one, when each is among the
  shown rows. `selected` for a row is whether its identifier is the kept one.
- **A refused request is offered again.** On a refusal `send_request` queues one call of itself
  to the model's own thread, and no second one while that call is queued (a flag). The call
  clears the flag and offers again. It ends when the request is taken or the model is detached.
  The rule "the next drain sends the request again" is removed: the queued call replaces it.
- **The delegates** show a damaged row with a short text through KI18n, "This row could not be
  read" (`@info`), in place of its content, and name it so for assistive technology. The mailbox
  delegate marks the selected row with `Kirigami.Theme.highlightColor` as its background and
  sets `Accessible.selected`; being current stays the focus frame, so the two are shown apart.

- [x] **Step 1: Write the failing trials** (`tests/item_models/`):
  - `convert::a_list_s_diff_and_rows_pass_unchanged`: a `Changed` diff converts to the same diff
    (the plant of SPEC §14 breaks this one); rows keep their identifiers and order; a fault
    stays a fault;
  - `convert::an_eager_diff_keeps_its_rows`; `convert::a_record_is_present_absent_or_damaged`;
  - `tester::message_list::attached_again_it_shows_only_the_new_view`: attached to a view of 100
    rows with ten held, then to one of three rows: the row count is 3 after one reset, and rows
    sent late into the first inbox never appear, under Qt's model tester;
  - `tester::message_list::detached_it_is_empty`;
  - `tester::message_list::a_refused_request_is_offered_again`: a sink that refuses twice then
    takes; after events are processed the sink was offered three times and holds the rows asked
    for, with no further `data` call;
  - `tester::message_list::a_damaged_row_has_empty_roles_and_says_so`;
  - `tester::mailbox_tree::a_change_of_selection_announces_two_rows`: a spy on `dataChanged` sees
    exactly two emissions, each of one row and the role `selected`;
  - `tester::mailbox_tree::a_damaged_mailbox_sits_at_the_top_with_its_children_under_it`;
  - `tester::mailbox_tree::mailbox_at_gives_the_row_s_identifier` (and none for a row outside);
  - `record::a_damaged_record_is_present_and_empty`.
- [x] **Step 2:** Run `mise exec -- cargo nextest run --locked $F -p zganda-shell --test
  item_models`; expect a build failure.
- [x] **Step 3: Implement,** adapting the existing trials and the synthetic source to the sent
  types (its rows become `Ok(..)`, its list items `ListSent`, its tree items `EagerSent`, its
  record items `RecordSent`). `ListsPage.qml` and the QML tests keep passing.
- [x] **Step 4:** Run the trials; expect PASS. Plant: make `send_request` not queue the retry;
  `a_refused_request_is_offered_again` must fail. Plant: make `list_arrival` drop a `Changed`;
  the `convert` trial must fail. Record both in `docs/TESTING.md`; revert.
- [x] **Step 5:** `mise exec -- just test`, `just lint`, and by name the slow QML tests
  `qml::tst_lists` (they run on the adapted source). Commit: `shell: let the models be attached
  again and show a damaged row`.

---

### Task 11: The Qt shell: the root, the windows and the window's QML

Launch the implementer on Opus. After this task the program shows the store; the synthetic page
is no longer in the window but stays in the tree for its tests until Task 14.

**Files:**
- Modify: `crates/shell/Cargo.toml` (`testing = ["zganda-shim/testing",
  "zganda-runtime/testing"]`; the description)
- Create (bridges, in `src/`): `root_object.rs`, `windows_model.rs`, `window_object.rs`, and
  behind `testing` `test_session.rs`
- Create (code): `crates/shell/src/objects.rs` and `objects/{root.rs, windows.rs, window.rs,
  apply.rs, session.rs, write.rs}`; behind `testing`, `testing/session.rs` and `testing/fill.rs`
- Modify: `crates/shell/src/lib.rs` (`pub mod objects;`, `run_asking_for`), `build.rs` (the
  bridges and QML files), `src/testing.rs`
- Delete: `crates/shell/src/object.rs` and its line in `build.rs`
- Create: `crates/shell/qml/ClientWindow.qml`, `StartWindow.qml`; rewrite `qml/Main.qml`
- Rewrite: `crates/shell/tests/qml/tst_window.qml`; create `tests/item_models/objects_shell.rs`
- Modify: `crates/shell/tests/slow.rs` (the program's own trials)
- Modify: `docs/ANALYZER-CONFIG.md` (the new bridges under Generated code)

**Interfaces:**
- Consumes: Tasks 6, 7, 8 and 10.
- Produces:

  ```rust
  // objects/session.rs
  pub(crate) enum ToGui {
      Changes(Vec<Change>),
      Messages(Id<ViewDefinition>, ViewEnd<ListSent<Message>>),
      Mailboxes(Id<ViewDefinition>, ViewEnd<EagerSent<Mailbox>>),
  }
  pub(crate) struct ViewEnd<T> { /* the delivery's inbox, and the cell its wake is set in */ }
  pub struct Session { /* the handle, the root's inbox, the cell the root's wake is set in */ }
  pub fn start(directory: &Path) -> Result<(Runtime, Session), StartError>;
  pub fn put(session: Session);            // on the GUI thread, before the QML is created
  pub(crate) fn take() -> Option<Session>; // by the root object, when QML creates it
  // objects/write.rs
  pub(crate) fn write_if_differs<T: PartialEq>(field: &mut T, value: T) -> bool;
  // objects/apply.rs
  pub(crate) fn apply(root: Pin<&mut qobject::ZgandaRoot>, changes: Vec<Change>);
  ```

  and the objects of the names table. `ZgandaRoot` is `#[qml_element]`, created by QML.
  `WindowsModel` and `ZgandaWindow` are `#[qml_element] #[qml_uncreatable]`.
- Produces, for tests: the QML type `TestSession` with `start(mailboxes: int, messages: int)`,
  `startEmpty()`, `requestWindow()` and `stop()`; and
  `testing::fill::fill(writer: &Writer, mailboxes: u32, messages: u32)`.

**Decisions:**
- **The Qt shell's `Shell`** holds the sending end of one delivery with no bound and a cell for
  its wake. `changes` sends `ToGui::Changes`. `messages` and `mailboxes` each make a delivery of
  `DELIVERY_BOUND`, send its receiving end with the view's identifier, and return an outlet that
  offers with `try_send`. `mailbox`, `message` and `count` return `Discard`. Each comment on
  those three says that nothing can name such a view yet.
- **A wake set later.** A delivery's wake is a `OnceLock` shared by the sending side and the GUI
  thread. The sender calls it when it is set. The GUI thread sets it when the object that drains
  exists (the root when QML creates it, a model when it is attached) and then drains once. Both
  `get` and the one `set` take no lock another thread holds.
- **The hand-over.** `run_asking_for` finds the data directory and starts the runtime before
  the application object exists, so a failure is one line through `report` and no window; it
  then puts the `Session` in a thread-local slot. The root's `initialize` takes it. A root made
  with the slot empty stops the program: "the runtime is started before the window's QML is
  loaded".
- **After the event loop ends** the program destroys the QML engine, then stops the runtime on a
  thread of its own and waits `STOP_BOUND` for it. Past the bound it reports "the store did not
  close within 10 s" and returns a failure.
- **The root** keeps the session, a map from view identifier to the ends not yet attached, and
  the windows model. Its drain takes `DRAIN_SLICE` items, queues itself again when more may
  wait, and after each `Changes` drops every end that no window's pane names.
- **The windows model** owns each `ZgandaWindow` in a `UniquePtr`, in the order of the window
  identifiers. Removing a row ends the removal before the object is dropped.
- **A window** owns its two models and keeps its window identifier, a clone of the handle, and
  the view each model is attached to. `selectMailbox(row)` reads `mailbox_at(row)` and sends
  `Event::MailboxSelected`; a row that names no mailbox sends nothing. `close()` sends
  `Event::WindowClosed`.
- **`apply`** is one `match` over `Change` and one over `WindowChange`, as SPEC §5.9's table. A
  pane is attached only when its view differs from the one attached; the end is taken from the
  root's map, and a view named with no end there stops the program ("a view's outlet arrives
  before the change that names it"). A message list's request sink builds `RowIds` from the
  request's identifiers and calls `handle.rows`; refused, it gives the request back. A selection
  that becomes none detaches the list and clears the tree's selected mailbox.
- **The enums** are converted from `Phase` and `Option<ViewFailure>` by two `const fn`s with no
  wildcard arm; `Phase::Failed(RequestFailure::Store)` is `Failed`.
- **The QML.** `Main.qml` is a `QtObject` that holds a `ZgandaRoot`, an `Instantiator` over
  `root.windows` whose delegate is `ClientWindow` with `required property ZgandaWindow
  windowObject`, and a `StartWindow` that is visible while `root.phase !== ZgandaRoot.Ready`.
  `ClientWindow` is a `Kirigami.ApplicationWindow` with the menu that exists today and the two
  lists of `ListsPage.qml` (the row heights, the `ScrollView`s, the delegates and `ListKeys`),
  bound to `windowObject.mailboxes` and `windowObject.messages`. The row with the record and the
  count is not carried over. `onClosing` accepts the close and calls `windowObject.close()`.
  `StartWindow` is a `Kirigami.ApplicationWindow` with a `Kirigami.PlaceholderMessage` whose
  words follow the phase.
- **`TestSession`** makes a temporary directory, opens a `Store` there through
  `zganda_runtime::testing`, fills it, closes it, starts a session on it and puts it in the
  slot; the test then creates `Main`. Dropping it stops the runtime and removes the directory.
  `fill` puts one account, `mailboxes` mailboxes of which the first has the role inbox, and
  `messages` messages spread over them with the first mailbox holding half, in batches of at
  most `bounds::BATCH_OPERATIONS_MOST`, with entities from `crate::synthetic::rows`.

- [x] **Step 1: Write the failing trials** (`tests/item_models/objects_shell.rs`), each on a
  `TestApplication`, a filled temporary store and a root made by Rust after `put`:
  - `shell::the_phase_becomes_ready_and_a_window_appears`: after events are processed the
    root's phase is `Ready` and the windows model has one row whose `windowObject` is not null;
  - `shell::tester::the_windows_model`: Qt's model tester stays attached while a second window is
    requested and the first is closed;
  - `shell::tester::the_item_models_fed_by_the_store`: the tester on a window's two models while
    the store fills them and a selection moves;
  - `shell::signals::a_change_list_applied_twice_emits_each_signal_once`: `apply` with a phase
    and a pane failure, twice; spies on `phaseChanged` and `mailboxesFailureChanged` each count
    one;
  - `shell::signals::an_equal_failure_emits_nothing`;
  - `shell::a_second_window_shows_its_own_lists`: after `WindowRequested` the model has two rows
    and each window's tree has the mailboxes;
  - `shell::a_switch_empties_the_list_and_fills_it_from_the_new_view`: after `select_mailbox` of
    another row the list's row count is that mailbox's, and a row of the old mailbox asked for
    just before the switch never appears;
  - `shell::an_empty_store_has_no_window`: the phase is `NoAccount` and the model has no row.
- [x] **Step 2: Rewrite `tst_window.qml`:** `test_a_ready_store_shows_one_window_with_its_lists`
  (a `TestSession` of 20 mailboxes and 500 messages; one `ClientWindow` is visible, its mailbox
  list has 20 rows, its message list has rows); `test_an_empty_store_says_no_account` (the
  `StartWindow` is visible with the title "No account" and no `ClientWindow` exists);
  `test_a_second_window_appears_and_one_closes` (after `requestWindow()` two windows; closing
  one by its `close()` leaves one).
- [x] **Step 3:** Run the trials and the QML tests by name; expect build failures. Implement.
  Each new bridge's `mod` line may carry the standing `#[expect]` for the style lints CXX-Qt's
  expansion fires, as `model.rs` has, each listed in `docs/ANALYZER-CONFIG.md`.
- [x] **Step 4: The program's trials** in `tests/slow.rs`, each with `HOME` and `XDG_DATA_HOME`
  temporary: `stops_when_the_store_cannot_be_opened` (the data directory is a file; one line
  that starts with "zganda: the store could not be opened", a failing status, within 10 s)
  (Review Focus 1); `refuses_to_start_without_breeze` kept, with the environment added;
  `stops_without_its_helper` removed, and the helper check with it from `run_asking_for`.
- [x] **Step 5:** Run everything of Steps 1, 2 and 4; expect PASS. Plant: in `apply`, write a
  window's failure without `write_if_differs` and emit always; the signals trial must fail.
  Record; revert.
- [x] **Step 6: Look at it.** `mise exec -- just shot crates/shell/qml/StartWindow.qml` and read
  the image; then start `target/debug/zganda` with `HOME` temporary and confirm that it shows
  "No account" and ends when the window is closed.
- [x] **Step 7:** `mise exec -- just test`, `just lint`, `just build-release`. Commit: `shell:
  show the core's windows from the store`.

---

### Task 12: The window's behaviours and their tests

**Files:**
- Modify: `crates/shell/qml/ClientWindow.qml`, `ListKeys.qml`, `MailboxDelegate.qml`
- Modify: `crates/shell/src/test_session.rs`, `testing/session.rs`
- Modify: `crates/shell/tests/qml/tst_window.qml`, `crates/shell/tests/slow/accessibility.rs`

**Interfaces:**
- Produces, on `TestSession`: `markSeen(message: int)`, `addMessages(count: int)`,
  `removeMessages(count: int)`, `removeMailbox(row: int)`, `holdViews()`, `releaseViews()`,
  `fillViewsQueue()` (offers requests for rows through the handle until one is refused), and
  `startWithTooManyMailboxes()` (10,001 mailboxes, one more than an eager list may hold).

**Decisions:**
- **The keys (D9).** In the mailbox tree, Enter, Return and Space call
  `windowObject.selectMailbox(currentIndex)`; a click on a row does the same and makes it
  current. The arrows, Home, End and the page keys move the cursor as today and select nothing.
  `ListKeys.handle` gains the three keys for a tree and a signal `activated(row: int)`.
- **A failed pane** shows a `Kirigami.PlaceholderMessage` with the words of the pane's failure
  in place of its list; the other pane is untouched.
- **`removeMailbox`** removes the mailbox's messages and then the mailbox, in as many batches as
  the store's rules ask: the store refuses to remove a mailbox that a message still names.
- **A new window has the inbox selected** when the account has one (stage 9), which is how the
  message list has rows in a window whose mailbox pane failed.

- [x] **Step 1: Write the failing tests** in `tst_window.qml`:
  - `test_a_keyword_set_repaints_one_row`: a spy on the message model's `dataChanged`; after
    `markSeen(3)` every emission covers row 3 alone, and that row's delegate shows it read;
  - `test_an_arrow_moves_the_cursor_and_selects_nothing`: Down twice moves `currentIndex`; the
    message list is unchanged and no row but the first is selected;
  - `test_enter_and_space_select_the_row_under_the_cursor`: each selects, the delegate's
    `selected` follows, and the message list shows that mailbox's rows;
  - `test_a_click_selects`;
  - `test_a_switch_shows_no_row_of_the_old_mailbox`;
  - `test_fifty_selections_in_one_turn_end_on_the_last` (Review Focus 2);
  - `test_closing_one_window_leaves_the_other_as_it_was`: two windows, a selection in the
    second; after the first closes the second's selection and first visible row are the same;
  - `test_a_window_closed_as_it_opens_or_twice` (Review Focus 3): `requestWindow()` and a close
    in the same turn, then `close()` twice on one object; one window remains and works;
  - `test_the_selected_mailbox_is_removed` (Review Focus 4): after `removeMailbox` of the
    selected row no row is selected, the message list is empty, and neither failure is set;
  - `test_a_failed_pane_shows_its_message_and_the_other_goes_on`: with
    `startWithTooManyMailboxes()` the mailbox pane shows "Too long to show" and the message list
    still has rows;
  - `test_a_refused_request_arrives_once_the_views_are_let_go`: `holdViews()`,
    `fillViewsQueue()`, then one scroll to rows not held; they are placeholders. After
    `releaseViews()` they load with no further scroll or key.
- [x] **Step 2: Accessibility** (`tests/slow/accessibility.rs`), on the new window: every row of
  both lists has a name and a role; the selected mailbox is reported selected and the row under
  the cursor focused, on two different rows; the `PlaceholderMessage` of a phase and of a failed
  pane is readable. A gap is reported to the developer before anything is changed (rule 20).
- [x] **Step 3:** Run them by name; expect failures. Implement; run again; expect PASS.
- [x] **Step 4:** `mise exec -- just test`, `just lint`. Commit: `shell: select with Enter and
  Space, and show a failed pane`.

---

### Task 13: Stage 6's tests on the store, the million-message store, the scenarios

**Files:**
- Rewrite on a store: `crates/shell/tests/qml/tst_lists.qml`, `tst_million.qml`,
  `crates/shell/tests/measure/tst_measure.qml`
- Modify: `crates/shell/src/test_session.rs`, `testing/session.rs`, `testing/fill.rs`,
  `testing/measure.rs`, `measure_probe.rs`
- Modify: `crates/shell/src/objects/window.rs`, `objects/apply.rs`, `model/message_list.rs`
  (time stamps, under `testing` alone)
- Modify: `justfile` (the comment of `measure-lists`), `.config/nextest.toml` only if a test name
  it filters on changed

**Interfaces:**
- Produces, on `TestSession`: `startMillion()`, `play(perSecond: int)`, `pause()`; in
  `testing::measure`: the hop's samples and the ask-to-arrival time, written to `lists.json`.

**Decisions:**
- **Which tests stay** (SPEC §18):

  | Test | Fate |
  | --- | --- |
  | `tst_lists.qml`, every function but the two below | Rewritten on a `TestSession` and `ClientWindow`; same assertions |
  | `test_the_count_is_written_in_the_locale_s_form` | Goes: no count is on screen; the count object's trials in `item_models/objects.rs` stay |
  | `test_a_page_closed_before_it_is_ready` | Becomes `test_a_window_closed_before_its_rows_arrive` |
  | `tst_million.qml`, all | Rewritten on `startMillion()`; the `while_playing` ones use `play` |
  | `tst_network.qml`, `shot/tst_shot.qml` | Kept; changed only where one names `ListsPage` or `SyntheticViews` |
  | `tst_measure.qml` | Rewritten on `startMillion()` and smaller stores; the scenarios of stage 6 kept, three added |
  | `item_models/{message_list, mailbox_tree, objects}.rs` | Kept (Task 10 adapted them) |
  | `item_models/synthetic.rs` | Goes with the source (Task 14) |

- **The million-message store** is `target/fixtures/shell-million-<stamp>/`, where the stamp is
  `FILL_VERSION` (a constant of `fill.rs`, raised when the filler changes what it writes) and
  the store's schema version. It is current when the file `complete` in it holds the same
  stamp. Otherwise the directory is removed and filled again: one account, 300 mailboxes, a
  million messages in the first, and `complete` written after the store closed. The tests that
  use it run one at a time (`threads-required`, as today) and change only what they put back:
  `play` flips a keyword and flips it back, and adds a message only to remove it.
- **The hop** is timed from `selectMailbox` to the `Selected` change applied, by two time stamps
  under `testing`. **The ask-to-arrival time** is from a list's request being taken by the store
  to the first rows of it drained by that list.
- **The three new scenarios** of `tst_measure.qml`: `test_11_hop` (1,000 selections alternating
  between two mailboxes; the median and the worst); `test_12_switch_to_a_million` (between a
  mailbox of 100 messages and the one of a million, ten times, under the stall detector, with
  the 16 ms budget); `test_13_rows_while_another_list_opens` (two windows; the second selects
  the million mailbox while the first scrolls to rows not held; the ask-to-arrival time).

- [x] **Step 1:** Add `startMillion`, `play`, `pause` and the time stamps; rewrite the three QML
  files as the table says. A function whose assertion cannot hold on a store is reported in the
  ledger with its reason, never dropped quietly.
- [x] **Step 2:** Run `qml::tst_lists` and `qml::tst_million` by name under the slow profile, and
  `mise exec -- just measure-lists`; expect PASS and a `lists.json` with the three new
  scenarios. The first run fills the million-message store; note how long that took.
- [x] **Step 3: The plant.** A 20 ms sleep in `apply`: `qml::tst_million::test_opening` must fail
  under the stall detector. Record in `docs/TESTING.md`; revert.
- [x] **Step 4:** If `test_12` shows a frame over 16 ms, stop as the plan's Stops say.
- [x] **Step 5:** `mise exec -- just test`, `just lint`. Commit: `shell: run the list tests and
  the measurements on the store`.

---

### Task 14: What is removed

Each row of SPEC §5.11. One commit for each crate keeps the gate green between them.

**Files:**
- Delete: `crates/shell/src/synthetic.rs`, `synthetic_views.rs`, `synthetic/source.rs`,
  `crates/shell/qml/ListsPage.qml`, `crates/shell/tests/item_models/synthetic.rs`
- Move: `crates/shell/src/synthetic/rows.rs` to `crates/shell/src/testing/rows.rs`
- Modify: `crates/shell/build.rs`, `src/lib.rs`, `src/testing.rs`, `tests/item_models.rs`
- Modify: `crates/runtime/src/lib.rs` (the placeholder's loop, `RuntimeHandle`, `RuntimeError`,
  the helper's functions and their tests), `crates/runtime/Cargo.toml` (`zganda-engine` out; the
  description), `crates/runtime/tests/slow.rs` (deleted with its `[[test]]` entry if nothing is
  left in it)
- Modify: `crates/engine/src/lib.rs` (`PlaceholderService` and its test out; the module comment
  says the crate holds nothing yet), `crates/engine/Cargo.toml`
- Delete: `crates/app/src/placeholder.rs`, its tests and its snapshot; modify
  `crates/app/src/lib.rs`, `crates/app/Cargo.toml` (`insta` out if nothing else in the crate
  uses it)
- Modify: `deny.toml` (`zganda-engine`'s wrappers become `["zganda-no-dependents"]`, with a
  comment that the runtime returns when the engine has a service), `justfile` (the comment of
  `test-slow` that names `zganda-render`)
- Modify: `README.md`, the crates' descriptions and module comments, `docs/PLATFORMS.md` (the
  row "Where the helper is found" out)

- [x] **Step 1: The shell.** Remove the synthetic source and the page; move the row maker. Run
  `mise exec -- just test` and `just lint`. Commit: `shell: remove the synthetic source`.
- [x] **Step 2: The runtime and the engine.** Remove the placeholder's half of the runtime and
  `PlaceholderService`. Run the gate's test and lint recipes and `just deny`. Commit:
  `runtime: remove the placeholder loop and the helper check`.
- [x] **Step 3: The core.** Remove the placeholder core. `mise exec -- just snapshots` passes (no
  snapshot that no test reads). Commit: `app: remove the placeholder core`.
- [x] **Step 4: The words.** Search and rewrite:
  `rg -n -i placeholder README.md crates/*/Cargo.toml crates/*/src docs/PLATFORMS.md`. A hit that
  remains is Kirigami's `PlaceholderMessage`, a list
  row's placeholder while it loads, or the renderer's own body, which stage 24 replaces; name
  each kind in the ledger. Commit: `docs: say what the program does now`.
- [x] **Step 5: The searches** (recorded for the pull request), each printing nothing:

  ```bash
  rg -n 'PlaceholderService|zganda_app::placeholder|RuntimeHandle|RuntimeError' crates
  rg -n 'helper_path_beside_current_exe|executable_helper|HelperMissing' crates
  rg -n 'SyntheticViews|synthetic_views|synthetic::source|ListsPage|ZgandaShell' crates
  rg -n 'zganda-engine' crates/runtime/Cargo.toml
  ```

---

### Task 15: The benchmark, and the host's records

**Files:**
- Modify: `crates/bench/benches/models.rs` and `benches/models_instructions/` (one benchmark)
- Create: the records in `benchmarks/` (named as the existing ones are)
- Modify: `docs/TESTING.md` (Benchmark records)

- [x] **Step 1:** Add `changed_whole_list_of_a_million`: a `ListState` of a million identifiers
  with the cache full, and one `ListDiff::Changed` that covers every row, applied; in both the
  wall-time and the instruction-count benchmarks, as the file's others are written.
- [x] **Step 2:** `mise exec -- just bench` on the host, on mains power: the wall-time record.
  Ask the `zganda-linux` machine's clone for the instruction counts (`docs/TESTING.md`,
  Benchmark records).
- [x] **Step 3:** `mise exec -- just measure-lists` on the host at `QT_SCALE_FACTOR` 1, 1.5 and
  2; commit the three records. They replace stage 6's as the current ones.
- [x] **Step 4:** Commit: `bench: measure a change of a whole list, and record the host's lists`.
  The Linux amd64 desktop's records are taken in Task 17.

---

### Task 16: The architecture, the umbrella and the records

**Files:**
- Modify: `ARCHITECTURE.md` (every row of SPEC §7's first table), the umbrella (every row of its
  second table)
- Modify: `docs/Async_And_Concurrency.md`, `docs/TESTING.md`, `docs/THREAT-MODEL.md`,
  `docs/PLATFORMS.md`, `docs/REGISTER.md`, `docs/ANALYZER-CONFIG.md`, `README.md`

- [x] **Step 1: `ARCHITECTURE.md` and the umbrella,** rewritten in place to state the current
  design, row by row of SPEC §7; no amendment notes. §19 and §9 take the figures of Task 15,
  and of Task 17 once they exist.
- [x] **Step 2: `docs/Async_And_Concurrency.md`:** the two threads, the inbox, the lookup queue,
  the root's delivery and a view's delivery, each with its bound and what happens when it is
  full.
- [x] **Step 3: `docs/TESTING.md`:** the whole-core test, the tests' stores (the filler, the
  million-message store and how it is found current), this stage's tests in its tables, and the
  count of tests added to each group with their wall time.
- [x] **Step 4: LG-07** (SPEC §10). With `just build-release` built: start `target/release/zganda`
  with `HOME` temporary and the argument `-qmljsdebugger=port:3768`; it must say that QML
  debugging is not enabled and open no port. `rg -n 'QT_QML_DEBUG|qml_debug' crates build-support
  justfile` shows no definition in a release build. Record both in `docs/THREAT-MODEL.md`'s
  checklist, with LI-06 (stage 0's test of a remote address in QML passes unchanged on the new
  files).
- [x] **Step 5: `docs/REGISTER.md`:** the scene graph's float-grid entry, measured again by Task
  13's scenarios; no new entry unless Task 3 made one. `docs/PLATFORMS.md`: the two rows of SPEC
  §13 not yet there (the hop, and what the program does when its last window closes).
- [x] **Step 6:** `mise exec -- just lint` and the document checks of `just ci`. Commit: `docs:
  record the runtime and the shell objects`.

---

### Task 17: Closing

The skill `opening-and-closing-stages`, Closing, one step at a time, on the branch's last
commit. A change of code or tests after a step starts the series again.

- [x] **Step 1: One review of the whole branch** by the `reviewer` (Opus) against the SPEC, this
  plan and `AGENTS.md`; one wave of fixes.
- [x] **Step 2: The planted violations,** each shown again and reverted: the nine rows of SPEC
  §14 (an effect without a performer; a kind of view without an outlet; the conversion that
  drops a `Changed`; a property written without the comparison; the store closed before the
  core's thread has ended; a refused request not offered again; an inbox that waits; the sleep
  in `apply`; the shell on the store and the command line on `dirs`).
- [x] **Step 3:** `fish -c 'just ci'` on the host, once, read to its end.
- [x] **Step 4: Ask the developer one question:** whether to push the branch without a pull
  request, so that the Linux amd64 desktop's session runs, at that commit: the slow group with
  the fuzzer, `just live`, `just snapshots`, `just mutation main`, and `just measure-lists` at
  the three scale factors with `just bench`; and whether to run the Windows workflow on it, if
  Task 9 left that run for now.
- [x] **Step 5:** Read what the desktop's session reports. Each missed mutant is killed by a new
  test or named for the pull request with why it stands. A failure is fixed and the series
  starts again.
- [x] **Step 6: One commit that logs the runs:** the desktop's records in `benchmarks/`, the
  figures in `ARCHITECTURE.md` §19 and §9, the verification log of `docs/TESTING.md`, and the
  checklists of `docs/THREAT-MODEL.md`.
- [x] **Step 7: The evidence for the pull request,** gathered in the ledger: each row of SPEC
  §14's first table with its command and output; the searches of Task 14; the look at the
  window on the host (rule 16); the measurements with their machines.
- [x] **Step 8: Ask the developer one question:** whether to open the pull request and land it
  on green. Its body says briefly what the change does, with no stage, plan, spec, task or AI
  line.
