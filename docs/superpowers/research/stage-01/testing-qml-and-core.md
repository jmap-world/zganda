# Testing QML, Qt objects and the core: research for `docs/TESTING.md`

Researched 2026-12-08. This replaces rows 12 to 16 and §§2.12 to 2.16 of
`docs/superpowers/research/stage-00/testing.md` (written for Qt Widgets); its Rust rows stand.

Marks. **verified** gives the file under `references/` (all at Qt 6.12.1 or the pinned CXX-Qt
revision `2e0365c0`) or the URL read today. **recalled** was not checked. **inferred** is
reasoning from verified facts, not built. Nothing here was built: this research changed no file
but this one, so every "works" below that says inferred or to be measured is still a claim.

Pins read today: Qt 6.12.1 (`ZGANDA_QT_VERSION` in `mise.toml`), Rust 1.100.1 (LLVM 23.1.5, from
`rustc -vV`), Homebrew llvm 23.1.7 and clang 23.1.7, cargo-nextest 0.9.152 (2026-11-13),
libtest-mimic 0.8.2 (2026-03-16), cargo-llvm-cov 0.9.4 (2026-12-06), crux_core 0.20.0
(2026-08-07). The last four are from `https://crates.io/api/v1/crates/<name>`, read today.

---

## 1. Recommendation table

| # | Need | Recommended | Version, date | Why, in one line |
| --- | --- | --- | --- | --- |
| 1 | QML behaviour tests | **Qt Quick Test**, started from Rust through the existing `quick_test_main_with_setup` declaration | Qt 6.12.1 | Already works in stage 0; has TestCase, SignalSpy, data rows, `tryCompare`, input simulation, `failOnWarning`. |
| 2 | Per-function results in nextest | A `harness = false` test target built on **libtest-mimic** that lists functions with `-functions` and runs one with `-input <file> Name::function`; fallback: one nextest test per `tst_*.qml` file | libtest-mimic 0.8.2; nextest 0.9.152 | nextest only sees what a libtest-compatible harness lists; Qt's JUnit file cannot be fed to it. |
| 3 | Headless platform | **`offscreen`** (`QT_QPA_PLATFORM`); Qt Quick then picks its software renderer by itself | Qt 6.12.1 | Seen working on macOS and Linux arm64 in stage 0; `minimal` cannot be used (no window exposure for Quick Test). |
| 4 | Item model contract | **`QAbstractItemModelTester`** in `Fatal` mode, constructed from Rust through cxx; a `QCoreApplication` is enough; QtTest linked into test targets only | Qt 6.12.1 | Qt's own check of the model contract; abort on a violation is a plain nextest failure. |
| 5 | CXX-Qt QObjects without QML | Rust integration tests (`crates/shell/tests/`) that build the object with `make_unique`, call invokables, count signals with the generated `on_*` connect functions, and spin a `QCoreApplication` for queued calls | CXX-Qt `2e0365c0` | nextest runs one process per test, which fits Qt's one-application-per-process rule. |
| 6 | Accessibility (later stage) | Read `Accessible.*` from Quick Test for what we set; `QAccessible::queryAccessibleInterface` through cxx for the effective name, role and state; AT-SPI WebDriver only as a Linux slow job | Qt 6.12.1 | Needs no screen reader; the C++ route is the only one that sees defaults Qt derives (a Button's name from its text). |
| 7 | Golden images | **None in the gate.** `grabImage` pixel probes only where a colour or size is the behaviour | Qt 6.12.1 | Raster output differs by platform, font and style; Qt itself keeps per-platform baselines with a fuzz level and human review. |
| 8 | Coverage | **cargo-llvm-cov** for Rust, plus the shim's C++ with `--include-ffi` where clang is the compiler (macOS); none for QML | 0.9.4, 2026-12-06 | Homebrew clang 23 matches rustc 1.100's LLVM 23 in the tool's compatibility table. |
| 9 | QML mutation testing | **None adopted.** `qmutant` is the only tool found; look at it again when it has a release | no release | One author, 0 stars, Linux x86_64 only, 46 commits; unfit as a gate. |
| 10 | The core's tests | Crux's style by hand: `update` returns a `Command`; assert its effects, resolve each by hand, feed the event back | crux_core 0.20.0 (model only; not a dependency) | No mock, no thread, no clock; see §7 for the helpers to write. |

---

## 2. Q1: Qt Quick Test at Qt 6.12.1

### What it offers (all verified in `references/ref-docs/qt/qtdeclarative/src/qmltest/`)

- **TestCase** (`TestCase.qml`): functions named `test_*` run in name order (the framework sorts
  them); `initTestCase`, `cleanupTestCase`, `init`, `cleanup`; `when: windowShown` waits for the
  window; `name` prefixes results.
- **Assertions:** `compare`, `fuzzyCompare`, `verify`, `fail`, `skip`, `expectFail`,
  `expectFailContinue`, `warn`, `ignoreWarning`.
- **Waiting:** `tryCompare(obj, prop, expected, timeout = 5000)`, `tryVerify(fn, timeout = 5000)`,
  `wait`, `waitForRendering`, `sleep`, `isPolishScheduled`. `SignalSpy` has `count`, `valid`,
  `signalArguments`, `clear()`, `wait(timeout = 5000)` (`SignalSpy.qml`).
- **Data-driven tests:** a function `test_x_data()` returns rows with a `tag`; `init_data()` gives
  default rows. A row's tag names it in failures.
- **Input simulation:** `keyPress/Release/Click`, `keySequence`, `mousePress/Release/Click/
  DoubleClickSequence/Move/Drag/Wheel`, `touchEvent`. Events reach the focused item and only once
  the window is shown. If another window steals focus, the docs give `requestActivate()` and
  `tryCompare(window, "active", true)`.
- **Images:** `grabImage(item)` returns an object with `width`, `height`, `red/green/blue/alpha
  (x, y)`, `pixel(x, y)`, `equals(image)` and `save(path)`.
- **Warnings:** `failOnWarning(msg)` (since 6.3) takes a string or a pattern; with no argument it
  matches every warning (the code turns `undefined` into an empty pattern, `TestCase.qml:1341`);
  `failOnWarning(/.?/)` in `init()` fails every test that warns. Patterns clear after each test
  function. `ignoreWarning` wins over it.
- **Benchmarks:** functions named `benchmark_*` run repeatedly and report an average;
  `benchmark_once_*` runs once.
- **Dynamic objects:** `createTemporaryObject` and `createTemporaryQmlObject` destroy the object
  at the end of the test function even after a failure.
- **C++ hooks** (`qtquicktest-index.qdoc`): `QUICK_TEST_MAIN_WITH_SETUP` calls
  `applicationAvailable()`, `qmlEngineAvailable(QQmlEngine*)` (once per test file, so each file
  has its own engine) and `cleanupTestCase()` on a setup QObject. `crates/shell/src/quicktest.rs`
  already does this from Rust (verified, repository).

### Command line

Verified in `quicktest.cpp` (lines 437 to 520) and `qtbase/src/testlib/doc/src/qttestlib-manual.qdoc`:

- QML-specific: `-input <dir|file.qml|file.qmltests>`, `-import`, `-plugins`, `-translation`,
  `-file-selector`, `-opengl`. Everything else goes to Qt Test's parser.
- **Selecting a function:** positional `TestCaseName::function`, optionally `:datatag`
  (`TestCase.qml:2034-2050` matches `name + "::"`). Run against a directory, only the file that
  holds the name runs; a name found nowhere is reported and counted as a failure
  (`quicktest.cpp` end of function).
- **Listing:** `-functions` prints the functions and quits. It still builds the application and
  the engine, so it needs the platform plugin. `-datatags` is a Qt Test option; whether it works
  for QML rows is not shown in the source I read (the loop only checks `printAvailableFunctions`),
  so per-row listing is **not available** (inferred).
- **Output:** `-o file,format` with `txt`, `csv`, `junitxml`, `xml`, `lightxml`, `teamcity`, `tap`;
  `-o -,format` is standard output; the first form may be repeated for several formats.
  `-v1`, `-v2`, `-vs`, `-silent`; `-maxwarnings n`; `-eventdelay`, `-keydelay`, `-mousedelay`;
  `-nocrashhandler`; `-skipblacklisted`.
- **Repeat:** `-repeat n` ("only supported with the plain text logger"; a developer tool).
  nextest's retries and stress runs do the same job better.
- **Watchdog:** `QTEST_FUNCTION_TIMEOUT` (milliseconds; default five minutes per function in
  the docs read; on expiry `qFatal`, so the process aborts). nextest's `slow-timeout` stops it
  sooner.
- **Exit status:** the number of failures (`quick_test_main_with_setup` returns it).

### Platform plugins with no display

- **`offscreen`:** works on macOS and on Linux arm64 under Qt 6.12.1 in this repository
  (`docs/ANALYZER-CONFIG.md` log: `test-slow` 11 of 11 on both, 2026-12-08). The Qt docs say it
  is "only fully supported on X11" (`qttestlib-manual.qdoc:366`); the repository's runs do not
  contradict that for what they test, but nothing was run with an OpenGL or Metal renderer.
  Its integration reports `RhiBasedRendering = false` (`offscreen/qoffscreenintegration.cpp:335`),
  and Qt Quick then picks the **software** scene-graph backend unless one is requested
  (`qtdeclarative/src/quick/scenegraph/qsgcontextplugin.cpp:114-120`). So tests exercise the
  software renderer, never Metal or Vulkan. The software adaptation cannot draw `ShaderEffect`
  and particles, and text is rasterised in software, unlike the GPU path
  (`adaptations.qdoc` "Software Adaptation"). Kirigami components that use shader effects
  therefore render differently or not at all.
- **`minimal`:** has `RhiBasedRendering = false` too, but it is for tools without windows and its
  font database is a dummy (`minimal/qminimalintegration.cpp:95`). Quick Test shows a window
  and waits for exposure, so use `offscreen`.
- **Not testable headless:** real focus and activation by a window manager, native menus and
  dialogs, the platform theme and DPI, any accessibility bridge (needs a client), drag between
  processes, notifications.
- On Linux, KDE's Kirigami and Kirigami Addons pass `-platform offscreen` only on Windows in their
  CMake; their Linux CI has a display (`kirigami-addons/autotests/CMakeLists.txt`, verified).

### Known limits

- "No binary compatibility guarantee" for the module; source compatibility only
  (`qtquicktest-index.qdoc`). Fine for a pinned Qt.
- A window is always created and shown, "even if the test code doesn't involve any Quick UI"
  (same file). Under the project's rule 17 that makes every QML test **slow group** unless the
  owner counts an offscreen window as cheap (§10, choice 2).
- One `QQuickView` and one engine per `tst_*.qml` file; an empty view is resized to 200 by 200
  (`quicktest.cpp:646`). A file that does not compile is reported and skipped.
- One QGuiApplication per process, created inside `quick_test_main` unless one exists. The
  stage 0 setup creates its own application first.
- Linking `QtQuickTest` is recorded in `crates/shell/build.rs` as enabling the QML debugger when
  loaded; stage 0 therefore links it into `zganda-test-qml` only (repository comment; I did not
  re-derive it). Any new test binary that links Qt Test modules must keep them out of `zganda`.
- Test functions in a file run in name order; tests share the file's engine and window.

### Reporting per function to nextest

nextest lists tests by running the binary with `--list --format terse` and runs each by name with
`--nocapture --exact`. A custom harness must follow those rules; libtest-mimic 0.4.0 or 0.5.2 and
later is the supported way (`https://nexte.st/docs/design/custom-test-harnesses/`, verified).
nextest has no input for another tool's JUnit file, so Qt's `-o ...,junitxml` cannot become
nextest results. Options:

| Option | Granularity | Cost | Notes |
| --- | --- | --- | --- |
| A. One nextest test per `tst_*.qml` file, running `zganda-test-qml -input file` as a child (today) | file | none | What stage 0 does and what KDE does with one CTest per file (`kirigami-addons/autotests/CMakeLists.txt`). A failure message names the function in the captured output. |
| B. `harness = false` + libtest-mimic: at `--list`, run `zganda-test-qml -functions` and parse; each trial runs `-input <file> Name::function` in the same process the harness was started in | function | one process per function: Qt application, engine, window, Breeze check, about 0.15 s each in stage 0's measure | nextest already runs one process per test, so the trial calls `quick_test_main` in-process and the harness needs no child. Per-row tags are not listable. |
| C. One process per file, parse JUnit, report from a Rust wrapper | function, after the fact | a parser and a reporter of our own | Reimplements what B gives. Not recommended. |

Recommendation: **A now, B when a file holds enough functions that a failure's location matters.**
B must be measured for the listing time (`-functions` starts the application) because nextest
lists once per run and then once per test with `--exact`; the harness should answer `--exact` from
the name without listing (the nextest page says so, "efficiently identify single tests").
Lints that touch a harness `main`: `exit`, `print_stdout`, `print_stderr`, `missing_docs`,
`tests_outside_test_module`, `unused_results` are all `warn` in the root `Cargo.toml` (verified);
libtest-mimic's `Arguments`, `Trial` and `run` return a `Conclusion` whose `exit_code()` can be
returned as `ExitCode`, so `exit` is avoided (libtest-mimic's API: **recalled**).

Alternatives not chosen: `qmltestrunner` ships with Qt (`/opt/homebrew/bin/qmltestrunner`, seen)
but loads QML from disk and cannot see a module that is a static plugin of our binary
(`research/pivot/cxx-qt-qml.md` §8, verified there). Spix and Squish drive a running application
and are for end-to-end work, not for component tests (§5).

---

## 3. Q2: `QAbstractItemModelTester`

### API (verified, `qtbase/src/testlib/qabstractitemmodeltester.h` and `.cpp`)

- `class Q_TESTLIB_EXPORT QAbstractItemModelTester : public QObject`, since Qt 5.11.
- Constructors: `(QAbstractItemModel *model, QObject *parent = nullptr)` which reports through
  Qt Test; `(QAbstractItemModel *model, FailureReportingMode mode, QObject *parent = nullptr)`.
- `enum class FailureReportingMode { QtTest, Warning, Fatal }`: Qt Test failure; a warning in
  the logging category `qt.modeltest`; `qFatal` (abnormal termination). The class documentation
  says to pass a mode explicitly **outside a test case**.
- `model()`, `failureReportingMode()`, `setUseFetchMore(bool)` (since 6.4, default true).
- It connects to every row, column, layout, reset and data signal of the model and re-runs all
  its checks on each, and once in the constructor. A null model is `qFatal`. It makes
  non-destructive reads and attempts illegal writes it expects to be rejected; it never does
  meaningful destructive testing.
- Debug output only under `qt.modeltest`, off by default.

### Where it lives, and what application it needs

- Module Qt **Test** (`QtTest`, library `Qt6Test`), header `<QtTest/QAbstractItemModelTester>`.
  Its CMake lists `Qt::Core` as the public library; the header includes Gui value types only
  `#ifdef QT_GUI_LIB` and the Gui roles check uses `QMetaType` and `canConvert`, never constructs
  a `QPixmap` (`qabstractitemmodeltester.cpp:640-670`). So the tester needs **no QGuiApplication**.
  Whether it needs a `QCoreApplication` at all is not stated: it creates no timers or queued
  calls itself. The models under test may (CXX-Qt's `CxxQtThread::queue` uses
  `Qt::QueuedConnection`, `cxx-qt/include/thread.h:85`), so use a `QCoreApplication` and spin it
  when the model uses a thread. Inferred.
- **Present in both Qt installs** (verified today): Homebrew's Qt 6.12.1 has
  `/opt/homebrew/lib/QtTest.framework` with `Headers/QAbstractItemModelTester` and
  `QtQuickTest.framework`; the aqtinstall Qt 6.12.1 in the `zganda-linux` machine has
  `libQt6Test.so.6.12.1`, `libQt6QuickTest.so.6.12.1` and `bin/qmltestrunner`. CI uses the same
  installer through `jurplel/install-qt-action` with `modules: qtshadertools`; the base archive
  carries QtTest, so no extra module name is expected (inferred; CI's first run is owed, as
  `docs/PLATFORMS.md` says for the installer).

### Declaring and constructing it from Rust

The model is a CXX-Qt `#[qobject]` with `#[base = QAbstractListModel]` (or a table or tree base),
as `examples/qml_features/rust/src/custom_base_class.rs` does (verified). Pieces, with what is
known:

1. **The type.** `unsafe extern "C++" { include!(<QtTest/QAbstractItemModelTester>); type
   QAbstractItemModelTester; }` is a cxx opaque type, as stage 0 does for QtQuickTest's header
   (`crates/shell/src/quicktest.rs`, verified). To hold it in a `UniquePtr` it needs the cxx
   `QObject` base for lifetime reasons only if parented; a bare `UniquePtr` is enough.
2. **The constructor.** Stage 0 already calls `rust::cxxqtlib1::make_unique<T, Args...>` from
   `cxx-qt-lib/common.h` for `ZgandaTestSetup` (verified in `quicktest.rs`). The same template
   can instantiate `make_unique<QAbstractItemModelTester>(QAbstractItemModel*, Mode)` with
   `#[rust_name]`. **Inferred, unbuilt.**
3. **The model pointer.** The tester wants `QAbstractItemModel*`. The CXX-Qt object upcasts with
   `cxx_qt::casting::Upcast` through a declared `QAbstractListModel` and, for the second step to
   `QAbstractItemModel`, the transitive-cast macro `impl_transitive_cast!` (book,
   `concepts/casting.md`, verified). That needs a `QAbstractItemModel` type declared in the
   bridge with `#[qobject]` and `#[base]` as the chain requires; **not built**.
4. **The mode enum is the one real obstacle.** `FailureReportingMode` is a scoped enum nested in
   the class. A cxx extern enum named inside a class is not something I found documented; cxx-qt
   declares Qt's namespaced enums with `#[namespace = "Qt"]`, which would emit `Qt::Name`
   textually (**inferred**), and the same trick with `#[namespace = "QAbstractItemModelTester"]`
   might emit `QAbstractItemModelTester::FailureReportingMode`. If it does not, the choices are:
   a) use the **one-argument constructor** (Qt Test reporting) and accept that outside a running
   Qt Test the failure goes to Qt Test's logger without failing the process, which I did not
   verify and which I would not rely on; b) pass the mode as an integer through a C++ helper,
   which is a **C++ file**, and only `crates/shim` may hold one. **A C++ file is not obviously
   avoidable; it depends on the experiment in item 4.** If it comes to that, one forwarding
   function in the shim (`make_model_tester(QAbstractItemModel*)` fixing `Fatal`) is the
   narrowest addition, and the shim would link `QtTest` into every binary that links the shim
   unless it is made a dev-only feature; that conflicts with keeping Qt Test out of the product.
5. **Linking.** The product must not link QtTest. Cargo has `cargo::rustc-link-arg-tests=` and
   `-bin=` (`https://doc.rust-lang.org/cargo/reference/build-scripts.html`, verified list);
   `crates/shell/build.rs` already uses the `-bin` form for QuickTest (verified). Use `-tests`
   for QtTest. cxx-qt-build's `qt_module("Test")` would link the whole crate; avoid it.
6. **Reporting mode to use.** `Fatal`: an abort fails the nextest test with the message on
   standard error and cannot be missed; `Warning` needs a message handler that cxx-qt-lib does not
   bind (`qInstallMessageHandler` was not found in `cxx-qt-lib/src`; **checked by search only**).
   A drawback of `Fatal`: the first violation stops the test, no list of all violations.

The tester is exercised by changing the model: a test builds the model, attaches the tester,
then applies scripted and generated sequences of the core's diffs through the bridge's own entry
point, so every `rows*`, `dataChanged` and `modelReset` signal is checked as it is emitted.

Alternatives: write the model checks by hand in Rust (an invariant list against `row_count`,
`index`, `parent`): rejected as it reimplements a Qt-maintained check and cannot see the signals'
ordering rules the tester knows. A Qt Quick Test over a `ListView` catches only what the view
shows.

---

## 4. Q3: testing a CXX-Qt QObject from Rust without a QML engine

- **The CXX-Qt book** has no testing chapter. Its only test text is the instruction that tests and
  doctests must call `cxx_qt::init_crate!` and `init_qml_module!` or linking fails
  (`book/src/common-issues.md:60-85`, verified). Its examples have a single Rust test that does
  only that (`examples/qml_multi_crates/rust/main/src/main.rs:40`, verified), and
  `examples/qml_features/rust/build.rs:52-60` links the Quick module "so that cargo test can
  work".
- **CXX-Qt's own suite is C++ Qt Test.** `tests/basic_cxx_qt/cpp/main.cpp` at the pinned revision
  (read through the GitHub API today) is a `QTEST_MAIN` class that instantiates the generated
  C++ class of a Rust object, calls its methods, counts signals with `QSignalSpy`, and uses
  `QTRY_COMPARE` for the queued thread case. Its CMake runs it with `QT_QPA_PLATFORM=offscreen`
  except on Apple (`tests/CMakeLists.txt` lines 19-24 in that revision) and under valgrind.
  The QML tests are `QUICK_TEST_MAIN_WITH_SETUP` in C++ (`examples/qml_features/tests/main.cpp`).
  The reference copy under `references/ref-docs/cxx-qt` omits `tests/` and that directory.
- **From Rust with no C++ file:** yes in principle (inferred; nothing built). Steps:
  1. `make_unique::<Object>()` as `quicktest.rs` does for `ZgandaTestSetup` (verified).
  2. Call `#[qinvokable]` methods and set `#[qproperty]` values through the generated Rust
     setters; read them back.
  3. Count signals: connect with the generated `on_<signal>` function and an `Rc<Cell<u32>>`/
     `AtomicU32` in the closure. `QSignalSpy` is not bound by cxx-qt-lib (search of
     `cxx-qt-lib/src` found no hit), and is not needed.
  4. A direct call that emits a signal on the same thread needs **no application**: Qt object
     construction and direct signal delivery do not need one (recalled; Qt documents that
     queued delivery, timers and `deleteLater` do need an event loop).
  5. Anything that goes through `CxxQtThread::queue`, a queued connection, a timer or
     `deleteLater` needs a `QCoreApplication` and a spin: `cxx_qt_lib::QCoreApplication::new()`
     (`qcoreapplication.rs:132`, verified) and `process_events()` (line 200, verified), or
     `QEventLoop` from `cxx-qt-lib-extras` (`qeventloop.rs`, verified) for a bounded wait. A
     `QCoreApplication` built with `new()` takes its arguments from `std::env::args_os()`.
- **One application per process.** `QCoreApplication` is a singleton, `cargo test` threads share
  a process, so two tests that both build one conflict. nextest's process per test fixes this
  and is another reason to keep nextest (`nexte.st` "Why process-per-test", not re-read;
  the process-per-test model itself was read in the old survey and in the custom-harness page).
- **Where the tests live.** `crates/shell/Cargo.toml` sets `[lib] test = false` so the library
  has no unit-test harness (repository comment: it would otherwise trip `dead_code_pub_in_binary`).
  Tests of the objects must be integration targets, `crates/shell/tests/*.rs`, calling the
  library's public items; CXX-Qt makes bridge items `pub`. They link Qt through the crate's build
  script; they need `init_crate!` if the object is in a QML module. A target not named `slow` is
  in the fast group; a test that builds only a `QCoreApplication` creates no window and fits rule
  17's fast group.
- **Panic behaviour.** Cargo builds test targets with `panic = "unwind"` whatever the profile
  says (`research/pivot/cxx-qt-qml.md` §9, "spike observed"). A panic inside an invokable the
  test calls from Rust unwinds normally; the abort-at-the-bridge guarantee must be tested in the
  product-profile binary `zganda-test-abort`, as stage 0 did, not in these tests.

---

## 5. Q4: accessibility checks without a screen reader

Brief, for a later stage. Existing material in `research/pivot/qtquick-invariants.md` §C is not
repeated.

- **From QML (Quick Test), what we set.** `Accessible` is an attached type with `name`,
  `description`, `role`, `id`, `focusable`, `focused`, `checkable`, `checked`, `expandable`,
  `expanded`, `editable`, `selected`, `ignored`, `labelledBy`, `labelFor` and more
  (`qtdeclarative/src/quick/items/qquickaccessibleattached.cpp`, verified). A Quick Test can read
  them from every item it finds and assert that each control we declare has a non-empty name.
  **Limit:** it shows what is set on the attached object, not what Qt reports to a client: a
  `Button` with only `text` has no attached `name` yet has an accessible name through its
  `QAccessibleInterface` (inferred from the factory design in `qaccessiblequickitem.cpp`; not
  measured).
- **From C++ API, through cxx.** `QAccessible::queryAccessibleInterface(QObject*)`,
  `QAccessible::isActive()` and `QAccessible::setActive(bool)` are public static functions
  (`qaccessible_base.h:417-426`, verified). cxx-qt-lib already declares class statics with
  `#[Self = "QQuickStyle"]` (`quickcontrols/qquickstyle.rs`, verified), so they can be declared
  without a C++ file. `QAccessibleInterface::text(QAccessible::Text)` and `role()` are plain
  calls; `state()` returns a bit-field struct that cxx cannot bind, so states would need
  another route (**inferred**). **Quick emits accessibility events only while
  `QAccessible::isActive()`** (`qquickitem.cpp:2402, 2903, 3988, 4240`, verified), so a test must
  call `setActive(true)` first. Without it the tree may still be queryable; to be measured.
- **Qt's own helper** `QTestAccessibility` (`qtestaccessible.h`, verified) records and compares
  accessibility events; it is C++ and header-only, with no binding in cxx-qt-lib.
- **KDE's AT-SPI WebDriver, `selenium-webdriver-at-spi`.** Verified today
  (`https://develop.kde.org/docs/apps/tests/appium/`, dated 2026-06-15 in search results):
  an Appium (Selenium) driver for Linux using AT-SPI2; it starts the application in a nested
  KWin Wayland compositor, so it works in CI without a desktop; tests are Python `unittest`;
  elements are found by `Accessible.name` (locator NAME), `Accessible.description`, or
  `objectName` (ACCESSIBILITY_ID, mainly for Widgets); `get_attribute('focused')` reads states;
  it takes screenshots. Its example takes 38 s for six tests. KDE uses it in Discover, KCalc
  and others. Maturity: in use inside KDE CI, Linux only, depends on KWin (on `zganda-linux`
  this is a heavy install), written in Python and Ruby (not Rust or Bun). I did not check its
  last release.
- **`qmllint`:** no accessibility warning category at 6.12.1; the Quick plugin only warns that
  `Accessible` must be attached to an `Item` (`research/pivot/qtquick-invariants.md` §C7,
  verified there). Stage 0's `docs/ANALYZER-CONFIG.md` already lists it as not enforced.
- **macOS:** Xcode's Accessibility Inspector is manual. Appium's Mac2 driver (XCUITest) exists
  (**recalled, not checked**); no KDE or Qt project I found uses it for Qt Quick. The Qt Quick
  macOS bridge is the NSAccessibility plugin, and under `offscreen` no platform bridge exists, so
  only the `QAccessibleInterface` route (above) works there.

Recommendation for that stage: the Quick Test attached-property sweep plus the `QAccessible`
sweep in Rust, in CI, both on `offscreen`; the WebDriver only as an optional Linux job and for
the desktop evidence of rule 16.

---

## 6. Q5: golden-image tests for Qt Quick

- **`grabImage`** (Quick Test, verified above) and `Item.grabToImage` give the item's pixels
  after the scene graph rendered it. Under `offscreen` that is the software renderer (§2).
- **Qt's own "Lancelot" baseline system** (`https://wiki.qt.io/Lancelot_Graphics_Testing`,
  verified, last edited 2025-09-04): renders test scenes and compares with images of an earlier
  run held on a networked baseline server; mismatches produce a report for a human. The wiki's
  reason: "rendering output is not suited for normal unit testing", because a test cannot tell
  an improvement from a regression. For Qt Quick, the test lives in
  `qtdeclarative/tests/baseline/scenegraph` (not in our source tarball, which omits `tests/`);
  it runs once per graphics stack: each RHI backend plus software. The Qt 5.15 client had
  `-fuzzlevel <int>` "percentage of fuzziness in comparison ... 0 means exact match" (Codebrowser
  copy of `qbaselinetest.cpp`, secondary source). Baselines are per platform and per graphics
  stack, not shared.
- **Qt's Squish blog on multi-platform screenshots**
  (`https://www.qt.io/quality-assurance/blog/multi-platform-screenshot-verifications`, snippet
  only): "any screenshot comparison will not succeed out-of-the-box"; the approach is one set of
  reference screenshots per platform.
- **What KDE applications do.** The Kirigami and Kirigami Addons autotests in the reference copy
  (`kirigami/autotests`, `kirigami-addons/autotests`) are Qt Quick Test over `tst_*.qml` and
  contain no `grabImage` or `grabToImage` (a recursive search of `references/ref-docs/kde`
  found none). They assert on properties and geometry. Appium tests assert on accessible names.
- **Stability.** Output depends on the renderer, the font and its version, the text
  antialiasing, the style (Breeze against Fusion changes every pixel) and the scale factor. None
  of these is held fixed across macOS and Linux by anything we have. A golden image would need
  per-platform baselines, a pinned font, a pinned style and a fuzz level, and a person to approve
  changes; the project's rule against suppressions and its one maintainer make that a cost with
  little return.
- **What to compare instead:** properties (`text`, `visible`, `enabled`, `width`), item
  geometry from layouts, model contents, signals, focus (`activeFocus`), accessibility, and
  at most single-pixel colour probes with `fuzzyCompare` where the colour is the behaviour (a
  badge, a selection). `insta` snapshots (old survey) of **text** such as the view model, the
  item tree dumped as text, or a model's rows are stable across platforms and reviewable.

---

## 7. Q6: coverage and mutation testing

### QML and JavaScript in QML

- **Coverage.** The only tool found that measures QML is **Qt Coco**, commercial
  (`https://doc.qt.io/coco/code-coverage-for-a-qml-application.html`, verified by search
  snippet: "measure the code coverage of a Qt AUT written in C++ and QML ... for each language
  independently ... combined into a single report"; Qt Creator documents the Coco plugin for
  "C, C++, C#, QML, and Tcl"). Squish has a coverage browser (commercial, **recalled**). I found
  no open-source tool. Qt's own testlib mentions coverage only as a reason for `-skipblacklisted`
  (`qttestlib-manual.qdoc`, verified). The engine has a profiler (`qmlprofiler`) which records
  timing, not coverage (**recalled**). So: **QML coverage is not measurable with free tools**; this
  is a reasonable thing to enter in the register.
- **Mutation.** One open-source tool, **qmutant** (`https://github.com/fihuza/qmutant`, MIT,
  Rust, README read today): mutates the JavaScript in `.qml` files using a real QML grammar
  (arithmetic, equality, logical, boolean, conditional, block, string, array and other mutators,
  StrykerJS-compatible names and report schema), runs a user command per mutant, each in its own
  project copy, with `QT_QPA_PLATFORM=offscreen qmltestrunner -input tests` as its example, and
  `// qmutant: disable` comments that need a reason. Maturity: 0 stars, 0 forks, 46 commits,
  9 open pull requests, **no release**, requires **Linux x86_64**; unusable on macOS arm64 and
  Linux arm64 as published. It builds from source with `cargo install --git`, which would be a
  third-party tool adopted without a release. Also, project QML is meant to hold no logic
  (`ARCHITECTURE.md` §13), so its mutation score would measure little. Not recommended now.

### The shim's C++ merged with Rust

- cargo-llvm-cov 0.9.4 (2026-12-06) has `--include-ffi`: "Include coverage of C/C++ code linked to
  Rust library/binary"; `CC`, `CXX`, `LLVM_COV` and `LLVM_PROFDATA` "must be set to Clang/LLVM
  compatible with the LLVM version used in rustc" (`https://github.com/taiki-e/cargo-llvm-cov`,
  README read today). Its table: Rust 1.99 to 1.101 goes with LLVM 23. This repository has Rust
  1.100.1 on LLVM 23.1.5 and Homebrew llvm 23.1.7 (both seen today), so **macOS is inside the
  table**. The tool adds `-fprofile-instr-generate -fcoverage-mapping -fprofile-update=atomic`
  to the C++ flags (docs.rs source of 0.9.3, search snippet).
- **Linux uses GCC** (`docs/PLATFORMS.md`: `mise env` sets no `CC`/`CXX`; `zganda-linux` has GCC
  15.2.0). GCC's gcov data is not LLVM's profile format, so `--include-ffi` on Linux needs a clang
  of LLVM 23 present and used for the coverage run only; the gate's own compiler stays GCC. Two
  routes: (a) install LLVM 23 on the Linux machine for a coverage recipe (not checked whether
  Ubuntu 26.04 packages it); (b) report C++ coverage on macOS only. The shim is "a handful of
  forwarding classes" (`ARCHITECTURE.md` §17), so (b) loses little.
- cargo-llvm-cov instruments the **Rust that runs under tests**. CXX-Qt-generated C++ and the
  QML never count. The Qt Quick Test run (a child or in-process `quick_test_main`) is covered
  for Rust only if it is run under `cargo llvm-cov` with the child inheriting the profile
  environment (`cargo llvm-cov show-env`; the old survey, §2.8, covers this).
- No coverage threshold gate (old survey).

---

## 8. Q7: how the Crux community tests a core (crux_core 0.20.0)

crates.io shows 0.20.0 (2026-08-07) as the latest of crux_core today; `research/pivot/crux.md`
(verified earlier) records 0.21.0 only as changelog entries on `master`, no tag or release.

### The API (docs `part-1/testing.md`, `part-2/testing-effects.md` at tag `crux_core-v0.20.0`, read today; `crux_core/src/testing.rs` and `command/mod.rs`, read today)

- Enable `crux_core = { features = ["testing"] }` in dev-dependencies.
- `app.update(event, &mut model)` returns a `Command`. Direct testing of `Command` is the
  current way; **`AppTester` is deprecated** since 0.17 (`research/pivot/crux.md` §7.1).
- On `Command` (written by hand in `testing.rs`): `effects()` and `events()` iterators,
  `is_done()`, `expect_effect()`, `expect_one_effect()`, `expect_no_effects()`,
  `expect_no_events()`, `expect_event()`, `expect_one_event()`; each panics with
  `#[track_caller]`.
- Generated by `#[effect]` into a trait `<Effect>TestExt` with the `testing` feature:
  `expect_<variant>()`, `expect_<variant>_with(|op| ..)`, `expect_only_<variant>()`,
  `expect_only_<variant>_with(..)`, `resolve_<variant>(|op| output)` and `then_event(..)`
  (`research/pivot/crux.md` §7.1, verified there against the 0.18 changelog).
- Resolving by hand: `request.resolve(output)` on an effect's request; a stream test resolves the
  same request repeatedly.
- Docs' claim: "There is no need to mock/stub anything, and there is no need to write integration
  tests"; 57 tests of the Weather app in about 20 ms. The docs also describe, but do not ship,
  a deterministic simulation harness with fakes and a seeded event stream.

### A short real example (Weather app, `examples/weather/shared/src/model/active/home/local.rs`)

```rust
#[test]
fn location_enabled_fetches_location() {
    let local = LocalWeather::default();
    let (local, mut cmd) = local
        .update(LocalWeatherEvent::LocationEnabled(true), &api_key())
        .expect_continue()
        .into_parts();
    assert!(matches!(local, LocalWeather::FetchingLocation));
    cmd.expect_only_location_with(|op| {
        assert_eq!(op, &LocationOperation::GetLocation);
    });
}
```

and resolving one:

```rust
let event = cmd
    .resolve_http(|_op| HttpResult::Ok(HttpResponse::ok().body(json.as_bytes()).build()))
    .expect_event();
let (local, _cmd) = local.update(event, &api_key()).expect_continue().into_parts();
```

The example uses the Weather app's own `Outcome` type (`expect_continue`), not Crux's; the Crux
parts are `Command`, `expect_only_location_with` and `resolve_http`.

### What our hand-written kit needs equivalents of

`ARCHITECTURE.md` §12 has no `async`, no executor, and keeps a pending-reply mapping under an
identifier; "macros written by hand unless that proves heavy". So:

| Crux helper | Ours | Note |
| --- | --- | --- |
| `Command::effects()`, `events()` | An iterator of effects (with their request identifier) and of ready events | Needed first; everything else is a shorthand over it. |
| `expect_one_effect`, `expect_effect`, `expect_no_effects`, `expect_no_events`, `expect_event`, `expect_one_event` | Same names; `#[track_caller]`; panic messages that print the unexpected value (`Debug` is a bound on every edge type) | Plain methods, no macro. |
| `request.resolve(output)` | Resolve by identifier: "this request replied with this output" turns into the event the model said it would | This is the kit's pending-reply table seen from a test. |
| `is_done()` | "No pending replies and no open streams" | Detects leaked requests and unclosed streams. |
| `#[effect]`'s `expect_only_x_with`, `resolve_x` | `let ... else` and `matches!` on `Effect` variants, or a few hand-written methods per effect | Generated per variant in Crux; with our closed `Effect` enum the exhaustive `match` in the router already exists, so a test macro is the heavy path. |
| Stream tests | `resolve` called repeatedly, then an explicit end from either side | Our streams end explicitly (§12): test both ends. |
| Not in Crux; promised by §17 | A replay test (same events, same order, same models, effects and view models, twice) and a view-diff check (changed fields only, nothing on equal) | A small function over `App`. |
| Not in Crux | A fake performer set for engine-level tests | Hand fakes, per old survey §2.7. |

`AppTester` is not needed. `crux_http`, `crux_kv` and `crux_time` helpers are irrelevant (our
effects are our own).

---

## 9. Q8: the old survey's rows 12 to 16

| Old row | Old content | In the current design |
| --- | --- | --- |
| 12 C++ framework (Qt Test under CTest) | Qt Test classes in C++, CTest labels | **Replaced.** No C++ test files outside the shim, and no CMake test driver. Qt Test is used as a library from Rust (`QAbstractItemModelTester`), and Qt Quick Test's `quick_test_main` is called from Rust. nextest is the one runner. `QSignalSpy` is not bound; use `on_*` handlers. `QTest::failOnWarning` becomes `TestCase.failOnWarning` in QML; for Rust-side objects there is no equivalent (a Qt message handler is not bound). |
| 13 Interface tests (widget tests, offscreen, `QAccessible`) | Window tests in the slow group; accessibility through `QAccessible::queryAccessibleInterface` | **Replaced** by Qt Quick Test over `tst_*.qml` on `offscreen` (§2); accessibility through attached properties and the same `QAccessible` call declared from Rust (§5). The old reasons stand: offscreen is not a real session; AT-SPI WebDriver is Linux-only. Drivers: Spix and Squish are not recommended for component tests. |
| 14 C++ property testing and fuzzing | None for the thin `ui/` layer | **Nothing replaces it, and nothing is needed:** QML holds no logic and receives parsed values; the shim has no input boundary. |
| 15 C++ coverage and mutation | llvm-cov for C++ merged with Rust; Mull if logic grows | **Mostly stands for the shim only** (§7): llvm-cov on macOS with Homebrew clang; Linux's GCC does not fit `--include-ffi`. **QML:** no free coverage tool; mutation: qmutant, not adopted. |
| 16 Across the bridge (C++ Qt Test of QObjects and models) | Rust-side translation as plain Rust with proptest; C++ tests with `QAbstractItemModelTester` and `QSignalSpy` | **Replaced** by (a) the same plain-Rust tests of the diff-to-row-operations logic, unchanged; (b) Rust integration tests of the QObjects with a `QCoreApplication` (§4); (c) `QAbstractItemModelTester` from Rust in `Fatal` mode (§3); (d) Quick Test for what QML sees. The stall detector and the abort measurement of the old row are unchanged. |

---

## 10. What must be measured on a build

1. **`FailureReportingMode` from cxx.** Whether an extern enum nested in a class can be declared
   (`#[namespace = "QAbstractItemModelTester"]`), and whether `make_unique::<QAbstractItemModelTester>
   (QAbstractItemModel*, Mode)` instantiates. If not, whether the one-argument constructor
   outside a Qt Test run fails the process or is silent. This decides whether a C++ file is
   needed.
2. **The `QAbstractItemModel*` upcast** from a CXX-Qt `#[base = QAbstractListModel]` object.
3. **Linking QtTest into test targets only** with `rustc-link-arg-tests`, on macOS (framework)
   and Linux (shared library), and that `zganda` itself still links neither QtTest nor QtQuickTest.
4. **Qt Quick Test, per function:** the exact output of `-functions` (names and stream), the time
   of `-functions`, of one function run, and of the whole file; the output of `-o -,junitxml` for
   a two-file run (whether the second `TestCase` overwrites the log, `testlogger.js`), and a
   `Name::function:tag` run.
5. **Offscreen fidelity:** which stage 0 Kirigami components fail or look wrong under the
   software renderer; whether `grabImage` returns the same pixels on macOS and Linux arm64 for a
   rectangle and for text.
6. **`QAccessible` under `offscreen`:** whether `queryAccessibleInterface` on a Quick item
   returns an interface with and without `setActive(true)`; what name a `Button` with only `text`
   reports; what Kirigami's own components report.
7. **A `QCoreApplication` only:** construct a CXX-Qt object, call an invokable that queues to the
   Qt thread, and see it run only after `process_events`; and one with no application at all.
8. **Rust coverage with `--include-ffi` on macOS:** that Homebrew clang 23.1.7 is accepted with
   rustc 1.100.1; whether the shim's lines appear; the cost to the build.
9. **Time of an offscreen window** per test, to settle which group Quick Test belongs to (rule 17).
10. **A QML failure** produces a nextest failure with the QML file, line and function in the
    captured output.

## 11. Known conflicts and pitfalls

- **Rule 17 and Qt Quick Test.** Every Quick Test run creates and shows a window. By the rule
  ("windows ... the slow group") all QML tests are slow, yet `ARCHITECTURE.md` §17 lists "Qt Quick
  Test, headless" as evidence and `ANALYZER-CONFIG` ran offscreen windows in 0.15 s. Model tests
  and QObject tests with a `QCoreApplication` create no window and can be fast.
- **No C++ outside `crates/shim`.** Everything in §§3 to 5 is arranged to need none, with one
  open doubt (§3, item 4). A Rust-side message handler for Qt warnings would be another
  forwarding function; avoid it by using `Fatal` and `failOnWarning` in QML.
- **Product must not link test modules.** QtQuickTest is already kept out by a per-binary link
  argument; QtTest needs the same. A `qt_module("Test")` on the crate is a mistake.
- **Abort on panic.** Test targets always unwind; any test that expects the abort belongs in a
  product-profile binary run as a child, like `zganda-test-abort`. A panic inside a Rust
  callback that Qt calls during a test unwinds across `extern "C++"`; do not rely on it.
- **Lints.** `exit`, `print_stdout`, `print_stderr`, `missing_docs`, `unused_results` and
  `dead_code_pub_in_binary` are on. A `harness = false` target must return an `ExitCode`, report
  through libtest-mimic and not print; `crates/shell`'s `[lib] test = false` stays. Qt-facing
  test code needs `unsafe` (`quick_test_main` pointers): the shell crate is allowed it; the pure
  crates forbid it. `allow-unwrap-in-tests` is set for `#[cfg(test)]` code; confirm the setting
  also covers integration targets and a harness `main` (**recalled**: Clippy's option covers
  `#[test]` functions and `#[cfg(test)]` modules, not a plain `fn main`).
- **Nextest settings.** The default profile terminates a test after one 5 s period and the whole
  run at 2 minutes; `retries = 1` with `flaky-result = "fail"`. A Qt start-up under load can pass
  5 s only if the machine is busy; the slow profile has 10 minutes. A retry of a test that
  aborted on `Fatal` is a clean process.
- **One engine per file; per-file test order by name.** Tests in one `tst_*.qml` must not depend on
  order; name-sorted order is stable but incidental.
- **`failOnWarning` and Kirigami.** KDE components may warn on their own accord; a blanket
  `failOnWarning(/.?/)` in `init()` may fail on warnings we cannot fix, and a pattern list is a
  suppression by another name (rule 2). Start with specific patterns for Qt's binding-loop,
  type and `TypeError` warnings (**recalled**: those warning texts) and enlarge.
- **`.qmltests` files and `-input`.** `-input` accepts a `.qmltests` list file
  (`quicktest.cpp`); not needed.
- **Golden images** would conflict with the one-maintainer rule that a failing gate must have a
  clear fix.
- **`-repeat`** is plain-text only; use nextest's `--stress-count`/retries instead (**recalled**
  name; the page `features/stress-tests/` exists in nextest's menu, read today).

## 12. Choices that are the owner's

1. Whether QML tests stay in the slow group (as rule 17 reads) or an offscreen Quick Test run
   counts as fast. This also sets which job runs `just test`.
2. File granularity (option A) or function granularity (option B, a libtest-mimic harness and a
   new dependency, which needs the owner's approval, rule 3) for QML results.
3. Whether a single forwarding function in `crates/shim` is acceptable if cxx cannot name
   `FailureReportingMode` (§3 item 4), against living with the Qt Test failure mode.
4. Whether to link QtTest through `rustc-link-arg-tests`, a mechanism the stage 0 build script
   already uses for QuickTest.
5. Whether `QAccessible` is called from Rust tests (cxx declarations) in the accessibility stage,
   and whether the AT-SPI WebDriver is run as an optional Linux job.
6. Whether Linux coverage of the shim is wanted (needs a clang of LLVM 23 on Linux) or macOS only.
7. Whether to record in `docs/REGISTER.md` that QML coverage has no free tool and QML mutation
   has only an unreleased Linux x86_64 tool.
8. Whether any image test is wanted at all; if so, the per-platform baseline and fuzz policy.
9. The crux-style test helpers: hand-written methods only, or a derive macro later (`ARCHITECTURE.md`
   §12 leaves this open).

## 13. Sources

Local, at the pinned versions (Qt 6.12.1; CXX-Qt `2e0365c0`):

- `references/ref-docs/qt/qtdeclarative/src/qmltest/` (`quicktest.cpp`, `TestCase.qml`,
  `SignalSpy.qml`, `quicktestresult.cpp`, `doc/src/qtquicktest-index.qdoc`, `qtquicktest.qdoc`)
- `references/ref-docs/qt/qtbase/src/testlib/` (`qabstractitemmodeltester.{h,cpp}`,
  `CMakeLists.txt`, `qjunittestlogger.cpp`, `qtestaccessible.h`, `qtestresult.cpp`,
  `doc/src/qttestlib-manual.qdoc`, `qttest-best-practices.qdoc`)
- `references/ref-docs/qt/qtbase/src/plugins/platforms/{offscreen,minimal}/`
- `references/ref-docs/qt/qtbase/src/gui/accessible/qaccessible_base.h`
- `references/ref-docs/qt/qtdeclarative/src/quick/{scenegraph/qsgcontextplugin.cpp,
  items/qquickitem.cpp, items/qquickaccessibleattached.cpp,
  doc/src/concepts/visualcanvas/adaptations.qdoc}`
- `references/ref-docs/cxx-qt/` (`book/src/common-issues.md`, `book/src/concepts/casting.md`,
  `examples/qml_features/rust/{build.rs,src/custom_base_class.rs}`,
  `examples/qml_multi_crates/rust/main/src/main.rs`, `crates/cxx-qt-lib/src/core/
  {qcoreapplication.rs}`, `crates/cxx-qt-lib/src/quickcontrols/qquickstyle.rs`,
  `crates/cxx-qt/include/thread.h`, `crates/cxx-qt-lib-extras/src/core/qeventloop.rs`)
- `references/ref-docs/kde/kirigami/autotests/`, `references/ref-docs/kde/kirigami-addons/
  autotests/`
- Repository: `ARCHITECTURE.md` §§6, 12, 17; `docs/PLATFORMS.md`; `docs/ANALYZER-CONFIG.md`
  (verification log); `Cargo.toml`; `.config/nextest.toml`; `crates/shell/{Cargo.toml, build.rs,
  src/quicktest.rs, src/lib.rs, tests/slow.rs, tests/qml/}`; `Brewfile`;
  `.github/workflows/ci.yml`; `docs/superpowers/research/pivot/{cxx-qt-qml,crux,
  qtquick-invariants}.md`; `docs/superpowers/research/stage-00/testing.md`
- Seen on this machine: `qmake -query` (Qt 6.12.1), `/opt/homebrew/lib/Qt{Test,QuickTest}.framework`,
  `brew list --versions llvm` (23.1.7), `rustc -vV` (1.100.1, LLVM 23.1.5), and, through
  `orb -m zganda-linux`, `~/Qt/6.12.1/gcc_arm64/lib` and `plugins/platforms`.

Web, read 2026-12-08:

- `https://nexte.st/docs/design/custom-test-harnesses/`
- `https://doc.rust-lang.org/cargo/reference/build-scripts.html` (link-arg key list)
- `https://crates.io/api/v1/crates/{cargo-nextest,libtest-mimic,crux_core,cargo-llvm-cov,
  datatest-stable}`
- `https://github.com/taiki-e/cargo-llvm-cov` (README, via search extract)
- `https://raw.githubusercontent.com/redbadger/crux/crux_core-v0.20.0/docs/src/part-1/testing.md`,
  `.../docs/src/part-2/testing-effects.md`, `.../crux_core/src/testing.rs`,
  `.../examples/weather/shared/src/model/active/home/local.rs`
- `https://github.com/fihuza/qmutant`
- `https://develop.kde.org/docs/apps/tests/appium/`
- `https://wiki.qt.io/Lancelot_Graphics_Testing`
- `https://doc.qt.io/coco/code-coverage-for-a-qml-application.html`,
  `https://doc.qt.io/qtcreator/creator-analyze-mode.html` (search snippets only)
- `https://www.qt.io/quality-assurance/blog/multi-platform-screenshot-verifications`,
  `https://codebrowser.dev/qt5/qtbase/tests/baselineserver/shared/qbaselinetest.cpp.html`
  (search snippets only)
- GitHub API, `KDAB/cxx-qt` at `2e0365c0`: `tests/basic_cxx_qt/cpp/main.cpp`,
  `tests/CMakeLists.txt`, `examples/qml_features/tests/main.cpp`
