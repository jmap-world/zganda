// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Qt and KDE functions start-up calls that `cxx-qt-lib` does not bind, declared here from
//! each library's own header: no KDE bindings crate and no C++ of ours.
//!
//! cxx checks each declaration against its header only when the generated C++ is compiled, so
//! every block is `unsafe extern`; the `SAFETY` comment on each says what was read in the header
//! to make the declaration agree with it.
//!
//! The module is public because cxx and CXX-Qt make every item of a bridge `pub`: reachable, they
//! are documented and debuggable like any public item, rather than unreachable.

use core::fmt;

/// The declarations.
#[cxx_qt::bridge]
pub mod ffi {
    // SAFETY: aliases of `cxx-qt-lib`'s own types, declared through its own headers.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qbytearray.h");
        /// Qt's byte array, as `cxx-qt-lib` binds it.
        type QByteArray = cxx_qt_lib::QByteArray;
        include!("cxx-qt-lib/qfont.h");
        /// Qt's font, as `cxx-qt-lib` binds it.
        type QFont = cxx_qt_lib::QFont;
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string, as `cxx-qt-lib` binds it.
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qguiapplication.h");
        /// Qt's GUI application object, as `cxx-qt-lib` binds it.
        type QGuiApplication = cxx_qt_lib::QGuiApplication;
        include!("cxx-qt-lib/qqmlengine.h");
        /// Qt's QML engine, as `cxx-qt-lib` binds it.
        type QQmlEngine = cxx_qt_lib::QQmlEngine;
        include!("cxx-qt-lib/qurl.h");
        /// Qt's URL, as `cxx-qt-lib` binds it.
        type QUrl = cxx_qt_lib::QUrl;
    }

    // SAFETY: `QApplication` derives from `QGuiApplication` alone (QtWidgets/qapplication.h),
    // which is what `#[base]` tells CXX-Qt for its casts.
    unsafe extern "C++Qt" {
        include!(<QtWidgets/QApplication>);
        /// The application object that owns a `QStyle`, which the desktop style paints with.
        #[qobject]
        #[base = QGuiApplication]
        type QApplication;
    }

    // SAFETY: from QtWidgets/qapplication.h and qstyle.h of Qt 6.12: `static QStyle
    // *QApplication::setStyle(const QString &)`, `static QStyle *QApplication::style()` and
    // `QString QStyle::name() const` (since Qt 6.1). Both statics need the application object,
    // which `crate::Application` creates before calling them.
    unsafe extern "C++" {
        include!(<QtWidgets/QStyle>);
        /// A widget style.
        type QStyle;

        /// Creates the style the factory knows by `style` and makes it the application's;
        /// returns null when no plugin provides it.
        #[must_use]
        #[Self = "QApplication"]
        #[cxx_name = "setStyle"]
        fn set_style(style: &QString) -> *mut QStyle;

        /// The application's style, owned by the application.
        #[must_use]
        #[Self = "QApplication"]
        fn style() -> *mut QStyle;

        /// The name the style factory created the style under.
        fn name(self: &QStyle) -> QString;
    }

    // SAFETY: from QtWidgets/qapplication.h of Qt 6.12: `static QFont QApplication::font()` and
    // `static void QApplication::setFont(const QFont &, const char *className = nullptr)`. Both
    // need the application object. `cxx-qt-lib` binds the font only as methods of a reference to
    // that object, which the code that scales the font does not have.
    unsafe extern "C++" {
        /// The application's default font.
        #[must_use]
        #[Self = "QApplication"]
        fn font() -> QFont;

        /// Makes `font` the default of the application, or of the widgets of `class_name`.
        ///
        /// # Safety
        ///
        /// `class_name` is null or points to a NUL-terminated string.
        #[Self = "QApplication"]
        #[cxx_name = "setFont"]
        unsafe fn set_font(font: &QFont, class_name: *const c_char);
    }

    // SAFETY: from QtCore/qcoreapplication.h: `static void QCoreApplication::exit(int
    // returnCode = 0)`, which ends the event loop and is a no-op before it runs.
    unsafe extern "C++" {
        include!(<QtCore/QCoreApplication>);
        /// The base of every application object; only its static `exit` is declared here.
        type QCoreApplication;

        /// Tells the event loop to end with `code`.
        #[Self = "QCoreApplication"]
        fn exit(code: i32);
    }

    // SAFETY: from QtGui/qdesktopservices.h of Qt 6.12: `static bool QDesktopServices::openUrl(
    // const QUrl &url)`, to be called on the GUI thread.
    unsafe extern "C++" {
        include!(<QtGui/QDesktopServices>);
        /// What Qt asks of the desktop.
        type QDesktopServices;

        /// Has the desktop open `url` with the program the user has chosen for it, and returns
        /// whether it took the request.
        #[must_use]
        #[Self = "QDesktopServices"]
        #[cxx_name = "openUrl"]
        fn open_url(url: &QUrl) -> bool;
    }

    // SAFETY: `cxx-qt-lib/common.h` declares `template <typename T, typename... Args>
    // std::unique_ptr<T> make_unique(Args... args)`, which forwards to `std::make_unique`; cxx
    // instantiates it through the declared signature, as `int &argc, char **argv`, the
    // constructor `QApplication(int &argc, char **argv, int = ApplicationFlags)` of
    // QtWidgets/qapplication.h. Qt keeps both: the caller keeps them alive for the application's
    // life.
    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        /// Creates the `QApplication` over `count` arguments at `vector`.
        ///
        /// # Safety
        ///
        /// `vector` points to `count` NUL-terminated strings and then a null pointer, and both
        /// `count` and every byte reachable from `vector` stay where they are, unchanged by Rust,
        /// for as long as the application lives: Qt keeps the reference and the pointer.
        #[rust_name = "qapplication_new"]
        unsafe fn make_unique(count: &mut i32, vector: *mut *mut c_char)
        -> UniquePtr<QApplication>;
    }

    // SAFETY: from KIconThemes' kicontheme.h of Frameworks 6.33: `static void
    // KIconTheme::initTheme()`, to be called before the application object (its documentation).
    unsafe extern "C++" {
        include!(<KIconTheme>);
        /// KDE's icon theme.
        type KIconTheme;

        /// Selects the Breeze icon theme and installs KDE's icon engine.
        #[Self = "KIconTheme"]
        #[cxx_name = "initTheme"]
        fn init_theme();
    }

    // SAFETY: from KColorScheme's kcolorschememanager.h of Frameworks 6.33: `static
    // KColorSchemeManager *KColorSchemeManager::instance()`, to be called after the GUI
    // application object exists; the manager is owned by the application.
    unsafe extern "C++" {
        include!(<KColorSchemeManager>);
        /// KDE's colour-scheme manager.
        type KColorSchemeManager;

        /// Creates the application's manager on first call, which applies the colour scheme.
        #[must_use]
        #[Self = "KColorSchemeManager"]
        fn instance() -> *mut KColorSchemeManager;
    }

    // SAFETY: from KI18n's klocalizedstring.h of Frameworks 6.33: `static void
    // KLocalizedString::setApplicationDomain(const QByteArray &domain)` and `static void
    // KLocalizedString::addDomainLocaleDir(const QByteArray &domain, const QString &path)`.
    unsafe extern "C++" {
        include!(<KLocalizedString>);
        /// KDE's translated string.
        type KLocalizedString;

        /// Sets the translation domain of the application's messages.
        #[Self = "KLocalizedString"]
        #[cxx_name = "setApplicationDomain"]
        fn set_application_domain(domain: &QByteArray);

        /// Has the catalogues of `domain` looked for in `path` before anywhere else. One directory
        /// is kept for a domain, the last one given.
        #[Self = "KLocalizedString"]
        #[cxx_name = "addDomainLocaleDir"]
        fn add_domain_locale_dir(domain: &QByteArray, path: &QString);
    }

    // SAFETY: from KI18nQml's klocalizedqmlcontext.h of Frameworks 6.33: the class
    // `KLocalizedQmlContext`, outside any namespace.
    unsafe extern "C++" {
        include!(<KLocalizedQmlContext>);
        /// KDE's translation context for a QML engine.
        type KLocalizedQmlContext;
    }

    // SAFETY: from the same header: `inline KLocalizedQmlContext
    // *KLocalization::setupLocalizedContext(QQmlEngine *engine)`, which creates the context as a
    // child of `engine` and sets it on the engine's root context.
    #[namespace = "KLocalization"]
    unsafe extern "C++" {
        /// Sets KDE's translation context up on `engine`, as the engine's child, and returns it.
        ///
        /// # Safety
        ///
        /// `engine` points to a live engine.
        #[cxx_name = "setupLocalizedContext"]
        unsafe fn setup_localized_context(engine: *mut QQmlEngine) -> *mut KLocalizedQmlContext;
    }

    impl UniquePtr<QApplication> {}
}

/// Writes an opaque C++ type's name: Rust sees nothing else of it.
macro_rules! opaque_debug {
    ($($name:ident),+) => {
        $(
            impl fmt::Debug for ffi::$name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str(stringify!($name))
                }
            }
        )+
    };
}

opaque_debug!(
    QStyle,
    QCoreApplication,
    QDesktopServices,
    KIconTheme,
    KColorSchemeManager,
    KLocalizedString,
    KLocalizedQmlContext
);
