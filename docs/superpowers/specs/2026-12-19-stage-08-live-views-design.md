# Stage 8: Live views

**Status:** approved on 2026-12-19. Names of modules, types, tables and files are provisional; the
PLAN may rename them, but not change what they hold.

This document designs stage 8 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.8 there). The stage builds the only way the interface reads data. Today `zganda-store`
publishes a change set for every commit and answers reads by identifier, and nothing keeps a
query answered. After this stage it holds live views: a list, a record or a count, defined by
a value of the domain, opened and closed at no standing cost, each kept current from the
store's change sets and reporting every change as a diff that obeys the law of views; rows
fetched by identifier off the caller's thread; and the counts a mailbox shows, kept by the
writer so that reading one never scans. Everything is exercised from Rust tests. Stage 10
joins the views to the item models of stage 6.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§9 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- The SPEC of stage 7, [`2026-12-18-stage-07-store-design.md`](2026-12-18-stage-07-store-design.md):
  the writer, the published change sets, the commit number and the readers this stage stands
  on. "Stage 7's D1" is a decision of its §3.
- The strategy files: [`Storage_Access.md`](../../Storage_Access.md),
  [`Async_And_Concurrency.md`](../../Async_And_Concurrency.md),
  [`Error_Handling.md`](../../Error_Handling.md), [`Type-Rules.md`](../../Type-Rules.md) and
  [`TESTING.md`](../../TESTING.md).
- [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md)
  and [`docs/PLATFORMS.md`](../../PLATFORMS.md).

The stage realises §9 of the architecture as far as Qt, the "Store readers" row of §15, and
the row "The law of views" of §17. The changes it proposes to them are in §7.

The research is in [`research/stage-08/`](../research/stage-08/): `measurements.md` (what the
store's queries and three ways of comparing sequences cost at a million messages),
`prior-art.md` and `industry.md` (how other programs keep a query answered) and `libraries.md`
(the crates surveyed). The measurements were taken with SQLite's shell and a scratch program,
on a host under other load: they chose the design, and are not the stage's records. A claim
below that rests on them says so, and §18 gives the PLAN's first tasks the job of building
each.

## 1. Intent

A mail client with a million messages cannot hand the interface a table and let it sort. The
interface is given a query that stays answered: it is told, row by row, what entered, left,
moved and changed, and asks for the content of the rows it shows. Everything above the store
relies on one promise about that: applying a view's diffs, in order, to what the view was
gives exactly what it is. This stage makes that promise true for every view the domain
defines today, proves it by a test that can fail, and measures what a view of a million rows
costs to open and to keep current, before the models, the core and the window depend on it.

## 2. Goals, non-goals and anti-goals

### Goals

- Every view the domain defines today can be opened: the mailbox list of an account, the
  message list of a mailbox in either direction of received time with or without a keyword
  test, the record of a mailbox or a message, and the message count of a mailbox with or
  without a keyword test.
- Every view obeys the law of views under any sequence of commits, however the change sets
  were coalesced and however slow its consumer is.
- Every one of those views holds at a million messages in one mailbox: it opens, and absorbs
  one change, within recorded budgets (D1).
- A change that touches a few rows costs a view work in proportion to those rows and one
  pass over the identifiers it holds, never a scan of the mailbox in the database.
- A row that stays in a list is never removed and inserted again: its delegate, and what is
  selected, survive every change the view describes by diffs. A reset is the one exception,
  and is sent only when what differs is larger than a reset (§5.7).
- A row whose content changed is always named: no row a consumer holds as current stays
  stale once the view has caught up.
- A count is read, never scanned: one count for each mailbox on show is open all the time.
- A view that is closed costs nothing: no memory, no query, no work on a commit.
- A view's diffs and its rows leave in one ordered stream, a row as it was no earlier than
  the last diff sent before it: the rule stage 6's models rely on.

### Non-goals

- Qt. Nothing here names a model, a thread of Qt's or a delivery to the GUI thread; stage 10
  joins the views to stage 6's models and opens them from the core's notify effects.
- New kinds of view. A list of conversations is stage 34's, a search is stage 33's, a list
  across mailboxes or accounts and other sort keys belong to the stages that show them. §5.5
  says how each will meet this mechanism, and nothing more is built for them.
- Pending operations shown on top of the server's state (stage 13).
- Arranging mailboxes into a tree. The mailbox list is flat and its rows name their parent;
  `zganda-models` arranges them (stage 6).
- Logging. The store returns what it did as values.

### Anti-goals

The stage has failed, even with every test passing, if:

- a view's diffs, applied in order, ever give a sequence other than its query's answer;
- a row's content can change without the view naming the row;
- a count can differ from a real count of the rows, at any commit;
- the writer ever waits for a view's work or for a view's consumer, or a view's work happens
  on the writer's thread. The writer takes the publication slot's lock, which the views
  thread holds for a merge or while one snapshot begins, and for nothing else (D6);
- the GUI thread, or any caller that must not wait, can be made to wait by a view, or takes
  a lock another thread may hold;
- a reader holds a transaction open between two pieces of work, or while it waits for a
  consumer;
- a view that its owner has closed can hold the views thread;
- the views can stay behind for ever while every commit succeeds;
- a queue, a request, a list of changed rows, the number of open views or the identifiers
  the open lists hold together has no bound;
- a view open on one mailbox does work in proportion to another mailbox's size;
- a new kind of view can be added to the domain without the build stopping where this stage
  decides how it is kept current;
- stage 10 has to reshape what a view sends, or stage 6's models, to join the two;
- a figure is recorded without the machine, the file system and the build profile.

## 3. Decisions

Made by the developer on 2026-12-19, while this document was designed.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | Every view the domain defines today gets a budget at a million messages in one mailbox: the plain list, the list with a keyword test, the counts, the records and the mailbox list. No view is added for a later feature | Rule 7. A count for each mailbox is on screen all the time from stage 12, so it is the view met most often; a shape no feature uses yet would be designed without its feature |
| D2 | A long list is kept current incrementally: the store is asked about the changed rows only. When too much changed, the view runs its query again and compares the old sequence with the new, and does not reset. Re-running on every change, and incremental with a reset on overflow, were rejected (§4) | At a million rows a re-run costs about 90 ms for each open list and each change; asking about the changed rows costs about a millisecond. A reset returns the list to the top and destroys every delegate, so it is kept for when nothing smaller is true |
| D3 | The comparison of two sequences is written in the store, and no diff crate is adopted. `similar` and `imara-diff` were rejected (§6) | An identifier appears once in a view, which makes the comparison a lookup and a longest increasing subsequence, bounded by the lengths alone. Both crates solve the general problem: neither reports a move, and each took seconds or did not finish on one shape of change |
| D4 | The writer keeps the counts: how many messages each mailbox holds and how many of them carry each keyword, written in the transaction that writes a message. Holding a set of identifiers for each count, and re-counting on a timer, were rejected (§4) | SQLite counts by scanning: about 120 ms for a mailbox of a million with a keyword test. A kept count is free to open, holds nothing in memory and cannot lag |
| D5 | The design of §5 and the changes to the architecture of §7 | Rule 4 |
| D6 | The views thread begins its snapshot while it holds the publication slot's lock, so that one attempt always gives a snapshot equal to what was taken. Beginning first and retrying when the slot had run past the snapshot was rejected | The slot cannot split a merged change set, so a retry is safe but has no proof of progress under commits that follow each other closely. The cost is that the writer's publication may wait while one snapshot begins; §14 fixes a line for it |
| D7 | The open lists together hold at most 8,388,608 identifiers, beside the bound on the number of open views. No second bound, and 2,097,152, were rejected | A count holds nothing and a list of a million rows holds 8 MB, so one bound on their number bounds no memory. 64 MB serves eight lists of a million rows |
| D8 | Closing is the one way a view's owner ends it, and it reaches a view whose consumer has no room. A sink answers "taken" or "no room" and nothing else. A sink that can also answer "gone", and changing stage 6's delivery to say so, were rejected | Stage 6's delivery accepts and drops what is sent to an inbox that is gone, so "gone" would never come from the one consumer there is; and a consumer that is alive but not draining needs the close in any case |

## 4. Approaches considered

Two questions decide the rest: how a list is kept current, and how a count is.

### How a list is kept current

| Approach | What it is | Trade-off |
| --- | --- | --- |
| Re-run and compare, always | Every change runs the view's query again and compares the two results | It cannot drift: it is the computation the law's test uses as its reference. Its cost is the size of the result, for every open list and every change: about 90 ms at a million rows, so one open list keeps a reader busy through a synchronisation |
| Incremental, reset on overflow | The store is asked about the changed rows only; when too much changed the view runs its query again and sends a reset | About a millisecond a change. A reset returns the list to the top, which the user sees |
| **Incremental, compare on overflow** (chosen, D2) | The same, but on overflow the view compares the old sequence with the new and sends what differs | Both mechanisms are built. The list never jumps unless what differs is larger than a reset |

What other programs show (`prior-art.md`, `industry.md`):

- **General-purpose database libraries re-run:** Room, GRDB, SQLDelight, Drift, and Figma's
  LiveGraph. The library cannot know what a query means. Their own authors bound it by size:
  Drift's stream queries "should typically return relatively few rows", and Room's and GRDB's
  users report storms of queries during bulk writes.
- **Systems built for one domain, with typed changes and large results, are incremental and
  have a way to give up:** JMAP's `queryChanges` with `cannotCalculateChanges` (RFC 8620
  §5.6), IMAP's CONTEXT extension (RFC 5267), Apple's PhotoKit with `hasIncrementalChanges`,
  Firestore's client with `needsRefill`, Fastmail's web client, .NET's DynamicData with a
  reset threshold, Meteor's oplog driver. Qt's own `QSortFilterProxyModel` does it in memory:
  on a changed row it tests the filter again and places the row by a binary search.
- **The careful ones hold the re-run as their reference.** Meteor's stated goal is for its
  incremental driver "to be indistinguishable from" its polling one. That is the law of views
  with a reference computed afresh.
- **Entering and leaving a filter is where they have their faults:** Sink, Mailspring and
  Realm each. The property test of §14 is aimed there.
- **No library does this for us.** The dataflow engines (`dbsp`, `differential-dataflow`)
  maintain sets with weights, not positions, and are built for servers.

Most of those systems hold a window or a prefix of a result. A view here holds every
identifier of its result (§9 of the architecture), so there is no edge of a window to refill,
which is where Firestore and Meteor keep their hardest code.

### How a count is kept current

| Approach | What it is | Trade-off |
| --- | --- | --- |
| **The writer keeps the counts** (chosen, D4) | A table of counts for each mailbox and keyword, written with each message | A fact in two places, kept together by the one statement group that writes a message, as the received time in `message_mailbox` is. Mailspring and Akonadi do this and have each shown wrong counts; §14's test compares every count with a real one after every batch |
| The view holds a set | A count is the size of a set of matching identifiers, maintained as a list is | No change to the layout, and one mechanism for everything. Eight bytes for every matching message in every open count, and opening scans the mailbox at every start |
| Re-count on a timer | The count's query, at most a few times a second | Nothing to keep right. About 120 ms for each change to a mailbox of a million, and a number that lags |

## 5. What the stage delivers

### 5.1 The pieces

```text
core (stage 10): open, close            models (stage 10): ask for rows
   │ bounded, may wait                     │ bounded, never waits
   ▼                                       ▼
views thread            owns one reader, and the store's one subscription
   │  on a published change set:           │  on a request:
   │  each open view asks, compares        │  reads up to 512 rows by identifier
   ▼                                       ▼
a view's sink: diffs and rows, in one ordered stream          (stage 10: a model's delivery)

writer thread ──▶ counts table, in the message's own transaction ──▶ read by a count view
```

Everything is in `zganda-store`, as §6 and §15 of the architecture place it, but two things:
the reference the law is tested against and the loader's new option, which go in
`zganda-testkit`.

### 5.2 Opening, closing and asking

- **A handle, `Views`,** is taken from the open store. It may be copied and sent between
  threads. It holds the sending end of one bounded channel to the views thread, the means to
  wake that thread, and a register of the identifiers that are open.
- **Opening** names a view by an `Id<ViewDefinition>` the caller chose, gives its definition
  and gives a sink. Opening is typed by the kind of view, so a sink receives only what its
  kind of view sends (§5.3), and the `match` over `ViewDefinition` that decides which is
  without a wildcard arm.
- **What opening does before it returns, and what comes after.** Before it returns, opening
  enters the identifier in the register, or is refused with a typed error when the identifier
  is there already or the register is full; then it puts the request in the channel, waiting
  for room. After it returns, the views thread reads the view's first state and the sink
  receives it, whole, as the first thing; a view that cannot be read, or is too long, ends
  with a fault given to the sink (§5.3).
- **Closing** names the view. Closing takes the identifier out of the register, marks the
  view closed and wakes the thread. It puts nothing in the channel, so it waits for no room
  there: an owner can close one view after another while the channel is full and no consumer
  takes anything. The views thread looks at the mark before it offers anything to the view's
  sink, so from the moment closing returns at most the one item being offered at that moment
  still arrives. Whenever it is woken the thread drops the state of every marked view, what
  it had made for it and its sink. Closing does not wait for that. What the sink already
  took is its consumer's to discard.
- **The mark is the view's identity.** A view the thread holds under an identifier that is
  opened again is the closed one, its mark set, and is dropped before the new one is read.
  No close can reach a view opened later under the same identifier.
- **An identifier stays taken until it is closed,** also when its view has ended with a
  fault. It may be opened again after its close. A request for rows names only the
  identifier, so one sent for the earlier view and read after the later one opened is
  answered to the later view; a caller that opens an identifier again therefore does so only
  when no such request can be on its way. Stage 10's core takes identifiers from a counter
  and uses none twice.
- **Asking for rows** names the view and up to 512 identifiers (`READ_MOST`, stage 7), and
  never waits and takes no lock another thread may hold (§15): it puts the request in the
  channel when there is room, and wakes the thread by an atomic flag and by unparking it.
  When the channel is full the request comes back to the caller, as stage 6's `RequestSink`
  wants. Opening may wait for room in the channel, for as long as a consumer takes nothing
  (§5.4), and opening and closing lock the register; their caller is the core's thread,
  which may wait for the store (§15).
- **A sink is a port** with two methods. One is offered what the view sends and never
  waits: it takes the item, or gives it back because it has no room now. The other is told,
  once, that the view has ended with a fault (§5.3). The store knows nothing else about its
  consumer, and does not learn that a consumer is gone: a sink whose consumer is gone takes
  what it is offered and drops it, as stage 6's delivery does, and the view costs its upkeep
  until its owner closes it (D8).
- **Mistakes of a caller.** Closing a view that is not open, and asking for rows of one, do
  nothing: a request for rows can cross a close on its way.
- **The number of open views is bounded** by a named constant, counted in the register.

### 5.3 What a view sends

Plain data of the domain and the store: no closure, no handle, nothing only Qt could take
(§9, "expressible as a stream").

| View | Sends | Content |
| --- | --- | --- |
| The message list, lazy | `ListDiff<Message>`; and, when asked, rows as pairs of identifier and row | A row is asked for |
| The mailbox list, eager | `ListDiff<Mailbox>` with the row of every identifier the diff inserts, changes or resets to | With the diff |
| A record | `RecordDiff` with the entity when it is present | With the diff |
| A count | `AggregateDiff` | The number is the diff |

- **A row is the entity or a typed fault** naming its kind and identifier, so that one
  unreadable row fails alone (stage 7's D9).
- **A row that no longer exists is left out of an answer.** The `Removed` that covers it is
  on its way.
- **A view ends with a typed fault** when it cannot go on: the mailbox list of an account
  with more than 10,000 mailboxes, a list past the domain's largest row, a list that would
  take the open lists past the identifiers they may hold together (D7), or a database fault
  while it was being kept current. The thread then drops the view; its opener closes the
  identifier and may open it again. A failure is contained in the one view (§16).
- **A damaged row and a damaged key are different faults.** An entity that cannot be decoded
  is the fault of its one row, sent as that row's content, and the view goes on. A listing,
  a question about candidates or a comparison of two keys that fails means the view's order
  or membership cannot be trusted: the view ends.
- **The fault goes to whoever opened the view, not down the stream of diffs.** It is given to
  the sink's second method. Stage 10's sink passes it to the core as an event, as §16 has
  every fault reach the core, and the core closes the view in its model. The item model is
  sent nothing more and is not reshaped: `Arrival`, `EagerDiff` and `RecordArrival` have no
  fault and need none. A row's fault is different: it is the content of that row, and a
  model's row type is its user's to choose.
- **`Debug` is written by hand** for everything a view sends and shows counts, never
  content, as the models' ports do.
- These types mirror `Arrival`, `EagerDiff` and `RecordArrival` of `zganda-models`, which the
  store may not name (§6 of the architecture). Stage 10 converts one to the other, a function
  for each kind with no decision in it.

### 5.4 The views thread

- **One thread, `zganda-store-views`,** owned by the store, which stops it and waits for it
  when the store closes, before the writer closes. It owns one of the store's four readers
  and the store's one subscription. `Store::subscribe` leaves the crate's public interface:
  the views are the store's one subscriber, and they fan out inside it (stage 7, §5.5).
- **A second store on the directory is refused at opening,** with `StoreError::AlreadyOpen`,
  by an exclusive lock on a file of its own. The views are told of commits by their own
  store's writer: another store's commits would be missed, or leave a snapshot waiting for a
  publication that never comes.
- **It does three things, one at a time:** opens and closes views; takes what was published
  and brings every open view up to date; answers a request for rows. Because one thread does
  all three, a view's diffs and rows leave in the order they were made.
- **The invariant.** The snapshot a view is brought up to date in, and the changes taken from
  the slot for it, describe the same point: the snapshot sees commit `S`, and the changes
  taken are those of every commit after the last point the views were true at, up to `S`
  and no further, commits that changed no entity included. Otherwise a row could be placed
  against a neighbour whose change the view has not seen, or a change could be taken whose
  row the snapshot shows as it was before.
- **How it is kept (D6).** The thread begins its snapshot while it holds the slot's lock.
  The writer commits and then publishes, one commit at a time, so under the lock the
  snapshot sees the newest commit the slot has heard of, or exactly one more: a commit that
  has returned and whose publication is the writer's next step.
  - In the first case the thread takes what the slot holds.
  - In the second it tells the slot to keep apart whatever is published after that one
    commit, lets go of the lock, and waits for that one publication; then it takes what the
    slot holds up to it. What was kept apart is the slot's value for the next time, bounded
    as the slot's value is.

  One attempt always succeeds, so the views cannot stay behind while commits succeed, and
  the thread holds no changes but the ones it is applying: nothing accumulates outside the
  slot.
- **The slot tells its subscriber the newest commit it has heard of, and wakes it for every
  commit.** A commit that changed no entity, such as one that writes a cursor alone, takes a
  number and stores nothing (stage 7, §5.5). The slot already records its number; it now
  wakes the subscriber for it too, or the wait above would not end. `Published` is unchanged.
  The wait is for a commit that has already returned and is over within the writer's next
  few instructions, which is why the snapshot may stay open across it.
- **What the writer pays.** Its publication takes the slot's lock, as before. The views
  thread now holds that lock while one snapshot begins: a `BEGIN` and the read of one row.
  The snapshot ends outside the lock. §14 fixes a line for the median of that hold.
- **What the line does not bound.** Beginning a read is a call into SQLite on the reader's
  connection, which waits for a lock for up to the store's busy timeout, five seconds: while
  the log is recovered, or when a checkpoint restarts it. A slow file system delays it too.
  For that long the writer's next publication waits, after its commit, where before D6 no
  reader could delay the writer at all. The risk is accepted for the alignment it buys. §14
  records the slowest hold and the writer's own delay beside the median, file just opened
  and warm, with checkpoints running, so that a tail is seen.
- **The thread waits in one place,** parked. A publication, a request put in the channel and
  the store's stop each unpark it; a request also raises an atomic flag. No caller that
  wakes the thread takes a lock for it, so the GUI thread's request for rows waits for
  nothing (§15).
- **Each turn is bounded.** In one turn the thread does at most as many requests as its
  channel holds, then brings the views up to date once. Requests that keep coming cannot
  keep a publication waiting for ever, nor the reverse.
- **Nothing is begun while something is kept.** When a request or a bringing up to date
  leaves an item a sink had no room for, the thread does no further request and takes no
  publication until every kept item has been taken or its view closed. So no later item can
  pass a kept one, and what is kept for a view never grows past one change.
- **A request for rows is answered from a snapshot of its own.** Its rows may be newer than
  the last diff sent, never older, which is the rule of §5.4 of stage 6's SPEC: the `Changed`
  that follows marks the row stale and it is asked for again.
- **With no view open** the thread holds no snapshot, and takes and drops what the slot
  holds when a commit is published, reading nothing: a view opens from a query.
- **No snapshot is open while the thread waits for a consumer.** Inside the snapshot the
  thread reads and makes what each view will send, and offers it without waiting; what a
  sink has no room for is kept beside its view. The snapshot ends. Only then does the thread
  wait: it offers again, view by view, with a short sleep between rounds, never inside a
  channel (§15), until everything made has been taken. What is kept is bounded: for each
  view, the diffs of one change, or one reset.
- **While it waits for a consumer the thread does nothing else.** It takes no publication
  and no request. The writer goes on: its slot coalesces, and views that fell behind take
  one larger change set, or the store's `Reset`. Every sink of a process feeds one consumer,
  so waiting for one is waiting for all. Requests wait in the channel, which is bounded: an
  open waits for room, and a request for rows comes back to its caller. A consumer that
  lives takes in the end, and one that is gone takes at once (§5.2), so the wait ends.
- **A close ends a wait (D8).** Before every offer the thread looks at the view's mark
  (§5.2). A view marked closed is dropped with what was kept for it, so a view its owner no
  longer wants cannot hold the thread. A close needs no room in the channel, so the owner of
  several views whose consumers take nothing can close them all, whatever the channel holds.
- **Closing the store ends a wait.** Between two rounds the thread looks at its stop, so a
  consumer that stopped draining at shutdown, where the shell closes first (§15), cannot
  hold the store open.
- **Opening a list of a million rows holds the thread** for about 90 ms (measured, shell),
  and other views' rows wait that long; §14 measures that wait. A second reader thread for
  rows would have to keep the one ordered stream across two threads; it is not built, and
  the store's bound of four readers leaves room for it.

### 5.5 How each view is kept current

For every kind of entity a change set names, a view does one of three things: nothing, asks
about the changed rows, or runs its query again. Which, is a `match` over the view's
definition and the kind, without a wildcard arm, so a definition added to the domain stops
the build here (P15).

| View | A change to | What the view does |
| --- | --- | --- |
| The message list of a mailbox | Messages | Asks about the changed messages (§5.6); on overflow runs its query again and compares (§5.7) |
| | Any other kind | Nothing. A mailbox cannot be destroyed while a message is filed in it (stage 7), so its messages are in the change set |
| The mailbox list of an account | Mailboxes | Runs its query again and compares, always: the list is small by its nature |
| | Any other kind | Nothing |
| A record | Its own identifier | Reads the entity again |
| A count | Messages | Reads its count again (§5.8) and sends a diff when the number differs |

**The assumption this rests on,** stated so that the stage that breaks it knows: whether a
row belongs to a view, and where it sorts, depend on stored data of that row's own entity,
and a change to that data puts the row's identifier in the change set. Every view defined
today holds it. For the views to come:

- **A list of conversations (stage 34)** orders threads by their newest message. Read
  without a stored summary that is a scan and a sort of the mailbox's messages (1.8 s for the
  nearest case measured), so stage 34 keeps a summary row for each thread and mailbox,
  written by the writer, and announces the thread when the row changes. The assumption then
  holds again.
- **A search by date (stage 33)** fits: whether a changed message matches is a question
  about that message. A search by relevance fits no incremental scheme, since a score
  depends on every document; it is run again on request.
- **A view that depends on something wide,** such as a list across the mailboxes of one role
  when a role changes, takes the third arm: it runs its query again and compares.

### 5.6 A list, incrementally

A view holds the ordered identifiers of its rows and nothing else: eight bytes a row (§9).
For a change set that names messages, inside the aligned snapshot:

1. **The candidates** are the identifiers of the view's kind the change set created, updated
   or destroyed: at most 8,192, the store's bound on a published change set.
2. **One statement** gives the candidates that match the view now, in the view's order.
3. **One pass** over the held identifiers finds where each candidate was, if it was there.
4. **Each candidate is then one of four things.** It was in the view and is not now:
   removed. It was not and is now: inserted. It was and is: it stays, and is changed, since
   its entity changed. It was not and is not: nothing.
5. **The rows not in the change set keep their order among themselves,** by the assumption
   of §5.5. Each candidate that matches is placed among them, with SQLite comparing the
   keys, so that the order has one authority (P6): the statement that lists a view and the
   one that places a row use the same key columns and collation, and a test holds the two
   together.
6. **Which staying candidates moved.** The candidates' order among themselves counts as much
   as their place among the other rows: two candidates between the same two unchanged rows
   may have exchanged places. A staying candidate keeps its place when it lies between the
   same unchanged rows as before and is on the longest increasing subsequence of such
   candidates, read in their new order as old positions. It is `Changed`. Every other
   staying candidate is `Moved` and `Changed`.
7. **The new sequence is built in one pass** over the held identifiers, however many
   candidates there are: never one shift of the sequence for each candidate.
8. **The diffs are sent** so that applying them in order gives the new sequence, in runs: a
   block of rows that leave, enter, move or change together is one diff.

- **The order of a view is total:** its sort key and then the identifier, so two messages
  received in the same nanosecond have one order, the same in both directions' statements.
- **A row is never removed and inserted when it stays.** That is the difference from JMAP's
  `queryChanges`, which reinserts; here the old place is known, so a move is a move.
- **Overflow.** The view takes §5.7's path when the store published `Reset` or when the
  candidates pass a threshold, a named constant set from the PLAN's measurement of where
  placing candidates one by one stops being cheaper than running the query again. When the
  diffs of step 8 would pass the bound on diffs for one change, the view sends a reset
  (§5.7).
- **Asking about candidates and placing one cost work in proportion to the candidates,**
  whatever the filter passes: a keyword test that few messages pass must not make a
  placement walk the messages that fail it. The PLAN measures the work, not the plan alone.

### 5.7 Running the query again and comparing

Used by the mailbox list on every change, and by a long list on overflow.

- **The view runs its query** inside the aligned snapshot and has two sequences: the one it
  held and the new one. Each identifier appears at most once in each (§9).
- **The comparison** builds a map from identifier to old position; what is not in the new
  sequence is removed; what is not in the old is inserted; and the rows in both, read in the
  new order as old positions, are a list of numbers whose longest increasing subsequence
  stays in place, while the rest move. It is the method Vue's renderer uses to update a
  keyed list, and Heckel's algorithm, which IGListKit and DifferenceKit use, rests on the
  same uniqueness.
- **Its cost is bounded by the two lengths alone (D3):** the map and the removals and
  insertions are linear, the subsequence is `n log n`, and memory is linear. Turning the
  result into diffs counts them first, in one pass, and builds them only when they are
  within the bound on diffs for one change, so the reckoning of positions is bounded by that
  constant and not by the lengths. The identifiers copied into the diffs are another matter:
  one `Inserted`, or a reset, can carry the whole list.
- **Rows that move together are one diff.** Rows that are neighbours, in the same order,
  both before and after are sent as one `Moved` of that many rows, so a block that changes
  place is not sent row by row and does not become a reset for its length alone. The script
  is not the shortest possible, and need not be.
- **Which rows changed.** After a change set, the staying rows it names are `Changed`. After
  the store's `Reset` nobody knows which rows changed, so every staying row is `Changed`, as
  one run: a model marks its cached rows stale and asks again for those on show.
- **The eager mailbox list** sends, with its diffs, the row of every identifier inserted or
  changed, read in the same snapshot.
- **A reset only when nothing smaller is true** (§13 of the architecture). When what differs
  would be more diffs than a named bound, the view sends `Reset` with the new sequence: a
  model replays a bounded number of diffs in each turn of the event loop, so thousands of
  scattered insertions would reach the screen later than a reset would. The bound is set
  from stage 6's recorded replay of diffs and of a reset, not from the size of a queue.
- **A record after the store's `Reset`** reads again and sends what `apply_record` accepts:
  a reset when its presence changed, `Changed` when it is present, and nothing when it was
  absent and still is.
- **For a moment the view holds both sequences and the map:** some tens of megabytes at a
  million rows (an estimate; the PLAN measures the peak).

### 5.8 Counts

- **One table,** server-held, with a row for each mailbox and keyword that says how many of
  the mailbox's messages carry the keyword, and a row for each mailbox that says how many it
  holds. A mailbox or a pair with no row counts nothing.
- **Written by the statement group that writes or deletes a message,** from the mailboxes
  and keywords the message had and the ones it has. Writing a message already reads both
  sets, to decide whether the message changed (stage 7, §5.5). Deleting one does not: it
  gains the two reads. Nothing else writes the table.
- **Only the difference is written.** A message in `M` mailboxes with `K` keywords stands in
  `M × (K + 1)` counts. A write lowers the counts the message left and raises the ones it
  entered, so a change of content alone writes no count, and one keyword gained by a message
  in one mailbox writes one.
- **Reading.** A count with no keyword test is the mailbox's row. "Has" is the pair's row.
  "Lacks" is the mailbox's row less the pair's. A keyword the store has never seen is carried
  by nothing. So every count the domain can define is one or two rows.
- **A count view** reads again when a change set names any message, and sends
  `AggregateDiff::Reset` only when the number differs. A hundred open counts are a hundred
  searches of a small table for each commit that writes mail.
- **What it changes in stage 7's work:** a table, its line in the closed list of kinds, and
  statements in the message's group. The batch, the operations, the change set and what is
  published are as they were. Stage 7's crash test covers the new statements without anyone
  listing them, since every statement is a step; what it checks of a recovered file gains
  the comparison of every count with a real one.
- **The layout changes,** so a database of the old layout is refused (stage 7's D1) and the
  fixture is written again.

### 5.9 Bounds

Each a named constant in the store's `bounds`, with the sentence that gives its reason. The
PLAN sets the first values from its measurements.

| Bound | When it is passed |
| --- | --- |
| Open views | Opening is refused with a typed error |
| Identifiers the open lists hold together | 8,388,608 (D7): the list whose opening or growth would pass it ends with a typed fault; the others go on |
| The views thread's queue | An open waits; a request for rows comes back to its caller; a close does not use it |
| Requests done in one turn | The thread brings the views up to date before it does more |
| Identifiers in one request | 512, stage 7's `READ_MOST`: a longer request cannot be built |
| Candidates placed one by one | The view runs its query again and compares |
| Diffs sent for one change | The view sends a reset |
| Rows of an eager view | 10,000, the number `zganda-models` holds an eager list to: the view ends with a typed fault |
| Rows of a list | The domain's `ROW_MAX`: the view ends with a typed fault |

**Memory.** A count and a record hold nothing but their definition. A list holds eight bytes
for each of its rows, and its model holds as many again (stage 6). The disk does not bound
that: a million messages cost 1.2 GB on the disk and 8 MB in a list, so a large disk allows
lists of gigabytes, and the number of open views bounds nothing, a count and a list of a
million rows being one view each. So the lists have a bound of their own (D7): 64 MB of
identifiers in the store. That is a bound on the identifiers the lists hold, not on all the
memory the views use. A list that runs its query again is allowed what the others leave,
its own present length included, so a list that holds the whole allowance can be listed
again at the same length. Beside what is held:

- **A comparison** holds, for its moment, both sequences and a map between them. One runs at
  a time, on the one thread.
- **What a consumer has not taken** is, for each view, the diffs of one change or one reset
  (§5.4). A reset holds the view's identifiers once more, so at the worst the lists are held
  twice.

The PLAN measures the peak of both.

**What is open at once.** The bound on open views serves a count for each mailbox on show,
not for each mailbox of an account, which may have 10,000: each open count is a read for
every commit that writes mail (§5.8).

### 5.10 SQL and statements

- **Every new statement is a variant of the store's `Statement`,** constant text, prepared
  by the fast test that prepares them all (stage 7, §5.10).
- **A direction or a keyword test is chosen by a `match`** that returns one of several
  statements; nothing is formatted into SQL.
- **The statements a view runs for a change scan nothing:** the question about candidates,
  the placing of a row, the reads of a count and of a record join the test that holds every
  hot statement to a search, with and without statistics. Listing a view is a scan of its
  index by its nature, and is held to that index and to no sort.
- **`message_mailbox` serves the message list as it is.** A keyword test adds one search of
  `message_keyword` for each row listed (about 150 ms to open a million, measured, shell),
  and no index is added for it.

### 5.11 The fixture

- **`just fixture-db` gains an option that files every message in one mailbox,** since the
  loader spreads a million messages over six and the largest holds 499,295. The measurements
  of §14 use it.
- **The reference for the law** is in `zganda-testkit`, beside the oracle of stage 7: from
  every entity a reader sees, it computes in Rust what each definition's view holds, by the
  domain's meaning of the filter and the order. It shares no SQL with the views.

### 5.12 Documents

| Document | Change |
| --- | --- |
| `ARCHITECTURE.md` | §7 of this document |
| `docs/Storage_Access.md` | A view reads a snapshot aligned with what it has taken; the counts table and who writes it; the views thread; listing statements scan their index and nothing else |
| `docs/Async_And_Concurrency.md` | The views thread in the shape: what it owns, what it may wait for, what each of its channels does when full |
| `docs/TESTING.md` | The law's test and its reference, the comparison's property, the counts' property, the schedule test, the benchmarks and their budgets; the verification log |
| `docs/DEPENDENCIES.md` | `similar`, `imara-diff` and the dataflow engines under the table as rivals, each with why not |
| `docs/THREAT-MODEL.md` | Nothing to mark: no row names stage 8. The rows for every stage are reviewed (§10) |
| `docs/ANALYZER-CONFIG.md` | The verification log of the planted violations |
| `benchmarks/` | The records of §14 |

## 6. Survey, and what is adopted or written

Figures were read on 2026-12-19 from crates.io and the projects' repositories;
`libraries.md` gives each source.

### Adopted here

Nothing. No dependency is proposed.

### Decided in stage 1, first used here

Nothing new. `shuttle`, `proptest`, `criterion` and `gungraun` are already used by the store
and its benchmarks.

### Written here, and why no existing library serves

| What | Why |
| --- | --- |
| Keeping a list current from change sets (D2) | No crate maintains a sorted, filtered list of identifiers with positions. `dbsp` 0.398.0 (139 thousand downloads, 2 dependent crates, 67 required dependencies with an async runtime and a storage layer) and `differential-dataflow` 0.26.1 (628 thousand downloads, 13 dependent crates) emit weighted set changes, and are engines for servers. `sqlite-watcher` is AGPL. The general-purpose libraries of other languages re-run (§4) |
| The comparison of two sequences (D3) | `similar` 3.3.0 (Apache-2.0, 292 million downloads, 1,600 dependent crates, 1,359 stars, no `unsafe`; 2.7.0 is in the lock for the snapshot tests) and `imara-diff` 0.2.0 (Apache-2.0, 38.3 million downloads, 91 dependent crates, 232 stars, 10 lines of `unsafe`) find the shortest script between sequences whose elements may repeat. Measured on a million identifiers: when a list of 500,000 doubled, `similar` took 5.7 to 6.6 s and `imara-diff`'s Histogram did not finish in four minutes; neither reports a move. With unique identifiers the problem is a lookup and a longest increasing subsequence: 45 to 217 ms on every case measured, moves as moves |
| The views thread and its channel | A thread, a bounded channel and a loop, on `std`, as the writer is |
| The counts | They are this design's own (D4) |
| An ordered collection with positions | Not written and not adopted: a `Vec` of identifiers. One insertion shifts 64 µs at a million rows and one pass that rebuilds it takes 1 ms (measured by the survey). `indexset` orders by its elements' own `Ord`, which cannot ask a database; `btree-vec` is GPL-3.0-or-later, outside `deny.toml`'s list, with 215 downloads in ninety days |

### Platforms not yet in the gate

Nothing is added that a platform could differ on: no dependency, no file, no system call.

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed for the developer's approval with this SPEC (D5, rule 4), and made in place by the
PLAN.

| Where | Change |
| --- | --- |
| §9, the closing paragraph | "How a view is kept current … is the store design's decision" becomes the decision: a long list asks the database about the changed rows only and places them among the identifiers it holds; when too much changed, or a change is one that no question about single rows answers, it runs its query again and compares the two sequences; a view small by its nature runs its query again on every change to its kind; a reset is sent only when what differs is larger than a reset |
| §9, new point | For each kind of entity, a view's definition says what a change to it means for the view: nothing, a question about the changed rows, or the query run again. The set is closed. A view asks about changed rows only where a row's place and membership depend on stored data of its own entity |
| §9, "Memory does not grow with the mailbox" | Gains: while a view compares two sequences it holds both, and a map between them, for that moment |
| §9, "There are three kinds" | Gains: a count is read from counts the writer keeps, and is never a scan |
| §8, "The database holds what listing, sorting, threading and searching need" | Gains: and what counting needs. In the transaction that writes a message the writer keeps how many messages each mailbox holds and how many of them carry each keyword |
| §17, "The law of views" | "compared with the query re-run" becomes: compared with a reference computed from the entities, which shares no SQL with the views; the counts compared with a real count. The law is stated as its three parts: structure (membership, positions, order), content (every row whose content changed is named) and delivery (a row is never older than the diffs sent before it) |

In the umbrella: nothing. §6.8 is met as written.

Stage 7's SPEC named, among its anti-goals, stage 8 having to reshape the writer, the batch
or the published value. The batch and the published value are untouched. Two things of stage
7's do change, and are said here so that neither is a surprise:

- **The writer gains the statements that keep the counts,** in the group that writes a
  message's mailboxes and keywords, and deleting a message gains two reads (§5.8). Its
  thread, its queue, its transaction and its change set are as stage 7 left them.
- **The publication slot changes for its one subscriber (§5.4):** it tells the newest
  commit number it has heard of; it wakes the subscriber for a commit that changed nothing;
  it can keep apart what is published after a commit the subscriber names; and its lock is
  held while the subscriber begins one snapshot (D6). What it publishes is as it was.

**If a trial build of §18 contradicts this design** (the counts slow the load beyond §14's
line, a snapshot cannot be aligned with the subscription under some schedule, beginning a
snapshot holds the slot's lock past §14's line, placing a row by SQLite's comparison is not
a search), the finding goes to the developer before anything
is built on it.

## 8. Standards

No standard is implemented here: the store reads no wire format and writes none.

| Standard | How it bears |
| --- | --- |
| Unicode Technical Standard #10, at the version `icu_collator` implements | The mailbox list is in the order of stage 7's root collation, by the index stage 7 built. Nothing is added |
| RFC 8620 §5.6, `queryChanges` | Not implemented: it is a server's method, and the engine's concern at stage 20. It is the precedent for D2, cited from `references/ref-standards/rfc/jmap/rfc8620.txt`: removed identifiers, added ones with their index, and `cannotCalculateChanges` when the server gives up |

## 9. Interface

None. The stage adds no window, page, control or string, and stops at Qt (§6.8 of the
umbrella). It gives no accessibility or language evidence, having nothing to show. Its one
choice that bears on what stage 10 will show is D2's: a row that stays is never removed and
inserted, so a delegate, a selection and what assistive technology is reading survive a
change.

## 10. Threats

The six questions of `docs/THREAT-MODEL.md` §10:

- **Connect, Secret, Show, File.** Nothing new. A view reaches no network, holds no
  credential, shows nothing and creates no file.
- **Parse.** No new decoder. A view's definition is a value of the domain built by our own
  code; SQL stays constant and bound (ST-05, held by the compiler since stage 7).
- **Log.** The store logs nothing. What a view sends prints counts and identifiers in
  `Debug`, never a row's content (LG-01, LG-02).

What a hostile server can do to a view is make it long or busy: §5.9 gives each bound and
what happens past it, with a bound on the identifiers the open lists hold together. No new
row is proposed.

Fixtures, snapshots and benchmark records hold synthetic mail only (rule 10, LG-09).

## 11. Rule conflicts foreseen, for the developer

None is certain. In each the agent stops and reports (rule 2):

| Where | What may happen | What would be asked |
| --- | --- | --- |
| The comparison and the placing of rows | The indexing, arithmetic and conversion lints shape code that works in positions; the store's row code met the same lints by reshaping | Nothing, unless a build shows one cannot be met |
| The schedule test | `shuttle` may not model the thread's parking as `std` does it | Reshaping the wait first (§18); then the finding |

## 12. Register

None. The stage touches neither Qt, KDE, CXX-Qt nor the shim, and no pin of theirs moves.

## 13. Platforms

Nothing differs by platform. The stage adds no file, no system call and no dependency; its
threads and channels are `std`'s. The measurements of §14 name the machine and the file
system each was taken on.

## 14. Evidence that closes the stage

| Closes when (§6.8 of the umbrella) | Shown by |
| --- | --- |
| The law of views holds under property tests of random change sequences | The law's test below, at 256 cases in the fast group and 10,000 in the slow |
| A million-row view opens, and absorbs one change, within recorded budgets | The measurements below, committed under `benchmarks/` |

**The law's test.** A script of generated batches, from stage 7's generator, is committed
through the ordinary writer to a temporary database on which views of every definition are
open: lists in both directions with and without each kind of keyword test, the mailbox list,
records and counts, some opened before the script, some in the middle of it, some closed and
opened again. Each view's sink plays a consumer, and three laws are checked when the views
have caught up, against the reference of §5.11, computed from the entities a reader sees:

| Law | What must hold | How the sink shows it |
| --- | --- | --- |
| Structure | Applying the diffs in order gives the reference's identifiers, presence or number | It applies what arrives with the domain's `apply`, `apply_record` and `apply_aggregate`, which refuse a diff that does not fit |
| Content | Every row whose content changed is named, a moved row too | It keeps the rows it was sent, as a model does: a `Changed` or a reset marks them stale, a `Removed` drops them. The domain's `apply` does not look at content, so without this a view that sent no `Changed` at all would pass |
| Delivery | No row held as current is stale once the view has caught up | It asks for the rows it holds as stale; then every row it holds equals the reference's entity, for a lazy list, an eager list and a record alike |

The script is run three ways: every commit taken alone; commits left to coalesce, so that a
view meets large change sets; and the store's `Reset` forced, so that §5.7's path is the one
taken. Coalescing is forced by a pause of the views thread that only a test build has, and
not by a consumer that refuses: the two are separate behaviours, and a consumer that refuses
for a whole script would stop the script's own opens and closes at the thread's queue. In
all three ways a sink refuses some offers, as generated, and takes them later.

**The row of §17 this stage owns,** shown to fail on the branch's last commit (rule 5):

| Row | Planted violation |
| --- | --- |
| The law of views | An insertion placed one row late; then a row that left a keyword test and is not removed; then a moved row sent as `Changed` alone; then a moved row sent as `Moved` without its `Changed`; then a record's content sent no `Changed`: the law's test fails on each |

**Other gates, each with its plant:**

| Gate | Planted violation |
| --- | --- |
| The counts are real | The count of a keyword not lowered when a message loses the keyword: the property below fails |
| A view reads an aligned snapshot | The snapshot begun before the slot's lock is taken; then what is published after the awaited commit not kept apart: the schedule test fails on each. Then the subscriber not woken for a commit that changed nothing: the cursor-alone test never finishes, which the schedule test reports |
| A waker is never lost | The flag read after the thread parks, and not before: the schedule test reports a thread that waits for ever |
| A close ends a wait | The view's mark not looked at before an offer: the test of a close on a sink with no room never finishes, and its time limit fails it. Then a close that waits for room in the channel: the test of two views closed one after the other, the channel full, never finishes |
| Nothing passes a kept item | A request done while an item is kept: the schedule test sees a row answered before the reset kept for its view |
| The comparison gives the new sequence | A moved row left where it was |
| Candidates' own order | Two candidates that exchange places between the same unchanged rows, both sent as unmoved |
| A definition decides how it is kept current | A variant added to `ListDefinition`: the store does not compile |
| The statements for a change scan nothing | The question about candidates with its index removed |

**Properties,** at 256 cases in the fast group and 10,000 in the slow:

- the law, as above;
- for two generated sequences of unique identifiers, applying the comparison's diffs to the
  first gives the second, a row in both is never removed, and the number of diffs is within
  the bound or the result is one reset (the sequences come from stage 6's generator of lists
  and fitting diffs);
- for a generated held list and a generated change, with changes that share a received time,
  placing the candidates gives the listing, and its diffs applied to the held list give it:
  the incremental way and the run-again way agree;
- after every batch of a script, every row of the counts table equals a count made from
  `message_mailbox` and `message_keyword`, no row is negative, and every open count view
  holds the reference's number; the same holds of every file the crash test recovers;
- a row answered is the entity as some commit no older than the last diff left it; a row
  that no longer exists is not answered;
- with rows of one message asked without pause while commits change it and at last destroy
  it: no answer is older than an earlier answer or than a diff the sink has taken, and none
  carries the row after its `Removed`;
- an updated row that keeps its place is sent as `Changed` and nothing else;
- closing a view while change sets arrive leaves every other view correct, and after the
  close returns the closed view's sink receives at most the one item then being offered;
- a commit that writes a cursor alone, between two that write mail, leaves every view
  correct and no view waiting;
- a view that ends with a fault tells its sink once, and sends nothing after;
- under `shuttle`, with the writer committing while views open, close and are asked for
  rows: every schedule ends with each view equal to the reference, every read made for a
  view is in a snapshot whose commit is exactly the one taken up to, and nothing deadlocks.

**Fixed schedules,** beside the random ones, since random schedules are evidence of progress
and not a proof of it:

- commits that follow each other without a pause while a view is open: the view is brought
  up to date in one attempt for each snapshot begun, counted;
- a request put in the channel just before the thread parks, and just after: neither is
  left unread;
- a view whose sink never has room is closed, the store staying open: the thread goes on,
  and the other views are brought up to date;
- two views whose sinks never have room, the channel full of requests for rows: one owner
  closes the first and then the second, and both calls return;
- a sink that refuses a view's first state while requests for its rows wait: no row is
  answered before that state is taken;
- five requests and five commits made by two threads while the thread waits: all five
  requests are read and the last commit is taken, however few times the thread woke;
- the store is closed while the thread's queue is full and a sink has no room: it returns;
- requests that keep coming while commits are published: both are served;
- a record that is absent before and after the store's `Reset` sends nothing.

**Measurements,** each with the machine, the file system, the SQLite version and the build
profile, on a database of a million messages in one mailbox unless said. A time is taken
from the call that commits to the arrival of the last diff the change owes; the time to the
commit's return is recorded beside it. The writer publishes before it answers its caller, so
a view's work can be over before the commit returns, and a time taken from the return would
leave it out. For an opening the time is from the call to the arrival of the whole state.

| What | How | Where |
| --- | --- | --- |
| Opening the message list: plain in each direction; with a keyword test that passes about a third of the rows; with one that passes about one in a thousand; `Has` and `Lacks` of each | A benchmark over the fixture, the file just opened and again warm | The host, on mains power; and the Linux amd64 desktop |
| Absorbing one change: a keyword flipped on one message (a row changed; with the test, a row entering and one leaving), one message arriving, one destroyed; each with the plain list and with the sparse test | A benchmark | The same two machines |
| The same change with four lists of the mailbox open at once | The same | The same two machines |
| Overflow: a batch of 4,096 new messages; a view that fell behind by a hundred thousand; a block of 1,000 neighbours that changes place | The same; and each once in a process of its own for its peak resident size, beside a process that only opens the list | The same two machines |
| A batch of 4,096 messages arriving in another mailbox, on the fixture as generated, with the largest mailbox's list open. The view owes nothing, so the time is to the moment the views have caught up with the commit | The same | The same two machines |
| A request for 64 rows put while another list of a million opens: the time to its answer | The same | The same two machines |
| A count: opening one; absorbing a change with a hundred counts open, to the last count's arrival | The same | The same two machines |
| A record of a message and of a mailbox: opening, and one change | The same | The same two machines |
| The mailbox list of 10,000 mailboxes: opening, and one renamed | The same | The same two machines |
| Beginning one snapshot, which is how long the slot's lock is held for it (D6): the file just opened and warm; the median and the slowest; and again while the writer commits and checkpoints | The same | The same two machines |
| A commit's time while the views thread begins snapshots without pause, beside the same commits with no view open: the median and the slowest | The same | The same two machines |
| The load of a million messages with the counts kept, beside the same commit without them | The loader, three runs each, one session; the medians compared | The host |
| Opening a list, and absorbing one change, on a database of 10,000 messages; applying a batch of 1,000 messages, one that destroys 1,000, one that flips a keyword on 1,000, and one message in eight mailboxes with eight keywords, beside stage 7's counts for the same | Instruction counts by `gungraun` | `zganda-linux` |

**Budgets.** The instruction counts of the `gungraun` benchmarks are set as limits about ten
per cent above the first measurement, as stage 7's were. The wall times are recorded, not
enforced; each record gives the median and the slowest sample. Five lines are fixed in
advance, each judged by the median on the host; past any of them the stage stops and the
finding goes to the developer before anything is tuned:

- opening the plain list of a million rows takes more than 250 ms on the host;
- absorbing one changed message takes a view of a million rows more than 16 ms, from the
  call that commits to the diff's arrival;
- absorbing a change takes a hundred open counts more than 16 ms together, from the call
  that commits to the last count's arrival;
- keeping the counts slows the load of a million messages by more than a tenth;
- beginning one snapshot takes more than 1 ms (D6). The slowest hold and the writer's delay
  are recorded beside it and reported to the developer, not enforced (§5.4).

Rule 7's stall detector has nothing to watch here: the stage adds no read to the GUI thread.
The detector meets the views when stage 10 joins them to the models.

**Also shown:** `just ci` on the host; the slow group; `just fuzz all 60` on Linux, though
the stage adds no target; `just live`; `just snapshots`; `just mutation main`, with each
missed mutant read. Rule 16 asks nothing: there is no interface.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Every property at 10,000 cases | The same at 256 |
| The schedule test at its full number of schedules | The same at a small number |
| The measurements at a million rows | Nothing: they are measurements taken at the stage's end. The same benchmarks build, and run once over a database of 10,000 messages, in the fast group |

## 16. Test servers

None. The stage reaches no server; its data is synthetic.

## 17. What the stage needs from the developer

- Approval of this SPEC, with the changes to the architecture of §7.
- No dependency is proposed.
- One run of the measurements of §14 on the Linux amd64 desktop, by the session there.
- A decision under §11 or §7's last paragraph, only if one comes true, and under §14's five
  lines, only if one is crossed.

## 18. Left to the PLAN

- The order of tasks. The trial builds come first, since each can change this design: the
  counts kept in the message's statement group, with the load measured beside the commit
  before it; a snapshot aligned with the subscription, with the thread's waking, its waits
  for a consumer and a close that ends one, under `shuttle` and under fixed schedules; a row
  placed among the held identifiers by SQLite's comparison, either by a search over them or
  by asking for the row's next neighbour in the view, whichever the measurement favours,
  with the threshold it gives; the comparison with its diffs sent in runs, timed at a
  million with the diffs built.
- Whether the thread and its reader start with the store or with the first view.
- The shape of the typed calls that open each kind of view, and of the sink's port.
- How a test learns that the views have caught up with a commit, and how it pauses the
  views thread, in ways no released build holds.
- The counts table's columns, how the mailbox's own row is told from a pair's, and whether a
  row that reaches nothing is deleted.
- The first value of every bound of §5.9, each with the sentence that gives its reason.
- The names of modules, types, tables and statements.
- How the eager bound of 10,000 is held to the number `zganda-models` uses, the two crates
  not naming each other.
