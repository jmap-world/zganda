# Stage 8: Live views

**Status:** proposed on 2026-12-19, awaiting the developer's approval. Names of modules, types,
tables and files are provisional; the PLAN may rename them, but not change what they hold.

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
  selected, survive every change the view can describe.
- A count is read, never scanned: one count for each mailbox is open all the time.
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
- a count can differ from a real count of the rows, at any commit;
- the writer ever waits for a view, or a view's work happens on the writer's thread;
- the GUI thread, or any caller that must not wait, can be made to wait by a view;
- a reader holds a transaction open between two pieces of work;
- a queue, a request, a list of changed rows or the number of open views has no bound;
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
| D3 | The comparison of two sequences is written in the store, and no diff crate is adopted. `similar` and `imara-diff` were rejected (§6) | An identifier appears once in a view, which makes the comparison a lookup and a longest increasing run, bounded by the lengths alone. Both crates solve the general problem: neither reports a move, and each took seconds or did not finish on one shape of change |
| D4 | The writer keeps the counts: how many messages each mailbox holds and how many of them carry each keyword, written in the transaction that writes a message. Holding a set of identifiers for each count, and re-counting on a timer, were rejected (§4) | SQLite counts by scanning: about 120 ms for a mailbox of a million with a keyword test. A kept count is free to open, holds nothing in memory and cannot lag |
| D5 | The design of §5 and the changes to the architecture of §7 | Rule 4 |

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
  threads; what it holds is the sending end of one bounded channel to the views thread.
- **Opening** names a view by an `Id<ViewDefinition>` the caller chose, gives its definition
  and gives a sink. Opening is typed by the kind of view, so a sink receives only what its
  kind of view sends (§5.3), and the `match` over `ViewDefinition` that decides which is
  without a wildcard arm. Opening returns at once; the first thing the sink receives is the
  view's whole state.
- **Closing** names the view. The thread drops the view's state and its sink. What the sink
  already took is its consumer's to discard.
- **Asking for rows** names the view and up to 512 identifiers (`READ_MOST`, stage 7), and
  never waits: when the channel is full the request comes back to the caller, as stage 6's
  `RequestSink` wants. Opening and closing may wait for room; their caller is the core's
  thread, which may wait for the store (§15).
- **A sink is a port** with two methods. One takes what the view sends without waiting, and
  gives it back with one of two answers: no room now, or the consumer is gone. The other is
  told, once, that the view has ended with a fault (§5.3). The store knows nothing else
  about its consumer.
- **Mistakes of a caller.** Opening an identifier that is open is refused with a typed error.
  Closing a view that is not open, and asking for rows of one, do nothing: a request can
  cross a close on its way.
- **The number of open views is bounded** by a named constant; opening one more is refused
  with a typed error.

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
  with more than 10,000 mailboxes, a list past the domain's largest row, or a database fault
  while it was being kept current. The view is then closed; its opener may open it again.
  A failure is contained in the one view (§16).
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
- **It does three things, one at a time:** opens and closes views; takes a published change
  set and brings every open view up to date; answers a request for rows. Because one thread
  does all three, a view's diffs and rows leave in the order they were made.
- **A view reads only a snapshot that matches what it has taken.** The thread takes a
  published range, begins a snapshot and reads its commit number. When the snapshot is newer
  than the range, the thread waits until the slot has heard of the snapshot's commit, takes
  what the slot then holds, combines it with `ChangeSet::then`, and works inside that one
  snapshot. Otherwise a row could be placed against a neighbour whose key has already changed
  and whose change the view has not seen.
- **The slot tells its subscriber the newest commit it has heard of.** A commit that changed
  no entity, such as one that writes a cursor alone, takes a number and publishes nothing
  (stage 7, §5.5), so a range that reaches the snapshot's number may never come. The slot
  already records the number of every commit, empty or not, as soon as the commit returns;
  the views thread, which is inside the store, waits on that number. `Published` is
  unchanged. The wait is for a commit that has already returned and is over within the
  writer's next few instructions, which is why the snapshot may stay open across it.
- **A request for rows is answered from a snapshot of its own.** Its rows may be newer than
  the last diff sent, never older, which is the rule of §5.4 of stage 6's SPEC: the `Changed`
  that follows marks the row stale and it is asked for again.
- **With no view open** the thread holds no snapshot, does nothing when a commit is
  published, and discards what the subscription holds when the next view opens: a view opens
  from a query.
- **When a sink has no room** the thread waits and tries again, never inside the channel
  (§15). Every sink of a process feeds one consumer, so waiting for one is waiting for all.
  The writer never waits: its slot coalesces, and a view that fell behind takes one larger
  change set, or the store's `Reset`.
- **When a sink's consumer is gone** the thread closes that view and goes on with the
  others.
- **Closing the store ends a wait.** Between two tries the thread looks at its stop, so a
  consumer that stopped draining at shutdown, where the shell closes first (§15), cannot
  hold the store open.
- **Opening a list of a million rows holds the thread** for about 90 ms (measured, shell),
  and other views' rows wait that long. A second reader thread for rows would have to keep
  the one ordered stream across two threads; it is not built, and the store's bound of four
  readers leaves room for it.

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
   together. A staying candidate whose place among them is unchanged is `Changed`; one whose
   place differs is `Moved` and `Changed`.
6. **The diffs are sent** so that applying them in order gives the new sequence, in runs: a
   block of rows that leave, enter or change together is one diff.

- **The order of a view is total:** its sort key and then the identifier, so two messages
  received in the same nanosecond have one order, the same in both directions' statements.
- **A row is never removed and inserted when it stays.** That is the difference from JMAP's
  `queryChanges`, which reinserts; here the old place is known, so a move is a move.
- **Overflow.** The view takes §5.7's path when the store published `Reset`, when the
  candidates pass a threshold, or when the diffs of step 6 would pass the bound on diffs for
  one change. The threshold is a named constant set from the PLAN's measurement of where
  placing candidates one by one stops being cheaper than running the query again.

### 5.7 Running the query again and comparing

Used by the mailbox list on every change, and by a long list on overflow.

- **The view runs its query** inside the aligned snapshot and has two sequences: the one it
  held and the new one. Each identifier appears at most once in each (§9).
- **The comparison** builds a map from identifier to old position; what is not in the new
  sequence is removed; what is not in the old is inserted; and the rows in both, read in the
  new order as old positions, are a list of numbers whose longest increasing run stays in
  place, while the rest move. Its time and memory are bounded by the two lengths alone (D3).
  It is the method Vue's renderer uses to update a keyed list, and Heckel's algorithm, which
  IGListKit and DifferenceKit use, rests on the same uniqueness.
- **Which rows changed.** After a change set, the staying rows it names are `Changed`. After
  the store's `Reset` nobody knows which rows changed, so every staying row is `Changed`, as
  one run: a model marks its cached rows stale and asks again for those on show.
- **The eager mailbox list** sends, with its diffs, the row of every identifier inserted or
  changed, read in the same snapshot.
- **A reset only when nothing smaller is true** (§13 of the architecture). When what differs
  would be more diffs than a named bound, the view sends `Reset` with the new sequence: a
  model replays a bounded number of diffs in each turn of the event loop, so thousands of
  scattered insertions would reach the screen later than a reset would. The bound is set
  from stage 6's measured replay.
- **For a moment the view holds both sequences and the map:** some tens of megabytes at a
  million rows (an estimate; the PLAN measures it).

### 5.8 Counts

- **One table,** server-held, with a row for each mailbox and keyword that says how many of
  the mailbox's messages carry the keyword, and a row for each mailbox that says how many it
  holds. A mailbox or a pair with no row counts nothing.
- **Written by the statement group that writes or deletes a message,** from the mailboxes
  and keywords the message had and the ones it has. Writing a message already reads both
  sets, to decide whether the message changed (stage 7, §5.5). Deleting one does not: it
  gains the two reads. Nothing else writes the table.
- **Reading.** A count with no keyword test is the mailbox's row. "Has" is the pair's row.
  "Lacks" is the mailbox's row less the pair's. A keyword the store has never seen is carried
  by nothing. So every count the domain can define is one or two rows.
- **A count view** reads again when a change set names any message, and sends
  `AggregateDiff::Reset` only when the number differs. A hundred open counts are a hundred
  searches of a small table for each commit that writes mail.
- **What it changes in stage 7's work:** a table, its line in the closed list of kinds, and
  statements in the message's group. The batch, the operations, the change set and what is
  published are as they were. Stage 7's crash test covers the new statements without anyone
  listing them, since every statement is a step.
- **The layout changes,** so a database of the old layout is refused (stage 7's D1) and the
  fixture is written again.

### 5.9 Bounds

Each a named constant in the store's `bounds`, with the sentence that gives its reason. The
PLAN sets the first values from its measurements.

| Bound | When it is passed |
| --- | --- |
| Open views | Opening is refused with a typed error |
| The views thread's queue | An open or a close waits; a request for rows comes back to its caller |
| Identifiers in one request | 512, stage 7's `READ_MOST`: a longer request cannot be built |
| Candidates placed one by one | The view runs its query again and compares |
| Diffs sent for one change | The view sends a reset |
| Rows of an eager view | 10,000, the number `zganda-models` holds an eager list to: the view ends with a typed fault |
| Rows of a list | The domain's `ROW_MAX`: the view ends with a typed fault |

A view's memory is eight bytes for each of its rows. A server can make a mailbox long, but
each message it sends costs the database over a thousand octets on the disk (the fixture:
1.2 GB for a million), so the disk is the bound a hostile server meets first, and no bound
on a list's length below the domain's is added.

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
| The comparison of two sequences (D3) | `similar` 3.3.0 (Apache-2.0, 292 million downloads, 1,600 dependent crates, 1,359 stars, no `unsafe`; 2.7.0 is in the lock for the snapshot tests) and `imara-diff` 0.2.0 (Apache-2.0, 38.3 million downloads, 91 dependent crates, 232 stars, 10 lines of `unsafe`) find the shortest script between sequences whose elements may repeat. Measured on a million identifiers: when a list of 500,000 doubled, `similar` took 5.7 to 6.6 s and `imara-diff`'s Histogram did not finish in four minutes; neither reports a move. With unique identifiers the problem is a lookup and a longest increasing run: 45 to 217 ms on every case measured, moves as moves |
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
| §17, "The law of views" | "compared with the query re-run" becomes: compared with a reference computed from the entities, which shares no SQL with the views; the counts compared with a real count |

In the umbrella: nothing. §6.8 is met as written.

Stage 7's SPEC named, among its anti-goals, stage 8 having to reshape the writer, the batch
or the published value. The batch and the published value are untouched. Two things of stage
7's do change, and are said here so that neither is a surprise:

- **The writer gains the statements that keep the counts,** in the group that writes a
  message's mailboxes and keywords, and deleting a message gains two reads (§5.8). Its
  thread, its queue, its transaction and its change set are as stage 7 left them.
- **The publication slot gains a read:** the newest commit number it has heard of, for its
  one subscriber (§5.4). What it publishes, and when, are as they were.

**If a trial build of §18 contradicts this design** (the counts slow the load beyond §14's
line, a snapshot cannot be aligned with the subscription under some schedule, placing a row
by SQLite's comparison is not a search), the finding goes to the developer before anything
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
what happens past it, and the disk is met before a view's memory is. No new row is proposed.

Fixtures, snapshots and benchmark records hold synthetic mail only (rule 10, LG-09).

## 11. Rule conflicts foreseen, for the developer

None is certain. In each the agent stops and reports (rule 2):

| Where | What may happen | What would be asked |
| --- | --- | --- |
| The comparison and the placing of rows | The indexing, arithmetic and conversion lints shape code that works in positions; the store's row code met the same lints by reshaping | Nothing, unless a build shows one cannot be met |
| The schedule test | `shuttle` may not model a wait on two things at once, the queue and the subscription | Reshaping the wait first (§18); then the finding |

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
opened again. Each view's sink keeps a copy of the view's state and applies what arrives
with the domain's `apply`, `apply_record` and `apply_aggregate`, which refuse a diff that
does not fit. When the views have caught up, each copy must equal the reference of §5.11,
computed from the entities a reader sees. The script is run three ways: every commit taken
alone; commits left to coalesce, so that a view meets large change sets; and the store's
`Reset` forced, so that §5.7's path is the one taken.

**The row of §17 this stage owns,** shown to fail on the branch's last commit (rule 5):

| Row | Planted violation |
| --- | --- |
| The law of views | An insertion placed one row late; then a row that left a keyword test and is not removed; then a moved row sent as `Changed` alone: the law's test fails on each |

**Other gates, each with its plant:**

| Gate | Planted violation |
| --- | --- |
| The counts are real | The count of a keyword not lowered when a message loses the keyword: the property below fails |
| A view reads an aligned snapshot | The alignment left out: the schedule test fails. Then the wait made for a published range and not for the slot's number: the cursor-alone property never finishes, and its time limit fails it |
| The comparison gives the new sequence | A moved row left where it was |
| A definition decides how it is kept current | A variant added to `ListDefinition`: the store does not compile |
| The statements for a change scan nothing | The question about candidates with its index removed |

**Properties,** at 256 cases in the fast group and 10,000 in the slow:

- the law, as above;
- for two generated sequences of unique identifiers, applying the comparison's diffs to the
  first gives the second, a row in both is never removed, and the number of diffs is within
  the bound or the result is one reset (the sequences come from stage 6's generator of lists
  and fitting diffs);
- after every batch of a script, every row of the counts table equals a count made from
  `message_mailbox` and `message_keyword`, no row is negative, and every open count view
  holds the reference's number;
- a row answered is the entity as some commit no older than the last diff left it; a row
  that no longer exists is not answered;
- an updated row that keeps its place is sent as `Changed` and nothing else;
- closing a view while change sets arrive leaves every other view correct, and after the
  close the closed view's sink receives nothing;
- a commit that writes a cursor alone, between two that write mail, leaves every view
  correct and no view waiting;
- a sink whose consumer is gone closes its own view and no other; closing the store while a
  sink has no room returns;
- a view that ends with a fault tells its sink once, and sends nothing after;
- under `shuttle`, with the writer committing while views open, close and are asked for
  rows: every schedule ends with each view equal to the reference, the writer never waits
  for a view, and nothing deadlocks.

**Measurements,** each with the machine, the file system, the SQLite version and the build
profile, on a database of a million messages in one mailbox:

| What | How | Where |
| --- | --- | --- |
| Opening the message list: plain in each direction, and with a keyword test that passes about a third of the rows | A benchmark over the fixture, the file just opened and again warm | The host, on mains power; and the Linux amd64 desktop |
| Absorbing one change: a keyword flipped on one message (a row changed; with the test, a row entering and one leaving), one message arriving, one destroyed | A benchmark from the commit's return to the diff's arrival | The same two machines |
| Overflow: a batch of 4,096 new messages; a view that fell behind by a hundred thousand | The same | The same two machines |
| A count: opening one; absorbing a change with a hundred counts open | The same | The same two machines |
| The mailbox list of 10,000 mailboxes: opening, and one renamed | The same | The same two machines |
| The load of a million messages with the counts kept, beside the same commit without them | The loader, three runs each, one session | The host |
| Opening a list, and absorbing one change, on a database of 10,000 messages; applying a batch of 1,000 messages and one that destroys 1,000, beside stage 7's counts for the same | Instruction counts by `gungraun` | `zganda-linux` |

**Budgets.** The instruction counts of the `gungraun` benchmarks are set as limits about ten
per cent above the first measurement, as stage 7's were. The wall times are recorded, not
enforced. Four lines are fixed in advance; past any of them the stage stops and the finding
goes to the developer before anything is tuned:

- opening the plain list of a million rows takes more than 250 ms on the host;
- absorbing one changed message takes a view of a million rows more than 16 ms;
- absorbing a change takes a hundred open counts more than 16 ms together;
- keeping the counts slows the load of a million messages by more than a tenth.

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
- A decision under §11 or §7's last paragraph, only if one comes true, and under §14's four
  lines, only if one is crossed.

## 18. Left to the PLAN

- The order of tasks. The trial builds come first, since each can change this design: the
  counts kept in the message's statement group, with the load measured beside the commit
  before it; a snapshot aligned with the subscription, under `shuttle`; a row placed among
  the held identifiers by SQLite's comparison, either by a search over them or by asking for
  the row's next neighbour in the view, whichever the measurement favours, with the
  threshold it gives; the comparison with its diffs sent in runs, timed at a million.
- How the views thread waits for its queue and for the subscription at once.
- Whether the thread and its reader start with the store or with the first view.
- The shape of the typed calls that open each kind of view, and of the sink's port.
- How a test learns that the views have caught up with a commit, in a way no released build
  holds.
- The counts table's columns, how the mailbox's own row is told from a pair's, and whether a
  row that reaches nothing is deleted.
- The first value of every bound of §5.9, each with the sentence that gives its reason.
- The names of modules, types, tables and statements.
- How the eager bound of 10,000 is held to the number `zganda-models` uses, the two crates
  not naming each other.
