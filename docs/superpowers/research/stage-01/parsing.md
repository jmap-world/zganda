# Parsing: strategy for stage 1

Researched 2026-12-09. "Verified" means read or run today (a URL, a crate source under
`~/.cargo/registry/src/`, a command). "Recalled" means memory, unchecked. Scratch builds live in
`/private/tmp/claude-501/s/713062087652/scratchpad/stage1/parsing/` (the fragments, with tests and
a benchmark) and `.../stage1/parsing-deep/` (the hostile-nesting experiment). They compile under
the repository's `[lints]` tables and `#![forbid(unsafe_code)]`.

## 1. The strategy I would propose

**Parsing is one function per grammar, written with `winnow` 1.x, bytes first, whose public
signature names none of the library's types.** Where an established parser fits a stage, it is
used behind the same edge function (rule 3), and the stage that needs it decides.

Rules a programmer follows:

1. **One entry point per grammar:** `fn parse(bytes: &[u8]) -> Result<Parsed<T>, SyntaxError>`.
   Combinators are private to the module (P2). The library's error types never leave it, because
   they carry input: nom's `Error` prints the remaining input in `Display` (verified,
   `nom-8.0.0/src/error.rs`), winnow's `ParseError` holds the input and an offset, and chumsky's
   `Rich` holds the tokens found. Rule 10 forbids that text in errors and logs. `SyntaxError` is a
   closed enum plus a byte offset and nothing else.
2. **`winnow` is the combinator library** for everything we write: addresses, domain names,
   message headers, encoded words, dates, content types, SMTP replies, Sieve, vCard and iCalendar
   content lines, and the typed search query. It is bytes-and-`str` generic, has no dependency in
   its default features (the probe counts one crate, itself), and is `1.0` since March 2026.
3. **Bytes in, text later.** Wire grammars take `&[u8]`. A grammar that is defined over UTF-8
   (RFC 6531 local parts, domain labels) checks UTF-8 at the point the grammar says so, not
   before.
4. **A tolerance is part of the result, not a side effect.** `Parsed<T>` is the value plus a
   `Vec<Tolerance>` (a closed enum with an offset, and nothing from the input). Parsers return
   what they tolerated up the call chain. Do not use winnow's `Stateful` or chumsky's
   `SimpleState` to collect them: a branch that records and then fails leaves its record behind
   (verified in a test for winnow; chumsky's `TruncateState` rolls back, but see pitfall 2 in
   section 7). The caller enters the tolerances in the deviations register (§7 of
   `ARCHITECTURE.md`).
5. **Every recursion has an explicit depth argument and every length is checked before it is
   waited for.** All three libraries overflow the stack on 100,000 nested parentheses (verified,
   section 3). A comment, a group, a nested body structure or a parenthesised list takes
   `depth: usize` and returns a `Cut` error above a constant. A literal's declared size is checked
   against a limit before any byte is requested.
6. **Streaming protocols get a hand-written, bounded framer, then total parsers on whole
   frames.** IMAP is cut into lines and literals by a small state machine that holds counters and
   limits (the shape `imap-codec`'s `Fragmentizer` has, verified in its source). Each complete
   line is parsed by a non-streaming `winnow` parser; literal bytes are never run through
   combinators. `Partial` stays available for small cases; it re-parses from scratch on each
   read (verified in winnow's own documentation), which is wrong for a literal of many megabytes.
7. **No regular expression describes a grammar, anywhere in the parsing crates.** See
   section 3, decision 4, for what remains legitimate.
8. **Printing is written by hand,** in one pure module beside the parser, as strict as the parser
   is liberal. Its correctness is a round-trip property: `parse(print(x)) == x` for generated `x`,
   and `print(parse(s))` stable on fuzzed `s` (section 3, decisions 5 and 6).
9. **Parsers are total** (ARCHITECTURE §17): every grammar has a fuzz target taking arbitrary
   bytes and asserting only that it returns, and a structure-aware one using `arbitrary` for the
   round trip.

What our code looks like (the winnow fragments below compiled with zero findings under the
repository's lints, after reshaping; section 4 lists what had to change):

```rust
/// `dot-atom = 1*atext *("." 1*atext)`: borrowed from the input, nothing allocated.
fn dot_atom<'i>(input: &mut &'i [u8]) -> ModalResult<&'i [u8]> {
    separated::<_, _, (), _, _, _, _>(1.., take_while(1.., is_atext), b'.')
        .take()
        .context(StrContext::Label("dot-atom"))
        .parse_next(input)
}

/// `comment`, with the nesting depth carried as an argument so that hostile input cannot
/// reach the stack's end.
fn comment(depth: usize, input: &mut &[u8]) -> ModalResult<()> {
    if depth > MAX_COMMENT_DEPTH {
        return Err(ErrMode::Cut(ContextError::new()));
    }
    delimited(
        b'(',
        repeat::<_, _, (), _, _>(0.., alt((
            take_while(1.., is_ctext).void(),
            (b'\\', any).void(),
            take_while(1.., is_wsp).void(),
            |i: &mut &[u8]| comment(depth.saturating_add(1), i),
        ))),
        b')',
    )
    .parse_next(input)
}

/// The edge: the only public function. Offsets only in the error; tolerances in the value.
pub fn parse_addr_spec(bytes: &[u8]) -> Result<(AddrSpec<'_>, Vec<Tolerance>), ParseError>;

/// IMAP: the declared size is checked before the wait; `take` asks for more input when short.
fn literal<'i>(input: &mut Partial<&'i [u8]>) -> ModalResult<&'i [u8]> {
    let count = delimited(b'{', dec_uint, (b'}', b"\r\n"))
        .verify(|n: &u32| *n <= MAX_LITERAL)
        .try_map(usize::try_from)
        .parse_next(input)?;
    take(count).parse_next(input)
}
```

For OCaml and Haskell eyes: winnow's `Parser` is Parsec-like with the input threaded by `&mut`
instead of by a state monad; `ErrMode::Backtrack` is `try`-able failure and `ErrMode::Cut`
(`cut_err`) is committed failure, as after `<?>` or a `try`-free branch in Parsec;
`ErrMode::Incomplete` is attoparsec's `Partial`. `alt` is `<|>`.

Why not the other choices, in one line each: `nom` has had no release since January 2025 and its
maintainer says it is "on hold" (verified, issue 1891); `chumsky` is 8 to 10 times slower on my
fragment, has no "need more input" result, breaks its API every six months and ships `unsafe`
and a recursion mode that trades a stack overflow for gigabytes of heap; `combine` is Parsec-like
but generic-heavy; the generators (`pest`, `peg`, `lalrpop`) give a second language and, for
`pest`, a parse tree to convert.

Two decisions that I would leave open: stage 33's query language might justify `chumsky` for its
recovery and spans (it is the only candidate with first-class multi-error recovery); and a
bytes-level scanner in `mail-parser`'s style (SIMD boundary search) might be needed at the import
path for MIME, where combinators are not the bottleneck's best tool.

## 2. The field

Release counts are for the twelve months to 2026-12-09. "Recent downloads" is crates.io's
`recent_downloads` (verified through `https://crates.io/api/v1/crates/<name>`). `unsafe` counts
are occurrences of the keyword outside comment lines in `src/` (verified with grep); "forbid"
means a `forbid(unsafe_code)` in the crate. "Adds" is the probe's count of crates in the tree and
how many are new to our `Cargo.lock`. Advisories: the RustSec database (clone dated 2026-12-08)
has none for any crate in this table; `regex` has one patched advisory of 2022.

### 2.1 Combinator libraries

| Crate | Latest, date; releases | Owners; downloads | Licence; `unsafe`; adds | Verdict |
| --- | --- | --- | --- | --- |
| `winnow` | 1.0.5, 2026-11-05; 7 (1.0.0 on 2026-03-17 after 0.7.15) | one person (`epage`); 442 M | MIT; 47 `unsafe` lines (slice access in `Stream` impls), no forbid; 1 crate, 1 new | **Recommended.** |
| `nom` | 8.0.0, 2025-01-26; 0 | one person (`Geal`); 279 M | MIT; 4, no forbid; 2 crates, 1 new | Works; maintainer says "on hold" (2026-11-26) with a bugfix release planned for December. Second choice. |
| `chumsky` | 0.14.2, 2026-11-17; 5 (0.12, 0.13, 0.14 each broke API); repo moved to Codeberg | one person plus a team; 6.6 M | MIT; 135, no forbid; 17 crates, 6 new (default feature `stacker` adds `psm`, with assembly) | Best recovery and spans; slow; for stage 33 only if recovery matters. |
| `combine` | 4.6.9 usable (4.6.10 is a day old, refused by the three-day rule: verified in the resolver's output); 3 after two years of none | one person (`Marwes`); 119 M | MIT; 15, no forbid; 3 crates, 2 new | Parsec-like; the most generic-heavy; not recommended. |
| `pom` | 3.4.0, 2024-03-06; 0 | one person; 6.4 M | MIT; not counted | Rejected: dormant, `&[u8]`-only combinators without streaming. |
| `pest` | 2.9.7, 2026-11-24; 12 | one person plus a team; 101 M | MIT or Apache-2.0; 0 (1 in `pest_meta`, build time); `pest_derive` tree: 20 crates, 10 new | Generator; `&str` only (the benchmark table of `parse-rosetta-rs` lists `&str`). Rejected for bytes grammars. |
| `peg` | 0.8.6, 2026-05-04; 1 | one person; 8 M | MIT; 6 crates, 3 new | Inline PEG macro; rosetta table: `&str`, `&[T]`, no streaming. Not compiled: a macro whose output our lints would meet. |
| `lalrpop` | 0.23.2, 2026-10-19; 3 | person plus team; 17 M | Apache-2.0 or MIT; build-script generator, `lalrpop-util` 5 crates | LR(1) for languages; needs a lexer; overkill for RFC grammars. Rejected. |
| `logos` | 0.16.2, 2026-12-06; 2 (0.16.1 usable) | two people; 42 M | MIT or Apache-2.0; 11 in `logos`; 12 crates, 7 new | Lexer only: fits a search-query or Sieve lexer; token definitions are `#[token("lit")]` and `#[regex("...")]` (verified in its README), so its use for a grammar's lexemes is a regular expression by another name. Not needed with winnow. |

### 2.2 Grammar tools and ABNF

| Tool | Facts | Verdict |
| --- | --- | --- |
| `abnf` 0.13.0 | Parses ABNF text into a rule structure; nom-based; last release 2022-10-21; repo idle since. | Alive only in name; not a generator. |
| `abnf-core` 0.6.1 | Core rules of RFC 5234 (`ALPHA`, `DIGIT`, `CRLF`) as nom parsers; release 2026-10-08; maintained by the `imap-codec` author for that project. | Usable only with nom 7; not for us. |
| `abnf_to_pest` 0.6.0 | A small converter from ABNF to a pest grammar; released 2026-07-28; one star. | The only ABNF-to-parser path I found: it goes through `pest`, which is `&str`-only and builds a tree. Not usable for our byte grammars. |

No maintained tool turns the RFCs' ABNF into a `&[u8]` parser in Rust (verified by crates.io
searches for "abnf"). The RFCs are therefore transcribed by hand, one combinator per rule, with
the rule's name and RFC section in a doc comment, and the ABNF sits in
`references/ref-standards/rfc/` for the reader.

### 2.3 Existing mail-domain parsers (rule 3)

| Crate | What, how built | Facts | Fit |
| --- | --- | --- | --- |
| `mail-parser` 1.0.4 (2026-12-03; 13 releases; 1.0.0 on 2026-10-24) | RFC 5322 and MIME, with 41 charsets, hand-written, zero-copy, lazy decoding, SIMD scanning through `encodify`, `simdutf8` and `hashify`. | One owner (the Stalwart author); Apache-2.0 or MIT; 4.1 M recent; 108 `unsafe` in the crate plus 267 in `encodify` and 135 in `simdutf8`; no forbid; 9 crates, 4 new; its own `rust_version` is 1.98 (ours is 1.100.1). Result is `Option<Message>`: no error, no list of what was tolerated. | The one real candidate for stage 21. Its `unsafe` would sit in a crate that is not ours, which the rules allow (the ban is on our crates), but our `deny.toml` and any `unsafe` policy decide. Types borrow the input, so the edge converts to domain types (P3) either way. |
| `mailparse` 0.19.0 (2026-11-21) | MIME messages, hand-written. | One owner; **0BSD**; forbids `unsafe`; 4,961 lines; 11 crates, 9 new; 4.7 M recent. | Smaller and safer than `mail-parser`; slower and less tolerant (recalled for both; unmeasured). Needs the 0BSD licence. |
| `imap-codec` 2.0.0-alpha.10 and `imap-types` 2.0.0-alpha.8 (2026-11-02) | IMAP4rev1 parse and encode, on **nom 7**, with types that cannot be built invalid; a `Fragmentizer`; the 1.0.0 stable line dates from 2023. | One owner (`duesee`); MIT or Apache-2.0; both forbid `unsafe`; 20 crates, 12 new (chrono, base64, thiserror, `bounded-static`, `abnf-core`, nom 7); `Incomplete` and `LiteralFound` results for streaming; tolerances are cargo features switched on at build time (`quirk_*`), not recorded per message; `arbitrary` feature on the types; README claims fuzzing that it never produces a message it cannot parse. RFC 9051 appears in a doc comment only (verified by grep); the README states IMAP4rev1. | Strongest design evidence for stage 37. nom 7 beside our nom-free tree would add a second parser library; it has been alpha since 2024. Its framing design is worth copying even if the crate is not adopted. |
| `imap-proto` 0.17.0 (2026-09-28) | Parser of IMAP server responses, nom 8, zero-copy, many extensions (RFC 4314, 5256, 7162 and others by file name). | One owner (`djc`); MIT or Apache-2.0; no `unsafe`, no forbid; 3 crates, 2 new; 2.4 M recent. | Client-only, no encoder; types are loosely typed. A candidate for reading, not for sending. |
| `email_address` 0.2.10 (2026-11-16) | A validating newtype for addresses, hand-written. | One owner; MIT or Apache-2.0; no `unsafe`; 1 new crate; 57 M recent (mostly transitive). | Validates, records nothing, owns a `String`; our `EmailAddress` is the same idea with our tolerances. Not adopted. |
| `addr-spec` 0.11.0 (2026-11-20), `email-address-parser` 3.0.0-rc5 (nom 7), `structured-email-address` 0.0.22, `mailrs-rfc5322` 1.2.0 | Newer address and header crates. | Between 0.8 k and 284 k recent downloads; `addr-spec` has 19 `unsafe` in 1,485 lines. | Too young or too small to own a grammar the whole client trusts. |
| `sieve-rs` | Sieve compiler and interpreter. | **AGPL-3.0-only**; the repository is archived (2026-10-26) and says development moved into Stalwart's own repository; versions 0.8.0 to 1.0.2 are yanked, 0.7.3 is the last unyanked; depends on `fancy-regex`. | Not a crates.io option; stage 45 writes its own Sieve parser (the grammar is small: RFC 5228's ABNF). |
| `calcard` 0.3.14 | iCalendar, vCard, JSCalendar, JSContact and conversions, hand-written. | One owner; Apache-2.0 or MIT; the repository is archived with the same notice as `sieve-rs` (2026-10-26). | Frozen on crates.io. |
| `icalendar` 0.17.17, `ical-rs` 0.7.3, `vcard4` 0.7.3, `ical` 0.11.0, `vobject` 0.9.0, `caldata` 0.19.1 | Calendar and contact parsers. | `icalendar` has an optional nom 8 parser; `vcard4` uses `logos` 0.15; `ical` (2024) and `caldata` declare a "non-standard" licence field; `caldata` uses `regex`. | Stages 49 to 54 decide; none is a settled choice. |

**What the ecosystem converged on:** the parsers that people rely on for these formats are mostly
hand-written (`mail-parser`, `mailparse`, `calcard`, `sieve-rs`, `email_address`, `mediatype`);
the ones built on a combinator library use nom (`imap-codec` on 7, `imap-proto` on 8,
`email-address-parser`, optionally `icalendar`); `rfc2047-decoder` uses chumsky 0.13; none of the
mail crates I looked at uses winnow (verified by their dependency lists). The strategy
"combinators for what we write, an established parser where one fits" therefore holds, with the plain fact that
established MIME and IMAP parsers each bring their own types, so each is wrapped at the edge and
its output converted, and that `nom` is what a combinator-written third-party parser will bring
along if we adopt one (`imap-codec`: a second library in the tree).

## 3. Reasoning per decision

### Decision 1: which combinator library

**Winnow.** Facts that decide it:

- **Streaming and bytes:** `&[u8]`, `&str`, `Partial<I>` (reports `Incomplete(Needed)` instead of
  an error at end of input), `LocatingSlice` (offsets), `Stateful`, `Recoverable`, `TokenSlice`.
  Verified in `winnow-1.0.5/src/stream/`. Partial parsing re-parses from scratch; and `repeat`
  cannot tell an end of stream from a missing byte, so it always reports `Incomplete` (both stated
  in `_topic/partial.rs`).
- **Errors:** `ErrMode::{Backtrack, Cut, Incomplete}` separate "try the next branch" from
  "committed, report this", which `nom` also has. `ContextError` with `StrContext` labels holds
  static labels, no input. Custom `ParserError` types are supported (`examples/custom_error.rs`).
- **Cost:** in the independent JSON benchmark `parse-rosetta-rs` (x86 Linux, older versions)
  winnow parses in 27 ms, nom 68 ms, chumsky 47 ms, combine 53 ms, peg 29 ms, pest 62 ms, logos
  22 ms; debug build 1 s against 3 to 5 s; release overhead 67 KiB against 88 and 161. On my
  address fragment (release, Apple arm64, 1,000,000 addresses, unequal tuning by hand):
  winnow 90 ms, nom 77 ms, chumsky 591 ms. Both winnow and nom are fast enough for a million
  messages' headers; the wire grammars are not the bottleneck at import, MIME scanning is.
- **Zero copy:** `take_while` and `.take()` return slices of the input; owned output only where
  a quoted string needs its quoted pairs resolved (`Cow`).
- **Release cadence:** 1.0.0 (2026-03-17) says in its changelog that going to 1.0 "is more a
  reflection of the rate of churn in Winnow's API than the quality of previous releases or any
  statement against future breaking changes". Five releases since, all fixes. Its own history is
  0.5, 0.6, 0.7 within three years, so a breaking 2.0 is possible; Renovate and the gate absorb
  it. Compare chumsky: 0.11, 0.12, 0.13, 0.14 in 14 months, each breaking.
- **Caps in 1.0:** tuples as `Parser`, `alt` arms and `ContainsToken` sets are capped at 10
  elements; longer sequences are nested tuples or the `seq!` macro (32 fields since 1.0.4).
  Verified in the changelog.
- **No recursion limit in any of the three** (verified, see decision 3).
- **`unsafe`:** it appears in winnow's `Stream` implementations (47 lines, unchecked slicing
  after the library has checked the length) and its `Bytes`/`BStr` types. The library is outside
  our crates; our crates keep `forbid(unsafe_code)` and call only safe APIs.
- **The wrong claim in the other agent's snippet:** it writes `.preceded_by("uid ")` and
  `.terminated_by("\r\n")`. Winnow has no such methods (verified by grep in `parser.rs`); the
  free functions are `preceded` and `terminated`. A lead worth discarding.

*Strongest alternative: `nom` 8.* Same family, `imap-proto` and `imap-codec` speak it, the most
dependants (2,651 against winnow's 490, verified from crates.io), and Haskell-flavoured examples
abound. Against it: no release in two years, the maintainer's own words, an input-bearing error
type, and the thread-the-remainder style that our `shadow_reuse` lint rejects (section 4). If the
developer prefers the larger community, nom 8 is a workable choice with the same rules; the
migration guide in winnow's docs (`_topic/nom.rs`) shows the two are close enough that a later
move is a small cost.

### Decision 2: the search-query language (stage 33) and other user-facing syntax

The query is typed by a person, so errors must be located and several at a time. `chumsky` has
this: `Rich` errors with spans, `recover_with`, `Emitter` for non-fatal diagnostics, Pratt
parsing (`pratt.rs`, verified). Winnow has `Recoverable` and `Pratt`-free `expression` helpers
(`combinator/expression.rs`), enough for a small query grammar but with less ready-made
reporting. I would not decide now: write the query with winnow if its grammar is flat
(`from:x subject:"y" -is:read`), and reach for `chumsky` only if the stage's SPEC asks for
recovery. The cost of chumsky is in section 4 and the pitfalls.

### Decision 3: hostile input

Experiment (`parsing-deep`): a parser for `( ( ... ) )` with `n` nested parentheses, release build,
panic=abort, macOS arm64, 8 MiB main stack.

| n | winnow | nom | chumsky | chumsky with `stacker` |
| --- | --- | --- | --- | --- |
| 1,000 and 10,000 | ok | ok | ok | ok |
| 100,000 | stack overflow, abort | stack overflow, abort | stack overflow, abort | ok, 21 MB |
| 1,000,000 | stack overflow | stack overflow | stack overflow | ok, 199 MB |
| 10,000,000 | n/a | n/a | n/a | ok, 1.97 GB |

Stack overflow ends the process (`fatal runtime error: stack overflow`, exit 134) whether or not
panics abort. `stacker`, chumsky's default feature, avoids the crash by growing the stack on the
heap, about 200 bytes per level, so the cost of a hostile message becomes memory without bound:
it violates P12 differently. A worker thread has a smaller stack than the main thread (recalled:
2 MiB for Rust-spawned threads), so the real threshold is lower than 100,000. The hand-written
depth argument stops all three at 32 (winnow and nom versions tested: 100,000 `(` give
`TooDeep`). `pest` offers `set_call_limit`, a process-wide atomic (verified in source), an
option but a global.

### Decision 4: regular expressions

None for a grammar, as the developer asks. What would stay legitimate, if anything:

- **Matching against a pattern the user supplies as data,** such as a rule in a filter UI: a
  pattern language the user types is their grammar, not ours. `regex` 1.13.2 (2026-11-19,
  384 M recent downloads) is linear-time by construction; `regex-lite` 0.1.9 forbids `unsafe`,
  has no dependency (verified); that it lacks Unicode classes is recalled. Neither is a
  recommendation for stage 1: no stage in the map needs them yet.
- **Sieve `:matches`** is a glob (RFC 5228 §2.7.1: `*` and `?`; section number recalled), not a
  regex: write the matcher by
  hand, 20 lines, and test it by property against a naive version. (`sieve-rs` uses
  `fancy-regex` for the `regex` extension, which RFC 5228 does not define.)
- **Tooling outside the product** (the gate's scripts) is not parsing in the product's sense.

Where the other agent said regex is acceptable "for lexically simple, non-recursive fragments",
the rule I would state is stricter and simpler: a lexeme is a `take_while` over a predicate.

### Decision 5: printing, the inverse

No Rust library gives a parser and a printer from one description for text grammars; I found
none (crates.io searches for "invertible syntax", "bidirectional parser printer" return nothing
relevant). The nearest are binary: `binrw` 0.15.2 (2026-07-23) and `deku` 0.21.0 (2026-12-07)
derive both a reader and a writer from one annotated struct, and `cookie-factory` 0.3.3 (2024)
is nom's companion generator, hand-written serialisers with combinator syntax. None fits RFC
text: folding, quoting and encoded words depend on the data. So generation is hand-written, and
the guarantee comes from tests (P14: tooling, then a run-time check):

- `parse(print(x)) == x` for every `x` the domain can build (structure-aware generation);
- `print(parse(s))` is a fixed point after one round: `print(parse(print(parse(s)))) ==
  print(parse(s))` for fuzzed `s` (liberal in, strict out, P10);
- the output is accepted by a second implementation where one exists (`mail-parser` as an oracle
  for stage 22, as the umbrella already plans for stage 21).

`imap-codec` does exactly this (its README: fuzzed so that it never produces a message it cannot
parse), which is the evidence this works at library scale.

*Strongest alternative:* generate the printer from the same table as the parser, by hand-rolling a
small "format description" type (a rule list interpreted twice). It is invertible syntax at small
scale. It pays only when a grammar has dozens of near-identical rules (IMAP's response grammar);
for headers it would hide the folding logic in an interpreter. Revisit at stage 37.

### Decision 6: fuzzing and property tests

- **A fuzz target for a parser is one line:** `fuzz_target!(|data: &[u8]| { let _ =
  parse(data); })` with `libfuzzer-sys` 0.4.13 (2026-06-04). The totality claim is "no panic, no
  hang, no huge allocation"; it needs a time and memory limit in the harness. `cargo-fuzz` 0.13.2
  needs a nightly compiler (its README says so: verified); the gate pins stable, so fuzzing is a
  separate tier, like the slow tests (rule 17).
- **Structure-aware inputs:** `arbitrary` 1.5.0 (derive feature) builds typed values from bytes:
  1 crate; 5 `unsafe` in its source; MIT or Apache-2.0. `imap-types` already derives it behind a
  feature. It allows `parse(print(x)) == x` on fuzzer-chosen `x`.
- **Property tests in the ordinary gate:** `proptest` 1.12.0 (22 new crates) or `bolero` 0.13.7,
  whose `check!` macro runs as a plain `#[test]` and as a fuzz target (README, verified), with
  `arbitrary` for generation. That belongs to the testing researcher's choice; the parsing
  strategy needs only "a generator of valid values, a generator of bytes".
- **The IMAP tests that matter:** every prefix of a valid response returns `More` or a failure
  (never a panic), tested for winnow and nom in the scratch crate, and an oversize literal is
  refused before waiting.

### Decision 7: the IMAP shape

Two designs. (a) Streaming combinators on the socket buffer: re-parse the buffer from the start
on every read, hold the literal in the buffer. (b) Frame first: the framer finds the end of each
line, reads `{n}` at its tail, takes the next `n` bytes as a literal fragment, and hands whole
lines (with literals replaced by references) to a parser that never sees `Incomplete`.
`imap-codec` documents why it chose (b): it "sets clear message boundaries even in the presence
of malformed messages", so bad input is discarded without literal data being read as a command,
and it "allows to more easily guard against excessive memory allocation" (its
`fragmentizer.rs`, verified). I would take (b); the scratch fragment shows (a) works in winnow
and nom for small responses, with `Needed::Size` available to size the next read.

## 4. What the gate said

Setup: the repository's `[workspace.lints.*]` tables copied to `[lints.*]`,
`#![forbid(unsafe_code)]`, root `clippy.toml`; `cargo clippy --config 'build.warnings="deny"'`
under the pinned 1.100.1. Each library's fragment is the same `addr-spec` (comments tolerated and
recorded with offsets, quoted local part, nesting limit, bytes in) and, for winnow and nom, the
IMAP fragment `* n FETCH (BODY[] {k}\r\n<k bytes>)\r\n` in two reads. The 11 tests pass: equal
results across libraries, each prefix of the IMAP line asks for more, an oversize literal is
refused, 100,000 `(` give `TooDeep`.

**winnow, first draft, all on our lines (winnow has no macros in these APIs):**
`redundant_imports` (`ModalResult` is in the prelude), `map_err_ignore` (a `|_|` in
`map_err`), `shadow_reuse` (a count reassigned after `try_from`),
`doc_paragraphs_missing_punctuation`,
and `unused_results` twice (`b'@'.parse_next(input)?;` and `eof.parse_next(input)?;` return a
value: write `let _: u8 = ...`). Compile errors on the way: `try_map` needs an error type that
implements `std::error::Error`, so `()` is refused (use `dec_uint`, or a real error); a `const fn`
cannot call `slice::contains`, so `matches!` replaces it. After these, zero findings. The style
that results is: parsers as `fn(&mut Input) -> ModalResult<T>`, sequences as tuples, no shadowing.

**nom, first draft, all on our lines:** `shadow_reuse` 12 and `shadow_unrelated` 2 (the idiom
`let (input, x) = f(input)?;` repeated, the natural nom style), `inline_modules` 1, `map_err_ignore`
1, `return_and_then` 1, `unused_trait_names` 1 (`Parser` must be imported `as _`),
`unreachable_pub` 2, an unused import. The fix is structural: sequence with tuples
(`(a, b, c).parse(input)`) and use `rest_len` for offsets, as the code does now; after that, zero.
This is the one place where a library's idiom and our lint tables disagree, and nom needs the
reshaping everywhere it threads remainders by hand.

**chumsky:** one `shadow_reuse` on our lines. Not a lint, but a compile failure that shapes the
code: closures that touch parser state (`e.state()`) cannot infer their type, so each needs
`&mut MapExtra<'a, '_, &'a [u8], Extra>` written out; a recursive parser inside a function needs
an `impl Parser<'a, &'a [u8], O, extra::Err<Rich<'a, u8>>>` return type to compile (error
`E0283` otherwise). No lint fired inside generated code.

**combine** (comments omitted): `shadow_reuse` and `useless_conversion`, both ours. The signatures
carry `where Input: RangeStream<Token = u8, Range = &'a [u8]>, Input::Error:
ParseError<u8, &'a [u8], Input::Position>`, which is the generic weight people mean.

**Multiple crate versions** (`multiple_crate_versions` is on): adopting `imap-codec` would add
nom 7 beside any nom 8; `rfc2047-decoder` is on chumsky 0.13, so its use beside chumsky 0.14 would
double. Winnow alone adds none.

`cargo-deny`: not run on the scratch; the probe's licence list for winnow and nom is MIT, for
chumsky MIT with Unicode-3.0, Zlib and Apache-2.0 in its tree. `mailparse` needs 0BSD; `sieve-rs`
is AGPL-3.0-only.

## 5. What it changes in `ARCHITECTURE.md`

Proposals only.

1. **§6 Crates, last paragraph** ("Third-party crates are chosen in each stage's design"): after
   stage 1, add `winnow` to the named foundational libraries with the five rules of section 1
   (edge function, no library types in public signatures, tolerance in the value, bounded
   recursion, framing before parsing).
2. **§6 table:** decide where the format parsers live. `zganda-domain` holds the smart
   constructors (§7: "a value comes from a parsing function that returns `Result`"), which fits
   addresses and domain names (stage 5). MIME, IMAP, Sieve, vCard and iCalendar grammars are
   large and each brings fuzz targets; I propose one pure crate for the message formats (no I/O,
   forbids `unsafe`, depends on `zganda-domain`) and the protocol parsers inside their protocol
   crates (`zganda-imap`, `zganda-smtp`). Either way they are pure functions on bytes.
3. **§7, the bullet "Provenance decides strictness":** add that a parser returns the tolerances it
   applied as data (`Parsed<T>`), so the register is filled by values, not by log lines.
4. **§16 and §17:** the "Parsers are total" row can say: "every grammar has a fuzz target that
   takes bytes and a structure-aware round-trip target; recursion takes a depth argument".
5. **§20 Approaches considered:** a row for "parser generators and regular expressions": rejected
   for the reasons in section 3, decisions 1 and 4.

## 6. The other agent's claims

- "winnow: best general-purpose recommendation": **confirmed** on the facts (1.0, bytes, streaming,
  one crate, fastest in the cited benchmark), with the caveat that its example code is wrong.
- Its sample `.preceded_by("uid ").terminated_by("\r\n")`: **refuted.** No such methods exist in
  winnow 1.0.5 (grep of `parser.rs`); the functions are `preceded` and `terminated`.
- "winnow's error model distinguishes backtracking from committed failures": **confirmed**
  (`ErrMode::{Backtrack, Cut, Incomplete}`, `cut_err`).
- "chumsky: Pratt, recursion, multiple errors, recovery": **confirmed** (`pratt.rs`,
  `recovery.rs`, `Emitter`). "Larger type system, hard compiler errors": **confirmed** (two
  inference failures in my own scratch). Not mentioned by it: no streaming, 135 `unsafe`, slower,
  API churn.
- "nom remains battle-tested and the safest conservative choice": **partly refuted.** Widely used
  (2,651 dependants) but with no release since January 2025 and, by its maintainer's reply of
  2026-11-26, "on hold"; the "incremental parsing" claim is true.
- "winnow descends from the same design tradition as nom": **confirmed** (winnow's own migration
  guide).
- "combine: most Haskell-like": **confirmed** by its API (`many`, `sep_by1`, `choice`, `between`);
  it was dormant from April 2024 to August 2026 and had three releases since.
- "logos supports literal tokens without regex": **confirmed** (`#[token("...")]`), alongside
  `#[regex]`. "Logos plus chumsky": unverified as a combination; chumsky's own README only lists
  third-party demos.
- "pest gives a parse tree you convert; peg is inline; lalrpop is LR": **confirmed.**
- "an established dedicated parser where one exists, with custom winnow subparsers around it":
  **partly confirmed.** `mail-parser` and `imap-codec` exist and are the right objects of study;
  neither records tolerances, and the first carries the `unsafe` of a SIMD stack. The claim that
  historical rules are "better encoded once in a specialist crate" is plausible and rests on those
  crates' own corpus claims (recalled, README text), not on my tests.
- "regex only for lexically simple, non-recursive fragments": **disagree** with the developer's
  rule; section 3, decision 4.
- "miette or ariadne attached to parser spans": belongs to the diagnostics area. Verified only
  that `pest` has a `miette-error` feature and that chumsky's `Rich` carries spans.

## 7. Conflicts, pitfalls, what is left, and the developer's choices

**Pitfalls found (verified in the scratch builds):**

1. **Recorded state survives backtracking in winnow's `Stateful`.** A branch that records and then
   fails leaves its record (test `winnow_stateful_record_survives_backtracking`). Return
   tolerances as values.
2. **chumsky skips side effects on discarded output.** `then_ignore` and `ignore_then` run the
   ignored side in "check" mode; a `map_with` that pushes to the state never runs there. My first
   version recorded no comment at all and compiled without warning. Use `group((...))`, or keep
   the output. Its `TruncateState` does roll back on backtracking, which is the better behaviour.
3. **Library errors carry input** (nom `Error`, winnow `ParseError`, chumsky `Rich`): map to
   offsets at the edge.
4. **Unbounded recursion** in all three; chumsky's remedy is unbounded memory (section 3).
5. **nom's idiom collides with `shadow_*`**; winnow's with `unused_results`.
6. **Stack overflow aborts the process regardless of panic strategy.** A fuzz target must be run
   on a thread with the production stack size.
7. **Whole-buffer re-parse with `Partial`** is quadratic if the reads are small and the frame
   large; the framer in rule 6 avoids it.
8. **Two combinator libraries in one tree** if `imap-codec` (nom 7) or `email-address-parser`
   (nom 7) is adopted beside winnow; `multiple_crate_versions` would also fire for nom 7 beside
   nom 8.

**Left to later stages:**

- Stage 5: the address and domain grammar (RFC 5322 §3.4.1, RFC 6531, RFC 5890 and IDNA);
  `idna` 1.1.0 (verified: 321 M recent, last release 2025-08-21) is the likely library, outside
  this area.
- Stage 21: adopt `mail-parser` behind an edge, or write the MIME parser with winnow;
  `encoding_rs` 0.8.44 for charsets (an area for the data researcher). Measure on the
  million-message fixture.
- Stage 22: the generator and its oracle.
- Stage 33: whether the query language needs `chumsky`.
- Stage 37: the framer; whether `imap-codec` 2.0 is stable by then; RFC 9051 coverage.
- Stages 45 to 54: Sieve, vCard and iCalendar grammars, each with winnow, each its own fuzz target.

**The developer's choices:**

- winnow 1.x or nom 8 as the library (my recommendation: winnow; the difference is maintenance
  and the `shadow_reuse` fit, not capability).
- Whether the format parsers get a crate of their own (section 5, item 2).
- Whether an established parser with `unsafe` of its own (`mail-parser` and its SIMD codecs) is
  acceptable beyond the rule that bans `unsafe` in our crates, and whether 0BSD and AGPL
  licences would ever be allowed (I do not judge).
- Whether chumsky is allowed for the query language, accepting 6 new crates, API churn and
  `stacker`'s unbounded memory unless the feature is turned off.

**Sources (all read 2026-12-09):** `https://crates.io/api/v1/crates/<name>` for every crate in the
tables; `https://github.com/winnow-rs/winnow` (`CHANGELOG.md`, and `src/_topic/{partial,why,nom}.rs`
in the 1.0.5 source); `https://github.com/rust-bakery/nom/issues/1891`;
`https://github.com/rosetta-rs/parse-rosetta-rs`; `https://github.com/duesee/imap-codec`
(README and source of 2.0.0-alpha.10); `https://github.com/stalwartlabs/{mail-parser,sieve,calcard}`
(READMEs); `https://github.com/rust-fuzz/cargo-fuzz`; `https://github.com/camshaft/bolero`;
the RustSec database clone of 2026-12-08; the crates' own sources under
`~/.cargo/registry/src/`; the scratch crates named at the top.
