# Domain modelling

How zganda's types are written so that a value which exists is valid (P3) and a closed set of
cases stays closed (P15). `ARCHITECTURE.md` §7 gives the domain this serves.

## Rules

1. **Construction is the only proof of validity.** A validated type keeps its representation
   private and has one constructor, which returns `Result` with the crate's error `enum`. Nothing
   downstream checks the value again.
2. **A validated type with one field is a `nutype`.** Always in the form
   `validate(with = check, error = OurError)`, so that the error is the crate's own `enum` and
   never one `nutype` generates. Its `regex` and `new_unchecked` features stay off.
3. **A type with several fields, or with a grammar behind it, is written by hand:** a struct with
   private fields and a `parse` function. Its parts are still `nutype`s where they can be.
4. **A limit a standard states in octets is checked in octets.** `nutype`'s `len_char_*`
   validators count characters; use a `with` check.
5. **A type that holds private content never derives `Debug`.** Leave `Debug` out of the derive
   list and write one that prints no content, or hold the content as `Private<T>`
   ([Error handling](Error_Handling.md), rule 7). Identifiers may derive it. No lint catches a
   `nutype` that lacks its hand-written `Debug`: `missing_debug_implementations` does not fire on
   the type `nutype` generates, so review checks it.
6. **An identifier is a `nutype` over `NonZeroU64`,** one type per kind and `Copy`, so that an
   optional identifier is still eight bytes.
7. **A list that may not be empty is `nonempty_collections::NEVec<T>`** (`NESet` and `NEMap` for
   sets and maps), made from a `Vec` once, at the edge. Its iterators keep the fact, so `first()`
   and `max()` return a value and not an `Option`.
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
/// A message's identity in the store.
#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash))]
pub struct MessageId(NonZeroU64);

/// The domain part of an address, in lower case.
// No derived Debug: the value is part of an address.
#[nutype(
    sanitize(lowercase),
    validate(with = check_domain, error = AddressError),
    derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, AsRef)
)]
pub struct Domain(String);

/// A message to send, as the user composed it.
#[derive(Clone, PartialEq, Eq, bon::Builder)]
pub struct Compose {
    from: EmailAddress,
    to: NEVec<EmailAddress>,
    #[builder(default)]
    cc: Vec<EmailAddress>,
    in_reply_to: Option<MessageId>,
}

// Written by hand, as the addresses are private: it names the type and nothing else.
impl fmt::Debug for Compose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Compose").finish_non_exhaustive()
    }
}

let command = Compose::builder().from(me).to(recipients).build();
```

## Not used

`typed-builder`: its generated code fails the lints. Run-time builders (`derive_builder`): a
missing field would be found when the program runs.
