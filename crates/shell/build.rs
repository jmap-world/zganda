// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Builds the bridges and the QML module `org.zganda.shell` with its QML files compiled in, and
//! links Qt and the KDE libraries.
//!
//! On macOS and Windows the libraries are the static ones of the zganda-platform variant that
//! `ZGANDA_PLATFORM_PREFIX` names, which `just platform` unpacks and mise puts in the
//! environment. The prefix is accepted only when its stamp is a variant `platform.toml` pins.
//! What to link is asked of `CMake`: the project in `probe/` links what the shell uses, and its
//! link line, with the objects that import Qt's static plugins and the QML modules, is given to
//! rustc as it is.
//!
//! On Linux the libraries are the shared ones of the system the build runs in, KDE's Flatpak
//! SDK, where the KDE libraries lie beside Qt's and the loader finds both. The one library the
//! SDK does not carry, `just platform` builds into `build/platform/app-components/`, whose QML
//! modules the program imports from there.
//!
//! The warning flags and the system headers are the shim's (`crates/shim/build.rs`).

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};
use zganda_fileapi::{Target, read_target};

/// The Qt modules the bridges' C++ includes; each is linked and its headers are system headers.
const QT_MODULES: [&str; 6] = ["Core", "Gui", "Widgets", "Qml", "Quick", "QuickControls2"];

/// Qt Quick Test, whose headers are system headers like the others', but which is linked into
/// `zganda-test-qml` alone: loading the library enables the QML debugger (it calls
/// `QQmlDebuggingEnabler::enableDebugging`), which the window must not do: a QML debugger lets
/// another program inspect and change the running QML.
const QT_TEST_MODULE: &str = "QuickTest";
const QT_TEST_BINARY: &str = "zganda-test-qml";

/// Qt's header-only module, which `KI18nQml`'s header includes (`qqmlintegration.h`) and
/// CXX-Qt does not add: its headers are system headers, and there is nothing to link.
const QT_HEADER_MODULE: &str = "QmlIntegration";

/// The KDE libraries `src/kde.rs` declares functions from, and their header directories under
/// `include/KF6`.
const KDE_LIBRARIES: [(&str, &str); 4] = [
    ("KF6IconThemes", "KIconThemes"),
    ("KF6ColorScheme", "KColorScheme"),
    ("KF6I18n", "KI18n"),
    ("KF6I18nQml", "KI18nQml"),
];

/// The bridges: the objects the window's QML is bound to, the item models, the record and aggregate
/// objects, and the KDE and Qt declarations.
const BRIDGES: [&str; 9] = [
    "src/root_object.rs",
    "src/start_failure_object.rs",
    "src/windows_model.rs",
    "src/window_object.rs",
    "src/message_list_model.rs",
    "src/mailbox_tree_model.rs",
    "src/record_object.rs",
    "src/aggregate_object.rs",
    "src/kde.rs",
];

/// The bridges only test programs use, built with the feature `testing`: Qt Quick Test's entry
/// point, Qt's model tester, Qt's signal spy, the test application object, the stall detector
/// with its QML probe, the probe that measures the lists, the accessible tree, and the running
/// program of a test. Microsoft's linker, unlike Apple's, refuses a program whose unused code names
/// a function no library on its line holds.
const TEST_BRIDGES: [&str; 8] = [
    "src/quicktest.rs",
    "src/model_tester.rs",
    "src/spy.rs",
    "src/test_application.rs",
    "src/stall.rs",
    "src/measure_probe.rs",
    "src/accessible.rs",
    "src/test_session.rs",
];

/// Qt Test, which holds the model tester: linked, and its headers made system headers, only with
/// the feature `testing`, so that the shipped program does not link it.
const QT_MODEL_TEST_MODULE: &str = "Test";

/// The module's QML files, relative to the directory CXX-Qt builds the module in.
const QML_FILES: [&str; 22] = [
    "qml/Main.qml",
    "qml/ClientWindow.qml",
    "qml/Panes.qml",
    "qml/PaneDivider.qml",
    "qml/MailboxPane.qml",
    "qml/MessagePane.qml",
    "qml/PaneState.qml",
    "qml/FailureMessage.qml",
    "qml/NoticeRow.qml",
    "qml/EmptyPane.qml",
    "qml/FocusFrame.qml",
    "qml/Announcer.qml",
    "qml/StartFailed.qml",
    "qml/StartWindow.qml",
    "qml/Failures.qml",
    "qml/Bidi.qml",
    "qml/FontUnit.qml",
    "qml/Motion.qml",
    "qml/RowMetrics.qml",
    "qml/MessageDelegate.qml",
    "qml/MailboxDelegate.qml",
    "qml/ListKeys.qml",
];

/// Those of [`QML_FILES`] that are singletons, which `qml/qmldir` lists too, for `qmllint`.
const QML_SINGLETONS: [&str; 5] = [
    "qml/Failures.qml",
    "qml/Bidi.qml",
    "qml/FontUnit.qml",
    "qml/Motion.qml",
    "qml/RowMetrics.qml",
];

/// How a QML file imports Qt Quick Controls, on a line of its own: the style is chosen when
/// the program starts, as KDE programs do.
const CONTROLS_IMPORT: &str = "import QtQuick.Controls as Controls";

/// What a static build compiles in place of that line: the one style such a build links,
/// imported by name, over the templates, which hold the types a style does not draw. The QML
/// compiler knows no type of a style chosen at start-up, and so compiles no binding that
/// touches a control; Qt has no QML JIT on macOS or on Windows on Arm, where those bindings
/// would run in the interpreter. One line replaces one line, so line numbers stay true.
const STYLE_IMPORT: &str =
    "import QtQuick.Templates as Controls; import org.kde.desktop as Controls";

/// Why the build cannot go on, as one message for whoever runs the build.
struct Refusal(String);

/// Whether a line imports Qt Quick Controls with the style left to be chosen at start-up, which
/// the compiler cannot follow. A module of one style, such as `QtQuick.Controls.Basic`, names
/// its types and so is not one.
fn imports_controls(line: &str) -> bool {
    line.trim_start()
        .strip_prefix("import QtQuick.Controls")
        .is_some_and(|rest| {
            rest.is_empty() || rest.starts_with(|next: char| next.is_whitespace() || next == ';')
        })
}

/// Writes the QML files under the build's output directory with the style imported by name,
/// and returns the directory they are relative to there.
fn qml_with_style(manifest: &Path) -> Result<PathBuf, Refusal> {
    let root = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("qml-style");
    for file in QML_FILES {
        let source = manifest.join(file);
        let text = fs::read_to_string(&source)
            .map_err(|error| Refusal(format!("cannot read {}: {error}", source.display())))?;
        let styled: String = text
            .split_inclusive('\n')
            .map(|line| {
                if line.trim_end() == CONTROLS_IMPORT {
                    line.replacen(CONTROLS_IMPORT, STYLE_IMPORT, 1)
                } else {
                    line.to_owned()
                }
            })
            .collect();
        if styled.lines().any(imports_controls) {
            return Err(Refusal(format!(
                "{} imports QtQuick.Controls in a form the static build cannot replace; write \
                 it as `{CONTROLS_IMPORT}`, on a line of its own",
                source.display()
            )));
        }
        let target = root.join(file);
        target
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&target, styled))
            .map_err(|error| Refusal(format!("cannot write {}: {error}", target.display())))?;
    }
    Ok(root)
}

/// The file `tools/platform.ts` leaves in a prefix it unpacked: the variant's pin, as
/// `platform.toml` writes it.
const STAMP: &str = "zganda-platform.ref";

/// The prefix of the static libraries, refused unless it holds a variant `platform.toml` pins:
/// one unpacked by hand, or left behind when the pin moved, is not what the build was asked for.
fn platform_prefix(pins: &Path) -> Result<PathBuf, Refusal> {
    let fetch = "run `just platform` to fetch it";
    let prefix = PathBuf::from(std::env::var_os("ZGANDA_PLATFORM_PREFIX").ok_or_else(|| {
        Refusal(format!(
            "ZGANDA_PLATFORM_PREFIX is not set; build through mise, and {fetch}"
        ))
    })?);
    let stamp_path = prefix.join(STAMP);
    println!("cargo::rerun-if-changed={}", pins.display());
    println!("cargo::rerun-if-changed={}", stamp_path.display());
    let Ok(stamp) = fs::read_to_string(&stamp_path) else {
        return Err(Refusal(format!(
            "the platform prefix {} is missing or unstamped; {fetch}",
            prefix.display()
        )));
    };
    let table = fs::read_to_string(pins)
        .map_err(|error| Refusal(format!("cannot read {}: {error}", pins.display())))?;
    let pinned = format!("\"{}\"", stamp.trim());
    if !table.lines().any(|line| line.trim_end().ends_with(&pinned)) {
        return Err(Refusal(format!(
            "the platform prefix {} holds {}, which platform.toml does not pin; {fetch}",
            prefix.display(),
            stamp.trim()
        )));
    }
    Ok(prefix)
}

// `query`, `usable`, `cxx_qt_qmake` and `searched_by_default`: the `qmake` CXX-Qt's
// `qt-build-utils` chooses, and the header directories never named again (as in
// `crates/shim/build.rs`).
include!("../../build-support/qmake.rs");

// `cxx_flags` and `is_msvc`: the flags of the C++, for each compiler.
include!("../../build-support/cxx_flags.rs");

/// What the build needs to know of the Qt CXX-Qt builds against.
struct Qt {
    headers: PathBuf,
    /// Where Qt's frameworks lie on macOS.
    libs: PathBuf,
    plugins: PathBuf,
    qml: PathBuf,
}

/// Runs a command of the probe, refusing when it cannot run or fails.
fn run(command: &mut Command, what: &str) -> Result<(), Refusal> {
    let status = command
        .status()
        .map_err(|error| Refusal(format!("cannot run {what}: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(Refusal(format!("{what} failed")))
    }
}

/// The directory of `msgfmt` and `msgmerge`, and that of Perl and its `pkg-config`, on Windows,
/// where the prefix holds none of them: `tools/platform.ts` finds them and sets the variables.
const GETTEXT_DIR: &str = "ZGANDA_GETTEXT_DIR";
const PERL_DIR: &str = "ZGANDA_PERL_DIR";

/// The value of a variable `tools/platform.ts` sets, refused when it is missing.
fn platform_variable(name: &str) -> Result<String, Refusal> {
    std::env::var(name).map_err(|_missing| {
        Refusal(format!(
            "{name} is not set; run `just platform` and build through mise"
        ))
    })
}

/// The options of the probe that differ by system: what the prefix's packages look for outside
/// `CMake`'s own search, and the directories no search may use. Packages are taken from the
/// prefix alone, never from a package manager's directories or from another toolchain's.
fn system_options(prefix: &Path) -> Result<Vec<String>, Refusal> {
    let libraries = format!("{}/lib", prefix.display());
    let (gettext, suffix, libintl, ignored) = if is_msvc() {
        (
            platform_variable(GETTEXT_DIR)?,
            ".exe",
            format!("{libraries}/intl.lib;{libraries}/iconv.lib"),
            "C:/Strawberry/c;C:/mingw64;C:/msys64/usr;C:/vcpkg;C:/Program Files/LLVM;\
             C:/Program Files/OpenSSL;C:/Program Files/Git/mingw64;\
             C:/Program Files/Git/clangarm64;C:/Program Files/Git/usr",
        )
    } else {
        (
            format!("{}/bin", prefix.display()),
            "",
            format!("{libraries}/libintl.a;-liconv;-Wl,-framework,CoreFoundation"),
            "/opt/homebrew;/usr/local",
        )
    };
    let mut options = vec![
        format!("-DCMAKE_IGNORE_PREFIX_PATH={ignored}"),
        // KI18n's libintl is the prefix's static one, with the libraries it links.
        format!("-DLibIntl_LIBRARIES={libintl}"),
        format!("-DLibIntl_INCLUDE_DIRS={}/include", prefix.display()),
    ];
    // KDE's gettext module looks for these two on the path alone, so they are named.
    for (variable, program) in [("MSGFMT", "msgfmt"), ("MSGMERGE", "msgmerge")] {
        options.push(format!(
            "-DGETTEXT_{variable}_EXECUTABLE={gettext}/{program}{suffix}"
        ));
    }
    if is_msvc() {
        // `CMake`'s zlib module does not know the names zlib gives its static library here: the
        // first is a debug variant's, the second a release variant's.
        let zlib = ["libzsd.lib", "libzs.lib"]
            .map(|name| format!("{libraries}/{name}"))
            .into_iter()
            .find(|library| Path::new(library).is_file())
            .ok_or_else(|| Refusal(format!("{libraries} holds no static zlib")))?;
        // `pkg-config` is a Perl script. Its `.bat` file runs the first Perl on the path, which may
        // be one that cannot read a Windows path, so the Perl it came with is given the script.
        let perl = platform_variable(PERL_DIR)?;
        options.extend([
            format!("-DPKG_CONFIG_EXECUTABLE={perl}/perl.exe"),
            format!("-DPKG_CONFIG_ARGN={perl}/pkg-config"),
            format!("-DZLIB_LIBRARY={zlib}"),
            format!("-DZLIB_INCLUDE_DIR={}/include", prefix.display()),
            // The C runtime the libraries are built with, which the environment's flags name as
            // `/MT`. The environment's flags also choose the debug information.
            "-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded".to_owned(),
            "-DCMAKE_MSVC_DEBUG_INFORMATION_FORMAT=".to_owned(),
        ]);
    }
    Ok(options)
}

/// Configures the `CMake` project in `probe/` against the static libraries in `prefix`, builds
/// the targets of the project that `linkset` depends on, and reads `linkset`.
fn probe(manifest: &Path, prefix: &Path, testing: bool) -> Result<Target, Refusal> {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("probe");
    let query = out.join(".cmake/api/v1/query");
    fs::create_dir_all(&query)
        .and_then(|()| fs::write(query.join("codemodel-v2"), b""))
        .map_err(|error| Refusal(format!("cannot write the probe's query: {error}")))?;
    let (build_type, suffix) = if std::env::var("PROFILE").is_ok_and(|p| p == "debug") {
        ("Debug", "DEBUG")
    } else {
        ("Release", "RELEASE")
    };
    let mut cmake = Command::new("cmake");
    // Without `--fresh` the cache of the last configuration is kept: CMake refuses it once the
    // checkout has moved, and does not read changed flags from the environment again.
    let _: &mut _ = cmake
        .arg("--fresh")
        .arg("-S")
        .arg(manifest.join("probe"))
        .arg("-B")
        .arg(&out)
        .args(["-G", "Ninja"])
        .arg(format!("-DCMAKE_BUILD_TYPE={build_type}"))
        .arg(format!("-DCMAKE_PREFIX_PATH={}", prefix.display()))
        .arg(format!("-DQT_HOST_PATH={}", prefix.join("host").display()))
        .args(system_options(prefix)?)
        .arg(format!(
            "-DZGANDA_TESTING={}",
            if testing { "ON" } else { "OFF" }
        ));
    // CMake reads the compilers from the environment but not the archiver, and the system's
    // cannot index the bitcode of libraries built for optimisation at link time.
    for (variable, option) in [("AR", "CMAKE_AR"), ("RANLIB", "CMAKE_RANLIB")] {
        if let Some(program) = std::env::var_os(variable) {
            let _: &mut _ = cmake.arg(format!("-D{option}={}", program.display()));
        }
    }
    // CMake's own flags of a configuration, such as `-O3`, are set empty: the flags of the
    // environment are the only ones.
    for flags in [
        "C_FLAGS",
        "CXX_FLAGS",
        "EXE_LINKER_FLAGS",
        "STATIC_LINKER_FLAGS",
    ] {
        let _: &mut _ = cmake.arg(format!("-DCMAKE_{flags}_{suffix}="));
    }
    run(&mut cmake, "the CMake probe's configuration")?;
    let target = read_target(&out.join(".cmake/api/v1/reply"), "linkset")
        .map_err(|error| Refusal(error.to_string()))?;
    if !target.dependencies.is_empty() {
        run(
            Command::new("cmake")
                .arg("--build")
                .arg(&out)
                .arg("--target")
                .args(&target.dependencies),
            "the build of the probe's own targets",
        )?;
    }
    Ok(target)
}

/// The paths of the Qt CXX-Qt builds against.
fn qt_paths() -> Result<Qt, Refusal> {
    let qmake = cxx_qt_qmake().ok_or_else(|| {
        Refusal("no qmake on the path (QMAKE, qmake6, qmake-qt5 or qmake)".to_owned())
    })?;
    let ask = |name: &str| {
        query(&qmake, name)
            .map(PathBuf::from)
            .ok_or_else(|| Refusal(format!("`{} -query {name}` failed", qmake.display())))
    };
    Ok(Qt {
        headers: ask("QT_INSTALL_HEADERS")?,
        libs: ask("QT_INSTALL_LIBS")?,
        plugins: ask("QT_INSTALL_PLUGINS")?,
        qml: ask("QT_INSTALL_QML")?,
    })
}

/// The directories the bridges' C++ reaches Qt's and KDE's headers through, and Qt's framework
/// directory on macOS. The KDE headers lie under Qt's.
fn system_dirs(qt: &Qt, testing: bool) -> (Vec<PathBuf>, Option<PathBuf>) {
    let mut dirs = vec![qt.headers.clone()];
    let mut frameworks = None;
    let model_test = testing.then_some(QT_MODEL_TEST_MODULE);
    for module in QT_MODULES
        .into_iter()
        .chain([QT_HEADER_MODULE, QT_TEST_MODULE])
        .chain(model_test)
    {
        dirs.push(qt.headers.join(format!("Qt{module}")));
        // On macOS, Qt's modules are frameworks.
        let framework = qt.libs.join(format!("Qt{module}.framework/Headers"));
        if framework.is_dir() {
            dirs.push(framework);
            frameworks = Some(qt.libs.clone());
        }
    }
    let kde = qt.headers.join("KF6");
    dirs.extend(KDE_LIBRARIES.map(|(_library, headers)| kde.join(headers)));
    dirs.retain(|dir| !searched_by_default(dir));
    (dirs, frameworks)
}

/// Links the shared KDE libraries and gives the program the directories of Qt's plugins and QML
/// modules, which it reads at start-up. CXX-Qt has already put Qt's library directory, where the
/// KDE libraries lie too, on the search path.
fn link_shared(qt: &Qt) {
    for (library, _headers) in KDE_LIBRARIES {
        println!("cargo::rustc-link-lib=dylib={library}");
    }
    // Qt Quick Test, for the test program only.
    println!("cargo::rustc-link-arg-bin={QT_TEST_BINARY}=-lQt6{QT_TEST_MODULE}");
    // What `StartupPaths::compiled_in` hands the program, so that nothing is taken from the
    // environment at run time.
    println!(
        "cargo::rustc-env=ZGANDA_SHELL_QT_PLUGINS={}",
        qt.plugins.display()
    );
    println!("cargo::rustc-env=ZGANDA_SHELL_QT_QML={}", qt.qml.display());
}

/// Where `just platform` installs the QML modules of the library the Flatpak SDK does not carry,
/// from the repository's root (`tools/sdk-library.ts`).
const APP_COMPONENTS_QML: &str = "build/platform/app-components/lib/qml";

/// Gives the program the directory of that library's QML modules, as `link_shared` gives it Qt's.
fn link_app_components(manifest: &Path) -> Result<(), Refusal> {
    let repository = manifest
        .ancestors()
        .nth(2)
        .ok_or_else(|| Refusal(format!("{} is not two deep", manifest.display())))?;
    println!(
        "cargo::rustc-env=ZGANDA_SHELL_APP_COMPONENTS_QML={}",
        repository.join(APP_COMPONENTS_QML).display()
    );
    Ok(())
}

/// Where a static prefix holds the catalogues of the KDE libraries' messages.
const KDE_CATALOGUES: &str = "share/locale";

/// Checks the inputs, builds the bridges and the QML module, and links Qt and the KDE libraries.
fn build() -> Result<(), Refusal> {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    // Cargo sets this for a build with the feature `testing`.
    let testing = std::env::var_os("CARGO_FEATURE_TESTING").is_some();
    let shared = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "linux");
    let qt = qt_paths()?;
    // With static libraries every program of a build with the feature `testing` has Qt Quick
    // Test on its link line, and the linker takes it into the one that calls it; the shipped
    // program is built without the feature.
    let linkset = if shared {
        link_shared(&qt);
        link_app_components(&manifest)?;
        None
    } else {
        let prefix = platform_prefix(&manifest.join("../../platform.toml"))?;
        println!("cargo::rerun-if-changed=probe");
        // What `StartupPaths::compiled_in` hands the program. Qt's own catalogues are named by
        // the configuration the probe builds into it.
        println!(
            "cargo::rustc-env=ZGANDA_SHELL_KDE_CATALOGUES={}",
            prefix.join(KDE_CATALOGUES).display()
        );
        Some(probe(&manifest, &prefix, testing)?)
    };

    let (mut dirs, framework_dir) = system_dirs(&qt, testing);
    let mut sources = Vec::new();
    let mut defines = Vec::new();
    if let Some(target) = &linkset {
        dirs.extend(target.includes.iter().cloned());
        sources.extend(target.interface_sources.iter().cloned());
        defines.extend(target.defines.iter().cloned());
    }
    let flags = cxx_flags(&dirs, framework_dir.as_deref());
    // The item models derive from `QAbstractListModel`, which the generated type description
    // names as their base without saying where it comes from. `QtQml.Models` registers it, so
    // depending on that module lets qmllint resolve the models' type.
    let shell_module = QmlModule::new("org.zganda.shell")
        .version(1, 0)
        .depend("QtQml.Models")
        .qml_files(
            QML_FILES.map(|file| QmlFile::from(file).singleton(QML_SINGLETONS.contains(&file))),
        );
    let mut builder = CxxQtBuilder::new_qml_module(shell_module).files(BRIDGES);
    if testing {
        builder = builder.files(TEST_BRIDGES).qt_module(QT_MODEL_TEST_MODULE);
    }
    for module in QT_MODULES {
        builder = builder.qt_module(module);
    }
    // SAFETY: as in `crates/shim/build.rs`: the closure reaches CXX-Qt's own `cc::Build`, whose
    // settings carry no stability promise, and only adds warning flags and marks directories as
    // system ones; neither changes the code generated.
    builder = unsafe {
        builder.cc_builder(|cc| {
            for flag in &flags {
                // `flag` returns the builder for chaining, which a loop does not use.
                let _: &mut _ = cc.flag(flag);
            }
            for source in &sources {
                let _: &mut _ = cc.file(source);
            }
            for (name, value) in &defines {
                let _: &mut _ = cc.define(name, value.as_deref());
            }
        })
    };
    // CXX-Qt takes a QML file by a path relative to the directory the build runs in, and names
    // its resource by that path, so a static build runs it where the files with the style's
    // import lie. The bridges are found from the package's directory whatever this one is.
    if linkset.is_some() {
        let styled = qml_with_style(&manifest)?;
        std::env::set_current_dir(&styled)
            .map_err(|error| Refusal(format!("cannot enter {}: {error}", styled.display())))?;
    }
    // The interface is what CXX-Qt would export to crates building against this one's C++; none
    // does.
    drop(builder.build());
    // After CXX-Qt's own libraries: rustc puts link arguments after the libraries it is told
    // of, so the archives CXX-Qt's objects need come later, as a Unix linker needs them.
    if let Some(target) = &linkset {
        for object in &target.objects {
            println!("cargo::rustc-link-arg={}", object.display());
        }
        for argument in target.link_arguments(Path::is_file) {
            println!("cargo::rustc-link-arg={argument}");
        }
        // `CMake`'s line is for the C++ compiler driver, which adds the C++ library itself.
        // rustc links with the C driver, and names the library only for a program that uses
        // a crate with C++ in it, while the objects above are linked into every program.
        if std::env::var("CARGO_CFG_TARGET_VENDOR").is_ok_and(|vendor| vendor == "apple") {
            println!("cargo::rustc-link-arg=-lc++");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    // CXX-Qt reads `CXX_QT_EXPORT_DIR` and does not tell Cargo: without it here, a build that
    // is already fresh would write nothing into a newly named directory.
    for variable in [
        "CXX_QT_EXPORT_DIR",
        "QMAKE",
        "QT_VERSION_MAJOR",
        "AR",
        "RANLIB",
        "ZGANDA_PLATFORM_PREFIX",
        GETTEXT_DIR,
        PERL_DIR,
        "ZGANDA_GATE",
    ] {
        println!("cargo::rerun-if-env-changed={variable}");
    }
    match build() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Refusal(message)) => {
            // Cargo shows a failed build script's standard error; nothing is left to do if it
            // is closed.
            writeln!(io::stderr().lock(), "zganda-shell: {message}").unwrap_or_default();
            ExitCode::FAILURE
        }
    }
}
