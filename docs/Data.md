# Data

How zganda carries data: serialised forms, text and bytes, collections, time and Unicode text.

## Serialisation

1. **Domain, kit, core and the backend contract do not depend on `serde`.** A protocol crate
   deserialises into a private wire struct of plain fields, then converts it with `TryFrom`,
   where the domain's constructors run once and each tolerance is recorded (P4, P10).
2. **A wire struct holds no domain type and no time type.** One field that failed to parse would
   otherwise reject the whole object.
3. **Input from a server is accepted liberally:** no `deny_unknown_fields`. That attribute is for
   a format we write and read back ourselves, where an unknown field is a bug.
4. **Typed structs only:** no `serde_json::Value`. `RawValue` only where a format forces a second
   parse chosen by an earlier field.
5. **A `serde` error's text never enters an error value or a log:** it quotes the input. Keep its
   class and position.

## Text and bytes

6. **Validated text is a newtype over `String`,** or over `Arc<str>` once it is cloned into events
   and view models.
7. **Text not yet decoded is bytes:** `&[u8]` or `Vec<u8>`, with `bstr` in the crates that parse
   mail and IMAP.
8. **A body or an attachment in flight is `bytes::Bytes`,** in the protocol crates, the engine and
   the store. The domain holds a reference to a blob, never its bytes.
9. **`Cow` is a parser's return type** and is never stored in a value.

## Collections and iterators

10. **Pure crates use `BTreeMap` and `BTreeSet`,** and `IndexMap` where insertion order is the
    meaning. No hash map from any crate: nothing may depend on hash order.
11. **Other crates may use a hash map to look things up,** never to produce an order.
12. **`itertools` where it reads better than a loop.** Its `Either` stays inside function bodies
    ([Domain modelling](Domain_Modelling.md), rule 9).

## Time

13. **A point in time is a newtype per meaning over `jiff::Timestamp`** (received, sent,
    modified). Elapsed time is `SignedDuration`. Calendar arithmetic is `Span`, and only with a
    zone in hand.
14. **Pure code never reads the clock and never looks up a zone by name.** A time and a zone are
    values handed to it. The pure crates use `jiff` with its `alloc` feature only; the clock is a
    port that a crate at the edge implements. The nine functions that reach the clock or the zone
    database exist only under `jiff`'s `std` feature, so the first crate that enables it bans
    them in the pure crates' `clippy.toml`. Before then the entries would name nothing, which
    Clippy warns of, and a warning fails the gate.
15. **A date that does not parse is retried by a tolerant pass, and the tolerance recorded.** If
    that fails too the date is unreadable, which is neither absent nor any date.

## Unicode text

16. **A name the user or a server gives us is normalised to NFC at the edge:** a mailbox name, a
    display name. Message bodies, headers, keywords and server identifiers are never normalised.
17. **Comparing for search or for "the same name?" uses NFKC and case folding,** through a
    derived key, `MatchKey`, which is never shown, sent or used as the text.
18. **Sorting for display happens in the store,** through a collation, so that a list too long to
    load is still in order. The shell never sorts. The collation, `zganda_root`, is the root
    locale's of Unicode Technical Standard #10, as `icu_collator` implements it with CLDR's data.
    The database stores its stamp, and a program whose stamp differs reindexes at open; a golden
    test of names in many scripts fails when a new version of the data reorders them, until the
    stamp is raised. No key and no unique index uses it: equality of names is `MatchKey`'s, so
    an order that moves cannot make a rebuild fail.
19. **Text is counted and cut by grapheme.**
20. **A domain name goes through `idna`:** compare the ASCII form, show the Unicode form.
21. **A name or domain that looks like another is a typed warning** from `unicode-security`
    (confusable skeletons, mixed scripts); the shell words it.
22. **Layout, direction, width and line breaking are Qt's.** The core never lays text out.

Normalising and case folding use `icu_normalizer` and `icu_casemap`, collation `icu_collator`,
graphemes `unicode-segmentation`.

## Not used

Faster JSON parsers: JSON is not where the time goes. `chrono` and `time`: the first is
unmaintained, the second has no zone database. Small-string, small-vector and compressed-set
crates: none before a measurement at a million messages shows the need.
