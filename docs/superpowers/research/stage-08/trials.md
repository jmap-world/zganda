# Trials of stage 8

Each trial tests a choice of the design against a measurement before the work that depends on it
goes on. A trial that contradicts the design stops the work.

## The counts, kept in the message's statement group

**The question.** Does keeping the counts of a mailbox's messages (`mailbox_count`, written by the
statements that write or delete a message) slow the load of a million messages by more than a
tenth?

- **Machine:** Mac17,7, Apple M5 Max, macOS 26.7.3, APFS, mains power. The load averages were 5
  to 10 when the loads began, from other sessions on the host.
- **Build:** the release profile, SQLite 3.55.0.
- **Command:** `mise exec -- just fixture-db 1000000 <new directory> --json`, three loads each of
  the commit before the counts (`bc2ce1b`, in a worktree) and of the branch with them,
  alternating: base, branch, base, branch, base, branch. Each load went into a new directory,
  removed after it.

| Load | Assign | Commit | Rest | Wall | Database octets |
| --- | --- | --- | --- | --- | --- |
| base 1 | 5.555 s | 12.796 s | 5.398 s | 23.749 s | 1,204,510,720 |
| branch 1 | 5.538 s | 13.865 s | 5.376 s | 24.779 s | 1,204,518,912 |
| base 2 | 5.636 s | 12.827 s | 5.478 s | 23.941 s | 1,204,510,720 |
| branch 2 | 5.549 s | 13.896 s | 5.388 s | 24.832 s | 1,204,518,912 |
| base 3 | 5.538 s | 12.886 s | 5.416 s | 23.840 s | 1,204,510,720 |
| branch 3 | 5.459 s | 13.796 s | 5.354 s | 24.609 s | 1,204,518,912 |

| Median | Base | Branch | Ratio |
| --- | --- | --- | --- |
| Assign | 5.555 s | 5.538 s | 0.997 |
| Commit | 12.827 s | 13.865 s | 1.081 |
| Rest | 5.416 s | 5.376 s | 0.993 |
| Wall | 23.840 s | 24.779 s | 1.039 |

**The result.** The load of a million messages takes 3.9 % longer with the counts, and the commit,
which is where they are written, 8.1 %: under the tenth the design allows. The counts add 8,192
octets to the file.

## The views loop, under every order of its threads

**The question.** Does the views thread's loop (an aligned snapshot taken inside the slot's lock,
no request or publication while an item is kept, no snapshot open while it waits for a sink, a
close that ends a wait) hold under the orders of its threads, with the real writer loop and slot
beside it, before lists are built on it?

- **Machine:** Mac17,7, Apple M5 Max, macOS 26.7.3. The unit-test build, in which `crate::sync`
  is `shuttle` 0.9.11.
- **What ran:** the loop over a model of the store, as `views::thread::tests`: a snapshot is a
  copy of a model that the fake writer changes under a lock together with the log of change
  sets; the audit in the loop's probe checks, at every bringing up to date, that the changes
  taken are the model's commits after the commit the views were true at, up to the snapshot's.
  Twenty-one tests of the loop, each at 1,000 random schedules, except the five that make a
  hundred commits or requests or more (250), the one that makes a commit name 8,193 identifiers
  (40), and the alignment test, which runs 250 random schedules and 250 of `shuttle`'s PCT
  scheduler with depth 3.
- **Result:** every schedule passes. No deadlock, no failed schedule and no order that the loop's
  shape could not cure; the design holds as written.

Two findings about the tests, not the design:

- Random schedules seldom reach the order in which the writer publishes two commits while the
  views thread waits for the first. With the commit after the awaited one merged into the wrong
  value, the alignment test passed in half of ten runs at 1,000 random schedules; under the PCT
  scheduler it failed ten of ten. The test runs both.
- A test that must see a commit that wakes nobody cannot ask to settle after the commit: the
  request's own wake ends the wait that the missing wake should have left unended. It asks first.
  With the wake removed, the test reports the deadlock in ten of ten runs.

A sink that never has room makes the thread yield in a loop, which `shuttle` sees as a thread that
can always run. A defect that leaves such a wait unended is therefore reported as `exceeded
max_steps bound 1000000`, not as a deadlock.

## A row placed by SQLite's own comparison

**The question.** Is placing a row among a list's identifiers a search, when SQLite compares the
keys (`MessagePrecedes…`, a row-value comparison of `(received_s, received_ns, message)` read
from `message_mailbox`)? And how long does the views thread hold the slot's lock while it begins
a snapshot, which must stay under 1 ms at the median?

- **Machine:** Mac17,7, Apple M5 Max (18 cores), macOS 26.7.3, APFS, mains power. Load averages
  (1, 5 and 15 minutes) when each run began: 4.4, 10.8, 11.6; 4.0, 8.3, 10.4; 6.2, 7.3, 9.7. The
  host was busy: other sessions were downloading and unpacking files, and later compiling and
  testing. Runs 1 to 3 are the quieter ones, not quiet ones. The raw output of the four runs is
  kept in `target/stage-08/raw/` (not committed).
- **Build:** the bench profile (optimised, symbols kept), SQLite 3.55.0.
- **Database:** `just fixture-db 1000000 target/stage-08/million`: a million messages, the largest
  mailbox 499,295. The commits go to a copy of it.
- **Command:** `ZGANDA_FIXTURE_DB=/Users/admin/projects/jmap-world/zganda/target/stage-08/million
  mise exec -- cargo bench -p zganda-bench --bench views`, three runs one after another, from the
  repository root. The figures are the three runs' own, side by side. In these runs the commits
  made with no snapshot begun ran first, on the freshly copied file; the benchmark now alternates
  the two ways, so the commit rows below are to be taken again.

Plans (read in the unit test `hot_statements_search_and_never_scan`, with and without `ANALYZE`):
each `MessagePrecedes…` is two `SEARCH` steps of the covering index `message_mailbox_by_message`
and no other; each `MatchingMessages…` is a scan of the candidates' JSON array, a `SEARCH` of
that index for each, and one sort of the candidates; each listing reads the key of
`message_mailbox` (or `mailbox_by_display`) in its own order with no sort.

The candidates' statement drives from the JSON array with `CROSS JOIN`. Written as `message IN
(SELECT value FROM json_each(?))`, the planner chose, on a database of 2,000 messages without
statistics, to walk the mailbox's range of the primary key for the whole array, which is a
`SEARCH` in the plan, no full scan and no sort, and walks the mailbox. The unit test therefore
names the index the candidates are found by.

**Beginning one snapshot** (`BeginRead` and the read of the commit's number; its end is outside
the timed part). Median and slowest sample of every call:

| Case | Calls | Median | Slowest, run 1 / 2 / 3 |
| --- | --- | --- | --- |
| The file just opened (store and reader opened before each call) | 18,291 | 2.8 / 2.9 / 3.0 µs | 10.9 / 29.3 / 17.2 µs |
| Warm | 8.9 to 9.1 million | 0.7 µs (all three) | 226.8 / 175.0 / 200.5 µs |
| Warm, while a second thread commits one-message batches (5,000 commits, WAL checkpoints among them) | about 620,000 | 0.2 µs (all three) | 15.4 / 14.0 / 14.5 µs |

| Commits (5,000 each way) | Median | Slowest, run 1 / 2 / 3 |
| --- | --- | --- |
| With snapshots begun beside them without a pause | 38.0 / 38.0 / 38.5 µs | 7.9 / 8.1 / 8.1 ms |
| The same commits with none begun | 33.0 / 33.1 / 33.3 µs | 14.2 / 10.7 / 10.9 ms |

The hold's median is under 4 µs in every case, against the 1 ms the design allows. In runs 1 to 3
no slowest sample of any row is over 16 ms (the largest is a commit of 14.2 ms). Commits made
beside constant snapshot beginnings take about 5 µs longer at the median, and their slowest
commit, a checkpoint, is not slower.

**Placing, asking and listing**, on the largest mailbox (499,295 messages), one snapshot, warm.
The three runs agree to within 3 %, but for the listings that lack `$seen`, in which one run
(run 2) took 129 ms and another 77 ms:

| Work | Time |
| --- | --- |
| `precedes`, one pair | 5.17 µs |
| `precedes`, twenty pairs spread over the mailbox | 104 µs (103.7 to 104.4) |
| `matching`, 1 candidate | 4.8 µs |
| `matching`, 64 candidates | 18.9 µs |
| `matching`, 256 candidates | 62 µs |
| `matching`, 256 candidates with `$seen` (half the mailbox) | 101 µs |
| `matching`, 256 candidates with `$draft` (few carry it) | 90 µs |
| `matching`, 256 candidates lacking `$seen` | 96 µs |
| `messages`, plain, ascending / descending | 12.4 to 12.6 ms / 12.3 to 12.9 ms |
| `messages`, lacking `$seen`, ascending / descending | 69.5 ms / 69.6 to 77 ms (one run 129 ms under load) |

A fourth run, after the benchmark was changed to read through the type the views thread uses,
began at load 8.8, 15.0 and 11.7 and was disturbed: the larger figures (listing 17.8 ms plain,
`matching` 256 candidates 95 µs) and the warm slowest sample of 3.5 ms went with the load, while
`precedes` (5.28 µs one, 104 µs twenty) and the medians of the hold (2.8 µs just opened, 0.7 µs
warm, 0.2 µs with commits) did not move. Its slowest commits were 18.9 ms with snapshots begun
and 22.2 ms with none begun, at load 8.8 to 15 and 10.4 to 12.9 at its end: two samples over 16
ms. The slower of the two was made with no snapshot begun.
The tables above are runs 1 to 3.

**The result.** Placing by SQLite's comparison is a search: twenty comparisons take 104 µs, half of
the 200 µs at which the other way would be built, so that way, the next row of the view after a
key, was not built. One comparison is 5.2 µs, and a binary search over the 499,295 rows asks
about nineteen, about 100 µs for one placed row. A keyword test makes the candidates' question
cost a probe more for each, whatever the test passes: `$draft`, which few messages carry, costs
as much as `$seen`.

Two consequences for the threshold on placing (`VIEW_PLACE_MOST`), at 499,295 rows and not a
million: placing a candidate costs about 100 µs, so 256 candidates cost about 26 ms. Running the
plain list again costs 12.4 ms, which is the cost of about 120 candidates, and a list with a
keyword test 70 ms, about 670. Those two figures are the query alone, without the comparison of
the new sequence with the held one that follows it (§5.7 of the design), so the number of
candidates at which running it again is cheaper is higher than 120 and 670: they are lower bounds.
