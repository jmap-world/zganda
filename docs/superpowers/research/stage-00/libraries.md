# Foundational libraries: survey for `docs/DEPENDENCIES.md`

Research for stage 6.0 Foundation, written 2026-12-07. Nothing here is adopted: rule 3 has the
owner approve every direct dependency. Everything was read without installing anything.

## How the figures were obtained (read this first)

- **Versions, dates, licences, release counts, owners, MSRV**: crates.io API
  (`/api/v1/crates/<name>` and `/owners`), fetched today. "Releases (12 m)" counts non-yanked
  releases since 2025-12-07. These are **verified today**.
- **Transitive dependencies**: no Rust toolchain is installed on this machine, so I wrote a
  resolver over the crates.io sparse index (`index.crates.io`) that follows semver requirements,
  default and listed features, optional dependencies, and `cfg(...)` target tables, for three
  targets: `x86_64-unknown-linux-gnu` (L), `aarch64-apple-darwin` (M), `aarch64-pc-windows-msvc`
  (W). Counts are distinct crates excluding the crate itself, including build-time and
  proc-macro crates, excluding dev-dependencies. **They are approximations**: Cargo's real
  resolver unifies features across the whole workspace and may pick different versions. They
  must be confirmed with `cargo tree -e normal,build` on the first build (see §3).
- **`unsafe`**: cargo-geiger needs a toolchain, so I downloaded each crate's published `.crate`
  (into an untrusted scratch directory) and counted the token `unsafe` in `.rs` files outside
  `tests/`, `benches/`, `examples/`, with `//` comments stripped. This counts blocks, functions,
  impls and traits alike and is **a rough proxy, not a geiger report**. I also record whether
  the crate root says `#![forbid(unsafe_code)]`.
- **Advisories**: the RustSec advisory database (`rustsec/advisory-db`, `crates/<name>/`),
  read today.
- "Verified" below means I read the primary source today; "recalled" means from memory and not
  re-checked.

Licence compatibility with GPL-3.0-only: every licence met below (MIT, Apache-2.0, ISC, BSD-2/3,
Zlib, Unlicense-or-MIT, Unicode-3.0, CC0, 0BSD, CDLA-Permissive-2.0, MPL-2.0, LGPL-2.0-or-later)
is compatible with GPL-3.0 when the combined work is distributed under GPL-3.0. Apache-2.0 is
compatible with GPLv3 (not GPLv2), which is fine here. MPL-2.0 (`imbl`) is compatible through its
secondary-licence clause. No candidate is GPL-incompatible. `cargo deny`'s licence list must
still name each one, since the gate enforces it over the whole graph.

---

## 1. Recommendation table

One row per decision. "Crates" names which of the project's crates may take it without breaking
§6 (D = domain, S = session, St = store, B = backend, P = protocol crates, E = engine,
R = runtime, Br = bridge, C = cli). "Nothing" is a recommendation.

### Rust

| # | Decision | Recommended | Version, date | Crates | Why, in one line |
| --- | --- | --- | --- | --- | --- |
| 1 | Error types in every library crate | `thiserror` | 2.0.21, 2026-09-23 | all | Proc-macro only, no run-time code, `no_std`, generates exactly the closed `enum` + `std::error::Error` impl §16 asks for. |
| 2 | Error reporting in binaries | **nothing** (std) | — | C, Br | The core yields codes, so the CLI turns codes into words itself; `anyhow` would re-introduce stringly errors. |
| 3 | Diagnostics facade | `tracing` (with `tracing-core`) | 0.1.44, 2025-12-18 | all (D and S: owner's choice, §5) | Structured fields, spans per account/task, no I/O and no clock in the facade, zero cost when statically disabled. |
| 4 | Subscriber and sinks | `tracing-subscriber` (`fmt`, `registry`; `env-filter` optional) | 0.3.23, 2026-03-13 | R, C, Br | The only composition point; GUI sink forwards to Qt's logger through `cxx-qt-lib`'s `qt_message_output`, CLI writes to stderr. |
| 5 | Capturing crates that use `log` | `tracing-log` through `tracing-subscriber`'s default feature | 0.2.0, 2023-10-25 | R | rustls, jiff, reqwest's stack emit `log` records; this bridges them without a direct dependency. |
| 6 | Secrets in memory | `secrecy` (pulls `zeroize`) | 0.10.3, 2024-10-09 | D, E, P, R | `SecretString`/`SecretBox` print `[REDACTED]`, zeroise on drop, forbid `unsafe`, one dependency. |
| 7 | Redacting private data in `Debug` | `veil` without its `toggle` feature, *or* hand-written `Debug` (owner) | 0.3.0, 2025-12-22 | D, S, St, E, P | A derive that masks fields marked private; without `toggle` it reads no environment. |
| 8 | Serialisation framework | `serde` + `serde_json` | 1.0.229 (2026-07-18), 1.0.154 (2026-10-11) | P (and R for any file format) | The settled choice; nothing displaces it in late 2026. Not in D: no wire format above a backend. |
| 9 | Configuration file format | **nothing yet**; `toml` when a file is needed | 1.2.3, 2026-11-25 | R, C | Settings are local-only data in the store (§8); no file format exists until a stage asks for one. |
| 10 | Time | `jiff` | 1.1.0, 2026-12-02 (1.0.0 on 2026-11-15) | D, S (no default features), all others | 1.0 with an indefinite stability promise; Temporal-style types; system tzdb on Unix, bundled on Windows; `now()` only exists with `std`. `chrono` was declared unmaintained on 2026-09-14. |
| 11 | Collation, normalisation, case folding | ICU4X: `icu_collator`, `icu_normalizer`, `icu_casemap` (compiled data) | 2.4.1 (2026-12-03) / 2.4.0 (2026-10-22) | St (collator), D (normaliser, case map) | The store sorts views (§9), so locale collation must be in Rust, not Qt; ICU4X is already in the graph through `url`/`idna`. |
| 12 | Text segmentation | `icu_segmenter`, deferred to the search stage | 2.4.0, 2026-10-22 | St | Word breaking for CJK/Thai needs dictionaries/LSTM data that unicode-rs crates lack. |
| 13 | Dates, numbers, plurals for display | **Qt** (`QLocale`, `tr()` with `%n`) | Qt 6.12 | ui | The core yields codes with typed parameters; the interface owns words (§16). |
| 14 | URLs and IDNA | `url` (brings `idna` 1.1.0) | 2.5.9, 2026-11-20 | P, D (if addresses are validated there) | WHATWG URL and UTS 46; maintained by servo; patched RUSTSEC-2026-0592. |
| 15 | Charset decoding | `encoding_rs` (confirmed by the MIME stage) | 0.8.44, 2026-10-30 | P, MIME crate | Firefox's decoder; the only complete WHATWG Encoding implementation. |
| 16 | Local identifiers | **nothing**: hand-written newtypes over `NonZeroU64`/`i64` | — | D | Store assigns them (§7); no UUID or ULID is needed, and generating either needs randomness or a clock. |
| 17 | Newtype, builder, enum helpers | **nothing** at the foundation (`derive_more`, `strum`, `bitflags` when a stage shows a need) | — | — | P3 newtypes are short and private; builders and enum reflection are not yet needed. |
| 18 | Maps and sets | std `BTreeMap`/`BTreeSet`; `indexmap` where order of insertion matters; a fixed hasher (`rustc-hash` or `foldhash::fast::FixedState`) where a hash map is needed in D/S | 2.14.2 (2026-09-05); 2.1.4 (2026-12-04) | all | std's `HashMap::new()` seeds from OS randomness and iterates in a random order, which breaks "same messages, same state and effects" in S. |
| 19 | Small vectors, persistent maps, compact strings, interning, slot maps, bitmaps | **nothing** (premature) | — | — | Decide in the store/live-views stage with the million-message benchmark, not before. |
| 20 | Byte strings for protocol text | `bstr` (owner; protocol stages confirm) | 1.14.0, 2026-11-18 | P, MIME crate | Mail headers and IMAP are bytes that are mostly ASCII; avoids home-made byte-string helpers. |
| 21 | Channels between synchronous threads | std `sync::mpsc::sync_channel` | Rust std | R, St | crossbeam's implementation has been std's since Rust 1.67; bounded, `try_send`, multi-producer. |
| 22 | Channels across the async/sync boundary | `tokio::sync` (feature `sync` only, no runtime) | tokio 1.54.1, 2026-10-21 | St, E, R | Runtime-agnostic per its docs; `blocking_send`/`blocking_recv` on the sync side; Tokio is already accepted. |
| 23 | Locks | std `Mutex`/`RwLock`/`OnceLock`/`LazyLock` | Rust std | all but D, S | Futex-based since 1.62 (recalled); panic=abort makes poisoning moot; `parking_lot` adds 105 `unsafe` for little. |
| 24 | Task ownership and cancellation | `tokio-util` (`CancellationToken`, `TaskTracker`) + `tokio::task::JoinSet` | 0.7.20, 2026-10-09 | E, P | Gives every task an owner that stops and waits for it (P12, §15). |
| 25 | Future combinators | **nothing**; `futures-util` only if a protocol needs `Stream` combinators | 0.3.34, 2026-08-11 | E, P | Avoid the `futures` façade (15 crates, includes an executor crate). |
| 26 | Data parallelism | **nothing** (no `rayon`) | — | — | Rayon's global pool is a hidden thread pool with no owner in §15. |
| 27 | TLS | `rustls` with the default `aws-lc-rs` provider | 0.23.48, 2026-12-03 | P (E if it dials) | Default; prefers X25519MLKEM768 regardless of features since 0.23.48; ring provider deprecated in the same release. |
| 28 | Certificate verification | `rustls-platform-verifier` | 0.7.1, 2026-09-24 | P | OS trust decisions and revocation on Windows/macOS, enterprise CAs, system bundle on Linux; reqwest's default. |
| 29 | Hashes, randomness, constant time | `getrandom` where randomness is needed; digests through `aws-lc-rs` (already present) or `sha2` when a stage needs one; `subtle` only for comparing secrets | 0.4.3 (2026-06-17); 0.11.3 (2026-11-30); 2.6.1 (2024-06-24) | E, P (never D, S) | One crypto family in the graph; randomness stays in effectful crates. |
| 30 | HTTP client | `reqwest` (owner's choice against `hyper` + `hyper-util`) | 0.13.5, 2026-09-08 | P | Connection pool, redirects, proxies, timeouts, HTTP/2, rustls + platform verifier by default; custom methods for WebDAV. |
| 31 | SQLite access | `rusqlite` with `bundled` | 0.43.0, 2026-11-15 (bundles SQLite 3.54.1) | St only | Synchronous, thin, FTS5 compiled in, custom collations (`collation` feature) for ICU4X. |
| 32 | Schema migrations | `rusqlite_migration` (owner's choice against hand-numbered) | 2.9.0, 2026-11-23 | St | Uses `user_version`, refuses a database newer than the code (`DatabaseTooFarAhead`), contains no `unsafe`, 9 crates (all from rusqlite). |
| 33 | Command-line parsing | `clap` with `derive` (owner's choice against `lexopt`) | 4.6.10, 2026-11-24 | C | Help, completions, subcommands and error text for a CLI that grows a subcommand per capability (rule 15). |
| 34 | Platform directories | `directories` (`ProjectDirs`) | 6.0.0, 2025-01-12 | R, C (behind the paths port) | Platform conventions (XDG, `~/Library/Application Support`, Known Folders); the CLI has no `QStandardPaths`. |
| 35 | Credential store (only what exists) | `keyring-core` 1.x with per-platform store crates (stage 16 decides) | 1.1.0, 2026-11-20 | R / an adapter crate | The maintained successor layout of `keyring`; the Linux Secret Service store pulls `zbus` (≈100 crates, own threads). |
| 36 | Temporary and atomically replaced files | `tempfile` (`NamedTempFile::persist`) | 3.27.0, 2026-03-11 | St, tests | Write-then-rename for blob files (§8) without our own temp-name logic. |
| 37 | Encodings (base64 etc.) | `base64` with `default-features = false, features = ["std"]`, or `data-encoding` (owner) | 0.23.1 (2026-08-04) / 2.11.1 (2026-08-03) | P, MIME crate | JMAP blob ids, MIME, OAuth; base64 now enables a `simd-unsafe` feature by default. |
| 38 | Single instance / talking to the running process | `interprocess` local sockets (stage 15 decides) | 2.4.11, 2026-11-30 | R, C | §20 requires a CLI call to reach a running instance; named pipes and Unix sockets in one API. |

### C++ and Qt

| # | Decision | Recommended | Version | Why, in one line |
| --- | --- | --- | --- | --- |
| C1 | Qt modules at stage 0 | Core, Gui, Widgets, Test | 6.12.0 (2026-09-30, LTS) | Enough for one window, one bridge object and `QAbstractItemModelTester`. |
| C2 | Qt modules added later | LinguistTools (stage 10), Svg (when icons arrive), PrintSupport (stage 58), DBus only if a desktop stage calls it directly | 6.12 | Each enters with the stage that needs it. |
| C3 | Qt modules left out on purpose | Network, NetworkAuth, Sql, Concurrent, Xml, Qml/Quick, WebSockets, HttpServer | — | The Rust core owns network, storage and concurrency; QtSql would also bring a second SQLite into the process. |
| C4 | KDE Frameworks | **none at stage 0**; candidates per need listed in §2.15 | KF 6.32 (vcpkg) | §14: adopt when a need arrives, after it builds on all three platforms; KDE's own CI covers Linux, FreeBSD, Windows x64 and Android, not macOS or Windows arm64. |
| C5 | Other C++ libraries | **none**: Qt and the C++ standard library | — | A thin Widgets layer formats with `QString::arg`/`tr()`, logs with `QLoggingCategory`, owns objects by Qt parentage. |

---

## 2. Alternatives

### 2.1 Errors

| Crate | Version, date | Licence | Deps L/M/W | `unsafe` | Releases 12 m, owners | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| **thiserror** | 2.0.21, 2026-09-23 | MIT OR Apache-2.0 | 5/5/5 (all proc-macro: `thiserror-impl`, `syn`, `quote`, `proc-macro2`, `unicode-ident`) | 0 in runtime crate, 1 token in the macro crate | 4, dtolnay | `no_std` since 2.0. Usable in every crate. |
| snafu | 0.9.2, 2026-07-21 | MIT OR Apache-2.0 | 6/6/6 | 0 | 3, shepmaster | Context selectors encourage one variant per failure site; heavier vocabulary; fine fit but a second idiom to teach. |
| derive_more (`error`, `display`, `from`) | 2.1.1, 2025-12-22 | MIT | 10/10/10 | 0, forbids `unsafe` | 1, JelteF | Wins if the project adopts `derive_more` anyway for newtypes (one macro crate instead of two). |
| error-stack | 0.8.0, 2026-07-03 | MIT OR Apache-2.0 | 2/2/2 | 4 | 3, hashintel | Reports with attached context frames; the opposite of a closed per-crate `enum`. Had RUSTSEC-2026-0198 (unsound `frames_mut`, fixed in 0.8.0). |
| anyhow | 1.0.105, 2026-11-23 | MIT OR Apache-2.0 | 0 | 107 | 5, dtolnay | Type-erased errors: exactly the "stringly" errors §16 forbids. Only for build tools/xtasks, if any. RUSTSEC-2026-0190 (unsound `downcast_mut`, fixed 1.0.103). |
| eyre / color-eyre | 0.6.14 (2026-08-11) / 0.6.5 (2025-05-30) | MIT OR Apache-2.0 | 3 / 24 (18 on W) | — | 1 / 0 | Same objection as anyhow; color-eyre is idle. |
| miette | 7.6.0, 2025-04-27 | Apache-2.0 | 7 | — | 0, zkat | Diagnostic rendering for compilers; no release in 19 months; prose-centred. |
| displaydoc | 0.2.7, 2026-07-28 | MIT OR Apache-2.0 | 4 | — | 2 | Display from doc comments; pairs with hand-written `Error` impls; used inside ICU4X. |

Fit with "codes, not words": `thiserror` requires an `#[error("...")]` format per variant (or
`transparent`). That text is the `Display` of a fault for logs and developers, in English; it is
not what the user reads, which the front end builds from the variant and its typed fields. The
project should state this in `DEPENDENCIES.md` so that nobody forwards `to_string()` to the
interface. Clippy's `restriction` group contains `clippy::error_impl_error` and
`clippy::std_instead_of_core` which interact with this; measure on the build.

### 2.2 Logging and diagnostics

| Crate | Version, date | Licence | Deps L/M/W | `unsafe` | Releases 12 m |
| --- | --- | --- | --- | --- | --- |
| **tracing** | 0.1.44, 2025-12-18 | MIT | 8/8/8 (incl. the `attributes` proc-macro; fewer with `default-features = false`) | 7 (+28 in tracing-core) | 1 |
| tracing-core | 0.1.36, 2025-12-18 | MIT | 1 | 28 | 1 |
| **tracing-subscriber** (default) / with `fmt`+`env-filter` | 0.3.23, 2026-03-13 | MIT | 8/8/10 / 11/11/13 | 27 | 1 |
| tracing-appender | 0.2.5, 2026-04-17 | MIT | 21 | 0 | 1 |
| tracing-log | 0.2.0, 2023-10-25 | MIT | 3 | 1 | 0 (stable, not abandoned) |
| log | 0.4.35, 2026-10-30 | MIT OR Apache-2.0 | 0 | 6 | 6, rust-lang |
| tracing-journald | 0.3.2, 2025-11-26 | MIT | 8 | — | 0 |
| tracing-oslog | 0.3.0, 2025-05-29 | Zlib | 10 | — | 0, one maintainer |
| tracing-etw (Microsoft) | 0.3.0, 2026-10-17 | MIT | 32/29/29 | — | 2 |
| tracing-os-layer | 0.2.1, 2026-08-14 | MIT OR Apache-2.0 | 15/13/46 | — | first published 2026-08-14 |
| secrecy | 0.10.3, 2024-10-09 | Apache-2.0 OR MIT | 1 (`zeroize`) | 0, forbids | 0 (small, finished) |
| zeroize | 1.9.2, 2026-11-17 | Apache-2.0 OR MIT | 0 | 18 | 3, RustCrypto |
| veil | 0.3.0, 2025-12-22 | MIT OR Apache-2.0 | 6 (proc-macro) | 1 token | 1 |
| redact | 0.1.11, 2025-07-16 | MIT/Apache-2.0 | 0 | — | 0 |

- **log versus tracing.** `log` is a flat record facade (level, target, message, key-values
  behind a feature). `tracing` adds spans, which matter here: one tree of tasks per account (§11)
  wants every event inside "account 3, pull mailbox list" without threading that context by hand.
  `tracing` 0.2 has been unreleased since 2020; in 2025 the maintainers moved releases back to the
  0.1 branch (`main`) and said they hope for a breaking release "next year" (issue 3413, verified).
  Treat 0.1 as the long-term line; a 0.2 would be a mechanical migration.
- **Can a pure crate emit events?** Yes, mechanically: the macros consult a global dispatcher
  (`NoSubscriber` until one is installed), register callsites in a global registry once, and do
  no I/O and read no clock; timestamps are added by the subscriber in `runtime`. With
  `tracing`'s `max_level_*`/`release_max_level_*` features, disabled levels compile to nothing;
  otherwise a disabled event costs one relaxed atomic load and a branch (recalled, not
  re-measured). Whether `domain` and `session` *should* emit at all is the owner's (§5): logging
  is output, though it changes no state.
- **Reaching Qt and the platform log.** Qt's default message handler already writes to Apple's
  unified log on macOS, to journald when Qt is built with it on Linux, and to the debugger on
  Windows GUI applications (qtbase `qlogging.cpp`, verified). `cxx-qt-lib` 0.8 (2025-12-18) added
  `QMessageLogContext` and `qt_message_output`, and KDAB published a ~40-line
  `tracing_subscriber::Layer` that forwards events to Qt (verified). So: in the GUI, a layer in
  `bridge` forwards to Qt and inherits Qt's platform sinks and `QT_LOGGING_RULES`; in the CLI,
  `tracing-subscriber::fmt` to stderr. No `tracing-journald`/`-oslog`/`-etw` is needed at first.
  The Qt layer is our own code (no crate exists; I searched); it is small and sits where Qt
  already is.
- **tracing-appender** spawns a writer thread (`non_blocking.rs`, `worker.rs`, verified). If a log
  file is wanted, the runtime must own its `WorkerGuard` and list the thread in §15.
- **Redaction.** `secrecy` covers credentials. For personal data (addresses, subjects, bodies),
  the rule "logs never hold message content" (rule 10) is best enforced by types: domain types
  that hold such data implement `Debug` as a mask and do not implement `Display`. `veil` derives
  that mask per field; without its `toggle` feature it never reads `VEIL_DISABLE_REDACTION`
  (gated by `#[cfg(feature = "toggle")]`, verified in 0.3.0's source). Hand-writing the impls is
  the alternative; rule 3 asks the owner to judge.
- **RUSTSEC-2025-0055**: `tracing-subscriber` < 0.3.20 let logged input inject ANSI escapes.
  Pin ≥ 0.3.20.

### 2.3 Serialisation

| Crate | Version, date | Licence | Deps | `unsafe` | Releases 12 m | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| **serde** / serde_core | 1.0.229, 2026-07-18 | MIT OR Apache-2.0 | 1 / 0 | 2 / 2 | 1 | Settled. `serde_core` (since 1.0.220, 2025-09-13) holds the traits without derive, for faster parallel builds. |
| **serde_json** | 1.0.154, 2026-10-11 | MIT OR Apache-2.0 | 4 (`itoa`, `memchr`, `serde_core`, `zmij`) | 13 | 9 | Settled. |
| sonic-rs | 0.5.12, 2026-11-19 | Apache-2.0 | 24 | — | 6 | SIMD speed for servers; JSON size here is far from a bottleneck. |
| simd-json | 0.19.0, 2026-10-27 | Apache-2.0 OR MIT | 22 | — | 6 | Same; MSRV 1.88; mutates input. |
| facet / facet-json | 0.46.5 (2026-05-26) / 0.46.1; 0.50.0-rc.7 since 2026-08-20 | MIT OR Apache-2.0 | 15 / 26 | — | 35 / 31 | Reflection instead of codegen; pre-1.0, very high churn, "slower than serde" by its own FAQ, soundness reports in 2026. Not displacing serde. |
| miniserde | 0.1.46, 2026-07-18 | MIT OR Apache-2.0 | 7 | — | 3 | JSON only, no enums with data. |
| nanoserde | 0.2.1, 2025-03-22 | MIT OR Apache-2.0 | 1 | — | 0 | Minimal, limited derive. |
| musli | 0.2.1, 2026-10-23 | MIT OR Apache-2.0 | 6 | — | 9 | Interesting design, small ecosystem. |
| serde_with | 3.25.0, 2026-11-19 | MIT OR Apache-2.0 | 11 | — | 9 | Helpers; adopt only if JMAP mapping needs them. |
| postcard | 1.2.0, 2026-11-21 | MIT OR Apache-2.0 | 18/15/15 | — | 4 | Binary format; nothing here needs one. |
| bincode | — | — | — | — | — | RUSTSEC-2025-0141: unmaintained. |
| toml | 1.2.3+spec-1.1.0, 2026-11-25 | MIT OR Apache-2.0 | 6 | 0, forbids | 25, epage | The TOML crate (TOML 1.1 spec); `toml_edit` 0.25.21 if a file must be rewritten preserving comments. `basic-toml` 0.1.10 is idle since 2025-03. |

Where serde must not go: `domain` (§2 anti-goal: no wire format above a backend). The JMAP crate
maps its own wire structs to domain values. Settings live in the store (§8), so there may never
be a TOML file; a headless configuration file is the first plausible one (stage 15).

### 2.4 Time

| Crate | Version, date | Licence | Deps L/M/W | `unsafe` | Releases 12 m | Status |
| --- | --- | --- | --- | --- | --- | --- |
| **jiff** | 1.1.0, 2026-12-02 | Unlicense OR MIT | 1/1/4 (`jiff-core`; on Windows also `jiff-tzdb-platform`, `jiff-tzdb`, `windows-link`) | 79 (+2 in jiff-core) | 34, BurntSushi | 1.0.0 on 2026-11-15 with an indefinite 1.x commitment; 0.2 gets critical fixes for a year. |
| time | 0.3.55, 2026-08-01 | MIT OR Apache-2.0 | 4–5 | 272 | 9, jhpratt | Maintained; no time-zone database (offsets only); RUSTSEC-2026-0009 in its RFC 2822 formatter (fixed 0.3.47). |
| chrono / chrono-tz | 0.4.45 (2026-06-04) / 0.10.4 | MIT OR Apache-2.0 | 3–4 / 6 | 11 | 3 / 0 | **RUSTSEC-2026-0543 (2026-09-14): unmaintained**, recommending jiff or time; its maintainer announced the wind-down in January 2026 (chrono issue 1768, verified). |

- **A new project in late 2026 picks jiff.** It has `Timestamp`, `civil::{Date, Time, DateTime}`,
  `TimeZone`, `ZonedDateTime` (renamed from `Zoned` in 1.0), `Span`/`SignedDuration`, DST-safe
  arithmetic, RFC 3339/RFC 9557 and RFC 2822 formatters (`jiff::fmt::rfc2822`, recalled), and
  `jiff-icu` 1.0.1 to convert to ICU4X types. iCalendar's `DATE-TIME`/`TZID` handling is the
  calendar stage's; jiff's `TimeZoneDatabase::from_dir` and offset-conflict rules exist for
  exactly that case (verified in its docs).
- **Time-zone database.** Default features: Unix reads `/usr/share/zoneinfo`; Windows embeds
  the IANA database through `jiff-tzdb` (feature `tzdb-bundle-platform`, on by default);
  `tzdb-bundle-always` embeds it everywhere (verified, `TimeZoneDatabase` docs). macOS has
  `/usr/share/zoneinfo`. The global `jiff::tz::db()` is lazily loaded and cached: hidden I/O.
- **Pure crates hold timestamps without the clock.** `Timestamp::now()` is
  `#[cfg(feature = "std")]` (verified in 1.1.0 source). `domain` and `session` should depend on
  `jiff` with `default-features = false, features = ["alloc"]`. **But Cargo unifies features**:
  once `engine` enables `std`, the single compiled `jiff` has `now()` and `tz::db()` for every
  crate. The compile-time guard is therefore not enough; `clippy::disallowed_methods` must ban
  `jiff::Timestamp::now`, `jiff::ZonedDateTime::now`, `jiff::tz::TimeZone::system`,
  `jiff::tz::db` in `domain`/`session`, next to the std clock ban §17 already plans.

### 2.5 Unicode and internationalisation

| Crate | Version, date | Licence | Deps | `unsafe` | Releases 12 m |
| --- | --- | --- | --- | --- | --- |
| icu (meta-crate) | 2.4.0, 2026-10-22 | Unicode-3.0 | 60 | — | 4 |
| **icu_collator** | 2.4.1, 2026-12-03 | Unicode-3.0 | 32 | 7 (+228 in `zerovec`) | 7 |
| **icu_normalizer** | 2.4.0 | Unicode-3.0 | 27 | 35 | 3 |
| **icu_casemap** | 2.4.0 | Unicode-3.0 | 26 | 2 | 3 |
| icu_segmenter | 2.4.0 | Unicode-3.0 | 29 | 2 | 4 |
| icu_plurals / icu_datetime | 2.4.0 | Unicode-3.0 | 25 / 39 | — | 3 |
| unicode-normalization | 0.1.26, 2026-10-16 | (MIT OR Apache-2.0) AND Unicode-3.0 | 1 | 5, `deny(unsafe_code)` | 1 |
| unicode-segmentation | 1.13.3, 2026-06-01 | MIT OR Apache-2.0 | 0 | 0 | 2 |
| unicode-width | 0.2.3, 2026-10-28 | MIT OR Apache-2.0 | 0 | — | 1 |
| unicode-bidi | 0.3.18, 2024-12-16 | MIT OR Apache-2.0 | 0 | — | 0 |
| **url** / idna | 2.5.9 (2026-11-20) / 1.1.0 (2025-08-21) | MIT OR Apache-2.0 | 32 / 29 | 1 / 16 | 2 / 0 |
| **encoding_rs** | 0.8.44, 2026-10-30 | (Apache-2.0 OR MIT) AND BSD-3-Clause | 6/5/5 | 180 (SIMD) | 5, hsivonen |
| charset | 0.1.5, 2024-07-21 | Apache-2.0 OR MIT | 8 | — | 0 |
| email_address | 0.2.10, 2026-11-16 | MIT OR Apache-2.0 | 2 | — | 1 |

ICU4X releases: 2.2.0 on 2026-04-01 (CLDR 48.2, TZDB 2026a), now 2.4.x (verified on GitHub
releases and crates.io). Most of each ICU4X dependency count is shared: `zerovec`, `yoke`,
`zerofrom`, `tinystr`, `icu_provider`, `icu_locale_core` and their derive macros.

Where each belongs:

- **Collation in the store.** Live views sort in the store (§9) and no Qt proxy may sort a
  store-backed list, so `QCollator` cannot sort the message list by sender or subject. The store
  registers an ICU4X collator with SQLite through `rusqlite`'s `collation` feature (verified the
  feature exists in 0.43.0), or keeps a collation key column. ICU4X is the only maintained Rust
  implementation of UCA with CLDR tailorings; unicode-rs has no collator.
- **Normalisation and case folding in the domain**, for comparing addresses, keywords and
  mailbox names, and for search folding later. Either ICU4X or unicode-normalization works;
  ICU4X wins because `url → idna → idna_adapter → icu_normalizer` puts it in the graph anyway
  (resolver output: `idna` 1.1.0 depends on `icu_normalizer`, `icu_properties`).
- **Segmentation** for full-text search (stage 30): `icu_segmenter` handles CJK and Thai, which
  SQLite FTS5's `unicode61` tokenizer does not.
- **Formatting for the user** (dates, numbers, plurals, lists): Qt in the interface; the core
  never produces words. `icu_datetime`/`icu_plurals` stay out of the core.
- **Bidi and width**: Qt's text engine owns layout; the core needs neither.
- **IDNA and internationalised addresses**: `idna` (UTS 46) via `url` for host names; RFC 6531/6532
  address parsing belongs to the MIME stage (out of my scope).
- **Charsets**: `encoding_rs` implements the WHATWG Encoding Standard, which maps labels the way
  browsers do (`iso-8859-1` decodes as windows-1252, which mail clients want). It does **not**
  decode UTF-7, and IMAP mailbox names use modified UTF-7 (RFC 3501 §5.1.3); the IMAP stage needs
  its own or a small crate for that.
- **Compiled data versus a blob.** ICU4X compiled data is linked in and dead-code eliminated per
  marker (ICU4X data-management tutorial, verified); the size added by the collator and
  normaliser must be measured (§3). A runtime data blob would be file I/O.

### 2.6 Identifiers and small value types

| Crate | Version, date | Licence | Deps | `unsafe` | Note |
| --- | --- | --- | --- | --- | --- |
| uuid / with `v4`+`v7` | 1.29.3, 2026-11-17 | Apache-2.0 OR MIT | 0 / 3 (`getrandom`) | 25 | v4 needs randomness; v7 needs randomness and the clock. Neither belongs in D/S. |
| ulid | 3.0.0, 2026-07-16 | MIT | 5–7 | — | Same objection. |
| nutype | 0.8.0, 2026-09-20 | MIT | 13 | 0 | Validated newtypes by attribute; hides the parsing function P3 wants to read; brings `unicode-segmentation`, `convert_case`, `semver`. |
| derive_more | 2.1.1, 2025-12-22 | MIT | 7–10 | 0, forbids | `From`, `AsRef`, `Display`, `Deref` etc. without hand code; reasonable if the owner wants less boilerplate. |
| bon | 3.10.3, 2026-10-23 | MIT OR Apache-2.0 | 11 | 0 | Typestate builders; not needed while constructors are parsing functions. |
| typed-builder | 0.23.2, 2025-11-19 | MIT OR Apache-2.0 | 5 | — | Same. |
| bitflags | 2.13.2, 2026-09-10 | MIT OR Apache-2.0 | 0 | 2 | Keywords/flags are open sets in this domain (§7), not bit sets; maybe for IMAP flag parsing later. |
| strum | 0.28.0, 2026-02-22 | MIT | 0 (macros under a feature) | 0 | `EnumIter`/`EnumCount` help exhaustive tests; adopt if tests need iteration over closed enums. |
| enumset | 1.1.15, 2026-10-23 | MIT/Apache-2.0 | 10 | — | Not needed. |

Local identifiers are assigned by the store and never leave the machine (§7), so an `i64`
row id wrapped in one newtype per kind is the whole requirement. Where a protocol needs a
generated identifier (JMAP creation ids, Message-ID, MIME boundaries), the effectful crate
generates it with `getrandom`; `uuid` is then a convenience the protocol stage may propose.

### 2.7 Collections and data structures

| Crate | Version, date | Licence | Deps | `unsafe` | Verdict for a store-centred design |
| --- | --- | --- | --- | --- | --- |
| **indexmap** | 2.14.2, 2026-09-05 | Apache-2.0 OR MIT | 2 | 12 | Earns a place: deterministic iteration (insertion order). Its default hasher is std `RandomState`; give it a fixed hasher in D/S. |
| hashbrown | 0.17.2, 2026-11-22 | MIT OR Apache-2.0 | 3 | 453 | Is std's `HashMap`; no reason to depend on it directly. |
| **rustc-hash** | 2.1.4, 2026-12-04 | Apache-2.0 OR MIT | 0 | 0 | Deterministic, fast, rust-lang owned; weak against adversarial keys (do not key by server-supplied strings in a map an attacker can fill). |
| foldhash | 0.2.0, 2025-08-23 | Zlib | 0 | 10 | Faster; `fast::FixedState` is deterministic, `RandomState` is per-process random. Already in the graph via `rusqlite → hashlink`. |
| ahash | 0.8.16, 2026-12-05 | MIT OR Apache-2.0 | 4 | — | `runtime-rng` reads OS randomness; no advantage over foldhash. |
| smallvec / tinyvec / arrayvec | 1.16.6 / 1.13.3 / 0.7.9 | various permissive | 0 | 80 / — / 55 | Premature; smallvec has five historical memory-safety advisories (2018–2021). |
| im / **imbl** / rpds | 15.1.0 / 7.0.2 / 1.2.1 | MPL-2.0+ / MPL-2.0+ / MIT | 6 / 9 / 3 | — / 24 / — | `im` is unmaintained (RUSTSEC-2026-0248; repo archived 2026-05-03). Persistent maps would only matter for an in-memory model, which approach A rejected. |
| slotmap | 1.1.1, 2025-12-06 | Zlib | 1 | 89 | Premature; the store owns identity. |
| bytes | 1.12.2, 2026-11-17 | MIT | 0 | 141 | Arrives with hyper; protocol crates may use it directly. RUSTSEC-2026-0007 fixed in 1.11.1. |
| compact_str / smol_str / ecow | 0.10.0 / 0.3.7 / 0.3.1 | MIT / MIT OR Apache-2.0 | 6 / 0 / 0 | 180 / 37 / 83 | Premature; row contents live in the bridge's bounded cache, so string memory is bounded already. |
| lasso / string-interner | 0.7.3 (2024-08) / 0.20.0 | MIT OR Apache-2.0 | 7 / 4 | — | Premature; interning keywords might matter at a million messages, measure first. |
| roaring | 0.12.0, 2026-10-28 | MIT OR Apache-2.0 | 9 | 21 | The one to measure in the live-views stage: compressed sets of row ids for "which rows changed" and IMAP UID sets. |

**Pitfall for determinism (P5, §12).** `std::collections::HashMap::new()` uses `RandomState`,
which obtains keys from the operating system on first use per thread and gives a different
iteration order in every process (recalled; standard behaviour). In `session`, any iteration over
such a map that affects `Effect` order makes `update` non-reproducible across runs. Ban
`std::collections::HashMap`/`HashSet` with the default hasher in D and S via
`clippy::disallowed_types`, and use `BTreeMap`, `IndexMap<K, V, FixedState>` or
`rustc_hash::FxHashMap`.

### 2.8 Concurrency beyond the async runtime

| Crate | Version, date | Licence | Deps | `unsafe` | Verdict |
| --- | --- | --- | --- | --- | --- |
| std `sync::mpsc` | — | — | 0 | — | **Use.** Since Rust 1.67 it is crossbeam-channel's code (rust-lang/rust #93563, merged 2022-11-13, verified). `sync_channel(n)` is bounded with `send`/`try_send`; `mpmc` is still unstable (`feature(mpmc_channel)` in the October 2026 docs, verified). No `select!`. |
| crossbeam-channel | 0.5.17, 2026-09-05 | MIT OR Apache-2.0 | 1 | 65 | Only if a sync thread must `select!` over several receivers; the design gives the session one inbox with many senders, so it need not. RUSTSEC-2025-0024 (double free, fixed 0.5.15). |
| flume | 0.12.0, 2025-12-08 | Apache-2.0/MIT | 6 | 0 | Sync+async channel, safe code; a single maintainer; useful only if one channel type must serve both worlds. |
| kanal | 0.1.1, 2025-03-23 | MIT | 3 | 72 | Idle 20 months; no. |
| async-channel | 2.5.0, 2025-07-06 | Apache-2.0 OR MIT | 7 | — | smol ecosystem; tokio::sync covers it. |
| **tokio::sync** (tokio `sync` feature only) | tokio 1.54.1, 2026-10-21 | MIT | 1 (`pin-project-lite`) | — | **Use** at async/sync seams. "All synchronization primitives provided in this module are runtime agnostic" except `*_timeout` methods (docs, verified). `watch` is a ready-made coalescing single-slot channel. |
| parking_lot | 0.13.0, 2026-10-21 | MIT OR Apache-2.0 | 5 | 105 | No longer needed: std locks are small and futex-based; MSRV 1.95. |
| arc-swap | 1.9.5, 2026-11-09 | MIT OR Apache-2.0 | 1 | 66 | Possible later for read-mostly snapshots (account list); not a foundation item. |
| rayon | 1.12.0, 2026-04-14 | MIT OR Apache-2.0 | 5 | 67 | No: implicit global pool, no owner (P12). An explicit `ThreadPool` owned by the runtime would be admissible if a stage measures a need. |
| **tokio-util** | 0.7.20, 2026-10-09 | MIT | 5 | 29 | **Use** in E/P: `CancellationToken` (tree of per-account cancellation), `TaskTracker` (wait for all tasks at shutdown, §15). |
| futures | 0.3.34, 2026-08-11 | MIT OR Apache-2.0 | 15 | — | No: brings `futures-executor` and macros. |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | 9 | 136 | Only if `Stream` combinators are needed (JMAP EventSource handling might). |
| futures-lite | 2.7.0, 2026-12-02 | Apache-2.0 OR MIT | 5 | 0, forbids | Smaller alternative for the same need. |
| async-scoped / moro | 0.9.0 (2024-01) / 0.4.0 (2022-06) | Apache-2.0/MIT / MIT OR Apache-2.0 | 18 / 21 | — | Idle; `JoinSet` + `CancellationToken` + `TaskTracker` give structured concurrency on Tokio. |

Coalescing deliveries to the GUI thread (§13: "at most one delivery queued") is a flag per
view-model plus CXX-Qt's queue; no crate implements "post a closure to a foreign event loop at
most once". `tokio::sync::watch` is the nearest library shape on the Rust side.

### 2.9 Cryptography and transport security

| Crate | Version, date | Licence | Deps L/M/W | `unsafe` | Releases 12 m |
| --- | --- | --- | --- | --- | --- |
| **rustls** (default: aws-lc-rs) | 0.23.48, 2026-12-03 | Apache-2.0 OR ISC OR MIT | 17 | 1 token, crate forbids `unsafe` | 17, ctz/djc |
| rustls with `ring` | 0.23.48 | same | 13/13/15 | — | — |
| **aws-lc-rs** / aws-lc-sys | 1.19.0 / 0.47.0, 2026-10-28 | ISC AND (Apache-2.0 OR ISC) [+MIT, BSD-3 in -sys] | 12 / 9 | 381 / ≈11 000 (FFI bindings) + C/asm | 15 |
| ring | 0.17.14, 2025-03-11 | Apache-2.0 AND ISC | 7/7/9 | 228 + C/asm | 0 |
| **rustls-platform-verifier** | 0.7.1, 2026-09-24 | MIT OR Apache-2.0 | 10/14/10 | 26 | 2 |
| rustls-native-certs | 0.8.5, 2026-10-13 | Apache-2.0 OR ISC OR MIT | 3/8/5 | — | 3 |
| webpki-roots | 1.0.12, 2026-11-10 | CDLA-Permissive-2.0 | 1 | — | 8 |
| native-tls | 0.2.18, 2026-02-18 | MIT OR Apache-2.0 | 19/13/3 | — | 3 |
| openssl | 0.10.82, 2026-11-01 | Apache-2.0 | 16 | — | 7; eighteen advisories, eight in 2026 |
| sha2 | 0.11.3, 2026-11-30 | MIT OR Apache-2.0 | 8/9/8 | 40 | 5 |
| blake3 | 1.8.9, 2026-12-01 | CC0-1.0 OR Apache-2.0 (± LLVM exception) | 7–8 | 244 | 7 |
| getrandom | 0.4.3, 2026-06-17 | MIT OR Apache-2.0 | 2/2/1 | 109 | 7 |
| rand | 0.10.4, 2026-11-15 | MIT OR Apache-2.0 | 4–6 | 16 | 15 |
| subtle | 2.6.1, 2024-06-24 | BSD-3-Clause | 0 | 2 | 0 |
| hmac | 0.13.0, 2026-03-29 | MIT OR Apache-2.0 | 7 | — | 4 |

- **rustls defaults (verified, rustls release notes).** aws-lc-rs has been the default provider
  since 0.23.0. In 0.23.48 (2026-12-03): the aws-lc-rs provider prefers `X25519MLKEM768`
  regardless of crate features (the `prefer-post-quantum` feature now does nothing), P-384 is now
  preferred over X25519 and P-256 among classical groups for both providers, and
  `rustls::crypto::ring::default_provider()` is **deprecated** because ring has no post-quantum
  algorithms. FIPS mode exists through aws-lc-rs's `fips` feature, with extra build needs
  (CMake, Go, and bindgen on Windows). Pin rustls ≥ 0.23.46: RUSTSEC-2026-0346 (secrets in
  `Debug` output, directly relevant to rule 10) and RUSTSEC-2026-0349 (ServerHello downgrade to
  classical key exchange).
- **aws-lc-rs build requirements (verified, aws-lc-rs user guide).** Since aws-lc-rs 1.15.3
  (January 2026), non-FIPS builds need **only a C/C++ compiler** on every target: CMake and
  bindgen are never required, pre-generated bindings are universal. On
  `x86_64-pc-windows-msvc`, NASM is recommended, or prebuilt NASM objects are used with
  `AWS_LC_SYS_PREBUILT_NASM=1` / the `prebuilt-nasm` feature. On **`aarch64-pc-windows-msvc`
  the compiler must be clang-cl** (Visual Studio's "C++ Clang Compiler for Windows" and "MSBuild
  support for LLVM (clang-cl)" components); `cl.exe` alone is not enough. aws-lc-rs lists
  `aarch64-pc-windows-msvc` as built and tested, FIPS included.
- **ring** is maintained again (RUSTSEC-2025-0007 was withdrawn two days after publication), but
  its last release is 2025-03-11 and rustls now steers away from it. It needs a C compiler and,
  on Windows arm64, clang (recalled).
- **Verifier.** rustls-platform-verifier uses `CertGetCertificateChain` on Windows and
  `Security.framework` on macOS, with revocation; on Linux it loads the system bundle via
  `rustls-native-certs` once at start-up and checks with webpki, without revocation (README,
  verified). `webpki-roots` hard-codes Mozilla's roots (and needed RUSTSEC-2026-0381 for
  distrusted intermediates); it ignores enterprise CAs. native-tls/OpenSSL bring a second TLS
  stack, OpenSSL on Linux, SChannel and Secure Transport elsewhere: different behaviour per
  platform, the opposite of this project's needs.
- **Primitives.** HMAC, SHA-2, HKDF and AES for SCRAM, OAuth PKCE and S/MIME later are all
  available in aws-lc-rs, which rustls already links. Choosing RustCrypto crates (`sha2`, `hmac`)
  instead is pure Rust with no C, at the cost of two crypto families in one binary. OpenPGP
  (stage 56) will likely bring its own; that is that stage's decision.
- **Randomness** lives in E/P only. `rand` is unnecessary when `getrandom` fills a buffer;
  RUSTSEC-2026-0097 (rand unsound with a custom logger) is a reason to avoid it as well.

### 2.10 HTTP client

| Crate | Version, date | Licence | Deps L/M/W | `unsafe` | Note |
| --- | --- | --- | --- | --- | --- |
| **reqwest** (defaults) | 0.13.5, 2026-09-08 | MIT OR Apache-2.0 | ≈102/106/104 | 6 (own) | 0.13.0 (2025-12-30) made rustls + aws-lc-rs + platform verifier the default; `query`/`form` are now opt-in features (verified, release notes and author's blog). Defaults: `default-tls` (rustls), `charset` (`encoding_rs`, `mime`), `http2`, `system-proxy` (verified in Cargo.toml). |
| hyper (`client`,`http1`,`http2`) | 1.13.0, 2026-11-23 | MIT | 25/25/24 | 61 | Protocol only: no pool, no redirects, no proxy, no TLS. |
| hyper-util | 0.1.21, 2026-09-24 | MIT | 7 (default) | 17 | Legacy pooled client, proxy matcher, connectors; pre-1.0. |
| ureq | 3.6.0, 2026-12-05 | MIT OR Apache-2.0 | 33–34 | 0, forbids | Blocking I/O: would block an async worker (§15) unless wrapped in `spawn_blocking`; no HTTP/2. |
| isahc | 2.0.2, 2026-10-21 | MIT | ≈102 | — | libcurl underneath, own agent thread: a hidden thread and a C networking stack. |
| tower | 0.5.3, 2026-01-12 | MIT | 2 | — | Middleware traits; reqwest uses it internally; not needed directly. |
| reqwest-middleware | 0.5.2, 2026-05-19 | MIT OR Apache-2.0 | ≈70 | — | Retry middleware would duplicate the engine's own back-off and P9 rules: the engine, not the HTTP layer, decides what may be repeated. |
| http | 1.6.0, 2026-12-01 | MIT OR Apache-2.0 | 2 | — | Shared types; arrives with either. |

Most of reqwest's count is shared with what the project needs anyway: Tokio, rustls,
aws-lc-rs, hyper, h2, `url`/`idna` with ICU4X. The marginal cost over hyper + hyper-util +
tokio-rustls + rustls-platform-verifier is perhaps 15–25 crates (to be measured). Writing a
pooled client, redirect handling, proxy discovery and timeouts on hyper is exactly the
"not invented here" the owner wants to avoid. `system-proxy` reads OS proxy settings (I/O, but
in a protocol crate and wanted for enterprises). `charset` can be disabled if MIME decoding goes
through the project's own `encoding_rs` use.

### 2.11 SQLite access

| Crate | Version, date | Licence | Deps | `unsafe` | Verdict |
| --- | --- | --- | --- | --- | --- |
| **rusqlite** (`bundled`) | 0.43.0, 2026-11-15 | MIT | 10 (`libsqlite3-sys`, `hashlink`, `hashbrown`, `foldhash`, `smallvec`, `bitflags`, …) | 489 (FFI wrapper) | Synchronous, matches one writer + many readers on threads. Bundled SQLite **3.54.1** in `libsqlite3-sys` 0.40.0 (verified in the crate's `sqlite3.h`). Bundled build flags include `SQLITE_ENABLE_FTS5`, `FTS3`, `JSON1`, `RTREE`, `STAT4`, `DEFAULT_FOREIGN_KEYS=1`, `API_ARMOR`, `THREADSAFE=1`, `ENABLE_LOAD_EXTENSION=1` (verified, `build.rs`). Features of interest: `collation`, `functions`, `hooks`, `backup`, `blob`, `serialize`, `unlock_notify`. Default features are `cache` and `ffi-sqlite-wasm-rs` (wasm only). |
| libsqlite3-sys | 0.40.0, 2026-11-11 | MIT | 2 (build: `cc`, …) | ≈4 200 (bindings) | RUSTSEC-2026-0459 (C SQLite CVE) fixed in 0.39.0. |
| sqlx (`sqlite`) | 0.9.1, 2026-11-18 | MIT OR Apache-2.0 | ≈105 | — | Async API over SQLite runs it on a worker thread per connection: an async layer around a synchronous store, contrary to §6. MSRV 1.94. |
| diesel (`sqlite`) | 2.4.1, 2026-12-04 | MIT OR Apache-2.0 | 21 | — | Synchronous ORM with compile-time query checking; large DSL, and live views want hand-written SQL; RUSTSEC-2026-0172 (use-after-free in SQLite deserialise, fixed 2.3.10). Defensible, heavier. |
| libsql | 0.10.0, 2026-10-13 | MIT | ≈175 | — | A fork aimed at replication and Turso Cloud. |
| turso / turso_core | 0.8.4, 2026-11-20 | MIT | ≈265 / ≈150 | — | Rust rewrite, pre-1.0, 132 releases in 12 months; its own FAQ says "keep independent backups" and SQL/C API compatibility is partial (COMPAT.md, verified). Not a foundation for a database that must outlive every release. |
| limbo | 0.0.22, 2025-06-19 | MIT | — | — | Old name of turso; abandoned name. |
| **rusqlite_migration** | 2.9.0, 2026-11-23 | Apache-2.0 | 9 (rusqlite) | 0 | Numbered migrations in `user_version`; returns `DatabaseTooFarAhead` for a newer database (verified in source), matching §8. Down migrations optional and can be left unused. |
| refinery | 0.10.0, 2026-10-02 | MIT | ≈62 | 0 | Multi-database, its own history table, more machinery. |
| hand-numbered | — | — | 0 | — | A `match` on `user_version` is short; rule 3 says "small enough to write" is not a reason, so the owner must reject rusqlite_migration explicitly to choose this. |

`unlock_notify` matters for shared-cache mode, which WAL with one writer and separate read
connections does not use; WAL readers never block the writer (recalled from SQLite docs).

### 2.12 Command line, directories, credentials

| Crate | Version, date | Licence | Deps L/M/W | `unsafe` | Note |
| --- | --- | --- | --- | --- | --- |
| **clap** / with `derive` | 4.6.10, 2026-11-24 | MIT OR Apache-2.0 | 10/10/14 / 16/16/20 | 0, forbids | 19 releases in 12 months; mature; completions via `clap_complete`. |
| lexopt | 0.3.2, 2026-02-28 | MIT | 0 | 0, forbids | Minimal; we write help and error text ourselves; good fit for "every word is the front end's" but more code. |
| argh | 0.1.19, 2026-03-16 | BSD-3-Clause | 10 | — | Fuchsia style; non-POSIX conventions. |
| bpaf | 0.9.29, 2026-11-12 | MIT OR Apache-2.0 | 0 (derive optional) | 0 | Combinator or derive; single maintainer. |
| pico-args | 0.5.0, 2022-06-04 | MIT | 0 | — | Idle. |
| **directories** | 6.0.0, 2025-01-12 | MIT OR Apache-2.0 | 3/3/4 (`dirs-sys`, `option-ext`, libc / windows-sys) | 0 (+4 in `dirs-sys`) | `ProjectDirs::from(qualifier, org, app)`; no release in 23 months, but `dirs` 7.0.0 (2026-09-05) and `dirs-sys` by the same author are active. Reads env (`HOME`, `XDG_*`) and calls `SHGetKnownFolderPath`: runtime only. |
| etcetera | 0.11.0, 2025-10-28 | MIT OR Apache-2.0 | 1/1/3 | 2 | Lets you choose XDG on macOS; wins if the owner wants XDG paths on macOS for a CLI. |
| dirs | 7.0.0, 2026-09-05 | MIT OR Apache-2.0 | 3/3/4 | — | Base directories only, no app-qualified paths. |
| keyring | 4.2.0, 2026-08-29 | MIT OR Apache-2.0 | **100**/9/12 | — | v4 is now a convenience over `keyring-core` (verified); on Linux the default store is `zbus-secret-service-keyring-store`, which pulls the `zbus` async stack (async-io, blocking: own threads). |
| keyring-core | 1.1.0, 2026-11-20 | MIT OR Apache-2.0 | 1 (`log`) | 0 | The API layer; pick stores per platform: `apple-native-keyring-store`, `windows-native-keyring-store`, `dbus-secret-service-keyring-store` (libdbus, vendored) or the zbus one. |
| QtKeychain (C++) | 0.18.0 (vcpkg) | BSD-3-Clause | — | — | Exists, but the CLI links no Qt, so the secrets port must be Rust. |

### 2.13 Other foundations this list missed

| Need | Candidate | Version, date | Licence | Deps | Note |
| --- | --- | --- | --- | --- | --- |
| Byte strings | bstr | 1.14.0, 2026-11-18 | MIT OR Apache-2.0 | 2 (`memchr`, `regex-automata`) | Treat protocol text as bytes with string algorithms; BurntSushi. |
| Fast byte search | memchr | 2.8.4, 2026-12-06 | Unlicense OR MIT | 0 | Transitive via serde_json anyway; use directly in parsers. |
| Base64 etc. | base64 / data-encoding | 0.23.1 / 2.11.1 | MIT OR Apache-2.0 / MIT | 0 / 0 | base64 0.23 turns on `simd-unsafe` by default (verified); disable defaults if `unsafe` matters. data-encoding is smaller and safe-by-default. |
| Temporary files, atomic replace | tempfile | 3.27.0, 2026-03-11 | MIT OR Apache-2.0 | 8/8/6 | `persist` = rename into place; also the test fixture directories. `atomic-write-file` 0.3.1 is an alternative. |
| IPC to the running instance | interprocess | 2.4.11, 2026-11-30 | 0BSD OR Apache-2.0 | 2/2/5 | Local sockets / named pipes; 337 `unsafe` tokens (OS FFI). |
| UTF-8 paths | camino | 1.2.6, 2026-09-15 | MIT OR Apache-2.0 | 0 | Not needed: platform paths are `OsString`; blob names are ours. |
| Iterator helpers | itertools | 0.15.0, 2026-06-16 | MIT OR Apache-2.0 | 1 | Owner's taste; not foundational. |
| Regex | regex | 1.13.2, 2026-11-18 | MIT OR Apache-2.0 | 4 | Client-side rules (stage 43) may need it; `env-filter` already pulls `regex-automata`. |
| Signals (CLI, headless) | signal-hook / ctrlc | 0.4.6 / 3.5.4 | MIT OR Apache-2.0 | 3–5 / 2–9 | Headless mode needs orderly shutdown on SIGTERM/Ctrl-C; tokio's `signal` feature is the alternative inside the engine's runtime. |
| Hidden-effect bans | — | — | — | — | Not a crate: `clippy.toml` `disallowed-methods`/`disallowed-types` for jiff's clock, std `RandomState`, `std::env`, `std::fs`, `std::thread` in D/S (§17 already plans the std part). |

### 2.14 Qt 6.12 modules

Qt 6.12.0 was released on 2026-09-30 and is an LTS with standard support to 2031-09-30
(Qt wiki and `qt-releases.html`, verified); the QIcon page already shows 6.12.1 (date not
checked). Module status from the Qt 6.12 Modules wiki (verified, last edited 2026-06-04): Core,
DBus, Gui, Network, Test, Widgets are Essential; Concurrent, Sql, PrintSupport, Xml, Svg,
Linguist are Add-ons in the main package; no exception is listed for Windows on Arm for qtbase,
qtsvg or qttools.

| Module | Use | When |
| --- | --- | --- |
| Core, Gui, Widgets | the interface | stage 0 |
| Test | `QTest`, `QAbstractItemModelTester` headless (§17) | stage 0 |
| LinguistTools (qttools) | `qt_add_translations`, `lupdate`/`lrelease` for `tr()` | stage 10 (rule 9) |
| Svg (and the SVG icon engine plugin) | scalable icons; freedesktop icon themes are SVG | when icons arrive (stage 10) |
| PrintSupport | printing | stage 58 |
| DBus | Qt Gui already uses it internally on Linux (portals, AT-SPI accessibility, tray); direct use only if notifications/tray need it | stage 29, if at all |
| WebEngine or a text browser | HTML rendering | stage 22 decides (out of my scope) |
| **Left out** | Network, NetworkAuth (Rust owns network and OAuth), Sql (Rust owns storage; QtSql's SQLite plugin would put a second SQLite copy in the process), Concurrent (all concurrency in Rust, §14), Xml, Qml/Quick (out of scope), WebSockets, HttpServer, Multimedia | — |

Icons: since Qt 6.7 `QIcon::fromTheme(QIcon::ThemeIcon::…)` reaches the native icon libraries on
macOS and Windows 10/11 (Segoe Fluent Icons), and since 6.9 named glyphs of an icon font
(QIcon docs, verified). This reduces the need for bundling Breeze icons on Windows and macOS.

### 2.15 KDE Frameworks 6

Current release: KF 6.32.0 (vcpkg ports at 6.32.0, verified in `microsoft/vcpkg`; PR #55052).
Tier and platforms from each framework's `metainfo.yaml` (verified); vcpkg licence fields and
`supports` expressions (verified); CI templates from each repository's `.gitlab-ci.yml` (verified).

| Framework | Tier | Licence (vcpkg field) | Declared platforms | KDE CI runs on | vcpkg port, `supports` | A need here? |
| --- | --- | --- | --- | --- | --- | --- |
| KWidgetsAddons | 1 | LGPL-2.0-or-later and LGPL-2.1/3 variants | Linux, FreeBSD, Windows, macOS, Android | Linux, Alpine, FreeBSD, Windows, Android | `kwidgetsaddons` 6.32.0, all | **Likeliest first**: `KMessageWidget` for banners, `KCollapsibleGroupBox`, `KPasswordLineEdit`. |
| KItemModels | 1 | LGPL-2.0-or-later | same | same | `kitemmodels` 6.32.0, all | Proxies (descendants, column rearrange) must not sort/filter store lists; little need. |
| KItemViews | 1 | LGPL-2.0-or-later | same | same | `kitemviews` 6.32.0, all | Category drawers/filter line edit; maybe for settings dialogs. |
| KCoreAddons | 1 | mixed LGPL, BSD-2, CC0 | same | same + cppcheck | `kcoreaddons` 6.32.0 | `KFormat` duplicates `QLocale::formattedDataSize`; no. |
| KConfig | 1 | mixed LGPL, BSD, GPL-2.0-or-later | same | same | `kconfig` 6.32.0 | No: settings live in the store. |
| KI18n | 1 | mixed LGPL, BSD-3, CC0, ODbL-1.0 | same | same | `ki18n` 6.32.0, needs gettext, `!android` | No: the project chose `tr()`. |
| KGuiAddons | 1 | mixed LGPL, MIT, HPND | same | same | `kguiaddons` 6.32.0, pulls Wayland protocols on Linux | `KKeySequenceRecorder`, colour utilities; maybe. |
| KCodecs | 1 | mixed LGPL, MIT, MPL/GPL | same | same | `kcodecs` 6.32.0 | No: MIME belongs to the Rust core. |
| KArchive | 1 | LGPL-2.0-or-later | same | same | `karchive` 6.32.0, `!xbox` | Export (stage 58) might; Rust has its own. |
| Sonnet | 1 | LGPL-2.1-or-later, LGPL-2.0-or-later | same | same | `sonnet` 6.32.0 | **Stage 27**: has native plugins `ispellchecker` (Windows) and `nsspellchecker` (macOS) besides hunspell/aspell/hspell/voikko (verified, `src/plugins`). |
| SyntaxHighlighting | 1 | (none in vcpkg field; MIT upstream, recalled) | same | Linux, FreeBSD, Windows, Android | `syntax-highlighting` 6.32.0, **`!android & !(windows & arm64)`** | Not needed for mail. |
| KColorScheme | **2** (not 1) | BSD-2-Clause, LGPL-2.0-or-later | — | — | `kcolorscheme`, needs kconfig, kguiaddons, ki18n | Only with a custom palette; no. |
| Breeze icons | 1 | LGPL family, CC0, CC-BY-SA-4.0 | Linux, FreeBSD, Windows, macOS | — | `kbreezeicons` 6.32.0, **`!windows & !android`** | Replaced largely by Qt's native icon engines (2.14). |
| Kirigami | — | — | — | — | — | Not relevant (QML). |

How they are obtained:

- **Linux**: distribution packages (Fedora, Debian/Ubuntu ship KF6; KF 6.17 in BLFS 12.4).
- **Windows and macOS**: **KDE Craft**, a meta-build system with prebuilt caches; Craft 26.10
  (published 2026-10-23) ships Qt 6.12 blueprints and an MSVC 2026 cache, is the last release to
  support MSVC 2022, and has "traces of Windows ARM" from new cross-compilation work (KDE blog,
  verified). Windows on arm64 is therefore not yet a supported Craft target; a Nextcloud issue
  opened 2026-12-04 proposes it. **vcpkg** carries KF6 6.32.0 ports for Windows, macOS and Linux
  (maintained by contributors, not KDE). Conan: not checked. Building from source with ECM and
  CMake always works where Qt does.
- **Off Linux maintenance**: frameworks declare Windows and macOS support, KDE's own CI tests
  Windows x64 (tests must pass on Linux, FreeBSD and Windows per `.kde-ci.yml`), but **no
  framework I checked runs macOS in CI** and none runs Windows arm64. macOS quality comes from
  Craft-built applications (Kate, Okular, digiKam ship macOS arm64 builds). Before stage 33 any
  adoption is a recorded claim (rule 3).

### 2.16 Other C++ libraries

| Library | Version (vcpkg) | Licence | Verdict |
| --- | --- | --- | --- |
| fmt / `std::format` | fmt 12.2.1 | MIT | No: user-visible text is `tr()` + `QString::arg`, logs are `qCDebug`. |
| spdlog | 1.17.0 | MIT | No: `QLoggingCategory` integrates with `QT_LOGGING_RULES` and Qt's platform sinks, and Rust events reach the same handler (2.2). |
| Microsoft GSL | 4.2.2 | MIT | No; see the `cppcoreguidelines-owning-memory` pitfall in §4. |
| range-v3 / `std::ranges` | range-v3 0.12.0 | BSL-1.0 | No library: `std::ranges` suffices for the little algorithmic code a thin layer has. |
| KDSingleApplication | 1.2.1 | MIT | No: single-instance must work for the CLI without Qt (2.13, interprocess). |

The answer is "Qt and the standard library", with the C++ standard chosen in stage 0's
assessment.

---

## 3. What must be measured on a build

1. **Real transitive counts** with `cargo tree -e normal,build --target <triple>` for each
   adopted crate and for the whole workspace, on all four (later six) targets; my figures are
   from my own index resolver.
2. **`cargo geiger`** (or `cargo-geiger`'s successor) figures for each direct dependency; my
   counts are token counts.
3. **aws-lc-sys on `aarch64-pc-windows-msvc`** with clang-cl from Visual Studio, and on
   `x86_64-pc-windows-msvc` with and without NASM (prebuilt objects). Before stage 33 this is a
   recorded claim from aws-lc-rs's documentation.
4. **Binary size** added by ICU4X compiled data for the collator, normaliser and case map (and the
   segmenter later), and by `jiff-tzdb` on Windows.
5. **Cost of `tracing` events in D/S** when no subscriber is installed and when the subscriber
   filters them out, against the 16 ms GUI budget and the session hop.
6. **Feature unification**: confirm on the workspace that `jiff` is compiled with `std` once any
   crate enables it, and that the `clippy::disallowed_methods` ban catches `Timestamp::now()` in
   `domain`.
7. **reqwest's marginal crates** over the hyper + hyper-util + tokio-rustls set the protocol
   crates would need anyway.
8. **Whether rustls-platform-verifier blocks** an async worker during handshakes on Windows and
   macOS (OS chain building may fetch CRLs/AIA over the network). If it does, verification must
   be moved off the worker or bounded by a timeout.
9. **Clippy `restriction`/`nursery` against derive output** of `thiserror`, `clap` derive,
   `veil`: macro-generated code can trip lints such as `clippy::std_instead_of_core`,
   `clippy::missing_docs_in_private_items`, `clippy::pattern_type_mismatch`. Each hit is an
   exclusion request, not an `allow`.
10. **`cargo deny`** licence list for the whole graph, including `Unicode-3.0`,
    `CDLA-Permissive-2.0` (`webpki-roots`, if it is pulled in by anything), `ISC`, `Zlib`,
    `0BSD`, `MPL-2.0` (only if `imbl` were adopted), and aws-lc-sys's compound expression.
11. **Qt modules on runners**: that the Qt 6.12 package used in CI has Svg and LinguistTools on
    all four runners (and later Windows arm64).
12. **That panic=abort holds** with `tracing` layers and the Qt forwarding layer installed
    (a panic inside a subscriber must still abort).

## 4. Known conflicts and pitfalls

- **chrono is unmaintained** (RUSTSEC-2026-0543, 2026-09-14; chrono issue 1768). Any crate that
  pulls chrono transitively will raise a `cargo deny` advisory warning; the policy must decide
  whether "unmaintained" fails the gate.
- **ring's default provider is deprecated** in rustls 0.23.48; depending on rustls with
  `default-features = false, features = ["ring"]` now produces deprecation warnings, which
  `-D warnings` turns into errors.
- **rustls must be ≥ 0.23.46**: its `Debug` impls exposed TLS secrets before that
  (RUSTSEC-2026-0346), which collides with rule 10.
- **aws-lc-sys on Windows arm64 needs clang-cl**, not MSVC's `cl.exe`; the Windows runner image
  must include Visual Studio's Clang component.
- **std `RandomState` breaks determinism** of `session::update` (2.7).
- **jiff feature unification** defeats the "no `std` feature in pure crates" guard (2.4).
- **jiff's global time-zone database** reads files lazily the first time a zone is named; in D/S
  every zone must be passed in, never looked up by name.
- **tracing-appender** starts a thread; **keyring's zbus store** starts its own executor threads;
  **rayon** has a global pool; **isahc** has an agent thread. None of these may enter without an
  owner in §15.
- **Two SQLite copies**: QtSql's SQLite driver links its own SQLite; with rusqlite `bundled` the
  process would hold two copies with separate global state. Keep QtSql out.
- **`SQLITE_ENABLE_LOAD_EXTENSION=1`** is compiled into rusqlite's bundled SQLite; the API is
  only reachable through rusqlite's `load_extension` feature, which should stay off.
- **encoding_rs has no UTF-7**: IMAP's modified UTF-7 mailbox names need separate handling.
- **`thiserror`'s `#[error]` text is English**: it must never be shown to the user; the front
  end maps the variant.
- **clang-tidy `cppcoreguidelines-owning-memory`** flags `new QWidget(parent)` under Qt's
  parent ownership; GSL's `gsl::owner` does not describe Qt ownership, so this is an exclusion
  for `ANALYZER-CONFIG.md`, not a reason to adopt GSL (recalled behaviour of the check).
- **KDE ports on Windows arm64**: vcpkg's `syntax-highlighting` excludes `windows & arm64` and
  `kbreezeicons` excludes `windows`; Craft does not yet target Windows arm64.
- **`directories` 6.0.0 has had no release since 2025-01-12**; its sibling `dirs` is active. If
  the policy treats ≥ 18 months without a release as unmaintained, it trips.
- **base64 0.23 enables `simd-unsafe` by default** (2.13).
- **im is unmaintained** (RUSTSEC-2026-0248), **humantime is unmaintained** (RUSTSEC-2025-0014,
  RUSTSEC-2026-0542), **bincode is unmaintained** (RUSTSEC-2025-0141): keep them out of the graph.
- **Advisories already fixed that set minimum versions**: crossbeam-channel ≥ 0.5.15, url ≥
  2.5.9, bytes ≥ 1.11.1, tokio ≥ 1.54.1 (and the 1.51.6/1.53.3 lines for `AsyncFd`),
  tracing-subscriber ≥ 0.3.20, time ≥ 0.3.47, libsqlite3-sys ≥ 0.39.0, aws-lc-sys ≥ 0.39.0,
  h2 ≥ 0.4.16, webpki-roots ≥ 1.0.10, anyhow ≥ 1.0.103, rand ≥ 0.10.1.

## 5. Choices that are the owner's

1. **May `domain` and `session` emit `tracing` events?** For: diagnostics where decisions are
   made, no I/O, no clock. Against: it is an effect in the purest crates and a dependency in
   both; the alternative is to return enough information in `Effect`/errors for `runtime` to log.
2. **reqwest or hyper + hyper-util.** reqwest is the anti-NIH choice; hyper-util is fewer crates
   and more of our own code (pool, redirects, proxy).
3. **aws-lc-rs (C, assembler, FIPS, post-quantum, rustls default) or ring (C, assembler, no PQ,
   deprecated provider) or a pure-Rust provider** (`rustls-rustcrypto`, third party, not
   assessed). Practically aws-lc-rs.
4. **Primitives from aws-lc-rs or from RustCrypto** (`sha2`, `hmac`): one family in the binary
   versus pure Rust.
5. **rusqlite_migration or hand-numbered migrations.**
6. **clap or lexopt.** clap gives help and completions for free; lexopt leaves every word to us,
   in keeping with "the front end owns words" and fewer crates.
7. **veil or hand-written redacting `Debug`.**
8. **ICU4X or unicode-rs for normalisation and case folding.** ICU4X is in the graph anyway via
   `idna`; unicode-normalization is one crate with `deny(unsafe_code)`.
9. **`directories` (platform conventions everywhere) or `etcetera` (XDG on macOS possible).**
10. **A deterministic hasher**: `rustc-hash` (rust-lang, safe code) or `foldhash` fixed state
    (already in the graph, faster, Zlib, one maintainer).
11. **`derive_more`** for newtype boilerplate, or none.
12. **What "unmaintained" means in the policy** (advisory informational status, months without a
    release, a single owner) and whether it fails the gate or warns.

---

## 6. Proposal: criteria and record format for `docs/DEPENDENCIES.md`

Drawn from cargo-vet's built-in criteria (`safe-to-deploy`: "must review enough to fully reason
about the behavior of all unsafe blocks and usage of powerful imports"; `safe-to-run` for
dev-dependencies), the OpenSSF Scorecard checks (Maintained, Code-Review, Vulnerabilities,
Signed-Releases, Fuzzing, Security-Policy, License, Pinned-Dependencies, CI-Tests, …), `cargo
deny`'s four sections (advisories, bans, licenses, sources), and lib.rs/crates.io signals
(release history, owners, reverse dependencies).

### Criteria (each a pass, a fail, or a note for the owner)

1. **Need.** The need crosses a real boundary or replaces code we would otherwise write. The
   standard library, Qt, or an already adopted crate does not meet it.
2. **Architecture fit.** Allowed in the crates that would use it (§6): no I/O, clock,
   environment, randomness, threads or async runtime in D/S; no hidden threads anywhere without an
   owner in §15; no blocking calls on async workers; no Qt type below the bridge; no wire format
   above a backend.
3. **Maintenance.** A release in the last 12 months or a stated "finished" status; at least two
   people with publish rights, or a named organisation; issues answered; no RustSec
   "unmaintained" notice.
4. **Safety.** Amount of `unsafe` and of C/assembler; whether the crate forbids `unsafe`; open
   RustSec advisories (vulnerability, unsound); fuzzing for parsers.
5. **Weight.** Transitive crates added (the marginal count over the current graph, per target),
   proc-macros, build scripts, C toolchain requirements, MSRV against ours.
6. **Licence.** Compatible with GPL-3.0-only and already in the `cargo deny` allow-list, or
   proposed for it.
7. **Platforms.** Builds on all six targets per its documentation and CI (a claim until stage
   33), Windows arm64 named explicitly.
8. **Exit.** How hard replacing it would be: confined to one crate behind our types, or visible
   in public APIs.

### Record format (one entry per direct dependency or per decision to write our own)

```markdown
### <crate or "own code: <name>"> — <need>

| Field | Value |
| --- | --- |
| Decision | Adopted / Rejected / Own code, by the owner on YYYY-MM-DD (stage N) |
| Version, features | `x.y.z`, `default-features = false`, features [...] |
| Used by | zganda-<crate>, ... (and why each is allowed by §6) |
| Licence | SPDX expression |
| Maintenance | last release YYYY-MM-DD; releases in 12 months; owners |
| Weight | +N crates on L/M/W (cargo tree); C code: yes/no; build needs |
| Safety | forbids unsafe: yes/no; geiger: N; open advisories: none / IDs |
| Effects | I/O, threads, clock, env, randomness: none / which, and who owns them |
| Platforms | six targets: claim or measured (stage 33) |
| Alternatives | crate — why it lost; ...; own code — why not |
| Exit | how it is contained |
| Review | when to look again (e.g. next major, an advisory, 12 months) |
```

The gate enforces the mechanical parts (`cargo deny` for licences, advisories, sources and
banned crates; the crate-edge check against §6); the record carries the judgement.

---

## 7. Sources (all read 2026-12-07)

Registry and advisory data
- crates.io API, `https://crates.io/api/v1/crates/<name>` and `/owners`, for every crate named above.
- crates.io sparse index, `https://index.crates.io/`, for dependency resolution.
- Published crate archives, `https://static.crates.io/crates/<name>/<name>-<version>.crate`, for `unsafe` counts and source checks (jiff, veil, secrecy, reqwest, rusqlite, libsqlite3-sys, rusqlite_migration, tracing-appender, base64).
- RustSec advisory database, `https://github.com/rustsec/advisory-db/tree/main/crates`.
- chrono issue 1768, `https://github.com/chronotope/chrono/issues/1768`.

Rust libraries
- rustls releases, `https://github.com/rustls/rustls/releases` (0.23.0, 0.23.22, 0.23.48).
- aws-lc-rs guide, `https://aws.github.io/aws-lc-rs/requirements/windows`, `https://aws.github.io/aws-lc-rs/platform_support.html`, `https://aws.github.io/aws-lc-rs/resources.html`; issue `https://github.com/aws/aws-lc-rs/issues/828`.
- rustls-platform-verifier README, `https://github.com/rustls/rustls-platform-verifier/blob/main/README.md`.
- reqwest 0.13.0 release, `https://github.com/seanmonstar/reqwest/releases/tag/v0.13.0`; `https://seanmonstar.com/blog/reqwest-v013-rustls-default/`; features `https://docs.rs/crate/reqwest/latest/features`.
- Jiff 1.0 announcement, `https://burntsushi.net/jiff/`; changelog `https://github.com/BurntSushi/jiff/blob/HEAD/CHANGELOG.md`; `https://docs.rs/jiff/latest/jiff/tz/struct.TimeZoneDatabase.html`.
- tracing: `https://github.com/tokio-rs/tracing/tags`, `https://github.com/tokio-rs/tracing/issues/3413`, `https://github.com/tokio-rs/tracing/issues/3294`.
- KDAB, "Integrating Rust Tracing with Qt Logging in CXX-Qt 0.8.0", `https://www.kdab.com/using-the-qt-logger-in-rust-with-cxx-qt/`; `https://docs.rs/cxx-qt-lib/latest/cxx_qt_lib/fn.qt_message_output.html`; CXX-Qt changelog `https://github.com/KDAB/cxx-qt/blob/main/CHANGELOG.md`.
- tracing-etw `https://github.com/microsoft/tracing-etw`; tracing-oslog `https://crates.io/crates/tracing-oslog`; tracing-os-layer `https://docs.rs/tracing-os-layer/latest/tracing_os_layer/`.
- serde_core: `https://github.com/serde-rs/serde/pull/2608`, `https://docs.rs/serde_core/latest/serde_core/index.html`.
- facet: `https://facet.rs/guide/faq/`, `https://github.com/facet-rs/facet/blob/main/CHANGELOG.md`, `https://github.com/facet-rs/facet/discussions/1711`.
- ICU4X 2.2.0 release `https://github.com/unicode-org/icu4x/releases/tag/icu%402.2.0`; data management `https://icu4x.unicode.org/2_2/tutorials/data-management/`.
- std mpsc: `https://github.com/rust-lang/rust/pull/93563`; `https://doc.rust-lang.org/std/sync/mpmc/index.html`.
- tokio::sync runtime compatibility, `https://docs.rs/tokio/latest/tokio/sync/`.
- keyring: `https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate`, `https://docs.rs/crate/keyring/latest/features`, `https://github.com/open-source-cooperative/keyring-rs/releases/tag/v4.0.0`.
- Turso: `https://github.com/tursodatabase/turso/`, `https://github.com/tursodatabase/turso/blob/main/COMPAT.md`, `https://turso.tech/blog/turso-0.7.0`.
- rusqlite bundled flags, `https://github.com/rusqlite/rusqlite/blob/master/libsqlite3-sys/build.rs`.

Qt and KDE
- `https://wiki.qt.io/Qt_6.12_Release`, `https://wiki.qt.io/Qt_6.12_Modules`, `https://doc.qt.io/qt-6/qt-releases.html`, `https://doc.qt.io/qt-6/qicon.html`.
- qtbase `qlogging.cpp`, `https://code.qt.io/cgit/qt/qtbase.git/tree/src/corelib/global/qlogging.cpp`.
- vcpkg ports, `https://github.com/microsoft/vcpkg/tree/master/ports` (`vcpkg.json` of each port named), PR `https://github.com/microsoft/vcpkg/pull/55052`.
- KDE framework repositories (mirrors of invent.kde.org): `metainfo.yaml`, `.gitlab-ci.yml`, `.kde-ci.yml` of kitemmodels, kitemviews, kwidgetsaddons, kcoreaddons, kconfig, ki18n, kguiaddons, kcodecs, karchive, sonnet, syntax-highlighting, kcolorscheme, breeze-icons, `https://github.com/KDE/<name>`; Sonnet plugins `https://github.com/KDE/sonnet/tree/master/src/plugins`.
- Craft 26.10, `https://blogs.kde.org/2026/10/23/new-craft-cache-26.10-published/`; Craft on Windows `https://develop.kde.org/docs/getting-started/building/craft/craft-windows/`; Nextcloud Windows arm64 proposal `https://github.com/nextcloud/desktop/issues/11587`.

Criteria
- cargo-vet built-in criteria, `https://mozilla.github.io/cargo-vet/built-in-criteria.html`; policies `https://mozilla.github.io/cargo-vet/specifying-policies.html`.
- OpenSSF Scorecard checks, `https://github.com/ossf/scorecard/blob/main/docs/checks.md`.
