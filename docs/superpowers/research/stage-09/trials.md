# Stage 9 trial builds

What the trial builds of the kit found, each against the SPEC
(`docs/superpowers/specs/2027-01-01-stage-09-kit-and-core-design.md`). Host: Mac17,7, macOS 26.7.3,
Apple M5 Max, Rust 1.100.1.

## A reply whose output is erased, through the driver

Built in `crates/kit/src`: `Value`, a boxed value of a type its holder does not name, over a
private trait with `Any + Send + fmt::Debug` as supertraits; `Reply` and `Request<Op>`;
`Command` with its notify and request; the pending replies and the driver. A `&dyn` of the private
trait coerces to `&dyn Any`, and a `Box<dyn>` of it to `Box<dyn Any>`, so `Value` is cloned,
compared, printed and taken back as its own type with no `unsafe`.

The command was `mise exec -- cargo clippy --locked --config 'build.warnings="deny"' -p zganda-kit
--all-targets`, and then `mise exec -- just lint` in the gate. No lint fired on `Any`, and none on
the complexity of a type, the two boxed functions having aliases (`MakeEffect`, `MakeEvent`). What
was reshaped:

| Lint | Where | Reshaping |
| --- | --- | --- |
| `let_underscore_drop` | A replaced entry of the pending map, and a step a test does not look at, discarded as `let _: T = …;` | `drop(…)` |
| `missing_panics_doc` | `Command::request`, whose kept function states that the output has the operation's type | A `# Panics` section |

`Pending::event` returns `Option<Ev>` and, with no stream yet, never gives `None`. It is written so
that no lint reads it as a function that only wraps: it asserts that the entry was there, then maps
it.

The scratch build made while the plan was written, on 2027-01-01, on the host, with Rust 1.100.1
(the same Clippy command): the erased value, the reply, the command with both maps, the pending
replies and the driver compiled with no `unsafe` and no finding on `Any` or on the complexity of a
type once the boxed functions had aliases; the findings were the lints that shape the code (a
pattern names every field, a kind is a unit struct, `const` where possible, no shadowing, `Self` in
its own `impl`, one inherent `impl` for each type, typed `let _`, no indexing or `as`, checked
arithmetic) and dead code where the pending replies had no user in the library; three tests passed.

**Verdict:** the SPEC's design stands, and the fallback of SPEC §7, an enum of outputs written by
the app, is not needed.

## A child's command lifted into its parent's

Built in `crates/kit/src`: `Command::map_event` and `Command::map_effect`, which box a new function
around each kept one, and a parent app over two children in `tests/nested.rs`, nested once more so
that a command is mapped twice. The wrapper is cloned once for each request, and a notify's effect
is mapped at once, so no reference count is needed.

The command was `mise exec -- cargo clippy --locked --config 'build.warnings="deny"' -p zganda-kit
--all-targets`, and then `mise exec -- just lint` in the gate, on the host with the toolchain above.
No lint fired, and nothing was reshaped.

**Verdict:** the kept functions compose under the pure crates' lints, so the SPEC's design stands.
