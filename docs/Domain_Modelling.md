# Domain modelling

How zganda's types are written so that a value which exists is valid (P3) and a closed set of
cases stays closed (P15). `ARCHITECTURE.md` §7 gives the domain this serves.

## Rules

1. **Construction is the only proof of validity.** A validated type keeps its representation
   private and is made only by constructors that check it, each returning `Result` with its
   module's error `enum`, every independent error together in `Problems<E>`. Nothing downstream
   checks the value again.
2. **A validated type with one field is written by hand:** a `#[repr(transparent)]` struct with a
   private field, in a module of its own. Two public functions lead to its one private
   constructor, and nothing else does: `typed`, for what the user typed, checks the standard's
   rules in full; `received`, for what a server sent, checks only the invariant, after its
   repairs, and returns the value in `Parsed<Self>` with the tolerances it applied. A `received`
   that cannot fail, such as `Subject`'s or `Preview`'s, returns `Parsed<Self>` alone. Inside the
   type's own module the field can be reached and the constructor bypassed, so review watches
   that module.
3. **A type with several fields, or with a grammar behind it, is also written by hand:** a struct
   with private fields, made from validated parts by a constructor that returns `Result`, or by
   `typed` and `received` when a grammar reads it from text. Every reader of server text bounds
   its work before it normalises or parses: a grammar first checks the input's length against its
   own bound, or against `RECEIVED_INPUT_MAX_OCTETS` (1,024 octets, in `parsed`) when it has none
   (`Keyword` and `MailboxRole` check `KEYWORD_MAX_OCTETS` and `ROLE_MAX_OCTETS`), and a text
   reader first cuts the input at a grapheme cluster boundary, a name to
   `RECEIVED_NAME_INPUT_FACTOR` (4) times its bound, which keeps the same name since NFC makes
   text at most 3.5 times shorter (U+1FBE U+0308 U+0301, seven octets, to U+0390, two).
4. **A limit a standard states in octets is checked in octets,** on the text's `len()`, never on a
   count of characters.
5. **A type that holds private content never derives `Debug`.** Leave `Debug` out of the derive
   list and write one that prints the type's name only, or hold the content as `Private<T>`
   ([Error handling](Error_Handling.md), rule 7). Identifiers may derive it.
6. **An identifier is `Id<K>` over `NonZeroU64`,** with the kind it identifies as a
   `PhantomData<fn() -> K>` marker. Identifiers of two kinds are two types, an optional one is
   still eight bytes, and no `K` is held, so `Id<K>` is `Copy`, `Send` and `Sync` whatever `K` is.
   Its traits are written by hand, since a derive would ask each of them of `K`. The kinds are the
   types that implement `Entity`, and `Listed` ties a kind to its filter and sort. Both traits are
   sealed, by convention on stable Rust: `Entity` is sealed through its supertrait
   `__private::Sealed`, in `#[doc(hidden)] pub mod __private`, and `Listed: Entity` is sealed
   through it. Other crates can name `Sealed` and must not implement it. The module is public for
   two reasons: the `unnameable_types` lint flags a private supertrait of a public trait, and
   `just suppressions` refuses every suppression attribute, so `#[expect(unnameable_types)]` is
   not open. The seal becomes one the compiler enforces once `impl(crate) trait` (RFC 3323) is
   stable.
7. **A list that may not be empty is `nonempty_collections::NEVec<T>`** (`NEBTreeSet` for sets,
   `NEMap` for maps), made from a `Vec` or a set once, at the edge. Its iterators keep the fact,
   so `first()` and `max()` return a value and not an `Option`.
8. **A command with more than three fields is built with `bon::Builder`;** one with fewer has a
   constructor. The compiler checks that every required field was set. Validation lives in the
   field types, so `build()` cannot fail; a builder that must fail is `#[bon::builder]` on a
   function that returns `Result`.
9. **A choice between two things that mean something is an `enum` with named variants.** `Either`
   is plumbing inside a function body (one of two iterator types, `partition_map`) and appears in
   none of our signatures.
10. **A set this design fixes is a closed `enum`, matched without a wildcard arm.** `strum` derives
    its conversion to and from protocol text and its iteration; `enumset::EnumSet` is a set over
    it.
11. **A registry the outside world extends is an open type:** known members and the raw value
    kept (`Known(..)`, `Other(raw)`), in an ordered set. An unknown name from a server is a value,
    not an error. A bit set covers the known members only.

## Shape

```rust
/// A local identifier of a `K`, which is never zero.
#[repr(transparent)]
pub struct Id<K>(NonZeroU64, PhantomData<fn() -> K>);

impl<K> Id<K> {
    pub fn from_raw(raw: u64) -> Result<Self, Problems<IdError>> {
        NonZeroU64::new(raw)
            .map(|number| Self(number, PhantomData))
            .ok_or_else(|| Problems::from(IdError::Zero))
    }
}

// Written by hand, as are Clone, Copy, Eq, Ord and Hash: a derive would ask each of K.
impl<K> fmt::Debug for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Id").field(&self.0).finish()
    }
}

/// One level of a mailbox's name: NFC text, not empty, of at most
/// [`MAILBOX_NAME_MAX_OCTETS`] octets.
// No derived Debug: a name is private content.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct MailboxName(Box<str>);

impl MailboxName {
    /// Refuses empty text and text past the bound.
    pub fn typed(text: &str) -> Result<Self, Problems<TextError>> { /* ... */ }

    /// Cuts text past the bound at a grapheme cluster boundary, as a `Tolerance::TextCut`.
    pub fn received(text: &str) -> Result<Parsed<Self>, Problems<TextError>> { /* ... */ }
}

impl fmt::Debug for MailboxName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MailboxName")
    }
}

/// Keywords added to and removed from messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetKeywords {
    messages: NEBTreeSet<Id<Message>>,
    add: BTreeSet<Keyword>,
    remove: BTreeSet<Keyword>,
}

impl SetKeywords {
    // Every independent error is found, and all are returned together.
    pub fn new(
        messages: NEBTreeSet<Id<Message>>,
        add: BTreeSet<Keyword>,
        remove: BTreeSet<Keyword>,
    ) -> Result<Self, Problems<CommandError>> {
        let mut errors = Vec::new();
        if messages.len().get() > MAX_MESSAGES_PER_COMMAND {
            errors.push(CommandError::TooManyMessages);
        }
        if !add.is_disjoint(&remove) {
            errors.push(CommandError::KeywordInBoth);
        }
        if add.is_empty() && remove.is_empty() {
            errors.push(CommandError::NothingToChange);
        }
        if add.len() > MAX_KEYWORDS || remove.len() > MAX_KEYWORDS {
            errors.push(CommandError::TooManyKeywords);
        }
        Problems::from_vec(errors).map_or(Ok(Self { messages, add, remove }), Err)
    }
}
```

## Not used

`nutype`: identifiers are served by `Id<K>`, and on the text types it saved no code, needed a
grant for a second version of `convert_case` and brought six packages. `typed-builder`: its
generated code fails the lints. Run-time builders (`derive_builder`): a missing field would be
found when the program runs.
