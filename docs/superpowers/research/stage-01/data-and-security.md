# Stage 1 research: data and security primitives

Written on 2026-12-09. Area: serialisation, bytes and strings, collections, iterators, time,
Unicode text, secrets in memory, randomness, TLS and cryptography. Nothing here is adopted: rule 3
leaves each direct dependency to the developer, and every "propose" below is a proposal.

**How claims are marked.** **verified** means a command run or a page read today (2026-12-09); the
command or URL is named. **recalled** means memory, unchecked. The earlier survey
(`libraries.md`) is cited by section where I rely on a figure I did not re-measure.

**What I ran.** Registry facts: `https://crates.io/api/v1/crates/<name>` and `/owners` for 66
crates. Advisories: the RustSec clone at commit `35cac1c` (2026-12-08) under
`crates/<name>/`. `unsafe` counts: a token count over `src/` with comments and string literals
stripped (same method as `libraries.md` section 1; it reproduces its figures for `jiff` 79,
`serde_json` 13 and `aws-lc-rs` 381). Crates added: `probe.sh` (48 probes named `data-*`).
Lints: a scratch workspace of five crates with the root `[workspace.lints.*]` tables, the root
`clippy.toml`, and a copy of `crates/domain/clippy.toml` for the pure one, run as
`cargo clippy --manifest-path <scratch>/Cargo.toml ... --config 'build.warnings="deny"'`. Licences
and advisories: `cargo deny` 0.22.3 with the repository's `deny.toml`. All files are under
`/private/tmp/claude-501/s/713062087652/scratchpad/stage1/data-and-security/` (the workspace is
`w/`, probe results are `probes.out` and `unsafe.out`).

## 1. The strategy I would propose

### 1.1 Rules a programmer follows

**Serialisation**

1. **`serde` derives live only in the effect crates, and only on private wire types.** The pure
   crates (`zganda-domain`, `-kit`, `-app`) and `zganda-backend` do not depend on `serde` at all:
   not declaring the dependency is the guard, because a derive cannot compile without it
   (P14: a crate boundary is stronger than a lint). Allowed: the protocol crates (`-jmap`,
   `-imap`, `-smtp`, later the DAV crates) for their wire structs; `zganda-store` only for a
   stored form that is not a column (prefer columns); `zganda-runtime` and `zganda-cli` for
   configuration and command-line output. `zganda-engine` and `zganda-shell` have no need.
2. **A wire struct is never the domain value.** The pattern: a `pub(crate)` struct that derives
   `Deserialize`, with plain fields (`String`, `Option<String>`, `BTreeMap<String, bool>`), then
   `TryFrom<Wire> for DomainValue` (or a function returning `Result`), where the domain's smart
   constructors run once (P3, P4). Wire structs do not hold `jiff::Timestamp` or any domain
   newtype: a field that fails to parse would reject the whole object, which loses P10's
   tolerance. Dates arrive as `String` and are parsed in the conversion, where the tolerance is
   recorded.
3. **Server input is accepted liberally: no `deny_unknown_fields`.** `serde` ignores unknown
   fields by default, which is P10's "accept liberally". Unknown fields are made visible, not
   fatal: in fixture tests, `serde_ignored` lists them (verified: it returned `["x-ext"]` for an
   extra property). `deny_unknown_fields` belongs to formats we write ourselves and read back
   (configuration, any stored form), where an unknown field is a bug or a downgrade.
4. **No `serde_json::Value`, and `RawValue` only where JMAP forces it.** Typed structs only.
   JMAP's `[name, arguments, callId]` response triples need the arguments parsed by `name`:
   read them as `Box<RawValue>` and parse a second time by the method name, or write one
   `Visitor`. `serde_json` is `>= 1.0.157` always (section 3.1, advisories).
5. **A serde error is never formatted into a message, a log or an error value.** Verified:
   `serde_json::Error`'s `Display` echoes the offending value (`invalid type: string "yes"`) and
   `serde_path_to_error`'s path echoes map keys (`mailboxIds.secret-mailbox@x.org`). Keep
   `Error::classify()`, `line()` and `column()` and nothing else. This is rule 10 at the edge.
6. **Optional serde helpers: none at the foundation.** `serde_with` only with
   `default-features = false, features = ["macros"]` and only if its `DisplayFromStr`-style helpers
   earn their place (section 3.1 explains the default-feature trap). `serde_repr`,
   `serde_bytes`, `serde_path_to_error`: when a wire format needs one, not before.
7. **The `zganda-render` pipe uses hand-written length-prefixed frames,** parsed by a total parser
   in the parent (`libraries.md` 6.3 agrees). If the developer wants a library: `rmp-serde`
   (`forbid(unsafe_code)`, no open advisory) or `postcard` with `default-features = false`.
   `bincode` is excluded (RUSTSEC-2025-0141, unmaintained).
8. **JSON speed is not a concern.** Verified: 50,000 JMAP-shaped `Email` objects (9.4 MB) parsed
   into wire structs by plain `serde_json` in 10 ms (about 900 MB/s, release profile of the
   workspace) and converted in 6 ms. A million messages is about 190 MB: 0.2 s of CPU, behind the
   network and SQLite. `simd-json` and `sonic-rs` add 9 and 13 new crates and hundreds of `unsafe`
   tokens for nothing.

**Bytes and strings: one rule per kind of text**

| What | Type | Where |
| --- | --- | --- |
| Text a person or a validated protocol field carries | `String` while built, newtype over `Arc<str>` once it is a value that is cloned (events, view models) | all crates |
| Bytes still to be decoded (raw header, MIME part, IMAP literal) | `&[u8]` / `Vec<u8>`, with `bstr::ByteSlice` for searching and trimming | protocol and MIME crates |
| A message body or attachment in flight | `bytes::Bytes` | protocol, engine, store only |
| A body in the domain | a blob reference, never the bytes (§8: bodies are files) | domain |
| Names repeated across many values (keyword, role) | a closed `enum` plus `Other(Box<str>)` (§7 "open type") | domain |
| Borrowed-or-owned results of a parser or the normaliser | `Cow<'a, str>`, never stored in a type | parsers |

`smol_str`, `compact_str`, `ecow` wait for a measurement of memory at a million messages; the
store, not the core, holds the messages, so they probably never arrive.

**Collections**

1. Pure crates use `BTreeMap` and `BTreeSet`. `IndexMap` where insertion order is the meaning
   (verified: `iter_over_hash_type` does not fire on it).
2. **Add two entries to the pure crates' `disallowed-types`: `hashbrown::HashMap` and
   `hashbrown::HashSet`.** Verified loophole: today neither the ban (it names `std` paths) nor
   `iter_over_hash_type` catches a `hashbrown::HashMap` with a fixed hasher; with the entries
   Clippy fires.
3. Hash maps in the effect crates are allowed, and `iter_over_hash_type` still covers them: such a
   map is looked up, never iterated into an output.
4. Small vectors, arenas and compressed sets (`smallvec`, `tinyvec`, `slotmap`, `roaring`) wait for
   the stage-7 and stage-8 measurements. If a set of identifiers is wanted, local identifiers are
   `u64`, so it is `roaring::RoaringTreemap`, not `RoaringBitmap` (32-bit).

**Iterators.** Std first. `itertools` is adopted with its first real use, not before: it is
lint-clean (verified) and two crates, but the foundation has no use that std does not cover. Its
`partition_map` with `either` is the Haskell `partitionEithers` the developer may want.

**Time.** `jiff` 1.1.x, `default-features = false, features = ["alloc"]` in the pure crates;
`std` in `zganda-engine` and the runtime.

1. A point in time is `jiff::Timestamp`, wrapped per meaning (`ReceivedAt`, `SentAt`,
   `ModifiedAt`): a newtype per meaning, as for identifiers. A header's author offset, when kept,
   is a `jiff::tz::Offset` beside the instant.
2. Elapsed time is `jiff::SignedDuration`; calendar arithmetic is `jiff::Span` and only with a
   zone in hand. The engine's timers use `std::time::Duration` (what the runtime wants).
3. A zone is a value (`jiff::tz::TimeZone`) given to pure code, never looked up by name in it.
4. **The clock is a port.** The pure crates cannot name `Timestamp::now`; the engine's clock
   hands it in. Because Cargo unifies features, `now()` exists in every crate once the engine
   enables `std`, so the ban is a Clippy entry set (section 4).
5. A header date is parsed by `jiff::fmt::rfc2822`, a JMAP date by `Timestamp`'s `FromStr`. Both
   have tolerances that must be recorded (section 3.5).

**Unicode text**

1. Normalise **names the user or the server gives us** (mailbox names, display names, tags) to
   NFC at the edge, with `icu_normalizer`. Never normalise message bodies, headers, keywords or
   server identifiers: those are compared as the server sent them, or not at all.
2. Compare for search and "same name?" with NFKC plus case folding (`icu_casemap` `fold_string`;
   verified: `Straße` folds to `strasse`).
3. Sort for display with `icu_collator`, in the store (SQLite collation), never in Qt. Verified:
   English order `_x 10 9 apfel Äpfel apple resume Resume résumé zebra Zebra`; Swedish order puts
   `z` before `å ä ö` as it should.
4. Count and cut text by grapheme with `unicode-segmentation` (already in the lock, no `unsafe`);
   `icu_segmenter` only for words and lines when stage 33 wants a tokeniser.
5. Domain names: `idna` (UTS 46) at the edge; compare the ASCII form, show the Unicode form.
6. **Spoofing:** `unicode-security` (`confusable_detection::skeleton`, `MixedScript`) answers "does
   this display name look like that address or domain" and "is this name a mix of scripts"
   (verified: `p\u{430}ypal` and `paypal` have equal skeletons and the first is mixed-script).
   The domain returns a typed warning; the shell words it.
7. **Not ours:** `unicode-width`, `unicode-bidi`, line breaking, elision, shaping and right-to-left
   layout are Qt's (the shell shows text; the core never lays it out).

**Secrets and private text**

1. A credential is `secrecy::SecretString` (or `SecretBox<[u8]>`); `expose_secret()` is called only
   at the place that uses it (the SCRAM function, the keyring port).
2. Everything else private (an address, a subject, a display name, a body snippet) is wrapped in
   one small hand-written generic, `Private<T>` (about ten lines): `Debug` prints a fixed
   `<private>`, no `Display`, no `Serialize`, an explicit `expose()`. A struct that derives
   `Debug` over such fields is then safe by construction, and so is a `tracing` field.
3. **Why a type and not a lint:** verified, `clippy::use_debug` fires on `write!(out, "{x:?}")`
   but not on `format!("{x:?}")`, and not on the derive; a `tracing` field `?x` does not go
   through it either. Only the type can hold rule 10.

**Randomness**

1. Tests and the synthetic-mail generator use an **owned generator** (`SplitMix64` or
   xoshiro256++ with published test vectors, 15 to 30 lines, plus an owned bounded-integer
   function), unless the developer prefers `rand_pcg` (section 3.8 gives both sides).
2. OS randomness (nonces, idempotency keys) comes from `aws_lc_rs::rand::fill` in an effect crate
   and is passed into pure code as a value. No `rand`, no `getrandom` in the pure crates.

**TLS and cryptography: one family, `aws-lc-rs`**

1. `rustls` (default `aws-lc-rs` provider) with `rustls-platform-verifier` for roots. No
   `webpki-roots`, no `rustls-native-certs` directly, no `ring`, no `native-tls`, no OpenSSL.
2. Digests, HMAC, PBKDF2 (SCRAM), constant-time comparison and OS randomness come from
   `aws-lc-rs` too (verified to compile and lint clean under our tables). No `sha2`, `hmac`,
   `blake3`, `subtle` as direct dependencies.
3. These crates sit in effect crates only (protocol crates, and the store for blob hashing).
   Pure code receives a `Digest([u8; 32])` or a nonce as a value.
4. What the foundation commits to now: the family, the licence entries (section 5), the
   `multiple_crate_versions` grants (`untrusted`, `windows-sys`, verified), and the crate edges.
   Stage 4 sets policy (TLS versions, pinning, certificate errors); stage 19 builds the first
   connection.

### 1.2 What our code looks like

```rust
// zganda-jmap, wire.rs: private, derives serde, holds no domain type.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmailWire {
    id: String,
    received_at: String,
    subject: Option<String>,
    #[serde(default)]
    keywords: BTreeMap<String, bool>,
    mailbox_ids: BTreeMap<String, bool>,
}

// The one place the text becomes a value (P4). Tolerances are recorded here.
impl TryFrom<EmailWire> for Email {
    type Error = WireError;

    fn try_from(wire: EmailWire) -> Result<Self, WireError> {
        let received_at = ReceivedAt::parse_rfc3339(&wire.received_at).map_err(WireError::Date)?;
        let mailboxes = MailboxSet::from_ids(wire.mailbox_ids.into_keys())?; // NonEmpty
        Ok(Self::new(received_at, mailboxes, wire.subject.map(Private::new)))
    }
}

// zganda-domain: a point in time is a value; no clock is reachable.
pub struct ReceivedAt(Timestamp);
impl ReceivedAt {
    pub fn parse_rfc3339(text: &str) -> Result<Self, DateError> {
        text.parse::<Timestamp>().map(Self).map_err(DateError::from_jiff)
    }
}
```

The scratch crates `w/domain` and `w/wire` hold the compiled, lint-clean form of this, a
`MailboxName` that normalises, folds and collates, a `Password` over `SecretString`, and an
`Address` that redacts.

## 2. The field

Columns: version and date of the newest release; non-yanked releases since 2025-12-09; owners;
recent downloads (crates.io `recent_downloads`); licence; RustSec advisories in the database
(all fixed in the version named unless said); `unsafe` tokens and whether the root forbids it;
crates the probe adds / new to our lock. Behaviour columns (threads, environment, clock, I/O) are
written only where the source search found something. All **verified** today.

### 2.1 Serialisation

| Crate | Version, date | 12 m | Owner | Downloads | Licence | Advisories | `unsafe` | Crates / new | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `serde` | 1.0.229, 2026-07-18 | 1 | dtolnay + team | 505 M | MIT/Apache | none | 2 | in lock | Adopt (effect crates) |
| `serde_json` | 1.0.157, 2026-12-07 | 12 | dtolnay + team | 509 M | MIT/Apache | 2026-0649, -0650 (fixed 1.0.157), -0659 (fixed 1.0.156) | 13 | in lock | Adopt; floor 1.0.157 |
| `serde_with` | 3.25.0, 2026-11-19 | 9 | one person | 128 M | MIT/Apache | none | 4 (forbids) | 12 / 6 minimal | Not now; only without default features |
| `serde_path_to_error` | 0.1.20, 2025-09-15 | 0 | dtolnay | 154 M | MIT/Apache | none | 0 | 3 / 1 | Later, with care: path echoes map keys |
| `serde_ignored` | 0.1.14, 2025-09-14 | 0 | dtolnay | 27 M | MIT/Apache | none | 0 | 2 / 1 | Test-only aid |
| `serde_repr` | 0.1.21, 2026-07-18 | 1 | dtolnay | 113 M | MIT/Apache | none | 0 | 5 / 1 | When a numeric enum appears |
| `serde_bytes` | 0.11.19, 2025-09-15 | 0 | dtolnay | 60 M | MIT/Apache | none | 5 | 2 / 1 | Only for a binary stored form |
| `simd-json` | 0.19.0, 2026-10-27 | 6 | four people | 8 M | Apache/MIT (+BSL-1.0, Unlicense, Zlib in tree) | RUSTSEC-2019-0008 (old) | 513 | 23 / 9 | Reject: speed not needed |
| `sonic-rs` | 0.5.12, 2026-11-19 | 6 | CloudWeGo | 3.8 M | Apache-2.0 (+BSD-2-Clause) | none | 230 (file and thread tokens too) | 27 / 13 | Reject |
| `postcard` | 1.2.0, 2026-11-29 | 4 | one person | 53 M | MIT/Apache | none own; default feature pulls `heapless` 0.7 with nine unsound notices | 11 | 10 / 2 (no defaults) | Only without defaults |
| `bincode` | 3.0.0, 2025-12-16 | 1 | one account | 93 M | MIT | **RUSTSEC-2025-0141 unmaintained** | n/a | n/a | Reject: gate error |
| `rmp-serde` | 1.3.1, 2025-12-23 | 1 | two people | 36 M | MIT | RUSTSEC-2022-0092 (fixed 1.1.1) | 0 (forbids) | 6 / 4 | The library choice, if any |
| `ciborium` | 0.2.2, 2024-01-24 | 0 | Enarx team | 99 M | Apache-2.0 | none | 0 | 15 / 6 | Reject: no release in 2 years |
| `bitcode` | 0.6.9, 2025-12-18 | 2 | two people | 3.9 M | MIT/Apache | none | 134 | 7 / 3 | Reject: not for untrusted bytes |
| hand-written frames | n/a | n/a | us | n/a | n/a | n/a | 0 | 0 | Recommended for the pipe |

### 2.2 Bytes, strings and collections

| Crate | Version, date | 12 m | Owner | Downloads | Advisories | `unsafe` | Crates / new | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `bytes` | 1.12.2, 2026-11-17 | 4 | tokio team | 390 M | 2026-0007 (`BytesMut::reserve`, fixed 1.11.1) | 141 | 1 / 1 | Effect crates; arrives with the HTTP client anyway |
| `bstr` | 1.14.0, 2026-11-18 | 5 | BurntSushi | 149 M | none | 39 | 2 / 1 | Adopt at MIT/IMAP parsing (stage 21) |
| `smol_str` | 0.3.7, 2026-10-20 | 3 | rust-lang | 60 M | none | 37 | 1 / 1 | Wait for a measurement |
| `compact_str` | 0.10.0, 2026-07-13 | 3 | one person | 96 M | none | 180 | 7 / 2 | Wait; mutable, larger |
| `ecow` | 0.3.1, 2026-09-02 | 2 | one person | 6 M | none | 83 | 1 / 1 | Wait |
| `Arc<str>`, `Cow` | std | n/a | n/a | n/a | n/a | 0 | 0 | The rule above |
| `indexmap` | 2.14.2, 2026-09-05 | 5 | bluss, cuviper | 564 M | none | 12 | in lock | Adopt (already there) |
| `hashbrown` | 0.17.2, 2026-11-22 | 3 | rust-lang | 1,059 M | 2024-0402 (borsh, fixed 0.15.1) | 453 | in lock | Ban by name in pure crates |
| `smallvec` | 1.16.6, 2026-11-29 | 15 | servo | 453 M | five old, all fixed | 80 | 1 / 1 | Wait |
| `arrayvec` | 0.7.9, 2026-11-28 | 3 | bluss | 218 M | none | 55 | 1 / 1 | Wait |
| `tinyvec` | 1.13.3, 2026-09-13 | 6 | Lokathor | 293 M | none | 0 (forbids) | 1 / 1 | The choice if a small vector is wanted |
| `slotmap` | 1.1.1, 2025-12-06 | 0 | one person | 50 M | none | 89 | 2 / 2 (Zlib) | Wait |
| `roaring` | 0.12.0, 2026-10-28 | 4 | two people | 22 M | none | 21 | 10 / 6 | Wait for stage 8's measurement |
| `im`, `rpds` | 15.1.0 (2022); 1.2.1 | 0; 1 | one person each | 5 M; 7 M | none | not counted | n/a | Reject: persistent maps unneeded; `im` is `MPL-2.0+` and idle |
| `itertools` (+`either`) | 0.15.0, 2026-06-16 | 1 | three people | 538 M | none | 10 | 2 / 2 | Adopt at first use |

### 2.3 Time and Unicode

| Crate | Version, date | 12 m | Owner | Downloads | Advisories | `unsafe` / root | Crates / new | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `jiff` (+`jiff-core`) | 1.1.0, 2026-12-02 | 34 | BurntSushi | 159 M | none | 79 + 1 | 2 / 2 (`alloc`); 3 / 2 with `serde` | Adopt |
| `time` | 0.3.55, 2026-08-01 | 9 | one person | 289 M | 2026-0009 (fixed 0.3.47) | 272; reads clock (6 tokens) | 6 / 6 | Reject: no zone database, more `unsafe` |
| `icu_normalizer` | 2.4.0, 2026-10-22 | 3 | ICU4X team | 320 M | none | 35 | 28 / 24 | Adopt |
| `icu_casemap` | 2.4.0, 2026-10-22 | 3 | ICU4X team | 6 M | none | 2 | 27 / 23 | Adopt |
| `icu_collator` | 2.4.1, 2026-12-03 | 7 | ICU4X team | 12 M | none | 7 | 33 / 29 | Adopt |
| `icu_segmenter` | 2.4.0, 2026-10-22 | 4 | ICU4X team | 26 M | none | 2 | 30 / 26 | Stage 33 |
| `unicode-segmentation` | 1.13.3, 2026-06-01 | 2 | five people | 214 M | none | 0 | in lock | Adopt (domain) |
| `unicode-normalization` | 0.1.26, 2026-10-16 | 1 | five people | 183 M | none | 5 | 2 / 2 | Not needed: ICU4X arrives with `idna` |
| `idna` | 1.1.0, 2025-08-21 | 0 | servo | 322 M | 2024-0421 (fixed 1.0.0) | 16 | 30 / 26 | Adopt (stage 5); no release in a year, no advisory |
| `unicode-security` | 0.1.3, 2026-11-02 | 1 | unicode-rs team | 7.8 M | none | 0 | 4 / 4 | Adopt for spoofing checks |
| `confusables` | 0.1.0, 2023-08-23 | 0 | one person | 8.5 k | none | not counted | n/a | Reject: idle, licence `GPL-3.0` |
| `unicode-bidi` | 0.3.18, 2024-12-16 | 0 | servo | 133 M | none | 1 | 1 / 1 | Not ours (Qt) |
| `unicode-width` | 0.2.3, 2026-10-28 | 1 | five people | 269 M | none | 0 (forbids) | in lock | Not ours (Qt) |

### 2.4 Secrets, randomness, TLS and cryptography

| Crate | Version, date | 12 m | Owner | Downloads | Advisories | `unsafe` / root | Crates / new | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `secrecy` | 0.10.3, 2024-10-09 | 0 | one person | 69 M | none | 0 (forbids) | 2 / 2 | Adopt: finished, not abandoned |
| `zeroize` | 1.9.2, 2026-11-17 | 3 | RustCrypto | 316 M | none | 18 | with `secrecy` | Adopt (through `secrecy`) |
| `subtle` | 2.6.1, 2024-06-24 | 0 | dalek team | 287 M | none | 2; `BSD-3-Clause` | arrives with `rustls` | Transitive only |
| `veil` | 0.3.0, 2025-12-22 | 1 | one account | 1.9 M | none | 0; reads env (1 token, `toggle`) | 7 / 3 | Reject (below) |
| `rand` | 0.10.4, 2026-11-15 | 15 | rust-random | 751 M | 2026-0097 (unsound with `log` feature and a custom logger; fixed 0.10.1) | 16 | 2 / 2 | Not in production crates |
| `rand_core` / `rand_pcg` | 0.10.1 / 0.10.3, 2026-11-18 | 12 / 7 | rust-random | 754 M / 151 M | rand_core old pair, fixed | 0 (forbid) | 2 / 2 together | The library option for tests |
| `rand_chacha` | 0.10.0, 2026-02-02 | 2 | rust-random | 468 M | none | 0 (forbids) | 4 / 4 (adds `BSD-2-Clause`) | Reject: a CSPRNG for tests, one more licence |
| `rand_xoshiro` | 0.8.2, 2026-11-18 | 3 | rust-random | 56 M | none | 0 (forbids) | 2 / 2 | Same as `rand_pcg`, fewer users |
| `fastrand` | 2.5.0, 2026-07-19 | 2 | taiki-e + team | 350 M | none | forbids (survey) | 1 / 1 | Reject: no stability promise |
| owned `SplitMix64` | n/a | n/a | us | n/a | n/a | 0 | 0 | Recommended for the generator |
| `getrandom` | 0.4.4, 2026-12-07 | 8 | rust-random | 969 M | none | 109 | in lock (0.4.3) | Not needed: `aws-lc-rs` gives `rand::fill` |
| `rustls` | 0.23.48, 2026-12-03 | 17 | rustls team | 332 M | 2026-0285, -0346 to -0349 (fixed 0.23.46) | 0 | 25 / 20 with the verifier | Adopt |
| `aws-lc-rs` | 1.19.0, 2026-10-28 | 15 | AWS team | 144 M | `aws-lc-sys` 2026-0044 to -0048 (fixed 0.39) | 381 + C | 13 / 8 | Adopt: the one family |
| `ring` | 0.17.14, 2025-03-11 | 0 | one person | 275 M | 2025-0007, -0009, -0010 | 228 + C | 8 / 2 | Reject: no release in 21 months |
| `rustls-platform-verifier` | 0.7.1, 2026-09-24 | 2 | rustls team | 137 M | none | 26 | with `rustls` | Adopt |
| `webpki-roots` | 1.0.12, 2026-11-10 | 8 | rustls team | 301 M | 2026-0381 (distrusted roots, fixed 1.0.10) | 0; `CDLA-Permissive-2.0` | 2 / 2 | Reject: bundled roots go stale |
| `rustls-native-certs` | 0.8.5, 2026-10-13 | 3 | rustls team | 222 M | none | 0; reads env (2 tokens) | 9 / 8 | Reject directly (inside the verifier) |
| `sha2` + `hmac` | 0.11.3 / 0.13.0 | 5 / 4 | RustCrypto | 468 M / 283 M | sha2 2021 (old) | 40 / 0 | 13 / 11 | Reject: a second family |
| `blake3` | 1.8.9, 2026-12-01 | 7 | one person | 75 M | none | 243; reads files (9 tokens) | 8 / 3 | Reject for now: second family; speed unmeasured |

## 3. Reasoning per decision

### 3.1 Serialisation

**Where derives are allowed.** `ARCHITECTURE.md` §6 gives the crate graph; §11 says "Bytes are
recognised once, inside the backend (P4). Nothing above it sees a wire format"; §12 says "No wire
format is chosen and no serialiser is derived" for anything crossing the core's edge. Together:
no `Serialize` or `Deserialize` on any type in `zganda-domain`, `-kit`, `-app`, and none on
`zganda-backend`'s value types. The protocol crates derive on their own private wire structs. A
consequence the developer should see: `zganda-cli` that prints JSON cannot derive `Serialize` on
the view model (§12), so it writes its own output structs, a small mirror. That is the price of
§12 and I think it is right: the CLI's JSON is a public interface and must not change when a view
model field is renamed.

The enforcement is the manifest: a crate without `serde` in `[dependencies]` cannot derive.
`jiff`'s `serde` feature only adds impls to jiff's types and cannot make a domain struct derive.
A `deny.toml` `wrappers` entry for `serde` would have to name every third-party crate that depends
on it as well as ours, so I would not add one; the review of a `Cargo.toml` diff is the check
(P14 puts the crate boundary above tooling).

**The strongest alternative: derive `Serialize`/`Deserialize` on the domain** (the common Rust
habit, and what the developer's OCaml `[@@deriving yojson]` experience suggests). It halves the
code and loses P3 and P4: a derived `Deserialize` builds the value field by field and bypasses
the smart constructor, so an illegal value can exist. The mapping layer is not boilerplate, it is
the parser. Rejected.

**Strictness against P10.** P10 says accept liberally, send strictly, record every tolerance.
`deny_unknown_fields` rejects a server's extension property, which is exactly what JMAP allows
servers to add. So: not on input. The tolerance is "an unknown property is ignored", recorded
once as a general rule, and fixture tests with `serde_ignored` show which properties real servers
send, so a register entry names them. `serde(flatten)` into a catch-all map is slower and clashes
with `deny_unknown_fields`; avoid. `#[serde(default)]` on a field is a tolerance and gets a
register entry.

**The OCaml/Haskell view.** A wire struct is the "untyped AST" and `TryFrom` the checker. The
conversion should return `NonEmpty` for the mailbox set rather than a `Vec` plus a runtime check.

**Advisories against `serde_json` (the task asked for a note).** Three, all filed 2026-12-06
(read in the RustSec clone):

- RUSTSEC-2026-0649: deserialising `RawValue` from a `serde_json::Map` skips validation; fixed in
  1.0.157; unaffected `< 1.0.131`.
- RUSTSEC-2026-0650: parsing a `Value` from untrusted input can overflow the stack, bypassing the
  128-level depth limit through the private `RawValue` marker; fixed in 1.0.157. This is the one
  that matters to a mail client, which parses untrusted server JSON.
- RUSTSEC-2026-0659: a `bool` map key starting with a non-ASCII character gives a non-UTF-8 error
  message, undefined behaviour; fixed in 1.0.156. Never key a map by `bool`; we do not.

Rules that follow: no `Value`, `RawValue` only on the JMAP method-response seam, and a floor in the
manifest. **Verified pitfall:** in my fresh scratch workspace the resolver chose `serde_json`
1.0.154 ("published 35 hours ago" was 1.0.157), and `cargo deny` failed all three advisories. Our
real lock holds 1.0.157 only because it was put there with the three-day rule bypassed
(`libraries.md` section 9). Declaring `serde_json = "1.0.157"` in the manifest turns a silent
walk-back into a resolution error that names the cause, until 2026-12-10, after which the rule is
satisfied by itself. Proposal.

**`serde_with`: a trap in its default features (verified).** With `serde_with = "3"` the lock
file gained `chrono` (the unmaintained crate the gate bans), `jiff` 0.2, `schemars` 0.9 and 1.2,
`indexmap` 1.9, `hashbrown` 0.12, `time`, `base64`, `bs58`, `hex` and others: 66 locked packages,
though none is compiled. Cargo records optional dependencies named by `dep?/feature` entries of an
enabled feature, and `std` names them. Clippy's `multiple_crate_versions` reads the lock-wide
package list and fired eight times (`hashbrown`, `indexmap`, `jiff`, `jiff-core`, `jiff-static`,
`jiff-tzdb`, `jiff-tzdb-platform`, `schemars`). `cargo deny` (advisories and bans) was silent,
because it checks the compiled graph. With `default-features = false, features = ["macros"]` the
lock stays clean, and `#[serde_as(as = "DisplayFromStr")]` is lint-clean (no hit on our lines or in
the macro's output). So it is usable but is a trap; plain `#[serde(deserialize_with = ...)]`
helpers do the same in a few lines each.

**Process pipe.** I agree with `libraries.md` 6.3 and add one reason: P4 says the helper's replies
are untrusted input, and a hand-written parser with a length bound is the thing a fuzzer
(§17) can hit directly. The strongest alternative is `rmp-serde`/MessagePack with a closed `enum`
(`forbid(unsafe_code)`, six crates, four new): less code, and the type system keeps both ends
in step, at the cost of a derive in `zganda-render` and a serde error type whose text echoes
values. `bincode` is out (verified RUSTSEC-2025-0141). `postcard` is acceptable only without its
default features (verified: `default-features = false, features = ["alloc"]` is 10 crates, 2 new).
`bitcode` and `rkyv` are built for trusted input. Stage 24 decides.

### 3.2 Bytes and strings

The goal is one answer to "what type is this text". The reasoning:

- The protocol layers see bytes first, and some are not UTF-8 (old headers, 8-bit bodies). Mail
  text must not be forced through `String` before the charset is known (stage 21, `encoding_rs`).
  `bstr` gives byte-string search and trim without that. It is Andrew Gallant's, 39 `unsafe`, and
  adds one crate with `default-features = false, features = ["alloc"]`.
- `bytes::Bytes` is the type every async HTTP and I/O crate hands out; it enters with the HTTP
  client at stage 19 whether we choose it or not. It is cheap to clone and to slice. It does not
  belong in the domain: bodies are files (§8, memory does not grow with the mailbox).
- Values cloned through events and view models (`Clone + PartialEq + Debug + Send + 'static`,
  §12): `Arc<str>` clones without copying and is `Send`. Clippy's `rc_buffer` is on and prefers
  `Arc<str>` to `Arc<String>`, so the lint points the same way. I did not compile an
  `Arc<str>` newtype in the scratch crates; this is reasoning, not evidence.
- `smol_str` (inline up to 23 bytes, immutable, cloneable) compiled lint-clean (verified) and is
  the likely pick if a measurement shows allocation churn from short strings. Nothing at the
  foundation justifies it.

**Strongest alternative:** use `Bytes` for all message data from the wire to the store, to avoid
copies. It is attractive for throughput and I would revisit it at stage 19 and 21 with a
measurement; the domain boundary stays as it is.

### 3.3 Collections

`libraries.md` 5.7 showed that a std map with a fixed hasher cannot be used in a pure crate
(banned type, and `iter_over_hash_type` fires). I add two findings:

- **`indexmap` is fine.** Verified: `for (name, count) in keywords` over an
  `IndexMap<String, u32>` in a copy of the domain's configuration raised nothing. It needs the
  `std` feature for the default `RandomState` type parameter (without it, `IndexMap<K, V>` with two
  parameters does not compile: verified error E0107), but its iteration order is insertion order,
  so `RandomState` costs no determinism.
- **`hashbrown` is a loophole.** `hashbrown::HashMap<_, _, BuildHasherDefault<DefaultHasher>>`
  iterated in the pure crate raised nothing: neither `disallowed_types` (it names std paths) nor
  `iter_over_hash_type`. `hashbrown` is in our lock already (through `indexmap`). The two
  entries in section 5 close it (verified: `use of a disallowed type hashbrown::HashMap`).

`roaring`: local identifiers are `u64` (`NonZeroU64`, §7 and §9: eight bytes a message), and
`RoaringBitmap` holds `u32`. `RoaringTreemap` is the `u64` form. A `BTreeSet<u64>` of a million
identifiers costs about 16 to 24 MB (recalled, not measured); a Roaring set of dense identifiers
is a few MB (recalled). That is a stage-8 measurement on the million-message fixture (rule 7), not
a foundation choice. `slotmap`, `smallvec`, `arrayvec`, `tinyvec`: no use yet. If one comes,
`tinyvec` is the only one that forbids `unsafe` (verified), at the cost of requiring `Default`
elements.

### 3.4 Iterators

Checked against the pinned library source (`references/ref-docs/rust/library`, Rust 1.100.1):
still `#[unstable]`: `intersperse`, `array_chunks`, `try_collect`, `map_windows`, `collect_into`,
`partition_in_place`, `try_reduce`, `try_find`, `cmp_by`/`eq_by`, `next_chunk`, `advance_by`.
Stable and no longer a reason for `itertools`: `is_sorted` (1.82), slice `chunk_by`,
`std::iter::zip`, `array::each_ref`. What `itertools` still adds: `sorted`, `dedup`, `join`,
`exactly_one`, `process_results`, `zip_eq`, `tuple_windows`, `partition_map`, `unique`. Verified: a
`.sorted()` and `.join(",")` chain compiles lint-clean (with `use itertools::Itertools as _;`
because `unused_trait_names` is on). Its `counts` and `into_group_map` return a std `HashMap`, which
the pure crates cannot iterate; `zip_eq` panics by design (P11 allows it, but `panic` lint checks
only our own code, so it will not warn). Verdict: a good library for a Haskell programmer and a
cheap one (two crates with `either`), but "adopt before writing" (rule 3) says adopt when the
first call site exists; `unused_dependencies` enforces that anyway.

### 3.5 Time

**Why `jiff`.** Instants and civil time are different types (`Timestamp`, `civil::DateTime`), a
zone is a value, arithmetic over zones is DST-aware, and RFC 2822 and RFC 3339 parse and print.
That is the type-driven shape the developer wants (a zoned time is a pair of an instant and a zone,
as in Haskell's `time` + `tz`). Release cadence is high (34 in twelve months, one owner, 1.0
reached recently), so Renovate will move it often; the alternative `time` has fewer releases,
272 `unsafe` tokens (jiff: 79 and one in `jiff-core`) and no zone database.

**`alloc` is enough for pure code (verified).** Everything in the scratch domain crate compiled
with `default-features = false, features = ["alloc"]`: `Timestamp` parse and print,
`rfc2822::parse` and `to_string`, `TimeZone::UTC`, `Timestamp::to_zoned_datetime`, `SignedDuration`.
`Timestamp::now()` and `ZonedDateTime::now()` do not exist without `std` (error E0599, verified
under `-p zdomain`).

**The clock ban, with feature unification (verified).** In a workspace build where
`zganda-engine` enables `std`, the pure crate compiles `Timestamp::now()` with no diagnostic.
Likewise `TimeZone::system()`, `TimeZone::get("...")`, `jiff::tz::db()`, `Timestamp::in_tz("...")`
and `ZonedDateTime::now()`: all reach the clock, the environment or the zone files on disk. With
nine entries added to the pure crates' `disallowed-methods` (section 5), eight call sites fired,
each as `use of a disallowed method ...`, on our lines. The entry for `in_tz` matters: `in_tz` takes
a zone *name* and looks it up in the global database (disk) in a `std` build, so a pure function
must take a `&TimeZone` instead. Two caveats:

- Built alone (`cargo clippy -p zdomain`) the `now` entries point at items that do not exist
  without `std`, and Clippy warns "`jiff::Timestamp::now` does not refer to a reachable function".
  The gate runs `--workspace` (justfile line 154), where the engine's `std` makes them resolve
  (verified: no such warning in the workspace run). A developer running `-p zganda-domain` would
  see the warning; `allow-invalid = true` on those two entries (the option Clippy names) would
  silence it, and is a grant that is the developer's to give.
- Clippy matches exact items; `ZonedDateTime::try_from(SystemTime)` is a pure conversion and stays
  allowed. This is a list, not a proof (the existing file says so).

**RFC 5322 dates: what the parser does (verified by running it).** `jiff::fmt::rfc2822::parse`:

| Input | Result |
| --- | --- |
| `Tue, 1 Jul 2003 10:52:37 +0200` and a trailing `(CEST)` | parsed |
| `1 Jul 2003 10:52 EST` (no weekday, no seconds, obsolete zone) | parsed, 15:52Z |
| `Tue, 1 Jul 03 10:52:37 GMT` (two-digit year) | parsed |
| `-0000` offset | parsed as UTC |
| **`Wed, 1 Jul 2003 ...` (weekday does not match the date)** | **rejected** |
| a comment in the middle: `1 Jul 2003 (comment) 10:52:37` | **rejected** (documented gap, issue 39) |
| `31 Jun`, hour `24`, offset `+9959` | rejected |
| second `60` | accepted and clamped to 59 |

Real mail has wrong weekdays, so the conversion needs a recorded tolerance (P10): on failure, strip
the weekday and comments with a small hand-written pre-pass and parse again; if that fails too, the
`Date` is absent and ordering falls back to the server's received time (§7 "Absent, empty and
unknown never share a representation": a distinct variant). That pre-pass is a grammar, so a parser
combinator, not a regular expression (the developer's rule); stage 21 owns it.
RFC 3339 through `Timestamp::from_str`: `Z`, offsets, fractions to nanoseconds, space and lowercase
`t`/`z` accepted (RFC 3339 §5.6 allows both in a note); no offset is rejected (verified).
Printing: `rfc2822::to_string` gave `Wed, 9 Dec 2026 10:00:00 +0000`. The RFC 2822 form drops the
zone name (jiff's own warning), so a calendar value (stage 49 and after) must keep the zone name
separately and be printed in RFC 9557 form.

**`serde` for `jiff`:** a `serde` feature exists (one extra crate, `serde_core`, already in the
lock). Per the wire rule it is not used on wire structs; it is acceptable for stored forms and
configuration.

**The strongest alternative: `time`.** Smaller idea of a zone, and no database: calendars at
stages 49 to 54 would need `time-tz` or a second crate. Rejected on that and on `unsafe`.
`chrono` is excluded by the gate (unmaintained advisory), verified in `libraries.md` 5.4.

### 3.6 Unicode text

Constraint from the repository: the shell owns every word and Qt does layout (§16, §13), but the
core must still decide *identity*, *order* and *validity* of text, because the store sorts and
the domain validates. So the split is:

| Question | Who answers | How |
| --- | --- | --- |
| Is this name valid, and in what normal form do we store it? | domain | `icu_normalizer` NFC at the edge |
| Are these two names/queries the same for search? | domain, store | NFKC + `icu_casemap::fold_string` |
| In what order does a list appear? | store | `icu_collator` registered as a SQLite collation (stage 7) |
| How long is this? Where do I cut it? | domain (limits), shell (elision) | graphemes via `unicode-segmentation`; the shell elides in QML |
| Is this domain the same as that? | domain | `idna` to ASCII, compare ASCII |
| Does this name look like another? | domain | `unicode-security` skeleton and mixed-script |
| Shape, bidi, width, line breaks | Qt | not in Rust |

**Evidence (verified, run in the scratch crate):** NFC joins `Cafe\u{301}` with `Caf\u{e9}`;
`fold_string("Straße")` is `strasse`; `🇳🇿e\u{301}` is two grapheme clusters; the English collator
orders `_x, 10, 9, apfel, Äpfel, apple, resume, Resume, résumé, zebra, Zebra`; the Swedish one
orders `a, z, å, ä, ö`. The calls to `ComposingNormalizerBorrowed::new_nfc()`,
`CaseMapper::new()` and `Collator::try_new(CollatorPreferences::from(&locale), options)` produced
no lint on our lines, and `Collator::try_new` is the one fallible step (returns `Result`, no
panic). One surprise: `Collator::try_new` returns the borrowed form directly in 2.4.1 (no
`as_borrowed()`), which differs from older documentation; use the crate's own source.

**Size (verified):** a release binary (workspace profile: `lto = "fat"`, `strip`, `panic = abort`)
that calls the normaliser, one collator and the case mapper is 1.59 MB, against 0.30 MB for an
empty `main`: about 1.3 MB of compiled data and code. Acceptable for a desktop mail client; this
answers `libraries.md` section 8 item 5 for the three crates.

**Collation is the store's, not Qt's.** `libraries.md` 5.5 says the same: `QCollator` may not sort
a store-backed list. The collator needs a locale; the domain should carry a `SortLocale` value
given by the shell (derived from the user's language), not read `LANG`.

**Spoofing.** `unicode-security` 0.1.3 (UTS 39 skeleton and mixed-script detection; `unicode-rs`
team, last release 2026-11-02, 0 `unsafe`, 4 new crates) did the job above in four lines. I did not
find a confusable-skeleton function in the ICU4X crates I listed (`icu_properties` gives script
data), so I propose `unicode-security`; whether ICU4X has an equivalent I did not check. Policy
(what to warn on, how the shell words it) is stage 5 and 12, not the foundation.

**Alternative strategy:** one library for everything (`icu` meta-crate) and no `unicode-*` crates.
It is tidier. It costs `icu_segmenter` (26 new crates) at the foundation for graphemes that
`unicode-segmentation` gives for one crate already in the lock. Keep the split.

### 3.7 Secrets in memory, redaction

**`secrecy` 0.10.3.** Finished rather than abandoned: no release since 2024-10-09, no advisory,
`forbid(unsafe_code)`, one owner. Verified: `#[derive(Debug)] struct Password(SecretString)` prints
`Password(SecretBox<str>([REDACTED]))`; the scratch lint run is clean (a derived `Debug` over it
needs nothing). It zeroises on drop through `zeroize`. What it cannot do: a `String` copy made
before wrapping, a `QString` in the shell, and the keyring's copy are outside it. The secrets port
(§11, stage 14) states this limit.

**Redaction of other private data.** Options:

| Option | Verdict |
| --- | --- |
| `secrecy` for everything private | Wrong tool: it is for secrets to be exposed once; no `Eq`, no ordering |
| `veil` 0.3.0 derive | **Verified default leaks shape:** `#[redact]` printed `local: "*****"` and `domain: "*******.***"`: the length and the dot position of an address. `#[redact(fixed = 3)]` hides it. Seven crates, three new, one owner, `syn` 2 (in lock). It works, but the safe form is the non-default one |
| hand-written `Private<T>` | About ten lines, one meaning (`<private>`), no derive, no new crate. My pick |
| a `Debug` impl per type | Same effect, repeated; one slip is a leak |

The strongest case for `veil` is partial masking in a *user-visible* diagnostic (show
`a***@e***.org` to help the user recognise an account). That is the shell's job, from a typed
value the shell is allowed to read, not a `Debug`.

**Lints and rule 10.** Verified: `use_debug` fires on `write!(out, "{password:?}")` but not on
`format!("{password:?}")`, `format!("{:?}", x)` or a derive. It is a debugging-remnant lint, not a
privacy lint; the type is the guard. `tracing` field formatting (`?field`) is stage 5.2's open
question in `libraries.md`; with `Private<T>` it is safe whatever the answer.

**One more verified point on serde errors** (section 3.1): the errors echo values and keys.

### 3.8 Randomness

**What `rand` promises (verified, `https://rust-random.github.io/book/crate-reprod.html`).**
"limited commitments to reproducibility"; "Value-breaking changes are permitted in minor
versions"; `StdRng` and `SmallRng` are *non-portable* (may change in any release); every other
item is expected to be portable and tested with vectors, and minor releases may still change
values with a CHANGELOG note. And never sample `usize`.

**The other agent's recommendation, `ChaCha12Rng::seed_from_u64`, checked:**

- Portable across platforms: yes by that policy. Stable across dependency updates: **no**, a minor
  release may change values. It also advises "pin the crate version" (agent) which Renovate
  (everything moves) contradicts for this repository.
- Its `OsRng` and `TryRngCore` example is out of date: in `rand` 0.10.4 `OsRng` is gone and the
  type is `rand::rngs::SysRng` (verified in `rand-0.10.4/src/rngs/mod.rs`). Its general idea,
  OS entropy for secrets, stands.
- `rand_chacha` costs four crates and adds `BSD-2-Clause` to the licence list for a CSPRNG that
  tests do not need. In 0.10 `rand` implements `StdRng` through a separate `chacha20` crate
  (the `chacha` feature of `rand`), so even the name has moved (recalled from the feature list,
  verified at `rand-0.10.4/Cargo.toml`).

**The requirement** "bytes the same on every machine and after every dependency update" is met by
only one candidate: code we own, with a test vector. Verified: a `SplitMix64` of 20 lines passed
`cargo clippy` after four reshapes (my first draft hit `doc_markdown`, `missing_const_for_fn` and
`arithmetic_side_effects` on `u64::MAX - (u64::MAX % bound)`; the fix is `checked_rem` and
`saturating_sub`) and its first output for seed 0 equals the published `0xE220A8397B1DCDAF`
(`cargo test`, verified). The bounded-integer function (rejection sampling) is the part libraries
change most; owning it is half the reason to own the generator.

**The strongest alternative: `rand_pcg` + `rand_core`.** Two crates, both `forbid(unsafe_code)`,
same owners as `rand`, documented "deterministic and portable", vectors tested. Compiles lint-clean
in the scratch crate (`Pcg64Mcg::seed_from_u64`). Its risk is exactly the policy above: a minor
release may change `seed_from_u64`'s expansion or the output. Rule 3 says use a library before
writing one, so this is the developer's choice; my evidence is that the stability promise, not the
size, is the reason to own it. A property-test library chosen in the testing area will bring its
own `rand`; that is a test dependency and does not make `rand` foundational.

**OS randomness:** `aws_lc_rs::rand::fill` (verified: compiles and lints clean) keeps one family.
`getrandom` 0.4.3 is in the lock (build-only) and 0.4.4 exists; a direct `getrandom` dependency
adds 109 `unsafe` tokens of ours to review for nothing. Identifiers: nothing to generate (the store
assigns them, §7); idempotency keys for the outbox (P9) come from `fill` in the engine, as a value
passed in.

### 3.9 TLS and cryptography

**Verified:** a scratch crate with `rustls` 0.23.48 (default `aws-lc-rs`),
`rustls-platform-verifier` 0.7.1 and `aws-lc-rs` 1.19.0 compiled on macOS arm64 (`aws-lc-sys`
0.47.0 built its C in a few
seconds with `cc` and `cmake` crates and the host compiler) and linted clean on our lines for:
`ClientConfig::builder().with_platform_verifier()?.with_no_client_auth()`, SCRAM-SHA-256's
`pbkdf2::derive`, `hmac::sign`, `digest::digest`, `constant_time::verify_slices_are_equal`, and
`rand::fill`. Only `must_use_candidate` fired, on my function. This answers `libraries.md` item 1
of section 8 for macOS only; Linux arm64 and the container were not built.

**What the lock-wide lint did (verified):** Clippy's `multiple_crate_versions` fired for
`untrusted` (0.7.1 from `aws-lc-rs`, 0.9.0 from `rustls-webpki`) and `windows-sys` (0.52.0 through
`ring`, which is only in the lock as an optional edge, and 0.61.2 from the platform verifier). Both
need `allowed-duplicate-crates` grants, as `syn` has.

**Licences (verified, `cargo deny check licenses` with our `deny.toml` on the scratch workspace):**
rejected today: `ISC` (`rustls-webpki`, `untrusted` both versions), `ISC AND (Apache-2.0 OR ISC)`
(`aws-lc-rs`), the long `aws-lc-sys` expression, `BSD-3-Clause` (`subtle`), and one the earlier
survey did not list: **`CDLA-Permissive-2.0` for `webpki-root-certs` 1.0.12**, which
`rustls-platform-verifier` 0.7.1 brings. Everything else in this report (serde, jiff, ICU4X,
indexmap, itertools, secrecy, roaring, bstr, smol_str, unicode-security) needs no new entry:
`cargo deny` complained only about the five above, and advisories only about the old
`serde_json`.

**Why one family.** Two cryptographic implementations in a binary double the audit surface, the
advisories to watch (`aws-lc-sys` has five in March 2026 alone; `ring` three in 2025) and the C
or assembly to build. `rustls`'s default provider is `aws-lc-rs`, so TLS already brings it, and it
exposes everything a mail client needs from a crypto library (SCRAM, PKCE's SHA-256, HMAC for
OAuth, PBKDF2). `ring` is the provider `rustls` is moving away from (recalled; the last `ring`
release is 2025-03-11, verified), and its three 2025 advisories are in the database.

**Roots.** `rustls-platform-verifier` asks the operating system (Security.framework on macOS,
SChannel on Windows; on Linux it reads the system store through `rustls-native-certs`, which is
visible in its tree, verified), so a corporate or user-installed CA and OS revocation work as users
expect. `webpki-roots` is a snapshot of Mozilla's list that ships with our binary: it goes stale
between releases, and a distrust event already needed a fix (RUSTSEC-2026-0381, `emSign`, fixed
1.0.10). `rustls-native-certs` alone loads certificates once, and reads environment variables
(`SSL_CERT_FILE`, two tokens, verified) in a crate we would depend on directly.

**Digests for blobs.** SHA-256 from `aws-lc-rs` (hardware-accelerated on arm64, recalled) is
enough to name a blob by content. `blake3` is faster but is a second family (243 `unsafe`, reads
files) and its speed advantage is not measured here; stage 16 measures against the million-message
fixture.

**The strongest alternative: RustCrypto (`sha2`, `hmac`, `pbkdf2`) beside `rustls` with a
pure-Rust provider.** No C compiler, no `cmake`, and the crates are `no_std`-friendly. It needs a
non-default `rustls` provider crate I did not assess, and the project's own "adopt and prefer the
default" (P13: use each ecosystem the way its community does) favours the default provider.

**Where in the graph.** `aws-lc-rs` has C and `unsafe` of its own, so it cannot be in the pure
crates by §6's "nothing effectful" (it is computation, not I/O, but it is a build burden and a
foreign dependency). SCRAM and PKCE are state machines that can be pure functions of
(`password`, `salt`, `iterations`, `nonce`), with the digest calls behind a small trait or simply
in the protocol crate. `deny.toml`'s `wrappers` mechanism then lists `aws-lc-rs` for the protocol
crates and the store only. That is stage 18, 19 and 16's design; the foundation commits only to the
family and the edges.

## 4. What the gate said

Scratch workspace of five crates (`zdomain` with the pure `clippy.toml`, `zwire`, `zengine`,
`ztestkit`, `ztls`), the root's lint tables, `build.warnings="deny"`, Clippy 1.100.1,
`unsafe_code` forbidden in each. `cargo clippy --workspace --lib --tests` is the gate's own form.

**No lint fired inside any macro or derive output.** Every hit below is on a line of ours.

| Candidate used as zganda would | Result |
| --- | --- |
| `#[derive(Deserialize)]` wire struct, `serde(rename_all)`, `serde(default)`, `TryFrom` to a domain value (`serde`, `serde_json`) | clean |
| `#[derive(Deserialize, Serialize)]` with `deny_unknown_fields` | clean |
| `serde_repr::Deserialize_repr` on a `#[repr(u8)]` enum | clean |
| `serde_with` (macros only) `#[serde_as(as = "DisplayFromStr")]` | clean |
| `serde_with` with default features | 8 `multiple_crate_versions` warnings (hashbrown, indexmap, jiff and relatives, schemars); not on a line of ours but in the lock (section 3.1) |
| `serde_path_to_error::deserialize`, `serde_ignored::deserialize` | clean |
| `jiff` (`alloc`): parse, print, `to_zoned_datetime`, `rfc2822` | clean |
| `map_err(\|_\| ...)` on a jiff error | `map_err_ignore` (my draft); fixed with `\|_error\|`, which the lint accepts |
| `jiff` `Timestamp::now()` in a pure crate, workspace build, no bans | **compiles with no diagnostic** |
| the same with the bans in section 5 | 8 `disallowed_methods` hits on our lines |
| `jiff` `Timestamp::now()` in a pure crate, built alone | error E0599 (no such function without `std`); the config entries warn "does not refer to a reachable function" |
| `icu_normalizer`, `icu_casemap`, `icu_collator`, `unicode-segmentation`, `icu_locale_core` | clean |
| `indexmap::IndexMap` iterated with `for` in a pure crate | clean (`iter_over_hash_type` does not fire) |
| `hashbrown::HashMap` with a fixed hasher, iterated, in a pure crate | **clean (a loophole)**; with the two bans, `disallowed_types` fires |
| `IndexMap<K, V>` without the `std` feature | error E0107 (needs three parameters) |
| `itertools` `sorted()`, `join()` | clean |
| `roaring::RoaringTreemap` collected from an iterator | clean |
| `bytes::Bytes::slice`, `bstr::ByteSlice::find_byte`, `smol_str::SmolStr`, `smallvec::SmallVec` | clean |
| `secrecy::SecretString` inside a `#[derive(Debug)]` struct; `expose_secret()` | clean |
| `format!("{x:?}")` of that struct | clean; `use_debug` does not cover `format!` |
| `write!(out, "{x:?}")` | `use_debug` fires, plus `let_underscore_must_use` on the discarded `Result` |
| `veil::Redact` derive, `#[redact]` and `#[redact(fixed = 3)]` | clean; `#[redact(all)]` on a field is a veil error |
| `unicode_security` skeleton and `MixedScript` | clean |
| `rand_pcg::Pcg64Mcg::seed_from_u64` | clean |
| owned `SplitMix64` | 4 hits on my first draft (`doc_markdown`, `missing_const_for_fn`, `arithmetic_side_effects`; and `?` is not allowed in a `const fn`, so `let ... else`); clean after reshaping |
| `aws-lc-rs` `pbkdf2`, `hmac`, `digest`, `constant_time`, `rand::fill`; `rustls` with the platform verifier | clean on our lines, except `must_use_candidate` on my function; `multiple_crate_versions` for `untrusted` and `windows-sys` |
| any `pub` function in a library, under `--tests` | `dead_code_pub_in_binary` ("function is never used") when no test calls it: a property of my scratch tests, but every library crate's public item needs a user in its own tests |
| `unused_dependencies` | fires for each declared and unused dependency, as `libraries.md` says |

**`cargo deny` (advisories, licences) on the scratch workspace:** the five licence rejections in
3.9; three advisories against `serde_json` 1.0.154, which the resolver chose (3.1). Nothing else.

**Run-time evidence:** the behaviour tests in `w/domain/tests/behaviour.rs` (dates, text, spoofing,
debug output), `w/wire/tests/speed.rs` (throughput, error text) and `w/testkit/src/lib.rs` (the
vector), all passing.

## 5. What it changes in `ARCHITECTURE.md` and configuration (proposals)

All are for the developer to decide; none was applied.

1. **§12, "No wire format is chosen and no serialiser is derived"** could read, after "...across a
   process edge is input, and input is parsed (P4)": "*A serialiser is derived only on private wire
   types in the crates that own a wire or file format (protocol crates, the runtime's configuration,
   the command line's output); `zganda-domain`, `-kit`, `-app` and `-backend` do not depend on
   `serde`.*" That states what §11 and §12 already imply and gives the check (the manifest).
2. **§7** gains three lines: a time point is a `Timestamp` newtype per meaning; a zone is a value
   given in, never a name looked up in pure code; every parsing tolerance of a date is entered in
   the deviations register.
3. **§6, last paragraph** ("Third-party crates are chosen in each stage's design"): add
   "*one cryptography family per binary: `aws-lc-rs`, reached through `rustls`*".
4. **`crates/domain/clippy.toml`** (and the identical `kit` and `app` copies), in
   `disallowed-methods`:
   `jiff::Timestamp::now`, `jiff::ZonedDateTime::now`, `jiff::tz::TimeZone::system`,
   `jiff::tz::TimeZone::try_system`, `jiff::tz::TimeZone::get`, `jiff::tz::db`,
   `jiff::Timestamp::in_tz`, `jiff::civil::DateTime::in_tz`, `jiff::civil::Date::in_tz` (reasons:
   "a pure crate reads no clock", "reads no environment", "a zone name is looked up on disk"), and
   in `disallowed-types`: `hashbrown::HashMap` and `hashbrown::HashSet` ("its order depends on the
   hasher"). All nine method paths resolved in the workspace build (verified). The two `now`
   entries need `allow-invalid = true` if `-p` builds must stay silent (3.5). Also record it in
   `docs/ANALYZER-CONFIG.md`.
5. **`clippy.toml` (root and pure copies): `allowed-duplicate-crates`** gains `untrusted` and
   `windows-sys` when TLS arrives (verified need on macOS arm64; Linux and Windows may need more).
6. **`deny.toml` licences**, when TLS arrives: `ISC`, `BSD-3-Clause`, `CDLA-Permissive-2.0`, and the
   `aws-lc-sys` compound expression, each with its reason (`libraries.md` 3.3 lists four of them;
   `CDLA-Permissive-2.0` is new).
7. **`deny.toml` `[bans] deny`:** `bincode` (and `chrono` is already caught by the advisory) as a
   named ban with the reason, so a future adoption fails on the name; `ring`, `native-tls`,
   `openssl` if the one-family rule is accepted. Whether to ban `serde` by wrapper list: not
   recommended (3.1).
8. **Manifest floor:** `serde_json = "1.0.157"` until the three-day window passes (3.1).
9. **A small `Private<T>`** in `zganda-domain` and the rule "every field that can hold an address,
   a subject, a name or text from a message is `Private<_>` or a secret type" as a §16 line next to
   "Error text and logs are safe to share". It is the only mechanism that holds rule 10 (3.7).
10. **§19 or the stage-1 design record** (`docs/DEPENDENCIES.md`): the table in 1.1 is the
    "bytes and strings" rule; the lint table in 4 belongs in `docs/ANALYZER-CONFIG.md`.

## 6. The other agent's claims

Source: `/private/tmp/claude-501/s/713062087652/scratchpad/agent-task/clean.txt`, lines 201 to 335
and 1015 to 1045 and 1080 to 1100.

| Claim | Verdict |
| --- | --- |
| Use an explicitly named generator, not `StdRng`; `StdRng` is "not a reproducibility guarantee" | **Confirmed** (Rand Book: `StdRng`, `SmallRng` non-portable) |
| `rand_chacha::ChaCha12Rng` is the best general recommendation, "tied to a specified algorithm" | **Partly refuted.** The algorithm is fixed but minor releases may change values (Rand Book); it costs four crates and a new licence (`BSD-2-Clause`, verified). For a stream that must never change, an owned generator is the only guarantee |
| "Pin the crate version if byte-for-byte replay is important" | **Confirmed as advice, unusable here:** Renovate moves every pin (project memory); a test vector is the safeguard |
| `use rand::rngs::OsRng; ... TryRngCore` | **Refuted for `rand` 0.10.4:** no `OsRng`; it is `SysRng` (verified in source) |
| "`rand_pcg::Pcg64`: good for simulations, reproducible streams" | **Confirmed** (portable by policy, `forbid(unsafe_code)`); the same minor-release caveat |
| `fastrand`: small and convenient | **Confirmed**, but it makes no stability promise I could find (`libraries.md` 6.2) |
| "ChaCha12/20 ... generally considered quantum-resistant for random generation"; a 64-bit seed defeats it | **Unverifiable here and irrelevant:** the safe point (a seeded generator is not for secrets; OS entropy is) is confirmed; the post-quantum framing is outside any question we have |
| jiff: "difficult-to-misuse types, nanoseconds, DST-aware arithmetic, IANA zones, RFC 3339/RFC 9557 parsing, separation of instants from civil time" | **Confirmed** (types and parsing run today); it omits that `now()` needs `std` and that RFC 2822 parsing rejects wrong weekdays and mid-string comments |
| `time` is "smaller and well-designed" but jiff stronger for zones | **Confirmed** (6 crates, 272 `unsafe`, no database) |
| `chrono` is "mature and widely adopted" | **Out of date:** RUSTSEC-2026-0543 unmaintained, a gate error (`libraries.md` 5.4) |
| ICU4X for normaliser, segmenter, collator, case map; `unicode-segmentation`, `unicode-normalization` as lighter options | **Confirmed**; `unicode-normalization` is not needed once ICU4X is in (`idna` brings it) |
| "Use ICU segmentation rather than byte or character counts" for user-visible text | **Confirmed in principle**; for graphemes the lighter `unicode-segmentation` suffices and is in the lock; ICU4X segmenter for words and lines |
| `unicode-width` and `unicode-bidi` for terminal width and bidi | **Not ours:** Qt lays out text |
| `serde`, `bytes` ("reference-counted byte buffers for network/protocol boundaries"), `indexmap` ("deterministic insertion-ordered maps") | **Confirmed**; `indexmap`'s determinism verified under `iter_over_hash_type`; `bytes` stays out of the domain |
| `itertools` composable transformations; `either` | **Confirmed** as tools; the foundation need is thin (3.4) |
| `im`, `rpds`, `frunk` persistent and functional data | **Not needed:** `im` is `MPL-2.0+` and idle since 2022; the architecture has no use for persistent snapshots (the model changes through `&mut`, §12) |
| `rustls`, `secrecy`, `zeroize` | **Confirmed** |
| "`thiserror` + `nutype` + `serde`" as the natural core | **Partly refuted for `serde`:** serde stays out of the core (§12) |

## 7. Conflicts and pitfalls; what is left; the developer's choices; sources

### 7.1 Conflicts and pitfalls

- **Feature unification defeats "the pure crate has no clock".** Cargo gives every crate the union
  of features, so `jiff`'s `now` is visible in the pure crates as soon as any crate enables `std`.
  Only the Clippy entries stop it, and Clippy matches exact items (3.5).
- **`multiple_crate_versions` is lock-wide, `cargo deny` is graph-wide.** An optional dependency
  named by a feature (`serde_with` default `std`) enters the lock and trips Clippy though nothing
  compiles it; `cargo deny` stays silent. Test any new dependency with `cargo clippy`, not only the
  probe script (verified for `serde_with`).
- **`ring` sits in the lock** through an optional edge of the TLS stack, which brings `windows-sys`
  0.52 beside 0.61; harmless to the binary, a grant for the lint.
- **The three-day rule against a fix** (`serde_json`, 3.1) is a live trap until 2026-12-10, and
  recurs for any crate whose fix is younger than three days.
- **`use_debug` gives a false sense of safety** (3.7).
- **serde error text and `serde_path_to_error` paths contain private data** (3.1).
- **`veil`'s default masks shape-preserving** (3.7).
- **`jiff` 1.1.0 RFC 5322 gaps** (3.5): wrong weekdays and mid-string comments are rejected;
  seconds `60` are clamped silently.
- **`postcard` default features, `bincode`** (2.1).
- **`dead_code_pub_in_binary` under `--tests`** (section 4): a public function with no test caller
  is flagged in the test target; this is how the repository's own gate behaves, not a candidate's
  fault, but it shapes the first commit of each new crate.
- **Not measured:** Linux arm64 build of `aws-lc-sys` and the platform verifier; the behaviour of
  the platform verifier on a worker thread; `RoaringTreemap` against `BTreeSet` memory at a million
  ids; blob hashing speed; whether ICU4X has a confusables function.

### 7.2 Left to later stages

| Item | Stage |
| --- | --- |
| Security policy: TLS versions, certificate errors, pinning, what the user may override | 4 |
| Normalisation and folding rules for each field; the mixed-script and look-alike warning policy | 5 |
| SQLite collation with `icu_collator`; `RoaringTreemap` versus `BTreeSet`; interning measurement | 7, 8 |
| Which wire format for `zganda-render`; how pixels cross | 24 |
| `bstr` and the MIME grammar; the lenient `Date` pre-pass; `encoding_rs` | 21 |
| The first TLS connection, `bytes`, the HTTP client | 19 |
| SCRAM and OAuth PKCE; the secrets port and keyring | 14, 18, 37 to 43 |
| Blob digest function and speed | 16 |
| Word and line segmentation (`icu_segmenter`) | 33 |
| Calendar types (floating times, RFC 9557 zone names) | 49 to 54 |
| `tracing` field formatting for `Private<T>` | 5 of this stage's diagnostics area, then stage 10 |

### 7.3 Choices that are the developer's

1. A hand-written `Private<T>` (my pick) or `veil` with `fixed` masks (3.7).
2. An owned seeded generator (my pick, for byte stability) or `rand_pcg` (3.8).
3. Whether to adopt `unicode-security` at all, and the first use (stage 5).
4. The nine `jiff` entries and two `hashbrown` entries in `crates/domain/clippy.toml`, and
   `allow-invalid` on the `now` pair (3.5).
5. `serde_json = "1.0.157"` in the manifest, and a ban list for `bincode`, `ring`, `native-tls`,
   `openssl` in `deny.toml`.
6. The one-family rule (`aws-lc-rs` for TLS, digests, HMAC, PBKDF2 and randomness) and the licence
   entries it needs, including `CDLA-Permissive-2.0`.
7. Hand-written frames or `rmp-serde` for the render pipe (stage 24).
8. Whether `zganda-cli` writes its own output structs (the price of §12) or §12 relaxes for one
   `Serialize` view of the view model.
9. Whether `serde_with` is ever wanted (only without default features).

### 7.4 Sources

Verified today (2026-12-09):

- crates.io API for the 66 crates queried: `https://crates.io/api/v1/crates/<name>` and
  `.../owners`; raw files in `.../data-and-security/meta/`.
- RustSec advisory database, commit `35cac1c`, `crates/<name>/RUSTSEC-*.md` for `serde_json`,
  `bytes`, `hashbrown`, `rand`, `rustls`, `rustls-webpki`, `webpki-roots`, `aws-lc-sys`, `idna`,
  `simd-json`, `bincode`, `heapless`.
- Rust Rand Book, "Reproducibility": `https://rust-random.github.io/book/crate-reprod.html`.
- Registry sources under `~/.cargo/registry/src/`: `jiff-1.1.0` (`src/lib.rs`, `src/now.rs`,
  `src/timestamp.rs`, `src/tz/`, `src/fmt/rfc2822.rs`), `serde_with-3.25.0/Cargo.toml`,
  `rand-0.10.4/src/rngs/mod.rs` and `Cargo.toml`, `icu_collator-2.4.1`, `icu_normalizer-2.4.0`,
  `icu_casemap-2.4.0`, `unicode-security-0.1.3`, `veil-0.3.0`, `aws-lc-rs-1.19.0`.
- Rust 1.100.1 library source: `references/ref-docs/rust/library/core/src/iter/traits/iterator.rs`
  (stability attributes of the iterator methods in 3.4).
- Repository: `ARCHITECTURE.md` §3, §6, §7, §8, §11, §12, §16, §17; `Cargo.toml` lint tables;
  `clippy.toml`; `crates/domain/clippy.toml`; `deny.toml`; `justfile` line 154;
  `docs/superpowers/research/stage-01/libraries.md`.
- Commands: `cargo clippy`, `cargo test`, `cargo deny` 0.22.3, `cargo tree`, `probe.sh`, a release
  build for the binary size, in the scratch directory above.

Recalled and not re-checked today: the `rustls` project's deprecation of the `ring` provider; that
SHA-256 in `aws-lc-rs` is hardware-accelerated on arm64; memory figures for `BTreeSet` and Roaring
sets; that `rustls-platform-verifier` uses `rustls-native-certs` on Linux (the tree shows the
dependency on every platform, not which code path runs); the known `deny_unknown_fields` and
`flatten` conflict in serde; GPL compatibility of each licence.
