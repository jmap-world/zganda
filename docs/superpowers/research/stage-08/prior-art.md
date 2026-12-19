# Live-view maintenance: how nine comparable systems keep query results current

Read on 2026-12-19 for stage 8. Each claim is marked **verified** (the source or the official page was read) or **unverified** (a search snippet, a secondary source, or memory).

## 1. GRDB (Swift)

- **(a) How it learns of changes.** It tracks a `DatabaseRegion`, a set of tables, columns and rowid sets. Each commit is checked against that region (`GRDB/Core/DatabaseRegion.swift`). **verified**
  - Rowid-granular tracking only works for numeric primary keys. Otherwise it refetches "just in case" (issue #601 snippet). **unverified**
  - The docs say tracking covers triggers and foreign-key actions, and misses `WITHOUT ROWID` tables, schema changes and changes made outside GRDB (`GRDB/Documentation.docc/Extension/ValueObservation.md` ll. 7, 231-235). **verified**
  - `DatabaseRegionObservation` calls you right after a commit with no values, "before any other thread" can write (`Extension/DatabaseRegionObservation.md`). **verified**
- **(b) Re-run or incremental.** It re-runs. `ValueObservation` fetches "a fresh value whenever any component of its fetched value is modified". It "tracks changes in a DatabaseRegion, not changes in values". Changes may be coalesced, and `removeDuplicates()` drops equal values (`ValueObservation.md` ll. 79-87, 254-260). **verified**
  - GRDB has no list diff. The author said of the experimental GRDBDiff, "I'm not impressed with the current results" (issue #500, comment). GRDBDiff's README says "EXPERIMENTAL - DON'T USE IN PRODUCTION". The old FetchedRecordsController diffed, was Core Data-inspired and "might be so-so on bigger data sets". **verified**
  - GRDBQuery's `@Query` only re-publishes the whole array to SwiftUI (`github.com/groue/GRDBQuery` README). **verified**
- **(c) Large lists.** Not documented. The docs warn: "ValueObservation can create database contention… observations fetch fresh values, and can delay read and write database accesses" (`ValueObservation.md` l. 262). **verified**
- **(d) Counts.** Not found as a feature. A count is just another observed request, re-run when its region is touched.
- **(e) Problems.**
  - Issue #1388, "Writing a lot of data while observing performance issue". **unverified**
  - Discussion #1549, observations sharing one region all fire together. **unverified**
  - The WAL-truncation double-notification quirk. **verified** (`ValueObservation.md` l. 299)

## 2. Android Room and Paging 3

- **(a) How it learns of changes.** It is table-level only. `TriggerBasedInvalidationTracker` keeps an in-memory table `(table_id, invalidated)`. Temp triggers on observed tables set the flag. After each write transaction Room checks the flags and notifies (`androidx/androidx: room3/room3-runtime/.../InvalidationTracker.kt` ll. 136-151). **verified**
  - Triggers are installed only for tables with active observers. **verified**
- **(b) Re-run or incremental.** It re-runs.
  - `LimitOffsetPagingSource` registers `invalidationTracker.createFlow(*tables)` and calls `pagingSource.invalidate()` when it fires (`room3-paging/.../LimitOffsetPagingSource.kt` ll. 84-98). **verified**
  - Paging then builds a new `PagingSource`. The list is not patched, and no moves or positions are computed. Paging's docs say: "Room invalidates queries on any data insertion" (developer.android.com/topic/libraries/architecture/paging/v3-network-db). **verified**
  - Stack Overflow answers say Room cannot know what a table change means for one query, so it re-runs it. **unverified**
- **(c) Large lists.**
  - The source is a LIMIT/OFFSET window plus an item-count query. It declares `jumpingSupported = true` and uses `getClippedRefreshKey` (`LimitOffsetPagingSource.android.kt`, googlesource snapshot). **verified**
  - Nothing is documented about cost at 100k to 1M rows. **not found**
- **(d) Counts.** Not found as a feature. A `COUNT` query is a normal observed query, re-run on any change to its table.
- **(e) Problems.**
  - The list "scrolls to the beginning" or jumps after repeated invalidation (Stack Overflow 70364947, 70127248). **unverified**
  - Any write to a table re-runs every query on it. The advice is to batch writes in one transaction (krossovochkin.com/posts/2020_12_18_android_room_hidden_costs). **unverified**

## 3. Mailspring and N1

- **(a) How it learns of changes.** `DatabaseStore` emits a `DatabaseChangeRecord` per class with type `persist` or `unpersist` and the full model objects (`app/src/flux/stores/database-change-record.ts`). **verified**
  - The C++ sync engine streams deltas through `MailSync/DeltaStream.cpp`. I confirmed the file exists but did not read it. **unverified**
- **(b) Re-run or incremental.** It is a mix, the closest match to our open question (`app/src/flux/models/query-subscription.ts`, read in full). **verified**
  - The subscription holds a `MutableQueryResultSet` of ids, a window `offset`/`limit`, and a cache of models.
  - For each changed object it checks whether the object is in the set (`offsetOfId`) and whether it should be (`item.matches(matchers)`).
  - It handles the cases separately:
    - A removal or a stop-matching row is deleted from the set. It counts as an "unknown impact".
    - A newly matching row is added by model. It also counts as an "unknown impact", because its position needs the DB.
    - An in-set row whose sort attributes are unchanged is updated in place (a "known impact", no query).
  - Any unknown impact triggers `update({mustRefetchEntireRange: true})`. That re-runs the windowed query and fetches only missing models.
  - If the window offset is above 0 and some changed object was not in the set, it refetches as well. The code says it "can't be sure" otherwise.
  - Change records that arrive during a fetch are queued and applied afterwards. A `_queryVersion` check discards stale answers.
  - It emits whole results, not positional diffs. The same file throws on count queries ("You cannot listen to count queries").
  - The Unread view whitelists recently read threads so a row does not vanish when read (`unread-query-subscription.ts`). That is a product rule layered on the query.
- **(c) Large lists.** Windowed ranges with offset/limit; ids are fetched first, then missing models (`_fetchRange`, `_fetchMissingModels`). **verified** No cost figures at scale. **not found**
- **(d) Counts.**
  - The `ThreadCounts(categoryId, unread, total)` table is maintained on write in the C++ engine. `Thread.cpp` runs `UPDATE ThreadCounts SET unread = unread + ?, total = total + ? WHERE categoryId = ?` with per-category diffs (`Foundry376/Mailspring-Sync: MailSync/Models/Thread.cpp` ~l. 406). **verified**
  - The UI store throttles to 1 s, re-reads `SELECT * FROM ThreadCounts` on any Thread change, and compares with `_.isEqual` before triggering (`app/src/flux/stores/thread-counts-store.ts`). **verified**
  - Whether the counter update shares the thread's transaction: **unverified**.
- **(e) Problems.** Counter drift shows up in the issue titles. Issue #916 is "shows negative counts for folders". Issue #711 is "Unread count still on without unread messages". The sync repo has a test invariant `thread_counts` that checks `ThreadCounts` against `ThreadCategory` (`Mailspring-Sync/test/README.md`). **verified** (titles and README only; I did not read the issue bodies)

## 4. Thunderbird Panorama (`mailnews/db/panorama/`, mozilla/releases-comm-central)

- **(a) How it learns of changes.** Typed callbacks, synchronous with each write.
  - `MessageDatabase` calls `listener->OnMessageAdded`, and `OnMessageFlagsChanged(old, new, oldFlags, newFlags)` (`MessageDatabase.cpp` ll. 189, 1057). **verified**
  - A `LiveView` registers when its listener is set (`LiveView.cpp` ll. 927-940). **verified**
- **(b) Re-run or incremental.** Incremental, and per message.
  - `LiveView::Matches()` tests the filters on each message. It runs on the new message, and for flag or tag changes on both the old and new header. That yields add, remove or change events (`CheckIfChangeMatches`, `LiveView.cpp` ll. 841-876). **verified**
  - The JS side (`content/LiveViewDataAdapter.mjs`) keeps a sparse `_rowMap`. On `onMessageAdded` it scans linearly for the sorted position, then `splice` and `tree.rowCountChanged(index, 1)`. It handles removal the same way, and flag changes via `invalidateRow` (ll. 197-262). **verified**
  - There are no moves. A sort-key change is not handled in the base adapter.
  - The `splice` branch is guarded by `index == 0 || this._rowMap[index-1]`. When the previous slot is not loaded, no row is inserted but the count still grows. Unloaded rows are left as holes to be filled by a later select chunk. **verified**
- **(c) Large lists.**
  - It issues a `COUNT` query, sizes the sparse array to that count, and fills it in chunks with `onSelectedChunk` (`sortBy`, ll. 160-170 and 265-278). **verified**
  - The docs say the adapter "maintains a sparse array of messages that is populated on demand" (`docs/index.md`). **verified**
  - No cost figures. **not found**
- **(d) Counts.** In the files read, only `SELECT COUNT(*)` queries per folder and thread (`MessageDatabase.cpp` ll. 387-440). I found no maintained counters there. **verified** (limited grep)
- **(e) Problems.** The docs call the system "under development… not live" (`docs/index.md`). I found no tracker reports. **not found**

## 5. KDE Akonadi

- **(a) How it learns of changes.** The server sends typed change notifications (item add, change, remove and move; collection events). `Monitor` filters them. `translateAndCompress` merges or removes redundant ones, for example a modify followed by a delete (`src/core/monitor_p.cpp` ll. 646, 875-886). **verified**
  - `ChangeRecorder` persists pending notifications to a journal file and replays them one at a time (`changerecorder_p.cpp`). **verified**
- **(b) Re-run or incremental.** Incremental. `EntityTreeModel` handles each notification and appends rows.
  - An added item is appended: `row = collectionEntities.size()` and `beginInsertRows(row,row)` (`entitytreemodel_p.cpp` ll. 1068-1082). **verified**
  - A changed item becomes `dataChanged` only. It is never repositioned (ll. 1124-1158). **verified**
  - A move is remove plus add. **verified**
  - So sorting is left to a proxy model. That conflicts with our rule against Qt proxies, since a proxy loads every row. **verified** (the proxy is inferred from the append; the ETM does not sort).
- **(c) Large lists.** Lazy population by collection (`fetchMore`), documented at api.kde.org/akonadi-entitytreemodel.html. **verified** (snippet). There are no scale figures. **not found**
- **(d) Counts.** Counters are maintained on write, with a cache.
  - Server-side `CollectionStatistics` is a cache of `{count, size, read}` per collection. `itemAdded` and `itemsSeenChanged` adjust it incrementally. `invalidateCollection` drops the entry, and the next read recomputes with one SQL `COUNT(DISTINCT …)` query (`src/server/storage/collectionstatistics.cpp`, `.h`). **verified**
  - `NotificationCollector` calls the invalidation on item changes. **verified** (the call sites)
  - The client-side `Monitor` batches statistics notifications with a 500 ms single-shot timer (`monitor_p.cpp` l. 83). **verified**
- **(e) Problems.**
  - bugs.kde.org #312460, "Kmail can not show correct number of unread mails". **verified** (title; resolved)
  - bugs.kde.org #338571, folder synchronisation very slow. **unverified**
  - The header says statistics are "requested very often" and the cache "massively improves initial folder listing" under load. **verified**

## 6. KDE Sink

- **(a) How it learns of changes.** It uses a revision log. The resource's store is revision-numbered. A live query's `QueryRunner` listens for `revisionChanged`, replays entities from `resultProvider.revision()+1` to `maxRevision()`, then stores the new revision (`common/queryrunner.cpp` ll. 183-230, 311-323). **verified**
  - If the revision it wants was cleaned up it logs an error. **verified**
- **(b) Re-run or incremental.** Incremental, with a pipeline of filter stages.
  - Each replayed entity passes through the stages as `Creation`, `Modification` or `Removal`. `Filter` always passes removals. A non-matching modification is turned into a Removal, because it cannot know whether the entity was in the result. A TODO says to turn "did not match so far, but now does" into an Add (`common/datastorequery.cpp` ll. 160-175). **verified**
  - `Reduce` and `Aggregator` (`Count`, `Collect`) group by a property and recompute the group of each touched value (`ll. 220-345`). **verified**
  - `ModelResult` appends or inserts and emits `dataChanged` (`common/modelresult.cpp`). I did not verify where sorting happens. **unverified**
- **(c) Large lists.** Initial queries run in batches (`mBatchSize` from `query.limit()`, `fetch()` for more). `docs/queries.md` describes `fetchMore` and says "the model is always populated asynchronously". **verified** No figures. **not found**
- **(d) Counts.** Aggregation by a reduce stage on the same pipeline. No maintained counters were found. **verified**
- **(e) Problems.** Only the TODOs above. Also a query in progress sets `mRevisionChangedMeanwhile` and replays again afterwards. **verified**

## 7. Delta Chat core (Rust)

- **(a) How it learns of changes.** It emits typed events, and each emitter decides when.
  - `MsgsChanged{chat_id, msg_id}`: "Set if only a single chat is affected… otherwise 0".
  - `ChatlistChanged`: "set of chats or the order… has changed".
  - `ChatlistItemChanged{chat_id: Option}`: with `None`, "all currently visible chats need to be rerendered".
  - Source: `src/events/payload.rs`, `src/events/chatlist_events.rs`. **verified**
- **(b) Re-run or incremental.** The core sends invalidation only. The UI reloads the id list through `get_message_ids` or `get_chatlist_entries`, then fetches items by id through `get_chatlist_items_by_entries` (`deltachat-jsonrpc/src/api.rs` ll. 718-740, 1312). **verified** (API names; how each UI reloads: **unverified**)
  - A comment in `chatlist_events.rs` admits that finding the affected chats for a contact change is "too expensive", so it sends `None` (reload everything cached).
- **(c) Large lists.** Ids first, items on demand, with the UI holding the cache. No scale figures. **not found**
- **(d) Counts.** Re-count per chat. `ChatId::get_fresh_msg_cnt` runs a `COUNT` with `state=10 AND hidden=0`. A comment says a combined index on `(state, hidden, chat_id)` cut a query from 110 ms to 2 ms at 18k messages, and from 26 ms or 6 ms to 0-1 ms at 50k (`src/chat.rs` ll. 910-921). **verified**
- **(e) Problems.** Open issue #6368, "Mark older messages as noticed when message is marked as read via flag synchronization". **verified** (title)

## 8. Core Data `NSFetchedResultsController` and Realm

- **NSFRC.**
  - It monitors its context's changes and reports "when result objects change location or when sections change". Only a section's rows, ordering and cache are updated, and the controller "doesn't show changes until… `processPendingChanges`" (Apple docs, developer.apple.com/documentation/coredata/nsfetchedresultscontroller). **verified**
  - It needs a sort descriptor. A cache is tied to a fixed request and has to be deleted before any change. It does not follow a mass reset (`reset()` needs `performFetch()` and a reload). **verified**
  - Apple's delegate docs suggest reloading for many simultaneous changes (snippet). **unverified**
  - `fetchBatchSize` lazily faults objects, giving ids-first behaviour. **unverified** (hackingwithswift tutorial)
  - Scale figures: **not found**.
- **Realm.**
  - A notification gives deletion, insertion and modification indices, and is skipped if the collection did not change (realm-swift PR #3359). **verified** (snippet)
  - Moves are computed internally and then flattened to delete+insert pairs. Real moves were computed "only for unsorted queries", and a maintainer said exposing them is "a decent investment of work" (issue #3571). **verified**
  - Modification indices are reported in pre-change positions (issue #5499 snippet). **unverified**
  - Inserting a row marked all following rows "modified", forcing hundreds of needless reloads (issue #3571). **verified**

## 9. IVM for client-side SQLite

- **LiveStore.** Per-table reactive refs. A materializer write invalidates the refs of the tables it wrote, and "equality is intentionally false to force recomputation". Queries are re-run (docs.livestore.dev API page `StoreInternals`, and the reactivity page). **verified** (snippet). No measurements read.
- **vlcn / cr-sqlite.** Its docs say changes are known at "a table level" (`rx-tbl`). The `update_hook` maps back to live queries, which are "proactively re-run". Query-level `rx-query` was planned (vlcn.io/blog/the-march-to-reactivity, docs "Reactivity"). **verified** (snippet)
- **Riffle (MIT CSAIL, UIST 2023).**
  - The paper says "efficient incremental query maintenance ensures the UI remains responsive", and that a materialized view refreshed by a full query "did not resolve the problem". Queries with many joins sometimes took over 10 ms, so they moved to SKDB, which does incremental view maintenance (groups.csail.mit.edu/sdg/pubs/2023/riffle-uist-23.pdf). **unverified** (snippet only, partly truncated)
  - The Riffle project ended in December 2024 (riffle.systems). **verified** (snippet)
- **Rocicorp Zero.** It has a real operator-graph IVM in `packages/zql/src/ivm/` (`take.ts`, `skip.ts`, `join.ts`, `filter.ts`, `aggregate.ts`, `exists.ts`). The `Take` operator keeps `{size, bound}` per partition and a refill phase for removals (`rocicorp/mono`). **verified** (file listing and the head of `take.ts` only). Measurements: **not found**.
- Nothing I found reports measurements at 1M rows for IVM against re-running.

## Synthesis

**Approaches used by the closest programs.**
- **Typed or revision-based changes, incremental per entity (Sink, Panorama, Akonadi).**
  - All three apply per-entity events to the list.
  - None computes a full position-and-move result.
  - Akonadi appends and leaves sorting to a proxy.
  - Sink has TODOs for "now matches" and "no longer matches".
  - Panorama has no move logic, and a linear-scan insert in JS.
- **Mailspring, the closest in shape (ids window, changed objects).**
  - It maintains the set incrementally only for the safe case: an in-set row whose sort key and filter inputs did not change.
  - Any entry, exit, or possible sort change re-runs the windowed query.
  - It gives up positional diffs and sends whole results.
  - It also refetches whenever the offset is above 0 and some changed object was not in the set.
- **Table-level invalidation plus full re-run (Room, GRDB, LiveStore, vlcn).**
  - It is simple and never wrong.
  - Every user reports its cost: storms of re-queries, and list jumps after invalidation.
  - The mitigations offered are batching writes into one transaction, coalescing, and `removeDuplicates`.
- **Invalidation only, UI reloads ids (Delta Chat).** Its events carry a chat and message id, or zero for "many". It admits that precise targeting is sometimes "too expensive".

**Warnings from their experience.**
1. **Entering and leaving a filter is the hard part.**
   - Sink, Mailspring and Realm all hit it.
   - Sink emits a removal for a non-matching modification "anyways".
   - Mailspring refetches the window.
   - Realm flattened moves and never exposed them for sorted queries.
   - Because our change set carries ids only, no old values exist. A view therefore cannot tell "left the filter" from "never in it" unless it keeps its own id set (Mailspring's `offsetOfId`).
2. **Positions need the sort key.** For ids in a windowed view, the safe incremental case is a pure property change on a row already in the list, with the sort and filter columns untouched. Everything else needs a query or a seek by sort key.
3. **Counters drift.** Mailspring has negative or stuck counts. KMail had wrong unread numbers. Akonadi and Delta Chat both keep a re-count fallback (Akonadi's `invalidateCollection`, Delta Chat's indexed `COUNT`). Delta Chat's index figures (2 ms at 18k messages) show the re-count cost.
4. **Coalescing is needed in every system that re-queries.** Mailspring throttles counts to 1 s. Akonadi coalesces statistics for 500 ms. Room and GRDB say to batch writes.
5. **Races between answers and changes.** Mailspring uses a version counter and queues change records during a fetch. Sink sets `mRevisionChangedMeanwhile` and replays again. Our "answer arrives before the change" ordering rule (§9) matches this.
6. **Sorting through a proxy loads every row.** Akonadi appends and relies on proxies. Our rule against Qt proxies means the view must place rows itself.
7. **No source I found measured any of these at 1M rows.** Delta Chat's comment (50k messages) is the nearest.

## Not found or unconfirmed

- Scale measurements (100k to 1M rows) for all programs.
- The contents of Mailspring's `DeltaStream`, and whether its counters share a transaction.
- Panorama's folder-level counters, and any issue reports on it.
- Sink's sort placement in `ModelResult`.
- Primary sources for the Riffle numbers and for the NSFRC and Realm limits beyond what is listed above.
