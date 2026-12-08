# Stage 2 research: properties in two groups, and golden-file comparison

Researched on 2026-12-09 on `stage-02-verification-toolkit` at `d8ba537`, with `cargo-nextest`
0.9.152, `proptest` 1.12.0, `proptest-state-machine` 0.9.0 and `insta` 1.49.0 (all as locked or
pinned). Every build ran in a scratch copy of the repository or in a scratch package, never in the
repository. Hardware for every timing: Mac17,7, Apple M5 Max, 18 CPUs, 128 GB, macOS 26.7.3,
Rust 1.100.1. Claims are marked **verified** (a page read, a source file read, a command run today)
or **recalled** (memory, not checked). A claim with no mark is verified by the build in section 4.

## 1. What I would propose

### Properties

The properties stay where they are, in the unit-test modules `props` and `models`. No Rust file
changes and no number appears in Rust: the fast group runs proptest's default of 256 cases, the
slow group exports a larger count.

Two edits make that so:

```toml
# .config/nextest.toml
[profile.slow]
# Whole programs and windows (the `slow` targets) and the properties and models of every crate.
default-filter = "binary(slow) | test(/^(props|models)::/)"
```

```just
# justfile
# Runs the slow group. Properties and models run many more cases than in the fast group.
[env("PROPTEST_CASES", "10000")]
test-slow: _kde-current
    ...
```

Why this works, each step verified in section 4:

- proptest reads `PROPTEST_CASES` itself, in every `proptest!` block and every
  `prop_state_machine!` block, and the environment wins over a `proptest_config` in the block.
- A nextest profile cannot set an environment variable (there is no `env` key; an override cannot
  either). Setup scripts and wrapper scripts can, but both are experimental at 0.9.152 and need
  shell scripts. The recipe is the place: just's `[env(NAME, VALUE)]` attribute (just 1.47 and
  later; the pin is 1.59.0) sets it for the recipe, whatever the caller's shell holds, and works
  the same on every platform.
- The filter `binary(slow) | test(/^(props|models)::/)` selects the two properties and the
  `slow` binary. A command-line `-E` is intersected with a profile's `default-filter`, so the
  widened filter has to be in the profile, or the command needs `--ignore-default-filter`.
- A longer limit for the properties alone is one more table in the profile:

```toml
[[profile.slow.overrides]]
filter = 'test(/^(props|models)::/)'
slow-timeout = { period = "60s", terminate-after = 30 }
```

A planted defect that one input in 50,000 triggers is missed by every fast run (256 cases) and
found by 34 of 40 seeds at 100,000 cases and by 40 of 40 at 1,000,000 (section 4).

The strongest competitor is a separate profile `props` and recipe `test-props` (section 3, shape
c). It costs one recipe more and lets the count rise without making the process-based slow group
slower. It is the developer's choice.

### Golden files

`insta` stays the one tool, in two forms, and the choice between them is a rule a programmer
meets:

- **Text a person reads** (command-line output, SQL schema dumps, a view's text):
  `insta::assert_snapshot!`, as today. insta trims trailing whitespace and newlines and turns
  CRLF into LF before comparing, so such a snapshot cannot tell CRLF from LF.
- **Bytes that must be exact** (generated message bytes, recorded exchanges): 
  `insta::assert_binary_snapshot!(".eml", bytes)`. It writes the bytes to `<name>.snap.eml` beside
  a `<name>.snap` header, compares them byte for byte, and shows no diff when it fails.
- `glob!` over input files needs insta's `glob` feature (adds `globset`, `bstr` and `log`;
  `walkdir` is already in the lock).
- CRLF files need one line in `.gitattributes`, or git rewrites them to LF on the first commit
  (section 4, item 8): `*.snap.* -text`.
- Without `cargo-insta` the flow of `TESTING.md` still works for both forms, except that a binary
  snapshot is two files to move (`X.snap.new` to `X.snap` and `X.snap.new.eml` to `X.snap.eml`),
  or `INSTA_UPDATE=always` once and `git diff` to review.

If the developer wants a readable diff when a byte-exact golden fails, `goldenfile` 1.11.0 is the
one alternative that does it (byte-exact, one file, a text diff through `similar-asserts`), at the
price of six new crates in the lock. I would not add it at stage 2 (section 3).

### Shared generators

A strategy used by one crate's tests lives beside them. A strategy several crates use lives in a
crate of its own (rule 13), with one hard limit: the crate that owns the type cannot use it in its
unit tests. Cargo accepts the dev-dependency cycle, but the unit-test build then sees two copies of
the owner and fails with `expected PlaceholderCount, found zganda_domain::PlaceholderCount`. The
owner's properties over its own public values go in an integration test (`tests/props.rs`), where
the shared crate works, and `deny.toml` must list the new crate as a wrapper of `zganda-domain`.

## 2. The field

Facts for tools not already in `docs/DEPENDENCIES.md` come from crates.io's API read today and
from the sources under `~/.cargo/registry/src/`. "Unsafe" counts are occurrences of the word in
`src/`, comments included. Advisories: `cargo deny check advisories` ran clean on both scratch
graphs on 2026-12-09 (it reads the live RustSec database). "Adds" counts packages new to the
repository's `Cargo.lock`.

### Running a property group (nextest and proptest levers)

| Lever | State at the pinned versions | Verdict |
| --- | --- | --- |
| `PROPTEST_CASES` in the recipe (`[env(...)]`) | Works for nextest and for `cargo test`; stable | Use |
| `[env]` in `.cargo/config.toml` | Works for nextest runs; a shell variable beats it; applies to every run | A default for the fast group, if wanted |
| `--config 'env.PROPTEST_CASES="N"'` on `cargo nextest run` | Works, no rebuild | Usable, longer than a variable |
| nextest profile `env` key | Does not exist: "ignoring unknown configuration key: profile.slow.env" | Not available |
| nextest setup script, writes to `$NEXTEST_ENV` | Works, experimental (`experimental = ["setup-scripts"]`), needs a shell script, Windows needs another form | Reject: experimental, machinery |
| nextest wrapper script | Works, experimental, `env` command, Windows has none | Reject: same |
| `[[profile.X.overrides]]` | Sets priority, retries, flaky-result, threads-required, test-group, slow-timeout, leak-timeout, output, JUnit; no environment | Use for the timeout only |
| nextest `test-group` | Mutual exclusion and rate limits (`max-threads`); `group()` filter works on the command line only | Does not fit |
| nextest `default-filter` per profile | Fits: it is how a profile names its tests | Use |
| tags by attribute (`test-tag` 0.1.6, `pinny-rs`) | Macros that rename a test to contain `:tag:`; nextest sees only the name | Reject: a dependency for what the module name already does |

### Libraries

| Library | Latest, date | Releases in 12 months | Owners | Licence | Unsafe in `src/` | Adds to the lock | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `insta` 1.49.0, features `glob`, `filters` | 2026-10-03 | 11 | mitsuhiko, max-sixty | Apache-2.0 | n/a (decided) | `bstr`, `globset`, `log`, `strip-ansi-escapes`, `vte`; no second version of a crate | Decided. Add `glob` when a first user needs it; `filters` for redacting text |
| `insta` binary snapshots | 1.49.0 | | | | | none | Use for byte-exact |
| `goldenfile` | 1.11.0, 2026-02-25 | 2 | calder | MIT | 0 | `bstr`, `console` 0.15, `encode_unicode`, `similar-asserts` 1.7, `yansi`, `goldenfile` | Byte-exact, one file, readable diff. Not needed beside insta |
| `snapbox` | 1.2.2, 2026-05-26 | 8 | epage, rust-cli maintainers | MIT OR Apache-2.0 | 0 | `bstr`, `content_inspector`, `dunce`, `filetime`, `normalize-line-endings`, `os_pipe`, `snapbox-macros`, `snapbox` | Reject: normalises newlines too (`raw()` keeps the newline filter) |
| `trycmd` | 1.2.1, 2026-07-21 | 7 | epage, rust-cli maintainers | MIT OR Apache-2.0 | 0 | the `snapbox` set plus `rayon`, `rayon-core`, `crossbeam-*`, `humantime`, `humantime-serde`, `trycmd` | For command-line output only, and only once a command exists (stage 17). Not now |
| `expect-test` | 1.5.1, 2024-12-21 | 0 | rust-lang-owner | MIT OR Apache-2.0 | 0 | none checked | Already rejected (it rewrites source) |
| `similar-asserts` | 2.0.0 | | | Apache-2.0 | 0 | | Not a golden tool |
| `test-tag` | 0.1.6, 2026-01-27 | 2 (one day) | d-e-s-o | Apache-2.0 OR MIT | not read | not built | Reject |
| plain `assert_eq!` against `include_bytes!` | std | | | | | none | Works, no update flow, prints the whole byte array; any helper over it is code of our own (rule 3) |

All of `bstr`, `globset`, `log`, `strip-ansi-escapes`, `vte`, `goldenfile`, `console`,
`similar-asserts`, `yansi`, `encode_unicode` need only `MIT` or `Apache-2.0`, which `deny.toml`
allows: `cargo deny check licenses advisories sources bans` reported `advisories ok, bans ok,
sources ok`, and `licenses` failed only on my unlicensed scratch package. Sources: crates.io API
and `Cargo.toml` of each crate under the registry. Windows: `insta` tests on `windows-latest`
(`docs/DEPENDENCIES.md`); `goldenfile` handles `BUILD_WORKSPACE_DIRECTORY` and paths through
`std` (source read); I did not find a Windows statement for it.

## 3. Reasoning per decision

### Where the case count lives

The count is data about a run, not about a test, so it belongs to the recipe. Three places can
hold it; only one is available without experiments:

- *Recipe attribute or variable* (proposed). No new nextest feature; nothing experimental; the
  recipe says in one line what the slow group does. `[env]` beats the caller's variable, which
  matches "the slow group runs this" but stops a developer from trying `PROPTEST_CASES=100
  just test-slow` (`PROPTEST_CASES=100000 cargo nextest run --profile slow ...` still works
  directly).
- *`.cargo/config.toml` `[env]`.* Verified to reach nextest runs, and a shell variable beats it.
  Useful for one thing: a lower default for the fast group, if 256 is thought too many (it costs
  0.010 s and 0.060 s today). I would leave the fast group at proptest's default.
- *Setup script.* It works (verified) but is experimental, and writes a shell script that must
  also work on Windows.

Strongest alternative: a number in source, `ProptestConfig::with_cases(n)`. It cannot work: the
`proptest!` macro applies the environment after the block's own configuration, so the variable
overrides even an explicit count (verified, section 4, item 2), and `TESTING.md` rule 3 forbids it
anyway.

### Shape (a): widen the slow profile's filter, export in the recipe

What the build shows: the filter lists exactly `zganda-domain props::...`,
`zganda-app models::...` and `zganda-app::slow tests::...`. With the `[env]` attribute the three
tests run, the planted defect is found, and the unplanted run passes. Cost, two properties, one
run each, debug build (the `test` profile, as the gate builds):

| Cases | `props::printing_then_parsing_gives_the_same_count` | `models::update_agrees_with_the_table_after_every_event` |
| --- | --- | --- |
| 256 | 0.010 s | 0.060 s |
| 10,000 | 0.091 s | 1.819 s |
| 100,000 | 0.857 s | 21.571 s |
| 1,000,000 | 12.211 s | 225.104 s |
| 100,000, release build | 0.026 s | 1.111 s |

The two tests ran at the same time. The 1,000,000 model run is 225 s here and 188.8 s in a second
run that used a setup script (noise of about 20 per cent; one run each). Two consequences:

- The default profile's `slow-timeout` (5 s, terminate after one period) would kill the model
  test at 100,000 cases (seen: "1 timed out"); the slow profile's 60 s period and ten periods
  holds up to about 2,500,000 cases of the model test, and a per-test override can lengthen it
  (verified: a 2 s override with `terminate-after = 2` stopped the model test after 4.004 s).
- A release build of the tests is twenty times faster at 100,000 cases (`cargo nextest run
  --cargo-profile release`). A cold build of the two crates and their dev-dependencies took
  11.8 s, a warm rebuild of the two crates 6.4 s. A failing property still shrinks in that build
  (checked with the `helper_error` defect of `TESTING.md`: it reported "minimal failing input"
  with `panic = "abort"` in `[profile.release]`). It is an option for when counts reach 100,000
  or more; I did not measure whether a second build costs more than it saves in the gate.

The pure crates' rules: proptest reads the environment inside its own crate, and `clippy.toml`'s
`disallowed-methods` match only calls in our code. `cargo clippy -p zganda-domain -p zganda-app
--lib --bins --tests --benches --examples --config 'build.warnings="deny"'` finished with no
warning with the properties as they are, and again with a new `tests/slow.rs` in the domain.

A failure under nextest: the slow profile has `retries = 1`. A failed property writes its `cc`
line to `proptest-regressions/lib.txt`, and the retry replays that case first and fails in 6 ms
(seen: `TRY 2 FAIL [0.006s]`). So `flaky-result = "fail"` never masks it, and the file must be
committed. In CI the file is written into the runner's worktree: copy the `cc` line from the log.

### Shape (b): properties in each crate's `tests/slow.rs`

What the build shows: a `tests/slow.rs` with `mod props` in `zganda-domain` is selected by the
profile's present filter `binary(slow)`, runs only in the slow group, clippy is clean, and its
failures are saved to `crates/domain/tests/slow.proptest-regressions`. Costs:

- The fast group loses the property, unless the code is written twice. The `props` and `models`
  modules cannot be reused from an integration test; one source of both would need a public
  test-only function.
- An integration test sees public items only. `zganda-domain`'s property and `zganda-app`'s model
  both happen to use only public items today (`update`, `Model`, `Effect`, the constant); a
  property over an internal type could not move.
- Every crate with a property needs a `[[test]] name = "slow"` entry.

It is the only shape that needs no change to `.config/nextest.toml`; it is the weakest on
coverage. I do not recommend it.

### Shape (c): a profile and recipe for properties alone

```toml
[profile.props]
inherits = "default"
default-filter = "test(/^(props|models)::/)"
retries = 0
slow-timeout = { period = "60s", terminate-after = 60 }
```

with `[env("PROPTEST_CASES", "100000")] test-props:` (this profile was not built). The
`inherits` key exists since 0.9.115
(configuration reference). Cost: one recipe, one workflow step if it is to run on request, and
`tools/mirror.ts` only constrains recipes that `ci` runs, so a recipe outside `ci` needs no step
in `ci.yml`. Gain: the slow group (windows, processes, aborts) stays about as long as it is, and
the properties can be run alone and at a count of their own. The properties are not in the
gate's list of recipes, so their count only matters when someone runs them: the slow group of
the stage's end would run them only if the recipe `test-slow` lists the profile too.

I would take (a) now, and move to (c) when a property's cost at 10,000 cases is long enough to
disturb the slow group.

### How other projects do it

All read in search results and pages today (**verified** where a page was opened, snippet only
where marked):

- `stacks-network/stacks-core`: nightly workflow `.github/workflows/tests-proptest-nightly.yml`
  with `PROPTEST_CASES` 2,500 (or a dispatch input); `docs/property-testing.md` (opened) says the
  unit job runs the default and a PR job re-runs new property tests at 2,500; it selects them
  with `#[tag(t_prop)]` from `test-tag`.
- `freenet/freenet-core` PR 6383 (snippet): a workflow runs `PROPTEST_CASES=100000` weekly and on
  dispatch, about ten minutes on an eight-core runner.
- `autumn-foundation/autumn-harvest` `proptest-nightly.yml` (snippet): the unit run uses the
  default; a nightly workflow raises it to 100,000 and opens an issue on failure.
- `Jagalite/superseedr` `nightly.yml` (snippet): 1,000,000 cases nightly.

The common shape is the one proposed: default in the fast run, the variable set by a scheduled or
on-request job. None uses a nextest profile for it.

### Shared generators: the options

| Option | What a build says | Cost |
| --- | --- | --- |
| Strategy beside the tests of the crate that owns the type | Works (today) | Not shared |
| `zganda-testkit` crate (normal dependency on the owner), used by downstream crates' tests | Works for `zganda-app` and later crates | New crate; wrapper entry in `deny.toml` |
| The same crate, as a dev-dependency of the owner, used in its unit tests | Cargo resolves the cycle; `cargo clippy` fails with E0308 `expected PlaceholderCount, found zganda_domain::PlaceholderCount` | Does not work |
| The same crate, used by the owner's `tests/props.rs` | Clippy clean, nextest runs it (`zganda-domain::props props::...`) | Moves the owner's properties to an integration test, public items only |
| A feature on the owner (`testing`, `pub mod strategies` under `cfg(feature)`) | Builds. Cargo enables the feature on the owner in `--tests` builds (3 of 3 `rustc` calls carried it in `cargo build -p zganda-app -p zganda-domain --lib --tests -v`) and not in `cargo build -p zganda-app` nor `--release` (0 of 1 and 0 of 1) | A test-only feature on a shipped crate, which the developer dislikes; the gate's `build` recipe (`--tests`) compiles it |
| `Arbitrary` impls in the owner behind `cfg(test)` | Unit tests only; not visible to other crates | Not shared |

`cargo deny check bans` on the cycle: without a wrapper entry the owner is reported `banned`
(`crate 'zganda-domain = 0.0.0' is explicitly banned`); with `"zganda-testkit"` added to
`zganda-domain`'s wrappers it passes. `multiple_crate_versions` did not fire. The strongest
alternative to a testkit crate is to put strategies in the owner under a feature; the cost of that
is the feature, and the cost of the testkit is the integration-test move for the owner.

TESTING.md rule 2 (a generator builds through the constructor) holds in both: the strategy in the
scratch testkit calls `PlaceholderCount` as the program does.

### Golden files: insta alone, or insta and goldenfile

For: one tool, no new crate, already reviewed and wired (`REUSE.toml` annotation, TESTING.md).
Binary snapshots are byte-exact (verified: changing one CRLF to LF fails the binary snapshot and
passes the text one). Against: no diff on failure (the failure prints "snapshot assertion for
... failed" and nothing else; with `INSTA_UPDATE` unset the new file is written beside it and
`diff` or `git diff` compares); two files per snapshot; the binary form is documented by insta as
"(Experimental)... we may make incompatible changes for the next couple of versions after 1.41"
(source comment, `src/macros.rs`), now at 1.49.0.

`goldenfile` gives a diff (`similar_asserts`) on a UTF-8 file, falls back to a byte count and
first differing offset for binary, writes one file per golden and updates with
`UPDATE_GOLDENFILES=1`. It does not look at `CI`, so rule 8 ("CI never writes one") rests on
nobody exporting the variable there. Its path is `tests/goldenfiles/...` by the caller's choice,
so `REUSE.toml` and `.gitattributes` need their own entries either way.

Recommendation: start with insta alone; add `goldenfile` only if reviewers of the message
generator's goldens want a diff in the failure message, and then for the byte-exact goldens only.
The decision is the developer's.

## 4. What the builds said

Scratch copy: `rsync` of the repository without `target/`, `build/`, `node_modules/`,
`references/` and `.git` to `<scratch>/repo`, where `<scratch>` is
`/private/tmp/claude-501/s/911785713562/scratchpad/stage2/properties`;
target directory `.../properties/target`. Scratch packages `try/` (insta, proptest) and `alt/`
(goldenfile) carry the repository's `[workspace.lints.*]` tables as `[lints.*]` and its
`clippy.toml`. All commands ran from the repository root with `mise exec --`.

### Item 1: nextest

1. Read the configuration reference, per-test settings, setup scripts, environment variables and
   filterset reference at `https://nexte.st/docs/configuration/...` and
   `https://nexte.st/docs/filtersets/reference/`. Verified: no `env` key on a profile; overrides
   set the fields listed in section 2; setup scripts and wrapper scripts are "Experimental"
   (`experimental = ["setup-scripts"]`, `["wrapper-scripts"]`); the script `env` key (0.9.131)
   sets variables for the script only; a script reaches tests by writing to `$NEXTEST_ENV`;
   `group()` is "only usable on the command line"; tests are matched by name only.
2. `cargo nextest list -p zganda-domain -p zganda-app -E 'binary(slow) | test(/^(props|models)::/)'`
   listed the two properties and not the slow test.
   `... --ignore-default-filter -E '<same>'` listed three: `zganda-app models::...`,
   `zganda-app::slow tests::a_shell_cannot_read_the_model`,
   `zganda-domain props::...`.
   `--profile slow -E 'test(/^(props|models)::/)'` listed none. So `-E` is intersected with the
   profile's `default-filter`. `-E 'test(~props::) | test(~models::)'` lists the same two.
   `--workspace` could not be listed in the scratch copy (the shell crate needs the KDE prefix).
3. `[profile.slow] env = { PROPTEST_CASES = "1000000" }` gave
   `warning: in config file .config/nextest.toml, ignoring unknown configuration key:
   profile.slow.env`.
4. Setup script (`experimental = ["setup-scripts"]`, a `cases.sh` that writes
   `PROPTEST_CASES=1000000` to `$NEXTEST_ENV`, a `[[profile.slow.scripts]]` rule on the module
   filter): `SETUP PASS [0.008s] cases`, the property failed in 0.762 s, the model passed in
   188.776 s. Wrapper script (`command = ["env", "PROPTEST_CASES=1000000"]`, `run-wrapper`): the
   property failed in 0.957 s. A script named like a wrapper is refused: "config script names must
   be unique across all script types".
5. `PROPTEST_CASES=1000000 cargo nextest run -p zganda-domain --profile slow ...` found the
   defect (below). `--config 'env.PROPTEST_CASES="1000000"'` found it with no `Compiling` line, and
   `="256"` passed. `[env] PROPTEST_CASES = "1000000"` appended to `.cargo/config.toml` found it
   with no variable set; with `PROPTEST_CASES=256` in the shell the property passed (the shell
   wins).
6. `[[profile.slow.overrides]] filter = 'test(/^models::/)' slow-timeout = { period = "2s",
   terminate-after = 2 }` with `PROPTEST_CASES=100000`: `SLOW [> 2.000s]` then
   `TIMEOUT [4.004s] zganda-app models::...`.
7. `just --justfile ... show` with `[env("PROPTEST_CASES", "10000")]` printed `cases=10000`, also
   when the caller exported `PROPTEST_CASES=5`.

### Item 2: proptest

Read `~/.cargo/registry/src/*/proptest-1.12.0/src/test_runner/config.rs` (the function
`contextualize_config`), `src/sugar.rs`, `src/test_runner/runner.rs`, and
`proptest-state-machine-0.9.0/src/test_runner.rs`.

| Variable | Field | Needs |
| --- | --- | --- |
| `PROPTEST_CASES` | `cases` (default 256) | `std` |
| `PROPTEST_MAX_LOCAL_REJECTS` | 65,536 | `std` |
| `PROPTEST_MAX_GLOBAL_REJECTS` | 1,024 | `std` |
| `PROPTEST_MAX_FLAT_MAP_REGENS` | 1,000,000 | `std` |
| `PROPTEST_MAX_SHRINK_TIME` | milliseconds, default 0 (no limit) | `std` |
| `PROPTEST_MAX_SHRINK_ITERS` | default `u32::MAX` | `std` |
| `PROPTEST_MAX_DEFAULT_SIZE_RANGE` | default 100 | `std` |
| `PROPTEST_VERBOSE` | 0, 1 (failures, and transitions in state machines), 2 | `std` |
| `PROPTEST_RNG_ALGORITHM` | `xs` or `cc` | `std` |
| `PROPTEST_RNG_SEED` | `u64`, default random | `std` |
| `PROPTEST_DISABLE_FAILURE_PERSISTENCE` | any value (even empty) turns it off | `std` |
| `PROPTEST_FORK` | bool, default false | feature `fork` |
| `PROPTEST_TIMEOUT` | milliseconds, default 0 | feature `timeout` |

All of `std`, `fork`, `timeout` are default features and are on here (proptest-state-machine
turns them on, `docs/DEPENDENCIES.md` note 7). Any other `PROPTEST_*` variable prints
`proptest: Ignoring unknown env-var`; an unparsable one prints a warning and keeps the default.

- **Which wins.** `proptest!` with `#![proptest_config(c)]` calls `contextualize_config(c.clone())`
  (`sugar.rs`, lines 160, 175), so the environment overrides the block's own fields, `cases`
  included. A scratch test with `ProptestConfig::with_cases(5)` ran 5 cases with no variable and
  50 with `PROPTEST_CASES=50`. The state-machine macro expands to `proptest!` with the same
  configuration (`test_runner.rs` lines 178 to 211), and its run time scaled with the variable
  (0.060 s, 1.819 s, 21.571 s at 256, 10,000, 100,000 cases).
- **The steps** (`sequential 1..30`) are the only size knob of a sequence. Cases are the other.
  `PROPTEST_MAX_DEFAULT_SIZE_RANGE` only changes the default size of unsized collections, so it
  does not touch an explicit range.
- **Fixed seed and the regression file.** `PROPTEST_RNG_SEED=3`, 1,000,000 cases, run twice with
  the file deleted in between: both runs failed after 150,622 successes with the same input
  (1431131337) and wrote one identical `cc` line. The `cc` hash is the seed of the failing case
  (`runner.rs`, `gen_get_seed`), not the run's seed, so it replays by itself, the file is the same
  with a fixed or a random run seed, and persisted cases are replayed before any new case
  whatever `PROPTEST_CASES` is: with the file present, `PROPTEST_CASES=1` failed with
  `successes: 0`. With `PROPTEST_DISABLE_FAILURE_PERSISTENCE=1` it passed. A fixed seed in the
  fast group would make it deterministic and blind to new inputs; I would leave the seed random,
  as rule 3 reads.

### Item 4: plant and catch

Planted in the scratch `crates/domain/src/lib.rs`, in `PlaceholderCount::parse`:

```rust
.map(|n: u32| if n % 50_000 == 31_337 { Self(n ^ 1) } else { Self(n) })
```

Rate: one `u32` in 50,000. Expected chance of at least one hit in N cases:
`1 - (1 - 1/50000)^N`.

- `cargo nextest run -p zganda-domain` (default profile, 256 cases), five runs: five
  `PASS props::printing_then_parsing_gives_the_same_count`.
- A fixed seed per run (`PROPTEST_RNG_SEED=1..40`, `PROPTEST_DISABLE_FAILURE_PERSISTENCE=1`,
  the test binary, ten at a time), runs that failed out of 40:

| `PROPTEST_CASES` | Failed of 40 | Expected |
| --- | --- | --- |
| 256 | 0 | 0.5 per cent (0.2 of 40) |
| 10,000 | 9 | 18.1 per cent (7.2) |
| 100,000 | 34 | 86.5 per cent (34.6) |
| 1,000,000 | 40 | 100 per cent |

- `PROPTEST_CASES=1000000 cargo nextest run -p zganda-domain --profile slow --ignore-default-filter
  -E 'test(/^props::/)'`: `TRY 1 FAIL [0.303s]`, `minimal failing input: count =
  PlaceholderCount(3643681337)`, `successes: 35053`, left `3643681336`, right `3643681337`. The
  shrinker cannot go below the failing residue, so the shrunk value is large (the defect fires
  only for `n % 50000 == 31337`).
- It saved `crates/domain/proptest-regressions/lib.txt` with one `cc` line.

I ran the planted defect on the property only. I did not plant a rare defect in `update` for the
model test; its scale with `PROPTEST_CASES` is shown by the timings.

### Item 3: other builds

Gate-style clippy on the scratch copy, `cargo clippy --offline -p zganda-domain -p zganda-app
--lib --bins --tests --benches --examples --config 'build.warnings="deny"'`: no warning, with the
existing properties and with an added `crates/domain/tests/slow.rs`. Timings: section 3. The
test names under nextest: unit test `props::...` in binary `zganda-domain`, integration test
`props::...` in binary `zganda-domain::props`; the regex `^(props|models)::` matches both.

### Item 5: shared generators

Scratch crate `crates/testkit` (`zganda-testkit`, normal dependency on `zganda-domain` and
`proptest`), `zganda-domain` with a dev-dependency on it:

- `cargo clippy --offline -p zganda-domain --tests ...` with the lib's own `props` using the
  testkit: `error[E0308]: mismatched types ... expected PlaceholderCount, found
  zganda_domain::PlaceholderCount ... there are multiple different versions of crate
  zganda_domain in the dependency graph`.
- The property moved to `crates/domain/tests/props.rs`: clippy clean, nextest
  `PASS zganda-domain::props props::printing_then_parsing_gives_the_same_count`.
- `cargo deny --offline check bans`: `error[banned]: crate 'zganda-domain = 0.0.0' is explicitly
  banned`; after adding `"zganda-testkit"` to the wrappers of `zganda-domain`: `bans ok`. (The
  `unused-wrapper` warnings are in the baseline too.)
- Feature on the owner: see the table in section 3.

### Items 6 and 8: insta and line endings

Read `insta-1.49.0` `Cargo.toml`, `src/macros.rs`, `src/env.rs`, `src/snapshot.rs`,
`src/utils.rs`, `src/comparator.rs`, `src/settings.rs`. Scratch package `try/` with
`insta = { version = "1.49.0", default-features = false, features = ["glob", "filters"] }`.

- **Macros with default features off.** `assert_snapshot!`, `assert_debug_snapshot!`,
  `assert_compact_debug_snapshot!`, `assert_binary_snapshot!`, `allow_duplicates!`,
  `with_settings!`; `assert_display_snapshot!` is deprecated. `glob!` needs `glob`. The
  serialising ones need features: `json`, `yaml`, `toml`, `ron`, `csv`, all through `serde`;
  redactions need `redactions` (`pest`, `pest_derive`, `serde`) and apply to serialised values
  only; `filters` (regex, `strip-ansi-escapes`) replaces text in any snapshot; `colors` is the
  default feature and pulls `console` (the project turns it off).
- **Lints.** `cargo clippy --manifest-path try/Cargo.toml --all-targets --config
  'build.warnings="deny"'` with the repository's lint tables: no warning from the expansion of
  `assert_snapshot!`, `assert_binary_snapshot!`, `glob!`, `with_settings!` (with `filters` and
  `snapshot_path`), `assert_debug_snapshot!`, `assert_compact_debug_snapshot!`, inline
  `assert_snapshot!("x", @"x")` and `allow_duplicates!`. The warnings seen were in my own probe
  code. `clippy::tests_outside_test_module` fires for a `#[test]` outside `#[cfg(test)] mod`
  in an integration test file, so test files wrap their tests as `tests/slow.rs` does. A library
  with a `pub fn` used by integration tests only fails `dead_code_pub_in_binary` in the lib-test
  build, so the scratch library has a unit test that uses it.
- **Update modes.** `INSTA_UPDATE`: `auto` (default: `.snap.new` unless `CI` says otherwise),
  `always` or `1` (write `.snap` in place), `new` (always `.snap.new`), `unseen` (in place for
  existing, `.snap.new` for unseen), `no` (never write), `force`. `CI` unset or `false`, `0`, `""`
  is not CI, any other value is (`utils.rs`); also `TF_BUILD` when `CI` is unset. An explicit
  `INSTA_UPDATE` beats `CI`. Verified: with `CI=true` and no snapshot nothing was written and the
  test failed; with `CI` unset `.snap.new` was written. Other variables: `INSTA_FORCE_PASS`,
  `INSTA_REQUIRE_FULL_MATCH`, `INSTA_OUTPUT` (`diff`, `summary`, `minimal`, `none`),
  `INSTA_GLOB_FAIL_FAST`, `INSTA_PENDING_DIR`, `INSTA_WORKSPACE_ROOT`.
- **Naming and place.** Default `snapshots/` beside the test file, named
  `<file>__<module path>__<test>.snap`; `with_settings!({snapshot_path => "golden"}, ...)` moved it
  to `tests/golden/` (relative to the test file). `glob!("inputs/*.txt", ...)` made one snapshot
  per file, `...@a.txt.snap`. A `..` in a glob pattern panics; use the three-argument form.
- **`INSTA_WORKSPACE_ROOT`.** Runtime value wins, then a compile-time value, else insta runs
  `cargo metadata --no-deps` once per manifest directory (a child process in the test) and falls
  back to the manifest directory with a message. Needed only when tests run from a different path
  than they were built in (an archive).
- **Without `cargo-insta`.** Lost: `cargo insta review`, `accept`, `reject`; applying inline
  snapshots (pending ones go to a hidden `.pending-snap` file only `cargo-insta` reads), so inline
  `@"..."` snapshots are unusable and the project is right to allow file snapshots only; the check
  of unreferenced snapshots (stale `.snap` of deleted tests stay and nothing reports them);
  `--force-update-snapshots`. Kept: failing on a difference, `.snap.new`, `INSTA_UPDATE=always`.
  Binary snapshots: failing run wrote `X.snap.new` (header) and `X.snap.new.eml` (the bytes);
  moving both to `X.snap` and `X.snap.eml` made the next run pass with `CI=true`. A stale
  `.snap.new` and its `.eml` stayed after a later `INSTA_UPDATE=always` run (not removed). The
  `.snap.new` header carries `assertion_line:`, so moving a test changes the file's header only
  when someone regenerates it; insta does not fail on it.
- **Text normalisation** (`src/snapshot.rs`, `normalize`): trailing whitespace of the whole value
  is trimmed, and `\r\n` becomes `\n`, for file and inline snapshots, on both sides of the
  comparison. Built: a text snapshot of
  `From: ...\r\nSubject: hi\r\n\r\nbody\r\n` was written to the `.snap` without any `\r`
  (`cat -A` showed `$` only), and the test passed after the producer was changed to LF; a value
  `"a\nb\n\n\n"` accepted, then `"a\nb"` passed. The binary snapshot of the same bytes failed on the
  same change.
- **Git** (item 8). The repository's `.gitattributes` is `* text=auto eol=lf` and `*.png binary`.
  In a scratch repository with that file, `git add` of a CRLF `.snap.eml` printed `CRLF will be
  replaced by LF`, `git ls-files --eol` said `i/lf w/crlf attr/text=auto eol=lf`, and a fresh
  `git clone` held LF only (`od -c`), so a byte-exact golden would fail in every clone. With
  `*.snap.eml -text` (and `*.eml -text`) added, the index held `crlf`, the clone kept `\r\n`.
  `.editorconfig` has `insert_final_newline = true` and `trim_trailing_whitespace = true`, which
  would edit a golden a person opens in an editor. On Windows a checkout would also be LF
  (`eol=lf`), so the same rule makes Windows safe; insta's own normalisation hides the problem for
  text but not for binary snapshots. `REUSE.toml` covers `**/snapshots/*.snap`; the data files
  `*.snap.eml` need an annotation.

### Item 7: alternatives

- `goldenfile` 1.11.0 in `alt/`: gate-style clippy passes with a test that uses `Mint::new`,
  `new_goldenfile`, `write_all` (my probe lib needed a unit test to avoid
  `dead_code_pub_in_binary`). First run with no golden: `FAIL` with `note: run with
  UPDATE_GOLDENFILES=1 to update goldenfiles`. `UPDATE_GOLDENFILES=1`: pass, and `od -c` of
  `tests/goldenfiles/message.eml` showed `\r \n`. Compare run: pass. Producer changed to LF: `FAIL`,
  `Differences (-left|+right):`. It reads `UPDATE_GOLDENFILES` and the old `REGENERATE_GOLDENFILES`;
  it does not look at `CI` and it skips the check when the test is already panicking.
- `snapbox` 1.2.2: source read only. Updates with `SNAPSHOTS=overwrite`; text data goes through a
  newline filter (`normalize-line-endings`), and `Data::raw()` is `FilterSet::empty().newlines()`,
  so it still normalises newlines. Not built, not linted.
- `trycmd` 1.2.1: source read only (`.toml` and `.trycmd` case files that run a binary and compare
  its output). Not built.
- `expect-test` 1.5.1: last release 2024-12-21; rewrites the string literals in source with
  `UPDATE_EXPECT=1`; already rejected.
- `assert_eq!` against `include_bytes!`: not built.

## 5. Conflicts with the rules, pitfalls, unmeasured, the developer's choices, sources

### Conflicts and pitfalls

1. **`TESTING.md` rule 3 and the table say the fast group runs "rule 3 on more cases".** With the
   recommended shape the sentence about the gap ("the slow group does not do so yet ...") is
   replaced by the recipe's line; the doc is the developer's to rewrite.
2. **`-E` is intersected with the profile's `default-filter`.** A programmer who writes
   `cargo nextest run --profile slow -E 'test(props::)'` gets no test, silently.
   `--ignore-default-filter` is the way round.
3. **A `[env]` attribute beats the caller's variable.** A developer cannot lower the slow count
   from the shell; a recipe parameter or `${PROPTEST_CASES:-10000}` in a bash line would allow it.
4. **A failed property writes into the worktree.** In CI the file is lost with the runner; the
   `cc` line is in the log. `just ci`'s clean-worktree check would also notice it.
5. **The default profile kills a long property** (5 s, one period). A raised count in the fast
   group by mistake shows as a timeout, not a slow test.
6. **Text snapshots cannot hold CRLF or trailing whitespace.** A mail golden in a text snapshot
   silently loses its line endings. The rule "bytes that must be exact are binary snapshots" is
   not enforced by anything; the code review is.
7. **`.gitattributes` makes a CRLF golden fail after the first commit** unless it is marked
   `-text`. This applies to any CRLF fixture (recorded protocol exchanges too), not only to insta.
8. **`assert_binary_snapshot!` is documented as experimental** and shows no diff.
9. **The owner crate cannot use its own testkit in unit tests** (E0308).
10. **No rule is relaxed anywhere in the proposal:** no `allow`, no `expect`, no new lint grant.
    The one lint every integration test file meets is `tests_outside_test_module`, answered by
    the `#[cfg(test)] mod` the existing `tests/slow.rs` already uses.

### Unmeasured

- Run times are single runs, with the two tests running at once; the 1,000,000-case model run
  varied from 188.8 s to 225.1 s.
- The case cost on the million-message fixture or on the real generators that later stages add;
  the cost per case will grow with them.
- Linux arm64 (the `zganda-linux` machine) and CI runners: nothing here ran there.
- Windows: `just`'s `[env]`, nextest's regex filter and insta's file handling are
  platform-neutral on paper; not run. A setup script would need another form on Windows.
- The release-build option's effect on the gate's total time.
- `snapbox` and `trycmd` were not built; `test-tag` and `pinny-rs` were not built.
- Whether a state-machine defect that only a large count finds is caught; only the property was
  planted.
- Stale `.snap.new` handling in insta after a passing run (one observation, above).
- Advisories were read from a database fetched today; an advisory published later is not covered.

### The developer's choices

1. The number the slow group exports (10,000 costs under two seconds in debug; 100,000 costs
   about 22 s; the table in section 3), and whether the fast group stays at 256.
2. Shape (a) or (c) for where the properties run; or a different count for each.
3. Whether the count in the slow recipe may be overridden from the shell.
4. Whether tests for properties are built in release (twenty times faster at 100,000 cases).
5. insta alone, or insta and `goldenfile`, for byte-exact goldens; and, if insta alone, the
   `.gitattributes` and `REUSE.toml` lines.
6. Whether to add insta's `glob` and `filters` features at stage 2 (new crates `globset`, `bstr`,
   `log`, `strip-ansi-escapes`, `vte`), or leave each for its first user, as
   `docs/DEPENDENCIES.md` says.
7. A `zganda-testkit` crate now, or none until a second crate needs a generator; and, if one, the
   `deny.toml` wrapper entry and the move of the owner's properties to an integration test.
8. Whether to adopt `cargo-insta` (the project has not): it would give review, accept and the
   unreferenced-snapshot check.

### Sources

- nextest: `https://nexte.st/docs/configuration/reference/`,
  `.../per-test-overrides/`, `.../setup-scripts/`, `.../env-vars/`,
  `https://nexte.st/docs/filtersets/reference/` (all read 2026-12-09, pages dated September to
  November 2026); issue 101, "Tests grouping" (search result).
- proptest 1.12.0: `src/test_runner/config.rs`, `src/sugar.rs`, `src/test_runner/runner.rs`;
  proptest-state-machine 0.9.0: `src/test_runner.rs`.
- insta 1.49.0: `Cargo.toml`, `src/macros.rs`, `src/env.rs`, `src/snapshot.rs`, `src/utils.rs`,
  `src/comparator.rs`, `src/settings.rs`, `src/runtime.rs`, `src/glob.rs`.
- goldenfile 1.11.0: `src/mint.rs`, `src/differs.rs`. snapbox 1.2.2: `src/data/mod.rs`,
  `src/filter/mod.rs`, `src/assert/action.rs`. trycmd 1.2.1: `src/lib.rs`. expect-test 1.5.1.
- crates.io API: `/api/v1/crates/<name>`, `/owners`, `/<version>/dependencies` for `goldenfile`,
  `snapbox`, `trycmd`, `expect-test`, `insta`, `proptest`, `test-tag`.
- just manual, Attributes: `https://just.systems/man/en/attributes.html`.
- test-tag README: `https://raw.githubusercontent.com/d-e-s-o/test-tag/main/README.md`.
- Projects: `https://github.com/stacks-network/stacks-core/blob/main/docs/property-testing.md`
  (read) and its `.github/workflows/tests-proptest-nightly.yml`; `freenet/freenet-core` PR 6383;
  `autumn-foundation/autumn-harvest` `proptest-nightly.yml`; `Jagalite/superseedr`
  `nightly.yml` (the last three from search snippets only).
- Cargo's feature resolver (not opened; the feature-on-owner row rests on the `rustc` command
  lines above, which are **verified**).

### Verification log (form of `docs/TESTING.md`)

| Date | Machine | What | Result |
| --- | --- | --- | --- |
| 2026-12-09 | Mac17,7, macOS 26.7.3, Apple M5 Max | planted `n % 50_000 == 31_337` defect in `PlaceholderCount::parse` in a scratch copy; `PROPTEST_RNG_SEED=1..40`, `PROPTEST_CASES=256, 10000, 100000, 1000000`, test binary | Failed in 0, 9, 34 and 40 of 40 runs |
| 2026-12-09 | same | the same plant; `cargo nextest run -p zganda-domain` five times | Five passes (256 cases) |
| 2026-12-09 | same | the same plant; `PROPTEST_CASES=1000000 cargo nextest run -p zganda-domain --profile slow` | Failed, shrunk input `PlaceholderCount(3643681337)`, `cc` line saved |
| 2026-12-09 | same | `cargo nextest run ... --profile slow` with widened filter and a setup script, then a wrapper script | Defect found by both |
| 2026-12-09 | same | scratch crate with `zganda-testkit` as a dev-dependency of the owner; `cargo clippy -p zganda-domain --tests` | E0308 on the owner's unit test; clean from `tests/props.rs` |
| 2026-12-09 | same | `insta` text, binary, glob and filter snapshots under `CI=true` and unset | Behaviour as in section 4 |
| 2026-12-09 | same | scratch git repository with the repository's `.gitattributes` and a CRLF `.snap.eml` | Stored and cloned as LF; with `-text` kept as CRLF |

## 6. Follow-up: cargo-insta and byte-exact snapshots

Done on 2026-12-09 in the scratch package `try/` (a git repository of its own, with the
repository's `.gitattributes` copied in) with `cargo-insta` 1.49.0, installed with
`cargo install --locked --root <scratch>/tools cargo-insta@1.49.0` (64 crates compiled, release
build finished in 11.59 s, binary 5.7 MB). Nothing was installed globally or through mise. The
scratch nextest configuration has a `default` profile (`not binary(slow)`), a `slow` profile
(`binary(slow)`) and an `all` profile (`all()`); the package has two test binaries (`golden`,
`slow`) and one unit test.

### 6.1 Facts

| Fact | Value | Source |
| --- | --- | --- |
| Version | `cargo-insta` 1.49.0, 2026-10-03 (same as the locked `insta`; they are released together from one repository) | crates.io API |
| Owners | `mitsuhiko`, `max-sixty` | crates.io API |
| Licence | Apache-2.0 | `Cargo.toml` of the crate; `deny.toml` already allows it |
| `unsafe` in `src/` | 0 occurrences of the word | grep of the crate |
| Releases, last 12 months | 1.46.1 (2026-01-15) to 1.49.0: eight, none yanked | crates.io API |
| Prebuilt binaries, release 1.49.0 | `aarch64-apple-darwin`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc` (zip), `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, each with a `.sha256`, plus `sha256.sum` and `dist-manifest.json` | GitHub release 1.49.0 (API) |
| Linux arm64 binary | New in 1.49.0: "Add prebuilt `cargo-insta` binaries for ARM64 Linux" (#942) | `CHANGELOG.md` |
| Windows | An x86_64 MSVC zip and a PowerShell installer; no Windows arm64 binary. The 1.48.0 changelog fixes unusable `\\?\` paths in `pending-snapshots` on Windows | README, `CHANGELOG.md` |
| mise | The registry maps `cargo-insta` to `aqua:mitsuhiko/insta` and `cargo:insta`; `mise ls-remote github:mitsuhiko/insta` lists 1.47.2, 1.48.0, 1.49.0. The aqua registry entry (read on GitHub) lists `supported_envs: darwin, windows, amd64` and maps Linux to the musl build, so it names no Linux arm64 asset; the `github:` backend picks by platform and the 1.49.0 release has the asset (not installed, so not proven) | `mise registry`, aqua-registry `pkgs/mitsuhiko/insta/registry.yaml` |
| Source build | `cargo:cargo-insta`, as `cargo-fuzz` and `cargo-mutants` already are in `mise.toml`: 11.6 s here with a warm registry | the install above |

Pinning therefore has three routes: `"cargo:cargo-insta" = { version = "1.49.0", lazy = true,
lazy_bins = ["cargo-insta"] }` (works everywhere Cargo does, as the other source-built tools),
`"github:mitsuhiko/insta"` (a binary; Linux arm64 only from 1.49.0, so a Renovate move of `insta`
and the tool must stay together), or `aqua:` (no Linux arm64 entry today). The version must equal
`insta`'s, or cargo-insta warns of a mismatch (**recalled**, not tried).

### 6.2 What it adds, each tried

Every command below was run from the repository root with `mise exec --` and the binary on
`PATH`, with `CI` unset unless said, and standard input from `/dev/null` (no terminal).

**`cargo insta test --test-runner nextest`.**

- It runs `cargo nextest run`, picks up `.config/nextest.toml`, and the profile is chosen with
  `--nextest-profile <name>` (since 1.48.0, changelog; `--profile` is the Cargo profile). The
  `NEXTEST_PROFILE` variable also worked. Without it the `default` profile ran: 3 tests, the slow
  binary skipped.
- With the nextest runner it also runs the documentation tests with `cargo test --doc` afterwards.
  With `--nextest-profile` that second step failed: `error: --nextest-profile requires
  --test-runner nextest`, exit 1, after the tests had passed. `--disable-nextest-doctest` removes
  the step (the gate's `just test` already runs doctests on its own line) and the error with it.
- **Gate flags: not honoured as the gate writes them.** `-- --locked --config
  'build.warnings="deny"'` gives `error: failed to parse test binary arguments `--locked,
  --config`: arguments are unsupported` with the nextest runner; with `--test-runner cargo-test`
  the same words reach the test binary (`Unrecognized option: 'locked'`). `--locked` before `--`
  is refused by the argument parser. The warnings-as-errors half has a way: the environment
  variable `CARGO_BUILD_WARNINGS=deny` worked (planted unused variable: `error: warnings are
  denied by `build.warnings` configuration`; without the variable only warnings). For `--locked` I
  found no route; the committed `Cargo.lock` and the gate's clean-worktree check stand in for it.
- A failing snapshot makes the test pass: `cargo insta test` runs the tests with its own update
  mode, stores `X.snap.new`, and prints `info: 1 snapshot to review`; exit code 1 when pending.

**`--check`.** The test fails, nothing is written, exit 1, and the output names the two files
(`-old snapshot: ....snap.eml`, `+new results: ....snap.new.eml`, `Stopped on the first
failure.`) without a diff for a binary snapshot. `CI=true` makes plain `cargo insta test` behave
as `--check` (changelog 1.48.0; seen: tests failed, `info: no snapshots to review`, nothing
written, exit 1).

**`--require-full-match`.** With the expression of a text snapshot changed in source
(`assert_snapshot!(("..."))`, same value), plain `cargo insta test` passed and
`--require-full-match` produced `1 snapshot to review`: the metadata is compared too. A test moved
in its file was not tried (my edit to shift the line did not apply).

**`cargo insta pending-snapshots`.** Prints the `.snap` path of each pending snapshot and the
accept, reject and review commands for it; exit 0.

**`review`.** Needs a terminal: `error: Interactive review requires a terminal.` and a list of
non-interactive forms. `cargo insta review --snapshot <path>` prints the header
(`Snapshot file`, `Source`, `Expression`) and, for a binary snapshot, two lines
`-old snapshot: <file>.snap.eml` and `+new results: <file>.snap.new.eml` as terminal hyperlinks.
No byte or text diff. `cargo insta show <path>` prints the same, and "Snapshot Contents:" followed
by a link.

**`accept` for a binary snapshot.** `cargo insta accept --snapshot tests/snapshots/X.snap` moved
both files (`.snap.new` to `.snap` and `.snap.new.eml` to `.snap.eml`, the old data file
replaced); no `.new` file stayed. `reject` removes both (`cargo insta reject` cleared the pending
set; not shown separately). 1.48.0 fixed accepting a binary snapshot whose data file is missing.

**`INSTA_FORCE_PASS=1`.** The snapshot test passed although the bytes differed, and `X.snap.new`
and `X.snap.new.eml` were written (plain nextest, no cargo-insta). Other failures in the run were
unaffected. It is the variable cargo-insta sets for its own runs.

**What `CI=true` changes.** Plain nextest: the snapshot fails, no file is written. `cargo insta
test`: the same (`--check` behaviour). `cargo insta test --accept` with `CI=true`: it accepted
and rewrote `X.snap.eml` in place (changelog 1.48.0: "Explicit snapshot handling options such as
`--accept` now take precedence over this environment variable"). So the rule "CI never writes a
snapshot" holds for the manual flow and for cargo-insta unless someone passes `--accept` in a
workflow; nothing here would forbid it, and the gate's clean-worktree check would show the change.

**`--unreferenced=reject`.** Values: `auto`, `reject`, `delete`, `warn`, `ignore`. It acts "after
a successful test run" and needs the run to go through cargo-insta, which learns which snapshots
the tests touched. A copy of a `.snap` named for a test that does not exist, planted in
`tests/snapshots/`:

```
warning: encountered unreferenced snapshots:
  .../tests/snapshots/golden__tests__deleted_test.snap
error: aborting because of unreferenced snapshots
```

exit 1, after `Summary: 4 tests run: 4 passed`. Removing the file gave exit 0. Cost: warm, five
runs each on this small package, plain `cargo nextest run --profile all` took 0.17 s of wall time
and `cargo insta test ... --unreferenced=reject` 0.20 s (0.03 s more, including `mise exec`
overhead in both); the doctest step is skipped with `--disable-nextest-doctest`. I cannot say what
it adds on the real fast group; the extra work is a Cargo metadata call and a list of referenced
files, not a second run.

### 6.3 The orphan check outside the gate

Yes: it is a separate recipe, and the gate's `cargo nextest run` line stays as it is. Two
conditions follow from the trial:

1. **The run must include the slow group's tests.** With only the fast profile through
   cargo-insta, a committed snapshot of a slow test was reported:
   `encountered unreferenced snapshots: .../slow__tests__slow_text_snapshot.snap`, exit 1. That is
   a false positive for every snapshot a slow test owns (and for the `trybuild`-free case, any
   snapshot owned by a test the profile skips). With a profile that runs everything
   (`[profile.all] default-filter = "all()"`) and `--nextest-profile all`, the slow snapshot was
   referenced, the planted orphan was the only report, and exit was 0 once it was removed.
2. **No flag reaches nextest.** `--ignore-default-filter` cannot be passed (the nextest runner
   refuses extra arguments), so the extra profile in `.config/nextest.toml` is the only way, or
   two runs with the check off in the first. A profile named for what it does adds a line to the
   configuration and nothing to the gate.

So a recipe such as `test-snapshots` (`cargo insta test --test-runner nextest --nextest-profile
all --disable-nextest-doctest --unreferenced=reject`) can be run at a stage's closing run or by a
scheduled workflow, after the kde prefix and the slow group's set-up, and costs one more run of
every test. It would run the slow group (windows, processes) too; to avoid that, the check could
be limited to packages with `-p`, which still lets a slow-group snapshot of a listed package be
reported as unreferenced if its profile skips it. The slow group is the larger cost; I did not
measure it.

### 6.4 A failing byte-exact snapshot, as the developer sees it

Producer changed so that one line end of a CRLF message became LF. Output kept to what matters.

**Without cargo-insta** (`cargo nextest run`, `CI` unset):

```
FAIL [0.039s] try-scratch::golden tests::binary_snapshot_of_the_message
  stderr:
    stored new snapshot .../tests/snapshots/golden__tests__binary_snapshot_of_the_message.snap.new
    thread 'tests::binary_snapshot_of_the_message' panicked at insta-1.49.0/src/runtime.rs:734:13:
    snapshot assertion for 'binary_snapshot_of_the_message' failed in line 12
```

and two new files: `X.snap.new` and `X.snap.new.eml`. With `CI=true` the same message and no
file ("stored new snapshot" absent). The text shown contains no byte, no line and no name of the
data file.

**With cargo-insta**, `cargo insta test`: the test is reported as passed and the summary line is
`info: 1 snapshot to review`; the data is in the same two files. `--check` fails the test and
adds the two file names (`-old snapshot`, `+new results`), no diff. `review --snapshot` and `show`
print the same two names as links.

**The shortest command for a readable difference**, same with or without cargo-insta:

```
git diff --no-index tests/snapshots/X.snap.eml tests/snapshots/X.snap.new.eml
```

(`diff -u` works too). Output:

```
 From: a@example.org^M
-Subject: hi^M
+Subject: hi
```

(the `^M` appears with `| cat -A`). A terminal shows the changed line but not the carriage
return, so a diff of a line that only lost its CR looks like two equal lines; `cat -A`, or
`cmp -l` for byte offsets (`cmp -l` listed bytes 33 to 41), shows it. To compare a pending file
with the committed one without naming both: `git diff --no-index X.snap.eml X.snap.new.eml` is
the one command; `git diff` alone cannot, as `.snap.new.eml` is untracked.

**After accepting, `git diff` on a file with `-text`:** with `.gitattributes` as the repository's
plus `*.snap.eml -text`, `git diff` of the accepted `.snap.eml` showed an ordinary text diff
(hunk above, `^M` visible with `cat -A`); `git ls-files --eol` said `i/crlf w/mixed
attr/-text`. With `*.snap.eml binary` instead it printed `Binary files ... differ`. So `-text`
is the right attribute: the file is not converted and the review diff stays. (`-text` only
unsets conversion; it is the `binary` macro that also disables the diff.) The `.snap` metadata
file beside it is ordinary LF text.

### 6.5 Is the binary snapshot "experimental" at the locked version?

Yes, still. `insta-1.49.0/src/macros.rs`, line 390, doc comment of `assert_binary_snapshot!`:

> `/// (Experimental)` ... `/// This feature is considered experimental: we may make incompatible
> changes for the next couple of versions after 1.41.`

`CHANGELOG.md` for 1.41.0: "Experimental support for binary snapshots. #610". Eight minors have
passed (1.42 to 1.49) and the wording remains. The changelog entries for the last three minors
(1.47.0 to 1.49.0) and `Unreleased` touch binary snapshots in two places only: 1.48.0 "Accepting
a binary snapshot no longer fails with `os error 2` when its data file is missing", and the 1.49.0
and unreleased "Remove the trailing semicolon from the `assert_binary_snapshot!` macro body".
Neither changes the layout, which I read from the files written here: `X.snap` (header with
`source`, `assertion_line`, `expression`, `extension`, `snapshot_kind: binary`, no body) and
`X.snap.<ext>` (the bytes); pending ones are `X.snap.new` and `X.snap.new.<ext>`. No change of
layout between 1.47 and 1.49 is recorded. Older minors were not read past 1.41.

### 6.6 Recommendation

**Adopt `cargo-insta` as a pinned, lazy tool, for two uses only, or stay with the manual flow;
the first is better supported by the evidence.** What it adds that the manual flow cannot give
is the check of unreferenced snapshots (a deleted test leaves its `.snap` and nothing reports it),
plus `accept` and `reject` for binary snapshots as one command instead of two renames. It adds
nothing for reading a failing byte-exact snapshot: neither route shows a diff, and the shortest
readable one is the `git diff --no-index` line above. It cannot take `--locked` or `--config`,
so it must not replace the gate's test line.

- **Pin:** `"cargo:cargo-insta" = { version = "1.49.0", lazy = true, lazy_bins = ["cargo-insta"] }`
  in `mise.toml`, beside `cargo-fuzz` and `cargo-mutants`, with the version moved together with
  `insta` in `renovate.json` as `gungraun-runner` is. A source build avoids the missing
  aqua entry for Linux arm64; a `github:` pin is an alternative with a binary. Adding it needs the
  developer's approval (rule 3).
- **Where the orphan check runs:** not in `just ci`. A recipe run at a stage's closing run, with
  the `all` profile, or a step in the scheduled measurement workflow, which already runs on
  Linux only. Running it on the fast group alone gives false positives for the slow group's
  snapshots (shown), so the choice is between running every test once more there and not having
  the check. The cost is one extra nextest profile and one recipe; no script of our own.
- **If the developer declines the tool:** `TESTING.md`'s manual flow works unchanged, with the
  binary-snapshot step of moving two files, and orphans are found by reading a diff, as today.

### 6.7 Unmeasured in this follow-up

- The cost of `--unreferenced=reject` on the real workspace and its slow group.
- Whether the `github:mitsuhiko/insta` backend installs the Linux arm64 asset (not installed);
  the Windows binary (not run).
- `--locked` through an environment variable: none found; not exhaustively searched.
- `cargo insta test` with a `--workspace` run over the shell crate (needs the KDE prefix).
- `INSTA_UPDATE=always` combined with cargo-insta's own mode.
