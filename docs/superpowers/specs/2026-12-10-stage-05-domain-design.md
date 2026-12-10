# Stage 5: Domain

**Status:** proposed on 2026-12-10, awaiting the developer's approval. Names of modules, types
and functions are provisional; the PLAN may rename them, but not change what they hold.

This document designs stage 5 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.5 there). The stage writes `zganda-domain`: the vocabulary every other crate speaks. Today
the crate holds one placeholder type. After this stage it holds the identifier types, the first
mail entities, validated text, addresses and domain names, change sets, view definitions, diffs,
commands and operations, each built so that a value that exists is valid.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§7 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- [`docs/Type-Rules.md`](../../Type-Rules.md), the rules every type of this crate obeys. "TR 37"
  below is its rule 37.
- The strategy files: [`Domain_Modelling.md`](../../Domain_Modelling.md),
  [`Parsing.md`](../../Parsing.md), [`Data.md`](../../Data.md),
  [`Error_Handling.md`](../../Error_Handling.md) and [`TESTING.md`](../../TESTING.md).
- [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), whose rows IN-01, IN-02, IN-09, IN-10, IN-15
  and MD-08 name this stage.

No new research report was written. The libraries were surveyed in stage 1
([`research/stage-01/`](../research/stage-01/): `domain-modelling.md`, `parsing.md`,
`data-and-security.md`); what this document adds to that survey was measured on 2026-12-10 and
is in §6.

## 1. Intent

Every other crate carries, stores, compares and shows the domain's values, and none of them
checks one again (P3, P4). A mistake in the shape of an identifier, a change set or a diff is
paid for in the store, the engine, the core and the shell at once. The domain is therefore
written first, alone, with no thread, no disk and no network, where each type's invariant can be
stated and tested as a property.

## 2. Goals, non-goals and anti-goals

### Goals

- An invalid value cannot be built from outside the crate, and the compiler shows it.
- Each validated type has one invariant and one constructor that enforces it; what the user
  typed and what a server sent reach that constructor by two named paths.
- The mechanisms later stages build on (change sets, view definitions, diffs, commands,
  operations) exist as plain values with their laws tested, and with enough real members to be
  tried before anything depends on them.
- Text is Unicode handled by the Unicode standards' own rules, through established libraries.
- The crate has no effectful dependency, and reads no clock, file, environment or thread.

### Non-goals

- Message bodies, MIME, and reading header fields out of raw bytes (stage 21).
- Contacts, calendars and tasks (stages 47 to 57).
- Anything that acts on a domain value: the store (7), live views (8), the outbox (13), the
  backend contract and sync cursors (14), the three ends of an operation (15), blobs (16).
- Draft and send commands (stage 28), which need bodies.
- Credentials and an account's connection settings (stage 18).
- Collation and sorting for display, which are the store's (stage 7; `Data.md` rule 18).
- A serialised form of any domain value. The crate has no `serde` and no wire or stored form.

### Anti-goals

The stage has failed, even with every test passing, if:

- a second way to build a validated type exists beside its constructor;
- a type that holds a name, an address or a subject prints it through `Debug` or `Display`;
- a server's malformed address or date makes a message unrepresentable, so that it is lost
  instead of shown with that field marked unreadable;
- a parser can be made to panic, hang or allocate without bound by its input;
- a later stage has to reshape `Id`, `ChangeSet`, `ListDiff` or `ViewDefinition` to do its work.

## 3. Decisions

Made by the developer on 2026-12-10, while this document was designed.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | Stage 5 delivers the shapes of the mechanisms and their first real members: view definitions for the mailbox list and a mailbox's message list, and the commands set-keywords, move and delete with their expansion into operations. Draft and send wait for stage 28 | The shapes are tried on real cases before stages 6, 8, 9 and 13 depend on them |
| D2 | Kinds are held together by marker parts and a closed whole: `Id<K>`, `ServerRef<K>`, `Changes<K>` and `ListDiff<K>` take the entity type as a zero-sized marker, a sealed trait ties a kind to its filter and sort, and `ChangeSet` and `ViewDefinition` are closed over the kinds | TR 31, 32, 66 and 26 ask for markers and associated types in the parts; TR 42, 54 and 56 ask that a new kind stop the build wherever a decision is needed |
| D3 | `nutype` leaves the design. A validated type with one field is a hand-written `#[repr(transparent)]` struct with a private field, in a module of its own | Its main use, identifiers, is gone with D2. On the text types it saved nothing (stage 1 measured 117 lines either way), and it needed a grant for a second `convert_case` and brought six packages. What is lost: inside a type's own module the constructor can be bypassed, which review watches |
| D4 | `jiff` joins the domain with its `alloc` feature only and no banned-function entries. The first crate that enables `jiff`'s `std` feature adds the nine entries to the pure crates' `clippy.toml` | Until `std` is on, those functions do not exist and the entries name nothing, so Clippy warns and the gate fails; adding them when they name real paths needs no grant |
| D5 | A text form that parses back is owed by value types with a natural one. Composite types (entities, commands, change sets, diffs, view definitions) have `Debug` only. TR 80 is reworded to say so | A printer and parser for each composite is a serialised form inside a pure crate, against `Data.md` rule 1 and `TESTING.md` rule 8 |
| D6 | `Delete` means the message: it leaves every mailbox and goes to the trash alone. A message that is only in the trash, or whose account has no trash, is destroyed | What delete means in most clients; the trash is the safety net. Taking a message out of one mailbox is `Move`, or a later command |

## 4. Approaches considered

How the kinds are held together decides the shape of every mechanism.

| Approach | What it is | Trade-off |
| --- | --- | --- |
| **Marker parts, closed whole** (chosen, D2) | Generic parts over a zero-sized marker; closed `struct` and `enum` over the set of kinds | One sealed trait with no methods; `Id<K>`'s traits are written by hand once, since a derive would demand them of `K` |
| Fully concrete | A separate identifier newtype per kind; `Changes<I>` and `Diff<I>` generic over the identifier type alone; concrete `MessageList` and `MailboxList` | Simplest to read. It departs from the letter of TR 31, and a view's row type is tied to its definition only by an enum's variants (TR 66) |
| A sealed trait everywhere | Everything generic over the kind, with no closed type | Not workable: the core's `Effect` is a closed `enum` that must name a view definition (§12 of the architecture), and a new kind would no longer stop the build |
| A run-time kind tag beside a bare number | `(Kind, u64)` | Ruled out by §7 of the architecture: one type per identifier kind |

## 5. What the stage delivers

One crate, `zganda-domain`, with one module per concept (TR 9). Each module owns its type, its
constructors, its accessors and its error `enum`. Everything is private unless a later stage
needs it.

### 5.1 Rules that hold for every type

- **Fields are private and read through accessors** (TR 22). A struct of plain data with no
  invariant, used only to hand parts to a constructor, may have public fields (TR 23, 41).
- **A single-field newtype is `#[repr(transparent)]`** (TR 29).
- **No bare primitive crosses the crate's edge** (TR 27): a size, a count, a row and a sort
  position each have a type.
- **`Debug` is on every type** (TR 81). A type that holds private content writes it by hand and
  prints the type's name only; such a type has no `Display`, and its text is reached by a named
  accessor (TR 82; `Error_Handling.md` rule 7). Private content is a name, an address, a
  subject, a preview, the raw text of anything unreadable, and the unknown member of an open
  registry. Identifiers, closed enums and known registry members may derive `Debug`.
- **`Private<T>`** is defined here, as `Error_Handling.md` rule 7 describes it: `Debug` prints
  `<private>` and there is no `Display`.
- **`Eq`, `Ord` and `Hash` are chosen per type** and agree with the canonical form, which is
  fixed at construction (TR 59, 60).
- **No `Default`** unless the type has a neutral value, such as an empty change set (TR 39).
- **No panic.** No `unwrap`, no indexing, no unchecked arithmetic, no `as` (TR 34, 52). The
  lints already hold this.
- **No float, no interior mutability, no closure, no lock** in any type (TR 19, 21, 33).
- **Every bound is a named constant with its reason** (IN-02; TR 84).

### 5.2 Identity

```rust
#[repr(transparent)]
pub struct Id<K>(NonZeroU64, PhantomData<fn() -> K>);

pub struct ServerRef<K>(Box<[u8]>, PhantomData<fn() -> K>);
```

- **`Id<K>`** is a local identifier. `K` is the type identified: an entity, an open view
  (`Id<ViewDefinition>`), and later an operation. `PhantomData<fn() -> K>` keeps the type
  `Copy`, `Send` and `Sync` whatever `K` is (TR 32). `Id::from_raw(u64)` returns `Result`; zero
  is refused. `get()` gives the number back. Its text form is the decimal number. `Clone`,
  `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` and `Debug` are written by hand, with
  no bound on `K`.
- **`ServerRef<K>`** is a server's identifier: opaque bytes, at least one and at most 1,024
  octets. JMAP allows 255 (RFC 8620 §1.2); the bound leaves a backend room to join several of a
  server's values into one reference. It is compared byte by byte and never interpreted here.
  It has no text form. Its `Debug` prints its length.
- **Kinds.** A sealed trait `Entity` is implemented by each entity type and carries one
  constant, its `Kind`. `Kind` is a closed `enum` (`Account`, `Mailbox`, `Message`, `Thread`,
  `Identity`), for error values and diagnostics, which must name a kind without a type
  parameter. A second sealed trait, `Listed: Entity`, has two associated types, `Filter` and
  `Sort`, and is implemented by the kinds that have a list view: `Mailbox` and `Message`.
- **Binding a local identifier to a `ServerRef`** is the engine's and the store's (stage 14).
  No entity holds its own `ServerRef`.

### 5.3 Text

All text is Unicode. Bytes become text in the crate that owns the wire; the one grammar here
that takes bytes is the address (§5.4), which checks UTF-8 itself (IN-09; `Parsing.md` rule 5).

| Type | Holds | Canonical form | Bound |
| --- | --- | --- | --- |
| `MailboxName` | One level of a mailbox's name | NFC; not empty | 1,024 octets |
| `DisplayName` | A person's or an identity's name | NFC; not empty (no name is `None`) | 1,024 octets |
| `AccountName` | The user's name for an account | NFC; not empty | 1,024 octets |
| `Subject` | A message's subject | As sent; may be empty | 4,096 octets |
| `Preview` | A server's preview of a body | As sent; may be empty | 1,024 octets |

- **Names are normalised to NFC at construction** (UAX #15; `Data.md` rule 16). Subjects,
  previews and keywords are never normalised.
- **Nothing here applies NFKC to a stored value** (IN-09).
- **`MatchKey`** is the text under NFKC and case folding (`icu_normalizer`, `icu_casemap`). It
  answers "the same name?" and is what search compares (`Data.md` rule 17). It is a type of its
  own, made from a text value, and no text type can be made from it.
- **Cutting.** A function cuts text to a bound in octets at a grapheme cluster boundary
  (UAX #29, `unicode-segmentation`), so that no cut lands inside a character or a cluster.
- **Control characters and bidirectional controls are kept.** How untrusted text is shown is
  MD-10's, at the stages that show it.

### 5.4 Addresses and domain names

- **`DomainName`** is a host name. `idna`'s UTS #46 processing reads it: non-transitional, with
  STD3 rules, hyphen checks and DNS length verified (UTS #46 §4; RFC 5891 §5). The value holds
  the ASCII form, lower case, which is what is compared (`Data.md` rule 20); a function gives
  the Unicode form for display. An `xn--` label that does not round-trip is refused (IN-10).
- **`Host`** is a `DomainName` or an address literal, IPv4 or IPv6 (RFC 5321 §4.1.3). A literal
  is valid in the standard, so refusing one would be a departure.
- **`LocalPart`** is the part before the `@`, kept exactly as written, since only the receiving
  host may interpret it (RFC 5321 §2.4). Quoting is removed where the content does not need it,
  so that `"a"@x` and `a@x` are one value; the printer quotes again where it must.
- **`EmailAddress`** is a `LocalPart` and a `Host`. Two addresses are equal when their local
  parts are equal octet for octet and their hosts are equal. Its text form is `local@host` with
  the ASCII host.
- **The grammar** is `Mailbox` of RFC 5321 §4.1.2 as RFC 6531 §3.3 extends it to UTF-8, with
  the limits of RFC 5321 §4.5.3.1: a local part of 64 octets, a domain of 255, and a path of
  256 with its two angle brackets, so an address of 254. It is written with `winnow`, one
  combinator per rule (`Parsing.md`). It has no comments
  and no obsolete forms: those belong to a header field, which stage 21 reads.
- **Spoofing rules (MD-08).** For a `DomainName`, a `LocalPart` and a `DisplayName`:
  `Skeleton`, the confusable skeleton of UTS #39 §4, compared to answer "does this look like
  that?"; and a set of `SpoofWarning`, a closed `enum` whose members the PLAN fixes from UTS #39
  §3.3 (the e-mail security profile) and §5.1 and §5.2 (mixed scripts and restriction level).
  `unicode-security` gives the skeleton, mixed-script detection, the restriction level and the
  identifier profile of §3.1. It has nothing for §3.3, whose few rules for a local part and a
  domain are written here on those primitives (§6). The domain returns the warnings as data;
  wording and showing them is the shell's, at stages 20 and 23.
- **An address read on the received path is sent to as it was read.** A reply to an address
  with doubled dots or a long local part must reach it, and an address is data, not syntax of
  ours. What is sent strictly (P10) is everything this program composes around it. A server
  that refuses such an address gives a refusal, which is an outcome (§10 of the architecture).

### 5.5 Two ways in: typed and received

Each validated type has one private constructor that enforces its invariant: what later code
relies on. Two public functions lead to it, and nothing else does (TR 35, 37).

| | `typed` | `received` |
| --- | --- | --- |
| For | What the user typed | What a server sent |
| Checks | The standard's grammar and limits in full, then the invariant | The invariant, after the repairs below |
| Returns | The value, or every independent error together (TR 38). A grammar stops at its first error, since later ones depend on it | `Parsed<T>`: the value and the tolerances applied, each a member of the closed `enum` `Tolerance` with a byte offset (`Parsing.md` rule 6) |

A typed and a received value are one type. The invariant is therefore the looser of the two,
and `typed` is that invariant plus the standard's strict rules.

**Repairs, each a `Tolerance`.** The list is closed; the PLAN may shorten it, and a stage that
meets a real server may extend it with the recording that shows the need (`TESTING.md` rule 17).

| Type | Repair |
| --- | --- |
| Address | Surrounding white space removed; a trailing dot on the domain removed; a local part over 64 octets kept, up to 255; leading, trailing or doubled dots in the local part kept |
| Names, subject, preview | Text over the bound cut at a grapheme boundary |
| Keyword | Upper case lowered, since RFC 8621 §4.1.1 says a server sends lower case |

**What cannot be repaired.** Where a message would otherwise be lost, the entity holds the raw
text as unreadable (§5.7): an address, a date. Where the value stands alone (a keyword, a
mailbox name), `received` returns an error and the backend decides, at the stage that meets it.

### 5.6 Registries, closed sets and time

- **`Keyword`** is an open registry (§7 of the architecture): `Known(KnownKeyword)` or
  `Other(KeywordName)`. A `KeywordName` is 1 to 255 characters of ASCII `%x21-7e` without
  `( ) { ] % * " \`, in lower case (RFC 8621 §4.1.1). The known members are the eight that
  section names: `$draft`, `$seen`, `$flagged`, `$answered`, `$forwarded`, `$phishing`, `$junk`
  and `$notjunk`. A known name is never held as `Other`: the constructor decides. A set of
  keywords is a `BTreeSet<Keyword>`.
- **`MailboxRole`** is an open registry in the same form. Its known members are the roles of
  RFC 6154 §2 and RFC 8621 §2 in lower case: `inbox`, `all`, `archive`, `drafts`, `flagged`,
  `junk`, `sent`, `trash`, and `important` (RFC 8457). A mailbox has one role or none.
- **`MailboxRight`** is a closed `enum` of the nine rights of RFC 8621 §2 (`myRights`), held as
  `enumset::EnumSet<MailboxRight>`, not as nine booleans (TR 43).
- **`Service`** is a closed `enum` of the kinds of service an account binds: `MailStore` and
  `Submission`. A later stage adds a member when its service exists, and the build stops where
  a decision is needed (P15).
- **`Direction`** (`Ascending`, `Descending`), `Subscription` and the other two-way choices are
  enums with named members (TR 43).
- **`strum`** derives the text of each closed set and of the known members of each registry.
- **`ReceivedAt` and `SentAt`** each wrap a `jiff::Timestamp` (`Data.md` rule 13). Their text
  form is RFC 3339 in UTC. `jiff` is built with `alloc` only (D4).
- **`MessageSize`, `SortOrder`, `Row`, `RowCount` and `Count`** are the number types. `Row` and
  `RowCount` are at most 2³¹−1, the most a Qt item model addresses, since a view's diffs map
  one to one onto Qt's model signals (§9 of the architecture). `RowCount` is never zero.

### 5.7 The first mail entities

Shaped on RFC 8621 (§7 of the architecture). Each has private fields, accessors, and one
constructor that takes a struct of parts and returns every independent failure together.

| Entity | Holds |
| --- | --- |
| `Account` | Its `Id`; an `AccountName`; a non-empty set of `Service` |
| `Mailbox` | Its `Id`; its account; an optional parent, which is never itself; a `MailboxName`; an optional `MailboxRole`; a `SortOrder`; its rights; its `Subscription` |
| `Message` | Its `Id`; its account; its thread; a non-empty set of mailboxes; its keywords; a `MessageSize`; `ReceivedAt`; whether it has attachments; a `Preview`; and its envelope |
| `Thread` | Its `Id` and its account. Which messages it holds is a relation the store keeps |
| `Identity` | Its `Id`; its account; an optional `DisplayName`; an `EmailAddress`; reply-to and blind-copy correspondents; whether the server lets it be removed. Signatures wait for stage 28 |

- **The envelope** is what the message list, threading and stage 7's loader of synthetic mail
  need from the header: `from`, `sender`, `reply_to`, `to`, `cc`, `bcc`, the subject, the sent
  date, and the `Message-ID`, `In-Reply-To` and `References` values. The backend supplies each
  already read; nothing here reads a header field.
- **`Header<T>`** is the form of every envelope field: `Absent`, `Unreadable` or `Present(T)`.
  A missing date, a date that could not be read and a real date never share a form, and an
  empty subject is `Present` (§7 of the architecture; TR 44). `Unreadable` carries nothing: a
  server that reads the header for us gives no raw text, and stage 21, which reads raw headers,
  may add it then.
- **A `Message-ID`, and each value of `In-Reply-To` and `References`, is a `MessageIdValue`:**
  the text between the angle brackets as the backend supplies it (RFC 8621 §4.1.2.5), not
  empty, at most 998 octets, private, and compared octet for octet. It has no grammar here, so
  it has no parser to fuzz.
- **`Correspondent`** is an optional `DisplayName` and an address that is `Valid(EmailAddress)`
  or `Unreadable(raw)`. The raw text is bounded and private. An unreadable address can be shown
  and can never be sent to, because every command that sends takes an `EmailAddress`.
- **Unread and total counts are not fields.** They are aggregate views (§12 of the
  architecture).
- **What one value cannot know is not checked here:** that a parent exists, that the mailbox
  tree has no cycle, that two mailboxes of an account do not share a role. Those are the
  store's.

### 5.8 Change sets

```rust
pub struct Changes<K> { /* created, updated, destroyed: BTreeSet<Id<K>>, disjoint */ }
pub struct ChangeSet { /* one Changes<K> field per kind */ }
```

- **A change set is what one commit publishes** (§8 of the architecture): for each kind, the
  identifiers created, updated and destroyed. The three sets of a `Changes<K>` are disjoint.
- **Combining is explicit** (TR 62): `earlier.then(later)`. Created then updated is created;
  created then destroyed is nothing; updated then destroyed is destroyed. Destroyed then
  created is an error, since an identifier is never reused. The empty value is the identity.
  The law is: where both groupings of three change sets succeed, they are equal. The error is
  a check for a bug in the caller, not a guarantee: an identifier created and destroyed inside
  one side leaves no trace, so one grouping may succeed where the other fails.
- **`ChangeSet`** combines field by field. Code that reads one destructures it in full, so that
  a new kind stops the build there (TR 56).

### 5.9 View definitions

```rust
pub struct ListView<K: Listed> { /* filter: K::Filter, sort: K::Sort */ }
pub enum ViewDefinition { List(ListDefinition), Record(RecordDefinition), Aggregate(AggregateDefinition) }
```

The three kinds are those of §9 of the architecture. Each is a closed `enum` over its members:

| Kind | First members |
| --- | --- |
| List | `Mailboxes(ListView<Mailbox>)`: the mailboxes of one account, in the server's sort order and then by name. `Messages(ListView<Message>)`: the messages of one mailbox, with an optional keyword condition (has or lacks one keyword), by received date in a `Direction` |
| Record | One mailbox; one message |
| Aggregate | The count of messages that match a `MessageFilter`. Unread is "lacks `$seen`" |

`Id<ViewDefinition>` names an open view; the core assigns it (§12 of the architecture). Ordering
by name is a collation and is done by the store; the definition only names it.

### 5.10 Diffs

```rust
pub enum ListDiff<K> { Inserted {..}, Removed {..}, Moved {..}, Changed {..}, Reset(..) }
```

- **A list's state is a sequence of `Id<K>`.** A diff inserts identifiers at a row, removes a
  count of rows at a row, moves a count of rows to a row, marks a count of rows as changed, or
  replaces the sequence. Each variant holds a struct of its own with private fields, a
  constructor and accessors, since the fields of an `enum`'s variant are always public; a
  reader matches on the variant and asks the struct. A count is never zero and a move that
  moves nothing cannot be built.
- **`Moved`'s target is the row the first moved identifier has afterwards.** Qt states the
  target in the coordinates before the move; converting is the shell's (stage 6).
- **`apply` is the law of views written as a function** (§9 of the architecture). It applies a
  diff to a sequence, or leaves the sequence untouched and returns an error when the diff does
  not fit it (TR 20). Stage 6's generator of diff sequences and stage 8's tests use it as their
  reference.
- **A record's state is present or absent.** Its diff is `Changed`, legal only when present, or
  `Reset(presence)`.
- **An aggregate's state is a `Count`.** Its diff is `Reset(count)`.
- **A reset is always legal.**

### 5.11 Commands and operations

```rust
pub struct Command { /* account: Id<Account>, action: Action */ }
pub enum Action { SetKeywords {..}, Move {..}, Delete {..} }
pub enum Operation { MailStore(MailStoreOperation) }
```

- **A command names what the user wants** on one account (§10 of the architecture). Each first
  member acts on a non-empty set of messages (`nonempty_collections::NESet`).
  - `SetKeywords` adds some keywords and removes others. The two sets are disjoint and not both
    empty.
  - `Move` takes the messages out of one mailbox and puts them in another, which is never the
    same one.
  - `Delete` deletes the messages themselves, whatever mailboxes they are in (D6).
- **An operation is addressed to one `Service`.** The mail store's first operations are: set
  keywords; replace one mailbox by another on each message; file each message in one mailbox
  alone; destroy.
- **`expand` is pure and total.** It takes a command and what the command needs to know of the
  account, handed in as a value by the caller that holds the store: the trash mailbox, if the
  account has one, and which of the command's messages are in the trash and nowhere else. It
  returns a non-empty list of operations. `Delete` files in the trash alone every message that
  is in any other mailbox, and destroys those that are only in the trash. With no trash, it
  destroys them all.
- **No command here has more than three fields,** so `bon` is not yet used
  (`Domain_Modelling.md` rule 8). Its first user adds it.

### 5.12 Errors

Each module has its own closed error `enum`, whose variants carry typed data and nothing from
the input (TR 70, 71; `Parsing.md` rule 4). The crate's `DomainError` wraps them with
`thiserror` and `#[from]`, so `Error_Handling.md` rule 2 (one error `enum` per crate) and TR 70
(one per module) both hold. Every failure of this crate is the caller's fault and is permanent:
the same input fails again (TR 73).

### 5.13 What leaves with the placeholder

`PlaceholderCount`, its error and its `fuzz_one` are removed. What hung off them moves to real
types: `zganda-testkit`'s shared generators, the `placeholder_count` fuzz target with its seeds
and its replay, and `zganda-bench`'s two benchmarks, which measure the received path of the
address parser instead and keep an instruction-count limit.

### 5.14 Documents

| Document | Change |
| --- | --- |
| `docs/Domain_Modelling.md` | Rule 2 becomes the hand-written form of D3; rule 6 becomes `Id<K>`; rule 5 loses its `nutype` sentence; the Shape example is rewritten; `nutype` joins Not used with D3's reason |
| `docs/Type-Rules.md` | Rule 80 becomes: every value type with a natural text form has a stable, human-readable one that round-trips, alongside `Debug` (D5). A blank line that opens the file is removed |
| `docs/Error_Handling.md` | Rule 2 gains a sentence: a crate with several modules gives each its own `enum` and wraps them in the crate's |
| `docs/Data.md` | Rule 14 says when the `jiff` bans arrive (D4). Rule 15's last sentence becomes: if that fails too the date is unreadable, which is neither absent nor any date |
| `docs/DEPENDENCIES.md` | `nutype`'s row records that it is not adopted; `jiff`'s row moves the nine entries to the first user of `std`; each library of §6 becomes "in the lock" |
| `docs/STANDARDS.md` | The rows of §8 |
| `references/standards.toml` | RFC 8457 and its checksum |
| `docs/THREAT-MODEL.md` | IN-09 and IN-10 marked met; MD-08's rules marked met for stage 5; IN-01, IN-02 and IN-15 gain what shows them here. IN-09's "comparisons use NFC" becomes "equality uses NFC; a key under NFKC and case folding may be derived for matching and search, and is never shown, sent or used as the text" |
| `docs/TESTING.md` | The fuzz targets' names; the verification log. Rule 8 gains: a value's own text form is a format, and a snapshot locks it (TR 89) |
| `docs/ANALYZER-CONFIG.md` | `thiserror` among the allowed duplicates, with its reason; the verification log of the planted violations |
| `AGENTS.md` | A line for `docs/Type-Rules.md` under "How the code does things" |

## 6. Survey, and what is adopted or written

### Decided in stage 1, first used here

Each was approved by the developer in stage 1 and is recorded in `docs/DEPENDENCIES.md`. No new
library is proposed. Measured on 2026-12-10 by adding all of them to a scratch copy of the
domain's manifest: 47 packages new to `Cargo.lock`, and one duplicate, `thiserror`, already
granted.

| Library | Used for | Owed at first use |
| --- | --- | --- |
| `thiserror` | The error enums (§5.12) | `thiserror` and `thiserror-impl` in `allowed-duplicate-crates`, with the reason: CXX-Qt's build tooling holds 1.0.69. Granted in stage 1 |
| `nonempty-collections` | Non-empty sets and lists (§5.7, §5.11) | Nothing |
| `strum` (`derive`) | The text of closed sets and known registry members (§5.6) | Nothing |
| `enumset` | `EnumSet<MailboxRight>`, `EnumSet<SpoofWarning>` | Nothing: its `darling` is the only one in the lock while `bon` is not used |
| `jiff` (no defaults; `alloc`) | `ReceivedAt`, `SentAt` | Nothing here (D4) |
| `icu_normalizer`, `icu_casemap` | NFC, NFKC and case folding (§5.3) | Nothing |
| `unicode-segmentation` | Cutting at a grapheme boundary (§5.3) | Nothing; it is in the lock already |
| `idna` | `DomainName` (§5.4) | Nothing |
| `unicode-security` | `Skeleton` and `SpoofWarning` (§5.4) | Nothing. It brings `unicode-normalization` and `unicode-script` |
| `winnow` | The address grammar (§5.4) | A fuzz target for the grammar (`Parsing.md` rule 8) |

### Written here, and why no existing library serves

| What | Candidates, and what is wrong with each |
| --- | --- |
| The address type and its grammar | Stage 1 surveyed them (`research/stage-01/parsing.md`). `email_address` validates but records no tolerance and has one path. `addr-spec` has 19 uses of `unsafe` in 1,485 lines. `email-address-parser` rests on `nom` 7, a second combinator library. None gives two paths into one type with the repairs returned as data |
| `Id<K>` | Typed-identifier crates were rejected in stage 1; the type is thirty lines and its traits must not bound `K` |
| The validated text types | D3 |
| `apply` for diffs, `then` for change sets | They are this design's own laws |
| The e-mail security profile of UTS #39 §3.3 | `unicode-security` 0.1.3 has the primitives and not the profile. The PLAN looks once more for a maintained crate that has it before writing it |

### Not adopted

| What | Why not |
| --- | --- |
| `nutype` | D3 |
| `bon` | No command has more than three fields yet |
| `indexmap`, `itertools`, `either` | Nothing here needs them |
| `secrecy` | No credential is held before stage 18 |
| `icu_segmenter` | Graphemes are served by `unicode-segmentation`, already in the lock; words and lines are stage 33's |

The umbrella's §6.5 asks the stage to assess small pure helper libraries (dates, Unicode text,
collections) against the standard library. Stage 1 did, and this stage confirms its choices:
`jiff` for a point in time, the ICU crates with `idna` and `unicode-security` for Unicode text,
and the standard library's ordered collections with `nonempty-collections` for the rest.

### Platforms not yet in the gate

Every library above is pure Rust with no platform code of its own in the features used. None
was run on x64 Linux or Windows; `docs/DEPENDENCIES.md` records "not read" for each, to be
checked when stages 36 and 62 bring those platforms into the gate.

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed here for the developer (rule 4), and made in place by the PLAN once this SPEC is
approved.

| Where | Change |
| --- | --- |
| §7, "Construction is the only proof of validity" | "a value comes from a parsing function that returns `Result`, or from the store" becomes "a value comes from a constructor that returns `Result`. The store builds its values through the same constructors". TR 37 allows one path; rows are fetched by identifier, a screenful at a time (§9), so checking them again costs little |
| §7, "Provenance decides strictness" | Gains one sentence: a typed and a received value are one type, with one invariant; the typed path adds the standard's strict rules to it |

Nothing in the umbrella changes.

## 8. Standards

Each is cited from `references/ref-standards/`, where its text is held, but for RFC 8457,
which the stage adds to `references/standards.toml` with its checksum.

| Standard | How it is met here |
| --- | --- |
| RFC 8621, JMAP Mail, §2, §4.1 and §6 | The shape of `Mailbox`, `Message`, `Thread` and `Identity`; the keyword grammar and the known keywords; the mailbox rights; roles in lower case |
| RFC 8620 §1.2, the `Id` type | The reason for `ServerRef`'s bound. The domain does not check a reference's characters: only the backend that issued it reads it |
| RFC 5321 §2.4, §4.1.2, §4.1.3 and §4.5.3.1 | The address grammar, the local part's case, address literals, and the limits |
| RFC 6531 §3.3 | UTF-8 in the local part and U-labels in the domain |
| RFC 6532 §3.1 and RFC 5198 §6 | UTF-8 is checked where the grammar says so; names are held in NFC |
| RFC 5890 and RFC 5891 §5; UTS #46 §4 | `DomainName`, through `idna`, non-transitional |
| RFC 6154 §2 and RFC 8457 | The known mailbox roles |
| RFC 5788 | The registry `Keyword` is open over |
| UAX #15 | NFC for names, NFKC for `MatchKey`, through `icu_normalizer` |
| UAX #29 §3 | Grapheme cluster boundaries, through `unicode-segmentation` |
| UTS #39 §3.3, §4 and §5; Unicode TR36 | `Skeleton` and `SpoofWarning`, through `unicode-security`; the rules of §3.3 written on it |
| RFC 3339 | The text form of a point in time, through `jiff` |

No departure from any of them is foreseen. The four repairs of an address on the received path
are tolerances of what a server sends. An address so read is sent to as it was read (§5.4).

## 9. Interface

None. The stage builds no QML and shows nothing. `SpoofWarning`, the Unicode form of a domain
and `Header::Unreadable` are data that stages 20 and 23 show.

## 10. Threats

The stage adds parsers of untrusted input and no connection, secret, file or log. The six
questions of `docs/THREAT-MODEL.md` §10: Connect, Secret, File and Log are answered "nothing
new"; Show is answered by `Debug` that prints no private content (§5.1); Parse is answered
below.

| Row | How it is met here | Shown by |
| --- | --- | --- |
| IN-01 | The address has one parser module and one public entry for each path; the entities take values already read | Review; §14 |
| IN-02 | Every bound of §5.2 to §5.7 is a named constant with its reason. The parser has no recursion: the grammar has no nested form | Tests at each bound and one past it; fuzzing |
| IN-09 | The address parser refuses invalid UTF-8; names are NFC and are equal when their NFC text is; NFKC appears only in `MatchKey`, which no text type can be made from | Tests |
| IN-10 | `DomainName` (§5.4) | The UTS #46 conformance file, `IdnaTestV2.txt` |
| IN-15 | Three fuzz targets (§14) | They run in `just test-slow` on `zganda-linux` |
| MD-08, the rules | `Skeleton` and `SpoofWarning` (§5.4) | Tests with known confusables and mixed scripts |

No new row is proposed for §7 of the threat model, and no row of its §8 names this stage.

## 11. Rule conflicts foreseen, for the developer

None against rule 2: no grant is asked for. `thiserror`'s duplicate was granted in stage 1, D3
removes the `convert_case` duplicate, and D4 removes the need for `allow-invalid`.

Three places where `Type-Rules.md` meets an older document, each settled above:

| Rules | Settled by |
| --- | --- |
| TR 80 (a text form on every type) against `Data.md` rule 1 and `TESTING.md` rule 8 | D5 |
| TR 70 (an error `enum` per module) against `Error_Handling.md` rule 2 (one per crate) | §5.12: both |
| TR 31 (a marker parameter) against `Domain_Modelling.md` rule 6 (a `nutype` per kind) | D2 and D3 |

Two rules of `Type-Rules.md` have nothing to act on yet: TR 85 (an idempotency key) is stage
15's, with the replay of operations, and TR 76 to 79 (wire types) are the protocol crates'.

If the trial build of the PLAN's first task shows a lint firing on code a derive generates
(`strum`, `enumset`, `thiserror`), the agent stops and reports it under rule 2.

## 12. Register

None. No toolkit gap, departure or shim file.

## 13. Platforms

None. The crate is pure and has no code that differs by platform. `docs/PLATFORMS.md` does not
change.

## 14. Evidence that closes the stage

| Closes when (§6.5 of the umbrella) | Shown by |
| --- | --- |
| Properties hold for every parser and constructor | For each value type with a text form: printing then parsing gives the same value. For each `received`: a second pass over its own output gives the same value and reports no tolerance that changes text; `Tolerance` says of each member whether it changes the text or only accepts it. For each `typed`: whatever it accepts, `received` accepts with no tolerance. `then` is associative and has an identity. `apply` on a generated sequence of fitting diffs equals the reference sequence, and a diff that does not fit leaves the sequence untouched. `expand` never returns an empty list. Each in a module named `props`, at 256 cases in the fast group and 10,000 in the slow |
| An invalid value cannot be built from outside the crate | `trybuild` cases: a struct literal of a validated type, a write to a field, and the struct inside a `ListDiff` variant built directly each fail to compile. A test at each bound and one past it |
| The crate has no effectful dependency | `just deny` on the manifest; the pure crates' `clippy.toml` |

**The rows of §17 of the architecture this stage owns,** each shown to fail on the branch's last
commit (rule 5):

| Row | Planted violation |
| --- | --- |
| Domain has no effects | A call to `std::fs::read` in the domain: Clippy fails. A dependency on `tokio` in the domain's manifest: `cargo deny` fails |
| Closed sets are handled exhaustively | A wildcard arm in a `match` over `Kind`: Clippy's `wildcard_enum_match_arm` fails |

**Also shown:**

- Three fuzz targets, each with a `fuzz_one` beside its parser, hand-written seeds, and a replay
  in the fast group: the received path of the address, of the domain name and of the keyword.
- `IdnaTestV2.txt`, at the Unicode version the locked `idna` data implements, kept as tracked
  test data with its licence, and run in the fast group.
- Text snapshots of the text form of one value of each type that has one.
- `just ci` on the host and on `zganda-linux`; `just test-slow` on both; `just snapshots`;
  `just mutation main`, each missed mutant read.

No budget and no benchmark record: the stage has no read path, so rule 7 has nothing to measure
here. The two benchmarks that move (§5.13) keep running under `just bench`.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Every property at 10,000 cases | The same properties at 256 |
| The `trybuild` cases | Nothing: that a value cannot be built is seen only by the compiler |
| The three fuzz targets, 60 s each, on Linux | The replay of every seed, corpus and regression file |

## 16. Test servers

Nothing is asked of a server and nothing new is learned about one. The repairs of §5.5 are the
ones the standards and stage 1's survey make likely; none is entered in
`servers/deviations.toml` until a recording shows a server doing it (`TESTING.md` rule 17).

## 17. What the stage needs from the developer

- Approval of this SPEC, with the two changes to the architecture of §7.
- Nothing else: no new dependency and no grant.

## 18. Left to the PLAN

- The names of modules, files, error variants and accessors.
- The members of `SpoofWarning` and of `Tolerance`, from the sections cited.
- Each bound's constant and the sentence that gives its reason; the bounds on the collections an
  entity holds (keywords, mailboxes, correspondents, references).
- The order of tasks. A trial build with every library of §6 under the lint table comes first.
- The generators `zganda-testkit` shares, each built through the real constructors (TR 88).
- Which Unicode version's `IdnaTestV2.txt` matches the locked data, and its REUSE entry.
- The seeds of each fuzz target.
