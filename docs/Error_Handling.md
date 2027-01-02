# Error handling

How zganda types a failure, passes it between crates, and shows it. `ARCHITECTURE.md` §16 gives
the failure model this follows.

## Rules

1. **A bug panics and the process aborts; every other failure is a `Result`.** `expect("why this
   holds")` states an invariant. A value built from input is made by a constructor that returns
   `Result`, because bad input is not a bug.
2. **One closed error `enum` per crate, derived with `thiserror`.** A variant carries typed data
   (identifiers, small enums, numbers), never a `String` and never a boxed error. Its `#[error]`
   text is English for developers; no user ever reads it. A crate with several modules gives
   each module its own `enum` and wraps them in the crate's. A function that can find several
   independent errors returns them together, as `Problems<E>`, so that all can be corrected at
   once.
3. **A crate wraps the errors of the crates below it, and only those,** with `#[from]`. A
   protocol crate maps its own error into `zganda-backend`'s protocol-neutral error at its edge,
   in one `From` impl, so an error is never nested more than two deep.
4. **A variant exists because some caller acts differently on it.** What happened inside stays
   inside. A question about an error (may it be retried? did the request leave?) is a method
   beside the type with an exhaustive `match` and no wildcard arm.
5. **An error raised after a request was sent says whether the server may have received it.**
   Only that fact lets the caller decide whether to repeat the operation (P9). Attempt counts and
   the next attempt time are data on the outbox entry, not state inside a retry library.
6. **A fault becomes a code in one place.** One function in `zganda-runtime` turns the engine's
   error into a closed code with typed parameters, by an exhaustive `match`. The shell turns the
   code into words; the log records the code. A new variant anywhere below stops the build there.
   Each code has a stable name, written out by its `name` method, which is shown in brackets and
   logged, so renaming a variant changes no name.
7. **Private data is private by type.** A field that may hold message content, an address or a
   subject has type `Private<T>`: its `Debug` prints `<private>` and it has no `Display`, so
   error text, a panic message and a log field cannot show it. Passwords and tokens are
   `secrecy::SecretString`.
8. **Only the edges build reports.** `zganda-runtime` and `zganda-cli` may wrap a fault in an
   `error_stack::Report` to record what was being done when it failed, for the log and the
   terminal. No other crate names `error-stack`. The code a user is shown always comes from the
   typed error, never from the report.
9. **A report carries typed values only.** The printable `attach` is banned by lint. Attach a
   value of one of our own types (an account index, an operation id, an attempt count) with
   `attach_opaque`; it prints only if a debug hook is registered for its type, so the hooks are
   the whole list of what a report can show.

## Shape

The example is abridged: the store's error shows four of its ten variants, and `code` matches
every variant shown, with no wildcard arm.

```rust
// zganda-store
/// Why the store could not do what was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The file is a database of another program. The file is left as it was.
    #[error("the file is a database of another program")]
    NotOurs,
    /// The writer refused a batch and committed none of it.
    #[error("the batch was refused: {reason}")]
    BatchRefused {
        /// The position of the operation refused, when one operation is the cause.
        index: Option<u16>,
        /// Why: never assigned, another account's, names nothing assigned, still named, or a
        /// cycle of parents.
        reason: Refusal,
    },
    /// A stored row does not make a valid value of its entity.
    #[error("the stored {kind} {id} is not a valid value")]
    Unreadable { kind: Kind, id: u64 },
    /// SQLite failed. `class` is a closed set made from the result code; SQLite's message,
    /// which can quote a value, is dropped.
    #[error("the database failed with result code {code}")]
    Database { class: DatabaseClass, code: i32 },
}

// zganda-backend: what the engine sees, whatever the protocol
/// Why a backend operation failed.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    /// No server can be reached.
    #[error("offline")]
    Offline,
    /// The connection broke; `Delivery` says whether the request may have arrived.
    #[error("interrupted")]
    Interrupted(Delivery), // NotSent | MaybeReceived
}

// zganda-engine
/// Why an engine operation failed.
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    /// The store failed.
    #[error("store: {0}")]
    Store(#[from] StoreError),
    /// The backend failed.
    #[error("backend: {0}")]
    Backend(#[from] BackendError),
}

// zganda-runtime
/// The code the interface shows for an engine failure.
#[must_use]
pub const fn code(error: &EngineError) -> Code {
    match error {
        EngineError::Store(StoreError::Database {
            class: DatabaseClass::Busy,
            ..
        }) => Code::Busy,
        EngineError::Store(StoreError::Database {
            class:
                DatabaseClass::Full
                | DatabaseClass::Io
                | DatabaseClass::Corrupt
                | DatabaseClass::NotADatabase
                | DatabaseClass::Permission
                | DatabaseClass::Constraint
                | DatabaseClass::Other,
            ..
        }) => Code::StoreFailed,
        EngineError::Store(StoreError::NotOurs) => Code::StoreNotOurs,
        EngineError::Store(StoreError::BatchRefused { .. }) => Code::Bug,
        EngineError::Store(StoreError::Unreadable { .. }) => Code::StoreUnreadable,
        EngineError::Backend(
            BackendError::Offline | BackendError::Interrupted(Delivery::NotSent),
        ) => Code::Offline,
        EngineError::Backend(BackendError::Interrupted(Delivery::MaybeReceived)) => {
            Code::Unconfirmed
        }
    }
}
```

## Not used

`anyhow`, `eyre` and any other untyped error: they cannot be matched exhaustively and they take
free-text context. Open error sets (`eros`, `error_set`): a crate's failures are one closed
`enum`. `catch_unwind`: it cannot work in a program that aborts on panic.
