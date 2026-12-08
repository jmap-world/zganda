# Diagnostics

How zganda says what it is doing, for a developer reading a log. Nothing private is logged: no
message content, addresses or credentials (rule 10).

## Rules

1. **`tracing` is the facade.** Its `attributes` feature is off, so `#[instrument]`, which
   records every argument, does not exist here. A span is written by hand with the fields chosen
   for it: the account, the mailbox, the operation.
2. **Only crates that act on the world emit.** Domain, kit and core do not depend on `tracing`;
   `deny.toml` names the crates that may. A pure function's result depends on its arguments
   alone, so the core reports through the events and effects it returns, and the runtime logs
   them.
3. **A fault is logged once, where it is handled,** as its code and identifiers
   ([Error handling](Error_Handling.md), rule 6). A layer that passes a fault upward does not
   log it.
4. **A field is an identifier, a number or a closed `enum`.** A private value cannot be a field:
   `Private<T>` has no `Display`, so `%value` does not compile, and `?value` prints `<private>`.
   Private content is never formatted into a message string.
5. **Only the runtime and the two shells install sinks,** with `tracing-subscriber`; no other
   crate depends on it. In the Qt shell a layer hands Rust's events to Qt's message output, so
   the process has one log. The command line writes text to standard error.
6. **Inspecting tasks is a developer's build.** A cargo feature that no released build enables
   adds `console-subscriber`, for `tokio-console`. It needs Tokio's unstable build flag and opens
   a listener on the local machine, which is why it is never on by default.

## Not used

`log` as our own facade: its records are flat and carry no span. `metrics` and OpenTelemetry:
a desktop program has nothing to export to, and exporting would be a privacy question first.
`tracing-error`: a fault is logged inside the span that handles it.
