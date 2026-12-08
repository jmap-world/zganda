# Stage 1: Testing method and foundational libraries

**Status:** approved by the developer on 2026-12-09. Names of crates and files are provisional.

This document designs stage 1 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.1 there). The stage decides, once and before any layer is written, how zganda does the things
every crate does: how it fails, models its domain, parses, runs work at the same time, logs,
carries data, reaches its database, holds secrets and tests itself. It adds no mail behaviour.

Two documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§6 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 2" below is rule 2 of its §4.

The research behind every choice is in
[`docs/superpowers/research/stage-01/`](../research/stage-01/): eight reports, each with the
field of candidates, what the gate said about a trial build, and what was not measured.

## 1. Intent

A layer that is built before the project has decided how it handles errors, text, time or
concurrency grows habits of its own, and the next layer grows different ones. Stage 1 exists to
prevent that. Its subject is every library whose existence, architecture or API has a material
effect on the whole application, and the strategy each one serves: a coherent answer to "how does
zganda do this?" for each area, which a programmer reads before writing code in it.

The developer made each choice during the design of this stage, one question at a time, with the
field of candidates and the trial results in front of them. This document records those choices,
says what the stage builds to support them, and says what every later stage owes when it first
uses one of the libraries.

## 2. Goals, non-goals and anti-goals

### Goals

- **Nine strategies, each a short living document** in `docs/`, linked from `AGENTS.md`: errors,
  domain modelling, parsing, async and concurrency, storage access, diagnostics, data, security
  primitives, and testing. Each states rules, shows the shape of the code, and names what is not
  used and why.
- **`docs/TESTING.md` tried on a build:** every test tool that has code to test in stage 0's
  crates is shown working under the gate by one real test.
- **`docs/DEPENDENCIES.md`:** the record of every library decided, where it may be used, and
  what the stage that first uses it must add and prove.
- **A rule for every later SPEC:** it starts by surveying existing crates, so that nothing is
  written that an established library already does.

### Non-goals

- **No harness, recipe or workflow.** The umbrella's §6.2 gives stage 2 the model-test harness,
  the fake backend and its contract suite, the controllable clock, the fuzzing recipe and its
  hand-started workflow, the corpus and its replay, and the benchmark harness and its group. The
  developer decided that the coverage and mutation recipes and their scheduled workflow are
  stage 2's as well. Stage 1 shows each tool by one run of its plain command, no more.
- **No library enters a manifest before its first use,** except the test tools shown in this
  stage. Tokio, `rusqlite`, `rustls` and the rest are decided here and added by the stage that
  first writes code with them.
- **No crate particular to one stage is chosen here:** a MIME parser, an IMAP codec, an HTTP
  client, a keyring library. Each belongs to the SPEC of the stage that needs it.

### Anti-goals

- **A list of crates with no strategy behind it.** A crate is named because a rule needs it.
- **A gate that has not been seen to fail.** No ban or check is recorded as holding until it
  has failed on a planted violation, in the stage that adds it (rule 5).
- **A grant given in advance.** A duplicate-version grant or a lint-table entry is put to the
  developer with the measured evidence when the crate arrives, not assumed from a trial build.
- **A rule nobody chose.** Every rule in a strategy file was put to the developer as a question;
  a statement the research made and the developer did not keep is not in the file.

## 3. Decisions

Every row was decided by the developer on 2026-12-09. The living statement of each strategy is
its file in `docs/`; this table is the record of the moment.

| Area | Decision | File |
| --- | --- | --- |
| Scope | Stage 1 settles a strategy per area and every library with a material effect on the application, not a library per need | |
| Later libraries | A crate particular to one stage is chosen by that stage's SPEC, which begins by surveying existing crates | |
| Errors | One closed error `enum` per crate with `thiserror` 2, a variant only where a caller acts on it; reports with `error-stack` in the runtime and the command line only, carrying typed values printed by hooks; `Private<T>` of our own and `secrecy` for credentials; no `catch_unwind`; the `thiserror` duplicate is granted | [`Error_Handling.md`](../../Error_Handling.md) |
| Domain modelling | `nutype` wherever it can express the type; `bon` builders; `nonempty-collections`; named enums, `Either` only as plumbing; `strum` and `enumset` | [`Domain_Modelling.md`](../../Domain_Modelling.md) |
| Parsing | `winnow` for every grammar we write; no regular expression for a grammar | [`Parsing.md`](../../Parsing.md) |
| Async | Tokio, multi-thread, a few fixed workers, owned by the engine, with `tokio-util`; only the engine spawns; a push is never raced against cancellation; `reserve()` then `send`; no lock crosses a crate boundary; traits as `-> impl Future + Send`, generic, no `dyn`; no Tower in our code; `futures-core` and `futures-util`; `tokio::sync` where an end is a task and `std` between threads; `backon` for the back-off schedule only | [`Async_And_Concurrency.md`](../../Async_And_Concurrency.md) |
| Storage access | `rusqlite` behind the writer thread; the store stays synchronous; a store call that has started finishes | [`Storage_Access.md`](../../Storage_Access.md) |
| Diagnostics | `tracing` in effectful crates only, without `#[instrument]`; a fault is logged once, where it is handled; a field is an identifier, a number or a closed `enum`; `tracing-subscriber` in the runtime and the shells; a developer-only `tokio-console` build | [`Diagnostics.md`](../../Diagnostics.md) |
| Data | `serde` on private wire types in effect crates only; ordered `std` collections and `indexmap`; `itertools`; `jiff` with the clock banned in pure crates; ICU4X, `unicode-segmentation`, `idna`, `unicode-security`; `bytes` in flight and `bstr` for raw text | [`Data.md`](../../Data.md) |
| Security primitives | One cryptography family: `rustls` with `aws-lc-rs` and the platform verifier; `rand_pcg` for seeded generation | [`Security_Primitives.md`](../../Security_Primitives.md) |
| Testing | `proptest` and `proptest-state-machine`; `insta` file snapshots; `trybuild`, `tempfile`, `libtest-mimic`; `criterion`, and `gungraun` on Linux; `cargo-fuzz` in a crate outside the workspace, under its own copy of the lint table; `shuttle` and `turmoil`; `loom`, Kani and Miri each wait for a named trigger; coverage and mutation as measurements, never gates; Qt Quick Test with no image comparison; fakes only at named ports, each with a contract suite | [`TESTING.md`](../../TESTING.md) |
| Not ruled out | Actor libraries, `rayon`, transactional memory, persistent collections and typestate crates: none is adopted, and a later stage may propose one | |
| Nightly | A dated nightly toolchain, for fuzzing only; never in `just ci` | |
| Linux machine | Used only for what can differ on Linux | |
| How the stage builds | Test tools now; every other library at first use (§4) | |
| Recipes and workflows | Stage 2 builds them (§2) | |
| Tools with no code to test yet | Added and shown by the stage that writes the code they test (§5.2) | |
| Left to a later stage | Which of the three inbox shapes §15 of the architecture needs, and whether `flume` serves it (the stage that builds the core's inbox); `rusqlite`'s features and the migration library (the store's stage); IMAP framing (the IMAP stage); `chumsky` for the search grammar (its stage); `eros` for the engine alone (the engine's stage) | |

## 4. Approaches considered

How should the chosen libraries be put on a build? Stage 0's crates hold placeholder code only.

| Approach | What it gives | What it costs |
| --- | --- | --- |
| **A proving crate.** One test-only crate holds a small use of every library | Every grant and ban lands now and is seen to fail on a planted violation; Renovate and the advisory check watch the whole foundation from today | A few hundred crates and a C build in the gate before any feature uses them; code that exists only to be evidence |
| **In the owning crates,** on the placeholder code | Evidence sits where the real code will be | Contrived uses for libraries with no natural one yet; stage 1 starts shaping crates later stages own |
| **Test tools now, the rest at first use** | The lock holds only what is used; each library arrives with real code | No gate for those libraries is proved now; each first user carries the work |

**Chosen by the developer: test tools now, the rest at first use.** The cost is met by §7: for
every library decided here, `docs/DEPENDENCIES.md` records exactly what its first user must add
and prove, so the work is deferred but not forgotten. The umbrella's closing condition for this
stage is reworded to match (Appendix A).

## 5. What the stage delivers

### 5.1 The strategy files

Nine files in `docs/`, written during the design of this stage and linked from `AGENTS.md` under
"How the code does things". They are living documents: each states current thinking and is
rewritten in place when the thinking changes, with no note of what it said before.

The stage finishes them: every code example in a strategy file compiles under the gate's lints
in a scratch build, and a rule that a build contradicts is put to the developer and rewritten.

### 5.2 `docs/TESTING.md`, tried on a build

Each tool below is added as a development dependency or a pinned tool and shown by one real
test of stage 0's code. The tests named are proposals; the PLAN fixes them.

| Tool | Shown by | Where | Run by |
| --- | --- | --- | --- |
| `proptest` | A property of `PlaceholderCount::parse`: printing then parsing gives the same value | `zganda-domain` | the fast group |
| `proptest-state-machine` | A model test of `update`: a generated sequence of events against a small reference | `zganda-app` | the fast group |
| `insta` | A file snapshot of a view model, shown as text written for the test | `zganda-app` | the fast group |
| `trybuild` | One thing stage 0's code forbids at compile time | the crate that forbids it | the slow group |
| `tempfile` | One existing or new test that needs a directory | `zganda-runtime` or `zganda-cli` | the group that test is in |
| `libtest-mimic` | The shell's Qt Quick Test files, one nextest result per test function | `zganda-shell` | the slow group |
| `shuttle` | A schedule test of the runtime's core thread and its channel | `zganda-runtime` | the fast group |
| `criterion` | A benchmark of `PlaceholderCount::parse` | `zganda-domain` | its plain command |
| `gungraun` | The same benchmark as an instruction count | `zganda-domain`, on `zganda-linux` | its plain command |
| `cargo-fuzz`, `libfuzzer-sys`, `arbitrary` | A target that feeds bytes to a `fuzz_one` function beside `PlaceholderCount::parse` | `fuzz/` | its plain command, on the nightly |
| `cargo-llvm-cov` | A coverage run of the Rust crates outside the shell | tool | its plain command |
| `cargo-mutants` | A mutation run of `zganda-domain`, `zganda-kit` and `zganda-app` | tool | its plain command |

Four tools are decided and have nothing in stage 0's code to test. The developer decided that
each is added, and shown by its first real test, by the stage that writes the code it tests:

| Tool | Waits for |
| --- | --- |
| `turmoil` | The first protocol crate with a connection of its own |
| `shuttle`'s Tokio wrapper, and Tokio's paused clock | The engine's first task |
| `QAbstractItemModelTester` | The shell's first list model |

`docs/TESTING.md` is extended by what the builds show: how a failing property is reproduced and
kept, the default case counts, which sanitisers run with the fuzzer, which tools are tried in the
repository and which wait, and a verification log, to the standard of
`docs/ANALYZER-CONFIG.md`.

### 5.3 `docs/DEPENDENCIES.md`

One page, holding:

- **The criteria** rule 3 judges a candidate by: fit with the architecture's principles; what
  the gate says about code written with it; maintenance (releases in the last year, owners,
  advisories); what it adds to the lock file; `unsafe` and effects (threads, environment, clock,
  files); licence; and the strongest alternative, with the reason it lost.
- **The register of decided libraries,** by area, each with: the version judged and its date;
  the crates that may depend on it; the features to enable; its status (in the lock, or at first
  use); and what its first user adds (§7).
- **Pitfalls the trial builds met** (§13, item 4), for the stage that meets one.
- **The shell's libraries:** the Qt modules and KDE libraries stage 0 built, each with the
  purpose it serves.
- **How a later stage records what it adopts:** a row in the register, in the same form.

It links to the strategy files and repeats none of their rules.

### 5.4 Tools

- **Pinned in `mise.toml`,** the one place a tool's version is written: the dated nightly
  toolchain, `cargo-fuzz`, `cargo-llvm-cov` and `cargo-mutants`. How mise pins a second Rust
  toolchain beside the stable one is confirmed against its documentation and a build (rule 8).
- **Renovate moves each new pin,** the nightly's date included, as it moves every other. If no
  datasource of Renovate's can follow a dated nightly, that is reported at the checkpoint (§14).
- **`gungraun`** runs under Valgrind, which is installed in `zganda-linux` and recorded in
  `docs/PLATFORMS.md`. Whether it needs a runner program at the library's exact version, and how
  the two are then kept alike, is confirmed on the build and reported at the checkpoint.
- **No recipe and no workflow** is added (§2). `docs/TESTING.md` records the plain command that
  runs each tool, for stage 2 to wrap.

### 5.5 The fuzz crate

- **`fuzz/`** follows cargo-fuzz's layout: its own workspace table and lock file, outside
  `crates/*`. The gate and the stable toolchain do not build it. Renovate moves its lock file.
- **It carries a copy of the workspace's lint table,** kept alike by hand as the pure crates'
  `clippy.toml` files are, and is built with warnings as errors. If the output of
  `fuzz_target!` trips a lint, the case goes to the developer with the narrowest exclusion
  (rule 2).
- **A function `fuzz_one(bytes: &[u8])`** sits beside the parser, in the parser's own crate. It
  is ordinary code under the gate; the target calls it.
- **Its dependencies are checked** by a `cargo deny` run of its own, whose configuration allows
  what libFuzzer needs.

The corpus and its replay are stage 2's. One finding goes with them: the pure crates' Clippy
configuration bans the standard library's file functions in tests too, so a test in a pure crate
cannot read a corpus directory.

### 5.6 The synchronisation module

`shuttle` checks code that takes its threads, locks and channels from `shuttle`'s own types. The
runtime therefore reaches `std::thread` and `std::sync` through one module, which a test build
replaces with `shuttle`'s. Whether the switch is a `cfg` or a cargo feature is measured in this
stage and put to the developer with what each needs (§13).

## 6. Configuration: what lands now and what waits

**Now,** with the test tools: `REUSE.toml` covers snapshot files and proptest's saved cases;
`fuzz/` has its lint table and its `cargo deny` configuration; licences that the new development
dependencies bring are added to `deny.toml` and `LICENSES/` as the graph requires.

**At first use,** by the stage that adds the library: its `multiple_crate_versions` grant, its
`deny.toml` edges and licences, its Clippy bans, and its planted violations (§7).

## 7. What a later stage owes

**Every SPEC begins by surveying existing crates** for each need it has, and proposes each
dependency to the developer on its own (rule 3). This goes into the umbrella's §8 list.

**The first user of a library decided here** adds it at the version current then, with the
features the register names, and adds and proves what the register lists for it:

| Library | Its first user adds | Planted violation |
| --- | --- | --- |
| `thiserror` 2 | `thiserror` and `thiserror-impl` in `allowed-duplicate-crates`, with the reason (granted) | none: a grant |
| `error-stack` | A `deny.toml` edge: the runtime and the command line only. `disallowed-methods` for the three printable `attach` functions | A third crate depends on it; a call to `attach` |
| `nutype` | Its `convert_case` duplicate, put to the developer | none |
| `enumset`, `bon` | Their `darling` duplicates, put to the developer | none |
| `tracing` | A `deny.toml` edge naming the crates that may depend on it; a ban on the `instrument` attribute if another crate's features bring it back | A pure crate depends on it |
| `tracing-subscriber` | A `deny.toml` edge: the runtime and the two shells | Another crate depends on it |
| Tokio, `tokio-util` | The `deny.toml` entry for Tokio rewritten to name the engine, the protocol crates and every third-party crate that depends on it; a ban on `tokio::spawn` outside the engine | The store depends on Tokio; a protocol crate calls `tokio::spawn` |
| `backon` | Default features off; a ban on its `retry` combinator | A call to it |
| `rusqlite` | A `deny.toml` edge: the store only | Another crate depends on it |
| `serde` | Nothing in the manifests of the pure crates and the backend contract | A pure crate depends on it |
| `jiff` | `alloc` only in pure crates; nine `disallowed-methods` entries in their `clippy.toml` for the functions that reach the clock, the environment or the zone database | A pure crate calls `Timestamp::now` and `in_tz` |
| `indexmap` in a pure crate | `hashbrown::HashMap` and `HashSet` in the pure crates' `disallowed-types` | A pure crate names one |
| `rustls`, `aws-lc-rs`, the platform verifier | Duplicates of `untrusted` and `windows-sys`, put to the developer; the licences; `deny.toml` bans on `ring`, `native-tls` and `openssl` | A crate depends on `ring` |
| `rand_pcg` | A test that pins a known output for a known seed | The pinned value is changed |
| `turmoil`, `shuttle`'s Tokio wrapper, the paused clock, the model tester | Its first real test, and its entry in `docs/TESTING.md`'s verification log | A planted defect of the kind the tool exists for |

A grant marked "put to the developer" is foreseen from a trial build and is not given by this
document, with one exception the developer has already given: `thiserror`.

## 8. Changes to `ARCHITECTURE.md` and the umbrella

Rule 4: proposed here, and made in place with this document's approval, stating the current
design with no note of what the text said before.

| Section | Change |
| --- | --- |
| §6 | The sentence on third-party crates points to the strategy files and `docs/DEPENDENCIES.md`. Tokio is stated as chosen, with its shape and its owner. The backend's traits are written `-> impl Future + Send` and used generically. The pure crates and the backend contract depend on neither `serde` nor `tracing`. One cryptography family |
| §7 | A type that holds private content writes `Debug` by hand and prints no content. A point in time is a newtype per meaning; a zone is a value given to pure code. A parser returns the tolerances it applied as data. A set of an open registry is an ordered set of the open type |
| §8 | `rusqlite` is named as the library |
| §11 | Only the engine spawns. A push is never raced against cancellation; one that cannot end is recorded as unknown |
| §12 | The engine wraps its channel types, so that no other crate names Tokio. A serialiser is derived only on private wire types in the crates that own a wire or file format |
| §15 | The inbox rule says that its channel shape is decided by the stage that builds it: as written, one bounded inbox with a sender that never waits cannot be one channel |
| §16 | A variant carries typed data, never a string. Privacy is held by type. A fault becomes a code in one function in the runtime. Reports are built only at the edges. The sentence on a runtime catching a task's panic says instead that under abort no runtime can catch it |
| §17 | "The engine converges" is a model test and "never sent twice" an enumeration over the sender's own break points; "the store survives a crash" is an enumeration over the writer's own list of steps. Test and benchmark builds unwind; the development and release profiles abort |
| §21 | The decisions table is brought up to date |

The umbrella: §6.1 is rewritten as in Appendix A and §6.2 gains what Appendix B lists; §8 gains
the survey rule of §7; the two rows of §3 that describe this stage are rewritten to match.

Not proposed, and left to the stage named: where the grammars of the message formats live, in the
domain crate or in a pure crate of their own (the stage that writes the first of them).

## 9. Standards, interface, threats, register and platforms

- **Standards (rule 18):** none is implemented by this stage. The strategy files cite RFC 5322
  for one example, from `references/ref-standards/`.
- **Interface (rules 19 to 21):** none; the stage draws nothing.
- **Threats (rule 22):** none is added to a model that stage 4 writes. The stage does make three
  choices that stage 4 inherits: privacy held by type, one cryptography family, and trust taken
  from the operating system.
- **Register (rule 23):** one entry is expected: no free tool measures QML coverage or plants
  mutations in QML, so the strength of QML tests is not measured.
- **Platforms (rule 24):** `gungraun` runs on Linux only; `docs/PLATFORMS.md` says so. The fuzzer
  is run on the macOS host; its documentation lists Linux arm64 as working, and stage 2's
  workflow shows it. Windows is not reached: what each tool's documentation claims for it is
  read during the stage and recorded in `docs/DEPENDENCIES.md`.

## 10. Evidence that closes the stage

Shown on the branch's last commit:

1. Each tool of §5.2's first table is shown by its test or run, with the command and its output.
2. Each new check fails on a planted violation: the snapshot test fails on a changed value and
   writes no accepted snapshot; a property with a wrong law fails, saves its case and fails again
   from the saved case; the model test fails on a planted defect in `update`; the schedule test
   fails on a planted ordering bug; the compile-fail case fails when the forbidden code is made
   to compile.
3. The fuzzer finds a planted panic in `fuzz_one` within a stated time, on the host; the mutation
   run reports a mutant that a deliberately weakened test lets live.
4. `just ci` passes on the host and on `zganda-linux`; the slow group passes in one run on the
   host; `gungraun` runs on `zganda-linux`.
5. The developer approves `docs/TESTING.md` and `docs/DEPENDENCIES.md`.

**Budgets measured and recorded:** the fast group's time before and after the test tools, on the
host, against stage 0's limits; the clean build time added; one fuzz target's executions per
second; a mutation run's duration on the three pure crates.

## 11. Slow tests

Slow: the `trybuild` case (2.6 to 4.2 s each in the trial) and the Qt Quick Test harness, which
opens a window. The fast group covers the code they touch by its other tests; nothing is covered
by a slow test alone. The benchmarks, the fuzzer, coverage and mutation are run by their plain
commands in this stage; stage 2 places each in its group.

## 12. Test servers

None; the stage reaches no server.

## 13. Foreseen conflicts, for the developer

1. **Duplicate versions from the test tools.** The trial builds were scratch workspaces, not this
   lock file. If a tool brings a second version of a crate already locked,
   `multiple_crate_versions` fails; each case is reported with its dependency path and the
   narrowest grant.
2. **`shuttle`'s switch.** A `cfg(shuttle)` needs an entry in the root lint table's `check-cfg`;
   a cargo feature puts a test-only feature on a shipped crate, which `docs/TESTING.md` rule 13
   speaks against. Both are measured, and the developer chooses.
3. **The fuzz crate's macro.** Whether `fuzz_target!` passes the lint table is not known until
   the nightly is installed (§5.5).
4. **Lints that later code will meet,** recorded in `docs/DEPENDENCIES.md` as pitfalls and put
   to the developer by the stage that meets one: `rest_pattern_accessible_field` and
   `unneeded_field_pattern` contradict each other on a struct variant whose fields are all
   ignored; `variant_size_differences` fires on an error `enum` with one wide payload;
   `panic_in_result_fn` forbids an assertion in a test that returns `Result`;
   `dead_code_pub_in_binary` fires on a library's unit-test build when no test uses a public
   item.
5. **`jiff`'s clock entries** point at functions that exist only when another crate enables
   `std`; built alone, a pure crate's Clippy warns that the path is unreachable. Clippy's own
   `allow-invalid` setting on those entries is the developer's to give, when `jiff` arrives.
6. **The `tokio-console` build** needs `--cfg tokio_unstable`; it arrives with Tokio, and its
   stage reports what the lint table says.

## 14. What the stage needs from the developer

- **Approval of this document,** and of the changes in §8.
- **Renovate enabled** (the umbrella's §10), since the stage begins by reading its first run.
- **One checkpoint,** when every tool has been tried: the conflicts of §13 with their evidence,
  the measured budgets, and what §5.4 found about the nightly's pin and `gungraun`'s runner.
- **Approval of `docs/TESTING.md` and `docs/DEPENDENCIES.md`** at the end.

## 15. Left to the PLAN

The exact tests of §5.2; the layout of `fuzz/`; the order of work; which trial packages under
the scratch directory are rebuilt in the repository and which are only cited; how the planted
violations of §10 are made and removed.

## Appendix A. The umbrella's §6.1, rewritten

> #### 6.1 Testing method and foundational libraries
>
> - **For:** deciding once, under a gate already trusted, how the project does what every crate
>   does, before any layer grows habits of its own.
> - **Delivers:**
>   - a strategy for each area that crosses the crates, as a short living document in `docs/`
>     linked from `AGENTS.md`: errors, domain modelling, parsing, async and concurrency, storage
>     access, diagnostics, data, security primitives and testing; each with its rules, the shape
>     of the code, the libraries it stands on and what is not used;
>   - `docs/TESTING.md`, the testing strategy, tried on a build: the kinds of test and the tool
>     for each, in Rust and for QML; how a property is written, reproduced and kept; where
>     fuzzing applies and how; how time, randomness, the file system and the network are
>     controlled; what makes a test good here; and how the strength of the tests is measured;
>   - `docs/DEPENDENCIES.md`: the criteria rule 3 judges a candidate by; every library decided,
>     with where it may be used and what its first user must add and prove; the shell's Qt
>     modules and KDE libraries, each with its purpose; and how a later stage records what it
>     adopts.
> - **Assesses:** for each area, the libraries the Rust and Qt communities have settled on,
>   judged against the architecture and by a trial build under the gate, not by popularity. It
>   begins by reading Renovate's first run.
> - **Stops at:** the harnesses, recipes and workflows, which are stage 2's, and at the
>   manifests: a test tool is shown by one real test on stage 0's code, and every other library
>   joins a manifest when a stage first uses it.
> - **Closes when:** the developer has decided each library; each test tool with code to test
>   in stage 0's crates is shown working under the configuration by one real test; the developer
>   approves `docs/TESTING.md` and `docs/DEPENDENCIES.md`.

## Appendix B. What the umbrella's §6.2 gains

Stage 2's "Delivers" also names: the fuzzer's corpus, kept in the repository, and its replay on
the stable toolchain in the fast group, from a crate that may read files; and recipes for
coverage and mutation, with a scheduled workflow that runs both as measurements.
