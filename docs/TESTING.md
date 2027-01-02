# Testing

How zganda's tests are written. `ARCHITECTURE.md` §17 lists each guarantee and its evidence; this
says how that evidence is made. `cargo-nextest` runs the Rust tests in two groups: the fast group
runs in `just ci`; the slow group runs once at a stage's end, and in CI weekly and on request. A
third tier, the live tier, needs a container engine and runs real servers, in CI weekly and on
request (The live tier).

At a stage's end the host, the machine the developer works on, runs `just ci`, and the developer's
Linux amd64 desktop (`docs/PLATFORMS.md`) runs `just test-slow` inside KDE's Flatpak SDK while the
pull request's CI runs. Each runs once; after a failure only what failed runs again. Fuzzing,
mutation, coverage, the live tier and the check of the snapshot files are no part of a stage: the
workflows run them over everything, and what they find is fixed in the work under way. One of them,
`all-tests.yml`, runs every test weekly, on Monday at 04:17 UTC, and on request, by calling the
others, each of which can also be run alone.

An agent implementing or reviewing a task runs the fast group and the tests the task added or
changed, never the whole slow group. Each task adds the kinds of test its change calls for, by the
table below, so that the long runs grow with the code: a property for each law, a fuzz target for
each reader of untrusted bytes, a live check for each exchange with a server.

## Kinds of test

Choose the kind from the claim, then use its tool.

| A pass means | Tool | Group |
| --- | --- | --- |
| This input gives this output | `#[test]` | fast |
| The core, given this model and event, asks for these effects | a table of `update` calls, each effect resolved by hand, through `zganda-kit`'s `testing` module, and its event fed back (The core) | fast |
| The core, given the same inputs again, gives the same models, effects, changes and view models | the inputs of one run given to two fresh drivers (The core) | fast |
| A law held for many generated inputs | `proptest` | fast at 256 cases; slow at 10,000 (rule 3) |
| After every step of a generated sequence, the system agreed with a simple reference | `proptest-state-machine` | fast at 256 cases; slow at 10,000 (rule 3) |
| It held at every one of a listed set of points | a loop over a list the code itself provides | fast |
| A script under `tools/` gives this output | `bun:test` (Bun's own runner, no package), in `tools/**/*.test.ts` beside the script, run by `just scripts` | fast |
| Each file of a directory passes one check: a saved fuzz input, a recorded exchange, a malformed message | `zganda-testkit`'s `files` module: one test per file, named for it, through `libtest-mimic` | fast |
| The register of what servers do differently, the recordings it cites and the server table agree; every recording parses, holds no credential and names only reserved domains | `zganda-testkit`'s `register` and `warc` modules, one test per recording through `libtest-mimic` | fast |
| A real server answers a seeded account over each protocol it is listed for, and each recording taken again equals the tracked one | `tools/servers.ts live`, through `just live` (The live tier) | live |
| A client's exchange survives a cut at each point of the proxy's table, and the server's own state says whether the request took effect | Toxiproxy, driven by the same script (The proxy) | live |
| The whole core, from an event to the rows it shows, works on a real store with real threads | the integration test of `zganda-runtime`, through the handle, with a shell that records and no Qt (The runtime) | fast |
| The output is what a person reviewed | `insta`, text snapshots | fast |
| These bytes are exactly the reviewed ones | `insta`, binary snapshots (A snapshot) | fast |
| A parser that shares no code with ours reads our output as our record says | the foreign oracle: MimeKit, through `zganda-testkit`'s `oracle` module (The oracle) | slow |
| No bytes make a parser panic, hang or exhaust memory | `cargo-fuzz`, on Linux; every saved input is replayed as plain tests | fuzzing: weekly and on request; replay: fast |
| This code does not compile | `trybuild` (A compile-fail case) | slow |
| No order of threads breaks it | `shuttle`, in the unit tests of `zganda-runtime` and `zganda-store` | fast; the full versions of a few, in a module named `slow`: slow |
| It survives a network that drops, delays and partitions | `turmoil` | fast |
| A list model keeps Qt's model contract | `QAbstractItemModelTester`, from Rust, in its `Fatal` mode, one process per trial (Item models and the event loop) | fast |
| The interface behaves | Qt Quick Test, off screen, one result per test function through `libtest-mimic` | slow |
| The event loop is never held past its budget | Qt Quick Test with the stall detector (`tst_million.qml`), run under the release build of `zganda-test-qml`; the measuring probe's opening checks (`tst_measure.qml`) (Item models and the event loop) | slow; `just measure-lists` |
| This operation costs this much | `criterion`; `gungraun` instruction counts on Linux, failing the run past a limit; both recorded by `just bench` | neither: `just bench` (Benchmark records) |

## Rules

1. **Use the weakest kind that carries the claim.** A parser has examples first, a property when
   it has a law, a fuzz target when it reads untrusted bytes.
2. **A generator builds a value through the constructor the program uses,** so a shrunk value is
   still valid. No generator is derived from a type's fields.
3. **No case count and no seed in source.** The environment sets them, so that a run can ask for
   many more. The fast group runs proptest's default of 256 cases a property, except where a case is
   too slow for the fast group's limit: such a property sets a smaller count in source, which
   `PROPTEST_CASES` replaces whenever it is set, as the store's do (The store). `just test-slow`
   runs every property and model test again, at 10,000 cases unless the caller's `PROPTEST_CASES`
   says otherwise: the slow profile's filter, `test(/(^|::)(props|models)::/)`, takes every test in
   a module named `props` or `models`, at the root of a test binary (`props::…`) or inside another
   module (`parse::props::…`). A module named `slow`, at any depth, is slow-only: the fast profile
   leaves out `test(/(^|::)slow::/)` and the slow profiles take it (the `shuttle` part says what
   it holds). A property that failed keeps its saved case, committed, and the
   shrunk input also becomes an example test named for what it found. The one exception is
   `shuttle`, which reads no count from the environment, so its schedule count is in source
   (Schedule tests).
4. **A model test has three small parts:** a reference (a map or a list), a closed `enum` of
   steps, and one invariant. The system under test is the real code behind a fake port.
5. **Time is a value, randomness is an argument, the disk is a temporary directory.** Engine
   tests run on Tokio's paused clock. No test sleeps or reads the machine's clock.
6. **A fake is allowed only at a port the architecture names,** and one contract suite runs
   against both the fake and the real thing. No mocking library, and no test asserts that a
   function was called.
7. **A test asserts what can be observed:** the model after the events, the effects returned, the
   rows in the store, the bytes on the wire.
8. **A snapshot is a file, changed by a person and read in review.** CI never writes one. A text
   snapshot shows text written for the test, or the text form of a value that has one: a value's
   own text form is a format, and a snapshot locks it. It shows no serialised form of a composite
   domain value, which has none. A binary snapshot holds bytes that must be exact, such as a
   generated message.
9. **Every parser of untrusted bytes has a `fuzz_one(bytes)` function beside it,** and a fuzz
   target that calls it. The fuzz crate lives outside the workspace, on its own dated nightly
   toolchain, under a copy of the workspace's lints. A target's inputs are kept in three tracked
   directories: `fuzz/seeds/<target>/`, written by hand; `fuzz/corpus/<target>/`, what the fuzzer
   found and a person kept; and `fuzz/regressions/<target>/`, every input that once made the
   target fail. A crash is promoted by copying its file unchanged into `regressions` and fixing
   the code; where the bug is worth a sentence, an example test named for what it found is added
   too. The crate that owns the parser replays all three directories on the stable toolchain in
   the fast group, one test per file (The fuzzer).
10. **The crates that own threads take their synchronisation types from one module,** which a
    test build replaces with `shuttle`'s. A protocol crate's connection code runs on `turmoil`'s
    network in tests.
11. **An interface test asserts properties, geometry, focus, signals, model rows and accessible
    names.** Rendered images are not compared; a single pixel is read only where a colour is the
    behaviour.
12. **A test is named for the behaviour, as a sentence:** `outbox_sends_each_message_once`. Unit
    tests sit in `#[cfg(test)] mod tests` beside the code. A crate has at most three test
    targets: `tests/integration.rs`, its one integration test binary; `tests/slow.rs`, its slow
    tests, the one target the slow group takes whole; and `tests/corpus.rs`, with
    `harness = false`, which replays its fuzz targets' inputs. Properties are in a module named
    `props`, models in `models`, at any depth of the unit tests or the integration test: the slow
    group finds a module of either name wherever it sits (rule 3); a module named `slow` holds the
    unit tests only the slow group runs. Four libraries have no
    unit-test build (`[lib] test = false`), so a `mod tests`, `props` or `models` beside their
    code would never run: `zganda-mailgen` and `zganda-testkit`, whose unit tests go in their
    `tests/integration.rs`, and `zganda-shell` and `zganda-test-abort`, exercised only through a
    QML engine or their program, in their `tests/slow.rs`. Each library's public items are used
    only from outside it, so a harness of its own builds them unused and a dead-code lint fails
    the gate ([`ANALYZER-CONFIG.md`](ANALYZER-CONFIG.md)).
13. **A helper that several crates' tests share lives in `zganda-testkit`** (`crates/testkit`):
    the per-file test, the shared `proptest` generators and the oracle's runner. Its library is
    test code, and nothing shipped depends on it: `just deny` checks normal dependencies alone
    against `deny.shipped.toml`, which bans it and the generator of synthetic mail. A crate cannot
    use the shared generators for its own types in its unit tests: the crate depends on
    `zganda-testkit` for development and `zganda-testkit` on it, Cargo accepts the cycle, but the
    unit-test build then holds two copies of the crate and fails with a type mismatch. Such a
    property goes in the crate's integration test, in a module named `props`, where the slow
    group still finds it. A pure crate may call `zganda-testkit`, which does the reading of files
    itself, so the pure crates' bans on the file functions do not fire in the caller.
14. **A flaky test is a defect.** A pass on retry is reported as a failure. The fix removes the
    dependence on time, order or the machine; it is never a longer timeout.
15. **Test and benchmark builds unwind; the program aborts on panic.** A test of the abort runs
    the real program as a child process.
16. **Coverage, mutation and benchmarks are measurements, never gates.** `cargo-llvm-cov` shows what
    no test reaches and `cargo-mutants` shows what tests reach but do not check. No percentage is a
    threshold. Each is taken at a set time: weekly, by `measure.yml`, coverage of both test groups
    over every crate, those that link Qt included; weekly too, by `mutation.yml`, mutation of
    every crate without Qt, where each missed mutant is read and a real gap gets a test; and
    a benchmark record at the end of a stage that owes a measurement (Benchmark records). The one
    budget that can fail a run is an instruction-count limit written in a benchmark, which
    `gungraun` enforces. The one other thing that fails the measuring run is a failed upload of the
    coverage to Codecov or Coveralls, which shows a broken upload and says nothing of the figures;
    neither service posts a comment or a status.
17. **A claim about a real server is shown against the server, and kept as a recording.** The live
    tier asks the server; the recording it takes is then read by the fast group, so that a later
    change to the parser or the register meets the server's own bytes without the server. A
    deviation is entered in the register only with a recording that shows it again from a reset.
    A server's address, release or image digest is read from the server, never typed twice.

## Shape

```rust
#[cfg(test)]
mod props {
    use proptest::prelude::*;

    use super::EmailAddress;

    /// Text the grammar accepts, built from the pieces it allows.
    fn address_text() -> impl Strategy<Value = String> {
        ("[a-z0-9]{1,12}", "[a-z]{1,10}")
            .prop_map(|(local, domain)| format!("{local}@{domain}.example"))
    }

    proptest! {
        #[test]
        fn printing_then_parsing_gives_the_same_address(text in address_text()) {
            let address = EmailAddress::parse(&text).unwrap();
            prop_assert_eq!(&address, &EmailAddress::parse(&address.to_string()).unwrap());
        }
    }
}
```

## Not used

The developer rejected each of these, for the reason given. `quickcheck`: its shrinking belongs to
the type and can build a value no constructor accepts. Hegel: in beta, with breaking releases about
weekly. Mocking libraries and HTTP mock servers: a fake at a port and recorded exchanges do the
work. `expect-test`: what it writes fails the lints. `goldenfile`: a second snapshot tool, for a
readable difference `git diff` already gives. `datatest-stable`, `rstest` and `dir-test`, for one
test per file: the first fixes the test function's signature in a form that draws lints or makes a
pure crate's test read the file itself, `rstest` does not see a file added after the build, and
`dir-test` cannot compile a file that is not UTF-8. Bencher, CodSpeed and `github-action-benchmark`:
a server, an outside service, and rounding to whole nanoseconds. Golden images: rendering differs by
platform, font and style. `loom` waits for a lock-free structure of our own, Kani for a small
numeric invariant with real risk, Miri for hand-written `unsafe` outside generated bridge code.

## Running each tool

Every tool outside a plain `cargo` command runs through a recipe, from the repository root, as
`mise exec -- just <recipe>`; `just --list` names them, and each recipe's comment in the
`justfile` says what it does. The nightly, cargo-fuzz, cargo-llvm-cov, cargo-mutants,
gungraun-runner, cargo-insta, CodeQL and the .NET SDK are `lazy` in `mise.toml`: a bare
`mise install` leaves them out, and the first recipe that needs one installs it.

| What | Recipe |
| --- | --- |
| The fast group | `just test`, which also runs the documentation examples under the gate's settings |
| The slow group | `just test-slow`: the workspace's programs and the oracle are built first and the properties run at 10,000 cases. One crate: `just test-slow`'s first two steps (`mise exec -- cargo build --locked --workspace --bins` and, for `zganda-testkit`, `just oracle`), then `mise exec -- cargo nextest run --locked -p <crate> --profile slow`; for `zganda-shell`, also build `zganda-test-qml` with `--release --features zganda-shell/testing` and name it in `ZGANDA_TEST_QML_RELEASE`, which the timing tests run under, because a budget describes the shipped program |
| Snapshots, both groups at once | `just snapshots`: the programs and the oracle built first, then every test of both groups in one run, writing no snapshot, failing on a snapshot file no test read |
| One Qt Quick Test file | from `crates/shell`, `QT_QPA_PLATFORM=offscreen ../../target/debug/zganda-test-qml -input tests/qml/<file>.qml`, with `-functions` to list; `tst_million.qml` is timed with `../../target/release/zganda-test-qml`, built with `--release --features zganda-shell/testing` |
| A picture of one QML file | `just shot <file> [out] [properties]`: the file rendered off screen with the window's engine, style and imports, once its image stops changing, to `target/shot/<name>.png` by default; `properties` is a JSON object of the initial properties, for those the component requires and the size of one its parent sizes. Not a test: it checks nothing, and its fonts are the off-screen platform's |
| The oracle program | `just oracle`: a locked restore and a build with every analyser and the formatter's check; one of `just ci`'s repository checks |
| The benchmarks | `just bench [dir] [against] [host]`: wall times everywhere, instruction counts on Linux, and one record of the run (Benchmark records) |
| The fuzzer | `fuzz.yml`, weekly and on request. By hand on Linux only: `just fuzz [target] [seconds] [sanitizer]` (`all`, 60 and `address` by default); `just fuzz-min [target]` keeps what it found (The fuzzer) |
| The test servers | `just servers-up [name]`, `servers-down`, `servers-reset`, `servers-status`, `servers-logs`, `servers-million` (The servers) |
| The recordings | `just exchanges-record [name]`: every exchange taken again, and only the files that differ copied in (The corpus) |
| The live tier | `just live`; one part of it with `mise exec -- bun tools/servers.ts live --part <part>`, where the part is `resets`, `exchanges`, `checks`, `submission`, `breaks` or `million`. On the Linux runner on request: `live.yml` |
| Coverage | `just coverage [all]`: the fast group, or both groups with `all` |
| Mutation | `just mutation [base] [shard]`: every mutant, or with a base branch only those in the lines changed since it; a shard, `k/n`, takes one part of them |

The slow group stops a test at ten minutes and the run at two hours (`.config/nextest.toml`). Two
kinds of test have more: the properties and models, thirty minutes, for their large case count,
and the generator's million-message test (`zganda-mailgen`'s `slow` target), twenty. A debug build
keeps overflow checks and does not inline, so building and checking a million messages takes about
six minutes on the reference Mac when nothing else runs, and up to ten when other work does,
against about 12 s in a release build; a limit of ten minutes would stop it on a busy run. The
limit is a grant of the nextest configuration, given in the slow profile and in the `snapshots`
profile, which runs the same test; a test added to the group keeps the ten minutes unless it has a
measured reason for more.

The benchmarks live in `zganda-bench` (`crates/bench`), not beside the code they measure, so that
they measure what a caller gets. `gungraun` needs Valgrind, which exists on Linux only, and
`gungraun-runner` at the version of the library in `Cargo.lock`; `mise.toml` pins it on Linux and
Renovate moves the two together. `[profile.bench]` keeps the symbols the release profile strips:
Callgrind finds the benchmark function by its symbol, and a stripped binary counts 0 instructions
while gungraun still reports `Ok`.

## Where each thing runs

| Mechanism | Group | Platform | Run by |
| --- | --- | --- | --- |
| Properties and model tests, 256 cases | fast | both | `just test` |
| Replay of the seeds, the corpus and the crashes | fast | both | `just test` |
| The generator's pinned output, the `mailparse` check and its own checks | fast | both | `just test` |
| The oracle program's build, analysers and format | gate | one runner | `just oracle` |
| Properties and model tests, 10,000 cases | slow | both | `just test-slow` |
| MimeKit over 20,000 generated messages | slow | both | `just test-slow` |
| A million messages generated and checked | slow | both | `just test-slow` |
| The fuzzer | weekly and on request | Linux runner | `fuzz.yml` |
| Snapshot files no test reads | weekly and on request | Linux runner | `just snapshots`, `slow.yml` |
| Mutation of every crate without Qt | weekly and on request | Linux runner | `mutation.yml` |
| Wall-time benchmarks | a stage's end, when it owes one | macOS host | `just bench` |
| Instruction counts | a stage's end, when it owes one | Linux | `just bench` |
| Coverage of both groups over every crate | weekly and on request | Linux runner | `measure.yml` |
| The programs built, and the window and the command line started, on Windows, with no test | weekly and on request | Windows runners, x64 and Arm | `windows.yml` |
| The whole core on a real store, with no Qt | fast | both | `just test` |
| The same over generated sequences, 10,000 cases | slow | both | `just test-slow` |
| Qt's model tester over every item model, under random diffs | fast | both | `just test` |
| The window's objects on a store, without QML | fast | both | `just test` |
| The window on a store: what repaints, a switch, the keys, a failed pane, closing | slow | both | `just test-slow` |
| The event loop held to its budgets over a million rows, off screen, in release | slow | host; Linux amd64 desktop | `just test-slow` |
| Frame times, memory and loop turns of the lists in a real window | a stage's end, when it owes one | host; Linux amd64 desktop | `just measure-lists` |
| The scripts' own tests, `tools/**/*.test.ts` | gate | one runner | `just scripts` |
| Every recording parses, holds no credential and is tied to the register | fast | both | `just test` |
| Each server answers each protocol it is listed for | live | Linux amd64 desktop; Linux runner | `just live`, `live.yml` |
| Every recording taken again and compared | live | Linux amd64 desktop; Linux runner | `just live`, `live.yml` |
| The proxy's break points | live | Linux amd64 desktop; Linux runner | `just live`, `live.yml` |
| The million-message account counted | live | Linux amd64 desktop; Mac | `just live` |

## A failing property

proptest runs 256 cases a property unless `PROPTEST_CASES` says otherwise, and takes its seed
from `PROPTEST_RNG_SEED` when it is set. A failure writes the shrunk case as a `cc` line to a file:
`proptest-regressions/<path>.txt` beside a library's `src`, mirroring the source file's path, or a
`<file>.proptest-regressions` file beside an integration test. The file is committed. Every later
run replays its cases first, before any new case, so the failure stays until the code is fixed.
A model test (`proptest-state-machine`) saves and replays its failures the same way; its number
of steps is part of the test (`sequential 1..30`), its number of cases is not.

## A snapshot

An `insta` snapshot is a file in `snapshots/` beside the source, in one of two forms, chosen by
what the test checks.

- **Text a person reads** (command-line output, a schema dump, a view's text, a list of records):
  a text snapshot, one `.snap` file. `insta` drops carriage returns and trailing whitespace before
  it compares, so a text snapshot cannot tell CRLF from LF.
- **Bytes that must be exact** (a generated message, a recorded exchange): a binary snapshot
  (`assert_binary_snapshot!`), a `.snap` header and the bytes in a file of their own beside it,
  `.snap.eml` for a message, compared byte for byte. The file is the real thing: a `.eml` golden
  opens in any mail program. `.gitattributes` marks `*.snap.*` `-text`, so that git does not turn
  a CRLF golden into LF at its first commit. A failing binary snapshot names its two files and
  shows no difference; `git diff --no-index <old> <new>` on the two shows it.

A run that finds a new or changed value fails and, unless `CI` is set, writes the value beside the
old one as `.snap.new` (and, for a binary snapshot, `.snap.new.eml`); with `CI` set it writes
nothing. To accept it, read the new file, then move it over the old one, or use `cargo insta
review`. Review reads the snapshot's diff in the pull request: that diff is the change in
behaviour. A pending file left behind fails `just ci`'s check that the worktree is clean.

`just snapshots` builds the workspace's programs with the gate's flags and the oracle program
(`just oracle`), which `zganda-testkit`'s slow test runs, then runs every test of both groups
through `cargo insta` with the nextest profile `snapshots` and warnings denied, writing nothing,
and fails on a snapshot file that no test of the run read. One run holds both groups because
`insta` judges a file unreferenced from the tests of the run alone. `cargo insta` takes no
`--locked`, so the build before it, which has the flag, fails first on a lock file that is out of
date. The run holds the slow group, which takes minutes, so `slow.yml` runs it weekly and on
request, and it is no part of `just ci`.

## A compile-fail case

A `trybuild` case is a file in `tests/ui/` of its crate, with the compiler's expected output in a
`.stderr` beside it, and runs in the slow group. When the `.stderr` is missing or differs, the case
fails and trybuild writes the output it saw to `wip/` in the crate, which its own `.gitignore`
hides. To accept it, read the file in `wip/` and move it beside the case, or run the slow group with
`TRYBUILD=overwrite` and read `git diff`. A good `.stderr` names `tests/ui/…` and `src/…`. The
`.stderr` holds the compiler's words, so an update of the Rust toolchain may change it with nothing
else changed: the slow group, not the gate, shows that, and the case's output is then accepted
again.

## Schedule tests

`zganda-runtime` and `zganda-store` take their threads, locks and channels from `crate::sync`,
declared `#[cfg_attr(test, path = "sync_shuttle.rs")] mod sync;`, so each crate's own unit
tests run on `shuttle`'s types and every other build on `std`'s. Only those unit tests run under
`shuttle`; another crate's test does not reach the switch. A test runs its body under
`shuttle::check_random(body, count)`, and so does a plain unit test of code that takes a lock
from `crate::sync`, with a count of 1, since `shuttle`'s types work only inside a check.
The root `Cargo.toml` builds `shuttle`'s crates optimised in debug builds too, since a schedule
test spends nearly all its time in the scheduler. `shuttle` reads no count from the environment, so
the count is in source, the one exception to rule 3; a test whose schedules are long runs fewer of
them, to stay well inside the fast group's 5 s, and says so beside its count. A test shortened this way whose result depends on the order of the
threads may keep a fuller version in a module named `slow` beside it, with the same body at about
ten times the count, where more schedules would find more; a test whose defect shows under any
schedule needs none. A failure prints the failing schedule and its seed.

## The core

`zganda-kit` and `zganda-app` are tested with no thread, no mock and no clock: `update` is a
function, and the driver is a value the test owns.

**A table test of `update`** calls it with a model and an event, and does by hand what the driver
does with the command. `ByHand`, in the kit's `testing` module, takes the command's effects, with
the driver's own identifiers, and turns a reply into the event the command's function makes of it.
The test names the effects it expects with a slice pattern, which hands back the typed request to
answer, so nothing is written for each effect to take it out of the enum:

```rust
let mut model = Model::default();
let mut by_hand = ByHand::new();

let starting = by_hand.take(Client.update(Event::Started, &mut model));
let [Effect::ListAccounts(accounts)] = starting.as_slice() else {
    panic!("one request for the accounts: {starting:?}");
};
assert_eq!(Client.view(&model).phase, Phase::Starting, "still starting");

let listed = by_hand
    .event(accounts.resolve(Ok(vec![account(7), account(9)])))
    .expect("the request is pending");
```

The next step gives `listed` to `update`. The module is behind the kit's `testing` feature, which
`zganda-app`'s `[dev-dependencies]` entry for the kit turns on and nothing else names, so the
shipped program is built without it.

- **A replay** records the inputs of one run through the driver (`Core::handle`), replies included,
  with the model, the effects, the changes and the view model after each, and gives the same inputs
  to two fresh drivers. The two replays and the recording must be equal. A recorded reply is
  accepted because it is plain data and the same inputs issue the same identifiers. One sequence is
  written in the test; a property does the same over generated ones.
- **The core's model test** holds the core to a reference that shares no code with it. After every
  turn three things must agree with the reference: the effects, the view model, and the view model
  a shell holds by applying the changes.
- **A bound that no event can reach** is tested on the function that keeps it: there are fewer kinds
  of notice than a window holds, so numbers stand for them.
- **The driver's model test** runs an app that asks for exactly what its event lists, against plain
  lists of the requests pending and the streams open: a reply reaches `update` once, as its own
  event; no identifier is used twice; what arrives after a stream's end or close is dropped. Each
  misuse that stops the program has a `should_panic` test that names its message.
- **The comparison's laws** are properties, held for the kit's helpers and for the core's view
  model: the older value with the changes applied is the newer; equal values give no change; each
  change alone alters the older value; the changes come in the order of the fields and of the keys.
  The function that applies a change exists in the tests only.
- **The kit's test apps live in its unit-test build,** under `crates/kit/src/tests/`, and not in
  `tests/`, because they read what the driver keeps private: how many replies are pending.

**What an operation costs.** `Effect` is written by hand, and a generator is considered again if an
operation costs more than 20 lines of repetition or the program passes 25 operations. Counted in
`crates/app/src/operation.rs` and `effect.rs`, without blank lines and documentation comments, and
without the operation's own struct:

| Operation | Its variant | Its `Operation` impl | Its `From` impl | In all |
| --- | --- | --- | --- | --- |
| `OpenView` | 1 | 3 | 5 | 9 |
| `CloseView` | 1 | 3 | 5 | 9 |
| `OpenFolder` | 1 | 3 | 5 | 9 |
| `ListAccounts` | 1 | 3 | 5 | 9 |
| `FindMailbox` | 1 | 3 | 5 | 9 |

## The runtime

The runtime's unit tests show the order of starting and stopping on a stand-in for the store, under
`shuttle` (Schedule tests). Its integration test drives the whole core through the handle, on a real
store in a temporary directory, with real threads and no Qt: a shell that records every change, and
for each view the outlet it was asked for and the items that outlet was offered. The store is filled
with `zganda-testkit`'s loader. A test waits on what the shell is given or, through `Handle::settle`,
on the views having seen a commit. A wait on the shell is bounded and says what it waited for; a
`settle` that never returns is ended by the runner's limit. Generated sequences of windows,
selections, commits and every other event a front end sends check that the store holds open the
views the model shows and no other, and that the shell is asked for each folder and shows each
refusal; each case starts a runtime of its own, so the fast group runs 24 of them. In the shell's
tests a recorder stands for the desktop: it keeps the folders asked for, and can refuse them.

The test needs the runtime's `testing` feature, which `just test` and the other gate recipes pass
and no shipped program carries. It opens the handle's way to the store's writer and views, and hands
on what opens and fills a store, so that no front end's tests depend on the store.

The log's tests write through a real subscriber into a temporary directory, with a bound of 1 KiB
given by `log::open_with_bound`: the form of a line, the modes of both files, the bound, and what a
user may do to the folder while the program runs. A property says that any lines leave the newest
within the bound. Each logged fault is caused on a real store and seen by a recording layer: a
database file whose pages are overwritten fails a view or a request, and more windows than the store
has views for are refused. A test that installs a subscriber installs it for its process, so these
tests need nextest, which gives each a process of its own.

## The store

`zganda-store`'s tests run against real SQLite files in temporary directories; nothing is mocked.
The crate's `testing` feature, which `just test` and the other gate recipes pass and the shipped
program never carries, adds `Store::open_observed` and `TestOptions`: a store that calls a function
after every statement its writer runs, a store whose commits never wait for the disk, and a store
whose views are told to read everything again at each commit or work within smaller bounds.

Two calls let a test order the views thread, in this build and in the unit tests' own.
`Views::settle` returns once every open view is true at a commit and its sinks have taken
everything, so a test checks a view at a known point and never sleeps. `Views::stall` holds the
thread until the value it returns is dropped, so that commits made meanwhile coalesce.
`Views::statements` counts what the thread ran, which shows that a change lists nothing again.

- **The statement tests.** `every_statement_prepares` prepares every `Statement`, by iterating the
  closed `enum`, against a new database, so a misspelt column fails in the fast group.
  `hot_statements_search_and_never_scan` runs each read by identifier and by a list, each lookup
  by server reference and the cursor's read on a seeded database, and asserts through SQLite's
  statement counters zero full-scan steps, zero sorts and no automatic index. The statements that
  compare two rows of a list and that write or read a count are held to the same; the one that picks
  a change's candidates may sort those few, and a listing reads its index in order and sorts
  nothing. `EXPLAIN QUERY PLAN` text is not compared whole, as SQLite says it is not stable: for the
  views' statements the test looks in the plan for the index the statement is meant to use, for no
  table scan, and for a temporary sort only where one is expected, and counts SQLite's steps as
  well, since a walk of the mailbox also counts as a search. Everything runs without statistics and
  again after `ANALYZE`.
  `placing_never_walks_the_messages_a_filter_leaves_out` counts SQLite's steps instead. A test reads
  every setting of a connection back.
- **The change-set oracle.** `zganda_testkit::store_oracle` reads everything a reader sees into a
  `State` and computes the change set that the difference between two states is. It shares
  nothing with the writer but the readers, so a change set the writer recorded wrongly differs
  from the oracle's. The properties of `crates/store/tests/integration/props.rs` run generated
  scripts of assignments, batches and reopenings (`zganda_testkit::generators::batch`) and compare
  each published change set, commit number and state with the oracle's.
- **The counts.** After every step of a generated script, `the_counts_are_real` compares each row of
  `mailbox_count` with a count made from the message rows (`counts_check`): none differs, none is
  missing and none is kept for nothing. The crash images are held to the same.
- **The comparison and the placing.** For two generated lists of unique identifiers, the properties
  of `views/compare.rs` check that the diffs give the second list, that a row in both is never
  removed or inserted, that `Changed` names the stale rows and no others, and that the diffs are
  within their bound or one reset. `placing_equals_comparing` in `views/place.rs` gives a list and a
  change whose rows often share a time: placing must give the listing, with the fewest moves that
  leave the unchanged rows where they are.
- **The views thread's schedules.** The unit tests of `views/thread.rs` run the loop under `shuttle`
  with the real writer loop and slot, over a model in place of SQLite. Each time the views are
  brought up to date, a probe checks that the changes taken are exactly the commits up to the one
  the snapshot sees. The tests cover commits with no pause, a commit that changes nothing, sinks
  that refuse, a close and a store's close that end a wait with the queue full, and that nothing
  passes a kept item; the tests of `publish.rs` cover a wake just before and after a wait begins. A
  wait that never ends on a full sink is reported as `exceeded max_steps bound`, not as a deadlock,
  because the thread yields between its offers.
- **The crash images.** `crates/store/tests/crash.rs`, which needs the `testing` feature, copies
  the database files after every statement the writer runs, from the hook the writer itself
  calls, so a statement added to any operation is a step without anyone listing it. Each copy
  opens through the store's ordinary opening to the state before the transaction or the state
  after it, and to nothing else. There is a test for each kind of operation and for assignment, a
  property over generated scripts, and tests that the store opens with every commit after the
  `-wal` and `-shm` files are deleted following a clean close, and that the main file copied
  alone opens to a committed state or as a new database. The writer's page cache is set small, so
  that uncommitted pages reach the log before the commit.
- **The migration fixture.** A test-only list of two migrations, one adding a column and one
  rebuilding a table by SQLite's twelve steps, runs over a fixture loaded from
  `crates/store/tests/data/migrate/v1.sql`. The result is compared with a database made fresh from
  `fresh-v3.sql`, by structure (`pragma_table_xinfo`, `pragma_index_xinfo`,
  `pragma_foreign_key_list`) and by rows, and checked with `foreign_key_check` and
  `integrity_check`. The crash images are taken of the migration too.
- **Owner-only files.** A test reads back the modes of the directory and of the three files. It
  does not set the umask, which belongs to the whole process: the modes are asserted as they are
  under the usual umask of 022, which leaves the owner's bits alone.
- **The stored JSON.** The decoder of the JSON columns has the fuzz target `stored_json`, whose
  seeds, corpus and regressions `crates/store/tests/corpus.rs` replays in the fast group.

**How many cases.** The store's properties are slower than a pure crate's, since each case runs a
debug build of SQLite. In the fast group, with the `testing` feature, the properties that read every
entity after each batch run 8 cases and the others 16, well under the limit on a loaded host.
Without the feature every commit waits for the disk, so they run 4 and 16; every recipe, `just mutation`
included, builds with it. The slow group runs each at 10,000 cases, as everywhere, except
the law of views (below) and the crash property: the latter runs 1 case of at most 2 steps in the
fast group, and at most 1,000 cases of at most 8 steps in the slow one, since a case opens a copy of
the files for every statement that changed them, and ten thousand would take about ten minutes. The
copies cost 10 ms each alone and up to 100 ms beside the other tests of a full run, whose disk
flushes make every operation on files wait, so a longer script in the fast group passes its 5 s
limit.

**The law of views.** `crates/store/tests/integration/law.rs` opens a view of the definitions
`zganda_testkit::view_reference::definitions` gives (less the keywords the script's own messages
carry at random), over the entities of a generated script, and holds each to the reference, which
computes what the view holds from the entities with no SQL. Its sinks play a consumer, and once the
views have settled it checks three laws:

- **Structure.** Each diff fits (the domain's `apply`, `apply_record` and `apply_aggregate`), and
  what they add up to is the reference's identifiers, presence or number.
- **Content.** A sink keeps each row it was sent and marks it stale at a `Changed` or a reset, so a
  change that is not sent leaves a row held as current that is not the entity. `apply` alone does
  not look at content.
- **Delivery.** A lazy list asks for the rows it lacks, and every row is then the entity. Rows are
  also asked for right after a commit returns, without waiting, and each answer must be the entity
  at a state no older than the last settled one.

A sink also notes a second reset (outside the way that asks for resets) and a row removed though it
stays in the list. Views are opened and closed between steps, and sinks refuse a generated share of
their offers.

The generator adds to the shared script a first commit of one account, two mailboxes (`B` and `b`,
which the display order and byte order put in opposite orders) and twelve messages, with five
times, two of them in one second, and `$seen` and `$flagged` by the number of the message. Most
steps are bursts instead of the scripted step: one batch that puts or destroys up to six of those
messages with another time, keywords and mailboxes, so that lists reach a dozen rows, tie in time
and swap places.

Scripts are run in three ways, each drawing its own: each commit alone; commits coalesced behind a
held views thread, also with a bound of one row to place, so that most changes are listed again and
compared; and with every commit told as a reset. In the fast group the coalesced ways run 4 cases,
not 256, and the others 3: a case settles and reads every open view for each step, or for each run of
coalesced steps, so these counts keep the four about equal and far from the group's limit on a slow
machine too. `PROPTEST_CASES` replaces the count up to 5,000 cases, which the slow group runs: on
the amd64 desktop 10,000 took 21 minutes after a reset and 13 to 15 in the other ways, against a
limit of 30. A fast test draws 6 scripts and fails unless at least 3 of them have a message list
that gains, loses, moves and changes a row, moves several rows in one commit, moves and changes rows
in one commit, and moves a row past a row of the same time.

**The loader.** `zganda_testkit::store_load` loads generated mail through the store's writer as a
first synchronisation writes it: identifiers assigned for the server's references, then one batch
for each page of 1,000 messages. The generator gives messages only, so the loader makes up one
account, a mailbox for each of the generator's roles, a thread for each reply chain and one
identity. Only the store's calls are timed. `just fixture-db messages path` writes a store of the
first `messages` generated messages into the new directory `path`, with the release profile, and
prints how long the store's calls took; built with the testkit's `testing` feature it also takes
`--indexes-after` and `--force-every-commit`, which `just measure-store` uses (Benchmark records).

## Item models and the event loop

**The model tester.** `crates/shell/tests/item_models.rs` (`harness = false`, `libtest-mimic`)
attaches Qt's `QAbstractItemModelTester` to each item model in its `Fatal` mode and drives the
model: a failed check calls `qFatal`, which prints the check with its file and line and ends the
process, and nextest reports the trial as failed. nextest runs each trial in a process of its own,
so a trial that ends the process takes no other with it. Trials are named
`tester::<model>::<scenario>`; the random ones draw from one seed each, which is in their name
(`random_diffs_seed_13`), so a failure is replayed by naming it. The tester checks structure only:
a move to the wrong destination that Qt accepts passes it, since its `rowsAboutToBeMoved` and
`rowsMoved` checks only log the arguments. So each trial also holds a persistent index on rows and
checks that it follows its identifier, and compares the rows with the state's, and a spy checks
which rows `dataChanged` named. The trials run in the fast group.

**The compiled QML.** The same file's trial `compiled_qml::every_file_has_functions_in_cpp` asks Qt
how many functions of each file in `crates/shell/qml/` were compiled to C++, and fails on a file
with none. The build does not fail when the QML compiler finds no Qt modules: it leaves bytecode,
which runs in the interpreter where Qt has no JIT. On Linux the style is chosen at start-up, so the
compiler does not know the type of a control there, nor anywhere that of a window derived from
Kirigami's `ApplicationWindow`: a file built on one keeps what is worth compiling in an `Item` of
its own.

**The objects of the window.** The trials `shell::<scenario>` of the same file run the program on a
store of their own, without QML: `testing::session` makes a temporary directory, fills a store in
it, starts the runtime and leaves the session for the root object the trial creates. A trial
delivers what the program's threads send until what it waits for is there. The QML type
`TestSession` does the same for the QML tests, where the windows are real ones, and has methods that
commit while a test watches: a keyword set, messages added and removed, or changes at a steady rate.

**The stores of these tests** are filled by `testing::fill` through the store's own writer. The rows
are those of `testing::rows`, each computed from its identifier alone, in several scripts and both
directions. A store lives in a temporary directory, but for one of a million messages, which takes
long to fill and is kept between runs, in `target/fixtures/shell-million-<version>-<layout>/`:

- **It holds** 1,000,000 messages in the first of its 300 mailboxes and 100 in the second, so that a
  test can switch between the two.
- **It is found current** by the file `complete` in it, which holds the filler's version and the
  number of the store's layout. Without that file, or with other numbers in it, the store is removed
  and filled again. A change of what the filler writes, or of the schema under the same layout
  number, raises `FILL_VERSION` in `crates/shell/src/testing/fill.rs`.
- **Only the steady rate of changes writes to it,** and puts back what it changed. `complete` is
  removed while it does, so a run that is killed leaves a store that is filled again.
- **One program at a time opens it,** held by a lock on a file beside it; a second stops and says
  so.

**The stall detector.** In test builds only, with the feature `testing`, a heartbeat thread posts
a closure to the GUI thread, times how long the loop takes to run it, and waits 2 ms before the
next. A hold of 18 ms or more is always seen; one of 16 to 18 ms can be missed, as a hold that
begins during the pause is measured short by up to the pause. The event dispatcher's `awake` and
`aboutToBlock` signals cannot serve: on the GLib dispatcher they bracket the wait, not the work, and
ten holds of 20 ms went unseen. Wall time is the detector's one clock, so a loaded machine gives
false stalls: a scenario that fails is run again alone before it is believed, and the budgets are
judged on a quiet machine. It is armed once the window has drawn its first frame, except for the
openings, which arm it before the window is created. A test waits through the probe's `idle` while
it is armed, never through Qt Quick Test's `wait` or `tryVerify`, which sleep the GUI thread for up
to 10 ms and would be recorded as holds.

Three budgets apply. `STALL_LIMIT`, 16 ms, one frame at 60 Hz, holds every turn of the loop except
two kinds. While a window switches between mailboxes each turn has `SWITCH_LIMIT`, 50 ms: one turn
builds a screen of rows and takes about a frame. While a window opens, the first or a later one,
each has `OPENING_LIMIT`, 150 ms: Qt
creates and lays out the window's items then, and for a process's first window also fills its font
database, loads the style and looks up fallback fonts, inside the creation or layout of one item.
All are enforced by `tst_million.qml`, a timing file: it runs only under the release build of
`zganda-test-qml`, named in `ZGANDA_TEST_QML_RELEASE`, which `just test-slow` and `just snapshots`
build and set, because a budget describes the shipped program; without the variable each of its
tests fails, saying so. Its tests run alone: `.config/nextest.toml` gives each `threads-required =
"num-test-threads"`, so no other test, slow or fast, runs beside it (a test group would only keep
its own members apart). `slow.yml` leaves them out, through the nextest profile `slow-hosted`,
because a shared runner cannot hold a budget in wall time: the budgets are held on our own machines.
`test_switch_to_a_million` holds every turn of a switch between a list of 100 rows and one of a
million to `SWITCH_LIMIT`; it is the test that fails when the GUI thread is slow to apply a change,
20 ms in `apply` for one. The first turn of a jump, or of a scenario's first key press, which lays
out and creates a screen of rows at the new position, is recorded, not failed: the test prints its
hold and arms the probe again, so every later turn of playback and scrolling keeps `STALL_LIMIT`,
and a turn past `OPENING_LIMIT` still fails an opening. Behaviour is tested in the debug build, in
`tst_lists.qml`, which also scrolls and jumps over a million rows. `just measure-lists` measures the
lists in a real window and writes a record (Benchmark records), each scenario marked `over_budget`
when a turn of the loop passed its budget. It fails only when the opening of the process's first
window passes `OPENING_LIMIT`, the window draws no frame or the switch to a list of a million rows
holds the loop past 16 ms. What else passes its budget is recorded and not failed: a selection among
a thousand, a scroll over a hundred thousand rows, and rows asked for while a list of a million rows
opens in another window have each done so on an idle machine, at the higher pixel ratios
(`ARCHITECTURE.md` §17). The release run off screen is what holds scrolls and jumps to 16 ms.

## The fuzzer

The fuzz crate, `fuzz/`, is a workspace of its own with its own `Cargo.lock`, and builds only with
the dated nightly that `mise.toml` pins in the minimal profile, with `rust-src`; Renovate moves the
date weekly.
cargo-fuzz builds with libFuzzer, AddressSanitizer and SanitizerCoverage's compare tracing. The
fuzzer runs on Linux only: in `zganda-linux` one target runs about 1.4 million inputs a second,
and found within a second a three-byte comparison the macOS host did not find in ten minutes.

| Directory | Holds | Tracked |
| --- | --- | --- |
| `fuzz/seeds/<target>/` | Inputs written by hand, each named for what it is | yes |
| `fuzz/corpus/<target>/` | Inputs the fuzzer found and a person kept, named by their SHA-1 | yes |
| `fuzz/regressions/<target>/` | Every input that once made the target fail, under cargo-fuzz's own name | yes |
| `fuzz/found/<target>/` | What a run discovers | no |
| `fuzz/artifacts/`, `fuzz/coverage/` | Crashes and coverage data, written by cargo-fuzz | no |

- **A run.** `just fuzz [target] [seconds] [sanitizer]` gives every target its time and fails at
  the end if any found a crash; it refuses on macOS, naming the Linux machine. libFuzzer writes
  new inputs only into the first directory it is given, so it gets `fuzz/found/<target>/` first
  and only reads the corpus and the seeds: a run leaves the worktree as it found it. cargo-fuzz's
  `--jobs` is not used, as a run with it exits 0 after a crash.
- **The sanitiser.** `address`, the default, finds bad memory accesses and leaks; `leak`, leaks
  alone; `none` is the fastest. `memory` finds reads of uninitialised memory and `thread` data
  races; both need the standard library built with them, so the recipe rebuilds it from `rust-src`.
  On arm64 it also turns off `outline-atomics` for these two: the rebuilt library's helpers for
  atomic operations are instrumented, and the sanitiser's runtime calls one before it is ready,
  which crashes every target at its start. C code is not built with `memory`, so a report whose
  value comes from SQLite is not evidence of a bug.
- **Keeping what was found.** `just fuzz-min [target]` is the one command that changes the
  tracked corpus: it adds to `fuzz/corpus/<target>/` what `fuzz/found/<target>/` reaches that the
  seeds and the corpus do not, then shrinks the corpus with `cargo fuzz cmin`. cmin renames what
  it keeps to the SHA-1 of its content and drops empty and crashing inputs, which is why the
  seeds, named by hand, live apart and are never shrunk. It prints `git status` of the corpus;
  read each file before committing it, as a corpus holds synthetic material only.
- **Promoting a crash.** Copy the file from `fuzz/artifacts/<target>/` to
  `fuzz/regressions/<target>/` unchanged, then fix the code; the fast group replays it from then
  on. A crash file's name is a hash of its content, so the same crash found twice is one file.
- **The replay.** Each crate with a fuzz target has a test target `tests/corpus.rs` whose `main`
  calls `zganda_testkit::files::fuzz_replay(target, fuzz_one)`. It runs on the stable toolchain in
  the fast group, on both platforms: one test per file, named `seeds::<file>`,
  `corpus::<file>` or `regressions::<file>`. The seeds are required, so a missing or empty
  `seeds` directory is one failing test; a target that has kept nothing yet needs neither of the
  other two.
- **Longer runs.** `fuzz.yml`, started by hand with the target, the seconds (600 by default) and
  the sanitiser, runs `just fuzz` on the Linux runner and keeps the crashes and the new inputs as
  the run's artifacts. It opens no pull request: a person downloads them, reads each and commits
  what is worth keeping. `all-tests.yml` also runs it weekly, with the defaults.
- **Warnings as errors.** cargo-fuzz has no `--config`, so the build takes the variable, which
  the recipes set: `CARGO_BUILD_WARNINGS=deny`.
- **Clippy** runs on the stable toolchain, as the nightly has none: `mise exec -- cargo clippy
  --locked --manifest-path fuzz/Cargo.toml --config 'build.warnings="deny"'`.
- **Dependencies:**
  `mise exec -- cargo deny --manifest-path fuzz/Cargo.toml --config fuzz/deny.toml --locked check`;
  its allow list adds `NCSA`, libFuzzer's licence.
- **A known limit on macOS.** A comparison of several bytes at once, such as
  `starts_with(b"zg!")`, becomes one call of `bcmp`, which on macOS gave libFuzzer no hint: a
  panic behind it was not found in 600 s, while the same bytes compared one by one were found in
  under a second. This is one reason the fuzzer runs on Linux; an input behind such a comparison
  can also be given as a seed.

The fuzz crate, `zganda-test-abort` and `zganda-bench` each carry a copy of the workspace's lint
table, kept alike by hand; `docs/ANALYZER-CONFIG.md` (What is not enforced) lists the differences
each copy is allowed. After editing either side, compare them:

```sh
python3 -I - Cargo.toml fuzz/Cargo.toml <<'EOF'
import sys, tomllib
root = tomllib.load(open(sys.argv[1], "rb"))["workspace"]["lints"]
copy = tomllib.load(open(sys.argv[2], "rb"))["lints"]
diff = [f"{g}.{k}: root={root.get(g, {}).get(k)!r} copy={copy.get(g, {}).get(k)!r}"
        for g in sorted(root.keys() | copy.keys())
        for k in sorted(root.get(g, {}).keys() | copy.get(g, {}).keys())
        if root.get(g, {}).get(k) != copy.get(g, {}).get(k)]
print("\n".join(diff) or "equal")
sys.exit(1 if diff else 0)
EOF
```

It prints `equal` for the fuzz crate, and one line for each of the other two copies.

## The generator

`zganda-mailgen` (`crates/mailgen`) makes synthetic mail for tests: a pure function of a seed, a
mix and an index, which depends on no crate of ours, in its tests either, so that it can check
them. Nothing shipped may depend on it (`deny.shipped.toml`).

```rust
let corpus = Corpus::new(seed, Mix::default());
let made = corpus.message(index); // any index, in any order; no state is kept
made.bytes   // RFC 5322 and MIME, CRLF line ends
made.record  // what the bytes were made from
made.leaves  // each leaf's decoded bytes, in the depth-first order of the record's parts
```

- **The record** holds the sender, the recipients, the decoded subject, the date (Unix seconds,
  UTC), the `Message-ID`, `In-Reply-To` and `References`, the mailbox, the keywords, the size in
  octets, and the tree of parts: for each multipart its type, and for each leaf its content type,
  character set, transfer encoding, file name and decoded length. The leaves' bytes are kept apart
  from it, so that a caller who keeps a million records keeps no bodies.
- **The mail** is a seeded mix of plain text, `multipart/alternative` with HTML, and
  `multipart/mixed` with one to three attachments; subjects and names in seven scripts; 7bit,
  quoted-printable and base64 bodies; reply threads up to twelve deep, a reply dated after its
  parent; mailboxes and the common keywords. Every address is at a reserved domain, so nothing
  routes. `Mix::default()` gives a mean near 4 KB a message, about 4 GB for a million.
- **A test that needs other mail passes another `Mix`,** a value of whole-number weights and
  chances per mille, for example heavier attachments; the default's bytes do not change. A test
  that needs one message's ancestry uses `zganda_mailgen::parent(seed, &mix, index)`.
- **Nothing comes from the machine:** every date, `Message-ID` and boundary is supplied, and every
  draw comes from a `rand_pcg` generator seeded from the seed, the index and the decision, so the
  same seed gives the same bytes on every machine and message `i` is made without the messages
  before it.

What holds it to its promise, each shown failing on a planted defect (verification log):

- **The pinned output:** binary snapshots of the first eight messages of seed 7 and a text
  snapshot of the first hundred records. An update of `rand`, `rand_pcg` or `mail-builder` that
  moves a byte fails here, and the goldens are then regenerated on purpose.
- **`mailparse` in the fast group,** a parser that shares no code with `mail-builder`: each
  part's type as it reads it equals the record, and each leaf's bytes as it decodes them equal the
  leaves.
- **Checks of our own in the fast group** (`tests/support/checks.rs`), for what no parser was
  seen to catch: no line over 78 octets, no bare line feed, no encoded word cut inside a
  character.
- **Properties:** a message made alone equals the same index of a longer run; any seed gives
  messages that pass the checks; a reply's parent has a lower index and an earlier date.
- **MimeKit in the slow group** over 20,000 messages (The oracle), and **a million messages** in
  the slow group, generated in memory, each through the checks of our own, every `Message-ID`
  seen once.

Left out until a stage needs it: legacy character sets, dates outside UTC, `message/rfc822` and
`multipart/related`, internationalised addresses, list headers, and attachments that are real
documents (the bytes are random, so a store that compresses does worse than on real mail).

## The oracle

`mail-builder` and the likeliest parser for the program, `mail-parser`, share an author and a
codec, so a defect in that code could be written by the generator and read back by our parser
with every test passing. One check comes from outside that family: MimeKit, in a small C# program
under `oracle/` (its configuration: `docs/ANALYZER-CONFIG.md`, The C# of `oracle/`).

- **The program** reads every `NNNNNNN.eml` file of a directory, in name order, and prints one
  JSON line per file: the decoded subject, the addresses, the date (Unix seconds, or `null` when
  MimeKit cannot read one), the message identifiers, the tree of parts with each leaf's character
  set, transfer encoding, file name and decoded length, and each compliance violation MimeKit's
  parser reports, with its name and severity. It decides nothing; what "equal" means stays in
  Rust.
- **`just oracle`** builds it under `target/oracle/`, from a locked restore; it is one of
  `just ci`'s repository checks, and `just test-slow` runs it first.
- **`zganda_testkit::oracle`** writes messages into a directory (`write`), runs the program once
  over it (`read`, which fails naming `just oracle` when the program is not built, and refuses a
  directory with no `.eml` file, so that a run cannot pass with nothing compared), and gives each
  line as a typed `Seen`, refusing a field it does not know. `differences(record, seen)` lists
  every field where the two disagree, each naming its path in the part tree; `serious(seen)`
  lists the violations of major or critical severity. Each field the program may write as `null`
  is an `Option`: the subject, the date, the message identifiers, the body, and a leaf's transfer
  encoding and decoded length. A value MimeKit does not find is then a difference, shown as
  `nothing`, and not a failure of the whole run.
- **The slow test** (`zganda-testkit`'s `tests/slow.rs`) writes 20,000 messages of seed 7 to a
  temporary directory and fails on any difference or serious violation, naming each message's
  index. A later stage that reads mail of its own, such as the corpus of malformed messages, uses
  the same functions.

## The Synthetic Email Corpus

"Synthetic Email Corpus by Postal Systems OÜ, CC BY 4.0,
https://github.com/postalsys/synthetic-email-corpus": 11,637 generated messages in many
languages and shapes, 1,124 mutated variants, and for each message an expected parse
(`oracle/<id>.json`) with the fields where mailparser, postal-mime and Python's `email` package
disagree. `just reference` fetches the release `references/pins.toml` names into
`references/ref-corpus/synthetic-email-corpus/` (about 1 GB unpacked), checked against the
SHA-256 GitHub records for its archive; nothing of it is tracked.

Its expected parse is what three parsers agreed on, not what the RFCs say: a disagreement it
records marks a message where readers differ, which a test compares against our own reading
and the MimeKit oracle rather than taking either side on trust. No test reads it yet.

## The live tier

The live tier is every test that needs a real server or the fault-injecting proxy. It sits beside
the two groups and belongs to neither: the fast group needs nothing but Rust and runs in
`just ci`, the slow group needs time and processes, and the live tier needs containers, which a
machine has only when it runs a container engine. The fast group covers in its place what it can:

| Live | What the fast group covers in its place |
| --- | --- |
| The servers answer | Nothing. A server's answer cannot be had without the server; this is the one exception to `AGENTS.md` rule 17, which asks for a fast test of everything |
| Recordings taken again | Every tracked recording parses, and is tied to the register |
| The proxy's break points | Nothing. In a later stage `turmoil` breaks the same exchanges in-process |

`just live` runs the tier. It refuses, naming the server, when a small server is not up and
seeded. It then resets each small server to its seed, so that every run starts from the same
accounts whatever an earlier run left, and runs these parts, the ones that only read before the
ones that write:

1. `resets`: each server's volumes go, and it is started, seeded and checked again;
2. `exchanges`: every recording taken again and compared with the tracked file (The corpus);
3. `checks`: every server answers every protocol it is listed for, with a seeded account and the
   seeded count (The servers);
4. `submission`: the one check that sends mail, which leaves a message in bob's inbox and in the
   sink;
5. `breaks`: Stalwart is reset once more, since the submission check changed it, and the proxy's
   break points are shown (The proxy);
6. `million`: the million-message account still counts a million. It is skipped, and said to be
   skipped, when nothing is loaded, and a finding when asked for alone and not there.

A part that cannot run is that part's finding, so the parts before it keep theirs. A second
`just live` straight after the first passes with the same output, since the first step resets.

**Where it runs.** On the Linux arm64 runner, `live.yml` runs it on
request and weekly from `all-tests.yml`: it starts and seeds the servers (`just servers-up`), runs
`just live`, keeps every server's log as an artifact, keeps as a second artifact, when the tier
fails, the fresh recording of every exchange that differed (`target/exchanges/`), and stops the
servers whatever happened. Nothing else starts it: no push and no pull request. The servers never
run in `zganda-linux`, which has no container engine.

**What an agent runs.** An agent implementing or reviewing a task starts on the host the servers its
task touches (`just servers-up <name>`) and runs their checks and the parts of the tier the task
changed (`bun tools/servers.ts check <name>`, `live --part <part>`). It does not run the whole
tier.

## The servers

Seven servers are run, each one for what it shows: Stalwart, Cyrus, Apache James, Dovecot with
Postfix in front of it, Radicale and Baikal. `servers/servers.toml` is the one table of them, read
by the scripts and by `zganda-testkit`'s register, so that a recipe, a check and a document cannot
disagree. A server is **listed for** a protocol when `just servers-up` must fail unless a seeded
account is answered over it:

| Server | Release judged | Listed for | Not listed, and why |
| --- | --- | --- | --- |
| Stalwart | 1.2.3 | JMAP, IMAP, submission, ManageSieve, CalDAV, CardDAV | |
| Cyrus | 3.13.8-650, a development build of the test image | JMAP, IMAP, ManageSieve, CalDAV, CardDAV | Submission: the image's own Postfix refuses every sign-in with 535, whatever the mechanism, and the cause was not found. The refusal is a recording and a limitation of the register |
| Apache James | 3.9.1 | JMAP (mail only), IMAP, submission, ManageSieve on its plain listener | CalDAV and CardDAV: James has none. ManageSieve after STARTTLS: James rejects the next command, a limitation |
| Dovecot | 2.4.5 | IMAP, submission, ManageSieve | JMAP, DAV: none. Its submission relays to Postfix |
| Postfix | 3.11.8, the Alpine package | Submission, with Dovecot's accounts | Everything else: it only takes mail in, delivers the test domain's to Dovecot over LMTP and relays the rest to the sink |
| Radicale | 3.9.3 | CalDAV, CardDAV | |
| Baikal | 0.13.0 | CalDAV, CardDAV | TLS: the image has one plain HTTP port |

**The recipes.** The scripts are `tools/servers.ts` and `tools/exchanges.ts` and the modules under
`tools/servers/` and `tools/exchanges/`, run by Bun. A recipe first checks that a container engine
with Compose answers, and otherwise says in one line what to install or start. Every engine command
names the project `zganda-servers`, and no prune of any kind is used, so nothing the project did
not create is touched. Every path an image declares as a volume has a mount of ours: a named
volume where data must live as long as the container (Stalwart's data, Dovecot's mail, Radicale's
and Baikal's collections), or a tmpfs where nothing is kept (Stalwart's configuration directory).
A path left to the engine would get an anonymous volume that `servers-down` leaves behind and
`servers-reset` never names. Postfix's Alpine base declares none, and its queue lives in the
container, which a reset replaces.

A server that uses another's accounts (`accounts_of` in the table, as Postfix uses Dovecot's)
works with it as one: `up`, `down` and `reset` of the owner reach the user as well, and `up`
starts every server it reaches before it seeds or checks any, since Dovecot's submission relays
through Postfix. The submission check of either refuses, naming the server, when one of the two
does not run.

| Recipe | What it does |
| --- | --- |
| `just servers-up [name]` | Starts the server, or every server, the sink and the proxy; seeds a server that is not seeded; checks every protocol it is listed for. A server already seeded is checked and says "already seeded", and its record's address and image are refreshed |
| `just servers-down [name]` | Stops and removes the containers. The volumes and each server's record stay, so the next `up` keeps the passwords and seeds a server again only when its checks fail, as James's do, since its memory store keeps nothing |
| `just servers-reset [name]` | Removes the volumes and the record as well, then runs `up` with new passwords. With no name it makes a new test certificate authority too. It is the way back to a fresh seed |
| `just servers-status` | What runs, at which release, and what answers. It leaves out the submission check, which sends mail |
| `just servers-logs [name]` | The servers' logs |
| `just servers-million` | The million-message account (below) |
| `just exchanges-record [name]` | Takes the recordings again (The corpus) |
| `just live` | The live tier |

`servers-up` ends with the checks alone, which is what the stage's closing evidence asks for: from a
clean machine, one recipe brings every server up and each answers a seeded account over every
protocol it is listed for. With no name, `down`, `reset` and `logs` reach the servers of the table,
the sink and the proxy, and never the million-message server.

**How they run.** One Compose file, `servers/compose.yaml`, under the project `zganda-servers`: a
service and a profile for each server, no `container_name`, every published port bound to
`127.0.0.1` in the range 21000 to 21199, a health check on every service (written in the file
where the image has none), and a `hostname` of `<service>.example.test`, so that any host name a
server writes into mail is under a reserved domain. Host ports are written there alone; the script
asks the engine for a port with `docker compose port` and never retypes one. Before a start it tries
to listen on each port of the service and refuses, naming the server and the port, when another
program holds one, since OrbStack would start the container and leave the port dead. Each image is
pinned once, as `name:tag@sha256:digest`, in the Compose file or in a Containerfile of
`servers/james/` or `servers/postfix/` (`docs/DEPENDENCIES.md`); James, published for amd64 only,
has its files copied out of the published image into one that runs on a Java 21 image, so that
nothing is emulated, and Postfix, which publishes no image, is Alpine's package on a pinned Alpine
base. An image the
developer publishes, Baikal's, is exempt from the three-day minimum publish age, as
`renovate.json` states for `ghcr.io/divbast/**`; every other image keeps it, which is why Stalwart
is at 1.2.3 and not at 1.2.4.

**Set-up differs by server.** Each server's files are in `servers/<name>/`.

| Server | How an account comes to exist |
| --- | --- |
| Stalwart | Started in recovery mode with one administrator, its command-line image applies a plan, `servers/stalwart/plan.ndjson`, and the server is restarted normally. It then applies `after-start.ndjson`, since Stalwart makes some defaults only at its first normal start, and starts once more. The reason for every setting, including the lifted request, upload and sign-in limits, is in `servers/stalwart/README.md`. Stalwart downloads its web interface when it starts; for the pinned release the download fails, so the plan disables that application and the tests use none. One download of address-to-network data still happens, once, at the first normal start, before the second plan can disable that source |
| Cyrus | The image's own administration interface creates a user, with a mailbox list that holds `INBOX`; an empty list answers 204 and makes nothing. Any password is accepted by the image, and the script's own is written to its record |
| James | WebAdmin, with the administrator's password passed in the environment. The memory store forgets its users on a restart, so a start is always followed by the seed. Its release is read from the image tag, as WebAdmin gives none |
| Dovecot | A password file the seed writes and mounts |
| Postfix | None: it signs Dovecot's accounts in through Dovecot's authentication service, and its record holds Dovecot's passwords. A map of the two addresses, written and mounted by the script, lets it refuse any other address of the test domain. Its release is read from `postconf -h mail_version` |
| Radicale | A password file the seed writes and mounts. The principal answers before anything is stored in it |
| Baikal | The image creates the administrator from `BAIKAL_ADMIN_PASSWORD`; users are made over HTTP through the administration pages, with the page's `CSRF_TOKEN` |

**One connection per request.** The scripts' HTTP to the servers (`tools/servers/http.ts`) opens a
new connection for every request and never reuses one. James's JMAP server, on Reactor Netty, now
and then took a request on a reused connection into the kernel and never read it: on the Linux
arm64 runner, with four processors, about one seed in eight waited out the 30 s bound, while a new
connection made during the wait was answered at once and a thread dump showed every thread idle.
It never happened on the Mac. The behaviour matches Reactor Netty's open reports of a keep-alive
connection that stops reading.

**The seed.** Every server gets `alice` and `bob` at `example.test`, a domain RFC 6761 reserves; a
server that cannot hold that name takes the nearest it can, and its record says so. What an
account holds is the same everywhere, as far as the server's protocols reach, and it is written
through the protocol a client would use, never through a server's files, so the seed is itself a
first check of each protocol:

| Content | From | Written by |
| --- | --- | --- |
| 40 messages for alice (indices 0 to 39 of the generator at seed 3) and 40 for bob (40 to 79), in the mailboxes and with the keywords their records name | `zganda-mailgen`, through the program `seed-mail` of `zganda-testkit`, which writes them and their records to files that the script reads | JMAP `Email/import` where the server has JMAP, in batches the server's limits allow (James takes 5 a call); IMAP `APPEND` on Dovecot. Lines end in CRLF, which Cyrus requires |
| Five calendar objects: a single event, an all-day event, a recurring event with an exception, an event in a named time zone, and a to-do | iCalendar files in `servers/seed/calendar/` | CalDAV `MKCALENDAR` and `PUT` |
| Four cards, one with a name outside ASCII | vCard files in `servers/seed/contacts/` | CardDAV `MKCOL` and `PUT` |
| One Sieve script, `zganda` | `servers/seed/zganda.sieve` | ManageSieve `PUTSCRIPT` |

A seed refuses an account that already holds mail, since Stalwart's import does not notice a message
it already has and a second seed on a kept volume would double the mail. Nothing leaves the machine:
each mail server's only route for outgoing mail is the sink (Mailpit), and the submission check
sends one message to the other account and to `someone@example.org`, an address at a reserved
domain, and finds the copies in the sink. The message has only the outside address in `To:`, so a
copy for bob, an envelope recipient alone, would show in the sink as `Bcc` and could be told apart.
On every server listed for submission, bob's copy lands in his inbox, which gains one message, and
only the outside copy reaches the sink. Dovecot's submission relays to Postfix, which delivers bob's
copy back to Dovecot over LMTP; Postfix's check reads bob's inbox in Dovecot's record. Postfix does
not check the sender against the login, and does not ask DNS whether a recipient's domain takes
mail, since `example.org` publishes a null MX. Postfix's listener on 25, where Dovecot's submission
hands over its mail, relays without sign-in for the project's network; it has no host port, but on
OrbStack and on a native Linux engine the host reaches it at the container's own address and is
trusted there too, and nothing it takes can leave the machine, since its only onward routes are
Dovecot and the sink.

**What the seed leaves behind.** `build/servers/<name>.json`, which git ignores and which is
written last, so that a file that exists names a server that was seeded. Its fields:

| Field | Holds |
| --- | --- |
| `format` | The layout's version, 1; a reader refuses any other |
| `name`, `release` | The server's table name, and its release as the server reports it |
| `image` | `reference` (`name:tag@sha256:digest`) and `digest` |
| `address` | The container's own address on the project's network |
| `ca` | The test authority's PEM file, relative to the repository |
| `endpoints` | For each protocol: `host` (always `127.0.0.1`), `port` on the host, `containerPort`, `security` (`plain`, `tls` or `starttls`) and, for an HTTP entry point, `path` |
| `accounts` | For `alice` and `bob`: `login`, `password`, `address` and, where there is JMAP, `jmapAccountId` |
| `seeded` | `messages`, `inbox`, `calendarObjects`, `cards` and `script`: what alice's account holds |

Passwords and keys are under `build/servers/` and nowhere tracked: 24 characters of base64url from
`crypto.getRandomValues`, made again at each reset of their server, and a test certificate
authority, `build/servers/tls/ca.crt`, made again by `servers-reset` with no name. `build/servers/`
and each server's directory are mode 0700. A file a container mounts is mode 0644 inside them, since
a native Linux engine keeps the host's owner and mode and the container's user is not ours; the
authority's key and every record are 0600. The scripts call `openssl` by name, and macOS's own,
LibreSSL, has neither `-noenc` nor `req -CA`, so Homebrew's must come first on `PATH`
(`docs/PLATFORMS.md`). Later stages' live tests read the records.

**The million-message account.** `just servers-million` starts a second Stalwart, `stalwart-million`
(host port 21160), in a profile and a volume of its own, and loads alice's account with the
generator's first million messages by `Email/import`, 10,000 a batch. It is not part of
`servers-up`, is never reset by `servers-reset` and never starts in CI; a test that writes uses the
small servers.
Its record adds `loadedUnder`, the image digest the store was written under, and `loaded`, the
count of whole batches in. A load stopped between batches resumes; one stopped inside a batch, or
under another digest, or whose record disagrees with the server's own count, empties the volume and
loads all again, since a store is tied to the image that wrote it. To start over, remove its record,
`build/servers/stalwart-million.json`, and the volume `zganda-servers_stalwart-million-data` by
hand. `just live` counts the account and skips it, saying so, when no record exists. Under Docker on
Linux a load stops about every 20,000 messages with the connection reset: the loader opens a
connection for each request, and the sockets it leaves in `TIME-WAIT` use up Docker's forwarded
ports. Run again after about 70 s, it resumes. The figures
measured are in the verification log.

## The corpus

A recording is a WARC 1.1 file of one exchange,
`servers/exchanges/<protocol>/<exchange>.<server>.warc`, where the protocol is `caldav`, `carddav`,
`imap`, `jmap`, `managesieve` or `submission`. For HTTP an exchange is a request and its response;
for a line protocol it is one short session, from the greeting to the point of interest. The file
opens with a `warcinfo` record naming the server, the release it reported, the image's tag and
digest, the protocol, the endpoint, its security, and the register entries the exchange is evidence
for. Each `request` and `response` record holds the bytes that crossed, after TLS. A client's bytes
are a `request` record and a server's a `response` record; HTTP is
`application/http;msgtype=request` and `msgtype=response`, and a line protocol's turn is
`application/x.zganda.imap-turn`, `smtp-turn` or `sieve-turn`, in the unregistered tree of RFC 6838
(`docs/STANDARDS.md`).

**Recorded by the script itself.** `tools/exchanges.ts` opens the connection with TLS or STARTTLS
where the exchange asks, sends the bytes the exchange defines, turn by turn, and reads each answer
to the protocol's end: a tagged line, a final reply code, a ManageSieve `OK`, `NO` or `BYE`, or an
HTTP message complete by its head's length, so that one connection can carry several requests. No
`curl` or `openssl` shapes a request, so a recording taken on the Mac compares with one taken on the
runner. The file has fixed record identifiers and dates and no digests, so that a file taken twice
from the same answers is the same bytes, and every credential is replaced with
`zganda-credential-removed`.

**An exchange is defined once, as data,** in `servers/exchanges.toml`, whose header says every
field: the id, the servers it is taken from, the endpoint, the framing, the regular expressions of
what is volatile, the regular expressions of what is unordered, and each turn's bytes, with the
credential as a field the script fills in. Taking a recording and recording it again are the same
code path. One id may be defined more than once, for servers that need different bytes.

**Unordered lists.** Some servers send the items of a list in an order that no standard fixes and
that changes between machines or runs. Radicale lists a collection's members in the order the
filesystem returns them, which differs between the Mac's engine and the runner's and between runs
there, and Cyrus's submission service offers its SASL mechanisms in the order its plugins are
loaded from a directory. For these, an exchange names in `unordered` a regular expression for one
item: a `<response>` element of a multistatus answer, or one mechanism of the `250-AUTH` line.
Matches with nothing between them form one list, and each list is sorted, in both recordings,
before the comparison. Nothing is masked: a missing, added or changed item, or one that moves to
another list, still fails. The client must not depend on these orders either. Only these three
exchanges use the field; a new use is a tolerance like any other, with its reason beside it.

**How a recording is taken again.** `just exchanges-record [name]` resets the servers the file takes
exchanges from, takes every exchange into `target/exchanges/` and copies into `servers/exchanges/`
only the files that are new or differ once each exchange's volatile values are masked and its
unordered lists sorted, in both files. A person reads the diff. An exchange that changes an account cleans up before it ends, so
that a recording does not depend on the one before it.

**Compared, not regenerated.** `just live` takes each exchange afresh and compares it with the
tracked file, after the same masking and sorting. A difference outside the mask fails, naming the file, and the
fresh recording is written to `target/exchanges/`, so that it can be read beside the tracked one. So
does a recording whose reported release differs from the release the running server reports;
releases are compared for equality, never for order, since Cyrus's test image reports a development
build. A new image digest under the same release is not a failure by itself, since a change in what
the server sends shows in the comparison. A comparison follows a reset: a recording taken after an
exchange that moved a state string would differ.

**Frozen evidence.** When a newer release stops showing a deviation, the recording from the release
that showed it is renamed `<exchange>.<server>-<release>.warc`, and the register entry names that
file. A frozen file is never written or compared again; the fast tests still read it. Only the file
without a release in its name follows the current pin.

**Kept byte for byte.** `.gitattributes` marks `servers/exchanges/**` `-text`, since a recording
holds CRLF and bytes that are not text, and `REUSE.toml` covers the files, which cannot carry a
header (`docs/ANALYZER-CONFIG.md`). A fresh clone keeps each recording's CRLF.

**The fast tests of the corpus** are in `zganda-testkit`, one test for each recording, named for
it, and one for the whole: every recording parses; every credential field holds the placeholder
and every mail address is at a reserved domain; every exchange an entry names exists and names that
entry; every entry a recording names exists; every server named is in the server table; no
identifier is used twice; no field is unknown. The reader is `zganda_testkit::warc`, written with
`winnow`, with a fuzz target, `warc_records`, whose seeds and replay are in the fast group
(`docs/Parsing.md`). It checks each declared length against the bytes that remain before it takes
them, keeps header values as bytes, and refuses a file with LF line ends.

**The register.** `servers/deviations.toml` holds an entry for each thing a server does that a
client must know, and its header says every field. An entry is one of two kinds:

- a **deviation**: a server departs from a standard, or uses a freedom of it that a client is
  likely to assume away;
- a **limitation**: a server cannot do something, which excuses it from a live test. Its
  recording is the server's own refusal.

An entry names the server, the release that showed it, the standard and the section, a one-line
summary and the recordings that are evidence. It stays when a newer release stops showing the
behaviour, since people run old servers: it gains the release that fixed it. The code that
tolerates a deviation adds what the client does and the test that shows it; the register itself
only records what was seen. Every entry names its recordings, and
every recording it names exists.

## The proxy

Toxiproxy carries bytes between a client and a server and cuts the stream at a byte the caller
chooses, in either direction. It is one more service of the Compose file; the script drives it
through six calls of its HTTP interface. Its health check is `toxiproxy-cli list`, since the image
holds no shell and no `curl`. Each break point is shown on Stalwart, with what the client saw and,
asked of the server directly, whether the request took effect:

| Break point | How |
| --- | --- |
| Before the connection is accepted | The proxy is disabled: the client is refused |
| Accepted, before any request byte | A reset on the stream towards the server |
| Part-way through the request | A cut on that stream after N bytes |
| The whole request delivered, no byte of the response | A cut on the stream towards the client at 0 bytes. The server has acted on the request |
| Part-way through the response | A cut on that stream after N bytes |
| The whole response, then no close | A cut at the response's length, then a slow close |

These are shown for a JMAP `Mailbox/set` over plain HTTP, where every row is a protocol point; on
IMAP and submission, for the rows that fall in the plain text before STARTTLS; and then, after
STARTTLS, by cuts of a count of bytes across the encrypted stream. A byte count inside TLS is not a
protocol point: the end of the handshake moved by a byte between sessions, and the client reports
every cut the same way. For submission the scan finds the window in which the client sees a failure
and the message is delivered all the same. No server opens a plain listener with plain sign-in for
this, so the rows that need the bytes in the clear are on Stalwart's plain HTTP listener and its
STARTTLS ports before the upgrade. The offsets come from a run of the same exchange whole through
the proxy, which the output shows as the `unbroken` row, and from the bytes the script sends.

Three rules make a break repeatable:

1. **A proxy is made for one check.** Its faults are set before the first connection and it is
   deleted afterwards, whatever happened. Adding a fault to a connection in use crashed the
   daemon once.
2. **The client connects to the proxy container's own address, with the script's own client.**
   Through a published port on the Mac, a reset and a refusal both arrive as an ordinary close; at
   the container's address they stay distinct, and the script's client reports each in its own
   words, which `curl` does not.
3. **"Delivered, but the response lost" is a cut towards the client at 0 bytes.** A cut towards the
   server at exactly the request's length still delivers the whole request and closes the
   connection straight after it: Stalwart acted on it 7 or 8 times in 10, a race inside the server.
   The planted check for the row therefore cuts the request one byte short, so that the request is
   never complete and the server must not act.

Each break is judged against that run's own effects: each run names its mailboxes with a new token,
so a leftover from an earlier run cannot be mistaken for this run's.

## Stalwart's web interface

Stalwart tries to download its web interface when it starts, and for the pinned 1.2.3 the download
fails, because the current interface requires 1.2.4. The set-up plan disables the application, the
tests use none, and the log shows no download of it. The reason is also in
`servers/stalwart/README.md`.

## Which machine measures what

A wall-time budget is measured on the macOS host, on mains power, with nothing else running.
Twelve unchanged runs of one benchmark on that laptop, on battery and with other builds running,
ranged from 5.5 to 11.8 ns, and an unchanged build was reported as slower. A wall time from a
virtual machine or a shared runner is information. An instruction count repeats exactly from run
to run, and is what a budget is enforced on: in `zganda-linux`, by `gungraun`'s own limit.

## Benchmark records

`just bench` runs the benchmarks the machine can run and writes one record of the run as JSON,
`<dir>/<date>-<commit>-<os>-<arch>.json`, under `target/benchmarks/` unless told otherwise. A stage
that owes a measurement writes it into `benchmarks/` and commits it; that is what "recorded with
the hardware it was taken on" (umbrella rule 7) means.

- **The record** holds the machine (operating system and version, kernel, architecture, model,
  chip, memory, cores by kind, the power source, whether it is virtual, and for a virtual machine
  the description of its host that the caller passes as `host`), the toolchain (`rustc` and its
  LLVM, and on Linux Valgrind and `gungraun-runner`), the commit, as git's full 64-digit SHA-256
  name, and whether the tree was clean, and each result with its tool, name, unit and, for a wall
  time, its bounds. A fact the machine does not give is left out, never written as `null`:
  `zganda-linux` names neither its chip nor its kinds of core. A record is read by key: the order
  of its keys follows the writing script's lint, Oxlint's `sort-keys`, and is not part of the
  format.
- **No private fact** is written: no serial number, no host name, no user name, no absolute path.
- **Comparing.** Given an earlier record as `against`, the recipe prints each result beside the
  earlier one with the change in per cent, and a line for each fact of the machine or the toolchain
  that differs. It informs and fails nothing.
- **A budget** is an absolute limit on a benchmark's instruction count, written in the benchmark
  with `Callgrind::hard_limits`; `gungraun` fails the run when the count passes it. Nothing is kept
  between runs, and no script of ours enforces anything. A wall time never fails a run.

Larger measurements that later stages take (start-up, memory, frame times) write the same record
with their own results; the results are a list any tool can add to. The lists' record has a format of
its own, with its commit and date in the file's name alone.

**The store's record.** `just bench` times the store's commits on a database of ten thousand
messages it writes itself: `commit/unforced`, a batch of one message, and `commit/forced`, a batch
of one account, which waits for the disk. It times the reads (`read/one`, `read/512`,
`read/by_reference`, each `cold`, with the store opened inside the timed call, so that its time
is mostly that of opening the store, and `warm`) only
over the database the directory `ZGANDA_FIXTURE_DB` names, and says so when it is unset. On Linux
it counts `apply_1000_messages` and `read_512` on a template of ten thousand messages that
Gungraun's main setup writes outside Valgrind. The writer answers a commit on a thread of its own,
which Callgrind counts apart from the benchmark's, so `apply_1000_messages` counts from the
writer's request function instead, and its setup sends the writer nothing.

`just measure-store out messages` writes `<out>/<date>-<commit>-<os>-<arch>-store.json`: three
loads of the fixture's first `messages` messages (a million unless told otherwise) through the
ordinary writer, the last kept as `<out>/fixture`; one load with the indexes dropped and made
again after it, of `indexes_messages` messages (a hundred thousand unless told otherwise, as its
commit time grows with the square of the size), and one with every commit forced, both built
with the testkit's `testing` feature; and criterion's `read` group over the kept fixture. The record holds each load's times,
file lengths and messages a second (over the store's calls and over the whole load), the reads,
the machine as `just bench` records it, the compiler, the type of the file system the fixture is
on, the SQLite version and the build profile. Dropping the indexes makes the checks at each
commit scan their tables, so that load is far slower, not faster: no bulk path is gained that way,
and the run is kept to show it.

**The views' record.** `just measure-views out messages` writes
`<out>/<date>-<commit>-<os>-<arch>-views.json`. It writes the fixture twice, every message in one
mailbox (`<out>/views-fixture`, on which lists are opened and changed) and as generated
(`<out>/fixture`, for a batch that arrives in another mailbox), and runs the scenarios of
`zganda_testkit::view_scenarios` through the `views` benchmark, over copies made beside the
fixtures, on the fixtures' own file system: the system's temporary directory may be memory. Each
scenario opens a store of its own and takes the instant just before the call that commits or opens;
a sink that notes the instant of each item it takes gives the time to the last item the change owes
(`to_last`, which the five limits are judged on) beside the time to the call's return (`to_return`).
The writer publishes before it answers its caller, so a view's work can be over before `commit`
returns, and a time taken from the return would leave that work out. A scenario that writes puts
back what it changed, or destroys what it made, before it returns, and a scenario run twice owes
the same items (`view_scenarios` in the testkit's tests).

- **The scenarios** are: opening a list in each direction, with and without a keyword test, and rows
  asked for while another list opens; one message changed, arriving or destroyed, and one changed
  with four lists open; what passes the bound on placed rows, which is a batch of 4,096, a view
  behind by a hundred thousand and a block of 1,000 that moves; a batch that arrives in another
  mailbox; a count opened, and a change with a hundred open; a record, and a list of 10,000
  mailboxes, opened and changed; a snapshot begun, and commits with a busy views thread and without
  views.
- **The five lines** are limits in `tools/views-figures.ts`: opening the plain list, 250 ms;
  absorbing one changed message, 16 ms; absorbing a change with a hundred counts open, 16 ms; a load
  with the counts kept, 1.1 times one without them; beginning one snapshot, 1 ms. The record says
  which are met, and nothing fails on one that is not.
- **The record** holds, for each scenario, the number of calls, the median and the slowest call of
  `to_last` and the median of `to_return`, in milliseconds; the median of the items sent and of the
  identifiers its resets carried, which show that a figure is not the time of nothing; the median
  and the slowest commit with views and without; the peak resident size of each overflow scenario
  and of an opening, each run in a process of its own, since a process's peak never falls (read from
  `/proc`, so only on Linux); the machine as `just bench` records it, with the power source; the
  file system of the fixtures, SQLite's version, the build profile; the load average at the start
  and at the end of the run; and, for each of the five lines, the figure and whether it is within
  the line.
- **Every call is a sample,** the warm-up's too: Criterion is given `to_last` for its own estimate,
  and each call is appended to a file of lines of JSON, which the record's median and slowest are
  worked out from. The slowest is therefore the slowest single call, not the slowest mean.
- **A line is judged by the largest median** of the scenarios it names (the plain list opened in
  each direction, cold and warm; one message changed, arriving or destroyed, with the plain list
  and with the sparse test; a hundred counts; a snapshot begun on a store just opened and on a warm
  one), so that it is not met by choosing the kinder case. The line on the load is the ratio of the
  medians of the time the store's calls took in the loads of two directories given as `load_base`
  and `load_head`, which `fixture-db --json` wrote without and with the counts kept.
- **The keywords** are `$seen`, which about seven messages in ten carry (`Lacks` of it passes about
  three in ten, the nearest the corpus comes to a third), and `zganda-rare`, which the corpus does
  not have: before anything is timed, the benchmark gives it to every thousandth message of its
  copy of the fixture (`tag_rare`), so that a sparse list holds one message in a thousand. A plain
  load is not changed. Each opening records the identifiers it listed.
- **The first write is left out, and shown.** The first write after a store is opened makes the
  log and flushes twice, which is the cost of the log and not of the change. Every scenario that
  commits makes one commit and its reverse, untimed, before its instant, so that `flag`, `arrival`
  and `destroy` are timed alike; `absorb/flag_first_write` is the scenario with no commit before
  it, shown beside the limit on one changed message and not judged by it. A batch is built before
  the instant, so that the time is that of the commit.
- **The fixture is tagged once, in a process of its own** (`ZGANDA_VIEWS_TAG`), before any peak or
  timing, since the tagging holds more memory than the smaller scenarios and would be their peak.
  A peak process given a database that is not tagged refuses. `just views-peaks out samples` runs
  the peak processes alone, on the `out`/views-fixture that `just measure-views` left.
- **The peaks** are of a process of its own for each overflow scenario and of one that only opens
  the list. A scenario reads and writes its messages a page at a time, so that its own memory is a
  page, and each has a `_alone` process that makes the same writes with no list open: the
  difference is the list's.
- **Diffs against a reset.** The recipe runs the cases of `compare` that send one change both ways
  (4,096 scattered insertions and a block of 1,000 moved, `_as_diffs` and `_as_reset`) on lists of
  as many rows as the fixture has messages, and the record has their medians. Their times are of
  building the diffs or the reset, and leave out offering them to a sink.
- **The loads.** `load_base` and `load_head` each name at least three reports of `fixture-db
  --json`, of the same number of messages, the build profile of the benchmark, and the same
  `one_mailbox`, `indexes_after` and `force_every_commit` in every report of both; the record
  refuses others.
- **The wall times are taken on the Linux amd64 desktop,** which is quiet; a host that is busy
  shows it in the record's load average. The recipe assumes nothing of macOS.
- **The batch group** times 16, 64, 256, 1,024 and 4,096 changed messages of an open list, with the
  bound on rows placed one by one at half the batch and at twice it, for the plain list and the
  sparse test; the `compare` group times sending the same change as diffs and as a reset.

`just bench` also runs the `views` benchmark, and on Linux counts the instructions of opening a
list of ten thousand messages and of placing one changed message (`views_instructions`; Gungraun's
limits are upper limits, so a count of zero is refused by `tools/bench.ts` when it writes the
record), and of
destroying a thousand messages, flipping a keyword on a thousand and filing one message in eight
mailboxes with eight keywords (`store_instructions`). The views thread runs `Turns<…>::open` and
`views::place::place`, which Callgrind counts from where they are called, since the benchmark's
own thread does none of the work. Both functions are marked not to be inlined, as the writer's
`apply` is, which is what lets Callgrind find them by their symbols.

**The lists' record.** `just measure-lists [out]` writes `<out>/lists.json` from a real window, once
for each run, so it is run at `QT_SCALE_FACTOR` 1, 1.5 and 2, each copied to
`benchmarks/<date>-<commit>-<os>-<arch>-lists-scale-<factor>.json`. It holds the processor, Qt's
version, the renderer, the render loop, the build profile and the scale factor, and each scenario's
frame times, loop turns and memory, with `hop_ms` (from a selection asked of the window to the
change that shows it) and `ask_to_arrival_ms` (rows asked for in one window while a list of a
million rows opens in another). Neither it nor the record of `just bench` holds the machine's load,
so the Verification log gives the load a record was taken at. A memory figure with 0 rows holds one
window; with more rows it holds two, each with its own list, the measured window being the program's
second. The records of 2027-01-01 hold one window in each. In those and in the records of
2027-01-02, `over_budget` marks the opening of a later window by 16 ms, the limit it had when they
were taken. The current record of a machine and a scale factor is its newest: of 2027-01-02 on the
Linux amd64 desktop, which is idle and whose figures `ARCHITECTURE.md` gives, and of 2027-01-01 on
the macOS host, which was busy.

## Coverage and mutation

`just coverage` measures what the fast group reaches; `just coverage all` measures the fast and the
slow group together, building the programs with coverage first so that the processes the slow group
starts are measured too (one that ends by aborting writes nothing). Behaviour is tested in the debug
build; `tst_million.qml` holds the timing budgets and runs in release, so coverage leaves it out.
The difference between the two figures names code that only slow tests reach. The `trybuild`
tests of `zganda-domain`, `zganda-app` and `zganda-kit` are left out of the slow run too. The cases
that must fail compare the compiler's output, which the `--remap-path-prefix` the recipe passes
changes, and no case runs code of ours worth measuring. The crates that link Qt are measured only
when the pinned Qt and KDE libraries are there, and the recipe says whether they were. It prints the
lines no test reached by file and a summary by crate, and writes llvm-cov's summary, `lcov.info` and
the HTML report under `target/measure/`. File names are relative to the repository, so that two
machines' runs compare. Stable Rust reports lines, regions and functions, no branches.

`just mutation` runs cargo-mutants over every crate but the shell, the shim and
`zganda-test-abort`, which `.cargo/mutants.toml` leaves out with its reasons; `just mutation main`
tries only the mutants in the lines changed since the branch left `main`. Each mutant is judged by
the fast group in nextest's `mutants` profile, which neither retries nor runs on after the first
failure. The gate's Cargo flags are not used: with warnings denied every mutant fails to build and
the run still succeeds. Missed mutants are results and the recipe succeeds; a tool that cannot run
fails it. The missed ones are listed in `target/measure/mutants.out/missed.txt`.
`#[mutants::skip]` is not used: it is a suppression in source and a dependency; code that should not
be mutated is named in `.cargo/mutants.toml`, with its reason. The recipe builds without features,
so an item that only a crate's `testing` feature builds, such as the store's test hooks, is reached
by no test of that build and may show as a missed mutant.

cargo-mutants replaces function bodies and operators, not method calls, so a test that stops
checking a call's result shows only when a body mutant then survives. A mutant that survives is
read: `fuzz_one` replaced by `()` survives, because the tests give it only inputs on which the
parser is right, so a body that checks nothing behaves the same. It is kept: the fuzzer, not the
fast group, is what exercises `fuzz_one`. A mutant reported unviable does not compile, as when a
type has no `Default`.

`mutation.yml` runs `just mutation` over every line weekly, divided among several runners, and on
request, where a base narrows it to the lines changed since.

`measure.yml` runs `just coverage all` weekly, from `all-tests.yml`, and on request, on the Linux
runner. It takes mise's tools and the .NET SDK from the caches ci.yml and
slow.yml save, installs KDE's Flatpak SDK with `just platform` and runs the recipe inside it, so
that the coverage covers the crates that link Qt as well, under Qt's offscreen platform. The live
tier, which needs the test servers, and the fuzz targets are not measured. It writes each crate's
coverage to the run's page beside that of the last run that measured
without a failure, and keeps the reports as the run's artifact. It also uploads `lcov.info` to Codecov,
which takes the job's OIDC token and no secret, and to Coveralls, which takes the job's own token;
each upload fails the run when it fails, so that a broken upload is seen at once. The file holds
file names, line numbers and hit counts, and no source. `codecov.yml` turns off Codecov's comment
and its project and patch statuses, and the developer turned off Coveralls' comments and status API
in its settings, so neither service can gate a pull request. The run otherwise fails only when a
tool cannot run; nothing is committed or posted.

## Tools tried and tools waiting

The developer chose each tool below. Each is in the repository and shown by a real test or run
(verification log).

| Tool | Shown by | Where | Run by |
| --- | --- | --- | --- |
| `proptest` | A domain value's text form reads back as the same value, and reading what a server sent twice changes nothing more; diffs agree with a reference list; the shared generators of the domain's values; every seed gives messages that pass the generator's checks; a view model's changes, applied to the older value, give the newer; any sequence of the core's inputs replayed gives the same models, effects, changes and view models; any sequence of windows, selections and commits on a running runtime leaves the store holding open the views the model shows | `zganda-domain`, `zganda-kit`, `zganda-app`, `zganda-mailgen`, `zganda-testkit`, `zganda-runtime` | the fast group; the slow group at 10,000 cases |
| `proptest-state-machine` | `update` agrees with a reference table after every generated event; the kit's driver agrees with plain lists of what is pending and open after every generated turn | `zganda-app`, `zganda-kit` | the fast group; the slow group at 10,000 cases |
| `insta` | The text form of each domain value that has one; the generator's first messages, byte for byte, and its first records | `zganda-domain`, `zganda-mailgen` | the fast group |
| `cargo-insta` | A snapshot file no test reads fails the run | tool | `just snapshots` |
| `trybuild` | A shell cannot read the model's fields or build the event of a reply; outside the domain, an identifier, a text value or a diff's variant cannot be built from its fields, nor a text value's field written; a closure, a lock, a channel's sender or a borrow cannot cross the core's edge, nor an operation be answered against its kind; the core's own types do cross it | `zganda-app`, `zganda-domain`, `zganda-kit` | the slow group |
| `tempfile` | The runtime's tests' directories; the directory MimeKit reads | `zganda-runtime`, `zganda-testkit` | the fast group; the slow group |
| `libtest-mimic` | One result per Qt Quick Test function; one test per saved fuzz input | `zganda-shell`, `zganda-testkit`, `zganda-domain` | the slow group; the fast group |
| `shuttle` | The core's thread delivers every queued event under any schedule; the store's writer answers every caller, never waits for the subscriber, and publishes contiguous ranges that add up to every commit; the store's views end at what was committed, and no open, close or end of the store leaves anyone waiting | `zganda-runtime`, `zganda-store` | the fast group |
| `mailparse` | Each generated message's parts and decoded bytes equal its record | `zganda-mailgen` | the fast group |
| MimeKit | 20,000 generated messages read as their records say, with no serious violation | `oracle/`, `zganda-testkit` | `just oracle`; the slow group |
| `criterion` | Time to read a plain address as a server sends it | `zganda-bench` | `just bench` |
| `gungraun` | Instructions to read a plain address as a server sends it, under a limit of 2,300 | `zganda-bench`, in `zganda-linux` | `just bench` |
| `cargo-fuzz`, `libfuzzer-sys`, `arbitrary` | `email_address`, `domain_name` and `keyword`, each feeding bytes to the `fuzz_one` beside its parser in `zganda-domain`; `warc_records`, beside the testkit's reader | `fuzz/`, in `zganda-linux` | `just fuzz`, `just fuzz-min`, the slow group on Linux, `fuzz.yml` |
| `winnow` | Every file of the corpus parses as WARC; a declared length too long, too short or of 2^62, and LF line ends, are errors with no abort | `zganda-testkit` | the fast group, and `warc_records` in `fuzz/` |
| `toml` | The deviations register and the server table's names are read, an unknown field is an error, and the two sides of the corpus agree | `zganda-testkit` | the fast group |
| `bun:test` | The framing of each protocol's answers, the exchange definitions, the WARC writer and the proxy's offsets and verdicts | `tools/` | `just scripts` |
| Toxiproxy | Each break point of the proxy's table, with what the client saw and whether the server acted | `servers/compose.yaml`, `tools/servers/` | `just live` |
| `cargo-llvm-cov` | Coverage of every crate, those that link Qt where the pinned Qt and KDE libraries are there | tool | `just coverage`, `measure.yml` |
| `cargo-mutants` | Mutation of every crate that links no Qt | tool | `just mutation`, `mutation.yml` |
| `QAbstractItemModelTester` | Each item model keeps Qt's model contract under random diffs, moves to both ends and parents out of order | `zganda-shell` | the fast group |

The developer chose three more, which wait for the code they test; each is added with its first
real test:

| Tool | Waits for |
| --- | --- |
| `turmoil` | The first protocol crate with a connection of its own |
| `shuttle`'s Tokio wrapper | The engine's first task |
| Tokio's paused clock | The engine's first task |

## Verification log

One row per measurement and per planted violation, in the form `docs/ANALYZER-CONFIG.md` uses. The
machine is the macOS host, Mac17,7, macOS 26.7.3, Apple M5 Max, unless the row names the Linux
machine `zganda-linux` (`docs/PLATFORMS.md`), where Valgrind runs. The first two rows are the
baseline taken before any test tool was added: the first shows what the fast group costs when
nothing needs building, the second what a build from an empty `target/` costs. Later rows are
compared with them, so that a tool which makes the fast group or the build much slower shows
as a change from these figures.

| Date | Machine | Command | What was seen |
| --- | --- | --- | --- |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace`, three runs after `just _kde-current` passed, timed with `/usr/bin/time -p` | 18 tests run, 18 passed, 0 skipped; wall time 5.08 s (the first run, which compiled the test binaries), 0.32 s, 0.31 s; median 0.32 s; nextest's own summary 0.06 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo clean`, then `/usr/bin/time -p mise exec -- just build` | Removed 44089 files, 4.1 GiB; build finished in 28.70 s, wall time 29.02 s (user 211.90 s, sys 35.39 s) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted wrong law in `crates/domain/src/lib.rs`: the property parses `format!("{count}0")` instead of the printed count; `mise exec -- cargo nextest run -p zganda-domain` | Failed with minimal failing input `count = PlaceholderCount(1)` (left `Ok(PlaceholderCount(10))`, right `Ok(PlaceholderCount(1))`); `crates/domain/proptest-regressions/lib.txt` was written with one `cc` line, shown by `git status --porcelain` as untracked |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | same planted law, same command, second run | Failed again at once with the same minimal input and `successes: 0`: the saved case ran before any new case. The law was restored and the file deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in `crates/app/src/lib.rs`: `model.helper_error = None;` removed from `update`'s `HelperAnswered` arm; `mise exec -- cargo nextest run -p zganda-app` | `models::update_agrees_with_the_table_after_every_event` failed on the invariant `view(state) == *ref_state` (left `helper_error: Some("")`, right `None`), shrunk to the transitions `[HelperFailed(""), HelperAnswered(0)]` from the empty view; `crates/app/proptest-regressions/lib.txt` was written with one `cc` line. The line was restored and the file deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted change in `crates/app/src/lib.rs`: the snapshot test feeds `ServiceAnswered(43)` instead of `42`; `CI=true mise exec -- cargo nextest run -p zganda-app` | `tests::the_view_after_a_press_and_both_answers_reads_as_reviewed` failed with a diff (`-service answer: 42`, `+service answer: 43`); no `.snap.new` was written, and `git status --porcelain -uall` showed nothing new |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | same planted change, same command with `CI` unset | Failed with the same diff, and `crates/app/src/snapshots/…reads_as_reviewed.snap.new` was written; `git status --porcelain -uall` showed it as untracked (plain `--porcelain` shows only the untracked directory when none of its files is tracked). The line was restored and the file deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run -p zganda-app --profile slow`, with the case's `.stderr` accepted | `tests::a_shell_cannot_read_the_model` passed in 0.24 s (the first run, which built the case's crate, took 2.3 s overall); the first run before acceptance failed and wrote `crates/app/wip/model_fields_are_private.stderr` (error E0616, private field), which `git status --porcelain -uall` did not show, as `wip/` carries its own `.gitignore` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted change in `crates/app/src/lib.rs`: `service_answer` of `Model` made `pub`; `mise exec -- cargo nextest run -p zganda-app --profile slow` | `tests::a_shell_cannot_read_the_model` failed with "Expected test case to fail to compile, but it succeeded."; `mise exec -- cargo nextest list --workspace` does not list the case and `--profile slow` does. The field was made private again and `wip/` deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | from `crates/shell`, `QT_QPA_PLATFORM=offscreen`: `zganda-test-qml -functions -input tests/qml/tst_window.qml`, then `zganda-test-qml -input tests/qml/tst_window.qml Window::test_a_press_shows_both_answers`, then the whole file, each timed with `/usr/bin/time -p` | `-functions` exited 0 and printed one line, `Window::test_a_press_shows_both_answers()`, on stderr, nothing on stdout, in 0.22 s; `tst_network.qml` lists `Network::test_an_image_item_is_refused()` and `Network::test_rich_text_with_an_image_is_rendered()`. The one function ran in 0.28 s, exit 0, its report on stdout (`PASS` for `initTestCase`, the function and `cleanupTestCase`, `Totals: 3 passed`); the whole file 0.24 s. An unknown name (`Window::test_none`) exits non-zero with `Could not find the following test functions` on stderr |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted QML error in `crates/shell/tests/qml/tst_window.qml`: `TestCase`'s `name:` written `nam:`; `mise exec -- cargo nextest run -p zganda-shell --profile slow` | `-functions` exited non-zero; the run listed `qml::tst_window::listing` in place of the file's functions, and it FAILED (twice, with the retry) with both streams, among them `tst_window.qml:15,5: Cannot assign to non-existent property "nam"`; the other three tests passed. The line was restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted change in `crates/shell/tests/qml/tst_window.qml`: the expected service answer made `Service answered 43`; `mise exec -- cargo nextest run -p zganda-shell --profile slow` | Only `qml::tst_window::Window::test_a_press_shows_both_answers` FAILED, after its 10 s wait, with `FAIL!  : zganda::Window::test_a_press_shows_both_answers() property text`, `Actual (): Service answered 42`, `Expected (): Service answered 43` and `Loc: [.../crates/shell/tests/qml/tst_window.qml(33)]`. The line was restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- just test-slow`, the shell's slow target on `libtest-mimic` | 13 tests run, 13 passed; the shell's four: `qml::tst_window::Window::test_a_press_shows_both_answers` 0.33 s, `the_engine_has_no_network` 2.02 s, `refuses_to_start_without_breeze` 0.08 s, `stops_without_its_helper` 0.12 s; nextest's summary 2.02 s, wall time 10.69 s with the builds. The harness lists in 0.09 s (`--list --format terse`, one `-functions` start), and `--list --format terse --ignored` in 0.00 s, starting nothing |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted empty QML directory: `crates/shell/tests/qml/tst_window.qml` moved out, leaving only `tst_network.qml`; `mise exec -- cargo nextest run -p zganda-shell --profile slow`, before and after the harness built a test for every `qml::` name | Before: the list showed `qml::listing`, and nextest reported it PASS, because `--exact qml::listing` built no test and the harness exited 0 after running none (`--exact qml::tst_window` likewise: 0 tests, exit 0). After: `qml::listing` FAILED, with the retry, with `…/crates/shell/tests/qml holds no tst_*.qml file to list`; `--exact qml::tst_window` and `--exact qml::tst_window::test_x` fail with `… is not the name of a QML test: expected qml::<file stem>::<TestCase name>::<function>`, exit 101. The file was moved back; `just test-slow` 13 of 13 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo bench -p zganda-domain --bench parse` | `parse_a_ten_digit_count` took 5.84 ns per call (confidence interval 5.80 ns to 5.89 ns, 100 samples, 769 million iterations; the first run, 5.87 ns to 6.18 ns); the first build of the bench's dependencies took 20.8 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest list --workspace`, with the bench target `parse` declared `harness = false` | The bench target is not listed in the fast group (nor in `slow`): nextest lists only test targets, so the bench never runs in `just test` and has no time there |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo +nightly-2026-12-05 fuzz run placeholder_count -- -max_total_time=60` | No crash: 98,640,573 runs in 61 s, 1,617,058 executions per second at the end, coverage 100 edges, 44 corpus inputs, 575 MB resident. Sanitiser: AddressSanitizer, cargo-fuzz's default (`-Zsanitizer=address` in `cargo fuzz build -v`), with SanitizerCoverage's inline 8-bit counters and compare tracing |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted panic in `fuzz_one`: `assert!(!bytes.starts_with(b"zg!"), "planted")`; same command with `-max_total_time=600`, from an empty corpus | Not found: 899,924,818 runs in 601 s, about 1.5 million per second, coverage 102 edges. The three-byte comparison compiles to one call of `bcmp`, which leaves libFuzzer no per-byte hint; on macOS no interceptor appears to report `bcmp` to it (inferred, not confirmed), so the fuzzer must guess all three bytes at once |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted panic in `fuzz_one` written byte by byte: `assert!(!matches!(bytes, [b'z', b'g', b'!', ..]), "planted")`; same command with `-max_total_time=600`, from an empty corpus | Found after about 14,700 runs, 0.89 s of wall time with the build: "deadly signal", the panic message `planted`, and `fuzz/artifacts/placeholder_count/crash-5f1a…` holding `zg!\0f!`. The code was restored and `fuzz/artifacts/` and `fuzz/corpus/` deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `CARGO_BUILD_WARNINGS=deny mise exec -- cargo +nightly-2026-12-05 fuzz build placeholder_count` (cargo-fuzz has no `--config`; the variable is `build.warnings`), and `mise exec -- cargo clippy --locked --manifest-path fuzz/Cargo.toml --config 'build.warnings="deny"'` | Both clean, with `fuzz_target!`'s expansion under the copied lint table. A planted unused binding failed the fuzz build with "warnings are denied by `build.warnings` configuration"; a planted `todo!()` drew `clippy::todo`, which only the copied table turns on. Clippy runs on the stable toolchain: the pinned nightly's minimal profile has no Clippy |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo deny --manifest-path fuzz/Cargo.toml --config fuzz/deny.toml --locked check` | `advisories ok, bans ok, licenses ok, sources ok`, exit 0. With `NCSA` taken out of the allow list, `licenses FAILED` on libfuzzer-sys's `(MIT OR Apache-2.0) AND NCSA` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `python3 -I compare_lints.py Cargo.toml fuzz/Cargo.toml`, a script that loads both files with `tomllib` and compares `workspace.lints` with `lints` entry by entry | `equal`, exit 0: cargo 1 entry, rust 34, clippy 102 in each. With `todo` set to `allow` in a copy of the fuzz table: `differs: clippy.todo: root='warn' fuzz='allow'`, exit 1 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- cargo llvm-cov nextest --locked --workspace --exclude zganda-shell --exclude zganda-shim --exclude zganda-test-abort` | 21 tests passed; wall time 2.72 s with the build warm. Line coverage per crate: app 98.32%, backend 100%, cli 69.51%, domain 100%, engine 100%, kit 100%, render 66.67%, runtime 68.36%, store 100%; total 80.36% of lines, 78.21% of regions, 67.50% of functions; no branch data (stable Rust reports none). `zganda-shell`, `zganda-shim` and `zganda-test-abort` are excluded by the command and were not measured: the first two link Qt and their tests start whole programs, and the abort tests end their own process; measuring a Qt-linked crate was not tried |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- cargo mutants --test-tool=nextest --package zganda-domain --package zganda-kit --package zganda-app --output target/`, with `build.warnings` unset (`.cargo/config.toml` sets none and `CARGO_BUILD_WARNINGS` was empty, so no override was needed) | 6 mutants found: 2 caught, 1 missed, 3 unviable, 0 timed out; 100 s wall time (baseline 9 s build, 0 s test; test timeout auto-set to 20 s). Missed: `crates/domain/src/lib.rs:57:5: replace fuzz_one with ()`: the tests give it only inputs that satisfy the law it checks, so a body that checks nothing behaves the same on them. Unviable: `update` as `vec![Default::default()]`, `view` as `Default::default()`, and `PlaceholderCount::parse` as `Ok(Default::default())`, because the types have no `Default` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted weak test, two tries in `crates/domain/src/lib.rs`; `mise exec -- cargo mutants --test-tool=nextest --package zganda-domain --output target/` | First try: the `Empty` assertion removed from `parse_reads_a_number_and_names_what_is_wrong`; no mutant of `text.is_empty()` was generated, because cargo-mutants replaces function bodies and operators, not method calls, so the run showed nothing (1 caught, 1 missed, 1 unviable). Second try: the caught mutant `Display::fmt` of `PlaceholderCount` replaced with `Ok(Default::default())` (line 43) is caught by two tests, `props::printing_then_parsing_gives_the_same_count` and `tests::fuzz_one_checks_a_count_it_can_read`; with the property's assertion and the `fuzz_one(b"42")` call taken out, the run reported 2 missed (that mutant and `fuzz_one` at line 57), 1 unviable, in 61 s. Restored with `git checkout`, the run caught the `fmt` mutant again (1 caught, 1 missed, 1 unviable, 59 s) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just lint` with the instruction-count benchmark in `crates/domain/benches/` | Failed: `clippy::disallowed_methods` on `std::env::args` ("a pure crate reads no environment", the pure crate's `clippy.toml`), twice, at the `main!(library_benchmark_groups = parse)` line: gungraun's `main!` writes a `main` that reads the arguments. The benchmarks moved to `zganda-bench`, which has no `clippy.toml` of its own; there the same file is clean |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `sudo apt-get install -y valgrind`; `valgrind --version` | `valgrind-3.26.0` (package `1:3.26.0-0ubuntu1`, arm64) |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions`, twice, with `gungraun-runner` 0.20.1 from `mise.toml` | `parse_a_ten_digit_count`: 149 instructions, 161 L1 hits, 0 LL hits, 5 RAM hits, 166 reads and writes, 336 estimated cycles; the second run identical (`No change`). Build 8.0 s, the run 0.15 s |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | planted: the same command with `CARGO_PROFILE_BENCH_STRIP=symbols`, the release profile's setting, in place of the bench profile's `strip = "none"` | Every count 0 (`-100.000%` against the saved 149), and still `Gungraun result: Ok`: Callgrind finds the benchmark function by its symbol, and a stripped binary has none. Without the bench profile the count is silently wrong |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run -p zganda-runtime --lib`, with `tests::stop_delivers_every_queued_event_under_any_schedule` written and `shuttle` 0.9.11 added, before `crate::sync` existed | The new test FAILED: the core's thread was still `std`'s, and the first `send` on the test's `shuttle` channel panicked with `ExecutionState::try_with failed with error: NotSet`, printing a failing schedule and seed; the other five passed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | same command, with `lib.rs` taking its threads and channels from `crate::sync` (`sync_shuttle.rs` in the unit-test build) and `tests::only_a_changed_view_model_is_sent` inside `shuttle::check_random` | 6 tests run, 6 passed; the schedule test, 1000 random schedules, 0.038 s; `only_a_changed_view_model_is_sent`, 100 schedules, 0.010 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted ordering bug in `crates/runtime/src/lib.rs`: `RuntimeHandle::stop` joins the thread before it drops the sender; `mise exec -- cargo nextest run -p zganda-runtime --lib --no-fail-fast` | Both thread tests FAILED, with the retry, each with `deadlock! blocked tasks: [main-thread (task main-thread(0)), zganda-core (task zganda-core(1))]`, the failing schedule and the seed; 4 passed, 2 failed, 0.43 s wall time. The order was restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just build-release`, then `nm -U` on `target/release/zganda-render` and on the `parse` bench binary | The release program keeps 1 defined symbol (stripped, as before); the bench binary 2605, `PlaceholderCount::parse` among them: `[profile.bench]` does not reach the release profile |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo bench --locked -p zganda-bench --bench parse`, the criterion benchmark from its new crate | 5.51 ns per call (confidence interval 5.49 ns to 5.53 ns, 100 samples, 788 million iterations) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted: `zganda-bench` taken out of `zganda-domain`'s wrappers in `deny.toml`; `mise exec -- cargo deny --locked check bans` | `bans FAILED`: `crate 'zganda-domain = 0.0.0' is explicitly banned`, `direct parent 'zganda-bench = 0.0.0' … was not marked as a wrapper`, through the development dependency. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `renovate --platform=local --dry-run=lookup` in the pinned image `renovate:45.15.3@sha256:f4c70585…`, over a scratch copy with `gungraun` and `gungraun-runner` set back to 0.19.4 | Both updates to 0.20.1 land on the one branch `renovate/gungraun`: the cargo manager's `gungraun` and the mise manager's `cargo:gungraun-runner` (whose package name is `gungraun-runner`, so the rule matches package names, not dependency names). `renovate-config-validator --strict` and `check-managers.js` pass on `renovate.json` |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just build lint`, with `zganda-bench` in place and no exclusion | `build` passed; `lint` failed, exit 101, on one warning in `crates/bench/benches/parse_instructions/groups.rs:13`, the `#[library_benchmark]` line: `clippy::significant_drop_tightening`, "temporary `__lock` is currently being dropped at the end of its contained scope", from gungraun's generated perf-mode batch. The macOS host's `just ci` passed on the same files: there the guard is a stub without `Drop` |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | the same, with `#![cfg_attr(target_os = "linux", expect(clippy::significant_drop_tightening, reason = …))]` at the head of `groups.rs`, the bench files touched first | Passed, exit 0: `Checking zganda-bench`, no warning, `qmllint` clean |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just lint` with the same attribute, the bench files touched first | Passed, exit 0, no warning: the `cfg_attr` is inert on macOS, so no `unfulfilled_lint_expectations` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` with the `cfg_attr(… expect(clippy::significant_drop_tightening …))` attribute in `groups.rs` | Failed, exit 1, at `suppressions`: `crates/bench/benches/parse_instructions/groups.rs:14: suppression: expect(`. Every other recipe of `ci` passed. The exclusion moved to `zganda-bench`'s own copy of the lint table and the attribute went |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `python3 -I compare_lints.py Cargo.toml crates/bench/Cargo.toml`, the script of the fuzz table's row; the same against `crates/test-abort/Cargo.toml` and `fuzz/Cargo.toml` | Bench: exit 1, one difference, `differs: clippy.significant_drop_tightening: root=None fuzz='allow'` (the script calls every copy `fuzz`); cargo 1 entry each, rust 34 each, clippy 102 and 103. Abort test: one difference, `clippy.panic` absent from the copy. Fuzz: `equal` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` at `46eb0cb`, the bench crate under its own lint table, `workflows` included | Passed, exit 0, worktree clean; fast group 23 of 23 |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just build lint` at `46eb0cb`, the bench files touched first; then `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions` | Both recipes passed, exit 0, no warning; the benchmark still counts 149 instructions (`No change`) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace` at `fe3bd3e`, every test tool in place, four runs after `just _kde-current` passed, timed with `/usr/bin/time -p` | 24 tests run, 24 passed, 0 skipped; wall time 5.33 s (the first run, which compiled, discarded), 0.45 s, 0.45 s, 0.46 s; median 0.45 s, against 0.32 s for 18 tests before the tools; nextest's own summary 0.08 s; the slowest test 0.061 s. Within the fast group's limits of 5 s a test and 2 minutes a run |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo clean`, then `/usr/bin/time -p mise exec -- just build`, at `fe3bd3e` | Removed 51765 files, 8.0 GiB; build finished in 27.17 s, wall time 27.59 s (user 244.98 s, sys 39.58 s), against 29.02 s wall and 211.90 s user before the tools: the wall time is unchanged within noise, and the added crates cost 33 s of processor time spread over the cores |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `renovate --platform=local --dry-run=lookup` on `mise.toml` in the pinned image `renovate:45.15.3@sha256:f4c70585…`, with the `rust-nightly` regex manager; `renovate-config-validator --strict renovate.json` | The regex manager extracts `rust-nightly nightly-2026-12-05` and proposes `nightly-2026-12-08` with `pendingChecks: true`, held by the minimum release age; the mise manager still reads only `rust 1.100.1`. Validator exit 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/shell/tests/slow.rs` at `ab8cede`: the listing of `tst_window.qml` fails when the binary runs with `--list` and works otherwise; `cargo build --workspace --bins`, then `cargo nextest run -p zganda-shell --profile slow` | `PASS qml::tst_window::listing`, `4 tests run: 4 passed`: the trial listed again, the listing worked, and no function of `tst_window.qml` ran. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant with the listing trials failing always; then, unplanted, the slow binary run with `--exact qml::tst_window::listing` and with `--exact qml::listing` | Planted: `TRY 1 FAIL`, `TRY 2 FAIL qml::tst_window::listing`, "the functions of tests/qml/tst_window.qml could not be listed when the tests were listed, so none of them ran: a listing when this test ran worked, so the failure did not repeat". Unplanted: both `--exact` runs exit 101, each `1 failed`, `qml::listing` with "the QML test files could not be found when the tests were listed, so none of their functions ran: the files were found when this test ran, so the failure did not repeat". Reverted; the unplanted slow run lists `qml::tst_window::Window::test_a_press_shows_both_answers` and passes 4 of 4 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `LIST_WATCH` in `crates/shell/tests/slow.rs` planted at 1 ms; `cargo nextest run -p zganda-shell --profile slow` | `qml::tst_window::listing` fails twice: "… could not be listed when the tests were listed, so none of them ran: zganda-test-qml -functions still ran on tests/qml/tst_window.qml after 0 s". Reverted to 30 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `zganda-runtime`'s `sync` module planted private, then also with its `pub use` made `pub(crate) use`; `cargo clippy -p zganda-runtime --lib --tests` with warnings denied | Private: `unreachable_pub` ("unreachable `pub` item"). With `pub(crate)`: `clippy::redundant_pub_crate` ("pub(crate) import inside private module"). Both exit 101; reverted. `pub` with `#[doc(hidden)]` lints clean |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | mise 2026.12.4, in a clone of the branch with the working tree's `mise.toml`, an empty `MISE_DATA_DIR`, cache, state, `RUSTUP_HOME` and `CARGO_HOME` under the scratch directory, an empty global configuration and `MISE_CEILING_PATHS`: `mise install --dry-run`, then with `--include-lazy`; the same dry run with the mise 2026.12.3 release binary | Without the flag 15 tools would be installed, `rust@1.100.1` among them and none of `rust@nightly-2026-12-05`, cargo-fuzz, cargo-llvm-cov, cargo-mutants; with it those four as well (gungraun-runner is Linux only). mise 2026.12.3, the version CI runs, also leaves them out and has `--include-lazy` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same empty directories, a `mise.toml` of the two Rust entries, cargo-fuzz and cargo-llvm-cov: `mise install`, `mise ls`; then `mise exec -- cargo llvm-cov --version`, `cargo +nightly-2026-12-05 --version`, `cargo fuzz --version` | `mise install` installed `rust@1.100.1` alone; `mise ls` marks the other three `(lazy)`. Each first command installed its tool and printed `cargo-llvm-cov 0.9.3` (2.3 s), `cargo 1.102.0-nightly (39eba940b 2026-11-27)` with only `cargo`, `rust-std` and `rustc` installed, and `cargo-fuzz 0.13.2` (8.0 s). On the host, `mise exec -- cargo fuzz --version`, `cargo llvm-cov --version`, `cargo mutants --version` and `cargo +nightly-2026-12-05 --version` print 0.13.2, 0.9.3, 27.1.0 and the nightly's Cargo; `mise install --dry-run` reports all tools installed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `renovate --platform=local --dry-run=lookup` in the pinned image `renovate:45.15.3`, over a scratch copy of the working tree with `gungraun = "=0.19.4"`, `cargo:gungraun-runner` 0.19.4 and the lock file's `gungraun` at 0.19.4 | The cargo manager proposes `=0.20.1` for the exact requirement and the mise manager `0.20.1` for the runner, both on `renovate/gungraun`; the mise manager reads cargo-fuzz, cargo-llvm-cov and cargo-mutants from their `lazy` tables, and the regex manager still proposes `nightly-2026-12-08`, pending its age. `cargo tree --locked -p zganda-bench` resolves `gungraun v0.20.1` with `Cargo.lock` unchanged |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` at `dc2e955`, `workflows` included | Passed, exit 0, worktree clean, 14.2 s wall time with the build warm. `reuse lint` 176 of 176 files; zizmor, actionlint and pinact clean; no leaks; fast group 24 of 24 in 0.068 s, among them `props::printing_then_parsing_gives_the_same_count`, `models::update_agrees_with_the_table_after_every_event`, `tests::the_view_after_a_press_and_both_answers_reads_as_reviewed`, `tests::stop_delivers_every_queued_event_under_any_schedule` and `tests::only_a_changed_view_model_is_sent` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | the same run, and `mise exec -- just test-slow`, for the tests that take their directories from `tempfile::Builder` | In the fast group `zganda-runtime`'s `tests::a_helper_without_execute_permission_is_refused` and `tests::a_directory_is_refused_as_the_helper` passed; in the slow group `zganda-runtime`'s `tests::helper_that_exits_early_is_reported` and `tests::presses_are_processed_in_order`, and `zganda-shell`'s `stops_without_its_helper`, passed. The worktree stayed clean: each directory is removed when its `TempDir` is dropped |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just test-slow` at `dc2e955`, one run | 13 tests run, 13 passed, 0 skipped, exit 0; nextest's summary 2.02 s. `tests::a_shell_cannot_read_the_model` (trybuild) 0.215 s, `qml::tst_window::Window::test_a_press_shows_both_answers` 0.334 s, `tests::panic_aborts_in_each_place` 0.226 s, the slowest `the_engine_has_no_network` 2.022 s. Worktree clean |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | in `~/zganda`, brought to `dc2e955` from the Mac's checkout; through `bash -lc`: `mise exec -- just reuse secrets suppressions versions mirror no-cpp deny scripts fmt-check doc build build-release lint test`, every recipe of `ci` but `workflows` in `ci`'s order, then `test -z "$(git status --porcelain)"` | Passed, exit 0, 16 s wall time with 44 crates compiled; `qmllint` clean; fast group 24 of 24 in 0.047 s; worktree clean. `workflows` needs the token of the Mac's wrapper and ran in the host's gate |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just test-slow` at `dc2e955`, one run | 13 tests run, 13 passed, 0 skipped, exit 0; nextest's summary 2.02 s, 3 s wall time with the build. `tests::a_shell_cannot_read_the_model` 1.062 s, `qml::tst_window::Window::test_a_press_shows_both_answers` 0.130 s |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- cargo bench -p zganda-bench --bench parse_instructions` at `dc2e955`, with `valgrind-3.26.0` and `gungraun-runner 0.20.1` | `parse_a_ten_digit_count`: 149 instructions, 161 L1 hits, 5 RAM hits, 336 estimated cycles, each `No change`; exit 0; worktree clean. `gungraun-runner` was already installed, so its first-use install did not run |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace`, three runs after `just _kde-current` passed, timed with `/usr/bin/time -p`, taken before stage 2 added anything | 24 tests run, 24 passed, 0 skipped; wall time 5.54 s (the first run, which compiled the test binaries), 0.53 s, 0.46 s; median 0.53 s; nextest's own summary 0.07 s to 0.08 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest list --locked --workspace --profile slow`, before the slow profile named properties | the list holds the `slow` targets' 13 tests; no `props::` or `models::` test |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just test-slow`, after the slow profile named properties | 15 tests run, 15 passed; wall time 8.26 s with the builds current; `zganda-domain props::printing_then_parsing_gives_the_same_count` 0.107 s and `zganda-app models::update_agrees_with_the_table_after_every_event` 1.955 s at 10,000 cases (0.010 s and 0.061 s at the default 256 in the same profile) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `Display for PlaceholderCount` writes `{n}0` when `n % 2_000 == 1_999`; `mise exec -- just test`, three runs | 24 tests run, 24 passed in all three runs: 256 cases did not reach the defect |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant; `mise exec -- just test-slow` | fails: `props::printing_then_parsing_gives_the_same_count`, minimal failing input `PlaceholderCount(3342921999)`; `crates/domain/proptest-regressions/lib.txt` written |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant; `mise exec -- just test-slow` again | fails at once (0.010 s) from the saved case |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant; `PROPTEST_CASES=20 mise exec -- just test-slow` | fails (0.011 s) from the saved case, though 20 random cases would not find it; plant and `proptest-regressions/` removed afterwards |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `fuzz/corpus/placeholder_count/` emptied in the working tree; `mise exec -- just test` | fails: `zganda-domain::corpus corpus::files`, `…/fuzz/corpus/placeholder_count holds no file`, on both tries; 31 tests run, 30 passed, 1 failed; the seven files restored afterwards |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `zganda-testkit` in `zganda-domain`'s `[dependencies]`; `mise exec -- just deny` | the first line passes (`advisories ok, bans ok, licenses ok, sources ok`); the second fails: `error[banned]: crate 'zganda-testkit = 0.0.0' is explicitly banned` at `deny.shipped.toml`; manifest and lock file restored afterwards |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just test` with the corpus replay, three runs, timed with `/usr/bin/time -p` | 37 tests run, 37 passed, 0 skipped, the seven `corpus::` trials among them; wall time 1.54 s, 1.16 s, 1.16 s for the recipe (the KDE check and the documentation tests included); nextest's own summary 0.073 s to 0.079 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just fuzz` | Refused before any build: `the fuzzer runs on Linux only; run this recipe on the OrbStack machine zganda-linux`, exit 1 |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just fuzz nosuch`; `just fuzz all 6x`; `just fuzz all 0`; `just fuzz all 5 bogus` | `no fuzz target 'nosuch'; the targets are:` and `placeholder_count`, exit 2; `seconds must be a whole number, not '6x'`, exit 2; `seconds must be more than 0` (libFuzzer reads 0 as no limit), exit 2; `no sanitizer 'bogus'; …`, exit 2 |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | In a clean checkout of the branch: `mise exec -- just fuzz placeholder_count 60`, then `git status --porcelain` and `git status --porcelain --ignored fuzz` | Exit 0 in 65 s of wall time with the build; libFuzzer read 0 files from `fuzz/found/placeholder_count` and 6 from `fuzz/corpus/placeholder_count`; `Done 85782198 runs in 61 second(s)`, **1,406,265 executions per second** at the end, coverage 101 edges, 37 inputs, 554 MB resident. `git status --porcelain` empty; the ignored paths were `fuzz/found/` (33 new inputs) and `fuzz/target/`; `fuzz/Cargo.lock` unchanged |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | Planted: `assert!(!bytes.starts_with(b"zg!"), "planted")` as the first line of `fuzz_one`; `mise exec -- just fuzz placeholder_count 60`, twice | Exit 1: `planted`, `SUMMARY: libFuzzer: deadly signal`, `fuzz/artifacts/placeholder_count/crash-069a325a3009f283bedbd21485ad2894e24043ca` holding `zg!*`, found by a `CMP` mutation (`DE: "zg!"`) right after `INITED` (39 seed files), with no `pulse` line before it; the second run found `crash-6b40b5ba…` and took 180 ms of wall time for the whole recipe, the build current |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | The same plant; that crash file copied unchanged to `fuzz/regressions/placeholder_count/`; `mise exec -- just test` | Fails: `zganda-domain::corpus regressions::crash-069a325a3009f283bedbd21485ad2894e24043ca`, `test panicked: planted`, on both tries; 38 tests run, 37 passed, 1 failed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant and the same file (SHA-1 `069a325a…` checked with `shasum`), copied from `zganda-linux`; `mise exec -- just test` | Fails in the same way: `regressions::crash-069a325a…`, `test panicked: planted`, on both tries; 38 tests run, 37 passed, 1 failed. Plant and file removed on both machines afterwards |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just fuzz-min`, after the runs above had filled `fuzz/found/placeholder_count/`; the tracked corpus restored with `git checkout` and `git clean` afterwards | Exit 0. The merge: `39 files, 6 in the initial corpus`, `30 new files with 61 new features added; 43 new coverage edges`; cmin: `36 new files with 133 new features added; 112 new coverage edges`. The printed `git status --short fuzz/corpus` listed the seven hand-written seeds as deleted (`crlf`, `empty`, `forty-two`, `not-utf8`, `u32-max`, `u32-overflow`, `zero`) and 36 files named by SHA-1 as new: cmin keeps the content of what it keeps but renames every file to its SHA-1, and drops the empty file |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just test-slow`, then `git status --porcelain` | 15 tests run, 15 passed (nextest 2.50 s); then `just fuzz all 60`: `Done 74768090 runs in 61 second(s)`, 1,225,706 executions per second at the end; exit 0, 68 s of wall time in all; `git status --porcelain` empty |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just test-slow` | 15 tests run, 15 passed; the last line printed `the fuzz run belongs to Linux: run \`just fuzz\` on zganda-linux`, exit 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: the `run: just fuzz …` line deleted from `.github/workflows/fuzz.yml`; `mise exec -- just mirror`; then the file moved away | `.github/workflows/fuzz.yml: no step runs \`just fuzz\``, exit 1; with the file missing, `.github/workflows/fuzz.yml: there is no such workflow`, exit 1; restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just workflows'` with `fuzz.yml` | actionlint exit 0; zizmor `No findings to report`, fuzz.yml among the files audited; `pinact run --check --verify-comment` exit 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: the seven files of `fuzz/seeds/placeholder_count/` moved out, leaving it empty; `mise exec -- just test` | fails: `zganda-domain::corpus seeds::files`, `…/fuzz/seeds/placeholder_count holds no file`, on both tries; 34 tests run, 33 passed, 1 failed; the files moved back |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | With the seeds in `fuzz/seeds/` and no `fuzz/corpus/` in the checkout: `mise exec -- just fuzz placeholder_count 20`, then `git status --porcelain` | Exit 0; libFuzzer read 33 files from `fuzz/found/`, 0 from `fuzz/corpus/` and 6 from `fuzz/seeds/` (the empty seed is skipped); `Done 26126365 runs in 21 second(s)`; `git status --porcelain` empty (the empty `fuzz/corpus/placeholder_count/` the recipe makes is not shown) |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | After a 20 s run: `sha1sum` of the seeds; `mise exec -- just fuzz-min placeholder_count`; `sha1sum -c`; `git status --porcelain`; the new corpus removed afterwards | Exit 0. The merge into a scratch directory holding the seeds: `39 files, 6 in the initial corpus`, `30 new files … 43 new coverage edges`; those 30 copied into `fuzz/corpus/placeholder_count/`; cmin: `30 new files with 124 new features added; 104 new coverage edges`. Seeds unchanged (`sha1sum -c` silent); the one change in the tree was `?? fuzz/corpus/` (30 files, 369 bytes) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: a copy of the app's `.snap` as `zganda_app__tests__an_orphan.snap` in the same directory; `mise exec -- just snapshots` | fails: 53 tests run, 53 passed, then `encountered unreferenced snapshots:` naming the copy and `aborting because of unreferenced snapshots`, exit 1; with the copy deleted the same command exits 0 (`no unreferenced snapshots found`). Run once per group (`--nextest-profile slow` alone), the real `.snap` was reported unreferenced, which is why the recipe runs both groups in one run |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/message.rs`: a header `X-Planted` of 100 octets with no space, passed as `mail_builder`'s `Raw`, which folds only at white space; `mise exec -- cargo nextest run --locked -p zganda-mailgen` | `tests::every_message_passes_our_checks` FAILED, with the retry, with `message 0: line 2 is 111 octets long`; the other six passed. The header was removed; 7 of 7 passed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in the same place: the header's value made `=?utf-8?B?5Lo=?=` (the first two octets of a three-octet character) and `tail\n` appended to the bytes; `mise exec -- cargo nextest run --locked -p zganda-mailgen -E 'test(every_message_passes_our_checks)'` | FAILED with `message 0: bare line feed at octet 1448; line 2: =?utf-8?B?5Lo=?= is not UTF-8 on its own`. Restored; 7 of 7 passed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/stream.rs`: a public function returning `std::env::var("X").is_ok()`; `mise exec -- cargo clippy --locked -p zganda-mailgen`, with the pure crates' `clippy.toml` copied to `crates/mailgen/` | `warning: use of a disallowed method std::env::var` at the planted line: the crate's own copy is in effect. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `zganda-mailgen`, seed 7, `Mix::default()`, the first 10,000 messages, release build, measured by a scratch program outside the repository | Mean 3,927.3 octets (39,272,754 in all); with `attachment_size_max` 16,384 the mean was 4,500.3, so the default is 12,288. Shapes: plain 6,049, `multipart/alternative` 2,958, `multipart/mixed` 993 (495 of them with an alternative inside; 327, 333 and 333 with one, two and three attachments). Text parts 7bit 1,170, quoted-printable 8,318, base64 3,965; attachments, all base64, 1,992. RFC 2047 subjects 7,082; messages with an RFC 2231 `filename*` 725; messages with a folded header 8,822; replies 5,505, the longest `References` 12. Longest line 78 octets; lines over 78: 0; over 998: 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `INSTA_UPDATE=always`, then the two `.snap.eml` files of messages 1 and 7 read by `mailparse` 0.19.0 in a scratch program | Message 1: Hebrew From, To, Cc and Subject decoded; `multipart/alternative` with a `text/plain` and a `text/html` part, both UTF-8, the HTML holding the text's words in `p` elements. Message 7: `Re: příběh straße`, `In-Reply-To` and `References` naming message 6; `multipart/mixed` with a base64 text part and three attachments, file names `smörgås.png`, `año.zip` and `café příběh.jpg` read back from RFC 2231. Then without `INSTA_UPDATE`: 17 of 17 passed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/mix.rs`: one weight of `Mix::default()` changed, `script_weights[0]` 30 to 31, then `shape_weights[0]` 6 to 5, then `encoding_weights[1]` 4 to 3; `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen` | The first two: `tests::the_first_hundred_records_of_seed_seven_are_as_reviewed` FAILED, the eight binary snapshots unchanged (none of the first eight draws crossed a moved threshold). The third: both `tests::the_first_messages_of_seed_seven_are_as_reviewed` and the records snapshot FAILED; 15 passed. No file written (`git status`). Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/parts.rs`: each `text/html` leaf's `decoded_length` reported 2 too large; `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen -E 'test(mailparse)'` | FAILED on both tries: `message 1: 313 decoded octets where the record says 315`. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: one byte of `integration__tests__seed_7_message_3.snap.eml` changed (`Subject` to `subject`); `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen -E 'test(/seed_seven/)'` | `tests::the_first_messages_of_seed_seven_are_as_reviewed` FAILED on both tries; no `.snap.new.eml` written, `git status` showed the planted file alone. Restored, `cmp` equal |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: the same file's CRLF made LF (2,945 octets to 2,896); the same command | The binary snapshot FAILED on both tries; nothing written. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/message.rs`: a reply dated as drawn, without the rule that moves it one second after its parent; `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen -E 'test(/dated|lower_index/)'` | Both FAILED: `tests::a_reply_near_the_last_index_is_dated_after_its_parent`, and `props::a_reply_has_a_parent_with_a_lower_index` with `message 10589445482430953216 dated 214473336690, its parent 10589445482430953214 dated 214473336690`. Restored; the regression file proptest wrote was deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | A fresh `git clone` of the branch into the scratchpad; `git ls-files --eol` and `file` on `integration__tests__seed_7_message_0.snap.eml`; `cargo nextest run --locked -p zganda-mailgen` there, with the tools `mise.toml` pins | `i/crlf w/crlf attr/-text`, `ASCII text, with CRLF line terminators`: git kept the CRLF. 17 of 17 passed; `git status --porcelain` empty |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked -p zganda-mailgen --profile slow`, with the slow target's ten-minute limit, while other builds ran on the machine | Try 1 was stopped at 600.03 s (`TMT`), try 2 passed in 572.3 s and `flaky-result = "fail"` failed the run: the debug build of `a_million_messages_pass_our_checks_and_have_unique_message_ids` sits at the limit. Nothing else was run during the later runs |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same command, twice, with the override of twenty minutes for `package(zganda-mailgen) & binary(slow)`, the machine otherwise idle | PASS in 334.26 s and in 345.56 s (wall 334.47 s and 345.76 s) with a `HashSet` of the identifiers, then in 359.27 s (wall 359.54 s) with the `BTreeSet` the lints require; 5 tests run, 5 passed, one reported slow at each minute from the first |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --cargo-profile release -p zganda-mailgen --profile slow` | PASS in 11.4 s and 14.0 s with the `HashSet`, 13.64 s with the `BTreeSet` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | A throwaway sum of `record.size` and the release-built `slow` test binary run directly under `/usr/bin/time -l` | 1,000,000 messages, `TOTAL 3901035943` octets (3.90 GB, a mean of 3,901 octets a message); `test result: ok`, 12.03 s wall, 11.82 s user; maximum resident set size 121,503,744 octets and peak memory footprint 120,488,392 octets with the `HashSet`; with the `BTreeSet` (no sum) 13.68 s wall and 108,789,760 and 107,758,000 octets. The one process holds a million message identifiers. The sum was not committed |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `/usr/bin/time -v mise exec -- cargo nextest run --locked -p zganda-mailgen --profile slow` at the committed test | PASS in 364.37 s (wall 6:07.61 with the build), 5 tests run, 5 passed; the maximum resident set size, 400,284 kbytes, is of the whole build and test tree |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | The throwaway sum of `record.size` (applied in the clone, reverted there) and the release-built `slow` test binary run directly under `/usr/bin/time -v`; nextest `--cargo-profile release` first | nextest PASS in 16.06 s; the binary: `TOTAL 3901035943`, the same octets as on the Mac, 12.99 s wall, maximum resident set size 126,232 kbytes with the `HashSet` of the identifiers |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The first three `.snap.eml` files of `crates/mailgen/tests/snapshots/` copied to a scratch directory as `0000000.eml` to `0000002.eml`, beside `notes.txt` and `12.eml`; the built program on it | Three lines, exit 0, the other two files passed over. Each agrees with `integration__tests__seed_7_records.snap`: subjects (Chinese, Hebrew, Latin), every name and address of `from`, `to` and `cc`, dates 946684835, 946685333 and 946685557, the message identifiers, no `In-Reply-To` or references, and the parts (`text/plain` utf-8 quoted-printable 317; `multipart/alternative` with utf-8 quoted-printable 231 and 313; with us-ascii base64 224 and 297); no violation |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `private const int Success   =   0;` in `Program.cs`; `just oracle` | FAIL, exit 1: `oracle/Program.cs : error : Was not formatted.` Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `catch (Exception error)` without its filter in `Program.cs`; `just oracle` | FAIL, exit 1: `CA1031` and `S2221` at `Program.cs(80)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `PackageVersion` BouncyCastle.Cryptography 2.7.0 (a transitive package) added to `Directory.Packages.props`, the lock file unchanged; `just oracle` | FAIL, exit 1: `NU1004: Transitive dependency BouncyCastle.Cryptography moved to be centraly managed invalidated the lock file`; the lock file was not rewritten. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: a warning pragma disabling `CA1031` as line 4 of `Program.cs` (intent-to-add); `just suppressions`, then `just oracle` | `suppressions` FAIL, exit 1: `oracle/Program.cs:4: suppression:` and the line. `oracle` FAIL: `S1309` at `Program.cs(4,1)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the directive that turns nullable checking off as line 4, and a qualified `SuppressMessage` attribute on `Program`; `just suppressions`, then `just oracle` | `suppressions` FAIL, exit 1, naming lines 4 and 15. `oracle` FAIL: `NULL001`, which stops the build before the compiler. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `_ = DateTime.UtcNow;` in `Main`, and the two header lines removed from `Program.cs`; `just oracle` | FAIL, exit 1: `RS0030` naming `DateTime.UtcNow` and the list's reason, `S6354`, `S6566`, and `IDE0073` at `Program.cs(1,1)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `oracle/global.json` at 11.0.101; `just versions` | FAIL, exit 1: `oracle/global.json: the SDK 11.0.101, but mise.toml pins dotnet 11.0.100`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `mise.toml`'s entry as the plain string `dotnet = "11.0.102"`, then `"11.0.100"`; `bun tools/versions.ts` | `… the SDK 11.0.100, but mise.toml pins dotnet 11.0.102`, exit 1; then exit 0. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the `just oracle` step removed from `ci.yml`'s `checks`; `just mirror` | FAIL, exit 1: `` .github/workflows/ci.yml: ci runs `oracle`, but no step of checks does ``. Reverted |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | The clone at the commit; `mise install` (mise 2026.12.3), `mise ls dotnet`, then `mise exec -- dotnet --version` | `mise install` leaves the SDK out (`dotnet 11.0.100 (lazy)`); the first `dotnet` installs it into mise's `dotnet-root` (567 MB) and then stops: `Couldn't find a valid ICU package installed on the system`. After `sudo apt-get install -y libicu78` (78.2-2ubuntu1.1) and `mise uninstall dotnet@11.0.100`, `mise exec -- dotnet --version` installs it in 9.7 s and prints `11.0.100` |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just oracle` with an empty NuGet cache, then `just versions mirror suppressions`, then the built program on the first three `.snap.eml` files | PASS, 0 warnings, 0 errors, 6.0 s wall with the restore; the checks pass; the three lines are byte for byte the Mac's (the same MD5) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Fix: `UnauthorizedAccessException` caught with the other two; a scratch directory with `0000000.eml` and `0000001.eml` at `chmod 000`; then a directory at `chmod 000`; the built program on each | First: the line of `0000000.eml`, then `oracle: 0000001.eml: Access to the path … is denied.`, exit 1. Second: `oracle: <directory>: Access to the path … is denied.`, exit 2. Before the fix neither catch took this exception, which is not an `IOException` (read) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Fix: a copy of the first `.snap.eml` with `Date: not a date`; the built program | `"date":null`, exit 0 (MimeKit gives `DateTimeOffset.MinValue`, which was written as -62135596800) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Fix: `RestoreLockedMode` conditioned on `RestoreForceEvaluate`; Roslynator moved to 5.0.0 in `Directory.Packages.props`; `dotnet restore`, then `dotnet restore --force-evaluate`, in `oracle/` | Plain restore: `NU1004: The package reference Roslynator.Analyzers version has changed`, exit 1. `--force-evaluate`: exit 0, no error, the lock file rewritten to 5.0.0. Both files restored; `just oracle` PASS, 0 warnings |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run -p zganda-testkit` with the six oracle tests written and `oracle.rs` absent | Failed to compile, as expected: `error[E0432]: unresolved import zganda_testkit::oracle`. With `oracle.rs`: 15 of 15 passed in 0.014 s; none starts the C# program |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just oracle`, then `/usr/bin/time -p mise exec -- cargo nextest run --locked -p zganda-testkit --profile slow`: `mimekit_reads_twenty_thousand_messages_as_their_records_say`, messages 0 to 19,999 of seed 7 written to a temporary directory and read by MimeKit in one run | PASS in 5.66 s (wall 6.26 s with the build check); every line agrees with its record, and MimeKit reports no `Major` or `Critical` violation |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the record of message 4321's first text part says `charset` `iso-8859-1` (`crates/mailgen/src/parts.rs`); the slow test as above | FAIL on both tries: `problems found: 1` … `message 4321: body.parts[0].charset: the record says iso-8859-1, MimeKit read utf-8`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: message 4321 starts with an unfolded header line of 1,500 octets (`X-Long: ` and 1,492 letters, put before the bytes mail-builder wrote); the slow test as above, then `mise exec -- cargo nextest run -p zganda-mailgen` | Slow test FAIL: `message 4321: MimeKit reports OversizedLine (Major)`. The generator's fast group passed, 17 of 17: its own checks read indices 0 to 299 and 1,000,000 to 1,000,049 only, so the plant was moved |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the same header in message 123; the slow test, then `mise exec -- cargo nextest run -p zganda-mailgen` | Slow test FAIL: `message 123: MimeKit reports OversizedLine (Major)`. Fast group FAIL, 16 of 17: `every_message_passes_our_checks`, `message 123: line 1 is 1500 octets long`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- just test` with the oracle's fast tests | 63 tests run, 63 passed, nextest's summary 0.55 s, wall 6.46 s |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just oracle`, then `/usr/bin/time -p mise exec -- cargo nextest run --locked -p zganda-testkit --profile slow`, the oracle's first run over generated mail on Linux arm64 | `oracle` 0 errors, 2.1 s; the test PASS in 3.58 s (wall 6.04 s with the test build): the twenty thousand lines agree with their records, no `Major` or `Critical` violation |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions` at `6352390`, the benchmark's group carrying `Callgrind::hard_limits([(EventKind::Ir, 164)])` | 149 instructions, as before the limit (`No change`); `Gungraun result: Ok`, exit 0. The limit is the count plus about 10 % |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | Plant: a loop of 1,000 steps through `black_box` at the head of `PlaceholderCount::parse` (`crates/domain/src/lib.rs`); the same command | FAIL, exit 3: `Performance has regressed: Instructions (4150) exceeds limit by 3986 (>164)`, `Callgrind: Instructions (4150): 4150 exceeds limit of 164 by 3986`, `Gungraun result: Regressed`. Reverted |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `mise exec -- just bench benchmarks "" "Mac17,7, Apple M5 Max"` at `ca5177f`, clean tree, the host busy with other work | Record `benchmarks/2026-12-09-ca5177f-linux-aarch64.json`: criterion 6.50 ns (5.88 to 6.99 ns), gungraun 149 instructions; `virtual` true, the host's description in `host`; `chip`, `model` and `cores` absent (`lscpu` prints `-` and gives no core kinds); Valgrind 3.26.0, runner 0.20.1, `clean` true. `grep -c` for the VM's host name, user, `/Users/` and `/home/` gives 0, and the host's serial number is absent |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max, on mains power, 1-minute load about 5 (background services; no build running) | `mise exec -- just bench benchmarks` at `ca5177f`, clean tree | Record `benchmarks/2026-12-09-ca5177f-macos-arm64.json`: criterion 5.27 ns (5.27 to 5.28 ns); `power` mains, `virtual` false, 6 performance and 12 efficiency cores; no instruction count ("the instruction counts belong to Linux"); `clean` true. `grep -c` for the host name, user, `/Users/` and `/home/` gives 0, and the serial number is absent |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the 1,000-step `black_box` loop in `PlaceholderCount::parse`; `mise exec -- just bench target/benchmarks benchmarks/2026-12-09-ca5177f-macos-arm64.json` | criterion `[231.23 ns 231.61 ns 232.06 ns]`; the comparison printed `criterion parse_a_ten_digit_count: 5.27 -> 231.03 ns (+4282.33 %)`, no machine or toolchain line; exit 0, as a comparison fails nothing. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max, the host shared with another project's builds | `mise exec -- just coverage`, the KDE prefix current | Exit 0 in 27 s of wall time. The recipe printed `the KDE prefix is current: the crates that link Qt are measured`, the table by file with relative names and no `tests/` file, the uncovered lines by file, and the table by crate: app 98.31 %, backend 100 %, cli 69.51 %, domain 100 %, engine 100 %, kit 100 %, mailgen 99.57 %, render 66.67 %, runtime 72 %, shell 0 %, shim 100 %, store 100 %, test-abort 0 %, testkit 66.39 % of lines; total 67.34 % of lines, 61.04 % of functions, 68.67 % of regions. Written: `coverage.json` 13 KB, `lcov.info` 81 KB, `html/` 872 KB |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: a public `planted_untested` in `zganda-kit` that no test calls; `mise exec -- just coverage` | Exit 0; `Uncovered Lines:` named `crates/kit/src/lib.rs: 16-18`, the function's body, and the crate's row fell to 62.5 % of lines, 50 % of functions. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `NEXTEST_PROFILE=mutants cargo mutants --package zganda-domain`, then the log of the caught mutant (`Display::fmt` of `PlaceholderCount`) | Each log says `nextest profile: mutants`; the caught mutant's log has one `FAIL` (`seeds::u32-max`) and `Cancelling due to test failure`, with no `TRY 2`: its tests ran once |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max, the host shared with another project's builds | `mise exec -- just mutation` | Exit 0 (cargo-mutants exit 2). `188 mutants tested in 3m: 35 missed, 120 caught, 33 unviable`, 0 timed out; 167 s from start to end. The baseline built and tested only the nine crates that have mutants (app, cli, domain, engine, mailgen, render, runtime, store, testkit), not the excluded Qt crates. Missed: 2 in `zganda-cli`, 1 in `zganda-domain`, 4 in `zganda-mailgen`, 1 in `zganda-render`, 4 in `zganda-runtime`, 23 in `zganda-testkit` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the assertion on `"x"` removed from `parse_reads_a_number_and_names_what_is_wrong`; in the same run, `the_service_answers_from_the_store` weakened from `== 42` to `> 0`; `mise exec -- just mutation` | Exit 0 (cargo-mutants exit 2), 36 missed. No mutant of `PlaceholderCount::parse` survived, because cargo-mutants 27.1.0 makes only one of it, `Ok(Default::default())`, which is unviable (no `Default`), and it does not mutate the method call `text.is_empty()` or the `parse` chain: the removed assertion cannot show. The weakened assertion did: `crates/engine/src/lib.rs:17:9: replace PlaceholderService::answer -> u32 with 1` was listed as missed, while `with 0` stayed caught. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just mutation main`, with no Rust change in the worktree | Exit 0. `target/measure/changes.diff` of 27,575 lines; `154 mutants tested in 2m: 28 missed, 99 caught, 27 unviable`. Every mutant tried is in a file the branch changed (domain, mailgen, testkit); none in cli, render, engine, store or app, which it did not change in source, nor in runtime, whose changes are in imports and tests. In `zganda-domain` the mutants of `Display::fmt` (line 43) and `fuzz_one` (line 57), inside the branch's hunk at lines 37 to 72, were tried and that of `parse` (line 30), outside it, was not |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the `just mutation` step removed from `.github/workflows/measure.yml`; `mise exec -- just mirror` | Exit 1: `.github/workflows/measure.yml: no step runs \`just mutation\``. Restored, exit 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max, the host shared with another project's builds | `mise exec -- just coverage all`, the KDE prefix current | Exit 0 in 6 min 23 s of wall time, of which the slow group took 350 s, nearly all of it the million-message test under coverage (over 300 s). The fast group: 63 tests passed; the slow group: 21 passed, no retry. By crate, lines: app 98.31 %, backend 100 %, cli 95.12 %, domain 100 %, engine 100 %, kit 100 %, mailgen 99.57 %, render 93.33 %, runtime 92.5 %, shell 87.89 %, shim 100 %, store 100 %, test-abort 0 % (its program ends by aborting and writes no coverage), testkit 81.23 %; total 88.38 % of lines, 84.34 % of functions, 86.79 % of regions, against 67.34 %, 61.04 % and 68.67 % for the fast group alone |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `crates/backend/clippy.toml`: the root settings and the bans on `serde`'s and `tracing`'s entry points; `mise exec -- just lint` | Passed, exit 0: the backend contract depends on neither, and Clippy says nothing of their entries |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `serde` (with `derive`), `serde_json` and `tracing` (no defaults, `std`) in `zganda-backend`'s `[dependencies]`, the lock updated offline; a struct deriving `serde::Serialize`, and a function calling `tracing::info!`, holding `tracing::info_span!` as a `tracing::Span` and returning `serde_json::to_string` of the struct; `mise exec -- just lint` | Failed, exit 101: `disallowed macro` for `serde::Serialize`, `tracing::info`, `tracing::info_span`, `tracing::span` and `tracing::event` (inside `info!`), `disallowed method` for `serde_json::to_string`, `disallowed type` for `serde::Serializer` (in the derive), `tracing::Span` and `tracing::Level`, each with its note (`the contract has no wire or stored form`, `the contract does not log`); no entry reported as a path that does not exist. Manifest, source and lock restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Probe: the pure crates' `clippy.toml` in place of the backend contract's, and a trait whose method returns `impl Future<Output = Result<u32, String>> + Send`, implemented with `async move`; `mise exec -- just lint` | No banned list of the pure crates fired; the only findings were `manual_async_fn`, `items_after_test_module` and `dead_code`. The contract's own file was put back |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max, the host shared with another project's builds | `mise exec -- just mutation` after the tests for the oracle's guards and diagnostics, the runtime's error text and the generator's two boundaries | Exit 0. `188 mutants tested in 3m: 16 missed, 139 caught, 33 unviable`, against 35 missed and 120 caught before them. Every one of the 18 aimed at is caught, and `write -> Ok(vec![])` with them. The 16 left: two equivalent (`\|` for `^` in `stream`), `fuzz_one -> ()`, six in programs only the slow group starts (`cli` 2, `render` 1, `ask_helper` 3), five on the oracle's path that starts MimeKit (`read`, `read_with`, `message_files` 3), and the two harness `main`s of `zganda-testkit`'s `files` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `tracing`'s macros, types and subscriber calls added to the four pure crates' `clippy.toml`, the copies compared with `cmp`; `mise exec -- just lint` | The four files are byte for byte alike. Passed, exit 0: no pure crate depends on `tracing` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `tracing` (no defaults, `std`) in `zganda-domain`'s `[dependencies]`, the lock updated offline; a function calling `tracing::info!` and holding `tracing::info_span!` as a `tracing::Span`; `mise exec -- just lint` | Failed, exit 101: `disallowed macro` for `tracing::info`, `tracing::info_span`, `tracing::span` and `tracing::event`, `disallowed type` for `tracing::Span` and `tracing::Level`, each with the note `a pure crate does not log`; no entry reported as a path that does not exist. Manifest, source and lock restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | At `9b96059`, the branch's last commit, as are the rows below. Planted: `Display for PlaceholderCount` writes `{n}0` when `n % 2_000 == 1_999`; `mise exec -- just test`, three runs | 79 tests run, 79 passed in each run: 256 cases did not reach the defect |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant; `/usr/bin/time -p mise exec -- just test-slow` | Fails, exit 100: `zganda-domain::integration props::printing_then_parsing_gives_the_same_count` on both tries, minimal failing input `PlaceholderCount(1781493999)`; `crates/domain/tests/integration.proptest-regressions` written with one `cc` line. The run cancelled, then waited for the running million-message test: 349 s, wall 373 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant; the slow profile again, `PROPTEST_CASES=10000 mise exec -- cargo nextest run --locked -p zganda-domain --profile slow`, then with `PROPTEST_CASES=20` | Each fails at once from the saved case, `successes: 0`, 0.007 s and 0.006 s a try. Plant and regression file removed |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | Planted: `assert!(!bytes.starts_with(b"zg!"), "planted")` as the first line of `fuzz_one`; `/usr/bin/time -p mise exec -- just fuzz placeholder_count 60` | Exit 1: `planted`, `SUMMARY: libFuzzer: deadly signal`, found by a `CMP` mutation (`DE: "zg!"`) right after `INITED`; `fuzz/artifacts/placeholder_count/crash-5b5ea06c92bcd5ef46796fea03f15b0c8e22b6b9` holding `zg!\0\09\n8(`; wall time 0.63 s for the recipe |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | The same plant; that crash file copied unchanged to `fuzz/regressions/placeholder_count/`; `mise exec -- just test` | Fails, exit 100: `zganda-domain::corpus regressions::crash-5b5ea06c…`, `test panicked: planted`, on both tries; 41 of 80 tests run, 40 passed, 1 failed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant and the same file (SHA-1 `5b5ea06c…` checked with `shasum`), copied from `zganda-linux`; `mise exec -- just test`; then the plant removed and `mise exec -- cargo nextest run --locked -p zganda-domain` | Fails in the same way on both tries; 38 of 80 run, 37 passed, 1 failed. With the code fixed and the file kept: `PASS regressions::crash-5b5ea06c…`, 12 of 12. File and `fuzz/artifacts/` removed on both machines |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | In `~/zganda` at the commit, `git status --porcelain -uall` empty: `/usr/bin/time -p mise exec -- just fuzz placeholder_count 60`, then `git status --porcelain` and `git status --porcelain --ignored fuzz` | Exit 0; `Done 87149303 runs in 61 second(s)`, 1,428,677 executions per second at the end; wall 61.6 s. `git status --porcelain` empty; the ignored paths `fuzz/found/` and `fuzz/target/` alone |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: the seven files of `fuzz/seeds/placeholder_count/` moved out, leaving it empty; `mise exec -- just test` | Fails, exit 100: `zganda-domain::corpus seeds::files`, `…/fuzz/seeds/placeholder_count holds no file`, on both tries; 33 of 73 tests run, 32 passed, 1 failed; the files moved back |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: one byte of `integration__tests__seed_7_message_3.snap.eml` changed (`Subject` to `subject`); `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen -E 'test(/seed_seven/)'` | `tests::the_first_messages_of_seed_seven_are_as_reviewed` FAILED on both tries, exit 100; `git status --porcelain -uall` showed the planted file alone, no `.snap.new` written. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: the same file's CRLF made LF (2,945 octets to 2,896); the same command | The binary snapshot FAILED on both tries; nothing written. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | A fresh `git clone` of the branch into the scratchpad; `git ls-files --eol` and `file` on `integration__tests__seed_7_message_0.snap.eml`; `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen` there | `i/crlf w/crlf attr/-text`, `ASCII text, with CRLF line terminators`; 19 of 19 passed; `git status --porcelain` empty. The clone removed |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/mix.rs`: `encoding_weights[1]` of `Mix::default()` 4 to 3; `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen` | `tests::the_first_messages_of_seed_seven_are_as_reviewed` and `tests::the_first_hundred_records_of_seed_seven_are_as_reviewed` FAILED on both tries; 17 passed, 2 failed; no file written. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/parts.rs`: each `text/html` leaf's `decoded_length` reported 2 too large; `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen -E 'test(mailparse)'` | `tests::mailparse_reads_each_part_as_the_record_describes_it` FAILED on both tries: `message 1: 313 decoded octets where the record says 315`. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/mailgen/src/message.rs`: a header `X-Planted` of 100 octets with no space, passed as `mail_builder`'s `Raw`; `mise exec -- cargo nextest run --locked -p zganda-mailgen` | `tests::every_message_passes_our_checks` FAILED on both tries with `message 0: line 7 is 111 octets long`; `props::every_seed_gives_messages_that_pass_our_checks` (`seed 0, message 0: line 6 is 111 octets long`) and both seed-seven snapshots failed with it; 15 passed. With `CI` unset the run wrote three `.snap.new` files and a regression file, all deleted. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just oracle`; planted in `crates/mailgen/src/parts.rs`: the record of each text part of message 4321 says `charset` `iso-8859-1`; `mise exec -- cargo nextest run --locked -p zganda-testkit --profile slow` | FAIL on both tries: `problems found: 2`, `message 4321: body.parts[0].charset: the record says iso-8859-1, MimeKit read utf-8` and the same for `body.parts[1]`. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: message 123 starts with an unfolded header line of 1,500 octets (`X-Long: ` and 1,492 letters, before the bytes mail-builder wrote); the same slow test, then `CI=true mise exec -- cargo nextest run --locked -p zganda-mailgen` | Slow test FAIL on both tries: `message 123: MimeKit reports OversizedLine (Major)`, `problems found: 1`. Fast group FAIL, 18 of 19: `every_message_passes_our_checks`, `message 123: line 1 is 1500 octets long`. Restored |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | Planted: a loop of 1,000 steps through `black_box` at the head of `PlaceholderCount::parse`; `mise exec -- cargo bench --locked -p zganda-bench --bench parse_instructions` | FAIL, exit 3: `Instructions: 4149\|149 (+2684.56%)`, `Performance has regressed: Instructions (4149) exceeds limit by 3985 (>164)`, `Gungraun result: Regressed`. Restored: 149 instructions, `Gungraun result: Ok`, exit 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant; `mise exec -- just bench target/benchmarks benchmarks/2026-12-09-ca5177f-macos-arm64.json` | criterion `[246.49 ns 247.12 ns 247.75 ns]`; the comparison printed `criterion parse_a_ten_digit_count: 5.27 -> 245.27 ns (+4552.54 %)`, exit 0. The new record names its machine (`os` macOS, `arch` arm64, `model` Mac17,7, `chip` Apple M5 Max, `power` mains, `virtual` false) and has `clean` false. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: a public `planted_untested` in `zganda-kit` that no test calls; `/usr/bin/time -p mise exec -- just coverage` | Exit 0 in 7.5 s; `Uncovered Lines:` names `crates/kit/src/lib.rs: 16-18`, the function's body; the file's row 62.50 % of lines, 50 % of functions. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `the_service_answers_from_the_store` weakened from `assert_eq!(…, 42)` to `assert!(… > 0)`; `/usr/bin/time -p mise exec -- just mutation` | Exit 0 (cargo-mutants exit 2). `192 mutants tested in 3m: 15 missed, 144 caught, 33 unviable`, wall 182 s. `crates/engine/src/lib.rs:17:9: replace PlaceholderService::answer -> u32 with 1` listed as missed, `with 0` caught. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `zganda-testkit` moved from `zganda-app`'s `[dev-dependencies]` to its `[dependencies]`, the lock updated offline; `mise exec -- just deny` | The first line passes (`advisories ok, bans ok, licenses ok, sources ok`); the second fails, exit 2: `error[banned]: crate 'zganda-testkit = 0.0.0' is explicitly banned` at `deny.shipped.toml:13`, `bans FAILED`. Manifest and lock restored. The plant in `zganda-domain` no longer builds: the testkit depends on the domain, so cargo reports a cyclic package dependency; in `zganda-engine`, which is not among the testkit's wrappers, the first line already fails |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `private const int Success   =   0;` in `Program.cs`; `mise exec -- just oracle` | FAIL, exit 1: `oracle/Program.cs : error : Was not formatted.` Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `catch (Exception error)` without its filter in `Program.cs`; `mise exec -- just oracle` | FAIL, exit 1: `CA1031` at `Program.cs(82,17)` and `S2221` at `Program.cs(82,24)`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `PackageVersion` BouncyCastle.Cryptography 2.7.0 added to `Directory.Packages.props`, the lock file unchanged; `mise exec -- just oracle` | FAIL, exit 1: `NU1004: Transitive dependency BouncyCastle.Cryptography moved to be centraly managed invalidated the lock file`; the lock file not rewritten. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `#pragma warning disable CA1031` as line 4 of `Program.cs`; `mise exec -- just suppressions` | FAIL, exit 1: `oracle/Program.cs:4: suppression: #pragma warning disable CA1031`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `oracle/global.json` at 11.0.101; `mise exec -- just versions` | FAIL, exit 1: `oracle/global.json: the SDK 11.0.101, but mise.toml pins dotnet 11.0.100`. Reverted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the `run: just oracle` step removed from `ci.yml`; then the `just fuzz` line from `fuzz.yml`; then the `just mutation` line from `measure.yml`; `mise exec -- just mirror` after each | Each FAIL, exit 1: `` .github/workflows/ci.yml: ci runs `oracle`, but no step of checks does ``; `.github/workflows/fuzz.yml: no step runs `just fuzz``; `.github/workflows/measure.yml: no step runs `just mutation``. Restored, exit 0 |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `serde` (with `derive`), `serde_json` and `tracing` (no defaults, `std`) in `zganda-backend`'s `[dependencies]`, the lock updated offline; a struct deriving `serde::Serialize`, and a function calling `tracing::info!`, holding `tracing::info_span!` as a `tracing::Span` and returning `serde_json::to_string` of the struct; `mise exec -- just lint` | Failed, exit 101: `disallowed macro` for `serde::Serialize`, `tracing::info`, `tracing::info_span`, `tracing::span` and `tracing::event`, `disallowed method` for `serde_json::to_string`, `disallowed type` for `serde::Serializer`, `tracing::Span` and `tracing::Level`, with the notes `the contract has no wire or stored form` and `the contract does not log`. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | The same plant in `zganda-domain`, one of the four pure crates; `mise exec -- just lint` | Failed, exit 101, with the same nine entries and the notes `a pure crate has no wire or stored form` and `a pure crate does not log`; no entry reported as a path that does not exist. Restored |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max, on mains power, no build of another project running | `/usr/bin/time -p mise exec -- just test-slow` at `9b96059`, the whole slow group in one run | Exit 0, wall 360.3 s; 21 tests run, 21 passed, no retry; nextest's summary 357.1 s. `a_million_messages_pass_our_checks_and_have_unique_message_ids` 357.07 s (limit 20 minutes), `props::a_message_made_alone_equals_the_same_index_of_a_run` 19.24 s, `mimekit_reads_twenty_thousand_messages_as_their_records_say` 6.65 s, `models::update_agrees_with_the_table_after_every_event` 2.13 s, `props::printing_then_parsing_gives_the_same_count` 0.115 s; the last line `the fuzz run belongs to Linux`. Worktree unchanged |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | `/usr/bin/time -p mise exec -- just test-slow` at `9b96059`, the whole slow group in one run, the fuzz run included | Exit 0, wall 449.8 s; 21 tests run, 21 passed, no retry; nextest's summary 358.5 s, the million-message test 358.48 s, the MimeKit test 4.07 s. Then `just fuzz all 60`: 40 inputs read (34 from `fuzz/found/`, 6 from `fuzz/seeds/`), `Done 89628656 runs in 61 second(s)`, 1,469,322 executions per second at the end. `git status --porcelain` empty |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` at `9b96059`, `workflows` included | Passed, exit 0, wall 27.1 s; `reuse` compliant; actionlint, zizmor (`No findings to report`) and pinact clean; no leaks; the oracle 0 warnings; fast group 79 of 79 in 0.51 s; worktree clean |
| 2026-12-09 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 17 CPUs (Apple), GCC 15.2.0 | in `~/zganda` at `9b96059`: `mise exec -- just reuse secrets suppressions versions mirror no-cpp deny scripts oracle fmt-check doc build build-release lint test`, every recipe of `ci` but `workflows` in `ci`'s order, then `test -z "$(git status --porcelain)"` | Passed, exit 0, wall 93.2 s; the oracle 0 warnings; fast group 79 of 79 in 0.50 s; worktree clean. `workflows` needs the token of the Mac's wrapper and ran in the host's gate |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: a copy of the app's `.snap` as `zganda_app__tests__an_orphan.snap` in the same directory; `/usr/bin/time -p mise exec -- just snapshots` | Fails, exit 1: 94 tests run, 94 passed (the million-message test among them), then `encountered unreferenced snapshots:` naming the copy and `aborting because of unreferenced snapshots`; wall 351.6 s. The copy deleted |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- just snapshots` at `9b96059` | Exit 0, wall 353.1 s: 94 tests run, 94 passed, `no unreferenced snapshots found`; no snapshot changed, worktree unchanged |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `/usr/bin/time -p mise exec -- just mutation main` at `9b96059` | Exit 0 (cargo-mutants exit 2), wall 159.1 s. `158 mutants tested in 3m: 8 missed, 123 caught, 27 unviable`. Missed: `fuzz_one -> ()` (the tests give it only inputs that satisfy its law); `\|` for `^` at `stream.rs:68` and `:69` (equivalent: the two halves share no bit); `files::run` and `files::fuzz_replay` as `Default::default()` (the harness `main`s of test targets, whose exit status no test reads); and on the oracle's path that starts MimeKit, `read -> Ok(vec![])`, `delete !` in `read_with` (the program's exit status) and `message_files -> Ok(0)`, which only a run of the C# program tells apart, and that run is in the slow group. `zganda-cli`, `zganda-render` and `zganda-runtime` had no mutant in the branch's diff |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace` at `9b96059`, after `just _kde-current` passed and one warm-up run, three runs timed with `/usr/bin/time -p` | 79 tests run, 79 passed, 0 skipped, in each; wall time 0.83 s, 0.82 s, 0.79 s, median 0.82 s, against 0.53 s for 24 tests before the stage; nextest's own summary 0.46 s to 0.50 s; the slowest test `props::a_message_made_alone_equals_the_same_index_of_a_run` 0.48 s. Within the fast group's limits of 5 s a test and 2 minutes a run |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace` at `87d1d6e`, after `just _kde-current` passed and one warm-up run, three runs timed with `/usr/bin/time -p`, taken while the machine's load average was 101 (other projects' containers running) | 79 tests run, 79 passed, 0 skipped, in each; wall time 5.37 s, 5.31 s, 5.20 s, median 5.31 s; nextest's own summary 3.77 s to 4.00 s. Slower than the 0.82 s of the earlier row because of that load, so a later row is compared with both. Within the fast group's limits of 5 s a test and 2 minutes a run |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `docker ps -a`, `docker volume ls -q` and `docker images`, written to `target/servers-before/` at `87d1d6e` | Other projects' state before the stage: 9 containers (among them `james`, `stalwart` and `cyrus`), 52 volumes and 22 images; the counts are compared at the end of the stage, which must find the same ones |
| 2026-12-09 | `zganda-linux` (OrbStack, arm64) | planted `assert!(!bytes.starts_with(b"WARC/1.1\r\nZ"), "planted")` at the top of `fuzz_one` in `crates/testkit/src/warc.rs`; `just fuzz warc_records 60` | Exit 1 after 9 s in all, build included: the fuzzer found an input starting with `WARC/1.1\r\nZ`, printed `planted` and wrote `fuzz/artifacts/warc_records/crash-2863322e…` |
| 2026-12-09 | `zganda-linux` (OrbStack, arm64) | the crash copied to `fuzz/regressions/warc_records/`, `just test` | Exit 100: `zganda-testkit::corpus regressions::crash-2863322e…` failed, the 45 other trials of the crate passed. The plant, the copy and `fuzz/artifacts/` were removed, and the clone was clean |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-up stalwart` from nothing: no `zganda-servers` container or volume, no `build/servers/`, the Stalwart and Mailpit images removed (the CLI image stayed, as an image of another name shares its digest) | Exit 0, wall 18.2 s: `stalwart 1.2.3`, then `ok` for jmap, imap, managesieve, caldav, carddav and submission. With the images present and nothing else, 12.2 s; a second `servers-up stalwart` on the seeded server printed `stalwart: already seeded` and five `ok` lines (no submission check) in 2.0 s. `seed-mail` was already built |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `docker compose -p zganda-servers logs stalwart` after `servers-up stalwart` | The web interface is disabled by the set-up plan, and no download of it appears in the log. Stalwart also downloads ASN and geolocation tables from GitHub at its first normal start; the second plan disables them, and the last start downloads nothing |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: alice's password changed through the CLI image (`apply --stdin`, an upsert of the account); `bun tools/servers.ts check stalwart` | Fails, exit 1: under `stalwart 1.2.3`, jmap, caldav and carddav `401 … You have to authenticate first`, imap and submission `curl: (67) Login denied`, managesieve `NO "Authentication failed"`. Reverted with `just servers-reset stalwart`, six `ok` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `just servers-down stalwart`, `build/servers/stalwart.json` removed, `docker compose -p zganda-servers --profile stalwart up --wait`; `docker compose ps`; `bun tools/servers.ts check stalwart` | `ps`: sink and stalwart `(healthy)`. The check fails, exit 1: `stalwart (not seeded)` and each of the six protocols `not seeded: build/servers/stalwart.json is missing`. Reverted with `just servers-reset stalwart` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `bun tools/servers.ts seed stalwart` on the seeded server | Refused, exit 1: ``stalwart: alice already holds 40 messages; run `just servers-reset stalwart` ``. Afterwards `STATUS INBOX` still 26 and the JMAP check `ok` (40) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `docker compose -p zganda-servers stop sink`; `bun tools/servers.ts check stalwart` | Fails, exit 1, in 1 s: the five reading checks `ok`, submission `docker compose port sink 8025 failed: service "sink" is not running`. The sink started again |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `env PATH=/usr/bin:/bin "$(mise which bun)" tools/servers.ts status` | Refused, exit 1, one line: `no container engine with Compose answers: install or start one, such as OrbStack on macOS` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2 | Planted: `just servers-down stalwart`, `nc -l 127.0.0.1 21000 &`, `just servers-up stalwart` | First run, before the script tried ports itself: OrbStack started the container without error and port 21000 was left unreachable (`Connection refused` after `nc` exited), so the engine gives no message to read. With the script trying each published port before `compose up`: refused, exit 1, `stalwart: host port 21000 is already in use by another program`. `nc` killed, then `just servers-reset stalwart`, six `ok` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-up cyrus` after `servers-down cyrus` and removing `build/servers/cyrus*` and the Cyrus certificate (image already pulled; the sink already running) | Exit 0, wall 9.9 s: `cyrus 3.13.8-650-g373ea661b`, then `ok` for jmap, imap, managesieve, caldav and carddav. `just servers-reset cyrus` took 20.5 s wall. Submission is not listed; see the next row |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `curl --ssl-reqd --cacert build/servers/tls/ca.crt --login-options AUTH=PLAIN -u <login>:<password> --mail-from alice@example.test --mail-rcpt bob@example.test -T <message> smtp://127.0.0.1:21024`, as `alice` and as `alice@example.test` | STARTTLS works with the test certificate mounted over Postfix's snakeoil files (verify result 0). Both logins end `334`, then `535 5.7.8 Error: authentication failed: authentication failure`; Postfix logs `SASL authentication failure: Password verification failed`, and `fakesaslauthd` logs no connection from Postfix. Submission stays unlisted for Cyrus |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `/usr/bin/time -p docker compose -p zganda-servers -f servers/compose.yaml --profile james build`, then the same again, then `docker image inspect --format '{{.Architecture}}' zganda-servers-james` | First build 4.6 s wall: the Temurin layers pulled; the published James layers were already in the build cache from an export of the same stage (that pull took 10.5 s). Second build 0.5 s, all cached. `arm64`; image 750 MB. `docker buildx build --check` on the Containerfile: no warnings. In the container `uname -m` is `aarch64` and `/proc/1/exe` (`/opt/java/openjdk/bin/java`) has ELF machine `0xb7` (AArch64): nothing emulated |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-up james` after `servers-down james`, removing `build/servers/james*`, the James certificate and the built image (the sink already running) | Exit 0, wall 8.8 s, the build included: `james 3.9.1`, then `ok` for jmap, imap, managesieve and submission. `just servers-reset james` 12.2 to 13.7 s wall; a second `servers-up james` printed `james: already seeded` in 2.7 s. Resident memory after seeding (`docker stats`): 855 to 886 MiB, with no heap limit set |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | `docker compose -p zganda-servers restart james` on the seeded server, then `mise exec -- just servers-up james` | The memory store lost the users; the reading checks failed, the seed ran again and all four protocols were `ok`, exit 0, wall 6.2 s. Before the ManageSieve sign-in closed its connection on a refusal, the same run printed the four `ok` lines and then did not exit, held open by the refused connection James keeps open after `NO authentication failed` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted: `startTLS="true"` in `servers/james/managesieveserver.xml`, the container recreated; `openssl s_client -quiet -starttls sieve -connect 127.0.0.1:21046`, then `CAPABILITY` | The handshake completes and the command gets no answer; James logs `CommandInjectionDetectedException: Client input: capability` and closes the connection only when the client leaves. Reverted and `just servers-reset james`, four `ok`. On the plain listener James still lists `"STARTTLS"` among its capabilities and answers `STARTTLS` with `OK` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-up dovecot` after `servers-down dovecot` and removing `build/servers/dovecot*` and the Dovecot certificate (image already pulled; the sink already running) | Exit 0, wall 4.5 s: `dovecot 2.4.5`, then `ok` for imap, managesieve and submission. The image is arm64 (`docker image inspect`). The seed is IMAP alone: 40 messages for alice with their flags and dates, 26 in her inbox, and the script `zganda`. `just servers-reset dovecot` 4.9 s wall. `bun tools/servers.ts seed dovecot` on the seeded server: exit 1, `dovecot: alice already holds 40 messages; run \`just servers-reset dovecot\``. The submission check finds bob's inbox as it was and the copy to the outside address in the sink, since Dovecot relays every recipient to the sink and delivers to none |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `docker image inspect` of `ghcr.io/divbast/baikal:0.13.0` (index digest `sha256:b9907f3c…`, published the same day, linux/arm64 and linux/amd64) and the publisher's README | arm64 native, 193 MB, label version `0.13.0`. Exposes 8080 (DAV and the administration pages, plain HTTP, no TLS anywhere) and 8081 (the image's health endpoint, not to be published). Runs as 65532:65532 with a read-only root: `/tmp` must be a tmpfs and `/data` a volume, which holds the configuration and the SQLite database. It has a health check of its own (`frankenphp php-cli baikal-health`, every 30 s, 60 s start period; passes when `/healthz` on 8081 answers 200 and `/dav.php` answers exactly 401); `compose.yaml` repeats it with a 1 s start interval. No shell in the image. `BAIKAL_ADMIN_PASSWORD` creates the administrator at the first start |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The administration pages of Baikal 0.13.0 by curl: `GET /admin/`, `POST /admin/` (`auth=1`, `login=admin`, the password), `GET /admin/?/users/new/1/`, `POST` of the form with its `CSRF_TOKEN`; then `PROPFIND /dav.php/` as the new user | The sign-in answers 302; the form posts answer 200 and the users page then lists the user; the new user's `PROPFIND` answers 207. The same calls are `createAccounts` in `tools/servers/baikal.ts` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-up radicale` and `… baikal`, each after `servers-down` and removing its volume (images present; certificates and the other servers untouched) | Radicale: exit 0, wall 3.8 s, `radicale 3.9.3`, caldav and carddav `ok`; Baikal: exit 0, wall 3.5 s, `baikal 0.13.0`, caldav and carddav `ok`. A second `servers-up` on each printed `already seeded` and the two `ok` lines in 1.6 s. Pulls with the image removed: Radicale 6 s (174 MB), Baikal 10 s (193 MB) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-down`, the three project volumes removed one by one by name after listing them by label `com.docker.compose.project=zganda-servers` (`zganda-servers_baikal-data`, `zganda-servers_radicale-data`, `zganda-servers_stalwart-data`), `build/servers/` removed, then `mise exec -- just servers-up`; the same again with the images present | Both runs exit 0 and print 22 `ok` lines: stalwart six, cyrus five, james four, dovecot three, radicale two, baikal two. Wall 47 s for the first run (the Radicale and Baikal images were already in the engine as digest references) and 43 s for the second. Nothing of another project was touched: `james`, `stalwart` and `cyrus` kept running |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-reset <name>` for each server in turn, from the six running | stalwart 12 s, cyrus 21 s, james 12 s, dovecot 5 s, radicale 5 s, baikal 4 s wall; each exit 0 with every listed protocol `ok` (6, 5, 4, 3, 2 and 2) |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `docker image ls --digests` and `docker system df -v`, this project's entries only | Images: Mailpit 61.6 MB, Stalwart 514 MB, Stalwart CLI 20.6 MB, Cyrus 577 MB, James as built here 750 MB, Dovecot 289 MB, Radicale 174 MB, Baikal 193 MB. Volumes: `zganda-servers_stalwart-data` 1.69 MB, `zganda-servers_radicale-data` 17.9 kB, `zganda-servers_baikal-data` 119 kB |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Checkpoint of the test servers: the Baikal pin, `ghcr.io/divbast/baikal:0.13.0`, is kept | The developer publishes that image, and the three-day minimum publish age does not apply to images the developer publishes. `renovate.json` is unchanged |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just servers-down <name>` then `mise exec -- just servers-up <name>` for stalwart, james, radicale and baikal | `down` keeps the volume and `build/servers/<name>.json`, so the passwords are reused. Stalwart, Radicale and Baikal print `<name>: already seeded` and every protocol they answer `ok` (jmap, imap, managesieve, caldav, carddav; caldav, carddav; caldav, carddav). James forgets everything on restart, fails its checks, is seeded again from empty and prints jmap, imap, managesieve and submission `ok`. The submission check sends mail, so `up` leaves it out of the already-seeded report and `check <name>` runs it |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `bun tools/servers.ts check dovecot`, then `check stalwart` and `check james`; planted: the expected recipient of bob's copy changed to `nobody@example.test` | Dovecot (`relays_only`): `submission: ok`, with bob's inbox unchanged and a sink copy for `bob@example.test` and for `someone@example.org`; Stalwart and James: `submission: ok` as before. The plant: `submission: bob's inbox holds 18 of 18; the sink lacks the copy to nobody@example.test and someone@example.org`, shown failing and reverted. `relays_only = "yes"` in `servers/servers.toml`: `servers/servers.toml: dovecot: `relays_only` must be true or false` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `bun test ./tools` and `just scripts mirror` | 17 tests in `tools/servers/framing.test.ts` pass in 3 ms; `just scripts` passes with Oxlint and the tests, and `mirror` passes. A bare `bun test tools` takes 5 s before the first test, since Bun walks the whole repository for a bare word; `./tools` takes 0.05 s |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Measured budgets of the six test servers: `servers-up` from nothing 47 s, with the images present 43 s; `servers-reset` stalwart 12 s, cyrus 21 s, james 12 s, dovecot 5 s, radicale 5 s, baikal 4 s; `docker image ls` and `docker system df -v`; James's resident memory | Images about 2.6 GB in all; volumes under 2 MB each; James about 870 MiB resident with no heap cap |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Open cells of the register: Cyrus submission; James ManageSieve after STARTTLS; Baikal accounts | Cyrus submission answers `535` for both logins, a limitation, so submission stays unlisted for Cyrus. James ManageSieve stops answering after STARTTLS, a limitation. Baikal's accounts are made through its administration pages |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `config:best-practices` in `renovate.json`, checked with the pinned Renovate image | It adds digest pinning, weekly lock-file maintenance and configuration migration, and no rule of `renovate.json` fights it |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Radicale's record made stale (`address` 10.0.0.99, image digest `sha256:0000`), then `just servers-down radicale` and `just servers-up radicale` | The container was recreated (id `d317c620…` to `363c2837…`). `up` printed `already seeded`, and the record again held `192.168.155.7` and digest `sha256:93f3677e…`, with the passwords and the seeded counts unchanged |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The submission message names only `someone@example.org` in `To:`; bob is an envelope recipient alone, which Mailpit v1.34.1 lists as Bcc (`/api/v1/search?query=bcc:bob@example.test` finds the message, with `To` `someone@example.org` and `Bcc` `bob@example.test`). Planted: `--mail-rcpt` for bob left out of the check, `bun tools/servers.ts check dovecot` | Plant: `submission: bob's inbox holds 18 of 18; the sink lacks the copy to bob@example.test (bcc) and someone@example.org (to)`, reverted. Unplanted: `check dovecot`, `check stalwart` and `check james` all `submission: ok` |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just exchanges-record` with Stalwart up, then `mise exec -- just test`, then `bun tools/exchanges.ts compare` straight after and again after each of three `bun tools/servers.ts reset stalwart` | Two files, `servers/exchanges/jmap/session.stalwart.warc` (7324 bytes) and `mailbox-get.stalwart.warc`; `zganda-credential-removed` stands in each `Authorization` header and `grep` finds no password. Two `exchanges-jmap::` trials pass. `compare` exits 0 each time. A first `Mailbox/get` with `ids` null failed after a reset: Stalwart lists the mailboxes in an order that changes from one start to the next, so the exchange asks `Mailbox/query` sorted by name for the ids. A second `exchanges-record` after a reset left both files unchanged |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted, each reverted: (a) `"totalEmails":26` changed to `27` in the response block of `mailbox-get.stalwart.warc`, `bun tools/exchanges.ts compare`; (b) its warcinfo `release` set to `0.0.0`, `compare`; (c) alice's real Basic credential written over the placeholder in `session.stalwart.warc`, with the record's length fixed, `mise exec -- just test`; (d) `session.stalwart.warc` copied to `session.stalwart-0.0.0.warc` with one byte changed, `mise exec -- just exchanges-record`, then `cmp` against a saved copy | (a) exit 1: `servers/exchanges/jmap/mailbox-get.stalwart.warc: record 3 differs at byte 555 of its masked block`. (b) exit 1: `servers/exchanges/jmap/mailbox-get.stalwart.warc: recorded at release 0.0.0, but the server reports 1.2.3`. (c) FAIL: `exchanges-jmap::session.stalwart.warc`, `record 2: an HTTP Authorization credential is not the placeholder`. (d) `cmp` equal: the frozen copy was neither read nor written; deleted after |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `servers/exchanges/` moved out of the tree, `mise exec -- cargo test -p zganda-testkit --test corpus` | FAIL: `exchanges::files`, `…/servers/exchanges cannot be read: No such file or directory`; the corpus is required, so one deleted by mistake fails. Moved back |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | A recording survives a fresh clone: `git ls-files --eol servers/exchanges/jmap/session.stalwart.warc`, then `git clone --quiet . target/clone-check` and `cmp` of both recordings with the working tree's | `i/crlf w/crlf attr/-text` in the tree and in the clone; `cmp` equal for both files. The clone was removed |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just exchanges-record` four times, each from a reset of all six servers, the last two with the final definitions; the two scratch sets compared with each exchange's `volatile` patterns; then `bun tools/exchanges.ts compare` with no reset; then `mise exec -- just test` | 84 recordings of 71 definitions: 44 of the listed exchanges, 39 for the register and one helper that stores Radicale's event for the next two. The last two runs agree once masked, and the second left every tracked file as it was. What changed between runs from a reset, and is masked: `Date`, `Expires` and `Last-Modified`; Stalwart's DAV ETags and so its response's `content-length`; Cyrus's card ETags, mailbox ids, blob and message ids, blob `expires` and Cyrus IMAP's `SESSIONID`; James's states and submission ids (UUIDs), draft sizes, `FUTURERELEASE` time, `UIDVALIDITY` and `APPENDUID`, and the order of its ManageSieve capability lines; Baikal's `PHPSESSID`; Dovecot's `UIDVALIDITY` and the relay's queue id. `compare` without a reset finds ten files that differ, all in state strings or ids that the register's exchanges move (a submission, an import, a mailbox made and removed): a comparison follows a reset. `just test`: 208 tests, 84 `exchanges-*` trials and `the_repository_register_corpus_and_server_table_agree` PASS |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | SPEC §16 items tried again on each server for the register | Not shown again, so not entered: Cyrus's deleted mailbox name (CREATE, DELETE, CREATE of `zganda-scratch` gave OK each time; with a message in the mailbox the CREATE again also gave OK, but a DELETE of the re-made mailbox in the same second gave `NO Mailbox already exists`, which is a candidate for later); Radicale's "a new account has no collection" (every account here is seeded, and Radicale's `MKCOL` of an existing principal answering 405 is what RFC 4918 9.3.1 asks); Stalwart's `Mailbox/get` order with `ids` null (it changes only from one start to the next, so no single recording shows it). James's HIGHESTMODSEQ shows with two APPENDs before SELECT, not with one APPEND after it. Shown and entered: the 39 entries of `servers/deviations.toml`, each with its recording |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted, each reverted: (a) `jmap/missing.stalwart.warc` added to the exchanges of `jmap-stalwart-anonymous-session`; (b) the warcinfo `entries` of `jmap/session.stalwart.warc` set to `no-such-entry`, its length fixed; (c) `colour = "red"` added to that entry; `mise exec -- just test` after each | All three FAIL on `the_repository_register_corpus_and_server_table_agree`: (a) `entry jmap-stalwart-anonymous-session: the exchange jmap/missing.stalwart.warc does not exist`; (b) `jmap/session.stalwart.warc: it names the entry no-such-entry, which does not exist`; (c) ``unknown field `colour`, expected one of `id`, …``. `cmp` with the saved copies after each revert: equal |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Every recording read for an address outside the reserved domains or anything private: `grep` of every address and IPv4 address, of each server's alice password, Basic credential and SASL PLAIN string, of the host name and the user name, and a reading of each server's greeting and answers | Addresses: only `example.test` and `someone@example.org`. No credential: every sign-in holds `zganda-credential-removed` (55 Basic, 9 LOGIN, 5 SMTP and 4 ManageSieve PLAIN). Machine facts that are not private but differ from machine to machine: Cyrus's session names the engine's kernel (`7.2.12-orbstack-…`) and James's EHLO answer names the client's address on the container network (`192.168.155.1`) |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The register's evidence read again: each submission exchange's answers, then `mise exec -- just exchanges-record` twice from a reset, the two sets compared, then `mise exec -- just servers-reset` and `bun tools/exchanges.ts compare` | Stalwart's `jmap-stalwart-implicit-email-set` had shown nothing: both `EmailSubmission/set` calls got `notCreated`, `Identity not found.`, for the identity `b` that an `Identity/get` lists. Stalwart makes an account's default identity only when the identities are first read, and nothing had read them since the reset. Every submission request now starts with `Identity/get`; on all three JMAP servers both submissions are created and only the second is followed by an `Email/set` answer. Masked as well, since they differ by machine: Cyrus's `backendInfo` `environment` (the engine's kernel) and with it the session's `Content-Length`, and the client address in James's EHLO answer. The Radicale helper became `caldav-radicale-adds-timezone-put` and is evidence for that entry; `submission-dovecot-relays-only` now sends to alice herself and its new exchange `imap/submission-dovecot-relays-only-inbox` shows her INBOX still at the seeded 26 messages. 85 recordings of 72 definitions; the second run changed no file, the two sets agree once masked, and `compare` after the reset reports nothing |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | A TLS handshake on Baikal's one port, 21100: `openssl s_client -connect 127.0.0.1:21100` | The server answers the ClientHello in plain HTTP; the client stops with `wrong version number` after reading 5 bytes. The recorder reads an answer before it starts TLS and records no failed handshake, so the evidence of `caldav-baikal-no-tls` stays the plain HTTP answer |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Toxiproxy 2.13.0 in front of Stalwart 1.2.3: `bun tools/servers.ts reset stalwart`, then `bun tools/servers.ts faults` (three runs, each from a reset) | Exit 0, every break as expected, 71 s. JMAP `Mailbox/set` over `http-plain` (request 373 bytes, response 648): disabled, refused, no mailbox; `reset_peer` upstream, reset, no mailbox; `limit_data` upstream 186, closed with 0 bytes, no mailbox; `limit_data` downstream 0, closed with 0 bytes, **mailbox made**; downstream 324, closed with 324 bytes, mailbox made; downstream 648 then `slow_close` 2000 ms, whole response and the close 2004 ms later, mailbox made. IMAP on `imap-starttls` (greeting 137, `a1 CAPABILITY` answer 124, STARTTLS answer 33): refused; closed at the greeting with 0 and with 68 bytes; closed at `a1 CAPABILITY` after an upstream cut at 7; downstream cut at 294 closes the TLS handshake. Submission on `submission-starttls`: the same five plain rows (greeting 58, EHLO answer 214, STARTTLS answer 31; greeting cut at 29, EHLO cut upstream at 13, the STARTTLS answer ends at 303), none delivered. Across the TLS stream, by downstream byte count: up to 2868 the client is cut at the answer to DATA or earlier and nothing is delivered; from 2872 to 2943 (2873 to 2944 in another run; the scan steps by 4 bytes, so the low edge is known to 4) the client is cut while waiting for the answer to the message and the message is in bob's inbox and in the sink; from 2944 the client has the 250 and the message is delivered |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Finding, not a plant: a cut towards the server at exactly the request's length, in place of the "whole request delivered, no byte of the response" row, run once by `faults` after a reset (373 bytes), once on a server not reset (386 bytes), and by a script of ten `Mailbox/set` requests three times (twice straight after `bun tools/servers.ts reset stalwart`) | That cut still delivers every byte of the request and closes the connection straight after it. Stalwart acted 7, 7 and 8 times of 10 in the script, did not act in the first `faults` run and acted in the second. With the cut towards the client at 0, which the row uses, it acted 10 of 10. Which one happens is a race inside the server, so a cut towards the server cannot stand for "delivered, response lost" and cannot serve as a plant either. Each change reverted; `cmp` with the saved copy equal |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The proxy's health check: `docker run --entrypoint /toxiproxy-cli ghcr.io/shopify/toxiproxy:2.13.0 --help`, and the image's files listed with `docker export` | Deviation: the check is `/toxiproxy-cli list` (`GET /proxies`, exit 1 when the API does not answer), not `GET /version`. The image holds only `/toxiproxy` and `/toxiproxy-cli`, with no shell, curl or wget, and the command-line client has no command that calls `/version`. `faults` calls `GET /version` itself before the first break |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Where the offsets of the breaks come from | Deviation: from a run of the same exchange whole through the proxy, shown as each exchange's `unbroken` row, and from the bytes the script sends; not from the tracked recordings. No recording holds Stalwart's `Mailbox/set` or the plain text of its `imap-starttls` listener, and the EHLO answer in `submission/auth.stalwart.warc` names the client's address, which is the proxy's through the proxy, so its lengths would be wrong there |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `faults` twice in a row with no reset between, the proxy stopped before the first (`docker compose … stop proxy`) | Both exit 0, 87 lines, every row as expected. The first run started the proxy itself. Each run names its mailboxes `zganda-break-<token>-<n>` with a token of 12 hexadecimal digits new to the run, so a mailbox left by an earlier run cannot answer for a later one; the request is then 386 bytes. The submission window, a finding and not a check, was 2876 to 2943 in the second run |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: the "whole request delivered, no byte of the response" row of `tools/servers/breaks.ts` made an `upstream` `limit_data` at the request's length minus one byte (385), so the request is never complete; `bun tools/servers.ts faults` three times, each on a server not reset | Exit 1 each time, the one `UNEXPECTED` line each time `jmap: the whole request delivered, no byte of the response [limit_data upstream bytes=385]: closed at the response, with 0 bytes of its answer; mailbox zganda-break-<token>-4 exists: no`. Reverted; `cmp` with the saved copy equal |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just live` with every small server up, then again straight after | Both exit 0 in 154 s and 156 s, resets included; the two outputs are identical (resets, exchanges, checks, submission and breaks ok, `million: skipped, not loaded`), so the second run saw the seeded counts although the first run's submission check had put mail in bob's inbox and the sink. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `docker compose -p zganda-servers stop radicale`, then `just live` | Exit 1 at once, before any reset: `the live tier needs every server up and seeded: radicale (not running)`. `just servers-up radicale` restored it. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: the `just live` step of `.github/workflows/live.yml` replaced by `echo skipped`, then `just mirror` | Exit 1: `.github/workflows/live.yml: no step runs `just live``. The step was restored and `just mirror` passes. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `/usr/bin/time -l mise exec -- just servers-million` from nothing, on mains power, the host shared with another project's builds (load average 4 at the start, 20 to 28 while loading, mean 22 over the run) | Exit 0, 653.9 s wall (115.5 s user, 218.3 s system for the script and its children); 100 batches of 10,000, 500 messages to each `Email/import` call (the session's `maxObjectsInSet`); `loaded` 1,000,000, 499,874 of them in the inbox; release 1.2.3. The container's memory, sampled every 5 s (120 samples in `target/million-stats.csv`), peaked at 6.38 GiB at 02:00 and stayed at 6.35 GiB after the load ended. The store (`du` in the container, every 30 s) grew steadily to 4.05 GiB (4,242,280 KiB) and was the same in the last three samples, so the settled size is 4.05 GiB and no higher peak showed at that interval; `docker system df -v` gave 4.335 GB for the volume. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- bun tools/servers.ts live --part million` after the load | `million: ok`, exit 0. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `loaded` set to 999,999 in `build/servers/stalwart-million.json` and one message destroyed with `Email/set`; `bun tools/servers.ts live --part million` | Exit 1: `million: holds 999999 messages, expected 1000000`. Then `just servers-million` took 2 s, imported messages 999,999 to 1,000,000 from `loaded`, and `live --part million` gave `million: ok`. The record was left with `loaded` 1,000,000. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `docker compose -p zganda-servers stop stalwart-million`, then `live --part million`, then `just servers-million` | Exit 1 with `million: GET http://127.0.0.1:21160/.well-known/jmap: ECONNREFUSED`, a finding in place of an abort. `just servers-million` started the container again, found the count equal to `loaded` and loaded nothing. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just live` with the million loaded and the small servers up | Exit 0 in 160.9 s; the resets, exchanges, checks, submission and breaks parts ok, then `million: ok`. The million server was neither reset nor stopped by the run. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `docker compose … down --volumes --dry-run` with the services a command without a name reaches (`sink stalwart cyrus james dovecot radicale baikal proxy`), before the million volume existed | Lists the volumes `stalwart-data`, `baikal-data` and `radicale-data` only; `stalwart-million-data` is not named. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max, 128 GiB, 18 cores; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `just servers-logs` (every small server) and `docker compose … logs stalwart-million` searched for each password of `build/servers/*/passwords.json`, plain and as base64, without printing any | 7,850 lines of the small servers and 163,327 lines of the million server: no match for any of the 21 passwords (the million server's three included) in the first, or the million server's three in the second. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just fmt-check reuse suppressions` with the living documents rewritten for the test servers (`AGENTS.md`, the skill `opening-and-closing-stages`, `docs/TESTING.md`, `DEPENDENCIES.md`, `STANDARDS.md`, `PLATFORMS.md`, `ANALYZER-CONFIG.md`); the two definition counts of the rows for the first corpus read again against `servers/exchanges.toml` at their commits | All three pass, exit 0, REUSE compliant. Two plain errors in earlier rows corrected: the first corpus holds 84 recordings of 71 definitions, not 70, and the second pass over it 85 of 72, not 71. The other rows are as written |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `DOCKER_HOST` at a Unix socket in the scratch directory whose listener accepts and never replies; `bun tools/servers.ts status`, timed | One line, `no container engine with Compose answers: install or start one, such as OrbStack on macOS`, after 15.1 s (the bound given to `docker info`); before the bound, a hung engine held every recipe for ten minutes. OrbStack was not stopped. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `DOCKER_HOST` at a socket path that does not exist; `bun tools/servers.ts status`, timed | The same one line, after 0.15 s. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `PATH=/usr/bin:$PATH`, so that macOS's LibreSSL is first, then `ensureAuthority(false)` of `tools/servers/secrets.ts` | Refused at once with `openssl: LibreSSL is first on the path; put Homebrew's OpenSSL (`brew install openssl`) before it`, in place of LibreSSL's usage dump. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `docker compose -p zganda-servers --profile million stop stalwart-million`, then `bun tools/servers.ts live --part million`, then `just servers-million` | Exit 1 with `million: stalwart-million: not running; run `just servers-million``, in place of a bare connection error. `just servers-million` started the container again, loaded nothing, and `live --part million` gave `million: ok`. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `crates/testkit/src/register.rs` put back as it was before the two checks; `cargo test -p zganda-testkit --test integration` | `register::an_authorization_value_with_no_scheme_and_no_space_is_refused` and `register::an_entry_with_no_recording_is_refused` FAILED (`left == right` on `[]`); the other 70 passed. With the checks in place all 72 pass. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | The three `*-implicit-email-set` entries removed from `servers/deviations.toml`: RFC 8621 section 7.5 makes the implicit `Email/set` only to carry out `onSuccessUpdateEmail` and `onSuccessDestroyEmail`, so a call with neither has nothing to do. `cargo test -p zganda-testkit --test corpus --test integration` | The three recordings stay as ordinary exchanges with an empty `entries:` line; the both-sides check passes (corpus 90 passed, integration 72 passed). |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `cargo update -p zganda-testkit` in `fuzz/`, then `cargo deny --locked --config deny.toml check` there | The lock gains `toml` 1.2.3 and `serde_spanned` 1.1.3 (23 lines) and no other change; the check gives `advisories ok, bans ok, licenses ok, sources ok`. |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Where anonymous volumes came from: the images' declared volumes (`docker image inspect --format '{{json .Config.Volumes}}'`) against the mounts of each container, then the set of dangling volumes before and after `just servers-down`, `servers-up` and `servers-reset` of a server | Stalwart declares `/etc/stalwart` and `/var/lib/stalwart`, Dovecot `/srv/vmail`, Radicale `/var/lib/radicale`; only Stalwart's second and Radicale's were mounted. `compose down` without `--volumes`, which `servers-down` runs, left the anonymous volumes of Stalwart's configuration directory (holding only the mounted `config.json`) and of Dovecot's mail behind, two at every `servers-down`; `servers-reset`, which runs `down --volumes`, removed the ones of its containers. Fixed in `94caaf2`: a tmpfs at `/etc/stalwart` and a named volume `dovecot-data` at `/srv/vmail` |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The volumes' fix, shown on the last code commit `430b010`: the sets of volume names and of dangling volumes before the closing run and after it; the run holds the clean machine, a `servers-reset` of each server, the million's plant, the live tier twice, both slow groups, the gate, the snapshots and the mutation run | 65 volumes and 7 dangling before, 65 and 7 after, no new name. The 7 dangling ones are 6 from before the fix (made 08:03 to 08:10 by `servers-down` cycles on the old configuration) and one empty volume made at 10:25, before this run, by work that is not in this project's recipes; none was removed. The million's own container still holds its anonymous `/etc/stalwart` volume, as it was not recreated |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Closing on `430b010`, clean machine: `just servers-down`; this project's containers removed one by one by name but the million's; its named volumes (Stalwart's, Dovecot's, Radicale's, Baikal's) by name; its images, James's and Postfix's built ones included, removed by ID with plain `docker rmi`; `build/servers/` emptied but for `stalwart-million.json` and `stalwart-million/`; then `mise exec -- just servers-up` | Exit 0 in 92 s from nothing, the dangling set unchanged by the removals: `stalwart 1.2.3` (jmap, imap, managesieve, caldav, carddav, submission `ok`), `cyrus 3.13.8-650-g373ea661b` (jmap, imap, managesieve, caldav, carddav `ok`), `james 3.9.1` (jmap, imap, managesieve, submission `ok`), `dovecot 2.4.5` (imap, managesieve, submission `ok`), `postfix 3.11.8` (submission `ok`), `radicale 3.9.3` and `baikal 0.13.0` (caldav, carddav `ok`); the sink and the proxy healthy. The million server, its volume and its record were kept; Stalwart's image stays because that container runs it |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted, each reverted, on `430b010`: (1) alice's password on Stalwart changed with the CLI image, `bun tools/servers.ts live --part checks`; (2) `build/servers/stalwart.json` removed on a healthy container, `bun tools/servers.ts check stalwart`; (3) `compose stop radicale`, `just live`; (4) `"totalEmails":26` made `27` in `mailbox-get.stalwart.warc`, `just live`; (5) its warcinfo `release` set to `0.0.0`, narrowed to `bun tools/exchanges.ts compare --server stalwart` after a reset, not `just live`; (6) `session.stalwart.warc` copied to `session.stalwart-0.0.0.warc` with one byte changed, `just exchanges-record`, then `cmp`; (7) `bun tools/servers.ts seed stalwart` on the seeded server; (8) `compose stop postfix`, `bun tools/servers.ts check dovecot` | (1) exit 1: stalwart jmap, caldav and carddav `401`, imap `Login denied`, managesieve `NO "Authentication failed"`; `just live` resets every small server first, so the plant is made on the `checks` part, which has no reset. (2) exit 1: `stalwart (not seeded)` and six `not seeded: build/servers/stalwart.json is missing` on a `(healthy)` container. (3) exit 1 at once: `the live tier needs every server up and seeded: radicale (not running)`. (4) exit 1: `servers/exchanges/jmap/mailbox-get.stalwart.warc: record 3 differs at byte 555 of its masked block`. (5) exit 1: `recorded at release 0.0.0, but the server reports 1.2.3`. (6) `cmp` equal: the frozen copy was neither read nor written. (7) exit 1: ``alice already holds 40 messages; run `just servers-reset stalwart` ``, then `already seeded`. (8) exit 1: imap and managesieve `ok`, `submission: postfix is not running: run `just servers-up dovecot``; `up dovecot` started Postfix again, healthy |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted, each reverted, on `430b010`: (a) alice's Basic credential in `session.stalwart.warc` made another value, its length fixed; (b) `jmap/missing.stalwart.warc` added to the exchanges of `jmap-stalwart-anonymous-session`; (c) the warcinfo `entries` of `session.stalwart.warc` set to `no-such-entry`, its length fixed; (d) `colour = "red"` added to that entry; `mise exec -- just test` after each | (a) exit 100: `exchanges-jmap::session.stalwart.warc`, `record 2: an HTTP Authorization credential is not the placeholder`. (b) FAIL on `the_repository_register_corpus_and_server_table_agree`: `the exchange jmap/missing.stalwart.warc does not exist`. (c) the same test: `it names the entry no-such-entry, which does not exist`. (d) the same test: ``unknown field `colour` ``. `git status` clean after each revert |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | Planted in `crates/testkit/src/warc.rs` on `430b010`, each reverted: a declared length clamped to the bytes that remain; the check of the two CRLFs after a block made to pass; bare LF accepted as a line end; `cargo nextest run --locked -p zganda-testkit` | Each FAILS with no abort: the clamp fails `a_declared_length_past_the_end_is_an_error` and `a_length_of_two_to_the_sixty_second_is_an_error_without_allocating`; the record end fails `a_declared_length_too_short_is_an_error` and `a_file_ending_straight_after_a_block_is_an_error`; LF ends fail `a_file_with_bare_line_feeds_is_an_error` |
| 2026-12-10 | `zganda-linux` (OrbStack, arm64) | On `430b010`: planted `assert!(!bytes.starts_with(b"WARC/1.1\r\nZ"), "planted")` at the top of `fuzz_one` in `crates/testkit/src/warc.rs`; `mise exec -- just fuzz warc_records 60`; then the crash copied to `fuzz/regressions/warc_records/` and `mise exec -- just test` | The fuzzer found it in 4 s (exit 1, `planted`, `SUMMARY: libFuzzer: deadly signal`, `crash-3cb1fe80…`); with the copy in place the fast group failed on `zganda-testkit::corpus regressions::crash-3cb1fe80…`. The plant, the copy and `fuzz/artifacts/` were removed, and the clone was clean |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | On `430b010`: a recording survives a fresh clone: `git ls-files --eol servers/exchanges/jmap/session.stalwart.warc`, then `git clone --quiet . target/clone-check` and `cmp` of two recordings with the working tree's | `i/crlf w/crlf attr/-text` in the tree and in the clone; `cmp` equal; the clone was removed |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted on `430b010`, each reverted: `compose stop sink`, `bun tools/servers.ts check stalwart`; `bun tools/servers.ts faults` after `servers-reset stalwart`; the `just live` step of `.github/workflows/live.yml` made `run: echo skipped`, `just mirror` | Sink stopped: five reading checks `ok`, submission `docker compose port sink 8025 failed: service "sink" is not running`, exit 1. `faults`: exit 0 in 73 s, 87 lines all `ok`; across TLS the client reported a failure and the message was delivered for cuts from 2871 to 2942 bytes towards the client. `mirror`: exit 1, `.github/workflows/live.yml: no step runs `just live``; restored and `just mirror` passes |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted on `430b010`: `loaded` set to 999,999 in `build/servers/stalwart-million.json` and one message destroyed with `Email/set`; `bun tools/servers.ts live --part million`; then `just servers-million` | Exit 1: `million: holds 999999 messages, expected 1000000`. `just servers-million` imported the one message and `live --part million` gave `million: ok` |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just live` twice in a row on `430b010`, the million loaded | Both exit 0, in 191 s and 183 s, resets included; resets (Postfix with Dovecot), exchanges, checks, submission (Stalwart, James, Dovecot, Postfix), breaks and million `ok`; the two outputs are identical but for the break tokens, so the second run saw the seeded counts |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just test-slow` on `430b010`, on the host and on `zganda-linux`, which ends with every fuzz target for 60 s | Host: exit 0, 21 tests passed (one slow, the million messages), nextest 367.5 s, 373 s in all. Linux: exit 0 in 488 s; 21 passed in 356.4 s, then `warc_records` 91,354,366 runs and `placeholder_count` 5,481,355 runs in 61 s each, no crash |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `fish -c 'just ci'` on the host and, on `zganda-linux`, every recipe of `ci` but `workflows` (`reuse secrets suppressions versions mirror no-cpp deny scripts oracle fmt-check doc build build-release lint test`) then `test -z "$(git status --porcelain)"`, on `430b010` | Host: exit 0 in 25 s, `workflows` included, 223 tests. Linux: exit 0 in 8 s, 223 tests passed, `no leaks found`, tree clean |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just snapshots` on `430b010` | Exit 0, 367 s: 238 tests passed, `no unreferenced snapshots found`; no snapshot changed |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just mutation main` on `430b010` | `275 mutants tested in 3m: 2 missed, 159 caught, 114 unviable`. Left: `warc.rs` `fuzz_one -> ()`, whose body only asserts a law that every replayed input satisfies, and the guard `length <= remaining -> true` in `content_length`, which `block` repeats with the same error kind, so no input tells them apart. An earlier run on `85aa271` missed 24; the tests of `2b333fb` killed 22 |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- cargo nextest run --locked --workspace` on `430b010`, after `just _kde-current` passed and one warm-up run, three runs timed with `/usr/bin/time -p`, straight after the mutation run, the load average 7.4 before them | 223 tests passed in each; wall time 0.86 s, 0.83 s, 0.86 s, median 0.86 s; nextest's own summary 0.51 s to 0.55 s. The baselines of the stage were 24 tests in 0.53 s, 79 tests in 0.82 s and, at a load average of 101, 79 tests in 5.31 s. Within the limits of 5 s a test and 2 minutes a run |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Budgets of `just servers-up` and `servers-reset`, timed by the shell on `85aa271` (the later changes add Postfix, 4 to 6 s a reset of Dovecot), and `just live` on `430b010` | `servers-down` 11.2 s; `servers-up` on kept volumes 40.3 s (James keeps nothing and was seeded again); from nothing 84 to 92 s; `servers-reset` Stalwart 12.8 s, Cyrus 20.9 s, James 12.3 s, Dovecot 5.1 s, Radicale 4.2 s, Baikal 3.9 s, all 55.0 s with a new authority; `just live` 183 and 191 s on `430b010`, resets included |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The disk the servers take: `docker images` and `docker system df -v` after the closing run on `430b010` | Images: James (built) 750 MB, Stalwart 514 MB, Cyrus 577 MB, Dovecot 289 MB, Baikal 193 MB, Radicale 174 MB, Mailpit 61.6 MB, Postfix (built) 36.5 MB, Toxiproxy 30.3 MB, the Stalwart command-line image 20.6 MB (there before the stage). Volumes: `stalwart-data` 1.95 MB, `dovecot-data` 2.78 MB, `baikal-data` 119 kB, `radicale-data` 18 kB, `stalwart-million-data` 4.278 GB. The million's load time (653.9 s), settled size (4.05 GiB) and memory (6.38 GiB at the peak) were measured in an earlier row and not measured again |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | The engine's containers, volumes and images outside this project, against `target/servers-before/`, after the closing run on `430b010` | Containers: the nine of the snapshot, the same names and images, `james`, `stalwart` and `cyrus` the same IDs and still up. Images: all 22 present. Volumes: all 52 present; the others are this project's own |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Postfix in front of Dovecot, on `b80dbca`: `bun tools/servers.ts reset dovecot`, which reaches Postfix too, then `bun tools/servers.ts up`; Postfix's log read | Reset 11.9 s wall: `dovecot 2.4.5` with `ok` for imap, managesieve and submission, `postfix 3.11.8` with `submission: ok`. The image is arm64, 36.5 MB, and its Alpine base declares no volume (`docker image inspect`). For each check Postfix logged the outside copy `relay=sink[…]:1025 … status=sent` and bob's `relay=dovecot[…]:31025 … 250 2.0.0 <bob@example.test> … Saved`: through Dovecot's submission the message came in on the relay listener (`postfix/relay/smtpd`, client the Dovecot container), through Postfix's own on `postfix/smtps/smtpd` with `sasl_method=PLAIN`. `up` of every server: each `ok`, 19.8 s |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Planted: `docker compose -p zganda-servers stop postfix`, then `bun tools/servers.ts check dovecot` and `check postfix`; then `bun tools/servers.ts up dovecot`. Planted as well: `accounts_of = "nobody"` in `servers/servers.toml`, then `bun tools/servers.ts status` | Before the companion check, Dovecot's submission showed only `curl: (55) MAIL failed: 421`. With it, both exit 1 with `submission: postfix is not running: run \`just servers-up dovecot\``; `up dovecot` starts Postfix again and `postfix: submission: ok`. The table plant: `servers/servers.toml: postfix: \`accounts_of\` must name a server listed before it that holds its own accounts, not "nobody"`; reverted |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just exchanges-record dovecot`, `exchanges-record postfix`, `exchanges-record dovecot` again; every new or changed file read | New: `submission/auth.postfix.warc` and `submission/ehlo.postfix.warc`: `zganda-credential-removed` in place of the `AUTH PLAIN` argument, the only names `postfix.example.test` and `client.example.test`; Postfix offers `SIZE 10240000`, `VRFY`, `ETRN`, `AUTH PLAIN LOGIN` after STARTTLS and `REQUIRETLS`. Dovecot's submission recordings did not change, `SIZE` with no number among them, so its deviation stays. The first Dovecot run rewrote `imap/status-inbox.dovecot.warc` for Dovecot's timing text alone (`(0.001 + 0.000 secs)` against `(0.003 + 0.000 + 0.002 secs)`), now masked; the second run changed no file. `submission-dovecot-relays-only`, its entry and its two recordings are removed; 85 recordings of 70 definitions |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | `mise exec -- just live` on `b80dbca`, then `bun test ./tools` | Every part `ok`: resets (Postfix with Dovecot and on its own), exchanges, checks, submission (Stalwart, James, Dovecot and Postfix), breaks, million. `bun test ./tools`: 70 pass |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` on the documents commit after `b80dbca`, `workflows` included | Exit 0, 22.6 s wall: 223 tests passed, among them the two Postfix recordings' corpus trials and `the_repository_register_corpus_and_server_table_agree` |
| 2026-12-10 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack, engine 29.8.2, Docker Compose 5.5.0 | Postfix kept seeded: `bun tools/servers.ts up dovecot` twice in a row, bob's inbox counted over IMAP before and after each; then `live --part checks` and `live --part submission`; the listener on 25 tried from the host at the Postfix container's address | Before, `stillSeeded` was always false for Postfix, listed for submission alone, so each `up` seeded it again and sent one more message to bob. Now both runs print `dovecot: already seeded` and `postfix: already seeded`, and bob's inbox stays at 23, 23, 23. Both live parts `ok`. Port 25 answered the host with an SMTP reply, so it is reachable though it has no host port |
| 2026-12-10 | GitHub's `ubuntu-26.04-arm` runner (4 CPUs, image 20261129.201.1) | `measure.yml` dispatched on the branch that moved it to `just coverage all`, run 48462989673; the KDE prefix, mise's tools and the .NET SDK all came from the caches | Green in 40 min 44 s of job time: set-up 2 min 14 s, coverage of both groups 21 min 49 s, mutation 16 min 27 s. The recipe printed `the KDE prefix is current: the crates that link Qt are measured`. TOTAL 92.84 % of lines (2,248 lines, 161 missed), 91.02 % of regions, 90.54 % of functions. Codecov and Coveralls each accepted the upload. The 180 min limit is kept: this run used under a quarter of it, with every cache hit |
| 2026-12-10 | GitHub's `ubuntu-26.04-arm` runner (4 CPUs, image 20261129.201.1) | `live.yml` dispatched twice on `b97cf90`, runs 48474139678 and 48474966078, after test servers were reached with a new connection per request and Radicale's two listings and Cyrus's `250-AUTH` line were compared with their items sorted; before that, `mise exec -- just live` on the Mac on the same commit | The first green live tier on Linux: both runs `success`, 5 min 24 s and 5 min 37 s of job time, every part `ok`. The earlier failures had two causes: James's seeds waited out their bound on reused connections, and three recordings differed only in the order of Radicale's `<response>` elements (filesystem order) and of Cyrus's SASL mechanisms (plugin load order), which also varied between runs on the runner. The runner's fresh takes from the failed runs compare equal under the sorted comparison; one changed mechanism name and one changed `href` planted in them each still fail. The Mac: exit 0, every part `ok` |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack 2.2.5 VM `zganda-linux`, Ubuntu 26.04.1 LTS, aarch64 | `fish -c 'just ci'` on the host, `workflows` included, and on `zganda-linux` every recipe of `ci` but `workflows` (no token there) then `test -z "$(git status --porcelain)"`, on `7fca814`, then again on `1e72ab8` | Linux: exit 0, 484 tests passed, 275 s, tree clean. Host on `7fca814`: four runs failed at load averages of 76 to 92 from other projects, each on one test, `entity::props::every_generated_message_rebuilds_from_its_own_parts`, which timed out at its 5 s limit on the first try and passed in 3.7 to 4.6 s on the retry (nextest counts that as a failure); the fifth run passed, 484 tests, zizmor and pinact clean. On `1e72ab8` three runs failed the same way while the Linux slow group shared the CPUs, then one passed, 484 tests |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack 2.2.5 VM `zganda-linux`, Ubuntu 26.04.1 LTS, aarch64 | `mise exec -- just test-slow` on the host and on `zganda-linux`, on `7fca814`, then on `1e72ab8` (Linux) and `405b92a` (both) | `7fca814`: host 50 passed in 582 s; Linux 50 passed in 471 s, then the four fuzz targets ran 61 s each with no crash, but left `fuzz/Cargo.lock` changed: the fuzz workspace's lock did not hold `icu_properties`, `unicode-security` and their dependencies, which the domain had gained. `1e72ab8` locks them, at the root lock's versions; Linux then passed (50 in 451 s; tree clean). `405b92a`: host 53 passed in 416 s (447 s in all); Linux 53 passed in 402 s, then `domain_name` 1,282,086 runs, `email_address` 993,401, `keyword` 9,502,359 and `warc_records` 3,849,343 in 61 s each, no crash, tree clean, 663 s in all |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | `mise exec -- just snapshots` on `405b92a` | Exit 0, 359 s: 521 tests passed, `no unreferenced snapshots found`; no snapshot changed |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack 2.2.5 VM `zganda-linux`, Ubuntu 26.04.1 LTS, aarch64 | `mise exec -- just mutation main` on the host on `1e72ab8`, then on `zganda-linux` on `405b92a` | Host, `1e72ab8`: `918 mutants tested in 21m: 57 missed, 314 caught, 547 unviable`. The tests of `78602eb` and `405b92a` killed 49 of the 57: hand-written `PartialEq`, `Debug` and `Hash` of the generic types, the optional accessors of three entities, and edges no test read (an address of exactly 1,024 octets through `typed`, a four-octet character, an IPv6 literal at four groups before an IPv4 tail, a label at exactly the profile's restriction level, a skeleton's text); generator mutants were missed because cargo-mutants judges a change only by its own crate's tests, so the testkit now checks its generators' promises itself. On `405b92a` the host's unmutated baseline failed four times on the timeout of the row above, at load averages of 67 to 80, so the run went to `zganda-linux`, which for this pure crate gives the same result: `918 mutants tested in 17m: 8 missed, 363 caught, 547 unviable`, no timeout. Left: `fuzz_one -> ()` in `address.rs`, `domain_name.rs` and `keyword.rs` (the fuzzer exercises it); `<` for `<=` at `diff/apply.rs:77` (equivalent: `Moved::new` refuses `from == to`, and a span rotated by its own length is unchanged); `at_most_row_max -> true` (differs only past 2,147,483,647 identifiers, over 16 GiB); and three testkit generator mutants that only narrow what is generated (no needless backslash in `quoted_string`, `scaled -> 0`, no mailbox with a parent), which only a statistical test with a fixed seed and case count could see |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max; the test servers in OrbStack | `mise exec -- just live` on `405b92a` | Exit 0, 181 s: resets, exchanges, checks, submission, breaks and million each `ok`; no recording changed |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max; OrbStack 2.2.5 VM `zganda-linux`, Ubuntu 26.04.1 LTS, aarch64 | The closing series on `a920d4e`, one step after another: `fish -c 'just ci'`, `mise exec -- just test-slow`, then in `zganda-linux` `mise exec -- just fuzz all 60`, then `just live`, `just snapshots` and `just mutation main` on the host | Each exit 0 with the tree clean after it. `ci`: 505 tests passed, 27 s. Slow group: 53 passed, 341 s. Fuzzer: `domain_name` 1,317,163 runs, `email_address` 986,145, `keyword` 8,704,363 and `warc_records` 3,123,441, 61 s each, no crash. Live tier: every part `ok`, 199 s. Snapshots: 521 passed, `no unreferenced snapshots found`, 338 s. Mutation: `925 mutants tested in 16m: 8 missed, 363 caught, 554 unviable`, the same eight as on `405b92a` (the `fuzz_one` stubs, the equivalent `<=` in `apply`, the row bound past 2,147,483,647 identifiers, and three testkit mutants that only narrow what is generated) |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `0164922`: `MessageListModel::row_count` returning 1, `role_names` an empty hash, and a trial calling `begin_insert_rows(&root, 0, 0)` and `end_insert_rows()` with no row added; `mise exec -- cargo nextest run --features zganda-shell/testing -p zganda-shell --test item_models` | Failed: the insertion trial aborted on both tries with `FAIL! Compared values are not the same: Actual (model->rowCount(parent)) 1, Expected (c.oldSize + (end - start + 1)) 2 (src/testlib/qabstractitemmodeltester.cpp:867)`, `test aborted with signal 6: SIGABRT`; the trial that only attaches the tester passed, since its checks on attaching accept one row with an invalid `data` and empty role names. Reverted |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants, before `a0b6de6`: ten queued closures each sleeping 20 ms on the GUI thread, timed first by the event dispatcher's `awake` and `aboutToBlock`, then by the heartbeat; then one closure of 20 ms and one of 17 ms, `--retries 0`; `mise exec -- cargo nextest run --features zganda-shell/testing -p zganda-shell --test item_models` | The dispatcher's pair passed (0.299 s): on the GLib dispatcher it brackets the wait, not the work. The heartbeat failed: `the loop stalled: the loop was held 222.5 ms, from 0.003 s after arming`. One hold of 20 ms: failed 5 of 5, measured 18.8, 20.1, 17.6, 22.5 and 17.7 ms. One of 17 ms: passed, as a hold is measured short by up to the 2 ms pause. Reverted |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants, before `91dc7b8`, each reverted before the next: no `end_insert_rows` after an insertion; a move passing the domain's `to` as Qt's destination unconverted; a state borrow held across the `Begin` call; the `data_changed` call dropped; `mise exec -- cargo nextest run --features zganda-shell/testing -p zganda-shell --test item_models --no-fail-fast` | No end: 25 of 39 failed; the tester ended 2 seeds' processes with `Actual (changeInFlight) 6, Expected (ChangeInFlight::None) 0 (src/testlib/qabstractitemmodeltester.cpp:937)`, and the persistent-index check failed the rest first (`a view's index of Id(149) follows it to row 179`). Unconverted move: 18 failed, 14 by the persistent-index check and 4 by `Qt refused the move Move { first: 67, last: 80, destination: 72 }, which fits the list`; the tester alone does not see it, as it only logs a move's arguments. Borrow: `error[E0502]: cannot borrow model as mutable because it is also borrowed as immutable`. No `dataChanged`: 1 failed, `dataChanged named row 0 alone, once`, left `[]` |
| 2026-12-11 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants, before `5126f79`: a delivery that queues a drain on every send, then a drain that never clears its flag; `mise exec -- cargo nextest run -p zganda-models delivery` | Each failed `a_second_send_queues_no_second_drain`, `a_drain_of_a_full_slice_asks_to_run_again` and the property `every_item_arrives_once_in_order_with_at_most_one_drain_queued`. Reverted, and the regression file the run wrote deleted |
| 2026-12-12 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `52d8886`, twice: `std::thread::sleep(Duration::from_millis(20))` at the top of `MessageListModel::data`; `cargo nextest run … --retries 0 -E 'test(=qml::tst_million::Million::test_wheel_scroll)'` | Failed both times, in 19.2 and 19.3 s: `the longest hold of the loop: 1301.4 ms` (then 1277.5 ms), and each hold listed, `the loop was held 162.1 ms, from 0.003 s after arming` and on, 32 holds in the second run. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants, before `a742f30`: a 20 ms sleep in the first `data()` call of each model; then a 120 ms sleep in the process's first `start()` of the synthetic source; `tst_million.qml` under the release `zganda-test-qml`, and `mise exec -- just measure-lists` | 20 ms: `tst_million` failed the later opening, `the loop was held 30.4 ms` and `34.0 ms`, while the first page passed (75.4 and 76.1 ms of 100); `measure-lists` failed the 100k, 1M, styled, plain and bare openings at 22.8 to 31.1 ms against 16 (later openings are recorded, not failed, since `cc5f08e`). 120 ms: `tst_million` failed `the first page held the loop for more than 100 ms` (141.1 and 130.7 ms); `measure-lists` failed `test_01 … took 128.1 ms, more than its budget of 100 ms`, every later opening passing. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `63e12b4`: the lists page's message delegate 40 px wider than the list; `cargo nextest run … --profile slow -E "test(/test_dates_lie_within_the_list/)"` | Failed: `test_dates_lie_within_the_list() row 0 is as wide as the list`. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, before `4edd710`: one message row label's `Accessible.ignored` removed; `cargo nextest run -p zganda-shell --features testing --profile slow --test slow accessibility` | Failed: `15 children of message rows repeat their text`. Reverted |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max; Linux x64 desktop; OrbStack VM `zganda-linux` | The figures the item models' constants cite: `benchmarks/2026-12-18-cc5f08e-linux-x86_64-lists-scale-1.json`, `benchmarks/2026-12-18-b69ee62-linux-aarch64.json` and `benchmarks/2026-12-18-8464661-macos-arm64.json`, read back | Scrolling over eight caches of a million rows: resident memory grew by 152 KiB and the longest loop turn was 3.2 ms; `lookup_miss` 10,912 instructions; `drain_slice_of_64_diffs` 6.1 ms; `tst_measure` passed at scale factors 1, 1.5 and 2 on macOS and Linux x64 (the `lists-scale-*` records) |
| 2026-12-18 | Linux amd64 desktop: AMD Ryzen 9 7940HS, Bluefin 44.20261111.1, kernel 7.2.11-200.fc44.x86_64, a Fedora 45 toolbx with GCC 16.2.1, Qt 6.12.1 (aqtinstall), the tests on the offscreen platform | Plants on `f5ee943`, each reverted before the next: `MessageListModel::row_count` returning 1 (`--test item_models`); `currentIndex: -1` removed from `ListsPage.qml` (`tst_lists`); `Accessible.ignored` removed from one message-row label (`--test slow accessibility`); a drain queued on every send (`-p zganda-models delivery`); `lru` in `zganda-kit` (`just deny`); a `hashbrown::HashMap` in `zganda-models` and `SyncSender::send` in `Deliverer::send` (`just lint`). Then on `18fec56`: a 20 ms sleep at the top of `MessageListModel::data`, and a 120 ms sleep in the process's first `start()`, each with `tst_million` under the release `zganda-test-qml` | Each failed. Row count: 35 of 84 failed, e.g. `a view's index of Id(1) follows it to row 3, left: -1 right: 3`. Current index: `no message is current when the page opens. Actual (): 0, Expected (): -1`. Label: `15 children of message rows repeat their text`. Drain: 4 of 6 failed, e.g. `the second send finds a drain queued already, left: 2`, and the property's `more than one drain queued`, minimal input `bound = 1`. `lru`: `error[banned]: crate 'lru = 0.19.2' is explicitly banned`. `HashMap`: `use of a disallowed type hashbrown::HashMap`. `send`: `use of a disallowed method std::sync::mpsc::SyncSender::send`. 20 ms: 10 of 11 failed, startup and holds of 17.3 to 2,172.5 ms (`home_end_and_page_down` passed, as the cost falls on the first turns it reports). 120 ms: `the first page held the loop for more than 100 ms`, 138.2 ms |
| 2026-12-18 | Linux amd64 desktop: AMD Ryzen 9 7940HS, Bluefin 44.20261111.1, kernel 7.2.11-200.fc44.x86_64, a Fedora 45 toolbx with GCC 16.2.1, Qt 6.12.1 (aqtinstall), the tests on the offscreen platform | `tst_million` unplanted on `f5ee943`, then on `18fec56` | `f5ee943`: 6 of 11 failed when run beside other slow tests, and 1 of 11 with `-j 1`, each on a hold of 16.3 to 32.5 ms that began as the action did. `18fec56`, run alone and reporting each action's first turn: 11 of 11 in three runs; first turns 0.4 to 18.5 ms, two or three a run over 16 ms; every later turn 1.1 to 14.2 ms |
| 2026-12-18 | Linux amd64 desktop: AMD Ryzen 9 7940HS, Bluefin 44.20261111.1, kernel 7.2.11-200.fc44.x86_64, a Fedora 45 toolbx with GCC 16.2.1, Qt 6.12.1 (aqtinstall), the tests on the offscreen platform; Docker 29.9.3 with Compose 5.7.0 on the host | The closing series: `just ci` (its recipes in order, actionlint given `-shellcheck=` as the global shellcheck shim on that machine was broken) on `0c3dd98` and again on `fa17816`; `mise exec -- just test-slow` on `18fec56`; `just servers-up` and `just live`, `just snapshots` on `0c3dd98`; `just mutation main` on `0c3dd98` and on `fa17816` | Each exit 0 with the tree clean after it. `ci`: 650 tests passed. Slow group: 88 passed in 523 s, then `domain_name` 501,666 runs, `email_address` 559,591, `keyword` 19,371,741 and `warc_records` 5,261,610 in 60 s each, no crash. Live tier: every part `ok`, 195 s, `million` not loaded. Snapshots: 687 passed, `no unreferenced snapshots found`. Mutation on `0c3dd98`: `300 mutants tested in 4m: 16 missed, 144 caught, 140 unviable`; the tests of `fa17816` killed ten (the five private `Debug` impls, `EagerList::is_empty` both ways, `Mailbox::parent`, `longest_rising`, `ids_unique`). On `fa17816`: `6 missed, 154 caught, 140 unviable`. Left: `<` for `<=` at `between.rs:140` (the values compared are distinct), `between.rs:199` (`from` and `at` are rows of different identifiers), `bracket.rs:130`, `list.rs:164` and `list.rs:169` (`Moved::new` refuses `from == to`), and `scaled -> 0` in the testkit, which only narrows what is generated |
| 2026-12-18 | Mac17,7, macOS 26.7.3, Apple M5 Max, VoiceOver; Linux amd64 desktop, Orca 50.3 on GNOME Wayland | Desktop checks of the lists page by eye and ear, on `4edd710` and `c3a3771` | End of a million rows: a slow wheel and trackpad scroll moved smoothly with no seams, blur or overlap (developer, by eye). VoiceOver read each message row as sender, subject and date, the date twice, and a position counting realised rows (`13 of 19`); it said nothing on expanding or collapsing a mailbox (issues #13 to #16). Orca read each row once, its name then `expanded` or the date; no row on first focus (#17); after an expansion, rows built below the view reached AT-SPI as bare labels (#18) |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, in the working tree on `5288f4e` with the migration loop added: the store's fixture migration `m3.sql` rebuilds `folder` without its `sort_order` column, which `fresh-v3.sql` has; `mise exec -- cargo nextest run -p zganda-store the_fixture_migrates` | Failed: `the columns of the fresh layout`, the right side holding the row `folder`, 2, `sort_order`, `INTEGER`, not null, default `0`, and the left side none. Restored |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, in the working tree on `0488208` with the writer's loop and the publication slot added: the call of `Slot::publish` moved above the call of `Apply::apply` in `writer::run`, which then publishes the commit the previous request made, before applying the next request; `mise exec -- cargo nextest run -p zganda-store --lib --no-fail-fast -E 'test(/writer::/)'` | 3 of 7 failed on both tries: `ranges_are_contiguous_and_complete`, `the subscriber was told of every commit`, left `Seq(4)`, right `Seq(5)`; `a_dropped_reply_does_not_stop_the_commit`, `both commits are published`, `to: Seq(1)` against `to: Seq(2)`; `the_last_commit_arrives_without_another_write` at its assertion that the value covers the last commit. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants, in the working tree on `44394fe` with batches committed, each reverted before the next; `mise exec -- cargo nextest run -p zganda-store --test integration --no-fail-fast --retries 0`: the change record skipping `Updated` for mailboxes; `row::mailbox::write` returning `Updated` where its row was unchanged; the check of cycles of parents left out of `apply::commit` | Skipping: 1 of 47 failed, `mailbox::updated`, the commit's change set holding no updated mailbox against `updated: {Id(1)}`. `Updated` for unchanged: 7 of 47 failed, `mailbox::unchanged_is_not_published` and six refusal tests whose second, unchanged batch now published the mailbox. No cycle check: 1 of 47 failed, `refused::a_mailbox_that_is_its_own_grandparent`, `Ok(Committed { seq: Seq(3), … })` against `Err(BatchRefused { index: Some(1), reason: ParentCycle })`. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, in the working tree on `fed0c12` with the crash-image test added: `apply::commit` writes the batch's cursors in a second `write_transaction` after the first `COMMIT`; `mise exec -- cargo nextest run -p zganda-store --features testing --test crash --no-fail-fast --retries 0` | 10 of 14 failed: every kind's test under `every_operation_survives_a_kill_at_every_statement::`, each naming the image taken between the two transactions, for example `PutAccount: image 36 after Commit is not the state after the commit` and `DestroyMessage: image 15 after Commit …`: the entities committed, the cursors not. Passed: `every_kind_has_a_test`, the assigning test, `the_log_files_may_go_missing_after_a_close` and `the_main_file_alone_opens_to_a_commit_or_as_new`, since the database file alone holds only checkpointed commits. Reverted; 14 of 14 passed. In `just test`, three runs, the slowest kind took 2.5 s against the 5 s limit, and the whole binary alone 1.1 s |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant, in the working tree on `78e11bd` with the scan test added: `UNIQUE (account, server_ref)` removed from `id_message` in `schema.sql`; `mise exec -- cargo nextest run -p zganda-store --lib hot_statements_search_and_never_scan` | Failed: `id_of: FindMessageId`, the counters holding `full_scan_steps: 501` against 0 (the one reference sought sat 500 rows into the table). Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max, mains power, APFS | The store's cache and log bounds, on `5336c1c` with each value set in `crates/store/src/bounds.rs` in the working tree: loads of the fixture's first 200,000 messages through the loader, release, three runs each. `WRITER_CACHE` 64 MiB and `JOURNAL_SIZE_LIMIT` 64 MiB, the first values | Wall 4.77, 4.76 and 4.73 s, mean 4.75 s; mean commit time 2.58 s |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max, mains power, APFS | The same, `WRITER_CACHE` 16 MiB, `JOURNAL_SIZE_LIMIT` 64 MiB | Wall 4.69, 4.67 and 4.82 s, mean 4.73 s; mean commit time 2.57 s |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max, mains power, APFS | The same, `WRITER_CACHE` 256 MiB, `JOURNAL_SIZE_LIMIT` 64 MiB | Wall 6.54, 5.50 and 4.77 s, mean 5.61 s; mean commit time 3.11 s: slower and less steady |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max, mains power, APFS | The same, `WRITER_CACHE` 64 MiB, `JOURNAL_SIZE_LIMIT` 16 MiB | Wall 4.71, 4.69 and 4.73 s, mean 4.71 s; mean commit time 2.56 s. No value was faster by a tenth, so both stay at 64 MiB and `READER_CACHE` at 16 MiB. The log never passed 4.78 MB in these loads, and 5.98 MB in a million-message load (`benchmarks/2026-12-18-5336c1c-macos-arm64-store.json`), so the journal limit does not act during a load |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | The store's test plants again, on `b45f871`, each in the working tree and reverted before the next, in the forms and with the commands of their first rows: mode 0644 in `create_private` (`open::tests::a_new_directory_is_created_private`); the `OtherLayout` return in `check_file` removed (`open::tests::another_layout_is_refused`); `CREATE TABLE extra` appended to `schema.sql` (`schema::`); `sort_order` dropped by the fixture's `m3.sql` (`the_fixture_migrates`); `Slot::publish` moved before `Apply::apply`, publishing the previous request's commit (`-E 'test(/writer::/)'`); the change record skipping `Updated` for mailboxes, `row::mailbox::write` returning `Updated` for an unchanged row, and `parent_cycles` left out of `apply::commit` (`--test integration --no-fail-fast --retries 0`); the batch's cursors written in a second `write_transaction` (`--features testing --test crash --no-fail-fast --retries 0`); `UNIQUE (account, server_ref)` removed from `id_message` (`hot_statements_search_and_never_scan`) | Each failed. Mode: left `"644"`, right `"600"`. Layout: `Ok(Opened { created: false, … })` against `Err(OtherLayout)`. Kind: the left set holding `"extra"`. Column: `the columns of the fresh layout`, `folder`, 2, `sort_order` on the right only. Publish: 3 of 7, `ranges_are_contiguous_and_complete` (`Seq(4)` against `Seq(5)`), `a_dropped_reply_does_not_stop_the_commit`, `the_last_commit_arrives_without_another_write`. Skipping: 2 of 67, `mailbox::updated` and `generated::props::the_change_set_is_the_difference`. `Updated` for unchanged: 3 of 67, `mailbox::unchanged_is_not_published`, `refused::a_put_of_an_identifier_never_assigned` and the same property. No cycle check: 2 of 67, `refused::a_mailbox_that_is_its_own_grandparent` (`Ok(Committed { seq: Seq(3), … })` against `Err(BatchRefused { index: Some(1), reason: ParentCycle })`) and `generated::props::invariants_hold_after_any_script`. Second transaction: 11 of 15, every kind's `image N after Commit is not the state after the commit` and `props::generated_batches_survive`. Index: `id_of: FindMessageId`, `full_scan_steps: 501` against 0. Each property's regression file deleted, each plant reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | `fish -c 'just ci'` on `1dbe9ca`, the planted violations' log commit; load averages 9.35, 11.83, 9.96 before and 9.89, 11.50, 9.93 after | Exit 0 in 50 s: 876 tests run, 876 passed, 0 skipped, none retried; the worktree clean after it |
| 2026-12-19 | Linux amd64 desktop: AMD Ryzen 9 7940HS, mains power, Fedora 45 in the distrobox `zganda-x64` on Bluefin; Docker 29.9.3 with Compose 5.7.0 on the desktop itself | The closing series on `1dbe9ca`, the checkout clean: in the distrobox `mise exec -- just test-slow` (load 1.04, 0.85, 0.78), `just snapshots` (1.33, 1.58, 1.96) and `just mutation main` (1.15, 1.24, 1.63); on the desktop, with every server seeded and `servers.ts check` passing for each, `just live` (1.03, 1.74, 2.10) | Each exit 0, nothing changed in the checkout. Slow group: 1310 s, `98 tests run: 98 passed (9 slow), 822 skipped`, none retried; then `just fuzz all 60`, every target 61 s, nothing found: `domain_name` 526,533 runs, `email_address` 521,422, `keyword` 18,650,032, `stored_json` 2,454,129 (cov 4093, ft 16265, corpus 3407), `warc_records` 5,476,805. Live tier: 189 s, `resets`, `exchanges`, `checks`, `submission`, `breaks` and `million` each `ok`, the account counting 1,000,000. Snapshots: 502 s, `920 tests run: 920 passed (1 slow), 0 skipped`, no unreferenced snapshot. Mutation: 1652 s, `1102 mutants tested in 28m: 117 missed, 558 caught, 427 unviable`, no timeout; 27 missed in `zganda-store`, 85 in the testkit's test machinery, 5 in the item models already named. Each store miss is named, with why it stands, in the pull request |
| 2026-12-19 | Linux amd64 desktop, as above | `just servers-million` before the live tier: the million-message load under Docker | The load stopped about every 20,000 messages with `ECONNRESET` at a batch boundary, and finished after 50 resumes, each after a wait of 70 s. The loader opens a new TCP connection for each request; 9,856 sockets stood in `TIME-WAIT` on `127.0.0.1:21160`, against the ephemeral range 32768 to 60999 of Docker's port forwarding. The container stayed healthy, with no restart and no out-of-memory kill |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `313c552` in `crates/store/src/row/count.rs`: `move_keyword` returns `Ok(())` for a lowering instead of running the lowering statements; `mise exec -- cargo test -p zganda-store --features testing --test integration the_counts` | `generated::props::the_counts_are_real` failed on a shrunk script ending with the destroy of a message, as `counts_check` listed a kept keyword count above its real one; the change was reverted, and the property passed again |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects on `f486f4e` in `crates/store/src/publish.rs`, each run as `mise exec -- cargo test -p zganda-store --lib publish`: (a) `wait_any` reads the flag after the park instead of before it; (b) `Waker::nudge` unparks and then raises the flag; (c) `Waker::nudge` without the unpark | (a) failed `a_nudge_while_take_at_waits_is_not_lost` alone, in 8 runs of 8: a nudge that lands while `take_at` parks has its token used up there, and the next `wait_any` parks with the flag up. Every other test passes on it, since each flag raise there is followed by an unpark that still finds the thread. (b) failed `a_nudge_before_the_wait_is_not_lost`, `a_nudge_while_take_at_waits_is_not_lost`, `a_nudge_after_the_last_commit_is_not_lost` and, in some runs, `no_wake_is_lost`, with `shuttle` deadlock. (c) failed the same, in every run. `no_wake_is_lost` alone sees (c) rarely (it passed at 1,000 schedules and failed at 20,000): `shuttle` wakes a parked thread on its own while another thread can run, and the publisher's unparks wake the subscriber, which then drains the channel; `a_nudge_after_the_last_commit_is_not_lost` starts its requester after the last commit so that neither can happen. All three plants were reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects on `55d5db5` in `crates/store/src/publish.rs`, each run as `mise exec -- cargo test -p zganda-store --lib publish`: (a) `publish` merges into `apart` from `state.taken` instead of `hold`; (b) `apart` is stored without `bounded` | (a) failed `what_is_kept_apart_starts_after_the_awaited_commit` (the range began at the awaited commit, not after it); (b) failed `what_is_kept_apart_is_bounded` (a change set where a reset belongs). Both were reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a6b7a24`: `begin` called before `take_at` and its frame used, in `Turns::advance`; `mise exec -- cargo test -p zganda-store --lib a_view_is_read_at_exactly` | Failed 10 of 10 runs, and none of 5 before the plant: the slot's own assertion, `the snapshot sees a commit more than one past the slot's newest`, since a snapshot begun outside the lock can pass the newest commit by more than one. The audit in the test does not see this plant, as `take_at` itself takes up to the commit the snapshot saw. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a6b7a24`: a commit published after the hold merged into `value` instead of `apart`, in `Slot::publish`; the same command | Failed 10 of 10 runs under the test's PCT schedules, on `the commits after 8 up to 11`, the taken set naming message 3 alone where the model's commits name messages 2 and 3. Under random schedules alone it failed 5 of 10 runs, so the test also runs PCT. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a6b7a24`: `Slot::publish` not waking the subscriber for a commit that changes nothing; `mise exec -- cargo test -p zganda-store --lib a_commit_that_changes_nothing` | Failed 10 of 10 runs, `deadlock! blocked tasks: [main-thread, <unknown>, <unknown>]`. With the test asking to settle after the commit, as it first did, it passed 10 of 10 runs: the request's own wake ended the wait. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a6b7a24`: the mark not looked at before an offer: the check removed from `Port::offer`, from `Held::hand_over` and the dropping of marked views from `Turns::hand_over`; `mise exec -- cargo test -p zganda-store --lib a_close_ends_a_wait` | Failed 5 of 5 runs, with `exceeded max_steps bound 1000000. this might be caused by an unfair schedule (e.g., a spin loop)?`: the thread waits for a sink with no room by yielding, so `shuttle` sees a thread that can always run, not a deadlock. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a6b7a24`: the next request done though an item was kept: the check after `Turns::request` removed; `mise exec -- cargo test -p zganda-store --lib nothing_is_begun_while` | Failed 10 of 10 runs: `no snapshot was begun between the first refusal and the taking`, left 1, right 3. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a6b7a24`: the snapshot dropped after the kept items are handed over, in `Turns::advance`; `mise exec -- cargo test -p zganda-store --lib no_frame_is_open` | Failed 10 of 10 runs: `a snapshot is open while the thread waits for a sink`, left 1, right 0. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: the loop's own nudge for requests left in the queue removed (`ControlFlow::Continue(Drained::More) => {}`); `mise exec -- cargo test -p zganda-store --lib a_request_left_in_the_queue` | Failed 10 of 10 runs: `shuttle` reports a deadlock, the thread parked with a request in the queue. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: the hand-over reports only the last kept view's answer (`left = !hand_over()` for each view with an item kept); `mise exec -- cargo test -p zganda-store --lib a_view_whose_sink_refuses` | Failed 10 of 10 runs, `exceeded max_steps bound 1000000`: the first view's item is never offered again once the second takes. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: `stopping` not read at the top of a turn; `mise exec -- cargo test -p zganda-store --lib a_stop_set_in_the_middle` | Failed 10 of 10 runs: `shuttle` reports a deadlock, the thread parked after the owner set `stopping` without a nudge. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: `stopping` not read between requests; `mise exec -- cargo test -p zganda-store --lib a_stop_ends_the_turn_between` | Failed 10 of 10 runs. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: a turn begins a snapshot even when nothing newer than what was taken is published (`has_news` replaced by `true`); `mise exec -- cargo test -p zganda-store --lib requests_for_rows_with_nothing` | Failed 10 of 10 runs. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: a view marked during the turn is read before it is dropped (the skip in `Turns::advance` removed); `mise exec -- cargo test -p zganda-store --lib a_view_marked_during` | Failed 10 of 10 runs (the count read is 4, not 3). Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: up to four times `VIEWS_QUEUE` requests done in a turn; `mise exec -- cargo test -p zganda-store --lib more_requests_than_one_turn` | Failed 10 of 10 runs, on the probe's bound on requests per turn. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: a failed `begin` ends no view; `mise exec -- cargo test -p zganda-store --lib a_snapshot_that_cannot_begin` | Failed 8 of 8 runs, `exceeded max_steps bound 1000000` (the owner's wait for the end never ends). Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: `ended` called for a view already marked when its read fails; `mise exec -- cargo test -p zganda-store --lib a_view_closed_while_its_read_fails` | Failed 8 of 8 runs. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a2a2be5`: a record's sink never sent `RecordDiff::Changed`; `mise exec -- cargo test -p zganda-store --lib a_record_sends_each_change` | Failed 8 of 8 runs. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `82b3314`: `message_mailbox_by_message` dropped in the test's database before the list statements are checked; `mise exec -- cargo test -p zganda-store --lib hot_statements_search` | Failed: the question about candidates finds none by its key (`SEARCH mm USING PRIMARY KEY (mailbox=?)`, which walks the mailbox for each candidate and shows no full scan, no sort and no automatic index). Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `82b3314`: `MessagePrecedesAscending` compares `(received_s, message)` and leaves out the nanoseconds; `mise exec -- cargo test -p zganda-store --lib listing_and_comparing_agree` | Failed with a minimal input of two messages that differ in the nanosecond alone (`precedes` gave `Some(false)`, the list `Some(true)`); no regressions file was written, as the property runs through its own runner. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `75e6f09`: `received_ns` left out of the order of `MatchingMessagesAscending`; `mise exec -- cargo test -p zganda-store --lib row::view` | `listing_and_comparing_agree` failed (candidates `[1, 2]` against the listing `[2, 1]`, two messages that differ in the nanosecond alone); the other seven passed. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `75e6f09`: `message_mailbox_by_message` dropped at the start of `assert_places_by_search`; `mise exec -- cargo test -p zganda-store --lib reader::tests::hot` | Failed at the `MessagePrecedes…` plan: `SEARCH before USING PRIMARY KEY (mailbox=?)` and the same for `after`, which walk the mailbox; the counters of `assert_no_scan` had passed. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `75e6f09`: `ListMailboxes` ordered by `id` alone; `mise exec -- cargo test -p zganda-store --lib row::view` | `mailboxes_are_in_display_order_then_identifier` failed (`[5, 70, 80, 85, 90, 100]` against `[100, 90, 70, 80, 85, 5]`). Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `eacaa3b`: a variant added to `Statement` with no SQL; `mise exec -- cargo check -p zganda-store` | Did not compile: `E0004`, pattern `Statement::Planted` not covered in `Statement::sql`. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `eacaa3b`: a variant added to `Statement` with SQL that does not parse (`SELEKT 1`) and no other change; `mise exec -- cargo test -p zganda-store --features testing --lib db::tests::every_statement_prepares` | Failed: `Planted prepares: Err(... near "SELEKT": syntax error)`. The list of every statement is the derived `Statement::VARIANTS`, so no variant can be left out of it; with valid SQL the test passed. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a5e6306`: `compare` left a staying row that is not on the longest increasing subsequence out of `moved`; `mise exec -- cargo test -p zganda-store --lib views::compare` | `props::the_script_gives_the_new_sequence` failed (the applied script differed from the new sequence); the other six passed. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | the views loop's longest `shuttle` tests at fewer schedules (`BUSY_SCHEDULES` 500, `RUN_SCHEDULES` 190, `NO_PAUSE_SCHEDULES` 75, from 1,000 or 250), each plant made in the working tree on `fabf584` with the counts changed, run ten times as `mise exec -- cargo test -p zganda-store --lib --features testing <test>` and reverted: `begin` called before `take_at` in `Turns::advance`, and a commit after the hold merged into `value` in `Slot::publish` (`a_view_is_read_at_exactly_the_commit_taken_up_to`); a second snapshot begun and dropped in `advance` (`commits_without_a_pause_do_not_keep_a_view_behind`); the views thread holding the slot's lock while it waits for a sink, in `Turns::hand_over` (`a_full_sink_never_holds_the_writer`); `advance` run while an item is kept (`what_is_kept_for_a_view_is_one_change`); `advance` run with no view open (`with_no_view_open_nothing_is_begun`); a view that fails its read not told (`a_failing_read_ends_the_view_once`); no view concerned by any change (`every_view_ends_at_the_model`); the mark not looked at in `Port::hand_over` and `Turns::hand_over` (`two_full_sinks_are_closed_in_turn_with_the_queue_full`) | Each failed 10 of 10 runs. Most of these defects fail at one schedule, so the count is not shown to be enough for them. The last fails 5 of 5 with both checks removed: either one alone ends the wait, so removing one changes nothing |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `936c7d9`: every `Changed` sent at row 0 in `script`; `mise exec -- cargo test -p zganda-store --lib views::` | Failed: `a_changed_run`, `all_four_at_once` and `props::the_changes_name_the_stale_rows_in_both_and_no_others`; the rest passed. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `936c7d9`: every `Changed` sent with a count of 1 in `script`; `mise exec -- cargo test -p zganda-store --lib views::` | Failed: `a_changed_run` and `props::the_changes_name_the_stale_rows_in_both_and_no_others`; the rest passed. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `2e36821`: an opening takes the slot's changes and does not tell the views already open (`Changed::Nothing` for them in `Turns::advance` when a view is new); `mise exec -- cargo test -p zganda-store --lib --features testing an_opening_tells` | Failed 10 of 10 runs at 20 schedules, and passed 5 of 5 before the plant. `every_view_ends_at_the_model` caught the same defect in 10 of 20 runs at 1,000 schedules and 3 of 20 at 500, so the directed test holds it. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects in the working tree on `e9db343` with the views' handle added, each run ten times as `mise exec -- cargo test -p zganda-store --lib --features testing <test>` and reverted: the mark of a new opening not read in `Turns::open` (`an_opening_closed_before_it_is_read…`); the mark set after the register is unlocked in `Views::close` (`an_identifier_is_free_only_once…`); the opening sent with the register locked in `Views::open` (`a_close_frees_a_caller…`); a refused opening leaving its entry (`the_end_of_the_thread_frees…`); the stop not read between two views in `Turns::advance` (`a_stop_ends_the_upkeep…`); `any_kept` looking at the first view alone (`nothing_is_begun_while_an_item_is_kept`); `Running::stop` not nudging (`every_call_after_close_is_closed`) | Each failed 10 of 10 runs. The first three passed 10 of 10 against the tests as first written, which left the crossing to random schedules; the tests were made to set it up |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects in the working tree on `e9db343` with the views' handle added, each run as `mise exec -- cargo test -p zganda-store --test integration --features testing views::tests` and reverted: a list's own length counted against it in `Turns::advance`; a list that ends not giving its identifiers back there; the rows of a `Changed` left out of `rows_of` | The first failed `a_list_holding_the_whole_allowance…`, `a_list_that_ends_leaves_room…` and `lists_past_what_they_may_hold_together…`; the second `a_list_that_ends_leaves_room…` alone; the third `the_mailbox_list_carries_its_rows` |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects in the working tree on `f14d276` with the tests that catch them added, each run as `mise exec -- cargo test -p zganda-store --test integration --features testing views::tests` and reverted: the nudge left out of `Views::rows`, then of `Views::close`, three runs each; only the first page of rows read in `rows_of` | The first failed `a_request_for_rows_wakes_an_idle_thread` 3 of 3, the second `a_close_wakes_an_idle_thread` 3 of 3, the third `the_mailbox_list_carries_more_rows_than_one_page`; nothing else failed |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `a7c2fee` with the directory's lock added: `DirectoryLock::take` going on when another holds the lock; `mise exec -- cargo test -p zganda-store --features testing`, the library, then `of_two_stores_opened_at_once…` and `a_store_of_another_process_holds…` | Failed: `a_second_store_on_a_directory_is_refused_until_the_first_closes`, `a_refused_opening_sweeps_nothing` and `a_lock_makes_the_directory_and_one_empty_private_file` in the library, and both of the others. Reverted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | SQLite's shell on a store another process has open: the crash test's holding process started by hand, then `mise exec -- sqlite3 -readonly <directory>/zganda.sqlite3` with `PRAGMA integrity_check(message)` and a read of `store_meta` | Both answered, exit 0 |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `035bc45`: `concerns` in `crates/store/src/views/kept.rs` asks nothing of a view when the change set destroys a message; `mise exec -- cargo test -p zganda-store --features testing --test integration law::props::the_law_of_views_holds` | Failed: each commit alone, coalesced and coalesced placing one row (a list differs from the reference); the property after a reset passed, since a reset asks every view. Reverted; the regressions file the failure wrote was deleted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `035bc45`: `compare` in `crates/store/src/views/compare.rs` marks no staying row changed; same command | Failed in all four ways, on the content law only: the list's identifiers equalled the reference, but a sink held a current row that was not the entity. Reverted; the regressions file was deleted |
| 2026-12-19 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `035bc45`: a record's upkeep in `crates/store/src/views/kept.rs` sends nothing when its presence did not change; same command | Failed in all four ways: the record's entity differed from the one in the state. Reverted; the regressions file was deleted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `5a28d63`: an opening takes the slot's changes and does not tell the views already open (`Changed::Nothing` for them in `Turns::advance` when a view is new), with `an_opening_tells_the_views_already_open_what_it_took` not run; `mise exec -- cargo test -p zganda-store --lib --features testing views::thread::tests::slow::every_view_ends_at_the_model` | Failed 10 of 10 runs, at 10,000 schedules |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | a test that panics, `planted`, added to the `slow` module of `views::thread::tests`; `cargo nextest run -p zganda-store --lib --features testing -E 'test(planted)'` with the default profile, then with `--profile slow` | Default: `0 tests run, 246 skipped, including 1 test via profile.default.default-filter`, exit 0. Slow: `1 test run: 0 passed, 1 failed`, `FAIL zganda-store views::thread::tests::slow::planted`. `cargo nextest list` for the profiles `default`, `slow`, `slow-hosted` and `snapshots` before and after: only the three new tests differ, listed by `slow`, `slow-hosted` and `snapshots`, and no test of `snapshots` is in neither `default` nor `slow`. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `af3555c`: in `compare`, staying rows that move to places side by side keep their old order; ten runs of `mise exec -- cargo test -p zganda-store --features testing --test integration law::props::the_law_of_views_holds`, saved regressions deleted before each | Failed 10 of 10 runs, all four properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `af3555c`: in `moves` of `edit.rs`, each run of moves is placed in a list the earlier runs did not change; same command, ten runs | Failed 10 of 10 runs: nine with all four properties, one by the views thread's panic aborting the test process. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `af3555c`: a moved run placed one row late in `moves`; same command, ten runs | Failed 10 of 10 runs: eight with all four properties, two by an abort. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `af3555c`: the plain ascending message list breaks a tie in time by the larger identifier first (`message DESC`); same command, ten runs | Failed 10 of 10 runs, all four properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `af3555c`: `name COLLATE zganda_root` removed from `LIST_MAILBOXES`; same command, ten runs | With the mailboxes `b` and `A` the plant passed 10 of 10 runs, since both orders put `A` first; with `B` and `b` it failed 10 of 10 runs, all four properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `af3555c`: `received_ns` left out of the order of every message list; same command, ten runs | Failed 10 of 10 runs, all four properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `af3555c`: a request for rows is answered with the row an earlier answer of the same view gave (a cache in `Turns`); same command, ten runs | Failed 10 of 10 runs, all four properties each time, nearly always on the content law; once the replay of answers named it first (the row was the entity at no state since the last settled one). Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `bbe4403`: in `script`, a single inserted row of a list of more than five rows is placed one row late; same command, ten runs | Failed 10 of 10 runs, all four properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | `props::generated_batches_survive` in the fast group on `665aaa7`, in the working tree with timers: a full `just test` against the test alone | Alone a case of 20 images takes about 0.2 s: each image opens, reads and closes in 2 to 10 ms. In a full run each image took 50 to 150 ms, the opening of the connection (up to 65 ms) and the close (up to 46 ms) taking most, while the reads in memory stayed at 1 ms, and a store's first open took 0.3 to 0.4 s: the time is the file system's waiting beside tests that flush the disk (`initialise` reached 425 ms), and the test waits for nothing. The runs of 3.2 to 5 s were 2 cases of up to 8 steps, 24 to 40 images; one case of at most 2 steps, 5 to 15 images, took 0.56, 0.66, 0.62, 1.24 and 1.46 s in five full runs |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `665aaa7` in `apply::commit`: the batch's cursors written in a second `write_transaction` after the first commit, 20 runs of the test binary `crash generated_batches_survive`, before (2 cases, 8 steps; 10 runs) and after (1 case, 2 steps; 20 runs) | Before: failed 9 of 10 runs. After: failed 14 of 20 runs. A fast run sees the plant less often, and the slow group's 1,000 cases of 8 steps stand behind it. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `fddeb61` with `crates/store/src/views/place.rs` added: an insertion placed one row late in `place`; `mise exec -- cargo test -p zganda-store --features testing`, once each with `--lib -- views::place` and `--test integration -- views::tests`, and ten times with `--test integration -- law::props::the_law_of_views_holds`, saved regressions deleted before each | `placing_equals_comparing`, four unit tests of `place.rs` and three of `views::tests` failed. The law failed 10 of 10 runs, three of the four properties in nine and two in one; the property after a reset never places a row. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `fddeb61` with `crates/store/src/views/place.rs` added: a row that left a keyword test, and was not destroyed, left out of `removed`; the same commands | `placing_equals_comparing`, two unit tests and three of `views::tests` failed. The law failed 10 of 10 runs, six of them by the views thread's panic aborting the test process, the others with two or three properties. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `fddeb61` with `crates/store/src/views/place.rs` added: a moved row sent as `Changed` alone (`moved` left empty); the same commands | `placing_equals_comparing`, eight unit tests and three of `views::tests` failed. The law failed 10 of 10 runs, two or three properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `fddeb61` with `crates/store/src/views/place.rs` added: a moved row sent as `Moved` without its `Changed`; the same commands | `placing_equals_comparing`, seven unit tests and `one_message_in_several_places` failed. The law failed 10 of 10 runs, two or three properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `fddeb61` with `crates/store/src/views/place.rs` added: a staying row kept in its place whenever the unchanged rows before it are as many as before, its order among the other candidates not looked at; the same commands | `two_candidates_exchange_places_in_one_gap`, `placing_equals_comparing`, three more unit tests and `one_message_in_several_places` failed. The law failed 10 of 10 runs, two properties each time. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in the working tree on `fddeb61` with `crates/store/src/views/place.rs` added: `MatchingMessagesHavingAscending` finds its rows by walking the mailbox (`+mm.message = c.value`); `mise exec -- cargo test -p zganda-store --features testing --lib -- placing_never` | Failed: 10,074 steps of SQLite's virtual machine to place a message in a list that two of 2,000 messages pass into, against 254 in the plain list; 79 without the plant. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `6a421ca`, with the count of a list's own rows added: `place` overflows when the change names more than `place_most` messages, before it asks which are in the list; `timeout 120 cargo nextest run -p zganda-store --features testing`, the tests of `views::place` and `many_messages_of_another_mailbox_list_nothing_again`, three runs | That test and `a_candidate_the_list_never_held_does_not_count` failed in each run. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `6a421ca`, with the count of a list's own rows added: `place` answers that the list is untouched when no candidate matches, though one was held; the same command with the tests of `views::place` and the law, three runs | Failed in each run: the law in the three ways that place rows, `placing_equals_comparing` and three unit tests. Reverted; the regressions file was deleted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `16a4e31`, with created messages left out of the search of the list held: `place` leaves the updated ones out as well; `timeout 120 cargo nextest run -p zganda-store --features testing`, the tests of `views::place` and the law | Failed: `placing_equals_comparing`, eleven unit tests of `place.rs`, and the law in the three ways that place rows. Reverted; the regressions files were deleted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `c6ae37d`, with the view scenarios added: `Bed::timed` takes `to_last` from the return of the call, not from the last item the sink took; `timeout 600 cargo nextest run -p zganda-testkit --features testing a_slow_sink` | Failed: `a_slow_sink_lengthens_the_time_to_the_last_item`, "the whole first state is not here before the sink took it: 5.083µs", on its retry too. Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect on `b63e837`, with the fix round to the view scenarios added: the test store is not given the rare keyword (`tag_rare` left out of `one_mailbox`); `timeout 300 cargo nextest run -p zganda-testkit --features testing view_scenarios::tests::every` | Failed on both tries: the scenario that needs a message with the keyword stopped at `having_rare` ("the fixture holds messages with the rare keyword"). Reverted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | `bun tools/measure-views.ts … --load-base` with a directory of two reports, then with three reports of which two were of 1,000 messages and the measured run of 20,000 | Refused: `2 load reports, at least 3 are wanted`, then `a load of 1000 messages built as release, not 20000 as release` |
| 2026-12-20 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, GCC 15.2.0 | `mise exec -- cargo bench --locked -p zganda-bench --bench views_instructions` and `--bench store_instructions` in a clone of its own, with `#[inline(never)]` on `Turns::open` and `place` and the patterns `<zganda_store::views::thread::Turns<*>>::open` and `zganda_store::views::place::place::<*>` | `open_list_10000` 8,555,023 instructions, `absorb_one_10000` 2,057,764; `apply_1000_messages` 138,878,133 (the limit was 134,000,000 and is now 152,800,000), `destroy_1000_messages` 120,418,705, `flag_1000_messages` 130,640,626, `one_message_in_8_mailboxes_with_8_keywords` 2,427,468; Gungraun result Ok. Before the attribute both view benchmarks counted 0 |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max, busy (load 27 at the start, 14 at the end) | `just measure-views target/measure-check 20000` at `b63e837` with the fix round | `absorb/flag/plain` 0.49 ms, `arrival/plain` 0.59 ms, `destroy/plain` 0.16 ms to the last item, where a flag took 10.9 ms before; `absorb/flag_first_write` 4.26 ms. `systemd-detect-virt --vm` in `zganda-linux` prints `none` (exit 1) and without `--vm` prints `lxc` |
| 2026-12-20 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, GCC 15.2.0 | `ZGANDA_VIEWS_ONCE=open_only` and `=overflow_block_alone` on 200,000 messages in one mailbox, with the tagging inside each process (`5429f8b`) and with it in a process of its own and the database tagged | Peaks 30,524 kB and 25,604 kB with the tagging inside; 19,428 kB and 20,144 kB after it; the tagging process alone 26,168 kB. An untagged database with `ZGANDA_VIEWS_ONCE=open_only` stopped: "the database has no message with the rare keyword: run with ZGANDA_VIEWS_TAG set first" |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | `bun tools/measure-views.ts … --load-base --load-head` with two sets of three reports of 20,000 messages, one of them with `indexes_after` true | Refused: "the loads were not all made with the same one_mailbox, indexes_after and force_every_commit"; with the report made alike the record was written |
| 2026-12-20 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, GCC 15.2.0 | `cargo bench -p zganda-bench --bench views_instructions` and `--bench store_instructions` on `311b11f` with the hard limits of the five groups added (`open_list` 9,500,000, `absorb` 2,300,000, `destroy` 132,500,000, `flag` 143,800,000, `eight` 2,700,000); then with `open_list` at 8,000,000 and `eight` at 2,000,000 | Both passed: 8,555,058 and 2,058,226; 138,915,277, 120,361,113, 130,455,133, 2,427,812 and 35,689,966 instructions. With the lower limits both failed, exit 3: "Instructions (8555058) exceeds limit by 555058 (>8000000)" and "Instructions (2427812) exceeds limit by 427812 (>2000000)". The limits in the tree are the first |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects, each made in the working tree on `d1ed7a9` and reverted at once, run under `cargo nextest run -p zganda-store --features testing`: the lowering of a keyword count replaced by `Ok(())` in `move_keyword` (`--test integration the_counts`); the flag read after the park in `Subscription::wait_any` (`--lib publish::tests`); in `Turns::advance` the snapshot begun before `take_at`, outside the slot's lock (`a_view_is_read_at_exactly`); in `Slot::publish` a commit after the hold merged into `value` (the same test), and no wake for a commit that changes nothing (`a_commit_that_changes_nothing`); the mark not read in `Port::offer`, `Held::hand_over` and `Turns::hand_over` (`a_close_ends_a_wait`); the request after a kept item not stopped in `Turns::requests` (`nothing_is_begun_while`); the frame never dropped in `advance`, so that it outlives the wait for a sink (`no_frame_is_open`); `message_mailbox_by_message` dropped before `assert_places_by_search` (`hot_statements_search`); `compare` leaving a moved staying row out of `moved` (`views::compare`); a variant `Planted` added to `ListDefinition` (`cargo check --workspace --all-targets`) | All eleven failed. `the_counts_are_real` failed on a script ending in the destroy of a message; the flag read after the park failed `a_nudge_while_take_at_waits_is_not_lost` and `a_wait_ends_at_the_close_once_the_last_value_is_taken` with `shuttle`'s deadlock; the snapshot outside the lock failed with `the snapshot sees a commit more than one past the slot's newest`, the merge into `value` at `thread/tests.rs:473` and `:475`, the silent commit with a deadlock, the mark not read with `exceeded max_steps bound 1000000`, the request past a kept item with `no snapshot was begun between the first refusal and the taking`, the frame kept with `a snapshot is open while the thread waits for a sink` (left 1, right 0); the dropped index failed at `MessagePrecedesAscending finds each row by its message`; `the_script_gives_the_new_sequence` and `the_changes_name_the_stale_rows_in_both_and_no_others` failed for the moved row; the new variant did not compile, `E0004` at `kept.rs:52` and `:385`. The flag read after parking, which the first trial could not show failing, is shown by these two tests now. The saved regressions were deleted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects in the working tree on `d1ed7a9`, each reverted at once, each run five times as `timeout 120 cargo nextest run -p zganda-store --features testing --test integration -E 'test(law::props::the_law_of_views_holds)'` with the saved regressions deleted before each run: in `concerns`, a change that destroys a message asks no list of messages; `compare` marking no staying row changed; a record sending nothing when its presence did not change | Failed 5 of 5 runs each. The first failed three of the four properties each time (each commit alone, coalesced, coalesced placing one row; the property after a reset asks every view and passed), the second `a current row of Id(12) is not the entity` in three or four, the third `the entity is not the stored one` in all four. Reverted; the regressions files were deleted |
| 2026-12-20 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects in the working tree on `d1ed7a9` in `crates/store/src/views/place.rs`, each reverted at once, each run once as `cargo nextest run -p zganda-store --features testing -E 'test(views::place) \| test(views::tests)'` and five times as the law above: an insertion placed one row late; a row that left the list left out of `removed`; every move sent as `Changed` alone (`moved` empty); a move sent without its `Changed`; a staying row kept in its place when the rows at rest before it are as many as before, its order among the other candidates not looked at | Each failed `placing_equals_comparing`, five to ten more unit tests and three to seven of `views::tests` (6 to 18 failures in all); the fifth failed `two_candidates_exchange_places_in_one_gap`, `three_candidates_rotate_in_one_gap` and `one_message_in_several_places`. The law failed 5 of 5 runs for each: three of the four properties in most runs and two in some, the property after a reset passing for the fifth, and the views thread's panic aborting the test process (SIGABRT) in some runs of the first two. Reverted; the regressions files were deleted |
| 2026-12-20 | Linux amd64 desktop, as above | The views' closing series on `d1ed7a9`, the checkout clean: in the distrobox `mise exec -- just test-slow` and `just snapshots`; on the desktop, with every server seeded, `just live` | Each exit 0. Slow group: 1769 s, 116 of 116 tests passed, then the five fuzz targets for 61 s each, nothing found; the law of views took 7.4 to 11.4 minutes for each of its four ways. Live tier: 193 s, every check `ok`, with Homebrew's `curl` first on `PATH`. Snapshots: 519 s, 1113 of 1113, no unreferenced snapshot. `just mutation main` failed on this commit: the store's integration tests had come to need the `testing` feature, which the recipe did not pass |
| 2026-12-20 | Linux amd64 desktop, as above | `just mutation main` on `f862a06`, where the recipe builds with all features. The checkout's `main` was 116 commits old, so the run tried the mutants of the store and the models too | Exit 0 in 4201 s: `1816 mutants tested in 70m: 159 missed, 957 caught, 700 unviable`, no timeout. 5 missed in the models, 47 in the store and 107 in the testkit. In the lines the views changed in the store, one was a missing check (`IdList::as_slice`), and a test now sees it; the others leave the behaviour the same (an empty range kept, `<` for `<=` over distinct numbers, a kind no view asks about), change a `Debug` text, or drop a sleep or a test's bound that only chooses between two routes to the same list. Nothing but the fast case counts of the generated properties, the recipe and that test changed after the series began, so the slow group, the live tier and the snapshots were not run again |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | on `efed210`, before the views loop was changed: `mise exec -- cargo nextest run -p zganda-store --all-features a_commit_is_taken_between_requests`, a new test that queues eight requests for rows and one commit behind a stall, with a sink that refuses the first offer of every answer | Failed: the count's change arrived after all eight answers (`[1, 9]`, not `[1, 2]`). With the loop taking the publication in the turn that handed the kept answer over, it passes |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | on `3c0c390`, before the register held a closed flag: `mise exec -- cargo nextest run -p zganda-store --all-features a_handle_kept_after`, a new test that opens as many views as may be open, closes the store and opens again through a handle it kept | Failed: an identifier that was open answered `AlreadyOpen`, not `Closed`. With the flag read before the identifiers, it passes |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `Pending::event` in `zganda-kit` looks the request's identifier up and leaves its entry (a `FnOnce` cannot be called through a lookup, so nothing is called); `mise exec -- cargo nextest run --locked -p zganda-kit --no-fail-fast` | 12 of 15 passed. `a_request_answered_twice_stops` failed, `test did not panic as expected`; so did `a_reply_of_another_type_stops` and `a_request_is_answered_once_under_the_first_identifier`, as the planted function gives no event. Restored: 15 of 15 |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: the test view model's `changes` in `crates/kit/src/compare.rs` compares `label` with itself; `mise exec -- cargo nextest run --locked -p zganda-kit --no-fail-fast` | 42 of 43 passed. `compare::props::the_older_value_with_the_changes_applied_is_the_newer` failed, on both tries, with minimal failing input `older = Shelf { label: 0, slots: {} }`, `newer = Shelf { label: 1, slots: {} }`; `crates/kit/proptest-regressions/compare.txt` was written with one `cc` line. The line was restored and the file deleted |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `App::Event` and `App::Effect` in `zganda-kit` ask for `Clone + Debug + Send + 'static` instead of `Plain`, which is the same without `PartialEq` (taking it off `Plain` itself stops the kit from building); no other edit; `mise exec -- cargo nextest run --locked -p zganda-kit --profile slow --no-fail-fast` | 6 of 7 passed. `what_is_not_plain_data_does_not_cross` failed on both tries: `event_holds_a_shared_lock.rs` and `effect_holds_a_sender.rs` compiled (`Expected test case to fail to compile, but it succeeded.`), and `event_holds_a_closure.rs` gave other output, without the `PartialEq` error. Restored: 7 of 7. Those runs had mise's `--remap-path-prefix` in `CARGO_ENCODED_RUSTFLAGS`, which keeps trybuild from normalising paths; with the outputs accepted without it, the plant fails the same way and the restored run is `mise exec -- env -u CARGO_ENCODED_RUSTFLAGS cargo nextest run --locked -p zganda-kit --profile slow -E 'binary(slow)'`: 2 of 2 |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `Pending::event` in `zganda-kit` looks a resolved request up and leaves its entry, calling nothing; `mise exec -- cargo nextest run --locked -p zganda-kit --no-fail-fast` | 40 of 47 passed. `tests::models::the_driver_agrees_with_plain_lists_after_every_turn` failed on both tries on `one entry for each request pending and stream open`; six table tests failed too. The regressions file the failure wrote was deleted. Restored: 47 of 47 |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `ViewModel::changes` in `crates/app/src/view_model.rs` compares `phase` with itself; `mise exec -- cargo nextest run --locked -p zganda-app --no-fail-fast` | 10 of 11 passed. `view_model::props::the_older_value_with_the_changes_applied_is_the_newer` failed on both tries, with minimal failing input `older = ViewModel { phase: Starting, windows: {} }`, `newer = ViewModel { phase: Ready, windows: {} }`; `crates/app/proptest-regressions/view_model.txt` was written with one `cc` line. The line was restored and the file deleted. Restored: 11 of 11 |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `select` in `crates/app/src/client.rs` leaves out the close of the old message view; `mise exec -- cargo nextest run --locked -p zganda-app --no-fail-fast` | 32 of 35 passed. `tests::table::another_mailbox_closes_the_old_view_before_opening_the_new` failed on both tries, with only the `OpenView` on the left; so did `a_new_selection_drops_the_old_view_s_failure` and `two_windows_on_one_mailbox_are_apart`. Restored: 35 of 35 |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant: `update` in `crates/app/src/client.rs` takes a view's identifier from a `static` counter beside it instead of the model's; `mise exec -- cargo nextest run --locked -p zganda-app --no-fail-fast -E 'test(/^tests::replay::/)'` | 0 of 2 passed, on both tries. `tests::replay::one_recorded_sequence_replayed_twice_gives_the_same` failed on `one replay and another`, and so did `tests::replay::props::any_sequence_replayed_twice_gives_the_same`: the second run's views had other identifiers. The counter was removed and the regression file the property wrote was deleted |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max, in use by other work: load average 4.6 over one minute and 19.3 over five as the run began | `/usr/bin/time -p mise exec -- just test` on `77ab42e`, the second of two runs, the builds current (the figures of the first, which passed too, were not kept); the tests of `zganda-kit` and `zganda-app` listed there and at `0e591c0` with `cargo nextest list` | 1,159 tests run, 1,159 passed; nextest's summary 12.24 s, wall time 13.71 s for the recipe. The two crates have 85 tests, where they had 5: the kit and the first core add 80 to the group. The 85 take 1.07 s added together, the slowest, `tests::replay::props::any_sequence_replayed_twice_gives_the_same`, 0.10 s |
| 2027-01-01 | Mac17,7, macOS 26.7.3, Apple M5 Max | The core's plants shown again together before the branch lands, on `cc4490c`, one at a time, with `cargo nextest run --locked --no-fail-fast` on the crate: a resolved request's entry left in `Pending::event` and nothing called; the kit's test view model comparing `label` with itself; `ViewModel::changes` comparing `phase` with itself; `PartialEq` left out of the bounds of `App::Event` and `App::Effect` (`env -u CARGO_ENCODED_RUSTFLAGS`, `--profile slow -E 'binary(slow)'`); `select` leaving out the close of the old message view; `update` taking a view's identifier from a `static` counter (`-E 'test(/^tests::replay::/)'`) | All six failed: 7 of 47 tests (the model test and six table tests); the comparison's property; that of the view model and the model test; `what_is_not_plain_data_does_not_cross`, two cases compiling and the third without the `PartialEq` error; four tests of `update` (three table tests and the model test); both replay tests. Each reverted, and the regression files the properties wrote deleted |
| 2027-01-01 | `just ci`: Mac17,7, macOS 26.7.3, Apple M5 Max. The rest: the Linux amd64 desktop, AMD Ryzen 9 7940HS, the recipes inside KDE's Flatpak SDK and `just live` beside Docker | The core's closing series on `afdd993`, the checkout clean: `fish -c 'just ci'`; `mise exec -- just in-platform test-slow`; `just servers-up`, `just servers-million` and `just live`; `just in-platform snapshots`; `just in-platform mutation main` | Each exit 0. `ci`: 1,159 tests passed, 168 s, after a first run that `qmllint` failed on a stale type description in `target/`. Slow group: 131 of 131 passed, 1,184 s, then the five fuzz targets for 60 s each, nothing found. Live tier: 192 s, every check `ok`. Snapshots: 1,210 of 1,210 passed. Mutation: `82 mutants`, 30 caught, 0 missed, 52 unviable, no timeout |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in `crates/runtime/src/session.rs`: `Runtime::end` closes the store before it joins the core's thread; `mise exec -- cargo nextest run --locked --no-fail-fast -p zganda-runtime --lib` | Failed, with the retry: the five tests of `session` that stop a runtime, `start_then_stop_keeps_the_order_and_leaves_nothing` and `stop_keeps_the_order_whatever_is_in_flight` among them: the calls end `StoreClosed, ShellDropped, ReaderDropped` where `ShellDropped, ReaderDropped, StoreClosed` is right. Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects in `crates/runtime/src/inbox.rs`, one at a time, the same command: (a) the inbox made with `sync_channel(1)`, so that a send waits; (b) a dropped sender does not wake the receiver | (a) failed `session::tests::a_sender_never_waits` alone, with `deadlock! blocked tasks:` naming the test's thread, `zganda-lookup` and `zganda-core`; (b) failed `inbox::tests::take_gives_none_once_every_sender_is_gone` alone, with `deadlock!`. Both reverted |
| 2027-01-02 | OrbStack `zganda-linux` on Mac17,7 | Plant (the check that no thread is left finds one): in `crates/runtime/tests/integration/start.rs`, on a copy of the tree, the last `assert_no_thread_left()` moved above the `stop` before it; `mise exec -- cargo nextest run --locked --features zganda-runtime/testing -p zganda-runtime --retries 0 -E "test(nothing_is_left)"` | Passed unplanted. Planted, failed: `threads are left: ["zganda-store-wr\n", "zganda-store-vi\n", "zganda-lookup\n", "zganda-core\n"]` |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defects on `c874506` with the models attached again and rows that may be damaged added, one at a time, `cargo nextest run --locked --features zganda-shell/testing -p zganda-shell --test item_models --no-fail-fast`: (a) in `model/message_list.rs`, `send_request` queues no call that offers a refused request again, with `-E 'test(a_refused_request)'`; (b) in `model/convert.rs`, `list_arrival` turns a `Changed` into no rows, with `-E 'test(convert::)'` | Each failed on both tries: (a) `tester::message_list::a_refused_request_is_offered_again`, one refusal where two were expected; (b) `convert::a_list_s_diff_and_rows_pass_unchanged`, "a diff stays a diff". Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in `crates/shell/src/objects/apply.rs`: a window's `mailboxesFailure` is written without `write_if_differs` and its signal always emitted; `cargo nextest run --locked --features zganda-shell/testing -p zganda-shell --test item_models --retries 0 --no-fail-fast -E 'test(shell::)'` | Failed: `shell::signals::an_equal_failure_emits_nothing` (one emission where none was due) and `shell::signals::a_change_list_applied_twice_emits_each_signal_once` (two where one was due). The other seven passed. Reverted; all nine pass |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted defect in `crates/shell/src/model/message_list.rs`: a refused request is never offered again; `cargo nextest run --locked --features zganda-shell/testing -p zganda-shell --profile slow --no-fail-fast -E 'binary(slow) and test(a_refused_request)'` | Failed on both tries: `qml::tst_window::Window::test_a_refused_request_arrives_once_the_views_are_let_go`, the last row never loaded once the views were let go. Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max, in use by other work: load average 11 to 22 | planted defect in `crates/shell/src/objects/apply.rs`: `apply` sleeps 20 ms before it applies the changes; `qml::tst_million::test_opening` run by itself against a release `zganda-test-qml`, three times planted, three times restored, and on three fresh copies of the restored binary | Planted, failed all three times: twice on the later window, held 27.8 and 32.5 ms where no turn may pass 16 ms, and once on the first window, 163.6 ms where 150 ms is the limit. Restored, passed all three times (first window 122.2, 111.8, 100.9 ms; later 6.0, 8.5, 5.8 ms), as did the fresh copies (114.9, 115.7, 112.9 ms) |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plants in `tst_window.qml`, whose `failOnWarning` lets one text of Qt's pass: three functions that each `console.warn` one line, `DelegateModel::cancel: index out range 3 0`, `another warning`, and the first with ` and more` after it; `cargo nextest run` of `qml::tst_window`, slow profile, no retry | The first passed; the other two failed, `Received a warning that resulted in a failure`, naming the line (17 of 19 passed, exit 100). Removed |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max, on mains power, in use by other work: 1-minute load average 50 to 48 over `just bench`, with a peak of 90, 48 to 35 over `just measure-lists`, 41 over the run alone; the instruction counts in `zganda-linux` | `mise exec -- just bench` on the host and in `zganda-linux` (in the KDE SDK), and `mise exec -- just measure-lists` at `QT_SCALE_FACTOR` 1, 1.5 and 2, at `a7b805d`, clean tree; then at scale 1 `zganda-test-qml Measure::test_12_switch_to_a_million` alone | Records `benchmarks/2027-01-01-a7b805d-linux-aarch64.json`, `-macos-arm64.json` and `-macos-arm64-lists-scale-{1,1.5,2}.json` (dated in UTC). `changed_whole_list_of_a_million`: 6.24 ms on the host, 3.15 ms and 45,304,080 instructions in `zganda-linux`. The switch to a million rows held the loop 5.5 ms at scale 1.5 and 5.2 ms at scale 2; at scale 1 the full run failed, 29.1 ms against 16, which its record holds, and the run alone passed, 12.8 ms |
| 2027-01-02 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM `zganda-linux`, in the KDE SDK 6.12 | `cargo bench --locked -p zganda-bench --bench models_instructions` on `a7b805d` with the hard limit of `change_whole` added (50,000,000); then with the limit set to 40,000,000 | Passed: 44,458,895 instructions, `7 without regressions; 0 regressed`. With 40,000,000 it failed, exit 3: `44464170 exceeds limit of 40000000 by 4464170`, `1 regressed`. Restored |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max, in use by other work: load average 38 before the run, 31 after | The tests of each group, by `cargo nextest list` with the gate's features, profiles `default` and `slow`; `mise exec -- just test` | Fast 1,209 tests, slow 148, where `afdd993` had 1,159 and 131. `just test`: 1209 passed, 4 skipped, 12.8 s in nextest. The slow group was not run whole |
| 2027-01-02 | Linux amd64 desktop: AMD Ryzen 9 7940HS, a monitor at 2x, idle: load average 0.5 to 1.2 | `just measure-lists` at `QT_SCALE_FACTOR` 1, 1.5 and 2 on `7fb397c`, which are pixel ratios 2, 3 and 4; `just bench` on `762b348` | `just measure-lists`: 15 passed at each scale; records `benchmarks/2027-01-02-7fb397c-linux-x86_64-lists-scale-{1,1.5,2}.json`. `just bench`: every wall time was taken, and the recipe then stopped at the instruction limits, 4 of 7 over, which are set for `zganda-linux` on arm64, so it left no record. `changed_whole_list_of_a_million` 3.03 ms, `lookup_hit` 7.54 ns, `lookup_miss` 800.65 ns, `answer_batch_of_64` 4.79 µs, `drain_slice_of_64_diffs` 5.03 ms, `commit/unforced` 39.7 µs, `commit/forced` 20.6 µs, the views' `compare` group 77 to 132 ms |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max, in use by other work: load average 75 | planted defect in `crates/shell/src/objects/apply.rs` with a window's opening held to 150 ms: `apply` sleeps 20 ms before it applies the changes; `qml::tst_million::test_switch_to_a_million` by itself against a release `zganda-test-qml` | Planted, failed: a turn of 113.4 ms where 16 ms is the limit. Before the plant 10.2 and 12.1 ms. `test_opening` no longer shows this defect, and this test takes its place |
| 2027-01-02 | `just ci`: Mac17,7, macOS 26.7.3, Apple M5 Max. `just live`: the Linux amd64 desktop, AMD Ryzen 9 7940HS | The closing runs of the runtime and the window's objects on `762b348`: nine planted defects, one at a time (a new `Effect`, a new list definition, a diff turned into no rows, a failure written without the comparison, the store closed before the core's thread is joined, a refused request not offered again, an inbox with a bound, the 20 ms sleep above, a forbidden dependency); `fish -c 'just ci'`; `just live` | Each defect failed its build, its test or `just deny`. `ci`: exit 0, 1,210 tests passed, 4 skipped. Live tier: 198 s, every check `ok` |
| 2027-01-02 | Linux amd64 desktop, AMD Ryzen 9 7940HS, idle | The slow group on `392a4db`, inside KDE's Flatpak SDK, without stopping at a failure | 150 of 151 passed, 1,214 s. `test_switch_to_a_million` failed, held 17.4 and 16.4 ms where 16 ms was the limit; the limit of a switch is 50 ms since, and the planted 20 ms sleep holds it 113.4 ms |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (the log file is the user's alone): the call that sets the mode taken out of `appending` in `crates/runtime/src/log.rs`; `cargo nextest run -p zganda-runtime -E 'test(both_files_are)'` | Failed: `the file once created`, 420 where 384 is right, which are the modes 0644 and 0600. Reverted |
| 2027-01-02 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (a failure is shown with its code): `StartWindow.qml` given the hint alone, without the code's name; `cargo nextest run --profile slow -E 'test(test_each_start_failure)'` with the gate's features | Failed in each of the six rows, as `Install that version.` where `Install that version. [DataTooNew]` is right. Reverted |
| 2027-01-03 | Mac17,7, macOS 26.7.3, Apple M5 Max | Plant (a failed pane is shown with its code): `PaneState.qml` given the hint alone, without the code's name; `cargo nextest run --profile slow -E 'test(/^qml::tst_frame::Frame::test_a_failed_list/)'` | `test_a_failed_list_shows_heading_hint_code_and_reconnect` failed on all ten rows (actual "", expected "[ListUnreadable]"). The line was restored |
