# Codes, the log, and what follows a crash

Read 2027-01-02. Nothing was built or run. "(read)" marks a conclusion from source, not observed.
Qt, KDE, CXX-Qt and std paths are under `references/ref-docs/`.

## 1. Codes as they stand

**Fault to code.** Three `const`/pure functions in `crates/runtime/src/failure.rs`, each an
exhaustive match: `view_failure(ViewFault)`, `open_failure(OpenError)` (`AlreadyOpen` is
`unreachable!`), `request_failure(&StoreError)` (every variant gives `Store`). Detail is dropped
here: `most`, SQLite's `class` and `code`, `found`/`known`, `kind`/`id`.

**Code to QML.** The core holds the code in `ViewModel` (`Phase::Failed(RequestFailure)`,
`Pane.failure: Option<ViewFailure>`). `objects/apply.rs` (`phase_code`, `failure_code`) maps them
to two `#[qenum]`s: `ZgandaRoot.Phase` (`root_object.rs`) and `ZgandaWindow.Failure`
(`window_object.rs`), read as `phase`, `mailboxesFailure`, `messagesFailure`.

**Every code, and its words:**

| Code | Comes from | Words (QML) | Next step shown |
| --- | --- | --- | --- |
| `RequestFailure::Store` → `Phase.Failed` | `lookup.rs` | `StartWindow.qml`: "Could not start", "zganda could not read its data." | none |
| `ViewFailure::TooManyRows` | `router.rs` | `ClientWindow.qml`: "Too long to show", "…more rows than zganda can show." | none |
| `ViewFailure::TooManyHeld` | `router.rs` | "Too many lists are open", "Close a window and try again." | yes |
| `ViewFailure::TooManyViews` | `router.rs` | the same words | yes |
| `ViewFailure::Store` | `router.rs` | "Could not read this list" | none |
| `ViewFailure::Closed` | `router.rs` | "zganda is closing" | none |
| row fault (a `Damaged` flag, no enum in QML) | store's `RowFault`, `model/roles.rs` | "This row could not be read" | none |
| `Phase.Starting`, `.NoAccount` | core phases, not faults | `StartWindow.qml` | none |

Not codes at all: `StartError` (`NoDataDirectory`, `Store(StoreError)`, `Thread`), the style check
and the stop timeout are English lines on stderr (`shell/src/lib.rs`, `report`), and the program
exits with no window. Started from Finder or a launcher, the user sees nothing (read). That
includes a second instance, which fails the store's lock with `StoreError::AlreadyOpen`
(`store/src/file.rs:67`).

**What S3 asks** (`INTERFACE-PRINCIPLES.md`, "Security and privacy states", "Finish", checklist
S3): plain words saying what is wrong and where, then the code in brackets, then what the user can
do; no path, host answer or internal detail (LG-05). Every error names a next step. Banners such
as "Sign-in failed." carry "the code". Missing today: any code on screen or in a log; a next step
on five of the rows above; "ask again" (stage 12's own item).

**Options for a stable short name** (shown, searchable, never translated):
- a `const fn name()` beside each enum in `zganda-app`'s `failure.rs`, used by shell and log;
- `Debug` of the enum: free, but renaming a variant silently changes what users searched for;
- a derive crate (for example `strum`): a new dependency for a handful of arms;
- a `switch` in QML: a second table beside Rust's, which the log cannot use;
- Qt's `QMetaEnum` key of the qenum: needs C++, and names the shell's enum, not the core's.

**Options for a typed parameter** (`most` for `TooManyRows`, SQLite's result code for `Store`):
a second `qproperty` per pane (`int`); a `QVariant`/map property; one small `QObject` per failure
(CXX-Qt has no `Q_GADGET` value type that I could confirm); or no parameter on screen, only in the
log. A count in words needs `i18ncp`. A qenum value cannot itself carry data.

## 2. `tracing` at its first use

**What the first user adds** (`DEPENDENCIES.md`, "Diagnostics" and pitfall 12):
- `deny.toml`: a wrappers entry for `tracing` naming the crates that may emit, plus `shuttle`,
  `shuttle-engine`, `shuttle-schedulers`, `shuttle-std` (confirmed today with `cargo tree`);
  a wrappers entry for `tracing-subscriber` naming `zganda-runtime`, `-shell`, `-cli`.
- a ban on the `instrument` attribute only if another crate's features bring `attributes` back.
  The four shuttle crates ask for `std` alone, so today none does (their `Cargo.toml`s).
- features: `tracing` no defaults, `std`; `tracing-subscriber` no defaults, `registry`, `std`
  (`fmt` for the command line only).
- planted violations: the backend contract and the domain each log with `info!` and open a span;
  a pure crate depends on `tracing`; another crate depends on `tracing-subscriber`.

**Already in place:** `clippy.toml` of app, backend, domain, kit, mailgen and models bans the
macros, `Span`, `Level`, `Dispatch`, `Subscriber`, `Instrument` and the installers
(`crates/domain/clippy.toml:71-108`).

**Versions moved:** the register judged 0.1.44 / 0.3.23; both have 0.1.45 / 0.3.24 of 2026-12-14
(crates.io), older than the three-day rule, so the first user takes those.

**Who emits at stage 12.** `zganda-runtime` (faults) and `zganda-shell` (start-up failures, the
panic record, failed effects such as opening a folder). The store acts on the world but returns
its faults, so rule 3 gives it nothing to log, with one exception to decide: a `RowFault` is never
turned into a code by the runtime (it passes through `Watched::offer` to the shell), so "logged
where handled" points at the shell's model or at the store's reader. `zganda-cli` needs only a
sink, if any. Domain, kit, app, models and the backend contract cannot.

**Where a fault becomes a code** (the log calls go at the callers; the mapping functions are pure):
- `runtime/src/router.rs:81`, `open()`: view id, `open_failure(error)`.
- `runtime/src/router.rs:115`, `Watched::ended`: view id, `view_failure(fault)`; the fault still
  holds SQLite's `class` and `code` here, which the stage 10 SPEC (§5.4) says stage 12 logs.
- `runtime/src/lookup.rs:80` and `:87`, `answer()`: `request_failure(&error)`; no id.
- `runtime/src/session.rs:34` `start`: `StartError`, printed by the shell today.

`tracing::warn!(code = ?code(&error))` passes `use_debug` (stage 1 report, errors §2).

## 3. Sinks

### Rust into Qt's message output: no shim needed

`cxx-qt-lib` 0.10.0 already binds `qt_message_output`, `QMessageLogContext::new(file, line,
function, category)`, `qFormatLogMessage` and `qSetMessagePattern`
(`cxx-qt/crates/cxx-qt-lib/src/core/qtlogging.rs`). So a `Layer::on_event` in the shell with a
`Visit` that flattens fields is all Rust. KDAB shows exactly this layer
(<https://www.kdab.com/using-the-qt-logger-in-rust-with-cxx-qt/>, 2025-08-08). The binding is
marked "undocumented internal" Qt. Two consequences (read, `qlogging.cpp`):
- category rules are not applied to `qt_message_output` (only the default category is checked in
  `qt_message_print`), so `QT_LOGGING_RULES` and `kdebugsettings` cannot filter Rust lines that
  have their own category; the level filter must be on the Rust side.
- it honours `QT_FATAL_WARNINGS`, and a forwarded `warn!` is a Qt warning that the QML tests'
  `failOnWarning(/.*/)` (`tests/qml/tst_lists.qml:298`) will catch.

**Installing a handler** (`qInstallMessageHandler`) is not bound by `cxx-qt-lib`; KDAB says the
same. It takes a C function pointer, so it needs a file in the shim (listed in `REGISTER.md`).
It is needed only if Qt's own messages are to reach a file of ours.

### Where Qt's output goes by default (read, `qlogging.cpp`, `qcore_mac.mm`)

All platforms: to stderr when there is a controlling terminal (`QT_FORCE_STDERR_LOGGING` forces).
Otherwise:

| Platform | Sink | Note |
| --- | --- | --- |
| macOS | `os_log`; subsystem is the bundle identifier, category the Qt category | `qInfo` maps to Info, which is kept in memory only; `qWarning` to Default, which is persisted (<https://developer.apple.com/documentation/os/generating-log-messages-from-your-code>). No bundle today, so the subsystem is empty |
| Windows | `OutputDebugString`, seen only by a debugger | `main.rs` sets no `windows_subsystem`, so the program is a console program and would log to its console (stage 62) |
| Linux, KDE SDK and so Flatpak | stderr only | The SDK's Qt has `QT_FEATURE_journald -1` and `syslog -1` (seen in `qtcore-config_p.h` of `org.kde.Sdk//6.12` in `zganda-linux`). Whether stderr reaches the journal depends on how the desktop launches it: not confirmed |

Qt's, QML's (`qml` category for `console.log`) and KDE's (`kf.*`) messages all pass through the
one message handler, so they join Rust's at no cost in the process's output. `kdebugsettings`
writes `QtProject/qtlogging.ini`, which Qt reads at start; our own categories would be listed only
with an installed `.categories` file
(<https://docs.kde.org/stable_kf6/en/kdebugsettings/kdebugsettings/categories-file.html>).

So "one log" in Qt's output is not a file anyone can open: on macOS it is `log show --predicate
'process == "zganda"'`, on Windows nothing, on Linux at best `journalctl --user`. A file of our
own is needed for "see and share". No sandbox permission is needed to write it.

### A file: what would write it

| Candidate | Adoption (crates.io) | Licence, last release | Bounds | Notes |
| --- | --- | --- | --- | --- |
| `tracing-appender` 0.2.6 | 185 M downloads, 62 M in 90 days, 1,493 dependents; tokio-rs (repo 7.1k stars) | MIT, 2026-12-15 | time rotation and `max_log_files`; **no size limit** | Brings `time`, `crossbeam-channel`, `symlink`, `tracing-subscriber`'s `fmt`. Creates files with no mode set (`create_writer`) |
| `file-rotate` 0.9.0 | 7.1 M, 1.4 M in 90 days, 31 dependents (`aws-sdk-s3`, `lambda_runtime`, `rama-core`); 43 stars | MIT, 2026-11-23 | bytes or lines, file count or age | Takes `OpenOptions`, so the mode can be 0600. Pulls `flate2` and `jiff`. Use `BytesSurpassed` so a line is not split |
| `logroller` 0.2.0 | 724 k, 4 dependents | MIT or Apache-2.0, 2026-12-19 | size and time | Small adoption |
| `flexi_logger` 0.32.1 | 30 M, 235 dependents, 397 stars | MIT or Apache-2.0, 2026-12-09 | size, time, cleanup | A `log` logger, which `Diagnostics.md` does not use |
| `tracing-journald` 0.3.2, `tracing-oslog` 0.3.0 | 12 M / 4.7 M | MIT 2025-11-26 / Zlib 2025-05-29 | the system's | One platform each; bypass Qt |
| a Qt message handler in the shim with `QFile` | none | ours | ours | C++ that rule 3 and `REGISTER.md` must justify |
| our own writer over `std` | none | ours | ours | Two files and a size check; adopt-first (rule 3) |

`tracing-appender`'s non-blocking writer keeps lines in a channel until its guard drops; under
`panic = "abort"` no destructor runs, so the last lines, the ones that matter, are lost (read).
Faults are rare, so a blocking write suffices.

**What a file holds decides whether it is safe to share.** Written from a `tracing` layer, it
holds only our typed fields (safe by type, rule 10). Written from a Qt message handler, it also
holds Qt's and KDE's free text, which can name paths (with the user's name), URLs or content, and
no type guards it.

**Where.** `data_directory()` (`runtime/src/directory.rs`): `zganda` under `dirs::data_local_dir()`
(`~/Library/Application Support`, `%LOCALAPPDATA%`, `$XDG_DATA_HOME`, which Flatpak sets to
`~/.var/app/<id>/data`). No app id or Flatpak package exists yet.
- The store creates that directory 0700 and "modes are set at creation and never corrected"
  (THREAT-MODEL ST-02). If the log code creates it first with the default mode, it stays open to
  others. Open the store first, or create the directory the store's way.
- ST-02 covers every file: the log and crash record need 0600.

**Two processes.** A second instance stops at the store's lock. If the log opens before the store,
two processes append to one file and may rotate it under each other; if after, there is one writer
but a start-up failure is not in the file. A file per process, or append-only for the failure line
without rotating, avoids both. The command line (stage 17) will meet the same question.

## 4. The user's way to see and share the log

| Program | What it offers | Source |
| --- | --- | --- |
| Thunderbird | Help > Troubleshooting Information, "Copy text to clipboard"; "Include account names" off by default. Error Console (Ctrl+Shift+J) | <https://support.mozilla.org/en-US/questions/1154999>; <https://wiki.mozilla.org/MailNews:Logging> |
| Signal Desktop | View > Debug Log: review, Save, then Submit for a link; the folder if the app will not open | <https://support.signal.org/hc/en-us/articles/360007318591-Debug-Logs-and-Crash-Reports> |
| Apple Mail | Window > Connection Doctor, "Log Connection Activity", "Show Logs" opens the folder | <https://www.mothsoftware.com/how-to-check-your-imap-accounts-in-mail-with-the-connection-doctor> |
| VS Code | "Developer: Open Logs Folder" opens the file manager | <https://stackoverflow.com/questions/46373762/where-are-visual-studio-code-log-files> |
| eM Client | Menu > Operations > Log, "Copy Log"; optional detailed files, a new one per start | <https://www.emclient.com/faq-troubleshooting> |
| KDE programs | No in-app view that I found: `kdebugsettings` to choose, terminal or journal to read | <https://docs.kde.org/trunk_kf6/en/kdebugsettings/kdebugsettings/index.html> |

**Options, least to most.**
1. **Open the log's folder.** An effect (P-24 forbids QML opening anything, so not
   `Qt.openUrlExternally`): Rust calls `QDesktopServices::openUrl`. `cxx-qt-lib` does not bind it;
   a bridge declaration as `kde.rs` does for other static functions is enough, no shim. In
   Flatpak, Qt sends a local `file://` to the portal's `OpenFile` with a descriptor, which the
   portal documents as taking a file or directory (`qdesktopunixservices.cpp:182`;
   <https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.OpenURI.html>).
   Not run. The user sees the files but not what is in them.
2. **Save a copy, or copy to the clipboard.** Save: `QtQuick.Dialogs` `FileDialog` (already the
   chosen component), the path goes to the core, the runtime copies. Copy: `TextEdit.copy()` in
   QML, or `QClipboard` through a bridge. Either needs the text first.
3. **A window showing the last lines**, with Copy, Save and Open Folder. A list of plain-text
   rows (one window, its own keys and accessible names, mirrored and pseudo-locale tests). This
   is the only option that by itself meets LG-06: "Sharing a log shows the user exactly what will
   leave, and nothing leaves without the user's action" (THREAT-MODEL, stage 12).

Rule 10 for sharing: no upload, nothing automatic; what is shown must be byte for byte what is
copied or saved. A folder path contains the user's name, so show it in the window but keep it out
of the lines.

## 5. After a crash

**Today.** No `set_hook` or `take_hook` anywhere in `crates/`. Rust's default hook writes
"panicked at file:line:col" and the message to stderr, then `panic = "abort"` (both profiles).
`test-abort` shows the abort at four boundaries. From a desktop launch that text reaches no one
(read). Release builds set `strip = "symbols"`, `debug = false`: any platform crash report will
hold addresses without function names unless symbols are split out and kept.

### KCrash is not linked and not initialised

The brief's premise needs correcting. Only the `KirigamiApp` library links `KF6::Crash`
(`KirigamiAddonsTargets.cmake:102-110`), and the program links neither: the macOS debug binary
has no `KCrash` symbol (`nm`), and the Linux binary in `zganda-linux` needs only IconThemes,
ColorScheme, I18n and I18nQml of KF6 (`readelf`, commit `706cf66`). The static archive is in the
platform variant. It would run only if we linked it and called `KCrash::initialize()`, or called
`KirigamiAppDefaults::apply` and set `KAboutData`.

**If initialised** (read, `kde/kcrash/src/kcrash.cpp`):

| Where | Effect |
| --- | --- |
| Plasma, distribution package | With coredumpd and `drkonqi-coredump-processor`: writes `~/.cache/kcrash-metadata/<exe>.<boot>.<pid>.ini`; DrKonqi offers a report after the core dump. With a file core pattern: forks `drkonqi` from the signal handler |
| GNOME and others without DrKonqi | `drkonqi` not found, no metadata: handler not installed; the system's default |
| Flatpak | No `drkonqi` file in `org.kde.Sdk//6.12` (seen), so the same as without it. Host DrKonqi sees only crashes with its metadata (`IncludeAll` apart) |
| macOS, Windows | No metadata; does nothing unless a `drkonqi` executable is found. None is in the variants. On Windows a Rust abort is `__fastfail` (`std/src/sys/pal/windows/mod.rs:265`), which bypasses the exception filter KCrash installs |

DrKonqi reports to KDE's tracker; for other software it offers a trace only
(<https://github.com/KDE/drkonqi>, README). A project outside KDE gains little.

### What the platform keeps by itself

- **macOS:** a "quit unexpectedly" dialog and an `.ips` file in `~/Library/Logs/DiagnosticReports`
  (<https://eshop.macsales.com/blog/45586-how-to-use-the-mac-console-app-to-diagnose-a-crash/>,
  a third party's page; not seen for this binary). I could not confirm that a Rust panic's
  message appears in it; expect only the abort stack.
- **Windows:** Windows Error Reporting; local dumps are **off** by default, need an administrator
  to enable, and then go to `%LOCALAPPDATA%\CrashDumps`
  (<https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps>).
- **Linux:** the core pattern decides; with systemd, `coredumpctl`. For Flatpak,
  `flatpak-coredumpctl` (<https://github.com/flatpak/flatpak/blob/main/scripts/flatpak-coredumpctl>).
  A core dump holds the process's memory, mail included (THREAT-MODEL, "memory dump", accepted).

### Rust crates

| Crate | Adoption | Licence, last release | Network | What it does |
| --- | --- | --- | --- | --- |
| `human-panic` 2.0.9 | 16.7 M, 2.8 M in 90 days, 348 dependents, 1,855 stars | MIT or Apache-2.0, 2026-12-18 | none | Release-only hook; TOML report in the temp directory with the **panic message** and a backtrace; prints English to stderr. Made for command lines |
| `crash-handler` 0.8.1 | 6.4 M, 3.1 M in 90 days, 15 dependents; Embark (196 stars) | MIT or Apache-2.0, 2026-09-25 | none | A callback on SIGSEGV, SIGABRT and the like, Windows and Mach exceptions; `unsafe` to attach, async-signal-safe code only |
| `minidumper` 0.11.0 + `minidump-writer` 0.15.0 | 5.0 M / 5.7 M, 9 dependents each | MIT or Apache-2.0, 2026-07-20 / MIT, 2026-12-17 | local IPC only | A second process writes a minidump. Holds memory, so mail |
| `sentry` 0.49.6 | 79 M, 23 M in 90 days, 159 dependents, 760 stars | MIT, 2026-11-16 | **sends** to a server | Against "nothing without the user's act" |
| `color-eyre` 0.6.5 | 87.8 M, 2,251 dependents | MIT or Apache-2.0, 2025-05-30 | none | A coloured terminal report for `eyre`, which `Error_Handling.md` rejects |

### The small ways, and what a C++ segfault leaves

| Option | After a Rust panic | After a segfault in Qt |
| --- | --- | --- |
| Hook writes a record (location) and aborts; next start shows a banner with "See the log" | banner and location | **nothing of ours**: no hook runs, no banner. Platform's report only |
| A "running" marker made at start, removed on clean exit | banner, no detail | banner, no detail. Also fires after kill, power loss, out of memory, and a log-out that skips the clean exit |
| Both: marker says that, record says where | banner and location | banner, no detail |
| `crash-handler` writing a record | as the hook (SIGABRT too) | signal and no more |
| KCrash + DrKonqi | Plasma's report | Plasma's report; nothing elsewhere |
| Platform's reporter only | stack, unsymbolicated | the same |

Qt's `qFatal` (for example a missing platform plugin) is neither a Rust panic nor a segfault;
only an installed message handler or the marker sees it. A panic hook must itself not panic, and
should write with `std`, not through a subscriber whose lock the panicking thread may hold. The
record is one per crash, so keep only the last (bounded). The start after a crash must survive a
truncated record.

## 6. Privacy: may a panic's message be written?

`Private<T>`'s `Debug` prints `<private>` and it has no `Display`
(`domain/src/private.rs`); the domain's private text types print their type name only
(`domain/src/text.rs:126-183`); our error enums carry no strings (`Error_Handling.md`, rule 2);
passwords are `SecretString`. That guards **our** values. It does not make a message safe:
- dependencies panic with whatever they like, and our lints (`indexing_slicing`, `string_slice`)
  do not apply to them;
- `unwrap`/`expect` on a third-party `Result` formats its `Debug`, and `FromUtf8Error` holds the
  bytes, `serde_json` errors quote values, `rusqlite` errors can quote SQL and values;
- std's own string-slicing panic now quotes one character, not the string
  (`core/src/str/mod.rs:84-129`);
- `assert_eq!` prints both values; a bare `String` or `QString` in one would print.

So the message is **not safe by type** and should not go to the file under rule 10. The location
(`file:line:column`) is safe for the user. In a dependency it holds the build machine's cargo
path, and so the builder's account name; cut it to the crate-relative part. The payload can still
go to stderr through the default hook, which the shared file never reads.

## Not confirmed

- Where a Finder-launched or desktop-launched process's stderr ends up (macOS; GNOME, Plasma).
- The folder opening through the Flatpak portal, and the `.ips` contents for our abort.
- That the `qt_message_output` binding builds at our pin (read; KDAB used CXX-Qt 0.8).
- Flatpak app id, and therefore the real path under `~/.var/app`.
- CXX-Qt support for a value type that would carry a code with its parameter.

## What this means for the stage

1. **Names of codes.** Pick: a `const fn name()` on each core enum, shown in brackets and logged.
   One table, no dependency, renames of variants do not change it. Show no parameter at first
   except where the words need it (`most`); log SQLite's result code.
2. **Start-up failures.** `StartError` needs codes and a window (or at least the log), or LG-05
   and S3 do not hold where they matter most. Pick: codes plus the existing start window.
3. **Who emits.** Pick: runtime and shell; `RowFault` logged by the shell's model once per row id
   (bounded), so the store stays silent.
4. **One log.** Pick: a Rust layer into `qt_message_output` (no shim, rule 5 as written) **and** a
   second layer writing our own file with only `tracing` events and the panic location. No Qt
   handler: Qt's free text is not safe to share. Cost: Qt warnings are not in the shared file;
   if they are wanted, record only their category and level, which needs a shim file. The
   developer should decide, since rule 5 says "one log".
5. **The writer.** `file-rotate` (size bound and 0600; brings `flate2`) against about 60 lines of
   our own. `tracing-appender` does not bound size, against P12. Pick `file-rotate` if the
   developer accepts `flate2`; it is the adopt-first answer.
6. **Order and modes.** Pick: store first, then the log file in the same directory at 0600; a
   start-up failure appends one line without rotating.
7. **Seeing it.** Pick: the window of last lines with Copy, Save and Open Folder; it is what
   LG-06 asks. If time is short: Open Folder and Save, with LG-06 then unmet.
8. **After a crash.** Pick: marker plus a panic hook that records the location only, and a banner
   with "See the log". No KCrash, no crash crate, no minidump: nothing new is linked, nothing is
   sent, and a Qt segfault still raises the banner. The platform's own report stays available.
   Record the choice for `THREAT-MODEL`'s open item "KDE's crash handler hands a crash to another
   program" (L5): not linked.
9. **Symbols.** Keeping split symbols for releases is what makes any platform report readable;
   that belongs to packaging (a later stage), as an issue if the developer agrees.
10. **Evidence to plan:** the four `tracing` planted violations; a planted fault seen in the file
    and as a banner; a planted panic whose message holds a marker string that must not appear in
    the file; `PLATFORMS.md`'s "What a crash leaves behind" row filled by running one.
