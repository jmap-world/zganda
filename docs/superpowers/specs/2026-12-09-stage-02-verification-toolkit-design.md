# Stage 2: Verification toolkit

**Status:** approved on 2026-12-09. Names of crates, files and recipes are provisional.

This document designs stage 2 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.2 there). Stage 1 chose the test tools and wrote down how they are used. Stage 2 builds, on
those tools, the mechanisms every later stage relies on, and shows each one catching a defect of
the kind it exists for. It adds no mail behaviour.

Three documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§6 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 2" below is rule 2 of its §4.
- [`docs/TESTING.md`](../../TESTING.md) and [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md), which
  stage 1 wrote and this stage extends.

The research behind every choice is in
[`docs/superpowers/research/stage-02/`](../research/stage-02/): six reports, each with the field
of candidates, what a trial build said, and what was not measured.

## 1. Intent

Sixty-five stages follow this one, and each closes on evidence: a property, a fuzz run, a
measured budget, a golden output. If each stage built its own way of producing that evidence, the
ways would differ, and a failure of the method would be mistaken for a failure of the code. Stage
2 builds each mechanism once, proves it on a planted defect, and writes down how a later stage
uses it.

Most of the stage is the tools stage 1 chose, given recipes, groups and workflows. Three parts
are new code: a test-support crate that later stages' tests share, a generator of synthetic mail
that three later stages build on, and a check of that generator's output by a mail parser from
outside Rust.

## 2. Goals, non-goals and anti-goals

### Goals

- **Two test groups that mean what rule 17 says.** The fast group covers everything and stays
  fast. The slow group holds whatever takes long: properties at a large case count, a bounded
  fuzz run of every target, the check by a foreign parser, compile-fail cases, interface tests.
- **A fuzzing loop that closes:** a recipe, an on-request workflow, a corpus and a set of past
  crashes kept in the repository, and a replay of both as plain tests in the fast group.
- **A test-support crate** holding what several crates' tests share, so that no later stage
  writes its own.
- **Golden-file comparison** for text a person reads and for bytes that must be exact.
- **A deterministic generator of synthetic mail,** structured and well-formed, up to a million
  messages, each as raw bytes and as the record it was made from.
- **An independent check of generated mail** by a parser that shares no code with the libraries
  this project builds on.
- **Measurements that can be compared:** a benchmark record that carries its machine, and
  coverage and mutation runs a person can read at a stage's end and week by week.

### Non-goals

- **No controllable clock.** The clock is a port, and stage 14 builds the port, its system
  implementation, its fake and their contract suite beside the engine that reads them (§7).
- **No mechanism on the Qt side.** Qt's model tester and the stall detector are stage 6's; the
  interface checks are stage 12's.
- **No malformed mail.** The generator makes well-formed mail only. Broken mail is the subject of
  stage 21's corpus and fuzz targets.
- **No use of the generator by a server or a store.** Seeding a server and writing a Maildir are
  stage 3's; loading a database from the records is stage 7's.
- **No gate on a percentage.** Coverage and mutation stay measurements (`docs/TESTING.md`,
  rule 16).

### Anti-goals

- **A mechanism that has not been seen to fail.** Each is shown catching a planted defect on the
  branch's last commit (rule 5).
- **A helper with no user in sight.** The test-support crate holds what this stage uses and what
  a named later stage will certainly use, and nothing else.
- **A hand-written part an established tool does well** (rule 3). §6 says, for each thing
  written here, which tools were tried and why none served.
- **A check that depends on the thing it checks.** The generator is checked by parsers that share
  no code with the library that builds its bytes.
- **A slow group that hides what the fast group should cover.** Every behaviour a slow test
  checks is named in §15 with what the fast group covers in its place.

## 3. Decisions

"Developer" marks what the developer decided on 2026-12-09, one question at a time. "Proposed"
marks a call of this document, open to correction.

| Topic | Decision | By |
| --- | --- | --- |
| Shape of the stage | A test-support framework built with judgement: a shared crate, a record of benchmarks, established tools adopted where they exist (§4) | Developer |
| The generator's mail | Structured and well-formed: plain text, multipart with HTML, attachments, encoded headers in several scripts, base64 and quoted-printable, reply threads, mailboxes and keywords. The record lists each message's parts | Developer |
| The clock | Built in stage 14 with its port, not here | Developer |
| Fuzzing | On Linux only. Each tool runs once, where it runs best | Developer |
| Test groups | As rule 17 states them: implementing and reviewing agents run the fast group and the tests they touched; one agent runs everything at the stage's end | Developer |
| The builder of the generator's bytes | `mail-builder`, with `encodify` named directly so that the generator encodes each part itself and the record states the encoding exactly | Developer |
| Sampling | `rand` with default features off, over `rand_pcg` | Developer |
| The check in the fast group | `mailparse`, a Rust parser that shares no code with `mail-builder` | Developer |
| The check from outside Rust | MimeKit, run as a separate program in the slow group; test-only, never part of the application. No FFI | Developer |
| The C# of that program | The compiler, analyser and formatter settings of the developer's .NET project, and modern idiomatic C# 15 | Developer |
| Snapshot tooling | `cargo-insta` as a pinned, on-demand tool; not in the gate | Developer |
| The repository's check scripts | The stage extends three of the four: `mirror` learns the new recipe and workflows, `suppressions` the C# forms, `versions` the .NET pin | Developer |
| Showing a new workflow before the merge | Each new workflow also runs on a pull request that changes its own file | Developer |
| The register's rules | `serde` and `serde_json` may be used in the test-support crate, and its `[dependencies]` may hold testing libraries | Developer |
| Where the corpus replay lives | Beside each parser, in its own crate's tests, through the test-support crate | Proposed |
| Byte-exact golden files | `insta`'s binary snapshots; no second snapshot tool | Proposed |
| Benchmark records | One small file per run, written by a script under `tools/`, committed when a stage owes a measurement | Proposed |
| Which machine a budget is measured on | Wall time on the macOS host on mains power; instruction counts on Linux | Proposed |
| What enforces a budget | `gungraun`'s own limit on the instruction count, written in the benchmark. No script of ours fails a run | Proposed |
| Where the fuzzer writes | Never into a tracked directory; a person moves what is worth keeping | Proposed |
| Where the check by MimeKit lives | In the test-support crate's own slow tests, so that the generator depends on nothing of ours, in tests either | Proposed |
| Mutation at a stage's end | Run on the code the stage changed; the survivors are read before the push | Proposed |
| The scheduled run | Weekly, on Linux, printing what changed since the previous run | Proposed |
| The slow group's case count | 10,000 cases a property, which a caller may raise | Proposed |
| The C# in the gate | Built with its analysers and formatter by a recipe of `just ci`, once, in the repository checks | Proposed |
| The generator's default size | A mean near 4 KB a message, so that a million is about 4 GB; a heavier mix is a value a caller passes | Proposed |

## 4. Approaches considered

| Approach | What it gives | What it costs |
| --- | --- | --- |
| **A. Thin wrap.** Recipes, configuration and two workflows over the decided tools; no shared crate, no record format, no history | The least code of our own | Later stages get conventions, not helpers; each would write its own per-file test, its own shared generators and its own way of noting a machine |
| **B. A test-support framework** | One crate for what tests share; a benchmark record with its machine; established tools adopted where they exist | More to build now; some of it before its second user exists |
| **C. Two stages:** the generator apart from the rest | Two smaller reviews | One more round of SPEC, PLAN and pull request; golden files lose their first real use, the generator's bytes; stage 3 waits on both |

**Chosen by the developer: B, built with judgement.** A was this document's first proposal and
went too far: it left out helpers that stage 5 will certainly need, and it avoided the library
the MIME stages will most likely adopt for a reason a cheaper safeguard answers. The test for
each part of B is in §2's anti-goals: a user in sight, and no hand-written part where an
established tool serves.

## 5. What the stage delivers

### 5.1 Test groups and properties

A property stays where stage 1 put it and no Rust file changes: no case count and no seed is
written in source (`docs/TESTING.md`, rule 3). Two edits close the gap that rule records.

- **The slow profile reaches the properties.** Its filter in `.config/nextest.toml` becomes the
  `slow` binaries and every test in a module named `props` or `models`, with a longer time limit
  for those two.
- **The slow recipe sets the count.** `just test-slow` exports `PROPTEST_CASES`, 10,000 unless
  the caller's environment holds another value. `proptest` reads it in every property and every
  model test, and the environment wins over a count in source. A nextest profile cannot set a
  variable at the pinned version, so the recipe is the place.

The fast group keeps `proptest`'s default of 256 cases. Measured on the two existing tests, in a
debug build on the host: 10,000 cases take under two seconds, 100,000 take about 22 s.

`just test-slow` then runs, in this order: the workspace's binaries built, the foreign oracle
built (§5.6), the slow profile, and on Linux the fuzzer on every target for 60 s each (§5.3). On
macOS it prints that the fuzz run belongs to Linux and does not fail for it.

`slow.yml` runs this recipe on both runners, as it does today. Its jobs therefore install the
.NET SDK, and its Linux job the dated nightly and `cargo-fuzz`. Its check that a run leaves the
working tree as it found it stays, and holds because of where the fuzzer writes (§5.3).

### 5.2 The test-support crate

`zganda-testkit`, in `crates/testkit`: a library that tests use and nothing shipped depends on
(`docs/TESTING.md`, rule 13). It holds three things, each with a user in this stage and a named
one later.

| Module | What it does | First user | Next user |
| --- | --- | --- | --- |
| Files | Turns directories of files into one test per file, named for the file, through `libtest-mimic`. A directory that should hold files and holds none is a failing test, not a silent pass | The corpus replay (§5.3) | Stage 21's corpus of malformed messages; stage 3's recorded exchanges |
| Generators | `proptest` strategies that more than one crate's tests need, each building its value through the constructor the program uses | A strategy for the placeholder count, used from two crates | Stage 5's domain types, which every later crate's tests generate |
| Oracle | Runs the foreign parser on a directory of messages and returns what it saw as typed values (§5.6) | The slow check of generated mail, in this crate's own `tests/slow.rs` | Stages 21 and 22 |

It depends on `zganda-mailgen` and on the crates whose values it generates. Its library is test
code, so `proptest`, `libtest-mimic`, `serde` and `serde_json` are its normal dependencies (§6).

Three facts shape how it is used, each seen on a trial build:

- **A pure crate may call it.** The pure crates ban the standard library's file and environment
  functions in every target. The test-support crate does that reading itself, so a test target in
  `zganda-domain` that calls it draws no lint. This is what `insta` already does for
  `zganda-app`.
- **A crate cannot use the generators for its own types in its unit tests.** The crate that owns
  a type depends on the test-support crate for development, and the test-support crate depends on
  it; Cargo accepts the cycle, but the unit-test build then holds two copies of the owner and
  fails with a type mismatch. Such a property goes in the crate's integration test, in a module
  named `props`, where the slow filter still finds it. Properties that need no shared generator
  stay in the unit tests.
- **`cargo deny` cannot tell a development dependency from a normal one.** Its `wrappers` entry
  for the test-support crate would pass if a shipped crate took it as a normal dependency. The
  `deny` recipe therefore runs a second time over normal dependencies alone, under a
  configuration in which no crate may depend on `zganda-testkit` or on the generator crate.

### 5.3 Fuzzing

**The recipe.** `just fuzz` runs one target or all of them for a given number of seconds
(60 by default) with the address sanitiser, through the dated nightly `mise.toml` pins. It
refuses on macOS, naming the Linux machine. It gives every target its time and fails at the end
if any target found a crash. It does not use cargo-fuzz's `--jobs`: with it a run that found a
crash exits 0.

**Why Linux.** On Linux arm64 the fuzzer ran 1.3 million inputs a second and found, within a
second, the three-byte comparison that the macOS host did not find in ten minutes.

**The files.**

```text
fuzz/corpus/<target>/        seed inputs written by hand and kept discoveries; tracked
fuzz/regressions/<target>/   every input that once crashed, under cargo-fuzz's own name; tracked
fuzz/found/<target>/         what a run discovers; ignored
fuzz/artifacts/ coverage/    written by cargo-fuzz; ignored
```

A run never writes into a tracked directory. libFuzzer saves new inputs to the first directory
it is given and only reads the others, so the recipe gives it `found` first and the tracked
corpus second. `just fuzz-min` is the one command that changes the tracked corpus: it merges
what was found and shrinks the result, and a person reads the difference before committing it.

A crash is kept apart from the corpus because `cmin` deletes a crashing input from the corpus it
shrinks. A crash file's name is a hash of its content, so the same crash found twice is one file.

**The replay.** Each crate with a fuzz target has a test target `tests/corpus.rs` that hands the
target's two directories and its `fuzz_one` to the test-support crate. The replay runs on the
stable toolchain in the fast group, on both platforms: one test per file, about a millisecond
each. A missing or empty corpus fails; a target with no crash yet needs no `regressions`
directory.

**The workflow.** `fuzz.yml`, started by hand, with the target, the seconds (600 by default) and
the sanitiser as inputs, one job on the Linux runner. It also runs, for 60 s a target, on a pull
request that changes the workflow's own file, which is how a new or edited workflow is seen to
work before it merges. It uploads the crashes and the corpus as it
ended. It opens no pull request: a person downloads the files, shrinks them, reads each one and
commits what is worth keeping (rule 10: a corpus holds synthetic material only).

**Promoting a crash.** Copy the file to `fuzz/regressions/<target>/` unchanged, fix the code, and
the fast group replays it from then on. Where the bug is worth a sentence, an example test named
for what it found is added too.

The fuzz crate stays outside the workspace with its own copy of the lint table. Cargo offers no
way to share a lint table with a crate outside the workspace, and making it a member would bring
libFuzzer's licence into the root policy.

### 5.4 Golden files

`insta` stays the one tool, in two forms, and the rule a programmer meets is which to use.

- **Text a person reads** (command-line output, a schema dump, a view's text): a text snapshot,
  as today. `insta` drops carriage returns and trailing whitespace before it compares, so a text
  snapshot cannot tell CRLF from LF.
- **Bytes that must be exact** (a generated message, a recorded exchange): a binary snapshot,
  which keeps the bytes in a file of their own beside the snapshot's header and compares them
  byte for byte. The file is the real thing: a `.eml` golden opens in any mail program.

What goes with them:

- **Git must not rewrite the bytes.** The repository's `.gitattributes` normalises line endings,
  which turns a CRLF golden into LF at its first commit. The binary snapshots' files are marked
  `-text`, which stops the rewriting and keeps `git diff` readable.
- **Reading a failure.** A failing binary snapshot names two files and shows no difference;
  `git diff --no-index` on the two shows it.
- **`cargo-insta`** accepts and reviews pending snapshots, which for a binary snapshot are two
  files each, and finds snapshot files no test refers to. `just snapshots` runs that check over
  both groups; it runs at a stage's end. It cannot replace the gate's test line, because it does
  not take the gate's Cargo flags.

### 5.5 The generator of synthetic mail

`zganda-mailgen`, in `crates/mailgen`: a library that depends on no crate of ours. Its whole
surface is one pure function of a seed, a mix and an index.

```rust
let corpus = Corpus::new(seed, Mix::default());
let made = corpus.message(index);   // any index, in any order; no state is kept
made.bytes    // RFC 5322 and MIME, CRLF line ends
made.record   // plain values: what the bytes were made from
```

**The record** holds the sender, the recipients, the decoded subject, the date, the
`Message-ID`, `In-Reply-To` and `References`, the mailbox, the keywords, the size in octets, and
the tree of parts: for each part its content type, and for a leaf its character set, transfer
encoding, file name and decoded length. Each leaf's decoded bytes come with the message, apart
from the record, so that a caller who keeps a million records keeps no bodies.

**The mail** is a seeded mix: plain text; `multipart/alternative` with HTML; `multipart/mixed`
with one to three attachments; subjects and names in seven scripts (Latin, Latin with
diacritics, Cyrillic, Arabic, Hebrew, Chinese, Japanese), so that RFC 2047 words and RFC 2231
file names occur throughout; 7bit, quoted-printable and base64 bodies in proportions the mix
sets; reply threads up to twelve deep; several mailboxes and the common keywords. Every line is
within the limits RFC 5322 sets. Addresses use the reserved domains of RFC 2606, so nothing
routes.

**How it is made.**

- **Any message alone.** Message `i` draws from a `rand_pcg` generator seeded from the seed and
  `i`, so it is made without the messages before it. A reply finds its parent by a pure function
  of the same kind, and its `References` by walking that chain.
- **Whole numbers only.** Ranges and weighted choices come from `rand` with default features
  off; no floating-point arithmetic from the platform decides a byte.
- **Nothing from the machine.** Every date, `Message-ID` and multipart boundary is supplied to
  `mail-builder`, which would otherwise read the clock and the host name.
- **The generator encodes each body itself,** with `encodify`, and tells `mail-builder` the part
  is already encoded. The record's transfer encoding is then exact by construction, and the mix
  controls the proportions. Left to itself the library chooses by a private rule that a release
  may change.
- **The words are its own:** short word and name lists written for the crate, one per script.
  The one crate that offers such data lacks Cyrillic and Hebrew, and its output changes whenever
  its tables do.
- **A mix is a value.** `Mix::default()` gives a mean near 4 KB a message. A later stage that
  needs heavy attachments passes another mix; the default's bytes do not change.

**What keeps it honest.**

- **A pinned output.** A binary snapshot of the first messages of a known seed, and a text
  snapshot of their records. An update of `rand`, `rand_pcg` or `mail-builder` that changes a
  byte fails here, and the goldens are then regenerated on purpose (`Security_Primitives.md`,
  rule 7).
- **`mailparse` in the fast group:** over a few hundred messages, each part's type as that parser
  reads it equals the record, and each leaf's bytes as it decodes them equal the bytes the
  generator encoded.
- **Checks of our own in the fast group** for what no parser was seen to catch: no line over 78
  octets, no bare line feed, no encoded word cut inside a character.
- **Properties:** a message made alone equals the same index of a longer run; the same seed
  gives the same bytes; a reply's parent has a lower index.
- **MimeKit in the slow group** (§5.6), over 20,000 messages.
- **A million in the slow group:** generated in memory and never written to disk, each message
  put through the checks of our own, and every `Message-ID` seen once.

Measured on a prototype, in a release build on the host: 100,000 messages in about half a
second, with the same digest on two macOS runs and on Linux arm64.

**Left out on purpose,** each for the stage that needs it: legacy character sets, dates outside
UTC, `message/rfc822` and `multipart/related`, internationalised addresses, list headers, and
attachments that are real documents (the bytes are random, so a store that compresses will look
worse than on real mail).

### 5.6 The check from outside Rust

`mail-builder` and `mail-parser` have one author and share a codec. Stalwart, the reference
server, comes from the same organisation and depends on both, and `mail-parser` is the likeliest
choice for stage 21. A defect in that shared code could be written by the generator, accepted by
the server and read back by our parser with every test passing. One check therefore comes from
outside that family.

**MimeKit,** as a small C# console program in `oracle/`. It reads every `.eml` file of a
directory and prints one JSON line per message: the decoded subject, addresses, date and message
identifiers, the tree of parts with each leaf's character set, transfer encoding, file name and
decoded length, and the list of compliance violations MimeKit's own parser reports, each with its
name and severity. It decides nothing; what "equal"
means stays in Rust.

**The slow test** is the test-support crate's, which owns the runner; the generator itself then
depends on no crate of ours, in its tests either. It writes 20,000 messages to a temporary
directory, runs the program once, and compares each line with the record. A difference fails
naming the message's index; a violation of major or critical severity fails naming the
violation.

**Why MimeKit.** It was the only candidate that reports defects: of 23 planted, it named 15,
where Go's standard library and Python's strict policy each caught four or five, and Dovecot and
a JavaScript parser none. On 10,000 generated messages it agreed with the record in every field,
in under a second. It also serves two later stages unchanged: stage 21 as the reference for how
broken mail is read, and stage 22, which closes on an independent validator.

**Why a separate program and not FFI.** A linked C or C++ parser would bring `unsafe` into a
crate that forbids it and a native build to every platform, and a cross-check gains nothing from
running in-process.

**Its configuration** is the developer's .NET project's, adopted: C# 15 pinned, nullable
reference types, warnings as errors, the `latest-all` analysis level with code style enforced in
the build, the same analyser packages, CSharpier checked in the build, central package versions,
a locked restore with content hashes, package sources mapped to nuget.org alone, the NuGet
audit, and the ban on opting out of nullable checking or silencing a rule in source. Left out,
each with its reason in `docs/ANALYZER-CONFIG.md`: the public-API lock (a program has no public
surface), the Native AOT checks and runtime identifiers (it is never published), the layer
guards (one project), and the ban on `Console` (printing is its job).

**In the gate.** `just oracle` restores in locked mode and builds the program with every
analyser and the formatter check; it is one of `just ci`'s repository checks and runs once. The
.NET SDK is pinned in `mise.toml` and repeated in `oracle/global.json`. Only the jobs that build
the program install the SDK.

**The repository's checks** are extended by the stage, as the developer decided, and each new
check is shown failing (§14):

- `mirror` knows the `oracle` recipe as one of the repository checks, and holds `fuzz.yml` and
  `measure.yml` to their recipes as it holds `slow.yml`;
- `suppressions` refuses the forms C# has for silencing a rule: a warning pragma, a suppression
  attribute, and a directive that turns nullable checking off;
- `versions` holds the SDK version in `oracle/global.json` equal to the one in `mise.toml`.

### 5.7 Benchmarks and their records

Neither `criterion` nor `gungraun` records anything about the machine, and no tool was found
that does (§6). One script of ours joins the two.

- **`just bench`** runs the benchmarks the machine can run (wall times everywhere, instruction
  counts on Linux) and writes one record: the machine (model, chip, memory, cores by kind,
  operating system, whether it is virtual, the power source), the toolchain (`rustc`, and on
  Linux Valgrind), the commit and whether the tree was clean, and each result with its unit and
  bounds, read from the files the tools write.
- **Where a record lives.** Under `target/` by default. A stage that owes a measurement writes
  it into `benchmarks/` and commits it; that is what "recorded with the hardware it was taken
  on" (rule 7) means from this stage on.
- **Comparing.** Given an earlier record, the script prints each result beside the earlier one,
  and says so when the two machines or toolchains differ. It informs and fails nothing.
- **A budget is `gungraun`'s own limit.** A function with a budget carries, in its benchmark, an
  absolute limit on its instruction count (`Callgrind::hard_limits`, present at the pinned
  version), and `gungraun` fails the run when the count passes it. Nothing has to be kept
  between runs, and no script of ours enforces anything. A wall time never fails a run.
- **No private fact** is written: no serial number, no host name, no absolute path.
- **The Linux machine cannot name its host's chip.** A record taken there says it is virtual and
  carries the host's description, given by the caller.

**The rule on machines,** for `docs/TESTING.md`: a wall-time budget is measured on the macOS
host, on mains power, with nothing else running. Twelve unchanged runs of one benchmark on that
laptop, on battery and with other builds running, ranged from 5.5 to 11.8 ns, and an unchanged
build was reported as slower. A wall time from a virtual machine or a shared runner is
information. An instruction count repeated exactly from run to run on the trial, and is what a
budget is enforced on.

Larger measurements that later stages take (start-up, memory, frame times) write the same
record with their own results; the record's results are a list any tool can add to.

### 5.8 Coverage and mutation

Both stay measurements. The stage gives them recipes, a place in a stage's end, and a weekly
run.

- **`just coverage`** measures what the fast group reaches, and on request what the fast and
  slow groups reach together, and leaves a summary by crate, an `lcov` file and the HTML report
  under `target/`. The difference between the two figures names code that only slow tests
  reach, which is the umbrella's anti-goal made visible: 81% against 95% of lines on the trial.
  The crates that link Qt are measured where the KDE prefix exists.
- **`just mutation`** runs `cargo-mutants` over the crates that link no Qt, with the fast group.
  It does not use the gate's Cargo flags: with warnings denied every mutant fails to build and
  the run still exits 0. It uses a nextest profile of its own, without the retry that would run
  each caught mutant's tests twice. A missed mutant is a result and the recipe succeeds; a tool
  that could not run is a failure.
- **At a stage's end** mutation runs on the lines the stage changed (`cargo-mutants`' own
  option for a diff), and the agent closing the stage reads each survivor: it is killed by a
  test, or named in the pull request with why it stands.
- **`measure.yml`,** weekly, on request, and on a pull request that changes the workflow's own
  file: one job on the Linux runner, which runs both and writes each tool's summary to the
  run's page, with what changed since the previous run's artifact.
  It fails only when a tool cannot run. Nothing is committed, posted or sent to another service.

`#[mutants::skip]` is not used: it is a suppression in source and a dependency. Code that should
not be mutated is named in `cargo-mutants`' configuration file, with its reason.

### 5.9 Where each thing runs

| Mechanism | Group | Platform | Run by |
| --- | --- | --- | --- |
| Properties and model tests, 256 cases | fast | both | `just test` |
| Corpus and crash replay | fast | both | `just test` |
| The generator's pinned output, `mailparse` check and own checks | fast | both | `just test` |
| The C# program's build, analysers and format | gate | one runner | `just oracle` |
| Properties and model tests, 10,000 cases | slow | both | `just test-slow` |
| MimeKit over 20,000 messages | slow | both | `just test-slow` |
| A million messages generated and checked | slow | both | `just test-slow` |
| The fuzzer, 60 s a target | slow | Linux | `just test-slow`, `just fuzz` |
| Longer fuzz runs | on request | Linux runner | `fuzz.yml` |
| Orphaned snapshots | a stage's end | host | `just snapshots` |
| Mutation of the stage's changes | a stage's end | host | `just mutation` |
| Wall-time benchmarks | a stage's end, when it owes one | macOS host | `just bench` |
| Instruction counts | a stage's end, when it owes one | Linux | `just bench` |
| Coverage and mutation of everything | weekly | Linux runner | `measure.yml` |

### 5.10 Documents

- **`docs/TESTING.md`** is rewritten in place where this stage changes it: the kinds of test gain
  the per-file test, the byte-exact snapshot and the foreign oracle; rule 3 loses its gap; rule 9
  names the corpus and the crashes; rule 12 names the test targets a crate may have; rule 13
  names the test-support crate and its limit; rule 16 says when each measurement is taken; the
  commands become recipes; the rule on machines is added; the verification log gains this
  stage's rows.
- **`docs/DEPENDENCIES.md`** gains a row for each library and tool of §6 with its claims for
  x64 Linux and Windows, and the two changes to its own rules that §6 states.
- **`mise.toml`'s comment** on tools installed at first use is rewritten: three workflows now use
  them, and the gate still uses none.
- **`docs/ANALYZER-CONFIG.md`** gains the C# configuration: decisions, versions, files, what is
  left out and why, and its verification log.
- **`docs/STANDARDS.md`, `docs/PLATFORMS.md`, `docs/REGISTER.md`:** §8, §13, §12.
- **The skill `opening-and-closing-stages`** gains the closing checks of §5.9: the Linux fuzz
  run, the survivors read, the orphaned snapshots, and the record committed where one is owed.

## 6. Survey, and what is adopted or written

Rule 3: the survey came first, and the developer approved each dependency on its own. Versions
are those judged; each is taken at the version current when it is added.

### Adopted in this stage

| Library or tool | Version judged | Where | For | Rejected beside it |
| --- | --- | --- | --- | --- |
| `mail-builder` | 2.0.1 | `zganda-mailgen` | Building each message's bytes | `lettre`: 33 crates and several output quirks. A writer of our own on `email-encoding`: writes what a library does |
| `encodify` | 1.0.3 | `zganda-mailgen` | Encoding bodies, so the record is exact | Letting the library choose by a private rule |
| `rand` | 0.10.4, no default features | `zganda-mailgen` | Ranges and weighted choices | `rand_distr`, which can switch to the platform's maths unseen |
| `mailparse` | 0.19.0 | `zganda-mailgen`, development only | The independent check in the fast group | `mail-parser`: shares the builder's codec |
| MimeKit | 5.0.0 | `oracle/` | The check from outside Rust | Go's standard library: no list of defects. Python's `email`: its usual way of loading corrupted decoded lengths. GMime by FFI: `unsafe`, and a binding last released in 2021. Dovecot's parser: encoded sizes only; it belongs with stage 3 |
| The .NET SDK | 11.0.100 | `mise.toml` | Building and running the oracle | |
| The .NET project's analyser packages and CSharpier | as that project pins them | `oracle/` | The C# configuration | |
| `cargo-insta` | the release matching the locked `insta` | `mise.toml`, on demand | Accepting snapshots; orphaned snapshots | The manual flow alone |

`mailparse` brings the licences `0BSD` and `BSD-3-Clause`, which join `deny.toml` and `LICENSES/`.

### Decided in stage 1, first used here

| Library | Used by | What `docs/DEPENDENCIES.md` says its first user adds |
| --- | --- | --- |
| `rand_pcg`, `rand_core` | `zganda-mailgen` | The pinned output of §5.5, shown failing when the pinned value is changed; the second `rand_pcg` beside the one `shuttle` brings, put to the developer with its dependency path |
| `serde`, `serde_json` | `zganda-testkit`, for the oracle's lines | Nothing in the pure crates' manifests, shown by a planted dependency; `serde_json` at 1.0.157 or later |
| `libtest-mimic`, `proptest` | `zganda-testkit`, as normal dependencies | Nothing further |
| `tempfile` | `zganda-testkit`'s slow test | Nothing further |

Two of the register's own rules change with the test-support crate; the developer approved
both:

- **Where `serde` and `serde_json` may be used** gains the test-support crate. The register
  names the crates with a wire or a stored form; the oracle's lines are such a form, read by
  tests only.
- **"No testing crate enters a `[dependencies]` table but the fuzz crate's"** gains the
  test-support crate, whose library is itself test code. No shipped crate may depend on it
  (§5.2), so the sentence's purpose holds.

### Written here, and why no existing tool serves

| Part | What was tried |
| --- | --- |
| The generator | No tool makes a seeded, structured, recorded corpus at this size. Dovecot's ImapTest makes random bytes; Thunderbird's generator is JavaScript inside Thunderbird and Latin only; the one good synthetic corpus is 11,637 fixed messages |
| The generator's word lists | `fake` has no Cyrillic or Hebrew and changes its output with its data; `lipsum` is Latin only and cannot take a caller's generator |
| The per-file test, about 45 lines on `libtest-mimic` | `datatest-stable` fixes the test function's signature: the form that hands over the bytes draws two lints for a function that cannot fail, and the form that hands over a path makes the test read the file itself, which a pure crate may not; it adds five crates and has had no release in a year. `rstest` does not see a file added after the build; `dir-test` cannot compile a file that is not UTF-8 |
| The benchmark record script | Neither benchmark tool records the machine. Bencher needs a server and records a testbed's name only; `cargo-criterion` has had no release since 2021 and `criterion` refuses baselines under it; `sysinfo` is 48 packages for what five commands print |
| The oracle program, about 120 lines | It is the glue between MimeKit and the test |
| The weekly summary's difference | The tools print a run; none compares two |

### Not adopted

`goldenfile` (a second snapshot tool, for a readable difference `git diff` already gives);
`datatest-stable`, `rstest` and `dir-test` (above); Bencher, CodSpeed and
`github-action-benchmark` (a server, an outside service, and whole-nanosecond rounding);
Codecov and Coveralls (outside services); `qoverage` and `qmutant` (§12).

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Rule 4: proposed here, and made in place with this document's approval.

**What the stage realises.** It owns no row of §17's table. It builds the mechanisms four rows
rest on, which the stages that own those rows then use: the property tests of "The law of
views"; the fuzzing of "Parsers are total"; the model tests of "The engine converges", whose
clock stage 14 adds; and, for "The GUI thread never waits", the benchmark records and the mail
of the million-message fixture. It also realises §17's paragraph on `docs/TESTING.md`.

**`ARCHITECTURE.md`**

| Section | Change |
| --- | --- |
| §6, the table | Two rows: `zganda-testkit` (what tests share; depends on `zganda-mailgen` and on the crates whose values it generates; no effects beyond reading test files and starting the oracle) and `zganda-mailgen` (the generator of synthetic mail; nothing of ours) |
| §6, the rules | Both crates exist for tests alone: no shipped crate depends on either, which the dependency check enforces over normal dependencies; `zganda-mailgen` depends on no crate of ours, in its tests either, so that it can be an oracle for them |
| §17 | "Parsers are total" adds that every saved input and every past crash is replayed in the fast group. The paragraph on `docs/TESTING.md` says its mechanisms are built in stage 2 |

**The umbrella**

| Where | Change |
| --- | --- |
| §5, row 2 | Owns: the mechanisms for properties, fuzzing, golden files, benchmarks and synthetic mail |
| §6.2 | Rewritten as in Appendix A |
| §6.14 | "The clock and secrets ports" becomes: the clock port with its system implementation, its hand-advanced fake and the contract suite both pass; the secrets port |
| §10 | The .NET project's row adds that its compiler, analyser and formatter settings are adopted for the C# of the test oracle, by the developer's decision at stage 2 |

## 8. Standards

The generator's output obeys these, and `docs/STANDARDS.md` records each against this stage as
"written, never read: the generator's output only".

| Standard | For |
| --- | --- |
| RFC 5322 | Header syntax, dates, message identifiers, the 78 and 998 octet line limits |
| RFC 2045, 2046, 2049 | MIME headers, transfer encodings, multipart and boundaries |
| RFC 2047 | Encoded words in headers |
| RFC 2183, 2231 | `Content-Disposition`, and file names outside ASCII |
| RFC 4648 | base64 |
| RFC 6657 | The `charset` parameter of text parts |
| RFC 2606, 6761 | The reserved domains every address uses |
| RFC 5788, 8621 | The keywords, and the names the record gives a message's fields |
| RFC 8259 | The JSON lines the oracle prints |
| C# 15, as the pinned .NET SDK's compiler implements it | The language of the oracle program |

RFC 2606, 5788, 6657 and 6761 are missing from `references/ref-standards/` and are added to
`references/standards.toml`.

## 9. Interface

None. The stage draws nothing and adds no string a user reads.

## 10. Threats

None is added to a model stage 4 has yet to write. Three facts are left for it:

- **A corpus file is input from outside.** A file the fuzz workflow found is read by a person
  before it is committed, and holds synthetic material only (rule 10).
- **A second package ecosystem.** NuGet packages are restored in locked mode against content
  hashes, from nuget.org alone, with the NuGet audit failing a known-vulnerable package. They
  never reach the application: the oracle is built and run by tests.
- **The oracle reads only what the generator wrote,** in a temporary directory the test made.

## 11. Rule conflicts foreseen, for the developer

Each is brought with its evidence at the checkpoint (§17); none is granted by this document.

1. **Duplicate versions.** `rand_pcg` 0.10 beside the 0.3 that `shuttle` brings is foreseen;
   `mail-builder`'s and `mailparse`'s trees may bring others. Each is reported with its path and
   the narrowest grant.
2. **Oxfmt and NuGet's lock file.** The `fmt-check` recipe formats every JSON file, and NuGet
   writes `packages.lock.json` in its own layout. If the two disagree, the narrowest exclusion
   is that one generated file.
3. **The corpus under the `suppressions` check.** That check reads every tracked text file, and
   a corpus file is text when its bytes are. A fuzzer may one day keep an input that holds a
   form the check refuses. If it happens, the file and the narrowest exclusion are reported.
4. **C# rules a console program cannot meet,** if the adopted analysers have any beyond those
   named in §5.6.
5. **`insta` calls binary snapshots experimental.** Their layout did not change in its last
   three releases. If a release changes it, the goldens are regenerated.
6. **The test-support crate's library has its own tests turned off** in its manifest, as the
   shell's has: otherwise the lint on unused public items in a binary fires on its public
   functions.
7. **`cargo-fuzz` has no locked mode** and may rewrite the fuzz crate's lock file during a run.
8. **`docs/TESTING.md`'s rules 12 and 13 change** (§5.10); the developer approves that document.

## 12. Register

One entry changes. `docs/REGISTER.md` says no free tool measures QML coverage or plants
mutations in QML. Two now have releases, `qoverage` and `qmutant`; neither is published for
macOS arm64 or Linux arm64, and neither was run. The entry is rewritten to say so. No shim file
and no departure from the KDE guidelines is added.

## 13. Platforms

| Thing | macOS arm64 | Linux arm64 | Not yet in the gate |
| --- | --- | --- | --- |
| The fuzzer | Not run | Runs | x64 Linux: libFuzzer's documentation lists it. Windows: cargo-fuzz's README and the Rust Fuzz Book disagree; it would stay on Linux |
| Instruction counts | Cannot run | Run | Valgrind does not run on Windows |
| Wall-time benchmarks | Where a budget is measured | Information | Stage 62 names a Windows reference machine if a budget needs one |
| The machine's description | `sysctl`, `sw_vers`, `pmset` | `lscpu`, `/etc/os-release` | Windows: PowerShell's `Get-CimInstance`, on paper |
| The oracle | Runs | Not yet run; shown at the stage's close | Microsoft publishes the SDK for x64 Linux and for Windows; not run |
| The corpus replay and the generator | Run | Run | Plain Rust; the generator's bytes on x64 are unmeasured and are checked at stage 36 by the pinned output |

What each new dependency says for the platforms not yet in the gate. Both machines tried are
arm64, so nothing below was run; "not read" is checked at the dependency's first use on that
platform, and `docs/DEPENDENCIES.md` carries the result.

| Dependency | x64 Linux | Windows |
| --- | --- | --- |
| `mail-builder` | Its CI runs there | No statement; pure Rust with `unsafe` forbidden, and no platform code with its host-name feature off |
| `encodify` | Runs in `mail-builder`'s CI | Not read; it has `unsafe` code, so it is read before stage 62 |
| `rand`, `rand_pcg`, `rand_core` | Not read | `rand_pcg`'s CI has a Windows job; `rand` not read |
| `mailparse` | Not read | Not read |
| `cargo-insta` | A published binary | A published x64 binary; none for arm64 |
| The .NET SDK, MimeKit, the analysers and CSharpier | The SDK is published for it; the rest is managed code that runs wherever the SDK does | The same |

## 14. Evidence that closes the stage

The umbrella: each mechanism catches a planted defect of the kind it exists for. Shown on the
branch's last commit, each with its command and output in `docs/TESTING.md`'s verification log.

| Mechanism | Planted | Seen |
| --- | --- | --- |
| Properties in two groups | A defect about one input in 2,000 reaches | The fast group passes; `just test-slow` fails, saves the case, and fails again from it |
| The fuzzer | A panic behind a three-byte comparison | Found on Linux within a stated time |
| The crash replay | That crash, promoted | The fast group fails on both platforms, naming the file, until the code is fixed |
| An empty corpus | A target's corpus directory emptied | A failing test, not a pass |
| Where the fuzzer writes | A fuzz run on a clean tree | The tree is still clean |
| Text and byte snapshots | One byte of a generated message changed; a line ending changed | The binary snapshot fails; with `CI` set nothing is written. A fresh clone passes, so git kept the CRLF |
| Orphaned snapshots | A snapshot file no test refers to | `just snapshots` fails naming it |
| The generator's pinned output | One weight of the mix changed | The pinned snapshot fails |
| `mailparse` | A record's decoded length made wrong | The fast group fails naming the message |
| MimeKit | A record's character set made wrong; a header written unfolded at 1,500 octets | The slow test fails, naming the field and the violation |
| The benchmark record and a budget | A loop added to a measured function | On Linux `gungraun` fails the run at the function's limit; on the host the comparison with the earlier record shows the change. Each record names its machine |
| Coverage | A function no test calls | Named as uncovered |
| Mutation | An assertion removed | The mutant survives and is listed; the recipe succeeds |
| The dependency check | A shipped crate takes the test-support crate as a normal dependency | `just deny` fails |
| The C# gate | An unformatted line; an analyser warning; a package outside the lock | `just oracle` fails on each |
| The extended checks | A warning pragma in the C# source; an SDK version in `oracle/global.json` that differs from `mise.toml`; a workflow that no longer runs its recipe | `suppressions`, `versions` and `mirror` each fail |

Also shown: `just ci` on the host and on `zganda-linux`; the whole slow group in one run on the
host, and its Linux part on `zganda-linux`. The two new workflows run on the stage's pull
request, which changes their files; that run is after the push and is CI's evidence, as the
gate's own run there is.

**Budgets measured and recorded,** each with its machine: the fast group's time before and after
the stage, against its limits; the slow group's time at 10,000 cases; the fuzzer's inputs a
second on Linux; the time, the bytes and the peak memory to generate a million messages; the
oracle's time for 20,000; a full mutation run and a coverage run; what the .NET SDK adds to the
repository checks on a runner.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Properties and model tests at 10,000 cases | The same tests at 256 cases |
| MimeKit over 20,000 messages | `mailparse` and our own checks over a few hundred |
| The fuzz run | The replay of every saved input and past crash |
| A million messages generated and checked | The same checks over a few hundred messages, and the properties of §5.5 at small indices and large ones |

Nothing is covered by a slow test alone. Benchmarks, coverage and mutation are measurements,
taken at a stage's end or weekly, and are in neither group.

## 16. Test servers

None. The stage reaches no server; whether a real server accepts the generator's mail is stage
3's evidence.

## 17. What the stage needs from the developer

- **Approval of this document,** and of the changes in §7.
- **One checkpoint,** when every mechanism is built: the conflicts of §11 with their evidence,
  the measured budgets, and the first read of `docs/TESTING.md` as rewritten.
- **Approval of `docs/TESTING.md`** at the end.

## 18. Left to the PLAN

The record's exact fields and file format; the recipes' arguments; the layout of `oracle/` and
of the workflows' steps; the seed files of the first corpus; the mix's exact proportions and
word lists; which properties move to an integration test; the order of work; how each planted
defect of §14 is made and removed; how the Linux part of the slow group is started from the
host.

## Appendix A. The umbrella's §6.2, rewritten

> #### 6.2 Verification toolkit
>
> - **For:** the mechanisms `docs/TESTING.md` designs, built once and proven before the layers
>   rely on them.
> - **Delivers:** on the libraries stage 1 chose:
>   - property-based testing in two groups, few cases in the fast group and many in the slow
>     one;
>   - coverage-guided fuzzing on Linux, with its own recipe and on-request workflow, its corpus
>     and its past crashes kept in the repository and replayed on the stable toolchain in the
>     fast group;
>   - a test-support crate for what several crates' tests share: one test per file of a
>     directory, shared generators, and the runner of the foreign oracle;
>   - golden-file comparison, for text a person reads and for bytes that must be exact;
>   - a deterministic generator of synthetic mail, structured and well-formed, up to a million
>     messages, which depends on no crate of ours: each message as raw bytes and as the plain
>     record of metadata it was made from, so that the store can be loaded before a MIME parser
>     exists and stage 21 has an oracle;
>   - a check of generated mail by a parser from outside Rust, run as a separate program in the
>     slow group, which stages 21 and 22 reuse;
>   - a benchmark harness that records each result with the machine, toolchain and commit it
>     was taken on, and compares two records;
>   - recipes for coverage and mutation, mutation of a stage's own changes at its end, and a
>     scheduled workflow that runs both as measurements.
> - **Assesses:** what each mechanism needs beyond stage 1's tools. Where building a harness
>   shows a choice of stage 1 to be wrong, the change is proposed to the developer and
>   `docs/TESTING.md` is rewritten in place.
> - **Stops at:** the mechanisms and one real use of each. The Qt-side mechanisms belong to
>   stages 6 and 12, and the controllable clock to stage 14.
> - **Closes when:** each mechanism catches a planted defect of the kind it exists for.
