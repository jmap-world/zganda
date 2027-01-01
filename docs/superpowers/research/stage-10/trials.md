# Stage 10 trials

Trial builds that could have changed the design, each with what was built, where, the command and
what it showed.

## `dirs` under the whole gate

**Built:** `dirs` 7.0.0 in `zganda-runtime`; `data_directory()`, which is `zganda` under
`dirs::data_local_dir()` or `StartError::NoDataDirectory`; the edge in `deny.toml` that lets only
the runtime depend on the crate.

**Machine and toolchain:** Mac17,7, macOS 26.7.3, Apple M5 Max; rustc 1.100.1. It was not built on
Linux or Windows.

**The lock.** Five packages are new: `dirs`, `dirs-sys`, `option-ext`, and `libredox` and
`redox_users`, which are for Redox targets only. `Cargo.lock` holds two versions of
`windows-sys`, 0.59.0 and 0.61.2, as it did before: 0.59.0 comes from `corosensei`, which
`shuttle` uses, and `dirs-sys` takes 0.61.2. `dirs` adds none.

**A lint.** `data_directory` has no caller inside the library, so in its test build the function is
reported as never used (`dead-code-pub-in-binary`), which the gate denies. A test that calls it,
and checks that the path is absolute and ends in `zganda`, meets the lint; it creates and opens
nothing.

**The plant.** With `dirs` in `zganda-cli`'s dependencies, `mise exec -- just deny` fails, naming
`dirs` ([`ANALYZER-CONFIG.md`](../../../ANALYZER-CONFIG.md), verification log).

**The gate.** `fish -c 'just ci'` on the commit that adds the crate passed, exit 0, every recipe
of it, `workflows` included. `dirs` meets the gate, and the code by hand is not needed.

## A thread that parks under `shuttle`

**Built:** in the runtime's unit tests, inside `shuttle::check_random(.., 1_000)`: a spawned thread
that loops on `try_recv` of a `shuttle` channel and calls `thread::park()` when it is empty; the
first thread sends 7, unparks it and joins it. Then the same without the `unpark`.

**Machine and toolchain:** Mac17,7, macOS 26.7.3, Apple M5 Max; rustc 1.100.1; shuttle 0.9.11.

**Command:** `mise exec -- cargo nextest run --locked -p zganda-runtime --lib -E 'test(trial_)'`.

**With `unpark`** the test passes: the join gives 7 under all 1,000 schedules.

**Without `unpark`** it fails with `deadlock! blocked tasks: [main-thread (task main-thread(0)),
<unknown> (task main-thread(1))]` and a seed that replays the schedule. `park` is modelled, and the
bounded wait in the test build is not needed.

**The working shape,** with `mpsc` and `thread` from the crate's `sync` module:

```rust
loop {
    match receiver.try_recv() {
        Ok(item) => break item,
        Err(mpsc::TryRecvError::Empty) => thread::park(),
        Err(mpsc::TryRecvError::Disconnected) => unreachable!("sender lives"),
    }
}
// the sender: sender.send(7), then parked.thread().unpark()
```

`shuttle` allows `park` to return with no `unpark`, as `std` does, so the loop is required.

## Windows from a model's rows, and an enum

**Built,** behind the feature `testing`: `TrialWindow`, a QObject with
`#[qenum(TrialWindow)] enum State { Idle, Busy }` and a property of it with `READ` and `NOTIFY`;
`TrialWindowsModel`, a list model of two rows that Rust owns, whose role `windowObject` gives the
row's object; `TrialWindows.qml`, an `Instantiator` whose delegate is a `Kirigami.ApplicationWindow`
with `required property TrialWindow windowObject` and
`title: window.windowObject.state === TrialWindow.Busy ? "busy" : "idle"`, under
`pragma ComponentBehavior: Bound`; and a Qt Quick test that removes row 0, with
`failOnWarning(/./)`.

**Machine and toolchain:** Mac17,7, macOS 26.7.3, Apple M5 Max; rustc 1.100.1; Qt 6.12.1, static.
It was not built on Linux or Windows.

### Results

| Result | Outcome |
| --- | --- |
| `qmllint` resolves the enum and the role's type with no warning | Holds |
| The Rust lints of `just lint` pass | **Fails**: one lint, in generated code |
| The QML compiler compiles the binding that names the enum | **Fails** in the window's `title` |
| Two windows; after row 0 is removed, one, with the same object as before | Holds |
| No crash and no Qt warning | **Fails**: no crash, one `TypeError` |

**`qmllint`**, run as `just lint` runs it, passes. `TrialWindows.qml` needs `import QtQml` for
`Component.onDestruction`. In a test, `Instantiator.objectAt()` is typed `QtObject`, so its result
is held in a `property var`, or `qmllint` reports the delegate's properties as missing.

**The Rust lint.** A `#[qenum]` that belongs to an object makes CXX-Qt define its type in a private
module, and rustc's `unnameable_types` fires on it. It is not on the list of the bridge grant
(`ANALYZER-CONFIG.md`, Generated code). Re-exporting the type from the bridge file
(`pub use cxx_qt_private_qenum_State::State;`) silences it, and then `missing_docs` fires on each
variant, whose doc comments CXX-Qt drops; nothing meets that. Of the granted lints this bridge,
which declares no signal of its own, fires `clippy::multiple_inherent_impl` and
`missing_debug_implementations` and neither of the other two. No other lint fires in generated code.

**The QML compiler.** The generated `TrialWindows.qml.cpp` holds the functions for `model` and
`onDestruction` and none for `title`. `qmlcachegen --verbose`, given the build's `qmldir` and
resources, says `Type Kirigami.ApplicationWindow is used but it is not resolved`, so no binding that
goes through the window compiles; the title runs in the interpreter. The same holds today in
`Main.qml`, whose window's `title` is not compiled. The same comparison **is** compiled in a child
whose root type the compiler knows:

```qml
component TrialPane: Item {
    id: pane
    required property TrialWindow owner
    property bool busy: pane.owner.state === TrialWindow.Busy
}
// in the window: TrialPane { owner: window.windowObject }
```

Moving the comparison into a property of the window does not help, nor does `FINAL` on the Rust
property, nor an import of `QtQuick.Controls`. Without `FINAL`, `qmllint --compiler warning` says
the member `state` "can be shadowed" for the title; that category is off in `just lint`.

The check of `testing/compiled.rs` (`compiled_qml` in `item_models`) passes on this file all the
same, as it asks only for one compiled function. Which bindings were compiled is read from the
generated C++, under `target/release/build/zganda-shell/<hash>/out/qmlcachegen/`.

**The removal.** The test sees two visible windows, then one, whose `windowObject` is the same
object, also after `gc()`. In debug and release it fails on
`TrialWindows.qml:25: TypeError: Cannot read property 'state' of null`. The order is: the delegate's
`Component.onDestruction`, `endRemoveRows` returns, Rust drops the object, the warning. The
`Instantiator` does **not** delete its window before `endRemoveRows` returns: Qt's delegate model
calls `deleteLater` on it (`QQmlDelegateModelItem::destroyObjectLater`), so the window outlives an
object that is dropped at once, and its binding runs again on null.

### Variations, each tried to find what removes the warning

| Variation | Warning |
| --- | --- |
| The object dropped at once, as built | Yes |
| The drop queued to a later turn with `CxxQtThread::queue` | Yes (debug; the test waits in `wait`) |
| `deleteLater` on the object in place of the drop | No, also with the `TrialPane` child |
| Dropped at once, the file without `pragma ComponentBehavior: Bound` | No, also with the child |
| Dropped at once, `FINAL` on the property | Yes |

No variation tried a delegate of a view inside the window. Without the pragma the window still
exists when its object is dropped; only its bindings are gone.

### The working shapes

The enum, and its name in QML (`TrialWindow.Busy`); the Rust side writes `Default` for it by hand:

```rust
#[qenum(TrialWindow)]
enum State { Idle, Busy }
// #[qml_element] #[qml_uncreatable] #[qproperty(State, state, READ, NOTIFY)]
// type TrialWindow = super::WindowData;   // WindowData { pub(super) state: qobject::State }
```

The pointer a role gives. `data` takes `&self` and cannot pin the object, so the row keeps the
pointer made with it:

```rust
let mut window = qobject::trial_window_new(); // the `make_unique` of CXX-Qt
let base: Pin<&mut QObject> = window.pin_mut().upcast_pin();
// SAFETY: a Qt object is not moved, and the row owns it as long as it gives the pointer out.
let object = unsafe { QObjectMutPtr::from_raw(ptr::from_mut(base.get_unchecked_mut())) };
// in `data`: QVariant::from(&row.object)
```

The removal, with `deleteLater`, which needs one declaration in the bridge and no C++:

```rust
unsafe extern "RustQt" {
    #[inherit]
    #[cxx_name = "deleteLater"]
    fn delete_later(self: Pin<&mut TrialWindow>);
}

// begin_remove_rows(..); let removed = rows.remove(0); end_remove_rows();
let mut window = removed.window;
window.pin_mut().delete_later();
let _: *mut qobject::TrialWindow = window.into_raw(); // Qt owns it from here on
```

The window's `deleteLater` is posted first, during `endRemoveRows`, so Qt deletes the window before
the object.

### What is built on this

`unnameable_types` joins the list of the generated-code grant when the first bridge with an enum of
an object lands. A window's object is ended with `deleteLater` after its row goes. Bindings that
should be compiled sit in child components whose root type the QML compiler knows. None of the
SPEC's fallbacks (§7) is needed. Deletions still pending when the event loop ends are not lost: Qt
runs them when `exec` returns (`QCoreApplicationPrivate::execCleanup` in qtbase's
`src/corelib/kernel/qcoreapplication.cpp`).
