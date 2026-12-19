# Research report: crates for live-view diffs and ordered ids

Read on 2026-12-19 for stage 8. Each figure carries its source. Figures marked "measured" come from one run of a scratch program on the macOS arm64 host (release build, a Xorshift random generator, no repeats, the host under ordinary load).

**Project facts (verified).**
- The toolchain is `rust = 1.100.1` (`mise.toml:25`). Every MSRV below is lower, so none is a problem.
- `deny.toml` allows only GPL-3.0-only, MIT, Apache-2.0, Unicode-3.0, Zlib, 0BSD and BSD-3-Clause.
- `Cargo.lock` holds `similar` 2.7.0 (reached through `insta` 1.49.0) and `indexmap` 2.14.2 (judged in `docs/DEPENDENCIES.md:141`, used by `zganda-models`).
- `Cargo.lock` holds none of the other crates below. `docs/DEPENDENCIES.md` does not name any of them.
- `rusqlite` 0.44.0 is in the lock with `bundled, cache, collation, limits, extra_check`. Its `hooks` and `preupdate_hook` features are off (`DEPENDENCIES.md:109`; feature list from crates.io).
- No crate below states a Windows claim in its crates.io metadata. I did not read each README for one, so a Windows claim is **unverified** for all of them. All are pure Rust except `dbsp`, which depends on `nix` and `libc`.

## Need 1: edit script between two id sequences

| Crate | Version, date | Licence / MSRV | Downloads: total / 90-day | Reverse deps | Stars, last push, open issues | `unsafe` | Required deps | Algorithm |
|---|---|---|---|---|---|---|---|---|
| `similar` | 3.3.0, 2026-12-12 | Apache-2.0 / 1.85 | 292M / 91.9M | 1600 | 1359, 2026-12-12, 2 | none in `src` | none (optional: `bstr`, `hashbrown`, `serde`, `unicode-segmentation`, `web-time`) | Myers (bounded, default), RawMyers, Patience, Hunt, Histogram, LCS |
| `imara-diff` | 0.2.0, 2025-06-14 | Apache-2.0 / 1.71 | 38.3M / 6.5M | 91 | 232, 2026-06-21, 12 | 10 lines (Myers k-vectors, `from_utf8_unchecked`) | `hashbrown`, `memchr` | Myers (git-style heuristics), Histogram |
| `diff` | 0.1.13, 2022-06-29 | MIT OR Apache-2.0 / none | 274M / 53.7M | 181 | 94, 2024-02-04, 4 | none | none | LCS table over the part left after trimming (`diff-0.1.13/src/lib.rs:68-113`) |
| `dissimilar` | 1.0.11, 2026-03-15 | Apache-2.0 / 1.68 | 75.5M / 15.2M | 55 | 246, 2026-08-08, 3 | none | none | Myers on `&str` only |
| `wu-diff` | 0.1.2, 2019-10-15 | MIT / none | 135k / 8.7k | 7 | 5, 2026-04-23, 4 | none | none | Wu O(NP) |
| `lcs-diff` | 0.1.1, 2018-02-13 | MIT / none | 31k / 3.6k | 5 | 3, 2023-12-15, 0 | none | none | LCS table, O(N·M) memory |

Sources: crates.io API (downloads, reverse dependencies, dependencies, licence, MSRV), `gh api` (stars, push date, issues), and the downloaded crate sources.

- **Edit operations.** `similar` returns `DiffOp` values (Equal, Delete, Insert, Replace with ranges) from `capture_diff_slices_deadline`. `imara-diff` returns hunks. Neither reports moves; a move comes out as a delete plus an insert. That is **verified** from the APIs and from my run, where 20 edits that included moves came out as 49 ops. `similar` 3.3.0's `EditScript` does explain moved blocks, but it is built only by `EditScript::from_lines` over text (`src/edit_script/mod.rs:36`), so it does not apply to ids.
- **Costs.**
  - Myers is O((N+M)·D) time and O(N+M) space (`similar-3.3.0/src/algorithms/myers.rs:3-4`).
  - Patience adds O(N log N) for its pass (`patience.rs:3-4`).
  - Hunt is O((N+R)·log L) time and O(N+M+R) space, where R is the number of matching pairs (`hunt.rs`).
  - LCS is O(N·M) time and space (`lcs.rs:5-6`).
  - Peak memory at 1M elements was not measured. It is at least a few tens of MB for either crate: `similar` copies ids into `usize` vectors (`preflight.rs`), and `imara-diff` interns tokens as 32-bit ids. That is **unverified**.
- **Deadline.** `similar` takes an optional `Instant` deadline on every algorithm and falls back to an approximation when it passes (`algorithms/mod.rs:199`). The deadline reads the clock through `std::time::Instant`, or `web-time` with a feature (`deadline_support.rs`). That matters for the pure crates' clock ban. `imara-diff` has no deadline or timeout; it relies on heuristics (grep for deadline, timeout and Instant found nothing). `imara-diff` also takes at most 2^31−2 tokens (README).
- **Measured, 1M u64 ids each side, 20 random edits (inserts, deletes, moves):**

| Case | Time |
|---|---|
| `similar` Myers | 2.5 ms |
| `similar` RawMyers | 3.4 ms |
| `similar` Histogram | 116 ms |
| `similar` Patience | 186 ms |
| `similar` Hunt | 140 ms |
| `imara-diff` Myers | 24 ms |
| `imara-diff` Histogram | 19 ms |

- **Measured, 1M ids against 1M unrelated ids:** `similar` takes 35–48 ms for every algorithm tried (it has a disjoint fast path) and returns one op. `imara-diff` takes 14–19 ms.
- **Measured, 10,000 random swaps in 1M ids:** `similar` Myers takes 124 ms (38,755 ops). `imara-diff` Histogram takes 50 ms.
- **Fit.** `similar` and `imara-diff` are the two serious candidates, and both are fast enough on these cases. `similar` is already in the lock at 2.7.0 as a test dependency. Adopting 3.3.0 would put a second version beside it unless `insta` moves, which `multiple_crate_versions` would report (criterion 4). 3.3.0 is 7 days old, past the 3-day wait. `imara-diff` is `unsafe`-bearing, was last released 6 months ago, and needs a small `TokenSource` adapter (I wrote one in about 5 lines), but it has no clock read. `diff` and `lcs-diff` build an O(N·M) table, which is unusable on unrelated 1M sequences, and `diff` has not been released since 2022. `dissimilar` takes strings only. `wu-diff` has had no release since 2019.

## Need 2: ordered collection with position lookups

| Crate | Version, date | Licence / MSRV | Downloads: total / 90-day | Reverse deps | Stars, last push | `unsafe` | Required deps | Position lookup (id → position) | Insert and remove at a position |
|---|---|---|---|---|---|---|---|---|---|
| `indexset` | 0.18.0, 2026-11-07 | Apache-2.0 OR MIT / 1.85 | 239k / 45.5k | 5 | 121, 2026-11-07 | 9 lines | `ftree` | `rank(&value)`, `get_index(i)` | By `Ord`, not by position |
| `btree-vec` | 0.3.4, 2025-06-11 | GPL-3.0-or-later / 1.60 | 25.9k / 215 | 2 | 17, 2026-03-26 | 57 lines | `tagged-pointer` | none | `insert(i, x)`, `remove(i)` in O(log n) |
| `sorted-vec` | 0.8.11, 2026-07-18 | Apache-2.0 / 1.85.1 | 10.6M / 3.1M | 34 | not read (GitLab) | 17 lines | none | binary search | O(n) |
| `indexmap` | 2.15.0, 2026-12-12 (lock: 2.14.2) | Apache-2.0 OR MIT / 1.85 | 2.17B / 607M | 7519 | 2530, 2026-12-12 | not counted | `hashbrown` | `get_index_of` is a hash lookup | `shift_remove_index` is O(n); `swap_remove` changes order |
| `im` | 15.1.0, 2022-04-29 | MPL-2.0+ / 1.46 | 37.9M / 5.4M | 234 | 1582, repository archived | not counted | 5 | n/a | persistent vector |
| `rpds` | 1.2.1, 2026-05-15 | MIT / 1.85 | 26.7M / 8.3M | 102 | 1799, 2026-10-03 | not counted | `archery`, `smallvec` | none | persistent vector |
| `ropey` | 1.6.1, 2025-08-02 | MIT OR Apache-2.0 / 1.65 | 18.9M / 7.1M | 395 | 1702, 2026-09-12 | not counted | `smallvec`, `str_indices` | text only | text only |
| `slotmap` | 1.1.1, 2025-12-06 | Zlib / 1.58 | 161M / 55.8M | 693 | 1384, 2026-09-04 | not counted | none | keyed arena, no order | none |

- **`indexset` (internals and speed).** It is a two-level B-tree whose leaves are `Vec`s of up to 1024 items, with a Fenwick tree for `select` and `rank` (README). The README's own benchmarks, from 2026-08-26 on an M2 Pro with 100,000 u64 values, give `get_index` at 11–13 ns and insert at 135–168 ns.
- **`indexset` (measured).** At 1M and 4M ids: insert about 73–91 ns, `rank` 281–420 ns, remove 638–799 ns. Building from sorted input took 21 ms (1M) and 112 ms (4M).
- **`btree-vec` (measured).** Insert 426–623 ns and remove 563–856 ns. Building took 55 ms (1M) and 208 ms (4M). Its GPL-3.0-or-later licence is not in the `deny.toml` allow list. It has almost no users and the 90-day download count is 215.
- **Per-element overhead.** I have no figure for per-element overhead. For `indexset` it is **unverified**; reasoning from the README, a leaf holds the 8-byte values in a `Vec` with fixed capacity, so overhead beyond 8 bytes should be a small constant per 256–1024 items. For `IndexSet`, each entry also holds a hash, so it costs more than 8 bytes. That is **unverified**.
- **`Vec<u64>` with `memmove` (measured).** One insert costs 64 µs at 1M and 250 µs at 4M. One remove costs 59 µs and 243 µs. One `retain` pass that drops 998 ids from 1M takes 1.0 ms, and 4,000 ids from 4M takes 4.4 ms. `IndexSet::shift_remove_index` costs 1.3 ms at 1M and 11 ms at 4M. `std` says insert is O(`len`) and `rotate_left` is linear (`references/ref-docs/rust/library/alloc/src/vec/mod.rs:2220`, `core/src/slice/mod.rs:3880`).
- **What these numbers mean.** A commit with a few changed ids costs microseconds per change in a flat `Vec`. A batch is better done as one pass: rebuild the vector with `retain`, or use `splice` or `drain` ranges. A bulk operation touching thousands of ids is cheaper than thousands of single shifts. This is my reading of the figures, **unverified** beyond them.
- **Fit.**
  - `indexset` orders its elements by their own `Ord`. The sort keys of the view live in SQLite, and `Ord` cannot query a database. So it fits only if each element carries its sort key in memory, which breaks the eight-bytes-a-row rule. This is **unverified** reasoning from the API, which has no insert-at-position.
  - `btree-vec` fits the position half but has no id → position lookup.
  - Any structure needs an answer to "where does this id sit?". With sort keys in SQLite, that is either a linear scan of the ids or a binary search using SQL comparisons. No crate here supplies it. This is **unverified** reasoning.
  - The persistent vectors, `ropey` and `slotmap` do not fit. `sorted-vec` is a sorted `Vec` and is no better than `std`.

## Need 3: incremental view maintenance and reactive queries

| Crate | Version, date | Licence / MSRV | Downloads: total / 90-day | Reverse deps | Stars, last push, open issues | Required deps |
|---|---|---|---|---|---|---|
| `dbsp` | 0.398.0, 2026-12-16 | MIT OR Apache-2.0 / 1.96.1 | 139k / 43.9k | 2 | 2204, 2026-12-19, 516 (Feldera repository) | 67, including `tokio`, `rkyv`, `libc`, `nix`, `zstd` |
| `differential-dataflow` | 0.26.1, 2026-11-22 | MIT / 1.88 | 628k / 149k | 13 | 3050, 2026-12-19, 153 | 7, including `timely` |
| `salsa` | 0.29.0, 2026-12-16 | Apache-2.0 OR MIT / 1.95 | 12.5M / 4.1M | 199 | 3077, 2026-12-18, 97 | 15, including `parking_lot`, `crossbeam-*`, `hashbrown` |
| `sqlite-watcher` | 0.7.0, 2026-02-09 | AGPL-3.0-only / none | 464k / 1.0k | 2 | GitLab, not read | 7, optional `rusqlite` |
| `cr-sqlite` | not on crates.io | MIT | GitHub 3845 stars, 2026-08-10 | n/a | n/a | n/a |
| `electric` | not a crate | Apache-2.0 | GitHub 10,455 stars, 2026-12-16 | n/a | n/a | n/a |
| `livestore` | not a crate | Apache-2.0 | GitHub 3,777 stars, 2026-11-25 | n/a | n/a | n/a |

- **What they produce.** `dbsp` and `differential-dataflow` maintain weighted collections and emit changes as (row, weight) deltas, that is, set or multiset changes. Their descriptions are "Continuous streaming analytics engine" and "An incremental data-parallel dataflow platform" (crates.io). Neither gives positional diffs; I read their crates.io descriptions and dependency lists, not their ordering APIs, so any "ordered view" support is **unverified**. `salsa` is a memoised-computation framework with a dependency graph; its crates.io text calls it "experimental". It has no list diff.
- **Why they do not fit.**
  - `dbsp` has 67 required dependencies, including an async runtime, threads and a storage layer. Adoption would also add threads and I/O that `ARCHITECTURE.md` rule P12 wants owned.
  - `sqlite-watcher` is AGPL-3.0-only, which `deny.toml` does not allow.
  - `cr-sqlite`, `electric` and `livestore` are sync engines in C, Elixir/TypeScript and TypeScript. They are not Rust libraries for an embedded program, and they report row changes, not list positions.
- **`rusqlite` hooks.** `rusqlite` has `hooks` and `preupdate_hook` features that report changed rowids per table. They are off in our lock (verified in the feature list). They could feed the set of changed ids but give no order. I read the feature names only, not the hook semantics, so what a hook reports is **unverified**.
- **Fit.** None of these produces positional list diffs, so they are not serious candidates. Re-running the query and comparing, or a hand-written incremental check, stays on our side of the line.

## `std` ("write it on std")

- **Verified in the pinned `library/` source.**
  - `Vec::insert` and `remove` are O(len).
  - `rotate_left` is linear.
  - `splice` and `drain` shift the tail once.
  - `binary_search_by` and `partition_point` are O(log n).
  - `HashSet` and `BTreeSet` give O(1) and O(log n) membership. The pure crates ban `HashSet` by `clippy.toml`, so use `BTreeSet`.
- **Measured (above).** A single shift at 4M ids costs about 250 µs, and a one-pass `retain` costs under 5 ms.
- **What `std` does not give.** An id → position lookup and a diff algorithm. For diffs, either `similar` or code of our own is needed.

Everything I could not confirm is marked **unverified** above. Unconfirmed items: peak memory at 1M, Windows claims, per-element overhead of `indexset` and `IndexSet`, and the ordering APIs of `dbsp` and `differential-dataflow`. I did not read `sorted-vec`'s star count (GitLab) or `sqlite-watcher`'s.
