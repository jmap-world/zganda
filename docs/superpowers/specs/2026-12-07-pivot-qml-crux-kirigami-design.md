# The pivot: QML, a core in Crux's shape, and Kirigami

**Status:** approved by the project owner on 2026-12-07. Nothing here is built.
It changes `ARCHITECTURE.md`; §16 lists the changes section by section. Crate, type and file
names are provisional.

**Supersedes:** `docs/superpowers/specs/2026-12-07-umbrella-design.md`,
`docs/superpowers/specs/2026-12-07-stage-00-foundation-design.md` and
`docs/superpowers/plans/2026-12-07-stage-00-foundation.md`. They stay on disk, unread by any
later work, until the owner says to remove them.

**Evidence:** the research reports in `docs/superpowers/research/pivot/`: `crux.md`,
`kirigami.md`, `kirigami-verdict.md`, `cxx-qt-qml.md`, `qtquick-invariants.md`,
`html-rendering.md` and `spike-kde.md`. Each marks what was read, what was built and what was
only recalled. Only `spike-kde.md` reports a build, on one Mac. Where this document rests on
something nobody has run, it says so.

## 1. Intent

zganda is a desktop mail client. `ARCHITECTURE.md`, approved on 2026-12-06, gave it a Rust core
under a C++ Qt Widgets interface. The owner has changed four things, and this document designs
the change:

1. **The interface is QML.** No widget code, and no C++ written by the project except in one
   small, bounded crate (§10).
2. **The application has Crux's shape** [Crux]: a pure core that turns events into effects and
   a view model, and a shell that shows the view model and performs effects. The project writes
   its own small core in that shape and does not depend on Crux (§6).
3. **The interface is built on Kirigami** and the KDE stack around it, and follows the KDE Human
   Interface Guidelines (§8).
4. **HTML mail is drawn by Blitz,** a Rust engine with no script interpreter (§11).

The owner's reasons, in the owner's words where quoted:

- One language to maintain: Rust, plus declarative QML.
- Phones or tablets later, with the choice between the same shell and native shells left open.
- Crux's discipline: a documented structure in place of a loop that only borrowed its words.
- Kirigami's ready-made parts and its written guidelines.
- "QML is clearly the future of Qt, all new effort is going into it."

What does not change: the local store is the one truth, the interface reads it through live
views and changes it only by commands, and everything below the session (§7 to §11 of
`ARCHITECTURE.md`) stands as approved. Its other sections stand except where §16 here lists a
change.

## 2. Goals, non-goals and anti-goals

**Goals.** Those of `ARCHITECTURE.md` §2, with three amended:

- *Was:* "an interface that follows current practice on each desktop". *Now:* an interface that
  follows the KDE Human Interface Guidelines on every desktop, with the Breeze look, and uses
  the platform's own facilities wherever the KDE stack provides them. The owner accepts Breeze
  everywhere "for now. we can customise later".
- *Was:* "that everyone can operate". *Now:* accessible as far as Qt Quick supports, and no
  further (§14.3). The owner's rule: "accessible, as well as qt quick/qml supports, not beyond
  it".
- *Was:* "idiomatic in each language, so that Rust reads as Rust and Qt as Qt". *Now:* Rust
  reads as Rust and QML as QML, and a Kirigami application is written as KDE writes one.

**Non-goals.** Depending on the Crux crates. Building a Swift or Kotlin shell. A native look on
Windows or macOS. Closing gaps in Qt Quick, Kirigami or Blitz with code of our own. Writing the
new staged construction plan: that is separate work, after this document.

**Anti-goals,** in addition to those of `ARCHITECTURE.md` §2 (which stand, with "widget" read as
"QML item"):

- QML decides something about mail, or holds a fact about mail the store does not.
- The QML engine, or the HTML engine, reaches the network.
- A panic in the HTML engine ends the program.
- C++ of ours appears outside the shim crate, or logic appears inside it.
- The core, or anything it names, could not be handed to a shell written in another language.
- A lint is off because nobody considered it.

## 3. Decisions

"Owner" marks what the owner decided in the conversation of 2026-12-07. "Accepted" marks a
proposal the owner saw and accepted. "Proposed" marks a call of this document that the owner
first saw listed with the document and approved with it; like the proposed defaults of
`ARCHITECTURE.md`, each remains open to challenge.

| # | Decision | Settled by |
| --- | --- | --- |
| D1 | Rust and CXX-Qt stay. The interface is QML only | Owner |
| D2 | The project's own core in Crux's shape, not the Crux crates and not a fork | Owner |
| D3 | Mobile later: build the QML shell, keep a native shell possible, build nothing for it | Owner |
| D4 | Kirigami as the full KDE stack: Kirigami, Kirigami Addons, the `org.kde.desktop` style with Breeze, and the KDE Frameworks they need | Owner |
| D5 | Breeze on every platform for now | Owner |
| D6 | Windows on ARM waits until KDE's tooling or our own source build covers it | Owner |
| D7 | Generated C++ and Rust-side declarations of existing C++ are allowed; what Rust cannot reach goes in one small shim crate | Owner |
| D8 | HTML mail is drawn by Blitz from the start, with its gaps accepted | Owner |
| D9 | Accessibility reaches as far as Qt Quick supports. A gap in the toolkit is accepted and recorded | Owner |
| D10 | A Clippy `restriction` lint is on unless it has a stated reason to be off (§13.1) | Owner |
| D11 | The core holds session state only; the store and engine are reached only through routed effects; the message list is fed by live views that bypass the view model; the command line is a second shell | Accepted |
| D12 | QML holds no logic and has no network; our QML is compiled into the binary | Accepted |
| D13 | `qmllint`, `qmlformat` and Qt Quick Test replace the C++ analysers. Cargo builds all of our code | Accepted |
| D14 | Departures from the KDE guidelines are recorded, not hidden | Accepted |
| D15 | Blitz runs in a helper process of ours | Accepted |
| D16 | KDE's translation system (KI18n) is used for every string, not Qt's | Proposed |
| D17 | Qt's version follows the window KDE Frameworks supports, not a fixed floor | Proposed |
| D18 | The KDE libraries are built from pinned release tarballs on every platform | Proposed |
| D19 | The shim crate holds only subclasses Qt demands, each with its reason, and no logic | Proposed |
| D20 | No mail content enters the core's model: it holds identifiers and names of views | Proposed |
| D21 | The view model is produced after every update and compared; there is no separate "render" effect | Proposed |
| D22 | Commands are data, with no executor in the core; multi-step flows are states in the model | Accepted |
| D23 | Accepted gaps, guideline departures and shim files are kept in one register (§15) | Proposed |
| D24 | KDE functions needed at start-up are declared from Rust by us until KDE's Rust bindings build unpatched off Linux (§12.1) | Proposed |

## 4. Approaches considered

**The core.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Our own core in Crux's shape | A small crate, no dependency. We own threading, Tokio and large lists. A native shell later needs a bridge we write, or a port to Crux that matching names keeps mechanical. | Chosen (D2) |
| Depend on `crux_core` 0.20 | Its bridge and type generation come free later. Four breaking releases in 2026 and another planned; one committer wrote 285 of the last 300 commits; open bugs in its executor and its streams; its executor "will appear to somewhat work" beside Tokio; nothing for large lists, so the message list sits outside it anyway. | Rejected |
| Fork Crux | Keeps its generators. We would maintain all of its machinery alone. | Rejected |

**Kirigami.** The research found no reason against Kirigami itself. The question was how much of
the KDE stack to take.

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Full KDE stack | The route KDE's own applications ship off Linux, so the one other people test. Breeze look, Addons' forms and settings pages. About 15 libraries to build; Qt Widgets is linked for the style; KDE's Rust bindings are version 0.1.0; KDE's build tool has no Windows on ARM. | Chosen (D4) |
| Kirigami alone over a Qt style | One small build; all six platforms. Not Breeze, no Addons, and a combination nobody upstream tests: Kirigami's fallback theme hard-codes light colours for warnings. | Rejected |
| No Kirigami | Exact Qt behaviour. Loses the window frame, the units, the guidelines and the mobile path. | Rejected |

An independent review (`kirigami-verdict.md`) judged the full stack wrong for this project, at
about 90 % confidence, on four grounds: KDE's tooling has no Windows on ARM; the libraries must
be built by Craft or by hand; KDE's Rust bindings are too young for the start-up path; and the
result looks like Plasma on Windows and macOS. It recommended Kirigami alone, at about 60 %
confidence over no Kirigami. The owner chose the full stack with all four grounds and that
confidence stated, and confirmed the choice. The look and the Windows on ARM wait are accepted
(D5, D6). The other two are costs this design carries: §12 builds the libraries from source,
and §8.1 states what replaces the bindings where they fall short. Both are unproven until
built (§17).

**The message list.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Live views beside the view model | The view model names a view; rows and diffs go from the store to the item model. Scrolling never passes through the core, and Qt receives exact insert, move and remove signals. Not everything on screen comes from the view model. | Chosen (D11) |
| A window of rows in the core's model | Closest to Crux: everything on screen is in the view model. Every scroll passes through `update`, and the shell has to guess row moves by comparing windows. | Rejected |

**HTML mail.**

| Approach | Trade-off | Verdict |
| --- | --- | --- |
| Blitz | Rust, no script interpreter, reaches the network only through a provider we supply. Beta (0.3.0-beta.6): quirks mode is not applied, tables are emulated, no find, no print, partial right-to-left, nothing for screen readers, and it can panic. | Chosen (D8) |
| Qt WebEngine | KMail's route, complete today. Chromium: hundreds of megabytes, security fixes arrive late, a Windows on ARM build is unverified. | Rejected for now |
| Servo | Script cannot be compiled out; five high-severity advisories in November 2026; no sandbox on ARM or Windows. | Rejected |
| Decide at the reading-pane stage by a measured comparison | Postpones the choice to when Blitz is older. | Offered, declined |

**The C++ rule.** Never a C++ file; or no Rust-side declarations either; or one shim crate. The
owner chose the shim crate (D7): it unblocks what CXX-Qt cannot yet express (§10) at the price
of a little C++ to keep.

## 5. Shape

```
           events                              effects
 QML ────────────▶ shell objects ──▶ core ───────────────▶ router ──▶ services (store, engine)
  ▲                 (CXX-Qt)      (pure update)                 └───▶ shell (dialogs, links, tray)
  │ Qt notifications     ▲             │ view
  │                      └── changed fields of the view model
  └── item models ◀── diffs ◀── live views ◀── change sets ── store
```

| Word | Meaning here | In `ARCHITECTURE.md` it was |
| --- | --- | --- |
| Core | The pure application: `Event`, `Model`, `ViewModel`, `Effect`, `update`, `view` | Session |
| Kit | The small generic crate that gives the core its shape and runs it | Part of Runtime |
| Shell | What shows the view model, sends events and performs the effects only a front end can | Bridge and Interface |
| Services | The store, the engine and the backends: Rust that performs I/O | Store, Engine, Backends |
| Runtime | Composition: the core's thread, the router, starting and stopping the services | Runtime |
| Effect | A typed request leaving the core, of one of three kinds (§6.2) | Effect |
| Router | The one place that decides whether a service or the shell performs an effect | Effect interpretation |

The two paths of `ARCHITECTURE.md` §4 remain and still never merge. The read path runs from the
store through live views to QML. The write path runs from QML through the core to the store.
The walk-through of marking a message read holds as written, with "widget" read as "QML item"
and "session loop" as "core".

Crux says the shell performs every effect. Here the services perform most of them, and they are
Rust. Crux provides for that as an exception: since 0.19 its effect router can send an effect
to "Rust code running alongside the core", and the core "doesn't know which lane handles them"
[Crux]. Here the exception is the normal case, and the core is equally ignorant (§6.3).

## 6. The kit and the core

### 6.1 The trait

```rust
pub trait App {
    type Event;
    type Model;
    type ViewModel;
    type Effect;

    fn update(&self, event: Self::Event, model: &mut Self::Model)
        -> Command<Self::Effect, Self::Event>;
    fn view(&self, model: &Self::Model) -> Self::ViewModel;
}
```

This is Crux's `App`, name for name. `update` is the only place the model changes. It performs
no I/O, reads no clock and starts nothing. `view` is a pure projection.

### 6.2 Effects, operations and commands

- **An effect is a value naming one operation.** `Effect` is a closed `enum` with one variant
  for each operation type.
- **An operation has one of Crux's three kinds:**

  | Kind | Reply | Example |
  | --- | --- | --- |
  | Notify | None | Open a link; close a view |
  | Request | Exactly one | Submit a command to the store; ask for a file name |
  | Stream | Any number, until closed | An account's condition; a timer that repeats |

- **A `Command` is data:** the effects `update` asks for, and for each request or stream the
  event its reply becomes. There is no executor, no future and no task inside the kit (D22).
  The kit keeps each pending reply's mapping under an identifier; what leaves the core is the
  identifier and the operation, and what returns is the identifier and the output.
- **A flow of several steps is written as states in the model.** One step's reply is an event;
  `update` moves the state on and asks for the next step. Crux's free-form `async` blocks are
  the one thing given up, deliberately: the result is deterministic, and the class of executor
  faults Crux has open cannot occur.
- **A stream ends explicitly, from either side.** The core closes it with a notify; the
  performer ends it with a final reply. Neither side is left guessing, which Crux's are today.
- **Everything that crosses the core's edge is plain, owned data:** events, operations, outputs
  and the view model hold no closure, channel, lock, handle or Qt type. The kit asks for
  `Clone + PartialEq + Debug + Send + 'static` on them, which a closure or a lock cannot meet.
  That is the discipline D3 costs. No wire format is chosen and no serialiser is derived: a
  value that crosses a process edge is input, and input is parsed (P4), which is the future
  bridge's work.
- **Composition is Crux's:** a child core's events and effects are wrapped by its parent, with
  `map_event` and `map_effect` on the child's command.

### 6.3 Routing

- **The router is one exhaustive `match` over `Effect`,** in the runtime. Adding an effect
  breaks the build there until it is given a performer (P15).
- **A performer is a service or the shell.** The core cannot tell which. A shell implements one
  trait for the effects only a front end can perform; the Qt shell and the command line each
  have an implementation.
- **Tokio lives in the engine,** as before. A performer replies by sending the kit an
  identifier and an output from whatever thread it runs on.

### 6.4 The view model

- **`view` runs after every `update`, and the result is compared with the last** (D21). Only
  fields that differ are forwarded to the shell. There is no "render" effect to forget.
- **The view model names live views; it never carries their rows** (D11, D20). The core opens a
  view with a notify naming an identifier and a definition, and closes it the same way. The
  view model carries the identifier. The shell attaches an item model to that identifier
  through the runtime.
- **The model holds identifiers, never content.** The selected messages are identifiers. An
  unread count is mail, so it is an aggregate view the shell shows directly, not a number in
  the model. `ARCHITECTURE.md` §12 said "It holds no mail"; this is that rule, kept.

### 6.5 Threads

- **One thread owns the core.** It takes events and replies from one inbox, in order, and calls
  `update` and `view`. Nothing else touches the model, so there is no lock to document.
- **The same events and replies, in the same order, give the same model, effects and view
  models.** This is the property the tests rely on.
- The thread table of `ARCHITECTURE.md` §15 stands, with "Session" read as "Core".

### 6.6 Where ours differs from Crux

| Matter | Crux 0.20 | Ours |
| --- | --- | --- |
| Threads | Locks inside the core; safety from any thread is not documented | One owner thread and an inbox |
| Async | Its own executor in the core, driven by the shell | None in the core; Tokio in the engine |
| Rendering | An explicit `Render` effect, then the whole view model | `view` after every update, compared, changed fields only |
| Large lists | Nothing | Live views named by the view model |
| Effects done in Rust | Effect router, as an exception | The router, the normal case |
| Stream end | The performer is not told | Explicit both ways |
| Foreign shells | Bridge and generated types | Not built; plain data kept so one can be |
| `async` in commands | Yes | No; states in the model |
| Macros | `#[effect]` generates the enum and test helpers | Written by hand unless that proves heavy |

Crux's names are used wherever the thing is the same: app, core, shell, event, model, view
model, effect, operation, command, request, stream, notify, resolve.

### 6.7 Testing

Crux's way: call `update` with a model and an event, assert on the command's effects, resolve
each by hand, and feed the resulting event back. No mock, no thread, no clock. A service is
tested as before, against fakes (`ARCHITECTURE.md` §17).

## 7. Crates

| Crate | Holds | Depends on | Effects |
| --- | --- | --- | --- |
| `zganda-domain` | As before | nothing of ours | None |
| `zganda-kit` | `App`, `Command`, the operation kinds, pending replies, test helpers | nothing of ours | None |
| `zganda-app` | The core: `Event`, `Model`, `ViewModel`, `Effect`, `update`, `view` | kit, domain | None |
| `zganda-store`, `zganda-backend`, `zganda-imap`, `zganda-smtp`, `zganda-jmap`, `zganda-engine` | As before | as before | as before |
| `zganda-runtime` | Composition, the core's thread, the router, the handle a shell holds | all of the above | Threads |
| `zganda-shell` | `main`, the Qt objects and item models through CXX-Qt, the QML | runtime, app, domain, shim | Qt |
| `zganda-shim` | The C++ Qt demands and Rust cannot write (§10) | nothing of ours | Qt |
| `zganda-cli` | The command-line shell and the headless mode | runtime, app, domain | Terminal |
| `zganda-render` | The helper process that draws HTML with Blitz (§11) | domain | None beyond its pipe |

Rules the graph enforces, replacing those of `ARCHITECTURE.md` §6 that named the bridge:

- **Only `zganda-shell` and `zganda-shim` depend on CXX-Qt or Qt.** `unsafe` appears only in
  those two. Every other crate forbids it.
- **Only `zganda-shim` holds a C++ file.**
- **`zganda-kit` and `zganda-app` depend on nothing effectful,** under the same ban on the
  standard library's file, network, clock, thread and environment APIs as `zganda-domain`.
- **`zganda-kit` knows nothing of mail.** It does not depend on `zganda-domain`.
- **`zganda-cli` links no Qt,** and uses the same runtime handle as the Qt shell. It is the
  standing proof that the core and the services need no Qt.
- **Only `zganda-render` depends on Blitz,** and it depends on no service.
- The other rules of §6 stand: the engine names no protocol, no protocol crate touches the
  store, and the runtime is the only composition root.

## 8. The shell

### 8.1 Rust side

- **Shell objects are Rust `QObject`s declared through CXX-Qt:** one for each window or pane,
  with properties written only from view-model differences and invokable methods that post one
  event and return. They hold no logic. This is `ARCHITECTURE.md` §13, kept.
- **Item models replay live-view diffs** between Qt's begin and end calls and answer `data()`
  from a row cache, never waiting. Also §13, kept. Two additions from the research on Qt Quick:
  an item model never emits `layoutChanged` (Qt Quick treats an unhinted one as a full reset),
  and it emits a reset only where the law of views allows one.
- **`main` is Rust.** Before any QML loads it does what KDE's own applications do off Plasma:
  initialises the icon theme, creates a `QApplication`, sets the Breeze style and the
  `org.kde.desktop` Qt Quick style, starts the colour-scheme manager, installs the translation
  context, and installs the network factory of §8.3. It then checks that the style it asked
  for is in force, and stops if not (§12.1). Each KDE function this needs is declared in Rust
  against KDE's header (D24); the spike built three such declarations and they worked. KDE's
  own Rust bindings (`cxx-kde-frameworks`, version 0.1.0, tested on Linux only) replace ours
  when they build unpatched on every platform. A declaration is proven only when it is built
  (§17), and a function that cannot be reached that way becomes a shim entry.
- **Qt Widgets is linked and never used by us.** The desktop style paints through a `QStyle`,
  which needs a `QApplication`. No widget is created by our code.

### 8.2 QML

- **QML lays out, binds and forwards intent.** It holds no fact about mail and makes no
  decision about mail. JavaScript is limited to bindings and handlers of a few lines; anything
  longer is an event to the core.
- **State stays in QML only when nothing outside that item needs it:** scroll position, focus,
  the cursor, text half typed (`ARCHITECTURE.md` §12).
- **Kirigami is used the way KDE uses it.** A component Kirigami provides is used before one
  from Addons, and one from Addons before one of our own. The window is a
  `Kirigami.ApplicationWindow`; pages, actions, toolbars, dialogs, forms and settings come from
  Kirigami and Addons.
- **The KDE Human Interface Guidelines are the authority on design.** Where they do not fit a
  three-pane mail client, the departure is recorded in the register with its reason (D14). One
  is known already: mail folders are a tree in a column, where the guidelines suggest a drawer
  for more than five destinations. The stage that designs the main window finds the rest.
- **Addons has no stability promise** and parts of it are moving into Kirigami. Each use of it
  is ordinary QML and is expected to change with it.
- **Every word the user reads is in QML, through KDE's `i18n` functions** (D16). The core
  produces codes, never words (`ARCHITECTURE.md` §16).
- **Mail-derived text is shown as plain text.** No string that came from a message, a server or
  an address book is given to an item that interprets rich text, because Qt's rich text fetches
  images.

### 8.3 What QML may not do

- **Our QML is compiled into the binary** and loaded from there only. Qt's, Kirigami's, Addons'
  and the desktop style's QML modules are installed files; they are loaded only from the
  application's own installation, by an import path the program sets itself. That Qt also
  trusts its environment for such paths is entered under "Not defended" (§14.2).
- **The QML engine has no network.** A network factory that refuses every request is installed
  before the first component loads. It is a C++ subclass, and lives in the shim (§10).
- **QML opens no link and no file.** A click on a link is an event; the core decides; opening
  it is an effect the shell performs.
- **The QML debugger is absent from release builds.**

### 8.4 The command line

`zganda-cli` is a second shell: it sends events, performs the shell effects a terminal can, and
prints from view models and live views. How an invocation reaches a running instance stays with
the stage that builds it (`ARCHITECTURE.md` §20).

## 9. Live views and a future shell

`ARCHITECTURE.md` §9 stands whole. Two things are added.

- **A list in QML is a `ListView` over an item model, with rows of one height in each view.**
  Qt Quick estimates the height of what it has not laid out, so rows of differing heights make
  the scroll bar jump in a long list. Sorting and filtering stay in the store.
- **A live view is expressible as a stream.** A view's diffs are plain data and obey one law,
  and row contents are fetched by identifier. A Swift or Kotlin shell would receive the same
  diffs through a stream operation and the same rows through requests. Nothing is built for
  that; the store's view interface simply holds nothing only Qt could consume.

## 10. The shim

- **`zganda-shim` is the only place C++ of ours may exist** (D7). It holds subclasses that Qt
  requires to be written in C++ and that CXX-Qt cannot express: classes that are not `QObject`s,
  or whose methods Qt calls from its own threads.
- **It holds no logic** (D19). A shim class forwards to Rust or returns a constant.
- **Each file states at its top why Rust could not do this,** naming the CXX-Qt issue where
  there is one, and is entered in the register. When CXX-Qt can express it, the file is deleted.
- **What is expected in it, and nothing else without a new entry:** the network factory that
  refuses everything (§8.3). Image providers, request interceptors and custom scene-graph items
  are the other cases the research found; none is needed by this design as it stands.
- **What is not shim work:** calling an existing Qt or KDE function. That is a declaration in a
  Rust file in `zganda-shell`.
- **Its checks are the compiler's and a formatter's** (§13.3), not an analyser set.

## 11. HTML mail

- **Blitz draws it** [Blitz] (D8): Servo's style engine, its own layout, no script interpreter.
- **Blitz runs in `zganda-render`, a helper process** (D15). Blitz panics on some input, and
  this program ends on a panic (`ARCHITECTURE.md` §16). In a helper, a panic ends one message
  view, which then shows the plain-text form and says why.
- **The helper has no network and no files.** It receives a document and the resources the
  parent chose to give it, and returns pixels, the positions of links, and text for selection.
  Remote content is fetched by the parent, through the engine, only when the user asks.
- **The parent prepares the document.** Mail is parsed and reduced once, at the edge (P4),
  before the helper sees it.
- **The pixels are painted by a Rust-defined painted item,** which CXX-Qt can express, so this
  needs nothing from the shim.
- **A plain-text view of every message always exists.** It is ordinary QML text. It is the
  fallback when Blitz fails, and it is how a screen reader reads a message.
- **Accepted with Blitz as it is today** (entered in the register): some mail is laid out
  wrongly (quirks mode, tables); no find in the rendered message; no printing of it; partial
  right-to-left; nothing in the rendered message for a screen reader.
- **Patches go upstream first.** A patch we must carry is ours or upstream's. Flectar Mail's
  patch series is AGPL and is not taken.
- **Left to the stage that builds the reading pane:** how pixels cross the process edge, how
  the helper is confined on each platform, tiling and scrolling, selection, zoom, dark mode,
  and confirming that Blitz's licences combine with GPL-3.0-only.

## 12. Build and platforms

- **Cargo builds everything of ours,** the shim included. There is no CMake file of ours.
- **The KDE libraries are built from release tarballs,** pinned by version and checksum, into a
  prefix the Cargo build is pointed at (D18). They are built as shared libraries, which is the
  form KDE tests on every platform. CMake is needed for this, and by KDE's Rust bindings to
  find the result; there is still no CMake file of ours. The same route is used on every
  platform, so that the Qt version is ours to choose and one recipe covers all of them. KDE's
  own build tool, Craft, was the alternative: it chooses the Qt version and has no Windows on
  ARM. In CI the built prefix is cached and rebuilt when a pin changes.
- **Qt comes from Qt's own installer in CI,** pinned, and from Homebrew on the developer's Mac,
  as the owner decided before the pivot. Qt is not built from source.
- **Qt's version follows KDE Frameworks** (D17), which supports the last three Qt minor
  releases. `ARCHITECTURE.md`'s fixed floor of 6.12 goes; the pinned Qt is the newest that the
  pinned Frameworks release supports and CXX-Qt builds against.
- **Platforms:** Linux and macOS on x64 and arm64, and Windows on x64. On Windows on ARM only the
  Qt shell waits, until the source build is shown to work there or KDE's tooling covers it
  (D6). Everything that links no Qt (the core, the services, the command line) is built and
  tested there as soon as Windows joins the gate.
- **CXX-Qt 0.10.0 runs the QML ahead-of-time compiler in the wrong order** (its issue 1508; the
  fix is unreleased). Until a release carries the fix, our QML may be compiled at first run.
  Entered in the register.
- **Packaging** is a later stage's. What the spike learned about what the running program needs
  to find is recorded for it (§12.1).

### 12.1 What the spike showed

A throwaway build on the developer's Mac (macOS 26, Apple silicon, Homebrew Qt 6.12.1) on
2026-12-07; the full account is `docs/superpowers/research/pivot/spike-kde.md`, with
screenshots beside it. Everything in this section was observed there, on that one machine, and
nowhere else.

- **The form works.** A Cargo-only CXX-Qt 0.10.0 application with `main` in Rust and no C++
  file of its own started with Kirigami, Addons' form cards, the `org.kde.desktop` style, the
  Breeze `QStyle` and Breeze icons, following the system's dark setting.
- **The libraries built unpatched:** 18 of them (KDE Frameworks 6.32.0, Breeze 6.8.4, Kirigami
  Addons 1.16.2) from checksum-verified tarballs with Apple clang, in about 160 seconds in
  all. The installed prefix is 111 MB, of which 59 MB is icons.
- **No shim was needed to start.** Three functions were declared from Rust against upstream
  headers and worked: setting the application style, starting the colour-scheme manager, and
  grabbing a window image.
- **KDE's Rust bindings did not build as published.** They require a library this design does
  not use (KCMUtils, and through it KIO), and their link step fails against Homebrew's Qt.
  Both were patched to continue. See D24 below.
- **Rough numbers:** first frame about 290 ms after start, 540 ms with an empty QML cache;
  153 MiB resident after start; a list of a million rows kept 46 delegates alive; jumping to
  row 500,000 settled in the next frame, 9 to 12 ms later. The program loaded 92 libraries
  that are not the system's, 40 of them KDE's (32 MB).
- **A wrong plugin path fails silently.** If Qt cannot find the Breeze style plugin, the
  program starts anyway with the macOS style and a visibly wrong settings page, and prints
  nothing. The shell therefore checks at start-up that the style it asked for is the style it
  got, and stops with a clear error if not (P11).
- **The program finds KDE's QML and plugins by paths it sets itself,** not by environment
  variables, as §8.3 requires.
- **The macOS menu bar is not drawn in the window.** Kirigami reported a platform menu bar and
  the in-window bar had no height. That it appears in the system menu bar was not seen by eye.
- **`qmllint` resolves Kirigami's and Addons' imports and the Rust-defined types' module,** but
  reports KDE's `i18n` functions as unqualified names (59 of 66 warnings), because they arrive
  as a context property, and does not resolve the base class of a Rust-defined list model.
  The first stage settles both (§13.2).
- **For packaging:** the KDE libraries carry absolute install names, so the binary runs only
  beside the prefix it was built against; the icons can ship loose or as one resource file;
  building translations needs Qt's tools package, which was not installed.
- **Not done:** light mode, a bundle, translations, Linux, Windows, a screen reader.

**D24 (Proposed).** The handful of KDE functions the shell needs at start-up are declared in
Rust by us, as the spike showed works, and KDE's bindings crate is adopted when it builds
unpatched off Linux. We do not carry a patched copy of it. The two faults are reported
upstream. This also answers the review's doubt about a 0.1.0 crate on the start-up path.

## 13. Verification

`ARCHITECTURE.md` §17 stands, with these rows replaced or added.

| Guarantee | Evidence |
| --- | --- |
| The core is right | Table tests of `update` in Crux's style (§6.7) |
| The core is deterministic | A test that replays one recorded sequence twice and compares models, effects and view models |
| Every effect has a performer | The router's `match` has no wildcard arm |
| Nothing but plain data crosses the core's edge | The kit's trait bounds (§6.2) |
| No Qt outside the shell and the shim; no C++ outside the shim | The dependency graph, checked as before |
| QML is sound | `qmllint` with its warnings as errors, and `qmlformat` |
| The interface behaves | Qt Quick Test, headless |
| Item models obey Qt's contract | Qt's `QAbstractItemModelTester`, declared from Rust |
| The QML engine has no network | A test that asks it for a remote image, once from an image item and once from rich text, and observes the refusal |
| The shim is sound | Compiler warnings as errors, and a formatter |
| A panic in the HTML engine is contained | A test that feeds the helper a document that makes it panic |

### 13.1 Rust lints

The rule (D10): **a lint in an adopted group is on unless it has a stated reason to be off.**
Four reasons count: it contradicts a lint that is kept; it bans what idiomatic Rust writes every
day; it covers a situation this project does not have; or Clippy's own documentation calls it
unreliable. "Not considered" is not a reason. The earlier design switched on 21 of Clippy's 135
`restriction` lints and never considered 86; Appendix A classifies all 135.

- Clippy's `all`, `pedantic`, `nursery` and `cargo` groups are on, as before, and rustc's groups
  as before.
- Of `restriction`: 84 on, 6 on trial, 45 off, each off with its reason (Appendix A).
- A lint on trial is on at the first build. If it proves to be ceremony there, it is brought to
  the owner with what it fired on.
- The principle behind the largest additions: **every place the program can stop says why.**
  `unwrap_used`, `indexing_slicing`, `panic` and `missing_assert_message` are on; `expect` with
  a reason, `unreachable!` and `assert!` with a message are how an invariant is stated (P11).
- Everything is tried on real code at the first build. Nothing is suppressed in source.
- No home-made script enforces anything a tool cannot. What a tool cannot hold is listed under
  "Not enforced".

### 13.2 QML

`qmllint` and `qmlformat` are used as they come. `qmllint` reads the type descriptions CXX-Qt
generates, so it sees the Rust-defined types. Two things found by the spike are settled at the
first stage, by the tool's own options and not by a script: KDE's `i18n` functions are reported
as unqualified names, and the base class of a Rust-defined list model is not resolved. If the
only way to quiet the first is to switch a warning category off, that category goes under "Not
enforced" with its reason. `qmllint` has no accessibility checks; that is entered there too.

### 13.3 The shim

The C++ compiler's warnings as errors and `clang-format`. The analysers, the Qt strictness
macros and the sanitizer builds of the earlier design are not brought back for a crate meant to
hold a handful of forwarding classes. If the shim grows past that, this is revisited.

## 14. The invariants

### 14.1 Performance

Unchanged: a million messages in one account, nothing on the GUI thread waiting, no handler on
it longer than 16 ms. What holds it in a QML interface:

- QML holds no logic (§8.2), so JavaScript is not where time goes.
- Lists are virtual: Qt Quick creates items for visible rows only, and the item model keeps a
  bounded cache (§9).
- Rows of one height (§9), exact model signals and no `layoutChanged` (§8.1).
- To be measured, because nobody has: cold start with the KDE stack loaded; the cost of the
  desktop style painting through `QStyle` in a list delegate; Kirigami's own QML, which is not
  compiled ahead of time on desktop. A measurement that contradicts this document changes it.

### 14.2 Security

Unchanged in aim: secure against a hostile message, server, network or neighbouring program.
What changes:

- A hostile message meets no script interpreter anywhere: none in Blitz, and QML never
  evaluates mail (§8.2, §11).
- Neither the QML engine nor the HTML helper can reach the network (§8.3, §11).
- The HTML engine is memory-safe Rust in a separate process.
- **Not defended:** Qt and the KDE libraries trust their environment variables and plugin
  paths, so a program able to set this program's environment can load code into it. Qt states
  as much. Entered in the register.
- More code is loaded than before: about 15 KDE libraries and Qt Widgets. Their configuration
  files are read from the user's own directories.

### 14.3 Accessibility

As far as Qt Quick supports, and no further (D9).

- **What we do:** every item of ours has a name and a role; everything is reachable by
  keyboard; where a Kirigami or Addons component leaves a control unnamed and QML can name it,
  we name it.
- **What we accept and record,** each with the version it was seen on, to be picked up when the
  toolkit moves: Qt Quick's table and tree views expose no table or tree to a screen reader at
  6.12.1, and its list view's interface is a preview; KDE tests Kirigami with Orca only;
  nothing in a message drawn by Blitz is exposed (the plain-text view is).
- No C++ and no machinery of ours is written to close such a gap.

### 14.4 Languages and scripts

- KDE's translation system throughout (D16): plural forms, context and its catalogue format.
  Kirigami's own strings ship with it.
- Right-to-left layout is mirrored by Kirigami's application window without work of ours.
- Text shaping, bidirectional text and input methods are Qt's.
- Blitz's right-to-left support is partial (§11).

### 14.5 Desktop behaviour

Qt Quick lacks some things Widgets had. Each is used where the KDE stack gives it and recorded
where it does not: on macOS the menu bar was not drawn in the window in the spike, and is
presumed to be in the system menu bar (not yet seen by eye); spell checking comes from KDE's
Sonnet; printing has no QML interface; rich-text editing in the composer is limited. Each
belongs to the stage that builds the feature.

## 15. The register

One file, kept beside `ARCHITECTURE.md`, with three lists (D23):

| List | An entry records |
| --- | --- |
| Accepted gaps | What the toolkit lacks, the version it was seen on, what the user loses, and what would let us close it |
| Departures from the KDE guidelines | The guideline, what we do, and why |
| Shim files | The file, the Qt class, why Rust could not write it, and the CXX-Qt issue to watch |

An entry is removed when its cause is. The register is what makes "accept it for now" a
decision that can be revisited, not one that is forgotten.

## 16. What changes in `ARCHITECTURE.md`

The rewrite follows the owner's approval of this document. Sections not listed stand.

| Section | Change |
| --- | --- |
| Status | Revised on the pivot's date; no longer points at the umbrella |
| §1 Scope | Languages: Rust and QML, CXX-Qt between. QML leaves "Out of scope"; a mobile interface moves to "Deferred". The toolkit row becomes the KDE stack and D17. Platforms per §12. Process: one process for the program, and a helper process that only draws HTML |
| §2 Goals | The three amended goals and the added anti-goals of §2 here |
| §3 Principles | P13 cites KDE's practice for Kirigami applications in place of the Widgets advice. P14 unchanged |
| §4 Shape | The diagram and vocabulary of §5 here |
| §5 Layers | Session becomes Core; Bridge and Interface become Shell; the shim is named |
| §6 Crates | The table and rules of §7 here |
| §12 Session | Becomes "The core": §6 here. "Where Elm stops" keeps its three points, with QML for widgets |
| §13 Bridge, §14 Interface | Become "The shell": §8 and §10 here. The fallback of plain `cxx` with hand-written `QObject`s goes |
| §15 Threads | "Session" becomes "Core"; the HTML helper process is added |
| §16 Failure model | Adds: a panic in the helper ends one view. "No panic unwinds into C++" stays |
| §17 Verification | The rows of §13 here; the lint rule of §13.1; "Every lint of every adopted tool starts on" is replaced by D10. `docs/ANALYZER-CONFIG.md`, `docs/TESTING.md`, `docs/DEPENDENCIES.md` and the `just ci` gate stay as deliverables, now of the first construction stage and not of "stage 0 of the umbrella". Appendix A here is the proposal the first of them starts from; what is measured on the build is what it records |
| §18 Evolution | "A further shell holds the same runtime handle"; a native shell needs a bridge, and what is kept ready for it |
| §19 Construction order | Keeps its six principles. No longer names the umbrella; says a new staged plan is to be written |
| §20 Approaches | The stack and session-loop tables are replaced by §4 here. Crux moves from "rejected" to "its shape adopted, its crates not". "One process or several" keeps its conclusion for the store, the engine and the interface, and notes the HTML helper as the one exception, with its reason |
| §21 Decisions | The table of §3 here is merged in; superseded rows go |
| §22 Deferred | "Rendering HTML mail" is no longer deferred in its choice of engine (§11). "Accessibility and translation beyond `tr()`" is replaced by §14.3 and §14.4. A mobile shell is added |
| References | [Crux], [Blitz], [KDE-HIG] added; [KDAB25] goes |

`CLAUDE.md` and `AGENTS.md` describe the code in the repository, which is still the Nim
skeleton. They change with the code, as `ARCHITECTURE.md` §19 already says, not now.

## 17. Measurements owed

The spike of §12.1 is throwaway. The first construction stage owes these on a real build, and a
result that contradicts this document changes it:

1. The KDE stack built from tarballs on each platform in CI, and how long it takes cold.
2. Start-up with a Rust `main`: every call of §8.1 working on each platform.
3. Cold start to first frame, and memory, with the stack loaded.
4. A million rows in a list with a Kirigami delegate: scrolling, jumping to a row, frame times.
5. The hop from QML to the core's thread and back.
6. Every lint of Appendix A on real code, the six on trial first.
7. `qmllint` against Kirigami's and Addons' imports and our own types.
8. The macOS menu bar under the desktop style, seen by eye; light mode; the start-up check
   that the Breeze style is in force.
9. The helper process: a document that panics Blitz, and the cost of moving pixels.
10. Each Rust-side declaration of a Qt or KDE function the shell needs, built and called.
11. That the refusing network factory also stops images named inside rich text.

## 18. Left to the builder

- Names of crates, types, files and the register.
- The kit's exact API, within §6: how a command is built, how pending replies are stored, the
  test helpers.
- Whether the helper is a second binary or the same binary started in another mode.
- How the Cargo build is pointed at the KDE prefix.
- The order and wording of the rewritten `ARCHITECTURE.md`, within §16.

## References

- [Crux] Red Badger, *Crux*, github.com/redbadger/crux; the book and source at `crux_core`
  0.20.0, read on 2026-12-07 (`docs/superpowers/research/pivot/crux.md`).
- [Blitz] Dioxus Labs, *Blitz*, github.com/DioxusLabs/blitz, 0.3.0-beta.6
  (`docs/superpowers/research/pivot/html-rendering.md`).
- [KDE-HIG] KDE, *Human Interface Guidelines*, develop.kde.org/hig.
- The other references are those of `ARCHITECTURE.md`.

## Appendix A. Clippy's `restriction` lints

Clippy 0.1.100 has 135. Names are as Clippy spells them.

**On before this document (21).** `allow_attributes`, `allow_attributes_without_reason`,
`clone_on_ref_ptr`, `dbg_macro`, `get_unwrap`, `let_underscore_must_use`, `mem_forget`,
`multiple_unsafe_ops_per_block`, `print_stderr`, `print_stdout`, `rc_mutex`,
`rest_pat_in_fully_bound_structs`, `string_slice`, `tests_outside_test_module`, `todo`,
`undocumented_unsafe_blocks`, `unimplemented`, `unused_result_ok`, `unwrap_in_result`,
`unwrap_used`, `wildcard_enum_match_arm`.

**Newly on (63).**

| Purpose | Lints |
| --- | --- |
| Every place the program can stop says why | `indexing_slicing`, `panic`, `missing_assert_message` |
| A conversion says whether it can fail | `as_conversions`, `as_underscore`, `as_pointer_underscore`, `fn_to_numeric_cast_any`, `lossy_float_literal`, `float_cmp_const` |
| Errors and control flow | `map_err_ignore`, `try_err`, `exit`, `infinite_loop`, `mixed_read_write_in_expression`, `shadow_unrelated`, `suspicious_xor_used_as_pow`, `precedence_bits`, `modulo_arithmetic` |
| Determinism, and logs safe to share | `iter_over_hash_type`, `host_endian_bytes`, `pointer_format`, `disallowed_script_idents` |
| Types and ownership | `rc_buffer`, `mutex_atomic`, `mutex_integer`, `partial_pub_fields`, `same_name_method`, `error_impl_error`, `empty_drop`, `non_zero_suggestions`, `renamed_function_params`, `default_union_representation` |
| Files and tests | `create_dir`, `filetype_is_file`, `verbose_file_reads`, `pathbuf_init_then_push`, `large_include_file`, `cfg_not_test`, `assertions_on_result_states`, `redundant_test_prefix`, `doc_include_without_cfg` |
| Tidying, with an automatic fix | `deref_by_slicing`, `empty_enum_variants_with_brackets`, `empty_structs_with_brackets`, `if_then_some_else_none`, `map_with_unused_argument_over_ranges`, `needless_raw_strings`, `ref_patterns`, `return_and_then`, `str_to_string`, `string_add`, `string_lit_chars_any`, `unnecessary_rest_pattern`, `unneeded_field_pattern`, `unnecessary_safety_comment`, `unnecessary_safety_doc`, `unnecessary_self_imports`, `unused_trait_names`, `doc_paragraphs_missing_punctuation` |
| One side of a contradicting pair | `mod_module_files`, `pub_without_shorthand`, `semicolon_inside_block`, `unseparated_literal_suffix` |

**On trial at the first build (6).** `arithmetic_side_effects` (right for parsers; may be
ceremony elsewhere), `use_debug` (keeps message content out of logs; may fight ordinary
logging), and four whose behaviour has not been seen: `rest_pattern_accessible_field`,
`multiple_inherent_impl`, `inline_modules`, `definition_in_module_root`.

**Off (45).**

| Reason | Lints |
| --- | --- |
| Bans what idiomatic Rust writes every day | `implicit_return`, `question_mark_used`, `shadow_reuse`, `shadow_same`, `impl_trait_in_params`, `inline_trait_bounds`, `pattern_type_mismatch`, `else_if_without_else`, `let_underscore_untyped` |
| It is how an invariant is stated (P11) | `expect_used`, `unreachable`, `panic_in_result_fn` |
| Ceremony with no defect behind it | `missing_docs_in_private_items`, `missing_inline_in_public_items`, `min_ident_chars`, `single_char_lifetime_names`, `absolute_paths`, `arbitrary_source_item_ordering`, `default_numeric_fallback`, `module_name_repetitions`, `single_call_fn`, `pub_use`, `missing_trait_methods`, `integer_division`, `integer_division_remainder_used`, `decimal_literal_representation`, `field_scoped_visibility_modifiers`, `float_arithmetic`, `redundant_type_annotations` |
| Not this project's situation | `std_instead_of_core`, `std_instead_of_alloc`, `alloc_instead_of_core`, `exhaustive_enums`, `exhaustive_structs`, `inline_asm_x86_att_syntax`, `inline_asm_x86_intel_syntax` |
| Unreliable by Clippy's own account | `cognitive_complexity` |
| The losing side of a pair | `self_named_module_files`, `pub_with_shorthand`, `semicolon_outside_block`, `separated_literal_suffix`, `big_endian_bytes`, `little_endian_bytes` |
| Moot once indexing is banned | `missing_asserts_for_indexing` |
| A mail client's tests need Unicode text | `non_ascii_literal` |

**rustc's lints that are allowed by default.** On before: `unreachable_pub`, `missing_docs`,
`missing_debug_implementations`, `unnameable_types`, `unused_qualifications`, `unused_lifetimes`,
`trivial_casts`, `trivial_numeric_casts`, `single_use_lifetimes`. Newly on, each to be confirmed
as usable on stable at the first build: `ambiguous_negative_literals`,
`closure_returning_async_block`, `deprecated_in_future`, `deref_into_dyn_supertrait`,
`ffi_unwind_calls`, `impl_trait_redundant_captures`, `macro_use_extern_crate`,
`meta_variable_misuse`, `non_ascii_idents`, `redundant_imports`, `redundant_lifetimes`,
`unit_bindings`, `unused_import_braces`, `variant_size_differences`, `unstable_features`,
`dead_code_pub_in_binary`. Off: `unused_results` (asks for `let _ =` on ordinary calls),
`missing_copy_implementations` (advice, and a promise once given), `unused_crate_dependencies`
(misfires on crates with several targets; Cargo's own lint replaces it). A lint that exists only
on nightly cannot be used.
