// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Refuses a KDE prefix that does not match this host, links the KDE libraries, and builds the
//! bridges and the QML module `org.zganda.shell` with `Main.qml` compiled in.
//!
//! The prefix is the one `ZGANDA_KDE_PREFIX` names (`mise.toml`). It is accepted only when its
//! copy of the pin table equals `kde/pins.toml` byte for byte and its stamp equals, line for line,
//! what this script recomputes the way `tools/kde.ts` computes it; anything else names
//! `just kde`. The Qt CXX-Qt builds against must be exactly `ZGANDA_QT_VERSION`.
//!
//! The KDE libraries carry absolute install names on macOS, so the program finds them in the
//! prefix with no run path, as on the spike; on Linux a run path into the prefix is set. The
//! compiler, the warning flags and the system headers are the shim's (`crates/shim/build.rs`).

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use cxx_qt_build::{CxxQtBuilder, QmlModule};

/// The Qt modules the bridges' C++ includes; each is linked and its headers are system headers.
const QT_MODULES: [&str; 6] = ["Core", "Gui", "Widgets", "Qml", "Quick", "QuickControls2"];

/// Qt Quick Test, whose headers are system headers like the others', but which is linked into
/// `zganda-test-qml` alone: loading the library enables the QML debugger (it calls
/// `QQmlDebuggingEnabler::enableDebugging`), which the window must refuse (spec §10).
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

/// The bridges: the QML type, the KDE and Qt declarations, and Qt Quick Test's entry point.
const BRIDGES: [&str; 3] = ["src/object.rs", "src/kde.rs", "src/quicktest.rs"];

/// Why the build cannot go on, as one message for the developer.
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

/// Runs `qmake -query <name>` with an empty environment, as CXX-Qt does.
fn query(qmake: &Path, name: &str) -> Option<String> {
    let output = Command::new(qmake)
        .args(["-query", name])
        .env_clear()
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?;
    Some(value.trim().to_owned())
}

/// Whether `qmake` answers, and with `QT_VERSION_MAJOR`'s major version when that is set: the
/// test CXX-Qt applies to each candidate.
fn usable(qmake: &Path) -> bool {
    let Some(version) = query(qmake, "QT_VERSION") else {
        return false;
    };
    std::env::var("QT_VERSION_MAJOR").map_or(true, |major| {
        version.split('.').next() == Some(major.trim())
    })
}

/// The `qmake` CXX-Qt's `qt-build-utils` chooses: `QMAKE` if set, else the first of `qmake6`,
/// `qmake-qt5` and `qmake` on the path that is usable (as in `crates/shim/build.rs`).
fn cxx_qt_qmake() -> Result<PathBuf, Refusal> {
    if let Some(qmake) = std::env::var_os("QMAKE") {
        return Ok(PathBuf::from(qmake));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    ["qmake6", "qmake-qt5", "qmake"]
        .into_iter()
        .filter_map(|name| {
            std::env::split_paths(&path)
                .map(|dir| dir.join(name))
                .find(|candidate| candidate.is_file())
        })
        .find(|candidate| usable(candidate))
        .ok_or_else(|| {
            Refusal("no qmake on the path (QMAKE, qmake6, qmake-qt5 or qmake)".to_owned())
        })
}

/// What the build needs to know of the Qt CXX-Qt builds against.
struct Qt {
    headers: PathBuf,
    libs: PathBuf,
    plugins: PathBuf,
    qml: PathBuf,
}

/// Refuses any Qt but exactly `ZGANDA_QT_VERSION`, and returns the paths of the one accepted.
fn pinned_qt() -> Result<Qt, Refusal> {
    let qmake = cxx_qt_qmake()?;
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
fn system_dirs(qt: &Qt, prefix: &Path) -> (Vec<PathBuf>, Option<PathBuf>) {
    let mut dirs = vec![qt.headers.clone()];
    let mut frameworks = None;
    for module in QT_MODULES
        .into_iter()
        .chain([QT_HEADER_MODULE, QT_TEST_MODULE])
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
    let (dirs, framework_dir) = system_dirs(&qt, &prefix);
    let shell_module = QmlModule::new("org.zganda.shell")
        .version(1, 0)
        .qml_file("qml/Main.qml");
    let mut builder = CxxQtBuilder::new_qml_module(shell_module).files(BRIDGES);
    for module in QT_MODULES {
        builder = builder.qt_module(module);
    }
    // SAFETY: as in `crates/shim/build.rs`: the closure reaches CXX-Qt's own `cc::Build`, whose
    // settings carry no stability promise, and only adds warning flags and marks directories as
    // system ones; neither changes the code generated.
    let builder = unsafe {
        builder.cc_builder(|cc| {
            // C++20, the standard KDE Frameworks 6 build with (the developer's decision of
            // 2026-12-08): CXX-Qt sets `std("c++17")` after this closure runs and has no setting
            // of its own, so the flag goes after its own and wins. Under C++17, `-Wpedantic` warns
            // in the code qmlcachegen writes (`Q_GLOBAL_STATIC` with no variadic argument).
            cc.flag("-std=c++20");
            cc.flag("-Wall").flag("-Wextra").flag("-Wpedantic");
            if gate {
                cc.flag("-Werror");
            }
            for dir in &dirs {
                cc.flag("-isystem").flag(dir);
            }
            if let Some(dir) = &framework_dir {
                cc.flag("-iframework").flag(dir);
            }
        })
    };
    builder.build();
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
