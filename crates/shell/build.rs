// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Refuses a KDE prefix that does not match this host, links the KDE libraries, and builds the
//! bridges and the QML module `org.zganda.shell` with its QML files compiled in.
//!
//! The prefix is the one `ZGANDA_KDE_PREFIX` names (`mise.toml`). It is accepted only when its
//! copy of the pin table equals `kde/pins.toml` byte for byte and its stamp equals, line for line,
//! what this script recomputes the way `tools/kde.ts` computes it; anything else names
//! `just kde`. The Qt CXX-Qt builds against must be exactly `ZGANDA_QT_VERSION`.
//!
//! The KDE libraries carry absolute install names on macOS, so the program finds them in the
//! prefix with no run path; on Linux run paths into the prefix and into Qt's library directory
//! are set (Qt's: `build-support/qmake.rs`). The compiler, the warning flags and the system
//! headers are the shim's (`crates/shim/build.rs`).

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use cxx_qt_build::{CxxQtBuilder, QmlModule};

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

/// The bridges: the QML type, the item models, the record and aggregate objects, the object that
/// holds them for the synthetic source, the KDE and Qt declarations, and Qt Quick Test's entry
/// point.
const BRIDGES: [&str; 8] = [
    "src/object.rs",
    "src/message_list_model.rs",
    "src/mailbox_tree_model.rs",
    "src/record_object.rs",
    "src/aggregate_object.rs",
    "src/synthetic_views.rs",
    "src/kde.rs",
    "src/quicktest.rs",
];

/// The bridges only test programs use, built with the feature `testing`: Qt's model tester,
/// Qt's signal spy, the test application object, the stall detector with its QML probe, and the
/// probe that measures the lists.
const TEST_BRIDGES: [&str; 6] = [
    "src/model_tester.rs",
    "src/spy.rs",
    "src/test_application.rs",
    "src/stall.rs",
    "src/measure_probe.rs",
    "src/accessible.rs",
];

/// Qt Test, which holds the model tester: linked, and its headers made system headers, only with
/// the feature `testing`, so that the shipped program does not link it.
const QT_MODEL_TEST_MODULE: &str = "Test";

/// Why the build cannot go on, as one message for whoever runs the build.
struct Refusal(String);

/// Runs `program` with `arguments` and returns the first line of its output, trimmed, as
/// `tools/lib.ts` reads `qmake -query` and `--version`; `None` if it cannot run or fails.
fn first_line(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.lines().next().unwrap_or_default().trim().to_owned())
}

/// Runs `program --version` for the stamp, refusing when it cannot.
fn version_of(program: &str) -> Result<String, Refusal> {
    first_line(program, &["--version"])
        .ok_or_else(|| Refusal(format!("`{program} --version` failed; is it installed?")))
}

/// An environment variable, or `fallback` when it is unset or empty, as `tools/kde.ts` reads
/// `CXX` and `CC`.
fn setting_or(name: &str, fallback: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

/// The stamp's lines for this host, computed as `currentStamp` in `tools/kde.ts` computes them:
/// `qmake` from the path, `CXX` (else `c++`) and `CC` (else `cc`), `cmake`, `ninja` and
/// `uname -sm`.
fn current_stamp() -> Result<Vec<String>, Refusal> {
    let qmake = |property: &str| {
        first_line("qmake", &["-query", property])
            .ok_or_else(|| Refusal(format!("`qmake -query {property}` failed")))
    };
    let platform =
        first_line("uname", &["-sm"]).ok_or_else(|| Refusal("`uname -sm` failed".to_owned()))?;
    Ok(vec![
        format!("qt-version={}", qmake("QT_VERSION")?),
        format!("qt-prefix={}", qmake("QT_INSTALL_PREFIX")?),
        format!("compiler={}", version_of(&setting_or("CXX", "c++"))?),
        format!("c-compiler={}", version_of(&setting_or("CC", "cc"))?),
        format!("cmake={}", version_of("cmake")?),
        format!("ninja={}", version_of("ninja")?),
        format!("platform={platform}"),
    ])
}

/// Refuses the prefix unless it was built from this pin table on a host like this one.
fn check_prefix(prefix: &Path, pins: &Path) -> Result<(), Refusal> {
    let rebuild = "run `just kde` to build it";
    let copied_path = prefix.join("zganda-pins.toml");
    let stamp_path = prefix.join("zganda-stamp.txt");
    let (Ok(copied), Ok(stamp)) = (fs::read(&copied_path), fs::read_to_string(&stamp_path)) else {
        return Err(Refusal(format!(
            "the KDE prefix {} is missing or unstamped; {rebuild}",
            prefix.display()
        )));
    };
    let table = fs::read(pins)
        .map_err(|error| Refusal(format!("cannot read {}: {error}", pins.display())))?;
    if copied != table {
        return Err(Refusal(format!(
            "kde/pins.toml differs from the copy in {}; {rebuild}",
            prefix.display()
        )));
    }
    let current = current_stamp()?;
    let recorded: Vec<&str> = stamp.lines().collect();
    if recorded != current {
        let differing: Vec<&str> = current
            .iter()
            .map(String::as_str)
            .filter(|line| !recorded.contains(line))
            .collect();
        return Err(Refusal(format!(
            "the KDE prefix {} was stamped on another host or toolchain (this host now has: {}); \
             {rebuild}",
            prefix.display(),
            differing.join("; ")
        )));
    }
    Ok(())
}

// `query`, `usable` and `cxx_qt_qmake`: the `qmake` CXX-Qt's `qt-build-utils` chooses (as in
// `crates/shim/build.rs`).
include!("../../build-support/qmake.rs");

/// What the build needs to know of the Qt CXX-Qt builds against.
struct Qt {
    headers: PathBuf,
    libs: PathBuf,
    plugins: PathBuf,
    qml: PathBuf,
}

/// Refuses any Qt but exactly `ZGANDA_QT_VERSION`, and returns the paths of the one accepted.
fn pinned_qt() -> Result<Qt, Refusal> {
    let qmake = cxx_qt_qmake().ok_or_else(|| {
        Refusal("no qmake on the path (QMAKE, qmake6, qmake-qt5 or qmake)".to_owned())
    })?;
    let ask = |name: &str| {
        query(&qmake, name)
            .ok_or_else(|| Refusal(format!("`{} -query {name}` failed", qmake.display())))
    };
    let pinned = std::env::var("ZGANDA_QT_VERSION").map_err(|_unset| {
        Refusal("ZGANDA_QT_VERSION is not set; build through mise (`just build`)".to_owned())
    })?;
    let found = ask("QT_VERSION")?;
    if found != pinned {
        return Err(Refusal(format!(
            "this host's Qt is {found} ({}), but mise.toml pins Qt {pinned} (ZGANDA_QT_VERSION)",
            qmake.display()
        )));
    }
    Ok(Qt {
        headers: PathBuf::from(ask("QT_INSTALL_HEADERS")?),
        libs: PathBuf::from(ask("QT_INSTALL_LIBS")?),
        plugins: PathBuf::from(ask("QT_INSTALL_PLUGINS")?),
        qml: PathBuf::from(ask("QT_INSTALL_QML")?),
    })
}

/// The directories the bridges' C++ reaches Qt's and KDE's headers through, for `-isystem`,
/// and Qt's framework directory on macOS, for `-iframework`.
fn system_dirs(qt: &Qt, prefix: &Path, testing: bool) -> (Vec<PathBuf>, Option<PathBuf>) {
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
    let kde = prefix.join("include/KF6");
    dirs.extend(KDE_LIBRARIES.map(|(_library, headers)| kde.join(headers)));
    (dirs, frameworks)
}

/// Checks the inputs, links the KDE libraries and builds the bridges and the QML module.
fn build() -> Result<(), Refusal> {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let pins = manifest.join("../../kde/pins.toml");
    let prefix = PathBuf::from(std::env::var_os("ZGANDA_KDE_PREFIX").ok_or_else(|| {
        Refusal("ZGANDA_KDE_PREFIX is not set; build through mise, and run `just kde`".to_owned())
    })?);
    for input in [
        &pins,
        &prefix.join("zganda-pins.toml"),
        &prefix.join("zganda-stamp.txt"),
    ] {
        println!("cargo::rerun-if-changed={}", input.display());
    }

    let qt = pinned_qt()?;
    check_prefix(&prefix, &pins)?;

    let lib = prefix.join("lib");
    println!("cargo::rustc-link-search=native={}", lib.display());
    for (library, _headers) in KDE_LIBRARIES {
        println!("cargo::rustc-link-lib=dylib={library}");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "linux") {
        println!("cargo::rustc-link-arg=-Wl,-rpath,{}", lib.display());
    }
    qt_run_path(&qt.libs);
    // Qt Quick Test, for the test program only: a framework on macOS, a library beside Qt's
    // others elsewhere. CXX-Qt has already added Qt's library directory to the search path.
    let quick_test = qt.libs.join(format!("Qt{QT_TEST_MODULE}.framework"));
    if quick_test.is_dir() {
        println!("cargo::rustc-link-arg-bin={QT_TEST_BINARY}=-Wl,-framework,Qt{QT_TEST_MODULE}");
    } else {
        println!("cargo::rustc-link-arg-bin={QT_TEST_BINARY}=-lQt6{QT_TEST_MODULE}");
    }
    // What `StartupPaths::compiled_in` hands the program: the prefix and Qt's own directories,
    // so that nothing is taken from the environment at run time.
    println!(
        "cargo::rustc-env=ZGANDA_SHELL_KDE_PREFIX={}",
        prefix.display()
    );
    println!(
        "cargo::rustc-env=ZGANDA_SHELL_QT_PLUGINS={}",
        qt.plugins.display()
    );
    println!("cargo::rustc-env=ZGANDA_SHELL_QT_QML={}", qt.qml.display());

    let gate = std::env::var_os("ZGANDA_GATE").is_some_and(|value| value == "1");
    // Cargo sets this for a build with the feature `testing`.
    let testing = std::env::var_os("CARGO_FEATURE_TESTING").is_some();
    let (dirs, framework_dir) = system_dirs(&qt, &prefix, testing);
    // The flags added to CXX-Qt's own `cc::Build`, in order. C++20 is the standard KDE Frameworks 6
    // use. CXX-Qt sets `std("c++17")` after its `cc_builder` closure runs and has no setting for
    // the standard, so this later flag wins. Under C++17, `-Wpedantic` warns in the code that
    // qmlcachegen writes (`Q_GLOBAL_STATIC` with no variadic argument).
    let mut flags: Vec<OsString> = ["-std=c++20", "-Wall", "-Wextra", "-Wpedantic"]
        .map(OsString::from)
        .into();
    if gate {
        flags.push("-Werror".into());
    }
    for dir in &dirs {
        flags.extend(["-isystem".into(), dir.into()]);
    }
    if let Some(dir) = &framework_dir {
        flags.extend(["-iframework".into(), dir.into()]);
    }
    // The item models derive from `QAbstractListModel`, which the generated type description
    // names as their base without saying where it comes from. `QtQml.Models` registers it, so
    // depending on that module lets qmllint resolve the models' type.
    let shell_module = QmlModule::new("org.zganda.shell")
        .version(1, 0)
        .depend("QtQml.Models")
        .qml_file("qml/Main.qml")
        .qml_file("qml/ListsPage.qml")
        .qml_file("qml/MessageDelegate.qml")
        .qml_file("qml/MailboxDelegate.qml")
        .qml_file("qml/ListKeys.qml");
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
        })
    };
    // The interface is what CXX-Qt would export to crates building against this one's C++; none
    // does.
    drop(builder.build());
    Ok(())
}

fn main() -> ExitCode {
    for variable in [
        "QMAKE",
        "QT_VERSION_MAJOR",
        "CXX",
        "CC",
        "ZGANDA_KDE_PREFIX",
        "ZGANDA_QT_VERSION",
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
