// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The slow group's tests of the window: each Qt Quick Test function as a test of its own, the
//! engine's refusal of the network, the start-up check, the window of a start-up that failed,
//! and the window's accessible tree. Each but the last runs a program of this crate on Qt's
//! `offscreen` platform, and the last loads the window in this process, on the same platform.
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

/// How long a program that could not start is watched. One that showed no window has ended by then.
const WINDOW_WATCH: Duration = Duration::from_secs(2);

/// How long a program is given to write a line of its log.
const LOG_WATCH: Duration = Duration::from_secs(10);

/// The variables that choose the language a program shows, and their values.
type Environment = [(&'static str, &'static str); 2];

/// The environment of each QML function: that of the first row whose text starts its name, written
/// `<file stem>::<TestCase name>::<function>`. The last row is for every other program too.
const ENVIRONMENTS: [(&str, Environment); 3] = [
    (
        "tst_platform::Platform::test_persian_",
        [("LANGUAGE", "fa"), ("LANG", "en_US.UTF-8")],
    ),
    (
        "tst_frame::Frame::test_a_right_to_left_",
        [("LANGUAGE", "fa"), ("LANG", "en_US.UTF-8")],
    ),
    ("", [("LANGUAGE", "en_US"), ("LANG", "en_US.UTF-8")]),
];

/// A SQLite file of another program: a header that gives its application id as 1, and the page of a
/// schema with no table.
fn foreign_database() -> Vec<u8> {
    const PAGE: usize = 512;
    let parts: [(usize, &[u8]); 8] = [
        (0, b"SQLite format 3\0"),
        // The page size, the two format versions, no reserved bytes, and three fixed fractions.
        (16, &[2, 0, 1, 1, 0, 64, 32, 32]),
        // The change counter and the number of pages.
        (24, &[0, 0, 0, 1, 0, 0, 0, 1]),
        // The schema's format, and UTF-8.
        (44, &[0, 0, 0, 4]),
        (56, &[0, 0, 0, 1]),
        // The application id.
        (68, &[0, 0, 0, 1]),
        // The change counter the number of pages is valid for.
        (92, &[0, 0, 0, 1]),
        // An empty leaf of a table, whose content starts at the end of the page.
        (100, &[13, 0, 0, 0, 0, 2, 0, 0]),
    ];
    let mut file = vec![0_u8; PAGE];
    for (offset, bytes) in parts {
        for (at, byte) in file.iter_mut().skip(offset).zip(bytes) {
            *at = *byte;
        }
    }
    file
}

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
            "shows_a_window_when_the_store_cannot_be_opened",
            shows_a_window_when_the_store_cannot_be_opened,
        ),
        Trial::test(
            "a_second_instance_says_so_and_leaves_the_log",
            a_second_instance_says_so_and_leaves_the_log,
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
///
/// It keeps its data and its settings under `home`, so that no test touches those of whoever runs
/// it, and its words are English whatever that user's language is.
fn program(path: &str, home: &Path) -> Command {
    let mut command = Command::new(path);
    let _: &mut Command = command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("TZ", "Asia/Kolkata")
        .env("HOME", home)
        .env("XDG_DATA_HOME", data_home(home))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .envs(environment_of(""))
        // Qt reads each of these before `LANG`.
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LC_TIME");
    command
}

/// The environment of the QML function `name`, as [`ENVIRONMENTS`] gives it.
fn environment_of(name: &str) -> Environment {
    ENVIRONMENTS
        .into_iter()
        .find_map(|(start, environment)| name.starts_with(start).then_some(environment))
        .expect("the last row is for every name")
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
    let home = home_directory()?;
    let child = program(TEST_QML, home.path())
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
    let name = format!("{stem}::{function}");
    Trial::test(format!("{QML_PREFIX}{name}"), move || {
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
        let home = home_directory()?;
        let output = program(&test_qml, home.path())
            .envs(environment_of(&name))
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
    let home = home_directory()?;
    let child = program(TEST_QML, home.path())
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
    let output = program(TEST_STARTUP, home.path()).output()?;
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
    let log = fs::read_to_string(log_of(home.path()))?;
    let said = said_in(&log);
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

/// A program whose data is not its own stays open on a window, and says why once: in its log, and
/// in the same words on standard error.
fn shows_a_window_when_the_store_cannot_be_opened() -> Result<(), Failed> {
    let home = home_directory()?;
    let data = data_home(home.path()).join("zganda");
    fs::create_dir_all(&data)?;
    fs::write(data.join("zganda.sqlite3"), foreign_database())?;
    let child = program(WINDOW, home.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (output, still_running) = finish_within(child, WINDOW_WATCH)?;
    ensure(still_running, "the program ended by itself", &output)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let ours: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("zganda") || line.contains("qrc:"))
        .collect();
    ensure(
        ours == ["zganda: start failed code=DataNotUsable"],
        "stderr holds another line of the program's than the logged one",
        &output,
    )?;
    let log = fs::read_to_string(log_of(home.path()))?;
    ensure(
        said_in(&log) == ["ERROR zganda_shell start failed code=DataNotUsable"],
        &format!("the log does not hold the failure alone:\n{log}"),
        &output,
    )
}

/// A program started beside another on the same data says so in the log they share, and swaps
/// neither of its files, even when the one in use is past the size at which its owner would.
fn a_second_instance_says_so_and_leaves_the_log() -> Result<(), Failed> {
    const OLDER: &str = "the older file\n";
    let home = home_directory()?;
    let log = log_of(home.path());
    let older = log.with_extension("log.1");
    let _first = Running(
        program(WINDOW, home.path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    until_logged(&log, "started")?;
    fs::write(&older, OLDER)?;
    let filler = format!("{}\n", "x".repeat(2 << 20));
    fs::write(&log, &filler)?;

    let _second = Running(
        program(WINDOW, home.path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    until_logged(&log, "start failed")?;
    let text = fs::read_to_string(&log)?;
    let added = text
        .strip_prefix(&filler)
        .ok_or("the second program did not leave the log as it was")?;
    if said_in(added) != ["ERROR zganda_shell start failed code=AlreadyRunning"] {
        return Err(format!("the second program logged something else:\n{added}").into());
    }
    if fs::read_to_string(&older)? != OLDER {
        return Err("the second program swapped the log's files".into());
    }
    Ok(())
}

/// A program that is ended when the value goes, whatever the test found.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // It may have ended by itself, and then there is nothing to end.
        self.0.kill().unwrap_or_default();
        drop(self.0.wait());
    }
}

/// Waits until the log at `path` holds `text`, for at most [`LOG_WATCH`].
fn until_logged(path: &Path, text: &str) -> Result<(), Failed> {
    let began = Instant::now();
    while began.elapsed() < LOG_WATCH {
        // The file is not there before the program makes it.
        if fs::read_to_string(path).is_ok_and(|log| log.contains(text)) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err(format!("the log did not hold {text:?} in {} s", LOG_WATCH.as_secs()).into())
}

/// The program's log file under `home`.
fn log_of(home: &Path) -> PathBuf {
    data_home(home).join("zganda/log/zganda.log")
}

/// The lines of `log` without their times.
fn said_in(log: &str) -> Vec<&str> {
    log.lines()
        .filter_map(|line| line.split_once(' ').map(|(_time, said)| said))
        .collect()
}

/// A directory to stand for the user's home, removed when it is dropped.
fn home_directory() -> Result<tempfile::TempDir, Failed> {
    Ok(tempfile::Builder::new()
        .prefix("zganda-shell-slow-")
        .tempdir()?)
}

/// The user's data directory under `home`: where macOS has it, and where [`program`] tells Linux to
/// look.
fn data_home(home: &Path) -> PathBuf {
    home.join("Library/Application Support")
}
