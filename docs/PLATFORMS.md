# Platforms

What differs by platform, and how each difference is met. Stage 0 begins the list (rule 24 of
the umbrella specification). The gate covers macOS 26 on arm64 and Ubuntu 26.04 on arm64; the last
column is on paper, for stage 36 (Linux on x64) and stage 62 (Windows) to work through. "Seen"
marks what was observed on the macOS host or in `zganda-linux`, recorded in the verification log
of `docs/ANALYZER-CONFIG.md` (2026-12-08) or of `docs/TESTING.md` (2026-12-09); "read" marks what
was taken from documentation. What each library of the generator and the oracle claims for Linux on
x64 and Windows is in `docs/DEPENDENCIES.md`. Linux on x64 was first built, and passed the gate, in
the Fedora 45 distrobox `zganda-x64` (below, 2026-12-11); the last column is updated as stage 36
works through it.

| What differs | macOS | Linux | Linux on x64 and Windows, on paper |
| --- | --- | --- | --- |
| Where Qt comes from | Homebrew on the host; Qt's binaries in CI | Qt's binaries | Qt's binaries, by the same installer |
| The compiler | Homebrew's clang | GCC | GCC on x64; MSVC on Windows, as Qt's Windows binaries expect (to be confirmed at stage 62) |
| The linker | The one clang drives by default; CXX-Qt adds no choice | LLVM's `lld`, which CXX-Qt passes (`-fuse-ld=lld`) when it finds GNU `ld.bfd` the default (seen) | `lld` on x64; on Windows, what the MSVC toolchain uses |
| How the program finds Qt and the KDE libraries in development | Install names into the prefix and Homebrew's Qt | Run paths into the prefix and into Qt's library directory, which the installer puts outside the loader's path (`build-support/qmake.rs` sets the second) | Run paths on x64; on Windows, the prefix's `bin` directory on the search path, since Windows has no run path |
| The C++ library every part links | The system's `libc++` (`/usr/lib/libc++.1.dylib`), Homebrew's clang notwithstanding: one library across the program and the 35 images it loads from the prefix (seen) | GCC's `libstdc++`, one across the 103 objects the running program maps (seen) | `libstdc++` on x64; on Windows, the runtime of the MSVC toolchain Qt's binaries are built with |
| OpenMP's run-time library | Homebrew LLVM's `libomp`, which Kirigami links because its optional `find_package(OpenMP)` finds Homebrew's clang's (seen). Kept by the developer's decision of 2026-12-08: a packaged program must carry it (stage 35) | GCC's `libgomp`, linked by Kirigami (seen); a packaged program must depend on it | `libgomp` on x64; on Windows, whatever the source build finds, to be seen at stage 62 |
| The oldest macOS supported | 26.0, set by `MACOSX_DEPLOYMENT_TARGET` in `mise.macos.env`; Homebrew's Qt asks for no newer (seen). Unset, the cc crate takes the SDK's version | Not applicable | Not applicable |
| The SDK every compile uses | The one `xcrun --show-sdk-path` names. On the host, without Xcode, that is the Command Line Tools SDK, which is also Homebrew's clang's default, so nothing is set. CI's runner has Xcode, whose SDK xcrun names while Homebrew's clang defaults to another; the workflows set `SDKROOT` to xcrun's, or Apple's framework headers are not system headers to clang and KGuiAddons fails on `-Werror=undef` (seen on the first CI run) | Not applicable | Not applicable |
| What optional `find_package` calls in the KDE build can see | All of Homebrew's prefix, `/opt/homebrew`, because Homebrew's Qt lives there: an optional dependency present on the developer's Mac can enter the build unasked, as OpenMP did | Only the system's packages and the installer's Qt | The same as Linux on x64; on Windows, the source build's own search paths |
| What the KDE libraries need from the system | Homebrew's `gettext`: KI18n requires its `libintl` and its macros `msgfmt`. On the host it came only through Homebrew's Qt (`qtbase` needs `glib`, which needs `gettext`); it is named in the `Brewfile` and installed in CI's macOS jobs, where Qt comes from Qt's binaries (seen in the host's CMake caches). A Python 3 interpreter, which KI18n and Breeze Icons require, comes from the system or the runner image | The packages of `kde/linux-packages.txt`, for Wayland only, and 13 further Frameworks built on Linux alone (seen; below) | The same list on x64; on Windows, what the source build finds |
| Where the window's menu is drawn | The system menu bar, Qt's native one under the desktop style. Qt gives an action named "Quit" the quit role from its text and moves it into the application menu, as macOS expects, and macOS hides a menu the move leaves empty: the window's "File" with "Quit" shows as "Quit zganda" at the end of the "zganda" menu (the developer saw the menu in the system menu bar during the start-up measurement runs; the controller read the menu bar through System Events for the debug and the release build, 2026-12-08) | Not seen in stage 0, which runs the window on Linux only under the `offscreen` platform | Not seen; outside macOS, Qt Quick draws the menu bar in the window (read) |
| Where the helper is found | Beside the program, accepted when a Unix permission bit makes it executable | The same | The same on x64; on Windows, beside the program with the `.exe` suffix, which needs another test for "executable": `zganda-runtime` and `zganda-shell` use Unix-only interfaces of the standard library today (`std::os::unix`), so neither builds on Windows yet |
| What the scripts need | Bun | Bun | Bun, which publishes builds for both (read) |
| What the .NET SDK needs from the system | Nothing beyond macOS: `just oracle` builds on the host with the SDK mise installs (seen) | ICU: without it every `dotnet` command stops with `Couldn't find a valid ICU package installed on the system` (seen in `zganda-linux`, where `sudo apt-get install -y libicu78` fixed it). CI's `checks` job installs no ICU of its own and relies on the runner image's, owed to CI's first run | ICU on Linux x64 too: Fedora's `libicu` in `zganda-x64`, where `just oracle` then built (seen); on Windows, to be seen |
| What `reuse` needs to read files' encodings | Homebrew's `libmagic`, in the `Brewfile` | `libmagic1t64`, in `kde/linux-packages.txt`; CI's `checks` job, which installs no other package, installs it alone | The same package on x64; Fedora names it `file-libs`, with which `reuse lint` passed in `zganda-x64` (seen); on Windows, to be seen |
| How a process that ended on a signal is recognised | Unix's signal number in the exit status (`ExitStatusExt::signal`); the abort tests require `SIGABRT` | The same | The same on x64; on Windows a process that aborts ends with a status code, not a signal (read), so the abort tests need another check |
| Where CI's Qt comes from | Qt's binaries through install-qt-action with the aqtinstall release 3.3.0 (`aqtversion: "==3.3.0"` in each workflow), which Renovate moves (the developer's decision of 2026-12-08). The release fetched Qt 6.12.1 for macOS on the host (seen); through the action on the runner it is owed to CI's first run | The same; the release fetched Qt 6.12.1 for Linux arm64 too (seen) | The same installer |
| Instruction counts of the benchmarks | None: Valgrind supports Darwin only on x86 and x64, up to macOS 13 (read, valgrind.org's list of platforms). `gungraun` builds, so `zganda-bench`'s instruction-count benchmark compiles and is linted, but it is not run | Valgrind 3.26.0, Ubuntu's package, in `zganda-linux` (`sudo apt-get install -y valgrind`), and `gungraun-runner`, which `mise.toml` installs on Linux only at the version of the `gungraun` library: `mise exec -- cargo bench -p zganda-bench --bench parse_instructions` gives the count (seen) | The same on Linux x64, where Valgrind supports AMD64 (read); Fedora's `valgrind` is installed in `zganda-x64`; none on Windows, which Valgrind does not support (read) |
| The fuzzer | Not run: `just fuzz` and `just fuzz-min` refuse, naming `zganda-linux`, and `just test-slow` says the fuzz run belongs to Linux. On the host libFuzzer got no hint from a comparison of several bytes at once (seen) | Runs: `just fuzz`, 60 s a target at the end of `just test-slow`, which at a stage's end runs on the Linux amd64 desktop, and `fuzz.yml` on the Linux runner; about 1.4 million inputs a second in `zganda-linux`, where the comparison the host missed was found within a second (seen) | Linux x64: libFuzzer's documentation lists it (read). Windows: cargo-fuzz's README says it does not run there and the Rust Fuzz Book says it does, through MSVC's AddressSanitizer (read); the fuzzer would stay on Linux |
| Wall-time benchmarks | Where a budget is measured: on mains power, with nothing else running (`docs/TESTING.md`, Benchmark records) | Information only: `zganda-linux` is a virtual machine, and its record says so (seen) | Information on a shared runner; stage 62 names a Windows reference machine if a budget needs one |
| How a benchmark record describes the machine | `sysctl`, `sw_vers` and `pmset`: model, chip, memory, cores by kind and power source (seen) | `lscpu`, `/etc/os-release`, `/proc/meminfo` and `systemd-detect-virt --vm`, which answers for a virtual machine only and not for the container a build runs in. In `zganda-linux` neither the chip nor the kinds of core can be read, so the record leaves them out, gives the number of processors, and carries the description of the host that the caller gives (seen). `zganda-linux` is an OrbStack machine that systemd sees as a container (`lxc`), so `--vm` answers `none` there and the record says `virtual: false`: the description of the host says what it runs on | The same on Linux x64; on Windows, PowerShell's `Get-CimInstance`, on paper |
| The oracle under `oracle/` | `just oracle` and the slow test over 20,000 messages pass (seen) | The same, with ICU installed (row above): `just oracle` in 2.1 s, then the slow test in 3.6 s, with no difference from the records and no major or critical violation (seen); the program's output for the same message files is the host's, byte for byte | Microsoft publishes the SDK for Linux x64 and for Windows; not run |
| The corpus replay and the generator | Run in the fast group; the million messages total 3,901,035,943 octets (seen) | Run, with the same total over the million (seen) | Plain Rust. The generator's bytes on x64 are unmeasured; its pinned output checks them at stage 36 |
| Where the KDE prefix is built | `build/kde/prefix` on the host and in CI | `build/kde-linux/prefix` in `zganda-linux` (below); `build/kde/prefix` in CI | `build/kde/prefix` |
| The container engine and the test servers | OrbStack's engine with Compose (engine 29.8.2, Compose 5.5.0; seen). The servers run on the host only, by `just servers-up`, and never in `zganda-linux`, which has no engine | The runner's own engine, on `ubuntu-26.04-arm`, by `live.yml`. Not in `zganda-linux`. Unshown until that workflow first runs | Linux on x64: the images of Stalwart, Cyrus, Dovecot, Mailpit, Radicale, Toxiproxy and the Java runtime publish amd64 (read), and our images of James and of Postfix, on Alpine's multi-architecture base, build for the machine they are built on; all seven servers ran on the Linux amd64 desktop under Docker 29.9.3 with Compose 5.7.0, and `just live` passed there (seen). Windows needs a Linux container engine, settled at stage 62 |
| The live tier | Runs by `just live` when a task checks its servers | Weekly and on request, by `live.yml` | Linux amd64: runs at a stage's end, by `just live` on the desktop beside its Docker engine, outside the distrobox (seen) |
| Reaching a container by its own address | Works: OrbStack routes to it (seen), so the proxy's breaks connect to the proxy container's own address | Expected on a native engine's bridge network; unshown | Unknown |
| A reset or a refusal through a published port | Arrives as an ordinary close (seen), so no break is shown through one | Unshown | Unknown |
| A host port that another program already holds | OrbStack starts the container anyway and leaves the port dead, with no message to read, so `servers-up` tries to listen on each of a service's published ports first and refuses, naming the server and the port (seen) | A native engine reports `address already in use`, which the script also maps to the same refusal; its own `docker-proxy` holds the project's ports, so a service already running is not tried. Unshown | Unknown |
| Who may read a file mounted into a container | The container's user is not ours, so a mounted file is mode 0644, inside `build/servers/` and each server's directory at mode 0700, which keeps the files from other users of the host. The keys of the servers, the password files and James's keystore are such files; the certificate authority's key is not mounted and stays 0600 (seen) | A native engine keeps the host's owner and mode on a bind mount, so a container's non-root user needs the 0644. Reasoned from the images, unshown | Unknown |
| The OpenSSL the scripts call | The scripts run `openssl` by name, and macOS's own is LibreSSL 3.3.6, which has neither `-noenc` nor `req -CA`, so Homebrew's `openssl` (4.1.1 on the host) must come first on `PATH`, as Homebrew's setup puts it. Nothing in the repository installs or checks it (seen) | The runner's | Windows ships `curl`; neither it nor OpenSSL was tried |
| The recorder of exchanges and the checks | Bun, at the pin in `mise.toml`, on its own sockets and TLS; `curl` for the checks that use it, the host's | The same, with the runner's `curl` | Linux amd64: Fedora's own `curl` is built on `libcurl-minimal`, which has no IMAP or SMTP, so every check of `servers-up` failed with `Protocol "imaps" not supported`; a `curl` with them, Fedora's full `libcurl` or Homebrew's, must come first on `PATH` (seen). Windows: not tried |
| The million-message account | Here, and on the Linux amd64 desktop; never started in CI | Not built | Linux amd64: loaded and counted at a stage's end. Under Docker the load stops about every 20,000 messages, since the loader opens a connection for each request and the sockets left in `TIME-WAIT` use up Docker's forwarded ports; run again after about 70 s, it resumes (seen) |
| The fast tests of the corpus and the register | Run | Run | Plain Rust |
| Certificate revocation | Checked by the system's verifier, through `rustls-platform-verifier` (its 0.7.1 README) | Not checked: the crate falls back to `webpki` with no revocation data, stated under "Not defended" in `docs/THREAT-MODEL.md` and examined again at stage 66 | Windows: checked by the system's verifier (read); Linux x64 as Linux |
| A change to the trust store | Seen at the next verification: the system decides each time (read) | Read once when the program starts; a change needs a restart (read) | Windows as macOS (read); Linux x64 as Linux |
| What a crash leaves behind | To be recorded when a later stage first plants a crash | The same | The same |
| The scene graph's renderer, named in every list measurement | Metal, at 120 Hz on the host's display (seen, the records of 2026-12-18 in `benchmarks/`) | No desktop in `zganda-linux`; the Qt Quick tests run there on the `offscreen` platform | Linux x64: OpenGL on GNOME Wayland, at 60 Hz (seen, the same records). Windows: Direct3D, on paper |
| A window that cannot be seen | A measurement once got no frame from the million-row page on, most likely because the window was covered, which macOS then stops drawing; `just measure-lists` therefore fails a scenario in which the window drew no frame (seen) | Not measured | Linux x64: not seen on GNOME Wayland |
| The resident memory a measurement records | `ps -o rss=` (seen) | The same | Linux x64: the same (seen). Windows: the process memory counters, on paper |
| What a forced commit of the store does | `F_FULLFSYNC`, through SQLite's `fullfsync` and `checkpoint_fullfsync`, which the store turns on everywhere | `fsync`; SQLite ignores the two settings where the ordinary flush is the strongest. No code of ours differs | Linux x64 as Linux. Windows: `FlushFileBuffers`, chosen inside SQLite's own platform layer by the same setting (read) |
| Owner-only files of the store | Mode 0700 on the directory and 0600 on `zganda.lock` and `zganda.sqlite3` at creation, and SQLite gives `-wal` and `-shm` the database file's mode; `crates/store/src/file.rs`, the store's one `#[cfg(unix)]` module, sets them, and a test reads them back (seen) | The same (seen) | Linux x64 as Linux. Windows: an access-control list on the directory, which needs calls the store may not make, since it forbids `unsafe`; on paper, for stage 62 to place behind a port. The store does not build there until then |
| The lock that keeps a store's directory to one store | `File::try_lock` on `zganda.lock`, which is `flock` with `LOCK_EX` and `LOCK_NB` (read, the standard library's source); a second opening from the same process and from another is refused, and a killed process holds nothing (seen). It is advisory: it binds only programs that ask for it, so SQLite's shell still reads the database while a store has it open (seen) | The same (read) | Linux x64 as Linux. Windows: `LockFileEx` with `LOCKFILE_EXCLUSIVE_LOCK` and `LOCKFILE_FAIL_IMMEDIATELY` over the whole range (read). A lock there is mandatory: the system refuses another handle's reads and writes of the locked range. The file holds nothing and no program reads it, and the lock is not on the database file, so this stops nobody but a program that copies the directory while the store is open, at that one file |
| Where the database may live | A local file system. A WAL database on a network file system is not supported (SQLite's documentation), and the store does not detect one | The same | The same |
| Building SQLite | `rusqlite`'s `bundled` compiles SQLite, at the version [`DEPENDENCIES.md`](DEPENDENCIES.md) pins `rusqlite` to, with the C compiler CXX-Qt already needs, Homebrew's clang (seen); the system's SQLite is not used | GCC (seen); the system's SQLite is not used | GCC on Linux x64 (seen, Fedora 45). Windows ships no SQLite; MSVC, as Qt's binaries expect (read, `rusqlite`'s README) |
| The store's benchmarks and records | `just bench` and `just measure-store` (seen); each record names the file system it was taken on, APFS on the host, since a flush costs what the file system and the drive make it cost | `just bench` in `zganda-linux`, whose instruction counts set the store's and the models' hard limits (seen) | Linux x64: `just measure-store` only, on btrfs (seen). `just bench` does not run there: the models' Gungraun hard limits are arm64 counts taken in `zganda-linux`, and on amd64 three exceed them, 124 > 100, 24,502 > 12,000 and 110,058 > 98,000 (seen). A record taken inside the distrobox reports `virtual: false` on bare metal, since `systemd-detect-virt --vm` ignores the container, and `power: unknown`, since the record reads no power source on any Linux machine (seen: `--vm` is the fix of a record that said `virtual: true` there). Windows: not run |
| The platform's accessibility tree | Read with System Events through `osascript` (`docs/superpowers/research/stage-06/ax-tree.applescript`), and by ear with VoiceOver; rows arrive as static text, and `AXExpanded` reaches a tree row (seen) | `zganda-linux` has no desktop session; the slow trial that reads what Qt computes, in-process on `offscreen`, was seen run on the host only | Linux x64: AT-SPI read with `pyatspi`, and Orca 50.3 by ear; rows arrive as list items with the selected, focused, expandable and expanded states (seen, `docs/superpowers/research/stage-06/accessibility-evidence.md`). Windows: UI Automation, on paper |

## The Linux machine

Linux development runs in the OrbStack machine `zganda-linux` (Ubuntu 26.04, arm64, no emulation),
which the agent created for this project; `sudo` inside it is allowed, since it is a machine of the
project and not the developer's Mac. The machine sees the Mac's checkout through OrbStack's mount of
the Mac's home, but builds in a clone of its own on the machine's disk, `~/zganda`
(`git clone /Users/admin/projects/jmap-world/zganda ~/zganda`): a Linux `cargo` or `bun install`
in the shared checkout would overwrite the Mac's `target/` and `node_modules/`, which hold each
platform's own binaries. Changes are made and committed on the Mac and taken into the clone with
`git -C ~/zganda pull`. Qt is installed by aqtinstall into `~/Qt` inside the machine; it was
installed from the commit `4c759852…` that the workflows pinned at the time, before the release
3.3.0, which CI now uses, was seen fetching the same Qt for Linux arm64. The system packages
are listed in `kde/linux-packages.txt` (`sudo xargs -a kde/linux-packages.txt apt-get install -y`).
Valgrind, which only the instruction-count benchmarks need, is installed on its own (`sudo apt-get
install -y valgrind`) and is not in that list, which the KDE build and CI's gate install; so is
ICU (`sudo apt-get install -y libicu78`), which the .NET SDK needs to start.

The machine shares the Mac's processors, so a run in it is no faster than one on the Mac, and
both slow down when they run at once. It runs no step of a stage's closing series: the host runs
the planted violations and `just ci`, and the Linux amd64 desktop the slow group with the fuzzer,
`just live`, `just snapshots` and `just mutation main` (below, and `docs/TESTING.md`). It remains
where instruction counts are taken.

Commands run there through a login shell and mise,
`orb -m zganda-linux bash -lc 'cd ~/zganda && mise exec -- just …'`. Both halves matter: only a
login shell reads `/etc/profile.d`, so a plain `orb -m zganda-linux …` lacks the two files below,
and `mise exec` puts the tools of `mise.toml` on `PATH` without a shell hook. The two files of the
machine's own:

- `/etc/profile.d/zganda-mise.sh` sets `MISE_CEILING_PATHS` to the directory above the Mac's
  checkout, so that mise does not read the Mac's own configuration through the mount. OrbStack
  mounts the Mac's home at the same path inside the machine, and mise looks for configuration in
  every directory above the one it runs in: without the ceiling, mise in the Mac's checkout read
  the Mac's `~/.config/mise/config.toml` and `~/mise.toml` and installed the Mac's global tools in
  the machine, Node among them, which this project runs nowhere (seen; removed again). The clone
  needs no ceiling: mise there reads the clone's `mise.toml` alone (`mise config ls`, seen), and
  the machine has no global configuration of its own.
- `/etc/profile.d/zganda-kde.sh` puts `~/Qt/6.12.1/gcc_arm64/bin` on `PATH`, where `tools/kde.ts`
  and the Qt line of `just doctor` find `qmake`, and sets `ZGANDA_KDE_DIR=kde-linux`. The Qt
  version is written there a second time: it must move with `ZGANDA_QT_VERSION` in `mise.toml`.

`mise env` there sets neither `CC` nor `CXX` (absent, not empty), so the KDE build and the cc
crate use the system's GCC (seen, 2026-12-08).

### Two prefixes in one checkout

The machine sees the Mac's checkout, so a Linux build into `build/kde/prefix` would destroy the
Mac's. `mise.toml` therefore derives `ZGANDA_KDE_PREFIX` from `ZGANDA_KDE_DIR`, which defaults to
`kde`: the Mac and CI build into `build/kde/prefix`, the machine into `build/kde-linux/prefix`.
The driver keeps its downloads, sources and build trees beside the prefix (`build/kde-linux/…`),
so neither build touches the other's files. Each prefix carries its own stamp. The machine's
clone keeps the same arrangement (`~/zganda/build/kde-linux/prefix`); only Cargo's and Bun's
outputs, which have no such switch, needed the clone.

### The KDE libraries on Linux

Built for Wayland only. Each library's X11 support is switched off by its own option, in
`cmake_linux` of `kde/pins.toml`:

| Library | Options | Why |
| --- | --- | --- |
| KGuiAddons | `-DWITH_X11=OFF -DWITH_WAYLAND=ON` | X11 off; Wayland kept |
| KCrash | `-DWITH_X11=OFF` | X11 off |
| KWindowSystem | `-DKWINDOWSYSTEM_X11=OFF -DKWINDOWSYSTEM_WAYLAND=ON` | X11 off; Wayland kept |
| KGlobalAccel, KJobWidgets, KIO | `-DWITH_X11=OFF` | X11 off |
| KCoreAddons, KGuiAddons, KWidgetsAddons, KXmlGui, KNotifications, KJobWidgets | `-DBUILD_PYTHON_BINDINGS=OFF` | On by default on Linux only (macOS forces it off); needs PySide6 |
| Solid | `-DUDEV_DISABLED=ON` | UDev is optional and not needed to build it |
| KIO | `-DUSE_DBUS=OFF` | Leaves out KDBusAddons, which nothing else needs |

The desktop style's `find_package(X11)` is optional, has no option, and its result is not used.
Breeze 6.8.4 has no X11 option. No library in the prefix links an X11 or xcb library (seen with
`readelf -d`). `libgl-dev` brings the X11 headers onto the machine; nothing uses them. Qt's own
binaries do link `libX11`: `libQt6Gui` and the `offscreen` platform plugin of the installer's Qt
6.12.1 name it, and the running program loads it and `libxcb` (seen, 2026-12-08). The developer
accepted this at the checkpoint (2026-12-08): under Wayland the two are loaded but unused, and
dropping them needs a Qt built without xcb, which Qt's prebuilt binaries are not
(`docs/REGISTER.md`).

On Linux, Breeze requires KCMUtils and Kirigami Addons requires KGlobalAccel (developer,
2026-12-08). These, and what KCMUtils needs, are built on Linux only (`platforms = ["linux"]` in
the pin table): KCodecs, KItemViews, KGlobalAccel, KConfigWidgets, KXmlGui, KService, Solid,
KNotifications, KCompletion, KBookmarks, KJobWidgets, KIO and KCMUtils. KIO is built whole:
with `KIOGUI_ONLY`, its installed CMake configuration does not find KService, which KIOGui
links, and KCMUtils cannot configure. The Plasma Wayland protocols are a further tarball, for
KGuiAddons and KWindowSystem; they are built on every platform and install only protocol and
CMake files.

What each system package is for:

| Ubuntu (`kde/linux-packages.txt`) | Fedora (`kde/fedora-packages.txt`) | For |
| --- | --- | --- |
| `build-essential` | `gcc`, `gcc-c++`, `make`, `glibc-devel` | GCC and the C library headers |
| `libgl-dev`, `libxkbcommon-dev` | `mesa-libGL-devel`, `libxkbcommon-devel` | Qt's OpenGL and keyboard headers |
| `libegl1`, `libfontconfig1`, `libfreetype6` | `mesa-libEGL`, `fontconfig`, `freetype` | Libraries Qt's own `libQt6Gui` links |
| `pkgconf` | `pkgconf-pkg-config` | pkg-config, through which CMake finds the Wayland protocols and zstd |
| `libwayland-dev`, `wayland-protocols` | `wayland-devel`, `wayland-protocols-devel` | Qt's Wayland client, KGuiAddons, KWindowSystem |
| `libmount-dev` | `libmount-devel` | KCoreAddons, KIO |
| `gettext` | `gettext` | KI18n |
| `zlib1g-dev`, `libbz2-dev`, `liblzma-dev`, `libssl-dev`, `libzstd-dev` | `zlib-ng-compat-devel`, `bzip2-devel`, `xz-devel`, `openssl-devel`, `libzstd-devel` | KArchive (its required formats, as on the Mac) |
| `libhunspell-dev` | `hunspell-devel` | Sonnet's spelling backend (macOS uses its own) |
| `flex`, `bison` | `flex`, `bison` | Solid |
| `libcanberra-dev` | `libcanberra-devel` | KNotifications |
| `lld` | `lld` | Linking every program and test that links Qt: CXX-Qt finds GNU `ld.bfd` the default and, with none of `lld`, `ld.gold` or `mold` present, warns that the link will likely fail; it did (`undefined reference to cxx_qt_init_crate_…`). With `lld` present it passes `-fuse-ld=lld` itself |
| `libmagic1t64` | `file-libs` | `reuse lint`, whose `python-magic` loads the library to read files' encodings |

The two lists must name the same needs: a package added to one is added to the other.

Cold build of the 31 libraries in `zganda-linux` (17 CPUs, GCC 15.2.0, Qt 6.12.1), from an empty
`build/kde-linux` with all 31 tarballs fetched: 6 min 16 s wall, 43 min CPU (2026-12-08). The
prefix is 153 MB.

## Linux on x64: the Fedora distrobox

Linux on x64 is built on the developer's x64 desktop (AMD Ryzen 9 7940HS, 8 cores and 16 threads,
92 GB of memory, Radeon 780M; GNOME on Wayland at a scale of 1.5), whose system is Bluefin, an
image-based Fedora that takes no packages of its own. The build therefore runs in the distrobox
`zganda-x64`, made from `registry.fedoraproject.org/fedora-toolbox:45`. A distrobox shares the
user's home, the Wayland socket and the GPU with the desktop, so the program draws real windows
there. It builds in the checkout itself, `~/projects/jmap-world/zganda`, and into
`build/kde/prefix`: no other system shares that checkout, so neither a clone nor `ZGANDA_KDE_DIR` is
needed.

What the distrobox holds, besides the image:

- The packages of `kde/fedora-packages.txt` (`sudo dnf install -y $(cat kde/fedora-packages.txt)`),
  and, as in `zganda-linux`, ICU for the .NET SDK and Valgrind for the instruction counts
  (`sudo dnf install -y libicu valgrind`). `python3` is in the image.
- mise, from mise's own RPM repository (`sudo dnf config-manager addrepo
  --from-repofile=https://mise.jdx.dev/rpm/mise.repo`, then `sudo dnf install -y mise`): the
  host's mise comes from Homebrew under `/home/linuxbrew`, which the distrobox does not see. The
  tools mise installs live in the shared home, so the host and the distrobox use the same ones.
- `/etc/profile.d/zganda-kde.sh`, which puts `~/Qt/6.12.1/gcc_64/bin` on `PATH`. Qt is installed
  into the shared home by aqtinstall 3.3.0, with the module CI installs (`uvx --from
  'aqtinstall==3.3.0' aqt install-qt linux desktop 6.12.1 linux_gcc_64 -m qtshadertools -O ~/Qt`).
  The Qt version is written there a second time: it must move with `ZGANDA_QT_VERSION` in
  `mise.toml`. `distrobox enter` does not read that file in every case, so commands source it:

```bash
distrobox enter zganda-x64 -- bash -lc \
  '. /etc/profile.d/zganda-kde.sh; cd ~/projects/jmap-world/zganda && mise exec -- just …'
```

The recipes that need `GITHUB_TOKEN` take it from the developer's fish `just` wrapper on the host,
which reads it from rbw; the distrobox passes the host's environment through, so the token is set
for the one command (`fish -c 'GITHUB_TOKEN=(command rbw get jmap-world-read) distrobox enter
zganda-x64 -- …'`) and never printed or exported.

A file the host's `~/.local/bin` holds comes before mise's tools on `PATH` in the distrobox too. A
program exported there from another container by `distrobox-export` hides mise's program of the same
name: a `dotnet` exported from a removed container made `just oracle` try to start that container
(seen, 2026-12-11; the stale file was removed).

Seen in `zganda-x64` (Fedora 45, GCC 16.2.1, Qt 6.12.1, 2026-12-11): `just kde` built the 31
libraries with no change to the pins, cold with every tarball fetched, in 8 min 45 s wall and
67 min user CPU; the prefix is 210 MB. `just ci` passed: about 4 min with a cold Cargo build, 33 s
warm. `just test-slow` passed in 13 min 30 s: the 53 slow tests, the Qt Quick tests among them on
the `offscreen` platform as everywhere, and the four fuzz targets for 60 s each with no crash. The
program opened its window under the `wayland` platform with the Breeze style, the desktop style and
Kirigami loaded, and the developer saw it drawn correctly.

At a stage's end this machine runs the closing series after the host's `just ci`, on the pushed
commit: `just test-slow`, which ends with the fuzzer, `just snapshots` and `just mutation main` in
the distrobox, and `just live` on the desktop itself, beside its Docker engine (`docs/TESTING.md`).
