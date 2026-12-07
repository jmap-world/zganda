# Rust + QML with CXX-Qt and no hand-written C++: what is achievable, and what it costs

Read on 2026-12-07. Fact-finding only; nothing here is a design.

Evidence tags:

- **verified**: a primary source was read today (URL or path given; version stated).
- **recalled**: from memory, not checked today.
- **inferred**: the mechanism was read in source or documentation, but nothing was built, so the
  claim that it works end to end is unproven. Nothing was built or run for this report: Cargo
  would write to `~/.cargo`, and Homebrew `qtdeclarative` is not installed on this machine.

Paths of the form `cxx-qt/...` are in a shallow clone of https://github.com/KDAB/cxx-qt at commit
9d542a1 (main, 2026-12-02), kept at
`/private/tmp/claude-501/s/713062087652/scratchpad/dl-cxxqt2/src/`. Other clones sit beside it
(`kde/`, `app-*`, `qmo/`). The earlier spike notes are
`docs/superpowers/research/stage-00/spike.md` and `.../cpp-qt-config.md`; their findings are
cited, not re-derived.

## 0. Summary of the answer

1. **Zero hand-written C++ is achievable for the core**: Rust `main`, Rust QObjects and item
   models, a QML module embedded in the binary, Kirigami, `QApplication`, `QQuickStyle`,
   `QCommandLineParser`, KDE `KI18n`/`KAboutData`/`KCrash`/`KIconTheme`, and even Qt Quick Test
   (a real project calls `quick_test_main` through a bare cxx declaration).
2. **The build still compiles C++ at build time**, always: cxx-qt-build writes C++ (cxx output,
   moc output, a QML plugin, qmlcachegen output) and compiles it with the `cc` crate. "No
   hand-written C++" holds; "no C++ compiler needed" does not.
3. **Gaps that need a C++ file today**: subclasses of non-QObject virtual classes
   (`QQuickImageProvider`, `QQuickAsyncImageProvider`, `QQmlNetworkAccessManagerFactory`,
   `QQmlAbstractUrlInterceptor`), `Q_GADGET` value types, QML attached types, `QQmlListProperty`.
   Several more items are reachable only through untested tricks (section 3).
4. **Surprises**: (a) cxx-qt-lib ships `rust::cxxqtlib1::make_unique<T>` and friends, so most Qt
   classes can be constructed from Rust without our own header; (b) cxx-qt 0.10.0 has a known
   crash bug for ahead-of-time compiled QML, fixed only on `main`; (c) Qt's own "Qt Bridge for
   Rust" (public beta, 0.4) is a rival that also hides the C++, but it cannot yet feed qmlls or
   qmlcachegen; (d) `qmlsc` is commercial-only, so only `qmlcachegen` is available.

## 1. Cargo-only builds

### 1.1 What a Cargo-only CXX-Qt application is

**verified**, cxx-qt `examples/cargo_without_cmake/{Cargo.toml,build.rs,src/main.rs}`, book
`getting-started/4-cargo-executable.md`, v0.10.0 era:

```rust
// build.rs
use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("com.kdab.cxx_qt.demo").qml_file("qml/main.qml"))
        .qt_module("Network")          // Core always; Gui/Qml come from cxx-qt-lib features
        .files(["src/cxxqt_object.rs"])
        .build();
}
// src/main.rs
let mut app = QGuiApplication::new();
let mut engine = QQmlApplicationEngine::new();
if let Some(engine) = engine.as_mut() {
    engine.load(&QUrl::from("qrc:/qt/qml/com/kdab/cxx_qt/demo/qml/main.qml"));
}
if let Some(app) = app.as_mut() { app.exec(); }
```

- Dependencies: `cxx`, `cxx-qt`, `cxx-qt-lib` (features `qt_gui`, `qt_qml`, `qt_quickcontrols`, or
  `qt_full`), build-dependency `cxx-qt-build` (cxx-qt `Cargo.toml` features, verified).
- Book: "Using a Cargo based setup is easier though, so if in doubt, try building with Cargo
  first" (verified, `4-cargo-executable.md`).
- **Module registration and lookup** (verified, `qt-build-utils/src/lib.rs`,
  `register_qml_module`): the builder writes a `qmldir`, a `.qrc`, runs `rcc`,
  `qmltyperegistrar` and `qmlcachegen`, and generates a `QQmlEngineExtensionPlugin` in C++ that
  is linked statically. QML files go to `qrc:/qt/qml/<uri with / for .>/<path as given>`, hence
  `qml/main.qml` becomes `.../demo/qml/main.qml`, and the KDE tutorial's `src/qml/Main.qml`
  becomes `.../simplemdviewer/src/qml/Main.qml`. Files whose name starts in upper case are
  listed in the `qmldir` as types; lower-case ones (such as `main.qml`) are not.
- `#[qml_element]` types are registered through `qmltyperegistrar` output, so QML says
  `import com.kdab.cxx_qt.demo` (book `concepts/build_systems.md`, verified).
- `QQmlApplicationEngine::loadFromModule` is **not bound** (verified: no hit in `cxx-qt/crates`).
  The bound methods are `load`, `loadData`, `addImportPath`, `setInitialProperties` and a few
  more (`cxx-qt-lib/src/qml/qqmlapplicationengine.rs`). Use the `qrc:` URL; declaring
  `loadFromModule` yourself looks possible but is **inferred**.
- Rust `main` needs no C++ `main`: shown above, and in the KDE tutorial (section 5).
- Linker-visible initialisers: with older linkers, an unused crate's QML module may be dropped.
  Fix: `extern crate other_crate;` or `cxx_qt::init_crate!(..)` and
  `cxx_qt::init_qml_module!("uri")` (book `common-issues.md`, verified). The spike hit the
  related `cxx_qt_init_crate_cxx_qt_lib` error with an unused `cxx-qt-lib` (spike.md 3.1).
- Tests and doctests need the same `init_*` calls (book `common-issues.md`, verified).

### 1.2 What the book says about Cargo versus CMake, and the limits

All verified in `cxx-qt/book/src` unless marked.

- Both are first-class; Cargo is the simpler one. CMake exists for mixing with C++ and for
  installing icons, desktop files and so on (`concepts/build_systems.md`; the KDE tutorial says
  "Cargo lacks the ability to install more than just executables").
- **Finding Qt**: `qmake` is required. Order: the `QMAKE` environment variable, then `qmake` or
  `qmake6` on `PATH` (`QT_VERSION_MAJOR` picks between several). `qmake6` support was fixed in
  0.9.1 (CHANGELOG). Without it the build script panics (spike.md 3.1 item 7). The Qt tools
  `moc`, `rcc`, `qmltyperegistrar`, `qmlcachegen` and `qtpaths` are looked up from the same
  installation (`qt-build-utils/src/tool/mod.rs`), so **`qtdeclarative` must be installed**. On
  this machine `brew list` shows only `qtbase`, and `qmake -query` gives
  `QT_INSTALL_LIBEXECS=/opt/homebrew/share/qt/libexec`, which has `moc` and `rcc` but no
  `qmlcachegen` (observed `ls`, 2026-12-07).
- **Split Qt installs**: open issue #1153 (created 2024-12-30, updated 2026-11-12): CXX-Qt does
  not work where Qt modules sit in separate prefixes (NixOS, Craft cross builds); a CMake-based
  finder is being tried in #1156 (issue text read through `gh`, verified).
- **Qt download option**: the `qt_minimal` feature of `qt-build-utils` can download a minimal Qt
  when `QMAKE` is unset ("primarily designed for Qt QML usage", experimental since 0.9.0;
  book `getting-started/6-cargo-qt-minimal.md`). Which modules it contains was not checked, so
  whether it has Kirigami's Qt dependencies is unknown. Kirigami itself is never in it.
- **Static versus dynamic Qt**: the link follows the Qt installation (the builder reads the
  `.prl` files, `qt-build-utils/src/installation/shared.rs`). Static Qt needed the
  `link_qt_object_files` feature (book, KDE tutorial
  comment), which the unreleased changelog **removes** as "no longer needed". Static Qt for a
  Kirigami app was not investigated. Qt QML modules are linked **statically as plugins** by
  default; dynamic QML plugins are "with CMake only" (`build_systems.md`; `QmlModule::plugin_type`
  docs: "CXX-Qt does not currently provide any way to generate the required file layout with
  pure Cargo builds").
- **macOS**: frameworks are linked through `rustc-link-search=framework=` and
  `rustc-link-lib=framework=`, with an rpath link argument (`qt-build-utils/src/parse_cflags.rs`
  and `installation/shared.rs`, verified). `-fapple-link-rtlib` is added on Apple targets
  (`platform.rs`). A Cargo build gives a bare executable, not a `.app` (see section 10). Deployment
  target: `cc` uses the SDK's version unless `MACOSX_DEPLOYMENT_TARGET` is set (spike.md 3.1 item 3
  observed; `cc` docs list the variable, verified).
- **Windows MSVC**: "Cargo-only builds ... always use the Release runtime and Release Qt DLLs"
  (book `5-cmake-integration.md`, verified). Rust links `/MD`; with CMake the whole program must
  match. The builder adds `/Zc:__cplusplus /permissive- /bigobj` (`cxx-qt-build/src/lib.rs`
  `setup_cc_builder`, verified). There is also the Windows file-path-length remark in
  `cxx-qt-lib-extras/build.rs`.
- **Linux linker**: `QtPlatformLinker::init` picks `lld`, then `gold`, then `mold` when `ld` is
  GNU bfd, and warns if none exists (`qt-build-utils/src/platform.rs`, verified).
- **Build-system variables** `CXX_QT_EXPORT_DIR` and `CXX_QT_EXPORT_CRATE_<name>` are
  SemVer-exempt (book, verified).
- **Targets in CI**: ubuntu-24.04, macos-15, macos-15-intel, windows-2022; Qt 5.15.2, 6.7.3,
  6.10.1; no Linux arm64 or Windows arm64 runner (spike.md section 4 item 9, verified from the
  v0.10.0 workflow). So arm64 on Linux and Windows is untested upstream.

### 1.3 The C++ compiler at build time, and which one `cc` picks

Yes: a C++ compiler is required on every platform. `cxx-qt-build` hands every generated `.cpp`
(cxx output, `*.cxxqt.cpp`, moc output, the QML plugin, qmlcachegen files) to a `cc::Build`
with `.cpp(true)` and `.std("c++17")` (verified, `cxx-qt-build/src/lib.rs` `setup_cc_builder`).
The `cc` version in the lock file is 1.13.0, read from `cc-1.13.0/src/lib.rs`
(`get_base_compiler`, verified):

- Linux and other Unix: `c++` from `PATH`. `clang++` only if the builder's `prefer_clang()` is
  true, and `g++` only on Solaris and illumos.
- macOS: `c++`, which is Apple clang (`/usr/bin/c++`). Observed in the spike, even with Homebrew
  LLVM first on `PATH` (spike.md 3.0).
- Windows `*-msvc`: `cl.exe`, found through the Visual Studio tool lookup (needs VS or Build
  Tools).
- Windows `*-gnu`: `g++.exe`, or `clang++.exe` for the llvm ABI.

How to choose (verified, `cc` crate docs, "External configuration via environment variables"):

- `CXX`, or the target-specific forms `CXX_<target>` (dashes), `CXX_<target_with_underscores>`,
  then `HOST_CXX`/`TARGET_CXX`, then plain `CXX`. Wrappers such as `sccache c++` are accepted.
- `CXXFLAGS`, `CPPFLAGS`, `CXXSTDLIB`, `AR`, `ARFLAGS` take the same prefixes.
- MSVC targets: `CC_PREFER_CLANG_CL_OVER_MSVC=1` makes `cc` look for `clang-cl.exe`.
- Apple: `MACOSX_DEPLOYMENT_TARGET`, `SDKROOT`.
- Per build, `CxxQtBuilder::cc_builder(|cc| ...)` is an `unsafe fn` (spike.md 3.4); Grexa uses it to
  add a `.file(...)` (section 6).
- Rust itself still needs a linker driver (`cc` on Unix, `link.exe` on MSVC), so a C toolchain
  is needed even for pure Rust.

## 2. What CXX-Qt can declare in Rust

**Versions** (verified, crates.io API 2026-12-07): `cxx-qt`, `cxx-qt-build`, `cxx-qt-lib`,
`cxx-qt-lib-extras` are all 0.10.0, released 2026-08-24; `cxx` 1.0.205 (2026-10-11); `cc` 1.13.0
(2026-12-04). Next to nothing newer: `main` (2026-12-02) has an "Unreleased" section only with
lint `#[allow]` pass-through, the `QT_NO_DEBUG` fix, sorted link order, `SOURCE_DATE_EPOCH` for
`rcc`, the **qmltyperegistrar-before-qmlcachegen fix**, and removal of `link_qt_object_files`
(`cxx-qt/CHANGELOG.md`). None of them changes the supported list below. The 1.0 API
stabilisation issue #555 is still open (spike.md section 4 item 11).

- **`#[qobject]` subclass**: supported; book `bridge/extern_rustqt.md`
- **`#[qml_element]`**: supported; same; `qml_element = "Name"` form
- **`#[qml_singleton]`**: supported; same; example `qml_features/.../singleton.rs`
- **`#[qml_uncreatable]`**: supported; same; example `uncreatable.rs`
- **other QML macros**: **not supported**; only these three names exist in `cxx-qt-gen` source; no
  `QML_ATTACHED`, `QML_EXTENDED`, `QML_FOREIGN`, `QML_VALUE_TYPE`, `QML_INTERFACE` (grep: zero
  hits); book TODOs for `QML_ANONYMOUS`, `QML_INTERFACE`
- **`#[qproperty]`**: supported; READ, WRITE, NOTIFY, CONSTANT, REQUIRED, FINAL, RESET, custom
  getters
- **`#[qinvokable]`**: supported; same page
- **signals `#[qsignal]`**: supported; emit, `on_`/`connect_` with connection guards, private
  signals
- **inherited signals**: supported; `#[inherit] #[qsignal]`, e.g. `dataChanged`
- **`#[base = X]`**: supported; X must be a QObject-derived class; chains of Rust bases work
- **`QAbstractListModel`**: supported; `qml_features/.../custom_base_class.rs`
- **`QAbstractTableModel`, `QSortFilterProxyModel`**: partly; same mechanism, no upstream example
  (inferred)
- **`QAbstractItemModel` (tree)**: partly; see 2.1
- **`#[inherit]`**: supported; wrapper calls `Base::fn(args...)` inside the generated class, so
  protected members work
- **`#[cxx_override]`, `cxx_virtual`, `cxx_final`, `cxx_pure`**: supported; book `extern_rustqt.md`
- **constructors**: supported; `Constructor<Args>` with base, new and initialise argument routing;
  `Initialize`
- **`Threading` and `qt_thread().queue`**: supported, Rust QObjects only; `cxx-qt/src/threading.rs`;
  issue #1155 (open) asks for imported QObjects
- **QEnums**: supported; `#[qenum(Obj)]` (`Q_ENUM`) and namespace `Q_ENUM_NS` with `qnamespace!`
- **QFlags**: partly; `QFlags<T>` and `unsafe_impl_qflag!` in cxx-qt-lib; flags in `Q_PROPERTY` not
  documented
- **QML-registered enums**: supported; via the owning `#[qml_element]` QObject or `qnamespace!` +
  `#[qml_element]`
- **grouped properties**: partly; nested QObject pointers (`*mut T`) as properties (book
  `nested_objects.md`)
- **attached properties**: **not supported**; zero hits; no issue found
- **`Q_GADGET` value types**: **not supported**; issue #352 "Explore how we would define a
  Q_GADGET", open since 2022-11, updated 2026-07
- **`QQmlListProperty`**: **not supported**; zero hits in source, book or issues; use a model or
  `QList<QObject*>`
- **`QQmlParserStatus`, `QQmlPropertyValueSource`**: not supported; zero hits (recalled that they
  are C++ interfaces)
- **`QQuickItem` subclasses**: partly; base can be `QQuickItem`; `QSGNode` bindings are issue #604
  (open)

Nothing in this table needed a hand-written C++ file; the "not supported" rows have no Rust-only
workaround that preserves QML semantics (a QML-visible struct becomes `QVariantMap`, `QJsonObject`
or a QObject; there is no attached-property route at all).

### 2.1 `QAbstractItemModel` in detail

- `beginInsertRows`, `endInsertRows`, `beginRemoveRows`, `beginResetModel` and the rest:
  declared with `#[inherit]`. The book's example makes them `unsafe fn`; Qt's own comparison post
  (2026-11-24) declares them as safe `fn`. Either compiles (verified, both sources).
- `rowCount`, `data`, `roleNames`, `setData`, `removeRows`: `#[cxx_override]` with
  `QModelIndex`, `QVariant`, `QHash<i32, QByteArray>` from cxx-qt-lib (verified,
  `custom_base_class.rs`; `QHash<i32,QByteArray>` is one of only two bound `QHash` types).
- `canFetchMore`: overridden in the example. `fetchMore`: present in
  `cxx-qt-gen/test_inputs/inheritance.rs` (verified); no upstream running example.
- `QModelIndex`: bound with `row`, `column`, `parent`, `sibling*`, `isValid`, `internalId`,
  `internalPointer` (`cxx-qt-lib/src/core/qmodelindex.rs`); issue #719 (tree support needed
  `internalId`) is closed. Creating an index from a Rust model: `createIndex` is **protected** in
  `QAbstractItemModel`; the `#[inherit]` wrapper is generated inside the subclass, so it should
  be reachable as an inherited method taking `(i32, i32, *mut c_void)` (inferred; upstream's own
  `createIndex` use is in C++ test code, `tests/qt_types_standalone/cpp/qmodelindex.h`). The
  public `index(row, column, parent)` is shown in the example as an `#[inherit]` method.
- Cost: you hand-write every model protocol call; a wrong begin/end pairing is a runtime bug.
  Qt's comparison post says the same (verified).

## 3. What a QML-only mail client needs that CXX-Qt does not bind

### 3.1 What cxx allows without our own C++

All **verified** from cxx 1.0.205's book (`~/.cargo/registry/src/*/cxx-1.0.205/book/src`).

- Free functions and **static member functions** are callable: `#[Self = "CppType"] fn member();`
  (`attributes.md`, `extern-c++.md`). A free function needs only `include!` of its header.
- Signatures must be cxx-expressible: primitives, shared types, `&T`/`Pin<&mut T>` for opaque
  types, `UniquePtr`/`SharedPtr`, raw pointers (calling then needs `unsafe`;
  `binding/rawptr.md` even shows `char *argv[]`). cxx emits static assertions that the declared
  signature "exactly corresponds" to the C++ one, so default arguments must be written out and
  overloads are selected by the declared types.
- Opaque C++ types cannot be constructed in Rust and cannot live by value. cxx has no
  constructor concept: the tutorial returns them from a C++ function in a `UniquePtr`.
- Existing C++ enums: declare them again as "extern enums" (`shared.md`, "Extern enums"); cxx
  asserts variants and values (cxx-qt-lib does this for `Qt::ItemDataRole` and others).
- A wrapper function written by us is hand-written C++ and is excluded here.
- **The key loophole (verified)**: cxx-qt-lib ships `cxx-qt-lib/common.h` with templates
  `rust::cxxqtlib1::make_unique<T>(args...)`, `make_shared<T>`, `new_ptr<T>` and `construct<T>`.
  The book (`concepts/instantiating_in_rust.md`) tells users to declare
  `#[namespace = "rust::cxxqtlib1"] fn make_unique(...) -> UniquePtr<MyObject>;` in
  `unsafe extern "C++"`. That is an `include!` of an existing header, and it constructs any
  default or argument-constructible Qt class. Caveats: the opaque type needs
  `impl UniquePtr<T> {}` in the bridge (cxx-qt-lib itself does it for `QQmlEngine`), and the
  generic template forwards arguments by value, so every argument type must be cxx-expressible.
- **Subclassing is the real limit**: `#[base = X]` requires X to derive from `QObject` (book
  `extern_rustqt.md`). A Rust type cannot override virtuals of a non-QObject class.

### 3.2 Item by item

Verdict codes: **A** = bound by an existing crate or reachable with zero extra declarations;
**B** = reachable with `extern "C++"`/`"C++Qt"` declarations in Rust only; **C** = needs a C++ file.

- **`QApplication` for qqc2-desktop-style**: A; `cxx_qt_lib_extras::QApplication` (verified
  `cxx-qt-lib-extras/src/gui/qapplication.rs`; links Widgets); the KDE tutorial uses it
- **`QQuickStyle::setStyle`**: A; `cxx_qt_lib::QQuickStyle::{set_style,set_fallback_style,name}`
  (verified; feature `qt_quickcontrols`)
- **`QtWebEngineQuick::initialize()`**: B (inferred); not bound; a free function in a namespace,
  header `QtWebEngineQuick/qtwebenginequickglobal.h` (recalled); must run before the application
  object; add `qt_module("WebEngineQuick")`
- **`QQuickImageProvider`, `QQuickAsyncImageProvider`**: **C**; neither is a QObject. cxx-qt-lib
  binds only the base `QQmlImageProviderBase` type and `QQmlEngine::add_image_provider` (verified);
  upstream PR #1142 "add image providers written in Rust" is open. Without C++: `data:` or `file:`
  URLs, or a model role
- **`QQmlEngine` context properties**: B (inferred); `rootContext()` and `QQmlContext` are not
  bound; declare both. Prefer `#[qml_singleton]` (qmllint's `ContextProperties` category warns)
- **`QQmlNetworkAccessManagerFactory`, URL interceptors**: **C**; abstract non-QObject classes to
  subclass
- **`KLocalizedContext`, `KLocalizedString::setApplicationDomain`, `KAboutData`,
  `KIconTheme::initTheme`, `KCrash`**: A; cxx-kde-frameworks (section 5):
  `ki18n::setup_localized_context`, `KLocalizedString::set_application_domain`, `KAboutData`,
  `KIconTheme::init_theme`, `KCrash::initialize`
- **`KDBusService`**: B/C unclear; not bound (KDBusAddons absent); the `Options` flags argument and
  constructor are awkward. Single instance can be done in Rust (a lock file or local socket crate,
  recalled)
- **`QTranslator`**: B (inferred); not bound; issue #429 open (checklist: bind `QTranslator`,
  `QLocale`, add a `qt_add_translations` equivalent). `make_unique<QTranslator>()` plus a `#[Self =
  "QCoreApplication"] unsafe fn installTranslator(*mut QTranslator)` declaration should work
- **`QCommandLineParser`**: A; `cxx_qt_lib_extras::{QCommandLineParser, QCommandLineOption}`
  (verified)
- **`QSystemTrayIcon`**: B (inferred), or QML; not bound; QObject-derived, needs Widgets.
  `SystemTrayIcon` in `Qt.labs.platform` from QML is the no-Rust route (recalled)
- **`QSyntaxHighlighter`**: B (inferred, hard); QObject-derived, so `#[base = QSyntaxHighlighter]`
  with `#[cxx_override] highlightBlock` is possible, but `QTextDocument`, `QTextCharFormat` and
  `setFormat` need extra declarations and a `Constructor` base argument
- **`QQuickTextDocument`**: B (inferred); `textDocument()` returns `QTextDocument*`; declare it
- **Clipboard**: B (inferred); `QGuiApplication::clipboard()` static returns a `QClipboard*` (a
  QObject); `QMimeData` not bound
- **Drag and drop of MIME data**: A for common cases (recalled); QML `Drag.mimeData`, `DropArea`
  with `drop.urls` and `getDataAsString`; custom binary MIME needs `QMimeData`, as above
- **`QQuickWindow` graphics API**: A; environment variables `QSG_RHI_BACKEND` or `QT_QUICK_BACKEND`,
  set with `std::env::set_var` before the application is created (names verified, Qt docs "Qt Quick
  Scene Graph adaptations"); `QQuickWindow::setGraphicsApi` is the API form (B, inferred)
- **`qInstallMessageHandler`**: unclear (B at best); not bound (grep zero). cxx-qt-lib binds
  `qFormatLogMessage`, `qSetMessagePattern` and `QMessageLogContext` (verified `qtlogging.rs`). The
  handler argument is a function-pointer typedef; cxx's `fn` type becomes `rust::Fn`, not a raw
  pointer, so it needs a hand-written `ExternType` over the typedef (inferred, unproven)
- **Single-instance handling**: A in Rust; not a Qt API; Rust crates or `KDBusService` (above)
- **QML debugging (`QT_QML_DEBUG`)**: B (inferred); a compile definition (`cc_builder` `define`), or
  call `QQmlDebuggingEnabler::enableDebugging(bool)` (static, verified in Qt 6.12 docs)

### 3.3 Evidence that real projects reach for C++ anyway

- cxx-kde-frameworks ships 8 `.cpp` and 9 `.h` wrappers inside the crate, even for static calls
  such as `KCrash::initialize()` (`cxx-kde-frameworks/src/kcrash/kcrash.cpp`, verified). The reason
  is not stated; cxx's `#[Self]` would have covered that call.
- Grexa (section 6) has one 20-line C++ file that calls `QIcon::setThemeSearchPaths` and
  `QIcon::setThemeName`, which are static and take `QStringList`/`QString` (verified
  `apps/grexa-gui/src/icon_theme.cpp`). Both could be declared in Rust (inferred); the author
  evidently did not try.

## 4. `cxx-qt-lib` coverage

All verified from `cxx-qt/crates/cxx-qt-lib/{Cargo.toml,src}` (0.10.0 and main).

**Cargo features**: `qt_gui`, `qt_qml`, `qt_quickcontrols` (all three = `qt_full`); optional
integrations `serde`, `url`, `uuid`, `time`, `rgb`, `http`, `chrono`, `bytes`, `image-v0-24`,
`image-v0-25`; `full` enables all. With no feature only QtCore types exist. Note the crate
compiles its own C++ (`*.cpp` next to each `*.rs`); that is upstream's, not ours.

- **Core**: `QAnyStringView`, `QByteArray`, `QCoreApplication`, `QDate`, `QDateTime`, `QTimeZone`,
  `QTime`, `QJsonArray`/`QJsonObject`/`QJsonValue`, `QLine(F)`, `QMargins(F)`, `QMetaType` ids,
  `QModelIndex`, `QPersistentModelIndex`, `QObject` (a handful of methods), `QObjectMutPtr`,
  `QPoint(F)`, `QRect(F)`, `QSize(F)`, `QString`, `QStringList`, `QUrl`, `QUuid`, `QVariant`,
  `QFlags`, the logging helpers (`QMessageLogContext`, `qFormatLogMessage`,
  `qSetMessagePattern`), the `QMetaObjectConnection` guards, and many `Qt::` enums
  (`ItemDataRole`, `ItemFlag`, `KeyboardModifier`, `MouseButton`, `Orientation`, `DateFormat`,
  `GlobalColor`, `CaseSensitivity`, ...).
- **Gui** (`qt_gui`): `QColor`, `QFont`, `QGenericMatrix`, `QGuiApplication`, `QImage`,
  `QPainter`, `QPainterPath`, `QPen`, `QPolygon(F)`, `QQuaternion`, `QRegion`, `QVector2D/3D/4D`.
- **Qml** (`qt_qml`): `QQmlApplicationEngine`, `QQmlEngine`, `QQmlImageProviderBase`.
- **Quick Controls** (`qt_quickcontrols`): `QQuickStyle`.
- **Containers, by instantiation** (generated per type, so not generic):
  - `QList`/`QVector`: `bool`, all integer widths, `f32`, `f64`, `QByteArray`, `QColor`, `QDate`,
    `QDateTime`, `QLine(F)`, `QMargins(F)`, `QPoint(F)`, `QRect(F)`, `QSize(F)`, `QString`,
    `QTime`, `QUrl`, `QUuid`, `QVariant`, `QPersistentModelIndex` (QList also `*mut QObject`).
  - `QSet`: scalars, `QByteArray`, `QDate`, `QDateTime`, `QTime`, `QString`, `QUrl`, `QUuid`,
    `QPersistentModelIndex`.
  - `QHash`: **only** `<i32, QByteArray>` and `<QString, QVariant>`.
  - `QMap`: **only** `<QString, QVariant>`.
- **`QVariant`**: about 60 `QVariantValue` types (scalars, geometry, `QString`, `QUrl`,
  `QStringList`, `QByteArray`, `QImage`, `QColor`, JSON types, `QVariantList`, `QVariantMap`,
  `QVariantHash`, `QModelIndex`, `QObject*`, several `QList<T>`). Custom Rust or C++ types are
  not supported; the route is `QVariantMap`/`QJsonObject`.
- **`cxx-qt-lib-extras` 0.10.0** (verified `cxx-qt-lib-extras/src`, `build.rs`): `QApplication`
  (links `Widgets` and `Gui`), `QCommandLineParser`, `QCommandLineOption`, `QElapsedTimer`,
  `QEventLoop`.

Gaps that matter for a mail client (all verified by listing the source tree):

- **Not bound at all**: `QJSValue`, `QJSEngine`, `QQmlContext`, `QQmlComponent`,
  `QQmlListProperty`, `QTranslator`, `QLocale`, `QTimer`, `QThread`, `QFile`, `QDir`,
  `QSaveFile`, `QSettings`, `QStandardPaths`, `QRegularExpression`, `QProcess`, `QDebug`,
  `QClipboard`, `QMimeData`, `QDrag`, `QIcon`, `QPixmap`, `QTextDocument`, `QNetwork*` (the Rust
  side would use Rust crates for files, time zones data, networking, JSON, regular expressions).
- **`QDateTime` and `QTimeZone`**: bound, with `chrono` and `time` conversions. `QTimeZone` has
  `from_iana`, `system_time_zone`, `utc`, `from_offset_seconds`; no transition or offset-at-time
  queries were found in the listing.
- **`QUrl`**: bound with accessors, `from_user_input`, `from_encoded`; optional `url` crate.
- **`QImage`**: `from_data`, and `unsafe from_raw_parts`, `from_raw_parts_mut`, `from_raw_bytes`
  (zero-copy over Rust memory, with a deleter for the `Vec` case), scaling, pixels
  (`gui/qimage.rs`). The `image` crate integrations convert from `RgbaImage`.
- **`QByteArray`**: `as_slice`/`as_mut_slice` view the buffer without copying; construction from
  `&[u8]` copies (`core/qbytearray.rs`). No `from_raw_data` (no borrowed `QByteArray`).
- **`QString`**: UTF-16 inside Qt; `String` conversions copy. Qt's own post notes `QString`
  avoids UTF conversions at the boundary (verified).

## 5. `cxx-kde-frameworks` and the KDE "Kirigami with Rust" tutorial

**The crate** (verified: clone of https://github.com/KDE/cxx-kde-frameworks at
`.../dl-cxxqt2/kde`, last commit 2026-11-29; it is a mirror of
`invent.kde.org/libraries/cxx-kde-frameworks`):

- Version 0.1.0, edition 2024, depends on `cxx-qt` 0.10.0 and `cxx-qt-lib-extras` 0.10.0.
  **Not on crates.io** (the API returns "crate does not exist" for `cxx-kde-frameworks`). The KDE
  tutorial uses a `git` dependency. MPL-2.0. Author per file headers: Darshan Phaldesai.
- Binds KDE Frameworks 6: KCoreAddons (`KAboutData`, `KFormat`, `KPluginMetaData`, license enum),
  KI18n (`KLocalizedString`, `KLocalization`, `i18n*` helpers, `setup_localized_context`),
  KCrash, KIconThemes (`KIconTheme::init_theme`), KConfigWidgets (`KStyleManager`), KCMUtils
  (`KQuickConfigModule`). Not bound: KDBusAddons, KConfig, KNotifications, Kirigami itself
  (QML-only anyway).
- **It contains C++**: 8 `.cpp` and 9 `.h` files, one wrapper pair per binding. The build script
  finds KF6 with the `cmake-package` crate (`find_package(KF6...)`), so **CMake and the KF6
  development files must be present at build time**, and `cc_builder` gets their include
  directories.
- Its workspace `Cargo.toml` lists `qtbridge = "0.4.1"` for the examples.
- Examples: `examples/simplemdviewer` and `examples/kontrast` (a Rust port of KDE's Kontrast
  with QML pages, `zbus`, `tokio`, an `.qrc`).
- The KDE page says: "Depending on what happens when this new technology [Qt Bridges] is
  published, the KDE Frameworks bindings might undergo large changes" (verified,
  https://develop.kde.org/docs/getting-started/rust/rust-bindings/).

**The tutorial** (verified, https://develop.kde.org/docs/getting-started/rust/rust-app/ and
`.../rust-bindings/`):

```
simplemdviewer/
  CMakeLists.txt      # only to install files; wraps the crate with Corrosion
  Cargo.toml  build.rs
  org.kde.simplemdviewer.{desktop,json,svg,metainfo.xml}
  src/main.rs  src/mdconverter.rs  src/qml/Main.qml
```

- It is Cargo-buildable (`cargo build`, `cargo run --target-dir build/`); CMake exists for the
  install step ("Cargo lacks the ability to install more than just executables").
- **No C++ in the project**: the only non-Rust, non-QML source is CMake.
- Its code: `QApplication::new()` from `cxx_qt_lib_extras`; `KCrash::initialize()`;
  `KLocalizedString::set_application_domain(...)`; `QGuiApplication::set_desktop_file_name`;
  `QQuickStyle::set_style("org.kde.desktop")` unless `QT_QUICK_CONTROLS_STYLE` is set;
  `KAboutData::set_application_data`; `ki18n::setup_localized_context(engine.upcast_pin())`;
  `engine.load("qrc:/qt/qml/org/kde/simplemdviewer/src/qml/Main.qml")`.
- The tutorial's versions are stale: `cxx-qt = "0.8.0"` with the `link_qt_object_files`
  feature (0.10.0 is current; the feature is removed on `main`).
- **Kirigami availability** (verified KDE pages): outside Linux, Kirigami comes from KDE Craft
  ("It can be used to install Kirigami on Windows, Android and macOS",
  `develop.kde.org/docs/getting-started/kirigami/setup-cpp/`). Homebrew has no Kirigami formula
  (`brew search kirigami` found nothing; the local index may be stale). The Windows page
  (`.../platforms-windows/`) says a Kirigami app must set `QApplication::setStyle("breeze")`
  and `QQuickStyle::setStyle("org.kde.desktop")`, and call `KIconTheme::initTheme()` before the
  application object; those three are all reachable (A or B) from Rust as shown above.
- The same `rust-app` tutorial also has a Flatpak page (`rust-flatpak/`); its contents were not
  read.

## 6. Other Rust + QML applications and the alternatives

### 6.1 Applications (read from shallow clones on 2026-12-07; popularity not measured)

- **Grexa (github.com/visorcraft/Grexa), grep GUI, v1.12.0, GPL-3.0**: 0.10; **1**; Cargo workspace
  of 6 crates, GUI in `apps/grexa-gui` (28 QML files, 5 QObject files); Kirigami; AppImage, Flatpak,
  deb, rpm, Arch packaging; last commit 2026-11-30
- **Kiosque (github.com/niltonperimneto/kiosque), Flatpak store for Plasma**: `qtbridge` (not
  CXX-Qt); **0**; `rust/{core,app,updater}`, `qml/`, `po/`, built by **Meson** around Cargo;
  Kirigami; KI18n called through QML but gettext in Rust; has a Qt Quick Test runner (section 9);
  last commit 2026-11-25
- **timerec (github.com/mavlenkov/timerec)**: 0.10; 0; 2 Rust files, 1 QML file; a small Kirigami
  example; last commit 2026-10-15
- **Kontrast, in cxx-kde-frameworks `examples/`**: 0.10; 0; Cargo-only, QML pages, zbus; a port, not
  a shipped app
- **KDE `simplemdviewer` tutorial**: 0.8; 0; section 5
- **antroids/cxx-qt-kirigami**: old; 0; template, last commit 2023-04-05
- **duckydeck-studio (russellmilliner), 2026-12-05**: 0.7.2; 560 `.cpp`/`.h`, 55 `CMakeLists.txt` in
  tree; not examined further, so unknown whether the C++ is its own
- **CXX-Qt `examples/`: `cargo_without_cmake`, `qml_minimal`, `qml_features`, `todo_app`,
  `qml_multi_crates`, `demo_threading`**: 0.10; `demo_threading` and the `qml_features` tests have
  C++; upstream

Grexa's build (verified `apps/grexa-gui/build.rs`): `CxxQtBuilder::new_qml_module(QmlModule::new(
"com.visorcraft.Grexa").version(1, 0).qml_files([...28 files...]))`, `.qrc_resources(...)` for
images, `.file("src/qobjects/search.rs")` and four more, then `unsafe { builder.cc_builder(|cc| {
cc.file("src/icon_theme.cpp"); }) }`. A dev-mode switch loads QML from the file system instead
of `qrc:`. Its `main.rs` listens to `objectCreationFailed` and prints the import paths, because
"a failed load in a packaged build ... almost always means a required QML module is missing from
the bundle".

I found no widely shipped end-user application built on CXX-Qt in this search; the KDE
tutorial, Kontrast and Grexa are the most substantial. That is a search result, not a census.

### 6.2 Alternatives

- **Qt Bridge for Rust** (Qt Group; `qtbridge` crate, 0.4, "technology preview"; blog
  https://www.qt.io/blog/rust-bindings-cxx-qt-vs-qt-bridge, 2026-11-24, verified):
  - `#[qobject]` on a plain Rust impl, `qproperty!`, `#[qsignal]`, `#[qslot]`, `QApp::new()
    .register::<T>().load_qml(include_bytes!(...)).run()`; a `QListModel` trait hides the
    begin/end protocol. "No C++ types appear in your Qt Bridge code."
  - Under the hood it uses CXX, cxx-qt-lib and `qt-build-utils` from CXX-Qt (qtbridge 0.3 and
    0.4 need cxx-qt 0.10). Needs Qt 6.10 or later (6.12 recommended). Licensed like Qt
    (commercial or LGPL-3); a reader comment complains and Qt replied "we're looking into
    licensing".
  - **Gap**: "Qt Bridge doesn't generate any C++ code, so it isn't yet compatible with these
    tools [qmlls and qmlcachegen]. We ... are confident this gap will be closed by version 1.0."
  - It exposes "only selected" Qt classes, so Widgets, `QApplication` and the KDE bindings are
    not its job; it can coexist with CXX-Qt in one QML engine (KDAB's
    `cxx-qt-qtbridge-examples`).
- **`qmetaobject-rs`** (woboq): crate 0.2.10 (2023-11-03), qttypes 0.2.12 (2024-10-22), repository
  last commit 2026-04-12 ("bump syn to 2"); build code mentions Qt 6.0 to 6.10 (verified,
  `qmo/CHANGELOG.md`, `qmetaobject/build.rs`). Macro-based, bundles its own C++ glue, no qmldir
  or `.qmltypes` generation (recalled). Not tracking Qt 6.12 releases.
- **`qml-rust`**: no crate of that name on crates.io; the repository
  (White-Oak/qml-rust) last commit 2017-02-28 and bundles DOtherSide C++ (verified, clone).
  Abandoned.
- Slint is out of scope.

## 7. QML tooling in CI

Docs: Qt 6.12.1 "Qt Qml Tooling" and the per-tool pages on doc.qt.io (verified today).

- **Where the tools come from**: `qmllint`, `qmlformat`, `qmlcachegen`, `qmltyperegistrar`,
  `qmlimportscanner`, `qmltestrunner`, `qmlprofiler`, `qmlpreview` belong to `qtdeclarative`;
  `qmlls` also needs the language-server module (`qtlanguageserver`, recalled). On this machine
  Homebrew has only `qtbase`; `qtdeclarative`, `qttools` and `qtlanguageserver` exist as 6.12.1
  formulae but are not installed (`brew info`, observed). Not checked: which of these tools each
  aqtinstall or distribution package ships (aqtinstall's default `install-qt` fetches the base
  set including qtdeclarative and qttools; recalled from its docs).
- **qmllint** (verified, `qtqml-tooling-qmllint.html`): levels `info`/`warning`/`error`/
  `disable` per category; `.qmllint.ini` found from the file's directory upward;
  `--write-defaults`; `--max-warnings`; `--json`; `--unused-imports=error`; inline
  `// qmllint disable <category>`. Categories include `UnqualifiedAccess`, `UnresolvedType`,
  `MissingProperty`, `ImportFailure`, `ContextProperties`, `Deprecated`, `CompilerWarnings`
  (off by default; flags code qmlsc could not compile) and the `Quick.*` set.
- **Rust-defined types in qmllint**: cxx-qt-build exports `qmldir` and `*.qmltypes` for every
  module to `target/cxxqt/qml_modules` (book `concepts/build_systems.md`, "QML Lint"), so
  `qmllint -I target/cxxqt/qml_modules qml/Main.qml` resolves them. Also pass the Kirigami
  import path. Caveat (verified): cxx-qt 0.10.0 ran `qmlcachegen` before `qmltyperegistrar`,
  so AOT code used a stale `plugin.qmltypes`; issue #1508; fixed on `main` only.
- **qmlls** (verified, `qtqml-tooling-qmlls.html`): finds build output through `--build-dir`,
  `QMLLS_BUILD_DIRS` or `.qmlls.ini`; cxx-qt-build writes a `.qmlls.ini` next to `Cargo.toml` if
  absent. Issue #1493: that write panics on a read-only checkout. `--no-cmake-calls` skips CMake.
- **qmlformat** (verified): `-i` in place, `-F` file list, `--write-defaults` for
  `.qmlformat.ini`, `-W` column width, `-n` normalise order. Needs no build output.
- **qmlcachegen**: run by cxx-qt-build per QML file (`qt-build-utils/src/tool/qmlcachegen.rs`),
  giving bytecode plus C++ for functions it can analyse. **qmlsc is not available**: it is the
  Qt Quick Compiler Extensions, commercial only (Qt docs, "QML script compiler", verified), and
  cxx-qt never calls it. `qmltc` is not wired in either (no hit in `cxx-qt-build`).
- **qmltestrunner**: exists in qtdeclarative 6.12 (`tools/qmltestrunner/`, verified on
  code.qt.io) but has no doc page in 6.12. It loads QML from disk, so it cannot see a Rust
  QML module that exists only as a static plugin in your binary. For component tests that need
  Rust types, use the Rust-built runner in section 9.
- **qmlpreview** and **qmlprofiler** (verified): both need the application built with QML
  debugging enabled (`QT_QML_DEBUG`, CMake's `QT_ENABLE_QML_DEBUG`). From Cargo, pass the define
  through `cc_builder` or call `QQmlDebuggingEnabler::enableDebugging(bool)`, a static function
  (inferred reachable; documented in `qqmldebuggingenabler.html`). `qmlprofiler` runs the
  executable and records over TCP port 3768 by default. `qmlpreview --resource <qrc>` maps
  resource paths back to disk, which matters because the QML is embedded.
- **Cost of Cargo versus CMake here**: CMake's `qt_add_qml_module` runs `qmllint` as a build
  target and `qmlls` reads `build/`; with Cargo you run the tools yourself in CI, after the
  build has produced `target/cxxqt/qml_modules`.

## 8. Translations

- **QML side** (verified, Qt Linguist and "Qt global object" docs, 6.12): `qsTr()`, `qsTrId()`,
  `qsTranslate()`, `QT_TR_NOOP`; `qsTr(text, disambiguation, n)` handles plurals; `lupdate`
  extracts from `.qml`/`.js` into `.ts` and `lrelease` makes `.qm`. Both tools come from
  `qttools` (not in `qtbase`).
- **Rust side**: `lupdate` does not read Rust. There is no `tr` for Rust strings; the
  maintainers' answer in issue #429 is to translate in Rust or pass through QML (verified issue
  text). Loading a `.qm` at runtime needs `QTranslator`, which is unbound (section 3).
  Routes: (1) put all user-visible text in QML (Rust returns data and error codes); (2) bind
  `QTranslator` yourself (B, inferred); (3) use KI18n through cxx-kde-frameworks, which brings
  KF6 and CMake into the build (section 5); (4) Kiosque's route: gettext in Rust, exposed to
  QML as an `L10n` singleton with `i18n`, `i18nc`, `i18np` slots, strings extracted by `xgettext`
  with custom keywords and a codemod script (verified, `app-kiosque/rust/app/src/bridge/l10n.rs`
  and `po/`). The cost is that arguments are always passed as string arrays.
- cxx-qt's CMake route can add translations with Qt's CMake functions; the Cargo route has no
  equivalent step (inferred from `qt_add_translations` being CMake-only; recalled).

## 9. Testing without C++

- **Rust unit tests**: ordinary `cargo test`. Tests that link Qt need
  `cxx_qt::init_crate!`/`init_qml_module!` (book `common-issues.md`, verified). `panic =
  "abort"` is ignored for test profiles (spike observed).
- **Qt Test-style tests of Rust QObjects**: upstream writes them in C++ with QTest and
  `QSignalSpy` (`cxx-qt/tests/basic_cxx_qt/cpp/main.cpp`, verified). From Rust, drive the objects
  directly: create them with `make_unique` or `UniquePtr`, call `#[qinvokable]` methods, and
  connect with `on_*` handlers. `QSignalSpy` is not bound (inferred reachable only with a
  shim or `make_unique`; unproven).
- **Item models**: `QAbstractItemModelTester` is C++ in `QtTest`. Constructing it needs
  `make_unique<QAbstractItemModelTester>(model*, mode)`, with `qt_module("Test")`; the mode enum
  must be redeclared (B, inferred, unbuilt).
- **QML component tests (Qt Quick Test), no C++**: verified in two forms.
  - `quicktest.h` (qtdeclarative 6.12) exports plain functions:
    `quick_test_main(int argc, char **argv, const char *name, const char *sourceDir)` and
    `quick_test_main_with_setup(..., QObject *setup)` (both `Q_QMLTEST_EXPORT`). The
    `QUICK_TEST_MAIN` macro is only sugar over them.
  - **Kiosque does exactly this** (`rust/app/src/quicktest_ffi.rs`): a `#[cxx::bridge]` with
    `include!("QtQuickTest/quicktest.h")` and `unsafe fn quick_test_main(argc: i32, argv: *mut
    *mut c_char, name: *const c_char, source_dir: *const c_char) -> i32;`, the comment "there is no
    hand-written C++ in the project". Its `build.rs` runs `qmake -query QT_INSTALL_HEADERS`
    and calls `cxx_build::bridge(..).include(..).compile(..)` (plain `cxx-build`, not cxx-qt),
    gated by a `test-util` feature; the binary `kiosque-quick-test` registers resources and
    types in Rust, then calls `quick_test_main` with `std::env::args`. Its CI script sets
    `QT_QUICK_BACKEND=software` (`scripts/test.py`). This uses `qtbridge`, but the call is
    independent of it, and the same shape works with cxx-qt (inferred).
  - cxx-qt's own QML tests use `QUICK_TEST_MAIN_WITH_SETUP` in C++
    (`examples/qml_features/tests/main.cpp`).
- **Headless**: Quick Test docs say to pass `-platform offscreen` to avoid windows (verified).
  Forum and CI-guide evidence says Qt Quick needs `QT_QUICK_BACKEND=software` on a headless Linux
  runner, or xvfb (secondary sources, not verified; Kiosque's use of `software` agrees). The
  spike's Qt Test run passed offscreen with Homebrew Qt on macOS (spike.md).
- **Coverage and fuzzing**: not investigated.

## 10. Packaging without CMake

- **What Cargo gives you**: one executable. Resources, icons, `.desktop` files, metainfo, and
  the Qt runtime are not installed by Cargo (KDE tutorial; book).
- **macOS**: `macdeployqt <app.app> -qmldir=<dir> -dmg -codesign=<id> -hardened-runtime
  -sign-for-notarization=<id>` exists locally (`-help` observed, Qt 6.12.1). It needs a `.app`
  directory (you assemble `Contents/MacOS`, `Info.plist`, icons yourself or use `cargo-bundle`
  0.12.0, 2026-09-20), and it uses `qmlimportscanner` for `-qmldir` (so QML on disk is needed).
- **Windows**: `windeployqt --qmldir <dir>` (Qt docs, "Qt for Windows - Deployment", verified).
  Same scanner dependency. MSVC runtime redistribution and signing are yours.
- **Linux**: AppImage through `linuxdeploy` + `linuxdeploy-plugin-qt`, Flatpak, or distro
  packages. `cargo-appimage` 2.4.0 (2025-11-24) and `cargo-deb` 3.8.0 (2026-09-01) exist; whether
  they handle Qt plugins was not checked.
- **Generic Cargo packagers**: `cargo-packager` 0.11.8 (2025-11-27) and `cargo-bundle` 0.12.0;
  neither is documented to run the Qt deploy tools (recalled, not checked).
- **The trap that Grexa documents** (verified, `packaging/appimage/build.sh`): because the QML
  is compiled into the binary as a Qt resource, linuxdeploy-plugin-qt's `qmlimportscanner` finds
  no QML on disk and bundles no QML plugins. The fix is `export QML_SOURCES_PATHS=<repo>/qml`.
  The same script also: needs two linuxdeploy passes, sets `QMAKE` to `qmake6`, copies the Qt SVG
  plugin, the `org.kde.desktop` style and the Breeze icons by hand, disables strip because of the
  `relr.dyn` section, and notes that a failed load shows only as a QML load error ("did not
  instantiate").
- **Kirigami**: needs Craft off Linux (section 5); how a Craft-built Kirigami would be fed into a
  Cargo build (`QMAKE` into Craft's Qt, plus import paths) was not tested.
- **Flatpak** for a Cargo app: the KDE `rust-flatpak` page exists (not read in detail).
- **Static Qt** would avoid the deploy tools, but was not investigated (section 1.2).

## 11. Panics and threads

- **Panics** (verified): the CXX-Qt book and source say nothing about panics (grep for
  "panic" in `book/` and `crates/`: no behaviour statements). cxx's book says a panic that
  crosses an `extern "Rust"` function aborts the process. The spike observed `SIGABRT` for a
  panic in a `#[qinvokable]`, for a closure run by `qt_thread().queue`, and for a panic on a
  Rust-spawned thread when `panic = "abort"` (with unwinding the thread died silently and the app
  lived). So a panic in any QML-called method kills the app; plan `catch_unwind` yourself at
  each boundary if you want recovery (inferred).
- **Threads** (verified, `cxx-qt/src/threading.rs` docs, book `traits.md`): `Threading` gives
  `qt_thread() -> CxxQtThread<T>`, which is `Send`; `queue(FnOnce(Pin<&mut T>) + Send + 'static)`
  posts onto the QObject's thread and runs while holding the Rust-object lock; after the object
  is destroyed it returns an `ObjectDestroyed` error. This works only for Rust-defined QObjects
  (issue #1155 open for imported ones).
- **Thread affinity**: nothing in the book states where QML-created Rust QObjects live
  (grep for "affinity" and "moveToThread": zero hits). By Qt rules (recalled) they live in the
  thread that created them (the GUI thread for QML). Moving them is unsupported by any
  documented API.
- **Async**: no async integration exists in CXX-Qt itself (no executor or `QEventLoop` bridge in
  `cxx-qt`; `QEventLoop` exists in extras). Rust runtimes (tokio) run on their own threads and
  return results through `queue`. Kontrast does this with tokio and zbus (verified, example
  `Cargo.toml`).
- **`Send`/`Sync`**: Rust QObject structs are reached from the Qt thread under the generated
  lock; the generated code declares `unsafe impl` for Qt types in cxx-qt-lib per type (recalled).

## 12. Closing list

(a) **Fully achievable** with no extra declarations (verified in source, or by a working
example; nothing here was built by me):

- Cargo-only build with a Rust `main`, an embedded QML module, static plugin, generated
  `qmldir`/`.qmltypes` (`cargo_without_cmake`, KDE `simplemdviewer`, Grexa).
- `QGuiApplication`, `QApplication` (extras), `QQmlApplicationEngine::load`, `QQuickStyle`,
  `QCommandLineParser`.
- Rust QObjects with properties, invokables, signals, singletons, uncreatable types, enums, flags.
- `QAbstractListModel` subclasses in Rust, including inherited begin/end calls and `roleNames`.
- Cross-thread updates through `qt_thread().queue`.
- KDE helpers through cxx-kde-frameworks: `KCrash`, `KLocalizedString`/KI18n context,
  `KAboutData`, `KIconTheme`, `KStyleManager`.
- `qmllint`, `qmlformat`, `qmlls` with `target/cxxqt/qml_modules`, once `qtdeclarative`
  is installed; `qmlcachegen` AOT during the build (with the 0.10.0 ordering bug, section 7).
- Qt Quick Test with `quick_test_main` declared through a bare cxx bridge (Kiosque).

(b) **Achievable with Rust-only `extern "C++"` declarations** (mechanism read in source, nothing
built, so each is a bet until a spike proves it):

- `QTranslator` plus `installTranslator`; `QSystemTrayIcon`; clipboard; `QMimeData` (with
  `make_unique`).
- `QQmlContext` context properties; `loadFromModule`; `QtWebEngineQuick::initialize`;
  `QQuickWindow::setGraphicsApi`; `QQmlDebuggingEnabler`.
- `QAbstractItemModelTester`; `createIndex` through `#[inherit]`; tree and table models.
- `QSyntaxHighlighter` through `#[base]` (hard); `QIcon` static functions (Grexa's shim).
- `KDBusService` (awkward flags argument); `qInstallMessageHandler` (needs a hand-written
  `ExternType`).

(c) **Not achievable without a C++ file today**:

- Subclassing non-QObject abstract classes: `QQuickImageProvider`, `QQuickAsyncImageProvider`,
  `QQmlNetworkAccessManagerFactory`, URL interceptors (PR #1142 for image providers is open).
- `Q_GADGET` value types (issue #352), QML attached types, extended and foreign types,
  `QQmlListProperty`, `QML_INTERFACE`.
- Custom `QSGNode`/scene-graph items (issue #604).
- `qmlsc` (commercial, not a C++ matter) and dynamic QML plugins from Cargo.
- Caveat: `cxx-kde-frameworks` and `cxx-qt-lib` carry their own C++ and CMake needs; that is
  inside dependencies, not our tree.

## 13. Not verified

- No build or run: every B item and every "inferred" statement.
- Whether offscreen renders Qt Quick on each platform without the software backend.
- Which tools Homebrew's `qtdeclarative` installs; what aqtinstall ships for 6.12 on each OS.
- The `cc` MSVC and Windows-GNU selection in practice (read, not run).
- Linux and Windows arm64 behaviour; no upstream CI exists for them.
- Kirigami packaging on Windows and macOS under Craft; static Qt for Kirigami.
- `lupdate` over QML in 6.12 in practice; `cargo-packager`/`cargo-bundle`/`cargo-deb` with Qt.
- Popularity of any application listed; whether duckydeck-studio's C++ is its own.
- The qmetaobject-rs Qt 6.12 compatibility (only build-script comments read).

## Sources

- CXX-Qt: https://github.com/KDAB/cxx-qt (clone, 2026-12-02), book at `book/src`,
  CHANGELOG.md, issues #352, #429, #555, #604, #697, #719, #1153, #1155, #1156, #1493, #1508,
  PR #1142.
- cxx 1.0.205 book and `cxxbridge-macro` source (local registry); `cc` 1.13.0 source.
- crates.io API (2026-12-07) for versions.
- https://github.com/KDE/cxx-kde-frameworks (clone, 2026-11-29);
  https://develop.kde.org/docs/getting-started/rust/ (`rust-app`, `rust-bindings`,
  `rust-flatpak`); https://develop.kde.org/docs/getting-started/kirigami/setup-cpp/ and
  `.../platforms-windows/`.
- https://www.qt.io/blog/rust-bindings-cxx-qt-vs-qt-bridge (2026-11-24).
- Qt 6.12.1 docs on doc.qt.io: Qt Qml Tooling, qmllint, qmlls, qmlformat, qmlpreview,
  qmlprofiler, QQmlDebuggingEnabler, Qt Linguist, Qt global object, Qt Quick Scene Graph
  adaptations, Windows deployment, QML script compiler.
- qtdeclarative `quicktest.h` and `tools/qmltestrunner` on code.qt.io (6.12).
- Grexa: https://github.com/visorcraft/Grexa; Kiosque: https://github.com/niltonperimneto/kiosque;
  timerec: https://github.com/mavlenkov/timerec; qmetaobject-rs:
  https://github.com/woboq/qmetaobject-rs; qml-rust: https://github.com/White-Oak/qml-rust.
- Local: `docs/superpowers/research/stage-00/spike.md`, `.../cpp-qt-config.md`; Homebrew
  `qtbase` 6.12.1, `macdeployqt -help`.
