# What the store's queries cost at a million messages (stage 8)

Taken on 2026-12-19 to choose how a view is kept current, before anything was built. They are
indicative and not a benchmark record: SQLite's shell, not the store's reader, timed each
statement with `.timer on`, its rows written as text to a file, on a host under other load.

- **Machine:** Mac17,7, Apple M5 Max, macOS 26.7.3, APFS, mains power; load averages 18, 40
  and 59 when read.
- **Fixture:** `mise exec -- just fixture-db 1000000 target/stage-08/million` at `bc2ce1b`,
  release profile, SQLite 3.55.0. The load took 68.4 s (assign 19.8 s, commit 40.2 s) and the
  file is 1,204,510,720 octets.
- **Shell:** `mise exec -- sqlite3 -readonly`, the pinned 3.55.0, with `PRAGMA cache_size =
  -16384` as a reader has. Every figure is the second run, the pages in memory.

## The fixture

| Mailbox | Messages | Lacking `$seen` |
| --- | --- | --- |
| 1 | 499,295 | 149,743 |
| 2 | 250,645 | 75,185 |
| 3 | 100,262 | 29,835 |
| 4 | 30,065 | 8,915 |
| 5 | 49,682 | 14,819 |
| 6 | 70,051 | 20,996 |

No mailbox holds a million messages: the loader spreads them over six. A view of a million
rows needs a fixture that puts them in one mailbox.

Keywords: `$seen` on 700,507 messages, `$answered` 148,995, `$flagged` 50,018, `$forwarded`
29,967, `$junk` 20,038, `$draft` 9,958.

## Statements

All of mailbox 1, 499,295 rows. Double each figure for a mailbox of a million.

| # | Statement | Plan | Time |
| --- | --- | --- | --- |
| 1 | The identifiers of the mailbox in received order, either direction | A scan of `message_mailbox`'s key, no message row read | 44 ms |
| 2 | `count(*)` of the mailbox | The same scan | 7 ms |
| 3 | The identifiers lacking `$seen`, in received order (`NOT EXISTS` on `message_keyword`) | The scan, and one search of `message_keyword`'s key for each row | 77 ms |
| 4 | The count lacking `$seen` | As 3 | 61 ms |
| 5 | The count having `$seen` | As 3, with `EXISTS` | 56 ms |
| 6 | The count lacking `$seen` of all six mailboxes, one statement grouped by mailbox | A scan of the whole table, a search for each row | 134 ms |
| 7 | The received time of 28 named messages of the mailbox (`IN (SELECT value FROM json_each(?))`) | A search of `message_mailbox_by_message` for each | 0.1 ms |
| 8 | The same for 4,096 messages, sorted | As 7, and a sort | 14 ms |
| 9 | How many rows of the mailbox come before a given key, half way down | A scan of half the key | 13 ms |
| 10 | Every message of the database in received order, which no index serves | A scan of `message` and a sort | 1.8 s |

## What follows

- **Opening** a list of a million rows is about 90 ms, and about 150 ms with a keyword test:
  affordable once, off the GUI thread.
- **Re-running** such a list for every commit costs the same again each time. During a
  synchronisation, with commits arriving steadily, one open list would keep a reader busy.
- **Asking about the changed rows only** is cheap: the keys of a few changed messages are a
  tenth of a millisecond, and of 4,096, 14 ms.
- **A position cannot be asked of SQLite cheaply:** counting the rows before a key scans them
  (row 9). A view that needs a position finds it in the identifiers it already holds.
- **A count with a keyword test is a scan with a search for each row:** about 120 ms for a
  mailbox of a million, and 134 ms for the unread counts of every mailbox of this fixture.
  One such count is open for each mailbox all the time, so re-counting on every commit is the
  dearest thing a view could do. SQLite has no count that does not scan.
- **A list across mailboxes** (row 10) needs an index of its own. No view defined today asks
  for one.

## Comparing two sequences of identifiers

Taken the same day on the same host, to choose what compares the old and the new sequence when
a view re-runs its query. A scratch program outside the repository, release build, one run of
each case, the host under other load: indicative. The old sequence holds a million unique
64-bit identifiers but in case C.

- **`similar` 3.3.0,** Myers, with a deadline it did not reach.
- **`imara-diff` 0.2.0,** Myers and Histogram, through a `TokenSource` of five lines.
- **A pass of our own,** which relies on an identifier appearing once: a map from identifier
  to old position, the new sequence read as old positions, and the longest increasing
  subsequence of those kept in place. What is not in the new sequence is removed, what is not
  in the old is inserted, and what is outside the subsequence has moved. Its time is bounded
  by the lengths: O(n log n).

| Case | Our pass | `similar` Myers | `imara-diff` Myers | `imara-diff` Histogram |
| --- | --- | --- | --- | --- |
| A: 8,192 insertions, scattered | 64 ms | 19 ms | 61 ms | 200 ms |
| B: about 100,000 insertions and 10,000 removals, scattered | 113 ms | 741 ms | 155 ms | 253 ms |
| C: 500,000 rows double to a million, the new ones interleaved | 99 to 217 ms | 5.7 to 6.6 s | 13 to 27 ms | not finished after four minutes, stopped |
| D: about 50,000 rows moved elsewhere and 50,000 insertions | 53 ms | 539 ms | 211 ms | not run |
| E: 100,000 new rows at the top | 45 ms | 0.5 ms | 15 ms | not run |

- **Neither crate reports a move.** In case D each gives a moved row as a removal and an
  insertion; our pass gives 50,000 moves.
- **Both crates' time depends on the shape of the change,** and on one shape each is unusable
  without a bound: `similar` has a deadline, after which it gives an approximate script;
  `imara-diff` has none.
- **Our pass is the slowest on the easy cases** and never far from 100 ms. Most of it is
  building the map. Beside the 90 ms the re-run query costs, that is in proportion.
