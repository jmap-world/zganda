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

## The same trial on the Linux amd64 desktop, and the comparison of two sequences

The host was busy for the trial above, so the figures were taken again on the Linux amd64 desktop,
where the load was lower. The limits of the design are applied to the desktop's medians, since
the host's own were taken under load.

- **Machine:** the Linux amd64 desktop: Ryzen 9 7940HS (8 cores, 16 threads), 92 GB, kernel
  7.2.11. The database it reads is on btrfs over LUKS.
- **Placing and listing, runs 1 to 3:** commit `66b0f0e`, with the copy of the database that
  receives the commits in memory (tmpfs). Load averages (1, 5 and 15 minutes) at the start and end
  of run 1: 1.91, 1.06, 0.48 and 1.10, 1.06, 0.58; run 2: 1.10, 1.06, 0.58 and 1.20, 1.10, 0.67;
  run 3: 1.20, 1.10, 0.67 and 1.02, 1.07, 0.74.
- **Commits, runs 4 to 6:** commit `eacaa3b`, the same benchmark with the copy on a disk (btrfs
  over LUKS), load 0.5 to 1.2. A commit to a file in memory costs no write to a disk, so only
  these three runs show what a commit costs.
- **Figures:** Criterion's middle values; for a hold, the median and the slowest sample.

**Beginning one snapshot**, runs 1 to 3 (copy in memory):

| Case | Calls | Median | Slowest, run 1 / 2 / 3 |
| --- | --- | --- | --- |
| The file just opened | 14,195 | 5.6 / 5.6 / 5.5 µs | 29.3 / 29.6 / 29.4 µs |
| Warm | 4.14 to 4.15 million | 1.6 / 1.5 / 1.5 µs | 396.7 / 47.7 / 65.2 µs |
| Warm, while a second thread commits | 488,653 to 530,918 | 1.1 / 0.3 / 0.3 µs | 45.2 / 39.6 / 45.5 µs |

| Commits (5,000 each way), copy in memory | Median | Slowest, run 1 / 2 / 3 |
| --- | --- | --- |
| With snapshots begun beside them | 54.0 / 49.2 / 50.4 µs | 2.98 / 3.81 / 2.99 ms |
| With none begun | 37.8 / 37.8 / 37.9 µs | 496 / 521 / 431 µs |

**The same, runs 4 to 6 (copy on a disk).** Holds and commits with the copy on a disk:

| Row | Median, run 4 / 5 / 6 | Slowest, run 4 / 5 / 6 |
| --- | --- | --- |
| Just opened (14,195, 14,195 and 9,145 calls) | 5.5 / 5.6 / 5.6 µs | 38.7 / 17.3 / 32.6 µs |
| Warm | 1.5 / 1.6 / 1.6 µs | 945.2 / 53.5 / 1,053.4 µs |
| Warm, while commits are made | 0.6 / 0.3 / 0.4 µs | 41.8 / 49.6 / 89.6 µs |
| Commits with snapshots begun | 91.3 / 74.3 / 89.8 µs | 23.60 / 23.96 / 15.92 ms |
| Commits with none begun | 55.9 / 55.9 / 55.5 µs | 19.29 / 18.61 / 18.51 ms |

**Placing, asking and listing** (largest mailbox, 499,295 messages), runs 1 to 3:

| Work | Run 1 / 2 / 3 |
| --- | --- |
| `precedes`, one pair | 6.12 / 6.17 / 6.33 µs |
| `precedes`, twenty pairs | 123.56 / 122.13 / 125.31 µs |
| `matching`, 1 / 64 / 256 candidates | 5.61 / 5.65 / 5.78 µs; 20.95 / 20.90 / 20.99 µs; 71.33 / 69.89 / 70.47 µs |
| `matching`, 256 candidates with `$seen` / with `$draft` / lacking `$seen` | 108.08 / 107.57 / 107.86 µs; 94.12 / 94.09 / 93.89 µs; 102.11 / 102.21 / 101.61 µs |
| `messages`, plain, ascending | 19.75 / 19.58 / 19.91 ms |
| `messages`, plain, descending | 19.77 / 19.59 / 19.71 ms |
| `messages`, lacking `$seen`, ascending | 85.45 / 85.62 / 85.77 ms |
| `messages`, lacking `$seen`, descending | 85.16 / 86.11 / 85.65 ms |

With the copy on a disk the listing and placing figures were within 2 % of these, run 6 up to
5.6 % over.

**What they show.** No median is near a limit: a snapshot begins in 5.6 µs at the most when the
file has just been opened, against the 1 ms allowed, and 1.6 µs warm. The slowest hold is about 1
ms (1.05 ms, a warm sample of run 6). On the disk, five of the six slowest commits (the slowest of
each kind in each of three runs) were over 16 ms, at 18.5 to 24.0 ms, and the three slowest of the
commits made with no snapshot begun, at 18.5 to 19.3 ms, were among them; the sixth was 15.9 ms.
These figures say that slow commits happened with no snapshot begun as well as with them. They do
not say what made a commit slow, and no cause is claimed. On the disk none of the slowest holds
was over 16 ms.

**The comparison of two sequences** (`compare` and `script` together, the diffs built, with
`VIEW_DIFFS_MOST` as the bound), at `fabf584`, on lists of a million identifiers (500,000 in the
old list of `doubled`, none in the old list of `empty_to_full`). Each case ran in a process of
its own, the binary run directly, three runs. Load averages (1, 5 and 15 minutes) at the start of
run 1: 0.79, 5.43, 5.20; at its end 1.12, 4.73, 4.97; at the end of run 2 1.29, 4.16, 4.76; at the
end of run 3 1.52, 3.74, 4.58. The peak is the resident size of the process (`VmHWM`) read at the
end of the timed process, set beside a process that only builds the case's two lists.

| Case | Run 1 / 2 / 3 | Peak, timed, kB (three runs) | Peak, lists only, kB |
| --- | --- | --- | --- |
| `equal` | 138.76 / 129.90 / 131.86 ms | 111,576 / 111,364 / 111,112 | 20,972 |
| `one_inserted` | 138.40 / 133.68 / 131.81 ms | 111,236 / 111,196 / 111,484 | 20,860 |
| `doubled` | 80.090 / 79.404 / 83.323 ms | 73,264 / 73,292 / 73,472 | 24,220 |
| `scattered_insertions_1000` | 136.61 / 137.41 / 138.15 ms | 111,672 / 111,704 / 111,520 | 20,744 |
| `reversal` | 126.63 / 121.11 / 118.96 ms | 103,816 / 103,676 / 103,912 | 20,584 |
| `rotation_by_one` | 134.74 / 136.74 / 133.62 ms | 111,280 / 111,288 / 111,200 | 20,900 |
| `block_of_1000_moved` | 137.09 / 137.65 / 143.44 ms | 111,144 / 111,260 / 111,544 | 20,616 |
| `scattered_moves_255` | 138.53 / 136.78 / 137.40 ms | 117,992 / 118,400 / 118,000 | 28,392 |
| `scattered_moves_256` | 133.16 / 138.80 / 136.60 ms | 118,060 / 118,432 / 118,080 | 28,460 |
| `scattered_moves_257` | 137.43 / 134.48 / 138.40 ms | 117,864 / 118,272 / 118,140 | 28,512 |
| `empty_to_full` | 2.4310 / 2.4743 / 2.5160 ms | 36,560 / 36,692 / 36,736 | 12,832 |

The cases with a million rows in both lists take 119 to 143 ms; `doubled` takes about 80 ms and
`empty_to_full` about 2.5 ms. No case took a second. The cases on each side of the bound
(`scattered_moves_255`, `_256` and `_257`, the last of which is a reset) differ by no more than
the runs of one case do.

**The consequence for the threshold on placing** (`VIEW_PLACE_MOST`). Running a list again costs
its query and then the comparison of the new sequence with the held one. On the desktop, for the
mailbox of 499,295 messages, the plain query takes about 20 ms (19.6 to 19.9 ms), and comparing a
million rows takes 0.12 to 0.14 s. One comparison of two rows takes 6.1 to 6.3 µs and a search
over 499,295 rows asks about nineteen, so placing one candidate costs about 0.12 ms. The number of
candidates at which running the list again becomes cheaper is therefore above the lower bound
the host's figures gave (about 120 for the plain list), which counted the query alone. The
comparison was not timed at 499,295 rows, so no crossover is computed here: the bound itself is
set by a later measurement.

## The counts and the load, second session, on the Linux amd64 desktop

**The question** is the first section's: does keeping the counts slow the load of a million
messages by more than a tenth?

- **Machine:** the Linux amd64 desktop, release build, `fixture-db 1000000 <new directory> --json`.
  The disk was 93 % full.
- **Without the counts:** commit `313c552`. **With them:** commit `5429f8b`. Six loads, in the order
  run, alternating, the one without counts always first.

| Load | Store calls (assign plus commit) |
| --- | --- |
| without 1 | 26.653 s |
| with 1 | 28.007 s |
| without 2 | 31.033 s |
| with 2 | 36.581 s |
| without 3 | 35.430 s |
| with 3 | 36.654 s |

The medians are 31.033 s without the counts and 36.581 s with them, a ratio of 1.179. The three
pairs give 1.051, 1.179 and 1.035. This is over the tenth the design allows, and the limit was not
met.

Both sets slowed from one run to the next, and the one without counts always went first, so the
ratio is uncertain; the cause of the drift is not proven, and the nearly full disk is one thing it
may owe to. The session was not repeated. The difference is about 5 seconds over a million
messages, 5.5 µs a message, which is small beside the network a user of a mail client waits for.

## The views at a million messages, on the Linux amd64 desktop

The record is `benchmarks/2026-12-19-5429f8b-linux-x86_64-views.json`, taken at commit `5429f8b`
with `just measure-views` on one million messages in one mailbox, a release build, btrfs, the
load average about 1. Nothing was measured again after it.

**The five limits** (the median of each, the largest of the scenarios a limit names):

| Limit | Figure | Limit | |
| --- | --- | --- | --- |
| Opening the plain list | 58.4 ms | 250 ms | within |
| One changed message, to the last item sent | 1.83 ms | 16 ms | within |
| A hundred open counts, one change | 0.25 ms | 16 ms | within |
| Beginning one snapshot | 0.0057 ms | 1 ms | within |
| The load with the counts kept | 1.179 | 1.1 | over |

The first write after the store is opened costs 13.6 ms and is not in the second line, which every
other scenario that commits leaves out of its time. The slowest beginning of a snapshot took
1.06 ms, which is over the limit; the limit is judged by the median. The slowest commit made beside
snapshots took 15.6 ms, against 16.8 ms alone, so the snapshots did not make the slowest commits
slower.

**The two bounds.** Time to the last item, in milliseconds, of a batch of changed messages with
the list placing every row one by one (above the bound) and with the list run again and compared
(below it):

| Changed messages | Plain list, placed / run again | Sparse list, placed / run again |
| --- | --- | --- |
| 256 | 47 / 217 | 26 / 134 |
| 1,024 | 201 / 270 | 124 / 196 |
| 4,096 | 663 / 375 | 711 / 289 |

Placing still wins at 1,024 and loses at 4,096, so `VIEW_PLACE_MOST` stays 256: it is well inside
the side where placing wins, and a view sends no more than 256 diffs. `VIEW_DIFFS_MOST` also
stays 256. Building the diffs of a change costs about what building a reset does (4,096 scattered
insertions 134 ms against 124, a block of 1,000 moved 129 against 127), and how long a model takes
to apply a reset of a million rows has not been measured. The bound is to be read again when the
models are joined to the store (stage 10). No tuning for milliseconds was done: the network is what
a user of a mail client waits for.

**The peaks of memory** are read from the process, and each ran in a process of its own. At this
commit the messages were tagged in the same process, so the peaks of `open_only` (82,492 kB) and
`overflow_block_alone` (64,000 kB) are only upper limits; the others stand: a batch of 4,096
arriving 223,624 kB with a list open and 99,656 kB without, a list that fell behind by 100,000
239,908 kB and 111,016 kB, and a block of 1,000 moved 187,608 kB and 64,000 kB.
