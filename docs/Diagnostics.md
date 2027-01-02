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

## Two sinks

Both take the events of level `INFO` and above.

- **Qt's message output,** through a layer of the shell. A developer's terminal then shows the
  program's events, Qt's and KDE's messages in one stream.
- **The log file,** through `FileLayer` of `zganda_runtime::log`. It is what a user can read and
  share: `log/zganda.log` in the data directory, with the older `log/zganda.log.1` beside it.

The file holds the program's own events and nothing else. Qt's and KDE's messages stay out of it,
since their text can name a path or quote content. No panic is written either, for the same reason:
its message can hold what a dependency put in it.

Each event is one line: `<time> <LEVEL> <target> <message> <key>=<value>…`, the time in UTC as RFC
3339 writes it, to the millisecond. A text field is a name from the program, such as a code's, and
is written bare; everything else is written as its `Debug` prints it. A field without a value is
left out.

| Message | Level | Fields | Written by |
| --- | --- | --- | --- |
| `view not opened` | warn | `code`, `view` | The runtime, when the store refuses a view |
| `view failed` | warn | `code`, `view`; `class` and `sqlite` for a fault of the database | The runtime, when the store ends a view |
| `request failed` | warn | `code`; `class` and `sqlite` for a fault of the database | The runtime, when a read for the core fails |

`code` is the code's name, as the user is shown it. `class` is the store's `DatabaseClass` and
`sqlite` is SQLite's extended result code, or 0 when the file system failed.

How the file is kept:

- **Private.** The directory and both files are readable by the user alone from their creation
  ([threat model](THREAT-MODEL.md), ST-02). On Windows they inherit the data directory's access
  list.
- **Bounded.** Neither file holds more than `ROTATE_BYTES`, 1 MiB. A line that would pass it first
  makes the full file the older one, in place of the one before.
- **Swapped by one process.** Until `Log::rotate` is called, lines are only added. It is called once
  the store is open, whose lock shows that no other process uses the data, so a second instance adds
  its line and never swaps the files of the first.
- **Blocking.** A line is written before the event returns, so it is kept when the program aborts
  straight after. Faults are rare, so nothing waits long.
- **Never a reason to stop.** A line that cannot be written is dropped. `log::open` gives no log
  when a directory or the file cannot be made, and the program runs without one.

The user can open the folder and change what is in it while the program runs. The file is therefore
opened for each line, and the folder is checked before a swap, because `file-rotate` panics on names
it does not expect ([dependencies](DEPENDENCIES.md), Pitfalls). With such a name there, for example
`zganda.log.1.gz`, the full file keeps its lines and new ones are dropped until the name is gone.

## Not used

`log` as our own facade: its records are flat and carry no span. `metrics` and OpenTelemetry:
a desktop program has nothing to export to, and exporting would be a privacy question first.
`tracing-error`: a fault is logged inside the span that handles it.
