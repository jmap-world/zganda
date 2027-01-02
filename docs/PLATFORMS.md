# Platforms

What differs by platform, and how each difference is met. Stage 0 begins the list (rule 24 of
the umbrella specification). The gate covers Linux on arm64 and x64, for every pull request, and
macOS 26 on arm64, on the host for every stage and in CI weekly and on request; the last
column is on paper, for stage 36 (Linux on x64) and stage 62 (Windows) to work through. "Seen"
marks what was observed on the macOS host or in `zganda-linux`, recorded in the verification log
of `docs/ANALYZER-CONFIG.md` (2026-12-08) or of `docs/TESTING.md` (2026-12-09); "read" marks what
was taken from documentation. What each library of the generator and the oracle claims for Linux on
x64 and Windows is in `docs/DEPENDENCIES.md`. Linux on x64 is built by the gate and on the
developer's amd64 desktop (below); the last column is updated as stage 36 works through it. On
Windows, x64 and arm64, CI builds, links and starts the program weekly and on request, against the
variants `platform.toml` pins, and runs no test group yet.

| What differs | macOS | Linux | Linux on x64 and Windows, on paper |
| --- | --- | --- | --- |
| Where Qt and the KDE libraries come from | `zganda-platform`'s variants, static and prebuilt, pinned by digest in `platform.toml`: the debug variant for daily work and the gate, the release variant for release builds. `just platform [debug\|release]` verifies the index's provenance and unpacks it into `build/platform/macos-arm64-<kind>/`, on the host and in CI alike | KDE's Flatpak SDK, `org.kde.Sdk//6.12`, whose libraries are shared, for the linker Flatpak's LLVM extension, and the SDK's extension of translations, each pinned by its commit in `platform.toml` for each architecture. `just platform` installs them, on the developer's machines and in CI alike, and builds inside the SDK the one library it does not carry, `kirigami-app-components`, shared, into `build/platform/app-components/` | The same SDK on x64; on Windows, `zganda-platform`'s `windows-x64-debug` and `windows-arm64-debug` |
| The directory of the program's data, which the runtime takes from `dirs` | `~/Library/Application Support/zganda` (read, `dirs`' source) | `zganda` under an absolute `XDG_DATA_HOME`, else under `~/.local/share`; in a Flatpak sandbox that is `~/.var/app/<id>/data/zganda` (read) | As Linux on x64; on Windows, `zganda` under the user's local application data, as `SHGetKnownFolderPath` names it (read) |
| The compiler | The clang of the variant's LLVM toolchain, named by `CC` and `CXX` in the variant's environment | The SDK's GCC | The SDK's GCC on x64; on Windows, MSVC, from the release of the Visual Studio Build Tools that the variant names and `platform.toml` pins (seen; below) |
| The linker | The system's, which rustc runs through `cc`, with the variant's `libLTO` | `lld`, from Flatpak's LLVM extension (below). The SDK has only GNU `ld.bfd`, with which CXX-Qt's objects do not link on arm64 (undefined `cxx_qt_init_crate_*`); CXX-Qt passes `-fuse-ld=lld` when `ld.bfd` is the default and it finds `lld` | On Linux amd64, the LLD that rustc carries does the final link; on Windows, MSVC's `link.exe`, named by its full path, since Git's `link` may come first on the path. It refuses a program whose unused code names a function no library holds, where Apple's drops that code (seen) |
| How the program finds Qt, the KDE libraries, their plugins and QML modules | They are linked into it, and it loads none from disk: `otool -L` names only libraries of the system (seen). The shell's build script takes what to link from CMake (`crates/shell/probe/`) | The loader finds the shared libraries, as the SDK's are the sandbox's own, and the action library's plugins carry a `RUNPATH` to its prefix (seen); the build gives the program the SDK's directories of plugins and QML modules, and the prefix's `lib/qml`, which `qmllint` is given too. A program built so runs inside the sandbox only | As Linux on x64; on Windows, linked into the program, as on macOS |
| How Qt's translations, and with them the direction of the layout, are found | KI18n loads Qt's catalogues as the application object is made, from the directory Qt's configuration names: a `qt.conf` the shell's probe compiles into the program as a resource, since Qt without one looks in `/translations`. It names the variant's `translations/` (seen). Qt reads the resource before any file, so a bundle's own `qt.conf` is ignored without a message, and where that directory does not exist a Persian program is laid out from left to right. A packaged build therefore replaces the resource or leaves it out, ships `translations/`, and is checked where the build directory does not exist | The SDK's Qt knows its own directory, `/usr/translations/`. Its catalogues lie in the SDK's extension `org.kde.Sdk.Locale`, of which Flatpak installs English alone by default and `just platform` Persian beside it. Without Persian there, a Persian program is laid out from left to right (seen) | As Linux on amd64; on Windows, as on macOS (untried) |
| How the KDE libraries' translations are found | In two ways. KI18n's catalogues (`.mo`): the program names the variant's `share/locale/` for each library (seen). Catalogues in Qt's form (`.qm`), Kirigami's words among them: each library loads its own from `locale/` in the bundle's `Contents/Resources/`, or beside a program without a bundle, and no call names another place. A program run from `target/` has none there, so those words stay English (seen; with the directory there they are translated) | Where the system keeps them, `/usr/share/locale/`, whose files are in the same extension of the SDK (seen) | As Linux on amd64; on Windows, as on macOS, but the `.qm` ones are looked for in `data/locale/` beside the program (read) |
| The C++ library every part links | The system's `libc++` (`/usr/lib/libc++.1.dylib`; seen) | GCC's `libstdc++`, the SDK's | `libstdc++` on x64; on Windows, the runtime the variant is built with, linked statically (`/MT`, Rust's `crt-static`), in the debug variant too (seen) |
| The oldest macOS supported | 15.0, the `MACOSX_DEPLOYMENT_TARGET` of the variant's environment. Unset, the cc crate takes the SDK's version | Not applicable | Not applicable |
| The macOS SDK every compile uses | The one `xcrun --sdk macosx --show-sdk-path` names, which `just platform` writes into the variant's environment as `SDKROOT`. On the host, without Xcode, that is the Command Line Tools' | Not applicable | Not applicable |
| Where CMake looks for packages | The shell's probe takes them from the variant alone: it is told to ignore `/opt/homebrew` and `/usr/local` | The probe does not run: the build script names the shared libraries itself | The same as Linux on x64; on Windows, the variant, with two things it does not hold, `gettext`'s programs and `pkg-config` (seen; below) |
| Where the window's menu is drawn | The system menu bar, Qt's native one under the desktop style. Qt gives an action named "Quit" the quit role from its text and moves it into the application menu, as macOS expects, and macOS hides a menu the move leaves empty: the window's "File" with "Quit" shows as "Quit zganda" at the end of the "zganda" menu (the developer saw the menu in the system menu bar during the start-up measurement runs; the controller read the menu bar through System Events for the debug and the release build, 2026-12-08) | Not seen in stage 0, which runs the window on Linux only under the `offscreen` platform | Not seen; outside macOS, Qt Quick draws the menu bar in the window (read) |
| Whether Qt's QML engine could reach the network | No: the variant's Qt is built without QML networking, and the shim's refusing factory compiles to nothing. An image with a remote address stays `Loading` | Yes, so the shim's refusing factory answers every request with an error, and such an image ends in `Error` | As Linux on x64; on Windows, as on macOS |
| Where `qmllint` and `qmlformat` come from | The variant's Qt for the build machine, whose `host/bin` mise puts on `PATH` | The SDK's own, in its sandbox | As Linux on x64; on Windows, the variant |
| What the scripts need | Bun | Bun | Bun, which publishes builds for both (read) |
| What the .NET SDK needs from the system | Nothing beyond macOS: `just oracle` builds on the host with the SDK mise installs (seen) | ICU: without it every `dotnet` command stops with `Couldn't find a valid ICU package installed on the system` (seen in `zganda-linux`, where `sudo apt-get install -y libicu78` fixed it). CI's `checks` job installs no ICU of its own and relies on the runner image's, owed to CI's first run | ICU on Linux x64 too; on Windows, to be seen |
| What `reuse` needs to read files' encodings | Homebrew's `libmagic`, in the `Brewfile` | Ubuntu's `libmagic1t64`, which CI's `checks` job installs | The same library on x64, which Fedora names `file-libs`; on Windows, to be seen |
| How a process that ended on a signal is recognised | Unix's signal number in the exit status (`ExitStatusExt::signal`); the abort tests require `SIGABRT` | The same | The same on x64; on Windows a process that aborts ends with a status code, not a signal (read), so the abort tests need another check |
| Instruction counts of the benchmarks | None: Valgrind supports Darwin only on x86 and x64, up to macOS 13 (read, valgrind.org's list of platforms). `gungraun` builds, so `zganda-bench`'s instruction-count benchmark compiles and is linted, but it is not run | Valgrind 3.26.0, Ubuntu's package, in `zganda-linux` (`sudo apt-get install -y valgrind`), and `gungraun-runner`, which `mise.toml` installs on Linux only at the version of the `gungraun` library: `mise exec -- cargo bench -p zganda-bench --bench parse_instructions` gives the count (seen) | The same on Linux x64, where Valgrind supports AMD64 (read); none on Windows, which Valgrind does not support (read) |
| The fuzzer | Not run: `just fuzz` and `just fuzz-min` refuse, naming `zganda-linux`. On the host libFuzzer got no hint from a comparison of several bytes at once (seen) | Runs: `fuzz.yml` on the Linux runner, weekly and on request, and `just fuzz` by hand; about 1.4 million inputs a second in `zganda-linux`, where the comparison the host missed was found within a second (seen) | Linux x64: libFuzzer's documentation lists it (read). Windows: cargo-fuzz's README says it does not run there and the Rust Fuzz Book says it does, through MSVC's AddressSanitizer (read); the fuzzer would stay on Linux |
| Wall-time benchmarks | Where a budget is measured: on mains power, with nothing else running (`docs/TESTING.md`, Benchmark records) | Information only: `zganda-linux` is a virtual machine, and its record says so (seen) | Information on a shared runner; stage 62 names a Windows reference machine if a budget needs one |
| How a benchmark record describes the machine | `sysctl`, `sw_vers` and `pmset`: model, chip, memory, cores by kind and power source (seen) | `lscpu`, `/etc/os-release`, `/proc/meminfo` and `systemd-detect-virt --vm`, which answers for a virtual machine only and not for the container a build runs in. In `zganda-linux` neither the chip nor the kinds of core can be read, so the record leaves them out, gives the number of processors, and carries the description of the host that the caller gives (seen). `zganda-linux` is an OrbStack machine that systemd sees as a container (`lxc`), so `--vm` answers `none` there and the record says `virtual: false`: the description of the host says what it runs on | The same on Linux x64; on Windows, PowerShell's `Get-CimInstance`, on paper |
| The oracle under `oracle/` | `just oracle` and the slow test over 20,000 messages pass (seen) | The same, with ICU installed (row above): `just oracle` in 2.1 s, then the slow test in 3.6 s, with no difference from the records and no major or critical violation (seen); the program's output for the same message files is the host's, byte for byte | Microsoft publishes the SDK for Linux x64 and for Windows; not run |
| The corpus replay and the generator | Run in the fast group; the million messages total 3,901,035,943 octets (seen) | Run, with the same total over the million (seen) | Plain Rust. The generator's bytes on x64 are unmeasured; its pinned output checks them at stage 36 |
| The container engine and the test servers | OrbStack's engine with Compose (engine 29.8.2, Compose 5.5.0; seen). The servers run on the host only, by `just servers-up`, and never in `zganda-linux`, which has no engine | The runner's own engine, on `ubuntu-26.04-arm`, by `live.yml`. Not in `zganda-linux`. Unshown until that workflow first runs | Linux on x64: the images of Stalwart, Cyrus, Dovecot, Mailpit, Radicale, Toxiproxy and the Java runtime publish amd64 (read), and our images of James and of Postfix, on Alpine's multi-architecture base, build for the machine they are built on; all seven servers ran on the Linux amd64 desktop under Docker 29.9.3 with Compose 5.7.0, and `just live` passed there (seen). Windows needs a Linux container engine, settled at stage 62 |
| The live tier | Runs by `just live` when a task checks its servers | Weekly and on request, by `live.yml` | Linux amd64: runs by `just live` on the desktop beside its Docker engine, outside the SDK's sandbox |
| Reaching a container by its own address | Works: OrbStack routes to it (seen), so the proxy's breaks connect to the proxy container's own address | Expected on a native engine's bridge network; unshown | Unknown |
| A reset or a refusal through a published port | Arrives as an ordinary close (seen), so no break is shown through one | Unshown | Unknown |
| A host port that another program already holds | OrbStack starts the container anyway and leaves the port dead, with no message to read, so `servers-up` tries to listen on each of a service's published ports first and refuses, naming the server and the port (seen) | A native engine reports `address already in use`, which the script also maps to the same refusal; its own `docker-proxy` holds the project's ports, so a service already running is not tried. Unshown | Unknown |
| Who may read a file mounted into a container | The container's user is not ours, so a mounted file is mode 0644, inside `build/servers/` and each server's directory at mode 0700, which keeps the files from other users of the host. The keys of the servers, the password files and James's keystore are such files; the certificate authority's key is not mounted and stays 0600 (seen) | A native engine keeps the host's owner and mode on a bind mount, so a container's non-root user needs the 0644. Reasoned from the images, unshown | Unknown |
| The OpenSSL the scripts call | The scripts run `openssl` by name, and macOS's own is LibreSSL 3.3.6, which has neither `-noenc` nor `req -CA`, so Homebrew's `openssl` (4.1.1 on the host) must come first on `PATH`, as Homebrew's setup puts it. Nothing in the repository installs or checks it (seen) | The runner's | Windows ships `curl`; neither it nor OpenSSL was tried |
| The recorder of exchanges and the checks | Bun, at the pin in `mise.toml`, on its own sockets and TLS; `curl` for the checks that use it, the host's | The same, with the runner's `curl` | Linux amd64: Fedora's own `curl` is built on `libcurl-minimal`, which has no IMAP or SMTP, so every check of `servers-up` failed with `Protocol "imaps" not supported`; a `curl` with them, Fedora's full `libcurl` or Homebrew's, must come first on `PATH` (seen). Windows: not tried |
| The million-message account | Here, and on the Linux amd64 desktop; never started in CI | Not built | Linux amd64: loaded and counted by `just live`. Under Docker the load stops about every 20,000 messages, since the loader opens a connection for each request and the sockets left in `TIME-WAIT` use up Docker's forwarded ports; run again after about 70 s, it resumes (seen) |
| The fast tests of the corpus and the register | Run | Run | Plain Rust |
| Certificate revocation | Checked by the system's verifier, through `rustls-platform-verifier` (its 0.7.1 README) | Not checked: the crate falls back to `webpki` with no revocation data, stated under "Not defended" in `docs/THREAT-MODEL.md` and examined again at stage 66 | Windows: checked by the system's verifier (read); Linux x64 as Linux |
| A change to the trust store | Seen at the next verification: the system decides each time (read) | Read once when the program starts; a change needs a restart (read) | Windows as macOS (read); Linux x64 as Linux |
| What a crash leaves behind | To be recorded when a later stage first plants a crash | The same | The same |
| The scene graph's renderer, named in every list measurement | Metal, at 120 Hz on the host's display (seen, the records of 2027-01-01 in `benchmarks/`) | No desktop in `zganda-linux`; the Qt Quick tests run there on the `offscreen` platform | Linux x64: OpenGL on GNOME Wayland, at 60 Hz (seen, the records of 2026-12-18). Windows: Direct3D, on paper |
| A window that cannot be seen | A measurement once got no frame from the million-row page on, most likely because the window was covered, which macOS then stops drawing; `just measure-lists` therefore fails a scenario in which the window drew no frame (seen) | Not measured | Linux x64: not seen on GNOME Wayland |
| The hop from a selection on the GUI thread, through the core's thread, to its change applied | A median of 4.4 to 5.8 ms and 28.5 ms at worst, at scale factors 1, 1.5 and 2, the host in use by other work (seen, the records of 2027-01-01 in `benchmarks/`) | Not measured: `zganda-linux` has no desktop | Linux amd64: a median of 9.0, 13.8 and 15.1 ms at pixel ratios 2, 3 and 4, and 18.9 ms at worst, idle (seen, the records of 2027-01-02). Windows: on paper |
| What the program does when its last window closes | It ends, which is Qt's default: a window accepts its close, and Qt ends the event loop after the last one (seen) | The same default (read) | The same default (read). Stage 12 decides for each |
| The resident memory a measurement records | `ps -o rss=` (seen) | The same | Linux x64: the same (seen). Windows: the process memory counters, on paper |
| What a forced commit of the store does | `F_FULLFSYNC`, through SQLite's `fullfsync` and `checkpoint_fullfsync`, which the store turns on everywhere | `fsync`; SQLite ignores the two settings where the ordinary flush is the strongest. No code of ours differs | Linux x64 as Linux. Windows: `FlushFileBuffers`, chosen inside SQLite's own platform layer by the same setting (read) |
| Who may read the store's files | The owner, by mode: 0700 on the directory and 0600 on `zganda.lock` and `zganda.sqlite3` at creation, and SQLite gives `-wal` and `-shm` the database file's mode. `crates/store/src/file/unix.rs` sets them, chosen by `file.rs`, and a test reads them back (seen) | The same (seen) | Linux x64 as Linux. Windows: whoever the access list inherited from the user's local application data admits, which is the user, the system and administrators. `crates/store/src/file/windows.rs` sets no list of its own (read). An owner-only list needs calls the store may not make, since it forbids `unsafe`; stage 62 places them behind a port |
| The lock that keeps a store's directory to one store | `File::try_lock` on `zganda.lock`, which is `flock` with `LOCK_EX` and `LOCK_NB` (read, the standard library's source); a second opening from the same process and from another is refused, and a killed process holds nothing (seen). It is advisory: it binds only programs that ask for it, so SQLite's shell still reads the database while a store has it open (seen) | The same (read) | Linux x64 as Linux. Windows: `LockFileEx` with `LOCKFILE_EXCLUSIVE_LOCK` and `LOCKFILE_FAIL_IMMEDIATELY` over the whole range (read). A lock there is mandatory: the system refuses another handle's reads and writes of the locked range. The file holds nothing and no program reads it, and the lock is not on the database file, so this stops nobody but a program that copies the directory while the store is open, at that one file |
| Where the database may live | A local file system. A WAL database on a network file system is not supported (SQLite's documentation), and the store does not detect one | The same | The same |
| Where the log file is | `~/Library/Application Support/zganda/log/zganda.log` | `zganda/log/zganda.log` under `$XDG_DATA_HOME`, else under `~/.local/share` | Linux amd64 as Linux. Windows: `%LOCALAPPDATA%\zganda\log\zganda.log` |
| How the folder of the log files is opened | Qt's `QDesktopServices`, which calls `NSWorkspace` (read, `qcocoaservices.mm`) | Qt's `QDesktopServices`, which uses the desktop portal in a sandbox and otherwise the desktop's own opener, such as `xdg-open` (read, `qdesktopunixservices.cpp`) | Linux amd64 as Linux. Windows: Qt's `QDesktopServices`, which calls the system's shell (read, `qwindowsservices.cpp`) |
| Where Qt's messages go, the program's events among them, when standard error is no terminal | Both the system's unified log and standard error. With `OS_ACTIVITY_DT_MODE`, `ACTIVITY_LOG_STDERR`, `CFLOG_FORCE_STDERR` or `CFLOG_FORCE_DISABLE_STDERR` set, Qt writes nothing to standard error itself (read, `qcore_mac.mm` and `qlogging.cpp`) | Standard error, or the journal where Qt was built for it (read); which the SDK's Qt is, is not checked | Linux amd64 as Linux. Windows: the debugger's output, with no console (read) |
| Building SQLite | `rusqlite`'s `bundled` compiles SQLite, at the version [`DEPENDENCIES.md`](DEPENDENCIES.md) pins `rusqlite` to, with the C compiler CXX-Qt already needs, the variant's clang; the system's SQLite is not used | GCC (seen); the system's SQLite is not used | GCC on Linux x64 (seen). Windows ships no SQLite; MSVC (read, `rusqlite`'s README) |
| The store's benchmarks and records | `just bench` and `just measure-store` (seen); each record names the file system it was taken on, APFS on the host, since a flush costs what the file system and the drive make it cost | `just bench` in `zganda-linux`, whose instruction counts set the store's and the models' hard limits (seen) | Linux x64: `just measure-store` only, on btrfs (seen). `just bench` does not run there: the models' Gungraun hard limits are arm64 counts taken in `zganda-linux`, and on amd64 three exceed them, 124 > 100, 24,502 > 12,000 and 110,058 > 98,000 (seen). A record reports `power: unknown`, since it reads no power source on any Linux machine (seen). Windows: not run |
| What Tab reaches | Text fields and lists, and every other control, the dividers between panes among them, only when "Keyboard navigation" is on in System Settings, Keyboard (read, `qcocoatheme.mm`, `TabFocusBehavior`). On `offscreen`, where the tests run, every control (seen) | Every control (seen, on `offscreen`) | Linux amd64 as Linux. Windows: every control (read, `qplatformtheme.cpp`) |
| The platform's accessibility tree | Read with System Events through `osascript` (`docs/superpowers/research/stage-06/ax-tree.applescript`), and by ear with VoiceOver; rows arrive as static text, and `AXExpanded` reaches a tree row (seen) | `zganda-linux` has no desktop session; the slow trial that reads what Qt computes, in-process on `offscreen`, was seen run on the host only | Linux x64: AT-SPI read with `pyatspi`, and Orca 50.3 by ear; rows arrive as list items with the selected, focused, expandable and expanded states (seen, `docs/superpowers/research/stage-06/accessibility-evidence.md`). Windows: UI Automation, on paper |

## QML compiled ahead of time

CXX-Qt runs Qt's `qmlcachegen` on the files of `crates/shell/qml/`, which compiles to C++ the
bindings and functions whose types it knows. What is left is bytecode, and how that runs differs by
platform:

- **Where Qt has a QML JIT:** on Linux, amd64 and arm64, and on Windows x64. Qt has none on macOS
  arm64 or on Windows on Arm, where bytecode runs in the interpreter.
- **Which import of the controls is compiled.** The source says
  `import QtQuick.Controls as Controls`, as KDE programs write it. The Linux build compiles it as it
  is, so the style is chosen when the program starts, and the compiler knows no type of the
  controls. A static build, on macOS and Windows, links one style only, so `crates/shell/build.rs`
  gives CXX-Qt copies of the files in which that line is
  `import QtQuick.Templates as Controls; import org.kde.desktop as Controls`. On macOS arm64, 103 of
  the 123 bindings and functions then compile to C++; with the import of the source 38 do, as on
  Linux (seen).
- **No binding that goes through a `Kirigami.Action` is compiled,** on any platform: the type's own
  file takes its base from `QtQuick.Controls`, whose style the compiler does not know. Bindings
  through a `Controls.Action` are compiled in a static build, one bound to the action library
  included (seen).
- **How the compiler finds Qt's QML modules.** A variant carries a `qt.conf` beside its host tools
  that names the directory; the SDK's tools know their own. Without it every file is left as
  bytecode and the build still succeeds, so a test checks the result
  ([`TESTING.md`](TESTING.md), Item models and the event loop).

A binding compiled to C++ gives Qt's locale a `QDateTime` as it is, and the locale writes it in the
time zone it carries; the interpreter first makes a JavaScript date, which is in local time. The
models therefore hand QML every date in local time, which reads the same through both.

## Windows

`.github/workflows/windows.yml` builds the programs on `windows-2025` (x64) and `windows-11-arm`,
then starts `zganda.exe` on the `offscreen` platform and fails when it ends by itself or reports a
fault, and runs `zganda-cli.exe`, which must succeed and report no account. It runs weekly, from
`all-tests.yml`, and on request; it is not part of `ci.yml`, and a pull request does not wait
for it. What the build needs beside the variant, which `tools/platform.ts` checks or finds:

- **MSVC, at the version the variant records.** Microsoft does not allow it to be redistributed, so
  `bun tools/platform.ts msvc <directory>` downloads the pinned installer, and the workflow installs
  it beside the runner's own Visual Studio. `platform.ts fetch` runs after `vcvarsall.bat`, since
  the variant's environment file names the linker found then.
- **`msgfmt` and `msgmerge`,** which KI18n's package requires: MSYS2's, in `C:/msys64/usr/bin`.
- **`pkg-config`,** which KArchive's package calls for zstd: Strawberry Perl's, in
  `C:/Strawberry/perl/bin`. It is run by the `perl.exe` beside it: its `.bat` file runs the first
  Perl on the path, and Git's cannot open a Windows path.

GitHub's images hold the last two on both processors.

Open:

- **The pinned variants are older than the code.** They carry neither KItemModels nor
  `kirigami-app-components`, which the shell's probe requires, so the build stops there until their
  pins move. What differs on Windows in the finding of translations is untried for the same reason.
- **The store sets no access list of its own** (above), and `zganda-testkit`, whose programs are
  test tools, is left out of the build.
- **No test is built.** Those of `zganda-store` read Unix modes, and those of `zganda-test-abort` a
  signal, through `std::os::unix`, so neither would compile.
- **The MSVC pin has no Renovate source.** It moves by hand, in the change that moves the Windows
  variants to another compiler; `platform.ts check` refuses a compiler other than the one the
  variant records, so an update that forgets it fails.
- **Warnings as errors are untried:** the gate's `ZGANDA_GATE=1`, which gives MSVC `/WX`, has not
  been run there.
- **An argument beyond ASCII reaches Qt altered.** The program gives Qt UTF-8, which Qt reads in
  the system's code page. No argument of the program has a meaning yet.

## Linux: KDE's Flatpak SDK

Every Linux machine, the developer's two and CI's runner, builds and tests inside KDE's Flatpak SDK,
`org.kde.Sdk//6.12`, used as a shell: it holds GCC, Qt 6.12 and KDE Frameworks 6.33 as shared
libraries, the same everywhere. Its one linker is GNU `ld.bfd`, so `lld` comes from Flatpak's LLVM
extension, `org.freedesktop.Sdk.Extension.llvm23//26.08`, whose programs `tools/sdk.ts` puts last on
the sandbox's path: every other tool the SDK has stays the SDK's. The translations of Qt and the KDE
libraries come from the SDK's own extension, `org.kde.Sdk.Locale`: `just platform` installs the
languages `platform.toml` names beside English and those already there, and leaves Flatpak's own
language settings as they are. `platform.toml` pins the SDK and both extensions by commit, one for
each architecture.

The SDK does not carry `kirigami-app-components`, so `just platform` builds it inside the SDK, with
the pinned CMake and Ninja, into `build/platform/app-components/`, from the source archive whose
commit and hash `platform.toml` pins. The build is stamped with the library's commit, its patch's
hash and the SDK's commit, and the recipes refuse a missing or stale one, so a change of any builds
it again. The pin is the commit that `zganda-platform`'s recipe of the library names for macOS and
Windows.

The source is changed first by `patches/kirigami-app-components/settings-by-keyboard.patch`, which
makes the settings pages and the shortcut editor work from the keyboard and as pages of a window;
a patch that does not apply stops `just platform`. It serves Linux alone:
`zganda-platform`'s recipe of the library does not apply it, though the file is made to fit there
too.
When the pin moves to a commit that holds the fixes, the patch goes, with the step in
`tools/sdk-library.ts` that applies it, its entry in [`REGISTER.md`](REGISTER.md) and its licences.

- **Setting a machine up:** Flatpak from the system's packages and mise; then, in the checkout,
  `mise install`, `mise exec -- just setup` and `mise exec -- just platform`. The last installs the
  SDK and its extensions for the user, with no root, and builds the action library.
- **Running a recipe:** `mise exec -- just in-platform <recipe…>` runs the recipes inside the SDK's
  sandbox. The recipes that compile, lint, format or test need it, since Qt and the KDE libraries
  exist only there; they refuse, naming `just platform`, when the SDK is not the pinned one. The
  recipe does the same work on every system, so CI's steps use it too; on macOS and Windows it runs
  the recipes as they are.
- **The tools come from mise,** as everywhere; its binaries are visible in the sandbox.
- **The sandbox has a `/tmp` of its own:** a file another program leaves in the system's `/tmp` is
  not seen inside, nor the other way round. It is held in memory and has a tenth of the machine's,
  so a recipe builds under `target/`, never there.
- **`tools/sdk.ts` does the work:** `fetch` and `check` behind the two recipes, `run -- <command>`
  for any one command, and `pin`, which writes the pins. `tools/sdk-library.ts` builds the action
  library.
- **Moving the pins:** no Renovate source moves them; `bun tools/sdk.ts pin` rewrites them from the
  installed commits. Flathub refuses a direct pull of a commit that is not the latest, so `fetch`
  installs the latest and then moves to the pinned one: a pin behind the latest costs one more
  download. The action library's pin has no Renovate source either: it moves by hand, in the change
  that moves `zganda-platform`'s recipe of the library to another commit of it.

What needs no Qt may run outside the sandbox: the repository checks, `just live`, which needs the
container engine, and the instruction counts, which need the machine's Valgrind. The servers'
scripts enter the SDK for one command only, the Cargo run of the mail generator `seed-mail`
(`tools/servers/mail.ts`), so that it reuses the target directory the gate's builds fill.

## The Linux machine

Linux on arm64 is built in the OrbStack machine `zganda-linux` (Ubuntu 26.04, arm64, no emulation),
created for this project; `sudo` inside it is allowed, since it is a machine of the project and not
the developer's Mac. The machine sees the Mac's checkout through OrbStack's mount of the Mac's home,
but builds in a clone of its own on the machine's disk, `~/zganda`
(`git clone /Users/admin/projects/jmap-world/zganda ~/zganda`): a Linux `cargo` or `bun install`
in the shared checkout would overwrite the Mac's `target/` and `node_modules/`, which hold each
platform's own binaries. Changes are made and committed on the Mac and taken into the clone with
`git -C ~/zganda pull`. Beside the SDK, the machine holds Valgrind, which only the instruction-count
benchmarks need (`sudo apt-get install -y valgrind`), and ICU, which the .NET SDK needs to start
(`sudo apt-get install -y libicu78`).

The machine shares the Mac's processors, so a run in it is no faster than one on the Mac, and
both slow down when they run at once. It runs no step of a stage's closing series: the host runs
`just ci` and the Linux amd64 desktop the slow group (below). It remains where instruction counts are taken.

Commands run there through a login shell and mise,
`orb -m zganda-linux bash -lc 'cd ~/zganda && mise exec -- just in-platform …'`. Both halves matter:
only a login shell reads `/etc/profile.d`, so a plain `orb -m zganda-linux …` lacks the file below,
and `mise exec` puts the tools of `mise.toml` on `PATH` without a shell hook. The file of the
machine's own:

- `/etc/profile.d/zganda-mise.sh` sets `MISE_CEILING_PATHS` to the directory above the Mac's
  checkout, so that mise does not read the Mac's own configuration through the mount. OrbStack
  mounts the Mac's home at the same path inside the machine, and mise looks for configuration in
  every directory above the one it runs in: without the ceiling, mise in the Mac's checkout read
  the Mac's `~/.config/mise/config.toml` and `~/mise.toml` and installed the Mac's global tools in
  the machine, Node among them, which this project runs nowhere (seen; removed again). The clone
  needs no ceiling: mise there reads the clone's `mise.toml` alone (`mise config ls`, seen), and
  the machine has no global configuration of its own.

## The Linux amd64 desktop

Linux on x64 is built on the developer's amd64 desktop (AMD Ryzen 9 7940HS, 8 cores and 16 threads,
92 GB of memory, Radeon 780M; GNOME on Wayland at a scale of 1.5), whose system is Bluefin, an
image-based Fedora that takes no packages of its own. None is needed: the SDK is installed for the
user, and mise comes from Homebrew. It builds in the checkout itself,
`~/projects/jmap-world/zganda`, which no other system shares, so no clone is needed:

```bash
cd ~/projects/jmap-world/zganda && mise exec -- just in-platform …
```

The recipes that need `GITHUB_TOKEN` take it from the developer's fish `just` wrapper, which reads
it from rbw (`fish -c 'just workflows'`); they run outside the sandbox, and the token is never
printed or exported.

At a stage's end this machine runs `just in-platform test-slow`, once, on the pushed commit. It also
takes what needs a quiet desktop: `just measure-lists`, and wall times when the host is busy
(`docs/TESTING.md`).
