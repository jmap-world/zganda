# Stage 5: Domain — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace `zganda-domain`'s placeholder with the vocabulary every other crate speaks:
typed identifiers, validated text, addresses and domain names, the first mail entities, change
sets, view definitions, diffs, commands and operations, each built so that a value that exists is
valid, and each law tested as a property.

**Architecture:** One pure crate, one module per concept, each owning its type, its constructors,
its accessors and its error `enum`. Validated leaf types are hand-written `#[repr(transparent)]`
structs with a private field, reached by two named paths (`typed`, `received`) that end in one
private constructor. Kinds are tied together by zero-sized markers (`Id<K>`, `Changes<K>`,
`ListDiff<K>`) and closed wholes (`ChangeSet`, `ViewDefinition`). Shared `proptest` generators
live in `zganda-testkit`; properties that draw on them live in the domain's integration test.

**Tech Stack:** Rust 1.100.1; `thiserror` 2, `nonempty-collections` 1.5, `strum` 0.28 (`derive`),
`enumset` 1.1, `jiff` 1.1 (no defaults, `alloc`), `icu_normalizer` and `icu_casemap` 2.4,
`unicode-segmentation` 1.13, `idna` 1.1, `unicode-security` 0.1.3, `winnow` 1.0; tests with
`proptest`, `insta`, `trybuild`, `libtest-mimic`; cargo-fuzz with libFuzzer on Linux; criterion
and gungraun in `zganda-bench`.

**Spec:** `docs/superpowers/specs/2026-12-10-stage-05-domain-design.md` ("SPEC §n" below). Read
with it: `docs/Type-Rules.md` ("TR n"), `docs/Domain_Modelling.md`, `docs/Parsing.md`,
`docs/Data.md`, `docs/Error_Handling.md`, `docs/TESTING.md`, `ARCHITECTURE.md` §7 to §12, and the
umbrella's §4 and §6.5.

## How to work this plan

- **Branch.** `stage-05-domain`, which already holds the SPEC (`dbacba1`). Task 1 marks the SPEC
  approved and commits this plan. Nothing is pushed until Task 18 asks.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters (`domain:`,
  `testkit:`, `fuzz:`, `bench:`, `docs:`), a body saying why, signed with `git commit -S`, files
  staged by name, the body ending with exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind (no `Co-Authored-By`, no session line, no generated-by line).
- **Questions.** Whatever goes to the developer goes through the question tool, one question at a
  time, with its context and, for a choice, every option with its facts and the recommendation
  first. Nothing is decided on their behalf.
- **Stops.** A task stops and asks the developer when: a lint, `cargo deny`,
  `multiple_crate_versions`, an analyser or a formatter fails on something the task cannot
  reshape (report the rule, the code or dependency path, why reshaping fails and the narrowest
  grant; SPEC §11); a dependency or a feature outside Global Constraints is needed; a strategy
  file's rule or a TR is contradicted by a build. Never add an `allow`, `expect`, suppression
  attribute, ignore file or allowlist, and never weaken a lint (rule 2).
- **Commands.** Cargo runs as `mise exec -- cargo …` from the repository root; recipes as
  `mise exec -- just <recipe>`. The whole gate is `fish -c 'just ci'`; when rbw is locked, run
  every recipe of `ci` but `workflows` in `ci`'s order, then `test -z "$(git status --porcelain)"`,
  and say so in the ledger. Never print or export a token.
- **The Linux machine.** Commit on the Mac, then `orb -m zganda-linux bash -lc 'cd ~/zganda &&
  git fetch origin && git checkout -B stage-05-domain origin/stage-05-domain && mise exec -- just
  <recipe>'` (`docs/PLATFORMS.md`). Use it for the fuzzer and instruction counts.
- **Test groups (rule 17).** An implementing or reviewing agent runs `mise exec -- just test` and
  the slow tests its task touched (`mise exec -- cargo nextest run --locked -p zganda-domain
  --profile slow`). The whole slow group runs in Task 18.
- **Planted violations** are made in the working tree, run, recorded in the log the task names,
  and reverted before the task commits. Task 18 shows each again on the branch's last commit.
- **Documents** are British English, wrapped by hand at 100 columns (table rows excepted),
  evergreen: rewritten in place, with no "changed" or "previously" notes. The SPEC and this plan
  are not edited after Task 1, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans, specs,
  decisions, dates, tasks, the developer or any AI agent. Every new file that can hold a comment
  starts with the two SPDX lines in its own comment syntax.

## Global Constraints

- **Dependencies, and no others** (each approved in stage 1 and recorded in
  `docs/DEPENDENCIES.md`), at the version current when added, subject to the three-day minimum
  publish age. In `zganda-domain`'s `[dependencies]`: `thiserror` (defaults),
  `nonempty-collections` (defaults; not `serde`), `strum` (`derive`), `enumset` (defaults),
  `jiff` (`default-features = false, features = ["alloc"]`), `icu_normalizer` and `icu_casemap`
  (defaults), `unicode-segmentation` (defaults), `idna` (defaults), `unicode-security`
  (defaults), `winnow` (defaults). In its `[dev-dependencies]`: `proptest`, `insta`, `trybuild`,
  `libtest-mimic`, `zganda-testkit`. Not used: `nutype`, `bon`, `indexmap`, `itertools`,
  `either`, `secrecy`, `icu_segmenter`, `serde`, `tracing`.
- **A crate used by two of our crates** is written once in the root `[workspace.dependencies]`
  and referenced with `.workspace = true`: `winnow` (testkit and domain) and `trybuild` (app and
  domain) move there; `insta`, `proptest` and `libtest-mimic` are there already.
- **The non-empty set is `nonempty_collections::NEBTreeSet`,** not `NESet`. `NESet` wraps a
  `HashSet`, whose order differs per run, which the pure crates' `clippy.toml` bans for that
  reason; the SPEC's "`NESet`" names the idea, and the ordered set keeps it deterministic.
  Non-empty lists are `NEVec`.
- **`jiff` gets no banned-function entries** (D4). `thiserror` and `thiserror-impl` join
  `allowed-duplicate-crates` in every `clippy.toml` (the root's and the five crates' copies),
  with the reason that CXX-Qt's build tooling holds 1.0.69 (granted in stage 1).
- **Every fallible public function returns `Result<T, Problems<E>>`,** where `E` is its module's
  error `enum` and `Problems<E>` (Task 2) holds one or more errors (TR 38). `typed` returns
  `Result<Self, Problems<E>>`; `received` returns `Result<Parsed<Self>, Problems<E>>`; an entity's
  `new(parts)` returns `Result<Self, Problems<E>>`. Error variants carry typed data and nothing
  from the input (TR 70, 71; `Parsing.md` rule 4).
- **Private content** (a name, an address, a domain name, a local part, a subject, a preview, a
  message identifier value, the raw text of anything unreadable, the unknown member of an open
  registry, a skeleton, a match key) has a hand-written `Debug` that prints the type's name only,
  and no `Display`; its text is reached by a named accessor (`as_str`, `as_ascii`, `to_text`).
  Identifiers, numbers, times, closed enums and known registry members derive `Debug` and have
  `Display` where SPEC §5 gives a text form.
- **A text form round-trips** (D5): `Display` and `FromStr` for public value types; for private
  ones, `T::typed(&x.<accessor>()) == Ok(x)`. Composite types have `Debug` only.
- **Bounds, each a `pub const` with a doc comment giving its reason** (IN-02; TR 84):

  | Constant | Value | Reason to cite |
  | --- | --- | --- |
  | `SERVER_REF_MAX_OCTETS` | 1,024 | RFC 8620 §1.2 allows 255; room for a backend to join several of a server's values |
  | `MAILBOX_NAME_MAX_OCTETS`, `DISPLAY_NAME_MAX_OCTETS`, `ACCOUNT_NAME_MAX_OCTETS`, `PREVIEW_MAX_OCTETS` | 1,024 | SPEC §5.3 |
  | `SUBJECT_MAX_OCTETS` | 4,096 | SPEC §5.3 |
  | `KEYWORD_MAX_OCTETS`, `ROLE_MAX_OCTETS` | 255 | RFC 8621 §4.1.1 |
  | `LOCAL_PART_MAX_OCTETS` | 64 | RFC 5321 §4.5.3.1.1, typed path |
  | `LOCAL_PART_RECEIVED_MAX_OCTETS` | 255 | SPEC §5.5, received path |
  | `DOMAIN_MAX_OCTETS` | 255 | RFC 5321 §4.5.3.1.2 |
  | `ADDRESS_MAX_OCTETS` | 254 | RFC 5321 §4.5.3.1.3, 256 less the angle brackets |
  | `RECEIVED_INPUT_MAX_OCTETS` | 1,024 | checked before any other work, so no input is read past it |
  | `MESSAGE_ID_MAX_OCTETS`, `UNREADABLE_MAX_OCTETS` | 998 | RFC 5322 §2.1.1, a line's limit |
  | `ROW_MAX` | 2,147,483,647 | the most a Qt item model addresses (`int`) |
  | `MAX_KEYWORDS`, `MAX_MAILBOXES_PER_MESSAGE` | 1,024 | far above any server seen; past it the backend decides |
  | `MAX_CORRESPONDENTS` | 10,000 | a message to a large list; per envelope field |
  | `MAX_REFERENCES` | 1,000 | a thread's ancestry in `References` |

- **Lints that shape the code:** no `unwrap`, indexing, slicing of `str`, `as`, or unchecked
  arithmetic (`checked_*`, `get`, `try_from`); `use_debug` bans `{:?}` outside tests;
  `wildcard_enum_match_arm` bans `_` arms over our enums; `mod_module_files` means a module with
  children is `foo.rs` beside `foo/`, never `foo/mod.rs`; `partial_pub_fields` means a struct's
  fields are all public (a parts struct) or all private; `missing_docs` covers every public item.
- **Test layout** (`docs/TESTING.md` rules 3, 12, 13): unit tests in `#[cfg(test)] mod tests`
  beside the code; properties in `mod props`. A property that draws on `zganda-testkit`'s
  generators lives in `crates/domain/tests/integration.rs`, which declares one file per area as
  `#[path = "integration/<area>.rs"] mod <area>;`, each file holding `#[cfg(test)] mod props`.
  `tests/slow.rs` holds the `trybuild` cases; `tests/corpus.rs` (`harness = false`) replays the
  three fuzz targets. No case count and no seed in source. Test names are sentences.
- **Generators** (TR 88; `TESTING.md` rule 2) live in `crates/testkit/src/generators.rs` and a
  file per area under `crates/testkit/src/generators/`, and build every value through the
  domain's public constructors, `expect`ing success with the reason.
- **Snapshots:** one `insta` text snapshot of the text form of a synthetic value of each type
  that has one, in that type's `mod tests`, under RFC 2606 names (`example.com`).
- **Gate:** `just ci` passes on the host at every commit.

## Review Focus

1. **A grapheme cluster longer than a bound.** A received name whose first cluster alone exceeds
   the bound (a letter with 600 combining marks) cannot be cut to a non-empty value: `received`
   returns `TextError::TooLong`, never an empty name or a cut inside the cluster. Pinned in Task 5.
2. **Combining change sets in every order.** `then` is total over the nine pairs of
   created/updated/destroyed and the two one-sided cases; an identifier updated or destroyed and
   then created, or destroyed and then updated or destroyed again, is `ChangeError::Reused`.
   Pinned in Task 12 with one test per cell.
3. **A move to the last row, and moves forward and backward.** `Moved`'s target is the row the
   first moved identifier has afterwards, so target + count ≤ length; moving rows 0..2 of five to
   target 3 gives `[2, 3, 4, 0, 1]`. Pinned in Task 14.
4. **A known keyword in upper case from a server.** `received("$Seen")` is `Known(Seen)` with a
   `Lowered` tolerance, never `Other`, and `typed("$Seen")` is refused. Pinned in Task 6.
5. **A quoted local part that needs its quotes.** `received(b"\"john smith\"@example.com")`
   keeps the space, `to_text()` prints the quotes again, and reading that text gives the same
   value with no tolerance; `"a"@x` and `a@x` are one value. Pinned in Task 8.

---

### Task 1: Record the approval and commit this plan

**Files:**
- Modify: `docs/superpowers/specs/2026-12-10-stage-05-domain-design.md:3-4`
- Create: `docs/superpowers/plans/2026-12-11-stage-05-domain.md`

- [x] **Step 1:** Replace the SPEC's status line with `**Status:** approved by the developer on
  2026-12-11.` and keep the sentence about provisional names.
- [x] **Step 2:** `mise exec -- just fmt`, then `mise exec -- just fmt-check`. Expected: exit 0.
- [ ] **Step 3:** Commit both files: `docs: plan stage 5, the domain`.

### Task 2: The crate's frame, with every library under the lints

The trial build SPEC §18 puts first: every library of SPEC §6 in the manifest, each used once, so
that a lint firing on generated code (`strum`, `enumset`, `thiserror`) shows here and not later.

**Files:**
- Modify: `Cargo.toml` (`[workspace.dependencies]`: `winnow`, `trybuild`),
  `crates/testkit/Cargo.toml` (`winnow.workspace = true`), `crates/app/Cargo.toml`
  (`trybuild.workspace = true`), `crates/domain/Cargo.toml`, `clippy.toml`,
  `crates/{app,backend,domain,kit,mailgen}/clippy.toml`, `crates/domain/src/lib.rs`
- Create: `crates/domain/src/problems.rs`, `crates/domain/src/error.rs`,
  `crates/domain/src/private.rs`, `crates/domain/src/parsed.rs`

**Interfaces:**
- Produces:
  - `pub struct Problems<E>(NEVec<E>)` with `fn first(&self) -> &E`, `fn iter(&self) -> impl
    Iterator<Item = &E>`, `fn len(&self) -> NonZeroUsize`, `impl<E> From<E> for Problems<E>`,
    `pub(crate) fn from_vec(errors: Vec<E>) -> Option<Self>`; derives `Debug, Clone, PartialEq,
    Eq`; `impl<E: Error + 'static> Error for Problems<E>` whose `Display` writes the first error
    and the count.
  - `pub enum DomainError`, `thiserror`, one `#[error(transparent)]` variant per module error,
    each `#[from] Problems<E>`; Task 2 adds none, each later task adds its own.
  - `pub struct Private<T>(T)` with `fn new(value: T) -> Self`, `fn expose(&self) -> &T`,
    `fn into_inner(self) -> T`; `Debug` prints `<private>`; `Clone, PartialEq, Eq, PartialOrd,
    Ord, Hash` where `T` has them; no `Display`.
  - `pub struct ByteOffset(usize)` with `fn new(usize) -> Self`, `fn get(self) -> usize`.
  - `pub enum Tolerance { SurroundingWhiteSpace, DomainTrailingDot, LongLocalPart,
    LocalPartDots, TextCut, Lowered }` with `pub const fn changes_text(self) -> bool`
    (`LongLocalPart` and `LocalPartDots` only accept: `false`; the rest `true`).
  - `pub struct Tolerated { tolerance: Tolerance, offset: ByteOffset }` with `fn new`,
    `fn tolerance(self)`, `fn offset(self)`.
  - `pub struct Parsed<T> { value: T, tolerances: Vec<Tolerated> }` with `pub(crate) fn
    new(value: T, tolerances: Vec<Tolerated>) -> Self`, `fn value(&self) -> &T`,
    `fn into_value(self) -> T`, `fn tolerances(&self) -> &[Tolerated]`.
  - `lib.rs` declares every module `pub mod <name>;` and holds no other item; types are reached
    through their module (`zganda_domain::address::EmailAddress`).

- [ ] **Step 1: Write the failing tests** in `parsed.rs`'s and `problems.rs`'s `mod tests`:
  `only_the_repairs_that_change_text_say_so` (asserts `changes_text` for all six members),
  `problems_keep_every_error_in_order` (`Problems::from_vec(vec![a, b])` iterates `a, b`;
  `from_vec(vec![])` is `None`), `private_debug_prints_no_content`
  (`format!("{:?}", Private::new("alice"))` is `"<private>"`).
- [ ] **Step 2:** `mise exec -- cargo nextest run -p zganda-domain`. Expected: FAIL, the items do
  not exist.
- [ ] **Step 3: Add the libraries.** Move `winnow` and `trybuild` to `[workspace.dependencies]`
  and point testkit and app at them. Add Global Constraints' libraries to the domain's manifest,
  each with a one-line comment saying what it is for, and the dev-dependencies. Add
  `"thiserror", "thiserror-impl"` to every `allowed-duplicate-crates` with the reason comment.
  Update the domain's `description` (drop "still a placeholder").
- [ ] **Step 4: Implement** the items above. In a scratch `mod tests` case only (deleted before
  commit), derive one `strum::{Display, EnumString, EnumIter}` enum, one `enumset::EnumSetType`
  enum, one `thiserror::Error` enum, call `idna::domain_to_ascii`,
  `unicode_security::skeleton`, `icu_normalizer::ComposingNormalizerBorrowed::new_nfc()`,
  `icu_casemap::CaseMapperBorrowed::new()`, `unicode_segmentation::UnicodeSegmentation::graphemes`,
  `jiff::Timestamp::from_second`, a `winnow` `take_while`, and a sealed trait (`pub trait T:
  sealed::Sealed`, `mod sealed { pub trait Sealed {} }`), and run `mise exec -- just lint`.
  Record in the ledger which lints, if any, fire on generated code or on the sealed trait; a lint
  that fires and cannot be reshaped is a stop. Keep `PlaceholderCount` where it is until Task 9;
  if `definition_in_module_root` fires on it beside the new `mod` lines, move it unchanged to
  `src/placeholder.rs` behind `pub mod placeholder;` and update its four users' paths.
- [ ] **Step 5:** `mise exec -- just test` and `mise exec -- just lint`. Expected: PASS.
- [ ] **Step 6:** `mise exec -- just deny`. Expected: PASS (the licences are already allowed; if
  one is not, add it to `deny.toml` with the crates that need it).
- [ ] **Step 7:** Commit: `domain: add the error, tolerance and private-value frame`.

### Task 3: Identity and kinds

**Files:**
- Create: `crates/domain/src/id.rs`, `crates/domain/src/server_ref.rs`,
  `crates/domain/src/kind.rs`, `crates/domain/tests/integration/id.rs`,
  `crates/domain/tests/slow.rs`, `crates/domain/tests/ui/id_field_is_private.rs` (+ `.stderr`),
  `crates/testkit/src/generators/id.rs`
- Modify: `crates/domain/tests/integration.rs`, `crates/domain/Cargo.toml` (`[[test]] slow`),
  `crates/testkit/src/generators.rs`, `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `#[repr(transparent)] pub struct Id<K>(NonZeroU64, PhantomData<fn() -> K>)`:
    `fn from_raw(raw: u64) -> Result<Self, Problems<IdError>>`, `const fn get(self) ->
    NonZeroU64`; `Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug` written by hand with
    no bound on `K` (`Debug` prints `Id(42)`); `Display` decimal; `FromStr<Err =
    Problems<IdError>>`. `pub enum IdError { Zero, NotDecimal }`.
  - `pub struct ServerRef<K>(Box<[u8]>, PhantomData<fn() -> K>)`: `fn from_bytes(&[u8]) ->
    Result<Self, Problems<ServerRefError>>`, `fn as_bytes(&self) -> &[u8]`; `Clone, PartialEq, Eq,
    PartialOrd, Ord, Hash` by hand, by bytes; `Debug` prints `ServerRef(<n> octets)`; no text
    form. `pub enum ServerRefError { Empty, TooLong }`.
  - `pub enum Kind { Account, Mailbox, Message, Thread, Identity }`: `Debug, Clone, Copy,
    PartialEq, Eq, PartialOrd, Ord, Hash`, `strum::{Display, EnumString, EnumIter}` in lower case.
  - `pub trait Entity: sealed::Sealed { const KIND: Kind; }` and `pub trait Listed: Entity { type
    Filter: Clone + Eq + Debug; type Sort: Clone + Eq + Debug; }`, the seal private to the crate
    as Task 2 found lint-clean. Implementations arrive with the entities (Task 11).
  - Generators: `pub fn id<K>() -> impl Strategy<Value = Id<K>>`, `pub fn server_ref<K>() ->
    impl Strategy<Value = ServerRef<K>>`.

- [ ] **Step 1: Failing tests.** Unit: `zero_is_not_an_identifier`,
  `an_identifier_reads_back_from_its_decimal_text` (with `"42"`, `"0"`, `"-1"`, `"4x"`),
  `identifiers_of_any_kind_are_copy_send_and_sync` (a `fn assert_traits<T: Copy + Send + Sync>()`
  called with `Id<NotSync>` where `struct NotSync(Cell<u8>)`),
  `a_server_reference_holds_one_to_1024_octets` (0, 1, 1,024, 1,025 octets),
  `a_server_reference_debug_prints_only_its_length`, `kind_text_reads_back`; snapshot
  `id_text_form` of `Id::<()>::from_raw(42)`. Integration `id::props`:
  `printing_then_parsing_gives_the_same_identifier`, `ordering_agrees_with_the_number`.
  Slow: `tests/slow.rs` `mod tests { #[test] fn a_validated_value_cannot_be_built_outside_the_crate()
  { let cases = trybuild::TestCases::new(); cases.compile_fail("tests/ui/*.rs"); } }`, with
  `id_field_is_private.rs` building `Id::<u8>(NonZeroU64::MIN, PhantomData)`.
- [ ] **Step 2:** Run the fast group. Expected: FAIL, items missing.
- [ ] **Step 3: Implement** the items and the generators; add `DomainError::{Id, ServerRef}`.
- [ ] **Step 4:** `mise exec -- just test`; then the slow group for the domain with
  `TRYBUILD=overwrite`, read the written `.stderr` (it must name the private field), and run it
  again without the variable. Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add typed local and server identifiers`.

### Task 4: Numbers and points in time

**Files:**
- Create: `crates/domain/src/number.rs` and `crates/domain/src/number/{message_size,sort_order,row,count}.rs`,
  `crates/domain/src/time.rs`, `crates/domain/tests/integration/number.rs`,
  `crates/testkit/src/generators/number.rs`
- Modify: `crates/domain/tests/integration.rs`, `crates/testkit/src/generators.rs`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `MessageSize(u64)`, `SortOrder(u64)`, `Count(u64)`: no invariant, so `const fn new(u64) ->
    Self` and `const fn get(self) -> u64`; derive `Debug, Clone, Copy, PartialEq, Eq,
    PartialOrd, Ord, Hash`; `Display` and `FromStr` decimal.
  - `Row(u32)` (at most `ROW_MAX`) and `RowCount(NonZeroU32)` (at most `ROW_MAX`):
    `fn new(u32) -> Result<Self, Problems<NumberError>>`, `const fn get(self) -> u32`,
    `fn checked_add(self, RowCount) -> Option<Row>` on `Row`, `fn row_after(self, row: Row) ->
    Option<Row>` (the row past the last of a run) on `RowCount`; `Display`, `FromStr`.
    `pub enum NumberError { NotDecimal, TooLarge, Zero }`.
  - `ReceivedAt(jiff::Timestamp)` and `SentAt(jiff::Timestamp)`: `const fn new(Timestamp) ->
    Self`, `const fn timestamp(self) -> Timestamp`; `Display` RFC 3339 in UTC (jiff's
    `Timestamp` form, which ends in `Z`); `FromStr<Err = Problems<TimeError>>`.
    `pub enum TimeError { NotRfc3339 }`.
  - Generators: `row()`, `row_count()`, `received_at()`, `sent_at()` (whole seconds in
    `jiff::Timestamp`'s range).

- [ ] **Step 1: Failing tests.** `a_row_is_at_most_2_pow_31_minus_1` (2,147,483,647 accepted,
  2,147,483,648 refused), `a_row_count_is_never_zero`, `a_row_count_past_row_max_is_refused`,
  `adding_past_row_max_gives_none`, `a_time_prints_in_utc_with_z` (snapshot of
  `ReceivedAt` at `2026-01-02T03:04:05Z`), `a_time_with_an_offset_reads_as_the_same_instant`
  (`"2026-01-02T05:04:05+02:00"`). Integration `number::props`:
  `printing_then_parsing_gives_the_same_row`, `printing_then_parsing_gives_the_same_time`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::{Number, Time}`. If `jiff` with `alloc` alone
  cannot parse or print RFC 3339, stop (a feature beyond Global Constraints).
- [ ] **Step 4:** `mise exec -- just test`, `mise exec -- just lint`. Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add rows, counts, sizes and points in time`.

### Task 5: Text

**Files:**
- Create: `crates/domain/src/text.rs` and
  `crates/domain/src/text/{cut,nfc,mailbox_name,display_name,account_name,subject,preview,match_key}.rs`,
  `crates/domain/tests/integration/text.rs`, `crates/domain/tests/ui/text_field_is_private.rs`
  and `crates/domain/tests/ui/text_field_cannot_be_written.rs` (+ `.stderr` each),
  `crates/testkit/src/generators/text.rs`
- Modify: `crates/domain/tests/integration.rs`, `crates/testkit/src/generators.rs`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `pub(crate) fn cut_at_grapheme(text: &str, max_octets: usize) -> &str`: the longest prefix
    of whole grapheme clusters (UAX #29, extended) within `max_octets`.
  - `MailboxName`, `DisplayName`, `AccountName` (`#[repr(transparent)]`, private `Box<str>`,
    NFC, not empty), each with `fn typed(&str) -> Result<Self, Problems<TextError>>`,
    `fn received(&str) -> Result<Parsed<Self>, Problems<TextError>>`, `fn as_str(&self) ->
    &str`, `fn match_key(&self) -> MatchKey`. `typed` normalises to NFC, then refuses empty and
    over-bound text; `received` normalises, cuts at a grapheme boundary with a `TextCut`
    tolerance at the cut's offset, and refuses text that is empty before or after the cut.
  - `Subject` and `Preview`: as sent, never normalised, may be empty; `typed` refuses over-bound
    text, `received` cuts it; `as_str`; `Subject::match_key`.
  - `MatchKey`: private `Box<str>` under NFKC then full case folding (`icu_normalizer` NFKC,
    `icu_casemap` `fold_string`); `Eq, Ord, Hash`; `as_str`; no constructor from text other than
    the `match_key` methods, and no text type is built from it.
  - `pub enum TextError { Empty, TooLong }`.
  - Each type derives `Clone, PartialEq, Eq, PartialOrd, Ord, Hash`; names compare their NFC
    text, so two names equal under NFC are one value (IN-09).
  - Generators: `mailbox_name()`, `display_name()`, `account_name()`, `subject()`, `preview()`,
    and `unicode_text()` (any `String` drawn from `"\\PC*"` plus combining marks, ZWJ emoji and
    Hangul jamo sequences, for inputs).

- [ ] **Step 1: Failing tests.** Unit: `a_name_is_held_in_nfc` (`"e\u{301}"` and `"é"` give
  equal `MailboxName`s), `an_empty_name_is_refused`, `each_text_type_keeps_its_bound_and_refuses_one_past_it`
  (on `typed`, for all five types: 1,024 and 1,025 octets, 4,096 and 4,097 for `Subject`), `a_received_name_past_the_bound_is_cut_at_a_cluster_boundary`
  (1,023 ASCII octets then `"👩‍👩‍👧"`: the cut drops the whole family and reports `TextCut` at
  offset 1,023), `a_cluster_longer_than_the_bound_cannot_be_cut_to_a_name` (Review Focus 1),
  `a_subject_is_never_normalised` (`"e\u{301}"` keeps two code points),
  `an_empty_subject_is_a_subject`, `match_keys_ignore_case_and_compatibility_forms`
  (`"Straße"` and `"STRASSE"`; `"ﬁle"` and `"file"`), `text_debug_prints_no_content`;
  snapshot `mailbox_name_text_form`. Integration `text::props`:
  `typed_then_as_str_reads_back_the_same_name`, `whatever_typed_accepts_received_accepts_without_tolerance`,
  `received_twice_changes_nothing_more` (a second `received` of the first's text gives the same
  value and no tolerance), `a_cut_never_lands_inside_a_cluster` (the cut text's clusters are a
  prefix of the input's). trybuild: `MailboxName(Box::from("x"))` and assigning `name.0`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**, one type per file, sharing NFC and the cut through `nfc.rs` and
  `cut.rs`; add `DomainError::Text`.
- [ ] **Step 4:** Fast group, then the domain's slow group (accept the two `.stderr` files after
  reading them). Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add validated names, subjects and match keys`.

### Task 6: Registries and closed sets

**Files:**
- Create: `crates/domain/src/keyword.rs`, `crates/domain/src/mailbox_role.rs`,
  `crates/domain/src/mailbox_right.rs`, `crates/domain/src/service.rs`,
  `crates/domain/tests/integration/registry.rs`, `crates/testkit/src/generators/registry.rs`,
  `fuzz/fuzz_targets/keyword.rs`, `fuzz/seeds/keyword/*`
- Modify: `crates/domain/tests/integration.rs`, `crates/domain/tests/corpus.rs`,
  `crates/testkit/src/generators.rs`, `fuzz/Cargo.toml`, `fuzz/Cargo.lock`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `pub enum Keyword { Known(KnownKeyword), Other(KeywordName) }` with `fn typed(&str)`,
    `fn received(&str)` (repair: upper case lowered, `Tolerance::Lowered` at offset 0), `fn
    as_str(&self) -> &str`; a known name is always `Known`. `Debug` by hand: `Known(Seen)`,
    `Other(<private>)`. `Clone, PartialEq, Eq, PartialOrd, Ord, Hash`.
  - `pub enum KnownKeyword { Draft, Seen, Flagged, Answered, Forwarded, Phishing, Junk, NotJunk }`,
    strum text `$draft` … `$notjunk`.
  - `KeywordName`: private `Box<str>`, 1 to 255 octets of `%x21-7e` but `( ) { ] % * " \`, no
    upper case (RFC 8621 §4.1.1).
  - `pub enum KeywordError { Empty, TooLong, Forbidden { offset: ByteOffset }, UpperCase {
    offset: ByteOffset } }`.
  - `pub fn fuzz_one(bytes: &[u8])` in `keyword.rs`: for UTF-8 input whose `received` succeeds,
    asserts that `received` and `typed` of `as_str()` give the same value with no tolerance.
  - `pub enum MailboxRole { Known(KnownRole), Other(RoleName) }`, the same shape, with
    `KnownRole { Inbox, All, Archive, Drafts, Flagged, Junk, Sent, Trash, Important }` in lower
    case; `RoleName` has `KeywordName`'s grammar; `received` applies no repair; error
    `RoleError` with `KeywordError`'s variants.
  - `pub enum MailboxRight { MayReadItems, MayAddItems, MayRemoveItems, MaySetSeen,
    MaySetKeywords, MayCreateChild, MayRename, MayDelete, MaySubmit }`, `EnumSetType`, strum
    text in RFC 8621's camel case.
  - `pub enum Service { MailStore, Submission }`, `EnumSetType`, strum text.
  - Generators: `keyword()`, `mailbox_role()`, `mailbox_rights()`, `keyword_text()` (raw text
    for inputs, mixing known names in random case, valid and forbidden characters).

- [ ] **Step 1: Failing tests.** `the_eight_known_keywords_read_as_known`,
  `an_upper_case_known_keyword_from_a_server_is_known_and_lowered` and
  `an_upper_case_keyword_typed_by_the_user_is_refused` (Review Focus 4),
  `a_keyword_holds_1_to_255_octets`, `each_forbidden_character_is_refused_at_its_offset`
  (all eight, and `0x20`, `0x7f`, `"é"`), `an_unknown_keyword_debug_prints_no_content`,
  `the_nine_rights_read_back_from_their_text`, `roles_read_as_known_in_lower_case`; snapshots
  `keyword_text_form` (`$seen` and `$custom`). Integration `registry::props`:
  `keyword_text_reads_back`, `a_known_name_is_never_other`,
  `received_twice_changes_nothing_more`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::{Keyword, Role}`.
- [ ] **Step 4: The fuzz target.** `fuzz/fuzz_targets/keyword.rs` calls
  `zganda_domain::keyword::fuzz_one`; add its `[[bin]]`. Seeds, one file each named for what it
  is: `seen`, `seen-upper`, `custom`, `empty`, `forbidden-paren`, `space`, `del`, `max-255`,
  `over-255`, `not-utf8`. Rewrite `tests/corpus.rs` to build trials for every target of the
  domain with `files::fuzz_trials` and run them with `files::run`, one list of target names and
  checks (`placeholder_count` stays in it until Task 9).
- [ ] **Step 5:** Fast group (the replay shows `keyword` trials `seeds::…`); on
  `zganda-linux`, `mise exec -- just fuzz keyword 60`. Expected: no crash. Read anything the run
  found before keeping it.
- [ ] **Step 6:** Commit: `domain: add keywords, mailbox roles, rights and services`.

### Task 7: Domain names

**Files:**
- Create: `crates/domain/src/domain_name.rs`, `crates/domain/tests/data/IdnaTestV2.txt`,
  `crates/domain/tests/integration/domain_name.rs`, `LICENSES/Unicode-3.0.txt`,
  `crates/testkit/src/generators/domain_name.rs`, `fuzz/fuzz_targets/domain_name.rs`,
  `fuzz/seeds/domain_name/*`
- Modify: `REUSE.toml`, `crates/domain/tests/integration.rs`, `crates/domain/tests/corpus.rs`,
  `crates/testkit/src/generators.rs`, `fuzz/Cargo.toml`, `fuzz/Cargo.lock`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `DomainName`: private `Box<str>`, the ASCII form in lower case, at most `DOMAIN_MAX_OCTETS`.
    `fn typed(&str)` runs `idna::uts46::Uts46::to_ascii` with `AsciiDenyList::STD3`,
    `Hyphens::Check`, `DnsLength::Verify` (non-transitional is the crate's only mode), and
    refuses a trailing dot; `fn received(&str)` removes one trailing dot with
    `Tolerance::DomainTrailingDot`, then the same. `fn as_ascii(&self) -> &str`,
    `fn to_unicode(&self) -> String` (for display). Private content; `Clone, PartialEq, Eq,
    PartialOrd, Ord, Hash` on the ASCII form.
  - `pub enum DomainNameError { Empty, TooLong, NotIdna, DnsLength }`.
  - `pub fn fuzz_one(bytes: &[u8])`: for UTF-8 input whose `received` succeeds, asserts
    `typed(as_ascii())` and `typed(&to_unicode())` give the same value.
  - Generator: `domain_name()` (two to four labels from LDH ASCII and a fixed list of valid
    U-labels, built through `typed`).

- [ ] **Step 1: The conformance data.** Read the Unicode version of the locked IDNA mapping data
  from the `idna_adapter` and `icu_properties` crates in `Cargo.lock` (their changelogs in
  `references/ref-docs/`), download `https://www.unicode.org/Public/<version>/idna/IdnaTestV2.txt`
  into the test data path, record its version and SHA-256 in the file's REUSE entry comment,
  cover it in `REUSE.toml` as `Unicode-3.0` with the copyright line from its header, and add
  `LICENSES/Unicode-3.0.txt` with `reuse download Unicode-3.0`.
- [ ] **Step 2: Failing tests.** Unit: `a_unicode_domain_is_held_as_ascii_in_lower_case`
  (`"Bücher.Example"` → `"xn--bcher-kva.example"`, and `to_unicode` gives `"bücher.example"`),
  `an_xn_label_that_does_not_decode_is_refused` (`"xn--a.example"`, `"xn--ls8h-.example"`),
  `a_label_of_64_octets_is_refused`, `a_name_past_255_octets_is_refused`,
  `an_underscore_is_refused` (STD3), `a_trailing_dot_is_refused_when_typed_and_removed_when_received`,
  `domain_debug_prints_no_content`; snapshot `domain_name_text_form`. Integration
  `domain_name::tests::idna_conformance` reads the file and, for each row's `toAsciiN`
  column, asserts: a row with no status code is accepted by `typed` and gives that output in
  lower case, unless that output fails `idna::uts46::verify_dns_length(…, false)` or ends in a
  dot, when it is refused; a row with a status code is refused. The test counts the rows run and
  asserts the count is the file's row count. `domain_name::props`:
  `the_ascii_form_reads_back`, `the_unicode_form_reads_back_to_the_same_name`.
- [ ] **Step 3:** Run. Expected: FAIL.
- [ ] **Step 4: Implement**; add `DomainError::DomainName`.
- [ ] **Step 5: The fuzz target** `domain_name`, as in Task 6, with seeds `ascii`, `unicode`,
  `xn-valid`, `xn-broken`, `trailing-dot`, `two-dots`, `label-64`, `total-256`, `underscore`,
  `empty`, `not-utf8`; add it to `tests/corpus.rs`.
- [ ] **Step 6:** Fast group; `just reuse`; on `zganda-linux`,
  `mise exec -- just fuzz domain_name 60`. Expected: PASS, no crash.
- [ ] **Step 7:** Commit: `domain: add internationalised domain names`.

### Task 8: E-mail addresses

**Files:**
- Create: `crates/domain/src/address.rs` and
  `crates/domain/src/address/{grammar,local_part,host,email_address,print}.rs`,
  `crates/domain/tests/integration/address.rs`, `crates/testkit/src/generators/address.rs`,
  `fuzz/fuzz_targets/email_address.rs`, `fuzz/seeds/email_address/*`
- Modify: `crates/domain/tests/integration.rs`, `crates/domain/tests/corpus.rs`,
  `crates/testkit/src/generators.rs`, `fuzz/Cargo.toml`, `fuzz/Cargo.lock`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Consumes: `DomainName::{typed, received}` (Task 7), `Parsed`, `Tolerance` (Task 2).
- Produces:
  - `LocalPart`: private `Box<str>` holding the content without quoting, exactly as written
    otherwise; `fn as_str(&self) -> &str`; `fn to_text(&self) -> String`, quoted (with `\` before
    `"` and `\`) when the content is not a strict `Dot-string`. Equality is octet for octet.
  - `pub enum Host { Domain(DomainName), Ipv4(core::net::Ipv4Addr), Ipv6(core::net::Ipv6Addr) }`.
  - `EmailAddress { local_part: LocalPart, host: Host }`: `fn typed(&str) -> Result<Self,
    Problems<AddressError>>`, `fn received(&[u8]) -> Result<Parsed<Self>, Problems<AddressError>>`,
    `fn local_part(&self) -> &LocalPart`, `fn host(&self) -> &Host`, `fn to_text(&self) ->
    String` (`local@host`, ASCII host, `[a.b.c.d]` or `[IPv6:…]` for literals). Private content.
  - `pub enum AddressError { InputTooLong, NotUtf8 { offset: ByteOffset }, Syntax { offset:
    ByteOffset }, LocalPartTooLong, AddressTooLong, UnsupportedLiteral, Domain(DomainNameError) }`.
  - `pub fn fuzz_one(bytes: &[u8])` in `address.rs`.
  - Generators: `email_address()` (through `typed`, from generated strict local parts, some
    quoted, some UTF-8, and `domain_name()` or literals), `address_text_strict()` (text
    `typed` accepts) and `address_bytes()` (arbitrary-looking bytes near the grammar, for
    inputs).
- The grammar (`grammar.rs`, private, `winnow` over `&[u8]`, one combinator per rule named after
  it with its section in the doc comment): `Mailbox`, `Local-part`, `Dot-string`, `Atom`,
  `atext` with `UTF8-non-ascii` (RFC 6531 §3.3), `Quoted-string`, `QcontentSMTP`,
  `quoted-pairSMTP`, `qtextSMTP`, `address-literal`, `IPv4-address-literal`,
  `IPv6-address-literal`, `General-address-literal` (parsed, then `UnsupportedLiteral`: no tag
  but `IPv6` is registered). The domain's text is handed to `DomainName`. UTF-8 is checked
  where `UTF8-non-ascii` is read. No comments, no obsolete forms, no recursion.
- **Order of work in `received`:** refuse input past `RECEIVED_INPUT_MAX_OCTETS`; strip surrounding
  SP, HTAB, CR and LF (`SurroundingWhiteSpace` at offset 0 or where the trailing run starts);
  parse with the lenient `Dot-string` (empty atoms allowed: `LocalPartDots` at the first stray
  dot); a local part's printed form over 64 octets and up to 255 gives `LongLocalPart`; the
  domain through `DomainName::received`, its tolerance offset shifted to the whole input. A
  local part's length is measured on its printed form. `typed` applies none of these and checks
  the three limits, returning every limit broken together.

- [ ] **Step 1: Failing tests.** Unit: `a_plain_address_reads_and_prints`,
  `needless_quotes_are_removed_so_both_forms_are_one_address` and
  `a_quoted_local_part_with_a_space_prints_its_quotes_again` (Review Focus 5),
  `a_utf8_local_part_and_a_unicode_domain_are_read` (`"θσερ@παράδειγμα.δοκιμή"`),
  `address_literals_are_read` (`"a@[192.0.2.1]"`, `"a@[IPv6:2001:db8::1]"`),
  `a_general_address_literal_is_refused`, `a_local_part_of_64_octets_is_typed_and_65_is_refused`,
  `a_local_part_of_65_to_255_octets_is_received_and_accepted`,
  `a_local_part_of_256_octets_is_refused_even_when_received`,
  `doubled_leading_and_trailing_dots_are_accepted_only_when_received`,
  `surrounding_white_space_and_a_trailing_domain_dot_are_removed_only_when_received` (each
  tolerance and its offset asserted), `invalid_utf8_is_refused_at_its_offset`,
  `an_address_past_254_octets_is_refused_when_typed`,
  `a_long_local_part_and_a_long_domain_are_both_reported` (TR 38),
  `input_past_1024_octets_is_refused_before_it_is_read`, `address_debug_prints_no_content`;
  snapshot `email_address_text_form` (three addresses: plain, quoted, literal).
  Integration `address::props`: `printing_then_reading_gives_the_same_address`,
  `whatever_typed_accepts_received_accepts_without_tolerance`,
  `received_twice_changes_nothing_more` (the second pass reports no tolerance whose
  `changes_text` is true, and the same value), `received_never_panics_on_any_bytes`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::Address`.
- [ ] **Step 4: The fuzz target** `email_address`: `fuzz_one` runs `received`; on success it
  asserts the received-twice law on `to_text()`, and that `typed(to_text())`, when it succeeds,
  gives the same value; and for UTF-8 input that `typed` accepts, `received` accepts with no
  tolerance and the same value. Seeds: `plain`, `quoted`, `quoted-needless`, `quoted-space`,
  `utf8-local`, `idn-domain`, `ipv4-literal`, `ipv6-literal`, `general-literal`,
  `doubled-dots`, `leading-dot`, `local-255`, `local-256`, `trailing-dot`, `surrounding-space`,
  `no-at`, `two-ats`, `nul`, `empty`, `not-utf8`. Add it to `tests/corpus.rs`.
- [ ] **Step 5:** Fast group; on `zganda-linux`, `mise exec -- just fuzz email_address 60`.
  Expected: PASS, no crash.
- [ ] **Step 6:** Commit: `domain: add e-mail addresses with typed and received paths`.

### Task 9: The placeholder leaves

**Files:**
- Modify: `crates/domain/src/lib.rs` (or delete `src/placeholder.rs`),
  `crates/domain/tests/corpus.rs`, `crates/domain/tests/integration.rs`,
  `crates/testkit/src/generators.rs`, `crates/app/src/lib.rs:150-200`,
  `crates/bench/benches/parse.rs`, `crates/bench/benches/parse_instructions/{main,groups}.rs`,
  `fuzz/Cargo.toml`, `fuzz/Cargo.lock`
- Delete: `fuzz/fuzz_targets/placeholder_count.rs`, `fuzz/seeds/placeholder_count/`

**Interfaces:**
- Consumes: `EmailAddress::received` (Task 8).

- [ ] **Step 1:** Remove `PlaceholderCount`, `PlaceholderError` and the placeholder's
  `fuzz_one`; the generator `placeholder_count`; the target, its seeds and its line in
  `tests/corpus.rs`; and the old property in `tests/integration.rs`.
- [ ] **Step 2:** In `zganda-app`'s model test, draw the service's answer from `any::<u32>()`
  where it drew `placeholder_count()`; the event carries a `u32` and no domain type.
- [ ] **Step 3: Benchmarks.** `parse.rs` times `receive_an_address`:
  `EmailAddress::received(black_box(b"first.last@mail.example.com"))`. `groups.rs` counts the
  same call in a group named `receive_an_address`; module and function doc comments name what
  is measured. On `zganda-linux`, run `mise exec -- just bench` once with a high temporary limit
  to read the instruction count, set the limit to that count plus about 10 %, rewrite the
  comment above the group with the new count, and run again. Expected: PASS under the limit.
- [ ] **Step 4:** `mise exec -- just test`, `mise exec -- just lint`, `mise exec -- just bench`
  on the host (criterion runs), and `git grep -n -i "placeholder_count\|PlaceholderCount"` in
  code. Expected: PASS, and no match outside the frozen records in `docs/`.
- [ ] **Step 5:** Commit: `domain: remove the placeholder and measure the address reader`.

### Task 10: Spoofing checks

**Files:**
- Create: `crates/domain/src/spoof.rs` and `crates/domain/src/spoof/{skeleton,warning,profile}.rs`,
  `crates/domain/tests/integration/spoof.rs`

**Interfaces:**
- Consumes: `DomainName`, `LocalPart`, `DisplayName`.
- Produces:
  - `Skeleton`: private `Box<str>`, UTS #39 §4's skeleton through `unicode_security::skeleton`;
    `Eq, Hash, Ord`; Debug by name only. `skeleton(&self) -> Skeleton` on `DomainName` (of its
    Unicode form), `LocalPart` and `DisplayName`.
  - `pub enum SpoofWarning { DomainRestrictionLevel, LocalPartNotNfkc, LocalPartNotDotAtom,
    LocalPartCharacterNotAllowed, LocalPartRestrictionLevel, LocalPartMixedNumbers,
    NameBidiControl, NameNonspacingMarks }`, `EnumSetType`, strum text.
  - `spoof_warnings(&self) -> EnumSet<SpoofWarning>` on the same three types, from UTS #39 §3.3:
    the domain's Unicode form above `PROFILE_RESTRICTION_LEVEL`
    (`RestrictionLevel::ModeratelyRestrictive`); the local part not in NFKC, not a strict
    `dot-atom-text` with §3.3's extended `atext`, holding a character above U+007F without
    `Identifier_Status=Allowed` or starting with one that is not `XID_Start`, above the
    restriction level, or with mixed decimal number systems (§5.3); the name holding a
    bidirectional control other than LRM, RLM and ALM, or more than four nonspacing marks in a
    row or two equal ones in a row.

- [ ] **Step 1: Search once more** (SPEC §6) for a maintained crate that implements §3.3 or
  Mixed_Number_Detection on crates.io and lib.rs; record what was found in the ledger. §5.3
  needs each digit's numeric value and its system's zero, which neither `unicode-security` nor
  the standard library gives. If no approved library serves it, **stop and ask the developer**
  one question: use `icu_properties` (already in the lock through `idna`) directly, which needs
  their approval, or leave `LocalPartMixedNumbers` out and record the omission as a departure
  under UTS-39-C1.2-2 in `docs/STANDARDS.md`. Continue with the rest meanwhile.
- [ ] **Step 2: Failing tests.** `a_cyrillic_a_looks_like_a_latin_a` (skeletons of `"pаypal"`
  with U+0430 and `"paypal"` are equal), `a_mixed_script_domain_is_flagged`
  (`"pаypal.example"`), `a_single_script_domain_is_not_flagged` (`"bücher.example"`,
  `"παράδειγμα.δοκιμή"`), `a_local_part_with_a_bidi_control_is_flagged`
  (`LocalPartCharacterNotAllowed` for U+202E via `received`), `a_local_part_not_in_nfkc_is_flagged`
  (`"ﬁle"`), `doubled_dots_in_a_local_part_are_flagged`, `a_name_with_an_isolate_override_is_flagged`
  (U+2066), `lrm_in_a_name_is_not_flagged`, `five_nonspacing_marks_in_a_name_are_flagged`,
  `two_equal_nonspacing_marks_in_a_row_are_flagged`, and, if kept,
  `arabic_indic_and_ascii_digits_together_are_flagged` (`"a٠0"`). Integration `spoof::props`:
  `equal_values_have_equal_skeletons`, `an_ascii_dot_atom_local_part_has_no_warning`.
- [ ] **Step 3:** Run. Expected: FAIL.
- [ ] **Step 4: Implement.**
- [ ] **Step 5:** Fast group. Expected: PASS.
- [ ] **Step 6:** Commit: `domain: add confusable skeletons and spoofing warnings`.

### Task 11: The first mail entities

**Files:**
- Create: `crates/domain/src/entity.rs` and
  `crates/domain/src/entity/{account,mailbox,message,envelope,thread,identity}.rs`,
  `crates/domain/tests/integration/entity.rs`, `crates/testkit/src/generators/entity.rs`
- Modify: `crates/domain/src/kind.rs` (the `Entity` and `Listed` implementations),
  `crates/domain/tests/integration.rs`, `crates/testkit/src/generators.rs`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Consumes: Tasks 3 to 8.
- Produces (each entity: private fields, accessors named after the fields, `fn new(parts:
  XParts) -> Result<Self, Problems<XError>>`, `XParts` a struct with public fields and no
  invariant, hand-written `Debug` naming the type and its `Id` only, `Clone, PartialEq, Eq`):
  - `Account` / `AccountParts { id: Id<Account>, name: AccountName, services: EnumSet<Service> }`;
    `AccountError::NoService`.
  - `Mailbox` / `MailboxParts { id, account: Id<Account>, parent: Option<Id<Mailbox>>, name:
    MailboxName, role: Option<MailboxRole>, sort_order: SortOrder, rights:
    EnumSet<MailboxRight>, subscription: Subscription }`; `pub enum Subscription { Subscribed,
    Unsubscribed }`; `MailboxError::OwnParent`.
  - `Thread` / `ThreadParts { id, account }`; it cannot fail, so `fn new(parts) -> Self`.
  - `Message` / `MessageParts { id, account, thread: Id<Thread>, mailboxes:
    NEBTreeSet<Id<Mailbox>>, keywords: BTreeSet<Keyword>, size: MessageSize, received_at:
    ReceivedAt, attachments: Attachments, preview: Preview, envelope: Envelope }`;
    `pub enum Attachments { Present, Absent }`; `MessageError::{TooManyMailboxes,
    TooManyKeywords}`.
  - `pub enum Header<T> { Absent, Unreadable, Present(T) }`, deriving what `T` has, with
    `Debug` that prints the variant and delegates to `T`'s `Debug`.
  - `Correspondent { name: Option<DisplayName>, address: CorrespondentAddress }` with `fn new`,
    accessors; `pub enum CorrespondentAddress { Valid(EmailAddress), Unreadable(UnreadableText) }`;
    `UnreadableText`: private `Box<str>` cut at a grapheme boundary to `UNREADABLE_MAX_OCTETS`
    by `UnreadableText::received(&str) -> Parsed<Self>`, the only path.
  - `Correspondents`: a private `Vec<Correspondent>` of at most `MAX_CORRESPONDENTS`, may be
    empty; `fn new(Vec<Correspondent>) -> Result<Self, Problems<EnvelopeError>>`, `fn iter`.
  - `MessageIdValue`: private `Box<str>`, not empty, at most `MESSAGE_ID_MAX_OCTETS`, compared
    octet for octet, no grammar; `fn new(&str) -> Result<Self, Problems<EnvelopeError>>`,
    `as_str`. It has one path, as no user types one.
  - `MessageIdList`: a private `NEVec<MessageIdValue>` of at most `MAX_REFERENCES`.
  - `Envelope` / `EnvelopeParts { from, sender, reply_to, to, cc, bcc: Header<Correspondents>,
    subject: Header<Subject>, sent_at: Header<SentAt>, message_id: Header<MessageIdValue>,
    in_reply_to: Header<MessageIdList>, references: Header<MessageIdList> }`;
    `EnvelopeError::{Empty, TooLong, TooMany}`.
  - `Identity` / `IdentityParts { id, account, name: Option<DisplayName>, address: EmailAddress,
    reply_to: Correspondents, bcc: Correspondents, removal: Removal }`; `pub enum Removal {
    Allowed, Refused }`; it cannot fail beyond its parts, so `fn new(parts) -> Self`.
  - `impl Entity` for the five with their `Kind`. `Listed` is implemented in Task 13, which
    defines the filter and sort types it names.
  - Generators: `account()`, `mailbox()`, `thread()`, `message()`, `envelope()`, `identity()`,
    `correspondent()`.

- [ ] **Step 1: Failing tests.** `an_account_needs_a_service`, `a_mailbox_cannot_be_its_own_parent`,
  `a_message_with_too_many_keywords_and_mailboxes_reports_both` (TR 38),
  `a_missing_an_unreadable_and_a_real_date_are_three_values`, `an_empty_subject_is_present`,
  `an_unreadable_address_keeps_its_raw_text_cut_to_998_octets`,
  `an_unreadable_address_cannot_become_an_email_address` (a compile-level fact shown by
  `CorrespondentAddress` having no conversion; the test matches both variants),
  `a_message_id_value_is_compared_octet_for_octet`, `a_message_id_value_of_999_octets_is_refused`,
  `correspondents_past_10000_are_refused`, `references_past_1000_are_refused`,
  `keywords_and_mailboxes_at_1024_are_kept`,
  `entity_debug_prints_only_the_type_and_identifier` (a message whose subject is
  `"secret"`: `Debug` lacks it), `each_entity_names_its_kind`. Integration `entity::props`:
  `every_generated_message_rebuilds_from_its_own_parts` (accessors back into `MessageParts`,
  `new` gives an equal value).
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::{Account, Mailbox, Message, Envelope}`.
- [ ] **Step 4:** Fast group. Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add accounts, mailboxes, messages, threads and identities`.

### Task 12: Change sets

**Files:**
- Create: `crates/domain/src/change.rs`, `crates/domain/tests/integration/change.rs`,
  `crates/testkit/src/generators/change.rs`
- Modify: `crates/domain/tests/integration.rs`, `crates/testkit/src/generators.rs`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `Changes<K>`: private `created`, `updated`, `destroyed: BTreeSet<Id<K>>`, disjoint;
    `fn new(created, updated, destroyed) -> Result<Self, Problems<ChangeError>>`,
    `fn created(&self) -> &BTreeSet<Id<K>>` and the two others, `fn is_empty`, `fn then(&self,
    later: &Self) -> Result<Self, Problems<ChangeError>>`; `Default` (empty), `Clone, PartialEq,
    Eq, Debug` by hand with no bound on `K`.
  - `pub enum ChangeError { Overlap { kind: Kind }, Reused { kind: Kind } }`; the `kind` comes
    from `K::KIND`, so the impl blocks that can fail bound `K: Entity` (the struct itself does
    not).
  - `ChangeSet { accounts: Changes<Account>, mailboxes: Changes<Mailbox>, messages:
    Changes<Message>, threads: Changes<Thread>, identities: Changes<Identity> }` with private
    fields, `fn new(ChangeSetParts) -> Self`, accessors, `fn then`, `Default`. Its own code
    destructures it in full, with no `..`.
- The table `then` follows, earlier × later: created+updated = created; created+destroyed =
  nothing; updated+updated = updated; updated+destroyed = destroyed; created+created,
  updated+created, destroyed+created, destroyed+updated, destroyed+destroyed = `Reused`; an
  identifier on one side only keeps its state.
- Generators: `changes<K: Entity>()` (three disjoint sets from a small identifier range, so that
  sides overlap often), `change_set()`.

- [ ] **Step 1: Failing tests.** One unit test per cell of the table (eleven, Review Focus 2),
  `overlapping_sets_are_refused`, `empty_is_the_identity_on_both_sides`. Integration
  `change::props`: `where_both_groupings_succeed_they_are_equal`, `empty_is_an_identity`,
  `a_successful_then_keeps_the_sets_disjoint`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::Change`.
- [ ] **Step 4:** Fast group. Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add change sets and how they combine`.

### Task 13: View definitions

**Files:**
- Create: `crates/domain/src/view.rs` and `crates/domain/src/view/{list,filter,record,aggregate}.rs`
- Modify: `crates/domain/src/kind.rs` (`impl Listed for Mailbox` and `for Message`)

**Interfaces:**
- Produces:
  - `ListView<K: Listed> { filter: K::Filter, sort: K::Sort }` with `fn new`, accessors,
    `Clone, PartialEq, Eq, Debug` by hand.
  - `MailboxFilter { account: Id<Account> }`; `pub enum MailboxSort { ServerOrderThenName }`
    (the name order is a collation the store applies).
  - `MessageFilter { mailbox: Id<Mailbox>, keyword: Option<KeywordCondition> }`;
    `pub enum KeywordCondition { Has(Keyword), Lacks(Keyword) }`;
    `MessageSort { by: MessageSortKey, direction: Direction }`; `pub enum MessageSortKey {
    ReceivedAt }`; `pub enum Direction { Ascending, Descending }`.
  - `pub enum ListDefinition { Mailboxes(ListView<Mailbox>), Messages(ListView<Message>) }`.
  - `pub enum RecordDefinition { Mailbox(Id<Mailbox>), Message(Id<Message>) }`.
  - `pub enum AggregateDefinition { MessageCount(MessageFilter) }`; unread is `MessageFilter`
    with `Lacks(Keyword::Known(KnownKeyword::Seen))`.
  - `pub enum ViewDefinition { List(ListDefinition), Record(RecordDefinition),
    Aggregate(AggregateDefinition) }`; `Id<ViewDefinition>` names an open view.
  - Everything derives `Debug, Clone, PartialEq, Eq` (a definition holds identifiers and known
    keywords; a filter on an `Other` keyword prints through `Keyword`'s own `Debug`).

- [ ] **Step 1: Failing tests.** `an_unread_count_is_a_count_of_messages_lacking_seen`,
  `a_definition_names_its_kind_without_a_wildcard` (a test-local function matching
  `ViewDefinition` and its inner enums in full), `listed_kinds_tie_filters_to_their_entity`
  (a generic test function `fn takes<K: Listed>(_: ListView<K>)` called with both views).
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Fast group. Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add view definitions for mailboxes and messages`.

### Task 14: Diffs and the law of views

**Files:**
- Create: `crates/domain/src/diff.rs` and `crates/domain/src/diff/{list,record,aggregate,apply}.rs`,
  `crates/domain/tests/integration/diff.rs`, `crates/domain/tests/ui/diff_variant_fields_are_private.rs`
  (+ `.stderr`), `crates/testkit/src/generators/diff.rs`
- Modify: `crates/domain/tests/integration.rs`, `crates/testkit/src/generators.rs`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `pub enum ListDiff<K> { Inserted(Inserted<K>), Removed(Removed), Moved(Moved),
    Changed(Changed), Reset(Reset<K>) }`.
  - `Inserted<K> { at: Row, ids: NEVec<Id<K>> }` with `fn new(at, ids) -> Result<Self,
    Problems<DiffError>>` (refuses more than `ROW_MAX` identifiers), `fn at`, `fn ids`.
  - `Removed { at: Row, count: RowCount }`, `Changed { at: Row, count: RowCount }`: `fn new` and
    accessors; `fn new` refuses a run whose end passes `ROW_MAX`.
  - `Moved { from: Row, count: RowCount, to: Row }`: `to` is the row the first moved identifier
    has afterwards; `fn new` refuses `from == to` (a move that moves nothing).
  - `Reset<K> { ids: Vec<Id<K>> }` (at most `ROW_MAX`), `fn new`, `fn ids`.
  - `pub fn apply<K>(list: &mut Vec<Id<K>>, diff: &ListDiff<K>) -> Result<(), Problems<DiffError>>`:
    leaves `list` untouched on error (TR 20). Fits when: `Inserted.at ≤ len`; `Removed`,
    `Changed` and `Moved`'s source run lie inside `0..len`; `Moved.to + count ≤ len`.
  - `pub enum Presence { Present, Absent }`; `pub enum RecordDiff { Changed, Reset(Presence) }`;
    `pub fn apply_record(state: &mut Presence, diff: RecordDiff) -> Result<(),
    Problems<DiffError>>` (`Changed` fits only when `Present`).
  - `pub enum AggregateDiff { Reset(Count) }`; `pub fn apply_aggregate(state: &mut Count, diff:
    AggregateDiff)` (always fits).
  - `pub enum DiffError { DoesNotFit, MovesNothing, PastRowMax }`.
  - Generator: `list_and_fitting_diffs()` produces a starting `Vec<Id<()>>` and a sequence of
    steps (insert, remove, move, change, reset) each drawn to fit the list as the reference
    leaves it.

- [ ] **Step 1: Failing tests.** Unit: `moving_the_first_two_of_five_to_row_3`
  (`[0,1,2,3,4]` → `[2,3,4,0,1]`), `moving_the_last_two_of_five_to_row_0`
  (→ `[3,4,0,1,2]`), `moving_to_the_last_row` (Review Focus 3), `a_move_to_its_own_row_cannot_be_built`,
  `a_zero_count_cannot_be_built` (via `RowCount::new(0)`), `an_insert_past_the_end_does_not_fit_and_changes_nothing`,
  `a_reset_always_fits`, `a_record_change_fits_only_when_present`. Integration `diff::models`:
  `apply_agrees_with_the_reference_after_every_step` (the reference is a `Vec` edited by plain
  `Vec` operations; a closed `enum Step`; the invariant: list equals reference after each
  step) and `diff::props`: `a_diff_that_does_not_fit_leaves_the_list_untouched`. trybuild:
  building `Moved { from, count, to }` with a struct literal from outside.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::Diff`.
- [ ] **Step 4:** Fast group, then the domain's slow group (accept the new `.stderr` after
  reading it). Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add list, record and aggregate diffs with apply`.

### Task 15: Commands and operations

**Files:**
- Create: `crates/domain/src/command.rs` and
  `crates/domain/src/command/{action,operation,expand}.rs`,
  `crates/domain/tests/integration/command.rs`, `crates/testkit/src/generators/command.rs`
- Modify: `crates/domain/tests/integration.rs`, `crates/testkit/src/generators.rs`,
  `crates/domain/src/error.rs`

**Interfaces:**
- Produces:
  - `Command { account: Id<Account>, action: Action }` with `fn new`, accessors.
  - `pub enum Action { SetKeywords(SetKeywords), Move(Move), Delete(Delete) }`.
  - `SetKeywords { messages: NEBTreeSet<Id<Message>>, add: BTreeSet<Keyword>, remove:
    BTreeSet<Keyword> }`: `fn new` refuses overlapping sets and both empty
    (`CommandError::{KeywordInBoth, NothingToChange}`).
  - `Move { messages, from: Id<Mailbox>, to: Id<Mailbox> }`: `fn new` refuses `from == to`
    (`CommandError::SameMailbox`).
  - `Delete { messages }`: `fn new` cannot fail.
  - `pub enum Operation { MailStore(MailStoreOperation) }` with `fn service(&self) -> Service`.
  - `pub enum MailStoreOperation { SetKeywords { messages, add, remove }, ReplaceMailbox {
    messages, from, to }, FileAlone { messages, mailbox: Id<Mailbox> }, Destroy { messages } }`,
    each holding `NEBTreeSet<Id<Message>>`.
  - `AccountFacts { trash: Option<Id<Mailbox>>, only_in_trash: BTreeSet<Id<Message>> }`, public
    fields (plain data handed in by the caller that holds the store).
  - `pub fn expand(command: &Command, facts: &AccountFacts) -> NEVec<Operation>`: `SetKeywords`
    → one `SetKeywords`; `Move` → one `ReplaceMailbox`; `Delete` with a trash → `FileAlone`
    in the trash for the messages not in `only_in_trash`, and `Destroy` for those in it, each
    present only when its set is non-empty; `Delete` with no trash → one `Destroy` of them all.
  - Every type derives `Debug, Clone, PartialEq, Eq` (they hold identifiers and keywords).
  - Generators: `command()`, `account_facts_for(&Command)`.

- [ ] **Step 1: Failing tests.** `set_keywords_expands_to_one_operation`,
  `move_expands_to_replacing_one_mailbox`, `delete_files_messages_elsewhere_in_the_trash_alone`,
  `delete_destroys_messages_only_in_the_trash`, `delete_with_both_kinds_gives_both_operations`,
  `delete_without_a_trash_destroys_everything`, `a_keyword_added_and_removed_is_refused`,
  `a_move_to_the_same_mailbox_is_refused`, `every_operation_names_the_mail_store`.
  Integration `command::props`: `expand_never_returns_an_empty_list` (from the type, and that
  every message of the command appears in exactly one operation), `expand_is_deterministic`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement**; add `DomainError::Command`.
- [ ] **Step 4:** Fast group. Expected: PASS.
- [ ] **Step 5:** Commit: `domain: add commands, operations and their expansion`.

### Task 16: The architecture and the strategy files

**Files:**
- Modify: `ARCHITECTURE.md` (§7), `docs/Domain_Modelling.md`, `docs/Type-Rules.md`,
  `docs/Error_Handling.md`, `docs/Data.md`, `AGENTS.md`

- [ ] **Step 1: `ARCHITECTURE.md` §7,** as SPEC §7 words it: in "Construction is the only proof
  of validity", a value comes from a constructor that returns `Result`, and the store builds its
  values through the same constructors; "Provenance decides strictness" gains that a typed and a
  received value are one type with one invariant, the typed path adding the standard's strict
  rules.
- [ ] **Step 2: `Domain_Modelling.md`:** rule 2 becomes the hand-written form (a
  `#[repr(transparent)]` struct with a private field, in a module of its own, with `typed` and
  `received` leading to one private constructor; review watches the module itself, where the
  field can be reached); rule 4 drops `nutype`'s validators; rule 5 drops its `nutype`
  sentence; rule 6 becomes `Id<K>` over `NonZeroU64` with a `PhantomData<fn() -> K>` marker;
  rule 7 names `NEBTreeSet` for sets; the Shape example is rewritten from the real `Id<K>`,
  `MailboxName` and `SetKeywords`; `nutype` joins "Not used" with D3's reason.
- [ ] **Step 3: `Type-Rules.md`:** rule 80 becomes "every value type with a natural text form
  has a stable, human-readable one that round-trips, alongside `Debug`; composite types have
  `Debug` only"; remove the blank line that opens the file.
- [ ] **Step 4: `Error_Handling.md` rule 2** gains: a crate with several modules gives each its
  own `enum` and wraps them in the crate's, and a function that can find several independent
  errors returns them together (`Problems<E>`).
- [ ] **Step 5: `Data.md`:** rule 14 says the nine `jiff` bans arrive with the first crate that
  enables `jiff`'s `std` feature; rule 15's last sentence becomes "if that fails too the date is
  unreadable, which is neither absent nor any date"; rule 16 or 17 names `MatchKey` as the
  derived key.
- [ ] **Step 6: `AGENTS.md`:** under "How the code does things", a line for
  `docs/Type-Rules.md`: the rules every type obeys.
- [ ] **Step 7:** `mise exec -- just fmt-check` and `mise exec -- just ci` (or the locked-rbw
  form). Expected: PASS.
- [ ] **Step 8:** Commit: `docs: state the domain's construction rules as built`.

### Task 17: The records

**Files:**
- Modify: `docs/DEPENDENCIES.md`, `docs/STANDARDS.md`, `references/standards.toml`,
  `docs/THREAT-MODEL.md`, `docs/TESTING.md`, `docs/ANALYZER-CONFIG.md`

- [ ] **Step 1: `DEPENDENCIES.md`:** each library of Global Constraints marked "in the lock:
  `zganda-domain`"; `nutype`'s row records that it is not adopted, with D3's reason; `jiff`'s
  row moves the nine `disallowed-methods` entries and their planted violation to the first crate
  that enables `std`; `winnow` and `trybuild` name both their users; `nonempty-collections`
  names `NEBTreeSet`.
- [ ] **Step 2: `STANDARDS.md`:** the rows of SPEC §8, each with how it is met here, and any
  departure Task 10 recorded.
- [ ] **Step 3: `references/standards.toml`:** add RFC 8457 to the mail area beside 6154 and its
  SHA-256 after `just reference` fetches it; run `just reference` and confirm the file is held in
  `references/ref-standards/`.
- [ ] **Step 4: `THREAT-MODEL.md`:** IN-09's text becomes "equality uses NFC; a key under NFKC
  and case folding may be derived for matching and search, and is never shown, sent or used as
  the text"; IN-09 and IN-10 marked met at stage 5; MD-08's rules marked met for stage 5;
  IN-01, IN-02 and IN-15 gain what shows them here (SPEC §10).
- [ ] **Step 5: `TESTING.md`:** rule 8 gains "a value's own text form is a format, and a
  snapshot locks it"; the fuzzer's table row names `email_address`, `domain_name` and `keyword`
  in place of `placeholder_count`; `trybuild`'s row names `zganda-domain`.
- [ ] **Step 6: `ANALYZER-CONFIG.md`:** `thiserror` and `thiserror-impl` among the allowed
  duplicates, with the reason.
- [ ] **Step 7:** `mise exec -- just ci`. Expected: PASS.
- [ ] **Step 8:** Commit: `docs: record the domain's libraries, standards and threats met`.

### Task 18: Closing

Every row is shown on the branch's last commit (`opening-and-closing-stages`, Closing).

- [ ] **Step 1: Planted violations,** each in the working tree, run, recorded with date,
  machine, command and what was seen in `docs/ANALYZER-CONFIG.md`'s verification log, and
  reverted:
  - `let _: std::io::Result<Vec<u8>> = std::fs::read("x");` in `crates/domain/src/id.rs`;
    `mise exec -- just lint`. Expected: `disallowed_methods` fails.
  - `tokio = "1"` in the domain's `[dependencies]`; `mise exec -- just deny`. Expected: the ban
    on `tokio`'s wrappers fails.
  - A `_ =>` arm in a `match` over `Kind`; `mise exec -- just lint`. Expected:
    `wildcard_enum_match_arm` fails.
- [ ] **Step 2:** Commit the log rows: `docs: log the domain's planted violations`. Every later
  step runs on that commit; if a later step changes anything, repeat Step 1 on the new last
  commit.
- [ ] **Step 3:** `fish -c 'just ci'` on the host; on `zganda-linux`, `mise exec -- just ci`.
  Expected: PASS on both.
- [ ] **Step 4:** `mise exec -- just test-slow` on the host and on `zganda-linux` (which ends with
  every fuzz target for 60 s). Expected: PASS in one run each; after any failure, fix and run
  the whole group again.
- [ ] **Step 5:** `mise exec -- just snapshots`. Expected: PASS, no snapshot changed or unread.
- [ ] **Step 6:** `mise exec -- just mutation main`; read each missed mutant, then kill it with a
  test or note it, with why it stands, for the pull request.
- [ ] **Step 7:** Walk `docs/THREAT-MODEL.md` §10's checklist for the stage and write the answers
  into the pull request draft; confirm each record of SPEC §5.14 is made and `ARCHITECTURE.md`
  changed only as SPEC §7 agreed.
- [ ] **Step 8:** Record the runs of Steps 3 to 6 in `docs/TESTING.md`'s verification log;
  commit `docs: log the domain's closing runs` and repeat Step 3 on it.
- [ ] **Step 9:** Ask the developer one question with the question tool: whether to push the
  branch and open the pull request (rule 12). The pull request body says briefly what the change
  does, with no stage, plan, spec, task or AI line.
