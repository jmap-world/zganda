# Stage 6: Item models in QML

**Status:** approved by the developer on 2026-12-11. Names of crates, modules, types and files are
provisional; the PLAN may rename them, but not change what they hold.

This document designs stage 6 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.6 there). The stage carries live views to Qt Quick as ordinary item models. Today the shell
has one placeholder object and no model. After this stage it has a list model that replays the
domain's diffs, a bounded row cache with placeholder rows, a model that shows flat rows as a
tree, record and aggregate objects, coalesced delivery to the GUI thread, Qt's model tester and
a stall detector, and a window that shows a million synthetic messages and a synthetic mailbox
tree, each measured.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§9 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- The strategy files: [`Async_And_Concurrency.md`](../../Async_And_Concurrency.md),
  [`Data.md`](../../Data.md), [`Error_Handling.md`](../../Error_Handling.md),
  [`Type-Rules.md`](../../Type-Rules.md) and [`TESTING.md`](../../TESTING.md).
- [`docs/REGISTER.md`](../../REGISTER.md) and [`docs/PLATFORMS.md`](../../PLATFORMS.md).

The stage realises these sections of the architecture: §9 (what a view's diffs are, the row
cache and placeholders, the flat list shown as a tree, rows of one height), §13 "Rust side"
(item models, coalesced delivery, Qt's types stopping at the shell), §15 (what the GUI thread
may do), and the rows "Item models obey Qt's contract" and "The GUI thread never waits" of
§17, with the stage 6 measurements of §19. The changes it proposes to them are in §7.

The research is in [`research/stage-06/`](../research/stage-06/):
`cxx-qt-models-and-threading.md`, `views-and-delegates.md`, `accessibility-and-row-cache.md`,
and `spike-float-rows.md`, an experiment run on two machines before this document was written.
A claim below that rests on reading and not on a build says so, and §18 gives the PLAN's first
tasks the job of building it.

## 1. Intent

A million rows in a Qt Quick list over a model written in Rust is the least-proven part of the
stack. The store (stage 7) and the live views (stage 8) will be built to feed that model, and
the core and the shell objects (stages 9 and 10) to drive it. If Qt Quick, CXX-Qt or the desktop
style cannot carry the design of §9 of the architecture, the cheapest moment to learn it is now,
while only the domain's diff type depends on that design. So the model is built first, alone,
fed by synthetic diffs and synthetic rows, and measured.

## 2. Goals, non-goals and anti-goals

### Goals

- A list model that mirrors any sequence of diffs obeying the law of views, emits exactly the
  Qt signals each diff maps to, and never waits in `data()`.
- A million rows scroll and jump with no stall on the GUI thread longer than 16 ms, on the host
  and on a Linux desktop, and the measured costs are written down.
- Everything of the models that needs no Qt is in a crate that links no Qt, where properties,
  coverage and mutation testing reach it.
- No C++ of ours is added, unless a build shows a declaration from Rust cannot work.
- What a list and a tree give assistive technology at the pinned Qt is recorded from evidence,
  and what our QML can set, it sets.
- The diff generator works at any list length and is what stage 8 will use as its reference.

### Non-goals

- The store and live views (stages 7 and 8): rows and diffs here come from a synthetic source.
- The core, its view model and the shell objects that carry it (stages 9 and 10). The
  placeholder object and its page stay as they are until stage 10 replaces them.
- The design of the message list and the mailbox tree: columns, icons, selection of several
  rows, drag and drop, context menus (stages 11, 12 and 20). The delegates here are realistic
  enough to measure and no more.
- The threaded message list, which the architecture defers (§22).
- Whether a row's accessible description carries its position in the list: decided at stage 11
  (D6).
- Linux on x64 joining the gate (stage 36). This stage builds there and takes evidence there
  (D2); it adds no CI job.

### Anti-goals

The stage has failed, even with every test passing, if:

- `data()` can wait: on a lock another thread may hold, on a channel, or on a row being loaded;
- the model emits `layoutChanged`, or a reset where the diff was not a reset;
- memory grows with the number of rows by more than the identifiers themselves and what Qt
  keeps, or the row cache or any queue has no bound;
- a gap in what the toolkit gives assistive technology is closed with C++ or machinery of our
  own (rule 20), or is left out of the register;
- a measurement is reported without the machine, the Qt version, the renderer and the build
  profile it was taken on;
- stage 8 or stage 10 has to reshape the model's Qt-free state or its ports to do its work.

## 3. Decisions

Made by the developer on 2026-12-11, while this document was designed.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | The message list is a plain `ListView` whose rows have one explicit height that is a multiple of 16 px | The spike (§4): Qt's scene graph places items on a 32-bit float grid, and a row is drawn in place exactly when its height is a multiple of the grid's step. A multiple of 16 holds to 2^28 pixels of content: 5.6 million rows of 48 px. What remains is a scroll step of 2 px and then 4 px deep in a million rows |
| D2 | Desktop evidence is taken on the host and on the developer's Linux x64 desktop (Bluefin, GNOME on Wayland), where a second session builds and measures. The stage fixes what the build needs on x64 to get there. x64 does not join the gate | Both platforms are proven before anything is built on the model. The OrbStack machine has no desktop session |
| D3 | The mailbox tree is a `ListView` over a list model in which the Rust side arranges the rows in tree order, with depth, expanded and has-children roles | One model class and one replay path serve list and tree; the arrangement is plain data tested without Qt; KDE's own mail client does the same. Qt's `TreeView` gives assistive technology no more at 6.12.1 (§9.3) |
| D4 | `lru` is adopted, for `zganda-models` only, as the row cache | An exact least-recently-used map, and the crate most projects choose: 499 million downloads, 1,641 dependent crates. Its three advisories are fixed in the version taken (§6) |
| D5 | The Qt-free logic of the models lives in a new crate, `zganda-models`, between `zganda-domain` and `zganda-shell` | `zganda-shell` links Qt and is outside the fast group, coverage and mutation testing; the stage's most intricate code would get the weakest checking there (P14) |
| D6 | A row's accessible name and description say what the row holds and not where it is. Whether a position ("5 of 1,000,000") is added is decided at stage 11; stage 6 records the gap and the option | The interface principles set the accessibility bar; the choice has a cost in what a screen reader says on every row |

## 4. Approaches considered

How a million rows reach the screen decides the rest. The spike of 2026-12-11
(`spike-float-rows.md`) ran a `ListView` over a number model in a real window, on the host
(Metal) and on Linux x64 (OpenGL on Wayland), both at Qt 6.12.1, with the same result:

- a float holds whole numbers exactly to 2^24 (16.7 million), multiples of 2 to 2^25, of 4 to
  2^26, and so on; a row at `index * height` is drawn in place exactly when `height` is a
  multiple of the step at that depth;
- a million rows of 48 or 64 px are drawn in place; of 50 px, 2 px off, with gaps and hidden
  lines;
- near the end of a million rows of 48 px the content scrolls 4 px at a time;
- Qt Quick's own positions are right in every case. Only the drawing is off (QTBUG-43193, open
  since 2015).

| Approach | What it is | Trade-off |
| --- | --- | --- |
| **Plain `ListView`, row height a multiple of 16 px** (chosen, D1) | The ordinary Qt Quick view over an ordinary item model, as §9 of the architecture says | Scrolling coarsens with depth: 1 px steps in the first 16.7 million pixels, then 2, then 4. Rows hold their place to 2^28 pixels |
| A windowed list | The model shows Qt a slice of some tens of thousands of rows round the current position, and swaps the slice as the user moves | 1 px scrolling everywhere and no limit on rows. But a scroll bar mapping of our own, a reset or a large shift at each change of slice (a reset destroys every delegate and returns the view to the top), row numbers that no longer mean what Qt and a screen reader take them to mean, and far more code in the least-proven part of the stack |
| Wait for Qt | Use any height and expect a fix | The bug is eleven years old and has no fix version |

For the tree, D3 gives the choice; the alternative, Qt's `TreeView` over a model with real
parent and child indexes, needs `index()`, `parent()` and `createIndex` written by hand over
data that has no such structure, a second replay path, and a delegate that has no accessible
name (§9.3).

## 5. What the stage delivers

### 5.1 The pieces

```text
synthetic source (a thread)          zganda-shell, until stages 8 and 10 replace it
   │ diffs, rows            ▲ wants
   ▼ bounded, coalesced     │ bounded, never waits
ListState / TreeState                zganda-models: no Qt, no thread, no clock
   │ a plan of Qt calls
   ▼
MessageListModel, MailboxTreeModel   zganda-shell: CXX-Qt objects, GUI thread only
   │ QAbstractListModel
   ▼
ListView + delegate                  QML
```

### 5.2 `zganda-models`

A new crate (D5). It depends on `zganda-domain`, `lru` and `indexmap`, and on nothing that
links Qt. It forbids `unsafe`. It starts no thread and reads no clock, file or environment. It
is in the fast group, in coverage and in mutation testing.

It holds four things.

**List state.** `ListState<K, R>` mirrors one list view of entity kind `K` whose rows have
content `R`:

- the ordered identifiers, `Vec<Id<K>>`: eight bytes a row, the only memory that grows with the
  list;
- the row cache (§5.3);
- the set of rows asked for and not yet answered (§5.4).

An identifier appears at most once in a list: a view lists entities, and an entity matches
once. The state relies on it (the cache is keyed by identifier) and does not check it, which
would cost a pass over the list for every insertion; the generators of §5.11 draw lists that
hold it, and §7 states it in the architecture for stage 8.

**Two ways for content to arrive.** A view of a million rows is *lazy*: its diffs carry
identifiers only, and content is asked for by identifier (§5.4). A view that is small by its
nature is *eager*: each identifier a diff inserts or marks as changed arrives with its content,
in the same delivery. The mailbox tree is eager, because a row cannot be placed until its
parent is known; so are a record and an aggregate. An eager state holds every row, has no cache
and asks for nothing; its size is bounded by a named constant, and a view that passes it is a
bug in whoever opened it as eager.

**The replay plan.** `plan(&state, &diff)` is a pure function from a state and a `ListDiff<K>`
to the Qt call that brackets the change:

| Diff | Qt calls | Notes |
| --- | --- | --- |
| `Inserted` at `at`, `n` identifiers | `beginInsertRows(at, at + n - 1)` … `endInsertRows()` | |
| `Removed` at `at`, `n` rows | `beginRemoveRows(at, at + n - 1)` … `endRemoveRows()` | The removed identifiers leave the cache and the asked-for set |
| `Moved` `from`, `n`, `to` | `beginMoveRows(from, from + n - 1, dest)` … `endMoveRows()`, where `dest` is `to` when `to < from` and `to + n` when `to > from` | The domain's target is the row afterwards, Qt's the row before. A valid `Moved` never gives a destination Qt refuses; a `false` from `beginMoveRows` is a bug and stops the program (P11) |
| `Changed` at `at`, `n` rows | `dataChanged(at, at + n - 1, roles)` with every content role | The cached rows are kept and marked stale, so the old content stays on show; the rows are asked for again (§5.4) |
| `Reset` | `beginResetModel()` … `endResetModel()` | The cache and the asked-for set are emptied |

The state is changed between the begin and the end call, by `zganda_domain::diff::apply`, so
the mirror obeys the law of views by construction. A diff that does not fit the state is a bug
in whoever sent it and stops the program (P11).

`layoutChanged` is never emitted: Qt Quick treats it, without a sort hint, as a reset. A reset
destroys every delegate and returns the view to the top (`qquickitemview.cpp`, read at
6.12.1), so stage 8 is told here that a reset is legal and dear.

**Tree arrangement.** `TreeState<K, R>` (D3) takes the flat list of an eager view whose rows
name their parent, and gives the rows in tree order with a depth each. A `Changed` row arrives
with its new content, so a mailbox that changed parent is moved. It keeps which rows are
collapsed. It is itself a function from list diffs to list diffs: a diff of the flat list goes
in, and the diffs of the visible, arranged list come out, to be replayed by the same plan.
Collapsing and expanding a row give `Removed` and `Inserted` diffs of its descendants.

- A row whose parent is not in the list is shown at the top level. Mailboxes arrive in any
  order and a server may name a parent it does not list.
- A cycle of parents cannot be shown as a tree; its rows are shown at the top level, and the
  state reports it as a value for the caller to log. The store prevents cycles (stage 7); this
  crate does not assume it.
- The tree is for hundreds of rows. The arrangement is recomputed for the affected subtree and
  may be linear in the list; it is not for a million rows (it is eager, above).
- Expansion is state of the view: nothing outside the tree needs it (§13 of the architecture),
  so it lives here and not in the core.

**The mailbox of deliveries.** `Delivery<T>` is how another thread hands the GUI thread
something for one model (§5.5).

### 5.3 The row cache and placeholders

- **Keyed by identifier, bounded by count, least recently used first out** (`lru::LruCache`,
  D4). A cache keyed by position would be re-keyed by every insertion, removal and move, and
  could file an answer under the wrong row.
- **`data()` never waits.** It reads `ids[row]`, then the cache. On a hit it returns the role's
  value. On a miss it returns the placeholder value of the role, records the identifier as
  asked for, and returns.
- **A placeholder row has the height of every other row** and a role, `loaded`, that is false;
  the delegate draws it plainly and names it as loading for assistive technology. When the row
  arrives the model emits `dataChanged` for it.
- **`Changed` keeps the old row** and marks it stale (§5.2), so content does not flicker to a
  placeholder and back.
- **The bound is a named constant** set from the measurements (§14): enough for several screens
  in each direction, so that a short scroll back is served from memory. The first value is
  2,048 rows.
- `data()` is a `const` method in Qt, so CXX-Qt gives it `&self`; the list state sits in a
  `RefCell` that only the GUI thread touches. A second borrow while one is held is a bug and
  stops the program; the PLAN writes `data()` so that nothing it calls can re-enter the model.

### 5.4 Asking for rows

The model learns which rows are wanted only through `data()` calls. It never learns that a row
has left the screen.

- **One request per turn of the event loop.** The first miss of a turn queues one call back to
  the model's own thread; misses during the same layout pass join the set; the queued call
  sends the whole set of unanswered identifiers as one request.
- **The set is bounded, and the newest are kept.** Past its bound (a named constant, first
  512) the oldest identifiers are dropped: after a fast scroll they are the rows that have
  left. A row whose request was dropped and which is still on show is asked for again the next
  time `data()` is called for it; §14 tests that no visible row stays a placeholder.
- **The GUI thread never waits to send.** The request goes over a bounded channel with a
  non-blocking send. When the channel is full the identifiers stay in the set and travel with
  the next request (`Async_And_Concurrency.md` rule 10).
- **Answers come back as deliveries** (§5.5), as `(Id<K>, R)` pairs. The row is put in the
  cache. Its position is found from the identifier, not trusted from the request, since diffs
  may have moved it: the row the request named is tried first, and the list is searched
  otherwise, once for a whole batch of answers. A row no longer in the list is dropped.
- **Diffs and answers for one model travel in one ordered stream,** from one sender, and an
  answer holds the row as it was no earlier than the last diff sent before it. So an answer
  that arrives after a `Changed` is current, and one that was read before the change arrives
  before the `Changed`, which marks it stale and asks again. This is the rule a source must
  keep; the synthetic source keeps it, and stage 8's reader must.
- **The source is a port.** `zganda-models` states it as two plain interfaces: where requests
  go, and what arrives. Stage 6's implementation is the synthetic source; stage 8's is a store
  reader.

### 5.5 Coalesced delivery

Qt's event queue has no bound and merges no queued call (`qcoreapplication.cpp`, read at
6.12.1), so the bound is kept by the senders (§13 of the architecture).

- A `Delivery<T>` has a bounded channel and one atomic flag. A sender puts its item in the
  channel and, if the flag was clear, sets it and queues one drain on the GUI thread through
  CXX-Qt's `qt_thread().queue`. So each model has at most one drain queued.
- The drain clears the flag, then takes what the channel holds without waiting, and replays
  it.
- **A drain does a bounded amount of work.** After a set number of diffs it queues itself
  again and returns, so that input and painting take their turn. The number is a named
  constant set from the measurements; the drain counts work and reads no clock.
- **When the channel is full the sender waits.** The sender is a reader thread, which may
  wait; the GUI thread only ever takes. Diffs are never dropped and never merged into a reset.
- The GUI thread takes no lock another thread may hold: it swaps an atomic and calls
  `try_recv`. The PLAN confirms from the standard library's source at the pinned toolchain that
  `try_recv` on a bounded channel does not block, and uses another bounded queue if it can.
- A queue error other than "the object is gone" stops the program, as the placeholder object
  already does.

### 5.6 The models in `zganda-shell`

Two CXX-Qt objects with `QAbstractListModel` as their base, each a thin shell over a state of
§5.2:

| Model | Rows | Roles |
| --- | --- | --- |
| `MessageListModel` | `Id<Message>`, content from the domain's `Message` | What a message row shows: sender, subject, received date, unread, flagged, has attachments, and `loaded` |
| `MailboxTreeModel` | `Id<Mailbox>`, content from the domain's `Mailbox`, arranged by `TreeState` | Name, role, `depth`, `expanded` and `hasChildren` |

- They override `rowCount`, `data` and `roleNames`, and reach `beginInsertRows` and its
  relatives through CXX-Qt's `#[inherit]`. Every Qt type is converted here and goes no further
  (§13 of the architecture).
- The domain's `Mailbox` holds no count of unread messages, and the tree shows none here. How
  a count reaches a mailbox's row (an aggregate for each, or a row type that joins them) is
  for the stage that designs the tree's rows.
- A role's value has one Qt type whether the row is loaded or not. Text that came from a
  message is handed over as a plain string and shown by an item whose text format is plain.
- A received date is handed to QML as a point in time and formatted there by Qt's locale; the
  model holds no words (rule 9).
- `MailboxTreeModel` has two invokable methods, to expand and to collapse a row.
- The QML module declares its dependency on `QtQml.Models`, which is what lets `qmllint`
  resolve the models' base class. The pivot's spike found the base class unresolved, and stage
  0, having no list model, left the finding to this stage (`docs/ANALYZER-CONFIG.md`'s
  verification log, 2026-12-08). The research reproduced the warning and its cure on a
  hand-written module, and the PLAN shows it on ours.

### 5.7 Record and aggregate objects

- `RecordObject`: a CXX-Qt `QObject` showing one entity. Its properties share one change
  signal and are all written before it is emitted once, so a binding never sees half of an
  update. It has a `present` property: a record diff is `Changed` or a reset to present or
  absent (stage 5).
- `AggregateObject`: a `QObject` with one `count` property; its diff is a reset to a count.
- Both are eager (§5.2): a record's content arrives with the diff that says it is present or
  changed, and an aggregate's diff is its count. Both take deliveries as the models do (§5.5).
- The stage shows one of each on the synthetic window, driven by the source: one message's
  subject, which the source changes and at times removes, and the number of rows in the list.
  Which message a record shows is the core's to say (stage 10); nothing here ties it to the
  row the user has chosen.

### 5.8 The synthetic source and the window

- **A synthetic source in `zganda-shell`** stands where the store's readers will. It owns one
  thread, which is stopped and joined when the window closes (P12). It holds a list of a
  million message identifiers and a tree of some hundreds of mailboxes, answers requests for
  rows with content computed from the identifier, and on request plays a stream of diffs. The
  content is built through the domain's own constructors. It is a placeholder, named as one,
  and leaves at stage 10. It does not use `zganda-mailgen`, which no shipped crate may depend
  on.
- **The window** gains a second page beside the placeholder's: the mailbox tree in a column,
  the message list beside it, the record and the count above the list. It carries no design.
- **The message list** is a `ListView` with `reuseItems` on, inside a
  `Kirigami.ScrollablePage`, with no sections. Its delegate is a Qt Quick Controls
  `ItemDelegate`, which the desktop style draws, with a content item of ours: two lines of
  plain text and a few marks. Kirigami's `SubtitleDelegate` and `IconTitleSubtitle` are made
  for a title, one subtitle and an icon, and do not fit a row of three fields and several
  marks; the PLAN confirms this against a build before our content item is written (rule 3).
- **The row height** is `Kirigami.Units.gridUnit` times a whole number, rounded up to the next
  multiple of 16 px, in one binding (D1). The grid unit follows the font, so the height is
  computed and not written as a number of pixels.
- **The tree** is a `ListView` over `MailboxTreeModel` with the same kind of delegate, indented
  by `depth`, with a control that expands and collapses.
- **Keys.** `ListView` gives Up and Down. Home, End, Page Up and Page Down on the list, and
  Left and Right on the tree, are given by neither Qt, Kirigami nor the desktop style
  (`views-and-delegates.md` §3.2), so each is a key handler of a few lines in one QML file that
  both views use. They move the current row; they hold no fact about mail.
- **Accessibility set in QML** (§9.3): the role of each view and each row, a name and a
  description for each row, and the expandable and expanded states of a tree row.

### 5.9 The model tester

Qt's `QAbstractItemModelTester` is declared from Rust and attached to each model in a test
program. It walks the whole model on every signal, so it runs on lists of up to a few hundred
rows, under generated diff sequences; the million-row list is covered by the stall detector and
the properties of `zganda-models` instead. It is in the fast group, as `docs/TESTING.md` says:
it needs an application object and no window.

- It is used in its `Fatal` mode: a violation of Qt's contract ends the test process with the
  check that failed. Each test is a process of its own under the test runner, and prints its
  seed before it replays, since a process that has ended cannot shrink its case. Its default
  mode reports through Qt Test's loggers, which exist only inside Qt Test's own runner.
- Its declaration needs Qt's nested `enum` named from Rust. The research gives a declaration
  that should work and was not built. If it cannot be declared from Rust, the stage stops and
  the developer is asked about a header in the shim (§11).
- Qt Test is linked into the test programs alone, behind a Cargo feature of `zganda-shell`, as
  Qt Quick Test is today.

### 5.10 The stall detector

In test builds only, behind the same feature. It reports every time the GUI thread's event
loop is held longer than 16 ms.

- **What measures:** the event dispatcher's `awake` and `aboutToBlock` signals, connected from
  Rust. The time between them is one turn of the loop, and holds a long `data()`, a long replay
  and a long binding alike.
- **What a test does with it:** after a scenario, the test asserts that no stall was recorded,
  and prints the length and the time of each if one was. Qt Quick tests read it through an
  invokable method of the test set-up object.
- **Start-up is outside it.** Loading QML and creating the window take longer than a frame
  once; the detector is armed when the first frame has been shown.
- **A loaded machine gives false stalls,** since the detector measures wall time. A scenario
  that fails is run again alone before it is believed, and the budgets are measured on a quiet
  host (§14).
- A second detector, a thread that posts to the GUI thread and times the answer, sees a stall
  while it lasts. It is added only if the first proves blind to something.

### 5.11 The diff generator

`zganda-testkit`'s generator draws lists of at most six rows. It gains a second form that
starts from a list of any length, given as a count and not drawn row by row, and draws diffs
whose rows are spread over the whole list. Both forms build every diff through the domain's
constructors and are checked against `apply`. This is the generator stage 8 reuses as its
reference.

### 5.12 Building on Linux x64

By D2 the stage makes the workspace build and its tests pass on the developer's Linux x64
desktop, as far as the evidence of §14 needs. The second session reports what `just kde` and
`just ci` do there unchanged; each failure it finds is fixed in this stage where the fix is
small and general (a pin with an architecture in it, a path, a checksum per architecture), and
put to the developer where it is not. `docs/PLATFORMS.md` gains the machine. No CI job is
added: the gate on x64 remains stage 36's.

### 5.13 Documents

| Document | Change |
| --- | --- |
| `ARCHITECTURE.md` | §7 of this document |
| `docs/REGISTER.md` | §12 of this document |
| `docs/PLATFORMS.md` | The Linux x64 desktop: what it is, how Qt and the KDE prefix reach it, what is taken there |
| `docs/DEPENDENCIES.md` | `lru`'s row and `zganda-models` among the users of `indexmap`; Qt Test and Qt QML Models among the shell's Qt modules |
| `docs/TESTING.md` | The model tester and the stall detector: how each is used and what a failure looks like; the verification log |
| `docs/ANALYZER-CONFIG.md` | The new crate under the lint table, `deny.toml`'s edges, the verification log of the planted violations |
| `docs/STANDARDS.md` | The rows of §8 |
| `benchmarks/` | The records of §14 |

## 6. Survey, and what is adopted or written

### Adopted here

| Library | Used for | Judged | Owed at first use |
| --- | --- | --- | --- |
| `lru` 0.19.2 (2026-11-23), MIT (D4) | The row cache | One owner; 499 million downloads, 157 million in the last 90 days; 1,641 dependent crates, `redis`, `aws-sdk-s3`, `ratatui` and `tantivy` among them; 850 stars. One package new to the lock; its `hashbrown` is the one already locked. RUSTSEC-2021-0130, RUSTSEC-2026-0002 and RUSTSEC-2026-0253, all fixed by 0.18.2 | A row in the Data table of `docs/DEPENDENCIES.md`; a `deny.toml` edge naming `zganda-models` alone, with a planted second user shown to fail; no second `hashbrown` in the lock |

The rivals: `hashlink` (exact, two owners, no advisory; chosen directly by few projects) and
`quick_cache` (not least-recently-used, so what stays cached depends on how often a row is
read); and a clock cache of our own, which rule 3 puts last. They go under the table in
`docs/DEPENDENCIES.md`.

### Decided in stage 1, first used here

| Library | Used for | Owed at first use |
| --- | --- | --- |
| `indexmap` | The asked-for set, which is read in the order rows were asked for | `hashbrown`'s map and set in the pure crates' `disallowed-types`, with a planted use shown to fail |
| `QAbstractItemModelTester` | §5.9 | Its first real test, its entry in `docs/TESTING.md`'s verification log, and a planted defect of the kind it exists for |

### Qt and KDE, used as they come

| Need | What serves | Assessed against |
| --- | --- | --- |
| The model's base class | `QAbstractListModel`, through CXX-Qt's `#[base]`, `#[cxx_override]` and `#[inherit]` at the pinned commit; `cxx-qt-lib`'s `QModelIndex`, `QVariant`, `QHash<i32, QByteArray>`, `QList<i32>` | Nothing needs a shim file. No CXX-Qt release is newer than 0.10.0, so the pin stays |
| The list | Qt Quick `ListView` | `TableView` shares the float limit and adds columns we do not need |
| The row | Qt Quick Controls `ItemDelegate` under `org.kde.desktop`, with a content item of ours | Kirigami's `SubtitleDelegate`, `TitleSubtitle`, `IconTitleSubtitle` (one title, one subtitle, an icon); `SwipeListItem` and `AbstractCard` (touch and cards). Kirigami Addons' delegates cannot be imported at the pins: their module depends on `org.kde.kitemmodels`, which is not built. KItemModels is not proposed: the stage needs nothing from it |
| The tree | D3 | Qt Quick `TreeView` with the desktop style's `TreeViewDelegate`; Addons' `RoundedTreeDelegate`, tied to KItemModels' proxy |
| Delivery to the GUI thread | CXX-Qt's `Threading` | It is the project's means already |
| The request and delivery channels | The standard library's bounded channel | Tokio's channels: the shell links no async runtime |

### Written here, and why no existing library serves

| What | Why |
| --- | --- |
| The replay plan, list state and tree arrangement | They are this design's own: the join between the domain's diffs and Qt's contract. KItemModels' `KDescendantsProxyModel` flattens a tree model in C++, and would need a real tree model beneath it and a Qt proxy over a store-backed list, which §9 of the architecture rules out |
| `Delivery<T>` | Thirty lines over an atomic and a channel; no crate gives "one queued call per receiver" over CXX-Qt's queue |
| The stall detector | Two signal connections and a comparison. Qt's own tools for this are interactive (the QML profiler) or print to the log |
| The key handlers | Qt, Kirigami and the desktop style give none for these keys |

### Platforms not yet in the gate

`lru` and `indexmap` are pure Rust. Nothing here was read on Windows; `docs/DEPENDENCIES.md`
records "not read" for each. Linux on x64 is built in this stage (D2).

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed here for the developer (rule 4), and made in place by the PLAN once this SPEC is
approved. The measured figures enter when they exist.

| Where | Change |
| --- | --- |
| §6, the table and its rules | A row for `zganda-models`: holds the Qt-free state of the item models, the plan that turns a diff into Qt's calls, the tree arrangement and the delivery mailbox; depends on domain; effects: none. `zganda-shell` depends on it. A rule: `zganda-models` links no Qt and forbids `unsafe` |
| §9, "A list in QML is a `ListView`…" | Gains: the row height is one whole number of pixels, set explicitly, and a multiple of 16; a list has no sections. With the reason: Qt's scene graph places items on a 32-bit float grid, so a row is drawn in place only when its height is a multiple of the grid's step at that depth, and the content scrolls in steps of the same size (QTBUG-43193); measured in stage 6 |
| §9, "Memory does not grow with the mailbox" | The measured cost per row of the `ListView` and of the tree's view replaces "Stage 6 measures the latter" |
| §9, "A small hierarchy…" | "the shell's item model arranges them as a tree" becomes: `zganda-models` arranges them in tree order with a depth, and a `ListView` shows them (D3) |
| §9, "A view holds the ordered identifiers that match" | Gains: an identifier appears at most once in a view. And a new point: a view of many rows sends identifiers and is asked for content; a view that is small by its nature (the mailbox tree, a record, an aggregate) sends content with its diffs. Diffs and row content for one view reach its model in one ordered stream |
| §13, "Item models replay live-view diffs" | Gains: a reset destroys every delegate and returns the view to the top, so a view sends one only when nothing smaller is true |
| §15, the GUI thread's row | Unchanged in rule. A note that delivery is an atomic flag and a bounded channel the GUI thread only takes from |
| §17, the invariants, Performance | The measured cost of the desktop style in a delegate replaces "To be measured, because nobody has" for that item |
| §17, the invariants, Accessibility | What §9.3 finds replaces the sentence on table, tree and list views |
| §13, Build, and its closing paragraph | Linux on x64 was built and its interface seen on a desktop at stage 6; it joins the gate, and is proven there, at stage 36 |
| §19, the stage 6 line | "a list with a Kirigami delegate" becomes "a list whose delegate the desktop style draws"; marked measured, with a pointer to the record |

In the umbrella:

| Where | Change |
| --- | --- |
| §3, "Hands-on evidence", and rule 16 | "x64 is proven by CI alone" becomes: x64 is proven by CI from stage 36; before that, a stage may take desktop evidence on the developer's Linux x64 desktop, and says so in its SPEC (D2) |
| §6.6 | "a `ListView` with a Kirigami delegate of one height" becomes "a `ListView` whose delegate, of one height, the desktop style draws" (§5.8 gives the reason) |
| §10, the machines | Gains the Linux x64 desktop: Bluefin, GNOME on Wayland, with a session of its own that builds and measures there |

§6.6's "the model that arranges flat rows naming their parent into a tree" and "the view that
shows the tree" stand as they are: D3 is one way of doing both.

**If the measurements contradict §9** (a stall that no setting removes, a per-row cost that
grows, scroll steps that are unusable in motion), the stage stops, the finding goes to the
developer with the windowed list of §4 as the alternative, and this document and the
architecture are changed before anything else is built (the umbrella's §6.6).

## 8. Standards

| Standard | How it is met here |
| --- | --- |
| Qt's item model contract, as `QAbstractItemModel`'s documentation states it at 6.12.1 | Every change is bracketed by its begin and end call; checked by `QAbstractItemModelTester` |
| WAI-ARIA Authoring Practices, the listbox and tree view patterns, for keys | Up, Down, Home, End, Page Up and Page Down on the list; Left and Right to collapse and expand on the tree. The KDE guidelines are read first (rule 19); where they are silent on a key this is the reference. The PLAN adds the document to `references/standards.toml` if it can be held there, and cites its URL and date if not |
| IEEE 754 binary32 | The reason for D1; nothing to conform to |

The accessibility standard in force and its version are stage 11's to name (the umbrella's
§11). This stage records what the toolkit exposes and claims conformance to nothing.

## 9. Interface

### 9.1 What is shown

The stage adds no designed interface. Its page exists to be measured:

```text
┌───────────────────────────────────────────────────────────────────────┐
│ File                                                                  │
├──────────────────┬────────────────────────────────────────────────────┤
│ ▾ Inbox          │ Messages: 1,000,000   Record: Re: quarterly figures│
│     Lists        ├────────────────────────────────────────────────────┤
│   ▸ Projects     │ ● Ada Lovelace                            09:14    │
│   Drafts         │   Re: quarterly figures                       📎   │
│   Sent           ├────────────────────────────────────────────────────┤
│ ▾ Archive        │   Grace Hopper                        Yesterday    │
│     2025         │   Compiler meeting moved                           │
│     2024         ├────────────────────────────────────────────────────┤
│                  │   ░░░░░░░░░░░░                                     │
│                  │   ░░░░░░░░░░░░░░░░░░░░░░░   (a row not yet loaded) │
└──────────────────┴────────────────────────────────────────────────────┘
```

### 9.2 Components

`Kirigami.ApplicationWindow` and `Kirigami.ScrollablePage` from Kirigami; `ListView` from Qt
Quick; `ItemDelegate`, `Label` and `ToolButton` from Qt Quick Controls under the desktop
style; `Kirigami.Icon` and `Kirigami.Units`. Nothing from Addons (§6). Every string goes
through `KI18n`; a message's text is shown by items whose format is plain text.

### 9.3 Accessibility: what the toolkit gives, and the evidence

Read from Qt's source at 6.12.1 (`accessibility-and-row-cache.md`), to be confirmed by the
evidence below:

- A `ListView` is in the accessibility tree only if it sets an `Accessible` property; its
  children are the delegates that exist, some twenty of a million.
- No bridge but Android's reads the interface through which `ListView` reports its range and
  total, so on macOS and Linux a screen reader is given no count and no position.
- A tree row has no level, set size or position on any bridge. `Accessible.expandable` and
  `expanded` reach AT-SPI and not macOS.
- Qt Quick's `TreeView` and `TableView` are plain scrolling areas to assistive technology.

What our QML sets, all of it ordinary use of Qt's `Accessible` type (rule 20):

- on each view, the list role;
- on each row, the list item role, a name (sender and subject; the mailbox's name), a
  description (date and state), and whether it is selected;
- on a tree row, `expandable` and `expanded`;
- on a placeholder row, a name that says it is loading, which changes when the row arrives.

The evidence, taken on the host and on the Linux desktop (D2):

| Evidence | How |
| --- | --- |
| What Qt computes | The accessible tree of the window, read in-process from a test program on both platforms, if it can be read from Rust without a shim; otherwise left to the two rows below |
| What the platform is given | On the host, the window's tree read through the system's accessibility interface by a script, and with Accessibility Inspector. On Linux, the AT-SPI tree read from the session bus |
| What a person hears | One pass with VoiceOver on the host by the developer, and one with Orca on the Linux desktop: moving through the list and the tree, expanding and collapsing, a row arriving, scrolling past the last row that exists |

The register records what is and is not given (§12). No C++ and no machinery of ours closes a
gap.

### 9.4 Languages and direction

The synthetic rows include right-to-left and mixed-direction senders and subjects, and names
in several scripts. The window is shown once mirrored. Text shaping and direction are Qt's;
the stage shows only that the delegate does not assume one.

## 10. Threats

The stage adds no connection, secret, file or parser. The six questions of
`docs/THREAT-MODEL.md` §10: Connect, Secret, File and Parse are answered "nothing new".

- **Show.** A subject and a sender's name will come from messages. They reach QML as plain
  strings and are shown by items whose text format is plain, so nothing in them is read as rich
  text, which could fetch an image (§13 of the architecture). A Qt Quick test gives the model a
  row whose subject is HTML with an image, and sees it shown as its own characters and no
  request made.
- **Log.** Nothing of a row's content is logged. The row types' `Debug` prints no private
  content (stage 5), and the model's own diagnostics name identifiers and counts only.

No new row is proposed for the threat model, and none of its rows names this stage alone.

## 11. Rule conflicts foreseen, for the developer

None is certain. Three may arise in the PLAN's first tasks; in each the agent stops and
reports (rule 2):

| Where | What may happen | What would be asked |
| --- | --- | --- |
| The model tester's mode `enum` (§5.9) | cxx may refuse the nested C++ name | A header of four lines in the shim that gives the `enum` a name cxx accepts, entered in the register |
| The accessible tree read in-process (§9.3) | Qt's state is a bit-field `struct` that cxx cannot declare | Nothing: the in-process reading is dropped, and the platform's tree is the evidence |
| The lint table on CXX-Qt's `#[inherit]` and `#[cxx_override]` code, and `qmllint` on role names in a delegate | A lint may fire on generated code, or `qmllint` may not know a role's type | Reshaping first (`required property` declarations in the delegate give `qmllint` the types). A grant only if reshaping fails |

## 12. Register

Entries the stage expects to add or change, each with the version it was seen on and the
evidence of §9.3 and §14:

| Entry | Kind |
| --- | --- |
| Qt Quick draws items on a 32-bit float grid (QTBUG-43193): rows must be a multiple of 16 px high, and a long list scrolls in steps of 2 px and then 4 px. Seen on Qt 6.12.1 on both machines | Accepted gap, new |
| "Qt Quick's list view accessibility interface is a preview" becomes: no bridge on macOS or Linux reads it, so a screen reader is given no count and no position in a list; only rows that exist are reachable | Accepted gap, reworded |
| "Qt Quick's table and tree views expose no table or tree" gains: a tree row has no level, set size or position on any bridge; `expanded` does not reach macOS | Accepted gap, reworded |
| Whether a row's description carries its position is open, for stage 11 (D6) | A note on the entry above |
| Mail folders are a tree, where the guidelines say to minimise tree views | Departure from the KDE guidelines, new, beside the drawer one |
| Home, End, Page Up, Page Down on a list and Left and Right on a tree are handled by QML of ours, since Qt Quick, Kirigami and the desktop style give none | Accepted gap, new |
| Kirigami Addons' delegates cannot be imported without KItemModels in the prefix | Accepted gap, new: it will matter to the first stage that wants one |
| A shim file for the model tester's `enum` | Only if §11's first row comes true |

## 13. Platforms

| What differs | macOS | Linux | Windows, not yet in the gate |
| --- | --- | --- | --- |
| Reading the process's resident memory, for the per-row figures | The task's basic info | `/proc/self/status` | The process memory counters. Test-support code only; the PLAN looks for a locked crate that already does all three before writing either |
| Reading the platform's accessibility tree, for §9.3 | The system's accessibility interface | AT-SPI on the session bus | UI Automation. Evidence taken by hand and by script, not code that ships |
| The scene graph's renderer | Metal | OpenGL, on Wayland | Direct3D. Named with every measurement |

Linux on x64 is built for the first time (§5.12); `docs/PLATFORMS.md` says what differs from
arm64 once that is known.

## 14. Evidence that closes the stage

| Closes when (§6.6 of the umbrella) | Shown by |
| --- | --- |
| The model tester passes under random diffs | A test program that attaches the tester to each model and replays generated diff sequences, on lists of up to a few hundred rows, in the fast group |
| A million rows scroll and jump with no stall reported | Qt Quick tests over the million-row list with the stall detector armed: a wheel scroll, a flick, a jump to the last row and to a far row, Home, End and Page Down, each also while the source plays diffs; no stall recorded. Headless in the slow group, which closes the stage on the host as rule 17 says; and once in a real window on the host and on the Linux desktop, for the record |
| `ARCHITECTURE.md` records the measured costs | The table below, committed under `benchmarks/` and summarised in §9 and §17 of the architecture |
| The register records what assistive technology is and is not given | §9.3 and §12 |

**The rows of §17 of the architecture this stage owns,** each shown to fail on the branch's last
commit (rule 5):

| Row | Planted violation |
| --- | --- |
| Item models obey Qt's contract | An insertion replayed with its end call left out, and a move replayed with the domain's target passed to Qt unconverted: the tester ends the test process, naming the check |
| The GUI thread never waits (the detector) | A `data()` that sleeps 20 ms: the detector reports a stall and the test fails |

**Properties of `zganda-models`,** at 256 cases in the fast group and 10,000 in the slow:

- for any starting list and any sequence of fitting diffs, a recording of the planned Qt calls,
  applied to a plain list by Qt's own meaning of each call, equals the domain's `apply`;
- the cache never holds more than its bound, nor the asked-for set more than its;
- after any sequence of diffs, requests and answers, no row that was asked for and is still in
  the list is left without either a cached row or a pending request, once the source has
  answered;
- the tree arrangement of any forest equals a reference arrangement computed from scratch,
  after any sequence of diffs, collapses and expansions; a cycle or a missing parent gives
  top-level rows and never a panic or a loop;
- a `Delivery` hands over every item exactly once, in order, with at most one drain queued,
  under any drawn order of sends, drains and a full channel. The steps are drawn and run on one
  thread; `shuttle` is for crates that own threads, and this one owns none. The synthetic
  source's thread is exercised by the Qt Quick tests.

**Measurements,** each with the machine, the Qt version, the renderer, the render loop and the
build profile, on the host and on the Linux desktop, in a real window on mains power:

| What | How |
| --- | --- |
| Frame times while scrolling by wheel and by flick, and across a jump | The window's frame signals, recorded by the test program; the worst and the 99th percentile |
| The longest turn of the GUI thread's event loop in each scenario | The stall detector's own figures |
| How the 2 px and 4 px scroll steps look in motion, at the end of the list | By eye, by the developer, and by frame captures (D1) |
| That rows are drawn in place at the chosen height at the end of a million rows, with the real delegate, at scale factors 1, 1.5 and 2 | A capture compared with the expected row edges |
| What the view keeps per row | Resident memory at 0, 100,000 and 1,000,000 rows, with the view attached and after a full scroll |
| What the desktop style costs in a delegate | The same list with the styled `ItemDelegate`, with its background replaced by a plain rectangle, and with a bare delegate: creation time, frame times and memory of each |
| Delegate creations and reuses in a scroll, and `data()` calls per row | Counters in the test program |
| The cost of one delivery and of replaying a diff, which set the drain's slice | A benchmark in `zganda-bench` for the plan and the cache; the queue's cost from the test program |

**Budgets.** One is fixed: no turn of the GUI thread's loop longer than 16 ms. The others (the
cache's bound, the asked-for set's bound, the drain's slice, the row height's whole number of
grid units, the memory per row) are set from the first measurements and recorded with the
hardware (§19 of the architecture). If the styled delegate cannot meet the fixed budget and a
plain background can, the choice between the desktop style's row painting and the budget goes
to the developer.

**Also shown:** `just ci` on the host; the slow group; `just fuzz all 60` on Linux;
`just live`; `just snapshots`; `just mutation main`, with `zganda-models` in it and each missed
mutant read. Desktop evidence (rule 16) is the measurements and §9.3, recorded in the pull
request.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| The Qt Quick tests of the million-row list with the stall detector | The cache, request and delivery properties |
| Every property at 10,000 cases | The same at 256 |
| The measurements in a real window | Nothing: they are taken by hand at the stage's end, not in a test group |

## 16. Test servers

None. The stage reaches no server; its rows and diffs are synthetic.

## 17. What the stage needs from the developer

- Approval of this SPEC, with the changes to the architecture of §7.
- `lru` is approved (D4). No other dependency is proposed.
- On the Linux desktop: approval there of what the second session installs (Qt 6.12.1 for x64,
  and whatever the KDE build needs on an immutable host), and a look at each failure of the
  x64 build that is not small.
- One pass with VoiceOver on the host and one with Orca on the Linux desktop (§9.3), and a
  look at the scroll steps in motion on both (§14).
- A decision under §11, only if one of its rows comes true.

## 18. Left to the PLAN

- The order of tasks. Four trial builds come first, since each can change this design: the
  model's bridge under the lint table with `qmllint` resolving its base class; the model
  tester's declaration, with a planted violation seen to end the process; the dispatcher's
  signals firing on the `offscreen` platform; and the Linux x64 build.
- The names of the crate, modules, types, roles and files.
- The roles of each model, read from the accessors of the domain's `Message` and `Mailbox`.
- The first values of every bound and the sentence that gives each its reason.
- The primitive of each channel, within §5.4 and §5.5.
- The test programs of `zganda-shell` and the Cargo feature that carries the tester and the
  detector, so that neither is linked into `zganda`.
- The form of the benchmark records, within `docs/TESTING.md`'s rules for them.
- How the second session and this one share the work on the two machines: which runs which
  measurement, and how the Linux results reach the branch.
