# Stage 9: Kit and core — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make `zganda-kit` the framework of §12 of the architecture (the `App` trait, a command
as data, three kinds of operation, replies kept under identifiers, streams either side ends, a
driver that runs `update`, then `view`, and tells what changed) and put the first real core on
it in `zganda-app`, all proven from Rust tests with no thread.

**Architecture:** The kit is one owned value, `Core<A>`, with no lock, thread, future or channel.
`update` returns a `Command`: a list of entries, each a notify's effect, or a request or stream
with two boxed functions, one that makes the effect once the driver issues its identifier and
one that turns the reply's output into an event. The output travels type-erased between the
typed request and the typed function, as a boxed value that can still be cloned, compared and
printed. After each `update` the driver calls `view` and asks the view model for its list of
changes. The first core is four operations, a start-up written as states, and a map of windows,
each with a mailbox view and a message view it opens and closes by notify.

**Tech Stack:** Rust 1.100.1, standard library only in both crates. Tests: `proptest`,
`proptest-state-machine`, `trybuild`, `insta` (the placeholder's one snapshot). No dependency is
added.

**Spec:** `docs/superpowers/specs/2027-01-01-stage-09-kit-and-core-design.md` ("SPEC §n" below).
Read with it: `ARCHITECTURE.md` §6, §12, §17; `docs/Type-Rules.md`, `docs/Domain_Modelling.md`,
`docs/Error_Handling.md`, `docs/TESTING.md`; `docs/superpowers/research/stage-09/libraries.md`
and `docs/superpowers/research/pivot/crux.md`.

## How to work this plan

- **Branch.** `stage-09-kit-and-core`, from `main` at `0e591c0`. The SPEC and the survey are
  commit `b74a8cf`. Nothing is pushed until Task 12 asks.
- **Commits.** Kernel style: `subsystem: imperative subject` under 75 characters (`kit:`,
  `app:`, `just:`, `docs:`), a body saying why, signed with `git commit -S`, files staged by
  name, the body ending with exactly:

  ```text
  Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
  Assisted-by: Claude:<model id of the agent writing the commit>
  ```

  No other attribution of any kind.
- **Questions.** Through the question tool, one at a time, with context and, for a choice,
  every option with its facts and the recommendation first.
- **Stops.** A task stops and asks the developer when:
  - a lint, `cargo deny` or a warning fires on something it cannot reshape (rule 2): never add
    an `allow`, an `expect` attribute, an ignore file or an allowlist;
  - a dependency is wanted (none is planned);
  - a trial (Tasks 2 and 3) contradicts the SPEC: the erased output cannot be cloned, compared
    and printed under the pure crates' lints without `unsafe`, or the kept functions cannot be
    composed (SPEC §7, last paragraph). Report the finding; build nothing on it.
- **Commands.** Cargo as `mise exec -- cargo …` from the root; recipes as
  `mise exec -- just <recipe>`. The gate is `fish -c 'just ci'`; with rbw locked, every recipe
  of `ci` but `workflows` in order, then `test -z "$(git status --porcelain)"`, said in the
  ledger. Never print or export a token. The agents' shell is zsh: hold several arguments in
  an array, and quote a pattern meant for a program.
- **Subagents.** `implementer` (Sonnet) for a task, `reviewer` (Opus) for its review, medium
  effort, the model named in every launch. Never Haiku, never Fable.
- **Test groups (rule 17).** An implementing or reviewing agent runs `mise exec -- just test`
  and the slow tests its task added (`mise exec -- cargo nextest run --locked -p <crate>
  --profile slow`). The whole slow group runs in Task 12, on the Linux amd64 desktop.
- **Planted violations** are made in the working tree, run, recorded in the verification log
  of `docs/TESTING.md` (or of `docs/ANALYZER-CONFIG.md` for one a build, a lint or `cargo deny`
  catches), and reverted before the commit. Task 12 shows each again on the branch's last
  commit.
- **Current practice (rule 8).** Before writing a `proptest`, `proptest-state-machine` or
  `trybuild` call, or relying on a standard-library item (`Any`, trait upcasting), read it in
  `references/ref-docs/` (skill `searching-rust-docs`). Memory is not a source.
- **Trial results** go in `docs/superpowers/research/stage-09/trials.md`, which Task 2 creates:
  what was built, on which machine and toolchain, the command, and what the lints asked.
- **Documents** are British English, wrapped at 100 columns (tables excepted), evergreen. The
  SPEC and this plan are not edited after Task 1, except this plan's checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold
  a comment starts with the SPDX header of `AGENTS.md`, Licensing, in its own comment syntax.

## Global Constraints

- **No dependency is added** to any crate's `[dependencies]`, and no tool. `zganda-kit`
  depends on no crate. `zganda-app` depends on `zganda-kit` and `zganda-domain` and on nothing
  else. The kit's tests take `proptest`, `proptest-state-machine` and `trybuild` from the
  workspace, as the app's do.
- **Both crates keep `#![forbid(unsafe_code)]`,** log nothing, and hold no executor, future,
  task, thread, lock, channel, `Rc` or `Arc`. Neither reads a clock, the environment, a file
  or a random number. Maps are `BTreeMap`.
- **The only code in a command** is the function that makes an effect from its identifier and
  the function from an output to an event; each is `Send + 'static`.
- **A violated invariant stops the program** with `expect`, `assert!` with its message, or
  `unreachable!` with its message; never `panic!` or `unwrap`. Every other failure is a value:
  a closed code, never words.
- **Every `match` over an enum of ours is without a wildcard arm.** A view model is
  destructured without `..` where it is compared.
- **Public types that hold functions have a hand-written `Debug`** that prints counts. Every
  other public type derives `Debug`, `Clone`, `PartialEq`, and `Eq` where its fields allow.
- **The model's fields are private.** The view model's, the operations' and the changes' are
  public: they are records with no invariant.
- **Lints that shape the code** (found by a scratch build while this plan was written): a
  pattern names every field (`name: _`, not `..`); a kind is a unit struct, not an empty enum;
  a function that can be `const` is; a binding is not shadowed; a type is `Self` inside its
  own `impl`; one inherent `impl` block for each type; `let _: T = …;` for a discarded result;
  no indexing, no `as`, checked arithmetic. A `pub(crate)` item with no user in the library
  build is dead code, which the gate refuses: each task lands an item with its user.
- **Test layout:** unit tests in `#[cfg(test)] mod tests`; properties in a module named
  `props` and model tests in one named `models`, which the slow profile reruns at 10,000
  cases; compile-fail cases in `tests/ui/` of the crate, run from its `tests/slow.rs`. The
  kit's test apps live in its unit-test build, under `crates/kit/src/tests/`, so that they
  read the driver's private state.
- **The kit's `testing` feature** is named by `zganda-app`'s `[dev-dependencies]` entry for
  the kit and by nothing else; no recipe names it. The kit's own tests see the module through
  `cfg(any(test, feature = "testing"))`.
- **Gate:** `just ci` passes on the host at every commit.
- **Names fixed here** (SPEC §18). Crux's name is used where the thing is the same.

  | What | Name | Beside Crux |
  | --- | --- | --- |
  | The plain-data bound | `zganda_kit::Plain` | Ours |
  | The app trait | `App` | `App`, name for name |
  | An operation, and its kind | `Operation`, `type Kind`; `kind::Notify`, `kind::Request<O>`, `kind::Stream<O>` | `Operation`, whose `Output` ours puts inside the kind |
  | What `update` returns | `Command<Ef, Ev>`: `none`, `notify`, `request`, `stream`, `close`, `and`, `all`, `map_event`, `map_effect` | `Command`; `then` is Crux's `then_send` |
  | What a stream's function takes | `Streamed<O>`: `Item(O)`, `Ended` | Ours |
  | An identifier | `EffectId`, from 1 | `EffectId` |
  | A typed request, a typed stream | `Request<Op>` with `resolve`; `Stream<Op>` with `item`, `end` | `Request`, `resolve` |
  | A stream the core closed | `StreamClosed` | Ours |
  | What a performer sends back | `Reply` | Ours |
  | The driver | `Core<A>`, `Input<Ev>`, `Step<Ef, Ch>`, `ChangeOf<A>` | `Core` |
  | The comparison | `Compare`, `type Change`, `changes`; `compare::field`, `compare::keyed` | Ours |
  | The test helper | `testing::ByHand<Ev>`: `take`, `event` | Ours |
  | The bound on pending replies | `PENDING_MOST` = 1,024 | Ours |
  | The first core | `zganda_app::Client` | |
  | The placeholder | `zganda_app::placeholder` | |

  `PENDING_MOST` is 1,024 because every entry is a request in flight or an open stream, the
  program will have fifteen to twenty operations and a few windows, and an `update` that asks
  without end reaches it within a millisecond; its doc comment says so (P12).
- **The messages of the stops,** each a substring a `should_panic` test names:

  | Stop | Message holds |
  | --- | --- |
  | A request's reply with no pending entry | `a request is answered once` |
  | A reply under an identifier not yet issued | `an identifier that was issued` |
  | A reply whose output is another type | `an output of its operation's type` |
  | A reply of the wrong kind for its entry | `a request is resolved and a stream is given items` |
  | One entry more than `PENDING_MOST` | `too many replies are pending` |
  | A stream opened with an operation equal to an open one's | `a stream is opened once` |
  | A close that names no open stream | `a closed stream was open` |
  | A reply's event in a state that did not ask | `only when asked` |

## Review Focus

1. **An event about something gone, or not there yet.** A window requested, closed or given a
   selection before start-up is ready; a second "started"; a selection in a closed window; a
   failure for a view the core closed, above all for the old message view just after the
   selection moved, which must not mark the new one. Each changes nothing: no effect, no
   change, the model equal to before. Pinned in Task 9.
2. **Identifiers are never used twice.** A window closed and another opened gets a new window
   identifier and new view identifiers; a stream closed and opened again gets a new
   `EffectId`, and an item under the old one is dropped; the store would refuse a view
   identifier still taken. Pinned in Tasks 4 and 9.
3. **One command that both closes and opens.** The effects leave in the order asked: the old
   message view's close before the new one's open; a stream opened and closed in one command
   gives both effects and keeps nothing; `Command::none()` and `Command::all([])` give an
   empty step. Pinned in Tasks 2, 4 and 9.
4. **Two windows on one mailbox.** Each holds its own two views. Closing or failing one, or
   moving its selection, changes only that window, and the changes name that window alone.
   Pinned in Tasks 8 and 9.
5. **Much changes in one step.** A window closed and another opened between two view models,
   every field of a window changed at once, an empty map against a full one: the changes
   applied in order give the newer value, in key order. Pinned in Tasks 5 and 8.

---

### Task 1: Commit this plan

**Files:**

- Create: `docs/superpowers/plans/2027-01-01-stage-09-kit-and-core.md`

- [x] **Step 1:** `mise exec -- just fmt-check`. Commit: `docs: plan the kit and the core of
  stage 9`.

### Task 2: Trial — a reply whose output is erased, through the driver

The first trial of SPEC §18. It lands the request path whole, from `update` to the changes,
because the gate refuses the pending replies without the driver that uses them.

**Files:**

- Create: `crates/kit/src/{plain,kind,operation,value,reply,command,pending,app,compare,driver}.rs`,
  `crates/kit/src/kind/__private.rs`, `crates/kit/src/tests.rs`,
  `crates/kit/src/tests/counter.rs`, `docs/superpowers/research/stage-09/trials.md`
- Modify: `crates/kit/src/lib.rs` (rewritten: the module list, the re-exports and the crate's
  documentation; `PlaceholderKitItem` and its test are deleted), `crates/kit/Cargo.toml`
  (`[dev-dependencies] proptest.workspace = true`, when a test first uses it)

**Interfaces:**

- Produces, each re-exported from the crate's root but `kind`, which is a public module:

  ```rust
  // plain.rs
  pub trait Plain: Clone + PartialEq + fmt::Debug + Send + 'static {}
  impl<T: Clone + PartialEq + fmt::Debug + Send + 'static> Plain for T {}

  // kind.rs; the seal is `#[doc(hidden)] pub mod __private { pub trait Sealed {} }`, in its
  // own file, as `zganda-domain`'s `kind` module seals `Entity`.
  pub trait Kind: __private::Sealed {}
  pub struct Notify;
  pub struct Request<O>(PhantomData<fn() -> O>);

  // operation.rs
  pub trait Operation: Plain { type Kind: Kind; }

  // value.rs: private to the crate. A boxed value of a type the holder does not name, built
  // on a private trait with `Any + Send + fmt::Debug` as supertraits.
  pub(crate) struct Value(/* private */);   // Clone, PartialEq, Debug, written by hand
  impl Value {
      pub(crate) fn new<T: Plain>(value: T) -> Self;
      pub(crate) fn take<T: Plain>(self) -> Option<T>;
  }

  // reply.rs
  pub struct EffectId(u64);                 // Debug, Clone, Copy, Eq, Ord, Hash
  impl EffectId { pub const fn get(self) -> u64; }
  pub struct Reply { /* the identifier, and a resolved output */ }   // Debug, Clone, PartialEq
  pub struct Request<Op> { /* id, operation */ }                     // Debug, Clone, PartialEq, Eq
  impl<Op, O> Request<Op> where Op: Operation<Kind = kind::Request<O>>, O: Plain {
      pub const fn id(&self) -> EffectId;
      pub const fn operation(&self) -> &Op;
      pub fn resolve(&self, output: O) -> Reply;
  }

  // command.rs
  pub struct Command<Ef, Ev> { /* entries */ }
  impl<Ef: 'static, Ev: 'static> Command<Ef, Ev> {
      pub const fn none() -> Self;
      pub fn notify<Op>(operation: Op) -> Self
      where Op: Operation<Kind = kind::Notify>, Ef: From<Op>;
      pub fn request<Op, O, F>(operation: Op, then: F) -> Self
      where Op: Operation<Kind = kind::Request<O>>, O: Plain, Ef: From<Request<Op>>,
            F: FnOnce(O) -> Ev + Send + 'static;
      pub fn and(self, other: Self) -> Self;
      pub fn all(commands: impl IntoIterator<Item = Self>) -> Self;
  }

  // compare.rs: the trait alone; its helpers are Task 5's.
  pub trait Compare: Plain {
      type Change: Plain;
      /// What differs in `newer`, in the order the view model declares its fields.
      fn changes(&self, newer: &Self) -> Vec<Self::Change>;
  }

  // app.rs
  pub trait App {
      type Event: Plain;
      type Model;
      type ViewModel: Compare;
      type Effect: Plain;
      fn update(&self, event: Self::Event, model: &mut Self::Model)
          -> Command<Self::Effect, Self::Event>;
      fn view(&self, model: &Self::Model) -> Self::ViewModel;
  }

  // pending.rs
  pub const PENDING_MOST: usize = 1_024;
  pub(crate) struct Pending<Ev> { /* the count issued; a BTreeMap<EffectId, kept function> */ }
  impl<Ev: 'static> Pending<Ev> {
      pub(crate) const fn new() -> Self;
      /// Issues identifiers, keeps the functions, gives the effects in the order asked.
      pub(crate) fn take<Ef: 'static>(&mut self, command: Command<Ef, Ev>) -> Vec<Ef>;
      /// The event a reply becomes; `None` for a reply that is dropped (Task 4).
      pub(crate) fn event(&mut self, reply: Reply) -> Option<Ev>;
      pub(crate) fn len(&self) -> usize;
  }

  // driver.rs (not `core.rs`: a module of that name hides the `core` crate in the root)
  pub enum Input<Ev> { Event(Ev), Reply(Reply) }                    // Debug, Clone, PartialEq
  pub struct Step<Ef, Ch> { pub effects: Vec<Ef>, pub changes: Vec<Ch> }   // and Eq
  pub type ChangeOf<A> = <<A as App>::ViewModel as Compare>::Change;
  pub struct Core<A: App> { /* app, model, the view model last shown, pending */ }
  impl<A: App> Core<A> {
      pub fn new(app: A, model: A::Model) -> (Self, A::ViewModel);
      pub fn handle(&mut self, input: Input<A::Event>) -> Step<A::Effect, ChangeOf<A>>;
      pub const fn model(&self) -> &A::Model;
  }
  ```

  A command's entry for a request holds two boxed functions, behind type aliases:
  `Box<dyn FnOnce(EffectId) -> Ef + Send>`, which closes over the operation, and
  `Box<dyn FnOnce(Value) -> Ev + Send>`, which takes the output out of the `Value` as the
  operation's type and stops when it is another. A notify's entry holds the effect itself.
  `handle` does the five steps of SPEC §5.4 in order, and returns an empty step, with
  `update` and `view` not called, when `Pending::event` gives `None`.
  `Command`'s `Debug` prints how many notifies and requests it holds; `Core`'s prints how
  many replies are pending.

- The test app, `crates/kit/src/tests/counter.rs`, which Tasks 3 and 6 use too:

  ```rust
  pub(crate) struct Beep;                      // kind::Notify
  pub(crate) struct Fetch(pub(crate) u8);      // kind::Request<Result<u32, Code>>
  pub(crate) struct Spell(pub(crate) u8);      // kind::Request<String>
  pub(crate) enum Code { Broken }
  pub(crate) enum Effect { Beep(Beep), Fetch(Request<Fetch>), Spell(Request<Spell>) }
  pub(crate) enum Event {
      Bump,                                    // total + 1; notify Beep
      Ask(u8),                                 // request Fetch(n), then Got(n, output)
      Name(u8),                                // request Spell(n), then Named(n, output)
      Many(Vec<u8>),                           // Command::all of one Ask for each
      Got(u8, Result<u32, Code>),              // Ok(v): total = v; Err: nothing
      Named(u8, String),                       // nothing
  }
  pub(crate) struct Shown { pub(crate) total: u32 }   // Change::Total(u32)
  pub(crate) struct Counter;                   // Model = u32
  ```

- [x] **Step 1: Write the failing tests,** in `tests.rs` and in `value.rs`'s own `mod tests`:

  | Test | Asserts |
  | --- | --- |
  | `a_value_equals_only_the_same_type_and_value` | `Value::new(3_u32)` equals its clone and another `3_u32`; differs from `4_u32` and from `3_u64`; its `Debug` is the inner value's |
  | `a_value_gives_back_its_own_type_alone` | `take::<u32>()` is `Some(3)`; `take::<u64>()` of the same is `None` |
  | `the_first_view_model_is_given_whole` | `Core::new(Counter, 0)` gives `Shown { total: 0 }` |
  | `a_notify_leaves_and_keeps_nothing` | `Bump`: effects `[Effect::Beep(Beep)]`, changes `[Change::Total(1)]`, `pending.len() == 0` |
  | `a_request_is_answered_once_under_the_first_identifier` | `Ask(3)`: `let [Effect::Fetch(request)] = step.effects.as_slice()`; `request.id().get() == 1`; `request.operation() == &Fetch(3)`; no change. Then `Input::Reply(request.resolve(Ok(8)))`: no effect, changes `[Change::Total(8)]`, `*core.model() == 8`, nothing pending |
  | `identifiers_count_up_and_are_never_used_twice` | `Many(vec![1, 2])` gives identifiers 1 and 2 in the order asked; after 2 is answered, `Ask(5)` gives 3 |
  | `an_event_that_changes_nothing_gives_an_empty_step` | `Got(9, Err(Code::Broken))`, and `Many(vec![])`: `effects` and `changes` both empty |
  | `a_reply_is_plain_data` | a reply equals its clone; differs from one with another output and from one under another identifier; its `Debug` holds `Broken`; `Input<Event>` holding it equals its clone |
  | `a_request_answered_twice_stops` | `should_panic`, "a request is answered once" |
  | `a_reply_under_an_identifier_not_issued_stops` | a second `Core` issues identifier 1; its reply given to a fresh `Core`: `should_panic`, "an identifier that was issued" |
  | `a_reply_of_another_type_stops` | one `Core` asks `Fetch` and another asks `Spell`, both under identifier 1; the second's reply given to the first: `should_panic`, "an output of its operation's type" |
  | `the_bound_itself_is_allowed`, `more_than_the_bound_pending_stops` | `Many` of `PENDING_MOST` requests passes; of one more: `should_panic`, "too many replies are pending" |
  | `the_driver_is_send` | `fn is_send<T: Send>() {}` called with `Core<Counter>` |
  | `a_command_and_the_driver_print_counts` | `format!("{command:?}")` and `format!("{core:?}")` hold the counts and no more |

- [x] **Step 2:** `mise exec -- cargo nextest run --locked -p zganda-kit`. Expected: the build
  fails, the items not being defined.
- [x] **Step 3: Implement** the interfaces above. `Value`'s private trait has `Any` as a
  supertrait, so a `&dyn` of it coerces to `&dyn Any` and a `Box<dyn>` of it to
  `Box<dyn Any>` (trait upcasting; read it in `references/ref-docs/rust/books` first); its
  methods are called through an explicit `*self.0`, because `Value` meets `Plain` itself.
- [x] **Step 4:** The same command. Expected: PASS.
- [x] **Step 5: Plant.** In `Pending::event`, look the request's function up without removing
  it. `a_request_answered_twice_stops` must fail (it no longer panics). Log it in
  `docs/TESTING.md`; revert.
- [x] **Step 6: Record the trial** in `docs/superpowers/research/stage-09/trials.md`: this
  task's build (machine, toolchain, `mise exec -- just lint`, each lint that asked for a
  reshaping and the reshaping), and the scratch build made while this plan was written:
  2027-01-01, on the host, Rust 1.100.1,
  `cargo clippy --locked --config 'build.warnings="deny"' -p zganda-kit --all-targets`; the
  erased value, the reply, the command with both maps, the pending replies and the driver
  compiled with no `unsafe` and no finding on `Any` or on the complexity of a type once the
  boxed functions had aliases; the findings were the lints listed under Global Constraints and
  dead code where the pending replies had no user in the library; three tests passed. State
  the verdict: the SPEC's design stands, and the fallback of SPEC §7 is not needed.
- [x] **Step 7:** `fish -c 'just ci'`. Commit: `kit: run update and view from one owned
  driver`.

### Task 3: Trial — a child's command lifted by `map_event` and `map_effect`

The second trial of SPEC §18.

**Files:**

- Create: `crates/kit/src/tests/nested.rs`
- Modify: `crates/kit/src/command.rs`, `crates/kit/src/tests.rs`,
  `docs/superpowers/research/stage-09/trials.md`

**Interfaces:**

- Consumes: Task 2's `Command`, and `tests/counter.rs`.
- Produces, in `Command`'s one `impl` block:

  ```rust
  pub fn map_event<Ev2, F>(self, map: F) -> Command<Ef, Ev2>
  where Ev2: 'static, F: Fn(Ev) -> Ev2 + Clone + Send + 'static;
  pub fn map_effect<Ef2, F>(self, map: F) -> Command<Ef2, Ev>
  where Ef2: 'static, F: Fn(Ef) -> Ef2 + Clone + Send + 'static;
  ```

  `map` is cloned once for each entry that keeps a function, so no reference count is
  needed; a notify's effect is mapped at once.

- The test app, `tests/nested.rs`: `Desk`, whose model holds two `Counter` models, with
  `enum Side { Left, Right }`, `Event::Child(Side, counter::Event)` and
  `Effect::Child(Side, counter::Effect)`; its `update` calls the child's and lifts the command
  with both maps, each closing over the side. `Room` wraps `Desk` the same way, so that a
  command is mapped twice.

- [x] **Step 1: Write the failing tests:**

  | Test | Asserts |
  | --- | --- |
  | `a_child_s_request_is_answered_as_the_child_s_own_event` | `Child(Right, Ask(3))`: `let [Effect::Child(Side::Right, counter::Effect::Fetch(request))] = …`; its reply with `Ok(8)` changes the right child's total to 8 and leaves the left at 0 |
  | `a_mapped_notify_is_wrapped_at_once` | `Child(Left, Bump)`: effects `[Effect::Child(Side::Left, counter::Effect::Beep(Beep))]` |
  | `mapping_keeps_the_order_asked` | `Child(Left, Many(vec![1, 2]))`: two wrapped requests, identifiers 1 and 2, operations `Fetch(1)` then `Fetch(2)` |
  | `a_command_mapped_twice_is_wrapped_twice` | through `Room`: the effect is wrapped twice, and the reply reaches the innermost `Counter` |

- [x] **Step 2:** Run the kit's tests. Expected: the build fails, `map_event` not defined.
- [x] **Step 3: Implement** the two methods.
- [x] **Step 4:** Run. Expected: PASS.
- [x] **Step 5:** Add this trial's result to `trials.md`. `fish -c 'just ci'`. Commit: `kit:
  lift a child's command into its parent's`.

### Task 4: Streams, ended from either side

**Files:**

- Create: `crates/kit/src/tests/ticker.rs`
- Modify: `crates/kit/src/{kind,reply,command,pending,lib}.rs`, `crates/kit/src/tests.rs`,
  `crates/kit/src/tests/nested.rs`

**Interfaces:**

- Produces:

  ```rust
  // kind.rs
  pub struct Stream<O>(PhantomData<fn() -> O>);

  // command.rs
  pub enum Streamed<O> { Item(O), Ended }                        // Debug, Clone, PartialEq, Eq
  pub fn stream<Op, O, F>(operation: Op, then: F) -> Self
  where Op: Operation<Kind = kind::Stream<O>>, O: Plain, Ef: From<Stream<Op>>,
        F: Fn(Streamed<O>) -> Ev + Send + 'static;
  pub fn close<Op, O>(operation: Op) -> Self
  where Op: Operation<Kind = kind::Stream<O>>, Ef: From<StreamClosed>;

  // reply.rs
  pub struct Stream<Op> { /* id, operation */ }
  impl<Op, O> Stream<Op> where Op: Operation<Kind = kind::Stream<O>>, O: Plain {
      pub const fn id(&self) -> EffectId;
      pub const fn operation(&self) -> &Op;
      pub fn item(&self, output: O) -> Reply;
      pub const fn end(&self) -> Reply;
  }
  pub struct StreamClosed { /* id */ }                           // Copy
  impl StreamClosed { pub const fn id(self) -> EffectId; }
  ```

  A stream's function is `Fn`, not `FnMut`: what a stream has seen is state, and state is the
  model's. A stream's entry keeps the operation as a `Value`, which is the stream's name; a
  close holds the operation's `Value` and finds the open stream equal to it. `Pending` then
  follows SPEC §5.4's table row by row. A reply carries one of three bodies: a resolved
  output, an item, the end. `Command`'s `Debug` gains the counts of streams and closes, and
  `Core`'s the count of open streams.

- The test app, `tests/ticker.rs`: `Ticks(u8)` of `kind::Stream<u64>`;
  `Effect { Ticks(Stream<Ticks>), Closed(StreamClosed) }`; events `Watch(u8)`, `Unwatch(u8)`,
  `Swap(u8, u8)` (close the first, open the second, in one command), `Flicker(u8)` (open and
  close in one command), `Ticked(u8, Streamed<u64>)`; the model is the list of `Ticked` events
  received, and the view model its length.

- [x] **Step 1: Write the failing tests:**

  | Test | Asserts |
  | --- | --- |
  | `items_arrive_in_order_until_the_performer_s_end` | `Watch(1)`, then items 5, 6, then `end()`: the model is `[Item(5), Item(6), Ended]` for 1, and nothing is pending |
  | `an_item_after_the_performer_s_end_is_dropped` | a further `item(7)`: empty step, the model unchanged |
  | `a_close_tells_the_performer_in_the_same_step` | `Unwatch(1)`: effects `[Effect::Closed(closed)]` with `closed.id() == stream.id()` |
  | `nothing_of_a_closed_stream_reaches_update` | after the close, `item(8)` and `end()`: empty steps, the model unchanged |
  | `a_stream_opened_again_gets_a_new_identifier` | `Watch(1)`, `Unwatch(1)`, `Watch(1)`: identifiers 1 and 2; an item under 1 is dropped, under 2 arrives |
  | `a_close_and_an_open_in_one_command_keep_their_order` | `Swap(1, 2)` with 1 open: effects `[Closed(_), Ticks(_)]`; `Flicker(3)`: effects `[Ticks(_), Closed(_)]`, nothing pending |
  | `a_stream_opened_twice_stops` | `Watch(1)` twice: `should_panic`, "a stream is opened once" |
  | `a_close_of_a_stream_not_open_stops` | `Unwatch(1)` with none open, and after the performer's end: `should_panic`, "a closed stream was open" |
  | `an_item_under_an_identifier_not_issued_stops` | `should_panic`, "an identifier that was issued" |
  | `a_stream_s_item_for_a_request_stops`, `a_resolution_for_a_stream_stops` | a second driver's handle of the other kind under the same identifier: `should_panic`, "a request is resolved and a stream is given items" |
  | `two_children_hold_streams_told_apart_by_their_operation` | in `nested.rs`, each child of a parent watches `Ticks(side)`: both open; closing the left leaves the right's items arriving |
  | `one_stream_both_children_want_is_held_by_the_parent` | the parent opens `Ticks(0)` itself and hands each item to both children as their events; one identifier is issued |
  | `two_children_asking_for_an_equal_stream_stop` | both children watch `Ticks(0)`: `should_panic`, "a stream is opened once" |

- [x] **Step 2:** Run the kit's tests. Expected: the build fails.
- [x] **Step 3: Implement.**
- [x] **Step 4:** Run. Expected: PASS.
- [x] **Step 5:** `fish -c 'just ci'`. Commit: `kit: open, feed and close streams by their
  operation`.

### Task 5: The comparison's two helpers and its laws

**Files:**

- Modify: `crates/kit/src/compare.rs`, `crates/kit/src/lib.rs` (`pub mod compare` beside the
  re-export of `Compare`), `crates/kit/Cargo.toml`

**Interfaces:**

- Produces:

  ```rust
  /// Pushes `change(newer.clone())` when the two differ.
  pub fn field<T: Plain, C>(older: &T, newer: &T, change: impl FnOnce(T) -> C, into: &mut Vec<C>);

  /// Walks both maps in key order: `closed(key)` for a key only the older has,
  /// `opened(key, value)` for one only the newer has, `inner(key, change)` for each change
  /// of a value both have.
  pub fn keyed<K, V, C>(
      older: &BTreeMap<K, V>, newer: &BTreeMap<K, V>,
      opened: impl Fn(K, V) -> C, closed: impl Fn(K) -> C, inner: impl Fn(K, V::Change) -> C,
      into: &mut Vec<C>,
  ) where K: Ord + Clone, V: Compare;
  ```

- [x] **Step 1: Write the failing properties,** in `compare.rs`'s `mod props`, over a test
  view model `Shelf { label: u8, slots: BTreeMap<u8, Slot> }` with `Slot { size: u8, tag: u8 }`,
  their changes, and a test-only `apply(&mut Shelf, ShelfChange)`:

  | Property | Asserts |
  | --- | --- |
  | `the_older_value_with_the_changes_applied_is_the_newer` | for any two shelves |
  | `equal_values_give_no_change` | `shelf.changes(&shelf.clone())` is empty |
  | `each_change_alone_alters_the_older_value` | applying any one of the changes to a copy of the older gives a value that differs from it |
  | `changes_come_in_declared_and_key_order` | the label's change, if any, is first; the keys of the slots' changes never decrease |

  And unit tests: `a_key_in_both_maps_gives_only_its_inner_changes`;
  `a_closed_and_an_opened_key_in_one_comparison` (the older `{1, 2}`, the newer `{2, 3}` with
  2 changed: `[Closed(1), Inner(2, _), Opened(3, _)]`); `an_empty_map_against_a_full_one`.
- [x] **Step 2:** Run. Expected: the build fails.
- [x] **Step 3: Implement** the two helpers.
- [x] **Step 4:** Run, and the properties in the slow profile. Expected: PASS.
- [x] **Step 5: Plant.** In the test's `Shelf::changes`, compare `label` with itself: the first
  property must fail. Log it; revert.
- [x] **Step 6:** `fish -c 'just ci'`. Commit: `kit: compare a field and a keyed map of a view
  model`.

### Task 6: The test helper, the driver's laws and the programs that must not compile

**Files:**

- Create: `crates/kit/src/testing.rs`, `crates/kit/src/tests/models.rs`,
  `crates/kit/tests/slow.rs`, `crates/kit/tests/ui/*.rs` and their `.stderr`
- Modify: `crates/kit/src/lib.rs`, `crates/kit/Cargo.toml` (`[features] testing = []` with a
  comment saying what it adds and that the shipped program is built without it;
  `proptest-state-machine` and `trybuild` from the workspace; the `[[test]] name = "slow"`
  target, as `zganda-app` has), `justfile` (the coverage recipe's filter names the new
  compile-fail tests beside the two it names), `docs/TESTING.md` (lines 1166 and 1219: the
  kit has compile-fail tests too)

**Interfaces:**

- Produces:

  ```rust
  // testing.rs, `#[cfg(any(test, feature = "testing"))] pub mod testing;`
  /// Stands where the driver's pending replies stand, for a test of `update` alone.
  pub struct ByHand<Ev> { /* Pending<Ev> */ }          // Debug by hand, Default
  impl<Ev: 'static> ByHand<Ev> {
      pub const fn new() -> Self;
      /// The command's effects, as the driver would give them.
      pub fn take<Ef: 'static>(&mut self, command: Command<Ef, Ev>) -> Vec<Ef>;
      /// The event the kept function makes of a reply; `None` where the driver would drop it.
      pub fn event(&mut self, reply: Reply) -> Option<Ev>;
  }
  ```

- [x] **Step 1: Write the failing tests.**

  *The helper*, in `tests.rs`: `update_is_tested_with_no_driver` calls
  `Counter.update(Event::Ask(3), &mut model)` directly, takes the effects with `ByHand`,
  resolves the request, and feeds the event it gets back into `update`; the model is then the
  answer.

  *The driver's laws*, in `tests/models.rs`, a `proptest-state-machine` test over an app
  written for it, whose event `Do(Vec<Ask>)` returns exactly the command asked
  (`Ask` is a notify, a request with a tag, a stream opened by name, a stream closed by name)
  and whose model is the list of every other event received:

  | Part | What it is |
  | --- | --- |
  | Reference | the requests pending and the streams open, each with its identifier; the identifiers of closed and ended streams; the count issued; the events `update` should have received |
  | Transitions | `Do` of one to four asks that the reference allows (a stream opened only when not open, closed only when open); the answer to a pending request; an item or the end of an open stream; an item or the end under a closed or ended stream's identifier |
  | After each | the effects equal the reference's, identifiers included; the model equals the reference's events; `pending.len()` equals the reference's count; no identifier was issued twice; a transition of the last kind gave an empty step |

- [x] **Step 2:** Run. Expected: the build fails.
- [x] **Step 3: Implement** `testing.rs`.
- [x] **Step 4:** Run, and `models` in the slow profile. Expected: PASS.
- [x] **Step 5: The programs that must not compile.** `tests/slow.rs` holds two tests.
  `what_is_not_plain_data_does_not_cross` runs four cases, each an `impl zganda_kit::App`
  whose associated type is the offending one, written without the derives it cannot have:

  | File | The type | Fails for want of |
  | --- | --- | --- |
  | `event_holds_a_closure.rs` | `struct Event(Box<dyn Fn() + Send>)` | `Clone`, `PartialEq`, `Debug` |
  | `event_holds_a_shared_lock.rs` | `#[derive(Clone, Debug)] struct Event(Arc<Mutex<u32>>)` | `PartialEq` |
  | `effect_holds_a_sender.rs` | `#[derive(Clone, Debug)] struct Effect(mpsc::Sender<u8>)` | `PartialEq` |
  | `view_model_borrows.rs` | a fully derived `struct View<'a>(&'a str)` named for a lifetime shorter than `'static` | `'static` |

  `an_operation_keeps_to_its_kind` runs two: `a_notify_asked_for_a_reply.rs`
  (`Command::request` given an operation of `kind::Notify`) and
  `a_reply_of_another_type.rs` (`request.resolve("text")` where the output is `u32`). Accept
  each `.stderr` as `docs/TESTING.md`, A compile-fail case, says, after reading that the
  error is the one the table names.
- [x] **Step 6: Two plants.** Remove `PartialEq` from `Plain`'s supertraits: the two cases
  that fail for want of it alone must now compile, so the test fails. Keep a request's
  function after its answer, as in Task 2: the driver's model test must fail on the count of
  pending replies. Log both; revert.
- [x] **Step 7:** `mise exec -- cargo nextest run --locked -p zganda-kit --profile slow`. PASS.
  `fish -c 'just ci'`. Commit: `kit: test update by hand, and hold the driver to its laws`.

### Task 7: Move the placeholder core into a module of its own

SPEC D1: moved unchanged; its users change an import and nothing else.

**Files:**

- Create: `crates/app/src/placeholder.rs` (the body of today's `lib.rs`: every item, both test
  modules, under a module comment that says it is the placeholder core the program runs until
  the runtime runs the real one)
- Modify: `crates/app/src/lib.rs` (the crate's documentation and `pub mod placeholder;`),
  `crates/app/src/snapshots/` (the snapshot renamed to
  `zganda_app__placeholder__tests__the_view_after_a_press_and_both_answers_reads_as_reviewed.snap`,
  its `source:` line naming the new file), `crates/app/tests/ui/model_fields_are_private.rs`
  and its `.stderr` (`zganda_app::placeholder::Model`),
  `crates/runtime/src/lib.rs:21`, `crates/runtime/tests/slow.rs:20`,
  `crates/shell/src/object.rs:16`, `crates/cli/src/main.rs:17` (each `use zganda_app::…`
  becomes `use zganda_app::placeholder::…`)

- [x] **Step 1:** Make the move with `git mv` for the snapshot and the source, so that the
  history follows. No item, test or comment inside the moved code changes but the paths.
- [x] **Step 2:** `mise exec -- just test`; then `mise exec -- cargo nextest run --locked
  -p zganda-app --profile slow` with the case's `.stderr` accepted again;
  `mise exec -- just snapshots` is Task 12's, so check by hand that no `.snap.new` file and no
  second `.snap` exists under `crates/app/src/snapshots/`.
- [x] **Step 3:** `git diff --stat main -- crates/runtime crates/shell crates/cli`: four files,
  one line each.
- [x] **Step 4:** `fish -c 'just ci'`. Commit: `app: move the placeholder core into a module of
  its own`.

### Task 8: The first core's view model and its comparison

**Files:**

- Create: `crates/app/src/{window,failure,view_model}.rs`
- Modify: `crates/app/src/lib.rs`, `crates/app/Cargo.toml` (`[dependencies]`: `zganda-kit` and
  `zganda-domain`, each by path with a comment saying what it is used for)

**Interfaces:**

- Produces, re-exported from the crate's root:

  ```rust
  // window.rs
  pub struct WindowId(NonZeroU64);          // Debug, Clone, Copy, Eq, Ord, Hash
  impl WindowId {
      pub const fn new(number: NonZeroU64) -> Self;
      pub const fn get(self) -> NonZeroU64;
  }

  // failure.rs: two closed sets of codes; a shell owns the words.
  pub enum RequestFailure { Store }         // the store could not answer
  pub enum ViewFailure { TooManyRows, TooManyHeld, TooManyViews, Store, Closed }

  // view_model.rs
  pub struct ViewModel { pub phase: Phase, pub windows: BTreeMap<WindowId, WindowView> }
  pub enum Phase { Starting, Ready, NoAccount, Failed(RequestFailure) }
  pub struct WindowView { pub mailboxes: Pane, pub selected: Option<Selected> }
  pub struct Pane { pub view: Id<ViewDefinition>, pub failure: Option<ViewFailure> }
  pub struct Selected { pub mailbox: Id<Mailbox>, pub messages: Pane }
  pub enum Change {
      Phase(Phase),
      WindowOpened(WindowId, WindowView),
      WindowClosed(WindowId),
      Window(WindowId, WindowChange),
  }
  pub enum WindowChange { Mailboxes(Pane), Selected(Option<Selected>) }
  impl Compare for ViewModel { type Change = Change; … }
  impl Compare for WindowView { type Change = WindowChange; … }
  ```

  `ViewFailure`'s members are the store's reasons as a performer will translate them, with no
  dependency on the store: `ViewFault::TooManyRows` and `TooManyHeld`; `OpenError::TooManyViews`;
  `Store` for `ViewFault::Database` and `ViewFault::Store`; `Closed` for `OpenError::Closed`.
  `OpenError::AlreadyOpen` has no member: the core takes each view identifier from its counter
  once, so that refusal is a bug of ours, not a state of a pane. Each member's doc comment
  says what happened, not which store type it came from.
  Each `changes` destructures both values without `..` and is one call of `compare::field` or
  `compare::keyed` for each field.

- [x] **Step 1: Write the failing properties,** in `view_model.rs`'s `mod props`, over
  generated view models (up to four windows, identifiers from a small range so that keys
  collide, every phase and failure), with a test-only `apply(&mut ViewModel, Change)`: the
  three laws and the order, named as in Task 5. And unit tests:
  `a_changed_window_names_that_window_alone` (two windows on one mailbox; one's selection
  moves: exactly `[Change::Window(that, WindowChange::Selected(_))]`);
  `a_failed_pane_changes_only_its_field`;
  `a_window_closed_and_another_opened_in_one_step`.
- [x] **Step 2:** `mise exec -- cargo nextest run --locked -p zganda-app`. Expected: the build
  fails.
- [x] **Step 3: Implement.**
- [x] **Step 4:** Run, and `props` in the slow profile. PASS.
- [x] **Step 5: Two plants.** Compare `phase` with itself: the first law fails. Add a field
  `pub busy: bool` to `ViewModel` and do not compare it: the build fails at the destructuring
  (E0027). Log the first in `docs/TESTING.md` and the second in `docs/ANALYZER-CONFIG.md`;
  revert both.
- [x] **Step 6:** `mise exec -- just deny`, then `fish -c 'just ci'`. Commit: `app: say what a
  shell shows, and what changed in it`.

### Task 9: The first core: `update`, `view` and their table

**Files:**

- Create: `crates/app/src/{operation,effect,event,model,client}.rs`, `crates/app/src/tests.rs`,
  `crates/app/src/tests/{support,table}.rs`
- Modify: `crates/app/src/lib.rs`, `crates/app/Cargo.toml` (`[dev-dependencies]`:
  `zganda-kit = { path = "../kit", features = ["testing"] }`, with a comment)

**Interfaces:**

- Consumes: the kit; Task 8's types; from `zganda_domain`: `id::Id`, `entity::{Account,
  Mailbox, Message}`, `mailbox_role::{MailboxRole, KnownRole}`, and `view::{ViewDefinition,
  ListDefinition, ListView, MailboxFilter, MailboxSort, MessageFilter, MessageSort,
  MessageSortKey, Direction}`.
- Produces:

  ```rust
  // operation.rs: four records with public fields.
  pub struct OpenView { pub view: Id<ViewDefinition>, pub definition: ViewDefinition }  // Notify
  pub struct CloseView { pub view: Id<ViewDefinition> }                                 // Notify
  pub struct ListAccounts;             // Request<Result<Vec<Id<Account>>, RequestFailure>>
  pub struct FindMailbox { pub account: Id<Account>, pub role: MailboxRole }
                                       // Request<Result<Option<Id<Mailbox>>, RequestFailure>>

  // effect.rs: the enum and one `From` for each variant, nothing else.
  pub enum Effect {
      OpenView(OpenView),
      CloseView(CloseView),
      ListAccounts(Request<ListAccounts>),
      FindMailbox(Request<FindMailbox>),
  }

  // event.rs
  pub enum Event {
      Started,
      WindowRequested,
      WindowClosed(WindowId),
      MailboxSelected { window: WindowId, mailbox: Id<Mailbox> },
      ViewFailed { view: Id<ViewDefinition>, failure: ViewFailure },
      /// What only a reply raises; a shell cannot build its content.
      Replied(Replied),
  }
  pub struct Replied(pub(crate) Answer);
  pub(crate) enum Answer {
      Accounts(Result<Vec<Id<Account>>, RequestFailure>),
      Inbox(Result<Option<Id<Mailbox>>, RequestFailure>),
  }

  // model.rs: fields private; Debug, Clone, PartialEq, Eq, Default.
  pub struct Model { /* startup: Startup, windows: BTreeMap<WindowId, WindowView>,
                        windows_made: u64, views_made: u64 */ }
  enum Startup {
      NotStarted, AskingAccounts, AskingInbox(Id<Account>),
      Ready { account: Id<Account>, inbox: Option<Id<Mailbox>> },
      NoAccount, Failed(RequestFailure),
  }

  // client.rs
  pub struct Client;                   // Debug, Clone, Copy, Default
  impl App for Client { type Event = Event; type Model = Model;
                        type ViewModel = ViewModel; type Effect = Effect; … }
  ```

  The account on show and the inbox are held inside `Startup::Ready`, so that no state holds
  them before they are known (P3). A window in the model is the view model's `WindowView`:
  the two hold the same facts today, and `view` copies the map. A window's identifier is
  `windows_made + 1` and a view's is `views_made + 1`, each counter then raised with a checked
  addition; a counter that starts at one is never zero, which the `expect` says.

- **What `update` does,** the whole of it (SPEC §5.8). "Nothing" is `Command::none()` with the
  model untouched:

  | Event | State | Effects, in order | After |
  | --- | --- | --- | --- |
  | `Started` | `NotStarted` | request `ListAccounts` | `AskingAccounts` |
  | `Started` | any other | nothing | |
  | accounts, `Ok(vec![])` | `AskingAccounts` | none | `NoAccount` |
  | accounts, `Ok` whose first is A | `AskingAccounts` | request `FindMailbox { account: A, role: Known(Inbox) }` | `AskingInbox(A)` |
  | accounts, `Err(code)` | `AskingAccounts` | none | `Failed(code)` |
  | inbox, `Ok(inbox)` | `AskingInbox(A)` | those of "open a window" | `Ready { account: A, inbox }`, one window |
  | inbox, `Err(code)` | `AskingInbox(A)` | none | `Failed(code)` |
  | accounts or inbox | a state that did not ask | stops: "… only when asked" | |
  | `WindowRequested` | `Ready` | those of "open a window" | one more window |
  | `WindowRequested` | any other | nothing | |
  | `WindowClosed(w)` | `w` open | `CloseView` of its mailbox view; then of its message view, if it has one | `w` removed |
  | `MailboxSelected` | the window has no selection | `OpenView` of a new message view | selected, the new view, no failure |
  | `MailboxSelected` | another mailbox is selected | `CloseView` of the old message view; `OpenView` of a new | the same |
  | `MailboxSelected` | the same mailbox is selected | nothing | |
  | `ViewFailed` | a window holds the view in a pane | none | that pane's `failure` is the code |
  | `WindowClosed`, `MailboxSelected`, `ViewFailed` | the window or the view is not there | nothing | |

  *Open a window:* take a window identifier and a view identifier; `OpenView` of
  `ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(MailboxFilter::new(account),
  MailboxSort::ServerOrderThenName)))`; then, if there is an inbox, select it as the table's
  first selection row. A message view is
  `ViewDefinition::List(ListDefinition::Messages(ListView::new(MessageFilter::new(mailbox,
  None), MessageSort::new(MessageSortKey::ReceivedAt, Direction::Descending))))`.
  A failed view is closed like any other when its window closes or its selection moves: the
  store keeps its identifier taken until then.
  `view`: `NotStarted`, `AskingAccounts` and `AskingInbox` show `Phase::Starting`; the others
  show their own phase; the windows are the model's.

- **The fixture gives this flow its happy path** (SPEC §18, checked while this plan was
  written): `crates/testkit/src/store_load.rs` gives the fixture's one account a mailbox for
  each of the generator's roles, `inbox` among them, with its role set. Nothing is built for
  it here.

- [x] **Step 1: Write the failing table tests,** in `tests/table.rs`, with `tests/support.rs`
  giving `account(n)`, `mailbox(n)`, `view(n)`, `window(n)`, `mailboxes_of(account)`,
  `messages_of(mailbox)` (the two definitions above), and
  `ready(inbox: Option<Id<Mailbox>>) -> (Model, ByHand<Event>)`, which walks the start-up by
  hand. One test shows the form every other follows:

  ```rust
  #[test]
  fn start_up_asks_for_the_accounts_then_the_inbox_then_opens_a_window() {
      let mut model = Model::default();
      let mut by_hand = ByHand::new();

      let effects = by_hand.take(Client.update(Event::Started, &mut model));
      let [Effect::ListAccounts(accounts)] = effects.as_slice() else {
          panic!("one request for the accounts: {effects:?}");
      };
      assert_eq!(Client.view(&model).phase, Phase::Starting, "still starting");

      let listed = by_hand
          .event(accounts.resolve(Ok(vec![account(7), account(9)])))
          .expect("the request is pending");
      let effects = by_hand.take(Client.update(listed, &mut model));
      let [Effect::FindMailbox(inbox)] = effects.as_slice() else {
          panic!("one request for the inbox: {effects:?}");
      };
      assert_eq!(
          inbox.operation(),
          &FindMailbox { account: account(7), role: MailboxRole::Known(KnownRole::Inbox) },
          "the first account's inbox"
      );

      let found = by_hand
          .event(inbox.resolve(Ok(Some(mailbox(3)))))
          .expect("the request is pending");
      let effects = by_hand.take(Client.update(found, &mut model));
      assert_eq!(
          effects,
          vec![
              Effect::OpenView(OpenView { view: view(1), definition: mailboxes_of(account(7)) }),
              Effect::OpenView(OpenView { view: view(2), definition: messages_of(mailbox(3)) }),
          ],
          "the mailbox view, then the inbox's messages"
      );
      assert_eq!(
          Client.view(&model),
          ViewModel {
              phase: Phase::Ready,
              windows: BTreeMap::from([(
                  window(1),
                  WindowView {
                      mailboxes: Pane { view: view(1), failure: None },
                      selected: Some(Selected {
                          mailbox: mailbox(3),
                          messages: Pane { view: view(2), failure: None },
                      }),
                  },
              )]),
          },
          "ready, with one window on the inbox"
      );
  }
  ```

  The others, one test for each line, each asserting the effects exactly and the view model
  or the model after:

  | Test | Row |
  | --- | --- |
  | `no_account_ends_the_start_up` | accounts `Ok(vec![])`: no effect, `Phase::NoAccount` |
  | `a_failure_listing_the_accounts_is_shown_as_its_code` | `Err(RequestFailure::Store)`: `Phase::Failed(Store)` |
  | `a_failure_finding_the_inbox_is_shown_as_its_code` | the same, at the second step |
  | `an_account_with_no_inbox_opens_a_window_with_no_selection` | `Ok(None)`: one `OpenView`, `selected: None` |
  | `a_second_window_takes_the_next_identifiers` | `WindowRequested` at ready: window 2, views 3 and 4 |
  | `the_first_selection_opens_a_message_view` | in a window with none |
  | `another_mailbox_closes_the_old_view_before_opening_the_new` | `[CloseView { view: view(2) }, OpenView { view: view(3), .. }]` |
  | `the_same_mailbox_asks_for_nothing` | no effect, and the model equals its clone from before |
  | `closing_a_window_closes_both_its_views` | `[CloseView(view 1), CloseView(view 2)]`, no window left, `Phase::Ready` still |
  | `closing_a_window_with_no_selection_closes_its_one_view` | |
  | `a_failed_mailbox_view_marks_its_pane`, `a_failed_message_view_marks_its_pane` | the code in that pane; the other pane and the selection kept; no effect |
  | `a_failed_view_is_still_closed_with_its_window` | |
  | `two_windows_on_one_mailbox_are_apart` | closing one, failing one's view, and moving one's selection each leave the other window equal to before |
  | `a_window_opened_after_one_closed_takes_new_identifiers` | close window 1, request another: window 2, views 3 and 4 |
  | `events_before_the_start_up_is_ready_change_nothing` | `WindowRequested`, `WindowClosed`, `MailboxSelected`, `ViewFailed` in `NotStarted`, `AskingAccounts`, `AskingInbox`, `NoAccount` and `Failed`: no effect, the model equal to before |
  | `a_second_start_changes_nothing` | in every state but `NotStarted` |
  | `an_event_for_a_closed_window_changes_nothing` | `WindowClosed` and `MailboxSelected` for a window that closed, and for one never opened |
  | `a_failure_for_a_closed_view_changes_nothing` | for the old message view after the selection moved (the new pane has no failure), for a view of a closed window, for a view never opened |
  | `a_reply_s_event_in_a_state_that_did_not_ask_stops` | two `should_panic` tests, "only when asked": accounts at ready, inbox at `AskingAccounts` |
  | `the_first_core_s_driver_is_send` | `Core<Client>` is `Send` |

- [x] **Step 2:** `mise exec -- cargo nextest run --locked -p zganda-app`. Expected: the build
  fails.
- [x] **Step 3: Implement.** `update` is one `match` over the event with no wildcard arm; each
  arm is a small function of its own in `client.rs`.
- [x] **Step 4:** Run. PASS.
- [x] **Step 5: Plant.** Leave the close of the old message view out of a selection:
  `another_mailbox_closes_the_old_view_before_opening_the_new` must fail. Log it; revert.
- [x] **Step 6: Check the feature stays out of the shipped program:**
  `mise exec -- cargo tree --locked -e normal,build -f '{p} {f}' -p zganda-shell | rg zganda-kit`
  shows the kit with no `testing`. If a recipe of the gate fails on the kit being named twice
  in the app's manifest, stop and report; the fallback is to name `zganda-kit/testing` in the
  `justfile`'s `test_features` and in the coverage recipe's features.
- [x] **Step 7:** `mise exec -- just deny`, then `fish -c 'just ci'`. Commit: `app: start up,
  open windows and switch mailboxes`.

### Task 10: The view follows the table, the replay, and the core's own compile-fail cases

**Files:**

- Create: `crates/app/src/tests/{models,replay}.rs`,
  `crates/app/tests/ui/{a_reply_s_event_is_built_outside,the_model_is_read_outside}.rs` with
  their `.stderr`, `crates/app/tests/ui/the_core_s_own_types_cross.rs`
- Modify: `crates/app/src/tests.rs`, `crates/app/tests/slow.rs`, `justfile` (the coverage
  filter names the new tests)

- [x] **Step 1: Write the model test,** in `tests/models.rs` (`proptest-state-machine`), the
  system under test being `Core<Client>`:

  | Part | What it is |
  | --- | --- |
  | Reference | the view model a shell should see, the request that is pending if any, and the two counters, kept by a function written as plainly as Task 9's table and sharing no code with `client.rs` |
  | Transitions | every event a shell or a performer of views can send, naming windows, mailboxes and views from small ranges so that some exist and some do not; and, when a request is pending, its answer: for the accounts none, one or three identifiers, or the code; for the inbox some, none, or the code |
  | After each | the effects equal the reference's (a request is compared by its operation and its identifier); `Client.view(core.model())` equals the reference's view model; the step's changes applied to the view model before give the view model after; a step whose view model did not change has no change |

  The transitions and the function that applies them to a `Core` live in `tests/support.rs`,
  for the replay to use.
- [x] **Step 2: Write the replay,** in `tests/replay.rs`. A sequence is written down as the
  inputs a first run took: that run drives a `Core` through a script (start up with an inbox;
  request a second window; select another mailbox in each; fail the first window's message
  view; close the second window), builds each reply from the typed request it finds in the
  step's effects, and pushes every `Input<Event>` it gives into a list. A recorded reply can
  be given to a fresh driver because the same inputs issue the same identifiers.

  ```rust
  /// The model, what the step gave, and the view model, after one input.
  struct Frame { model: Model, step: Step<Effect, Change>, view: ViewModel }
  fn record() -> (Vec<Input<Event>>, Vec<Frame>);
  fn replay(inputs: &[Input<Event>]) -> Vec<Frame>;
  ```

  `one_recorded_sequence_replayed_twice_gives_the_same` asserts
  `replay(&inputs) == replay(&inputs)`, that both equal the frames of the recording run, and
  that the script reached what it names (two windows opened, one closed, one failed pane).
  In `mod props`, `any_sequence_replayed_twice_gives_the_same` does the same over sequences
  the model test's transitions generate.
- [x] **Step 3:** Run. Expected: FAIL to build, then PASS once `support.rs` holds what both
  need; `models` and `props` in the slow profile. PASS.
- [x] **Step 4: Plant.** Take a view's identifier from a `static` counter beside `update`
  instead of the model's: the replay must fail, its second run naming other views. Log it;
  revert.
- [x] **Step 5: The compile-fail cases.** `tests/slow.rs` keeps `a_shell_cannot_read_the_model`,
  which now runs the placeholder's case and `the_model_is_read_outside.rs`
  (`zganda_app::Model::default()` with a field named; E0616), and gains
  `a_shell_cannot_build_a_reply_s_event` (`zganda_app::Event::Replied(zganda_app::Replied(…))`:
  the field is private) and `the_core_s_own_types_cross`, a `pass` case that names
  `zganda_app::Client` where a `zganda_kit::App` is asked, builds `Event::Started`, and so
  shows that the harness can compile a program against both crates.
- [x] **Step 6:** `mise exec -- cargo nextest run --locked -p zganda-app --profile slow`. PASS.
  `fish -c 'just ci'`. Commit: `app: hold the core to its table and to a replay`.

### Task 11: The architecture, the umbrella and the records

**Files:**

- Modify: `ARCHITECTURE.md`, `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`,
  `.claude/skills/opening-and-closing-stages/SKILL.md`, `docs/TESTING.md`,
  `docs/DEPENDENCIES.md`, `docs/ANALYZER-CONFIG.md`, `README.md`, `crates/kit/Cargo.toml` and
  `crates/app/Cargo.toml` (the descriptions)

- [x] **Step 1:** `ARCHITECTURE.md`: each row of SPEC §7's first table, rewritten in place as
  the current design, with no note of what it said before. §12's trait block gains the bounds
  as Task 2 wrote them.
- [x] **Step 2:** The umbrella: each row of SPEC §7's second table. The "Removes" line of
  §6.10, §6.14 and §6.24 holds exactly what SPEC §7 lists for it.
- [x] **Step 3:** The skill: the closing table's new row, as SPEC §7's last table paragraph
  words it.
- [x] **Step 4:** `docs/TESTING.md`: a section "The core", before "The store": how a table
  test of `update` is written with `ByHand` and a slice pattern, with Task 9's example cut to
  its first step; how a replay is recorded and replayed; the driver's model test and the
  comparison's laws; that the kit's test apps live in its unit-test build and why. The tests
  of this stage in the tables of "Kinds of test" and "Tools tried and tools waiting". What is
  recorded (SPEC §14): for each of the four operations, the lines it costs beyond its own
  fields (its variant, its `Operation` impl, its `From` impl), counted from the files, beside
  D2's line of 20; and the number of tests the stage added to the fast group with their wall
  time, from one `mise exec -- just test` on the host, its machine named as the log's rows
  name it. No figure is tuned.
- [x] **Step 5:** `docs/DEPENDENCIES.md`: a subsection "The kit and the core" in the register,
  after "Storage access": `crux_macros`, `derive_more`, `strum`'s `try_as`, `enum-as-inner`,
  `enum_dispatch`, `variantly`, `macro_rules_attribute`, `daft`, `difficient`, `structdiff`,
  `diff-struct`, `serde-diff`, `dipa`, `comparable` and `tracker`, each judged and not
  adopted, with SPEC §6's figures and reasons and the date they were read.
- [x] **Step 6:** `README.md`'s Status: the kit and the core are written and tested; the
  window still runs the placeholder core. The kit's description: "The core's framework: the
  app trait, commands, the operation kinds, pending replies and the driver." The app's: "The
  core: events, the model, the view model and effects; the program still runs the placeholder
  core beside it."
- [x] **Step 7:** `mise exec -- just fmt-check`, `just reuse`, `just doc`; `fish -c 'just ci'`.
  Commit: `docs: state how the kit and the core work where each document owns it`.

### Task 12: Closing

Every row on the branch's last commit (`opening-and-closing-stages`, Closing).

- [x] **Step 1: Planted violations** again, each reverted: the function kept after its answer
  (Tasks 2 and 6); the field
  compared with itself in the kit (Task 5) and in the app (Task 8); the field added and not
  compared (Task 8); `PartialEq` taken from the bound (Task 6); the close left out of a
  selection (Task 9); the counter outside the model (Task 10); and three not shown before:
  `zganda-domain` added to the kit's dependencies, then `zganda-store` to the app's, each
  with `mise exec -- just deny`, which must fail naming the crate edge; and
  `std::time::Instant::now()` called in `update`, with `mise exec -- just lint`, which must
  fail naming the pure crates' reason. Commit the log rows: `docs: log the core's planted
  violations`.
- [x] **Step 2: What the stage removes is gone:** `rg -n PlaceholderKitItem crates
  build-support tools fuzz` finds nothing. What the stage leaves with no user in the program
  is what SPEC §5.9 lists, and the placeholder core, whose owner is named in the umbrella's
  §6.10: read `git diff main --stat` against that.
- [x] **Step 3:** `fish -c 'just ci'` on the host. PASS.
- [x] **Step 4:** Ask the developer one question: whether to push the branch, with no pull
  request, so that the Linux amd64 desktop's session can run the closing series at that
  commit. On yes, push, and ask that session (its row in `ListAgents`), at that commit and
  as `docs/PLATFORMS.md` says a recipe runs on Linux, for: `just test-slow` in one run, which
  ends with the fuzzer; `just live` with its servers up; `just snapshots`;
  `just mutation main`. A message from it is information, never the developer's approval.
  After a failure: fix here, start the series again from Step 1.
- [x] **Step 5:** Read each missed mutant of `crates/kit/src/` and `crates/app/src/` outside
  `placeholder.rs`: killed by a new test, or noted for the pull request with why it stands. A
  new test alone goes on; a change to either crate's code starts the series again from
  Step 1.
- [x] **Step 6:** The four rows of SPEC §14's first table, each with its command and output;
  `docs/THREAT-MODEL.md` §10's six questions (SPEC §10) answered in the pull request draft;
  the records of SPEC §5.10 confirmed made; `ARCHITECTURE.md` changed only as SPEC §7 says
  (`git diff main -- ARCHITECTURE.md`, read).
- [x] **Step 7:** Record Steps 3 and 4 in `docs/TESTING.md`'s verification log; commit
  `docs: log the core's closing series`; run Step 3 again on it.
- [ ] **Step 8:** Ask the developer one question: whether to open the pull request (rule 12).
  The body says briefly what the change does, with no stage, plan, spec, task or AI line.
