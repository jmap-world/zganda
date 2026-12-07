# Spike: Rust main + CXX-Qt + the KDE stack (Kirigami, Addons, Breeze) on macOS

Observed on this Mac (macOS 26, Apple silicon, Homebrew Qt 6.12.1), 2026-12-07. Throwaway spike.

## Summary

1. The form is proven on this Mac: a Cargo-only CXX-Qt 0.10.0 app with `fn main` in Rust and no
   `.cpp`/`.h` of its own starts, shows Kirigami, Kirigami Addons FormCards, `org.kde.desktop`,
   the Breeze QStyle and Breeze icons, and follows the system (dark) setting. (observed)
2. All 18 KDE libraries (KF 6.32.0, Breeze 6.8.4, Kirigami Addons 1.16.2) built from release
   tarballs, unpatched, with Apple clang, CMake + Ninja, in about 160 s of wall time in total.
3. The only source patch is to the `cxx-kde-frameworks` crate (git, not on crates.io): remove
   KCMUtils (needs KIO) and stop `cmake-package` passing Qt framework paths to `-l`.
4. Start-up to first frame is about 290 ms warm, 540 ms with an empty QML disk cache; resident
   memory after start 153 MiB; the 1,000,000-row `ListView` keeps 46 delegates alive.
5. The app loads 92 non-system images (136 MB); 40 of them (32 MB) are KDE's, 20 are Qt
   frameworks, 23 are other Homebrew libraries.
6. The Qt plugin path must contain the Breeze style plugin. If it does not, the app starts anyway
   and silently falls back to the macOS QStyle, giving a visibly wrong Settings page (5, 6 PNG).
7. The menu bar is not drawn in the window (QQC2 `MenuBar` has height 0 and Kirigami reports a
   platform menu bar), so it is almost certainly in the system menu bar; not confirmed by eye.
8. Zero hand-written C++. The needed C++ calls were declared from Rust (section g); one
   needed cxx-qt-lib's `make_unique`; none needed a shim.
9. `qmllint` resolves all Kirigami and Addons imports; the Rust model is not fully resolved and
   `i18n()` is "unqualified" (59 of 66 warnings).
10. Not done: light mode, Retina-independent timing, a `.app` bundle, translations, Windows.

## a. Does it build and start?

Yes (observed). Everything below is in `/private/tmp/claude-501/s/713062087652/scratchpad/spike-kde/`
(`src/`, `build/`, `prefix/`, `app/`, plus `dl/` for tarballs and the helper scripts `env.sh`,
`build-lib.sh`, `cargo-env.sh`, `run.sh`).

Homebrew (the one approved install): `brew install qtdeclarative qtshadertools
extra-cmake-modules` (qtsvg came as a dependency; ECM 6.32.0; 11.6 s). Nothing else was installed.
`cmake` 4.5.1 and `ninja` 1.13.2 from mise, `cargo` 1.100.1 from rustup (`RUSTUP_TOOLCHAIN` set in
the scripts). Python for KI18n was Homebrew's `/opt/homebrew/bin/python3` (already present).

### Tarballs (all HTTPS from download.kde.org; each checked against KDE's published `.sha256`)

Base URLs: `https://download.kde.org/stable/frameworks/6.32/<name>-6.32.0.tar.xz`,
`https://download.kde.org/stable/plasma/6.8.4/breeze-6.8.4.tar.xz`,
`https://download.kde.org/stable/kirigami-addons/kirigami-addons-1.16.2.tar.xz`. All 18 checks
printed OK.

| Tarball | SHA-256 |
| --- | --- |
| breeze-icons-6.32.0 | 3e14087f180ece104dbf9cb23f2c7140759b9dd7c35d8d9defdfcfdee538628f |
| karchive-6.32.0 | 30687d9be0aea05a4ef887212abd91d7c4337cb9f166610f98eac2b01407fb1f |
| kcodecs-6.32.0 | 2fc1ab6900df8488fe69811fde58ab37c7c6fdf6c1f1b32a01c20f3b3d9f6d9c |
| kcolorscheme-6.32.0 | 235c73afa46669c41cbe2e3a14c5a6ae1f8ad8cbb386b3f65261f65449d2b915 |
| kconfig-6.32.0 | 5ec91eeb6b02db8a8c2e31e3ffdd85165bfa815729a45ca11922369098fd3fcf |
| kconfigwidgets-6.32.0 | 9d7f60aec2c8153e944d0916852942abb7a28459146b1383f3c540e49dd3da8d |
| kcoreaddons-6.32.0 | f7373a77afae97099de4359fba13987b46618ccb952f94ddc11c9d31277fe651 |
| kcrash-6.32.0 | fe627df1797fa92a24e53a7f33de07111c7556070028d39f258035a0c3bdb5df |
| kguiaddons-6.32.0 | ea1bf879d181e498d1786451234a0e58827f35cfb4c667661412cd551741e81a |
| ki18n-6.32.0 | b574b381e7510cf3b14d6a16f6ed5670220f10df7f2494c21a579d20ca1d017f |
| kiconthemes-6.32.0 | 1bd4fe3246af5527c136afc650703e5231b8b2de32ca1eac48fa310adece8db8 |
| kirigami-6.32.0 | 1cb13ef3ad1885726c383bcd1a35c494db3e9c2cf87b49398ea34d63129cf6d7 |
| kwidgetsaddons-6.32.0 | 53b2f5a65df51be4c15ed14c936aad480ab3e3425a4ea6ed95897ee48e173de9 |
| kwindowsystem-6.32.0 | 43a32eb940c740f5acc917ce24c4939ba08b9e08c26091dbb5577ad0ef74f3a0 |
| qqc2-desktop-style-6.32.0 | 57269c662c25d0ccea96e128a54bc57c3abe0b6b97ef586ea1195c147afc3a38 |
| sonnet-6.32.0 | cae2686b18f41bde6494f353e1dccc5f045e9748b63175a9ff539b3bc93466f1 |
| breeze-6.8.4 | ebda867fc134719273291839ae05ea1e678989b5c822d724549d59612be907c5 |
| kirigami-addons-1.16.2 | 71e5c4dcadfb73547450bae0f8bfe3688832045aa7a84e5b9027fe9d810a9673 |

Also cloned (shallow) `https://invent.kde.org/libraries/cxx-kde-frameworks.git` at commit
`092cf13ab1f259abfc5a1bc8f2bbc1b63a7c9af9` (2026-11-29).

### Build recipe

Compiler: Apple clang 21 (`/usr/bin/clang`, `/usr/bin/clang++`) for every KDE library and for the
app's C++ (generated code and the crates' C++). Common command (`build-lib.sh`):

```sh
cmake -S src/$n -B build/$n -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_C_COMPILER=/usr/bin/clang -DCMAKE_CXX_COMPILER=/usr/bin/clang++ \
  -DCMAKE_INSTALL_PREFIX=$SPIKE/prefix -DCMAKE_PREFIX_PATH="$SPIKE/prefix;/opt/homebrew" \
  -DBUILD_TESTING=OFF -DBUILD_QCH=OFF -DBUILD_DOCS=OFF -DBUILD_EXAMPLES=OFF \
  -DKF_SKIP_PO_PROCESSING=ON -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_MACOSX_RPATH=ON  <extra>
cmake --build build/$n && cmake --install build/$n
```

Order, extra options and wall time (configure + build + install; one run each, so rough):

| # | Library | Extra options | Wall |
| --- | --- | --- | --- |
| 1 | kconfig 6.32.0 | none | 7 s |
| 2 | kcoreaddons 6.32.0 | none | 7 s |
| 3 | kguiaddons 6.32.0 | none | 6 s |
| 4 | ki18n 6.32.0 | none | 7 s |
| 5 | kcolorscheme 6.32.0 | none | 3 s |
| 6 | karchive 6.32.0 | none | 4 s |
| 7 | kwidgetsaddons 6.32.0 | `-DBUILD_DESIGNERPLUGIN=OFF` | 11 s |
| 8 | breeze-icons 6.32.0 | `-DWITH_ICON_GENERATION=OFF` | 18 s |
| 9 | kiconthemes 6.32.0 | `-DBUILD_DESIGNERPLUGIN=OFF` | 7 s |
| 10 | kcrash 6.32.0 | none | 2 s |
| 11 | sonnet 6.32.0 | `-DBUILD_DESIGNERPLUGIN=OFF` | 7 s |
| 12 | kirigami 6.32.0 | none | 26 s |
| 13 | qqc2-desktop-style 6.32.0 | none | 12 s |
| 14 | kwindowsystem 6.32.0 (Breeze demands it) | none | 4 s |
| 15 | breeze 6.8.4 | `-DBUILD_QT5=OFF -DBUILD_CURSOR=OFF -DWITH_DECORATIONS=OFF -DWITH_WALLPAPERS=OFF` | 9 s |
| 16 | kirigami-addons 1.16.2 | none | 23 s |
| 17 | kcodecs 6.32.0 (for KConfigWidgets) | none | 4 s |
| 18 | kconfigwidgets 6.32.0 (cxx-kde-frameworks' `KStyleManager`) | `-DBUILD_DESIGNERPLUGIN=OFF` | 4 s |

Total about 161 s. Installed size of `prefix/`: 111 MB, of which 59 MB are the two Breeze icon
themes (`breeze`, `breeze-dark`, 30 MB each), 20 MB QML modules, 1.1 MB Qt plugins.

**No KDE library needed a source patch.** Obstacles and fixes:

1. `Qt6LinguistTools not found` (kconfig, from ECM's `ecm_install_po_files_as_qm`): Homebrew's
   `qttools` is not installed and was not allowed. Fix: `-DKF_SKIP_PO_PROCESSING=ON` (no `.qm`
   catalogues are built; the app's `i18n()` therefore shows the English source).
2. `Qt6UiPlugin` missing (kwidgetsaddons, kiconthemes, sonnet): `-DBUILD_DESIGNERPLUGIN=OFF`.
3. Breeze: `Could NOT find KF6 (missing: WindowSystem)`: built KWindowSystem (item 14).
   KCMUtils and FrameworkIntegration are only wanted on Linux; Breeze built without them.
4. `cxx-kde-frameworks` wants `KF6::KCMUtilsQuick`, which needs KIO, KXmlGui, KService and more.
   Not built; removed from the crate (patch below).
5. `cxx-kde-frameworks` link step: `ld: library '/opt/homebrew/lib/QtCore.framework/Versions/A/QtCore'
   not found`. `cmake-package`'s `target.link()` turns Qt framework imported targets into
   `-l/abs/path`. Patched to link only the KF6 library by name.
6. `fatal error: 'qqmlintegration.h' file not found` (from `KLocalizedQmlContext`): the header is
   in `/opt/homebrew/include/QtQmlIntegration`, which CXX-Qt does not add. Fix:
   `CXXFLAGS=-I/opt/homebrew/include/QtQmlIntegration` (set for Cargo).
7. Linker warnings "built for newer macOS": Rust targets 11.0, the C++ used the SDK's 27.0.
   Fix: `MACOSX_DEPLOYMENT_TARGET=26.0`.
8. `Created graphical object was not placed in the graphics scene` printed twice for the pages
   pushed with `pageStack.push(url, props)`; the pages show correctly. Cosmetic (observed).
9. A first attempt that pushed `Component`s and put a `ListView` in a QQC2 `ScrollView` inside a
   `Page` spun at 99 % CPU building delegates forever (observed by `sample`: `QQuickListView::
   addVisibleItems`). Replaced by a plain `ListView` with a `ScrollBar`; app bug, not a KDE one.

Patch to `cxx-kde-frameworks` (kept as `.../spike-kde/cxx-kde-frameworks-local.patch`, 57 lines):
deletes `src/kcmutils/`, its `LIBRARIES`/`RUST_BRIDGES`/`CPP_FILES` entries and `pub mod kcmutils;`,
and in `build.rs` replaces `cmake_target.link();` with

```rust
let lib = target.replace("::", "");   // "KF6::CoreAddons" -> "KF6CoreAddons"
let prefix = std::env::var("SPIKE_PREFIX").unwrap();
println!("cargo:rustc-link-search=native={prefix}/lib");
println!("cargo:rustc-link-lib=dylib={lib}");
```

Does `cxx-kde-frameworks` build here? Yes with that patch (it ships its own 8 `.cpp`/9 `.h`, which
is KDE's code, not ours). Unpatched it does not: it needs KCMUtils and trips on item 5.

Rust app: 79 locked packages, clean `cargo build --release` 33.8 s (Apple clang, crates already
downloaded), binary 3.1 MB. `~/.cargo` is 117 MB. No `.cpp` or `.h` under `app/` (observed `find`).

Cargo environment (`cargo-env.sh`):

```sh
export SPIKE_PREFIX=$SPIKE/prefix CMAKE_PREFIX_PATH=$SPIKE/prefix:/opt/homebrew
export QMAKE=/opt/homebrew/bin/qmake CXX=/usr/bin/clang++ CC=/usr/bin/clang
export CXXFLAGS="-I/opt/homebrew/include/QtQmlIntegration" MACOSX_DEPLOYMENT_TARGET=26.0
cargo build --release
```

`app/Cargo.toml` dependencies: `cxx 1.0`, `cxx-qt =0.10.0`, `cxx-qt-lib =0.10.0` (feature
`qt_full`), `cxx-qt-lib-extras =0.10.0`, `cxx-kde-frameworks` (path to the patched clone);
build-dependency `cxx-qt-build =0.10.0`.

## b. What the running app needs at run time

- QML import path: `prefix/lib/qml` (Kirigami, Addons, qqc2-desktop-style, ki18n, ...). Set
  either with `QQmlApplicationEngine::add_import_path` (bound; used) or `QML_IMPORT_PATH`
  (also works; observed). Without either: `module "org.kde.kirigami" is not installed` and no
  window. The Kirigami and Addons QML modules are dynamic plugins (`.dylib`) there.
- Qt plugin path: `prefix/lib/plugins` must be a library path. It holds `styles/breeze6.so` and
  `kf6/kirigami/platform/org.kde.desktop.so` (Kirigami's platform theme). Set with
  `QApplication::add_library_path` (bound in cxx-qt-lib-extras; used) or `QT_PLUGIN_PATH`
  (works; observed). **Without it the app still starts and falls back silently**: with only the
  QML path set, `setStyle("breeze")` finds nothing, the macOS QStyle stays, and the Settings
  page shows macOS-style combo box and a collapsed spin box (`5-settings-without-plugin-path.png`,
  `6-main-without-plugin-path.png`). No error is printed. A start-up check that the style
  actually changed would be needed (not written).
- Library path: the KDE dylibs have absolute install names (`/private/tmp/.../prefix/lib/
  libKF6I18n.6.dylib`), so the binary only runs where the prefix is. The binary has the one rpath
  `/opt/homebrew/lib` (for the Qt frameworks). A `.app` would need `install_name_tool` or
  `-DCMAKE_INSTALL_RPATH=@loader_path/...`; not tried.
- Icon theme: `KIconTheme::initTheme()` sets Breeze; icons were found in `prefix/share/icons`
  without setting `XDG_DATA_DIRS` or `QIcon::setThemeSearchPaths` (observed: icons render).
  Presumably found through the KIconThemes/`QStandardPaths` lookup relative to the library's
  prefix (read in source, not traced). Breeze icons are 59 MB as loose files; the
  `BINARY_ICONS_RESOURCE` option was not tried.
- Colour schemes: `prefix/share/color-schemes/Breeze{Classic,Dark,Light}.colors` were installed by
  Breeze; the app picked Breeze Dark (`bg=#202326 text=#fcfcfc highlight=#3daee9`). Whether it
  would find them if the prefix were elsewhere was not tested.
- Environment variables I had to set to run: none beyond `SPIKE_*` for the harness (the app
  reads `SPIKE_PREFIX` and calls the two `add_*_path` functions itself). Qt itself found the
  Cocoa platform plugin from Homebrew.
- Config files: `kdeglobals` is read by KConfig/`KStyleManager` (read in source); no file was
  created under `~/.config` (observed `find -newer`; no `kdeglobals` appeared; it was not
  checked whether it was opened). Files created under the home directory by the app:
  `~/Library/Caches/kdespike/qmlcache/<hash>.qmlc` and
  `~/Library/Caches/kdespike/qtpipelinecache-arm64-little_endian-lp64`. The directory is named
  after the executable. I deleted `~/Library/Caches/kdespike` once on purpose (for the cold-cache
  timing); the app recreated it. Delete it again with `rm -rf ~/Library/Caches/kdespike`.
  `~/Library/Preferences/com.qtproject.plist` already existed (mtime 7 Jun) and was not changed
  by these runs as far as `-newer` shows.

## c. Screenshots

All taken from inside the app: `QQuickWindow::grabWindow()` called from Rust (section g), saved with
`QImageWriter`; 2560x1600 (Retina). My first attempt, `Item.grabToImage` on the window's content
item, failed (`item has no QML engine`) and on the PageRow lacked the menu bar and every popup,
which is why the Rust route exists. System appearance: **Dark** (`defaults read -g
AppleInterfaceStyle` gives `Dark`). I looked at every PNG.

Files in `/Users/admin/projects/jmap-world/zganda/docs/superpowers/research/pivot/spike-kde/`:

- `1-main.png`: three columns. Sidebar with five mailboxes and Breeze icons; message list with
  an `InlineMessage` (blue, info icon), two toolbar actions (Compose, Reply) and the `⋮`
  overflow button; reading pane with heading, fields, "Call Rust invokable" button.
- `2-overflow.png`: overflow menu open with the six hidden actions (Reply all, Forward, Archive,
  Delete, Mark as read, Settings), each with its Breeze icon (Delete in red).
- `3-dialog.png`: `Kirigami.PromptDialog` centred, window dimmed, Cancel and OK with icons.
- `4-settings.png`: Kirigami Addons `FormCardPage` with switch, check box, combo box
  (after setting `currentIndex: 0`; before that it was empty, my QML, not a bug in the style),
  text field, spin box and a button delegate with a chevron.
- `5-...`/`6-...-without-plugin-path.png`: the silent fallback described in section b.

Verdicts (observed): icons appear; controls are Breeze (flat rounded buttons, Breeze switch,
blue focus ring on the combo box); colours follow the system dark setting; light mode not tested.
No visibly broken control with the Breeze style, apart from the app's own: long subtitle text in
the message list slightly overruns the right edge for some rows ("00:42" under the scroll bar)
because I did not elide it. Fonts are the macOS system font.

## d. The macOS menu bar

Not drawn in the window: the window screenshots have no menu strip. Observed from QML:
`menuBar` is a `MenuBar` with `visible=true`, `height=0`, `implicitHeight=26`, 2 menus;
`Kirigami.Settings.hasPlatformMenuBar` is `true`. A zero-height QQC2 `MenuBar` together with a
platform menu bar means Qt handed the menus to the native menu bar. Status: inferred, **not
confirmed visually** (reading the system menu bar needs screen-recording or accessibility
permission, which I did not use). Not tried: `Qt.labs.platform` `MenuBar`.

## e. Timing

Method: `run.sh` records the epoch in ms (`perl Time::HiRes`) in `SPIKE_T0` just before `exec`;
Rust reads it, QML logs `now - T0` on the first `frameSwapped` of the window (so it includes
dyld, Rust, Qt, engine and QML load, but not the final display latency). Release build; the app
quits itself by timer.

- First frame, warm (6 runs): 296.9, 290.5, 293.5, 292.9, 289.3, 289.3 ms (about 291 ms). With
  the three-pane QML compiled ahead of time by `qmlcachegen` inside the binary.
- First frame, empty `~/Library/Caches/kdespike` (deleted first): 538 ms, then 302.8, 290.0 ms.
  The very first run ever after the app first linked: 459 ms. Runs after rebuilding the QML:
  297 ms, so the cost is the disk cache for KDE's own (non-AOT) QML, not the app's.
- Resident memory: `ps -o rss` from Rust 1.5 s after the first frame: 156.4 to 156.9 MB in 9 runs
  (about 153 MiB). Not measured after scrolling.
- `positionViewAtIndex(500000, ListView.Center)`: the JS call returns in 6 to 8 ms; the next
  rendered frame is 9 to 12 ms after the call (3 runs); contentY lands on 19,499,665; the layout
  was stable at the 400 ms check. Row count 1,000,000 throughout.
- Delegates: 27 created at start; the jump created 19 more (46 alive, 0 destroyed). A programmatic
  scroll of 120 steps of 2400 px (about 7,400 rows, one step per 16 ms timer tick) created 0 and
  destroyed 0; alive stayed 46. This is with `reuseItems: true`, where a reused delegate does not
  run `Component.onCompleted`, so "created" counts real constructions only. Only visible plus
  cache-buffer delegates exist (observed, counters in QML).

## f. Loaded libraries and plugins

Taken with `vmmap -w` and `lsof -p` on the running process (5 s after start). `DYLD_PRINT_LIBRARIES`
printed nothing for this binary. System libraries come from the dyld shared cache and are not
listed by `lsof`, so they are not counted.

| Group | Count | Size |
| --- | --- | --- |
| KDE libraries (`libKF6*`, `libKirigami*`) | 30 | 25.7 MB |
| KDE QML plugins (Kirigami, Controls, Forms, Addons delegates, qqc2-desktop-style x2, Sonnet) | 8 | 5.5 MB |
| KDE Qt plugins (`styles/breeze6.so`, `kirigami/platform/org.kde.desktop.so`) | 2 | 0.8 MB |
| Qt frameworks (Core, Gui, Widgets, Qml, Quick, QuickControls2, ...) | 20 | 50.1 MB |
| Qt plugins and QML plugins from Homebrew (cocoa, macstyle, svg, Controls, Layouts, ...) | 9 | 2.0 MB |
| Other Homebrew libraries (ICU, glib, harfbuzz, freetype, openssl, libintl, dbus, ...) | 23 | 52.1 MB |
| Total | 92 | 136.2 MB |

KDE's share: 40 of 92 images, 32 MB. Kirigami alone is 18 `libKirigami*` libraries. Qt's own macOS
style plugin (`libqmacstyle`) is also loaded (it is the default before `setStyle("breeze")`).
`libdbus` and GLib are pulled in by Qt/Homebrew builds although the KDE libraries here were built
without D-Bus.

## g. C++ declared from Rust

Bound already (no declaration needed): `QApplication::new/exec/add_library_path`
(cxx-qt-lib-extras), `QQuickStyle::set_style`, `QQmlApplicationEngine::load/add_import_path`.
From `cxx-kde-frameworks` (unmodified calls): `KIconTheme::init_theme()`,
`KLocalizedString::set_application_domain`, `setup_localized_context(engine)`,
`kstylemanager::init_style()` (tested as an alternative to `setStyle("breeze")`: same result,
`SPIKE_STYLE_MANAGER=1`). `KAboutData` was not used.

Declared by me, all in `app/src/kde.rs`, all compiled first time or after one trivial change:

```rust
//! Declarations for C++ functions that neither cxx-qt-lib, cxx-qt-lib-extras nor
//! cxx-kde-frameworks bind. Each is an `include!` of an upstream header.
#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++Qt" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "C++" {
        include!(<QtWidgets/QStyle>);
        type QStyle;

        include!(<QtWidgets/QApplication>);
        type QApplication;

        /// QApplication::setStyle(const QString &) -> QStyle *
        #[Self = "QApplication"]
        #[cxx_name = "setStyle"]
        fn set_style(style: &QString) -> *mut QStyle;
    }

    unsafe extern "C++Qt" {
        include!("cxx-qt-lib/qimage.h");
        type QImage = cxx_qt_lib::QImage;
    }

    unsafe extern "C++" {
        include!(<QtQuick/QQuickWindow>);
        type QQuickWindow;

        /// QQuickWindow::grabWindow() -> QImage (renders the whole window incl. popups)
        #[cxx_name = "grabWindow"]
        fn grab_window(self: Pin<&mut QQuickWindow>) -> QImage;
    }

    unsafe extern "C++" {
        include!(<QtGui/QImageWriter>);
        type QImageWriter;

        /// QImageWriter::write(const QImage &) -> bool (QImage is cxx-qt-lib's type)
        fn write(self: Pin<&mut QImageWriter>, image: &QImage) -> bool;
    }

    unsafe extern "C++Qt" {
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;
    }

    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");
        /// cxx-qt-lib's make_unique<T>(args...) template, instantiated for QImageWriter
        #[rust_name = "make_image_writer"]
        fn make_unique(file_name: &QString, format: &QByteArray) -> UniquePtr<QImageWriter>;
    }

    impl UniquePtr<QImageWriter> {}

    unsafe extern "C++" {
        include!("KColorSchemeManager");
        type KColorSchemeManager;

        /// KColorSchemeManager::instance()
        #[Self = "KColorSchemeManager"]
        fn instance() -> *mut KColorSchemeManager;
    }
}
```

Notes: (1) `#[Self = "QApplication"]` static member plus an overloaded C++ function works; cxx
resolves the `const QString &` overload from the declared type. (2) `KColorSchemeManager::instance()`
returns a raw pointer to an opaque type and is only called for its side effect. (3) A member
function cannot be declared on a foreign crate's type (`QImage::save` failed with E0116, the orphan
rule), so saving is done through `QImageWriter`, a type declared in my own bridge, created with
cxx-qt-lib's `make_unique` template and taking cxx-qt-lib's `QImage` as an argument. (4) I used
`#[cxx_qt::bridge]` rather than a bare `#[cxx::bridge]` because `CxxQtBuilder` builds it and it
accepts the same `extern "C++"` blocks. (5) `KColorSchemeManager` is in KColorScheme, whose include
directory the crate does not export, so `build.rs` adds `include/KF6/KColorScheme` and links
`KF6ColorScheme` itself. (6) The invokable `grabWindowTo(QObject*, path)` casts `QObject*` to
`QQuickWindow*` (same address on this single-inheritance chain; unsafe, spike only).

**No C++ shim was needed.**

Start-up code (`app/src/main.rs`, after `rustfmt`):

```rust
mod backend;
mod kde;
mod model;

use cxx_kde_frameworks::{
    ki18n::{setup_localized_context, KLocalizedString},
    kiconthemes::KIconTheme,
};
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QByteArray, QQmlApplicationEngine, QQuickStyle, QString, QUrl};
use cxx_qt_lib_extras::QApplication;

fn main() {
    let prefix = std::env::var("SPIKE_PREFIX").unwrap_or_default();

    // 1. Before the application object (KDE "Windows Setup"): Breeze icon theme + KIconEngine.
    KIconTheme::init_theme();

    // 2. QApplication, not QGuiApplication (qqc2-desktop-style paints through QStyle).
    let mut app = QApplication::new();
    let mut app_pin = app.as_mut().expect("QApplication");

    // Where the Breeze QStyle plugin and Kirigami's platform plugin live.
    if !prefix.is_empty() {
        app_pin
            .as_mut()
            .add_library_path(&QString::from(format!("{prefix}/lib/plugins")));
    }

    // 3. Widget style, Qt Quick style, colour scheme manager.
    if std::env::var("SPIKE_STYLE_MANAGER").is_ok() {
        cxx_kde_frameworks::kconfigwidgets::kstylemanager::init_style();
    } else {
        let _ = kde::ffi::QApplication::set_style(&QString::from("breeze"));
    }
    QQuickStyle::set_style(&QString::from("org.kde.desktop"));
    let _ = kde::ffi::KColorSchemeManager::instance(); // KColorSchemeManager::instance()

    // 4. i18n() in QML.
    KLocalizedString::set_application_domain(&QByteArray::from("zganda-spike"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        if !prefix.is_empty() {
            engine
                .as_mut()
                .add_import_path(&QString::from(format!("{prefix}/lib/qml")));
        }
        setup_localized_context(engine.as_mut().upcast_pin());
        engine
            .as_mut()
            .load(&QUrl::from("qrc:/qt/qml/org/zganda/spike/qml/Main.qml"));
    }

    app_pin.exec();
}
```

Rust QObjects: `Backend` (`app/src/backend.rs`: properties `counter`, `status`; invokables `bump`,
`log`, `rssKb`, `sinceLaunchMs`, `env`, `quit`, `grabWindowTo`) and `MessageModel`
(`app/src/model.rs`, base `QAbstractListModel`, overrides `rowCount`, `data`, `roleNames`;
1,000,000 rows, sender/subject/date synthesised from the row number, no storage). Observed: "Call
Rust invokable" in the reading pane and the Settings page changes `Called N times` and the status
line shown in QML (`Rust says: counter is now 1`).

`i18n()` works in QML: `i18n("...")` and `i18np("Called %1 time", "Called %1 times", n)` render
(plural selected correctly). All catalogues are empty, so this shows the English source only.

## h. qmllint

Command: `qmllint -I prefix/lib/qml -I app/target/cxxqt/qml_modules app/qml/*.qml` (Homebrew
qtdeclarative 6.12.1).

- All imports resolve: `org.kde.kirigami`, `org.kde.kirigami.delegates`,
  `org.kde.kirigamiaddons.delegates`, `org.kde.kirigamiaddons.formcard` and the Rust module
  `org.zganda.spike` (CXX-Qt writes `qmldir` and `plugin.qmltypes` to `target/cxxqt/qml_modules`).
- 66 warnings in total: 59 `unqualified` (almost all `i18n` and `i18np`, because `KLocalizedContext`
  is a runtime context property; the other few are the `win` property of the page), 4
  `unused-imports`, 2 `missing-property`, 1 `import`, 1 `unresolved-type`, 3
  `block-scope-var-declaration`.
- The Rust model is not fully typed: `QAbstractListModel was not found` (the generated
  `plugin.qmltypes` names the base class without an import that provides it) and therefore
  `Type MessageModel is used but it is not resolved`. `Backend` resolved.
- So `qmllint` is usable for Kirigami and Addons; for `i18n` it needs a workaround (a
  `QtObject` wrapper or disabling the `unqualified` category), and the Rust-defined model type
  needs the base-class import sorted out. Not investigated further.

## i. Surprising, and not done

Surprising:

- Nothing in the KDE stack needed a patch; the whole set built in under three minutes.
- The silent fallback to the macOS QStyle when the plugin path is wrong (section b).
- KCMUtils (and with it KIO) is a hard dependency of the `cxx-kde-frameworks` crate even though
  none of its bindings used here need it; the crate cannot be used unpatched off a full KF install.
- The crate's `cmake-package` linking breaks on Homebrew's framework layout (item 5).
- `Item.grabToImage` cannot capture a whole Kirigami `ApplicationWindow` (no menu bar, no popups).
- KDE QML modules, not the app, account for the cold-cache cost (about 250 ms).

Not done: light mode and accent colours; a `.app` bundle, `install_name_tool`/rpath relocation,
`macdeployqt`; translations (`.qm`, `KF_SKIP_PO_PROCESSING` was used); `KirigamiAppDefaults` itself
(its steps were copied by hand, `KColorSchemeManager::instance()` included, but its
`widgetStyle` from kdeglobals, `ResetNotification` surface format and fallback icon theme were not);
the `qqc2-breeze-style` alternative; static linking; a second display scale; keyboard
accessibility and VoiceOver; checking which config files KConfig opens; memory after scrolling;
`Qt.labs.platform` menu bar; running under the Qt `Basic` style to compare; the Qt `qt_minimal`
route; Windows and Linux.

## Where the spike is and how to delete it

`/private/tmp/claude-501/s/713062087652/scratchpad/spike-kde/` is 1.2 GB (prefix 111 MB, build
382 MB, src 342 MB, app/target 281 MB, tarballs 67 MB). Delete with
`rm -rf /private/tmp/claude-501/s/713062087652/scratchpad/spike-kde`, and the app's cache with
`rm -rf ~/Library/Caches/kdespike`. Homebrew gained `qtdeclarative`, `qtshadertools`, `qtsvg` and
`extra-cmake-modules`; `~/.cargo` gained about 79 packages' worth of crates. No file outside these,
the report and the PNG directory was written.
