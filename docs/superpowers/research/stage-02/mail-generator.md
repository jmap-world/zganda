# Stage 2 research: the deterministic generator of synthetic mail

Researched on 2026-12-09, on an Apple M5 Max (`sysctl -n machdep.cpu.brand_string`), macOS 26.7.3
(`sw_vers`: build 25G342), Cargo 1.100.1 through `mise exec`, and on the OrbStack machine
`zganda-linux` (Ubuntu 26.04.1, aarch64, 17 CPUs). Every claim is marked **verified** (a page I
read, a source file under `~/.cargo/registry/src/`, or a command run today) or **recalled**
(memory, unchecked). The scratch work is under
`/private/tmp/claude-501/s/911785713562/scratchpad/stage2/mail-generator/`; the repository holds
nothing of it. The prototype generator is `pkg/src/main.rs` there (914 lines with its word
tables), clean under the root lint table.

## 1. What I would propose

**A crate of its own** (TESTING rule 13: shared test helper, nothing shipped depends on it), with
no `zganda-*` dependency, whose whole surface is one pure function of `(seed, index)`:

```rust
let corpus = Corpus::new(seed);              // seed: u64
let made = corpus.message(index);            // index: u64, any order, no state kept
made.bytes   // Vec<u8>: RFC 5322 / MIME, CRLF line ends
made.record  // plain structs: what the bytes were made from
```

The record holds: sender, `to`, `cc` (name and address), subject (decoded), date (Unix seconds),
`Message-ID`, `In-Reply-To`, `References` (without angle brackets, as JMAP's `messageId` has
them), mailbox, keywords (`$seen`, `$flagged`, `$answered`, `$draft`, `$junk`), size in octets,
and the tree of parts: content type, charset, transfer encoding, filename, decoded length.

How it works, each piece measured in section 4:

- **Random access.** Message `i` draws from `Pcg64::seed_from_u64(seed * K + 4 * i + tag)`
  (`rand_pcg`, decided; `K` the golden-ratio constant). `seed_from_u64` is documented as built so
  that "low Hamming weight numbers like 0 and 1 … result in good, independent seeds" and a change
  to it "should be considered a value-breaking change" (`rand_core-0.10.1`,
  `src/seedable_rng.rs`). Two tags give two streams per message: `head` (parent, sender, mailbox:
  what other messages read) and `content`.
- **Threads without earlier messages.** `parent(seed, i)` is a pure function of the `head` stream:
  with probability 55% the parent is `i - d`, `d` drawn with a skew (a geometric exponent from
  `trailing_zeros` of one `u32`, then uniform below `2^exponent`). `References` is the walk up
  that chain, capped at 12; the thread's subject is the root's, with `Re: ` on replies; the
  reply's `To` includes the parent's sender. Cost: at most 12 extra seeds per message.
- **Distributions.** `rand` with `default-features = false`: `RngExt::random_range` (integer
  widening multiply, no floats), `IndexedRandom::choose_weighted` with `u32` weights, and the one
  float, `random_bool(0.5)`, whose single multiplication by 2^64 is exact. No `rand_distr`.
- **Bytes.** `lettre` with `default-features = false, features = ["builder"]`; every value that
  it would otherwise read from the clock or from `fastrand` is given: `Date`, `Message-ID`, every
  multipart boundary (`zg-{seed:x}-{index:x}-{depth}`), and each text part's transfer encoding,
  forced through `Body::new_with_encoding`, so that the record states what was written and not
  what the library guessed.
- **Text.** Word lists written for the crate (12 words, 6 given and 6 family names per script,
  seven scripts: Latin, Latin with diacritics, Cyrillic, Arabic, Hebrew, Chinese, Japanese);
  no data of anyone else, so no licence. Names are in NFC (checked). Addresses are
  `userN@example.{org,net,com}`, the message domain `zganda.example`: reserved names (RFC 2606;
  missing from `ref-standards`, section 5), so nothing routes.
- **Files.** The generator returns values; a Maildir++ or mbox writer is about thirty lines in the
  consumer (stage 3's seeding tool), because the one crate that writes Maildir names files from
  the clock, the process id and the host name (section 2).
- **A pinned value.** One test fixing the SHA-256 of the first thousand messages and records of a
  known seed, as `Security_Primitives.md` rule 7 asks of `rand_pcg`; planted violation: change one
  weight.
- **An independent check in the crate's tests,** `mailparse` (forbids `unsafe`, shares no code
  with `lettre` or `mail-parser`) comparing each message's leaf types and decoded lengths with the
  record. A Python script did the same and more here (section 4), but a script of ours that
  enforces something is outside rule 2's spirit; it is evidence, not a gate.

Measured with this mix (release build, one thread): **100,000 messages in 0.96 s, 401 MB; a
million in about 10 s and 4 GB**; identical bytes on macOS and Linux arm64.

## 2. The field

Versions and dates from `https://crates.io/api/v1/crates/<name>` read today; "12 m" is releases
since 2025-12-09. "Lock" is the number of crates the probe adds to this repository's `Cargo.lock`
(counted by `cmp.py`, which compares a probe's lock with ours); "unsafe" counts the word in
`src/` outside `//` comments.

### 2.1 Building the bytes

| Crate | Version, date; 12 m | Owners; licence | Advisories | `unsafe` | Features; effects | Lock | Windows | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `lettre` | 0.11.25, 2026-12-02; 6 | `amousset`, `github:lettre:release`; MIT | Six dated 2026-11-17, all patched in 0.11.24 (SMTP injection, quoted local part, **0564: a display name with CR or LF panics**); 0.11.25 clean (`cargo deny`) | 0; `#![forbid(unsafe_code)]` | `builder` = `httpdate`, `mime`, `fastrand`, `quoted_printable`, `email-encoding`; defaults bring SMTP, TLS, `hostname`: off. Reads the clock for a missing `Date`, `fastrand` for a missing `Message-ID` and boundary; all three settable | +33 with ICU (`idna`); no second version | CI on `ubuntu-latest` only (`test.yml`) | **First choice.** Forces base64 or quoted-printable per part; every value suppliable; independent of `mail-parser`. Needs `0BSD` (`quoted_printable`) |
| `mail-builder` | 2.0.1, 2026-11-02; 4 | `mdecimus`; Apache-2.0 OR MIT | none | 0 in crate, `#![forbid(unsafe_code)]`; its `encodify` has 267, `simdutf8` 135 | default `gethostname` (off: host name `localhost`). Reads the clock for `Date` and, **with no way to turn it off but to supply a boundary,** for every boundary (nanoseconds, a thread-local counter, the address of a thread-local); all settable | +14 without `gethostname`, +15 with; includes wasm crates (`web-time`, `wasm-bindgen`) | CI `ubuntu-latest` only | **Second choice.** Chooses the encoding itself (7bit, quoted-printable or base64, by content); forcing one means pre-encoding and `transfer_encoding(..)` raw. Same author and the same `encodify` as `mail-parser`: not independent of the likeliest stage-21 parser |
| `email-encoding` | 0.4.3, 2026-11-10; 2 | `paolobarbolini`, `github:lettre:release`; MIT OR Apache-2.0 | none | 0; forbids | RFC 2047, RFC 2231, header folding, base64 and body-encoding chooser; `base64` 0.23, `memchr`; no effects | +2 (itself and `base64` 0.23.1; `memchr` is locked) | not read | Lower-level: assemble the multipart ourselves around it. Least weight, most of our own code (rule 3) |
| `mailrs-mail-builder` | 1.0.2, 2026-10-22 | 1,205 downloads | not checked | not counted | `chrono`: clock | +27 | not read | Rejected: young, little used, `chrono` |
| `mime-message`, `daaki-message`, `email-message`, `mime-rs` | 2026-04 to 2026-11 | 64 to 5,231 downloads | not checked | not counted | not read | not counted | not read | Fetched, metadata only; not credible by use |
| Python `email.message.EmailMessage` | 3.15.2 here | stdlib | n/a | n/a | boundary from the global `random` module (`email/generator.py`, `_make_boundary`, read); forced encodings through `cte=` | n/a | n/a | Works, 10,000 similar messages in 9.4 s (about 16 minutes a million, section 4); makes Python a stage-2 dependency |

### 2.2 Prior art that generates mail

| Tool | What it does | Usable as is? |
| --- | --- | --- |
| Dovecot ImapTest (`dovecot/imaptest`, source read) | `mbox=PATH` supplies messages to APPEND; `random_msg_size=S` makes **random bytes with CRLF substituted**, not MIME; `seed=N` seeds libc `srand` | No generator of mail. A consumer of an mbox: our mbox output feeds it |
| Stalwart's tests (<https://stalw.art/docs/development/test/>, read 2026-12-09) | Private suite, "not published"; stress programme on a dataset of 500 accounts and 1.6 million messages, tooling not published | Nothing to take |
| Thunderbird `MessageGenerator.sys.mjs` (comm-central, read) | Deterministic (a counter clock from 2000-02-01, fixed lists of 26 Latin names, "reversible"), `makeMessages({count, msgsPerThread})`, MIME helpers | No: JavaScript inside Thunderbird (imports `MailServices`), MPL-2.0, Latin only, no RFC 2047, charset ISO-8859-1 |
| `postalsys/synthetic-email-corpus` (README read) | 11,637 invented messages in many languages and legacy charsets with expected-parse JSON checked against three parsers, quirk manifest, CC-BY-4.0, 4 MB repository, archives per release | A fixed corpus, not scalable and not seeded. Valuable **beside** this generator as stage 21's fixture of real-world shapes and legacy charsets, which the generator lacks |
| mRpostman `sandbox_corpus(n, seed)` (R; <https://allanvc.github.io/mRpostman/>, snippet) | "The same n and seed always produce byte-identical messages", 200 by default | R; small; not for a million |
| Cyrus Cassandane `Cassandane::Generator` (Perl; recalled, search found only test files) | Builds test messages for its suite | Not examined; part of Cyrus's test tree |
| Python `email` plus `random.Random(seed)` | See 2.1 | Possible; slower by 90 times; Python in the loop |

Conclusion for question 1: **no established tool makes a seeded, scalable, structured, recorded
mail corpus.** The gap is real, and the closest, the postalsys corpus, complements and does not
replace.

### 2.3 Text, names and addresses

| Crate | Version, date; 12 m | Owner; licence | `unsafe` | Seeded generator | Scripts | Lock | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `fake` | 5.1.0, 2026-03-16; 2 | `cksac`, `github:rust-bus:maintainers`; MIT OR Apache-2.0 | 1 | `fake_with_rng(&mut R)` with `rand` 0.10 (matches `rand_pcg` 0.10) | Locales `ar_sa`, `cy_gb`, `de_de`, `en`, `fa_ir`, `fr_fr`, `it_it`, `ja_jp`, `nl_nl`, `pt_br`, `pt_pt`, `tr_tr`, `zh_cn`, `zh_tw`: **no Cyrillic, no Hebrew** (grep of `src/` for both found none) | +2 (`fake`, `deunicode`) with `default-features = false`; `rand`'s `chacha` is already locked | Rejected: output changes whenever its data tables change (so pin exactly and regenerate on each bump), two scripts missing, English-heavy lists |
| `lipsum` | 0.9.1, 2024-03-13; 0 | `mgeisler`; MIT | 0; forbids | its own `rand` 0.8 and ChaCha: cannot take our generator | Latin (Cicero) only | +1, `rand` 0.8 and `rand_chacha` 0.3 are locked already (through `shuttle`) | Rejected: Latin only |
| Own word lists | n/a | n/a | n/a | the caller's | any, as chosen | 0 | **Recommended**: 84 words, 84 names; about 170 lines; no third-party data, no licence |

### 2.4 Seeded sampling

| Crate | Version, date; 12 m | Owners; licence | Advisories | `unsafe` | Lock | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `rand_pcg`, `rand_core` | 0.10.3, 2026-11-18; 0.10.1 | `dhardy`, `github:rust-random:maintainers`; MIT OR Apache-2.0 | `rand_core`: two old (2019, 2021), long patched | 0; `rand_pcg` forbids | Already decided; `rand_pcg` 0.10 beside `shuttle`'s 0.3.1 | Keep |
| `rand` | 0.10.4, 2026-11-15; 15 | same | RUSTSEC-2026-0097 (unsound, patched in 0.10.1) | 16 | **0 new**: 0.10.4 is locked already (through `proptest`) with `alloc` | **Add as a dev dependency with `default-features = false`**: `random_range`, `choose_weighted`; no `getrandom` is enabled by us |
| `rand_distr` | 0.6.0, 2026-02-10; 1 | same | none | 0; forbids | +2 (`rand_distr`, `libm`) | Not needed: see 3.4 |

### 2.5 Writing Maildir and mbox, checking validity

| Tool | Facts | Verdict |
| --- | --- | --- |
| `maildir` 0.6.6 (2026-08-02; 2) | `staktrace`; **0BSD**; names files from the clock, process id and host name (`gethostname` 0.2.3); +10 crates | Rejected: not deterministic, and the naming is the whole job |
| `mail-parser` 1.0.4 (2026-12-03; 13) | Also reads mbox and Maildir (`mailbox/mbox.rs`, `mailbox/maildir.rs`); 108 `unsafe` plus `encodify` and `simdutf8` | A checker only, and the likely stage-21 parser |
| `mailparse` 0.19.0 (2026-11-21; 3) | `staktrace`; **0BSD**; forbids `unsafe`; +9 crates over the generator's | **Recommended checker** |
| Python `email` with `policy.SMTP.clone(raise_on_defect=True)`, `mailbox` | stdlib | Evidence here; see 3.5 |

## 3. Reasoning per decision

### 3.1 Prior art: build, do not borrow

Nothing found makes seeded, structured, recorded mail at a million. ImapTest's own generator is
random bytes (`mailbox-source-random.c`, read): it tests the protocol, not mail. Thunderbird's is
the closest in spirit (deterministic, threads, a count) and is Latin, ASCII-named JavaScript in
Thunderbird's tree. The strongest alternative is **the postalsys corpus**: real-world shapes,
legacy charsets, an oracle checked against three parsers. It loses on size (11,637, not 10^6),
on being unseeded, and on carrying no mailbox, keyword or thread structure for stage 3 and stage
7. I would keep both: this generator for scale, that corpus for stage 21's shapes.

### 3.2 Builder: `lettre`; the strongest alternative is `mail-builder`

What decided it, all verified in source and by running:

1. **The record must state what was written.** `lettre` takes the encoding from the caller
   (`Body::new_with_encoding`, which returns `Err` when the content cannot be sent so); the record
   then holds the truth with no reading back of the output. `mail-builder` picks the encoding
   from the content (in my run it chose base64 for a text with a 1,200-octet line and quoted-
   printable for a short non-ASCII text), so the generator would have to reproduce its rule or
   pre-encode every body with `encodify` and mark the part raw.
2. **Independence of the oracle.** `mail-builder` and `mail-parser` are by one author and share
   `encodify`; stage 21 uses the record as an oracle, and if it adopts `mail-parser`, a defect in
   the shared codec would cancel out. `lettre` shares nothing with `mail-parser` or `mailparse`.
   (If the developer takes `mail-builder`, say so in the stage's SPEC.)
3. **Determinism needs every value supplied** in both: `lettre` reads the clock through
   `crate::time::now()` when `Date` is missing and `fastrand` for a missing `Message-ID` or
   boundary (`src/message/mod.rs`, `src/message/mimebody.rs`); `mail-builder` reads
   `SystemTime::now()` for `Date` and for every boundary (`src/mime.rs`) and the host name for the
   `Message-ID`. I ran `mail-builder` twice without a boundary: they differed
   (`18ef60d45610fb60…` against `18ef60d69c1f0a28…`); with a boundary, `Date`, `Message-ID` given,
   two runs have the same SHA-256 (`bf9bfa2e…`).
4. **Costs of `lettre`, seen in the output.**
   - It hard-codes `charset=utf-8` in `ContentType::TEXT_PLAIN` (my record said `us-ascii` for
     ASCII text; the oracle caught it; I now build the type with `ContentType::parse`).
   - A message that is one part gets a line break after the body, so a decoded length of a
     non-base64 single part is longer by two octets than the text handed in; my record had to
     hand in the text without its last CRLF.
   - It accepts `7bit` only for lines shorter than 76 octets (`email-encoding`'s
     `line_too_long`: `>= 76`), and asks for quoted-printable otherwise.
   - It folds `Subject` correctly (whole characters per encoded word, 72 characters at most; I
     checked all ten words) but **does not fold a mailbox list**: `To` lines reached 109 octets,
     above the 78 that RFC 5322 section 2.1.1 advises and well below its limit of 998.
   - **A single ASCII token of 1,500 octets in `Subject` is written as one line of 1,509
     octets**, past the limit of 998: `mail-builder` encodes it to lines of 76. The generator never
     makes one; a user of `lettre` in the client would meet it.
   - `Date` goes through `SystemTime` and is always `+0000`; other zones need a header type of
     our own.
   - Its 33 crates bring the ICU stack through `idna`, which `DEPENDENCIES.md` already decides
     for the domain crate; `quoted_printable` is **0BSD**, to add to `deny.toml`.

The strongest case for `mail-builder` is weight and finish: 14 crates (all but `encodify` and
`simdutf8` are `wasm` crates that never compile for our targets, but sit in the lock), `forbid`s
`unsafe` in itself, folds every header to 76 octets, and writes RFC 2231 `filename*=`. Its `unsafe`
is in `encodify` (267) and `simdutf8` (135); no `unsafe` would be in our crate.

A third road, `email-encoding` plus a multipart writer of our own (the library `lettre` uses for
headers and bodies), adds two crates and about a hundred lines. It is fully deterministic by
construction. It is "writing what a library does" in rule 3's terms, so it is the developer's
call; I did not build it.

### 3.3 Text: embed small lists

Neither crate covers the scripts asked for (`fake` has no Cyrillic or Hebrew; `lipsum` is
Latin), and `fake`'s output moves with its data. A list of 12 words per script is enough for
subjects and sentences because the point is the encoding, not the prose: each subject is two to
four words, each body a few short sentences, and the word is the unit that makes
encoded-word boundaries and QP soft breaks fall in different places.

### 3.4 Sampling: `rand`, not `rand_distr`, not nothing

- **Why not nothing:** an unbiased bounded integer is not `next_u64() % n` (modulo bias, and
  `modulo_arithmetic` is on); a weighted choice is more code. `rand` already holds both, adds no
  crate to the lock, and is covered by the same value-stability policy as `rand_pcg`.
- **Why not `rand_distr`:** it adds `libm` and a float dependency for skew I got from integers
  (`trailing_zeros` of a `u32` gives a geometric exponent; sizes `512..1024 << exponent` give a
  log-uniform spread). Its README says its floating-point functions come from `libm` "to ensure
  reproducibility", and that **"any other crate depending on `num-traits` with the `std` feature
  (default-enabled) will have the same effect"** as `std_math`, which uses the platform's maths
  and "may produce different random values". `num-traits` 0.2.19 is in our lock; one crate with
  default features would silently change a distribution between platforms.
- **What rand promises** (<https://rust-random.github.io/book/crate-reprod.html>, read): "portable"
  items (all but `StdRng` and `SmallRng`) are reproducible across platforms and patch releases;
  **"Minor releases, including after 1.0, may make value-breaking changes to portable items"**, to
  be listed in the changelog. So 0.10.x to 0.11 may change output; a pinned-hash test finds it.
  On `usize`: "never sample a `usize` or `isize` value directly"; `usize` ranges use `u32` below
  `u32::MAX`. I draw `u32` and `u64` only, and convert with `try_from`.
- **Message `i` alone.** Options: (a) `Pcg64::seed_from_u64(f(seed, i))` (used; 10 µs a message
  with a thread's chain walk included); (b) `Pcg64::new(state, stream)` with `stream = seed`
  (the type's documentation warns that "two generators with different stream parameters may be
  closely correlated"); (c) `advance(delta)` (exact jump-ahead, cheap, but needs a fixed number of
  draws per message and warns against large powers of two: lowest bits repeat). Message sizes
  vary, so (c) would need a stride far above any message's draws. I chose (a). I ran no
  statistical test of independence between neighbouring messages; the distributions looked right
  (section 4) and the hash pin guards change, not quality.

### 3.5 Independent checks of validity

| Check | What it actually checks | Result here |
| --- | --- | --- |
| Python `email` with `policy.SMTP.clone(raise_on_defect=True)` | The parser's own defects (missing boundary, bad base64 padding, a header it cannot parse, a malformed multipart); typed header access; **not** line lengths, not that each RFC 2047 word is a whole character, not ABNF | 20,000 messages: no defect; subject, addresses, date, ids, thread headers, part tree, charset, encoding, filename and decoded length equal the record. I added line-length and bare-LF checks |
| `mailparse` 0.19.0, `mail-parser` 1.0.4 | That each parser reads the message, with its own tolerance; they are lenient by design, so they find structure errors, not style errors | 11,878 messages (the INBOX): subject, leaf types and decoded lengths equal the record in both |
| Python `mailbox.mbox`, `mailbox.Maildir` | That the file layouts are read as claimed | 100,000 messages from the mbox; 100,000 from the Maildir++ tree, folders `Archive`, `Drafts`, `Junk`, `Projects.Alpha`, `Sent`, `Trash` |
| An IETF message linter | None exists that I could find (search; the hits are address checkers; `draft-ietf-emailcore-rfc5322bis-12` is a draft) | n/a |
| A real server (Stalwart, Dovecot) | Not run: neither is installed; installing is outside this task | Stage 3's evidence |

The oracle was worth having: it found **three defects in my generator** within minutes (the
charset, the two-octet length, and a failure on index 5 where `lettre` refused `7bit`).

### 3.6 Output formats

- **Maildir:** D. J. Bernstein's specification (<https://cr.yp.to/proto/maildir.html>, read): `tmp`,
  `new`, `cur`; a unique name "can be anything that doesn't contain a colon (or slash) and doesn't
  start with a dot"; `:2,` then flag letters in `cur`. Standard flags: `P R S T D F` (recalled for
  the list; Dovecot's page, read, describes `:2,` and keywords). **Maildir++** (Courier;
  <https://www.courier-mta.org/maildir.html> exists, recalled content) adds dot-prefixed folders
  (`.Sent`, `.Archive.2025`); Stalwart's importer says it reads "the Maildir++ convention".
  Custom keywords have no standard place: Dovecot stores `a` to `z` in the file name and maps them
  in `dovecot-keywords` (read). `$seen`, `$flagged`, `$answered`, `$draft` map to `S F R D`.
- **mbox:** RFC 4155, `application/mbox`, informational ("does not specify an Internet standard
  of any kind", read), which names the `From ` separator line. The variants (mboxo, mboxrd,
  mboxcl, mboxcl2) differ in how a body line that starts with `From ` is quoted; Dovecot's page
  (read) says it does not escape but adds `Content-Length`. My writer's separator uses Unix
  seconds, which Python's reader accepts but RFC 4155's asctime-style date does not; a real
  writer needs date formatting (`jiff`, decided) and a check that no body line starts with
  `From `.
- **What the importers read.** Stalwart, current: `vandelay import maildir <MAILDIR> <ARCHIVE>`
  ("Only the Maildir++ layout is supported"; `LAYOUT=fs` is rejected) and `vandelay import
  takeout <PATH> <ARCHIVE>`, which reads every `.mbox`, `.ics` and `.vcf` file in a directory (both
  pages read on 2026-12-09); the older `stalwart-cli import messages --format maildir|mbox` shows
  in GitHub discussions (search snippets only: recalled). Dovecot: mbox and Maildir are native
  mailbox formats (pages read); `doveadm import` copies from a source mail location (the page's
  examples use mdbox: recalled for the others); ImapTest takes `mbox=`.
- **A crate to write them?** No credible one: `maildir` is not deterministic; mbox has none. A
  file name is `{date}.{index:07}.zganda:2,{flags}`.

### 3.7 Scale and the question of size (the developer's)

The mix gives a **mean of 4,012 octets** (median 1,349; 90th percentile 7,301; 99th 46,826;
largest 278,567). A real mailbox's mean is much larger, driven by attachments. The size is one
constant (`512..1024 << geometric(0..=7)` per attachment, one to three per mixed message) and the
developer's to choose: at about 75 KB a message a million is about 75 GB, which changes what stage
3's server and the disks of CI can hold. Attachment bytes are random, incompressible and not
valid PDFs or PNGs; a store that compresses will look worse than real.

## 4. What the builds said

Hardware: Apple M5 Max, macOS 26.7.3. All from the repository root unless noted, with
`mise exec --`; the scratch package `pkg/` has its own `[workspace]`, the root lint tables as
`[lints.*]`, and `clippy.toml` beside it.

| Command | Seen |
| --- | --- |
| `cargo clippy --manifest-path pkg/Cargo.toml --config 'build.warnings="deny"'`, first draft | 17 warnings and 1 error before it was clean. By lint: `unseparated_literal_suffix` (11 times: `100u32` must be `100_u32`), `unused_trait_names`, `use_self` (`Vec<Part>` inside `Part`), `too_many_lines` (125 of 100; split three times), `arithmetic_side_effects` (`SystemTime::UNIX_EPOCH + Duration`; `checked_add`), `let_underscore_must_use`, `use_debug` (`{:?}` of a list), `format_push_string`, `shadow_reuse`. None fired inside `lettre`'s or `mail-builder`'s own code (neither is generated by a macro we call) |
| same, with words and the second builder in their own modules | **A pair that contradicts in a binary crate:** `pub` in a private module fires `unreachable_pub`, and `pub(crate)` fires `redundant_pub_crate` (nursery). Neither is satisfiable there; I put the items in `main.rs`. A library crate with documented `pub` items should not meet it (unmeasured) |
| same, final | Clean with both `lettre` (the generator) and `mail-builder` (`build_alt`, one multipart message with a non-ASCII subject and an attachment) compiled in |
| `cargo run` of `exp/`, `mail-builder` and `lettre`, a message with a 600-character line, a 1,200-octet line, a four-script subject and a Cyrillic attachment name | Both fold the subject into whole-character encoded words of at most 72 characters (10 and 11 words, none cut in a character); `lettre` wrote `filename*0*=utf-8''…`, `mail-builder` `filename*=UTF-8''…`; the 1,200-octet line was base64 in `mail-builder` and soft-broken quoted-printable (forced) in `lettre` |
| `cargo run` of `exp/`, `Body::new_with_encoding(..., SevenBit)` of 1,200, 77 and 78 `y`s | All three `Err`: `7bit` is refused from a line of 76 octets (`email-encoding` `chooser.rs`: `(i - last_) >= 76`) |
| same, a 300-word ASCII subject | Folded to 76 in both; a single 1,500-octet word: `lettre` one line of 1,509 octets, `mail-builder` 76 |
| `cargo tree -i rand --workspace -e all` | Fails: ambiguous; `rand@0.8.8` (through `shuttle`, with `rand_chacha` 0.3.1, `rand_core` 0.6.4, `rand_pcg` 0.3.1) and `rand@0.10.4` (through `proptest`, with `chacha20` and `rand_core` 0.10.1). `rand_xorshift` 0.5.0 uses `rand_core` 0.10.1 |
| `cargo deny --manifest-path <probe> --config deny.toml check advisories licenses` for `lettre`, `mail-builder`, `rand_distr`, `fake`, `lipsum`, `maildir` and the dev-dependency set | `advisories ok` each, with `unmaintained = "all"`; licences: **only `0BSD` is rejected** (`quoted_printable` through `lettre` and `maildir`; `mailparse`); the probes' own "unlicensed" is noise |
| `cmp.py` of each probe's `Cargo.lock` against ours | `lettre` +33 (ICU, `nom` 8.0.0, `email_address`, `idna`, `base64` 0.23.1, `mime`, `httpdate`, `quoted_printable`); `mail-builder` +14 (+15 with `gethostname`); `rand_distr` +2 with `libm`; `fake` +2; `lipsum` +1; `maildir` +10. `rand_pcg` 0.10.3 is a second version beside 0.3.1 in every probe that has it; nothing else is |
| `generate(7, 100000)` alone against the last record of a 100,001-message run, `md5` of the line | Equal (`e75ac558…`) |
| `mailgen-scratch 7 20000 print - 0 \| shasum -a 256`, twice | Same hash twice (`e9f710de…` for the first draft; `ae27d15b…` after the fixes) |
| same on `zganda-linux` (Ubuntu 26.04.1, aarch64) after copying the sources and `cargo build --release --locked` there | `ae27d15bb997e47b…`, the **same hash as macOS**; and for `records` of 100,000 messages, `b2f28a24…` on both |
| `mailgen-scratch 7 100000 none - 0`, three runs, release (`lto = "fat"`, `codegen-units = 1`, `panic = "abort"`) | 0.96, 0.97, 0.99 s wall (user the same); 401,156,813 octets; Linux arm64 0.80 s |
| `... records - 0` (JSON lines to `/dev/null`); `... mbox out/big.mbox`; `... maildir out/md2` | 1.11 s; 1.24 s and 405,045,775 octets; **9.52 s** (user 1.38 s, sys 5.43 s), 100,001 files, 713 MB by `du` (4 KB blocks) |
| `python3 -I check.py out/md` (Python `email`, strict) | 20,000 checked; longest line 109 octets; 6,369 lines over 78 (all header lines: `To` 2,892, continuations 556, `From` 276, `Cc` 66 in the first 11,878); problems: none (after the two record fixes; before: 5,117 decoded lengths and 6 charset counts off) |
| `xcheck` (`mail-parser`, `mailparse`) on `out/md/cur` | 11,878 messages: subject, leaf content types and decoded lengths equal the record in both, 0 differences |
| Python `mailbox.mbox` and `mailbox.Maildir` | 100,000 read from the mbox (7.2 s); Maildir `list_folders()` gives the six folders; 100,000 in all |
| statistics of the 100,000 records | Shapes: plain 40.1%, alternative 27.8%, mixed 32.0% (half nest an alternative); text parts: quoted-printable 51.0%, base64 40.3%, `7bit` 8.7%; replies 54.9%; threads (by first `References`): 45,134 for 100,000 messages, 23,632 of one message, largest 25; subject scripts: Latin 79.8%, CJK 7.6%, Cyrillic 5.3%, Arabic 3.6%, Hebrew 2.8%, kana 0.9%; mailboxes `INBOX` 59.7%, `Archive` 12.1%, `Sent` 11.9%, `Junk` 5.1%, `Projects.Alpha` 4.1%, `Trash` 4.0%, `Drafts` 3.1% |
| Python `EmailMessage` loop, 10,000 messages of a similar shape (`pygen.py`) | 9.39 s, 39.6 MB: about 0.94 ms a message, **a million in 16 minutes**, 94 times slower than the Rust (mix not identical) |

Extrapolation, one thread: 1,000,000 messages about **10 s and 4.0 GB** to memory or a pipe;
about **95 s** to a Maildir on APFS (dominated by file creation: five times the generator's time
in the kernel); the generator runs independently per index, so any split across threads is
trivial (not done).

## 5. Conflicts with the rules, pitfalls, unmeasured, the developer's choices, sources

### Standards (question 8)

RFCs the output must obey, against `references/ref-standards/rfc/` (listing and `standards.toml`
read):

| RFC | For | In `ref-standards` |
| --- | --- | --- |
| 5322 | message format: header syntax, `Date`, `Message-ID`, `In-Reply-To`, `References`, line limits (78 advised, 998 hard) | present |
| 2045, 2046 | MIME headers, `Content-Transfer-Encoding`, multipart and boundaries, `charset` default | present |
| 2047 | encoded words in headers (75 characters, whole characters, `Q` and `B`) | present |
| 2183 | `Content-Disposition` and `filename` | present |
| 2231 | parameter continuation and `filename*=utf-8''…` | present |
| 2049 | conformance and examples | present |
| 4648 | base64 | present (`web`) |
| 8621 | JMAP mail: keywords, mailboxes, `messageId`, threads (the record's names) | present |
| 3501, 9051 | IMAP flags and APPEND (stage 3's seeding) | present |
| 5321 | SMTP, for `Message-ID`'s and addresses' syntax limits | present |
| 6532, 6531 | UTF-8 headers, SMTPUTF8; **only** if the generator adds internationalised addresses (not now) | present |
| 3339, 8601 | dates in JMAP; 5322's own date form is not either | present |
| 5198 | Unicode in network text (the names are NFC) | present |
| **2606**, **6761** | reserved names `example.org`, `.example`, so no address routes | **missing** |
| **4155** | `application/mbox`, the `From ` line | **missing** |
| **3629** | UTF-8, on which 2047's `utf-8` charset and 6532 rest | **missing** |
| **5234** | ABNF, the grammar of 5322 and 2045 | **missing** |
| **6838** | media-type rules, for `application/pdf` and the like | **missing** |
| **5788** | the IMAP and JMAP keyword registry (`$seen`, `$junk`) | **missing** |
| **6657** | the `charset` parameter of `text/*` and its default | **missing** |

Not an RFC and so not in the table: Bernstein's Maildir specification and Courier's Maildir++.
`draft-ietf-emailcore-rfc5322bis` is a draft (search result), not to cite as a standard.

### Conflicts with the rules and pitfalls

1. **Rule 3.** `rand`, `lettre` (or `mail-builder`) and `mailparse` (dev) are new direct
   dependencies and need the developer's approval one by one; `0BSD` needs a `deny.toml` entry
   for `lettre` (through `quoted_printable`) and for `mailparse`.
2. **Rule 2 and the lint table.** The pair `unreachable_pub` against `redundant_pub_crate` was
   unsatisfiable in a binary crate (4); a library crate was not tried. If it meets it there, the
   answer is a grant, and the developer's.
3. **`rand_distr` and `num-traits/std`** (3.4): a silent platform dependence, and the reason for
   integers.
4. **A minor bump of `rand` or `rand_pcg` may change every generated byte** (policy quoted in 3.4);
   the pinned hash makes that visible, and the stage-3 fixture would be regenerated on purpose.
5. **`lettre` pitfalls** in 3.2 (charset constant, trailing CRLF, 7bit below 76, no fold of a
   mailbox list, unfolded 1,500-octet token, `+0000` only). The advisory floor: `>= 0.11.24`
   (display name with CR or LF panics, 0564); `0.11.25` is seven days old, past the three-day
   rule.
6. **`mail-builder` pitfalls:** boundary and `Date` from the clock unless given; `gethostname` by
   default; the same `encodify` as `mail-parser`; `wasm-bindgen` and its family in the lock.
7. **The generator's own `random_range` and `choose_weighted` can panic** on an empty range or
   table (they `assert!` and `unwrap` inside `rand`); our code never passes one, but P11 says that
   is an invariant to test, not to assume. The lints cannot see it.
8. **mbox:** my `From ` line is not RFC 4155's, and nothing checks that no body line begins with
   `From `.
9. **Nothing private** (rule 10): every name, address and word is invented; the domains are
   reserved. No file from outside the scratch was read into a message.

### What is unmeasured

- x86_64, Windows and any 32-bit target (both machines tried are aarch64 and 64-bit; `lettre`'s
  and `mail-builder`'s CI run on `ubuntu-latest` only, `rand`'s `rngs` repository on Linux, macOS
  and Windows).
- Acceptance by a real Stalwart or Dovecot, or by `imaptest`: not installed, not run.
- Statistical independence between neighbouring messages' generators.
- The generation speed of `mail-builder` and of `email-encoding`'s road, for the same mix.
- A million messages end to end (extrapolated from 100,000), memory use, a library crate under the
  lints.
- Legacy charsets (ISO-8859-1, KOI8-R, GB2312, Shift_JIS): neither builder writes them; they need
  `encoding_rs`, as the parsing research says. Also absent: non-UTC `Date`, `message/rfc822`
  attachments, `multipart/related` with inline images, RFC 6532 headers, list headers, a part with
  `Content-Transfer-Encoding: 8bit` or `binary`, folding stress beyond the subject.
- The 12-month release counts of some small crates and the Windows statements of `rand_pcg`
  itself (its README was not read; its CI in `rust-random/rngs` has a Windows job, read).

### The developer's choices

1. `lettre` or `mail-builder` (or `email-encoding` and our own multipart writer), 3.2; and
   whether a cross-parser independence argument for stage 21 is worth 19 more crates.
2. The mean message size and so the fixture's total (3.7); a knob in the crate or a constant.
3. Whether the record is serialised (JSON lines, `serde_json` decided) by the generator crate or
   by its consumers; I kept it out of the generator.
4. Whether `mailparse` (and `0BSD`) is a dev dependency of the generator for its own tests, or a
   Python check is run by hand.
5. Whether the postalsys corpus (CC-BY-4.0, real-world shapes, legacy charsets) enters as stage
   21's fixture: a licence and size question, not a code one.
6. Adding the missing RFCs (2606, 6761, 4155, 3629, 5234, 6838, 5788, 6657) to
   `references/standards.toml`.

### Sources

- Verified by reading: `~/.cargo/registry/src/` for `lettre-0.11.25`, `mail-builder-2.0.1`,
  `email-encoding-0.4.3`, `rand-0.10.4`, `rand_core-0.10.1`, `rand_pcg-0.10.3`,
  `rand_distr-0.6.0`, `fake-5.1.0`, `lipsum-0.9.1`, `maildir-0.6.6`, `mail-parser-1.0.4`;
  `https://crates.io/api/v1/crates/<name>` (versions, dates, owners, licences);
  `~/.cargo/advisory-dbs/` (RustSec, as cloned by `cargo deny` today);
  <https://rust-random.github.io/book/crate-reprod.html>;
  <https://stalw.art/docs/development/test/>;
  <https://stalw.art/docs/migration/import-export/import/maildir/> and `.../takeout/`;
  <https://cr.yp.to/proto/maildir.html>; <https://www.rfc-editor.org/rfc/rfc4155.txt>;
  <https://doc.dovecot.org/main/core/config/mailbox_formats/maildir.html> and `.../mbox.html`;
  <https://doc.dovecot.org/main/core/man/doveadm-import.1.html>;
  `dovecot/imaptest` `src/imaptest.c`, `src/mailbox-source-random.c` (raw files);
  `mozilla/releases-comm-central` `mailnews/test/resources/MessageGenerator.sys.mjs`;
  <https://github.com/postalsys/synthetic-email-corpus> README; GitHub workflow listings of
  `lettre/lettre`, `stalwartlabs/mail-builder`, `rust-random/rngs`, `staktrace/mailparse`;
  Python 3.15.2's `email.generator`.
- Recalled and marked so: Maildir flag letters beyond Dovecot's page; Maildir++'s content;
  `stalwart-cli import messages` (search snippets); `doveadm import` for non-mdbox sources; Cyrus's
  Cassandane generator.
- The earlier research `docs/superpowers/research/stage-01/parsing.md` was read for the stage-21
  context (`mail-parser`'s `unsafe` counts match my own: 108, 267, 135).

## 6. Follow-up: the generator on mail-builder

All figures below were measured on 2026-12-09 in the scratch sub-package `pkg2/` (the lettre one,
`pkg/`, is kept). Source of the rules: `mail-builder` 2.0.1, `src/mime.rs` and
`src/encoders/encode.rs`, read directly (verified).

### 6.1 The port and the lints

`mail-builder =2.0.1` with default features off, `encodify =1.0.3` (see 6.2), `rand =0.10.4`
(no defaults, `alloc`), `rand_pcg =0.10.3`, `rand_core =0.10.1`; dev: `mailparse =0.19.0`. Date
(`.date(i64)`), Message-ID, In-Reply-To, References and every multipart boundary are supplied, so
nothing reads the clock or the host name. The program is 937 lines against 914 for the lettre one.
Clippy with the root lint table and `build.warnings="deny"`: one finding on the first compile,
`dead_code` on a helper (`brackets`) that mail-builder makes unnecessary, since it adds the angle
brackets itself; I deleted the function. No other lint fired, and none is on a line I would call
a problem of the library. Nothing was allowed or expected.

### 6.2 How mail-builder chooses a transfer encoding (verified)

In `MimePart::write_part`: if the part carries a `Content-Transfer-Encoding` header (set with
`.transfer_encoding("..")`) the body is written exactly as given and the part is "raw". Otherwise a
part whose Content-Type is `text/*` goes through `BodyEncoding::for_text`, and any other part is
base64. `for_text(input, is_body)` picks:

1. `7bit` when no byte is 0x7F or above, no line (counting its LF) is longer than 77 octets, the
   text does not end in a space or tab, no body line ends in a space or tab before its line break
   (`is_body` only), and no line break is a bare LF (attachments only; for a body, bare LF is
   rewritten to CRLF);
2. else quoted-printable when its encoded length is strictly less than the base64 length;
3. else base64.

A caller cannot say "7bit", "quoted-printable" or "base64" for a part and have the library do the
work: the header is all-or-nothing, so forcing means pre-encoding the body and passing it as a
raw part. Cost of that: the generator calls `encodify` (`qp::BODY.encode`,
`base64::MIME.encode`) itself, passes the result as the body and names the encoding. Two things
to know: a 7bit raw body must itself keep lines under 76 octets and be ASCII (the generator
falls back to quoted-printable when it is not, as the lettre port did), and `encodify` is then
a direct dependency (it is already in the lock as `mail-builder`'s own dependency, so no
lock growth, but the manifest names it).

### 6.3 Options for the record's encoding field

I built both (a) and (b); the program takes `force` or `auto` as its last argument.

- (a) Force by pre-encoding. Record is exact by construction. 0.47 to 0.49 s per 100,000
  messages. Adds a direct `encodify` dependency; the bytes are no longer "what mail-builder
  writes" for bodies, and the proportions of encodings are the ones the mix asks for
  (7bit 2,790, quoted-printable 15,738, base64 21,618 text and attachment parts over 20,000
  messages).
- (b) Let the library choose; derive the field with `predict()`, a 35-line function holding the rule
  of 6.2. 0.53 to 0.54 s. 20,000 messages, 0 disagreements between the record and the header
  that Python's `email` strict policy read (7bit 4,067, quoted-printable 6,317, base64 29,762).
  The rule is private to the library, so a release that changes it makes the record wrong without
  a compile error; the 20,000-message check, run in the fast group, catches it at once. The mix
  loses control of the proportions: base64 dominates because random attachment bytes and CJK or
  Cyrillic text are shorter in base64.
- (c) Omit the field. Nothing to maintain; the record keeps type, charset, filename, decoded
  length and a digest. What stage 21's oracle loses: it can no longer assert that the parser
  reported the right `Content-Transfer-Encoding` for a part (a parser that always decodes
  correctly and always reports `7bit` would pass), and it cannot ask for "a message that uses
  quoted-printable with a soft break at column 76" by name, only find one by search.

Recommendation: (a). The oracle keeps its strongest assertion and the mix controls the
proportions; the cost is one named dependency that is already in the lock and 35 lines fewer
than (b) of library-rule mirroring. (b) is the fallback if the developer would rather the bytes
be exactly what the library writes; (c) only if both are rejected.

### 6.4 The mix over 20,000 messages (seed 7), both modes

| Item | force | auto |
| --- | --- | --- |
| messages | 20,000 | 20,000 |
| 7bit / quoted-printable / base64 parts | 2,790 / 15,738 / 21,618 | 4,067 / 6,317 / 29,762 |
| RFC 2047 subjects (every non-ASCII subject, seven scripts) | 12,994 | 12,994 |
| RFC 2231 `filename*` | 4,243 | 4,243 |
| messages with a folded header | 14,514 | 14,514 |
| longest line (octets, without CRLF) | 78 | 78 |
| lines over 78 / over 998 | 0 / 0 | 0 / 0 |

The 998 limit and the 78 advice hold; the counts come from `stats.py` over the raw files. I did
not run the check on 100,000 messages: 20,000 already covers every shape, and the 100,000 runs
below hash the whole output.

### 6.5 Independent checks (20,000 messages, both modes)

- Python `email` with `policy.SMTP` and `raise_on_defect`: the record's type, charset, encoding,
  filename, decoded length, subject, addresses, Date, Message-ID, In-Reply-To, References and
  size all match; 0 problems in both modes.
- `mailparse` 0.19.0: subject and every leaf's type and decoded length match the record; 0
  disagreements in both modes (40,000 messages).
- `mail-parser` 1.0.4 (same codec as the builder, so not independent): same, 0 disagreements.

Note that `mailparse` checks the decoded length, so a wrong transfer encoding in the header would
show as a different length; it does not read the header label directly. The label is checked
by Python.

### 6.6 Determinism and speed

SHA-256 of 100,000 messages as one mbox (seed 7), first 16 hex digits:

| Mode | macOS run 1 | macOS run 2 | `zganda-linux` (aarch64) |
| --- | --- | --- | --- |
| force, mbox (405,235,373 bytes) | 6ba18b741d5cad1b | 6ba18b741d5cad1b | 6ba18b741d5cad1b |
| auto, mbox (389,995,973 bytes) | 55abc5668e327683 | 55abc5668e327683 | 55abc5668e327683 |
| force, records JSON lines | da93a5afe788d698 | (same, on one run) | da93a5afe788d698 |

Release build (`panic = "abort"`, `lto = "fat"`): 100,000 messages in 0.47 to 0.55 s writing
the mbox, about 200,000 messages per second, 800 MB per second. The lettre prototype measured
1.05 to 1.11 s on the same machine in the same run, so the port is twice as fast. The Linux
scratch copy and the older `~/scratch-mailgen` were removed.

### 6.7 Lock growth

Final set: `mail-builder` (no defaults), `encodify`, `rand` (no defaults, `alloc`), `rand_pcg`,
`rand_core`; dev `mailparse`. New against the repository `Cargo.lock`: 22 packages.

- Normal dependencies: `mail-builder`, `encodify`, `simdutf8`, `rand_pcg`, plus the crates
  that `mail-builder` brings for the `wasm32` target only: `web-time`, `js-sys`, `wasm-bindgen`
  (+ `-macro`, `-macro-support`, `-shared`), `bumpalo`, `futures-util`, `futures-core`,
  `futures-task`, `slab`. They are never compiled on the three desktop targets but they are in
  the lock and `cargo deny` sees them (all MIT or Apache-2.0).
- Dev only, from `mailparse`: `mailparse` (0BSD), `charset`, `quoted_printable` (0BSD),
  `encoding_rs` ((Apache-2.0 OR MIT) AND BSD-3-Clause), `data-encoding` (MIT),
  `base64` 0.22.1, `multiversion_no_op`.
- Beyond `deny.toml`'s allow list (GPL-3.0-only, MIT, Apache-2.0, Unicode-3.0, Zlib): `0BSD`
  (`mailparse`, `quoted_printable`) and `BSD-3-Clause` (`encoding_rs`). All three are dev-only.
  This is the developer's to decide; I did not touch `deny.toml`.
- A second version of a crate already locked: `rand_pcg` 0.10.3 beside 0.3.1. `memchr` 2.8.3
  is already locked (the resolver suggests 2.8.4).
- 3-day rule: not checked per crate in this section; section 3's table holds the dates of the
  crates it covers.

### 6.8 Can the surface stay `Corpus::new(seed).message(index) -> (bytes, record)` with `Mix::default()`?

Yes, provided the mix is a plain value and no draw depends on a parameter's value. `Mix` holds
explicit fields (shape weights, script weights, the attachment size exponent cap and base,
attachment count cap, the encoding weights); `Mix::default()` holds today's constants, so the
default's bytes are fixed by the pinned hash and a test. A later stage asks for heavier attachments
with `Mix { attachment_size: .. , ..Mix::default() }`. One thing to change in the prototype
for this to hold: the content stream is now a single `Pcg64` per message, and `geometric(rng, 7)`
draws a variable number of values, so a larger cap shifts every later draw in that message
(keywords, later parts). The fix is to seed each part from its own stream, `(seed, index,
part ordinal, tag)`, and draw a fixed number of values per decision (a uniform draw mapped to
the size through the mix, not a loop). Then only the parameter that changed alters the bytes
of the parts it touches. I did not build or test this change; it is a design argument from the
prototype's code, marked as reasoned, not measured.

### 6.9 Not verified

The `predict()` rule was tested against 40,000 messages and the source, not against every
possible input; a library release that changes `for_text` is the risk, and only (a) is immune.
I did not run `mailparse` on mbox output, only on Maildir files.
