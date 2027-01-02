# Dependencies

Every library zganda has decided to stand on, where each may be used, and what the first crate to
use it must add and prove. Rule 3 of the
[umbrella specification](superpowers/specs/2026-12-07-umbrella-v2-design.md) governs adoption:
an established library before code of our own, and no library without the developer's approval
of it, one at a time. How each library is used is not repeated here: the strategy files listed
in `AGENTS.md` say it, and each table below links to its file.

## The criteria

A candidate is judged on each of these, and a stage's SPEC records what it found for each:

1. **Fit with the architecture's principles.** No hidden thread, no hidden I/O, no clock and no
   environment in a pure crate; no global state without an owner (P12); typed errors that can be
   matched (P11, P15); no type of the library in our public signatures where a module is meant to
   hide it (P2).
2. **What the gate says** about code written with it: a trial build under the workspace's lint
   table, the pure crates' `clippy.toml` and `cargo deny`, on every platform reached. A lint that
   fires on the library's generated code is a cost, and a grant is the developer's.
3. **Maintenance:** releases in the last year, how many owners, open and past advisories in the
   RustSec database. A crate that is finished (no release, no advisory, small and `forbid`s
   `unsafe`) is not the same as one that is abandoned.
4. **What it adds to the lock file:** crates in all and crates new to `Cargo.lock`, and any
   second version of a crate already there, which `multiple_crate_versions` reports.
5. **`unsafe` and effects:** how much `unsafe` the crate holds and whether it `forbid`s it; which
   threads, environment variables, clock reads and files it touches.
6. **Licence:** allowed by `deny.toml`, or added there with the crates that need it.
7. **The strongest alternative,** and the reason it lost. The strategy files' "Not used" sections
   hold these for the libraries below.

## The register

"Version judged" is the version the decision was made on and its release date, read from
crates.io on the day it was judged: 2026-12-08 or 2026-12-09, 2026-12-11 for `icu_properties`
and `lru`, and 2027-01-01 for `dirs`.
The first user takes the version current when it adds the library, at least three days old
(`.cargo/config.toml`). "May be used by" names our crates;
`deny.toml` holds the edges that are enforced today, and the first user adds the rest.

Status is one of these:

- **in the lock:** in `Cargo.lock` (or `fuzz/Cargo.lock`) now, named by the manifest of each crate
  of ours listed: a library of the domain, or a development dependency or a dependency of a crate
  made for tests, shown by a real test or run in [`TESTING.md`](TESTING.md) (Tools tried and tools
  waiting);
- **in `mise.toml`:** a program pinned there, shown the same way;
- **in `oracle/`:** a NuGet package of the C# program under `oracle/`, its version in
  `oracle/Directory.Packages.props` and its content hash in `oracle/packages.lock.json`;
- **at first use:** decided, and added by the first stage whose code needs it. Some of these are
  in the lock already, at the version judged or another, through CXX-Qt or a test tool; none is
  a dependency of ours until a manifest names it, and its first user checks the lock for a
  second version before adding it;
- **not adopted:** judged, and then left out by a later decision, which its row gives.

A library enters a crate's manifest in the first change whose code uses it, never before, even
when a stage knows it will need it: Cargo's `unused_dependencies` fails `just build-release` on an
entry that nothing uses (Pitfalls).

### Errors

[Error handling](Error_Handling.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `thiserror` | 2.0.21, 2026-09-23 | Every crate that has an error `enum` | defaults | in the lock: `zganda-domain`, `zganda-store`, `zganda-runtime`; `zganda-fileapi`, which only the shell's build script uses | Added: `thiserror` and `thiserror-impl` in `allowed-duplicate-crates`, in the root `clippy.toml` and every crate's copy, with the reason: CXX-Qt's build tooling holds 1.0.69 (granted; [`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md)). Planted violation: none, it is a grant |
| `error-stack` | 0.8.0, 2026-08-11 | `zganda-runtime`, `zganda-cli` | defaults | at first use | A `deny.toml` edge naming those two; `disallowed-methods` for the three printable `attach` functions. Planted: a third crate depends on it; a call to `attach` |

### Domain modelling

[Domain modelling](Domain_Modelling.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `nutype` | 0.8.0, 2026-09-20 | No crate | none | not adopted | Nothing. The developer took it out of the design on 2026-12-10: its main use, a type per kind of identifier, is served by one `Id<K>` over a marker type; on the text types it saved nothing (117 lines either way), and it needed a grant for a second `convert_case` (0.11 beside CXX-Qt's) and brought six packages. A validated type with one field is a hand-written `#[repr(transparent)]` struct with a private field, in a module of its own ([Domain modelling](Domain_Modelling.md)) |
| `bon` | 3.10.3, 2026-10-23 | Any crate | defaults | at first use | Its `darling` duplicate, put to the developer |
| `nonempty-collections` | 1.5.0, 2026-11-25 | Any crate | defaults; not `serde` | in the lock: `zganda-domain`, `zganda-testkit` and `zganda-models`, through `[workspace.dependencies]`; the testkit's generators build `NEVec` and `NEBTreeSet` through the domain's constructors, and the models build the `NEVec` of an insertion | Added: nothing to the gate. The non-empty set is `NEBTreeSet`, never `NESet`, which wraps a `HashSet`, whose order differs per run and which the pure crates' `clippy.toml` bans; a non-empty list is `NEVec` |
| `strum` | 0.28.0, 2026-02-22 | Any crate | `derive` | in the lock: `zganda-domain`, `zganda-store`, which derives the list of every statement it runs and each statement's name | Added: nothing; no lint fired on its derives |
| `enumset` | 1.1.15, 2026-10-23 | Any crate | defaults | in the lock: `zganda-domain` | Added: nothing. Its `darling` is the only one in the lock while `bon` is not used; `bon`'s first user puts the duplicate (0.21 beside `bon`'s 0.24) to the developer |
| `either` | 1.19.0, 2026-10-06 | Any crate, inside function bodies only | defaults | at first use | Nothing foreseen; it arrives with `itertools` |

### Parsing

[Parsing](Parsing.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `winnow` | 1.0.5, 2026-11-05 | Any crate that parses a grammar: the domain, the protocol crates | defaults | in the lock: `zganda-testkit`, which reads recordings of exchanges with it, and `zganda-domain`, whose address grammar is written with it; both through `[workspace.dependencies]` | Added: a fuzz target for each grammar, with its seeds and their replay in the fast group ([Testing](TESTING.md), rule 9): `warc_records` for the testkit's, and `email_address` for the domain's |

### Async and concurrency

[Async and concurrency](Async_And_Concurrency.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `tokio` | 1.54.1, 2026-10-21 | `zganda-engine`, the protocol crates | no defaults; engine: `rt-multi-thread`, `sync`, `time`, `macros`; protocol crates add `net`, `io-util`; tests: `test-util` | at first use | The `deny.toml` entry for Tokio rewritten to name the engine, the protocol crates and every third-party crate that depends on it; a ban on `tokio::spawn` outside the engine. Planted: the store depends on Tokio; a protocol crate calls `tokio::spawn` |
| `tokio-util` | 0.7.20, 2026-10-09 | `zganda-engine` | `rt` | at first use | As Tokio, with it |
| `futures-core` | 0.3.34, 2026-08-11 | `zganda-backend`, the protocol crates, `zganda-engine` | defaults | at first use | Nothing foreseen |
| `futures-util` | 0.3.34, 2026-08-11 | The protocol crates, `zganda-engine` | as few as its stream adapters need | at first use | Nothing foreseen |
| `backon` | 1.7.0, 2026-12-02 | `zganda-engine`, the protocol crates | no defaults | at first use | A ban on its `retry` combinator. Planted: a call to it |
| `shuttle-tokio` | not judged | `zganda-engine`'s tests | its first user's choice | at first use | Its first real test and its row in `TESTING.md`'s verification log. Planted: an ordering bug in the engine's first task |

### Storage access

[Storage access](Storage_Access.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `rusqlite` | 0.44.0, 2026-12-10 (0.43.0, 2026-11-15, judged first) | `zganda-store` only | no defaults; `bundled`, `cache`, `collation`, `limits`, `extra_check` ([Storage access](Storage_Access.md), rule 1) | in the lock: `zganda-store` | Added: the `deny.toml` edge naming `zganda-store` as its one wrapper, repeated in `fuzz/deny.toml`; inside the store only `db.rs` and `db/` name it. New to the lock: `rusqlite`, `libsqlite3-sys`, `hashlink`, `fallible-iterator`, `fallible-streaming-iterator`, and at build time `pkg-config` and `vcpkg`; `foldhash`, which `hashlink` brings, was there already, and its `Zlib` joins `fuzz/deny.toml`'s licences. It holds `unsafe`, as a binding over C must; the store forbids it. Planted: `zganda-engine` depends on it ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |

Two kinds of library around `rusqlite` lost to code of our own. The migration crates:
`rusqlite_migration` 2.9.0 (5.8 million downloads, 83 dependent crates, 119 stars) requires
`rusqlite` `^0.43.0`, and two copies of `rusqlite` cannot link; over eight releases it followed
`rusqlite` 2 to 30 days late, while `rusqlite` released five times in seven weeks. `refinery`
(14.5 million downloads, 1,723 stars) is capped at 0.43 too, followed 23 to 129 days late, keeps
its version in a table and brings `regex`, `walkdir` and `time`. Either would hold `rusqlite`'s
pin back at every release; the loop is about 45 lines, as Mozilla's `application-services` writes
it. The pools and async wrappers: `r2d2` brings `parking_lot`, which
[Async and concurrency](Async_And_Concurrency.md) rules out, and pools a connection there is one
of; `tokio-rusqlite`, `async-sqlite` and `deadpool-sqlite` are async and use unbounded channels,
where the store's writer is one thread behind a bounded one.

The live views are code of our own too. Two crates compare sequences. `similar` 3.3.0 (292 million
downloads, 1,600 dependent crates, 1,359 stars; 2.7.0 is in the lock for the snapshot tests) and
`imara-diff` 0.2.0 (38.3 million downloads, 91 dependent crates, 232 stars) find the shortest script
between sequences whose elements may repeat, and neither reports a move. On a list of 500,000
identifiers that doubled, `similar` took 5.7 to 6.6 s and `imara-diff`'s Histogram did not finish in
four minutes. An identifier appears once in a view, so the comparison is a lookup and a longest
increasing subsequence, which reports moves and whose cost the two lengths bound. Two crates keep a
query current. `dbsp` 0.398.0 (139 thousand downloads, 2 dependent crates, 67 required dependencies,
an async runtime and a storage layer among them) and `differential-dataflow` 0.26.1 (628 thousand
downloads, 13 dependent crates) are engines for servers: they emit changes to weighted sets, where a
view needs positions.

### The kit and the core

[The core](../ARCHITECTURE.md), §12, and [Testing](TESTING.md), The core.

`zganda-kit` depends on no crate, and `zganda-app` on the kit and the domain alone. The enum of
effects with its conversions, and the comparison of two view models, are written by hand. Each crate
below was judged for one of the two and not adopted; the figures were read on 2027-01-01, downloads
in all unless a period is named.

| Library | Version judged | For | Figures | Why it is not adopted |
| --- | --- | --- | --- | --- |
| `crux_macros` | 0.10.1, 2026-08-07 | The effects | Apache-2.0; 404 thousand downloads; one dependent crate, `crux_core` | It cannot be used alone: what it generates names `crux_core` |
| `derive_more` | 2.1.1, 2025-12-22 | The effects | MIT; 714 million downloads, 204 million in ninety days; 3,900 dependent crates; 2,165 stars; six commits in 2026; in the lock through `gungraun` only | It would replace about fifty lines with a procedural macro in two pure crates |
| `strum`'s `EnumIs` and `EnumTryAs` | 0.28.0, 2026-02-22 | The effects | Adopted for other uses (Domain modelling) | They give `is_x` and `try_as_x`, which a slice pattern in a test makes unnecessary |
| `enum-as-inner` | 1.0.0, 2026-12-23 | The effects | 176 million downloads; 128 dependent crates | It gives less: `is_x`, `as_x` and `into_x`, and no conversion into the enum |
| `enum_dispatch` | 0.3.13, 2024-03-28 | The effects | 115 million downloads; 369 dependent crates | It gives less: the conversions, tied to the dispatch of a trait over the variants, which an effect has no use for |
| `variantly` | 0.4.0, 2023-11-27 | The effects | 1.05 million downloads; 10 dependent crates | It gives less: tests and extraction of a variant, and no conversion into the enum |
| `macro_rules_attribute` | 0.2.3, 2026-07-29 | The effects | 89 million downloads; 149 dependent crates | It gives less: it applies a macro that we would still write |
| `daft` | 0.1.8, 2026-07-29 | The comparison | MIT or Apache-2.0; 982 thousand downloads, 260 thousand in ninety days; three dependent crates; 80 stars; 19 commits in 2026; used by Oxide | It pairs every field, changed or not, and depends on the archived `paste` (RUSTSEC-2024-0436) |
| `difficient` | 0.1.0, 2025-07-24 | The comparison | MIT; 230 thousand downloads; no dependent crate; 17 stars | It is one release, with no commit since |
| `structdiff` | 0.7.3, 2025-02-22 | The comparison | 93 thousand downloads; two dependent crates; 36 stars | Too few projects stand on it |
| `diff-struct` | 0.5.3, 2023-07-22 | The comparison | 470 thousand downloads; 12 dependent crates | It requires serde, which a pure crate may not use |
| `serde-diff` | 0.4.1, 2021-01-12 | The comparison | 124 thousand downloads; two dependent crates | As `diff-struct` |
| `dipa` | 0.1.1, 2021-09-05 | The comparison | 6 thousand downloads; no dependent crate | As `diff-struct` |
| `comparable` | 0.5.7, 2026-06-19 | The comparison | 3.0 million downloads; four dependent crates | As `diff-struct` |
| `tracker` | 0.2.3, 2026-06-27 | The comparison | 321 thousand downloads; nine dependent crates | It marks fields through setters and compares nothing |

No crate gives test helpers for an enum of effects apart from a whole framework (`rust-elm`, 206
downloads), so the kit's `testing` module is our own.

### Diagnostics

[Diagnostics](Diagnostics.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `tracing` | 0.1.45, 2026-12-14 | Crates that act on the world; never the domain, the kit, the core or the backend contract | no defaults; `std` (so no `attributes`) | in the lock: `zganda-runtime`, which logs each fault where it becomes a code | Added: the `deny.toml` edge naming `zganda-runtime`, `zganda-shell`, `tracing-subscriber` and the four `shuttle` crates that depend on it directly (pitfalls). No crate's features bring `attributes` back, so the `instrument` attribute needs no ban. The backend contract's and the five pure crates' `clippy.toml` already named its macros, types and subscriber calls. Planted: the domain and the backend contract each log with `info!`, open a span and depend on it ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `tracing-subscriber` | 0.3.24, 2026-12-14 | `zganda-runtime`, `zganda-shell`, `zganda-cli` | no defaults; `registry`, `std`; `fmt` for the command line | in the lock: `zganda-runtime`, for the layer that writes the log file | Added: the `deny.toml` edge naming those three. New to the lock with it: `sharded-slab`, `thread_local`, `lazy_static`. Planted: `zganda-models` depends on it ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `file-rotate` | 0.9.0, 2026-11-23 | `zganda-runtime` only | it has none | in the lock: `zganda-runtime`, approved by the developer on 2027-01-02, for making the full log file the older one | Added: the `deny.toml` edge naming `zganda-runtime` as its one wrapper; a check of the folder before each use (pitfalls). New to the lock: `flate2` with `crc32fast`, `miniz_oxide`, `adler2` and `simd-adler32`; `jiff-tzdb` and `jiff-tzdb-platform`, built on Windows alone, as it asks for `jiff`'s defaults; and `adler32furious`, `sirocco` and `zlib-rs`, other back ends of `flate2` that no build of ours uses. No second version of any package came. Planted: `zganda-cli` depends on it ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `console-subscriber` | 0.5.0, 2025-10-30 | `zganda-runtime`, behind a cargo feature no released build enables | defaults | at first use | What the lint table says under `--cfg tokio_unstable` (pitfalls) |

`file-rotate` is under MIT, with 7.1 million downloads (1.4 million in the 90 days before
2027-01-02), 31 dependent crates, `aws-sdk-s3` and `lambda_runtime` among them, and 43 stars. It
takes the options a file is opened with, so the log is private from its creation. What lost:

| Alternative | Why it is not adopted |
| --- | --- |
| `tracing-appender` 0.2.6 (185 million downloads, 1,493 dependent crates) | It bounds the number of files and not their size, sets no mode, and its writer on a thread of its own loses the last lines when the program aborts |
| `logroller` 0.2.0 (724 thousand downloads) | Four dependent crates |
| `flexi_logger` 0.32.1 (30 million downloads, 235 dependent crates) | It is a logger for `log`, which is not our facade |
| `tracing-journald`, `tracing-oslog` | One platform each, and no file to share |
| By hand | An established crate does it |

### The data directory

[Platforms](PLATFORMS.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `dirs` | 7.0.0, 2026-09-05 | `zganda-runtime` only | defaults | in the lock: `zganda-runtime`, approved by the developer on 2027-01-02 | Added: the `deny.toml` edge naming `zganda-runtime` as its one wrapper. New to the lock: `dirs`, `dirs-sys`, `option-ext` (MPL-2.0), and `libredox` and `redox_users`, which `dirs-sys` uses on Redox alone and no platform of ours builds; `libc`, `windows-sys` and `thiserror` were there, and no second version of any package came. Planted: `zganda-cli` depends on it ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |

`dirs` gives the base of the directory that holds the store. It is under MIT or Apache-2.0, with
one owner, 494.6 million downloads (145.9 million in the 90 days before 2027-01-01) and 12,009
dependent crates, Tauri, just, Zed and eza among them; its repository moved from GitHub to Codeberg.
On Windows it asks the system for the local folder, which a crate that forbids `unsafe` cannot do
itself. What lost:

| Alternative | Why it is not adopted |
| --- | --- |
| `etcetera` (175.3 million downloads, 295 dependent crates, two owners) | On Windows it gives only the roaming folder as data |
| `directories` (95.1 million downloads) | It builds a path for each application that differs from Qt's on every system |
| `xdg` (27.8 million downloads) | It does not support Windows, and on macOS gives the XDG directory, not Application Support |
| By hand | About 25 lines, which on Windows could only read an environment variable |

### Data

[Data](Data.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `serde` | 1.0.228, 2025-09-27 (1.0.229, judged first, was yanked) | Crates with a wire or a stored form: the store, the protocol crates, the engine, the runtime, the command line; and `zganda-testkit`, which reads the lines of the C# program under `oracle/` | `derive`, `std` | in the lock: `zganda-testkit`; `zganda-store`, for its JSON columns, read through private structs with `deny_unknown_fields` | Added: nothing of it in the five pure crates (the domain, the kit, the core, the generator and the models), whose `clippy.toml` names its derives and traits in `disallowed-macros` and `disallowed-types`, and so does the backend contract's (`crates/backend/clippy.toml`), while an entry left unused in a manifest fails Cargo's `unused_dependencies` in `build-release`. Planted: the domain derives `Deserialize`; the domain names it unused; the backend contract derives `Serialize` and calls `serde_json::to_string` |
| `serde_json` | 1.0.157, 2026-12-07 | As `serde` | defaults | in the lock: `zganda-testkit`, `zganda-store`; `zganda-fileapi`, which reads CMake's replies in the shell's build script alone | Added: a floor of 1.0.157 in each manifest, as older versions carry RUSTSEC-2026-0649, -0650 and -0659; its `json!` macro, `Value` and its reading and writing functions in the pure crates' and the backend contract's `clippy.toml`; in the store's `clippy.toml`, `Value`, `Map`, `json!`, `from_value` and `to_value`, so that stored JSON is typed ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `indexmap` | 2.14.2, 2026-09-05 | Any crate | no defaults; `std` | in the lock: `zganda-models`, for the asked-for set, read in the order rows were asked for | Added: `hashbrown::HashMap` and `HashSet` in the five pure crates' `disallowed-types`, as their order differs per run. Planted: `zganda-models` names `hashbrown::HashMap` ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `lru` | 0.19.2, 2026-11-23 | `zganda-models` only | defaults | in the lock: `zganda-models`, approved by the developer on 2026-12-11, for the row cache | Added: the `deny.toml` edge naming `zganda-models` as its one wrapper; no package but `lru` is new, and its `hashbrown` is the one already locked. Its advisories RUSTSEC-2021-0130, RUSTSEC-2026-0002 and RUSTSEC-2026-0253 are fixed by 0.18.2. Planted: `zganda-kit` depends on it ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `itertools` | 0.15.0, 2026-06-16 | Any crate | defaults | at first use | Nothing foreseen |
| `jiff` | 1.1.0, 2026-12-02 | Every crate but the kit | pure crates: no defaults, `alloc` only; elsewhere `std`, unless the crate never reads the clock | in the lock: `zganda-runtime` with `std`, for the time of a log line; `zganda-domain`, `zganda-store` and `zganda-testkit`, each with no defaults and `alloc` only. The store builds a message's times again from their stored seconds and nanoseconds, and the testkit's loader builds them from a record's date; neither reads the clock | Added in the runtime, the first to enable `std`: the nine `disallowed-methods` entries, in the five pure crates' `clippy.toml`, for the functions that reach the clock, the environment or the zone database, which cargo's feature unification now gives every crate of a workspace build. Planted: the domain calls `Timestamp::now` and `in_tz` ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md), verification log) |
| `icu_normalizer`, `icu_casemap` | 2.4.0, 2026-10-22 | `zganda-domain`, `zganda-store` | defaults (compiled data) | in the lock: `zganda-domain` | Added: nothing |
| `icu_properties` | 2.4.0, 2026-10-22 | `zganda-domain` | defaults (compiled data) | in the lock: `zganda-domain`, approved by the developer on 2026-12-11 | Added: nothing; no package is new to the lock |
| `icu_collator` | 2.4.1, 2026-12-03 | `zganda-store` | defaults (compiled data) | in the lock: `zganda-store`, for the collation `zganda_root` ([Data](Data.md), rule 18) | Added: the `deny.toml` edge naming `zganda-store` as its one wrapper, repeated in `fuzz/deny.toml`; the golden order test, which ties the collation's stamp to its compiled data. New to the lock: `icu_collator`, `icu_collator_data`, `icu_locale_fallback`, `icu_locale_fallback_data` |
| `unicode-segmentation` | 1.13.3, 2026-06-01 | `zganda-domain` | defaults | in the lock: `zganda-domain` | Added: nothing |
| `idna` | 1.1.0, 2025-08-21 | `zganda-domain` | defaults | in the lock: `zganda-domain` | Added: the conformance test of UTS #46, `IdnaTestV2.txt` of Unicode 18.0.0, every one of its 6,396 test lines, in the domain's fast group |
| `unicode-security` | 0.1.3, 2026-11-02 | `zganda-domain` | defaults | in the lock: `zganda-domain` | Added: nothing. It brings `unicode-normalization` and `unicode-script` |
| `bytes` | 1.12.2, 2026-11-17 | The protocol crates, the engine, the store | defaults | at first use | Nothing foreseen |
| `bstr` | 1.14.0, 2026-11-18 | Crates that parse mail and IMAP | defaults | at first use | Nothing foreseen |

`icu_properties` gives the character properties that the spoofing checks of UTS #39 §3.3 read and
`unicode-security` does not: a digit's `Numeric_Type`, `XID_Start`, `Bidi_Control` and the general
category of nonspacing marks. With the Unicode stability policy's guarantee that decimal digits come
in complete runs of ten in order, `Numeric_Type=Decimal` finds the zero of each digit's number
system, which is how §5.3's mixed numbers are detected. Judged by the criteria: it is `no_std`, with
no thread, file, clock or environment, and its types stay inside the private module that holds the
profile's rules; the gate passed with it and no lint fired; it is part of ICU4X, the Unicode
Consortium's project, with four releases in the year before 2026-12-11 (2.1.2 to 2.4.0), two owners
and a release team, and no advisory; it was in the lock already, at 2.4.0, through `idna` and
`icu_casemap`, so it adds no package and no second version; its source holds no `unsafe`; its
licence is `Unicode-3.0`, already allowed. The alternative was a table of the digit runs in our own
code, which every Unicode version would need checked by hand.

`lru` is an exact least-recently-used map and the crate most projects choose: one owner, 499
million downloads (157 million in the 90 days before 2026-12-11), 1,641 dependent crates, `redis`,
`aws-sdk-s3`, `ratatui` and `tantivy` among them, and 850 stars. Its rivals: `hashlink`, also
exact, with two owners and no advisory, but chosen directly by few projects; `quick_cache`, which
is not least-recently-used, so what stays cached would depend on how often a row is read; and a
clock cache of our own, which rule 3 puts last.
### Security primitives

[Security primitives](Security_Primitives.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `secrecy` | 0.10.3, 2024-10-09 | Crates that hold a credential: the domain, the protocol crates, the engine, the runtime | defaults | at first use | Nothing foreseen |
| `rustls` | 0.23.48, 2026-12-03 | The protocol crates | defaults (the `aws-lc-rs` provider) | at first use | Duplicates of `untrusted` and `windows-sys`, put to the developer; the licences `ISC`, `BSD-3-Clause` and `aws-lc-sys`'s compound expression in `deny.toml`; `deny.toml` bans on `ring`, `native-tls` and `openssl`. Planted: a crate depends on `ring` |
| `aws-lc-rs` | 1.19.0, 2026-10-28 | Crates at the edge; never the domain, the kit, the core or the backend contract | defaults | at first use | As `rustls`, with it |
| `rustls-platform-verifier` | 0.7.1, 2026-09-24 | The protocol crates | defaults | at first use | As `rustls`, with it |
| `rand_pcg`, `rand_core` | 0.10.3, 2026-11-18; 0.10.1, 2026-04-13 | Tests, and the generator of synthetic mail; never a shipped crate's `[dependencies]` | defaults | in the lock: `zganda-mailgen` names `rand_pcg`; `rand_core` comes through it and `rand`, and no manifest names it | Added: the pinned output, binary snapshots of the first eight messages of seed 7 and a text snapshot of the first hundred records (`crates/mailgen/tests/snapshots/`). Its `rand_pcg` duplicate, 0.10.3 beside the 0.3.1 `shuttle` brings to `zganda-runtime`'s tests, is reported by neither `cargo deny` nor Clippy, and is accepted until `shuttle` moves to `rand` 0.10 (the developer, 2026-12-09). Planted: a weight of the mix and a byte of a golden changed, each failing the pinned output |

### Testing

[Testing](TESTING.md). Each crate here is a development dependency; none enters a `[dependencies]`
table but the fuzz crate's, which is outside the workspace, and the test-support crate
`zganda-testkit`'s, whose library is itself test code. No shipped crate may depend on the
test-support crate or the generator: `deny.shipped.toml`, which `just deny` checks over normal
dependencies alone, bans both.

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `proptest` | 1.12.0, 2026-10-10 | Any crate's tests; `zganda-testkit`'s shared generators | defaults | in the lock: `zganda-domain`, `zganda-kit`, `zganda-app`, `zganda-mailgen`, `zganda-models`, `zganda-shell`, `zganda-store`; `zganda-testkit` as a normal dependency | Added |
| `proptest-state-machine` | 0.9.0, 2026-10-10 | Any crate's tests | defaults | in the lock: `zganda-app`, `zganda-kit` | Added |
| `insta` | 1.49.0, 2026-10-03 | Any crate's tests | no defaults; text and binary file snapshots, which need no feature | in the lock: `zganda-mailgen`, `zganda-domain` | Added; binary snapshots' files are `-text` in `.gitattributes` |
| `trybuild` | 1.0.126, 2026-11-30 | Any crate's slow tests | defaults | in the lock: `zganda-app`, `zganda-domain` and `zganda-kit`, through `[workspace.dependencies]` | Added |
| `tempfile` | 3.27.0, 2026-03-11 | The tests of crates that touch the disk | defaults | in the lock: `zganda-runtime`, `zganda-shell`, `zganda-store`, `zganda-bench`; `zganda-testkit` as a normal dependency, for the directory each generated script's store lives in | Added |
| `libtest-mimic` | 0.8.2, 2026-03-16 | A test target with `harness = false`; `zganda-testkit`'s per-file test | defaults | in the lock: `zganda-shell`, `zganda-domain`; `zganda-testkit` as a normal dependency | Added |
| `mailparse` | 0.19.0, 2026-11-21 | `zganda-mailgen`'s tests only | defaults | in the lock: `zganda-mailgen` | Added: the licences `0BSD` and `BSD-3-Clause` in `deny.toml`, whose `include-dev = true` makes `cargo deny` read the licences of development dependencies. Planted: a decoded length in the record two octets longer than the parser reads |
| `toml` | 1.2.3, 2026-11-25 | `zganda-testkit` only | no defaults; `parse` and `serde`, which read a table into typed values and refuse an unknown field | in the lock: `zganda-testkit` | Added: it reads the deviations register and the server table's names. No package is new |
| `cargo-insta` | 1.49.0, the release of the locked `insta` | `just snapshots`; never `just ci` | none | in `mise.toml`, `lazy`; moved with `insta` by one Renovate rule | Added. Planted: a snapshot file no test reads |
| `shuttle` | 0.9.11, 2026-12-02 | The unit tests of a crate that owns threads, through its `sync` module | defaults | in the lock: `zganda-runtime` and `zganda-store`, under `cfg(test)` | Added |
| `criterion` | 0.8.2, 2026-02-04 | `zganda-bench` | no defaults; `cargo_bench_support` | in the lock: `zganda-bench`, which also takes `zganda-store`, `zganda-testkit` and `tempfile` for the store's benchmarks | Added |
| `gungraun` | 0.20.1, 2026-11-28 | `zganda-bench`; run on Linux only | defaults | in the lock: `zganda-bench`; `gungraun-runner` in `mise.toml` on Linux, moved with it by one Renovate rule | Added |
| `libfuzzer-sys` | 0.4.13, 2026-06-04 | `fuzz/` only (licence `NCSA`, allowed in `fuzz/deny.toml` alone) | defaults (brings `arbitrary`) | in the lock: `fuzz/Cargo.lock` | Added |
| `turmoil` | 0.7.2, 2026-04-24 | The tests of a protocol crate with a connection of its own | its first user's choice | at first use | Its first real test and its row in `TESTING.md`'s verification log. Planted: a defect of the kind the tool exists for |
| Rust nightly | `nightly-2026-12-05`, minimal profile | Building the fuzz targets; never `just ci` | none | in `mise.toml`; Renovate moves the date weekly | Added |
| `cargo-fuzz` | 0.13.2, 2026-06-09 | `fuzz/` | none | in `mise.toml` | Added |
| `cargo-llvm-cov` | 0.9.3 | Every crate that links no Qt | the stable toolchain's `llvm-tools` component | in `mise.toml` | Added |
| `cargo-mutants` | 27.1.0, 2026-06-02 | Every crate but those `.cargo/mutants.toml` leaves out (the shell, the shim, `zganda-test-abort`) | none | in `mise.toml` | Added |
| `mock-oauth2-server` (navikt) | 8.1.0; 450 stars, MIT, a 143 MB JVM image | No test | none | not adopted | Nothing. Stalwart, already a test server, is a full OAuth 2 and OpenID Connect server (`servers/stalwart/README.md`, OAuth); the mock accepts `plain` PKCE and checks no redirect URI against a registration, so it cannot show the client meets AU-06 (`THREAT-MODEL.md`). Its one gain is scripted token lifetimes and claims |
| Synthetic Email Corpus | v1.0.2, 2026-11-28; Postal Systems, 5 stars; data CC-BY-4.0, credited in `TESTING.md` | Tests that read real-world-shaped mail, from `references/ref-corpus/`; nothing of it is tracked | the full archive (442 MB), whose expected parse per message the smaller pack lacks | in `references/pins.toml`, fetched by `just reference`; Renovate moves the release and `pin` writes the checksum GitHub records | Added; no test reads it yet |
| `ast-grep` | 0.51.4, 2026-12-12; 17.1k stars, 0.7 million downloads | Searching and rewriting Rust, C++ and TypeScript by syntax tree, by hand, through the skill `searching-code-structurally`; never a check: no `sgconfig.yml`, no rule files (upstream's agent skill, which steers to rule files and has no licence, was not taken) | none | in `mise.toml`, `lazy`, prebuilt through aqua | Added |
| `cargo-expand` | 1.0.130, 2026-12-09; dtolnay, 4.1 million downloads, 3.2k stars | `just expand`: reading the Rust a macro generated, a CXX-Qt bridge's above all; never `just ci` | none; it runs on the stable toolchain | in `mise.toml`, `lazy`, built from source | Added |
| SQLite's shell (`conda:sqlite`) | 3.55.0, 2026-12-07, the SQLite `libsqlite3-sys` bundles; conda-forge's build, 107 million downloads, prebuilt for every platform (judged against the asdf plugin, which compiles it on each machine) | Reading a store's file and its plans by hand, through the skill `inspecting-the-store`; never `just ci` | none; the build has `.expert` and `.eqp`, not `.scanstats` or `sqlite_dbpage` | in `mise.toml`, `lazy`; moved by hand with `libsqlite3-sys`, and `bun tools/reference.ts pin` then pins SQLite's documentation for it in `references/pins.toml`, which a Renovate rule runs when Renovate moves it | Added |

Two outside services receive the coverage `measure.yml` measures, through their GitHub actions
(`codecov/codecov-action` v7.1.1 and `coverallsapp/github-action` v2.3.8, listed in
[`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md)). Both are free for a public repository, and the upload
holds file names, line numbers and hit counts, no source. Codecov takes the job's OIDC token and
no secret; Coveralls takes the job's own token. Neither posts a comment or a commit status:
`codecov.yml` turns Codecov's off, and Coveralls' settings turn its off. A failed upload fails the
measuring run.

Tokio's paused clock (`test-util`, above) waits for the code it tests, as `turmoil` and
`shuttle-tokio` do; each is added with its first real test. Qt's `QAbstractItemModelTester`, part
of Qt Test, is declared from Rust in `zganda-shell` and run in its fast group over every list
model (`TESTING.md`).
`loom`, Kani and Miri each wait for a trigger, which [`TESTING.md`](TESTING.md) (Not used) names.

### Synthetic mail

[Testing](TESTING.md) (The generator). Normal dependencies of `zganda-mailgen`, a crate made for
tests that no shipped crate may depend on.

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `mail-builder` | 2.0.1, 2026-11-02 | `zganda-mailgen` | no defaults: the default one reads the host name for a `Message-ID` | in the lock: `zganda-mailgen` | Added: every date, `Message-ID` and boundary supplied by the generator, so that nothing is read from the machine |
| `encodify` | 1.0.3, 2026-11-23 | `zganda-mailgen` | defaults | in the lock: `zganda-mailgen` | Added: each body encoded by the generator and handed over already encoded, so that the record's transfer encoding is exact |
| `rand` | 0.10.4, 2026-11-15 | `zganda-mailgen` | no defaults; `alloc`, for weighted choice | in the lock: `zganda-mailgen` | Added: whole numbers only, so no floating-point arithmetic of the platform decides a byte |

`lettre` lost to `mail-builder` (33 crates and several quirks in its output); a writer of our own
over `email-encoding` would write what a library does. `rand_distr` lost to plain `rand`, as it can
switch to the platform's floating-point functions unseen.

### The oracle

[Testing](TESTING.md) (The oracle); the C# configuration is in
[`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md) (The C# of `oracle/`). Test-only: the program is built
by `just oracle` and run by `zganda-testkit`'s slow test, and never reaches the application.

| Library or tool | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| MimeKit | 5.0.0, 2026-11-10 | `oracle/` only | none | in `oracle/` | Added: a locked restore against content hashes, from nuget.org alone, with the NuGet audit |
| The .NET SDK | 11.0.100 | Building and running `oracle/` | none | in `mise.toml`, `lazy`, repeated in `oracle/global.json` and held equal by `just versions` | Added |
| The .NET project's analyser packages and CSharpier | as that project pins them | `oracle/` only | none | in `oracle/` | Added |

Go's standard library and Python's `email` lost to MimeKit: neither lists the defects it read
past, and Python's usual way of loading corrupted the decoded lengths. GMime through FFI would
bring `unsafe` and a binding last released in 2021; Dovecot's parser gives encoded sizes only.

### The test servers' images

[Testing](TESTING.md) (The servers). Each image is written once, as `name:tag@sha256:digest`, in
`servers/compose.yaml` or in `servers/james/Containerfile` or `servers/postfix/Containerfile`, with
the full `major.minor.patch` tag where the image publishes one. Every image is native on arm64,
except the published one of James, which only holds files (see its row). Renovate moves each tag and
digest. An image waits three days after its release before it is pinned, as a crate does, with one
exception: an image the developer publishes (`ghcr.io/divbast/*`, which is Baikal's) is pinned when
it is published, and `renovate.json` gives `ghcr.io/divbast/**` a minimum release age of 0 days.

| Image | Tag judged | For | Rejected beside it |
| --- | --- | --- | --- |
| `stalwartlabs/stalwart` | 1.2.3 (1.2.4 was too young) | The reference server, and the second one that holds the million-message account | |
| `ghcr.io/stalwartlabs/cli` | 2.0.1 | Applying Stalwart's set-up plan, which states the whole set-up in one file | The same changes as JMAP calls from the script: they work, but read as a sequence of calls |
| `ghcr.io/cyrusimap/cyrus-docker-test-server` | `latest`, by digest; it reports 3.13.8-650 | JMAP, IMAP, DAV and ManageSieve from a second code base. A development build, so only its digest says which | An image of a Cyrus release built by us: a long build and one more image to keep |
| `apache/james`, the `memory` application | 3.9.1 | The Java files of James, copied out by `servers/james/Containerfile` and never run. It is published for amd64 only | The published image run under emulation; a release archive, which does not exist for this application |
| `eclipse-temurin`, a Java 21 runtime | 21.0.13.1_2-jre | What our James image runs on, natively | |
| `dovecot/dovecot` | 2.4.5 | The most deployed IMAP server, with submission and ManageSieve | mox: strict and fast; kept for a later stage to weigh |
| `alpine` with its `postfix` package | 3.25.0; the package was 3.11.8 when built | Postfix in front of Dovecot, built by `servers/postfix/Containerfile`: submission with Dovecot's accounts, delivery to Dovecot over LMTP, the rest relayed to the sink, as on a real mail server. The package is not pinned: it is the one Alpine's release carries at build time, which Alpine replaces for a point release, and the seed records the release Postfix reports | `boky/postfix` and `juanluisbaptiste/postfix`: relays to an outside host, set up by environment variables and their own generated configuration; Debian's package, `trixie`'s 3.10, older and a larger image; docker-mailserver: a whole mail system with its own Dovecot |
| `axllent/mailpit` | 1.34.1 | The sink: every server's one route for outgoing mail, with an interface to ask what arrived | A server that discards mail: nothing to check |
| `ghcr.io/kozea/radicale` | 3.9.3 | A DAV server that shares no code with the others | Xandikos: one user, and a password only with its own certificate |
| `ghcr.io/divbast/baikal` | 0.13.0 | The sabre/dav family, which many hosted services run. Plain HTTP only | Nextcloud: 2.1 GB, and it refused parallel writes |
| `ghcr.io/shopify/toxiproxy` | 2.13.0 | Cutting an exchange at a chosen byte | mitmproxy: cuts only between whole HTTP messages and cannot see STARTTLS |

Also rejected: `testcontainers`, which brings `bollard`, `tokio` and the banned `ring`; the CI
runner's service containers, which cannot build our own images and would state each server's start a
second time, apart from the recipes; SOGo, DAViCal and Davis, which add no code base the other
servers lack; Podman, since one engine, OrbStack on the Mac and the runner's own on Linux, is
enough. The programs the checks run on the host are `curl`, which speaks IMAP, SMTP and WebDAV for
them, and OpenSSL, which makes the test certificates (`docs/PLATFORMS.md`).

### The generator and the oracle on Linux amd64 and Windows

Both machines tried are arm64, so nothing below was run. "Not read" is checked at the
dependency's first use on that platform, and the result written here.

| Dependency | x64 Linux | Windows |
| --- | --- | --- |
| `mail-builder` | Its CI runs there | No statement; pure Rust with `unsafe` forbidden, and no platform code with its host-name feature off |
| `encodify` | Runs in `mail-builder`'s CI | Not read; it has `unsafe` code, so it is read before Windows joins the gate (stage 62) |
| `rand`, `rand_pcg`, `rand_core` | Not read | `rand_pcg`'s CI has a Windows job; `rand` not read |
| `mailparse` | Not read | Not read |
| `cargo-insta` | A published binary | A published x64 binary; none for arm64 |
| The .NET SDK, MimeKit, the analysers and CSharpier | The SDK is published for it; the rest is managed code that runs wherever the SDK does | The same |

The gate on x64 Linux checks the generator's bytes there against the pinned output.

### The domain's libraries on Linux amd64 and Windows

Every library of `zganda-domain` is pure Rust, with no platform code of its own in the features
used. The gate runs them on x64 Linux. What each says of x64 Linux and Windows is not read; it is
read at stages 36 and 62.

### The models' libraries on Linux amd64 and Windows

`lru` and `indexmap` are pure Rust, with no platform code of their own in the features used. Both
were built into the program measured on the Linux amd64 desktop. On Windows what each says is not
read; it is read when Windows joins the gate (stage 62).

### The data directory's library on Linux amd64 and Windows

On Linux amd64 `dirs` runs the same code as on arm64. On Windows it calls `SHGetKnownFolderPath`
through `windows-sys`; its repository makes no statement of the platforms it supports. It was built
on neither.

### The store's libraries on Linux amd64 and Windows

`rusqlite` with `bundled` compiles SQLite with the C compiler CXX-Qt already needs; its README
names `bundled` as the route on Windows, where no system SQLite exists, and the build there uses
MSVC. `icu_collator`, `hashlink` and the two iterator crates are pure Rust. `sqlfluff` is a tool of
the gate alone, run on the host and in CI and never shipped; its documentation lists Windows among
its platforms, not read. Linux amd64 builds every one of them as the arm64 machines do: the store
was built and measured on the Linux amd64 desktop. Nothing here was built on Windows, and
what each says of Windows beyond the above is not read; it is read when Windows joins the gate
(stage 62).

### On Windows

Windows is not reached yet ([`PLATFORMS.md`](PLATFORMS.md)). What each test tool's own
documentation, or failing that its own CI, says about Windows, read on 2026-12-09:

| Tool | What it claims | Where |
| --- | --- | --- |
| `proptest`, `proptest-state-machine` | No platform statement. The source handles Windows paths when it saves failing cases; CI runs on Ubuntu only | `src/test_runner/failure_persistence/file.rs` in the crate; `.github/workflows/rust.yml` in `proptest-rs/proptest` |
| `insta` | No platform statement in its README; CI tests on `windows-latest` | `.github/workflows/tests.yml` in `mitsuhiko/insta` |
| `trybuild` | No platform statement; CI runs `cargo test` on Windows. Its coloured diff is left out on Windows | `.github/workflows/ci.yml` (job `xplat`) and `src/diff.rs` in the crate |
| `tempfile` | Windows is a supported platform | README, "Supported Platforms" |
| `libtest-mimic` | No platform statement; CI runs on Ubuntu only | `.github/workflows/ci.yml` in `LukasKalbertodt/libtest-mimic` |
| `shuttle` | No platform statement; CI runs on Ubuntu only | `.github/workflows/tests.yml` in `awslabs/shuttle` |
| `criterion` | No platform statement; CI runs on Ubuntu only | `.github/workflows/ci.yaml` in `criterion-rs/criterion.rs` |
| `gungraun` | Cannot run on Windows (it needs Valgrind or Linux `perf`) | README, "When not to use Gungraun" |
| `cargo-fuzz`, `libfuzzer-sys` | The two disagree. cargo-fuzz's README: Unix-like systems only, not Windows. The Rust Fuzz Book: Windows works, through MSVC's AddressSanitizer | cargo-fuzz 0.13.2 README; <https://rust-fuzz.github.io/book/cargo-fuzz/setup.html> |
| `cargo-llvm-cov` | `x86_64-pc-windows-msvc`, `i686-pc-windows-msvc` and `{x86_64,aarch64}-pc-windows-gnullvm` work; `aarch64-pc-windows-msvc` and `x86_64-pc-windows-gnu` do not with the default setup | README, "Platform Support" |
| `cargo-mutants` | No platform statement in its book; CI tests on `windows-latest`. It does not read `cfg`, so a function compiled only for another platform is reported as missed | `.github/workflows/tests.yml` in the crate; book, "Limitations" |
| `turmoil` | No platform statement; CI runs on Ubuntu only | `.github/workflows/rust.yml` in the crate |
| Qt Quick Test, `QAbstractItemModelTester` | Parts of Qt, which supports Windows 10 and 11 on x86_64 and Windows on Arm on ARM64 | `qtdoc/doc/src/platforms/supported-platforms.qdocinc` in `references/ref-docs/qt` |

"In the crate" means the published crate's source under `~/.cargo/registry/src/`; a repository
named means its default branch on GitHub.

## Pitfalls

Each was met on a trial build or a build of this repository. The stage that meets one puts any
grant it needs to the developer.

1. **`rest_pattern_accessible_field` and `unneeded_field_pattern` contradict each other** on
   any struct pattern that leaves a field out: `{ a, .. }` fires the first and `{ a, b: _ }` the
   second. The second is off ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md)), so a field left out
   is written `b: _`.
2. **`variant_size_differences` fires on an error `enum` with one wide payload.**
3. **A test that returns `Result` reports a failure without the line it happened on.** Return `()`
   and unwrap.
4. **`dead_code_pub_in_binary` fires on a library's unit-test build** when no test uses a public
   item: one unit test that does, or `[lib] test = false`.
5. **`jiff`'s clock entries name functions that exist only when a crate enables `std`.** The
   runtime does, so in a build of the workspace, which is what the gate lints, the entries name real
   paths. Linted alone, a pure crate that uses `jiff` is warned that they cannot be found.
6. **The `tokio-console` build needs `--cfg tokio_unstable`,** a build-wide switch. Its stage
   reports what the lint table says under it.
7. **`proptest-state-machine` turns `proptest`'s default features on** (`fork`, `timeout`,
   `bit-set`), whatever `proptest`'s own entry says. `fork` and `timeout` start processes and
   threads, and every case reads `PROPTEST_*` variables.
8. **`trybuild`'s `wip/` carries its own `.gitignore`,** so `git status` never shows the output a
   failing case wrote ([`TESTING.md`](TESTING.md), A compile-fail case).
9. **`gungraun`'s `main!` calls `std::env::args`,** which the pure crates ban in every target.
   This is one reason the benchmarks live in `zganda-bench` and not beside the code they
   measure.
10. **`gungraun`'s generated guard trips `significant_drop_tightening` on Linux** only, where the
    benchmark is compiled for Valgrind. `zganda-bench` carries its own copy of the lint table with
    that lint off ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md)).
11. **A stripped benchmark binary makes `gungraun` report 0 instructions while saying `Ok`.**
    `[profile.bench]` sets `strip = "none"`.
12. **`shuttle` brings a second `rand` (0.8 beside `proptest`'s 0.10), a second `getrandom` with
    `rand_core` 0.6, and `rand_pcg` 0.3.1,** all test-only, and depends on `tracing`. `cargo deny`
    reads development dependencies too, so the `deny.toml` edge of `tracing` names every `shuttle*`
    crate that depends on it directly (`shuttle`, `shuttle-engine`, `shuttle-schedulers` and
    `shuttle-std`; `cargo tree -e normal,dev -i tracing --workspace` lists them).
13. **libFuzzer on macOS gets no hint from a comparison of several bytes at once,** such as
    `starts_with(b"zg!")`, which becomes one `bcmp` call. A crash behind one needs a corpus file
    holding the bytes ([`TESTING.md`](TESTING.md), The fuzzer).
14. **`cargo-mutants` mutates function bodies and operators, not method calls.** A test that stops
    checking a call's result shows only when a body mutant then survives.
15. **The pinned nightly's minimal profile has no Clippy.** The fuzz crate is linted with the
    stable toolchain.
16. **`cargo fuzz cmin` renames every input it keeps to the SHA-1 of its content, and drops an
    empty input.** Hand-written seeds therefore live in `fuzz/seeds/<target>/`, which `cmin` never
    shrinks. libFuzzer's `-merge=1` has no way to count a directory as known without copying from
    it, so `just fuzz-min` merges into a scratch directory under `target/`.
17. **cargo-fuzz's `--jobs` makes a run that found a crash exit 0.** `just fuzz` does not use it.
18. **`cargo deny` cannot tell a development dependency from a normal one** in a `wrappers`
    entry, and reads no development dependency's licence unless `[licenses] include-dev = true`.
    `deny.toml` sets `include-dev`, and `just deny` runs a second time with `--exclude-dev` under
    `deny.shipped.toml`, which bans the crates made for tests.
19. **A crate cannot use `zganda-testkit`'s generators for its own types in its unit tests.** The
    unit-test build holds two copies of the crate, one through the test-support crate, and fails
    with a type mismatch. Such a property goes in the crate's integration test, in a module named
    `props`.
20. **A run of one test group makes `cargo insta` call the other group's snapshots
    unreferenced,** and `cargo insta` cannot pass nextest's `--ignore-default-filter`. The
    nextest profile `snapshots` holds both groups. With `--nextest-profile`, `cargo insta` also
    needs `--disable-nextest-doctest`, and it takes no `--locked`, so `just snapshots` builds
    with `--locked` first.
21. **`mail-builder` reads the machine unless told not to:** the host name for a `Message-ID`
    (its default feature), the clock for a missing `Date`, and the clock and the thread for a
    multipart boundary without a `boundary` attribute. A part with a `Content-Transfer-Encoding`
    header is written as given.
22. **`encodify`'s MIME base64 ends every line with CRLF, the last included,** so a caller that
    adds its own line end writes an empty line.
23. **`rand`'s `random_ratio` goes through `f64`** (`Bernoulli::from_ratio`); the generator draws
    a whole number below 1,000 instead.
24. **Cargo's `unused_dependencies` reports only in the release build** (`just build-release`),
    and Clippy says nothing of a `disallowed-*` entry whose crate is not a dependency. Together
    they let the pure crates' `clippy.toml` name `serde` without the crates depending on it.
25. **`gungraun`'s `config` on `#[library_benchmark]` generates a function that trips
    `unnecessary_wraps` and `unreachable_pub`.** The limit sits on the
    `library_benchmark_group!` instead.
26. **`cargo-mutants` copies the whole tree for each build, ignored files included,** unless
    `gitignore = true` (`.cargo/mutants.toml`): `build/` and `references/` are gigabytes. With
    warnings denied, every mutant fails to build, counts as unviable, and the run exits 0.
27. **MSBuild drops a file silently when an XML comment in it holds `--`** (`NETSDK1241`, an
    empty `TargetFramework`). NuGet writes `packages.lock.json` without a final newline, which
    `just fmt` adds after a deliberate re-lock; a locked restore reads either.
28. **MimeKit checks nothing unless a compliance logger is set,** and gives
    `DateTimeOffset.MinValue` for a `Date` it cannot read; the oracle writes `null` for it.
29. **Renovate's mise manager skips `dotnet`** (an unsupported datasource). A custom manager in
    `renovate.json` reads its version from `mise.toml`, grouped with `oracle/global.json`.
30. **`file-rotate` panics when the folder is not as it expects,** which here ends the program. It
    lists the older files once, when it is made, and asserts at each rotation that they are still
    there; and it takes a name such as `zganda.log.01` or `zganda.log.1.gz` for one of its own. The
    log's folder is one the user can open. So `zganda_runtime::log` makes the rotating writer anew
    for each swap, after checking that every name it would take is exactly one it gives. Its size
    limit that keeps lines whole (`BytesSurpassed`) also lets each file pass the limit by a line, so
    the size is checked before the line is written, and the limit is ours.

## The shell's libraries

`zganda-shell` builds against the Qt and the KDE libraries that [`platform.toml`](../platform.toml)
pins: static variants of `zganda-platform` on macOS and Windows, KDE's Flatpak SDK with shared
libraries on Linux. `just platform` fetches them. On macOS and Windows the CMake project
[`crates/shell/probe/`](../crates/shell/probe/CMakeLists.txt) names what is linked, and on Linux
[`crates/shell/build.rs`](../crates/shell/build.rs) does.

### The tools that fetch and link them

| Tool | Version judged | May be used by | Status |
| --- | --- | --- | --- |
| `oras` | 1.5.0 | `tools/platform.ts`, to read a variant's OCI index and download its layers | in `mise.toml` |
| `gh`, GitHub's command line | 2.108.0 | `tools/platform.ts`, to verify the provenance of a variant's index (`gh attestation verify`) | in `mise.toml` |
| KDE's Flatpak SDK, `org.kde.Sdk` | branch 6.12 | Every build and test on Linux, which runs inside it: GCC, Qt and the KDE libraries | in `platform.toml`, pinned by commit for each architecture |
| `lld`, from Flatpak's LLVM extension `org.freedesktop.Sdk.Extension.llvm23` | branch 26.08 | The links of the Linux builds: the SDK has only GNU `ld.bfd`, with which CXX-Qt's objects do not link on arm64. Nothing else of the extension is used | in `platform.toml`, pinned by commit for each architecture |
| CMake and Ninja | 4.5.1 and 1.13.2 | The shell's build script, to configure the probe and build the object that imports KDE's plugins. They build no library and no program | in `mise.toml` |
| `zganda-fileapi`, in `build-support/fileapi` | A copy of the crate in `zganda-platform`'s example program (MPL-2.0) | The shell's build script, to read from CMake's file API what a target links and compiles with | a workspace member |

### Qt modules

| Module | Purpose |
| --- | --- |
| Qt Core | The event loop, strings, the application object's base |
| Qt GUI | `QGuiApplication`, windows and the platform plugin |
| Qt Widgets | `QApplication` and `QStyle`: the desktop Qt Quick style paints with the Breeze `QStyle`, which needs a widgets application object |
| Qt QML | The QML engine, the shell's QML module and its translation context |
| Qt Quick | The scene the window's QML draws into |
| Qt Quick Controls 2 | The controls Kirigami builds on, drawn by the desktop style |
| Qt QML Integration | Headers only: `KI18nQml`'s header includes `qqmlintegration.h`; nothing is linked |
| Qt Quick Test | The interface tests. Loading it enables the QML debugger, which the window must not do, so the shipped program never links it: on Linux it is linked into `zganda-test-qml` alone, and where Qt is static only with the feature `testing` |
| Qt Network, Qt SVG | Linked where Qt is static: what the modules above and the SVG image and icon plugins need |
| Qt Test | `QAbstractItemModelTester` and `QSignalSpy`, declared from Rust: linked, and its headers made system headers, only with the feature `testing`, so that the shipped program does not link it |
| Qt QML Models | Not linked: the shell's QML module declares its dependency on `QtQml.Models`, which registers `QAbstractListModel`, so that `qmllint` resolves the item models' base type |

### KDE libraries

Linked by the shell, and called from Rust through `src/kde.rs`:

| Library | Purpose |
| --- | --- |
| KIconThemes | Chooses the icon theme before the application object exists |
| KColorScheme | The colour-scheme manager, so the window follows the system's light or dark scheme |
| KI18n | The translation domain: every string the user reads goes through it (rule 9) |
| KI18nQml | KDE's translation context for each QML engine, for `i18n()` in QML |

Reached from QML or as plug-ins. They are linked into the program where the libraries are static,
and loaded as it runs on Linux:

| Library | Purpose |
| --- | --- |
| Kirigami | The interface's components, used before any of our own |
| Kirigami Addons | Components Kirigami lacks (forms, dialogs), used before any of our own |
| qqc2-desktop-style | The Qt Quick Controls style that paints with the desktop's `QStyle` |
| Breeze | The `QStyle` plug-in the desktop style paints with |
| Breeze Icons | The icon theme |
| Sonnet | Spell checking; the desktop style's text fields load its QML module |
| KConfig, KCoreAddons, KGuiAddons, KWidgetsAddons, KArchive, KCrash, KWindowSystem | What the libraries above require: KArchive for KIconThemes, KCrash for Kirigami Addons, and so on |

Decided, first used by the application shell:

| Library | Purpose | Version judged | Its first user adds |
| --- | --- | --- | --- |
| KItemModels | Proxy models that Kirigami Addons' shortcut editor and tree parts, and `kirigami-app-components`, import | KDE Frameworks 6.32.0, 2027-01-02 | The package `KF6ItemModels` found and linked on macOS and Windows, where `zganda-platform`'s variants carry it; on Linux it is in KDE's Flatpak SDK. The imports under `qmllint` and the QML compiler |
| `kirigami-app-components` | Actions declared once in QML, the command palette, the shortcut editor and the settings pages ([`INTERFACE-PRINCIPLES.md`](INTERFACE-PRINCIPLES.md), Components) | 1.1.1 of 2026-10-06, judged 2027-01-02; used at the commit of its main branch that `zganda-platform` pins, which holds two fixes to the palette that no release has | The package `KF6KirigamiAppComponents`. On Linux a build step of its own, since the SDK does not carry the library, pinned in `platform.toml` to the same commit as the platform's, so that every platform runs one source, but for a patch that Linux alone has ([`PLATFORMS.md`](PLATFORMS.md), Linux). The imports under `qmllint` and the QML compiler. A look at the palette and the editor with the keyboard alone |

Not chosen: Kirigami Addons' application class, whose actions live in a C++ subclass and whose
editor records no bare letter; and Kirigami's parts assembled by us, 600 to 1,000 lines with a
C++ bridge to KDE's key recorder.

## How a later stage records what it adopts

1. Its SPEC surveys existing crates for each need and judges each candidate by the criteria
   above. The developer approves each direct dependency on its own.
2. The adopted library gets a row in its area's table, in the same form: the version judged and
   its date, the crates that may use it, the features, the status, and what its first user adds.
   A library of a new area gets a new table, linked to that area's strategy file if one exists.
   A decision to write our own instead is a row too, with "our own" as the version.
3. The strongest alternative and why it lost go in the strategy file's "Not used" section, or,
   for an area with no strategy file, in one line under the table.
4. When the library enters a manifest, its status becomes "in the lock", and what its row says
   its first user adds is done in the same pull request: the `deny.toml` edge, the grant put to
   the developer, the planted violation recorded in [`TESTING.md`](TESTING.md)'s or
   [`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md)'s verification log. A pitfall met on the way is
   added above.
