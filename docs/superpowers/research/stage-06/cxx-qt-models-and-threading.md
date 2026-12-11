# CXX-Qt at `2e0365c`: item models, threading, the model tester and a stall detector

Researcher's report for stage 6. Area: what CXX-Qt at the pinned commit offers for item models and
threading, and what would need a C++ shim file. Paths without a prefix are under
`references/ref-docs/cxx-qt/` (CXX-Qt) or `references/ref-docs/qt/` (Qt 6.12.1). "Verified" marks a
file read (path and line) or a command run today; "recalled" marks memory.

## 1. What I would propose

1. **Models are Rust `QObject`s with `#[base = QAbstractListModel]`** (list) and
   `#[base = QAbstractItemModel]` (tree), overriding with `#[cxx_override]` and reaching Qt's
   protected `begin*`/`end*`/`createIndex` with `#[inherit]`. All of it is in the pinned CXX-Qt
   and cxx-qt-lib; nothing needs a shim file. The one thing to design around is that every
   generated override is `noexcept` and takes `&self` (`data()` is `const`), so the row cache
   needs interior mutability (`RefCell`) and a panic in `data()` aborts the process.
2. **Replay a `Moved{from, count, to}` as `beginMoveRows(from, from+count-1, to + (to > from ? count : 0))`.**
   Qt's destination is in coordinates before the move; ours is after it. The conversion is exact,
   `beginMoveRows` can never return `false` for a valid `Moved` on a flat list, and Qt Quick's own
   `QQmlDelegateModel::_q_rowsMoved` applies the inverse formula, so the two agree (section 3.2).
3. **Never emit `modelReset` or `layoutChanged` while a view is live,** as the architecture
   says. Qt's source confirms it and adds a cost the architecture does not state: a reset (and
   `layoutChanged` with no hint, which calls the same code) cancels the flick, destroys every
   delegate and sets the view back to the top (`qquickitemview.cpp:1370-1377`,
   `qquickitemview.cpp:1987-2005`). `layoutChanged` with `VerticalSortHint` is not a reset but it
   marks every row changed (`qqmldelegatemodel.cpp:2163-2168`), so it is no use either.
4. **Declare `QAbstractItemModelTester` from Rust with `make_unique`/`new_ptr` and a hand-written
   `ExternType` for its mode enum; no shim file.** Use the `Fatal` mode: the default `QtTest` mode
   does nothing visible outside `QTest::qExec` (section 3.3). Link the Qt `Test` module behind a
   cargo feature so that the shipping binaries do not carry it. A planted violation must be shown
   to abort, as rule 5 asks. The tester walks the whole model on every signal, so it runs on
   models of hundreds of rows, not a million.
5. **Coalesced delivery: an `AtomicBool` plus a bounded `std::sync::mpsc::sync_channel`, and one
   `qt_thread().queue(drain)` per model when the flag goes from false to true.** The GUI thread
   only `try_recv`s and swaps an atomic, so it never takes a lock another thread can hold. The
   drain replays in time slices and re-queues itself from the GUI thread when slices remain.
6. **Record and aggregate objects: one shared `NOTIFY` signal for all properties of a record**
   (`#[qproperty(T, f, READ, NOTIFY = changed)]`, which the pinned examples use), written
   through `rust_mut()` and notified once. This avoids half-updated records in QML bindings.
   `Q_GADGET` is not available (CXX-Qt issue 352, open).
7. **qmllint: `QmlModule::new(...).depend("QtQml.Models")` makes qmllint resolve the base class.**
   I reproduced the stage 0 warning with a hand-written module and showed that the one-line
   `depends QtQml.Models` in the `qmldir` removes it (section 3.5). No suppression is needed.
8. **Stall detector: both a watchdog thread that posts a heartbeat through the queue, and
   `QAbstractEventDispatcher::awake`/`aboutToBlock` timing on the GUI thread.** Neither needs a
   shim file. The watchdog sees a stall in progress; the dispatcher pair measures each loop
   iteration exactly but reports only afterwards. Frame times: `QQuickWindow` signals, and
   `QSG_RENDER_TIMING`-class logging only as a cross-check (integer milliseconds).
9. **No CXX-Qt release newer than 0.10.0 exists** (read today). `main` is 8 commits ahead of
   the pin; none is the fix the pin exists for (that is in the pin already), and one of them
   changes release builds in a way that matters (section 3.8).

## 2. The field

### 2.1 Model base class and bindings

| Need | Candidate | Where from | Verdict |
| --- | --- | --- | --- |
| List model base | `QAbstractListModel` via `#[base]` | Qt 6.12.1 `qtbase/src/corelib/itemmodels/qabstractitemmodel.h:495`; example `examples/qml_features/rust/src/custom_base_class.rs` | Use. `parent`, `columnCount`, `hasChildren` are private overrides in the base (`:518-520`), so a list model implements only `rowCount`, `data`, `roleNames` |
| Tree model base | `QAbstractItemModel` via `#[base]` | same header, `:279-281`; test input `crates/cxx-qt-gen/test_inputs/inheritance.rs` | Use. `rowCount`, `columnCount`, `index`, `parent` are pure virtual and must be overridden |
| Table base | `QAbstractTableModel` | Qt | Not needed: rows of one column |
| Qt's proxy models | `QSortFilterProxyModel` and the QML `SortFilterProxyModel` | Qt | Rejected by the stage's decisions (sorting and filtering never done by a Qt proxy) |
| QML-only models | `ListModel`, `DelegateModel` | Qt | Rejected: no Rust backing |
| Generic model crate | none found in the lock file or CXX-Qt | `Cargo.lock`; CXX-Qt issue 1512 (open) asks for boilerplate reduction | None exists; write our own |
| Model index | `cxx_qt_lib::QModelIndex` | `crates/cxx-qt-lib/src/core/qmodelindex.rs` (always compiled; no feature gate) | Enough for a tree (section 3.1) |
| Variant | `cxx_qt_lib::QVariant` | `src/core/qvariant/` | Holds the types in the table of 3.1; `qt_gui` adds `QColor`, `QFont`, `QImage` and relatives |
| Roles hash | `QHash<QHashPair_i32_QByteArray>` | `src/core/qhash/qhash_i32_qbytearray.rs` | Use |
| Roles vector | `QVector<i32>` and `QList<i32>` | `src/core/qvector/qvector_i32.rs`, `src/core/qlist/qlist_i32.rs` | Same C++ type in Qt 6; the example uses `QVector` |
| Strings and times | `QString`, `QByteArray`, `QDateTime` | `src/core/` | `QDateTime` converts to `QVariant` (`qvariant_qdatetime.rs`) |
| Item flags | `ItemFlag`, `ItemFlags = QFlags<ItemFlag>`, `ItemDataRole` | `src/core/qt.rs:343,413,418` | Present at the pin; a list model need not override `flags` |

### 2.2 Delivery to the GUI thread

| Candidate | Where from | Verdict |
| --- | --- | --- |
| `cxx_qt::Threading` and `CxxQtThread::queue` | `crates/cxx-qt/src/threading.rs`, `crates/cxx-qt/include/thread.h` | Use. One allocation-heavy post per call, so coalesce |
| Shared `Mutex<Vec<Diff>>` plus flag | std | Works, but the GUI thread takes a lock another thread may hold, which `ARCHITECTURE.md` section 15 forbids |
| `AtomicBool` plus `std::sync::mpsc::sync_channel` | std (docs/Async_And_Concurrency.md rule 10 names `sync_channel` for two synchronous threads) | Recommended; see 3.4 |
| `tokio::sync::watch` | locked crate | Latest-wins only: wrong for diffs, which must all be replayed |
| `QTimer::singleShot(0)`, `QMetaObject::invokeMethod` direct | Qt | Not bound by cxx-qt-lib; `queue` already wraps `invokeMethod` |

### 2.3 Model tester

| Candidate | Verdict |
| --- | --- |
| `QAbstractItemModelTester` (`qtbase/src/testlib/qabstractitemmodeltester.{h,cpp}`), Qt Test module, since 5.11, LGPL/GPL as Qt | Use, `Fatal` mode, declared from Rust |
| Our own invariant checker in Rust (replay the diffs on a `Vec` and compare with `rowCount`/`data` through the Qt API) | Also needed: the tester checks structure, not that the rows are the right ones |
| Qt Quick Test with a `ListView` and `count` assertions | Complements, does not replace: it does not check `index`/`parent`/`hasChildren` rules |
| A C++ shim wrapping the tester | Not needed (3.3) |

### 2.4 Stall detection and frame timing

| Candidate | Rust-only (no shim) | Sees a long `data()` or begin/end replay | Verdict |
| --- | --- | --- | --- |
| Watchdog thread plus heartbeat through `queue` | yes | yes (any GUI-thread hold) | Use; sees a stall in progress |
| `QAbstractEventDispatcher::awake`/`aboutToBlock` | yes (`extern "C++Qt"` type, `#[qsignal]`, `on_*`) | yes, per loop iteration, after the fact | Use; exact, but one iteration can hold several handlers |
| `QTimer` lateness | needs a `QTimer` declaration; no cxx-qt-lib binding | yes, quantised to the interval | Rejected: the heartbeat does the same with a thread |
| `QQuickWindow` signals | yes (`extern "C++Qt"`) | only frames, not other handlers | Use for frame times |
| `qt.scenegraph.time.*` and `QSG_RENDER_TIMING` | env or logging rules only | only render-loop steps | Cross-check; integer milliseconds |
| QML Profiler | no code needed | yes | Manual tool; the shell build deliberately disables the QML debugger (`crates/shell/build.rs`, `QT_TEST_MODULE` comment), enabled only in `zganda-test-qml` |
| GammaRay, Hotspot (KDAB) | n/a | yes | Manual tools (recalled); not part of a test |
| Rust crates (`nana-diagnostics`, `rightkit-*`, `stacker-gui`; found by search today) | partly | partly | Rejected: obscure, unvetted and each does what 60 lines do (rule 3 needs approval anyway) |

## 3. Reasoning per decision

### 3.1 Item models from Rust (question 1)

**Verified** in the pinned example `examples/qml_features/rust/src/custom_base_class.rs` and
`examples/todo_app/src/todo_list.rs`:

```rust
unsafe extern "C++Qt" {
    include!(<QtCore/QAbstractListModel>);
    #[qobject]
    type QAbstractListModel;
}
extern "RustQt" {
    #[qobject]
    #[base = QAbstractListModel]
    #[qml_element]
    type MailList = super::MailListRust;

    #[cxx_override] #[cxx_name = "rowCount"]
    fn row_count(self: &MailList, parent: &QModelIndex) -> i32;
    #[cxx_override]
    fn data(self: &MailList, index: &QModelIndex, role: i32) -> QVariant;
    #[cxx_override] #[cxx_name = "roleNames"]
    fn role_names(self: &MailList) -> QHash_i32_QByteArray;

    #[inherit] #[cxx_name = "beginInsertRows"]
    unsafe fn begin_insert_rows(self: Pin<&mut MailList>, p: &QModelIndex, first: i32, last: i32);
    #[inherit] #[cxx_name = "beginMoveRows"]
    unsafe fn begin_move_rows(self: Pin<&mut MailList>, sp: &QModelIndex, sf: i32, sl: i32,
                              dp: &QModelIndex, dc: i32) -> bool;
    #[inherit] #[cxx_name = "dataChanged"] #[qsignal]
    fn data_changed(self: Pin<&mut MailList>, tl: &QModelIndex, br: &QModelIndex,
                    roles: &QVector_i32);
}
```

- **Which virtuals can be overridden.** Any virtual method whose parameter and return types
  cxx-qt-lib binds: `rowCount`, `data`, `roleNames`, `index`, `parent`, `hasChildren`,
  `columnCount`, `canFetchMore`, `fetchMore` (the last two are in the pinned example, `:228-236`,
  `:440-447`). `#[cxx_override]` generates `... const noexcept override`
  (`crates/cxx-qt-gen/src/generator/cpp/method.rs:46-80`; output sample in
  `crates/cxx-qt-gen/test_outputs/inheritance.h`). `#[qinvokable]` is optional: `todo_app` overrides
  without it, and then no `Q_INVOKABLE` is emitted. `flags` can be overridden with
  `ItemFlags` (`src/core/qt.rs:413`), but `QAbstractListModel::flags` already gives
  `ItemIsSelectable | ItemIsEnabled` (and drag flags) for a valid index.
  `multiData(QModelIndex, QModelRoleDataSpan)` cannot be overridden: no `QModelRoleDataSpan`
  binding (verified absent in `crates/cxx-qt-lib/src/core/`). Qt's default `multiData` calls
  `data()` once per role, and Qt Quick's adaptor reads one role at a time anyway
  (`qqmldmabstractitemmodeldata.cpp:23-31`).
- **Inheritance of a tree model.** `QAbstractItemModel::parent` is declared next to
  `QObject::parent()`; the generated override takes `(QModelIndex const&)`, so it overrides
  the pure virtual. The test input `test_inputs/inheritance.rs` does this with
  `QAbstractItemModel` as base.
- **Protected methods.** `#[inherit]` generates
  `template <class... Args> R fooCxxQtInherit(Args... args) { return Base::foo(args...); }`
  inside the generated subclass (`crates/cxx-qt-gen/src/generator/cpp/inherit.rs`), so protected
  members work. The pinned book declares the `begin`/`end` functions `unsafe fn`
  (`custom_base_class.rs:141-198`); the unsafety is "you must call the matching `end`". The
  return type must be written: `beginMoveRows` returns `bool`, and omitting `-> bool` was the
  cause of CXX-Qt issue 697 (closed, answered). `createIndex(int, int, quintptr)` and
  `createIndex(int, int, const void*)` are both protected overloads (`qabstractitemmodel.h:396-397`);
  declare one `#[inherit] #[cxx_name = "createIndex"] fn create_index(self: &T, row: i32,
  column: i32, id: usize) -> QModelIndex;`. The wrapper forwards `Args...`, so the integer
  overload is chosen. Declaring `usize` maps to `std::size_t`; that converts to `quintptr`
  (recalled: same width on all targets we build; the build settles it).
- **`dataChanged` with roles.** Shown in the example (`custom_base_class.rs:78-91`, `:396-401`) as
  an inherited signal. `roles` is `&QVector_i32` built with `QVector::<i32>::default()` and
  `append`.
- **Types and features.** `QModelIndex`, `QVariant`, `QHash<i32,QByteArray>`, `QVector<i32>`,
  `QList<i32>`, `QByteArray`, `QString`, `QDateTime`, `QMap<QString,QVariant>` need no feature.
  `QColor`, `QFont`, `QImage` and `QVariant` conversions of them need `qt_gui`
  (`src/core/qvariant/mod.rs:270-290`). The shell already enables `qt_gui`, `qt_qml` and
  `qt_quickcontrols` (`crates/shell/Cargo.toml:38-42`).
  `QVariant` holds: `bool`, `i8..i64`, `u8..u64`, `f32`, `f64`, `QString`, `QByteArray`,
  `QDate`, `QTime`, `QDateTime`, `QUrl`, `QUuid`, `QStringList`, `QVariantList`, `QVariantMap`,
  `QVariantHash`, `QJsonValue`/`Object`/`Array`, geometry types, `QModelIndex`,
  `QPersistentModelIndex`, `QList<T>` of several scalars, and `*mut QObject`
  (directory listing of `src/core/qvariant/`). `QVariant::from(&T)` builds one;
  `value::<T>()` reads one. QML sees `u64` poorly (it becomes a double): avoid it in roles.
- **Tree model with `internalId`.** `QModelIndex` has `row`, `column`, `is_valid`, `parent`,
  `sibling*`, `internal_id() -> usize` and `internal_pointer_mut()`; no constructor but
  `default()` (`qmodelindex.rs:13-45, 98-103`). A tree model builds indexes only with
  protected `createIndex` (above), which is how Qt wants it, and reads the id back with
  `internal_id()`. So cxx-qt-lib's `QModelIndex` suffices. Missing: `QList<QModelIndex>`
  (CXX-Qt issue 1468, open; not needed here) and `QModelIndex::model()` (not needed). Pitfall:
  the mailbox tree's rows name their parent, so `index(row, 0, parent)` is a lookup in the
  flat rows; keep a `Vec` of children per parent, rebuilt on the GUI thread when the flat rows
  change, and use the flat row number as the internal id.
- **`#[qml_element]` and friends.** `qml_element`, `qml_uncreatable` and `qml_singleton` exist
  (book `bridge/extern_rustqt.md:62-78`; generator `generator/cpp/qobject.rs:69-77` emits
  `QML_NAMED_ELEMENT`, `QML_UNCREATABLE("Type cannot be created in QML.")`, `QML_SINGLETON`).
  `QML_ANONYMOUS`, `QML_INTERFACE`, `QML_ATTACHED`, `QML_FOREIGN` have no attribute (book TODO
  `:72-73`). A model created by Rust and handed to QML wants `qml_uncreatable`; the QML
  `model:` binding then comes from a property of a created object.

**Strongest alternative:** a C++ model class in the shim with Rust callbacks. It would make
`noexcept`, `const` and `multiData` negotiable, at the price of C++ outside what Qt demands
(the stage's decisions) and of a second place for every model fact (P6). Nothing found requires it.

### 3.2 `beginMoveRows` against `Moved`, and how Qt Quick treats each signal (question 2)

**Qt's rule (verified, `qabstractitemmodel.cpp:3101-3115` doc and `:3058-3078`, `:3184-3216`).**
`beginMoveRows(srcParent, first, last, dstParent, destinationChild)`: for a move down in the same
parent the rows are placed *before* `destinationChild`, so the new row of source row `i` is
`destinationChild - last - 1 + i`. `allowMove` returns `false` (and nothing is emitted) when the
parents are equal and `destinationChild` is in `[first, last + 1]`. `Q_ASSERT`s demand
`first >= 0`, `last >= first`, `destinationChild >= 0` (compiled out in a release Qt).
`endMoveRows` emits `rowsMoved(src, first, last, dst, destinationChild)`.

**Our rule (verified, `crates/domain/src/diff/list.rs:132-150`, `apply.rs:67-81`).**
`Moved{from, count: n, to}`: after the move the first moved row is at `to`; `from != to`;
`from + n <= ROW_MAX` and `to + n <= ROW_MAX` (`number/row.rs:16,45-50`).

**Conversion** (flat list, both parents the invalid index), with `n = count`, `last = from + n - 1`:

| Case | `destinationChild` | Check |
| --- | --- | --- |
| `to < from` (up) | `to` | `to < from`, so outside `[from, last + 1]`: allowed |
| `to > from` (down) | `to + n` | the first moved row ends at `dest - n = to`; `to + n > from + n = last + 1`: allowed |

Edge cases: (a) `from == to` is unrepresentable (`Moved::new` rejects it), and it is the
only no-op, so `beginMoveRows` returns `true` for every valid `Moved`; still write
`assert!`/`expect` on the result (P11), not `if`. (b) `to + n <= ROW_MAX = 2^31 - 1`, so the
destination fits `i32` for the down case; convert with `i32::try_from`, never `as`. (c) The
destination may equal `rowCount()` (append at the end), which Qt allows (doc example "6 existing
rows, `destinationChild` is 6"); `apply` requires the moved run at `to` to lie inside the list,
so `to + n <= len` and `dest <= len` always holds. (d) Overlapping ranges (a move by less than
`n`) are fine in Qt; `rotate_left`/`rotate_right` in `apply` does the same. (e) After
`beginMoveRows` and before `endMoveRows` the Rust rows must be rearranged by exactly the
`rotate` that `apply` performs, because `endMoveRows` fixes persistent indexes and emits
`rowsMoved` against whatever `rowCount()` says (`qabstractitemmodel.cpp:3219-3236`).

**Qt Quick agrees (verified).** `QQmlDelegateModel::_q_rowsMoved` computes
`to = sourceStart > destinationRow ? destinationRow : destinationRow - count` and calls
`_q_itemsMoved(sourceStart, to, count)` (`qmlmodels/qqmldelegatemodel.cpp:2091-2104`), i.e. it
converts back to our "after" coordinates. A replay that follows the table above is therefore a
no-op conversion for the view.

**How Qt Quick 6.12.1 treats each signal (verified in `qtdeclarative/src/`):**

| Signal | What `QQmlDelegateModel` and `ListView` do |
| --- | --- |
| `rowsInserted` / `rowsRemoved` | `qqmldelegatemodel.cpp:2056-2090`, `:1671-1700`: shifts the model index of each *cached delegate* (visible and buffered rows, not the model), updates its compositor, emits one change set. It trusts the signal's counts (`m_count += count`), not `rowCount()` |
| `rowsMoved` | above; `_q_itemsMoved` (`:1883-1915`) renumbers cached delegates in the affected range and the compositor makes a move change set. Within one parent only; a move across parents becomes remove plus insert |
| `dataChanged` with roles | `_q_dataChanged` (`:2138-2143`) then `QQmlDMAbstractItemModelData` notify (`qqmldmabstractitemmodeldata_p.h:106-150`): only the properties of the named roles emit their change signals on the cached delegates in the range; `data()` is then called again when a binding re-reads (`qqmldmabstractitemmodeldata.cpp:23-31`: every property read calls `aim->data` on a valid index, there is no per-delegate cache) |
| `dataChanged` with an empty role list | the same code notifies every role property of every cached delegate in the range (`:140-143`). Use an explicit roles vector for the "row arrived" case |
| `modelReset` | via `modelAboutToBeReset`; if the role names did not change, `handleModelReset` (`:2004-2054`) sets every delegate's index to -1 and removes then inserts the whole range; the view then calls `regenerate()` which clears all delegates and `setPosition(contentStartOffset())`, cancelling the flick (`qquickitemview.cpp:1367-1388, 1987-2005`). If the role names *changed* it also reloads the model. Every reset therefore loses scroll position |
| `layoutChanged` | no hint: treated as a reset (`qqmldelegatemodel.cpp:2157-2185`, last branch). `VerticalSortHint`: every row marked changed with an empty role list. `HorizontalSortHint`: ignored. `rowsAboutToBeMoved`, `layoutAboutToBeChanged`, `rowsAboutToBeInserted` are not connected at all (`:346-355`) |
| Timing | changes go into a `QQmlChangeSet` and are applied by the view in `polish()`, once per frame (`qquickitemview.cpp:1389-1401`); several replays between two frames cost one layout |

Costs that follow: the work of a replay on the view side is proportional to the cached
delegates plus the compositor's range count, not to a million rows; the model side is
proportional to what the Rust code does between `begin` and `end`.

### 3.3 `QAbstractItemModelTester` from Rust (question 3)

**What it is (verified, `qtbase/src/testlib/qabstractitemmodeltester.h:36-60`, `.cpp`).** A
`QObject` (Qt Test module, feature `itemmodeltester`, on by default,
`configure.cmake:25-29`). Constructors: `(QAbstractItemModel*, QObject* parent = nullptr)` which
uses mode `QtTest`, and `(QAbstractItemModel*, FailureReportingMode, QObject* parent = nullptr)`.
`FailureReportingMode` is a nested `enum class { QtTest, Warning, Fatal }`. `setUseFetchMore(bool)`
since 6.4. The constructor calls `qFatal` on a null model and runs all tests once at once.

**Modes (verified, `.cpp:1034-1090`).** `QtTest` calls `QTest::qVerify`, which ends in
`QTestLog::addFail`, which only forwards to the *installed loggers*
(`qtestlog.cpp:455-472`; `loggers` is empty outside `QTest::qExec`, `:100-133`). Reading the
code, a failure outside `qExec` is then silent. This must be confirmed by a planted violation
before anyone relies on it, but it is the reason not to use the two-argument constructor.
`Warning` logs to category `qt.modeltest` with `qCWarning`; counting those needs a message
handler, and `qInstallMessageHandler` is not bound in cxx-qt-lib (`src/core/qtlogging.rs` binds
only `qt_message_output`, `qFormatLogMessage`, `qSetMessagePattern`). `QT_FATAL_WARNINGS=1`
in the environment would make a warning fatal, but also every other Qt warning, which may be
what a test wants. `Fatal` calls `qFatal`: message with the statement, file and line on stderr,
then abort. In a test run that is a failed test with an explanatory stderr; it kills the whole
test process, so one process per random sequence, or print the seed first.

**What it checks.** On every row, column, reset and layout signal and on `dataChanged`:
`runAllTests` = basic non-destructive calls, `rowCount`/`columnCount` consistency,
`hasIndex`, `index` (same index twice, sibling relations), `parent` (round trip, recursive walk
of the whole tree through `checkChildren`, `.cpp:555-640`) and `data` (row 0 roles that must be
strings, fonts, colours, alignment; `.cpp:685-735`). Specific checks: before/after counts for
insert, remove and move (`rowsAboutToBeInserted`... `rowsMoved`), model-in-flight state
(`ChangeInFlight`, `:100-111`), persistent index updates, `hasChildren` against `rowCount`.
**Cost:** `checkChildren` visits every row and calls `index`, `parent` and `hasIndex` per
cell, once per signal, so it is O(rows) per signal; do not attach it to a million-row model.
Tens to hundreds of rows with random diffs is the intended use. It calls `data()` itself, so
a "request the row" side effect runs for rows 0 and others it touches. It never emits
`layoutChanged`-like changes, and does not attempt destructive tests (its own documentation).

**Declaring it with no C++ of ours (analysis, not built).** The mechanisms, in order of
preference:

1. cxx-qt-lib's `rust::cxxqtlib1::make_unique`/`new_ptr` templates, which `kde.rs:107-118` and
   `quicktest.rs` (`test_setup_new`) already use, forward their arguments to the constructor.
   (`cxx_qt::Constructor` is for Rust-defined QObjects, not for a Qt class; `make_unique` is
   the documented way, `book/src/concepts/instantiating_in_rust.md`.)
2. The `QAbstractItemModel*` argument comes from the model's `Upcast` (`book/src/concepts/casting.md`:
   `upcast_ptr`/`upcast_mut`) and the parent `QObject*` likewise.
3. `include!(<QtTest/QAbstractItemModelTester>)` in an `unsafe extern "C++"` block, as
   `quicktest.rs` does for `<QtQuickTest/quicktest.h>`, then `type QAbstractItemModelTester;`
   (opaque, accessed behind `UniquePtr`). `new_ptr` with the model as parent hands ownership to
   Qt and avoids a `UniquePtr` that outlives the model.
4. **The enum is the only snag.** cxx's shared enum would generate a different C++ type, and
   cxx-qt-lib itself works round this with a C++ alias in a header (`using QImageFormat =
   QImage::Format`, `crates/cxx-qt-lib/include/gui/qimage.h:23`), which is not available to us
   without a header. What is available: a hand-written `ExternType` in Rust,

   ```rust
   #[repr(transparent)] #[derive(Clone, Copy)]
   pub struct ReportingMode(i32);
   // SAFETY: C++'s `enum class FailureReportingMode` has an int underlying type and the
   // values QtTest = 0, Warning = 1, Fatal = 2 (qabstractitemmodeltester.h:46-50).
   unsafe impl cxx::ExternType for ReportingMode {
       type Id = cxx::type_id!("QAbstractItemModelTester::FailureReportingMode");
       type Kind = cxx::kind::Trivial;
   }
   ```

   and `type FailureReportingMode = super::ReportingMode;` in the bridge. The `type_id!` path is
   `A::B`, which cxx writes out as a qualified C++ name, and a class scope qualifies just as a
   namespace does (**recalled** from cxx's documentation, not verified here; the smallest
   experiment is the one declaration and a build). If cxx refuses it, the fallback that stays
   Rust-only is the `(model, parent)` constructor plus the `QT_FATAL_WARNINGS` route, which does
   not work either (`QtTest` mode ignores warnings). Then the smallest shim is one header of
   four lines, `using ModelTesterMode = QAbstractItemModelTester::FailureReportingMode;` and a
   `make`-free declaration; no `.cpp` file. I would not accept that without the developer asking.
5. **Linking.** `CxxQtBuilder::qt_module("Test")` is a plain name (`crates/cxx-qt-build/src/lib.rs:601-611`),
   so `.qt_module("Test")` links `Qt6Test`. `crates/shell/build.rs` already puts the QtTest
   headers on the system include path (it lists `QuickTest`, whose headers include `QtTest`
   ones; the `Test` directory itself would have to be added to `QT_MODULES` or
   `system_dirs`, otherwise the include fails the warnings-as-errors build: **recalled**, to be
   checked in the build). Two cautions: (i) `qt_module` links every binary of the crate, and the
   generated bridge object references `QAbstractItemModelTester`'s symbols from the library,
   so a per-binary `rustc-link-arg-bin` (as the build script does for QuickTest) is not
   enough as long as the declaration is in the library; put the tester in a bridge file that is
   added to `BRIDGES` only when a cargo feature is on, and give the test binaries
   `required-features`. (ii) CXX-Qt supports `#[cfg(feature = "...")]` on bridge items
   (`CHANGELOG.md`, "cfg attributes", and `cfgs.rs` test files), which is the other route.

**Strongest alternative:** a Qt Test case in C++ run by `QTest::qExec` (the mode that works
as designed). Rejected: it is C++ of ours outside the shim and cannot be driven by random Rust
diff sequences. CXX-Qt's own maintainers advise exactly Qt Test or Qt Quick Test for UI tests
(issue 1304, answered).

### 3.4 Threading (question 4)

**`Threading` (verified, `crates/cxx-qt/src/threading.rs`, `include/thread.h`,
`include/threading.h`, `crates/cxx-qt-gen/src/generator/rust/threading.rs`).**
`impl cxx_qt::Threading for T {}` in the bridge generates `qt_thread() -> CxxQtThread<T>`
(`Send + Sync + Clone`, two pointers, a `shared_ptr` to a guarded pointer plus a
`std::shared_mutex`). `queue(f)` with `F: FnOnce(Pin<&mut T>) + Send + 'static` returns
`Result<(), ThreadingQueueError>`:

| Error | Meaning |
| --- | --- |
| `ObjectDestroyed` | the QObject is gone (pointer nulled by its destructor); also a warning is printed if it dies between post and run |
| `InvokeMethodFailed` | `QMetaObject::invokeMethod(..., Qt::QueuedConnection)` returned `false` |
| `Unknown` | any other code |

`shell/object.rs` already treats `ObjectDestroyed` as benign and anything else as fatal; that
is the right policy.

**Cost per call** (read from `thread.h:63-95` and the generated Rust): one `Box<dyn FnOnce>` and
one `Box<QueuedFn>` on the Rust side; an atomic `shared_ptr` copy; a shared lock on the
object's `shared_mutex`; a lambda moved into Qt's functor slot object (one allocation) inside a
`QMetaCallEvent` (second allocation); `QCoreApplication::postEvent` takes the thread's
post-event-list lock and calls `dispatcher->wakeUp()` (`qcoreapplication.cpp:1660-1695`), a
syscall or run-loop signal. Order of microseconds, which is why a flood of tiny posts must be
coalesced. I did not measure it.

**Does Qt coalesce?** No, for these events. `QCoreApplicationPrivate::compressEvent` merges only
`Timer` events for the same timer id and `Quit` (`qcoreapplication.cpp:1709-1745`); a
`MetaCall` event is never compressed. The bound must come from the senders, as the
architecture says.

**Closure execution and locks.** The closure runs on the object's thread holding the
`shared_mutex` in shared mode; `queue` also takes it shared; the destructor takes it exclusive.
So other threads never block the GUI thread except for the nanoseconds of the exclusive
acquisition in the destructor (shutdown). A panic in the closure crosses `extern "C++"`
into Qt's event loop and aborts, which is what `docs/ANALYZER-CONFIG.md` records for
the stage 0 abort tests.

**At most one delivery queued per model, the rest travels with it.** Sketch:

```rust
struct Mailbox<T> { tx: SyncSender<T>, armed: AtomicBool }   // shared by the producers
// producer thread
mailbox.tx.send(diff)?;                          // bounded: the producer may wait, never the GUI
if !mailbox.armed.swap(true, Ordering::AcqRel) { // false -> true: nobody has queued a drain
    thread.queue(move |model| model.drain())...; // drain is the only thing queued
}
// GUI thread, in drain()
mailbox.armed.swap(false, Ordering::AcqRel);     // swap, not store: pairs with the producer's swap
while let Ok(diff) = rx.try_recv() { model.replay(diff); /* stop after a time slice */ }
```

Clearing the flag *before* draining means a producer that sends after the clear queues a new
drain (perhaps one that finds nothing: harmless); one that sent before the clear is seen by the
`try_recv`, because the GUI's `swap` reads the producer's release-write. A drain that stops at
its time slice with items left must queue itself again from the GUI thread (`self.qt_thread()
.queue(...)` posts to the model's own thread, so input events interleave); set the flag back
to `true` first.

Synchronisation primitive: atomic plus `std::sync::mpsc::sync_channel`. `try_recv` takes no
lock another thread can hold (the std channel is lock-free for this flavour; **recalled** from
the std source, to be confirmed in `references/ref-docs/rust` when written). The alternative,
`Mutex<Vec<_>>` swapped out by the GUI thread, holds a lock for a few instructions but is a
lock "another thread may hold" in the letter of `ARCHITECTURE.md` section 15, and a poisoned
mutex is a panic path. `docs/Async_And_Concurrency.md` rules 10 and 12 allow either; the
channel needs no extra rule. The bound of the channel and what happens when it is full (the
producer waits, or the whole backlog is replaced by one `Reset`) is a law-of-views decision, not a
CXX-Qt one. Do not call `queue` while holding any lock the drain also takes.

### 3.5 qmllint and QML registration (question 5)

- **What is generated (verified).** `qmltyperegistrar` is run over moc's metatypes JSON plus
  CXX-Qt's `builtins.h` (`crates/cxx-qt-build/src/lib.rs:889-912`) with no foreign types of
  Qt's (`crates/qt-build-utils/src/tool/qmltyperegistrar.rs:59-80`). A base it does not know is
  written as the `prototype` by name (`qqmltypesclassdescription.cpp:137-158`, "superClassCandidate").
  So the `.qmltypes` of a Rust list model reads `prototype: "QAbstractListModel"` with no import
  that provides it. The `qmldir` written by CXX-Qt has no `depends` line unless asked
  (`qt-build-utils/src/qml/qmldir.rs:59-61`; `QmlModule::depend`, `cxx-qt-build/src/qml_modules.rs:35-38`).
- **Cause and fix (verified by running `qmllint` 6.12.1 today on hand-written files in
  `/private/tmp/claude-501/s/194677548049/scratchpad/r1/{a,b}`).** Module `a`: a `plugin.qmltypes`
  with one component `prototype: "QAbstractListModel"` and a `qmldir` without `depends`; a
  `ListView { model: MessageModel {} }` gave exactly the stage 0 warnings,
  `QAbstractListModel was not found ... [import]` and `Type MessageModel is used but it is not
  resolved [unresolved-type]`. Module `b`: the same with `depends QtQml.Models` in the `qmldir`:
  both warnings gone. Reason (verified in source): `QtQml.Models` exports `QAbstractListModel`
  and `QAbstractItemModel` as uncreatable `AbstractListModel`/`AbstractItemModel` since 6.5
  (`qmlmodels/qqmlmodelsmodule_p.h:39-55`), and qmllint imports the modules a `qmldir` depends on
  with an invalid prefix, so their internal type names become visible
  (`qmlcompiler/qqmljsimporter.cpp:455-485`, `:264`).
  **So `.depend("QtQml.Models")` on the `QmlModule` in `crates/shell/build.rs` is the fix**:
  no suppression, no lint weakened (rule 2). The cost: importing `org.zganda.shell` loads
  QtQml.Models at run time (it is in the Qt install the program already needs; whether it adds
  start-up time is not measured). The real `.qmltypes` of the build was not re-linted: the
  experiment used a faithful copy of its shape (`target/cxxqt/qml_modules/org/zganda/shell/plugin.qmltypes`).
- **Roles are not typed.** qmllint cannot know the role names, so delegates use
  `required property` and `modelData`-free access; a typo in a role name is found at run time
  only. Qt Quick Test must cover each role.
- **Tracker.** No open issue about the base class itself. Related: 1344 (closed, injects
  `QML_FOREIGN` for `std::int32_t` and friends so those resolve), 1343/1370/1374 (closed,
  qmllint support and book), 657 (open, run qmllint when registering a module), 1450 (open,
  `Q_CLASSINFO`), 1143 (open, qmldir features).

### 3.6 Record and aggregate objects (question 6)

- Auto-generated setters compare with `==` and return without emitting if equal
  (`crates/cxx-qt-gen/src/generator/rust/property/setter.rs`, "don't want to set the value
  again and reemit the signal, as this can cause binding loops"). Property types therefore need
  `PartialEq`. CXX-Qt issue 1000 (open) asks to reconsider this.
- Each setter emits its own change signal at once, so a queued closure that sets five
  properties makes five signals and QML bindings may run on a half-updated record.
- **Shared `NOTIFY`** (verified, `examples/qml_features/rust/src/properties.rs:24-27`;
  book `extern_rustqt.md:155-200`): `#[qproperty(T, name, READ, NOTIFY = changed)]` on every
  property, with `changed` declared as a `#[qsignal]`. The closure writes the fields through
  `rust_mut()` and calls `changed()` once. The getters are generated (`READ`); no setter, so
  QML cannot write them, which a read-only record wants.
- `Q_GADGET` value types: not supported (issue 352 open); `QVariantMap`/`QJsonObject`
  properties exist (`QMap<QString,QVariant>`; `QJsonObject` is new in 0.10.0) but lose static
  types for qmllint and cost a conversion per change. Rejected for records; fine for a bag of
  optional extras.
- `i64` becomes `qlonglong`; QML numbers are doubles, so counts above 2^53 round (a million is
  fine).
- Absent record (`Presence::Absent`) wants a property such as `present: bool` in the same
  notify group.

### 3.7 Stall detector and frame times (question 7)

**Watchdog thread through the queue (Rust only, verified feasible from 3.4).**
A `Heartbeat` QObject (Rust, `Threading`, `qml_uncreatable`) lives on the GUI thread. A Rust
thread loops: `let t0 = Instant::now(); queue(|_| ack.store(now))`, then polls the atomic at about
2 ms until it changes or 16 ms pass; if 16 ms pass, record `Stall{started: t0}` and keep polling
until the ack, recording the full length. Sees any hold of the GUI thread, a long `data()` call
and a long begin/end replay included, *while it lasts*. Weaknesses: it measures the latency of
a posted event, so a loop iteration made of many 5 ms handlers shows as one stall; a loaded
host (the Linux machine shares the Mac's cores) produces false stalls from thread
scheduling (the architecture's 16 ms is tight; measuring the GUI thread's CPU time instead
would need `clock_gettime`/`thread_info`, no crate adopted: recalled).

**Dispatcher signals (Rust only; verified in source that each platform dispatcher emits them:
`qeventdispatcher_unix.cpp:440,454`, `_glib.cpp:389-409`, `_cf.mm:262,450-453`,
`qcocoaeventdispatcher.mm:803-821`, `_win.cpp:485,569`).** `QAbstractEventDispatcher::instance()`
is static; declare the type with `extern "C++Qt"` and `#[qsignal] fn awake(...)`,
`#[qsignal] fn aboutToBlock(...)` (`qabstracteventdispatcher.h:89-90`), and connect with the
generated `on_awake`/`on_about_to_block` (closures are `FnMut + Send + 'static`, book
`extern_rustqt.md:285-296`). The time from `awake` to the next `aboutToBlock` is one loop
iteration, which on the GUI thread includes timers, posted events, QML bindings, `polish`, and
the whole render step of the basic or software render loop. It sees a long `data()` or replay
exactly, but only at the end, and cannot separate two handlers in one iteration. Both signals
fire for every iteration, so the cost is two timestamp reads. Whether the `offscreen`
platform's dispatcher behaves the same is not read (the platform plugin is not in
`references/ref-docs/`); the smallest experiment is a counter of `awake` over one second.

**Reporting to a test.** Detector state is an `Arc<Mutex<Vec<Stall>>>` or a few atomics (max
length, count, first start); the test asserts it empty after the scenario and prints the
stall's start offset and length. For `zganda-test-qml` (QML tests run inside
`quick_test_main`), `main` checks the detector after `quick_test_main` returns and exits
non-zero; a QML test can read it through a Rust invokable on the setup object
(`quicktest.rs` shows such an object). The detector must not be linked into shipping builds
(cargo feature, as for the tester), and it must be planted-tested: a `data()` that sleeps
20 ms must trip it (rule 5).

**QTimer lateness** adds nothing the heartbeat lacks and has no cxx-qt-lib binding. **QML
profiler / KDAB tools**: interactive, not tests; the QML debugger is off in shipping builds
by decision. **`qt.scenegraph.time.renderloop`** (`scenegraph.qdoc:613`; `QSG_RENDER_TIMING=1`
turns it on, `qsgdefaultcontext.cpp:73-78`) logs per-frame steps to stderr; the software loop
prints `Frame rendered with 'software' renderloop in %dms, polish=%d, sync=%d, render=%d,
swap=%d, frameDelta=%d` (`qsgsoftwarerenderloop.cpp:180-189`), whole milliseconds; the threaded
loop prints GUI-thread polish/lock/blocked-for-sync times (`qsgthreadedrenderloop.cpp:1753`).
Parsing needs the program's stderr (a subprocess) because no message handler is bound.

**Frame times for a scripted scroll and a jump.**
- Signals (`qquickwindow.cpp`): `afterAnimating` is emitted on the GUI thread
  (`:3240-3250`); `frameSwapped`, `beforeFrameBegin`, `afterFrameEnd`, `beforeRendering`,
  `afterRendering` come from the render thread under the threaded loop (`:2576`, `:3194`,
  `:3219`). In the software loop everything runs on the GUI thread (`qsgsoftwarerenderloop.cpp:
  120-189`). Connect with `on_`/`connect_` and `ConnectionType::DirectConnection`; the closure
  is `Send`, so write timestamps to atomics or a channel. Frame time is the difference of
  successive `frameSwapped` (or `afterFrameEnd`, which also fires under `QQuickRenderControl`).
- Scripting: Qt Quick Test has `mouseWheel`, `waitForRendering` and `wait` (`TestCase.qml`) and
  `ListView.positionViewAtIndex`; its `benchmark_` functions run repeatedly through Qt Test's
  benchmark machinery (`TestCase.qml:114-135`), at its own precision. A scripted flick:
  `mouseWheel` steps with `wait(16)` between, recording `frameSwapped` deltas.
- Headless: Qt Quick on `offscreen` uses the `software` backend and loop (stage 0 recorded
  "Frame rendered with 'software' renderloop", `docs/ANALYZER-CONFIG.md:1145`). What carries
  meaning there: **GUI-thread work** (delegate creation, bindings, `data()`, polish, the model
  replay, and the software raster itself, which is CPU). What does not: GPU time, vsync
  pacing, texture upload, and any absolute figure against a GPU frame budget; the desktop
  style's painting cost is partly in the raster, so it counts only relatively. The real display
  run (Metal on the host, a GPU on Linux) is the only source for frame pacing and for the
  threaded loop's blocked-for-sync time. Where `QSG_RENDER_LOOP=basic|threaded` is forced
  (`qsgrenderloop.cpp:228-238`) the choice should be recorded with each result.

### 3.8 CXX-Qt releases and tracker (checked today with `gh api`, read only)

- Releases: latest is **v0.10.0** (2026-08-24); none since. The pin `2e0365c` (2026-11-17) is
  already on `main`; `main` is now `e3e4033` (2026-12-10), eight commits ahead:
  #1503 (moc output directory), #1510 (**release builds now define `QT_NO_DEBUG`**), #1516
  (Cargo warnings), #1522, #1520 (`QCommandlineOption` flags), #1519 (removes
  `link_qt_object_files`), #1521, #1523. None is the QML-order fix (already in the pin).
- Issue to know before moving the pin: **1514 (open)**: with `QT_NO_DEBUG` the safe `QList`
  mutators (`remove`, `insert`, `reserve`) do an unguarded out-of-bounds operation because
  their only bound check is a `Q_ASSERT`. The roles vector uses `append` only; keep it so.
- Open and relevant: 1155 (`Threading` only on Rust-defined QObjects, so no `queue` on a
  `QAbstractItemModelTester` or an imported object: we do not need it), 352 (`Q_GADGET`), 1468
  (`QList<QModelIndex>`), 1512 (model boilerplate idea), 1000 (setter equality), 1450
  (`Q_CLASSINFO`), 1304 (UI tests from Rust: maintainers say use Qt Test / Qt Quick Test).
  Closed and relevant: 40 (list models), 427 (safety of `QAbstractItemModel`), 697
  (`beginMoveRows` needs `-> bool`), 719/724/750 (`internalId`, `internalPointer` added). No
  issue mentions `QAbstractItemModelTester` or `createIndex` problems.

## 4. Conflicts, pitfalls, what only a build settles, the developer's choices

**Conflicts with the architecture or rules**

- **None blocks the design.** Two statements need a refinement, not a change: (a) section 13
  says an item model "never emits `layoutChanged`"; Qt's source adds that any `modelReset` also
  loses the scroll position and destroys all delegates, so the "law of views allows a reset"
  clause deserves a note on its price. (b) Section 15's "no lock another thread may hold" is
  met only by the atomic-plus-channel shape, not by a `Mutex<Vec>`.
- **Rule 2 and `clippy`.** Every `#[inherit] unsafe fn` and the hand-written `ExternType`
  need `unsafe`, allowed only in the shim and the shell (`Cargo.toml:213-221`); the generated
  `unsafe` blocks are already accepted by the workspace lints. `noexcept` overrides on
  `data()` mean a violated invariant aborts (P11), as intended.
- **Rule 20/QML.** Role access in delegates is untyped for qmllint (3.5).

**Pitfalls**

- `data()` and the other overrides take `&self` and are `const`: use `RefCell` or `Cell`
  inside the Rust struct for the cache and the request queue; the GUI thread is the only user.
- Each delegate property read calls `data()`; a `Kirigami` delegate reading five roles calls it
  five times per row per binding change. Keep `data()` O(1), allocation-free where possible, and
  return the same `QVariant` types per role.
- `dataChanged` with an empty role list notifies every role on every cached delegate; always
  pass the roles.
- `beginMoveRows`' result must be honoured even though it cannot be `false` here.
- `QAbstractItemModelTester` is O(rows) per signal (3.3); `Fatal` aborts the process.
- Linking `Qt6Test` into shipping binaries, and the QuickTest/QML-debugger side effect the
  build script already documents, are the reasons to gate the tester and detector by feature.
- Moving the pin past `282b887` changes release builds (`QT_NO_DEBUG`); re-run the gate and
  re-read 1514 (rule 23).

**Only a build or a measurement settles**

1. That `type_id!("QAbstractItemModelTester::FailureReportingMode")` with a `Trivial` newtype
   compiles through `make_unique`/`new_ptr` (smallest experiment: one bridge, one test that
   constructs the tester on a model with a deliberately wrong `rowCount` and expects an abort).
2. That `QtTest` mode is silent outside `qExec` (the same experiment with the two-argument
   constructor).
3. That `QtTest` headers are on the include path (`QT_MODULES`/`system_dirs` in
   `crates/shell/build.rs`) and `Qt6Test` links on macOS (framework) and Linux.
4. `createIndex` with `usize` on both platforms; `beginMoveRows` as declared.
5. The real `qmllint` run of the shell's generated module with `depend("QtQml.Models")`.
6. Whether `awake`/`aboutToBlock` fire on the `offscreen` platform's dispatcher, and the
   stall detector's false-positive rate on the loaded host.
7. Per-post cost of `queue` and the drain slice length that keeps a replay under 16 ms.
8. Whether `try_recv` on `sync_channel` takes any lock (read `std`'s source at the pinned
   toolchain).

**Choices that are the developer's**

- Tester failure mode and process model (`Fatal`, one process per sequence) and whether to
  accept a four-line header if cxx refuses the nested enum.
- Cargo feature or separate test crate for the tester and the detector.
- `Mutex<Vec>` against atomic plus `sync_channel`, and the channel's bound and full policy.
- Shared-`NOTIFY` records against one property per field.
- Whether `.depend("QtQml.Models")` is accepted (it is a QML module dependency, not a
  crate; I recommend it).
- Whether to move the CXX-Qt pin (not recommended before a release; no fix is waiting).

## Sources

- Repository: `crates/shell/build.rs`, `src/kde.rs`, `src/quicktest.rs`, `src/object.rs`,
  `crates/domain/src/diff/{list,apply}.rs`, `crates/domain/src/number/row.rs`,
  `ARCHITECTURE.md` sections 13, 15, `docs/Async_And_Concurrency.md`, `docs/REGISTER.md`
  (pin entry), `docs/ANALYZER-CONFIG.md:1145`.
- CXX-Qt `2e0365c` (`references/ref-docs/cxx-qt/`): `book/src/concepts/{inheritance,casting,
  instantiating_in_rust}.md`, `book/src/bridge/{extern_rustqt,extern_cppqt,shared_types}.md`,
  `examples/qml_features/rust/src/{custom_base_class,properties}.rs`,
  `examples/todo_app/src/todo_list.rs`, `crates/cxx-qt/{src/threading.rs,include/thread.h,
  include/threading.h}`, `crates/cxx-qt-gen/src/generator/{cpp,rust}/...`,
  `crates/cxx-qt-gen/test_{inputs,outputs}/inheritance.*`, `crates/cxx-qt-lib/src/core/
  {qmodelindex,qt,qtlogging}.rs`, `crates/cxx-qt-build/src/{lib,qml_modules}.rs`,
  `crates/qt-build-utils/src/{lib.rs,tool/qmltyperegistrar.rs,qml/qmldir.rs}`, `CHANGELOG.md`.
- Qt 6.12.1: `qtbase/src/corelib/itemmodels/qabstractitemmodel.{h,cpp}`,
  `qtbase/src/corelib/kernel/{qcoreapplication.cpp,qabstracteventdispatcher.*,
  qeventdispatcher_*}`, `qtbase/src/plugins/platforms/cocoa/qcocoaeventdispatcher.mm`,
  `qtbase/src/testlib/{qabstractitemmodeltester.*,qtestlog.cpp,qtestresult.cpp}`,
  `qtdeclarative/src/qmlmodels/{qqmldelegatemodel.cpp,qqmldmabstractitemmodeldata*,
  qqmlmodelsmodule_p.h}`, `qtdeclarative/src/quick/items/{qquickitemview.cpp,qquickwindow.cpp}`,
  `qtdeclarative/src/quick/scenegraph/...`, `qtdeclarative/src/qmlcompiler/qqmljsimporter.cpp`,
  `qtdeclarative/src/qmltyperegistrar/qqmltypesclassdescription.cpp`,
  `qtdeclarative/src/qmltest/TestCase.qml`.
- Run today: `qmllint 6.12.1` over two hand-written modules (scratch directory, nothing in the
  repository); `gh api` read-only on `KDAB/cxx-qt` (releases, tags, compare `2e0365c...main`,
  issues 40, 352, 697, 1000, 1155, 1304, 1343, 1344, 1468, 1512, 1514 and search); one Kagi
  search for Rust stall-detector crates.
