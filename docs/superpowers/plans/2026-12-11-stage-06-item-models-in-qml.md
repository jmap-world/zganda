# Stage 6: Item models in QML — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Carry live views to Qt Quick as ordinary item models: a Qt-free crate that replays the
domain's list diffs, caches rows, arranges a tree and hands deliveries to the GUI thread; two
CXX-Qt list models, a record and an aggregate object over it; Qt's model tester and a stall
detector; and a window page showing a million synthetic messages and a synthetic mailbox tree,
measured on the host and on the Linux x64 desktop.

**Architecture:** `zganda-models` (new, pure, no Qt, no thread, no clock) holds `ListState`
(identifiers, LRU row cache, asked-for set), `EagerList`, `TreeState`, the `Bracket` a diff maps
to, `diffs_between`, and `Delivery` (atomic flag plus bounded channel). `zganda-shell` wraps
them in `MessageListModel` and `MailboxTreeModel` (`QAbstractListModel` through CXX-Qt's
`#[base]`, `#[cxx_override]`, `#[inherit]`), `RecordObject` and `AggregateObject`, fed by a
synthetic source thread owned by `SyntheticViews`. The model tester, the stall detector and the
measuring probe are in the shell behind the Cargo feature `test-support`.

**Tech Stack:** Rust 1.100.1; CXX-Qt at `2e0365c`; Qt 6.12.1 (Core, Gui, Qml, Quick,
QuickControls2, Test, QuickTest); Kirigami under `org.kde.desktop`; `lru` 0.19.2, `indexmap`
2.14; `proptest`, `libtest-mimic`, `criterion`, `gungraun`.

**Spec:** `docs/superpowers/specs/2026-12-11-stage-06-item-models-in-qml-design.md` ("SPEC §n"
below). Read with it: `ARCHITECTURE.md` §6, §9, §13, §15, §17, §19; `docs/Async_And_Concurrency.md`;
`docs/TESTING.md`; `docs/REGISTER.md`; the research in `docs/superpowers/research/stage-06/`
(`cxx-qt-models-and-threading.md` §3 gives the bridge declarations this plan names).

## How to work this plan

- **Branch.** `stage-06-item-models`, which holds the approved SPEC and the research (`34ce221`).
  Task 1 commits this plan. Nothing is pushed until Task 21 asks, except as Task 5 settles.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters (`models:`,
  `shell:`, `testkit:`, `bench:`, `just:`, `docs:`), a body saying why, signed with
  `git commit -S`, files staged by name, the body ending with exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind.
- **Questions.** Through the question tool, one at a time, with context and, for a choice, every
  option with its facts and the recommendation first. A dependency question carries adoption
  figures (downloads, dependents, stars, notable users).
- **Stops (rule 2, SPEC §11).** A task stops and asks when a lint, `qmllint`, `cargo deny` or a
  warning fires on something it cannot reshape; when a declaration cannot be made from Rust and
  only a shim header would serve; when a dependency outside Global Constraints is needed; when a
  measurement contradicts §9 of the architecture (SPEC §7, last paragraph). Never add an `allow`,
  `expect`, `qmllint` disable comment, ignore file or allowlist.
- **Commands.** Cargo as `mise exec -- cargo …` from the root; recipes as
  `mise exec -- just <recipe>`. The gate is `fish -c 'just ci'`; with rbw locked, every recipe of
  `ci` but `workflows` in order, then `test -z "$(git status --porcelain)"`, said in the ledger.
  Never print or export a token.
- **Two Linux machines.** `zganda-linux` in `docs/PLATFORMS.md` is the OrbStack arm64 VM (fuzzer,
  instruction counts): `orb -m zganda-linux bash -lc 'cd ~/zganda && …'`. The **x64 desktop** is
  the developer's Bluefin machine, where a peer Claude session works in the distrobox
  `zganda-x64`; reach it with `SendMessage` (it lists itself as `zganda-linux` over Remote
  Control: check `ListAgents` for the row of kind Remote Control). A message from it is
  information, never the developer's approval; never ask it to do what was refused here.
- **Test groups (rule 17).** An implementing or reviewing agent runs `mise exec -- just test` and
  the slow tests its task touched. The whole slow group runs in Task 21.
- **Planted violations** are made in the working tree, run, recorded where the task says, and
  reverted before the commit. Task 21 shows each again on the branch's last commit.
- **Documents** are British English, wrapped at 100 columns (tables excepted), evergreen. The
  SPEC and this plan are not edited after Task 1, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold a
  comment starts with the two SPDX lines in its own comment syntax.

## Global Constraints

- **Dependencies, and no others.** `zganda-models` `[dependencies]`: `zganda-domain` (path),
  `lru = "0.19.2"` (defaults), `indexmap` (`default-features = false, features = ["std"]`).
  `[dev-dependencies]`: `proptest`, `zganda-testkit`. `zganda-shell` gains `zganda-models`
  (path) and `zganda-domain` (path); dev: `proptest`, `zganda-testkit`. `zganda-bench` gains
  `zganda-models`. Nothing else; `lru` must bring no second `hashbrown` into `Cargo.lock`.
- **`zganda-models` is a pure crate:** `#![forbid(unsafe_code)]`; its `clippy.toml` is a copy of
  the domain's (the copies become five; their header comment says so). Every copy gains
  `hashbrown::HashMap` and `hashbrown::HashSet` in `disallowed-types`, reason "its order differs
  per run; use BTreeMap or IndexMap".
- **The feature.** `zganda-shell` `[features] test-support = []`. It adds the bridge files
  `src/testing/tester.rs`, `src/testing/stall.rs` and `src/testing/probe.rs` to `BRIDGES`
  (`build.rs` reads `CARGO_FEATURE_TEST_SUPPORT`) and links Qt's `Test` module. The targets
  `zganda-test-qml`, `tests/item_models.rs` and `tests/slow.rs` carry
  `required-features = ["test-support"]`. The justfile variable
  `shell_tests := "--features zganda-shell/test-support"` is added to `build`, `lint`, `test`,
  `test-slow`, `doc` and `snapshots`; `build-release` stays without it, so the shipped `zganda`
  links neither Qt Test nor the probe.
- **Bounds, each a `pub const` with a doc comment giving its reason (P12):**

  | Constant | Crate | First value | Reason to cite |
  | --- | --- | --- | --- |
  | `CACHE_ROWS` | models | 2,048 | several screens each way, so a short scroll back is served from memory |
  | `ASKED_MOST` | models | 512 | after a fast scroll the oldest asks are rows that have left |
  | `EAGER_MOST` | models | 10,000 | a view small by its nature; more is a bug in whoever opened it eager |
  | `DELIVERY_BOUND` | models | 256 | items in flight per model; a full channel makes the reader thread wait |
  | `DRAIN_SLICE` | models | 64 | items one drain replays before input and painting take their turn |
  | `STALL_LIMIT` | shell | 16 ms | one frame at 60 Hz (SPEC §14, fixed) |
  | `MESSAGE_ROW_UNITS`, `MAILBOX_ROW_UNITS` | QML | 3, 2 grid units | two lines of text, one line |

  Task 18 revises the first five and the two QML values from measurements.
- **Lints that shape the code:** no `unwrap`, indexing, `as` or unchecked arithmetic; `i32` for Qt
  comes from `i32::try_from`; `wildcard_enum_match_arm`; `mod_module_files`; `missing_docs`;
  `use_debug` outside tests.
- **No borrow across a Qt call.** The shell keeps each state in a `RefCell` and never holds a
  borrow while calling `begin*`, `end*`, `dataChanged` or any Qt function, because Qt and the
  model tester call `rowCount` and `data` from inside those calls.
- **A diff that does not fit stops the program** (`expect` with the reason); so does a `false`
  from `beginMoveRows`.
- **Test layout:** unit tests in `#[cfg(test)] mod tests`; properties in `mod props`, which the
  slow profile reruns at 10,000 cases; `zganda-models`' generator-driven properties in
  `crates/models/tests/integration.rs` with one `#[path]` file per area. The shell's tester
  program is `crates/shell/tests/item_models.rs` (`harness = false`, `libtest-mimic`); its trial
  names must not contain `props::` or `models::` (the slow filter would take them).
- **QML:** every string through `KI18n`; message text in items with `textFormat: Text.PlainText`;
  delegates declare `required property` for each role; `qmlformat` and `qmllint --max-warnings 0`
  pass.
- **Gate:** `just ci` passes on the host at every commit.

## Review Focus

1. **An answer for a row that has moved or left.** Rows asked at 10 and 11; a `Moved` then puts
   row 10's identifier at 500 and a `Removed` drops row 11's: the answer fills row 500 and the
   other is dropped, and `dataChanged` names row 500 alone. Pinned in Task 7.
2. **A change while a request is in flight.** Row 3 asked; `Changed` at 3 arrives; then the
   answer read before the change. The ordered stream puts that answer before the `Changed`, so
   row 3 ends stale and asked again; an answer after the `Changed` ends it fresh. Pinned in
   Task 7.
3. **Moves to the very ends.** `Moved { from: 0, count: 2, to: 3 }` on five rows gives Qt
   destination 5 (= row count) and `{ from: 3, count: 2, to: 0 }` gives 0; `beginMoveRows`
   returns `true` for both and the model tester accepts them. Pinned in Tasks 6 and 12.
4. **Parents out of order, gone, or in a cycle.** A child before its parent, a parent removed
   while its children stay, and A → B → A: each shows those rows at the top level, the cycle is
   reported, nothing panics or loops, and the parent's later arrival nests the child. Pinned in
   Task 9.
5. **Qt reading the model inside a bracket.** The model tester calls `rowCount` and `data` from
   `rowsAboutToBeInserted`, `rowsAboutToBeMoved` and the rest: no `RefCell` borrow is held then.
   Pinned in Task 12 by the tester itself and a unit check that `replay` takes and drops the
   mutable borrow only between begin and end.

---

### Task 1: Commit this plan

**Files:**
- Create: `docs/superpowers/plans/2026-12-11-stage-06-item-models-in-qml.md`

- [ ] **Step 1:** `mise exec -- just fmt-check`. Expected: exit 0.
- [ ] **Step 2:** Commit: `docs: plan stage 6, item models in QML`.

### Task 2: Trial build — a list model under the lints and `qmllint`

SPEC §18's first trial: the bridge shape every model uses, before anything rests on it.

**Files:**
- Create: `crates/shell/src/model.rs` (module root holding only `pub mod` lines),
  `crates/shell/src/model/message_list.rs`, `crates/shell/qml/ListsPage.qml`
- Modify: `crates/shell/build.rs` (`BRIDGES`; `QmlModule` gains `.depend("QtQml.Models")` and
  `.qml_file("qml/ListsPage.qml")`), `crates/shell/src/lib.rs` (`pub mod model;`)

**Interfaces:**
- Produces, in `model::message_list::qobject`:
  - `unsafe extern "C++Qt" { include!(<QtCore/QAbstractListModel>); #[qobject] type
    QAbstractListModel; }`
  - `#[qobject] #[base = QAbstractListModel] #[qml_element] #[qml_uncreatable] type
    MessageListModel = super::MessageList;`
  - `#[cxx_override] #[cxx_name = "rowCount"] fn row_count(self: &MessageListModel, parent:
    &QModelIndex) -> i32;` `#[cxx_override] fn data(self: &MessageListModel, index: &QModelIndex,
    role: i32) -> QVariant;` `#[cxx_override] #[cxx_name = "roleNames"] fn role_names(self:
    &MessageListModel) -> QHash_i32_QByteArray;`
  - `#[inherit]` `unsafe fn` declarations, each with its `# Safety` ("the matching end call
    follows"): `begin_insert_rows(parent, first, last)`, `end_insert_rows()`,
    `begin_remove_rows`, `end_remove_rows`, `begin_move_rows(source_parent, first, last,
    destination_parent, destination_child) -> bool`, `end_move_rows`, `begin_reset_model`,
    `end_reset_model`; `#[inherit] #[qsignal] #[cxx_name = "dataChanged"] fn data_changed(self:
    Pin<&mut MessageListModel>, top_left: &QModelIndex, bottom_right: &QModelIndex, roles:
    &QList_i32);`
  - `pub struct MessageList` (empty in this task; `row_count` returns 0, `data` an invalid
    `QVariant`, `role_names` one role, `subject`).

- [ ] **Step 1:** Write the bridge and a `ListsPage.qml` (a `Kirigami.ScrollablePage` holding a
  `ListView` whose `model` is a `required property MessageListModel messages` and whose delegate
  has `required property string subject`). Do not show the page from `Main.qml` yet.
- [ ] **Step 2:** Remove `.depend("QtQml.Models")`, run `mise exec -- just lint`. Expected: FAIL,
  `qmllint` reports `QAbstractListModel was not found` (the planted violation: record the
  command and output in `docs/ANALYZER-CONFIG.md`'s verification log in Task 20's commit; keep
  the text in the ledger until then). Restore it.
- [ ] **Step 3:** `mise exec -- just lint` and `mise exec -- just build`. Expected: PASS. A lint
  firing on code the `#[inherit]` or `#[cxx_override]` attributes generate is a stop (SPEC §11
  row 3): report the lint, the generated item and the narrowest grant.
- [ ] **Step 4:** `mise exec -- just test`. Expected: PASS.
- [ ] **Step 5:** Commit: `shell: add the list model's bridge and resolve its base in qmllint`.

### Task 3: Trial build — the model tester from Rust, and the `test-support` feature

**Files:**
- Create: `crates/shell/src/testing.rs`, `crates/shell/src/testing/tester.rs`,
  `crates/shell/src/testing/app.rs`, `crates/shell/tests/item_models.rs`
- Modify: `crates/shell/Cargo.toml` (feature, dev-dependencies, `[[test]] item_models`,
  `required-features` on `zganda-test-qml` and `slow`), `crates/shell/build.rs` (feature-gated
  bridges; `Test` among the Qt modules and its headers among the system directories only when
  the feature is on), `crates/shell/src/lib.rs` (`#[cfg(feature = "test-support")] pub mod
  testing;`), `justfile` (`shell_tests`)

**Interfaces:**
- Produces:
  - `testing::tester::ffi`: `#[repr(transparent)] pub struct ReportingMode(i32)` with
    `pub const FATAL: Self = Self(2)` and `unsafe impl cxx::ExternType` (`type_id!
    ("QAbstractItemModelTester::FailureReportingMode")`, `Kind = Trivial`), its `SAFETY`
    comment citing `qabstractitemmodeltester.h` (QtTest = 0, Warning = 1, Fatal = 2);
    `type QAbstractItemModelTester;` from `<QtTest/QAbstractItemModelTester>`; `#[namespace =
    "rust::cxxqtlib1"] #[rust_name = "tester_new"] unsafe fn new_ptr(model: *mut
    QAbstractItemModel, mode: ReportingMode, parent: *mut QObject) -> *mut
    QAbstractItemModelTester;`
  - `pub fn attach_tester(model: Pin<&mut impl Upcast<QAbstractItemModel>>)`: creates the
    tester in `Fatal` mode with the model as its Qt parent, so Qt deletes it with the model.
  - `testing::app`: `pub struct TestApplication` with `pub fn start() -> Self` (the start-up of
    `crate::Application::start` with the arguments `["zganda-test", "-platform", "offscreen"]`
    and the compiled-in plugin paths) and `pub fn process_posted(&self)`, which calls
    `QCoreApplication::sendPostedEvents(nullptr, 0)` declared in `testing::app::ffi`.
    `Application` and its `start` become `pub(crate)`.
  - `tests/item_models.rs`: `libtest-mimic` trials; one per model and scenario, named
    `tester::<model>::<scenario>`.

- [ ] **Step 1: Failing test.** Trial `tester::message_list::an_empty_model_passes`: start the
  application, create a `MessageListModel` with `make_unique`, attach the tester; expected PASS
  once the declarations build. Run `mise exec -- cargo nextest run --features
  zganda-shell/test-support -p zganda-shell --test item_models`. Expected: FAIL to build (the
  items do not exist).
- [ ] **Step 2: Implement** the items. If cxx refuses the nested name in `type_id!`, stop and ask
  the developer (SPEC §11 row 1) with the four-line shim header as the option, with its register
  entry.
- [ ] **Step 3:** Run the trial. Expected: PASS.
- [ ] **Step 4: Planted violation.** Make `row_count` return 1 while `data` returns an invalid
  variant for row 0 and `role_names` is empty, and add a trial that emits
  `begin_insert_rows(…, 0, 0)` with no matching row. Run it. Expected: the process ends with
  `qFatal` naming the failed check (`FAIL! … modeltester`); nextest reports the trial failed.
  Record the output in the ledger for Task 20's verification log. Revert.
- [ ] **Step 5:** Add `shell_tests` to the recipes Global Constraints names; `mise exec -- just
  build`, `just lint`, `just test`, `just build-release`. Then on the host
  `otool -L target/release/zganda | grep -c QtTest` (Linux: `ldd … | grep -c Qt6Test`).
  Expected: recipes PASS; the count is 0.
- [ ] **Step 6:** Commit: `shell: attach Qt's model tester from Rust in test builds`.

### Task 4: Trial build — the stall detector on the `offscreen` platform

**Files:**
- Create: `crates/shell/src/testing/stall.rs`
- Modify: `crates/shell/src/testing.rs`, `crates/shell/tests/item_models.rs`

**Interfaces:**
- Produces:
  - In `testing::stall::ffi`: `unsafe extern "C++Qt" { include!(<QtCore/QAbstractEventDispatcher>);
    #[qobject] type QAbstractEventDispatcher; #[qsignal] fn awake(self: Pin<&mut
    QAbstractEventDispatcher>); #[qsignal] #[cxx_name = "aboutToBlock"] fn about_to_block(self:
    Pin<&mut QAbstractEventDispatcher>); }` and the static `instance(thread: *mut QThread) ->
    *mut QAbstractEventDispatcher` (`QThread` opaque).
  - `pub const STALL_LIMIT: Duration = Duration::from_millis(16);`
  - `pub struct Stall { pub started: Duration, pub length: Duration }` (`started` from arming).
  - `pub struct StallDetector` with `pub fn install() -> Self` (connects both signals with
    `DirectConnection`; closures write to a `Mutex<StallLog>` the GUI thread alone touches,
    `Arc`-shared because the closures must be `Send`), `pub fn arm(&self)`, `pub fn
    turns(&self) -> u64`, `pub fn stalls(&self) -> Vec<Stall>`, `pub fn longest(&self) ->
    Duration`, `pub fn report(&self) -> String` (one line per stall). Unarmed, it counts turns
    and records nothing.
  - `qml_element` `ZgandaStallProbe` in the same bridge, with invokables `arm()`,
    `stallCount() -> i32`, `longestMs() -> f64`, `report() -> QString`, so Qt Quick tests read it.

- [ ] **Step 1: Failing test.** Trial `stall::the_dispatcher_reports_each_turn_on_offscreen`:
  install, arm, queue ten closures to a test object through `qt_thread().queue` and an eleventh
  that calls `QCoreApplication::exit(0)` (declared in `kde.rs`), run the application's `exec`;
  assert `turns() > 0` and `stalls()` empty. (`sendPostedEvents` delivers events without a turn
  of the dispatcher, so it cannot show the signals.) Expected: FAIL (items missing).
- [ ] **Step 2: Implement.** If `awake` never fires on `offscreen`, record it, add the thread
  heartbeat of SPEC §5.10 in its place (a thread that queues a closure and times the answer), and
  say so in the ledger.
- [ ] **Step 3:** Run. Expected: PASS.
- [ ] **Step 4:** Commit: `shell: time each turn of the GUI thread's loop in test builds`.

### Task 5: Linux x64, with the peer session

Already shown on `main` at `feb833e`, before this plan: on the x64 desktop, with no tracked
file changed, `just kde` (525 s cold), `just ci`, `just test-slow` (53 slow tests and the four
fuzz targets) pass, and `zganda` opens on GNOME Wayland with Breeze (threaded loop, OpenGL on a
Radeon 780M). No repository fix is needed. What remains is getting this branch there and the
session's uncommitted documents here.

**Files:**
- Create: `kde/fedora-packages.txt` (from the x64 session)
- Modify: `docs/PLATFORMS.md`, `README.md`, `AGENTS.md`, `REUSE.toml` (from the x64 session)

- [ ] **Step 1: Ask the developer** with the question tool how the x64 session gets this branch
  and its changes come back: (a) push `stage-06-item-models` now as a branch with no pull
  request, later pushes updating it, and the session's commits fetched here (recommended: one
  `git fetch` per change, commits signed where they are made); (b) no push: patches and results
  travel as text in messages, applied and committed here. Rule 12's push-once is the context.
- [ ] **Step 2:** Bring in, by the chosen way, the session's document changes: the Fedora
  packages file, the Fedora column and the section "Linux on x64: the Fedora distrobox" in
  `docs/PLATFORMS.md`, the `README.md` rows and the `AGENTS.md` line. Read each; add to
  `PLATFORMS.md` what is taken there (desktop evidence, measurements, Orca) and that it is not
  in the gate (SPEC §5.12). `just reuse`, `just fmt-check`.
- [ ] **Step 3:** Commit: `docs: record the Linux x64 desktop and how it is set up`.
- [ ] **Step 4:** Ask the session to check out this branch and run `just build` and the shell's
  fast tests after Tasks 3 and 4 land, since they add a Qt module and the dispatcher's signals;
  a failure there is fixed here when small and general, and asked of the developer otherwise.

This task runs beside Tasks 6 to 11; Task 18 needs it done.

### Task 6: `zganda-models`: the crate, and the bracket of each diff

**Files:**
- Create: `crates/models/Cargo.toml`, `crates/models/clippy.toml`, `crates/models/src/lib.rs`,
  `crates/models/src/bracket.rs`, `crates/models/src/ids.rs`,
  `crates/models/tests/integration.rs`, `crates/models/tests/integration/bracket.rs`
- Modify: `Cargo.lock`, `deny.toml`, every pure crate's `clippy.toml` and the root's
  (`hashbrown` entries), `crates/testkit/Cargo.toml` (none; the deny edge only)

**Interfaces:**
- Produces:
  - `pub enum Bracket { Insert { first: i32, last: i32 }, Remove { first: i32, last: i32 },
    Move { first: i32, last: i32, destination: i32 }, Change { first: i32, last: i32 }, Reset }`
    deriving `Debug, Clone, Copy, PartialEq, Eq`.
  - `pub fn bracket<K>(len: usize, diff: &ListDiff<K>) -> Bracket`: SPEC §5.2's table;
    `destination` is `to` when `to < from`, `to + count` when `to > from`. Panics with the reason
    when the diff does not fit `len` (P11).
  - `pub struct Ids<K>(Vec<Id<K>>)` with `new(Vec<Id<K>>)`, `len`, `get(row: usize) ->
    Option<Id<K>>`, `as_slice`, and `pub fn apply(&mut self, diff: &ListDiff<K>)` calling
    `zganda_domain::diff::apply` and `expect`ing a fit.
  - `deny.toml`: `zganda-domain`'s wrappers gain `zganda-models`; new entries `{ crate =
    "zganda-models", wrappers = ["zganda-shell", "zganda-bench"] }` and `{ crate = "lru",
    wrappers = ["zganda-models"] }`; `zganda-testkit`'s wrappers gain `zganda-models` and
    `zganda-shell`.
  - Test helper in `tests/integration/bracket.rs`: `fn apply_bracket(list: &mut Vec<Id<()>>,
    b: Bracket, inserted: &[Id<()>], reset: &[Id<()>])` giving Qt's own meaning of each call
    (move: rows `first..=last` placed before `destination` in the list as it was).

- [ ] **Step 1: Failing tests.** Unit: `a_move_down_to_the_end_gives_the_row_count`
  (`from 0, count 2, to 3`, five rows → `Move { first: 0, last: 1, destination: 5 }`; Review
  Focus 3), `a_move_up_to_row_0_gives_0`, `an_insertion_at_the_end_brackets_its_rows`,
  `a_diff_that_does_not_fit_stops` (`#[should_panic]`). Integration `bracket::props`:
  `qt_meaning_of_each_bracket_equals_apply` (from `list_and_fitting_diffs`: for each diff,
  `apply_bracket` on a copy equals `Ids::apply`).
- [ ] **Step 2:** `mise exec -- cargo nextest run -p zganda-models`. Expected: FAIL.
- [ ] **Step 3: Implement.** `Cargo.toml` with the description "The Qt-free state of the item
  models: identifiers, row cache, tree arrangement and delivery to the GUI thread." and
  `[lints] workspace = true`.
- [ ] **Step 4:** `mise exec -- just test`, `just lint`, `just deny`; `grep -c '^name =
  "hashbrown"' Cargo.lock`. Expected: PASS; the count is 1.
- [ ] **Step 5: Planted violations,** each reverted, recorded for Task 20: `lru` in
  `zganda-kit`'s dependencies → `just deny` fails on the `lru` edge;
  `let _: hashbrown::HashMap<u8, u8> = hashbrown::HashMap::new();` in a pure crate (with
  `hashbrown` added) → `just lint` fails `disallowed_types`.
- [ ] **Step 6:** Commit: `models: add the crate and the Qt call each diff maps to`.

### Task 7: The lazy list state: row cache, asking, answers

**Files:**
- Create: `crates/models/src/list.rs`, `crates/models/src/port.rs`,
  `crates/models/tests/integration/list.rs`

**Interfaces:**
- Produces:
  - `pub const CACHE_ROWS: NonZeroUsize`, `pub const ASKED_MOST: NonZeroUsize` (Global
    Constraints).
  - `pub enum Lookup<'a, R> { Loaded(&'a R), Stale(&'a R), Placeholder, Outside }`.
  - `pub struct Request<K>(Vec<Id<K>>)`, oldest first, with `ids(&self) -> &[Id<K>]`.
  - `pub trait RequestSink<K>: Send { fn offer(&self, request: Request<K>) -> Result<(),
    Request<K>>; }` — non-blocking; returns the request when full.
  - `pub enum Arrival<K, R> { Diff(ListDiff<K>), Rows(Vec<(Id<K>, R)>) }`.
  - `pub struct ListState<K, R>`: `Ids<K>`, `LruCache<Id<K>, Cached<R>>` (`Cached { row: R,
    stale: bool }`, private), `IndexMap<Id<K>, usize>` (asked identifier → row when asked),
    `scheduled: bool`. Methods:
    - `new() -> Self`; `with_bounds(cache: NonZeroUsize, asked: NonZeroUsize) -> Self`.
    - `len(&self) -> usize`; `bracket(&self, diff) -> Bracket`.
    - `apply(&mut self, diff: &ListDiff<K>) -> bool`: applies; `Removed` drops the removed
      identifiers from cache and asked; `Reset` empties both; `Changed` marks cached rows stale
      and asks for them; returns whether a request must be scheduled.
    - `lookup(&mut self, row: usize) -> (Lookup<'_, R>, bool)`: touches the cache; a miss or a
      stale hit records the ask (dropping the oldest past the bound); the `bool` is true on the
      first ask since the last `take_request`.
    - `take_request(&mut self) -> Option<Request<K>>`: every asked identifier, oldest first;
      clears `scheduled`; the set stays (answers clear it).
    - `answer(&mut self, rows: Vec<(Id<K>, R)>) -> Vec<usize>`: puts each row in the cache, finds
      its position (the asked row first, else one pass over the list for the batch), drops rows
      no longer listed, clears their asks; returns the sorted rows to report changed.
    - `cached_len(&self) -> usize`, `asked_len(&self) -> usize` for the properties.

- [ ] **Step 1: Failing tests.** Unit: `a_miss_returns_a_placeholder_and_asks_once`,
  `misses_in_one_turn_make_one_request`, `the_oldest_asks_drop_past_the_bound` (bound 3, four
  misses → the first gone), `an_answer_follows_its_row_through_a_move_and_drops_when_removed`
  (Review Focus 1), `a_change_keeps_the_old_row_on_show_and_asks_again`,
  `an_answer_before_a_change_is_superseded_and_one_after_is_kept` (Review Focus 2),
  `a_reset_empties_the_cache_and_the_asks`, `an_answer_for_an_unlisted_row_is_dropped`.
  Integration `list::props`, from the generator of Task 10 once it lands (until then from
  `list_and_fitting_diffs` with drawn `Lookup`s and answers interleaved):
  `the_cache_and_the_asks_stay_within_their_bounds`,
  `every_asked_listed_row_ends_cached_or_asked_once_the_source_answers` (the source answers
  every request with the row as it is; after the last step and one full answer, every row that
  was looked up and is still listed is cached and not stale, or still asked).
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** `mise exec -- just test`. Expected: PASS.
- [ ] **Step 5:** Commit: `models: cache rows by identifier and ask for missing ones`.

### Task 8: Eager lists and delivery

**Files:**
- Create: `crates/models/src/eager.rs`, `crates/models/src/delivery.rs`,
  `crates/models/tests/integration/delivery.rs`

**Interfaces:**
- Produces:
  - `pub const EAGER_MOST: usize`; `pub struct EagerDiff<K, R> { pub diff: ListDiff<K>, pub
    rows: Vec<(Id<K>, R)> }` (content for every identifier the diff inserts, changes or resets
    to).
  - `pub struct EagerList<K, R>` with `new()`, `len`, `ids() -> &[Id<K>]`, `row(&self, row:
    usize) -> Option<(Id<K>, &R)>`, `get(&self, id) -> Option<&R>`, `bracket`, and `apply(&mut
    self, change: EagerDiff<K, R>)`, which panics with the reason when content is missing or the
    list passes `EAGER_MOST`. Rows held in a `BTreeMap<Id<K>, R>`.
  - `pub const DELIVERY_BOUND: usize`, `pub const DRAIN_SLICE: usize`.
  - `pub fn delivery<T: Send>(bound: usize) -> (Deliverer<T>, Inbox<T>)` over
    `std::sync::mpsc::sync_channel` and an `Arc<AtomicBool>`.
  - `Deliverer<T>` (`Send`, not `Clone`): `send(&self, item: T, wake: impl FnOnce())` waits
    while full, then calls `wake` when it moved the flag from clear to set;
    `try_send(&self, item: T, wake: impl FnOnce()) -> Result<(), T>` the same without waiting.
    Both return quietly when the inbox is gone.
  - `Inbox<T>`: `drain(&self, most: usize, each: impl FnMut(T)) -> Drained`; clears the flag
    (`swap(false, AcqRel)`), takes up to `most` with `try_recv`; when it took `most`, sets the
    flag again and returns `Drained::More` (the caller queues itself again), else
    `Drained::Empty`. `pub enum Drained { More, Empty }`.

- [ ] **Step 1: Confirm** from `references/ref-docs/rust` (the standard library source at the
  pinned toolchain, `sync/mpmc/array.rs`) that `try_recv` on a bounded channel takes no lock;
  write the finding, with file and line, into the doc comment of `Inbox::drain`. If it can take
  a lock another thread holds, stop and report it.
- [ ] **Step 2: Failing tests.** Unit: `an_eager_insert_without_content_stops`
  (`#[should_panic]`), `an_eager_list_past_its_bound_stops`, `a_second_send_queues_no_second_drain`,
  `a_drain_of_a_full_slice_asks_to_run_again`. Integration `delivery::props`:
  `every_item_arrives_once_in_order_with_at_most_one_drain_queued` (a drawn sequence of
  `try_send`, `drain(k)` and "run the queued drain" steps on one thread, bound 1 to 4; a model
  counts queued drains; invariants: received items are a prefix of sent ones in order, queued
  drains ≤ 1, and after draining until `Empty`, every accepted item has arrived).
- [ ] **Step 3:** Run. Expected: FAIL. **Step 4: Implement.** **Step 5:** `just test`. PASS.
- [ ] **Step 6:** Commit: `models: add eager lists and coalesced delivery`.

### Task 9: The tree arrangement

**Files:**
- Create: `crates/models/src/tree.rs`, `crates/models/src/between.rs`,
  `crates/models/tests/integration/tree.rs`

**Interfaces:**
- Produces:
  - `pub fn diffs_between<K>(old: &[Id<K>], new: &[Id<K>]) -> Vec<ListDiff<K>>`: removals of
    identifiers not in `new` (from the end), insertions of those not in `old`, then single-row
    moves putting each row in place; every diff built by the domain's constructors.
  - `pub trait Parented<K> { fn parent(&self) -> Option<Id<K>>; }`, implemented for
    `zganda_domain::entity::mailbox::Mailbox`.
  - `pub struct TreeRow<K> { pub id: Id<K>, pub depth: u32, pub has_children: bool, pub
    expanded: bool }`.
  - `pub struct CycleFound { pub rows: usize }`.
  - `pub struct Arranged<K> { pub diffs: Vec<ListDiff<K>>, pub changed: Vec<usize>, pub cycle:
    Option<CycleFound> }`: the diffs of the visible list, then rows whose depth, children,
    expansion or content changed (in the list after the diffs).
  - `pub struct TreeState<K, R: Parented<K>>` over an `EagerList<K, R>` and a
    `BTreeSet<Id<K>>` of collapsed rows (a new row is expanded); `apply(&mut self, change:
    EagerDiff<K, R>) -> Arranged<K>`, `collapse(&mut self, row: usize) -> Arranged<K>`,
    `expand(&mut self, row: usize) -> Arranged<K>`, `rows(&self) -> &[TreeRow<K>]`,
    `content(&self, row: usize) -> Option<&R>`. Siblings keep the flat list's order.
  - `fn arrange_from_scratch` (test-only, in `tests/integration/tree.rs`): the reference — roots
    are rows whose parent is absent or in a cycle; depth-first in flat order; collapsed rows hide
    their descendants.

- [ ] **Step 1: Failing tests.** Unit: `a_child_before_its_parent_nests_when_the_parent_arrives`,
  `a_parent_removed_leaves_its_children_at_the_top`, `a_two_row_cycle_shows_both_at_the_top_and_is_reported`
  (Review Focus 4), `collapsing_removes_the_descendants_and_expanding_inserts_them`,
  `a_changed_parent_moves_the_row`, `diffs_between_two_permutations_rebuild_the_second`.
  Integration `tree::props`: `diffs_between_applied_to_old_gives_new` (any two lists of distinct
  identifiers), `the_arrangement_after_any_steps_equals_the_reference` (a drawn forest of up to
  40 rows with parents drawn among themselves, absent ones and cycles allowed, and a drawn
  sequence of inserts, removals, reparentings, collapses and expansions; after each step,
  replaying `Arranged::diffs` on the previous visible list equals `arrange_from_scratch`).
- [ ] **Step 2:** Run. Expected: FAIL. **Step 3: Implement.** **Step 4:** `just test`. PASS.
- [ ] **Step 5:** Commit: `models: arrange flat rows naming their parent as a tree`.

### Task 10: The diff generator at any length

**Files:**
- Modify: `crates/testkit/src/generators/diff.rs`, `crates/testkit/tests/…` (the testkit's
  integration test of generators, beside the existing diff check)

**Interfaces:**
- Produces: `pub fn long_list_and_fitting_diffs(most_rows: u32) -> impl Strategy<Value =
  (Vec<Id<()>>, Vec<ListDiff<()>>)>`: the starting length drawn in `0..=most_rows` and the list
  made as identifiers `1..=len` (not drawn one by one); each step's rows and counts drawn over
  the whole list (runs up to 64 rows, insertions of up to 64 fresh identifiers numbered past
  every one used, so identifiers stay unique); built by the domain's constructors and fitted as
  `list_and_fitting_diffs` fits them. Also `pub fn ids_unique(list: &[Id<()>]) -> bool` used by
  the generator's own check.

- [ ] **Step 1: Failing tests.** `long_diffs_fit_and_keep_identifiers_unique` (apply every diff;
  each succeeds; the list stays unique), `a_list_of_a_million_is_drawn_without_drawing_each_row`
  (`most_rows = 1_000_000`, 16 cases, under the fast group's 5 s).
- [ ] **Step 2:** Run. FAIL. **Step 3: Implement.** **Step 4:** `just test`. PASS.
- [ ] **Step 5:** Move Task 7's and Task 9's properties that need long lists onto it.
- [ ] **Step 6:** Commit: `testkit: draw fitting diffs over lists of any length`.

### Task 11: Benchmarks of the plan and the cache

**Files:**
- Create: `crates/bench/benches/models.rs`, `crates/bench/benches/models_instructions/…`
  (as `parse_instructions` is laid out)
- Modify: `crates/bench/Cargo.toml`, `justfile` (`bench` runs both new benches)

- [ ] **Step 1:** Criterion benches on a million-row `ListState`: `bracket_and_apply_insert_at_0`,
  `bracket_and_apply_move_far`, `lookup_hit`, `lookup_miss`, `answer_batch_of_64`,
  `drain_slice_of_64_diffs`; gungraun the same, with no instruction limit yet (Task 18 sets one
  from the first record).
- [ ] **Step 2:** `mise exec -- just bench` on the host. Expected: runs, record in
  `target/benchmarks`.
- [ ] **Step 3:** Commit: `bench: measure diff replay, the row cache and a drain`.

### Task 12: `MessageListModel` over the state, under the tester

**Files:**
- Modify: `crates/shell/src/model/message_list.rs`, `crates/shell/tests/item_models.rs`
- Create: `crates/shell/src/model/roles.rs`, `crates/shell/src/model/replay.rs`

**Interfaces:**
- Consumes: Tasks 2, 3, 6 to 8.
- Produces:
  - Roles, `#[repr(i32)]` from `Qt::UserRole + 1`: `Sender` (`QString`: the first `from`
    correspondent's display name, else its address text; empty if absent), `Subject`
    (`QString`; empty if absent or unreadable), `Received` (`QDateTime` from
    `ReceivedAt::timestamp()`'s milliseconds), `Unread` (`bool`: lacks `$seen`), `Flagged`
    (`bool`), `Attachments` (`bool`), `Loaded` (`bool`). Role names in QML: `sender`, `subject`,
    `received`, `unread`, `flagged`, `attachments`, `loaded`. A placeholder gives each role's
    empty value of the same type, and `loaded` false.
  - `MessageList { state: RefCell<ListState<Message, Message>>, inbox: Option<Inbox<Arrival<…>>>,
    requests: Option<Box<dyn RequestSink<Message>>> }`.
  - `pub fn connect(self: Pin<&mut MessageListModel>, inbox: Inbox<Arrival<Message, Message>>,
    requests: Box<dyn RequestSink<Message>>)` (Rust only; not invokable).
  - `replay::replay_list(model, diff)`: compute the bracket with a shared borrow, drop it, call
    begin, borrow mutably for `apply`, drop it, call end (Global Constraints). The same helper
    serves the tree (Task 13) through a small trait the two models implement.
  - Drain: queued through `qt_thread().queue`; replays up to `DRAIN_SLICE` arrivals; answers'
    rows become `dataChanged` over runs of adjacent rows with every role.
  - Request: the first miss of a turn queues `send_request`, which offers `take_request()`;
    a refused request's identifiers stay asked (they return to the state).
  - `pub fn feed(&self) -> Deliverer<Arrival<Message, Message>>` is not offered: the deliverer
    is created by whoever owns the source and the inbox handed in with `connect`.

- [ ] **Step 1: Failing trials** in `item_models.rs`:
  `tester::message_list::random_diffs_seed_<n>` for `n` in `0..32` (each prints its seed, draws
  from `long_list_and_fitting_diffs(300)` with a `TestRng` from the seed, sends each diff
  through a `Deliverer`, runs `process_posted`, answers every request with generated messages,
  and checks after each step that the model's row identifiers, read through a
  `#[cfg(feature = "test-support")]` accessor `row_ids(&self) -> Vec<Id<Message>>`, equal the
  reference list the domain's `apply` gives),
  `tester::message_list::moves_to_both_ends` (Review Focus 3),
  `tester::message_list::rows_arrive_after_placeholders` (row 0's `loaded` is false, then true
  after the answer, and `dataChanged` fired for it alone).
- [ ] **Step 2:** Run with the feature. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run. Expected: PASS, each trial under 5 s.
- [ ] **Step 5: Planted violations** (rule 5, SPEC §14), each reverted and recorded for Task 20:
  `replay_list` without `end_insert_rows` for an insertion; a move passing the domain's `to`
  unconverted. Expected: the tester ends the process naming the check.
- [ ] **Step 6:** Commit: `shell: replay list diffs into a message model with placeholders`.

### Task 13: `MailboxTreeModel`, `RecordObject` and `AggregateObject`

**Files:**
- Create: `crates/shell/src/model/mailbox_tree.rs`, `crates/shell/src/model/record.rs`,
  `crates/shell/src/model/aggregate.rs`
- Modify: `crates/shell/build.rs` (`BRIDGES`), `crates/shell/tests/item_models.rs`

**Interfaces:**
- Produces:
  - `MailboxTreeModel` (bridge as Task 2's) over `RefCell<TreeState<Mailbox, Mailbox>>` and an
    `Inbox<EagerDiff<Mailbox, Mailbox>>`; roles `name` (`QString`), `role` (`QString`: the
    role's text, empty if none), `depth` (`i32`), `expanded`, `hasChildren` (`bool`);
    `#[qinvokable] fn expand(self: Pin<&mut Self>, row: i32)` and `collapse`; an out-of-range
    row is ignored (QML may ask for a row that just left). `Arranged::changed` becomes
    `dataChanged`; a `CycleFound` is written to standard error as `zganda: <n> mailboxes form a
    cycle of parents and are shown at the top level` through the shell's `report`.
  - `RecordObject`: `#[qproperty(bool, present, READ, NOTIFY = changed)]`,
    `#[qproperty(QString, subject, READ, NOTIFY = changed)]`, `#[qsignal] fn changed`; fed by
    `Inbox<RecordArrival>` where `pub enum RecordArrival { Present(Message), Absent }`
    (declared in `zganda-models::port`, generic `RecordArrival<R>`); both fields written, then
    `changed` emitted once.
  - `AggregateObject`: `#[qproperty(i64, count, READ, NOTIFY = changed)]`, fed by
    `Inbox<Count>` (the domain's count type).

- [ ] **Step 1: Failing trials:** `tester::mailbox_tree::random_steps_seed_<n>` (`0..32`, forests
  of up to 200 mailboxes, drawn steps including expand and collapse),
  `tester::mailbox_tree::a_cycle_is_shown_at_the_top`,
  `record::both_fields_change_before_one_signal` (a counter connected to `changed` sees the new
  `present` and `subject` together, once), `aggregate::a_count_reset_is_shown`.
- [ ] **Step 2:** Run. FAIL. **Step 3: Implement.** **Step 4:** Run. PASS.
- [ ] **Step 5:** Commit: `shell: add the mailbox tree model, records and aggregates`.

### Task 14: The synthetic source and `SyntheticViews`

**Files:**
- Create: `crates/shell/src/synthetic.rs`, `crates/shell/src/synthetic/rows.rs`,
  `crates/shell/src/synthetic/source.rs`, `crates/shell/src/synthetic/views.rs`
- Modify: `crates/shell/build.rs`, `crates/shell/tests/item_models.rs`

**Interfaces:**
- Produces:
  - `rows::message(id: Id<Message>) -> Message` and `rows::mailbox(id, parent) -> Mailbox`,
    computed from the identifier through the domain's constructors, rotating through fixed
    sample texts that include right-to-left (Arabic, Hebrew), mixed-direction, CJK and
    Devanagari senders and subjects, one subject that is HTML with an image
    (`<img src="http://example.com/x.png">`), and dates spread over two years. No
    `zganda-mailgen`.
  - `source::Source`: owns one thread (P12; stopped by a flag and joined on drop), the list of
    message identifiers `1..=rows`, the mailbox forest (`mailboxes` rows, up to five deep), and
    the three deliverers and request receiver; it answers requests with `rows::message`, and on
    `play(per_second)` sends a stream of fitting diffs from a fixed cycle (insert at the top,
    remove, move, change) driven by a counter, with no random-number crate, updating the record and
    the count with them. Diffs and answers for the list go through one deliverer, in order
    (SPEC §5.4).
  - `SyntheticRequests`: `RequestSink<Message>` over a `sync_channel` of `DELIVERY_BOUND`
    requests, `try_send`.
  - `views::SyntheticViews`: `#[qml_element]` with `#[qproperty(*mut MessageListModel,
    messages, READ, CONSTANT)]` and likewise `mailboxes`, `record`, `count`; it creates the four
    objects with `make_unique` in `initialize` and keeps them; `#[qinvokable] fn start(self:
    Pin<&mut Self>, rows: i32, mailboxes: i32)`, `play(per_second: i32)`, `pause()`. Dropping it
    stops and joins the thread.
  - Placeholder note in its module doc: "stands where the store's readers will" (no mention of
    stages).

- [ ] **Step 1: Failing trials:** `synthetic::a_million_rows_start_without_reading_any`
  (`start(1_000_000, 300)`; `rowCount` is a million after one `process_posted`; no request sent),
  `synthetic::the_thread_is_joined_when_the_views_go`, `synthetic::every_sample_text_builds`.
- [ ] **Step 2:** Run. FAIL. **Step 3: Implement.** **Step 4:** Run. PASS.
- [ ] **Step 5:** Commit: `shell: feed the models from a synthetic source thread`.

### Task 15: The page: list, tree, delegates, keys and accessibility

**Files:**
- Create: `crates/shell/qml/MessageDelegate.qml`, `crates/shell/qml/MailboxDelegate.qml`,
  `crates/shell/qml/ListKeys.qml`, `crates/shell/tests/qml/tst_lists.qml`
- Modify: `crates/shell/qml/ListsPage.qml`, `crates/shell/qml/Main.qml`, `crates/shell/build.rs`
  (QML files)

**Interfaces:**
- Produces:
  - `ListsPage.qml`: `SyntheticViews` started with `start(1000000, 300)` from
    `Component.onCompleted` (a `required property int rows` lets tests start smaller); a
    `RowLayout` with the tree `ListView` and the message `ListView` (`reuseItems: true`, no
    `section`), a header row with the record's subject and `KI18n.i18n("Messages: %1",
    count.count)`. Each view: `Accessible.role: Accessible.List`, `Accessible.name` translated.
  - Row heights in one place each: `readonly property int messageRowHeight:
    Math.ceil(Kirigami.Units.gridUnit * 3 / 16) * 16` and `mailboxRowHeight` with 2; the
    delegates set `height` from them.
  - `MessageDelegate.qml`: `Controls.ItemDelegate` with a content item of two plain-text
    `Controls.Label`s (sender with date; subject) and `Kirigami.Icon` marks; `required
    property` for each role, `index` and `ListView.isCurrentItem` for selection;
    `Accessible.role: Accessible.ListItem`, `Accessible.name` (sender and subject, or
    `KI18n.i18nc("@info:accessible", "Loading")` when not `loaded`), `Accessible.description`
    (date and state words through `KI18n`), `Accessible.selected`. Dates formatted with
    `Qt.locale().toString(received, Locale.ShortFormat)`. A placeholder draws plain bars.
  - `MailboxDelegate.qml`: indented by `depth * Kirigami.Units.gridUnit`, a `Controls.ToolButton`
    that expands or collapses, `Accessible.expandable: hasChildren`, `Accessible.expanded`.
  - `ListKeys.qml`: `QtObject` with `required property ListView view` and `function
    handle(event): bool` for Home, End, Page Up, Page Down (by the rows that fit), and, when
    `tree` is true, Left (collapse, or move to the parent) and Right (expand, or move to the first
    child); an empty list ignores every key.
  - `Main.qml`: the lists page beside the placeholder page (`pageStack` second column); the
    window large enough for both.
- Before writing `MessageDelegate`, build a scratch page with `Kirigami.SubtitleDelegate` and
  `IconTitleSubtitle` holding the three fields and the marks; record in the ledger why they do
  not fit (SPEC §5.8, rule 3). Delete the scratch.

- [ ] **Step 1: Failing Qt Quick tests** in `tst_lists.qml` (started with 300 rows):
  `test_each_role_reaches_the_delegate`, `test_a_placeholder_becomes_a_row`,
  `test_rich_text_in_a_subject_is_shown_as_characters` (the HTML subject's label `text` equals
  the source string and no request leaves the engine: the refusing factory's counter, or
  `tst_network`'s port watch, stays at zero), `test_home_end_page_keys_move_the_current_row`,
  `test_keys_on_an_empty_list_do_nothing`, `test_left_and_right_collapse_and_expand`,
  `test_row_heights_are_multiples_of_16`, `test_mirrored_layout_shows_rows`
  (`LayoutMirroring.enabled` on the page), `test_each_row_is_named_for_assistive_technology`.
- [ ] **Step 2:** `mise exec -- just test-slow` filtered to `qml::tst_lists`. FAIL.
- [ ] **Step 3: Implement.** `just fmt`, then `just lint` (`qmllint` on the new files). A
  `qmllint` warning on a role's type is reshaped with `required property` first (SPEC §11 row 3).
- [ ] **Step 4:** Run. PASS.
- [ ] **Step 5:** Commit: `shell: show a million messages and a mailbox tree`.

### Task 16: A million rows with the stall detector armed

**Files:**
- Create: `crates/shell/tests/qml/tst_million.qml`

- [ ] **Step 1: Tests** (each arms `ZgandaStallProbe` after `waitForRendering`, runs the scenario,
  then `compare(probe.stallCount(), 0, probe.report())`): `test_wheel_scroll`, `test_flick`,
  `test_jump_to_the_last_row`, `test_jump_to_a_far_row`, `test_home_end_and_page_down`, and
  each again with `views.play(200)` running (`_while_playing`). Every visible row is loaded
  within 2 s of each scenario's end (`tryVerify` over the realised delegates).
- [ ] **Step 2:** `mise exec -- just test-slow` filtered to `qml::tst_million`. Expected: PASS. A
  stall is run again alone before it is believed (SPEC §5.10); a stall that repeats is a stop
  (SPEC §7).
- [ ] **Step 3: Planted violation:** `data()` sleeps 20 ms; expected: `test_wheel_scroll` fails
  with the stall's report. Record for Task 20; revert.
- [ ] **Step 4:** Commit: `shell: test a million rows for stalls of the GUI thread`.

### Task 17: The measuring probe and recipe

**Files:**
- Create: `crates/shell/src/testing/probe.rs`, `crates/shell/tests/measure/tst_measure.qml`
- Modify: `crates/shell/src/testing.rs`, `crates/shell/src/bin/zganda-test-qml.rs` (a
  `ZGANDA_TEST_QML_DIR` override of `tests/qml`), `justfile` (`measure-lists`)

**Interfaces:**
- Produces: `qml_element` `ZgandaMeasureProbe`: `attach(window: *mut QQuickWindow)` connects
  `frameSwapped` (declared in its bridge; `Instant` stamps into a `Mutex<Vec<Duration>>`);
  invokables `beginScenario(name: QString)`, `endScenario()`, `residentKib() -> i64` (runs
  `ps -o rss= -p <pid>`, on macOS and Linux alike), `countData()`/`countDelegates()` read from
  counters the models and delegates bump in test builds, `write(path: QString)` writing a JSON
  record: machine (`uname -sm`, CPU model), Qt version, renderer (`GraphicsInfo.api` passed
  from QML), render loop (`QSG_RENDER_LOOP` or `default`), build profile, then per scenario the
  worst and 99th-percentile frame time, the longest loop turn, data calls per row, delegate
  creations and reuses.
  - `tst_measure.qml`: the scenarios of SPEC §14's measurement table — wheel and flick scrolls,
    a jump; memory at 0, 100,000 and 1,000,000 rows before and after a full scroll; the list
    with the styled delegate, with its background replaced by a plain `Rectangle`, and with a
    bare `Item` delegate; a capture at the end of a million rows at the current scale factor
    (`grabToImage` to `target/measure/rows-<scale>.png`) and a check of row edges against
    `index * height`.
  - `just measure-lists out="target/measure"`: runs `zganda-test-qml -input tests/measure` with
    the real platform (no `QT_QPA_PLATFORM`) and the release profile, and prints the record's
    path.

- [ ] **Step 1:** Implement; run `QT_SCALE_FACTOR=1 just measure-lists` once on the host as a
  smoke test. Expected: a record is written and every field is filled.
- [ ] **Step 2:** `just lint`, `just test`. PASS.
- [ ] **Step 3:** Commit: `shell: measure frame times, memory and calls of the lists`.

### Task 18: The measurements, on both machines

**Files:**
- Create: `benchmarks/2026-12-<dd>-<commit>-macos-arm64-lists.json`,
  `benchmarks/2026-12-<dd>-<commit>-linux-x86_64-lists.json`, the `just bench` records
- Modify: the bound constants and QML row units, if the figures move them;
  `crates/bench/benches/models_instructions/…` (a limit from the first record)

- [ ] **Step 1:** On the host, on mains power, quiet: `QT_SCALE_FACTOR` 1, 1.5 and 2 each with
  `just measure-lists`; `just bench`. On `zganda-linux` (VM): `just bench` for instruction counts.
- [ ] **Step 2:** Send the x64 session the request to run `just measure-lists` at the three
  scale factors on GNOME Wayland and return the records' text and the captures' row-edge
  results.
- [ ] **Step 3:** Ask the developer (question tool) to look at the scroll steps in motion at the
  end of the list on both machines (SPEC §14) and to say whether they are usable.
- [ ] **Step 4:** Read the figures against the budgets. If the styled delegate misses 16 ms where
  the plain background meets it, ask the developer (SPEC §14, Budgets). If a figure contradicts
  §9 of the architecture, stop (SPEC §7). Otherwise set each bound and the row units from the
  figures, each doc comment citing the record; set the gungraun limits.
- [ ] **Step 5:** `just test`, `just test-slow` filtered to `tst_million`. PASS.
- [ ] **Step 6:** Commit: `benchmarks: record the lists on the host and on Linux x64`.

### Task 19: Accessibility evidence and the register

**Files:**
- Modify: `docs/REGISTER.md`
- Create: `docs/superpowers/research/stage-06/accessibility-evidence.md`

- [ ] **Step 1: In-process tree.** Try to declare `QAccessible::queryAccessibleInterface(QObject*)`
  and `QAccessibleInterface::{role, text, childCount, child}` in a test-only bridge with
  `ExternType` enums as Task 3 did. If `role` or `text` cannot be declared, drop this row
  (SPEC §11 row 2) and say so in the evidence file. If it builds: a trial
  `accessibility::the_lists_expose_their_roles_and_names` reads the window's tree on both
  platforms.
- [ ] **Step 2: Platform tree.** Host: a script with `osascript` (System Events, UI elements of
  the window) listing each realised row's role and name; the developer confirms with
  Accessibility Inspector. x64 session: the AT-SPI tree from the session bus (`busctl` or
  `python3 -m pyatspi`-style listing) of the same window.
- [ ] **Step 3: Ask the developer** for one VoiceOver pass on the host, and arrange one Orca pass
  on the x64 desktop: through the list and the tree, expanding and collapsing, a row arriving,
  scrolling past the last realised row. Record what each said.
- [ ] **Step 4:** `docs/REGISTER.md`: SPEC §12's entries, each with Qt 6.12.1, the machine and
  the evidence; the note on D6 for stage 11.
- [ ] **Step 5:** Commit: `docs: record what assistive technology gets from the lists`.

### Task 20: The architecture, the umbrella and the records

**Files:**
- Modify: `ARCHITECTURE.md`, `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`,
  `docs/DEPENDENCIES.md`, `docs/TESTING.md`, `docs/ANALYZER-CONFIG.md`, `docs/STANDARDS.md`,
  `references/standards.toml`, `docs/PLATFORMS.md`, `AGENTS.md`

- [ ] **Step 1: `ARCHITECTURE.md`:** every row of SPEC §7's first table, the measured figures
  from Task 18's records.
- [ ] **Step 2: The umbrella:** SPEC §7's second table (§3 and rule 16, §6.6, §10). `AGENTS.md`'s
  rule 16 short form follows.
- [ ] **Step 3: `DEPENDENCIES.md`:** `lru`'s row in Data (version, date, `zganda-models` only,
  in the lock, the edge and its planted violation; rivals `hashlink`, `quick_cache` and an own
  clock cache under the table); `indexmap` "in the lock: `zganda-models`", its owed entries
  made; Qt Test and Qt QML Models among the shell's Qt modules; Windows "not read" for both
  crates.
- [ ] **Step 4: `TESTING.md`:** the model tester (fast, `Fatal`, one process per trial, seed
  printed) and the stall detector (slow, armed after the first frame, a failure rerun alone
  before belief, wall time named as its one clock); their verification-log rows.
- [ ] **Step 5: `ANALYZER-CONFIG.md`:** `zganda-models` under the lint table and the pure
  crates; the new `deny.toml` edges; the verification log of every planted violation of Tasks
  2, 3, 6, 12 and 16 with date, machine, command and output.
- [ ] **Step 6: `STANDARDS.md` and `references/standards.toml`:** SPEC §8's rows. Add the
  WAI-ARIA Authoring Practices (listbox and tree view patterns) to `standards.toml` if
  `just reference` can hold an HTML document; otherwise cite its URL and the date read.
- [ ] **Step 7:** `just fmt-check`, `fish -c 'just ci'`. PASS.
- [ ] **Step 8:** Commit: `docs: state the item models' design as built and measured`.

### Task 21: Closing

Every row on the branch's last commit (`opening-and-closing-stages`, Closing).

- [ ] **Step 1: Planted violations** again, each reverted: `qmllint` without `QtQml.Models`
  (Task 2); the tester on a missing end call and an unconverted move (Task 12); `lru` in another
  crate and `hashbrown` in a pure crate (Task 6); the 20 ms `data()` (Task 16). Commit the log
  rows: `docs: log the item models' planted violations`.
- [ ] **Step 2:** `fish -c 'just ci'` on the host. PASS.
- [ ] **Step 3:** `mise exec -- just test-slow` on the host, one run. PASS; after a failure, fix
  and rerun the whole group.
- [ ] **Step 4:** On `zganda-linux` (VM): `just fuzz all 60`. PASS.
- [ ] **Step 5:** `just live`; `just snapshots`; `just mutation main`, reading each missed mutant
  of `zganda-models` and the testkit: killed by a test, or noted for the pull request with why
  it stands.
- [ ] **Step 6:** `docs/THREAT-MODEL.md` §10's checklist (SPEC §10) and the interface checklist
  if written, answered in the pull request draft; the desktop evidence (Tasks 18, 19) listed
  there; the records of SPEC §5.13 confirmed made.
- [ ] **Step 7:** Record Steps 2 to 5 in `docs/TESTING.md`'s verification log; commit
  `docs: log the item models' closing series`; run Step 2 again on it.
- [ ] **Step 8:** Ask the developer one question: whether to push the branch and open the pull
  request (rule 12). The body says briefly what the change does, with no stage, plan, spec,
  task or AI line.
