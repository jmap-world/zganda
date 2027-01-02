// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The window: the runtime, Qt and the KDE stack started from Rust, and the objects the window's
//! QML is bound to.
//!
//! [`run`] first sets where the program's events go: Qt's message output, and the log file in the
//! user's data directory. It then starts the runtime on that directory, so that what
//! the window shows is known first: the program, or why it could not start. It then does what KDE's
//! own applications do off Plasma before any QML loads, each step through a function `cxx-qt-lib`
//! binds or one `kde.rs` declares from its header. The code below numbers the steps:
//!
//! 1. the icon theme, before the application object;
//! 2. a `QApplication`, whose `QStyle` the desktop Qt Quick style paints with;
//! 3. the Breeze `QStyle` and the desktop Qt Quick style;
//! 4. KDE's colour-scheme manager;
//! 5. the KDE libraries' catalogues, the translation domain and, for each engine, KDE's
//!    translation context;
//! 6. plugin paths and QML import paths of the program's own only;
//! 7. a network factory that refuses every request the engine makes;
//! 8. a check that the Breeze and desktop styles are in force, which stops the program if not;
//! 9. the window's QML, compiled into the binary.
//!
//! The crate is not `forbid(unsafe_code)`: its bridges are `unsafe extern` blocks, and the few
//! `unsafe` blocks below hand Qt raw pointers it asks for.

pub mod font;
pub mod kde;
pub mod log;
pub mod model;
pub mod objects;
pub mod open;
#[cfg(feature = "testing")]
pub mod quicktest;
#[cfg(feature = "testing")]
pub mod testing;
mod write;

use core::pin::Pin;
use std::ffi::{CString, OsString, c_char};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::ptr;
use std::time::Duration;

use cxx::UniquePtr;
use cxx_qt::casting::Upcast as _;
#[cfg(feature = "testing")]
use cxx_qt::{CxxQtType as _, QObject};
use cxx_qt_lib::{
    ConnectionType, QByteArray, QGuiApplication, QQmlApplicationEngine, QQmlEngine, QQuickStyle,
    QString, QStringList, QUrl,
};
use kde::ffi::{KColorSchemeManager, KIconTheme, KLocalizedString, QApplication, QCoreApplication};
use objects::session;
use objects::start_failure::{self, NotStarted};
use zganda_runtime::log::Log;
use zganda_runtime::{StartError, data_directory, start_database, start_versions};

/// Where the engine finds QML compiled into a binary: the resource path under which CXX-Qt
/// registers `org.zganda.shell`, and the one under which Qt's own plugins keep modules they
/// generate (Qt Quick Controls' `QtQuick.Controls.IndirectBasic`, the fallback of a style that is
/// not built in). Both are in Qt's default list, which the engine's list replaces.
const COMPILED_QML: [&str; 2] = ["qrc:/qt/qml", "qrc:/qt-project.org/imports"];

/// The window's QML, compiled in.
const MAIN_QML: &str = "qrc:/qt/qml/org/zganda/shell/qml/Main.qml";

/// The QML of the window that says why the program could not start, compiled in.
const START_FAILED_QML: &str = "qrc:/qt/qml/org/zganda/shell/qml/StartFailed.qml";

/// The widget style the desktop style paints with, and the Qt Quick style itself.
const WIDGET_STYLE: &str = "breeze";
const QUICK_STYLE: &str = "org.kde.desktop";

/// The translation domain of the program's messages.
const TRANSLATION_DOMAIN: &str = "zganda";

/// The translation domains of the KDE libraries whose messages the program can show. Linking
/// another KDE library that has a `.mo` catalogue adds its domain here; without it that library's
/// words stay English, with no error.
const KDE_DOMAINS: [&str; 4] = [
    "kcolorscheme6",
    "ki18n6",
    "kiconthemes6",
    "kirigami-app-components",
];

/// How long the program waits for the runtime to stop once its window is gone. Closing waits for
/// at most one view's read and one copy of the store's log, which its size bounds.
const STOP_BOUND: Duration = Duration::from_secs(10);

/// Where the program looks for QML modules, Qt plugins and translations.
///
/// The paths for modules and plugins are set by the program itself, never taken from the
/// environment, so that no variable can make it load other code. Translations are text, and on
/// Linux the libraries look for theirs in the system's data directories, which `XDG_DATA_DIRS`
/// names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupPaths {
    /// QML import directories, searched in order after the QML compiled into the program.
    pub qml_import_paths: Vec<PathBuf>,
    /// Qt plugin directories: the Breeze style and Kirigami's platform plugin are found here.
    pub plugin_paths: Vec<PathBuf>,
    /// Directories of the KDE libraries' catalogues. `KI18n` keeps one for a library, the last.
    pub locale_paths: Vec<PathBuf>,
}

impl StartupPaths {
    /// The directories of Qt's and KDE's QML modules and plugins, as the build found them
    /// (`build.rs`): on Linux both are shared libraries the program loads at start-up. The second
    /// import directory holds the library the Flatpak SDK does not carry. The libraries find
    /// their catalogues themselves, where the system keeps them.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn compiled_in() -> Self {
        Self {
            qml_import_paths: vec![
                PathBuf::from(env!("ZGANDA_SHELL_QT_QML")),
                PathBuf::from(env!("ZGANDA_SHELL_APP_COMPONENTS_QML")),
            ],
            plugin_paths: vec![PathBuf::from(env!("ZGANDA_SHELL_QT_PLUGINS"))],
            locale_paths: Vec::new(),
        }
    }

    /// The directory of the KDE libraries' catalogues, as the build found it. There is none of QML
    /// modules or plugins: on macOS and Windows they are linked into the program, which therefore
    /// loads none from disk.
    #[cfg(not(target_os = "linux"))]
    #[must_use]
    pub fn compiled_in() -> Self {
        Self {
            qml_import_paths: Vec::new(),
            plugin_paths: Vec::new(),
            locale_paths: vec![PathBuf::from(env!("ZGANDA_SHELL_KDE_CATALOGUES"))],
        }
    }
}

/// A C-style argument vector that Qt may keep pointers into: `QApplication` keeps `count` by
/// reference and `pointers` as is, so the vector is boxed and outlives the application.
struct Arguments {
    count: i32,
    /// One pointer per string of `_strings`, then a null pointer.
    pointers: Vec<*mut c_char>,
    /// The strings the pointers point into; never read, only kept alive.
    _strings: Vec<CString>,
}

impl Arguments {
    /// The strings hold the bytes the system gave on Unix. On Windows they are UTF-8, which Qt
    /// reads in the system's code page, so Qt sees an argument beyond ASCII changed there; no
    /// argument of the program has a meaning yet.
    fn new(arguments: impl IntoIterator<Item = OsString>) -> Self {
        let strings: Vec<CString> = arguments
            .into_iter()
            .map(|argument| {
                CString::new(argument.into_encoded_bytes())
                    .expect("an argument from the operating system holds no NUL byte")
            })
            .collect();
        let mut pointers: Vec<*mut c_char> = strings
            .iter()
            .map(|string| string.as_ptr().cast_mut())
            .collect();
        pointers.push(ptr::null_mut());
        Self {
            count: i32::try_from(strings.len()).expect("fewer than 2^31 arguments"),
            pointers,
            _strings: strings,
        }
    }
}

/// The application object, with the arguments it keeps pointers into. Fields drop in order:
/// the application before its arguments.
pub(crate) struct Application {
    application: UniquePtr<QApplication>,
    _arguments: Box<Arguments>,
}

impl Application {
    /// Steps 1 to 4 of the start-up, the catalogues and translation domain of step 5, and the
    /// application's plugin paths of step 6, which must be in place before step 3 can find the
    /// Breeze style.
    pub(crate) fn start(
        arguments: impl IntoIterator<Item = OsString>,
        plugin_paths: &[PathBuf],
        locale_paths: &[PathBuf],
        widget_style: &str,
    ) -> Self {
        // 1. The icon theme, before the application object (KIconThemes' documentation).
        KIconTheme::init_theme();

        // 2. The application object: a QApplication, whose QStyle the desktop style paints with.
        let mut boxed_arguments = Box::new(Arguments::new(arguments));
        // SAFETY: `count` and `pointers` live in the box, which `Application` keeps, unchanged,
        // until after the application is dropped; the vector ends in a null pointer, as `argv`
        // does.
        let mut application = unsafe {
            kde::ffi::qapplication_new(
                &mut boxed_arguments.count,
                boxed_arguments.pointers.as_mut_ptr(),
            )
        };

        // 6, the application's half: plugin paths of our own only.
        let library_paths: QStringList = plugin_paths.iter().map(|path| qstring(path)).collect();
        let gui: Pin<&mut QGuiApplication> = application.pin_mut().upcast_pin();
        gui.set_library_paths(&library_paths);

        // 3. The widget style asked for, which is Breeze but in the test of step 8, and the
        //    desktop Qt Quick style. A style that is not found leaves the platform's in place,
        //    and the null pointer returned says so; step 8 refuses it by name, which also
        //    covers a style replaced later.
        let _breeze = QApplication::set_style(&QString::from(widget_style));
        QQuickStyle::set_style(&QString::from(QUICK_STYLE));

        // The font the text size scales, kept before anything can change it.
        drop(font::at_start());

        // 5, the KDE libraries' catalogues, before step 4 reads the first of their messages.
        for path in locale_paths {
            for domain in KDE_DOMAINS {
                KLocalizedString::add_domain_locale_dir(&QByteArray::from(domain), &qstring(path));
            }
        }

        // 4. The colour-scheme manager, created for the application on first call and owned by
        //    it; only the side effect is wanted.
        let _manager = KColorSchemeManager::instance();

        // 5, the application's half: the translation domain.
        KLocalizedString::set_application_domain(&QByteArray::from(TRANSLATION_DOMAIN));

        Self {
            application,
            _arguments: boxed_arguments,
        }
    }

    /// Runs the event loop to its end and returns its exit code.
    fn exec(&mut self) -> ExitCode {
        let gui: Pin<&mut QGuiApplication> = self.application.pin_mut().upcast_pin();
        exit_code(gui.exec())
    }
}

/// A path as Qt reads it.
pub(crate) fn qstring(path: &Path) -> QString {
    QString::from(&*path.to_string_lossy())
}

/// An exit status from Qt's `int`: zero is success, anything outside a byte a failure.
fn exit_code(code: i32) -> ExitCode {
    u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from)
}

/// Steps 5 to 7 of the start-up for one engine: KDE's translation context, which also serves
/// the `org.kde.ki18n` module; import paths of our own only; and the refusing network factory.
fn set_up_engine(mut engine: Pin<&mut QQmlEngine>, qml_import_paths: &[PathBuf]) {
    // 5. SAFETY: the engine is live for the call, as the pinned reference proves; the context is
    //    created as the engine's child, and nothing of Rust's keeps the pointer.
    //    The pointer returned is not needed: the engine owns the context.
    let _: *mut kde::ffi::KLocalizedQmlContext = unsafe {
        kde::ffi::setup_localized_context(ptr::from_mut(engine.as_mut().get_unchecked_mut()))
    };

    // 6. The QML compiled in, then the given directories; nothing from QML_IMPORT_PATH.
    let import_paths: QStringList = COMPILED_QML
        .into_iter()
        .map(QString::from)
        .chain(qml_import_paths.iter().map(|path| qstring(path)))
        .collect();
    engine.as_mut().set_import_path_list(&import_paths);

    // 7. No request leaves the engine.
    zganda_shim::install_refusing_factory(engine);
}

/// Step 8 of the start-up: the Breeze `QStyle` and the desktop Qt Quick style are in force, or
/// the message that says what is.
fn check_styles() -> Result<(), String> {
    let style = QApplication::style();
    // SAFETY: the application owns its style for as long as it lives, and it is alive here; the
    // reference is used at once and not kept.
    let widget = unsafe { style.as_ref() }
        .map_or_else(String::new, |widget_style| widget_style.name().to_string());
    let quick = QQuickStyle::name().to_string();
    if widget == WIDGET_STYLE && quick == QUICK_STYLE {
        return Ok(());
    }
    Err(format!(
        "the Breeze style is not in force (found QStyle \"{widget}\", Qt Quick style \"{quick}\")"
    ))
}

/// Writes one line to standard error through a locked handle, which returns an error rather
/// than panicking when the stream is closed; there is no one left to tell if it is.
pub(crate) fn report(message: &str) {
    writeln!(io::stderr().lock(), "zganda: {message}").unwrap_or_default();
}

/// Starts the runtime and the window, runs the event loop, and stops the runtime. When the runtime
/// cannot start, a window says why until the user closes it.
///
/// Returns the loop's exit status, or failure when the runtime cannot start, the start-up check
/// refuses, the window's QML does not load or the runtime does not stop in time.
pub fn run(paths: StartupPaths) -> ExitCode {
    run_asking_for(paths, WIDGET_STYLE)
}

/// Starts the window as [`run`] does, but asks Qt for `widget_style` in place of Breeze.
///
/// The start-up check still requires Breeze, so a name no style has shows what the program
/// does when Breeze cannot be loaded, on a system where it always can.
pub fn run_asking_for(paths: StartupPaths, widget_style: &str) -> ExitCode {
    // The sinks are set before the store is opened, so that its failure to open can be logged.
    let directory = data_directory();
    let data = directory.as_ref().ok();
    let log = data.and_then(|path| zganda_runtime::log::open(path));
    log::install(log.as_ref().map(Log::layer));
    let log_folder = data.and_then(|path| open::log_folder_of(path));
    let started = directory.and_then(|path| session::start(&path));
    let (runtime, waiting) = match started {
        Ok(running) => running,
        Err(error) => {
            log_not_started(&error);
            start_failure::put(NotStarted {
                failure: zganda_runtime::start_failure(&error),
                log_folder,
            });
            // The program did not do what it was started for, however its window was closed.
            let _closed: ExitCode = show(paths, widget_style, START_FAILED_QML);
            return ExitCode::FAILURE;
        }
    };
    // The open store holds the lock that shows no other process uses the data.
    if let Some(opened) = &log {
        opened.rotate();
    }
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "started");
    session::put(waiting);
    let code = show(paths, widget_style, MAIN_QML);
    // The engine is gone, and with it every object that took part in the session. A start that was
    // refused before the window's QML was loaded left the session where it was.
    drop(session::take());
    if session::stop(runtime, STOP_BOUND) {
        tracing::info!("stopped");
        code
    } else {
        report(&format!(
            "the store did not close within {} s",
            STOP_BOUND.as_secs()
        ));
        ExitCode::FAILURE
    }
}

/// Logs why the runtime did not start, with the detail the code has no room for.
fn log_not_started(error: &StartError) {
    let (class, sqlite) = start_database(error).unzip();
    let (found, known) = start_versions(error).unzip();
    tracing::error!(
        code = zganda_runtime::start_failure(error).name(),
        class = class.map(tracing::field::debug),
        sqlite,
        found,
        known,
        "start failed"
    );
}

/// The nine steps of the start-up, the last of them for the QML at `qml`, then the event loop to
/// its end. The engine is destroyed when this returns, and the application object after it.
fn show(paths: StartupPaths, widget_style: &str, qml: &str) -> ExitCode {
    let StartupPaths {
        qml_import_paths,
        plugin_paths,
        locale_paths,
    } = paths;
    let mut application = Application::start(
        std::env::args_os(),
        &plugin_paths,
        &locale_paths,
        widget_style,
    );
    let mut engine = QQmlApplicationEngine::new();
    set_up_engine(engine.pin_mut().upcast_pin(), &qml_import_paths);

    // 8.
    if let Err(message) = check_styles() {
        report(&message);
        return ExitCode::FAILURE;
    }

    // 9. The window's QML, from the binary. A load that fails ends the loop as soon as it runs.
    let _failed = engine.pin_mut().connect_object_creation_failed(
        |_engine, _url| QCoreApplication::exit(1),
        ConnectionType::QueuedConnection,
    );
    engine.pin_mut().load(&QUrl::from(qml));
    application.exec()
}

/// Runs Qt Quick Test with the application and each test engine set up as [`run`] sets up its
/// own.
///
/// The tests are those this program's arguments select (`-input`), else those under
/// `source_dir`. `application_arguments` go to the application object, where QML reads them as
/// `Qt.application.arguments`; Qt Quick Test reads this program's own arguments.
///
/// # Panics
///
/// When `source_dir` holds a NUL byte, which no path from the operating system does, and when the
/// program's sinks are already set.
#[cfg(feature = "testing")]
pub fn run_quick_tests(
    paths: &StartupPaths,
    application_arguments: Vec<OsString>,
    source_dir: &Path,
) -> ExitCode {
    // With no file, a fault a test plants is a warning of Qt's, which the test can expect.
    log::install(None);
    testing::opener::record();
    let _application = Application::start(
        application_arguments,
        &paths.plugin_paths,
        &paths.locale_paths,
        WIDGET_STYLE,
    );
    if let Err(message) = check_styles() {
        report(&message);
        return ExitCode::FAILURE;
    }

    let mut setup = quicktest::ffi::test_setup_new();
    setup
        .pin_mut()
        .rust_mut()
        .get_mut()
        .qml_import_paths
        .clone_from(&paths.qml_import_paths);
    let mut arguments = Arguments::new(std::env::args_os());
    let c_source_dir =
        CString::new(source_dir.as_os_str().as_encoded_bytes()).expect("a path holds no NUL byte");
    let setup_object: Pin<&mut QObject> = setup.pin_mut().upcast_pin();
    // SAFETY: the vector, the two strings and the set-up object outlive the call, which is
    // all Qt Quick Test keeps them for; the vector ends in a null pointer, as `argv` does; the
    // set-up object is a Qt object, which Qt never moves.
    let failures = unsafe {
        quicktest::ffi::quick_test_main(
            arguments.count,
            arguments.pointers.as_mut_ptr(),
            c"zganda".as_ptr(),
            c_source_dir.as_ptr(),
            ptr::from_mut(setup_object.get_unchecked_mut()),
        )
    };
    exit_code(failures)
}
