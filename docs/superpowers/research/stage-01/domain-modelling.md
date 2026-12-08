# Stage 1 research: domain modelling

Today is 2026-12-09. "Verified" means read or run today (the source under `~/.cargo/registry/src/`,
the crates.io API, the RustSec database clone at its 2026-12-08 commit, or a scratch build under
`/private/tmp/claude-501/s/713062087652/scratchpad/stage1/domain-modelling/`). "Recalled" means
memory, unchecked. Facts about a crate's maintenance are verified from crates.io unless marked.

## 1. The strategy proposed

The domain crate's job is P3 and P4: a value that exists is valid, and text is recognised once. The
hand-written form of this costs little in Rust, and the scratch builds show the crates save less
than they promise on the types that matter most (addresses), and more on boilerplate types
(identifiers, builders, sets). The proposal is therefore a small set of crates, each chosen for a
shape of code that is otherwise repeated, and plain code everywhere else.

Rules a programmer follows:

1. **A validated value is a struct with a private field and one constructor.** The constructor is
   named `parse` for text and `from_raw` for a number, and returns `Result<Self, E>` where `E` is
   the crate's one closed error enum (`AddressError`, `IdError`, and so on, merged by the crate's
   error type). `nutype` is allowed where the whole check is a length, a range or a sanitiser
   (`#[nutype(sanitize(lowercase), validate(with = check, error = AddressError))]`), and it is
   used in its `with` + `error` form so that the error is our enum, never a generated one. It is
   never used for a type whose `Debug` must hide its content: leave `Debug` out of its `derive`
   and write it by hand (verified to compile). The hand-written form stays right for any type with
   two fields or with a grammar behind it.
2. **Never derive `Debug` on a type holding an address, a subject or any message text.** Derived
   `Debug` prints the content (verified in `nutype`'s expansion: `debug_tuple_field1_finish` with
   the inner value). Rule 10 therefore needs a hand-written `Debug` that prints `EmailAddress(..)`.
   Identifiers (local `u64` counters) may derive `Debug`.
3. **An identifier is a newtype over `NonZeroU64`**, one type per kind, `Copy`, with
   `from_raw(u64) -> Result<Self, IdError>` and `get() -> u64`. No typed-id crate.
4. **A list that must not be empty is `nonempty::NonEmpty<T>`** (or `nonempty-collections`, see
   section 3), converted from a `Vec` once, at the edge, with `from_vec`, which returns `Option`.
5. **A closed set used as a key or a flag set is an `enum`, with `enumset::EnumSet<E>` for sets
   and `enum-map::EnumMap<E, V>` for keys** where a set or map over it is wanted. An open registry
   (message keywords, mailbox roles) is an `enum { Known(..), Other(raw) }` kept in a `BTreeSet`;
   a bit set is at most a cache of its known members. This follows ARCHITECTURE.md section 7.
6. **A command with more than three fields is built with `bon`'s builder or `typed-builder`; one
   with fewer is a constructor.** Required fields are checked by the compiler. Validation stays in
   the field types, so a builder holds nothing that can fail. For a builder that must fail, put
   `#[bon::builder]` on a constructor function that returns `Result`.
7. **Two-way sums are named enums** (`Either` is not used in our own signatures).
8. **Typestate is a plain pattern**, with `PhantomData` and no crate, and only where a wrong order
   of calls would be a bug that matters (draft against sent). Everything else is a closed `enum` in
   the model, which the core already matches exhaustively.
9. **No persistent collections.** `update(&mut Model)` makes them unnecessary (section 3).
10. **`derive_more` and `strum` earn a place; `getset`, `educe`, `derivative`, `frunk` do not.**

What our code looks like:

```rust
// Identifier: one type per kind, no zero (verified: compiles clean under the gate).
#[nutype(const_fn, validate(greater_or_equal = 1),
         derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Into))]
pub struct AccountId(u64);

// Address part: our own error enum, our own Debug (nothing printed).
#[nutype(sanitize(lowercase), validate(with = check_domain, error = AddressError),
         derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, AsRef))]
pub struct Domain(String);

// Command: required fields are compiler-checked, optional ones default.
#[derive(Debug, Clone, PartialEq, Eq, bon::Builder)]
pub struct Compose {
    from: EmailAddress,
    to: NonEmpty<EmailAddress>,
    #[builder(default)] cc: Vec<EmailAddress>,
    in_reply_to: Option<MessageId>,
}
let c = Compose::builder().from(me).to(recipients).build();
```

OCaml/Haskell correspondence: a private-field struct with `parse` is a smart constructor over an
abstract type (an `.mli` hiding the constructor); `NonEmpty` is `Data.List.NonEmpty`; a builder with
compile-time required fields is a record with phantom-typed "set" flags (Haskell's "type-level
builder"); `Either` is `Either`; a closed `enum` set is a variant type with `EnumSet` as a
`Set` over it, and the open keyword type is the polymorphic-variant idiom (`` [> `Seen | ...] ``).

## 2. The field

Columns: latest stable (date); releases in the last 12 months (R12); owners; recent downloads
(crates.io "recent", about 90 days); licence; RustSec; `unsafe` lines in `src` (not tests; a
count of the word, comments excluded); crates the probe adds to our `Cargo.lock` (new of tree).
All verified. "forbid" means the root has `forbid(unsafe_code)`; only `bitflags` does.

| Crate | Version (date) | R12 | Owners | Downloads | Licence | RustSec | unsafe | Probe (tree/new) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nutype` (+ `nutype_macros`) | 0.8.0 (2026-09-20) | 4 | one person (greyblake) | 2.5M | MIT | none | 0 + 2 (macro, `new_unchecked` code, feature off) | 14 / 6 | Use for plain checks, in its `with`+`error` form |
| `derive_more` | 2.1.1 (2025-12-22) | 1 | one person (JelteF) | 183M | MIT | none | 0 + 1 (macro) | 11 / 4 | Use for `Display`, `From`, `Error`, `AsRef` |
| `newtype_derive` | 0.1.6 (2016-07-20) | 0 | one | 0.4M | MIT/Apache-2.0 | none | not read | not probed | Reject: ten years old, `macro_rules` era |
| `prae` | 0.8.4 (2022-06-16) | 0 | one | 1.3k | Unlicense | none | not read | not probed | Reject: dead, licence not allowed |
| `refined` | 0.3.1 (2025-03-30) | 0 | one | 3.8k | MIT/Apache-2.0 | none | not read | not probed | Reject: tiny use, no release for 20 months |
| `refined_type` | 0.6.0 (2024-11-25) | 0 | one | 22k | MIT | none | not read | not probed | Reject: as `refined` |
| `semval`, `tightness` | 2024-01, 2021-05 | 0 | one each | under 1k | MPL-2.0, MIT | none | not read | not probed | Reject: dead, almost unused |
| `bounded-integer` | 0.6.2 (2026-07-17) | 1 | two | 0.4M | ISC | none | not read | probe failed (no `types` feature, my error) | Reject: ISC is not in the licence list; ranges are rare here |
| `deranged` | 0.5.9 (2026-10-13) | 4 | one (jhpratt) | 260M (via `time`) | MIT/Apache-2.0 | none | 71 | 1 / 1 | Reject: range integers only, `unsafe` inside |
| `nonempty` | 0.12.0 (2025-07-19) | 0 | three persons | 24M | MIT | none | 3 | 1 / 1 | Use: small, public `head`/`tail` fields, `serialize` feature |
| `nonempty-collections` | 1.5.0 (2026-11-25) | 3 | one person (fosskers) | 3.8M | MIT | none | 21 | 1 / 1 | Strong alternative: `NEVec`, `NESet`, `NEMap`, non-empty iterators |
| `vec1` | 1.12.1 (2024-05-25) | 0 | one person | 5.0M | MIT/Apache-2.0 | none | 0 | 1 / 1 | Alternative: stable, no `unsafe`, 2.5 years without release |
| `mitsein` | 0.10.0 (2026-11-13) | 4 | one person | 0.1M | MIT | none | 806 | 1 / 1 | Reject for now: 0.x, very little use, much `unsafe` |
| `non-empty-string` | 0.2.6 (2025-04-09) | 0 | one | 1.7M | MIT/Apache-2.0 | none | not read | not probed | Not needed: our strings carry more than non-emptiness |
| `non-empty-vec` | 0.2.4 (2026-04-08) | 1 | one | 8k | MIT | none | not read | not probed | Reject: unused |
| `std::num::NonZero*` | std | - | - | - | - | - | - | - | Use for identifiers |
| `typed-builder` | 0.23.2 (2025-11-19) | 0 | one person (idanarye) | 29M | MIT/Apache-2.0 | none | 0 | 6 / 2 | Works, but fires lints (section 4); no release for 12.7 months |
| `bon` (+ `bon-macros`) | 3.10.3 (2026-10-23) | 9 | two persons | 33M | MIT/Apache-2.0 | none | 0 + 11 (macro) | 12 / 7 | Prefer over `typed-builder`: no lint fires on struct builders, function builders can fail |
| `derive_builder` | 0.20.2 (2024-10-08) | 0 | two | 71M | MIT/Apache-2.0 | none | 0 | 13 / 8 | Reject: builder checks required fields at run time (recalled; its `build()` returns `Result`) |
| `buildstructor` | 0.6.0 (2025-02-13) | 0 | one | 0.2M | Apache-2.0 | none | not read | not probed | Reject: little used |
| `either` | 1.19.0 (2026-10-06) | 4 | three (rayon) | 363M | MIT/Apache-2.0 | none | 2 | 1 / 1 | Not used in our signatures; will arrive through other crates |
| `itertools` (`Either` is `either`'s) | 0.15.0 (2026-06-16) | 1 | three | 538M | MIT/Apache-2.0 | none | not read | 2 / 2 | Data-area decision; its `Either` is the same type |
| `frunk` | 0.5.0 (2026-07-04) | 1 | one | 2.1M | MIT | none | not read | 9 / 5 | Reject: HLists and coproducts solve no problem in this design |
| `strum` | 0.28.0 (2026-02-22) | 1 | one | 226M | MIT | none | 0 | 7 / 3 | Use for `EnumString`, `AsRefStr`, `EnumIter` on registries |
| `enumset` | 1.1.15 (2026-10-23) | 3 | two | 18M | MIT/Apache-2.0 | none | 16 | 11 / 7 | Use for sets over closed enums (pulls `darling` 0.21, see section 4) |
| `enum-map` | 3.1.0 (2026-07-21) | 1 | one (moved to Codeberg) | 18M | MIT/Apache-2.0 | RUSTSEC-2026-0218 (unsound, patched 3.1.0), RUSTSEC-2022-0010 (patched) | 16 | 6 / 2 | Use only if a map keyed by a closed enum is wanted; current version is patched |
| `bitflags` | 2.13.2 (2026-09-10) | 6 | one (KodrAus) | 689M | MIT/Apache-2.0 | none | 2 (forbid in root) | 1 / 1 | Use only for a type that crosses to a C or storage bit mask |
| `enumflags2` | 0.7.12 (2025-06-09) | 0 | one | 56M | MIT/Apache-2.0 | RUSTSEC-2023-0035 (patched) | 13 | 6 / 2 | Reject: `enumset` does the same and is more active |
| `educe` | 0.8.2 (2026-11-08) | 10 | one | 40M | MIT | none | 12 | 7 / 3 | Not needed: only for custom `Default`/`Debug` field control |
| `derivative` | 2.2.0 (2021-01-23) | 0 | one | 33M | MIT/Apache-2.0 | **RUSTSEC-2024-0388 unmaintained** | not read | not probed | Fails `deny.toml` (`unmaintained = "all"`) |
| `getset` | 0.1.7 (2026-06-10) | 1 | one | 19M | MIT | none | 0 | 5 / 1 | Noise: hides which accessors exist (P2) |
| `derive-getters` | 0.5.0 (2024-08-07) | 0 | one | 5M | MIT | none | not read | not probed | Noise, as `getset` |
| `im` | 15.1.0 (2022-04-29) | 0 | one | 5.4M | MPL-2.0+ | **RUSTSEC-2026-0248 unmaintained**, two unsound notices | not read | not probed | Fails the gate; licence not allowed |
| `imbl` | 7.0.2 (2026-09-09) | 3 | two | 13M | MPL-2.0+ | none | 24 | 10 / 9 | Not needed (section 3); MPL-2.0 not allowed |
| `rpds` | 1.2.1 (2026-05-15) | 1 | one | 7.2M | MIT | none | 0 | 4 / 4 | Not needed; the best of the three if ever wanted |
| `typestate` | 0.8.0 (2021-07-16) | 0 | one | 1.7k | MIT/Apache-2.0 | none | not read | not probed | Reject: dead, a proc macro for a pattern 30 lines long |
| `typed_id` | 0.1.0 (2022-08-29) | 0 | one | 200 | LGPL-2.1 | none | not read | not probed | Reject: unused, licence not allowed |
| `email_address`, `addr` | 0.2.10 (2026-11), 0.15.6 (2022) | 1, 0 | one each | 57M, 2.5M | MIT/Apache-2.0 | none | not read | not probed | Parsing area; both are regex-free but do not give our two-field type |

Licences beyond today's list: the whole recommended set (`nutype`, `derive_more`, `nonempty`,
`bon`, `strum`, `enumset`, `enum-map`) is MIT, Apache-2.0 or Unicode-3.0 (verified by the probe);
nothing new is needed. `nutype`'s `regex` feature adds `regex`, `regex-automata`, `regex-syntax`,
`aho-corasick` and `memchr`, which brings "Unlicense" (verified; probe `domain-nutype-regex`:
19 crates, 10 new, licence "Unlicense" appears). We leave it off, and it is not needed because a
grammar is never a regular expression here.

Build cost (verified): the recommended set alone needs 6 + 4 + 7 + 3 + 7 new crates, all
proc-macro support (`syn` 2 and 3, `proc-macro2`, `quote`, `darling`, `convert_case`,
`unicode-segmentation`, `semver`, `rustc_version`, `kinded`, `urlencoding`).

## 3. Reasoning per decision

### 3.1 Validated newtypes: `nutype` against hand-written

What `nutype` generates (verified, `-Zunpretty=expanded` of the scratch crate): a private module
`__nutype_X__` holding `pub struct X(Inner)` with the field private to that module, and a
`pub use` of it. The module carries `#[allow(non_snake_case, reason = ..)]`; `try_new`,
`into_inner`, and each derive you name. `try_new(impl Into<String>)` sanitises, then validates.
A string type gets `not_empty`, `len_char_min/max`, `len_utf16_*`, `predicate`, `regex` and
`with`; sanitisers `trim`, `lowercase`, `uppercase`, `with`. Numbers get `less`, `greater`,
`finite` and so on. The README also says: derive `Arbitrary` works only for types without
`predicate`, `regex`, `with` validators or `with` sanitisers (verified in `arbitrary.rs`).

- **Errors.** A generated error enum has one variant per validator, no payload, and a `Display`
  that names only the type ("KeywordName is empty."), so it holds no content (verified). It cannot
  tell *which* predicate failed when two are present, and it is not `non_exhaustive`. Our rule is
  one closed error enum per crate, so the right form is `validate(with = f, error = OurError)`:
  `try_new` then returns `Result<Self, OurError>` directly (verified). The generated-enum form
  needs a `From<KeywordNameError>` arm in the crate's enum for every type, which is more code than
  writing the check by hand.
- **Length semantics.** `len_char_max` counts characters; RFC 5321's limits are in octets. A byte
  limit needs `predicate` (so a single `PredicateViolated`) or `with`. This is a real trap for
  address types and is not visible in the README.
- **`Debug`.** `derive(Debug)` prints the inner value. For addresses it must be left out and
  written by hand; verified to compile, so rule 10 is satisfiable, but the hand `Debug` is the
  same code in both versions.
- **Serde.** `nutype` generates `Deserialize` that validates. ARCHITECTURE.md section 12 says no
  serialiser is derived in the core and a value that crosses a process edge is input, parsed.
  The domain therefore takes no `serde`, and this feature's advantage is unused. A backend crate
  that reads JSON deserialises into its own plain types and then calls `parse`.
- **Arbitrary / property tests.** `nutype`'s `arbitrary` feature targets the `arbitrary` crate
  (fuzzing), not `proptest` or `quickcheck`; there is no proptest integration. The test strategy
  area decides; for validated types a `proptest` strategy is written over the raw input and
  filtered through `parse` in either style.
- **`new_unchecked`.** A feature, off by default, that generates an `unsafe fn`. It cannot be
  called from a crate that forbids `unsafe`; it must stay off, and it is not a risk while off.
- **`const`.** `const_fn` works for integers (verified: `AccountId`). Strings cannot be `const`.
- **Cost.** 14 crates (6 new), compile time (README itself warns), and IDEs show less.
- **Honest comparison** (section 4): `address.rs` is 117 code lines in both styles. `nutype`
  replaces about 25 lines of struct, accessor and `parse` plumbing and adds a `use`, the attribute
  lines, and `check_*` functions the hand version writes inline. For an integer or a string with
  one check it saves 70 percent (identifier module: 34 lines against 10).

Alternative stated fairly: hand-written types everywhere (P2: a module hides one decision; no
macro to read through; compile time). That costs about 20 lines per newtype and was clean under
the gate at the first full try. If the domain ends with 30 validated newtypes that is 600 lines of
code a reviewer must read for slips (a missing field in `Ord`, a derived `Debug`).
Recommendation: `nutype` for the plain ones, hand-written for the personal-data ones. The
developer may prefer one style; the scratch crate shows both pass the gate.

`refined`-style crates (`refined`, `refined_type`, `prae`, `semval`, `tightness`) are all
unmaintained or tiny; none earns a place. `bounded-integer` is ISC, which the list does not allow.
`newtype_derive` is from 2016. `derive_more` is the correct crate for the boilerplate part of
newtypes (`From`, `Into`, `AsRef`, `Display`, `FromStr`, `Error`); in the scratch build its
`Display`, `Error` and `From` derives on an enum fired nothing (verified). Its price is one proc
macro crate and `convert_case` (see section 4).

### 3.2 Non-empty collections

All four candidates compiled and iterated under our lints without a hit (verified). Differences:

| | `nonempty` | `nonempty-collections` | `vec1` | `mitsein` |
| --- | --- | --- | --- | --- |
| Type | `NonEmpty<T>`: public `head`, `tail: Vec<T>` | `NEVec<T>` and `NESet`, `NEMap`, `NEIndexSet` | `Vec1<T>` wraps `Vec` | many (`Vec1`, `Slice1`, `Iterator1`) |
| From a `Vec` | `NonEmpty::from_vec` -> `Option` | `NEVec::try_from_vec` -> `Option` | `Vec1::try_from_vec` -> `Result` | `TryFrom<Vec>` -> `Result` |
| Iteration | `iter()` gives a std iterator | `NonEmptyIterator` keeps non-emptiness (`first()`, `max()` without `Option`) | std iterator, deref to slice | its own `Iterator1` |
| `serde` | `serialize` feature | optional dependency (dependency list shows `serde`; not probed with it) | optional dependency | `serde` feature |
| Maintenance | last release 2025-07-19 | active, 3 releases in 12 months | 2024-05-25 | active |

`nonempty` has the smallest API and Haskell programmers will recognise it as `NonEmpty`. Its
public `head` and `tail` mean it cannot be an abstract type, which is harmless (every value of the
struct is valid) but means code outside can destructure it. `nonempty-collections` is the more
complete and active choice; its non-empty iterator is the one thing that makes `max()` total, which
the others cannot give. Neither is a clear winner. Recommendation: `nonempty` for the recipient
list and similar small lists, because it is minimal; revisit if an `NESet` is wanted. The
hand-written form (`first` + `rest`, 45 lines, verified clean) is a fair alternative, but `NonEmpty`
brings iteration, `map` and conversions we would rewrite. Not a `std` option: `NonZero*` covers
integers only.

### 3.3 Builders

Compile-time checking is the same idea in `typed-builder` and `bon`: each setter changes a type
parameter. Differences, verified:

- **Error messages.** `typed-builder` reports the first missing field only, as an `E0061` "method
  takes 1 argument but 0 supplied; argument of type
  `ComposeBuilder_Error_Missing_required_field_from`", plus a `deprecated` warning. `bon` reports
  one `E0277` per missing member: "the member `Unset<compose2_builder::members::to>` was not set,
  but this method requires it to be set". `bon`'s is clearer.
- **Lints on generated code.** `typed-builder`'s derive fired `clippy::shadow_reuse` once per
  field, attributed to our field lines (4 hits), and `clippy::empty_enums` inside the macro
  expansion. These can only be answered by a grant (rule 2). `bon` on a struct fired nothing.
  `bon` on a function (`#[bon::builder] fn compose(..) -> Option<..>`) fired only on our own
  lines. So `bon` passes where `typed-builder` does not.
- **Fallible build.** `#[bon::builder]` on a function with a `Result` return makes `build()` run
  validation; `typed-builder` has `build_method(into)` and `postprocess` tricks, awkward.
- **Cost.** `bon` 12 crates, 7 new, `syn` 3 (already in the lock); `typed-builder` 6 crates, 2 new.
- **Maintenance.** `bon` released 9 times in 12 months; `typed-builder` has had none since
  2025-11-19 (still a release a year ago, not an advisory).
- `derive_builder` checks at run time (recalled) and produces `Result` at `build()`: against P3.

Where a builder is the right tool: a command with several optional fields and a few required ones
(compose, a search query with filters, an account's settings). A struct literal with private
fields cannot be written outside the module, so a builder or a constructor is needed anyway.
Where it is not: a value of two or three required fields (a constructor), and anything that must
validate across fields (a hand-written `parse`). The hand-written builder in the scratch crate
(87 lines) shows what is traded: `Option` fields and a run-time `Result` that says what is missing
(a P3 violation: the missing field is found at run time).

### 3.4 Sums, products, closed sets

- **`Either`.** `either` (4 releases, three owners from `rayon`, no `unsafe` of note) is
  Haskell's `Either`; its one place in Rust is `impl Iterator` returning two types. Our rule 7 is:
  each two-way choice that means something is a named enum with exhaustive `match`; `Either`
  carries no meaning (left or right of what?). It
  will exist anyway as `itertools::Either`. Do not use it in a signature of ours. `frunk`
  (HList, Coproduct, generic) is a research toy here: rejected.
- **`strum`.** `EnumString`, `AsRefStr` and `EnumIter` on a role or an operation kind removed
  hand-written match tables; none of the derives fired a lint (verified). Be careful with
  `EnumString` on registries: a role the server invents must reach `Other(raw)`, not an error.
- **Sets.** The central finding: the keywords are an open registry (ARCHITECTURE.md section 7),
  so `enumset`, `enum-map`, `bitflags` and `enumflags2` apply only to the closed list of known
  members, not to a message's keyword set, which is `BTreeSet<Keyword>`. A bit mask is an
  optimisation for the store (a column of known flags filtered by `&`) and then it is private to
  that crate. If one is wanted: `enumset::EnumSet<E>` (clean under the gate, hand-written `Debug`
  not needed, `Copy`, ordered iteration) beats `bitflags` (a struct generated by `macro_rules`,
  no real enum), `enumflags2` (past advisory, no release for 18 months) and the hand-written
  bit set in the scratch crate (70 lines, with a hand `iter`). `enum-map` is for "count per
  mailbox role" style tables. Both `enum-map` and `enumflags2` have had an unsound advisory;
  both are patched in the current versions; the deny policy only refuses an unpatched advisory.

### 3.5 Derive helpers

`derive_more` (yes), `strum` (yes). `educe` (alive, 10 releases, a `Default` with values and
selective `Debug`): only wanted if hand `Default` for many types becomes noise; hand-written
`Debug` for personal data is the thing we need and `educe` does not do it better. `derivative`
is unmaintained by RustSec advisory RUSTSEC-2024-0388 (verified) and so cannot enter the graph. The
other agent's question "is `derivative` unmaintained" is answered: yes. `getset` compiled clean
but generates accessors without `const`, hides the interface from a reader (P2), and a
`pub const fn` accessor is three lines: noise.

### 3.6 Identifiers

`pub struct MessageId(NonZeroU64)` with derives is clean (hand-written 34 lines for two kinds,
10 lines with `nutype`; verified). `Option<MessageId>` is eight bytes (the niche), which matters
on a million rows in memory. `nutype` over `u64` with `greater_or_equal = 1` loses the niche;
`nutype` over `NonZeroU64` has no validation and is only a `new` and derives. No typed-id crate:
`typed_id` and similar are unused (200 downloads) and the licence is not allowed. `Debug` prints
the number, which is a local counter and harmless; a `ServerRef` (opaque bytes) must not derive
`Debug` if its bytes could encode content: write it by hand (print its length). If many kinds
appear, a 12-line `macro_rules` in the domain crate is acceptable (`macro_rules` is first-party
code), but only after there are five kinds.

### 3.7 Persistent collections

Not needed. `update` takes `&mut Model` and the model holds identifiers, never mail (section 12),
so there is nothing to snapshot cheaply. Where `view` must compare the last and the new view
model, a `PartialEq` on plain data suffices. `im` fails the gate (unmaintained, RUSTSEC-2026-0248,
unsound notices) and is MPL-2.0; `imbl` is MPL-2.0 (not in the list) and adds 9 new crates; `rpds`
(MIT, 4 crates, no `unsafe`) is the only one to consider and only if undo history of a composer
becomes a requirement. The other agent's remark that ownership often removes the need: confirmed.

### 3.8 Typestate

A `Message<S>` with `PhantomData<S>` and zero-sized `Draft` and `Sent`, `send(self) -> Message<Sent>`
only on `Message<Draft>` compiled clean in 35 lines (verified). The crates (`typestate`, dead since
2021) add nothing. Use it where the *function* must not accept the wrong state; do not use it for
state the model holds (the core keeps flows as states in the model, section 12, which must be
data that can be compared and displayed, not types). Validated against unvalidated address is the
same as `EmailAddress` (validated) against `&str` (not): no phantom needed.

## 4. What the gate said

Scratch workspace: root `Cargo.toml` copied from the repository (the lint tables and profiles),
`Cargo.lock` copied, `clippy.toml` as in `crates/domain/`, `#![forbid(unsafe_code)]`, recipe
`cargo clippy --lib --bins --tests --benches --examples` with `build.warnings="deny"`, from the
repository root (toolchain 1.100.1). Two crates: `hand` (no dependency) and `crated`.

**`hand`: clean at the end, after four reshapes of my own code.** What fired at first, all on my
lines: `missing_const_for_fn` (a builder setter), `doc_paragraphs_missing_punctuation` (docs of
enum variants that were bare `` `$seen` ``), `len_without_is_empty`, `unnameable_types` (the
builder type must be re-exported), `assertions_on_result_states` (`assert!(x.is_err())` in tests),
and `dead_code_pub_in_binary` / `dead_code` for every `pub` item a unit test does not use (in the
test build of a library, a pub item no test touches is dead). That last one is the existing gate's
behaviour and means a type without a test fails the test build: a useful pressure.

**`crated`, by crate** (all fires listed):

| Crate | What fired | On whose lines |
| --- | --- | --- |
| `nutype` (`validate(with, error)`, `sanitize`, derives, `const_fn` on `u64`, generated errors, `Display`, `FromStr`, `TryFrom`, `Borrow`, hand `Debug`) | nothing | the macro's `#[allow(..)]` attributes and a `panic!` in generated `Arbitrary` do not fire `allow_attributes` or `panic` (external-macro rule) |
| `derive_more` (`Display`, `Error`, `From`, `Into`, `AsRef`) | nothing in code; **`multiple_crate_versions`**: `convert_case` 0.10 (derive_more) beside 0.11 (nutype) | the dependency graph |
| `strum` (`EnumString`, `AsRefStr`, `EnumIter`) | nothing | |
| `enumset`, `enum-map`, `enumflags2`, `bitflags` | nothing in code; `enumset` brings `darling` 0.21 beside `bon`'s 0.24: **`multiple_crate_versions`** for `darling`, `darling_core`, `darling_macro` | the graph |
| `nonempty`, `nonempty-collections`, `vec1`, `mitsein` | nothing; `vec1`'s `Result` function needed `# Errors` docs (my code) | |
| `typed-builder` | `shadow_reuse` x4, on the field lines of our struct; `empty_enums` inside the expansion | the macro's output |
| `bon` (struct) | nothing | |
| `bon` (function builder) | `shadow_reuse` x1, on my own `let to = ..(to)` | our line |
| `getset`, `educe` | nothing from the macros (only my `dead_code` and `must_use_candidate` on test glue) | |

The two findings that change the choice:

1. **`multiple_crate_versions`.** `clippy.toml` allows `syn` only. In the real lock `convert_case`
   0.6.0 is already present (via CXX-Qt's `cxx-qt-gen`); `nutype` wants 0.11 and `derive_more` wants
   0.10, so either crate alone creates a duplicate and both together make three. `enumset` with
   `bon` makes `darling` two-versioned. The scratch lock has no 0.6.0 (the scratch graph lacks
   CXX-Qt), so the real count is higher by one for `convert_case`. Each would need a grant in
   `clippy.toml` with its reason; that is the developer's decision and is the main real price of
   `nutype`, `derive_more` and `enumset`. The alternative (not using `derive_more`) leaves
   `nutype`'s duplicate. I did not try to unify them with a `[patch]`.
2. **`typed-builder` fails the gate** with no reshape available (the lint is on a macro's
   expansion attributed to our field lines), while `bon` passes.

Line counts (non-blank, non-comment, tests excluded; both pass the gate):

| Piece | Hand-written | With crates | Crates used |
| --- | --- | --- | --- |
| Address (`LocalPart`, `Domain`, `EmailAddress`, error, `Debug`, `Display`, `FromStr`) | 117 | 117 (includes an extra `KeywordName` type of 7 lines; about 110 without) | `nutype` |
| Identifiers (two kinds) | 34 | 10 | `nutype` |
| Keywords (known set and open keyword) | 70 | 36 (four sets side by side; one set is about 10) | `enumset` etc. |
| Non-empty recipients | 45 | 0 (a use of `NonEmpty`, 4 lines) | `nonempty` |
| Compose command | 87 | 33 (struct 8 + the `bon`, `typed-builder` and function forms) | `bon` / `typed-builder` |
| Typestate | 35 | not applicable | none |

Honestly: the crates save about 60 percent on identifiers, builders, sets and lists, and nothing
on the address types, where the work is the check and the `Debug` redaction. Dependencies
(about 25 new crates across the set) and two grants against about 150 lines saved is a judgement
for the developer, not a clear win.

## 5. What it changes in `ARCHITECTURE.md`

Proposals only.

- **Section 7**, bullet "Construction is the only proof of validity (P3)". Add: "A derived `Debug`
  prints the fields. A type that holds an address, a name or message text writes `Debug` by hand
  and prints no content (P10)." This is rule 10 applied; today nothing states it.
- **Section 7**, bullet "A registry the outside world extends is an open type". Add that a set of
  such a registry is an ordered set of the open type, and that a bit set of its known members is a
  detail of the store, not the model's form.
- **Section 6**, last paragraph ("Third-party crates are chosen in each stage's design"):
  no change; the strategy belongs in `docs/DEPENDENCIES.md`.
- **Section 16**: no change.

## 6. The other agent's claims

| Claim (log lines) | Result |
| --- | --- |
| `nutype` "validated newtypes such as AccountId, EmailAddress, or NonEmpty" (965-1125) | Partly confirmed. Fits `AccountId` and parts of an address. Not `NonEmpty`: `predicate` on a `Vec` works but gives no iteration API, and `len_char_max` counts characters not bytes |
| `nonempty` "represents an invariant directly instead of `Vec::is_empty()`" | Confirmed (verified; 0.12.0, last release 2025-07-19, so not recent) |
| `derive_more` "ordinary trait boilerplate for sum types and newtypes" | Confirmed; fires nothing; adds a `convert_case` duplicate |
| `typed-builder` "required fields and construction states checked at compile time" | Confirmed for the compile-time check; **omits that it fails our lints** (`shadow_reuse`, `empty_enums`), and that `bon` does not |
| `either` "when `Result` would communicate the wrong meaning" | Correct as general advice; in zganda a named enum replaces it |
| `im` "mature persistent collections" | **Refuted as advice**: unmaintained (RUSTSEC-2026-0248) and unsound notices; MPL-2.0 |
| `rpds`, "persistent lists, vectors, maps, sets, and queues" | Confirmed; MIT, no `unsafe`, 1.2.1 from May 2026 |
| `frunk` "HLists, coproducts" | Confirmed; no use here |
| "Rust ownership often removes the need for persistent collections" | Confirmed (section 3.7) |
| "natural strong core ... `thiserror + nutype + serde`" | `serde` in the domain contradicts ARCHITECTURE.md section 12; `nutype`'s serde feature is unneeded. `thiserror` is the errors area's decision |
| "I would not add monad libraries or algebraic-effect frameworks" | Agreed |

## 7. Conflicts, pitfalls, what is left, the developer's choices, sources

**Conflicts and pitfalls**

- `multiple_crate_versions` (section 4): the choice of `nutype`, `derive_more` or `enumset` brings
  grants into `clippy.toml` in all three pure crates (kept alike by hand) and `docs/ANALYZER-CONFIG.md`.
  The grants change when a crate moves (Renovate), which is a standing cost.
- `typed-builder` cannot be used without a grant (rule 2). `bon` can.
- Derived `Debug` leaks content. A review rule or a lint is needed; no lint exists. `use_debug`
  covers `{:?}` use only. A cheap check is a test that formats every type holding personal data
  and asserts the sample is absent; that is the testing area's concern.
- `nutype`'s `len_char_*` is characters, not octets. RFC 5321 limits are in octets.
- `nonempty` has public fields: `NonEmpty { head, tail }` can be built by a literal. Harmless.
- Unit tests must touch every `pub` item or `dead_code_pub_in_binary` fires in the test build.
- Three crates have an unsound advisory in their past (`enum-map`, `enumflags2`, `im`), patched
  except `im`. `cargo deny` accepts patched ones.

**Left to a later stage**

- Stage 5 (Domain): the real address grammar and internationalised addresses; which newtypes
  adopt `nutype`; the `KeywordName` rules; `ServerRef` and its `Debug`.
- Parsing area: whether `parse` bodies use `winnow`; `email_address`/`addr` are not adopted here.
- Testing area: `proptest` strategies for validated types; a test that formats personal data.
- Storage area: whether known keywords are a bit column.
- The errors area: how `AddressError` and friends are merged into the crate's error enum and
  whether `derive_more::Error` or `thiserror` writes it (`thiserror` is already in the lock).

**The developer's choices**

1. `nutype` for plain checks with grants for the `convert_case` duplicate, or hand-written only.
2. `derive_more`: its own duplicate of `convert_case`, against about 20 lines of `Display` and
   `From` per type by hand.
3. `bon` against hand-written builders (and `typed-builder` is not available without a grant).
4. `nonempty` against `nonempty-collections`.
5. Whether `enumset` is worth a `darling` duplicate; hand-written 70-line bit set is the fallback.
6. Whether a typed-id macro is written after five kinds.

**Sources**

- crates.io API: `https://crates.io/api/v1/crates/<name>` and `/owners`, fetched today.
- RustSec advisory database clone (commit dated 2026-12-08): `RUSTSEC-2024-0388`,
  `RUSTSEC-2026-0248`, `RUSTSEC-2026-0218`, `RUSTSEC-2022-0010`, `RUSTSEC-2023-0035`.
- Source read under `~/.cargo/registry/src/`: `nutype-0.8.0` (README, `Cargo.toml`),
  `nutype_macros-0.8.0` (`string/generate/traits/arbitrary.rs`, `Cargo.toml`), `nonempty-0.12.0`,
  `nonempty-collections-1.5.0`, `vec1-1.12.1`, `mitsein-0.10.0`, `bon-3.10.3`, `typed-builder-0.23.2`.
- `docs.rs` pages named in the task were not fetched; the crate sources were read instead.
- Scratch builds: `/private/tmp/claude-501/s/713062087652/scratchpad/stage1/domain-modelling/scratch/`
  (`crates/hand`, `crates/crated`), the gate script `gate.sh`, the expansion `expanded.rs`, the
  probes under `scratchpad/test-deps/domain-*`.
- Recalled and unchecked: `derive_builder`'s run-time check of required fields; the Haskell and
  OCaml analogies; the `serde` features of `nonempty-collections` and `vec1` (listed as optional
  dependencies in their `Cargo.toml`, not built).
