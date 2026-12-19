# Live-view maintenance across the industry: second survey

Read on 2026-12-19 for stage 8, after `prior-art.md`. **verified** means the primary source was read. **unverified** means only a search snippet or a secondary source was seen.

## 1. Apple PhotoKit
- **Family:** incremental, with an explicit fallback flag.
- **Positions:** `PHFetchResultChangeDetails` gives `removedIndexes`, `insertedIndexes`, `changedIndexes` and `enumerateMoves`. `changedIndexes` are in the after-state, while `performBatchUpdates` expects the before-state. Apple tells the app to apply `changedIndexes` outside the batch (https://developer.apple.com/documentation/photos/phfetchresultchangedetails). **verified**
- **Fallback:** "If this value is `false`, the fetch result is too different from its original state for incremental change information to be meaningful… (If displaying the fetch result's contents, reload your user interface to match the new fetch result.)" (https://developer.apple.com/documentation/photos/phfetchresultchangedetails/hasincrementalchanges). **verified**
- **Opt-out:** `PHFetchOptions.wantsIncrementalChangeDetails = false` tells Photos to say only "changed, fetch again". **unverified** (snippet at apple-docs.everest.mt)
- **Sample code:** Apple's sample reloads when `!hasIncrementalChanges || hasMoves` (robovm/apple-ios-samples, `AAPLAssetGridViewController.m`). **unverified** (snippet)
- **Design statement:** none found.

## 2. UIKit/AppKit diffable data sources, Swift `CollectionDifference`
- **Family:** snapshot and diff. This is family 1 with a diff; the app never states positions.
- **Why Apple moved:** WWDC19 session 220 says the old way meant "crashes, hassles, complexity" and that the app's "truth" was split. It sells the new API as one that "completely avoids synchronization bugs, exceptions, and crashes" (https://developer.apple.com/videos/play/wwdc2019/220/). **verified**
- **Cost:** "this is a linear operation, O of N… the more items you have, the longer your diff takes". If the diff is slow, call `apply` from a background queue, and be consistent about it. **verified**
- **Later change:** in 2024 Apple restricted the data source to the main actor. Its stated reason was that only the identifier diff runs in the background and the benefit is "generally minimal" (quoted at jessesquires.com/blog/2024/12/19/diffable-data-source-main-actor-inconsistency/). **unverified** (snippet)
- **Escape hatch:** `applySnapshotUsingReloadData` "resets the UI… without computing a diff" (https://developer.apple.com/documentation/uikit/uicollectionviewdiffabledatasource-9tqpa/applysnapshotusingreloaddata(_:completion:)). **verified** (snippet of the official page)
- **`CollectionDifference`:** it uses a linear-space Myers algorithm with worst case O(n*m). Moves are derived afterwards by `inferringMoves()` (swiftlang/swift `stdlib/public/core/Diffing.swift` ll. 142-151, 345-348, and `CollectionDifference.swift`). **verified**

## 3. Android `DiffUtil`, `AsyncListDiffer`, `ListAdapter`
- **Family:** diff of two lists.
- **Algorithm:** Myers, O(N + D²) expected time and O(N) space, with a second pass for moves.
- **Move cost:** the move pass adds O(MN). With the move flag off, the cost is "O(N²) where N is the number of added, moved, removed items".
- **Limits and timings:**
  - The maximum list size is 2^26.
  - 1000 items with 200 changes took 27 ms with moves and 13.5 ms without, on a Nexus 5X.
  - Large lists should run on a background thread.
  - If both lists are sorted by the same key, disable move detection.
- **Source:** https://developer.android.com/reference/androidx/recyclerview/widget/DiffUtil. **verified**
- **Fallback:** none in DiffUtil. `notifyDataSetChanged` is the app's own reset.

## 4. Heckel's algorithm: IGListKit, DifferenceKit, RxDataSources
- **Family:** diff, linear time, using unique identifiers.
- **IGListKit:** the algorithm is "adapted from… A technique for isolating differences between files by Paul Heckel… to find a minimal diff… in linear time O(n). It finds all inserts, deletes, updates, and moves" (https://instagram.github.io/IGListKit/getting-started.html). **verified**
- **The catch:** each model needs a `diffIdentifier()` that is unique and stable. **verified** (README via Kagi)
- **DifferenceKit:** it is "optimized based on Paul Heckel's algorithm" with O(n) cost, "However, not always calculates the shortest differences". It says RxDataSources and IGListKit are built on the same algorithm (https://ra1028.github.io/DifferenceKit/). **verified** (snippet)
- **Fallback:** none.

## 5. Meteor
- **Families:** `PollingObserveDriver` is poll-and-diff (family 1). `OplogObserveDriver` is incremental (family 2).
- **Maintainers' rationale:** poll-and-diff "is simple and has historically contained very few bugs. But the cost… is proportional to the poll frequency and to the size of each query result". The oplog driver must understand selectors, sort and modifiers "at a much deeper level" (`docs/long-form/oplog-observe-driver.md`, ll. 9-14). **verified**
- **Goal:** "for `OplogObserveDriver` to be indistinguishable from `PollingObserveDriver`". Users can disable it as a workaround (same file, l. 71). **verified**
- **Static fallback:** `cursorSupported` returns false for `skip`, for `limit` without `sort`, for `$where`, `$near` and the like. Skip is unsupported because "we would need to keep track of all skipped documents" (`packages/mongo/oplog_observe_driver.js` ll. 1035-1048). **verified**
- **Limit handling:**
  - It keeps `_published` (at most `limit` ids) and an `_unpublishedBuffer` of the next rows.
  - A removal from `_published` pulls the buffer's minimum in. A change can move a row between the buffer and `_published` using a comparator.
  - When the buffer empties and `_safeAppendToBuffer` is false, it calls `_needToPollQuery()`. That re-polls the whole query (ll. 255-345, 460-500). **verified**
  - The same re-poll runs after oplog skips, Mongo failover, and failed document fetches (ll. 138-215, 543-546). **verified**
- **Moves:** the driver rejects ordered callbacks (`addedBefore`, `movedBefore`) and throws "only supports unordered observeChanges" (l. 68). Its client-side cousin gives positions. **verified**

## 6. Firebase Firestore
- **Family:** incremental, in the client SDK `View`.
- **Position output:** `docChanges()` gives each change an `oldIndex` and a `newIndex` (-1 when not applicable). The SDK computes these in `changesFromSnapshot` with an index tracker over the sorted document set (`packages/firestore/src/api/snapshot.ts` ll. 995-1072). **verified**
- **Incremental logic:** `View.computeDocChanges` (`core/view.ts`) tests each changed document against the query and tracks Added, Modified and Removed. It also keeps the document at the edge of the limit. **verified**
- **Refill signal:** it sets `needsRefill = true` in two cases. One is a removal from a full limit query ("We'll need to requery from the local cache to see if we know about some other doc that should be in the results"). The other is a modified document that moved from inside the limit to outside (view.ts ll. 186-212). **verified**
- **Refill rule:** a refill may only add documents. An assertion says a view is never refilled with documents that themselves need a refill (l. 267). **verified**
- **Design statement:** only the code comments above. **not found** for a write-up.

## 7. RethinkDB changefeeds
- **Family:** server-side incremental, restricted to `orderBy(index).limit(n)` for offsets.
- **Offsets:** with `includeOffsets`, each change has `old_offset` and `new_offset`. "If `old_offset` is set… the element at `old_offset` is being deleted; if `new_offset` is set… then `new_val` is being inserted at `new_offset`." The client does `splice(old,1)` then `splice(new,0,val)` (https://rethinkdb.com/api/javascript/changes). **verified**
- **Unsupported:** on a feed that does not support offsets the option "will raise an error". Docs say `orderBy` "must be used with a secondary index or the primary index" and needs `limit` (https://rethinkdb.com/docs/changefeeds/javascript/). **verified**
- **Overflow:** past `changefeedQueueSize` (default 100,000), the server drops early changes and sends `{error: "Changefeed cache over array size limit, skipped X elements."}`. **verified**
- **Horizon:** the docs point to Horizon's `applyChange` in `client/src/ast.js` as the full client implementation. I did not read it. **unverified**

## 8. TDLib (Telegram)
- **Family:** none of the three. The server sends one absolute sort key per chat, and the client sorts.
- **Mechanism:** "The correct order of chats in chat lists is maintained by TDLib, so the Application only needs to listen to updates that change the `chat.positions` field and sort all chats by the pair `(position.order, chat.id)`" (https://core.telegram.org/tdlib/getting-started). **verified**
- **Update shape:** `updateChatPosition` carries the new position, and "If new order is 0, then the chat needs to be removed from the list". `loadChats` loads more on demand (class reference pages). **verified** (snippets)
- **Fallback:** none. The client's cache is the only truth.

## 9. .NET DynamicData
- **Family:** incremental change sets with a size-based reset.
- **Change reasons:** `Add`, `Update`, `Remove`, `Refresh`, `Moved` (`Cache/ChangeReason.cs`). **verified**
- **Defaults:** `BindingOptions.DefaultResetThreshold = 25` (`Binding/BindingOptions.cs`). The `Sort` operator defaults to `resetThreshold = -1` (off). `Sort` and `SortAndBind` carry a `ResetThreshold` option, plus `UseBinarySearch`, which requires a pure comparer. **verified**
- **Rule:** when `changes.Count >= resetThreshold`, `Sort` re-sorts everything instead of placing items (`Cache/Internal/Sort.cs` ll. 122-124, 178-181). **verified**
- **Docs rationale:** "For large numbers of changes finding the position for each item can be very slow. The reset threshold is used to instruct the algorithm to re-sort all items when the total number of changes exceeds the threshold" (wiki `Sorting.md`, ll. 28). The author adds "I mostly do not have to specify these optimisations" (l. 33). **verified**
- **Trap:** issue #749 reports an unexpected `Reset` on first load, and #397 gives the workaround `resetThreshold = int.MaxValue`. **unverified** (snippets)

## 10. Drift, SQLDelight, SwiftData
- **Drift:** invalidate and re-run. "Stream queries are implemented as a heuristic… the associated queries are rescheduled and will run again… Stream queries should typically return relatively few rows" (https://drift.simonbinder.eu/dart_api/streams/). **verified**
- **SQLDelight:** invalidate and re-run. `Query.Listener.queryResultsChanged()` fires and `asFlow` re-queries. Jake Wharton: "We are sending notifications of change and not the change itself. We can't really send the change itself even if we wanted to because we can't run the query on partial database data and partial in-memory data" (github.com/cashapp/sqldelight/issues/2767). **verified** (snippet)
- **SwiftData `@Query`:** it "performs the fetch when the view appears, and tells SwiftUI about any subsequent changes to the fetched models" (https://developer.apple.com/documentation/swiftdata). The internals are **not found**.

## 11. Fastmail, Overture, JMAP, Geary, Evolution
- **JMAP spec:** `Foo/queryChanges` is incremental, and the server may answer `cannotCalculateChanges` ("The client MUST invalidate its Foo cache"). Servers "SHOULD be able to calculate changes from any state string… within the last 30 days" (RFC 8620 ll. 1769, 1826-1840; `references/ref-standards/rfc/jmap/rfc8620.txt`). `upToId` lets the server limit the update to a prefix of the list (l. 2669). **verified**
- **Overture `WindowedQuery`** (fastmail/overture, `source/datastore/query/WindowedQuery.js`):
  - It applies a `removed` list of ids and an `added` list of `{index, id}`. Past `upToId`, "any information past this id must be discarded, and if the id can't be found the list must be reset" (ll. 770-790, 1055-1060). **verified**
  - It has `clientDidGenerateUpdate`, a client prediction. "If it turns out to be wrong the list will be reset" (l. 959). **verified**
  - `total` is used to tell whether a removed id was in the list at all (ll. 728-735, 1062). **verified**
- **Fastmail's server side:** the offline cache keeps an `EmailMailboxes` store keyed `[MAILBOX_ID, REMOVED_MODSEQ, ADDED_MODSEQ]`. It computes a `queryChanges` delta by sorting old and new records together and walking them (https://www.fastmail.com/blog/offline-mail-storage/). **verified**
- **Geary:** `ConversationMonitor` source not read. **not found**
- **Evolution:** `CamelFolderChangeInfo` has four lists (added, removed, changed, recent UIDs). A UID never appears in more than one of the first three. The wiki calls it "a simple and efficient way to update a display… without having to poll the whole folder" (https://wiki.gnome.org/Apps/Evolution/Camel.Folder). **unverified** (snippet). It carries no positions.

## 12. Linear, Figma LiveGraph, Replicache/Zero, Materialize, Noria, Skip
- **Figma LiveGraph (a migration, and the clearest one found):**
  - It began with a mutation-based cache, "For every row mutation… the corresponding query result was directly modified in the cache". It moved to an invalidation-based cache with re-query.
  - Reason: "Caches need to be notified only about the possibility of changes… Re-querying the database on invalidation always yields the newest result, so ordering of updates is insignificant". It also found "most query results never change after initial load".
  - The hard cases are over-invalidated on purpose, a stated tradeoff.
  - Source: https://www.figma.com/blog/livegraph-real-time-data-at-scale/. **verified**
- **Linear:** a sync engine for objects. I found nothing about sorted lists or IVM. A talk by Tuomas Artman exists (https://linear.app/now/scaling-the-linear-sync-engine). **not found** on this question.
- **Replicache/Zero:**
  - Zero has an operator-graph IVM in `packages/zql/src/ivm` (see the first survey), and a "Take" operator with refill.
  - The only descriptions I saw are DeepWiki pages. **unverified**
  - No design write-up or recommendation for a single-user embedded store. **not found**
- **Materialize and differential dataflow:**
  - Its blog says "only asked for the top 5 elements, Materialize can only incrementally maintain the view if somewhere it maintains a complete ranking" (https://materialize.com/blog/debugging-query-performance/). **unverified** (snippet)
  - Its docs say window-function views "recompute the results from scratch for that partition" (materialize.com/docs/transform-data/idiomatic-materialize-sql/top-k/). **unverified** (snippet)
  - No recommendation for embedded use. **not found**
- **Noria:** partially-stateful dataflow, with state evicted and refilled by "upqueries". It is aimed at read-heavy web applications (https://pdos.csail.mit.edu/papers/noria:osdi18.pdf). **unverified** (snippet). No statement about embedded use.
- **Skip/SKDB:** a reactive SQL database with IVM. Riffle's paper says it moved to SKDB because a refreshed materialized view "did not resolve the problem" and SKDB "can maintain a materialized view without recomputing from scratch" (https://dl.acm.org/doi/fullHtml/10.1145/3586183.3606801). **unverified** (snippet). I found no recommendation for a single-user store.

## Synthesis

**Domain systems with typed changes.** PhotoKit, Firestore, RethinkDB and Overture's `WindowedQuery` apply changes incrementally and give positions. Overture, Firestore and PhotoKit each keep a documented give-up signal. TDLib sends one sort key per item and lets the client sort. Evolution and Meteor's oplog driver also work from typed changes. Overture says an unplaceable id "must be reset".

**General-purpose database libraries.** Drift, SQLDelight, Room and GRDB invalidate and re-run. Their authors give reasons: Wharton ("we can't run the query on partial database data and partial in-memory data") and Drift ("should typically return relatively few rows").

**Where a fallback signal appears.**
- PhotoKit: `hasIncrementalChanges == false`.
- JMAP: `cannotCalculateChanges`.
- Overture: `reset()` when `upToId` is not found.
- Firestore: `needsRefill`.
- Meteor: `_needToPollQuery`.
- RethinkDB: queue overflow error.
- DynamicData: `resetThreshold`.
- Apple diffable: `applySnapshotUsingReloadData`.

**Who singles out what.** No practitioner source ranked these designs. The nearest are:
- Figma, who moved from mutation to invalidation.
- Apple, who moved from hand-applied updates to snapshot and diff.
- Riffle's authors, who moved to IVM.
- Meteor's own docs, which call polling simple and rarely buggy.

**Not found:** scale figures near 1M rows, and any recommendation of a general IVM engine for a single-user embedded store.
