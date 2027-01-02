// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's tests of the window: each Qt Quick Test function as a test of its own, the
//! engine's refusal of the network, the start-up check, the stop when the store cannot be
//! opened, and the window's accessible tree. Each but the last runs a program of this crate on
//! Qt's `offscreen` platform, and the last loads the window in this process, on the same platform.
//!
//! The target has its own harness so that a failure names the QML function that failed. The
//! functions of each `tests/qml/tst_*.qml` are listed by `zganda-test-qml -functions` when the
//! tests are listed; a test of one function runs that function alone. `tst_network.qml` stays
//! one test, because its functions share the port the test watches.

#![forbid(unsafe_code)]

// The trial that reads the accessible tree, in a file of its own beside this one.
#[path = "slow/accessibility.rs"]
pub mod accessibility;

use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use libtest_mimic::{Arguments, Failed, Trial};

const WINDOW: &str = env!("CARGO_BIN_EXE_zganda");
const TEST_QML: &str = env!("CARGO_BIN_EXE_zganda-test-qml");
const TEST_STARTUP: &str = env!("CARGO_BIN_EXE_zganda-test-startup");

/// The QML test files, relative to the crate's directory.
const QML_DIR: &str = "tests/qml";

/// The QML test files whose functions hold the event loop to a time budget. A budget describes
/// the shipped program, so their functions run under the release build of `zganda-test-qml`,
/// whose path `just test-slow` gives in [`RELEASE_TEST_QML`].
const TIMED_STEMS: [&str; 1] = ["tst_million"];

/// The variable naming the release build of `zganda-test-qml`.
const RELEASE_TEST_QML: &str = "ZGANDA_TEST_QML_RELEASE";

/// The QML test file run whole by `the_engine_has_no_network`.
const NETWORK_STEM: &str = "tst_network";

/// The first part of every QML test's name: `qml::<file stem>::<TestCase name>::<function>`.
const QML_PREFIX: &str = "qml::";

/// The last part of the name of the test that fails when a file's functions cannot be listed:
/// `qml::<file stem>::listing`. It holds no `::`, so it cannot be a `<TestCase>::<function>`.
const LISTING: &str = "listing";

/// How long the engine is watched for a connection: the time `tst_network.qml` gives each
/// request to fail.
const NETWORK_WATCH: Duration = Duration::from_secs(2);

/// How long the program is given to stop when it cannot open its store. It stops before Qt starts,
/// so a program still running after this has opened a window instead.
const STOP_WATCH: Duration = Duration::from_secs(10);

/// How long `zganda-test-qml -functions` is given to list one file's functions. Listing starts
/// Qt and compiles the file without running it, which takes well under a second; a program still
/// running after this is stuck, and the listing has failed.
const LIST_WATCH: Duration = Duration::from_secs(30);

fn main() -> ExitCode {
    let mut arguments = Arguments::from_args();
    // Qt's application object belongs to the thread that created it, and only one exists at a
    // time: with one thread, libtest-mimic runs every test on the main thread, one after another.
    arguments.test_threads = Some(1);
    let mut trials = vec![
        Trial::test("the_engine_has_no_network", the_engine_has_no_network),
        Trial::test(
            "refuses_to_start_without_breeze",
            refuses_to_start_without_breeze,
        ),
        Trial::test(
            "stops_when_the_store_cannot_be_opened",
            stops_when_the_store_cannot_be_opened,
        ),
    ];
    trials.extend(accessibility::trials());
    trials.extend(qml_trials(&arguments));
    libtest_mimic::run(&arguments, trials).exit_code()
}

/// The QML tests the arguments can select. nextest runs each test as `--exact <name>`; such a
/// run builds the one test from its name, so that Qt is not started a second time to list.
fn qml_trials(arguments: &Arguments) -> Vec<Trial> {
    // No QML test is ignored, so a run of the ignored tests alone needs none of them.
    if arguments.ignored {
        return Vec::new();
    }
    match (arguments.exact, arguments.filter.as_deref()) {
        (true, Some(name)) => named_trial(name).into_iter().collect(),
        _ => listed_trials(),
    }
}

/// The QML test of the given name, or none when the name does not start with `qml::`. A
/// `qml::` name always gives a test of that exact name: one that built nothing would let the
/// run select no test and pass.
fn named_trial(name: &str) -> Option<Trial> {
    let rest = name.strip_prefix(QML_PREFIX)?;
    Some(match rest.split_once("::") {
        None if rest == LISTING => directory_listing_trial(None),
        Some((stem, LISTING)) => listing_trial(stem, None),
        Some((stem, function)) if function.contains("::") => function_trial(stem, function),
        None | Some(_) => {
            let message = format!(
                "{name} is not the name of a QML test: expected \
                 {QML_PREFIX}<file stem>::<TestCase name>::<function>"
            );
            Trial::test(name, move || Err(message.into()))
        }
    })
}

/// The test that stands for the QML test files when they could not be found while the tests were
/// listed. It always fails, because none of their functions was given a test of its own, even
/// when the files can be found by the time it runs. `failure` is the listing's message when this
/// process listed; otherwise the files are looked for again, to say what happens now.
fn directory_listing_trial(failure: Option<String>) -> Trial {
    Trial::test(format!("{QML_PREFIX}{LISTING}"), move || {
        let why = failure.unwrap_or_else(|| {
            qml_stems().map_or_else(
                |failed| failed.message().unwrap_or_default().to_owned(),
                |_| {
                    "the files were found when this test ran, so the failure did not repeat"
                        .to_owned()
                },
            )
        });
        Err(format!(
            "the QML test files could not be found when the tests were listed, so none of \
             their functions ran: {why}"
        )
        .into())
    })
}

/// One test per function of every QML test file but `tst_network.qml`. A file whose functions
/// cannot be listed gives one failing test in their place, so that the failure is not a run of
/// no tests; so does a QML directory with no file to list.
fn listed_trials() -> Vec<Trial> {
    let stems = match qml_stems() {
        Ok(stems) => stems,
        Err(failed) => return vec![directory_listing_trial(failed.message().map(str::to_owned))],
    };
    stems
        .iter()
        .flat_map(|stem| {
            functions(stem).map_or_else(
                |failed| vec![listing_trial(stem, failed.message().map(str::to_owned))],
                |functions| {
                    functions
                        .iter()
                        .map(|function| function_trial(stem, function))
                        .collect()
                },
            )
        })
        .collect()
}

/// The stems of the `tst_*.qml` files in the QML directory but `tst_network.qml`, sorted.
fn qml_stems() -> Result<Vec<String>, Failed> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(QML_DIR);
    let mut stems = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let file_name = entry?.file_name();
        let stem = file_name
            .to_str()
            .and_then(|name| name.strip_suffix(".qml"))
            .filter(|stem| stem.starts_with("tst_") && *stem != NETWORK_STEM);
        if let Some(found) = stem {
            stems.push(found.to_owned());
        }
    }
    stems.sort();
    if stems.is_empty() {
        return Err(format!("{} holds no tst_*.qml file to list", dir.display()).into());
    }
    Ok(stems)
}

/// A program of this crate, on the `offscreen` platform, run from the crate's directory so that
/// `-input tests/qml/…` resolves.
///
/// Its time zone is fixed, away from UTC and without daylight saving: a test that a date is shown
/// in local time would pass for a date left in UTC on a machine whose zone is UTC.
fn program(path: &str) -> Command {
    let mut command = Command::new(path);
    let _: &mut Command = command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("TZ", "Asia/Kolkata");
    command
}

/// The path of a QML test file, relative to the crate's directory.
fn qml_file(stem: &str) -> String {
    format!("{QML_DIR}/{stem}.qml")
}

/// Both streams of a finished program, for a failure's message.
fn streams(output: &Output) -> String {
    format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Fails with `message` and both streams of `output` unless `holds`.
fn ensure(holds: bool, message: &str, output: &Output) -> Result<(), Failed> {
    if holds {
        Ok(())
    } else {
        Err(format!("{message}\n{}", streams(output)).into())
    }
}

/// Waits for `child` to finish, for at most `limit`, and kills it if it has not. Returns its
/// output and whether it was still running. Both streams must be piped; they are read only after
/// the end, which suits a program that writes less than a pipe holds.
fn finish_within(mut child: Child, limit: Duration) -> Result<(Output, bool), Failed> {
    let began = Instant::now();
    while child.try_wait()?.is_none() && began.elapsed() < limit {
        thread::sleep(Duration::from_millis(50));
    }
    let still_running = child.try_wait()?.is_none();
    if still_running {
        child.kill()?;
    }
    Ok((child.wait_with_output()?, still_running))
}

/// The `<TestCase name>::<function>` names that `-functions` lists for a file. Qt Quick Test
/// prints one `Name::function()` line on stderr for each, and nothing on stdout. A program that
/// fails, runs too long, or lists nothing, is a failure, because every test file has at least
/// one function. Nothing else bounds this call: the test runner limits how long a test runs, not
/// how long the tests take to list.
fn functions(stem: &str) -> Result<Vec<String>, Failed> {
    let child = program(TEST_QML)
        .args(["-functions", "-input", &qml_file(stem)])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (output, still_running) = finish_within(child, LIST_WATCH)?;
    ensure(
        !still_running,
        &format!(
            "zganda-test-qml -functions still ran on {} after {} s",
            qml_file(stem),
            LIST_WATCH.as_secs()
        ),
        &output,
    )?;
    ensure(
        output.status.success(),
        &format!("zganda-test-qml -functions failed on {}", qml_file(stem)),
        &output,
    )?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let listed: Vec<String> = stderr
        .lines()
        .filter_map(|line| line.trim().strip_suffix("()"))
        .filter(|name| name.contains("::") && !name.contains(char::is_whitespace))
        .map(str::to_owned)
        .collect();
    ensure(
        !listed.is_empty(),
        &format!(
            "zganda-test-qml -functions listed no function in {}",
            qml_file(stem)
        ),
        &output,
    )?;
    Ok(listed)
}

/// The test that stands for a file whose functions could not be listed while the tests were
/// listed. It always fails, because none of those functions was given a test of its own, even
/// when a listing at the time it runs works: a failure that does not repeat, such as a crash or
/// a timeout, still left them unrun. `failure` is the listing's message when this process
/// listed; otherwise the functions are listed again, to say what happens now.
fn listing_trial(stem: &str, failure: Option<String>) -> Trial {
    let owned = stem.to_owned();
    Trial::test(format!("{QML_PREFIX}{stem}::{LISTING}"), move || {
        let file = qml_file(&owned);
        let why = failure.unwrap_or_else(|| {
            functions(&owned).map_or_else(
                |failed| failed.message().unwrap_or_default().to_owned(),
                |_| "a listing when this test ran worked, so the failure did not repeat".to_owned(),
            )
        });
        Err(format!(
            "the functions of {file} could not be listed when the tests were listed, so none of \
             them ran: {why}"
        )
        .into())
    })
}

/// The test that runs one function of a QML test file; Qt Quick Test exits with the number of
/// functions that failed.
fn function_trial(stem: &str, function: &str) -> Trial {
    let file = qml_file(stem);
    let selected = function.to_owned();
    let timed = TIMED_STEMS.contains(&stem);
    Trial::test(format!("{QML_PREFIX}{stem}::{function}"), move || {
        let test_qml = if timed {
            let named = std::env::var(RELEASE_TEST_QML)
                .ok()
                .filter(|path| !path.is_empty());
            named.ok_or_else(|| {
                format!(
                    "{file} holds the loop to a time budget, so it runs under the release build \
                     of zganda-test-qml, named by {RELEASE_TEST_QML}; `just test-slow` builds it \
                     and sets the variable"
                )
            })?
        } else {
            TEST_QML.to_owned()
        };
        let output = program(&test_qml)
            .args(["-input", &file, &selected])
            .output()?;
        ensure(
            output.status.code() == Some(0_i32),
            &format!("{selected} in {file} failed"),
            &output,
        )
    })
}

fn the_engine_has_no_network() -> Result<(), Failed> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let child = program(TEST_QML)
        .args(["-input", &qml_file(NETWORK_STEM)])
        .env("ZGANDA_TEST_PORT", port.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // The listener is watched for the watch period from the program's start, then once more
    // after it ends: a connection the kernel completed stays queued until accepted.
    let began = Instant::now();
    let mut connections = 0_u32;
    let mut failures = Vec::new();
    let mut watch = || match listener.accept() {
        Ok(_connection) => connections = connections.saturating_add(1),
        Err(error) if error.kind() == ErrorKind::WouldBlock => {}
        Err(error) => failures.push(error.to_string()),
    };
    while began.elapsed() < NETWORK_WATCH {
        watch();
        thread::sleep(Duration::from_millis(20));
    }
    let output = child.wait_with_output()?;
    watch();
    ensure(
        failures.is_empty(),
        &format!("the listener failed: {}", failures.join("; ")),
        &output,
    )?;
    ensure(
        connections == 0,
        &format!("the engine connected {connections} times"),
        &output,
    )?;
    ensure(
        output.status.code() == Some(0_i32),
        "tst_network.qml failed",
        &output,
    )
}

fn refuses_to_start_without_breeze() -> Result<(), Failed> {
    let home = home_directory()?;
    let output = at_home(&mut program(TEST_STARTUP), home.path()).output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    ensure(
        output.status.code() == Some(1_i32),
        "the program did not exit with 1",
        &output,
    )?;
    ensure(
        stderr.contains("the Breeze style is not in force"),
        "stderr does not say that the Breeze style is not in force",
        &output,
    )?;
    // The refusal comes once the runtime is up, which then stops as it always does, so the log
    // holds both ends of the run.
    let log = fs::read_to_string(data_home(home.path()).join("zganda/log/zganda.log"))?;
    let said: Vec<&str> = log
        .lines()
        .filter_map(|line| line.split_once(' ').map(|(_time, said)| said))
        .collect();
    let started = format!(
        "INFO zganda_shell started version={}",
        env!("CARGO_PKG_VERSION")
    );
    ensure(
        said == [started.as_str(), "INFO zganda_shell stopped"],
        &format!("the log does not hold the start and the stop: {said:?}"),
        &output,
    )
}

/// A program that cannot open its store says why in one line and ends, and opens no window.
fn stops_when_the_store_cannot_be_opened() -> Result<(), Failed> {
    let home = home_directory()?;
    let data = data_home(home.path());
    fs::create_dir_all(&data)?;
    fs::write(data.join("zganda"), "a file where the directory belongs")?;
    let child = at_home(&mut program(WINDOW), home.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (output, still_running) = finish_within(child, STOP_WATCH)?;
    ensure(
        !still_running,
        &format!("the program still ran after {} s", STOP_WATCH.as_secs()),
        &output,
    )?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    ensure(
        output.status.code() == Some(1_i32),
        "the program did not exit with 1",
        &output,
    )?;
    ensure(
        stderr.lines().count() == 1,
        "stderr is not one line",
        &output,
    )?;
    ensure(
        stderr.starts_with("zganda: the store could not be opened"),
        "stderr does not say that the store could not be opened",
        &output,
    )?;
    home.close()?;
    Ok(())
}

/// A directory to stand for the user's home, removed when it is dropped.
fn home_directory() -> Result<tempfile::TempDir, Failed> {
    Ok(tempfile::Builder::new()
        .prefix("zganda-shell-slow-")
        .tempdir()?)
}

/// The user's data directory under `home`: where macOS has it, and where [`at_home`] tells Linux to
/// look.
fn data_home(home: &Path) -> PathBuf {
    home.join("Library/Application Support")
}

/// Has `command` keep its data under `home`, so that no test touches the data of whoever runs it.
fn at_home<'command>(command: &'command mut Command, home: &Path) -> &'command mut Command {
    command
        .env("HOME", home)
        .env("XDG_DATA_HOME", data_home(home))
}
