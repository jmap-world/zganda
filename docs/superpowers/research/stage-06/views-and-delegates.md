# Views and delegates for the message list and the mailbox tree

Researcher's report, area 2 of the stage 6 brief. Pins read: Qt 6.12.1 (`references/ref-docs/qt/`),
Kirigami 6.32.0, qqc2-desktop-style 6.32.0, Kirigami Addons 1.16.2 (`kde/pins.toml` lines 160, 170
and 360). Paths below are relative to `references/ref-docs/` unless they start with `crates/`,
`docs/` or `ARCHITECTURE.md`. **verified** means read in the file named, or fetched today
(2026-12-11); **recalled** means from memory and unchecked; **inferred** means my own arithmetic or
reasoning from verified facts, and is the first thing to test.

Nothing was built or run. Where only a measurement can answer, section 4 says so.

## 1. What I would propose

**The message list.** A Qt Quick `ListView` with `reuseItems: true`, inside `Kirigami.ScrollablePage`,
over the Rust item model. The delegate is a `QtQuick.Controls.ItemDelegate` (so it is styled by
`org.kde.desktop`, as the HIG asks) whose `contentItem` is our own small `RowLayout` or `Item` of a
few `Text`/`Label` items, with `height` set to one integer constant. Do not use `SubtitleDelegate`
or `IconTitleSubtitle` for it: they are made for a title and one subtitle line and carry an icon
slot and a `State` per row that a three-field row does not need. Stage 6 should measure three
delegates against each other (section 4): the styled `ItemDelegate`, the same with
`background: Rectangle {}`, and a bare `T.ItemDelegate` with a `Rectangle` background (the shape of
Addons' `RoundedItemDelegate`). The result decides whether the `StyleItem` background is acceptable.
Since Frameworks 6.29 every `org.kde.desktop` item delegate paints its background through two
`StyleItem`s instead of a `Rectangle`; nobody has published a cost for that in long lists.

**Do not import `org.kde.kirigamiaddons.delegates` at these pins.** Its qmldir depends on
`org.kde.kitemmodels` (KItemModels), which is not in `kde/pins.toml`, and an unresolved `depends`
fails the whole import. Adopting KItemModels is the developer's decision (rule 3). Addons'
`RoundedItemDelegate` is also only a `T.ItemDelegate` with a `Rectangle` background, so nothing is
lost by writing the equivalent.

**The largest risk is not in the delegate.** Qt stores each item's position in a `QMatrix4x4`
of `float` in the scene graph. QTBUG-43193, open since 2015 with no fix version and updated
2025-10-23, reports `ListView` rows drawn in the wrong place from about 2^26 (67 million) pixels of
content: overlapping rows and growing gaps. One million rows of 50 px is 50 million pixels, 75 % of
the way to that point, and in the range where `float` spacing is 4 px. This must be measured on the
real renderer first (section 4), because it limits the row height, or the design.

**Rows must be an integer number of pixels high and set explicitly.** `ListView` estimates the
position and `contentHeight` of every row it has not laid out from `averageSize`, which it rounds to
an integer (`qquicklistview.cpp:1503`). A fractional or content-derived height drifts by the
fraction times the number of rows.

**The keyboard needs QML of ours.** `ListView` handles only Up and Down. Home, End, Page Up and
Page Down do nothing for `currentIndex` in `ListView`, Kirigami or the desktop style, and with a
million rows, wheel and flick cannot cover the distance (section 3.2).

**The mailbox tree.** A `ListView` over a flat list model in which the Rust model does the
flattening and exposes `depth`, `expanded` and `hasChildren` (and, for guide lines, `isLastChild`).
The delegate is the same `ItemDelegate` pattern with an indentation spacer and a toggle. Reasons:
Merkuro Mail, KDE's own mail client, does exactly this (a `ListView` over a flattening model,
`KDescendantsProxyModel`); the tree is a few hundred rows so cost is irrelevant either way; the
flattening is plain data that tests can compare without Qt; one model class and one diff-replay
path serve both views; and it avoids implementing `QAbstractItemModel::parent()` and `index()` over
a store that has none. Qt's `TreeView` flattens the tree into a table internally anyway
(`QQmlTreeModelToTableModel`) and gives a screen reader nothing a flat list does not. Neither
choice gives assistive technology a tree at 6.12.1; the flat list at least lets QML name each row
and set `Accessible.expandable` and `Accessible.expanded`, which AT-SPI and Windows UI Automation
report and macOS does not (section 3.3).

**The HIG discourages trees** ("Minimize the use of tree views... consider a list view with
collapsible sections"; `develop-kde-org/content/hig/displaying_content.md:91`). A mail folder tree
is an inherent hierarchy and Merkuro uses one, so the departure is reasonable, but it is a
departure and belongs in `docs/REGISTER.md` next to the drawer one.

## 2. The field

### 2.1 For a message row

| Candidate | Comes from | Made of (verified by reading the file) | Height | Verdict |
| --- | --- | --- | --- | --- |
| `ItemDelegate` as styled by `org.kde.desktop` | `qqc2-desktop-style/org.kde.desktop/ItemDelegate.qml` (LGPL-3.0-only OR GPL-2.0-or-later), template `T.ItemDelegate` | Root; `background` = `DefaultListItemBackground` (an `Item` and **two `StyleItem`s**); `contentItem` = `GridLayout` holding one `Kirigami.Icon` (always created, hidden without an icon) and one `Label` (own `HoverHandler`). Seven items before our content. About 45 binding or assignment lines in `ItemDelegate.qml` and 17 in the background (a line count, not an engine count). | Derived from content: `implicitHeight` is the max of background, content and indicator plus padding, line 22. Not fixed unless we set `height`. | **Recommended base**, with our own `contentItem`. HIG's first choice. Cost of the background to be measured. |
| Kirigami `SubtitleDelegate` | `kirigami/src/delegates/SubtitleDelegate.qml`; module `KirigamiDelegates` is compiled with cachegen | `QQC2.ItemDelegate` (the style above) plus `IconTitleSubtitle` as `contentItem`: an `Item`, a `Kirigami.Icon`, a `TitleSubtitle` `Item`, two `Text`, one `State` with an `AnchorChanges` (lines 155-163), a tooltip binding. About nine items beyond the delegate's own. | Content-derived (`TitleSubtitle.qml:122-123`); icon 18 or 22 px. | Reject for the message row: one subtitle line, a reserved icon slot, nothing for date or marks. Reasonable for the tree. |
| `TitleSubtitle`, `IconTitleSubtitle` | same directory | As above, as `contentItem` building blocks. `Accessible.ignored: true` on the title `Text` (line 135), so the delegate's `text` is the accessible name and the subtitle is invisible to assistive technology unless the delegate sets a name or description. | Content-derived | Usable as a `contentItem` for a two-line row (sender plus subject) if date and marks are added beside it; our own layout is simpler. |
| `SwipeListItem` | `kirigami/src/controls/SwipeListItem.qml` | `QQC2.SwipeDelegate`, a `Loader`, a `QtObject`, a `Connections`, `AnchorChanges` states | Content-derived | **Reject**: marked `\deprecated ... will be removed in the future` (line 21). |
| `AbstractCard` / `Card` | `kirigami/src/templates/AbstractCard.qml` | `T.ItemDelegate` with `DefaultCardBackground` (a `ShadowedRectangle`, custom shader) | Content-derived | Reject: shadow shader per row, wrong shape for a dense list. |
| `RoundedItemDelegate` | Kirigami Addons 1.16.2, `kirigami-addons/src/delegates/RoundedItemDelegate.qml` (LGPL-2.1-only OR LGPL-3.0-only OR KDE-accepted) | `T.ItemDelegate` (**not** the styled one), `Rectangle` background with colour bindings, `DefaultContentItem` (`RowLayout`, `Kirigami.Icon`, `Label`). Binds `listView.view.count` for the first and last row's inset, so every visible row re-evaluates when `count` changes. | `max(content, gridUnit * 2)`, lines 51-55 | Cannot be imported at the pins (needs KItemModels). Its shape (template delegate plus `Rectangle`) is the control for the style-cost comparison. |
| `SubtitleContentItem` (Addons) | `kirigami-addons/src/delegates/SubtitleContentItem.qml` | `RowLayout`, `Kirigami.Icon`, `ColumnLayout`, two `Label` | Content-derived | Same import problem. |
| `IndicatorItemDelegate`, `RoundedTreeDelegate`, `TreeViewDecoration` (Addons) | `kirigami-addons/src/delegates/`, `src/treeview/` | Tree delegate with a decoration typed `required property KDescendantsProxyModel model` and `model.toggleChildren(index)` | n/a | Hard-wired to KItemModels' C++ proxy: cannot work with our Rust model even if KItemModels were adopted. See 2.2. |
| `Kirigami.ScrollablePage` + `ListView` | `kirigami/src/controls/ScrollablePage.qml` | Wraps the `ListView` in a `QQC2.ScrollView`; sets `keyNavigationEnabled = true`, `keyNavigationWraps = false` (333-335), `flickDeceleration = 1500`, `maximumFlickVelocity = 5000` (374-375), `forceActiveFocus` and `Keys.forwardTo` the current item (243-248) | n/a | **Use.** HIG and Kirigami's own examples. The flick limits matter at a million rows (3.2). Note the `org.kde.kirigami` module is built with `NO_CACHEGEN` except on Android (`kirigami/src/CMakeLists.txt:16-19`), so its QML is not compiled ahead of time. |
| `Kirigami.PlaceholderMessage` | `kirigami/src/controls/PlaceholderMessage.qml` | Layout of icon, heading, explanation, action; calls `Accessible.announce` when it becomes visible (lines 250-255) | n/a | **Use** for an empty mailbox. |
| `Kirigami.LoadingPlaceholder` | `kirigami/src/controls/LoadingPlaceholder.qml` | `PlaceholderMessage` plus an indeterminate `ProgressBar` | n/a | **Use** for the first load. Not for placeholder rows. |
| Plain `Item` with `Text`s and our own background | Qt Quick | Two to four `Text`, one `Rectangle` | Fixed | The floor for measurement and the fallback if the styled delegate is too slow. Loses the styled hover, focus and selection, which then have to be drawn by us (rule 19). |
| `GridView`, `TableView` | Qt Quick | n/a | n/a | Not for this: the HIG puts a table at three or more comparable columns, a mail list has one text column. |

What Kirigami's and KDE's own applications do (read-only):

- **Merkuro Mail** (`invent.kde.org/pim/merkuro`, `src/mail/qml/FolderView.qml` and `private/MailDelegate.qml`,
  read today through the GitLab raw API): `Kirigami.ScrollablePage`, `ListView`, `KDescendantsProxyModel`,
  and either `Delegates.RoundedItemDelegate` or `Delegates.IndicatorItemDelegate` wrapped in an
  `Item` `MailRow` whose height is `mailDelegate.implicitHeight`. Rows are content-height, hold a
  `ColumnLayout`, avatar, labels, a `Loader`, a `DragHandler` and `Connections`, and use date
  `section`. No `reuseItems`, no `cacheBuffer`. It is a design for thousands of rows, not a
  million, and not a pattern to copy for cost.
- **Elisa**: merge request !220 "Use reuseItems property on listviews" (title and snippet only;
  its diff was not read). **Kirigami's examples** set `reuseItems: true` (`simpleChatApp.qml`,
  `NotesGeneral.qml`, from search snippets). **NeoChat, Tokodon**: not read; the GitLab search
  endpoint needs a login and no delegate source was fetched. Say so rather than guess.

### 2.2 For a mailbox tree

| Candidate | Comes from | What it needs | Verdict |
| --- | --- | --- | --- |
| `ListView` over a flat model that exposes `depth`, `expanded`, `hasChildren` | Qt Quick plus our model | Rust model does the flattening and keeps expansion state | **Recommended** (3.3). |
| Qt Quick `TreeView` with the desktop `TreeViewDelegate` | `qtdeclarative/src/quick/items/qquicktreeview.cpp`; `qqc2-desktop-style/org.kde.desktop/TreeViewDelegate.qml` | A real `QAbstractItemModel` with `parent()`, `index()`, persistent indexes; roles `display` and `decoration` | Strongest alternative. Four painted items per row (below). |
| Addons `RoundedTreeDelegate` + `TreeViewDecoration` | `kirigami-addons/src/delegates/RoundedTreeDelegate.qml`, `src/treeview/qml/` | `KDescendantsProxyModel` from KItemModels (`kf6 kitemmodels`, not pinned) | Reject at the pins: unpinned dependency, typed to a C++ proxy. Rule 3 would still need the developer's approval of KItemModels. |
| `KDescendantsProxyModel` (KItemModels) | KDE Frameworks, LGPL-2.0-or-later (from `docs/superpowers/research/stage-00/libraries.md`, recalled) | A tree model beneath it | Reject: our model flattens itself; a Qt proxy over it is a second model with its own signals to keep exact, and the stage 0 verdict was "little need". |
| `TreeModel` (`Qt.labs.qmlmodels`), `QRangeModel` | Qt 6.10 and later (`qquicktreeview.cpp` docs) | QML or C++ ranges | Reject: not backed by our Rust store. |
| `ListView` with collapsible `section` | Qt Quick | A section delegate; headers change row heights | The HIG's own alternative to a tree. Only for one level; mail folders nest deeper, and a section header is a row of another height. Reject. |

## 3. Reasoning per decision

### 3.1 What the desktop-style delegate instantiates and paints (item 1 and item 4)

Read in `qqc2-desktop-style/org.kde.desktop/ItemDelegate.qml` and `private/DefaultListItemBackground.qml`:

- The background is an `Item` with two `StyleItem`s, `elementType: "itemrow"` (alternating row and
  base colour) and `"item"` (hover, focus and selection highlight), each filling the delegate
  (`DefaultListItemBackground.qml:33-59`). This replaced a `Rectangle` implementation in
  Frameworks 6.29 (merge request !521 "Use StyleItem for item view background painting", merged
  2026-07-08 by Nate Graham, fetched today; the 6.29.0 announcement lists it). The pinned 6.32.0
  contains it, as the file shows.
- A `StyleItem` is a C++ `QQuickItem` (`plugin/kquickstyleitem.cpp`). It never paints on the scene
  graph's thread. It calls `polish()` on every state change: `hover`, `selected`, `active`,
  `hasFocus`, `on`, `sunken` (`kquickstyleitem_p.h:260-300`), element type, font, size change
  (`geometryChange`, line 2147), visibility, enabled and device pixel ratio change (`itemChange`,
  line 2138), palette change (`colorsChanged`, line 232), tablet-mode change, `StyleAnimationUpdate`,
  and Alt key presses (the shared event listener, lines 47-100). Polish is coalesced to once per
  frame by Qt Quick.
- `updatePolish()` (line 2085) allocates a `QImage` of `width * height * dpr^2` in
  `Format_ARGB32_Premultiplied` if the size changed, fills it transparent, and paints it with a
  `QPainter` through the application `QStyle` (Breeze here). For `item` that is
  `drawControl(CE_ItemViewItem)` (line 1764), run on the GUI thread, every time. For `itemrow` the
  `QStyle` result is cached in `QPixmapCache` under a key made of the style state and
  `activeControl` (lines 1743-1761), so the style runs once per state, but the `QImage` is still
  allocated, filled and a pixmap drawn into it for every item on every polish.
- `updatePaintNode()` (line 2051) then calls `window()->createTextureFromImage(m_image,
  QQuickWindow::TextureCanUseAtlas)` and sets it on a `QSGNinePatchNode` with zero padding: one
  texture upload (atlas allowed) per repaint per `StyleItem`. This runs on the render thread under
  the threaded render loop, the GUI thread under the basic loop.
- Each `StyleItem` also connects to the style's `destroyed` signal, to the platform theme's
  `colorsChanged`, registers with `TabletModeWatcher`, and shares one event listener per window
  that is installed as an event filter on the `QWindow` and on `qApp` (lines 47-100, 174-182). So a
  row is not free even when it never repaints.
- Memory per visible row: two `QImage`s of the row's pixel size (1000 x 50 px at dpr 2 is 1000 *
  2 * 50 * 2 * 4 = 0.8 MB each, inferred) plus their atlas or texture copies. Only visible and
  cached rows hold them (about 20 to 30 rows), so this is a constant, not a per-row cost.
- Delegate bindings that touch the view: `bottomPadding` reads `ListView.view?.count`
  (`ItemDelegate.qml:35`), so each live delegate re-evaluates when the count changes; with a
  bounded set of live delegates that is cheap.
- `Label` in the desktop style adds a `HoverHandler` and two `Kirigami.Theme` reads per label
  (`org.kde.desktop/Label.qml`). Every item whose QML names `Kirigami.Theme` creates a
  `PlatformTheme` attached object that connects to four item signals
  (`kirigami/src/platform/platformtheme.cpp:432-449`).

What is **not** known: any measured cost of this in a long list. I found no KDE bug or merge
request that reports one (searched `bugs.kde.org` and `invent.kde.org` through Kagi; the project
README warns only of "a noticeable performance impact on mobile systems like Plasma Mobile and
Android"). The two `StyleItem`s per row replace what was a `Rectangle` per row until 6.29, so the
fair comparison is exactly that. Also relevant: the 6.32.0 notes add "Use SmoothPixmapTransformation
for controls painting", which touches the same path.

Keyboard, selection and accessibility of the styled delegate:

- `highlighted` is not set by the view. `ListView` gives only `ListView.isCurrentItem`; our delegate
  must bind `highlighted: ListView.isCurrentItem` (Addons' `RoundedItemDelegate` does,
  `RoundedItemDelegate.qml:69`; the desktop `ItemDelegate` does not). `visualFocus` and the focus
  frame come from `StyleItem` through `hasFocus`/`reallyFocus` (a workaround for QTBUG-113304 is in
  the background file, line 30).
- Accessible role: `QQuickItemDelegate::accessibleRole()` returns `QAccessible::ListItem`
  (`qtdeclarative/src/quicktemplates/qquickitemdelegate.cpp:97-100`); the name is the delegate's
  `text` once accessibility is active (`qquickabstractbutton.cpp:1421-1432`). The inner `Label` has
  `Accessible.ignored: true` (`ItemDelegate.qml:78`). A message row must therefore set
  `Accessible.name` (sender, subject, date, state) and `text` is not enough. A placeholder row, whose
  text is empty, needs a name too.
- Right-to-left: `LayoutMirroring.enabled: controlRoot.mirrored` on the content grid, mirrored
  padding, and `StyleItem` paints with `qApp->layoutDirection()` (line 2098). The Addons
  `RoundedItemDelegate` mirrors only through its label padding. Our own `RowLayout` gets mirroring
  from the application window.
- HIG (`displaying_content.md:44`): "Implement list and grid items as instances or subclasses of one
  of the standard QtQuick.Controls Delegates... If none of these are sufficient, override the
  ItemDelegate.contentItem". That is the recommendation.

### 3.2 `ListView` settings for a million rows of one height (item 2)

**Estimation.** `QQuickListViewPrivate` keeps `averageSize`, initially 100.0 (line 164) and set to
`qRound(sum / visibleItems.size())` after each layout (1503). Everything outside the instantiated
rows is computed from it: `lastPosition()` (508-534) adds `invisibleCount * (averageSize +
spacing)` to the end of the last item; `positionAt()` (559-580) likewise; a jump of more than a page
re-estimates the index as `(fillFrom - itemEnd) / (averageSize + spacing)` and releases every
visible item (`addVisibleItems`, 743-770). `contentHeight` is `endPosition() - startPosition()`
(`qquickitemview.cpp:2007-2015`). With a uniform integer height all three are exact. With height
50.4, `averageSize` is 50, and after 100,000 rows the estimate is 40,000 px short, so the scroll
bar and a jump disagree with the real rows. Hence: one explicit integer `height`, no sections
(headers are rows of another height), no `spacing` that is not an integer. This is the rule
already in `ARCHITECTURE.md` section 9, and the source supports it.

**`reuseItems`.** Off by default (docs at `qquicklistview.cpp:2607-2621`). When on, released
delegates go to a pool and are rebound to a new index; delegate state outside model roles is not
reset, so a delegate must not keep state, or must reset it in `ListView.onReused`
(`pooled`/`reused` signals, 2624-2650). It is "recommended for non-trivial delegates" in the
performance guide (`quick/doc/src/concepts/performance/performance.qdoc:752-755`). The pool is
drained by `drainReusableItemsPool(0)` when `reuseItems` is turned off. Required properties and
`index` are updated on reuse. Hover state of a pooled `ItemDelegate` is the one thing I would test.
**Recommended:** on, because creating a row costs about seven items plus our content plus two
`StyleItem`s with their connections.

**`cacheBuffer`.** Default 320 px (`QML_VIEW_DEFAULTCACHEBUFFER`, `qquickitemview.cpp:18-20`),
that is six rows of 50 px each side, created asynchronously (`qquicklistview.cpp:2874-2900`). It
keeps delegates, so it multiplies the per-row image memory above. Keep the default and measure
0, 320 and 1000; a bigger buffer only postpones slow creation (the docs say so).

**`currentIndex` and the highlight.** The current item is always instantiated, even when far away:
it is created and positioned "as best we can" at `positionAt(currentIndex)`, an estimate, and
corrected when it becomes visible (`qquicklistview.cpp:1485-1495`). Setting `currentIndex` scrolls to
it through `trackedPositionChanged`, which calls `setPosition(pos)` at once when
`highlightFollowsCurrentItem` is true (`qquickitemview.cpp:1409-1507`); there is no animation unless
a `highlight` component exists. `highlightFollowsCurrentItem` is true by default, and with a
`highlight` component the move uses `highlightMoveVelocity` (400 px/s, `qquicklistview.cpp:3018-3040`).
**Do not use a `highlight` component** (the delegate draws its own highlight) and leave
`highlightMoveDuration` alone; test `highlightFollowsCurrentItem: false` plus an explicit
`positionViewAtIndex(i, ListView.Contain)` as the alternative, because it avoids relying on the
estimated position of an unmeasured row.

**`positionViewAtIndex(index, mode)`** (docs at `qquicklistview.cpp:4099-4122`): `Beginning`,
`Center`, `End`, `Visible`, `Contain`, `SnapPosition`. Use `Contain` after keyboard moves and
`Center` or `Beginning` for jumps. The docs state that the view clamps to the ends. The position of
an unseen index comes from the same estimate, so for uniform rows it is exact. Qt warns against
`contentY` for this.

**Keyboard.** `QQuickListView::keyPressEvent` (3708-3741) handles Up and Down (Left and Right when
horizontal) by incrementing or decrementing `currentIndex`, honours `keyNavigationWraps`, and
nothing else. `QQuickItemView` and `Flickable` add no more (I searched `Key_Home`, `Key_PageUp` in
`qquicklistview.cpp`, `qquickitemview.cpp`, `qquickflickable.cpp`: none). Kirigami and the desktop
style add none either: `ScrollablePage` only turns `keyNavigationEnabled` on and forwards keys to the
current item and the view (`ScrollablePage.qml:243-248`), and `Kirigami.WheelHandler`, which the
desktop `ScrollView` installs, handles Page Up, Page Down, Home and End (`wheelhandler.cpp:858-866`)
only when `keyNavigationEnabled` is true, and its default is `false` (`wheelhandler.h:426`); it would
scroll the flickable, not move `currentIndex`. So Home, End, Page Up and Page Down need `Keys.onPressed`
in QML that sets `currentIndex` and calls `positionViewAtIndex`. Home and End are one line each;
Page Up and Down need the page size (`height / rowHeight`). This is behaviour, not logic about mail.

**Reaching a far row.** Wheel: `Kirigami.WheelHandler`'s default step is `20 * wheelScrollLines`
pixels (`wheelhandler.cpp:107-115`), 60 px for three lines, a little more than one row per notch.
Flick: `ScrollablePage` sets deceleration 1500 and maximum velocity 5000 (lines 374-375), so one
flick covers at most about v^2 / 2a = 8,300 px, some 170 rows (inferred). A million rows are
reachable only by the scroll bar, Home and End, a typed jump, or a search. The scroll bar:
the desktop one draws a `QStyle` scroll bar and clamps `visualSize` to 0.001 to avoid dividing by
zero (`org.kde.desktop/ScrollBar.qml:225-235`, with a comment that `minimumSize` does not affect
`visualSize`), so the thumb is a fixed fraction of the track, and one pixel of track is about
1,400 rows of a 700 px list (inferred). Scroll bar dragging is coarse by nature; the design needs a
second way to move far (date jump, Home and End, search). The handle length actually drawn by
Breeze at this size is for a build to show.

**What the view keeps per row for rows not instantiated.** Nothing proportional to `rowCount`, from
the source:

- `QQmlDelegateModel` keeps `m_cache`, a list of the **instantiated** items only
  (`qqmldelegatemodel.cpp:1671-1694` loops over `m_cache` on insert; it is the only loop on that
  path), and an integer `m_count`.
- `QQmlListCompositor` holds a linked list of `Range`s (`qqmllistcompositor_p.h`, class `Range`:
  list, index, count, flags). A model of a million rows is one range; each run of instantiated
  items splits it, so the number of ranges is bounded by the number of live items, not by rows.
- `QQuickItemView` and `QQuickListView` keep `visibleItems`, the current item, section caches and
  the change set of one batch. `QQuickItemViewPrivate::applyModelChanges` works on the
  `QQmlChangeSet` of the batch, so a diff costs its own size plus the live items.
- `QAbstractItemModel` persistent indexes exist for live items and selections only.
- Two cases that are O(rowCount): `_q_layoutChanged` with `VerticalSortHint` calls
  `_q_itemsChanged(0, m_count)` (marks everything changed, but through ranges, and only the cache is
  notified), and any other layout change is `handleModelReset()` (`qqmldelegatemodel.cpp:2157-2177`),
  which destroys and recreates every delegate. The architecture already forbids `layoutChanged`.
- `ItemSelectionModel` from QML (what Merkuro uses) stores selection ranges; `selectedIndexes`
  expands to a list of every selected index, so "select all" in a million-row list must not read it.

So the memory the view adds is a constant (live delegates, their images) plus whatever the model
keeps. `ARCHITECTURE.md` section 9 can say so once measured.

**Coordinate precision (the question in the brief).** `QQuickItem` positions are `qreal`, which is
`double` in Qt's prebuilt packages; `contentY` and item `y` are exact at these sizes. The scene graph
is not. In `QQuickWindowPrivate::updateDirtyNode` (`qtdeclarative/src/quick/items/qquickwindow.cpp:2233-2251`)
each item's `x` and `y` go into a `QMatrix4x4` with `matrix.translate(itemPriv->x, itemPriv->y)` and
into `QSGTransformNode::setMatrix`, whose member is a `QMatrix4x4` (`qsgnode.h:248-256`), a matrix of
`float`. The `Flickable`'s content item has translation `-contentY`, a delegate has translation `y`
inside it, and the two are composed after both have been rounded to `float`. A `float` holds
integers exactly to 2^24 (16.8 million) and has a spacing of 2 px up to 2^25 (33.6 million), 4 px up
to 2^26 (67.1 million) and 8 px above it (inferred from IEEE 754 single precision). Our million
rows at 50 px are 50 million pixels: spacing 4 px, so each of the two translations can be off by 2
px and the composed result by up to 4 px, in different directions for neighbouring rows.

Evidence from Qt's tracker (fetched today through the Jira REST interface, since the issue page
did not load):

- **QTBUG-43193 "ListView has drawing problems with large models"**: status Open, no fix version,
  updated 2025-10-23, created 2015. Reproducer: `ListView { model: 57000000; delegate: Text {...} }`.
  "At index 2396748, the first visible drawing problems occur... the distance between the rows
  increases and it seems that some rows are drawn on top of others"; with delegate height 30 they
  begin at about index 2,237,000. Both onsets are at 2^26 = 67.1 million pixels (my arithmetic:
  2,237,000 * 30 = 67.1 million). A comment dated 2025-10-13 (Qt 6): item geometry is correct;
  `QSG_VISUALIZE=overdraw` shows rows overlapping; the cause is the `qreal` to `float` conversion
  into `QMatrix4x4`; building Qt with `-qreal float` "eliminated the issue up to some point, but...
  there is a limitation in handling the huge models due to the float limit" (that is, it did not).
- The same report on Stack Overflow (question 64082816, 2020, "wrong position of the items in a
  large ListView", one million rows with 1 px spacing, "Qt hasn't fixed this issue yet", 2023) and
  `slint-ui/slint#3700` (the same cause, `f32` coordinates, in another toolkit).

So at one million rows the faults reported at 2^26 should be absent for rows up to about 67 px, and
the 2 to 4 px quantisation between 2^24 and 2^26 may be visible as rows that are not evenly spaced
or a scroll that moves in steps near the end of the list. **I could not tell from reading whether
that is visible at 50 px;** the reporters saw faults only from 2^26. This must be measured on the
real renderer, at the last row, with a row height of 36, 48, 64 and 72 px, by capturing the window
(section 4). The software renderer used by Qt's `offscreen` platform converts the same float
matrices to `QTransform` (`scenegraph/adaptations/software/qsgsoftwarerenderablenodeupdater.cpp:38`),
so the rounding happens before it and an offscreen capture would show it too; the pixels differ
from the GPU path only in anti-aliasing (inferred).

If the measurement fails, the options are the developer's: a smaller row height (at one million
rows, 64 px is the practical ceiling; at ten million, 6 px), a model that exposes a window of the
list to the view with our own scroll mapping (machinery of ours, and it breaks `ListView` position
logic, accessibility's position fraction and the scroll bar), or accepting the artefact at the end of
very large mailboxes. Not a decision for me.

### 3.3 The tree (item 3)

**A. `ListView` over a flattened model (recommended).**

```qml
ListView {
    id: folders
    model: ZgandaFolders { }      // Rust model: one row per visible folder, in depth-first order
    reuseItems: true
    delegate: T.ItemDelegate {    // or Controls.ItemDelegate for the desktop style
        id: row
        required property string name
        required property int depth
        required property bool hasChildren
        required property bool expanded
        required property int index
        width: ListView.view.width
        height: Kirigami.Units.gridUnit * 2
        highlighted: ListView.isCurrentItem
        text: name
        Accessible.expandable: hasChildren
        Accessible.expanded: expanded
        contentItem: RowLayout {
            Item { Layout.preferredWidth: row.depth * Kirigami.Units.gridUnit }
            Kirigami.Icon { visible: row.hasChildren; /* go-down / go-next, mirrored */ }
            Controls.Label { Layout.fillWidth: true; text: row.name; elide: Text.ElideRight }
        }
    }
    Keys.onRightPressed: model.expand(currentIndex)    // invokables on the Rust model
    Keys.onLeftPressed: model.collapse(currentIndex)
}
```

What it costs in code: a model whose `data()` returns `depth`, `expanded`, `hasChildren` and
`isLastChild` per row; expansion state held in Rust (a set of folder ids, persisted with the
account), and expand and collapse emitting an ordinary insert or remove of the child block, which
is a diff the stage already replays. About 100 lines of Rust over the list model, plus about 40
lines of QML for the delegate. The model is a list, so `QAbstractItemModelTester` needs nothing
new; the flatten function is pure and can be property-tested against a reference tree in
`zganda_domain` without Qt. It satisfies "flat rows naming their parent, arranged as a tree by the
shell's model" (architecture section 9) in the literal sense. It is also what KDE's mail client
does (`src/mail/qml/mailboxselector/MailBoxList.qml`: `ListView` over `KDescendantsProxyModel`,
`DelegateChooser` on `kDescendantExpandable`, `RoundedTreeDelegate`).

**B. Qt Quick `TreeView` (strongest alternative).**

- Needs a Rust `QAbstractItemModel` with real `index(row, column, parent)` and `parent(child)`, and
  stable `QModelIndex` identity across diffs (TreeView keeps expansion as a
  `QSet<QPersistentModelIndex>`, `qqmltreemodeltotablemodel.cpp`, `modelRowsAboutToBeRemoved`), so
  every structural diff must go through the right `beginInsertRows(parent, ...)`. It is more model
  code than A and a different model class from the list one, with its own tester run.
- TreeView does not remove the flattening; it does it itself. `QQmlTreeModelToTableModel` keeps a
  flat `m_items` array of every **visible** node and maps indexes by a linear search
  (`itemIndex`, lines 187-229: "a plagiarism of QTreeViewPrivate::viewIndex()"). For hundreds of
  rows that is fine. It reacts to `layoutChanged`, `rowsInserted`, `rowsRemoved`, `rowsMoved`,
  `dataChanged` and `modelReset` by editing `m_items` and emitting its own signals, and queues
  `HasChildrenRole` changes on a parent when its first child arrives or last leaves.
- Delegate: `org.kde.desktop`'s `TreeViewDelegate.qml` reads `model.display` and `model.decoration`
  (so roles must be named that, or the delegate replaced), paints through up to **four** `StyleItem`s
  per row: the two background ones, the branch indicator in a `Loader` (line 61-79) and the
  C++ `StylePrivate.ItemBranchIndicators` for the guide lines. It also queries
  `treeView.model.rowCount(index.parent)` per row for `hasSibling`.
- `TreeView` inherits `TableView`: columns, `columnWidthProvider`, horizontal flicking, a selection
  model, `selectionBehavior`. `Kirigami.ScrollablePage` turns on key navigation only for a
  `ListView` (`ScrollablePage.qml:333-335`), so a `TreeView` inside one gets none of that and
  forwards keys differently.
- Keyboard (`qquicktreeview.cpp:680-705`, `qquicktableview.cpp:5421-5500`): Left collapses and Right
  expands the current row; Up, Down, Page Up and Page Down move the current row; **Home and End move
  to the first and last column**, not the first and last row. Left does not jump to the parent and
  Right does not enter the first child. A double tap toggles expansion.
- Accessibility: nothing for a tree (below).
- What it gives that A does not: indentation, branch lines and the arrow in the Breeze style with
  no code of ours.

**Accessibility, from source, for each.** The question in the brief was what role a `TreeView`,
its delegates and a `ListView`'s delegates get at 6.12.1.

| Item | Role | Source |
| --- | --- | --- |
| `ListView` | none set: `QQuickItemPrivate::accessibleRole()` returns `NoRole`, so `QAccessibleQuickItem::role()` falls back to `Client`; QML may set `Accessible.role: Accessible.List` | `quick/items/qquickitem.cpp:10474-10491`; `qaccessiblequickitem.cpp:491-505` |
| `ListView` interface | `QAccessibleQuickListView` (new in 6.12, copyright 2026): a *viewport* interface only, with `contentSize` = (1, count), position and viewport size as fractions of `count` computed from `indexAt`, `setPosition` = `positionViewAtIndex`, `isIndexed() == true`. It exposes no role, no per-row interface. | `quick/accessible/qaccessiblequicklistview.cpp`, `qquickaccessiblefactory.cpp:30` |
| `ItemDelegate` (any style) | `ListItem`; name from `text` unless `Accessible.name` is set | `qquickitemdelegate.cpp:97-100`, `qquickabstractbutton.cpp:1421-1432` |
| `TreeView`, `TableView` | none set (`Client`); no `Accessible` code in either file | grep of `qquicktreeview.cpp`, `qquicktableview.cpp` |
| `TreeViewDelegate` | `ListItem` (derives `QQuickItemDelegate`); no `Accessible.expanded` | `qquicktreeviewdelegate_p.h:28`; grep of its `.cpp` |
| Children of a delegate | whatever is not `Accessible.ignored` | `qaccessiblequickitem.cpp:400-420` |

`Accessible.expandable` and `Accessible.expanded` (new in 6.12, `qquickaccessibleattached.cpp:160-173`)
set the `expandable` and `expanded` bits of `QAccessible::State` through the attached object
(`qquickaccessibleattached_p.h:74-75`), on any role. Separately, `QAccessibleQuickItem::state()`
reads plain `expandable` and `expanded` **properties** of a `QAccessible::Button` (lines 448-451),
and for a `Button` offers the toggle action (lines 517-523, 628-635). What the platforms do with the
bits (verified in `qtbase/src/`):

- Linux AT-SPI: `expandable` and `expanded` states are mapped
  (`gui/accessible/linux/qspi_constant_mappings.cpp:50-52`) and state changes are signalled
  (`atspiadaptor.cpp:1300-1314`).
- Windows UI Automation: an `ExpandCollapse` pattern is offered when `state().expandable`
  (`plugins/platforms/windows/uiautomation/qwindowsuiamainprovider.cpp:385-392`) with change events
  (lines 104-112).
- macOS: `expandable` changes the role only for a `Button`, to `NSAccessibilityDisclosureTriangleRole`
  (`plugins/platforms/cocoa/qcocoaaccessibility.mm:189`), and the expanded value is read only for
  that role (line 414). A `ListItem` with `Accessible.expandable` is therefore not reported
  expanded or collapsed on macOS, and setting the role to `Button` would turn the whole row into a
  disclosure triangle. This should go in `docs/REGISTER.md`.
- No platform gets a nesting level for a QML item: `QAccessible::Attribute::Level` is read by AT-SPI
  and UIA (`atspiadaptor.cpp:2485`, `qwindowsuiamainprovider.cpp:471`), but
  `QAccessibleQuickItem::attributeKeys()` supplies only `Locale` (`qaccessiblequickitem.cpp:949-966`).
  A screen reader cannot be told "level 2" by either A or B.

Therefore for assistive technology A and B are equal except that A can name each row ("Archive,
collapsed, 3 unread") and mark it expandable on Linux and Windows, which B's delegates do not; and
neither can on macOS beyond the name. No C++ and no machinery of ours closes the level gap (rule 20).

**Verdict.** A, on the code, test and accessibility grounds above; B if the developer wants Breeze's
branch drawing and is willing to carry a second, tree-shaped model class. The cost of choosing A and
being wrong is one delegate and one model; the cost of B and being wrong is that class.

### 3.4 What the desktop style costs and how to measure it (item 4)

The comparison that isolates it, each at 1,000,000 rows, rows of the same integer height, the same
three text fields and two or three state marks in the content:

| Variant | Background | Purpose |
| --- | --- | --- |
| V0 | A bare `Item` with the content and no `ItemDelegate` | Floor: what Qt Quick costs for these `Text`s |
| V1 | `T.ItemDelegate` (template, `QtQuick.Templates`) with `background: Rectangle` | The shape of Addons' `RoundedItemDelegate`; no `QStyle` |
| V2 | `Controls.ItemDelegate` under `org.kde.desktop`, `background: Rectangle {}` replacing the styled one | Desktop-style delegate without `StyleItem` |
| V3 | `Controls.ItemDelegate` under `org.kde.desktop`, default background | The candidate as shipped |
| V4 | V3 with a `contentItem` from `Kirigami.IconTitleSubtitle` | What Kirigami's own delegate costs on top |
| V5 | V3 under the Basic style (`QQuickStyle::setStyle("Basic")` before the engine loads) | Optional: the cost of the desktop style as a whole, including `Label` and `Theme` |

Numbers to take for each: time to create and show a full page of rows after `positionViewAtIndex`
to a random far index with `reuseItems` off and on; GUI-thread time per frame during a scripted
scroll (from `qt.scenegraph.time.renderloop` and `FrameAnimation.frameTime`, below); polish time
specifically (a `StyleItem` paints in polish, so it appears in the "polish" figure of the render
loop log, not in "render"); the number and size of `QImage`s alive (`QImage` count through a
Valgrind-free route: the resident-size difference between V2 and V3 at the same cache buffer);
and hover-sweep cost, moving the pointer across rows by `mouseMove`, since each hover flips the
`hover` of two `StyleItem`s and repaints both through Breeze. Repeat at the Retina scale and at
dpr 1, because the image area grows with the square of the scale.

## 4. What the measurements should be, and how Qt lets each be taken (item 5)

All verified as existing in Qt 6.12.1's documentation or source unless marked.

| Measurement | How | Meaningful offscreen? |
| --- | --- | --- |
| Scripted scroll, wheel | `TestCase.mouseWheel(item, x, y, xDelta, yDelta, ...)` (`qmltest/TestCase.qml:1755`; `yDelta` is in eighths of a degree) | The events and the model and delegate work, yes. Not the rendering. |
| Scripted flick or drag | `TestCase.mouseDrag(item, x, y, dx, dy, ...)` (line 1590); touch: `touchEvent` (1816). A flick's velocity from synthetic drags depends on `delay`, so assert on range, not on distance. | As above |
| Jump | `ListView.positionViewAtIndex(i, mode)` then `forceLayout()` (documented, `qquicklistview.cpp:4099`, `forceLayout` just below). Time with `Date.now()` or a `benchmark_` test function. | Yes for creation time; not for the first frame |
| Benchmarks in Qt Quick Test | functions named `benchmark_*` run repeatedly by Qt's benchmark framework (`qmltest/doc/src/qtquicktest.qdoc:114-135`; `quicktest.cpp:410`) | Yes, same limits |
| Frame times | `FrameAnimation { running: true; onTriggered: record(frameTime) }` with `frameTime` and `smoothFrameTime` (`quick/util/qquickframeanimation.cpp:256-320`); `Window.frameSwapped` (`qquickwindow.cpp:2580`, emitted when a frame is queued, once per vsync); the logging categories `qt.scenegraph.time.renderloop`, `.renderer`, `.texture` (`scenegraph.qdoc:453, 607-621`), which break a frame into polish, sync, render and swap | **No** on `offscreen`, see below |
| Delegate creation | `qt.quick.itemview.lifecycle` logging category (`qquickitemview.cpp:14`) counts creations and releases; `ListView.onPooled`/`onReused` count reuse | Yes |
| Memory per row | resident size of the process at 0, 100,000 and 1,000,000 rows: `mach_task_basic_info` on macOS, `/proc/self/status` `VmRSS` on Linux, read from the Rust test harness; take it after the view has settled and after a full scripted scroll, with and without the view attached to the model | Yes |
| Last-row rendering (the float question) | `positionViewAtEnd()`, then `TestCase.grabImage(item)` (line 1073) at row heights 36, 48, 64, 72, and compare the pixel positions of row borders with the expected ones | The software renderer shows the same rounding (above); confirm on the GPU path too |
| Scene graph overdraw | `QSG_VISUALIZE=overdraw` (`scenegraph.qdoc:1256`) in a window | Real window only |

**Offscreen versus a real window.** The `offscreen` platform plugin reports
`RhiBasedRendering` as `false` (`qtbase/src/plugins/platforms/offscreen/qoffscreenintegration.cpp:335`),
and Qt Quick, finding that, selects the **software** scene graph backend unless told otherwise
(`qtdeclarative/src/quick/scenegraph/qsgcontextplugin.cpp:117-120`). Consequences, inferred from
that and from `docs/TESTING.md:184`, which runs Qt Quick Test under `offscreen`:

- Meaningful offscreen: model signals and `data()` rates, delegate creation and destruction counts
  and time (QML engine and binding cost on the GUI thread), polish-phase work including each
  `StyleItem`'s `QPainter` pass through Breeze (CPU-side, GUI thread), resident memory, scroll
  and jump correctness, accessibility interface queries.
- Not meaningful offscreen: frame times and anything GPU-bound (texture upload of the `StyleItem`
  images, atlas pressure, batching, overdraw), `frameSwapped` cadence (no vsync), and
  `QSG_VISUALIZE`. The software renderer rasterises with `QPainter` on the GUI or render thread;
  its numbers say nothing about Metal.
- A real window on the macOS host (Metal through Qt's RHI) is the only place the style's texture
  cost and the frame times are real; this is a measurement the host owner takes (rule 16). A Wayland
  session on Linux is the third data point, but the repository's Linux machine is a VM on the same
  CPU with a software or paravirtual GPU (`docs/PLATFORMS.md`), so its frame times cannot be
  compared with the host's and are weak evidence about GPU cost; its CPU-side numbers are fine.
  I was told not to use that machine and did not.
- Run the frame-time scripts with a fixed render loop (`QSG_RENDER_LOOP=basic` and `threaded` are both
  documented at `scenegraph.qdoc:159, 245, 403`) and say which; with vsync on, a frame cannot take
  less than the refresh interval, so judge by the polish and sync figures and by dropped frames, not
  by frame rate.

The smallest first experiment, one afternoon, no store: a Qt Quick Test file with a `ListView` over
a plain `QAbstractListModel` of 1,000,000 integers (or the stage's Rust model), the six delegate
variants above, `positionViewAtEnd()`, `grabImage`, and the resident-size readings. It answers the
float question and the style cost before the Rust model exists.

## 5. Conflicts, pitfalls, choices for the developer, sources

### 5.1 Where a source argues against a decision or the architecture

1. **Rows of one height is necessary but not sufficient.** `ARCHITECTURE.md` section 9 says
   rows of one height avoid scroll bar jumps; the source agrees, but also requires an *integer*
   height set explicitly and no sections. Add that to section 9.
2. **A million rows at about 50 px approaches a limit of Qt's scene graph** (QTBUG-43193, open).
   If it fails, "rows of one height" does not save the design; the height or the list's window
   must change. The architecture does not mention it. `docs/REGISTER.md` should record the bug
   and the row height at which it was measured.
3. **Section 13's "QML holds no logic" meets the keyboard.** Home, End, Page Up and Page Down on the
   list, and Left and Right on the tree, are not provided by Qt, Kirigami or the style and need a
   few lines of QML each. They are key handling, not mail logic, but they are code.
4. **Addons' delegates cannot be imported at the pins** because their qmldir `depends` on
   `org.kde.kitemmodels` (`kirigami-addons/src/delegates/CMakeLists.txt:3-11`;
   `ecm_add_qml_module`'s `DEPENDENCIES` becomes `depends` lines in qmldir,
   `qtdeclarative/src/qml/Qt6QmlMacros.cmake:754-780, 2137`; a failed dependent import fails the
   import, `qqmltypeloader.cpp:1096-1135`). Neither `docs/DEPENDENCIES.md` nor `kde/pins.toml`
   lists KItemModels, so the first use of any Addons delegate or of `FormCard` (which the stage 0
   notes name) will hit this. Rule 3 forbids an agent adding it. It is one of the developer's
   decisions below; I found no mention of it in the repository other than the stage 0 research
   note.
5. **The HIG discourages trees.** Register the departure (`displaying_content.md:91-93`).
6. **Kirigami's main QML module is not ahead-of-time compiled** (`NO_CACHEGEN`,
   `kirigami/src/CMakeLists.txt:16-19`). `ScrollablePage`, `PlaceholderMessage` and similar
   run from the engine's bytecode compiler at first load. `KirigamiDelegates` is compiled. The
   desktop style's QML is built with `ecm_add_qml_module` without the flag; I did not confirm
   cachegen is on there.

### 5.2 Pitfalls found

- Keyboard `currentIndex` over a million rows creates the current item at an estimated position;
  jump behaviour must be tested with it far from the viewport.
- `highlighted` is not bound by the desktop `ItemDelegate`; selection and current-item looks are
  ours to bind, or the row never shows the current item.
- Placeholder rows (rows not yet loaded) need a stable height and an `Accessible.name`, or the
  screen reader announces blank rows; they also must not flicker when a row arrives, which
  `dataChanged` over a single row does.
- `QQmlDelegateModel::_q_layoutChanged` with any hint other than a sort hint resets the whole view
  (`qqmldelegatemodel.cpp:2157-2177`); the stage's "never `layoutChanged`" rule is load-bearing.
- A `section.property` on a million-row list makes the view call `data()` for neighbours of laid-out
  rows (`qquicklistview.cpp:575-584, 674-686`); with a cache that answers placeholders, a section
  value would be placeholder garbage. Avoid sections (also required for one height).
- `ListView` inside `ScrollablePage` is inside a `QQC2.ScrollView`, whose `Kirigami.WheelHandler`
  does smooth wheel scrolling by animation; scripted `mouseWheel` tests exercise it.
- Any binding that reads `ListView.view.count`, as the desktop `ItemDelegate` and Addons' delegate
  do, re-runs on every row insert or removal for every live delegate (about 30). Negligible, but
  it means a delegate with an expensive `count` binding would be exposed to a burst of diffs.

### 5.3 What only a build or a measurement can settle

1. Visible effect of the `float` scene-graph transforms at 1,000,000 rows, per row height, on the
   GPU path (the first experiment above).
2. Cost of two `StyleItem`s per row against `Rectangle` backgrounds, in polish time and memory, and
   whether the hover and selection repaints are visible in a scripted hover sweep.
3. `reuseItems` against not, `cacheBuffer` 0, 320, 1000, in creation time and resident size, and the
   hover state of a reused `ItemDelegate`.
4. The drawn handle length and drag granularity of the Breeze scroll bar on a 50-million-pixel
   content, and whether a handle that small is usable.
5. `currentIndex` assignment, `positionViewAtIndex` modes, and Page Up and Down over rows far from the
   laid-out ones: landing row and settle time.
6. Whether Merkuro-style `Accessible.name` composition per row is announced as intended by Orca and
   VoiceOver; Qt's `QAccessibleQuickListView` is new and untested here (`docs/REGISTER.md` already
   calls it a preview).

### 5.4 Choices that are the developer's

1. Adopt KItemModels (and with it Addons' delegates and `FormCard` imports), or write our own
   equivalents of the few delegates used. I recommend not adopting for the lists: our delegate is
   30 lines.
2. Tree as a flattened list (A) or a real `TreeView` (B).
3. Row height of the message list, if the float measurement bounds it.
4. Whether the desktop style's `StyleItem` background stays in the message list if it measures
   badly: options are `background: Rectangle {}` in our delegate (losing Breeze's row painting in
   that one view) or accepting the cost. A departure from "the `org.kde.desktop` style" in one
   view would be a recorded one.
5. Whether Home, End, Page Up and Page Down on the list live in one reusable QML file (my advice) or
   per view.

### 5.5 Sources

Read in `references/ref-docs/` (paths relative to it):

- `qt/qtdeclarative/src/quick/items/qquicklistview.cpp` (estimates 164, 508-580, 743-770, 1485-1503;
  docs 2552-2935, 3018-3050, 4099-4194; keys 3708-3741), `qquickitemview.cpp` (default buffer 18-20,
  `updateViewport` 2007, `trackedPositionChanged` 1409-1507, reuse 704-723), `qquickwindow.cpp`
  (2233-2251, 2580), `qquicktreeview.cpp` (20-140 docs, 680-705), `qquicktableview.cpp` (5340-5500),
  `qquickitem.cpp` (10474-10491).
- `qt/qtdeclarative/src/qmlmodels/qqmldelegatemodel.cpp` (1512-1710, 2138-2177),
  `qqmllistcompositor_p.h`, `qqmltreemodeltotablemodel.cpp` (180-230, 760-900).
- `qt/qtdeclarative/src/quick/accessible/` (`qaccessiblequicklistview.cpp`, `qaccessiblequickitem.cpp`,
  `qquickaccessiblefactory.cpp`), `quick/items/qquickaccessibleattached.cpp` and `_p.h`,
  `quicktemplates/qquickitemdelegate.cpp`, `qquickabstractbutton.cpp`.
- `qt/qtdeclarative/src/quick/scenegraph/coreapi/qsgnode.h`, `.../adaptations/software/`,
  `.../qsgcontextplugin.cpp`; `quick/doc/src/concepts/visualcanvas/scenegraph.qdoc`;
  `quick/doc/src/concepts/performance/performance.qdoc`; `quick/util/qquickframeanimation.cpp`;
  `qmltest/TestCase.qml`, `qmltest/doc/src/qtquicktest.qdoc`.
- `qt/qtbase/src/plugins/platforms/offscreen/qoffscreenintegration.cpp`;
  `qt/qtbase/src/gui/accessible/linux/`, `.../plugins/platforms/cocoa/qcocoaaccessibility.mm`,
  `.../windows/uiautomation/`.
- `kde/qqc2-desktop-style/org.kde.desktop/{ItemDelegate,TreeViewDelegate,ScrollView,ScrollBar,Label}.qml`,
  `.../private/DefaultListItemBackground.qml`, `plugin/kquickstyleitem.cpp` and `_p.h`.
- `kde/kirigami/src/delegates/*.qml`, `controls/{ScrollablePage,SwipeListItem,PlaceholderMessage,
  LoadingPlaceholder,AbstractCard}.qml`, `wheelhandler.{cpp,h}`, `platform/{platformtheme,units}.cpp`,
  `src/CMakeLists.txt`.
- `kde/kirigami-addons/src/delegates/`, `src/treeview/`.
- `kde/develop-kde-org/content/hig/displaying_content.md`, `accessibility.md`;
  `content/docs/getting-started/kirigami/components-listview/index.md`.
- Repository: `kde/pins.toml`, `crates/shell/qml/Main.qml`, `ARCHITECTURE.md` sections 9, 13, 17,
  `docs/REGISTER.md`, `docs/TESTING.md`, `docs/superpowers/research/stage-00/libraries.md`.

Fetched today (untrusted pages, read only):

- Qt issue QTBUG-43193 through `bugreports.qt.io/rest/api/2/issue/QTBUG-43193` (status, summary,
  description, three comments).
- Stack Overflow question 64082816, and a search hit for `slint-ui/slint` issue 3700 (snippet only).
- KDE `frameworks/qqc2-desktop-style` merge request !521 (GitLab API); Frameworks 6.29.0 and 6.32.0
  announcements (search snippets).
- Merkuro Mail (`invent.kde.org/pim/merkuro`): `src/mail/qml/FolderView.qml`,
  `private/MailDelegate.qml`, `mailboxselector/MailBoxList.qml` (GitLab raw API).
- Elisa merge request !220 (search snippet only). NeoChat, Tokodon: not read.

Not available in `references/ref-docs/`: KItemModels (not pinned), so `KDescendantsProxyModel`'s
behaviour is taken from its use in Merkuro and Addons, not from its source; Merkuro, NeoChat,
Tokodon and Elisa sources (web only); Breeze's `CE_ItemViewItem` drawing (`kde/breeze` is present
but I did not read the style's item view code, so what a hover repaint costs inside Breeze is
unread).
