# Foundational libraries: survey brought up to the current design

Research for `docs/DEPENDENCIES.md`, written on 2026-12-08. It revises
`docs/superpowers/research/stage-00/libraries.md` (the old survey, 38 Rust rows, written on
2026-12-07 for a C++ Widgets interface, with no toolchain). Nothing here is adopted: rule 3 has
the owner approve each direct dependency. This document recommends and does not decide.

## 1. How the figures were obtained

Each claim is marked **verified** (a command or page read on 2026-12-08, named) or **recalled**
(from memory, not checked). Unmarked figures in a table are verified by the command in the
first column's section.

- **Versions, dates, licences, release counts.** crates.io API,
  `https://crates.io/api/v1/crates/<name>`, fetched for 140 crates on 2026-12-08. "Newest" is
  `max_stable_version`. "Releases (12 m)" counts non-yanked releases since 2025-12-08.
- **Advisories.** A shallow clone of `https://github.com/rustsec/advisory-db` (commit
  `35cac1c`, 2026-12-08), read through `crates/<name>/`. A second, independent check: `cargo-deny`
  0.22.3 (the version `mise.toml` pins, already installed) run with the repository's own
  `deny.toml` on each probe package, `check licenses advisories sources`, for both targets.
  This also gives the licences the allow-list does not yet hold.
- **Crates added.** For each candidate a throwaway package of its own (own `[workspace]`) under
  `/private/tmp/claude-501/s/713062087652/scratchpad/deps-survey/c-<candidate>/`, with the
  repository's `.cargo/config.toml` beside them (three-day rule in force), and the pinned
  toolchain (Cargo 1.100.1). Command: `cargo tree -e normal,build --target <triple>
  --prefix none`, for `aarch64-apple-darwin` (M) and `aarch64-unknown-linux-gnu` (L). The count
  is the number of distinct (name, version) pairs, the probe excluded. "New" is how many of
  them are absent from the repository's `Cargo.lock` (by name and version), which is what the
  gate's graph would grow by. Nothing was built and no build script ran: `cargo tree`,
  `cargo metadata` (inside `cargo-deny`) and downloading only. Crates that need a build to
  settle (what `aws-lc-sys` invokes, macro output under the lints) are listed in section 8.
  Optional features of the probes are named in each table; the version resolved is the newest
  at least three days old (so, for instance, `serde_json` resolved to 1.0.154, see section 3.3).
- **`unsafe`.** No tool on the machine counts it (`cargo-geiger` is not installed and was not
  installed). The figures are a token count with `rg`-style matching in Cargo's registry copy
  (`~/.cargo/registry/src/`), `src/` only, comments and string literals stripped: the same proxy
  the old survey used, and it reproduced the old figures for the crates both measured. It counts
  blocks, functions, impls and traits alike, and every `cfg` branch. "forbid" or "deny" means the
  crate root says `#![forbid(unsafe_code)]` or `#![deny(unsafe_code)]`, read from the source.
- **Repository facts.** `ARCHITECTURE.md` (§3, §6, §12 to §16, §19), the umbrella specification
  (`docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`, §4 and §5), `deny.toml`,
  `clippy.toml`, `crates/domain/clippy.toml`, the root `Cargo.toml`, `Cargo.lock`,
  `.cargo/config.toml`, `docs/ANALYZER-CONFIG.md`. Read today.
- **One experiment with Clippy** (section 5.7) used a probe crate that depends on nothing, with the
  repository's lint table and the pure crates' `clippy.toml` copied in.
- Downloaded crates and pages were treated as data. No crate code was run. The repository was not
  changed (`git status` before and after shows the same files, apart from other people's
  documents in `docs/superpowers/research/stage-01/`).

The scratch directory holds the raw outputs: `deps-survey/c-*/tree-*.txt`, `deny-*.err`, and
`data/crates/*.json`.

## 2. What the repository already holds

`Cargo.lock` has 74 packages, 12 of them ours. **verified** (`awk` over `Cargo.lock`;
`cargo tree --locked --offline -p zganda-shell -e normal`). Third-party crates already in the
graph, all arriving through CXX-Qt, cxx and their build tooling, and mostly build-time only:
`serde` 1.0.229, `serde_core`, `serde_derive`, `serde_json` 1.0.157, `thiserror` **1.0.69** (with
`thiserror-impl` 1.0.69, from `clang-format` 0.3.0 under `cxx-qt-gen`), `anyhow` 1.0.105,
`clap` 4.6.10, `indexmap` 2.14.2, `hashbrown` 0.17.2, `foldhash` 0.2.0, `memchr` 2.8.3,
`getrandom` 0.4.3 (through `jobserver`, `cc`), `unicode-segmentation` 1.13.3, `static_assertions`,
`syn` 2 and 3. The normal (not build-only) third-party graph of `zganda-shell` today is `cxx`,
`cxx-qt*`, `foldhash`, `hashbrown`, `indexmap`, `equivalent`, `thiserror` 1.0.69,
`static_assertions`,
`unicode-segmentation`, `unicode-width`, `termcolor`, `codespan-reporting` and the proc-macro
crates. A dependency that is already there costs nothing in "new" crates, but a **different
major version of one that is there costs a duplicate** (section 9).

Gate constraints that every candidate must meet (verified by reading the files):

- `deny.toml`: licences allowed today are only `GPL-3.0-only`, `MIT`, `Apache-2.0`,
  `Unicode-3.0`, `Zlib`; `unmaintained = "all"`; `yanked = "deny"`; `multiple-versions = "warn"`;
  `tokio` has an empty wrapper list (banned everywhere); registry `crates.io` only, one git source.
- `clippy.toml` and `crates/domain/clippy.toml`: `allowed-duplicate-crates = ["syn"]`; the pure
  crates ban `std::fs`, sockets, `SystemTime::now`, `Instant::now`, `std::env`, `thread::spawn`,
  `process::Command::new`, `std::collections::{HashMap, HashSet}`. The root table turns on
  `multiple_crate_versions` (the `cargo` group), `iter_over_hash_type`, `use_debug`,
  `print_stderr`, `unwrap_used`, `panic`, `indexing_slicing`, `as_conversions`,
  `arithmetic_side_effects` and about 100 more, warnings being errors in the gate.
- `.cargo/config.toml`: `global-min-publish-age = "3 days"`.
- `panic = "abort"` in dev and release.

## 3. The foundational needs

### 3.1 Table

"Rec." is the recommendation. M/L are crates added on macOS and Linux arm64 on its own, with
"new" (absent from `Cargo.lock`) after the slash. "Uses" is which of our crates may take it:
Do = `zganda-domain`, Ki = `zganda-kit`, Ap = `zganda-app`, St = `zganda-store`,
Bk = `zganda-backend`, Pr = protocol crates, En = `zganda-engine`, Ru = `zganda-runtime`,
Sh = `zganda-shell`, Cl = `zganda-cli`, Re = `zganda-render`.

| Need | Rec. | Version, date | Licence | M / L (new) | Uses | Why |
| --- | --- | --- | --- | --- | --- | --- |
| Errors | `thiserror` | 2.0.21, 2026-09-23 | MIT OR Apache-2.0 | 6 / 6 (2) | all but Ki | Macro only, no run time; but it duplicates the 1.0.69 in the lock (5.1) |
| Diagnostics facade | `tracing`, `default-features = false, features = ["std"]` | 0.1.44, 2025-12-18 | MIT | 4 / 4 (4) | all but Ki and Ap (owner) | Structured events, spans; no I/O and no clock in the facade |
| Diagnostic sinks | `tracing-subscriber`, `registry` + `std` (+ `fmt` for the CLI) | 0.3.23, 2026-03-13 | MIT | 7 / 7 (6) | Ru, Sh, Cl | One composition point; stage 10 builds the sinks (5.2, 6.1) |
| Serialisation | `serde` (`derive`, `std`) and `serde_json` | 1.0.229, 2026-07-18; 1.0.154, 2026-10-11 resolves, **1.0.157, 2026-12-07 needed** | MIT OR Apache-2.0 | serde 7 / 7 (0); json 5 / 5 (1) | St, Bk, Pr, En, Ru, Cl | Settled; never in Do, Ki, Ap; 5.3 |
| Time | `jiff`, `default-features = false, features = ["alloc"]` in Do; `std` elsewhere | 1.1.0, 2026-12-02 | Unlicense OR MIT | 2 / 2 (2) | all but Ki | Timestamps and zones as values; `now()` only with `std` (verified) |
| Unicode: normalise, fold, collate | `icu_normalizer`, `icu_casemap`, `icu_collator` (compiled data) | 2.4.0, 2.4.0, 2.4.1 (2026-10-22, 2026-12-03) | Unicode-3.0 | 36 / 36 (32) together | Do, St | The only maintained UCA collator; normaliser already enters with `idna` |
| Unicode: graphemes | `unicode-segmentation` | 1.13.3, 2026-06-01 | MIT OR Apache-2.0 | 1 / 1 (0) | Do | Already in the lock; `deny(unsafe_code)`; words and CJK stay ICU4X (stage 33) |
| Identifiers | nothing: own newtypes | n/a | n/a | 0 | Do | The store assigns them; nothing to generate |
| Collections | `indexmap` (insertion order) and std `BTreeMap`/`BTreeSet` | 2.14.2, 2026-09-05 | Apache-2.0 OR MIT | 3 / 3 (0) | all | Deterministic iteration; a fixed-hasher std map is unusable here (5.7) |
| Channels, sync threads | std `sync::mpsc::sync_channel` | Rust 1.100.1 | n/a | 0 | Ru, St, En | Bounded; `mpmc` still unstable (verified) |
| Channels, async seam | `tokio::sync` (feature `sync` only) | 1.54.1, 2026-10-21 | MIT | 2 / 2 (2) | En, Pr, Ru | Runtime-agnostic (verified); first needed at stage 14 (section 7) |
| Locks, once-cells | std | Rust 1.100.1 | n/a | 0 | all but Do, Ki, Ap | Futex-based; poisoning moot under abort |
| Secrets in memory | `secrecy` (brings `zeroize`) | 0.10.3, 2024-10-09 | Apache-2.0 OR MIT | 2 / 2 (2) | Do (the type), En, Pr, Ru | Redacting `Debug`, zeroise on drop; the secrets port is stage 14 |
| Redaction in `Debug` | hand-written `Debug`, or `veil` without `toggle` | 0.3.0, 2025-12-22 | MIT OR Apache-2.0 | 7 / 7 (3) | Do, St, En, Pr | Rule 10; owner's choice |
| Randomness for tests and fixtures | an owned generator, or `rand_pcg` + `rand_core` | 0.10.3, 2026-11-18; 0.10.1 | MIT OR Apache-2.0 | 2 / 2 (2) | tests, the mail generator | 6.2 |
| TLS | `rustls` (default `aws-lc-rs`) + `rustls-platform-verifier` | 0.23.48, 2026-12-03; 0.7.1, 2026-09-24 | Apache-2.0 OR ISC OR MIT; MIT OR Apache-2.0 | 25 / 22 (20 / 17) | Pr (four or more crates) | One provider per binary; stage 4 sets the policy, stage 19 builds it |
| Parallelism | nothing (no `rayon`) | n/a | n/a | 0 | n/a | A global pool with no owner (P12) |

Counts for the other probes, same method (rivals, and crates the sections below discuss):
`thiserror` with `default-features = false` 6 / 6; `snafu` 7 / 7 (3); `derive_more`
(`display`, `error`, `from`) 11 / 11 (5); `anyhow` 1 / 1 (0, in the lock); `tracing` default
9 / 9 (5); `log` 1 / 1 (1); `tracing-subscriber` with `fmt` 7 / 7 (6), with `env-filter` 12 / 12
(11); `tracing-log` 4 / 4 (4); `tracing-appender` 22 / 22 (17); `time` 5 / 5 (5); `chrono` 3 / 3
(3); `unicode-normalization` 2 / 2 (2); `icu_normalizer` 28 / 28 (24); `icu_collator` 33 / 33
(29); `icu_casemap` 27 / 27 (23); `icu_segmenter` 30 / 30 (26); `idna` 30 / 30 (26); `url` 33 / 33
(29); `rustc-hash` 1 / 1 (1); `foldhash` 1 / 1 (0); `hashbrown` 4 / 4 (1); `ahash` 7 / 7 (4);
`crossbeam-channel` 2 / 2 (2); `flume` 4 / 4 (4); `tokio` with `rt, sync, time` 2 / 2 (2) and with
`rt-multi-thread, net, io-util, macros` 11 / 11 (6); `tokio-util` 6 / 6 (6); `futures-util` 5 / 5
(5); `futures-lite` 6 / 6 (6); `rustls` alone 19 / 19 (14); `rustls` with `ring` 15 / 15 (10);
`aws-lc-rs` 13 / 13 (8); `ring` 8 / 8 (3); `sha2` 10 / 10 (8); `rand` 2 / 2 (2); `rand_chacha` 4 / 4
(4); `fastrand` 1 / 1 (1); `oorandom` 1 / 1 (1); `getrandom` 3 / 3 (0, in the lock); `zeroize` 1 / 1
(1); `subtle` 1 / 1 (1); `uuid` 1 / 1 (1).

**The whole recommended set together** (thiserror 2, tracing, tracing-subscriber with
`registry` and `fmt`, serde with derive, serde_json, jiff with `alloc`, the three ICU4X crates,
indexmap, tokio `sync`, rustls with the platform verifier, secrecy, rand_pcg): 89 crates on
macOS and 86 on Linux arm64, of which 69 and 66 are new to the lock. **verified**
(`c-ALL-foundation`, same command). Without the TLS stack the set is about 45 crates smaller
(the TLS probe alone adds 20 and 17 new), so the foundation excluding TLS is roughly 50 new
crates.

### 3.2 Safety, maintenance and licence of the recommended crates

`unsafe` is the token count described in section 1 for the crate itself, not its tree.

| Crate | `unsafe` | Root attribute | Releases 12 m | Last release | Advisories (today) | Licences not yet allowed |
| --- | --- | --- | --- | --- | --- | --- |
| thiserror 2.0.21 (and `-impl`) | 0 (0) | none | 4 | 2026-09-23 | none | none |
| tracing 0.1.44 / tracing-core 0.1.36 | 7 / 28 | none | 1 / 1 | 2025-12-18 | RUSTSEC-2023-0078 fixed (>= 0.1.40) | none |
| tracing-subscriber 0.3.23 | 27 | none | 1 | 2026-03-13 | RUSTSEC-2025-0055 fixed (>= 0.3.20) | none |
| serde 1.0.229 / serde_json 1.0.157 | 2 / 13 | none | 1 / 12 | 2026-07-18; 2026-12-07 | **serde_json RUSTSEC-2026-0649, -0650, -0659, all fixed in 1.0.157 (0659 in 1.0.156)** | none |
| jiff 1.1.0 (+ jiff-core) | 79 (+1) | none | 34 | 2026-12-02 | none | none |
| icu_collator 2.4.1 / icu_normalizer 2.4.0 / icu_casemap 2.4.0 | 7 / 35 / 2 | none | 7 / 3 / 3 | 2026-12-03 / 2026-10-22 | none | none (`Unicode-3.0` is allowed) |
| unicode-segmentation 1.13.3 | 0 | `deny(unsafe_code)` | 2 | 2026-06-01 | none | none |
| indexmap 2.14.2 | 12 | none | 5 | 2026-09-05 | none | none |
| tokio 1.54.1 (`sync` only) | 1066 over all features | none | 23 | 2026-10-21 | RUSTSEC-2026-0384 (1.54.0 only), -0386 fixed | none |
| secrecy 0.10.3 / zeroize 1.9.2 | 0 / 18 | forbid / none | 0 / 3 | 2024-10-09 / 2026-11-17 | none | none |
| rustls 0.23.48 | 0 | forbid | 17 | 2026-12-03 | -2026-0346, -0349 and others fixed in 0.23.46 | **ISC** (through `rustls-webpki` and `aws-lc-rs`); see 5.11 |
| rand_pcg 0.10.3 / rand_core 0.10.1 | 0 / 0 | forbid / none | 7 / 12 | 2026-11-18 / 2026-04-13 | none | none |

Repository activity today (**verified**, `gh api repos/<owner>/<repo>`: none archived):
`tokio-rs/tracing` last pushed 2026-11-12, `dtolnay/thiserror` 2026-11-23, `BurntSushi/jiff`
2026-12-04, `unicode-org/icu4x` 2026-12-08, `indexmap-rs/indexmap` 2026-09-05,
`rust-lang/rustc-hash` 2026-12-04, `rustls/rustls` 2026-12-08, `tokio-rs/tokio` 2026-12-07,
`serde-rs/json` 2026-12-07, `rust-lang/log` 2026-12-05, `rust-random/rngs` 2026-11-18,
`rust-random/rand` 2026-12-06. The crates.io `tracing` release is a year old and
`tracing-subscriber` nine months, but the repository is active; `cargo-deny`'s
`unmaintained = "all"` does not flag either (verified: no unmaintained notice in any foundational
probe except `chrono`).

### 3.3 Changes since the old survey (2026-12-07)

All **verified** on 2026-12-08 unless noted.

- `serde_json`: 1.0.155 to 1.0.157 were published on 2026-12-06 and 2026-12-07. Three advisories
  were filed on 2026-12-06: RUSTSEC-2026-0649 (`RawValue` from a map skips validation) and
  RUSTSEC-2026-0650 (parsing a `Value` from untrusted input can overflow the stack), both fixed
  in 1.0.157, and RUSTSEC-2026-0659 (non-UTF-8 error message), fixed in 1.0.156. The old survey
  listed 1.0.154 as current. See section 9 for the consequence under the three-day rule.
- `getrandom` 0.4.4 (2026-12-07), `hyper` 1.13.1 (2026-12-07), `borsh` 1.9.0 (2026-12-07),
  `memchr` 2.8.4 (2026-12-06), `ureq` 3.6.0 and `ipc-channel` 0.23.2 (2026-12-05), `ahash`
  0.8.16 (2026-12-05): all newer than the old survey or its three-day-old resolution; none changes a
  recommendation. Cargo resolves older ones for now (for example `ipc-channel` 0.21.0).
- RustSec: `postcard` 1.2.0's default `heapless-cas` feature pulls `heapless` 0.7.17, which has
  nine `unsound` advisories dated 2026-11-18 (RUSTSEC-2026-0574 to -0582; section 6.3).
  `cargo-deny` 0.22.3 does not fail on them (it flagged none), so the gate would not catch it.
- Nothing else in the old survey's version, date or licence column has changed for a foundational
  crate. - **Licences the allow-list does not hold**, found by running `cargo-deny` with the
  repository's
  `deny.toml` on each probe (both targets agree):

  | Licence | Crate that carries it | Reached through |
  | --- | --- | --- |
  | `ISC` | `rustls-webpki` 0.103.17, `untrusted` 0.7.1 and 0.9.0 | `rustls`, `ring`, `aws-lc-rs` |
  | `ISC AND (Apache-2.0 OR ISC)` | `aws-lc-rs` 1.19.0 | `rustls` default provider |
  | `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)` | `aws-lc-sys` 0.47.0 | `aws-lc-rs` |
  | `BSD-3-Clause` | `subtle` 2.6.1; (and `encoding_rs`'s second term) | `rustls`; `encoding_rs` |
  | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | `encoding_rs` 0.8.44 | `reqwest`, MIME stage |
  | `Apache-2.0 AND ISC` | `ring` 0.17.14 | only if the `ring` provider is chosen |
  | `MPL-2.0` | `option-ext` 0.2.0 | `directories` (through `dirs-sys`): **new, the old survey missed it** |
  | `MPL-2.0+` (as crates.io writes it) | `imbl` 7.0.2, `imbl-sized-chunks` | only if `imbl` were chosen |
  | `0BSD` | `doctest-file` 1.1.1 | `interprocess` |

  `ISC`, `BSD-3-Clause` and the compound `aws-lc-sys` expression are the entries the TLS choice
  forces; with `Unicode-3.0` and `Zlib` already present, the rest of the foundation (thiserror,
  tracing, serde, jiff, ICU4X, indexmap, tokio `sync`, secrecy, rand) needs **no** new
  licence entry. **GPL compatibility** of every licence above is **recalled** from the old
  survey and not re-checked.

## 4. The old survey's 38 Rust rows

"Holds" means the recommendation still stands under `ARCHITECTURE.md` as it is today and the
crates renamed to `zganda-*`. "Foundational" means several crates share the need, so stage 1
decides it. "Stage N" is the stage of the umbrella specification (§5) that decides it.

### 4.1 Foundational rows

| # | Old recommendation | Today | Reason for the mark |
| --- | --- | --- | --- |
| 1 | `thiserror` | Holds, with a caveat: 2.0.21 duplicates 1.0.69 in the lock (5.1) | Every crate has a closed error `enum` (§16) |
| 2 | Nothing (no `anyhow`) | Holds; `anyhow` 1.0.105 is already in the lock as a build-time crate of CXX-Qt | A rule for every crate; faults are values (P11) |
| 3 | `tracing` | Holds | One facade for every crate; whether pure crates emit is the owner's |
| 6 | `secrecy` | Holds; the crate is finished, not abandoned (last release 2024-10-09, `forbid(unsafe_code)`) | The secret type is shared by the core's ports (stage 14), engine, protocols |
| 7 | `veil` or hand-written `Debug` | Holds, owner's choice | Rule 10 covers every type that holds private data |
| 8 | `serde` + `serde_json` | Holds; needs 1.0.157 or later now | Shared by store, backends, protocols, runtime, CLI output; banned in Do, Ki, Ap |
| 10 | `jiff` | Holds | `Timestamp` is in the domain's vocabulary; every crate reads it |
| 11 | ICU4X normaliser, case map, collator | Holds | The domain folds and normalises (stage 5); the store collates (stage 7) |
| 12 | `icu_segmenter`, deferred | **Changes in part.** Stage 5 asks the domain to segment text, so grapheme segmentation is needed then: `unicode-segmentation` (already in the lock); `icu_segmenter` stays with stage 33 for words | The domain is pure and shared |
| 16 | Own newtypes, no `uuid` | Holds | One rule for all crates |
| 18 | `BTreeMap`, `indexmap`, a fixed hasher | **Changes.** The fixed-hasher std map cannot be used in a pure crate at all (5.7) | Every crate chooses a map |
| 21 | std `mpsc::sync_channel` | Holds; `std::sync::mpmc` is still unstable in Rust 1.100.1's library source (verified) | The core's inbox, the store's writer, the engine |
| 23 | std locks | Holds | Shared |
| 26 | No `rayon` | Holds | A rule for all |
| 27, 28 | `rustls` with `aws-lc-rs`, `rustls-platform-verifier` | Holds; the choice binds every protocol crate | One TLS provider per binary; stage 4 sets policy, stage 19 first builds it |
| 29 (part) | `getrandom`, `rand` kept out of Do, Ki, Ap | **Changes.** Tests and the synthetic-mail generator need a seeded generator (6.2) | Shared by all crates' tests |

### 4.2 Rows that belong to a later stage

| # | Old recommendation | Today | Stage that decides | Reason |
| --- | --- | --- | --- | --- |
| 4 | `tracing-subscriber` | Holds (and `registry` is required, 6.1) | 10 | Only the runtime and the two shells install a sink |
| 5 | `tracing-log` | Holds | 19 | Needed when the first crate that logs through `log` (rustls) enters |
| 9 | `toml`, when a file is wanted | Holds | 17 | A headless configuration file is the first plausible need |
| 13 | Qt formats dates and plurals | Holds | 12 | The shell owns every word (§16) |
| 14 | `url` (brings `idna`) | Holds in part: `idna` is needed by the domain at stage 5 (internationalised domain names); `url` at 19 | 5 (`idna`), 19 (`url`) | Stage 5 lists "internationalised addresses and domain names" |
| 15 | `encoding_rs` | Holds; carries `BSD-3-Clause` (not allowed yet) | 21 | MIME decoding |
| 17 | Newtype, builder and enum helpers: nothing | Holds | 5 | The domain's own style |
| 19 | Small vectors, persistent maps, compact strings: nothing | Holds | 7, 8 | Decided against the million-message benchmark |
| 20 | `bstr` | Holds | 21 | MIME and IMAP text are bytes |
| 22 | `tokio::sync` across the seam | Holds | 14 | The first async code is the engine's (section 7) |
| 24 | `tokio-util` | Holds | 14 | Task trees per account |
| 25 | No `futures`; `futures-util` if needed | Holds | 14 | The stage assesses the async ecosystem |
| 29 (rest) | Digests through `aws-lc-rs`; `subtle` for secrets | Holds | 16 first (blob hashing); 18, 37 to 43 (SCRAM, PKCE) | Whoever first hashes |
| 30 | `reqwest` | Holds in outline (107 crates M, 102 L on its own, 92 and 87 new) | 19 | The first HTTP protocol; DAV (stages 49 to 54) reuses it |
| 31 | `rusqlite` `bundled` | Holds | 7 | The store alone |
| 32 | `rusqlite_migration` or hand-numbered | Holds | 7 | The store alone |
| 33 | `clap` or `lexopt` | Holds; `clap` is already in the lock at 4.6.10 as a build-time crate of cxx | 17 | The command line |
| 34 | `directories` | **Changes.** It brings `option-ext`, licensed `MPL-2.0`; `etcetera` 0.11.0 has no MPL crate | 10 (the runtime chooses the data directory) | The CLI links no Qt, so paths come from Rust |
| 35 | `keyring-core` and per-platform stores | Holds | 18 | Credentials |
| 36 | `tempfile` | Holds | 7 for tests (a test-library decision, with `docs/TESTING.md`); 16 for blob files | Fixtures first, atomic replace later |
| 37 | `base64` without `simd-unsafe`, or `data-encoding` | Holds: `simd-unsafe` is a default feature and without it the crate forbids `unsafe` (verified, `src/lib.rs`) | 19 | HTTP basic authentication is the first use |
| 38 | `interprocess` | Holds; its tree carries `doctest-file` under `0BSD` | 17 | How a second invocation reaches the first |

## 5. One section per foundational need

### 5.1 Errors

- **Recommended:** `thiserror` 2.0.21, proc-macro only; 6 crates on its own, 2 new
  (`thiserror`, `thiserror-impl`; `proc-macro2`, `quote`, `syn` 3, `unicode-ident` are in the lock).
  No `unsafe` in it or its macro crate. Released four times in twelve months; MSRV 1.77.
- **Rivals.** `snafu` 0.9.2 (7 crates, 3 new, no `unsafe`): context selectors suit one variant per
  failure site; a second idiom. `derive_more` 2.1.1 (11 crates, 5 new, `forbid(unsafe_code)`,
  `display`, `error`, `from`): wins only if the owner also wants `derive_more` for newtypes
  (section 5.6). `anyhow`, `eyre`, `error-stack`, `miette`: type-erased or report-shaped; they
  contradict §16 ("a fault is a closed `enum`, one per crate"). `anyhow` 1.0.105 is in the lock
  only as CXX-Qt's build tooling. RUSTSEC-2026-0190 (unsound `downcast_mut`) is fixed in 1.0.103.
- **The duplicate.** The lock holds `thiserror` 1.0.69 (verified; from `clang-format` 0.3.0 under
  `cxx-qt-gen`). `thiserror` 2 is a different major version, so the lock would hold both, and
  Clippy's `multiple_crate_versions` (on in the root table) would report `thiserror` and
  `thiserror-impl`, as it does for `syn` today (`allowed-duplicate-crates = ["syn"]`). Options:
  grant the two names in `allowed-duplicate-crates` (the owner's grant, rule 2); take 1.0.69, the
  version already present, at no cost in crates but on a line whose last release was 2024-11-10;
  or hand-write the errors. Whether `multiple_crate_versions` really reports it is to be
  measured (section 8, item 2).
- **Text.** `#[error("...")]` is English for logs and developers; the shell builds what the user
  reads from the variant (§16). `DEPENDENCIES.md` should say so.

### 5.2 Logging and diagnostics

- **Recommended facade:** `tracing` 0.1.44, `default-features = false, features = ["std"]`
  (4 crates, all new: `tracing`, `tracing-core`, `once_cell`, `pin-project-lite`). With the
  default `attributes` feature it adds `tracing-attributes`, a proc macro (9 crates, 5 new). No
  I/O, no clock and no thread in the facade; the macros read a global dispatcher (recalled, from
  the old survey's source reading). `unsafe`: 7 in `tracing`, 28 in `tracing-core`, 27 in
  `tracing-subscriber`, none forbidden.
- **Rival:** `log` 0.4.35 (1 crate, 6 `unsafe`, six releases in twelve months, rust-lang). A flat
  record with no spans. One tree of tasks per account (§11) wants spans; `log` cannot give them.
  `log` records from other crates are bridged by `tracing-log` (stage 19).
- **Sinks.** `tracing-subscriber` with `registry`, `std`: 7 crates, 6 new; `fmt` adds nothing more
  in count; `env-filter` makes it 12 crates (11 new) and reads an environment variable, so keep it
  out of everything but the CLI if wanted. `tracing-appender` starts a writer thread
  (22 crates, 17 new): not without an owner in §15. The sink in each shell is stage 10 (CLI:
  stage 17); the Qt sink is section 6.1.
- **May pure crates emit events?** Still the owner's. Mechanically yes (no clock, no I/O). Note
  that `use_debug` and `print_stderr` are on in the root lint table; neither concerns `tracing`
  macros, but a field recorded with `?value` formats `Debug` inside the macro: whether the lint
  fires on macro output is to be measured (section 8, item 3).
- RUSTSEC-2025-0055 (ANSI escape injection in `tracing-subscriber` < 0.3.20) is fixed in 0.3.23.

### 5.3 Serialisation

- **Recommended:** `serde` 1.0.229 (`derive`, `std`; 7 crates, none new) with `serde_json`
  (5 crates, 1 new `serde_json` itself at 1.0.157; `itoa`, `memchr`, `zmij`, `serde_core` are in the
  lock). Not in `zganda-domain`, `zganda-kit` or `zganda-app` (§12: no wire format, no serialiser
  derived at the core's edge); the backends map their own wire structs.
- **The advisory problem is the same as the lock's, and now broader.** See section 9.
- **Rivals and the process edge.** `facet` (pre-1.0, 35 releases in the last year), `sonic-rs` and
  `simd-json` (speed the project does not need), `miniserde`, `nanoserde`, `musli`: none displaces
  serde. Binary formats are section 6.3.
- `toml` 1.2.3 for a file, stage 17.

### 5.4 Time

- **Recommended:** `jiff` 1.1.0. Two crates (`jiff`, `jiff-core`), both new. `unsafe` 79 and 1.
  The default features are `std`, `tz-system`, `tz-fat`, `tzdb-bundle-platform`,
  `tzdb-zoneinfo`, `tzdb-concatenated`, `perf-inline` (verified, `Cargo.toml`); the count is the
  same with `alloc` alone, because the platform-only crates (`jiff-tzdb`, `windows-link`) enter
  on Windows only.
- `Timestamp::now()` and `ZonedDateTime::now()` are `#[cfg(feature = "std")]` (verified in
  `jiff-1.1.0/src/timestamp.rs:390` and `zoned.rs`). Cargo unifies features, so once `zganda-engine`
  enables `std` the single compiled `jiff` has `now()` for every crate: the pure crates need
  `clippy::disallowed_methods` entries for `jiff::Timestamp::now`, `jiff::Zoned...::now`,
  `jiff::tz::TimeZone::system` and `jiff::tz::db` next to the std clock bans. That is an addition
  to `crates/domain/clippy.toml` the owner grants.
- **Rivals.** `time` 0.3.55 (5 crates, 272 `unsafe`, no zone database;
  RUSTSEC-2026-0009 fixed in 0.3.47). `chrono` 0.4.45: **RUSTSEC-2026-0543, unmaintained**,
  2026-09-14, and `chrono-tz` RUSTSEC-2026-0555. `cargo-deny` 0.22.3 with our `deny.toml` reports
  `chrono` as an error (verified): it cannot enter the graph.

### 5.5 Unicode text

- **Recommended:** `icu_normalizer` 2.4.0, `icu_casemap` 2.4.0, `icu_collator` 2.4.1, compiled data.
  Together 36 crates, 32 new; alone 28, 27 and 33. They share `icu_provider`, `icu_locale_core`,
  `zerovec`, `yoke` and relatives. `unsafe`: 35, 2 and 7 in the crates themselves; the shared
  `zerovec` has the bulk (old survey: 228, recalled). Licence `Unicode-3.0`, already allowed.
- **Why not a smaller set.** `unicode-normalization` 0.1.26 (2 crates, `deny(unsafe_code)`) does
  normalisation only: no collation, and case folding is separate. ICU4X is anyway in the graph the
  day `idna` enters (verified: the `url` probe's tree holds `idna_adapter` 1.2.2, `icu_normalizer`,
  `icu_properties`, `icu_provider`, `icu_locale_core` and `icu_collections`). `url` and the three
  ICU4X probes overlap in 28 crates
  (union 41 against 33 and 36).
- **Collation.** The store sorts views (§9); no Qt proxy may sort a store-backed list, so
  `QCollator` is out. The store registers the collator with SQLite through `rusqlite`'s
  `collation` feature; the probe resolved `rusqlite` 0.43.0 with that feature (9 crates, 9 new),
  and its behaviour is stage 7's to show.
- **Graphemes.** `unicode-segmentation` is in the lock already; use it in the domain.
- **Not needed in the core:** `unicode-width`, `unicode-bidi` (Qt lays out text), `icu_datetime` and
  `icu_plurals` (the shell owns words).
- Compiled-data binary size is to be measured (section 8, item 5).

### 5.6 Identifiers and small value types

No crate. The store assigns local identifiers; a newtype over `NonZeroU64` or `i64` per kind is
the requirement (§7). `uuid` 1.29.3 (1 crate; 4 with `v4`) needs randomness and, for `v7`, a clock:
not in the pure crates. `nutype` (14 crates, 7 new) hides the parsing function that P3 wants to
read. `derive_more` is the one candidate that would reduce boilerplate (`From`, `Display`); it
`forbid`s `unsafe_code` (verified). Stage 5 decides whether it wants it; if both errors and
newtypes use it, it replaces `thiserror` with one macro crate for both (5 new crates against 2).
`strum` 0.28.0 (1 crate) for enumerating closed enums in tests belongs to `docs/TESTING.md`.

### 5.7 Collections

- **Recommended:** `BTreeMap` and `BTreeSet`, and `indexmap` 2.14.2 where insertion order is the
  order wanted. `indexmap` is already in the lock (through `cxx-gen`), so it adds no crate.
  With `default-features = false, features = ["std"]` it has no hidden thread and no I/O.
- **Verified with Clippy (probe crate, no dependencies, the root lint table, the pure crates'
  `clippy.toml`):** a `std::collections::HashMap<u32, u32, BuildHasherDefault<DefaultHasher>>`
  parameter, with a deterministic hasher, fires `disallowed_types` ("use of a disallowed type
  `std::collections::HashMap`", twice, once at the `use` and once at the parameter) **and**
  `iter_over_hash_type` ("iteration over unordered hash-based type") on `for (k, v) in m`.
  So the old survey's advice, a fixed hasher (`rustc-hash`, `foldhash`) on a std `HashMap` in the
  pure crates, **cannot be followed**: the type is banned by path, and iterating it is flagged
  whatever the hasher. `IndexMap` is a different type and iterates in insertion order; whether
  `iter_over_hash_type` ignores it is to be measured (it lints `HashMap` and `HashSet` types, so
  it should; recalled). `IndexMap::new()` needs `std` (a random hasher); `with_hasher` is the
  explicit form.
- **A hash map is still wanted at scale** (indexes over a million messages) in the store, the
  engine and the runtime, which are not pure: there a std `HashMap` with the default hasher is
  allowed, and `iter_over_hash_type` applies everywhere, so order-sensitive iteration goes
  through a `BTreeMap` or an `IndexMap` anyway. `rustc-hash` 2.1.4 (1 crate, 0 `unsafe`, rust-lang)
  and `foldhash` 0.2.0 (already in the lock) are the hashers if speed asks; weak against
  adversarial keys (recalled). `ahash`, `fxhash` (RUSTSEC-2025-0057 unmaintained, a `cargo-deny`
  error): no.
- `smallvec`, `bytes`, `roaring`, `slotmap`, `imbl`, `compact_str`: not foundational; stages 7 and
  8.
  `imbl` is `MPL-2.0+` and would need a licence entry. `smallvec` has five historical
  memory-safety advisories (old survey; confirmed in the advisory database today).

### 5.8 Channels, locks and parallelism

- **std only.** `std::sync::mpsc::sync_channel(n)` is bounded, has `try_send`, and passed Clippy
  under the root lint table with no finding (probe, verified). `std::sync::mpmc` is declared
  `#[unstable(feature = "mpmc_channel", issue = "126840")]` in the pinned library source (verified,
  `references/ref-docs/rust/library/std/src/sync/mod.rs:192`). There is no `select`. The design
  gives the core one inbox with many senders and the store one writer, so none is needed.
- **Rivals:** `crossbeam-channel` 0.5.17 (2 crates, 65 `unsafe`, three earlier advisories,
  RUSTSEC-2025-0024 fixed in 0.5.15): only for `select!`. `flume` 0.12.0 (4 crates, 0 `unsafe`
  tokens in the crate itself, no advisory): sync and async in one type; useful only if one channel
  must serve both worlds, which the `tokio::sync` seam also does (section 7). `async-channel`: no
  release for a year. `parking_lot` 0.13.0: MSRV 1.95, 105 `unsafe`, no longer needed. `rayon`
  1.12.0: global pool, no owner.
- **Locks.** Root lints `rc_mutex`, `mutex_atomic`, `mutex_integer` are on. §15 says no lock is
  shared across a crate boundary, so locks are local and few.

### 5.9 Secrets and redaction

- **Recommended:** `secrecy` 0.10.3 (2 crates with `zeroize`; `forbid(unsafe_code)`, finished: no
  release since 2024-10-09, no advisory). `zeroize` 1.9.2 has 18 `unsafe` tokens (RustCrypto).
  `SecretString` and `SecretBox` print `[REDACTED]`.
- **Redaction.** `veil` 0.3.0 (7 crates, 3 new; macro, no `unsafe` tokens in the crate, no
  `forbid`) derives a masking `Debug`; without its `toggle` feature it reads no environment
  variable (old survey, recalled from source; not rechecked). The alternative is a hand-written
  `Debug` per type holding private data. Both satisfy rule 10; the lint `use_debug` (on) bans
  `{:?}` in our own code except where allowed, so a redacting `Debug` is mostly for logs by
  field. `redact` 0.1.11: idle.

### 5.10 Randomness and cryptography

- See section 6.2 for the seeded generator. `getrandom` 0.4.3 is in the lock already (build-only,
  through `jobserver`); 0.4.4 was published on 2026-12-07 and is held back by the three-day rule.
- **Digests and MACs** are stage 16 and 18 to 43. Whichever provider TLS chooses (5.11) should
  also give them: `aws-lc-rs` 1.19.0 (13 crates, 8 new; 381 `unsafe` tokens plus the C and assembly
  of `aws-lc-sys`). Rival: RustCrypto `sha2` 0.11.3 and `hmac` 0.13.0 (10 and 8 crates), pure Rust,
  a second crypto family. `subtle` 2.6.1 (1 crate, `BSD-3-Clause`, last release 2024-06-24) for
  constant-time comparison, already inside `rustls`.

### 5.11 TLS and certificate verification

- **Recommended:** `rustls` 0.23.48 with its default `aws-lc-rs` provider and
  `rustls-platform-verifier` 0.7.1. Together 25 crates on macOS and 22 on Linux, of which 20 and 17
  are new. `rustls` itself `forbid`s `unsafe`. Both have a release in the last three months.
  The post-quantum default group and the deprecation of the `ring` provider in 0.23.48 are
  **recalled** from the old survey, not re-read today. Advisories fixed from 0.23.46
  (RUSTSEC-2026-0346 secrets in
  `Debug`, relevant to rule 10; -0349 downgrade) and `rustls-webpki` 0.103.17 (RUSTSEC-2026-0382 is
  fixed at 0.103.16) are met by the resolved versions (verified: `cargo-deny` reports no advisory).
- **Why it is foundational.** Four or more protocol crates (`zganda-jmap`, `-imap`, `-smtp`, the
  DAV crate) and the OAuth flow all dial TLS; a binary should hold one provider. Stage 4
  decides the policy (§6.4: "transport security and certificate handling"); stage 19 builds the
  first. The old survey put it with the first protocol stage unless shared more widely: it is
  shared, so this document names the library and leaves the build to stage 19.
- **Rivals:** `rustls` with `ring` (15 crates, 10 new; `ring` 0.17.14, last release 2025-03-11;
  `rustls` deprecates its provider, old survey, recalled); `native-tls` 0.2.18 (14 crates on macOS,
  20 on Linux: a second TLS stack, different per platform); `openssl` (many advisories). A
  pure-Rust provider (`rustls-rustcrypto`) was not assessed.
- **Licences:** `ISC`, `BSD-3-Clause` and the `aws-lc-sys` compound expression, section 3.3.
- **What a build must show:** that `aws-lc-sys` needs only a C compiler on macOS and Linux
  (old survey, recalled from the aws-lc-rs guide; the probe shows `cmake`, `fs_extra`, `dunce`
  and `pkg-config` as build dependencies of `aws-lc-sys` in the tree, which only a build can
  say whether it uses), and that `rustls-platform-verifier` does not block an async worker.
  The HTTP client is stage 19's.

## 6. Needs the new design adds

### 6.1 Qt, QML and Rust diagnostics in one place

What exists (read in the local copies, **verified**):

- Qt: every `qDebug`, `qWarning`, `qCritical`, `qInfo` and QML `console.log` goes to one message
  handler. The default handler writes to the platform's sink: Windows `OutputDebugString`,
  journald or syslog on Linux where Qt is built with them, Apple unified logging on macOS
  (`qtbase/src/corelib/global/qlogging.cpp`, `systemMessageSink()`, lines 2099 to 2125).
  `qInstallMessageHandler(QtMessageHandler)` replaces it; the handler is a C++ function pointer
  taking `QtMsgType`, `const QMessageLogContext &` and `const QString &`, "needs to be
  reentrant", and may be called from any thread (`qlogging.h:197`, `qlogging.cpp:2287`).
  Filtering by `QLoggingCategory` and `QT_LOGGING_RULES` happens before a message is built, "even
  before a message is created" (`qlogging.cpp`, doc of `qInstallMessageHandler`), so a message sent
  straight to `qt_message_output` is not filtered by them.
- `cxx-qt-lib` 0.10.0 at our pinned revision (`crates/cxx-qt-lib/src/core/qtlogging.rs`) binds
  `qt_message_output` (its own doc: "an undocumented internal utility in the Qt library"),
  `qFormatLogMessage`, `qSetMessagePattern` (declared `unsafe`: not thread-safe), `QtMsgType` and
  `QMessageLogContext` (built from `&CStr` file, function and category). It binds **no**
  `qInstallMessageHandler`, no `QLoggingCategory` and no `QLoggingCategory::installFilter`
  (searched for `QLoggingCategory` and `installMessageHandler`: nothing outside the changelog).
  The changelog entry reads "Support for `QMessageLogContext` and sending log messages to the Qt
  message handler".
- Qt itself: `QtFatalMsg` aborts the program after the handler returns (`qt_maybe_message_fatal`,
  `qlogging.cpp:2236`).

So, two directions:

1. **Rust to Qt.** A `tracing_subscriber::Layer` in `zganda-shell` calls `qt_message_output` for
   each event. Qt's default handler then supplies the platform sink, the pattern
   (`QT_MESSAGE_PATTERN`) and nothing else: the Rust events are **not** filtered by
   `QT_LOGGING_RULES`, because they do not pass a `QLoggingCategory`. The Layer filters by level and
   target itself (`tracing`'s own filter, `Targets`, needs `tracing-subscriber`'s `std` and
   `registry`, no `env-filter`). It must never map any level to `QtFatalMsg`, and each event needs
   NUL-terminated file, function and category strings: `tracing::Metadata` hands out `&str`, so a
   `CString` per call site (allocated once) is needed. All of this is our code, about the size
   KDAB's published layer has (old survey, recalled).
2. **Qt and QML to Rust.** To see Qt's and QML's messages in the Rust sink instead of (or beside)
   the platform sink, a handler must be installed with `qInstallMessageHandler`. Its argument is a
   C++ function pointer with a reference-to-class parameter, which CXX cannot declare; this is
   the kind of "what Qt demands and Rust cannot write" the shim exists for (§14), and the one
   place the register would take a new entry. The simpler design needs none of it: **leave Qt's
   handler installed**, send Rust events into it, and the process has one sink (Qt's) that holds
   both. Then the CLI, which links no Qt, uses `tracing-subscriber`'s `fmt` to stderr. Recommend
   that; the other direction is only needed if Rust must read Qt's messages (for example to count
   QML warnings in a test: `qmllint` and Qt Quick Test cover that today).
3. **Pure crates and Qt.** `use_debug`, `print_stderr` and `print_stdout` are on; `tracing` macros
   expand to calls inside the `tracing` crate, not to `eprintln!`, so they are not subject to the
   print lints (to be measured).

Libraries: none beyond `tracing` and `tracing-subscriber`. No crate bridging `tracing` to Qt exists
(old survey, searched; not re-searched).

### 6.2 A seeded generator for tests and the synthetic-mail generator

The need: a deterministic stream, for tests, for a generator of up to a million messages (stage 2)
which "depends on no crate of ours", and for fixtures whose bytes must come out the same on every
machine and on every later release.

- **The rand project's own statement** (verified, Rust Rand Book, "Reproducibility"): "limited
  commitments to reproducibility", value-breaking changes "are permitted in minor versions";
  `StdRng` and `SmallRng` are explicitly non-portable; other items are expected to be portable and
  tested with vectors, and must not sample `usize`. `rand_pcg` and `rand_chacha` documents say
  "deterministic and portable" (verified, crate docs). A Renovate bump of `rand` from 0.10 to 0.11
  may therefore change what `random_range` returns from a seed; `rand_pcg`'s `Pcg64` output is
  tested against vectors but a minor release may still change it.
- **Candidates**, each one probe, resolved today:

  | Crate | Version | Crates / new | `unsafe` | Note |
  | --- | --- | --- | --- | --- |
  | `rand_pcg` + `rand_core` | 0.10.3, 0.10.1 | 2 / 2 | forbid, 0 | Generators only; bounded integers are ours (rejection sampling, 10 lines) or from `rand` |
  | `rand` (`std`, no thread RNG) | 0.10.4 | 2 / 2 | 16 | `random_range`, `shuffle`; value-breaking changes allowed in minors |
  | `rand_chacha` | 0.10.0 | 4 / 4 | forbid, 0 | CSPRNG; heavier than a test needs |
  | `fastrand` | 2.5.0 | 1 / 1 | forbid, 0 | Wyrand; README names Wyrand; no stability promise found in it |
  | `oorandom` | 11.1.5 | 1 / 1 | forbid, 0 | PCG-XSH-RR, "no promises are made about quality"; last release 2025-03-07 |
  | an owned SplitMix64 or xoshiro256++ | n/a | 0 | forbid | about 15 lines with published test vectors; stable by construction |

- **Reading.** If "the same seed gives the same bytes after every dependency update" is the
  requirement, only an owned generator guarantees it; `rand_pcg` (one tiny crate plus `rand_core`,
  both `forbid`) is the library choice that comes closest and puts the reproducibility on a
  documented portable item. Rule 3 says "small enough to write" is not a reason; this is a
  different reason (a stability promise no candidate makes), but it is the owner's to accept.
  The generator also needs no operating-system entropy: `getrandom` must not be used there.
- A property-test library (stage 1's `docs/TESTING.md`, stage 2) will bring its own `rand`; that
  does not make `rand` a foundational dependency of production crates.

### 6.3 The wire format between the program and `zganda-render`

Today (`crates/render/src/main.rs`) the helper reads its standard input to the end and writes a
decimal line: no format. Stage 24 chooses how pixels cross and how the helper is confined;
control messages (open document, resource, resize, link positions, text for selection, close) are
small. Considerations from the architecture: the parent is the one that parses (P4: input is
recognised in full, once, at the edge, so the **helper's replies are input to the parent and must
be parsed totally**, fuzzed, bounded); the helper has no network and no files; `zganda-render`
depends only on `zganda-domain` (`deny.toml`), `zganda-runtime` may not depend on
`zganda-render`, so the shared message types need a home both can reach (the domain, or a new
small crate, which §6 would have to list: a design question for stage 24).

| Option | Crates (M / L) / new | Remarks |
| --- | --- | --- |
| Hand-written length-prefixed frames over the child's stdin and stdout with `std::process` | 0 | Closed set of message kinds, a tag byte and a length bound; a parser per direction that fuzzing can hit. No serialiser, so no `serde` in the helper |
| `serde` + `postcard` | 16 / 16 (9 new) | Compact; `postcard` 1.2.0's default feature `heapless-cas` pulls `heapless` 0.7.17 with nine `unsound` advisories dated 2026-11-18 that `cargo-deny` does not fail on (verified); `default-features = false` avoids it. 11 `unsafe` tokens |
| `serde` + `rmp-serde` (MessagePack) | 6 / 6 (4 new) | `forbid(unsafe_code)`; one release in a year; RUSTSEC-2022-0092 fixed in 1.1.1 |
| `serde` + `ciborium` (CBOR) | 15 / 15 (6 new) | Last release 2024-01-24 |
| `serde` + `serde_json` lines | 11 / 11 (1 new) | Text, easy to inspect; pixels must not travel in it |
| `bincode` 3.0.0 | n/a | RUSTSEC-2025-0141, unmaintained: a `cargo-deny` error |
| `bitcode`, `rkyv`, `borsh` | 7, 17, 2 crates | `rkyv` has six advisories in 2026 (RUSTSEC-2026-0001, -0122, -0233, -0234, -0235, and one older); not for parsing untrusted bytes |
| `ipc-channel` (Servo) | 23 M, 25 L (14, 16 new), 0.21.0 resolved (0.23.2 exists) | Mach ports on macOS, Unix sockets; brings its own serialisation and a launch protocol; large for a helper with two pipes |
| `os_pipe` 1.2.4, `shared_child` 1.1.2 | 2 / 2, 7 / 7 | Conveniences for child processes; `std::process` already does stdin and stdout pipes |

Recommendation: hand-written frames, decided at stage 24, because the only reasons to adopt a
serialiser (many message types, versioning across releases) do not apply to two programs shipped
together, and because the helper's replies are untrusted input that has to be parsed in full by
code we can fuzz. If the owner wants a library, MessagePack through `rmp-serde` is the one with no
advisory and `forbid(unsafe_code)`; `postcard` only without its default features. The pixels
need a different channel (shared memory or a file descriptor passed), which stage 24 measures.

### 6.4 What a hand-written Crux-shaped kit needs

§12 says `Effect` and test helpers are written by hand unless that proves heavy (stage 9
assesses). The kit has **no dependency** at all by §6 (it knows nothing of mail and uses no
runtime), so the list of candidates is short:

- **Trait bounds** `Clone + PartialEq + Debug + Send + 'static` are plain Rust: no crate.
- **Compile-time proof that an event cannot hold a closure or lock** can be a `const` assertion
  or a `fn assert_bounds<T: Clone + ...>()`; `static_assertions` 1.1.0 is already in the lock
  (through CXX-Qt) but has had no release since 2019-11-03: do not take it directly.
- **Pending replies under identifiers:** a `BTreeMap` keyed by a counter newtype: std.
- **Deterministic replay** of a recorded sequence: a `Vec` of events: std. Recording to a file
  would need `serde` and must stay in test code, not the kit.
- **Macros for `Effect`:** `strum`, `enum_dispatch`-style crates: stage 9 judges after trying by
  hand. `derive_more` 2.1.1 (`forbid(unsafe_code)`) is the one candidate for newtype and `From`
  boilerplate; it adds 5 new crates.
- **Async:** none; the kit has no executor (§12). `async-trait` 0.1.92 and `trait-variant` 0.1.3
  belong to the backend contract (stage 14, "how asynchronous traits are best written").

### 6.5 Other needs several crates will share

- **Controlled time.** Stage 2 builds "a controllable clock"; §11/§14 name "the clock port". If
  the engine adopts Tokio's timers, Tokio's own clock control exists (`tokio::time::pause`,
  `advance`, feature `test-util`, which requires a runtime, `time.rs` verified:
  "time cannot be frozen from outside the Tokio runtime"; auto-advance does not happen while a
  blocking task runs). A clock port of our own (trait with `now()` and `sleep`) works with or
  without Tokio and is what the pure crates need anyway; stage 2 should not choose its clock before
  stage 14 chooses the engine's timers. That is the one foundational coupling between stage 2 and
  Tokio (section 7).
- **Paths.** One crate must give the data and config directories to the CLI, which links no Qt:
  `etcetera` 0.11.0 (2 crates, 1 new, `MIT OR Apache-2.0`) or `directories` 6.0.0 (4 crates, 3 new,
  with
  `option-ext` under `MPL-2.0`, the licence that the allow-list lacks); stage 10.
- **Atomic file replacement and temporary files:** `tempfile` 3.27.0 (9 crates, 6 new); stage 7 for
  tests, stage 16 for blobs.
- **Process lifetime and signals** (headless mode): stage 17; `ctrlc` 3.5.4 (2026-12-04) or
  `signal-hook` 0.4.6.
- **Byte search:** `memchr` 2.8.4 is already a crate of the lock at 2.8.3.
- **Base64 and hex:** `base64` 0.23.1 (`std` only, `forbid(unsafe_code)` without `simd-unsafe`, 1
  crate), or `data-encoding` 2.11.1 (1 crate): stage 19.
- **A tool to ban a crate** (`anyhow`, `chrono`, `bincode`, `openssl`, `native-tls`, `rayon`,
  `parking_lot`): `deny.toml` already has `[bans] deny` entries; extending them is an owner grant.
- **Error values the shell shows:** codes, not words; nothing to adopt.

## 7. The async runtime

`ARCHITECTURE.md` §6 says "one async runtime (Tokio is proposed)", and `deny.toml` bans `tokio`
from every crate (`wrappers = []`).

- **First stage that needs it: 14, Backend contract and pulling.** Stage 14 builds the engine's
  task tree per account, back-off and concurrency limits. Before it: stage 7 (store), 8 (live
  views), 9 (kit and core) are synchronous by §6; stage 10 builds the core's thread, router and
  runtime on std threads and channels; stage 13 (commands) and the outbox are the store's; the
  fake backend's traits are declared at 14. Stage 6's "coalesced delivery to the GUI thread" is
  CXX-Qt's queue. Stage 24's helper process and its parent are std. So **nothing before 14 needs
  an executor**, and stages 1 to 13 need not choose the runtime.
- **What would depend on choosing it now.**
  1. *The controlled clock* of stage 2 (section 6.5): if the engine will use `tokio::time`,
     stage 2 must either build a clock port that does not care, or use Tokio's. The port is the
     safer choice and is a decision for stage 2's SPEC, not for the runtime.
  2. *Channels at the seam:* `tokio::sync` is "runtime agnostic" (verified,
     `tokio-1.54.1/src/sync/mod.rs:440`),
     usable with feature `sync` alone (2 crates). If stage 10's runtime wants a channel the engine's
     async tasks will also use, `tokio::sync` could be used from stage 10 without a runtime. It
     would need `deny.toml`'s `tokio` wrapper list to name `zganda-runtime` at that time.
  3. *The `deny.toml` entry:* it bans `tokio` for `zganda-backend`, which must declare async traits
     without an executor; async traits do not need Tokio, so no change.
  4. *Engine versus protocol crates:* §6 allows async only in the protocol crates and the engine;
     stage 19's TLS and HTTP client (`reqwest` needs Tokio) would bring Tokio into the protocol
     crates, so the `deny.toml` list will need `zganda-jmap`, `zganda-imap`, `zganda-smtp` and
     `zganda-engine` by then.
  5. *Tokio's own threads:* the multi-thread runtime (`rt-multi-thread`: 11 crates, 6 new) starts
     worker threads, which §15 names ("Engine workers"); a current-thread runtime on one
     engine-owned thread is the alternative; stage 14 measures.
- **Alternatives** to Tokio (`smol`, `async-std`) were not re-assessed; `reqwest` and `hyper-util`
  both assume Tokio (recalled). `RUSTSEC-2026-0384` (the `tokio::time::Interval` race in 1.54.0
  only) and
  `-0386` are fixed in the resolved 1.54.1.
- **Recommendation:** nothing foundational is blocked; record in `DEPENDENCIES.md` that Tokio is
  accepted (umbrella §3, "Libraries"), with feature set and owners chosen by stage 14, and keep the
  `deny.toml` ban until then.

## 8. What must be measured on a build

Not done here, because each needs a build or a run of third-party code:

1. **Whether any build script of the TLS stack needs more than a C compiler** (`aws-lc-sys`, `cc`,
   `cmake`, `jobserver`): its behaviour under `build.warnings = deny` and with a missing `cmake`.
2. **`multiple_crate_versions` and `cargo-deny`'s `multiple-versions`** with `thiserror` 1.0.69 and
   2.0.21 both in the lock; the same for `serde_core`, `syn` and any crate other candidates pull at
   a second version.
3. **Clippy's restriction and nursery lints on macro output**: `thiserror`, `serde` derive,
   `tracing` macros (`use_debug`, `print_stderr`, `missing_docs`, `unused_results`,
   `single_use_lifetimes`, `redundant_pub_crate`) and `clap` derive later. Each hit is an exclusion
   request, not an `allow` (rule 2).
4. **A real `unsafe` count** with `cargo-geiger` or equivalent, for the direct dependencies. The
   token counts here include `cfg`-disabled code.
5. **Binary size** added by ICU4X compiled data for the collator, normaliser and case map.
6. **The cost of a disabled `tracing` event** inside `update` against the determinism and speed of
   stage 9, with and without a subscriber; the `max_level_*` and `release_max_level_*` features.
7. **That a panic inside a `tracing` subscriber layer, or the Qt-forwarding layer, aborts**
   (`panic = "abort"`, `zganda-test-abort`'s method).
8. **That `iter_over_hash_type` ignores `IndexMap`** and that `disallowed-methods` on jiff's
   `now` is caught under feature unification.
9. **`rustls-platform-verifier` on macOS**: whether chain building blocks a worker (CRL or AIA
   fetches over the network), and what it needs the OS to provide on Linux in the container.
10. **The Qt-to-Rust log direction** (`qInstallMessageHandler` through the shim) only if the owner
    wants it.
11. **Linux x64 and Windows** claims for every crate above: recorded as claims until stages 36 and
    62.
    `rustls-platform-verifier` and `aws-lc-sys` on Windows on ARM (old survey, recalled).
12. **The three-day rule against advisories** (section 9) whenever a dependency is added.

## 9. Known conflicts and pitfalls

- **The three-day rule and RUSTSEC.** A fresh resolution in a probe package took `serde_json`
  1.0.154 (the newest three days old), and `cargo-deny` 0.22.3 with our `deny.toml` failed it on
  RUSTSEC-2026-0649, -0650 and -0659 (verified, both targets). The repository's `Cargo.lock`
  holds 1.0.157 (verified: `cargo update --dry-run` reports "Downgrading serde_json v1.0.157 ->
  v1.0.154 (available: v1.0.157, published 33 hours ago)"), put there once by the developer with
  `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` (recorded in `docs/ANALYZER-CONFIG.md`). It is
  safe only while the lock is not re-resolved. The next adoption that makes Cargo re-resolve (a
  new dependency, a `cargo update`, Renovate) walks it back to 1.0.154 and the gate fails until
  2026-12-10. The same trap applies to any crate whose newest release is both the fix and younger
  than three days. The rule has no exception list; the bypass is per command.
- **`thiserror` 1.0.69 and 2.0.21 side by side** (5.1).
- **Pure-crate hash maps** (5.7): the old advice no longer works; `iter_over_hash_type` fires on a
  fixed-hasher map.
- **A new licence entry per crate family**: TLS forces `ISC`, `BSD-3-Clause`; `directories` forces
  `MPL-2.0`; `interprocess` `0BSD`. The `deny.toml` header says each entry carries its reason.
  `ring`, if ever chosen, adds `Apache-2.0 AND ISC` only as the compound the checker reads.
- **`chrono` and `bincode`** are unmaintained advisories; `cargo-deny` makes them errors
  (`chrono` verified; `bincode` in the advisory database today).
- **`postcard` default features** pull `heapless` 0.7.17 (nine unsound advisories); `cargo-deny`
  0.22.3 shows none for it, so only a human reads this.
- **`tracing-appender`, `keyring`'s zbus store, `rayon`, `isahc`** start threads of their own: not
  without an owner in §15 (old survey; `tracing-appender`'s 22 crates verified).
- **Abort on panic.** `panic = "abort"` makes a panicking subscriber, a poisoned lock and
  `catch_unwind` in a library moot: no crate here is chosen for its unwinding behaviour, and
  `tokio` cannot isolate a panicking task (§16). Crates that use `catch_unwind` internally
  (rare) would behave differently; none is known among the candidates.
- **Strict lints on generated code.** The root table is very strict
  (`missing_docs`, `unused_results`, `unreachable_pub`, `single_use_lifetimes`, `shadow_*`,
  `arithmetic_side_effects`). Derive and attribute macros of our dependencies run inside our
  crates; rustc and Clippy skip many lints inside external macros (recalled), but not all, and
  `missing_docs` on public items a derive generates is the usual hit. Section 8, item 3.
- **`unused_dependencies`** (Cargo's own lint, on) fires for a dependency that is declared and not
  used: each adoption lands with its first use.
- **`print_stderr`** is banned, so the CLI's sink must be the subscriber's own `fmt` writer, not
  our `eprintln!`.
- **Qt's fatal level** aborts: the logging layer must never emit `QtFatalMsg` (6.1).
- **`feature unification` for `jiff`** (5.4) and **for `tokio`**: one crate's `rt-multi-thread`
  turns on threads for the whole binary.
- **`RUSTSEC` notices for Qt-adjacent crates** are not covered by `cargo-deny`.
- **ICU4X and `idna` pull the same crates,** so the domain's `idna` use brings ICU4X to the pure
  crates at stage 5 whatever the collator decision.

## 10. Choices that are the owner's

1. **Whether pure crates may emit `tracing` events** (5.2), and whether `veil` or hand-written
   `Debug`.
2. **`thiserror`** 2.0.21 with an `allowed-duplicate-crates` grant, `thiserror` 1.0.69 as it stands,
   `derive_more`, or hand-written errors (5.1).
3. **How to handle the three-day rule against a fix** (section 9): an exception procedure, or
   waiting.
4. **Whether `serde` is allowed in `zganda-render`'s wire format, or hand-written frames** (6.3).
5. **An owned seeded generator or `rand_pcg`** (6.2).
6. **The TLS provider (`aws-lc-rs` by default) and the licences it brings** (5.11); whether stage 4
   or stage 19 builds the first use.
7. **`indexmap` and `BTreeMap` only in pure crates**, and an `iter_over_hash_type`-safe pattern
   (5.7).
8. **Whether the Qt-to-Rust log direction is wanted** and so a shim entry (6.1).
9. **`directories` (adds `MPL-2.0`) or `etcetera`** (6.5), at stage 10.
10. **Grants in `clippy.toml` for the pure crates' bans on jiff's clock functions** (5.4).
11. **Whether `unmaintained = "all"` should also fail on an `unsound` notice** (`postcard`'s
    `heapless`): `cargo-deny` has no entry for it that this survey found.
12. **Whether the clock port is Tokio's `pause` or our own** (6.5, 7).

## 11. Criteria a candidate is judged by

The old survey's section 6 proposed eight criteria and a record format; they still hold, with
these changes. **Maintenance**: a release in twelve months, or a stated "finished" (`secrecy`);
`cargo-deny`'s `unmaintained = "all"` is the mechanical check; also read the repository (an active
repository with a year-old release, as `tracing`). **Safety**: the token count above is a proxy;
record whether the root forbids or denies `unsafe_code`; no open advisory **at the resolved
version, under the three-day rule**, not at the newest. **Weight**: crates added on each
reached target, and how many are new to the lock; a build script or a C compiler requirement
noted. **Fit**: no hidden thread, no hidden I/O or clock, no `unsafe` in a crate that forbids it,
deterministic iteration in the pure crates. **Gate**: a clean build and lint under the
configuration,
a licence on the allow-list (or a proposed entry with its reason), and no duplicate version it
would introduce. **Exit**: how contained. The record per adoption keeps the old format, with
"crates added" given as "new to the lock".

## 12. Sources

Registry and advisory data (all read 2026-12-08)
- crates.io API, `https://crates.io/api/v1/crates/<name>`, 140 crates.
- RustSec advisory database, `https://github.com/rustsec/advisory-db` (commit `35cac1c`).
- `cargo tree` and `cargo-deny` 0.22.3, as described in section 1; `cargo clippy` 1.100.1 on a
  probe crate.
- `gh api repos/<owner>/<repo>` for repository activity.

Local copies
- Rust 1.100.1 library source, `references/ref-docs/rust/library/std/src/sync/mod.rs`.
- Qt 6.12.1 `qtbase/src/corelib/global/qlogging.cpp` and `qlogging.h`, and
  `io/qloggingcategory.cpp`, under `references/ref-docs/qt/`.
- `references/ref-docs/cxx-qt/crates/cxx-qt-lib/src/core/qtlogging.rs`, `qtlogging.cpp`,
  `CHANGELOG.md`.
- Cargo's registry copy of each crate named (source and `Cargo.toml`): `jiff` 1.1.0, `tokio`
  1.54.1, `base64` 0.23.1, `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `oorandom` 11.1.5,
  `rand_pcg` 0.10.3, `postcard` 1.2.0, `idna` 1.1.0.

Pages
- Rust Rand Book, "Reproducibility", `https://rust-random.github.io/book/crate-reprod.html`.

Repository
- `ARCHITECTURE.md`, `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`,
  `docs/superpowers/research/stage-00/libraries.md`, `docs/ANALYZER-CONFIG.md`, `deny.toml`,
  `clippy.toml`, `crates/domain/clippy.toml`, `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`.

Recalled, not checked today: the old survey's findings on `rustls` release notes, `aws-lc-rs`
build requirements, `keyring`, KDAB's `tracing` layer, `veil`'s `toggle` feature, ICU4X's
`zerovec` `unsafe` count, GPL compatibility of each licence, the `rustls-platform-verifier`
behaviour on each OS, and the whole of its C++/KDE sections, which this survey does not revisit.
