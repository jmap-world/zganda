# Stage 6 research: assistive technology for lists and trees, and the bounded row cache

Researcher R3. Read on 2026-12-11. Qt is the pinned 6.12.1 source under
`references/ref-docs/qt/` (paths below are relative to it unless they start with `docs/` or
`crates/`). Nothing was built, installed or opened; the Linux machine was not used.

Marks: **verified** is a file and line read, a page read or a command run today; **recalled** is
memory, unchecked; **inferred** is a conclusion drawn from verified code that only a build or a
screen reader can confirm.

## 1. What I would propose

### Part A: assistive technology

1. **Record the truth in `docs/REGISTER.md` as three facts, not two.** At 6.12.1 (a) Qt Quick gives
   a `ListView` no count, no position and no selection that macOS or AT-SPI can read: a screen
   reader sees only the delegates that exist, about twenty of a million, as the children of the
   list. (b) `QAccessibleViewportInterface`, the new "item range and total count" interface that
   `ListView` implements, is read by no bridge except Android's. So the existing entry "the list
   view interface is a preview, behaviour may change" understates the gap: today it does nothing
   on the two platforms we ship first. (c) `TreeView` and `TableView` are plain flickables to
   assistive technology; a tree item has no level, no set size, no position, and on macOS no role
   (it falls to "group"). Nothing in the 6.13 development branch closes (a) or (b); it adds a tree
   level attribute and, for `TableView` only, a focus event for the current cell (section 4).
2. **Set only what Qt lets QML set, on both views, and nothing of our own** (rule 20). On the
   `ListView`: `Accessible.role: Accessible.List` (without any `Accessible` property the view is
   not a node at all, and on macOS a role-less item is ignored). On each delegate:
   `Accessible.name` (a Kirigami `SubtitleDelegate` already takes it from `text`),
   `Accessible.description` for the subtitle, `Accessible.selectable`/`selected`. On a tree
   delegate: `Accessible.role: Accessible.TreeItem`, `Accessible.expandable`/`expanded`, and an
   explicit `Accessible.name` (the desktop style's `TreeViewDelegate` sets none, section 3.2).
   Embed the row's position in the name or description only if the developer wants it ("5 of
   1,000,000"); it is a string built in QML from a count the model offers, so it needs the
   developer's decision (section 7, choice 2).
3. **Take the evidence in three tiers, none of which needs a person:**
   (i) an in-process dump of Qt's own `QAccessibleInterface` tree on the `offscreen` platform on
   both operating systems (what Qt computes: role, name, state, child count, interfaces);
   (ii) the platform tree through the bridge: macOS `AXUIElement` (a small Swift or `osascript`
   reader on the host) and Linux AT-SPI (needs the `xcb` or `wayland` platform, a session bus and
   the accessibility bus: it does not work on `offscreen`, which has no bridge at all);
   (iii) one pass by a person with VoiceOver and, where a desktop exists, Orca, for what the dumps
   cannot show (phrasing, "N items", whether moving past the last real delegate scrolls).
   The dumps prove what is exposed; only (iii) proves what a user hears.
4. **What the stage can truthfully claim** is "this is the tree a platform gets, and these are the
   things it does not get", recorded as a table in `docs/REGISTER.md` with the tool output as
   evidence, not "the message list is accessible".

### Part B: the row cache

1. **Key the cache by row identifier (`u64`), count-bounded, recency-evicted.** `Changed` marks an
   entry stale and re-requests it while keeping the old row on show; `Removed` evicts the ids in
   the run (read from the id vector before it shrinks); `Inserted` and `Moved` touch nothing;
   `Reset` clears. A position-keyed cache would have to be re-keyed by every diff and can pair an
   answer with the wrong row.
2. **Crate: `quick_cache::unsync::Cache`** (0.8.0, MIT, 2026-12-07) is the strongest candidate on
   fit: `get(&self)` matches CXX-Qt's `data(self: &T, ...)`, capacity can be by weight, one new
   package in the lock. The strongest rival is **`lru` 0.19.2** (exact LRU, far more used, but
   `get(&mut self)` needs a `RefCell`, and three RustSec advisories in its linked-list `unsafe`).
   Against both stands **our own clock cache on `std`** (about 80 lines of safe Rust). I rank them
   in section 3; none is decided in `docs/DEPENDENCIES.md`, so the developer decides.
3. **Requests: dedupe, one flush per event-loop turn, newest wins, bounded.** `data()` on a miss
   puts the id in an insertion-ordered pending set (`indexmap`, already decided) and queues one
   flush; the flush sends the whole set of still-unanswered ids as one `Want` to the reader over a
   latest-wins slot; the reader answers newest first; answers return through the already planned
   one-delivery-at-a-time queue. The model cannot see rows leave the view, so staleness is bounded
   by a cap on the unanswered set, oldest dropped first, not by detecting departure (section 3.4).
4. **Not recommended:** a cache keyed by position window; a Qt proxy model; a `fetchMore`-style
   model (Qt's examples append, they do not window a known count).

## 2. The field

### 2.1 Assistive technology: what each Qt Quick type becomes (all verified at 6.12.1)

| Item | Accessible class (file) | Role as the bridges see it | Notes |
| --- | --- | --- | --- |
| `ListView` | `QAccessibleQuickListView` (`qtdeclarative/src/quick/accessible/qaccessiblequicklistview.cpp`) | `Client` unless `Accessible.role` is set | In the tree only if `isAccessible` (any `Accessible` property). Implements the viewport interface. No table, selection or attributes interface |
| `ItemDelegate`, Kirigami `SubtitleDelegate` | `QAccessibleQuickItem` | `ListItem` (`QQuickItemDelegate::accessibleRole`, `quicktemplates/qquickitemdelegate.cpp:97`) | Name from `text` unless set; its template children are hidden from the tree |
| `TreeView`, `TableView` | `QAccessibleQuickFlickable` (class chain walk, `qtbase/src/gui/accessible/qaccessible.cpp:783`) | `Client` | Viewport interface with `isIndexed() == false`; no table interface |
| `TreeViewDelegate` (Basic and desktop style) | `QAccessibleQuickItem` | `ListItem`, inherited from `ItemDelegate` | No override in `quicktemplates/qquicktreeviewdelegate.cpp`; no expandable state set |
| Kirigami Addons table delegates | `QAccessibleQuickItem` | `Table`, `Row`, `Cell` by `Accessible.role` | Role labels only; no `QAccessibleTableInterface` behind them (`kirigami-addons/src/tableview/private/*.qml`) |

### 2.2 What each bridge does with the properties QML can set (verified)

| Property | macOS (`plugins/platforms/cocoa/`) | Linux AT-SPI (`gui/accessible/linux/`) |
| --- | --- | --- |
| role `List` / `ListItem` | `AXList` / `AXStaticText` (`qcocoaaccessibility.mm`, role map) | `ATSPI_ROLE_LIST` / `LIST_ITEM` (`qspiaccessiblebridge.cpp:163-165`) |
| role `Tree` / `TreeItem` | `AXOutline` / no entry, so the fallback `AXGroup` | `ATSPI_ROLE_TREE` / `TABLE_CELL` (`qspiaccessiblebridge.cpp:167-169`) |
| role `Client` (the default) | ignored: `isIgnored` drops it, children move up | `ATSPI_ROLE_FILLER` |
| name | `AXValue` for `StaticText`/`ListItem`; `AXTitle` is withheld for `StaticText` (`qcocoaaccessibilityelement.mm:540`) | name |
| description | `AXDescription` (the element's "label", line 680) | description |
| `selected`, `selectable` | not mapped: no selected attribute in `qcocoaaccessibilityelement.mm`; only `accessibilitySelectedChildren` from a selection interface, which Qt Quick lacks | `STATE_SELECTED`, `STATE_SELECTABLE` (`qspi_constant_mappings.cpp`) |
| `expandable`, `expanded` (6.12) | `AXExpanded` attribute when `state.expandable` (lines 820, 848) | `STATE_EXPANDABLE`, `STATE_EXPANDED`, and change events (6.12 notes: `whatsnew612.qdoc:828`) |
| `focusable` | not exposed per element | `STATE_FOCUSABLE` |
| tree level | none | `level` object attribute is bridged (`atspiadaptor.cpp:2485`), but Qt Quick supplies none: `QAccessibleQuickItem::attributeKeys` returns only `Locale` (`qaccessiblequickitem.cpp:937`) |
| set size, position in set | none | none at 6.12.1 |
| child index and count | `accessibilityChildren` = realised delegates | children = realised delegates; list items marked `STATE_TRANSIENT` (`atspiadaptor.cpp:1723`) so clients do not cache them |

### 2.3 Evidence tools

| Tool | Platform | Needs | Reads | Verdict |
| --- | --- | --- | --- | --- |
| `QAccessible::queryAccessibleInterface(QObject *)` from a C++ or declared-from-Rust test | both, any platform plugin incl. `offscreen` | a shown `QQuickWindow`; nothing else | Qt's tree before any bridge | **Use.** Not exposed to QML; see 3.6 |
| `QTestAccessibility` (`qtbase/src/testlib/qtestaccessible.h`) | both | C++ header-only, QtTest | events sent | Optional: shows which events (focus, state change) fire |
| Swift or `osascript` AX reader (`AXUIElementCreateApplication`, System Events `entire contents`) | macOS host | Accessibility permission for the terminal; a window shown | the real `NSAccessibility` tree | **Use.** `swift` and `osascript` exist here (checked); Xcode's Accessibility Inspector does not (no `Xcode.app`, only Command Line Tools) |
| Accessibility Inspector (GUI) | macOS | full Xcode | same | Useful for a person; cannot run unattended |
| `busctl`/`gdbus` against the AT-SPI bus; `pyatspi`; `dogtail`; Accerciser | Linux | `xcb`/`wayland` platform; `at-spi2-core`; session bus; `AT_SPI_BUS_ADDRESS` or `QT_LINUX_ACCESSIBILITY_ALWAYS_ON` | the real AT-SPI tree | **Use where a session exists.** Needs installing: not done |
| VoiceOver, Orca | macOS, Linux | a person | what is spoken | **Use once, by a person** |

## 3. Reasoning per decision

### 3.1 How a list of a million rows reaches assistive technology

Verified chain, from `ListView` outwards:

- The factory in `qtdeclarative/src/quick/accessible/qquickaccessiblefactory.cpp` creates
  `QAccessibleQuickListView` for the class `QQuickListView`, regardless of `isAccessible`. But
  `QAccessibleQuickItem::parent()` and `childItems()` skip items with `isAccessible == false`
  (`qaccessiblequickitem.cpp`, `unignoredChildren`), so a `ListView` that has no `Accessible`
  property is not a node: its delegates attach to the nearest accessible ancestor. **Set
  `Accessible.role: Accessible.List`.** Even then the default role `Client` would be ignored on
  macOS (`isIgnored` lists `Client`), which is why the role is needed, not decoration.
- `childCount()` is the number of accessible child items of the view: the realised delegates
  (`accessibleUnignoredChildren` recurses through the non-accessible `contentItem`). With
  `cacheBuffer` that is the visible rows plus the buffered ones. **A row that is not instantiated
  does not exist** for a screen reader: not countable, not reachable by navigation, not
  selectable. The model's row count does not appear anywhere in this chain.
- The count and position the user would want ("row 5 of 1,000,000") are in
  `QAccessibleQuickListView`: `contentSize()` is `{1, count}`, `position()` and `viewportSize()`
  are fractions of `count` (`qaccessiblequicklistview.cpp:17-80`), `isIndexed()` is true, and
  `setPosition()` calls `positionViewAtIndex`. The interface is `\preliminary` (`qaccessible.cpp`,
  "QAccessibleViewportInterface", `\since 6.12`).
- **No bridge in qtbase 6.12.1 reads it except Android**: `grep ViewportInterface` over all of
  `qtbase/` and `qtdeclarative/` finds the interface itself, the two Quick implementations, and
  `plugins/platforms/android/androidjniaccessibility.cpp:1009`. Not the Cocoa plug-in, not the
  AT-SPI adaptor, not Windows UIA. The 6.12 release notes name TalkBack as the consumer
  (`qtdoc/doc/src/whatsnew/whatsnew612.qdoc:907`).
- Selection: `QAccessibleQuickItem::interface_cast` offers only the action, attributes, value and
  text interfaces (`qaccessiblequickitem.cpp:841`). There is no `QAccessibleSelectionInterface`
  and no table interface, so macOS `accessibilitySelectedChildren` and the AT-SPI Selection and
  Table interfaces are absent. `Accessible.selected` on a delegate reaches AT-SPI as
  `STATE_SELECTED`; on macOS nothing carries it.
- Current row: `QQuickItemView` gives the current delegate `setFocus(true)`
  (`items/qquickitemview.cpp:1841`) and the view is a focus scope (`:1803`); an accessible
  delegate that gains active focus sends `QAccessible::Focus` (`items/qquickitem.cpp:4242`). So
  keyboard movement in a `ListView` does reach a screen reader as a focus change **if the
  delegate is an accessible item** (inferred; needs a run). There is no
  `ActiveDescendantChanged` anywhere in Quick.
- Scrolling sends `ScrollingStart`, `ScrollingEnd` and a throttled `ScrollingPositionChanged`
  (`items/qquickflickable.cpp:356, 3443, 3496`), which tells a client the content moved, not what
  the new rows are.

What a screen reader can therefore learn at 6.12.1: a list, whose children are about twenty list
items, each with the name and description we give it. It cannot learn that there are a million.
**Inferred, not verified:** VoiceOver and Orca will derive "N items" from the realised children,
and a user who steps past the last realised delegate depends on the view scrolling on the focus
or `showOnScreen` request. Only a run settles that.

### 3.2 What our QML can legitimately set (rule 20)

All verified in `quick/items/qquickaccessibleattached.cpp` and `.../qaccessiblequickitem.cpp`.
The attached type offers `name`, `description`, `role`, `focusable`, `selectable`, `selected`,
`expandable`, `expanded` (the last two `\since 6.12`), `ignored`, `labelledBy`, `labelFor`, `id`
and the action signals. Setting any property makes the item accessible and creates its interface.
`QAccessibleQuickItem::state()` starts from the attached state, so `Accessible.expandable` and
`Accessible.expanded` work for any role, not only the `Button` special case at line 438.

- `ListItem` sets no default `focusable` (the `setRole` switch, `qquickaccessibleattached.cpp`
  lines 442-480, covers buttons, check boxes, text); a delegate that should be a focus target
  sets `Accessible.focusable: true` or has `activeFocusOnTab`.
- Changing a role later sends no event ("There is no way to signify role changes", same file).
  Set it once, statically.
- `ItemDelegate` (and Kirigami's delegates, which derive from it) get their name from `text`
  through `maybeSetAccessibleName` and hide `contentItem`, `background` and `indicator` from the
  tree; the desktop style's `ItemDelegate.qml:78` hides its label too (`Accessible.ignored`).
  **Kirigami sets no accessible description for the subtitle** (`delegates/SubtitleDelegate.qml`
  has no `Accessible`; only its documentation example does, in `TitleSubtitleWithActions.qml:34`):
  our delegate must set `Accessible.description`.
- **The desktop style's `TreeViewDelegate` (`qqc2-desktop-style/org.kde.desktop/TreeViewDelegate.qml`)
  never sets `text`**: its label shows `controlRoot.model.display` and is not ignored. The
  delegate therefore has an empty accessible name and a child static-text item. Qt's own change
  for the 6.13 `TableView` delegate "names it after the display role and ignores its Label"
  (section 4) for the same reason. Kirigami has no tree delegate (`grep` over
  `kirigami/src/` finds none), so the mailbox tree uses Qt's `TreeViewDelegate` (rule 3) with
  `Accessible.name: model.display` and `Accessible.ignored: true` on the label: two lines of
  QML, no machinery.
- The model's `Qt::AccessibleTextRole` and `Qt::AccessibleDescriptionRole` mean nothing to Qt
  Quick: no code in `qtdeclarative/src` reads them (`grep` found only the labs `TableModel`
  column naming them, and `QStandardItem` accessors). They are not in the default `roleNames()`.
  The widgets' item-view accessibility reads them; Quick does not. Do not define them for Quick.

### 3.3 Why the tree gets less than the list

Verified at 6.12.1: `TableView` and `TreeView` reach `QAccessibleQuickFlickable` through the class
chain (`QQuickTreeView` to `QQuickTableView` to `QQuickFlickable`; `qtbase/.../qaccessible.cpp:783`
walks the metaobjects). That class is non-indexed (`qaccessiblequickflickable.cpp:62`) and offers
no table, row, cell, level or selection. Widgets have all of these (`QAccessibleTree` and the
table classes; `widgets/accessible/itemviews_p.h`), and the Cocoa bridge has a full table
synthesis for them (`qcocoaaccessibilityelement.mm:86-340`), which a Quick view can never use
because it exports no `QAccessibleTableInterface`. On macOS a `TreeItem` has no role map entry
and becomes `AXGroup` (the fallback at `qcocoaaccessibility.mm:191`); on AT-SPI it is
`TABLE_CELL` (`qspiaccessiblebridge.cpp:169`), with no `level`. A flat `ListItem` is the better
mapped role on both platforms (`AXStaticText`, `LIST_ITEM`), so for a few hundred mailbox rows
the choice between `ListItem` with `expandable` and `TreeItem` is a developer decision that a
VoiceOver pass should inform (section 7, choice 3).

Also verified: `TableView` delegates do not take focus while navigating; Qt's own fix (6.13
development) states that "keyboard navigation moves the current cell ... but screen readers did
not follow it" (section 4). `ListView` is not affected (3.1). So at 6.12.1 **keyboard navigation
inside the tree is invisible to a screen reader unless the delegate takes active focus** — the
mailbox tree should be tried both with Qt's `TreeView` and with a `ListView` over the same
flattened rows (the model already arranges them flat), because the second gets the current-item
focus event for free. Neither claim is verified end to end: it is the first experiment in 6.

### 3.4 The row cache: candidates

What the project has decided. `docs/DEPENDENCIES.md` (read whole) has no cache or LRU crate.
`indexmap` 2.14.2 (judged 2026-09-05; any crate; status "at first use"; its first user adds
`hashbrown` to the pure crates' `disallowed-types`) is the only decided keyed-collection crate.
`docs/Data.md` rule 11 lets a crate that is not pure use a hash map "to look things up, never to
produce an order": the shell is not one of the four pure crates (their `clippy.toml` bans
`std::collections::HashMap`), so a hash-keyed cache there is allowed. `Async_And_Concurrency.md`
rule 10 (every channel bounded, saying what a full one does) governs the request path.
**No decided crate serves as a bounded LRU map**, and none owes anything by that route.

Candidates, judged by the criteria of `DEPENDENCIES.md` (crates.io API read today; sources read
under the scratch directory `/private/tmp/claude-501/s/194677548049/scratchpad/r3/`):

| Candidate | Version, date, licence | Maintenance | Lock impact | `unsafe` (lines naming it in `src/`) | Verdict |
| --- | --- | --- | --- | --- | --- |
| `quick_cache` (`unsync::Cache`) | 0.8.0, 2026-12-07, MIT; MSRV 1.95 (toolchain 1.100.1) | one owner (arthurprs); 8 releases since 2025-12; no advisory in OSV | adds 1 package; its `equivalent`, `hashbrown` 0.17 and `foldhash` 0.2 are already locked; with `default-features = false` and `custom-hasher`, no `parking_lot` (0 in `Cargo.lock`) | 44 | **Strongest.** `get(&self)`; weights; S3-FIFO with ghost entries, so not strict LRU |
| `lru` | 0.19.2, 2026-11-23, MIT | one owner (jeromefroe); 12 releases since 2025-12; **RUSTSEC-2021-0130, RUSTSEC-2026-0002, RUSTSEC-2026-0253** (last fixed 0.18.2) | adds 1 package; `hashbrown` 0.17 shared | 95 | **Strongest rival.** Exact LRU; `get(&mut self)`; no weights |
| `hashlink` (`LruCache`) | 0.12.3, 2026-12-09, MIT/Apache | owners djc, kyren; 5 releases | adds 1 package; `hashbrown` 0.17 shared | 104 | Credible; same shape as `lru`, no advisory found; larger surface than needed |
| `clru` | 0.6.3, 2026-03-02, MIT | one owner; 1 release since 2025-12 | needs `hashbrown` ^0.16: **a second `hashbrown`**, which `multiple_crate_versions` reports | n/a | Rejected: second version |
| `schnellru` | 0.2.4, 2025-01-03, MIT/Apache | no release in 23 months | `ahash` | n/a | Rejected: not recently released |
| `moka` / `mini-moka` | 0.12.16 / 0.10.3 | `moka` active; `mini-moka` last 2024-01 | large trees, background threads or locks | n/a | Rejected: built for concurrent use; we are single-threaded |
| `uluru` | 3.1.0, MPL-2.0 | no release since 2024-04 | none | few | Rejected: MPL-2.0 not in the allow list; fixed small capacity array, linear scan |
| `lru-mem`, `caches` | 0.3.0 (2023), 0.3.0 (2025-01) | stale | n/a | n/a | Rejected: stale, tiny user base |
| `std` clock cache (our own) | n/a | ours | none | none (`forbid`-able) | **Rival to every crate**: about 80 lines: `Vec<Slot>`, a `HashMap<Id, usize>`, a clock hand, a `Cell<bool>` referenced bit per slot |
| `indexmap` LRU | already decided | ours | none | none | Rejected: recency means moving an entry to the end, `shift_remove` is O(n) |

Fair statement of the contest:

- **`quick_cache` for.** `data()` is a `const` method in Qt and CXX-Qt declares it
  `fn data(self: &T, ...)` (`references/ref-docs/cxx-qt/crates/cxx-qt-gen/test_inputs/inheritance.rs:52`),
  so a hit that must record recency needs interior mutability; `unsync::Cache::get(&self)`
  provides it (`unsync.rs:139`), where `lru::LruCache::get` takes `&mut self` and forces a
  `RefCell` (a borrow panic in a re-entrant `data()` call is a P11 stop). Its weighter can bound
  bytes, which matters once rows carry a snippet. Smaller `unsafe`, no advisory.
- **`quick_cache` against.** S3-FIFO keeps a new entry in a small queue and promotes it only
  after it is touched again (`shard.rs`, max reference counter 3). A row just delivered survives
  if QML reads it more than once, which it does only because a delegate reads one role per
  property: retention would depend on how many roles the delegate reads. It also keeps ghost
  entries (bounded). Behaviour is harder to state as a property test than LRU's.
- **`lru` for.** Exact, easily predicted: "the N most recently asked rows are resident" is a
  property the generators can check. Most used (about 157 million recent downloads).
- **`lru` against.** `&mut self` and `RefCell`; three advisories in 2026 and 2021, two of them
  from its `unsafe` linked list (a use after free and an aliasing violation); each was fixed
  quickly, which is also evidence of attention.
- **Our own clock on `std` for.** Zero dependency, zero `unsafe`, `get(&self)` through `Cell`,
  exact bound, all checkable against a model by the project's own property tests. **Against.**
  Rule 3 says adopt before writing; a second-chance clock is a well-known algorithm but we would
  own its bugs, and the weight bound is more code.

My ranking: `quick_cache` if the developer accepts a clock-like (not LRU) policy; `lru` if exact
recency matters more than `&self`; our own clock if no new dependency is wanted. The deciding
experiment is small: replay a recorded `data()` call trace from a scroll over 1,000,000 rows
(realistic delegate role reads) against each and compare hit rates and placeholder counts.
If adopted, the first user owes (per the register's "Its first user adds" column): a row in the
Data table; a `deny.toml` edge naming `zganda-shell` only; the lock check for a second version
(`hashbrown`, `foldhash`); a planted violation (another crate depends on it). It must also turn off
`parking_lot` and take no `stats`. A trial build under the workspace lints is cheap because the
dependency's code is not linted, only our calls.

### 3.5 Eviction policy and what the diffs do

Plain recency by id against "keep the window around the visible rows":

- **A window keyed by position** needs the model to know the visible range, which it does not:
  it learns of rows only through `data()` calls (`QQmlDMAbstractItemModelData::metaCall` reads
  `aim->index(...).data(role)` once per role property read,
  `qtdeclarative/src/qmlmodels/qqmldmabstractitemmodeldata.cpp:228`; verified). A delegate that
  stays alive is never asked again, so "recently asked" is the closest observable to "near the
  view", and a position window would need a QML hint on `contentY` (`indexAt`) to work. It would
  also be keyed by something every `Inserted`, `Removed` and `Moved` invalidates: re-keying the
  cache is O(size) per diff, and an answer that arrives after a diff can be filed under the wrong
  position.
- **Keyed by id, a diff changes nothing** except: `Removed` evicts the ids in the run (read them
  from the id vector before it is shortened; O(run), or clear the cache when the run exceeds the
  cache size); `Reset` clears; `Changed` is the interesting one.
- **`Changed` (`ListDiff::Changed`, `crates/domain/src/diff/list.rs:43`): the id is unchanged,
  the row is stale.** Options: drop the entry (the view re-reads, gets a placeholder, flickers) or
  **keep it, mark it stale, re-request, and emit `dataChanged` for the run on arrival** (the old
  text stays until the new arrives). I recommend the second. Emit `dataChanged` at once for the
  run as well, so delegates that exist re-read and any that were showing a placeholder re-ask.
  A `Changed` over a very large run should be measured: how much of `dataChanged` the delegate
  model spends on rows that have no delegate was not read (`_q_itemsChanged`,
  `qqmldelegatemodel.cpp:2138`, takes the range at face value).
- **Size.** Count-bounded is enough to start: about four screens plus `cacheBuffer` is under a
  hundred rows; a few thousand rows is cheap (a million rows keep 8 MB of ids anyway) and absorbs
  a jump back. The exact number and whether to weigh bytes are measurements (section 6).
- **Placeholder.** Return the same fixed-height placeholder with an `isPlaceholder` role so the
  delegate can draw a skeleton; never a different height (rows are one height).

How others do it (read-only): Qt's own examples do not window a known count. The widgets
`fetchmore` example and the Quick `threadedfetchmore` example **append**: `canFetchMore` and
`fetchMore` add a block of rows to a growing model, the threaded one with a worker and a "loading"
row (`qtdeclarative/examples/quick/models/threadedfetchmore/threadedfetchmoremodel.cpp`, verified).
That fits an unknown total, not our known million. Thunderbird's thread pane keeps only the rows
in view and "some rows just off-screen", with spacer rows above and below and a buffer sized from
the visible count (`source-docs.thunderbird.net/en/latest/frontend/trees.html`, read today); its
`fillRow` "is usually called one frame after `index` is set", so a row is filled once per
rendered frame, not per scroll event. Both confirm the shape but say nothing of a cache or of
request shaping. KDE's PIM models: recalled only (the entity tree model fetches in batches); not
read.

### 3.6 Shaping the requests

Facts first (verified in Qt's source unless marked):

- Delegates are created for the visible rows plus `cacheBuffer` (the latter asynchronously;
  `items/qquicklistview.cpp:2874`); with `reuseItems` a delegate leaving the view is pooled and its
  `index` changes on reuse (**recalled**), which re-reads the roles. Each read of a role property
  calls `data()` once (`qqmldmabstractitemmodeldata.cpp:228`).
- The model therefore sees a burst of `data()` calls, one per role per row, during one layout
  pass, and never sees a row leave.

Shape recommended (a proposal to test, not a measured result):

1. `data()` on a miss: look the id up (O(1): `ids[row]`, then the cache), and on a miss insert the
   `(id, row)` into a bounded insertion-ordered `pending` set and return the placeholder. A second
   miss for the same id in the same turn is a no-op.
2. The first insertion of a turn queues one zero-delay call back onto the model's own thread
   (CXX-Qt's `qt_thread().queue`, already the project's means for delivery). Calls made during the
   layout pass accumulate; the flush runs after it.
3. The flush sends **the whole set of unanswered ids** as one `Want` to the reader through a
   latest-wins slot (`tokio::sync::watch`, rule 10's "latest wins"): the reader replaces its
   pending `Want` and serves the newest ids first. A flood is bounded by construction: one slot, and
   the set is capped.
4. **Cap the set, newest wins.** The oldest unanswered ids are dropped when it passes, say, a few
   hundred. This is the only form of "drop requests for rows that left the view" that is safe:
   the model cannot tell visible from departed, and dropping a request for a row that is still on
   screen leaves its placeholder with nobody to re-ask. The oldest are, after a fast scroll, almost
   certainly gone; the residual hazard (a row stays visible while the cap's worth of newer rows is
   asked after it) is a test to write. If it matters, one QML hint can settle it: the model gets
   `first`/`last` from `ListView.indexAt` on `onContentYChanged`, debounced. That is a
   QML-to-model call per frame; I would not add it before the measurement.
5. Answers arrive through the planned single delivery. For each `(id, row)` of the answer: insert
   in the cache; if `ids[row] == id` emit `dataChanged(row)`; if not (a diff shifted it) search the
   id vector linearly (8 MB scan, about a millisecond) and emit at the row found, or drop it if
   absent. To avoid the scan, adjust each pending row through every diff (as Qt does for
   persistent indexes): O(pending) per diff, and pending is capped.
6. The bound on what is outstanding is the cap on `pending` plus one in flight; `Async` rule 10's
   "say what happens when full" is: the oldest id is dropped (never the flush, never the GUI
   thread). `try_send` and `watch::send` never wait.

## 4. What the newer sources say (rule 8, rule 23)

Read today from `code.qt.io/cgit/qt/qtdeclarative.git` and `qtbase.git`, branch `dev` (the 6.13
line), the logs of the accessibility directories:

- `qaccessiblequicktableview.cpp` exists on `dev` (2026-09-30, "TableView: follow the current cell
  with accessibility focus"). It adds a focus event for the current cell and `focusChild()`; the
  commit message says delegates "do not take focus while navigating", which confirms the 6.12.1
  gap for `TableView`, and renames the Basic `TableViewDelegate` after the display role. **It
  adds no table, row, cell or selection interface.** Whether `TreeView`, a subclass, inherits it
  is not stated (inferred yes; not read).
- `QQuickAccessibleAttached` gains `levelAttribute` (2026-10-18, QTBUG-75004, QTBUG-119057): the
  tree level for AT-SPI's `level` attribute.
- qtbase adds `QAccessible::Attribute::PositionInSet` and `SizeOfSet` (2026-08-31, QTBUG-149577)
  with the Windows UIA mapping; the AT-SPI mapping to `posinset` and `setsize` follows
  (2026-09-08). No macOS mapping, and no Quick property to set them was seen in the log.
- Already in 6.12.1 as we read it: the `ListView`/`Flickable` viewport interfaces (2026-06-19 and
  2026-07-02), expandable states (2026-07-30), and the macOS `expandable` mapping (2026-07-28),
  all "Pick-to: 6.12".
- No change was seen that makes macOS or AT-SPI read the viewport interface, or that gives a
  `ListView` a table or selection interface. The macOS log shows table-cell work for widgets
  (2026-11) and nothing for Quick lists.

Third-party issues found by search (`LASTRADA-Software/morph#1212`, `getlinda/linda#123`) report
the same gap from application authors; they are not primary sources and I used none of them.
`bugreports.qt.io` timed out on direct reads; QTBUG-141051 ("item views report the accessible name
for any string role except Description") is a title only, unread, and concerns widgets.

## 5. Register entries tested against the source

| Entry in `docs/REGISTER.md` | Still true at 6.12.1? | Suggested change |
| --- | --- | --- |
| "Qt Quick's table and tree views expose no table or tree to a screen reader" | **Yes** (3.3). Also true on `dev` | Add: no level, set size or position; macOS role of a tree item is "group"; keyboard focus does not follow the current cell (6.13 `dev` fixes `TableView` only) |
| "Qt Quick's list view accessibility interface is a preview" | True, but understates | The interface is `\preliminary` and **no macOS or AT-SPI code reads it**; so a screen reader gets neither the total nor the position of a list. Reword as a gap, not a risk of change. Add a second entry: selection is not exposed on macOS |
| "KDE tests Kirigami with Orca only" | Not examined (outside this area) | none |

New entries I would propose from this research, each with its evidence: a list's children are the
realised delegates only; the desktop style's `TreeViewDelegate` has no accessible name; a
`ListView` without an `Accessible` property is not in the tree.

## 6. What only a build or a measurement can settle

Smallest experiments, in order of value:

1. **Dump the tree.** A test window with a `ListView` (role `List`, 1,000,000 synthetic rows,
   `ItemDelegate` or a Kirigami delegate with name and description) and a `TreeView`, on
   `offscreen`; call `QAccessible::queryAccessibleInterface` on the view and print recursively
   role, name, description, state bits, `childCount`, and which interfaces
   (`viewportInterface()`, `tableInterface()`, `selectionInterface()`) are non-null. Expect: about
   twenty children, a viewport interface on the list only, a flickable one on the tree. Reading
   `QAccessibleInterface::state()` needs a bitfield struct that CXX cannot declare, and
   `QAccessible::Role`/`Text` are enums: so a Rust test needs either a small C++ helper in the
   shim (`state_bits(iface) -> u32`), which the shim rule allows only if no declaration can do it,
   or a C++ test executable outside `crates/shell`. Nothing in QML can read the tree: Qt Quick
   Test and the `Accessible` attached type expose no `QAccessibleInterface` (`grep QAccessible`
   in `src/qmltest` finds nothing). QML can only read back what it set.
   `QAccessible::isActive()` is false without a bridge, so Qt Quick sends no events on `offscreen`
   (`qaccessible.cpp:885-897`); the tree can still be queried (the doc says so). Calling
   `QAccessible::setActive(true)` (internal, `qaccessible.cpp:902`) would activate events:
   **recalled** that Qt's autotests do so; their sources are not in `ref-docs/`.
2. **Read the macOS AX tree** of the same window with a Swift or `osascript` reader: confirm
   `AXList`, `AXStaticText`, the child count and the missing selected state. Needs the terminal
   granted Accessibility; opens a window; this is the "evidence on a desktop" of rule 16, on the
   host.
3. **Linux.** The machine has no desktop session, and `offscreen` has no accessibility bridge
   (`grep -i accessib plugins/platforms/offscreen/` finds nothing; `xcb` and `wayland` create
   `QSpiAccessibleBridge`). What can still be observed there: experiment 1 on `offscreen`, which
   proves what Qt computes on Linux too. What needs more: AT-SPI proper needs an X or Wayland
   platform (Xvfb or a headless compositor: **recalled**; neither installed), `at-spi2-core`, a
   session bus and `QT_LINUX_ACCESSIBILITY_ALWAYS_ON` or `AT_SPI_BUS_ADDRESS`
   (`gui/accessible/linux/dbusconnection.cpp:36-118`, `qaccessible.cpp:70-77`: verified), then
   `busctl`/`pyatspi` to read it. Orca itself needs a real session. A web page that I read
   (a test-skill registry) said `QT_ACCESSIBILITY=1` switches Qt's accessibility on; I found no such
   variable in Qt's source and did not rely on it.
4. **A person with VoiceOver, and with Orca where a desktop exists.** Adds what no dump shows:
   exact phrasing ("list, 22 items" or not); whether arrow keys past the last realised row scroll
   the view; whether the current row is announced as selection moves (focus event versus nothing);
   how a tree item with `expandable` and a role of `ListItem`, `TreeItem` or none is read; whether
   `description` is read; behaviour when a diff inserts rows above the current row; latency during
   a fast scroll. The register's "KDE tests with Orca only" already says macOS is untested upstream.
5. **Cache.** The `data()` trace replay of 3.4 against `quick_cache`, `lru` and a clock; the
   per-layout number of `data()` calls and distinct ids on a fast fling over a million rows (the
   "thousands" in the brief is not measured here); the effect of `cacheBuffer` and `reuseItems` on
   them; the cost of `dataChanged` over a large `Changed` run; whether a borrow of a `RefCell`
   could ever be live across a re-entrant `data()`.

## 7. Conflicts, pitfalls and the developer's choices

**Against the design.** None of the sources argues against Rust, CXX-Qt, `ListView`, one-height
rows or §9 and §13. Two statements in them need care:

- §9's "A row not yet loaded is shown as a placeholder and announced as changed when it arrives"
  is correct for sighted use; for assistive technology a placeholder row is an item named by
  whatever the delegate sets, so a placeholder must set an accessible name that says it is
  loading (or `Accessible.ignored`) and the arrival must change it; a `dataChanged` that changes
  `text` produces a name change event (`NameChanged`, posted on macOS as a title change,
  `qcocoaaccessibility.mm:80`; recalled for AT-SPI).
- The umbrella spec's §6.6 "how Qt Quick exposes a list and a tree to assistive technology" is
  answered above; the REGISTER entry (5) should change.

**Pitfalls.**

- The viewport interface being `\preliminary` is not the risk; that nothing consumes it is.
- `Accessible.role` changes are silent; set it statically.
- A delegate built from `Item` and `Label`, not a `Control`, is not accessible unless it sets an
  `Accessible` property.
- `quick_cache`'s MSRV (1.95) is under our toolchain (1.100.1), but a crate published four days ago
  clears Cargo's three-day age by one day.
- `lru` `get` mutating through a `&self` `data()` means `RefCell`; a panic from a re-entrant
  borrow is a stop (P11).
- A `Changed` diff that also moved rows is two diffs by the law of views; the cache logic does not
  need to know.
- Do not key anything by `QModelIndex`; do not use `QPersistentModelIndex` for pending rows (a
  million-row model pays for each).

**Choices that are the developer's.**

1. Which cache: `quick_cache` (clock-like, `&self`, weights), `lru` (exact, `RefCell`, advisory
   history) or our own clock on `std`. Adopting either crate is a rule 3 decision, one at a time.
2. Whether the accessible name of a message row carries its position ("5 of 1,000,000"). It would
   be composed in QML from a count and an index through `i18n` with placeholders (rule 9), and the
   count comes from the model, so it is presentation logic in QML that §13 says QML does not hold.
   Without it a screen reader cannot know the total at all today.
3. Mailbox tree: Qt's `TreeView` with `TreeViewDelegate`, or a `ListView` over the flattened rows
   (which the model already arranges), with `ListItem` plus `Accessible.expandable`/`expanded`
   and the depth in the name. The second gets the current-item focus event and the better-mapped
   role; the first is the "tree" the user expects. A VoiceOver pass decides.
4. The record in `docs/REGISTER.md`: reword the two entries and add those of section 5.
5. Whether the model may take a visibility hint from QML (4. in 3.6).

## 8. Sources

Verified, local (under `references/ref-docs/qt/`): `qtdeclarative/src/quick/accessible/`
(`qaccessiblequickitem.cpp`, `qaccessiblequicklistview.cpp`, `qaccessiblequickflickable.cpp`,
`qquickaccessiblefactory.cpp`); `qtdeclarative/src/quick/items/qquickaccessibleattached.cpp`,
`qquickitem.cpp`, `qquickitemview.cpp`, `qquickflickable.cpp`, `qquicklistview.cpp`;
`qtdeclarative/src/quicktemplates/qquickitemdelegate.cpp`, `qquickcontrol.cpp`,
`qquicktreeviewdelegate.cpp`; `qtdeclarative/src/qmlmodels/qqmldmabstractitemmodeldata.cpp`,
`qqmldelegatemodel.cpp`; `qtbase/src/gui/accessible/qaccessible.cpp`, `qaccessible_base.h`,
`qaccessible.h`; `qtbase/src/gui/accessible/linux/atspiadaptor.cpp`, `dbusconnection.cpp`,
`qspiaccessiblebridge.cpp`, `qspi_constant_mappings.cpp`;
`qtbase/src/plugins/platforms/cocoa/qcocoaaccessibility.mm`, `qcocoaaccessibilityelement.mm`;
`qtbase/src/plugins/platforms/android/androidjniaccessibility.cpp`;
`qtbase/src/plugins/platforms/xcb/qxcbintegration.cpp`, `wayland/qwaylandintegration.cpp`;
`qtbase/src/testlib/qtestaccessible.h`; `qtdoc/doc/src/whatsnew/whatsnew612.qdoc`;
`qtdeclarative/examples/quick/models/threadedfetchmore/`. KDE under
`references/ref-docs/kde/`: `qqc2-desktop-style/org.kde.desktop/{ItemDelegate,TreeViewDelegate}.qml`,
`kirigami/src/delegates/*.qml`, `kirigami/src/controls/SwipeListItem.qml`,
`kirigami-addons/src/tableview/private/*.qml`. CXX-Qt:
`references/ref-docs/cxx-qt/crates/cxx-qt-gen/test_inputs/inheritance.rs`. Project:
`docs/DEPENDENCIES.md`, `docs/Data.md`, `docs/Async_And_Concurrency.md`, `docs/REGISTER.md`,
`ARCHITECTURE.md` §9 and §13, `crates/domain/src/diff/list.rs`, `crates/domain/clippy.toml`,
`mise.toml`, `Cargo.lock`, `deny.toml`.

Verified, web: `code.qt.io/cgit/qt/qtdeclarative.git/log/src/quick/accessible?h=dev` and
`.../plain/src/quick/accessible/qaccessiblequicktableview.cpp?h=dev`;
`code.qt.io/cgit/qt/qtbase.git/log/` of `qaccessible_base.h`, `atspiadaptor.cpp` and
`qcocoaaccessibilityelement.mm` (branch `dev`); `source-docs.thunderbird.net/en/latest/frontend/trees.html`;
crates.io API for `lru`, `quick_cache`, `hashlink`, `clru`, `schnellru`, `moka`, `mini-moka`,
`uluru`, `lru-mem`, `caches`; OSV advisory query for `lru`, `quick_cache`, `clru`, `hashlink`,
`schnellru`; the crates' sources `lru-0.19.2`, `quick_cache-0.8.0`, `hashlink-0.12.3` (downloaded
to the scratch directory, read, not run).

Recalled, unchecked: that Qt's own autotests call `QAccessible::setActive(true)`; VoiceOver's and
Orca's derivation of "N items"; Xvfb, a headless compositor and `dbus-run-session` as the Linux
set-up; `reuseItems` re-reading roles on reuse; AT-SPI delivery of a name change; KDE PIM's
batched fetching.
