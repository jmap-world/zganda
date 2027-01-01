# Stage 9: Kit and core

**Status:** approved on 2027-01-01. Names of modules, types, traits and files are provisional;
the PLAN may rename them, but not change what they hold.

This document designs stage 9 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.9 there). The stage builds the pure half of the Elm loop. Today `zganda-kit` holds one empty
type, and `zganda-app` holds a placeholder: a press asks a service for a number and a helper to
count bytes, written as two free functions. After this stage the kit is the framework the
architecture describes: the `App` trait, a command that names effects and the event each reply
becomes, three kinds of operation, replies kept under identifiers, streams that either side
ends, and a driver that runs `update`, then `view`, and tells what changed. `zganda-app` holds
the first real core on it: the windows, each with a mailbox tree and a message list that
switches between mailboxes, and the start-up that finds what to show. Everything is exercised
from Rust tests with no thread. Stage 10 puts the driver on the core's thread, routes the
effects, and joins the view model to Qt.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§12 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- The strategy files: [`Type-Rules.md`](../../Type-Rules.md),
  [`Domain_Modelling.md`](../../Domain_Modelling.md),
  [`Error_Handling.md`](../../Error_Handling.md),
  [`Async_And_Concurrency.md`](../../Async_And_Concurrency.md) and
  [`TESTING.md`](../../TESTING.md).
- [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md)
  and [`docs/ANALYZER-CONFIG.md`](../../ANALYZER-CONFIG.md).

The stage realises §12 of the architecture as far as the router, the kit's and the core's rows
of §6, and four rows of §17: "The core is right", "The core is deterministic", "Nothing but
plain data crosses the core's edge", and "Domain, kit and core have no effects" for the kit and
the core. The changes it proposes to them are in §7.

The research is in [`research/stage-09/libraries.md`](../research/stage-09/libraries.md) (the
crates surveyed) and [`research/pivot/crux.md`](../research/pivot/crux.md) (what Crux
prescribes, read for the pivot and checked again on 2027-01-01).

## 1. Intent

The core decides what the program does next. If it is wrong, every window is wrong, and once it
runs on a thread behind Qt a fault in it looks like a fault of threads or of Qt. So it is built
first as what it is, a function: events and replies in, effects and a changed view model out.
This stage makes that function real, on a framework small enough to read in one sitting, and
proves it by tests that need no thread, no mock and no clock, before anything that could hide a
fault in it exists.

## 2. Goals, non-goals and anti-goals

### Goals

- `update` is tested as a table: a model and an event in; the effects asserted; each request
  answered by hand and its event fed back.
- The same events and replies, in the same order, give the same models, effects and view
  models, every time.
- A value that crosses the core's edge (an event, an operation, an output, the view model) is
  plain, owned data, and the compiler refuses one that is not.
- Asking for a reply from an operation that gives none, or answering a request with an output
  of another operation's type, does not compile.
- A request is answered exactly once. A stream ends from either side, and neither side is left
  guessing.
- `view` runs after every `update`, and only what differs from the last view model is
  reported, as a list of changes a shell can match exhaustively.
- The first core is the one the fixture list and tree need, so that stage 10 joins it to the
  runtime and the shell without writing core logic.
- Neither crate has an effectful dependency, and the kit does not depend on the domain.
- The kit's placeholder is deleted, and every placeholder left in the tree has a stage that
  deletes it (D7).

### Non-goals

- Threads, the inbox, the router and performers (stage 10). Nothing here performs an effect,
  and no effect of the first core has a performer yet.
- Qt, shell objects and properties (stage 10); several windows on screen, banners, dialogs and
  the shell's words for a code (stage 12).
- Commands in the domain's sense, and the request that submits one (stage 13).
- Accounts as the user sets them up (stage 18). The first core shows the first account the
  store holds.
- A wire form for events or the view model, and a foreign shell (§18 of the architecture).
- `async` in commands, and sequencing one effect after another inside a command. A flow of
  several steps is states in the model.
- The placeholder core's removal. It moves aside unchanged (D1) and stage 10 deletes it.

### Anti-goals

The stage has failed, even with every test passing, if:

- the kit holds an executor, a future, a task, a thread, a lock or a channel;
- `update` or `view` can read a clock, the environment, a file or a random number;
- a test of the core needs a mock, a thread or a sleep;
- a reply can reach the wrong event, or an output of the wrong type can be sent for a request,
  without the build or the kit stopping it;
- a field can be added to the view model and not be compared;
- a change is reported for a field that did not change;
- a shell can build an event that only a reply may raise;
- stage 10 has to reshape the command, the identifiers, the replies or what the driver returns
  to put the driver on a thread;
- a placeholder or a scaffold is left with no stage named to delete it.

## 3. Decisions

Made by the developer on 2027-01-01, while this document was designed; D5 and D6 were this
document's proposals, approved with it.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | The placeholder core stays, moved unchanged into a module of its own in `zganda-app`. The runtime, the Qt shell and the command line change an import and nothing else. The real core is built beside it and proven by tests alone; stage 10 joins it to the runtime and deletes the placeholder. Rewriting the placeholder on the kit, with the runtime's loop changed to speak it, was rejected | The umbrella stops this stage at threads and the router, so that a fault in the kit cannot hide behind one. The cost is one stage in which the program does not run the kit |
| D2 | `Effect` is written by hand: a plain enum, one variant for each operation, and one small conversion for each. The test helpers are written once in the kit, generic over the operation; a test names the effects it expects with a pattern of the language, so nothing is generated or written for each effect. A `macro_rules!` of our own and `derive_more` were rejected (§4, §6) | About ten lines for each operation, of which the program will have fifteen to twenty. No dependency, no macro to keep, and every lint applies to the code as written |
| D3 | The view model's comparison is written by hand: a function that destructures the view model without `..` and returns a list of changes, held by a law under property tests. `daft`, `difficient` and a macro of our own were rejected (§4, §6) | A forgotten field stops the build, a wrong comparison fails the law, and the shell matches the changes exhaustively. Neither crate is established: `daft` has three dependent crates and depends on the archived `paste`; `difficient` has one release, none since 2025-07-24, and no dependent crate |
| D4 | No dependency is adopted | §6 |
| D5 | The design of §5 and the changes to the architecture and the umbrella of §7 | Rule 4 |
| D6 | The stream kind, `map_event` and `map_effect` are delivered here as the umbrella asks, though the first core uses none of them. A small test app in the kit's tests is their user until the stage that first needs each | The purpose of the stage is to prove the whole kit before a thread exists. Delivering them later would prove them behind the runtime. §5.9 lists them, so that they are not mistaken for dead code |
| D7 | Every placeholder and scaffold in the tree is listed with the stage that deletes it, in that stage's entry in the umbrella (§7), and a stage does not close while one it owns remains | The developer, on D1: "ensure future stages actually delete all placeholders and such. LLM projects have a high chance of leaving dead code behind and I don't want that to happen here" |

## 4. Approaches considered

Three questions decide the rest: how a reply finds its event, how `Effect` is written, and how
the view model is compared.

### How a reply finds its event

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| A mapping kept by the kit under an identifier. A command holds, for each request or stream, the function that turns its output into an event. The driver gives the request an identifier and keeps the function; the identifier and the operation leave, the identifier and the output return | Crux's `then_send`, and what §12 of the architecture says. A child's command is lifted into its parent's by composing functions. The command itself is not comparable, so a test looks at the effects it gives | Chosen |
| No function: the reply is an event. Every output arrives as one variant of `Event` holding the identifier and an enum of outputs, and `update` matches the state and the output | The command is wholly data. `update` must then track identifiers itself and handle an output that does not fit the state; a child core cannot be lifted without the parent unpacking its replies by hand | Rejected |
| The reply type is declared on the operation, and the app writes one function from any finished operation to an event | No function is stored. Two places that ask the same question cannot want different events, and a child's events are again unpacked by hand | Rejected |

### How `Effect` and the test helpers are written

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| By hand, helpers generic in the kit | About ten lines an operation: the variant, the operation's kind and output, and the conversion into the effect. A test names what it expects with a slice pattern over the effects, so no conversion back out of the enum is written; the helpers that issue a command and answer a request are written once | Chosen (D2) |
| A `macro_rules!` of our own | Each operation named once. A macro to keep and explain; expanded code is harder to read and to navigate; lints fire inside the expansion, which rule 2's standing grant for generated code does not cover | Rejected |
| `derive_more` for the conversions | Established (§6). A procedural-macro dependency in two pure crates to save about fifty lines, and it gives no test helper | Rejected |
| `crux_macros` | Cannot be used without `crux_core`: its expansion names `::crux_core` 27 times | Not possible |

The umbrella asks whether writing by hand "proves heavy enough to want a macro". §14 records
the lines each operation costs once written. The question is opened again if an operation costs
more than 20 lines of repetition, or when the program passes 25 operations.

### How the view model is compared

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| By hand, with a law | Each field is named in the struct, in the change and in the comparison. The destructuring has no `..`, and the law "the old view model with the changes applied equals the new" is a property test | Chosen (D3) |
| `daft` 0.1.8 | No comparison code of ours. It pairs every field, changed or not, so the filter is still ours; `Option`, `Vec` and enums are whole leaves; it depends on the archived `paste` (RUSTSEC-2024-0436), for which the advisory check would need an exception | Rejected |
| `difficient` 0.1.0 | The richest fit, by Crux's authors. One release, no commit for seventeen months, no dependent crate; it brings `thiserror` 1 and `similar` 2 into a pure crate | Rejected |
| A `macro_rules!` of our own | Each field named once. The windows, a keyed and nested part, make it intricate; lints fire inside the expansion | Rejected |
| The whole view model forwarded when it differs, as the placeholder runtime does today | No comparison code. The shell would then compare field by field itself, in the crate the fast group, coverage and mutation testing do not reach | Rejected |

## 5. What the stage delivers

### 5.1 The pieces

| Piece | Crate | What it is |
| --- | --- | --- |
| The plain-data bound | kit | One trait, `Clone + PartialEq + Debug + Send + 'static`, implemented for every type that meets it. The kit asks it of events, operations, outputs, effects, the view model and its changes |
| `App` | kit | The trait of §12 of the architecture, name for name, with the bound on `Event`, `ViewModel` and `Effect`. `Model` carries no bound: it never leaves the core |
| The operation kinds | kit | One trait, whose associated type names the operation's kind and, for a request or a stream, its output type. An operation so has exactly one kind, which separate traits for each kind would not hold |
| `Command` | kit | What `update` returns (§5.2) |
| The driver | kit | Owns the app, the model, the pending replies and the last view model. One call takes one input and returns the effects and the changes; the model can be read from it, never changed (§5.4) |
| The comparison | kit | The trait a view model implements (§5.5), and two helpers that serve every view model: one field compared, and a keyed map compared |
| Test helpers | kit, behind its `testing` feature | What a table test needs (§5.6) |
| The first core | app | `Event`, `Model`, `ViewModel`, `Effect`, the operations, `update`, `view`, the comparison (§5.7, §5.8) |
| The placeholder | app | Today's `lib.rs`, moved to a module with its tests and its compile-fail case (D1) |

`zganda-kit` depends on no crate. `zganda-app` depends on the kit and the domain.

### 5.2 A command

A command is a list of what `update` asks for, in the order asked. Each entry is one of:

| Entry | Built by | Holds |
| --- | --- | --- |
| A notify | `Command::notify(operation)` | The operation |
| A request | `Command::request(operation, then)` | The operation, and the function from its output to an event |
| A stream | `Command::stream(operation, then)` | The operation, and the function called with each item and, once, with the end |
| A close | `Command::close(operation)` | The operation of the open stream to close |

- **The constructors are held to the kinds by the trait.** `Command::request` accepts only an
  operation of the request kind, and `then` takes that operation's output type. The effect
  enum must have a conversion from what its variant holds (§5.3): the operation for a notify,
  the typed request or stream for the others. Without it the call does not compile.
- **A command is combined, never sequenced:** `Command::none()`, `and` and `all` join lists.
  There is no "then do this": the next step is asked for by `update` when the reply's event
  arrives, from the state the model holds.
- **`map_event` and `map_effect` lift a child's command into its parent's,** by composing each
  kept function with the parent's wrapper.
- **Two kinds of function are the only code in a command.** A request or a stream has no
  identifier until the driver takes the command, so its entry holds the conversion that makes
  the effect once the identifier is known, and the function from its output to an event. Each
  is `Send + 'static`, is called on the thread that owns the driver, and may capture plain
  data (which window asked). A command holds no executor, future, task, channel or lock, and
  it never leaves the driver: what leaves is the effects of §5.3.
- **A command is not comparable.** A test takes its effects (§5.6). Its `Debug`, and the
  driver's, are written by hand and print how many entries of each kind are held, as the
  store's `Views` prints itself: the workspace asks `Debug` of every public type, and a
  function has none.

### 5.3 Effects, identifiers and replies

- **`Effect` is a closed enum the app writes, one variant for each operation.** A notify's
  variant holds the operation. A request's variant holds a request: the operation and its
  identifier, typed by the operation. A stream's variant holds the same for a stream. One
  more variant, which the kit requires of an app that uses streams, holds the identifier of a
  stream the core has closed.
- **The driver issues the identifiers,** from one counter, when it takes a command: the first
  request or stream is 1, the next 2. An identifier is never used twice in one run. Because
  `update` does not see them, the same inputs give the same identifiers.
- **A reply is built only from the typed request:** `request.resolve(output)` gives a reply,
  and takes the operation's own output type; a stream gives `item(output)` and `end()`. There
  is no other way to build one outside the kit, so within one driver an output of the wrong
  type for an identifier cannot be written. The kit carries the output type-erased between the
  typed request and the typed function, and a reply is itself plain data: it can be cloned,
  compared and printed, which replaying a recorded sequence needs. A reply built from another
  driver's request, or from a test's own counter, can still carry an identifier this driver
  holds for another type: the driver checks the type and the kind, and stops (§5.4).
- **Failure is part of an output.** A request is always answered. A performer that cannot do
  the work answers with a value that says so, as a closed code; the shell owns the words
  (rule 9).

### 5.4 The driver

```text
new(app, model)          -> the driver, and the first view model, whole
handle(Input::Event(e))  -> Step { effects, changes }
handle(Input::Reply(r))  -> Step { effects, changes }
```

One call of `handle` does, in order:

1. For a reply, finds the kept function under the identifier and calls it, which gives the
   event. For an event, takes it as it is.
2. Calls `update` once with the event.
3. Takes the command: issues an identifier for each request and stream, keeps its function,
   removes what a close names, and builds the effects in the order asked.
4. Calls `view`, compares the result with the last view model (§5.5), and keeps the new one.
5. Returns the effects and the changes. Either may be empty.

What the driver does with a reply it has no entry for depends on the kind:

| Case | Meaning | What happens |
| --- | --- | --- |
| A request's reply, and the identifier is pending | The answer | The function is called and removed |
| A request's reply, and the identifier is not pending | A performer answered twice, or invented an identifier | A bug: the program stops (P11) |
| A reply whose kind or output type is not the pending entry's | A reply built from another driver's request | A bug: the program stops |
| A stream's item or end, and the stream is open | The next item, or the performer ended it | The function is called; at the end it is removed |
| A stream's item or end, under an identifier the driver issued, and the stream is not open | The core closed it while the item was on its way; or the performer sent more after its own end | Dropped; the step is empty. The first is a race, not a bug. The second is a performer's bug, dropped deliberately: telling the two apart would need a record of every closed stream, which grows for ever |
| Any reply under an identifier the driver has not issued yet | A performer invented it | A bug: the program stops |
| A close naming a stream that is not open | `update` lost track of its streams | A bug: the program stops |
| A stream started with an operation equal to an open stream's | The same | A bug: the program stops |

- **A stream is named by its operation, across the whole core.** The core closes "the watch
  on account 3", the value it started the stream with, and never holds the stream's
  identifier: the identifier is for the performer. So two open streams never have equal
  operations, whichever part of the core started them. Two equal operations would be one
  subscription asked for twice. Where two children of one parent could each want it, either
  the operation carries what tells them apart or the parent owns the stream; the composition
  test of §14 shows both.
- **The model is read through the driver, by a borrow.** A test of a whole sequence compares
  the model after each step, so the first core's `Model` is comparable, printable and
  clonable, though `App` does not ask it.
- **After the core closes a stream,** the effect that tells the performer leaves in the same
  step, and nothing more of that stream reaches `update`. After the performer ends one, the
  app gets the end as an event, once.
- **The pending replies are bounded** (P12). Passing the bound means `update` asks without
  end, which is a bug; the program stops. The first value is the PLAN's, with its reason.
- **The driver is one owned value** with no lock, no interior sharing and no thread. It is
  `Send` when the app and the model are, which is all stage 10 needs to move it to its
  thread.

### 5.5 The comparison

A view model implements one trait of the kit: it names its type of change, and gives the list
of changes from an older value to a newer one.

- **A change names one thing that differs and carries its new value:** a field of the view
  model, a window that opened (with its content), a window that closed, or a field of one
  window.
- **The comparison destructures both values without `..`,** so a field added to the view
  model stops the build until it is compared.
- **Equal values give no change.** A field is compared with `==`; a keyed map gives "opened"
  for a key only the newer has, "closed" for a key only the older has, and the inner changes
  for a key both have. The kit holds both helpers, so a view model's own comparison is one
  line for each field.
- **The laws,** held by property tests over generated view models (§14): the older value with
  the changes applied equals the newer; two equal values give no change; each change, applied
  alone, alters the older value. The function that applies a change exists in the tests only:
  the shell applies changes to Qt properties, in stage 10.
- **The order of the changes is fixed:** fields in the order the view model declares them, and
  keys in their own order. It is part of what "the same view models" means in §14.

### 5.6 Test helpers

Behind the kit's `testing` feature, which a crate enables for its tests alone, as
`zganda-store`'s is:

- take a command's effects as the driver would, with identifiers from a counter the test
  holds;
- answer a request, or give a stream an item or its end, and get the event the kept function
  makes, to feed back into `update`.

What was asked is asserted with the language itself: the effects are a list of a plain enum,
so a test binds them with a slice pattern (`let [Effect::ListAccounts(request)] = ...`), which
hands back the typed request. No conversion out of the enum is written for a test's sake, and
nothing test-only ships.

A table test then reads as `TESTING.md` asks: the model and the event, the effects, each
answered by hand, the next event. A test of a whole sequence uses the driver itself, which is
as free of threads as `update` is.

### 5.7 The first core: what it holds

**The model.** Session state only, and identifiers only:

| Part | Holds |
| --- | --- |
| The start-up state | Where the start-up flow is (§5.8) |
| The account on show | The identifier of the first account the store holds, once known |
| The inbox | The identifier of that account's inbox, once known, if it has one |
| The windows | A map from a window's identifier to the window |
| A window | The identifier of its mailbox view; the mailbox selected, if any; the identifier of its message view, if a mailbox is selected; for each of the two views, the code of a failure, if it failed |
| Two counters | The next window's identifier and the next view's |

- **The core names the views.** A view's identifier is an `Id<ViewDefinition>` the core takes
  from its counter, which is what the store's `Views` expects of its caller. A window's
  identifier is the core's own type.
- **The model's fields are private,** as the placeholder's are: a shell sees the view model.

**The view model.**

| Part | Holds |
| --- | --- |
| The phase | Starting, ready, no account, or failed with a code |
| The windows | A map from a window's identifier to: the mailbox view's identifier, the selected mailbox, the message view's identifier, and each view's failure code |

It names views and never carries a row (§12 of the architecture). The unread count of a
mailbox is a row of the mailbox view, so nothing here counts.

**The events.**

| Event | From | Meaning |
| --- | --- | --- |
| Started | The runtime, once | The services are up |
| Window requested | A shell | The user asked for a window |
| Window closed | A shell | The user closed the window named |
| Mailbox selected | A shell | The user chose the mailbox named, in the window named |
| View failed | The performer of views | The view named could not open, or ended, with a code |
| Accounts listed, inbox found | Replies only | §5.8 |

- **A shell cannot build a reply's event.** The events that only a reply raises are one
  variant of `Event` holding a type whose contents are private to the crate (P3).
- **An event about something that is gone changes nothing:** a window that has closed, a view
  the core has closed. These are races between the user, the shell and the services, not
  bugs. A second "started" likewise.
- **A reply's event in a state that did not ask for it is a bug,** and stops the program: a
  reply comes only from a request the state made.

**The effects.**

| Operation | Kind | Carries | Output |
| --- | --- | --- | --- |
| Open a view | Notify | The view's identifier and its `ViewDefinition` | |
| Close a view | Notify | The view's identifier | |
| List the accounts | Request | Nothing | The accounts' identifiers, or a code |
| Find a mailbox by role | Request | The account and the role | The mailbox's identifier if the account has one, or a code |

Four operations, so four variants of `Effect`. The first core starts no stream, so its
`Effect` has no variant for a closed stream (D6).

**The failure codes** are two closed enums of the core, so that no state can hold a code that
cannot happen in it. A request's failure has one member today: the store could not answer. A
view's failure carries the store's own reasons as the performer of stage 10 translates them;
its members are fixed in the PLAN from `ViewFault` and `OpenError` of the store, without the
core depending on the store.

### 5.8 The first core: what it does

**Start-up is the flow of several steps,** written as states in the model:

```text
NotStarted --Started--> AskingAccounts          asks: list the accounts
AskingAccounts --accounts, none--> NoAccount
AskingAccounts --accounts, first is A--> AskingInbox(A)   asks: find A's inbox
AskingAccounts --a code--> Failed(code)
AskingInbox(A) --the inbox, or none--> Ready    opens the first window
AskingInbox(A) --a code--> Failed(code)
```

**Opening a window** (at `Ready`, and on "window requested" once ready): the core takes a
window identifier and a view identifier, and asks to open the mailbox view of the account
(`ListView<Mailbox>`, in the one sort the domain has). If the account has an inbox, the window
selects it as below. A request for a window before `Ready` changes nothing: no window exists
to ask from.

**Selecting a mailbox:**

| State of the window | What the core asks, in order | The window after |
| --- | --- | --- |
| No mailbox selected | Open a message view of the mailbox | Selected, with the new view |
| Another mailbox selected | Close the old message view; open the new | Selected, with the new view |
| The same mailbox selected | Nothing | Unchanged, and no change is reported |

The message view is `ListView<Message>` of the mailbox with no keyword test, by received time,
newest first. The old view is closed before the new is opened because the store bounds the
views open at once and the identifiers they hold together.

**Closing a window:** the core asks to close each view the window holds, and removes the
window. Closing the last window leaves none; whether the program then quits differs by
platform and is stage 12's.

**A failed view:** the window that holds the view records the code for that pane and keeps
the rest. The core does not retry.

**Bounds.** The model grows by one entry for each window the user opens and by nothing else.
Each window opens two views, and the store bounds the open views, so a window past that bound
shows a failed pane. No second bound is added.

### 5.9 Delivered without a user in the program yet

The umbrella asks for the whole kit here (D6). These parts are used by the kit's tests and by
nothing that ships until the stage named, which the PLAN of that stage confirms or corrects:

| Part | Its user until then | First user in the program |
| --- | --- | --- |
| The stream kind, with its close and its end | A test app that ticks | The first operation that reports more than once: an account's condition (stage 14), unless stage 10 or 12 needs one sooner |
| `map_event`, `map_effect` | A test app inside a test app | The first child core: the composer (stage 28), unless an earlier stage splits the core |

And the whole of the first core has no performer until stage 10, by D1.

### 5.10 Documents

- `ARCHITECTURE.md` and the umbrella, as §7.
- `docs/TESTING.md`: how a table test of `update` and a replay are written with the kit's
  helpers; the tests of this stage in its tables; the planted failures in its log.
- `docs/ANALYZER-CONFIG.md`: the verification log of the gates shown again (§14).
- `docs/DEPENDENCIES.md`: the crates of §6 judged and not adopted, each with its reason, so
  that a later stage does not survey them again.
- `.claude/skills/opening-and-closing-stages/SKILL.md`: one closing row (§7).
- `README.md` and the two crates' descriptions no longer call the kit and the core
  placeholders.

## 6. Survey, and what is adopted or written

Figures were read on 2027-01-01 from crates.io and the projects' repositories;
`research/stage-09/libraries.md` gives each source.

### Adopted here

Nothing. No dependency is proposed (D4).

### Decided in stage 1, first used here

Nothing new. `proptest`, `proptest-state-machine`, `insta` and `trybuild` are already used by
`zganda-app`'s tests; the kit's tests take `proptest`, `proptest-state-machine` and
`trybuild`, which the register allows any crate's tests.

### Written here, and why no existing library serves

| What | Why |
| --- | --- |
| The kit | The architecture's decision (§20 there): our own core in Crux's shape. `crux_core` is still 0.20.0 (2026-08-07), with its next breaking release unreleased and a proposal to change how an operation names its kind still open |
| `Effect` and its conversions, by hand (D2) | `crux_macros` 0.10.1 (Apache-2.0, 404 thousand downloads, one dependent crate: `crux_core`) cannot be used alone. `derive_more` 2.1.1 (MIT, 714 million downloads, 204 million in ninety days, 3,900 dependent crates, 2,165 stars, six commits in 2026; in the lock through `gungraun` only) would replace about fifty lines with a procedural macro in two pure crates. `strum` 0.28.0, already adopted, gives `is_x` and `try_as_x`, which a slice pattern in a test makes unnecessary. `enum-as-inner`, `enum_dispatch`, `variantly` and `macro_rules_attribute` give less |
| The test helpers | No crate gives helpers for an effect enum apart from a whole framework (`rust-elm`: 206 downloads) |
| The comparison, by hand (D3) | `daft` 0.1.8 (MIT or Apache-2.0, 982 thousand downloads, 260 thousand in ninety days, three dependent crates, 80 stars, 19 commits in 2026, used by Oxide) pairs every field and depends on the archived `paste` (RUSTSEC-2024-0436). `difficient` 0.1.0 (MIT, 230 thousand downloads, no dependent crate, 17 stars, no commit since 2025-07-24) is one release. `structdiff` 0.7.3 has two dependent crates and 36 stars. `diff-struct`, `serde-diff`, `dipa` and `comparable` require serde, which a pure crate may not use. `tracker` marks fields through setters and compares nothing |

### Platforms not yet in the gate

Nothing is added that a platform could differ on: no dependency, no file, no system call.

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed for the developer's approval with this SPEC (D5, rule 4), and made in place by the
PLAN.

| Where | Change |
| --- | --- |
| §6, the kit's row | "Holds" gains the driver: the value that owns the model and the pending replies and runs `update`, `view` and the comparison |
| §12, "A `Command` is data" | Gains: the event a reply becomes is given as a function, which the kit keeps and calls on the core's thread; that function, and the conversion that makes an effect once its identifier is issued, are the only code in a command. A command is combined, never sequenced |
| §12, "An operation has one of Crux's three kinds" | Gains: the operation's one trait names its kind, so an operation has exactly one and asking a notify for a reply does not compile. The request's row gains a third example: ask the store which accounts exist |
| §12, new point | The core asks a service a question, by a request, only when the answer is identifiers the model must hold (the accounts, the inbox). Content still reaches the screen through views alone (§9) |
| §12, "A stream ends explicitly, from either side" | Gains: the core names the stream to close by the operation it started it with, so no two open streams have equal operations; an item that arrives after the close is dropped |
| §12, "Everything that crosses the core's edge" | Gains: a reply is built only from the typed request it answers, so its output's type is the operation's, and the kit stops on one that is not; and an event that only a reply raises cannot be built by a shell |
| §12, The view model | "Only fields that differ are forwarded" gains: as a list of changes, each naming one field, or a window that opened or closed, with its new value |
| §12, Where ours differs from Crux, the macros row | "Written by hand unless that proves heavy" becomes: written by hand; a test names the effects it expects with a pattern, and the helpers that answer a request are generic over the operation |
| §17, "Nothing but plain data crosses the core's edge" | The evidence gains: and programs that must fail to compile |
| §17, the paragraph before the table | Names the four rows this stage gave their evidence |

In the umbrella:

| Where | Change |
| --- | --- |
| §6, the text before 6.0 | Gains: an entry may have a line "Removes", naming each placeholder and scaffold the stage deletes. A stage does not close while one it owns remains in the tree |
| §6.10 | Removes: the placeholder core of `zganda-app` with its tests; the loop in `zganda-runtime` that runs it; `PlaceholderService` in `zganda-engine`; the placeholder page, its shell object's press and answers, and their tests in `zganda-shell`; the command line's placeholder exchange; `synthetic.rs` and `synthetic_views.rs` in the shell, which stand where the store's readers will. The runtime's call to the helper goes too, if nothing calls it once the placeholder core is gone |
| §6.14 | Removes: `PlaceholderBackend` in `zganda-backend`; the words "still a placeholder" from the engine's and the backend's descriptions |
| §6.24 | Removes: the placeholder body of `zganda-render`, which counts bytes |
| §11, the stage 9 line | Decided: by hand (D2) |

`PlaceholderKitItem` is this stage's own to delete. "Placeholder rows" in `zganda-models` and
the shell are a real part of the list model (rows not yet fetched), not scaffolds, and stay.

In `.claude/skills/opening-and-closing-stages/SKILL.md`, the closing table gains one row: each
thing the stage's entry names under "Removes" is gone, shown by a search of the tree, and the
stage leaves nothing that no code calls.

**If a trial build of §18 contradicts this design** (the erased output cannot be cloned,
compared and printed under the pure crates' lints without `unsafe`; composing kept functions
in `map_event` and `map_effect` cannot be written under them), the finding goes to the developer before
anything is built on it. The known fallback for the first is an enum of outputs written by
the app, which costs about five more lines for each request.

## 8. Standards

None. The stage reads and writes no wire format and shows no text.

## 9. Interface

None. The stage adds no window, page, control or string, and stops at Qt (§6.9 of the
umbrella). It gives no accessibility or language evidence, having nothing to show. Two of its
choices bear on what later stages show: the core reports failures as codes, never words
(rule 9); and a change names one field, so a property is written only when its value differs
(stage 10).

## 10. Threats

The six questions of `docs/THREAT-MODEL.md` §10:

- **Connect, Secret, Show, File, Parse.** Nothing new. The kit and the core reach no network,
  hold no credential, show nothing, create no file and decode no input: an event is a value
  our own code built.
- **Log.** Neither crate logs, and the pure crates' lints refuse `tracing` in them. The
  plain-data bound asks `Debug` of every event and effect, so that a test can print one. The
  first events and effects hold identifiers and closed sets only (LG-02). A later event will
  hold what the user typed: the stage that adds the first such event decides how its `Debug`
  is written, and stage 10 decides what the runtime may log of an event (LG-01).

No new row is proposed.

## 11. Rule conflicts foreseen, for the developer

None is certain. In each the agent stops and reports (rule 2):

| Where | What may happen | What would be asked |
| --- | --- | --- |
| The kept functions and the erased output | Lints on the complexity of a type, and on casting through `Any`, shape this code; type aliases and a small private trait are the reshaping | Nothing, unless a build shows one cannot be met |
| A public type that holds functions | The workspace's `missing_debug_implementations` refuses a derive-less public type | Nothing: `Debug` is written by hand for the command and the driver (§5.2) |
| The stops of §5.4 and the stop of §5.7 | The lints allow `expect` and `unreachable!` with a reason, and refuse `panic!` and `unwrap` | Nothing: each stop states an invariant, which is what those two are for |
| The compile-fail tests | Their expected messages change with the toolchain, as the two the tree has today do | Nothing: they are regenerated when the toolchain moves |

## 12. Register

None. The stage touches neither Qt, KDE, CXX-Qt nor the shim, and no pin of theirs moves.

## 13. Platforms

Nothing differs by platform. Both crates are pure: no file, no system call, no thread, no
dependency.

## 14. Evidence that closes the stage

| Closes when (§6.9 of the umbrella) | Shown by |
| --- | --- |
| Table tests of `update` pass with no thread, no mock and no clock | The table tests below; the two crates' manifests and lints, which give them nothing to start a thread or read a clock with |
| One recorded sequence replayed twice gives the same models, effects and view models | The replay test below |
| An event holding a closure or a lock is refused by the compiler | The compile-fail programs below |
| Neither crate has an effectful dependency, and the kit does not depend on the domain | `just deny` and the manifests; the two plants below |

**The tests.**

| Test | Crate | What it shows |
| --- | --- | --- |
| Table tests of `update` | app | Every row of §5.8: each start-up step and each of its failures; a window opened, with and without an inbox; each row of the selection table; a window closed; a failed view; each event about something gone |
| The view follows the table | app | A model test, as the placeholder has today: generated sequences of the events a shell can send and the replies the pending requests allow, against a reference written as plainly as the tables of §5.8; after each step the view model, the effects and the changes agree |
| The replay | app | One sequence written in the test, which starts up, opens a second window, selects mailboxes in both, fails a view and closes a window, is run twice from a fresh model; the models, effects, changes and view models of every step are equal. The same over generated sequences, as a property |
| The comparison's laws | app, kit | §5.5's three laws over generated view models; the kit's two helpers over generated fields and maps |
| The driver's laws | kit | A model test over a test app: a request is answered once and its function is gone; identifiers are never used twice; a stream's items arrive in order until its end; after a close nothing of the stream reaches `update`; each row of §5.4's table that stops the program stops it, a reply from another driver among them; each row that drops, drops |
| Composition | kit | A child app inside a parent: the child's request, lifted, is answered and reaches the child as its own event. Two children of one parent each hold a stream whose operation carries what tells them apart; one stream both want is held by the parent |
| Programs that must not compile | kit, app | An event holding a boxed closure; an event holding a lock shared by a reference count; an effect holding a channel's sender; a view model that borrows for less than `'static`; a request made of a notify; a reply given an output of another type; a reply's event built outside the core; the model's fields read outside the core. One program that must compile, with the first core's own types, shows the harness is not failing for another reason |

**The planted failures** (rule 5), each on the stage's last commit and logged in
`docs/TESTING.md` or `docs/ANALYZER-CONFIG.md`:

| Gate | Plant | Must fail |
| --- | --- | --- |
| The table tests | The close of the old message view is left out of a selection | The selection table's test |
| The replay | A view's identifier is taken from a counter outside the model | The replay |
| The comparison's laws | One field compared against itself; and, separately, a field added to the view model and not compared | The first law; the build |
| The driver's laws | A request's function is kept after its answer | The driver's model test |
| The dependency rules | The kit depends on the domain; the core depends on the store | `just deny`, each |
| The pure crates' lints | `update` reads the clock | `just lint` |

**What is recorded,** in `docs/TESTING.md`: the lines each of the four operations costs beyond
its own fields: its variant, its kind and output, and its conversion (D2's line is 20); the number of tests added to the fast group and their
wall time.

**No budget is measured.** Nothing here reads the store or grows with a mailbox: the model
holds a few identifiers for each window. The delay of the hop to the core's thread, and a
mailbox switched within 16 ms, are stage 10's (§6.10 of the umbrella).

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Every property and model test at 10,000 cases | The same at 256 |
| The programs that must not compile, each of which runs Cargo | The bound itself, which every build checks against the real types; the negative cases have no fast stand-in, as today |

## 16. Test servers

None. The stage reaches no server.

## 17. What the stage needs from the developer

- Approval of this SPEC, with the changes to the architecture and the umbrella of §7.
- No dependency is proposed.
- A decision under §7's last paragraph or §11, only if one comes true.
- At the stage's end, the closing series on the Linux amd64 desktop, by the session there, and
  the word to push.

## 18. Left to the PLAN

- The order of tasks. Two trial builds come first, since each can change this design: a reply
  whose output is erased, yet cloned, compared and printed, built only from a typed request,
  under the pure crates' lints; and a command whose kept functions compose through
  `map_event` and `map_effect`.
- The names of every module, type, trait and function, and how the kit's names sit beside
  Crux's where the thing is the same.
- The exact form in which a stream's function receives an item and the end, and in which the
  one trait of an operation names its kind and output.
- The first value of the bound on pending replies, with its reason.
- The set of view failure codes, from the store's `ViewFault` and `OpenError`.
- How the recorded sequence of the replay is written down, a reply's identifier being issued
  by the driver.
- Whether the test app of the kit lives in its unit tests or in a test target.
- How `zganda-kit`'s `testing` feature joins the features `just test` names.
- Whether the store can answer "the mailbox of this role" today is not this stage's to build:
  the performer is stage 10's. The PLAN only checks that the fixture's first account has a
  mailbox of the inbox role, so that the flow's happy path is the one stage 10 will see.
