# Research report: the data directory, and CXX-Qt's means for shell objects

Read on 2027-01-01 and 2027-01-02 for stage 10. Downloads are total / last 90 days, from the
crates.io API (`https://crates.io/api/v1/crates/<name>`); reverse dependencies from
`.../reverse_dependencies` (`meta.total`); stars from the repositories' own APIs. Advisories
were looked for in the OSV database: none was found for a crate below. What a crate returns is
read from its published source. Nothing was compiled.

**Project facts (verified).**

- The toolchain is Rust 1.100.1 (`mise.toml`).
- `Cargo.lock` holds none of the crates of Need A. It holds `libc`, `windows-sys` and `cfg-if`.
- `docs/DEPENDENCIES.md` decides none of them.
- `zganda-runtime` forbids `unsafe`, so it cannot call a system API itself.
- `std::env::home_dir` carries no deprecation attribute in the pinned standard library
  (`references/ref-docs/rust/library/std/src/env.rs`). It reads a non-empty `HOME`, else the
  password database, and does not require an absolute path.

## Need A: the per-user directory of the program's data

| Crate | Version (date); the one before | Downloads | Reverse deps | Stars | State | Licence; MSRV |
| --- | --- | --- | --- | --- | --- | --- |
| `dirs` | 7.0.0 (2026-09-05); 6.0.0 (2025-01-12) | 494.6M / 145.9M | 12,009 | 53 on Codeberg; 738 on the archived GitHub repository | Moved to Codeberg, active; one owner | MIT or Apache-2.0; none declared |
| `directories` | 6.0.0 (2025-01-12); 5.0.1 (2023-04-30) | 95.1M / 22.0M | 3,444 | 52 on Codeberg; 836 on GitHub | The same move and owner | MIT or Apache-2.0; none declared |
| `etcetera` | 0.11.0 (2025-10-28); 0.10.0 (2025-03-03) | 175.3M / 58.4M | 295 | 155 | Active; two owners | MIT or Apache-2.0; 1.87 |
| `xdg` | 3.0.0 (2025-05-04); 2.5.2 (2023-07-23) | 27.8M / 4.4M | 398 | 197 | Active; one owner | MIT or Apache-2.0; 1.60 |
| `platform-dirs` | 0.3.0 (2020-09-26) | 2.0M / 339K | 52 | 41 | Stale; uses the unmaintained `dirs-next` | MIT; none |
| `app_dirs2` | 2.5.5 (2023-02-15) | 1.2M / 102K | 30 | 37 | "Passively maintained" | MIT; none |

Also seen: `dirs-next` and `directories-next` (last release 2020), `app_dirs` (2021), `home`
(the home directory only) and `sysdirs` (3.4K downloads).

**Users,** checked in each project's `Cargo.toml`: `dirs` in Tauri, just, Zed and eza;
`directories` in sccache, trunk and eframe; `etcetera` in uv, sqlx, bat, jj and Helix; `xdg` in
Alacritty, delta, lsd and comrak.

**What each adds to the lock.**

| Crate | Depends on | New to `Cargo.lock` |
| --- | --- | --- |
| `dirs`, `directories` | `dirs-sys` 0.5, which needs `option-ext` (MPL-2.0, allowed by `deny.toml`), `libc` on Unix and `windows-sys` 0.59 or later on Windows | 3: the crate, `dirs-sys`, `option-ext` |
| `etcetera` | `cfg-if`, `windows-sys` 0.61 | 1 |
| `xdg` | Nothing required | 1 |

**The data directory each returns.**

| Crate | macOS | Linux | Windows |
| --- | --- | --- | --- |
| `dirs` | `$HOME/Library/Application Support` | An absolute `XDG_DATA_HOME`, else `~/.local/share` | `data_dir`: Roaming; `data_local_dir`: Local, from `SHGetKnownFolderPath` |
| `directories`, `ProjectDirs` | `…/qualifier.Org.App` | `base/app`, lowercased | Roaming or Local, `\Org\App\data` |
| `etcetera` | Application Support | XDG | `data_dir` is Roaming; Local only as `cache_dir`. It reads `APPDATA` and `LOCALAPPDATA` before it asks the system |
| `xdg` | `~/.local/share` | XDG | Not supported |

`dirs` and `directories` fall back to the password database when `HOME` is unset or empty, and
give `None` when that fails too.

**What Qt gives,** from `references/ref-docs/qt/qtbase/src/corelib/io/`:

| System | `AppDataLocation` | `AppLocalDataLocation` | Source |
| --- | --- | --- | --- |
| macOS | `Application Support/<organisation>/<application>` | The same | `qstandardpaths_mac.mm` |
| Linux | `<data home>/<organisation>/<application>` | The same | `qstandardpaths_unix.cpp` |
| Windows | Roaming, `\<organisation>\<application>` | Local, `\<organisation>\<application>` | `qstandardpaths_win.cpp` |

An empty organisation name is left out of the path. `KAboutData` sets the application's name
and the organisation's domain and no organisation name
(`references/ref-docs/kde/kcoreaddons/src/lib/kaboutdata.cpp`), so a KDE program's data is in
`~/.local/share/<name>`. macOS ignores the XDG variables. Inside a Flatpak sandbox
`XDG_DATA_HOME` is `~/.var/app/<id>/data` (Flatpak's documentation, Conventions and Sandbox
permissions).

**By hand** it is about 25 lines on the standard library. On Windows it can only read
`LOCALAPPDATA`, since asking the system needs `unsafe`.

## Need B: shell objects written from a list of changes

From the pinned CXX-Qt (`references/ref-docs/cxx-qt`, the revision in `crates/shell/Cargo.toml`)
and Qt 6.12.1.

- **`#[qproperty]`** takes `READ`, `WRITE`, `NOTIFY`, `RESET`, `CONSTANT`, `REQUIRED`, `FINAL`,
  `cxx_name` and `rust_name`. With no flag it has a getter, a setter and a notify signal. The
  generated setter compares first and returns when the value is equal, so it emits no signal
  (`crates/cxx-qt-gen/src/generator/rust/property/setter.rs`). A `WRITE` of our own gets no such
  comparison. A property with `READ` and `NOTIFY` alone has no setter: Rust writes the field and
  emits the signal, as `record_object.rs` does.
- **`#[qenum(Object)]`** makes a `Q_ENUM` of that object, which QML names `Object.Value`. In Rust
  it is CXX's shared enum, a struct with constants, so a `match` on it needs a wildcard arm; a
  conversion into it from an enum of ours is exhaustive. The shell's type description holds no
  enum today, so whether `qmllint` and `qmlcachegen` resolve one is not yet seen.
- **A QObject returned from an invokable method becomes JavaScript's to delete** unless it has a
  parent (`qtdeclarative/src/qml/jsapi/qjsengine.cpp`); one read from a property or a model's
  role does not. `QQmlEngine::setObjectOwnership` is not bound.
- **One QML object for each row of a model** is what `Instantiator` gives, with nothing beyond a
  `QAbstractListModel` whose role holds the object's pointer. The `Instantiator` owns and deletes
  what it creates. `QQmlComponent` is not bound, so Rust cannot create a window from a component
  without a declaration of our own.
- **A QML singleton** is supported (`#[qml_singleton]`), created by the engine on first use;
  neither `singletonInstance` nor `setExternalSingletonInstance` is bound, so Rust cannot reach
  it before QML has.
- **`CxxQtThread::queue`** is `QMetaObject::invokeMethod` with a queued connection. CXX-Qt puts
  no bound on it and coalesces nothing. A call queued for an object destroyed since is not run.
- **A second `Kirigami.ApplicationWindow` in one engine** is not documented, and KDE's own
  libraries create one: `kirigami/src/controls/PageRow.qml` and
  `kirigami-addons/src/settings/ConfigurationView.qml`, both with `createObject`.
