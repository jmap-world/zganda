# Stage 10: Runtime and shell objects

**Status:** approved on 2027-01-02. Names of modules, types, traits and files are provisional;
the PLAN may rename them, but not change what they hold.

This document designs stage 10 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.10 there). The stage joins what stages 6, 8 and 9 built apart. Today the program runs a
placeholder: a press asks a service for a number, and a page shows a million rows made up by a
thread of the shell. After this stage the runtime opens the store, runs stage 9's core on a
thread of its own and routes each of its effects; the store's live views feed stage 6's item
models; and the window is written only from what changed in the view model. Every placeholder
the umbrella lists for this stage is gone.

These documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§12 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 3" below is rule 3 of its §4.
- The SPECs of [stage 6](2026-12-11-stage-06-item-models-in-qml-design.md),
  [stage 8](2026-12-19-stage-08-live-views-design.md) and
  [stage 9](2027-01-01-stage-09-kit-and-core-design.md), whose parts this stage joins.
- The strategy files: [`Async_And_Concurrency.md`](../../Async_And_Concurrency.md),
  [`Error_Handling.md`](../../Error_Handling.md), [`Diagnostics.md`](../../Diagnostics.md),
  [`Storage_Access.md`](../../Storage_Access.md) and [`TESTING.md`](../../TESTING.md).
- [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md), [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md),
  [`docs/PLATFORMS.md`](../../PLATFORMS.md) and [`docs/REGISTER.md`](../../REGISTER.md).

The stage realises §12 (Routing, The view model), §13 (Rust side) and §15 of the architecture,
the runtime's and the shell's rows of §6, and one row of §17: "Every effect has a performer".
The changes it proposes to them are in §7.

The research is in [`research/stage-10/libraries.md`](../research/stage-10/libraries.md).

## 1. Intent

The pure core, the store's views and the item models were each proven alone, so that a fault in
one could not hide behind another. This stage is where they meet: the composition root, and
the view model's way to the screen. It is also where the program stops pretending. What it
shows after this stage is what the store holds, through the same path every later feature
uses.

## 2. Goals, non-goals and anti-goals

### Goals

- One composition root: the runtime starts, connects and stops every part in a fixed order, and
  the Qt shell, the command line and a test hold the same handle.
- Every effect of the core has a performer, and an effect added without one stops the build.
- A reply reaches the core from another thread, under its identifier, as it will from every
  service later.
- The window is written only from a change in the view model; an equal value emits no signal.
- A commit in the store repaints the rows it changed and no others.
- The GUI thread never waits: sending an event, asking for rows and taking a delivery take no
  lock another thread may hold.
- Nothing is left that only the placeholder used.

### Non-goals

- Commands and pending state (stage 13), the engine and backends (stage 14), accounts
  (stage 18). The store is filled by tests only; the program as built finds it empty and says
  that there is no account (D1).
- The design of the frame: pages, menus, shortcuts, banners, dialogs, window state, and what
  happens when the last window closes (stages 11 and 12). The window here carries no design.
- The user's way to ask for another window (stage 12). The shell shows every window the core
  has (D3).
- Logging. `tracing` and its sinks are first used in stage 12, with the user's way to see the
  log (§6).
- The command line's commands (stage 17). It keeps one exchange, through the same handle.
- A record or a count on screen (stages 23 and 19; D5).
- The store's tests on Windows, and an owner-only access list there (stage 62; D6).

### Anti-goals

The stage has failed if:

- a shell object's property is written from anything but a change of the view model, or an
  invokable method does more than post one event;
- the GUI thread can wait for the core's thread, the store or a full queue;
- a part can outlive the runtime's stop, or the order of stopping depends on timing;
- a fault in one view stops another view, a window or the program;
- any crate but the shell and the shim names Qt, or the runtime names the item models;
- stage 12 has to reshape the handle, the shell's trait or the window objects to add its frame;
- a placeholder named in §5.11 remains, or something new is left that no code calls and no
  table of this document accounts for.

## 3. Decisions

Made by the developer on 2027-01-01 and 2027-01-02, while this document was designed; D7 is
this document's proposal, approved with it. D8 and D9 answer what a reviewer who read the
draft as its builder could not settle alone.

| # | Decision | Reason |
| --- | --- | --- |
| D1 | The program opens the store in the platform's data directory and nowhere else. It has no option that names another directory. Tests and the measuring programs open a fixture through the runtime's own interface | The least code, and nothing to remove later. Until accounts exist (stage 18) the program as built shows that there is no account |
| D2 | `dirs` is adopted, for `zganda-runtime` alone, to find the base of the data directory (§6) | Rule 3. The most used crate for the purpose; it asks Windows' own interface for the local folder, which a crate that forbids `unsafe` cannot |
| D3 | The Qt shell shows one window for each window of the view model, from a list model of windows. Nothing in the interface asks for a second window yet; a test does, through the handle | The shell shows what the view model says and drops nothing of it, so stage 12 adds the action and the frame and reshapes nothing |
| D4 | The two questions the core asks the store (the accounts; an account's mailbox of a role) are answered by a thread of the runtime that owns one of the store's readers, and the reply comes back through the core's inbox. The core's thread reading for itself was rejected | §15 of the architecture stands: the core's thread waits for its inbox and the writer only. The stage proves a reply crossing a thread before commands and the engine rely on it |
| D5 | The record object and the count object of stage 6 stay, with their tests, though nothing in the program shows them once the synthetic page goes. The runtime routes a record view and a count view like the others, driven by a test. §5.12 names the stage that first shows each. Deleting them, and giving them a user now, were rejected | Working, measured code is not written twice; the route of all four kinds of view is proven together. Showing them now needs message selection, where the umbrella stops this stage |
| D6 | `zganda-store` builds on Windows: its one platform module gains a Windows form that creates the directory and the files with no access list of its own and takes the same lock. An explicit owner-only list stays stage 62's. Leaving the program out of the Windows workflow, and the whole port now, were rejected | The Windows workflow keeps building, linking and starting the real program through every stage to 62. Under the user's local application data the files inherit a list that admits the user, the system and administrators |
| D7 | The design of §5 and the changes to the architecture and the umbrella of §7 | Rule 4 |
| D8 | `zganda-runtime` gains a `testing` feature, as the shell and the store have. It opens the handle's way to the store's writer and hands on what fills a store before the runtime starts. The shell's test programs turn it on; the shipped program is built without it. In `deny.toml` the runtime and the command line join the crates whose tests may use the testkit. Letting the shell depend on the store, and a new crate for the shell's test programs, were rejected | A test must put mail into a store that a running runtime owns, and a second store on one directory is refused. No edge is added for shipped code, and the check that nothing shipped depends on test code stays as it is |
| D9 | In this stage's window the arrow keys move the cursor in the mailbox tree as today, and Enter, Return or Space selects the mailbox under it. The cursor and the selection are two states. Stage 11 settles the keyboard model | A held arrow must not open and close a view for every row it passes |

## 4. Approaches considered

### How a view's rows reach its item model

The store wants a sink when a view is opened, on the core's thread. The item model lives on the
GUI thread and learns of the view only when the change that names it arrives there. The store
may not name the models, nor the runtime, nor the models the store (§6 of the architecture).

| Approach | Verdict |
| --- | --- |
| The runtime asks the shell for an outlet when the core opens a view, wraps it so that the view's fault returns to the core, and gives the wrapped outlet to the store. The shell keeps the outlet's other end until the change that names the view arrives | **Chosen.** One queue between the views thread and the model, the one stage 6 measured. The runtime names no model, the shell names no store type but those the runtime hands on, and the fault is turned into a code in the runtime |
| The runtime makes a channel for each view and hands the shell the receiving end | Rejected: a second queue in front of the model's own, with a second bound and a second wake |
| The runtime depends on `zganda-models` and hands the shell a model's inbox | Rejected: it moves a rule of the crate graph for the sake of one conversion |

### The inbox of the core's thread

§15 of the architecture leaves "one channel or two" to this stage. The standard library cannot
wait on two channels at once.

| Approach | Verdict |
| --- | --- |
| One channel with no bound of its own. No sender ever waits, and each sender's traffic is bounded by what it is (§5.3). A sender that nothing else bounds takes one of a fixed number of permits before it sends; the first such sender is a stream's performer, in stage 14 | **Chosen.** Nothing to wait on twice, and no sender the GUI thread could be held behind |
| Two channels, one that waits and one that does not | Rejected: the core's thread would poll both or need a third signal to wake it |
| `crossbeam-channel` and its `select` | Rejected already in `Async_And_Concurrency.md` (Not used): the standard library covers the need |

### Who answers the core's questions to the store

Decided (D4): a thread of the runtime.

### How Qt gets a window for each window of the core

| Approach | Verdict |
| --- | --- |
| A list model of windows in the root object; QML's `Instantiator` creates one `Kirigami.ApplicationWindow` for each row, and a role of the row holds the window's shell object | **Chosen** (D3). Everything it needs is bound by CXX-Qt today. An object read from a role stays Rust's to delete |
| A QML type that each window creates for itself, which then registers with the runtime, as `ZgandaShell` does today | Rejected: the core decides which windows exist; a window that made its own object would have to be matched to one of the core's afterwards |
| Rust creates each window from a component | Rejected: `QQmlComponent` is not bound, and a declaration or a shim file would be needed for what QML does itself |
| The root object hands out "the object of window N" from an invokable method | Rejected: an object returned from a method becomes JavaScript's to delete unless it has a parent |

### How a property is written from a change

| Approach | Verdict |
| --- | --- |
| A property with `READ` and `NOTIFY` alone. One helper of the shell writes the field and emits the signal when the value differs, and does nothing when it is equal; only the function that applies changes calls it | **Chosen** for the root and the window objects. QML cannot write such a property, and the change list already names only what differs |
| A plain `#[qproperty]` with the setter CXX-Qt generates, which compares before it emits | Rejected: a generated setter always comes with a `WRITE`, so QML could write the property |
| One `changed` signal for the whole object, as stage 6's record has | Kept for the record and the count, whose fields change together. Not used for a window, whose fields change one at a time |
| A macro of our own over the view model's fields | Rejected: two objects and fewer than ten properties do not pay for one |

### One list model for a pane, or one for a view

| Approach | Verdict |
| --- | --- |
| The window owns one tree model and one list model for its life. When the pane's view changes, the model is emptied and attached to the new view | **Chosen.** QML reads each model through a constant property, as stage 6's page does, and the `ListView` is never given another model |
| A new model object for every view | Rejected: an object made and destroyed at every switch, and a property that changes under the `ListView` |

## 5. What the stage delivers

### 5.1 The pieces

```text
 QML ──▶ window object ──▶ handle ──▶ inbox ──▶ core's thread: driver (stage 9), router
  ▲        (one event)                 ▲  ▲          │ effects            │ changes
  │                                    │  │          ▼                    ▼
  │                       replies ─────┘  │     lookup thread        the shell's trait
  │                       view faults ────┘     (one reader)         (Qt shell, command line, test)
  │                                                  │ open, close, with the shell's outlet
  │                                                  ▼
  └── item models ◀── delivery (stage 6) ◀── outlet ◀── views thread (stage 8) ◀── writer
```

| Piece | Crate | New or changed |
| --- | --- | --- |
| The runtime: start, the handle, stop; the core's thread and its inbox; the router; the lookup thread; the fault-to-code functions; the data directory | `zganda-runtime` | Written anew; the placeholder's loop goes |
| The shell's trait and the outlets | `zganda-runtime` | New |
| A read of an account's mailbox by role; the Windows form of the file module | `zganda-store` | New |
| The root object, the windows model, the window object; the conversions from what a view sends to what a model takes; models that can be attached again | `zganda-shell` | New; the placeholder object and the synthetic source go |
| The window's QML | `zganda-shell` | Rewritten on the objects above |
| The command line's one exchange | `zganda-cli` | Rewritten |
| The tests' store filler | `zganda-shell`, behind `testing` | Made from the synthetic source's row maker |

`zganda-kit`, `zganda-app` and `zganda-models` gain nothing but what a measurement or a test
of this stage needs, and `zganda-models` one thing more: a delivery with no bound of its own,
for the root object (§5.9). `zganda-engine` loses its placeholder and holds nothing until stage 14;
the runtime stops depending on it until then.

### 5.2 The runtime and its handle

- **Starting** takes the store's directory and a shell (§5.5). It opens the store, takes its
  `Views` and one reader, starts the lookup thread, starts the core's thread, and sends the
  core the event "started". It returns the handle, or a typed error when the store cannot be
  opened or a thread cannot be started; nothing is left running after an error.
- **The handle** does three things, and a front end needs no other access to any part:

  | Call | What it does | May wait |
  | --- | --- | --- |
  | Send an event | Puts it in the core's inbox | Never |
  | Ask for rows of a message view | Passes the identifiers to the store's `Views::rows`; gives them back when the store has no room now | Never |
  | Stop | Ends every part in the order of §5.7 and returns once all have ended | Until they have |

- **The handle can be cloned for sending and asking;** stopping consumes the one value that
  owns the parts, so nothing can stop the runtime twice.
- **The error** is a closed enum with typed data: no data directory could be found; the store
  refused, with the store's own error; a thread could not be started. Only the two shells turn
  it into a line of text.
- **The directory is the caller's to name.** The two programs name the platform's data
  directory (§5.8, D1); a test names a temporary one.
- **A `testing` feature** (D8) adds two things no shipped build has: the handle gives the
  store's writer, so that a test commits while the runtime runs; and the runtime hands on what
  opens, fills and closes a store before it starts. It also hands on the store's own test
  hooks that a test of this stage needs, such as holding the views thread.

### 5.3 The core's thread and its inbox

- **One thread, `zganda-core`,** owns stage 9's driver, and so the model, the pending replies
  and the last view model. Nothing else touches them.
- **The inbox holds three things:** an event, a reply, and the word to stop. They are taken one
  at a time, in the order they were put.
- **For each event or reply** the thread calls the driver, routes the effects in order (§5.4),
  and then hands the shell the changes, if there are any. Effects go first, so that the shell
  has a view's outlet before it sees the change that names the view (§5.9).
- **No sender waits and no sender takes a lock another thread may hold.** The thread takes from
  the inbox without blocking in it and parks when it is empty; a sender puts its item and
  unparks the thread, as the store's views thread is woken. A receiver blocked inside a channel
  of the standard library makes each sender take the channel's waker lock, which §15 of the
  architecture forbids the GUI thread.
- **The inbox has no bound of its own. Each sender's traffic is bounded by what it is:**

  | Sender | Sends | Bounded by |
  | --- | --- | --- |
  | A shell, through the handle | Events of the user | The user's speed (§15 of the architecture) |
  | The lookup thread | Replies | The kit's bound on pending replies, `PENDING_MOST`: each reply answers one request in flight |
  | A view's outlet, on the views thread | "View failed", once | One for each opening: a view ends once, and the store bounds the open views |
  | The runtime | "Started", once; "stop", once | |

- **A sender that nothing bounds is not built here.** The first is the performer of a stream
  (an account's condition, stage 14). It takes one of a fixed number of permits before it sends
  and waits when none is free, and the core's thread gives the permit back when it takes the
  item. §7 records this for stage 14.
- **The core's thread waits for the store only:** for room in the views' queue when it opens a
  view, and for room in the lookup thread's queue. The second is bounded by the disk. The first
  can last as long as an item model's delivery is full, since a view whose outlet has no room
  holds the views thread (stage 8): a GUI thread that has fallen behind slows the core's thread
  through the store, and never the other way. Handing the shell its changes never waits (§5.9).
- **Once the front end has gone nothing of it can be waited for:** its outlets take and drop
  (§5.7).

### 5.4 The router

One `match` over `Effect` with no wildcard arm, so a variant added to the core's `Effect` stops
the build here until it is given an arm (P15).

| Effect | Performer | What happens |
| --- | --- | --- |
| Open a view | The store's views, with the shell's outlet | A second `match`, over the view's definition with no wildcard arm, asks the shell for the outlet of that kind (§5.5) and opens the view in the store under the core's identifier |
| Close a view | The store's views | The store closes it. The shell learns of it from the change that no longer names the view |
| List the accounts | The lookup thread | The request, with its identifier, is put in the thread's queue |
| Find a mailbox by role | The lookup thread | The same |

- **An opening the store refuses** comes back to the core as the event "view failed", with a
  code, through the inbox like any other.
- **An identifier already open** is a bug of the core, which takes identifiers from a counter
  and uses none twice (stage 9), and stops the program (P11).
- **A fault becomes a code in one function for each fault type,** each an exhaustive `match`:
  the store's `ViewFault` and `OpenError` into the core's `ViewFailure`, and the store's error
  of a read into `RequestFailure`. These are the functions §16 of the architecture asks of the
  runtime. The detail a code leaves out (SQLite's result code) is dropped until stage 12 logs
  it where it is handled (§6).

### 5.5 The shell's trait and the outlets

The trait a shell implements for what only a front end can do. It has two duties, and each
method is called on the core's thread and returns without waiting:

| Method | Called | The shell |
| --- | --- | --- |
| Take the changes | After an event or a reply whose view model differs | Passes them to where it shows them |
| Give the outlet of a message list, a mailbox list, a mailbox record, a message record or a count | Once for each view the core opens, before the store is asked | Returns where that view's items are to go |

- **An outlet** takes one item without waiting, or gives it back when it has no room now. It is
  the taking half of the store's sink. The runtime adds the other half: it wraps the outlet in
  a sink whose "ended" turns the fault into the event "view failed" for the core and tells the
  outlet nothing more, since a model needs no fault (stage 8, §5.3).
- **What an outlet takes is what the store's view sends,** typed by the kind of view: a list's
  diffs and rows, an eager list's diffs with their rows, a record's diff with its entity, a
  count's diff. The runtime hands these types on under its own name, so a shell depends on the
  runtime and the domain and not on the store.
- **An outlet whose consumer is gone** takes what it is offered and drops it, as stage 8 asks
  of a sink.
- **The first core has no effect that only a front end performs** other than showing a view. A
  file dialog and opening a link arrive with stage 12, as further methods of this trait and
  further arms of the router.
- **Three implementations exist after this stage:** the Qt shell's (§5.9), the command line's
  (§5.10) and a test's, which records what it is given.
- **The router is a function of an effect, the services and a shell,** so a unit test calls it
  with an effect the first core never makes, such as the opening of a record, without an app
  written for the test.

### 5.6 The lookup thread

- **One thread, `zganda-lookup`,** owned by the runtime, with one of the store's readers.
- **Its queue is bounded.** When it is full the core's thread waits, which the disk bounds.
- **For each request** it reads one snapshot, answers, and puts the reply in the core's inbox.
  A store error becomes the one code a request has.
- **The accounts** are read with the reader's existing page of identifiers, to the end.
- **An account's mailbox of a role** is a new read in the store: the first mailbox of that
  account with that role, in the order the mailbox list shows. It searches the index that
  orders an account's mailboxes and reads at most that account's rows, which a mailbox list
  bounds at 10,000. Its statement joins the test that holds every hot statement to a search.
  The schema does not change.
- **The thread ends** when its queue is closed, after the request it is reading.

### 5.7 Starting and stopping

| Order | Start | Stop |
| --- | --- | --- |
| 1 | The store is opened; its writer and views threads start | The front end ends: it sends no more, and it has dropped the receiving end of every outlet, so an outlet from then on takes and drops. The Qt program destroys its QML engine, and with it the root, the windows and their models, before it asks the runtime to stop |
| 2 | The lookup thread starts | The core's thread takes "stop", handles nothing after it, and ends |
| 3 | The core's thread starts | The lookup thread's queue closes; the thread ends |
| 4 | "Started" is sent | The store is closed: its views thread ends, then its writer commits and closes |

- **Stop waits for each thread in turn,** so that when it returns no thread of the runtime or
  the store is left. Events still in the inbox behind "stop" are dropped: a view model nobody
  shows needs no update, and a command, when commands exist, is already the store's once its
  request returned (§15 of the architecture).
- **An outlet may be offered an item while the parts stop.** It takes it or drops it; nothing
  waits for a front end that has gone.
- **The Qt program waits for stop for a bounded time** once its event loop has ended, as §15
  of the architecture says. Past the bound it writes one line and exits with a failure; every
  commit is already in the store's log.
- **The runtime reaches the store through a port of its own:** what the router asks of the
  views, what the lookup thread asks of a reader, and the store's closing. The store's types
  implement it. A unit test gives a stand-in that records each call, because the unit tests'
  scheduler runs only the runtime's own threads and channels: the store's are the standard
  library's in every build but the store's own unit tests (`docs/TESTING.md`, Schedule tests).
- **A test shows the order and that nothing is left,** on the stand-in, under every schedule
  the scheduler tries. A test with the real store and real threads shows the same order once,
  and by the threads' names that none is left.

### 5.8 The data directory

| System | Directory |
| --- | --- |
| Linux | `zganda` under an absolute `XDG_DATA_HOME`, else under `~/.local/share`. In a Flatpak sandbox that is `~/.var/app/<id>/data/zganda` |
| macOS | `~/Library/Application Support/zganda` |
| Windows | `zganda` under the user's local application data, as the system names it |

- **One function in the runtime returns it,** from `dirs`' local data directory and the
  program's name, or the typed error when the system names none. Both programs call it, so the
  window and the command line open the same store.
- **It is where a KDE program keeps its data:** Qt's `AppLocalDataLocation` with an application
  name and no organisation name, which is what `KAboutData` sets (the research).
- **The store creates it,** owner-only on Unix, as stage 7 built (ST-02).
- **A second program on the same directory is refused** by the store's lock, and the program
  says so in one line and stops. What a second invocation should do is stage 17's.

### 5.9 The Qt shell

**Three kinds of object,** all on the GUI thread, all written only by the function that applies
changes:

| Object | Holds | Methods QML may call |
| --- | --- | --- |
| The root, one for the program | The phase, as an enum QML can name; the model of windows | None |
| The model of windows | One row for each window of the view model, in the order of their identifiers; a role gives the window's object | None |
| A window, one for each row | Its tree model and its list model, constant; each pane's failure, as an enum | Select the mailbox at a row of the tree; close this window |

- **A method posts one event and returns.** Selecting takes the row, reads the mailbox's
  identifier from the tree model, which the GUI thread owns, and posts "mailbox selected" for
  this window. Closing posts "window closed".
- **A window the user closes hides at once.** QML accepts the close, as Qt expects, and calls
  the window's method; the row and the object go when the change that removes the window
  arrives. Accepting is what lets Qt end the event loop after the last window, which it decides
  only on an accepted close; a close that waited for the core would leave the program running
  with no window. What the last window's closing should do on each platform is stage 12's.
- **No identifier crosses into QML.** Which mailbox is selected reaches a delegate as a role of
  its row: the tree model compares the row's identifier with the pane's selected one, and a
  change of selection announces the two rows it touches.
- **Changes and outlets reach the GUI thread through one delivery,** in the order they were
  made: a channel and at most one queued call, which drains a slice and queues itself again,
  as stage 6's does. Unlike a model's, it has no bound of its own, for the inbox's reason: the
  core's thread makes at most one batch of changes and a few outlets for each item it takes
  from its inbox, and the inbox's senders are bounded (§5.3). So neither thread waits for the
  other here.
- **The program starts the runtime before it loads any QML,** so that a store that cannot be
  opened stops the program with one line and no window. What the core's thread sends before
  the root object exists waits in the delivery, and the root drains it when QML creates it.
- **Applying a change** is one exhaustive `match` over the core's `Change`:

  | Change | The shell |
  | --- | --- |
  | The phase | Sets the root's phase |
  | A window opened | Makes the window's object with its two models, attaches each pane that names a view, and inserts a row |
  | A window closed | Removes the row, then drops the object and whatever its panes were attached to |
  | A window's mailboxes pane | Attaches the tree model if the view is another; sets the pane's failure |
  | A window's selection | Sets the selected mailbox; attaches the list model if the view is another, or empties it when there is none; sets the pane's failure |

- **Attaching a model to a view.** When the shell is asked for a view's outlet it makes a
  delivery, returns the sending end as the outlet, and sends the receiving end to the GUI
  thread, where it is kept under the view's identifier. The change that names the view arrives
  after it (§5.3), and the model is then emptied and connected to that receiving end, and for a
  message list to the handle's request for rows under that view. Connecting drains once, since
  items may have arrived before the model was there to be woken.
- **A receiving end that no window names once a batch of changes is applied is dropped,** so
  nothing is kept for a view the core closed before it was shown.
- **The outlets of a record and of a count take and drop** in the Qt shell: the view model
  has no field that could name such a view until stages 19 and 23 add one, and those stages
  replace these two outlets (§5.12). The conversions for both kinds are written and tested
  now, on stage 6's objects.
- **A request for rows the store refuses is offered again.** The store's views share one
  queue, so another view's requests can fill it while this list receives nothing that would
  make it ask again, as it could rely on with one source. The list model offers the refused
  request again on a later turn of the event loop until it is taken, and waits for nothing.
- **The conversions** from what a view sends to what a model takes are one function for each
  kind, with no decision in them (stage 8, §5.3).
- **A row that cannot be read** is the content of that row: the model holds the fault in place
  of the entity, its roles give empty values, and a role says that the row is damaged, so a
  delegate can say so. The row type is the shell's own, so `zganda-models` does not change for
  it. A damaged mailbox is shown at the top level, since its parent cannot be read; its
  children stay under it.
- **Every other rule of §13 of the architecture holds as stage 6 built it:** the item models
  answer `data()` from their own cache, ask for rows and never wait.

### 5.10 The command line

It starts the runtime on the data directory with a shell of its own, waits a bounded time for
the phase to leave "starting", writes the phase and the number of windows as `name=value`
lines, stops the runtime and exits. Its outlets drop what they are offered. A failure to start
is one line on standard error and a failing status. It links no Qt. Stage 17 replaces the
exchange with the real commands.

### 5.11 What is removed

Each is gone from the tree on the stage's last commit, shown by a search (§14).

| What | Where |
| --- | --- |
| The placeholder core, its tests and its snapshot; the `insta` entry if nothing else uses it | `zganda-app` |
| The loop that runs the placeholder, and the call that starts the helper | `zganda-runtime` |
| The check that the helper is beside the program, and the functions that find it | `zganda-runtime`, `zganda-shell`, `zganda-cli` |
| `PlaceholderService`; the runtime's dependency on the engine | `zganda-engine`, `zganda-runtime` |
| The placeholder page, the `ZgandaShell` object's press and answers, and their tests | `zganda-shell` |
| `synthetic.rs`, `synthetic_views.rs`, the source's thread, and the page that starts them | `zganda-shell` |
| The placeholder exchange | `zganda-cli` |
| The words that call the runtime, the core and the command line placeholders | Their manifests and module comments, `README.md` |
| The row "Where the helper is found" | `docs/PLATFORMS.md` |

- **The helper's check goes with its one caller.** After this stage nothing starts
  `zganda-render` until stage 24 builds the parent's side, so a program that refused to start
  without it would be checking for something it never uses. The helper's own crate and its
  placeholder body stay, as the umbrella already gives them to stage 24.
- **The synthetic source's row maker is not removed: it moves** behind the shell's `testing`
  feature and fills the tests' stores (§5.13).

### 5.12 Delivered, or kept, without a user in the program yet

| Part | Its user until then | First user in the program |
| --- | --- | --- |
| The record object, and the route of a record view through the runtime and the shell | Stage 6's tests of the object; a test of this stage that opens a record view through the runtime | The reading pane (stage 23) |
| The count object, and the route of a count view | The same, for a count | Unread counts (stage 19) |
| The stream kind, `map_event` and `map_effect` of the kit | As stage 9 left them | Stages 14 and 28 |
| The event "window requested" | A test, through the handle | The action that asks for a window (stage 12) |
| The Qt shell's two outlets that take and drop, for a count and for a record | Nothing: they stand until a change can name such a view | Replaced in stages 19 and 23, which §7 records as theirs to remove |

The router's second `match` is exhaustive over the kinds of view, so the two routes exist
whether or not the first core opens them; the test is what keeps them true.

### 5.13 The tests' stores

- **A test fills a real store through the store's own writer,** which the runtime's `testing`
  feature hands on (D8). The rows come from the synthetic source's row maker, which builds
  entities with the domain's constructors, in several scripts and both directions, and uses
  nothing a shipped crate may not.
- **It lives behind the shell's `testing` feature,** with a QML type that test files create: it
  makes a store in a temporary directory, fills it with the accounts, mailboxes and messages
  asked for, starts a runtime on it, and gives the root object the tests bind to. It can commit
  further changes while a test watches: a keyword set on a message, messages added and removed,
  at a rate when asked.
- **A store of a million messages is made once** under `target/` and opened again by later
  runs, since filling one takes about half a minute in a release build (stage 7's record).
  Tests that change it change only what they can put back.
- **The runtime's and the command line's own tests** fill a store with the testkit's loader,
  which the tests of a crate named in `deny.toml` may use (D8).

### 5.14 The store on Windows

The platform module gains a form for Windows: it creates the directory and the two files with
the standard library alone and takes the same lock (`File::try_lock`, which is `LockFileEx`
there). It sets no access list. The Windows workflow builds, links and starts the program; no
test runs there yet. `docs/PLATFORMS.md` and the threat model say that on Windows the store's
privacy rests on its place under the user's profile until stage 62 (D6).

### 5.15 Measurements

Each is taken once, on the machines named, and recorded in `benchmarks/` with its machine.

| What | How | Where | Budget |
| --- | --- | --- | --- |
| The hop: from a method called on the GUI thread to its change applied on the GUI thread | 1,000 selections that alternate between two mailboxes, in the release test program; the median and the worst | The host and the Linux amd64 desktop | None; recorded |
| A switch of the message list between two mailboxes, one of a million messages | The window scenario of `just measure-lists`, at scale factors 1, 1.5 and 2, under the stall detector | The host and the Linux amd64 desktop | No frame longer than 16 ms |
| Rows asked for in one window while a list of a million messages opens in another | The same program, two windows; the time from the ask to the rows' arrival | The host and the Linux amd64 desktop | None; recorded beside stage 8's 46.8 ms |
| A `Changed` that covers a whole list of a million rows, in `zganda-models` | `just bench`: wall time on the host, instruction counts on `zganda-linux` | As `docs/TESTING.md` says for a benchmark record | None; recorded |

- **The 16 ms is the umbrella's.** If a switch exceeds it at any scale factor, the finding and
  the frame's profile go to the developer before anything is reshaped.
- **The million-row window scenarios of stage 6** (scrolling, flicking, jumping, memory) are run
  again on the store in place of the synthetic source, and their records replace stage 6's as
  the current ones. The architecture's §9 quotes figures from them.

### 5.16 Documents

- `ARCHITECTURE.md` and the umbrella, as §7.
- `docs/Async_And_Concurrency.md`: the runtime's threads and channels, each with its bound and
  what it does when full.
- `docs/TESTING.md`: the whole-core test, the tests' stores, this stage's tests in its tables,
  the planted failures in its log, and the records.
- `docs/DEPENDENCIES.md`: `dirs`, with the others judged and why each lost.
- `docs/PLATFORMS.md`: the data directory, the store's files on Windows, the helper's row
  removed.
- `docs/THREAT-MODEL.md`, `docs/STANDARDS.md`, `docs/REGISTER.md` and
  `docs/ANALYZER-CONFIG.md`, as §8, §10, §12 and §14 say.
- `README.md` and the crates' descriptions say what the program now does.

## 6. Survey, and what is adopted or written

Figures were read on 2027-01-01 from crates.io and the projects' repositories; the research
gives each source.

### Adopted here

| Library | Figures | For | Why this one |
| --- | --- | --- | --- |
| `dirs` 7.0.0 (2026-09-05), MIT or Apache-2.0 | 494.6 million downloads, 145.9 million in ninety days; 12,009 dependent crates; used by Tauri, just, Zed and eza; one owner; moved from GitHub to Codeberg | The base of the data directory, in `zganda-runtime` alone | It gives the local folder on Windows from the system's own interface. `etcetera` (175.3 million downloads, 295 dependent crates, two owners) gives only the roaming folder as data there. `directories` (95.1 million) builds a path per application that differs from Qt's on every system. By hand it is 25 lines that read an environment variable on Windows |

It adds three crates to the lock: `dirs`, `dirs-sys` and `option-ext` (MPL-2.0, which
`deny.toml` allows). Its first user adds: the edge in `deny.toml` that lets only the runtime
depend on it; its row in `docs/DEPENDENCIES.md`; a check of the lock for a second
`windows-sys`; and the trial build of §18.

### Decided in stage 1, and not yet used

`tracing`, `tracing-subscriber` and `error-stack` are decided for the runtime and the shells
(`docs/DEPENDENCIES.md`). None is used here: the stage handles no fault that a code does not
carry to the screen, and a sink without the user's way to see the log would be half of stage
12's work. A start-up failure is a typed error that each program prints as one line, as today.
§7 gives stage 12 the first log lines.

`shuttle` is used already by the runtime's unit tests and stays.

### Written here, and why no existing library serves

| What | Why |
| --- | --- |
| The inbox, the lookup thread's queue and the threads | The standard library's channels and threads, as `Async_And_Concurrency.md` decides; `crossbeam-channel`, `flume` and `parking_lot` are judged there and not used |
| The router and the shell's trait | The architecture's own design (§12); Crux's shell side is not used (§20 there) |
| The window objects and their properties | CXX-Qt's `#[qproperty]` and `#[qenum]` as they are. Nothing of our own is put on top (§4) |
| The windows, one for each row | Qt's `Instantiator` over a list model, and `Kirigami.ApplicationWindow`, as KDE's own libraries create further windows (the research) |

### Platforms not yet in the gate

| Added | Linux on amd64 | Windows |
| --- | --- | --- |
| `dirs` | As Linux on arm64: the same code path | Calls `SHGetKnownFolderPath` through `windows-sys`; no platform statement in its repository. The Windows workflow builds and starts the program, which is the first evidence |
| The store's Windows module | Not used | Built by the Windows workflow; not tested until stage 62 |

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed for the developer's approval with this SPEC (D7, rule 4), and made in place by the
PLAN.

| Where | Change |
| --- | --- |
| §6, rules the graph enforces | Gains: only `zganda-runtime` depends on `dirs` |
| §12, Routing, "A performer is a service or the shell" | Gains: the trait has two duties, to take the changes and to give each view the core opens the outlet its rows go to |
| §12, The view model, "The shell attaches an item model to that identifier through the runtime" | Becomes: the runtime asks the shell for the view's outlet when the core opens it, and the shell joins the outlet's other end to an item model when the change that names the view arrives |
| §13, Rust side, "one for each window or pane" | Gains: a root object holds the phase and a list model of the windows, from which QML creates each window; a pane's item model lives as long as its window and is attached to another view when the pane's view changes |
| §13, Rust side, new point | No identifier crosses into QML: a method takes a row, and what is selected reaches a delegate as a role |
| §15, the table | Gains a row: the lookup thread owns one read connection and may wait for the disk. The core's row gains: and room in the store's queues, which a GUI thread that has fallen behind can delay through a view's full outlet |
| §15, "Every channel is bounded" | "Whether that is one channel or two is decided by the stage that builds it" becomes: it is one channel with no bound of its own, which no sender waits on; each sender is bounded by what it is, and a sender nothing else bounds takes a permit first |
| §15, "Shutdown runs in a fixed order" | Gains the lookup thread, between the core and the engine |
| §16, "A fault becomes a code in one function" | Becomes: in one function for each fault type |
| §17, the paragraph before the table | Names the row this stage gave its evidence |
| §19, the list of measurements | The stage 10 entry gains the figures of §5.15 |
| §9, the memory figures | Replaced by those taken on the store (§5.15), if they differ |

In the umbrella:

| Where | Change |
| --- | --- |
| §6.10, Delivers | Gains: the lookup thread; the store's read of a mailbox by role; the data directory; the store's Windows form |
| §6.10, Removes | Gains: the check that the helper is beside the program, and the functions that find it |
| §6.12, Delivers | "Several windows over one core" becomes: the user's way to ask for another window, over the windows the shell already shows. Gains: the first log lines, each fault logged where it becomes a code, with the sinks |
| §6.14, Delivers | Gains: the permits a stream's performer takes before it sends to the core's inbox |
| §6.17, Removes | The command line's one exchange, which prints the phase |
| §6.19 and §6.23 | Each names the object it is the first to show: the count, the record. Each gains under Removes: the Qt shell's outlet that takes and drops, for its kind of view |
| §6.11, Delivers | The keyboard model gains: whether moving in the mailbox tree selects, which stage 10 answered for the time being with Enter and Space |
| §6.24, Delivers | "The parent's side, which starts the helper" gains: and finds it beside the program |
| §6.62, Delivers | Gains: an owner-only access list on the store's directory and files, and the store's tests |

**If a trial build of §18 contradicts this design** (an `Instantiator` cannot create Kirigami's
window from a model's row under `qmllint` and the QML compiler; an enum of a shell object is
not resolved by them; `dirs` fails the gate; the unit tests' scheduler cannot park a thread),
the finding goes to the developer before anything is built on it. The known fallbacks: a shim
file or a declaration of our own for the window; an integer property with named constants in
QML for the enum; the 25 lines by hand for the directory; a bounded wait in the test build
alone for the scheduler.

## 8. Standards

| Standard | Bears on | How it is met |
| --- | --- | --- |
| The XDG Base Directory Specification (freedesktop.org) | The data directory on Linux | Through `dirs`: an absolute `XDG_DATA_HOME`, else `~/.local/share`; a relative value is ignored, as the specification requires |
| Flatpak's conventions for an application's data | The same, in the sandbox | `XDG_DATA_HOME` is set by Flatpak, and the rule above follows it |
| Apple's File System Programming Guide, the Application Support directory | macOS | Through `dirs` |
| Windows' Known Folders, `FOLDERID_LocalAppData` | Windows | Through `dirs` |

None is an RFC or a Unicode report, so none is in `references/ref-standards/`; each enters
`docs/STANDARDS.md` with its address.

## 9. Interface

The window carries no design: stage 11 decides how zganda looks and stage 12 builds the frame.
What this stage shows exists to show that the store reaches the screen.

```text
 Ready: one window for each window of the core          No account, or start-up failed
┌──────────────────────────────────────────────┐      ┌──────────────────────────────────┐
│ File                                         │      │ File                             │
├──────────────┬───────────────────────────────┤      ├──────────────────────────────────┤
│ ▸ Inbox   12 │ Sender            Subject   ● │      │                                  │
│   Archive    │ Sender            Subject     │      │           No account             │
│   Drafts     │ ░░░░░░░░░░░░ (not yet loaded) │      │   zganda has no account yet.     │
│   Sent       │ Sender            Subject     │      │                                  │
│   ▸ Lists    │ …                             │      │                                  │
└──────────────┴───────────────────────────────┘      └──────────────────────────────────┘
  a pane whose view failed shows a message in place of its rows
```

| Part | Component |
| --- | --- |
| Each window | `Kirigami.ApplicationWindow`, created by Qt's `Instantiator` from the model of windows |
| The window shown while the phase is not "ready" | `Kirigami.ApplicationWindow` with `Kirigami.PlaceholderMessage` |
| A pane that failed | `Kirigami.PlaceholderMessage` in place of the list |
| The tree and the list | Stage 6's `ListView`s and delegates, unchanged but for the selected role and the damaged role |

- **Words.** Every string goes through KI18n, as today. The shell owns the words for the
  phases and for each failure code; the core gave codes (rule 9).
- **Keyboard.** Stage 6's keys stay: the arrows, Home, End and the page keys move the cursor.
  Enter, Return and Space select the mailbox under the cursor, as a click does (D9). The
  cursor and the selection are shown apart.
- **Accessibility evidence.** Stage 6's accessibility test runs on the new window: every row
  has a name and a role, the selected mailbox is announced as selected and the row under the
  cursor as focused, and the message shown for a phase or a failed pane is readable. No gap is
  expected; one found goes to the developer first (rule 20).
- **Languages.** The rows keep stage 6's scripts and both directions, since the tests' stores
  are filled by the same row maker. The new strings are short sentences with no layout of
  their own.
- **Not here:** menus beyond the one that exists, shortcuts, the macOS menu bar, light and
  dark, the pseudo-locale tests. Stage 12.

## 10. Threats

The six questions of `docs/THREAT-MODEL.md` §10:

- **Connect.** Nothing new. No outbound connection is added (LG-08).
- **Secret.** Nothing new.
- **Show.** The window shows what the store holds, which only tests fill; the texts of a row
  stay plain text, as stage 6 showed with a subject that is HTML. A failure is shown as the
  shell's words for a code, never as a store error's text (LG-05).
- **File.** The program creates its first file outside a test: the store, in the data
  directory. On Unix the store makes the directory and files owner-only (ST-02). On Windows it
  sets no access list, and the files inherit the profile's (D6); the threat model records this
  beside ST-02 until stage 62. The directory's place comes from `HOME` and `XDG_DATA_HOME`,
  which belong to the same user the program runs as.
- **Parse.** Nothing new. No input is decoded: an event is built by our own code from a row
  number, which the tree model bounds.
- **Log.** Nothing is logged (§6). LG-07 is this stage's: a review shows that the release build
  holds no QML debugger and no console subscriber, by the build's definitions and by starting
  the release program with the debugger's argument.
- **LI-06.** The new QML names no address and opens no file; stage 0's test that a remote
  address in QML fails runs on it unchanged.

One addition is proposed: the note on Windows beside ST-02.

## 11. Rule conflicts foreseen, for the developer

None is certain. In each the agent stops and reports (rule 2):

| Where | What may happen | What would be asked |
| --- | --- | --- |
| The new bridges | Style lints fire in the code CXX-Qt generates | Nothing: the standing grant for generated code, with each lint named in `docs/ANALYZER-CONFIG.md` |
| A shell object's enum | CXX's shared enum is a struct with constants; a `match` on it needs a wildcard arm, which the workspace's lints refuse | Nothing: the shell converts into it from the core's enum, exhaustively, and never matches on it |
| The window objects, owned by Rust and named by a model's role | A raw pointer crosses to Qt, in the shell's `unsafe` | Nothing: the shell is one of the two crates that may hold `unsafe`; each block states why the pointer is live |
| The core's thread parking | The unit tests' scheduler may not model `park` | Nothing, unless the trial of §18 fails; then the fallback of §7 |
| The stops of the router | The lints allow `expect` and `unreachable!` with a reason, and refuse `panic!` and `unwrap` | Nothing: each stop states an invariant |
| The test programs' time limits | A test that fills a store may pass the fast group's limit | Nothing: it is cut until it fits, or it is a slow test (§15) |
| `deny.toml` | Three lists change: `dirs` may be a dependency of the runtime alone (D2); the runtime and the command line join the crates whose tests may use the testkit (D8); the engine leaves the runtime's dependencies until stage 14 | Granted with D2 and D8; the third removes an edge |
| The recipes' feature list | `just` names the runtime's `testing` feature beside the shell's and the store's | Nothing: D8 |

## 12. Register

- **No new entry is expected.** The stage uses CXX-Qt's properties, enums and threading and
  Qt's `Instantiator` as documented.
- **A shim file is added only if the trial of §18 shows one is needed** for the windows, and
  then it is put to the developer first.
- **No pin moves,** so no entry is retested for that reason. The entry on the scene graph's
  float grid is measured again by the scenarios of §5.15, since they run on another source.

## 13. Platforms

| What differs | macOS | Linux | Linux on amd64 and Windows, on paper |
| --- | --- | --- | --- |
| Where the store is | `~/Library/Application Support/zganda` | Under `XDG_DATA_HOME` or `~/.local/share`; in the sandbox, under `~/.var/app/<id>/data` | amd64 as Linux. Windows: under the local application data folder |
| Who may read the store's files | The owner, by mode | The same | Windows: whoever the profile's access list admits, until stage 62 |
| The hop between the GUI thread and the core's thread | Measured | Measured on the amd64 desktop | Windows: stage 62 |
| What the program does when its last window closes | Qt's default | Qt's default | Stage 12 decides for each |

## 14. Evidence that closes the stage

| Closes when (§6.10 of the umbrella) | Shown by |
| --- | --- |
| A whole-core test drives the handle with no Qt present | The whole-core test below, in `zganda-runtime`, which links no Qt; the command line's test |
| A commit in the store repaints one row of the list on screen | The repaint test below |
| An effect added without a performer fails the build | The plant below |
| A property set to an equal value emits no signal | The signal test below |
| Start-up and shutdown leave no thread behind, in the order §15 fixes | The order tests below |

**The tests.**

| Test | Crate | What it shows |
| --- | --- | --- |
| The whole core | runtime | On a filled store, with a shell that records: start-up reaches "ready" and a window; the window's two views send their rows; a second window is asked for and opens; a mailbox is selected and the old view closes; a commit through the writer arrives as a diff in the one view it touches; a window closes; stop returns |
| Each fault becomes its code | runtime | Every variant of the store's view fault, opening error and read error, against the code it gives |
| The route of every kind of view | runtime | The router, given the opening of each kind of view, asks the shell for that kind's outlet and opens the view with it (D5) |
| An empty store, and a store that cannot be opened | runtime | The phase "no account"; the typed error, and nothing left running |
| The order | runtime | On the stand-in for the store, under the unit tests' scheduler: every start and stop ends with no thread left and the calls in the order of §5.7, whatever is in flight. With the real store and real threads, once, by the threads' names |
| Stop with a front end gone | runtime | With every outlet's other end dropped while views still send, stop returns |
| A sender never waits | runtime | A send and a request for rows return while the core's thread is held |
| The mailbox of a role | store | The first in display order; none; another account's is not found; the statement searches |
| The command line | cli | On an empty data directory it prints "no account"; on a filled one "ready" and one window; on a directory it cannot open, one line and a failing status |
| The repaint | shell | A keyword set on a message on show: the list model announces that row and no other, and the delegate shows it read |
| The signals | shell | A change list applied twice emits each signal once; a pane's failure set to the value it has emits none |
| The windows | shell | A second window appears for a second row and shows its own lists; closing one leaves the other's lists and selection as they were |
| A switch | shell | Selecting another mailbox empties the list and fills it from the new view; rows asked for under the old view do not appear |
| A refused request | shell | With the views thread held and its queue full, a list's request is refused; once the thread is let go the rows arrive with no further scroll |
| The keys | shell | An arrow moves the cursor and selects nothing; Enter and Space select the row under it |
| The record and the count | shell | What a record view and a count view send, converted, drive stage 6's two objects |
| A failed pane | shell | A view that ends with a fault shows the pane's message, and the other pane goes on |
| Qt's contract | shell | Qt's model tester on the model of windows, and again on the two item models fed by the store |
| The GUI thread never waits | shell | The stall detector, through every test above and the million-row scenarios on the store |
| Accessibility | shell | §9 |

**The planted failures** (rule 5), each on the stage's last commit and logged in
`docs/TESTING.md` or `docs/ANALYZER-CONFIG.md`:

| Gate | Plant | Must fail |
| --- | --- | --- |
| Every effect has a performer | A variant added to `Effect` | The build, at the router |
| Every kind of view has an outlet | A variant added to the view definitions | The build, at the router's second `match` |
| The repaint | The conversion of a list's diff drops a `Changed` | The repaint test |
| The signals | A window's property written without the comparison | The signal test |
| The order | The store closed before the core's thread has ended | The order test |
| A refused request | The model does not offer a refused request again | The refused-request test |
| A sender never waits | The inbox made a bounded channel that waits | The sender test |
| The stall detector on the store | A 20 ms sleep in the function that applies changes | The million-row scenario |
| The dependency rules | The shell depends on the store; the command line depends on `dirs` | `just deny`, each |

**What is removed is shown gone** by a search of the tree for each row of §5.11, on the last
commit, recorded in the pull request.

**What is recorded,** in `benchmarks/` and `docs/TESTING.md`: the four measurements of §5.15
with their machines; the number of tests added to each group and their wall time.

## 15. Slow tests

| Slow | What the fast group covers in its place |
| --- | --- |
| Every test that opens a window or a QML engine: the repaint, the signals, the windows, a switch, a refused request, the keys, a failed pane, accessibility | The whole-core test, which shows the same diffs arriving at a recording shell with no Qt; Qt's model tester on each model, which needs no window |
| The million-row scenarios and the measurements | The same scenarios over a store of a few thousand rows, without a time budget |
| The command line's test, which starts a program | The runtime's tests of an empty store and of one that cannot be opened |
| The whole-core test over generated sequences at 10,000 cases | The same at 256, and the one written sequence |

## 16. Test servers

None. The stage reaches no server.

## 17. What the stage needs from the developer

- Approval of this SPEC, with the changes to the architecture and the umbrella of §7.
- `dirs` is approved (D2); no other dependency is proposed.
- A decision under §7's last paragraph, §5.15 or §11, only if one comes true.
- A look at the window on the host, once it shows a store (rule 16); the measurements of
  §5.15 on the Linux amd64 desktop, by the session there.
- One run of the Windows workflow on the branch, on request.
- At the stage's end, the closing series on the Linux amd64 desktop, and the word to push.

## 18. Left to the PLAN

- The order of tasks. Four trial builds come first, since each can change this design: `dirs`
  under the whole gate; an `Instantiator` creating Kirigami's window from a row whose role is
  a shell object, under `qmllint` and the QML compiler, with a row removed while its window is
  open; an enum of a shell object named from QML; and a thread that parks under the unit
  tests' scheduler.
- The names of every module, type, trait and function.
- The bound of the lookup thread's queue and of the root's delivery, each with its reason, and
  how long the Qt program waits for stop.
- How the program hands the started runtime to the root object QML creates, and how a test's
  QML type does the same with its own.
- How the tree model announces a change of selection, and the names of the two new roles.
- The exact sentences shown for each phase and failure code.
- How the store of a million messages under `target/` is named, found current and rebuilt.
- How the two-window measurement times an ask to its arrival.
- Which of stage 6's Qt Quick tests are kept as they are, which are rewritten on a store, and
  which tested only the synthetic source and go with it.
- Whether the handle's two never-waiting calls are one type that can be cloned, apart from the
  value that stops.
- The port over the store: its traits and what the stand-in records.
- What the runtime's `testing` feature hands on, by name.
- How a refused request is offered again: a call queued to the model, or another means, as
  long as the GUI thread never waits and the retry ends when the request is taken.
- Whether the delivery with no bound is a second constructor of stage 6's or a type of its
  own.
