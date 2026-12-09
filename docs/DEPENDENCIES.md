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
crates.io on 2026-12-08 or 2026-12-09. The first user takes the version current when it adds the
library, at least three days old (`.cargo/config.toml`). "May be used by" names our crates;
`deny.toml` holds the edges that are enforced today, and the first user adds the rest.

Status is one of three:

- **in the lock:** a development dependency in `Cargo.lock` (or `fuzz/Cargo.lock`) now, shown by a
  real test or run in [`TESTING.md`](TESTING.md) (Tools tried and tools waiting);
- **in `mise.toml`:** a program pinned there, shown the same way;
- **at first use:** decided, and added by the first stage whose code needs it. Some of these are
  in the lock already, at the version judged or another, through CXX-Qt or a test tool; none is
  a dependency of ours until a manifest names it, and its first user checks the lock for a
  second version before adding it.

### Errors

[Error handling](Error_Handling.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `thiserror` | 2.0.21, 2026-09-23 | Every crate that has an error `enum` | defaults | at first use | `thiserror` and `thiserror-impl` in `allowed-duplicate-crates`, with the reason: CXX-Qt's build tooling holds 1.0.69 (granted). Planted violation: none, it is a grant |
| `error-stack` | 0.8.0, 2026-08-11 | `zganda-runtime`, `zganda-cli` | defaults | at first use | A `deny.toml` edge naming those two; `disallowed-methods` for the three printable `attach` functions. Planted: a third crate depends on it; a call to `attach` |

### Domain modelling

[Domain modelling](Domain_Modelling.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `nutype` | 0.8.0, 2026-09-20 | Any crate | defaults; `regex` and `new_unchecked` stay off | at first use | Its `convert_case` duplicate (0.11 beside CXX-Qt's), put to the developer |
| `bon` | 3.10.3, 2026-10-23 | Any crate | defaults | at first use | Its `darling` duplicate, put to the developer |
| `nonempty-collections` | 1.5.0, 2026-11-25 | Any crate | defaults; not `serde` | at first use | Nothing foreseen |
| `strum` | 0.28.0, 2026-02-22 | Any crate | `derive` | at first use | Nothing foreseen |
| `enumset` | 1.1.15, 2026-10-23 | Any crate | defaults | at first use | Its `darling` duplicate (0.21 beside `bon`'s 0.24), put to the developer |
| `either` | 1.19.0, 2026-10-06 | Any crate, inside function bodies only | defaults | at first use | Nothing foreseen; it arrives with `itertools` |

### Parsing

[Parsing](Parsing.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `winnow` | 1.0.5, 2026-11-05 | Any crate that parses a grammar: the domain, the protocol crates | defaults | at first use | A fuzz target for its first grammar ([Testing](TESTING.md), rule 9) |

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
| `rusqlite` | 0.43.0, 2026-11-15 | `zganda-store` only | the store's stage chooses them (`bundled` and `collation` were resolved in the trial) | at first use | A `deny.toml` edge: the store only. Planted: another crate depends on it |

### Diagnostics

[Diagnostics](Diagnostics.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `tracing` | 0.1.44, 2025-12-18 | Crates that act on the world; never the domain, the kit, the core or the backend contract | no defaults; `std` (so no `attributes`) | at first use | A `deny.toml` edge naming the crates that may depend on it, and every `shuttle*` crate that depends on it directly (pitfalls); a ban on the `instrument` attribute if another crate's features bring it back. Planted: a pure crate depends on it |
| `tracing-subscriber` | 0.3.23, 2026-03-13 | `zganda-runtime`, `zganda-shell`, `zganda-cli` | no defaults; `registry`, `std`; `fmt` for the command line | at first use | A `deny.toml` edge naming those three. Planted: another crate depends on it |
| `console-subscriber` | 0.5.0, 2025-10-30 | `zganda-runtime`, behind a cargo feature no released build enables | defaults | at first use | What the lint table says under `--cfg tokio_unstable` (pitfalls) |

### Data

[Data](Data.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `serde` | 1.0.229, 2026-07-18 | Crates with a wire or a stored form: the store, the protocol crates, the engine, the runtime, the command line; and `zganda-testkit`, which reads the lines of the C# program under `oracle/` | `derive`, `std` | in the lock: `zganda-testkit` | Added: nothing of it in the four pure crates (the domain, the kit, the core and the generator), whose `clippy.toml` names its derives and traits in `disallowed-macros` and `disallowed-types`, while an entry left unused in a manifest fails Cargo's `unused_dependencies` in `build-release`. The backend contract has no `clippy.toml` and is not covered. Planted: the domain derives `Deserialize`; the domain names it unused |
| `serde_json` | 1.0.157, 2026-12-07 | As `serde` | defaults | in the lock: `zganda-testkit` | Added: a floor of 1.0.157 in the manifest, as older versions carry RUSTSEC-2026-0649, -0650 and -0659; its `json!` macro, `Value` and its reading and writing functions in the pure crates' `clippy.toml` |
| `indexmap` | 2.14.2, 2026-09-05 | Any crate | no defaults; `std` | at first use | In a pure crate: `hashbrown::HashMap` and `HashSet` in the pure crates' `disallowed-types`. Planted: a pure crate names one |
| `itertools` | 0.15.0, 2026-06-16 | Any crate | defaults | at first use | Nothing foreseen |
| `jiff` | 1.1.0, 2026-12-02 | Every crate but the kit | pure crates: no defaults, `alloc` only; elsewhere `std` | at first use | Nine `disallowed-methods` entries in the pure crates' `clippy.toml` for the functions that reach the clock, the environment or the zone database (pitfalls). Planted: a pure crate calls `Timestamp::now` and `in_tz` |
| `icu_normalizer`, `icu_casemap` | 2.4.0, 2026-10-22 | `zganda-domain`, `zganda-store` | defaults (compiled data) | at first use | Nothing foreseen |
| `icu_collator` | 2.4.1, 2026-12-03 | `zganda-store` | defaults (compiled data) | at first use | Nothing foreseen |
| `unicode-segmentation` | 1.13.3, 2026-06-01 | `zganda-domain` | defaults | at first use | Nothing foreseen |
| `idna` | 1.1.0, 2025-08-21 | `zganda-domain` | defaults | at first use | Nothing foreseen |
| `unicode-security` | 0.1.3, 2026-11-02 | `zganda-domain` | defaults | at first use | Nothing foreseen |
| `bytes` | 1.12.2, 2026-11-17 | The protocol crates, the engine, the store | defaults | at first use | Nothing foreseen |
| `bstr` | 1.14.0, 2026-11-18 | Crates that parse mail and IMAP | defaults | at first use | Nothing foreseen |

### Security primitives

[Security primitives](Security_Primitives.md).

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `secrecy` | 0.10.3, 2024-10-09 | Crates that hold a credential: the domain, the protocol crates, the engine, the runtime | defaults | at first use | Nothing foreseen |
| `rustls` | 0.23.48, 2026-12-03 | The protocol crates | defaults (the `aws-lc-rs` provider) | at first use | Duplicates of `untrusted` and `windows-sys`, put to the developer; the licences `ISC`, `BSD-3-Clause` and `aws-lc-sys`'s compound expression in `deny.toml`; `deny.toml` bans on `ring`, `native-tls` and `openssl`. Planted: a crate depends on `ring` |
| `aws-lc-rs` | 1.19.0, 2026-10-28 | Crates at the edge; never the domain, the kit, the core or the backend contract | defaults | at first use | As `rustls`, with it |
| `rustls-platform-verifier` | 0.7.1, 2026-09-24 | The protocol crates | defaults | at first use | As `rustls`, with it |
| `rand_pcg`, `rand_core` | 0.10.3, 2026-11-18; 0.10.1 | Tests, and the generator of synthetic mail; never a shipped crate's `[dependencies]` | defaults | at first use | Its `rand_pcg` duplicate (0.10 beside the 0.3.1 `shuttle` brings), put to the developer; a test that pins a known output for a known seed. Planted: the pinned value is changed |

### Testing

[Testing](TESTING.md). Each crate here is a development dependency; none enters a `[dependencies]`
table but the fuzz crate's, which is outside the workspace.

| Library | Version judged | May be used by | Features | Status | Its first user adds |
| --- | --- | --- | --- | --- | --- |
| `proptest` | 1.12.0, 2026-10-10 | Any crate's tests | defaults | in the lock: `zganda-domain`, `zganda-app` | Added |
| `proptest-state-machine` | 0.9.0, 2026-10-10 | Any crate's tests | defaults | in the lock: `zganda-app` | Added |
| `insta` | 1.49.0, 2026-10-03 | Any crate's tests | no defaults; file snapshots only | in the lock: `zganda-app` | Added |
| `trybuild` | 1.0.126, 2026-11-30 | Any crate's slow tests | defaults | in the lock: `zganda-app` | Added |
| `tempfile` | 3.27.0, 2026-03-11 | The tests of crates that touch the disk | defaults | in the lock: `zganda-runtime`, `zganda-shell` | Added |
| `libtest-mimic` | 0.8.2, 2026-03-16 | A test target with `harness = false` | defaults | in the lock: `zganda-shell` | Added |
| `shuttle` | 0.9.11, 2026-12-02 | The unit tests of a crate that owns threads, through its `sync` module | defaults | in the lock: `zganda-runtime`, under `cfg(test)` | Added |
| `criterion` | 0.8.2, 2026-02-04 | `zganda-bench` | no defaults; `cargo_bench_support` | in the lock: `zganda-bench` | Added |
| `gungraun` | 0.20.1, 2026-11-28 | `zganda-bench`; run on Linux only | defaults | in the lock: `zganda-bench`; `gungraun-runner` in `mise.toml` on Linux, moved with it by one Renovate rule | Added |
| `libfuzzer-sys` | 0.4.13, 2026-06-04 | `fuzz/` only (licence `NCSA`, allowed in `fuzz/deny.toml` alone) | defaults (brings `arbitrary`) | in the lock: `fuzz/Cargo.lock` | Added |
| `turmoil` | 0.7.2, 2026-04-24 | The tests of a protocol crate with a connection of its own | its first user's choice | at first use | Its first real test and its row in `TESTING.md`'s verification log. Planted: a defect of the kind the tool exists for |
| Rust nightly | `nightly-2026-12-05`, minimal profile | Building the fuzz targets; never `just ci` | none | in `mise.toml`; Renovate moves the date weekly | Added |
| `cargo-fuzz` | 0.13.2, 2026-06-09 | `fuzz/` | none | in `mise.toml` | Added |
| `cargo-llvm-cov` | 0.9.3 | Every crate that links no Qt | the stable toolchain's `llvm-tools` component | in `mise.toml` | Added |
| `cargo-mutants` | 27.1.0, 2026-06-02 | The pure crates | none | in `mise.toml` | Added |

Tokio's paused clock (`test-util`, above) and Qt's `QAbstractItemModelTester` wait for the code
they test, as `turmoil` and `shuttle-tokio` do; each is added with its first real test.
`loom`, Kani and Miri each wait for a trigger, which [`TESTING.md`](TESTING.md) (Not used) names.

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

1. **`rest_pattern_accessible_field` and `unneeded_field_pattern` contradict each other** on a
   struct variant whose fields are all ignored: whichever way the pattern is written, one of
   the two fires.
2. **`variant_size_differences` fires on an error `enum` with one wide payload.**
3. **`panic_in_result_fn` forbids an assertion in a test that returns `Result`.** Return `()`
   and unwrap.
4. **`dead_code_pub_in_binary` fires on a library's unit-test build** when no test uses a public
   item: one unit test that does, or `[lib] test = false`.
5. **`jiff`'s clock entries name functions that exist only when another crate enables `std`.**
   Built alone, a pure crate's Clippy warns that the path in `disallowed-methods` cannot be
   found. Clippy's `allow-invalid` setting on those entries is the developer's to give, when
   `jiff` arrives.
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
    `rand_core` 0.6, `rand_pcg` 0.3.1, and `tracing` 0.1.44,** all test-only. `cargo deny` reads
    development dependencies too, so the `deny.toml` edge that `tracing`'s first user writes must
    name every `shuttle*` crate that depends on it directly (today `shuttle`, `shuttle-engine`,
    `shuttle-schedulers` and `shuttle-std`; `cargo tree -e normal,dev -i tracing --workspace`
    lists them), or the gate refuses the lock as it stands.
13. **libFuzzer on macOS gets no hint from a comparison of several bytes at once,** such as
    `starts_with(b"zg!")`, which becomes one `bcmp` call. A crash behind one needs a corpus file
    holding the bytes ([`TESTING.md`](TESTING.md), The fuzzer).
14. **`cargo-mutants` mutates function bodies and operators, not method calls.** A test that stops
    checking a call's result shows only when a body mutant then survives.
15. **The pinned nightly's minimal profile has no Clippy.** The fuzz crate is linted with the
    stable toolchain.

## The shell's libraries

`zganda-shell` builds against the Qt that `mise.toml` pins (`ZGANDA_QT_VERSION`) and the KDE
libraries that [`kde/pins.toml`](../kde/pins.toml) pins, built into the prefix by `just kde`.
[`crates/shell/build.rs`](../crates/shell/build.rs) names what is linked.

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
| Qt Quick Test | The interface tests, linked into `zganda-test-qml` alone: loading it enables the QML debugger, which the window must not do |

### KDE libraries

Linked by the shell, and called from Rust through `src/kde.rs`:

| Library | Purpose |
| --- | --- |
| KIconThemes | Chooses the icon theme before the application object exists |
| KColorScheme | The colour-scheme manager, so the window follows the system's light or dark scheme |
| KI18n | The translation domain: every string the user reads goes through it (rule 9) |
| KI18nQml | KDE's translation context for each QML engine, for `i18n()` in QML |

Built into the prefix and reached from QML or as plug-ins, not linked:

| Library | Purpose |
| --- | --- |
| Kirigami | The interface's components, used before any of our own |
| Kirigami Addons | Components Kirigami lacks (forms, dialogs), used before any of our own |
| qqc2-desktop-style | The Qt Quick Controls style that paints with the desktop's `QStyle` |
| Breeze | The `QStyle` plug-in the desktop style paints with |
| Breeze Icons | The icon theme |
| Sonnet | Spell checking; the desktop style's text fields load its QML module |
| KConfig, KCoreAddons, KGuiAddons, KWidgetsAddons, KArchive, KCrash, KWindowSystem | What the libraries above require: KArchive for KIconThemes, KCrash for Kirigami Addons, and so on |
| Extra CMake Modules, Plasma Wayland Protocols | Build-time: KDE's CMake modules, and the Wayland protocols KGuiAddons and KWindowSystem need on Linux |
| KCodecs, KItemViews, KGlobalAccel, KConfigWidgets, KXmlGui, KService, Solid, KNotifications, KCompletion, KBookmarks, KJobWidgets, KIO, KCMUtils | Linux only: Breeze requires KCMUtils, which requires the rest; Kirigami Addons requires KGlobalAccel |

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
