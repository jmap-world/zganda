// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The log file, and the events the runtime writes. A test that installs a subscriber installs it
//! for its whole process, as the program does; nextest gives each test a process of its own.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};

use jiff::Timestamp;
use tracing::field::{Field, Visit};
use tracing::{Event as Logged, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};
use tracing_subscriber::registry::Registry;
use zganda_app::{Event, Phase, RequestFailure, WindowId};
use zganda_domain::mailbox_role::KnownRole;
use zganda_domain::private::Private;
use zganda_domain::server_ref::ServerRef;
use zganda_runtime::log::{self, Log, ROTATE_BYTES};
use zganda_runtime::testing::{AssignList, Batch, Store, bounds};

use crate::recorder::BOUND;
use crate::support::{Contents, filled, put_account, put_inbox, running, stop, temp_dir, toggle};

/// The bound the tests of the swap give each file.
const SMALL: u64 = 1024;

/// The size of a page of the store's database file.
const PAGE: usize = 4096;

/// Makes `layer` the process's subscriber.
fn install(layer: impl Layer<Registry> + Send + Sync) {
    tracing::subscriber::set_global_default(Registry::default().with(layer)).unwrap();
}

/// The current file and the older one of the log of `data`.
fn files(data: &Path) -> (PathBuf, PathBuf) {
    let directory = log::directory(data);
    (directory.join("zganda.log"), directory.join("zganda.log.1"))
}

/// The names in `directory`, sorted.
fn names(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Writes `count` lines, each with its number.
fn write_lines(count: u32) {
    for number in 0..count {
        tracing::info!(number, "a line");
    }
}

/// The numbers of the lines in `file`, each of which is whole.
fn numbers(file: &Path) -> Vec<u32> {
    let text = fs::read_to_string(file).unwrap();
    assert!(text.is_empty() || text.ends_with('\n'), "{text}");
    text.lines()
        .map(|line| {
            let (said, number) = line.rsplit_once(" a line number=").unwrap();
            assert!(said.ends_with(" INFO integration::log"), "{line}");
            number.parse().unwrap()
        })
        .collect()
}

#[test]
fn a_line_holds_time_level_target_message_and_fields() {
    let data = temp_dir();
    install(log::open(data.path()).unwrap().layer());
    let before = Timestamp::now();
    tracing::debug!("below the level that is written");
    tracing::warn!(
        code = "ListUnreadable",
        view = 7_u64,
        none = None::<u64>,
        "view failed"
    );
    let after = Timestamp::now();

    let (current, _older) = files(data.path());
    let text = fs::read_to_string(current).unwrap();
    let (time, rest) = text.split_once(' ').unwrap();
    assert_eq!(
        rest,
        "WARN integration::log view failed code=ListUnreadable view=7\n"
    );
    assert_eq!(time.len(), "2027-01-02T03:04:05.678Z".len(), "{time}");
    assert!(time.ends_with('Z'), "{time}");
    let written: Timestamp = time.parse().unwrap();
    // The time written is cut to the millisecond.
    assert!(
        before.as_millisecond() <= written.as_millisecond() && written <= after,
        "{before} {written} {after}"
    );
}

#[test]
fn a_private_value_prints_as_private() {
    let data = temp_dir();
    install(log::open(data.path()).unwrap().layer());
    tracing::warn!(value = ?Private::new("the secret"), "a private value");
    let text = fs::read_to_string(files(data.path()).0).unwrap();
    assert!(
        text.ends_with(" a private value value=<private>\n"),
        "{text}"
    );
    assert!(!text.contains("the secret"), "{text}");
}

#[cfg(unix)]
#[test]
fn both_files_are_the_users_alone() {
    use std::os::unix::fs::PermissionsExt as _;

    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let temporary = temp_dir();
    let data = temporary.path().join("zganda");
    let opened = log::open_with_bound(&data, SMALL).unwrap();
    let (current, older) = files(&data);
    assert_eq!(mode(&data), 0o700, "the data directory");
    assert_eq!(mode(&log::directory(&data)), 0o700, "the log's directory");
    assert_eq!(mode(&current), 0o600, "the file once created");

    install(opened.layer());
    opened.rotate();
    write_lines(20);
    assert_eq!(mode(&current), 0o600, "the new file");
    assert_eq!(mode(&older), 0o600, "the older file");
}

#[test]
fn the_two_files_never_pass_twice_the_bound() {
    let data = temp_dir();
    let opened = log::open_with_bound(data.path(), SMALL).unwrap();
    install(opened.layer());
    opened.rotate();
    write_lines(1_000);

    let directory = log::directory(data.path());
    assert_eq!(names(&directory), ["zganda.log", "zganda.log.1"]);
    let (current, older) = files(data.path());
    for file in [&current, &older] {
        assert!(fs::metadata(file).unwrap().len() <= SMALL, "{file:?}");
    }
    let mut kept = numbers(&older);
    kept.extend(numbers(&current));
    let first = kept[0];
    assert!(first < 990, "both files hold lines: {kept:?}");
    assert_eq!(
        kept,
        (first..1_000).collect::<Vec<_>>(),
        "the last lines, in order, and none lost between the files"
    );
}

#[test]
fn nothing_rotates_before_the_word() {
    let data = temp_dir();
    let opened = log::open_with_bound(data.path(), SMALL).unwrap();
    install(opened.layer());
    write_lines(1_000);
    let (current, _older) = files(data.path());
    assert_eq!(names(&log::directory(data.path())), ["zganda.log"]);
    assert_eq!(numbers(&current), (0..1_000).collect::<Vec<_>>());

    // The lines written before count once the files may be swapped.
    opened.rotate();
    write_lines(1);
    assert_eq!(numbers(&current), [0]);
}

#[test]
fn lines_of_several_threads_stay_whole() {
    let data = temp_dir();
    let opened = log::open_with_bound(data.path(), SMALL).unwrap();
    install(opened.layer());
    opened.rotate();
    std::thread::scope(|scope| {
        for _ in 0..4_u8 {
            drop(scope.spawn(|| write_lines(200)));
        }
    });
    let (current, older) = files(data.path());
    for file in [&current, &older] {
        assert!(!numbers(file).is_empty(), "{file:?}");
        assert!(fs::metadata(file).unwrap().len() <= SMALL, "{file:?}");
    }
}

/// A second program that finds the data in use appends to the same file.
#[test]
fn opening_again_keeps_what_is_there() {
    let data = temp_dir();
    let first = log::open(data.path()).unwrap();
    install(first.layer());
    write_lines(3);
    let _second: Log = log::open(data.path()).unwrap();
    assert_eq!(numbers(&files(data.path()).0), [0, 1, 2]);
    assert_eq!(ROTATE_BYTES, 1024 * 1024);
}

#[test]
fn a_directory_that_cannot_be_made_gives_no_log_data() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert!(log::open(file.path()).is_none(), "the data is a file");

    let data = temp_dir();
    fs::write(log::directory(data.path()), b"").unwrap();
    assert!(log::open(data.path()).is_none(), "the directory is a file");

    let taken = temp_dir();
    fs::create_dir_all(files(taken.path()).0).unwrap();
    assert!(log::open(taken.path()).is_none(), "the file is a directory");
}

#[cfg(unix)]
#[test]
fn a_data_directory_that_cannot_be_written_gives_no_log() {
    use std::os::unix::fs::PermissionsExt as _;

    let data = temp_dir();
    fs::set_permissions(data.path(), fs::Permissions::from_mode(0o500)).unwrap();
    // The administrator may write everywhere, and then the log opens.
    if fs::write(data.path().join("probe"), b"").is_err() {
        assert!(log::open(data.path()).is_none());
    }
    fs::set_permissions(data.path(), fs::Permissions::from_mode(0o700)).unwrap();
}

/// The user can open the log's folder and change what is in it while the program runs. Whatever
/// is there, nothing panics, both files keep their bound, no other name is touched and the newest
/// lines are kept.
#[test]
fn what_is_done_to_the_folder_loses_no_new_line() {
    type Change = fn(&Path, &Path);
    let table: [(&str, Change, &[&str]); 4] = [
        (
            "the older file is deleted",
            |_current, older| fs::remove_file(older).unwrap(),
            &["zganda.log", "zganda.log.1"],
        ),
        (
            "the current file is deleted",
            |current, _older| fs::remove_file(current).unwrap(),
            &["zganda.log", "zganda.log.1"],
        ),
        (
            "files with other names are added",
            |current, _older| {
                for name in ["zganda.log.01", "zganda.log.1.gz", "zganda.log.2"] {
                    fs::write(current.with_file_name(name), name).unwrap();
                }
            },
            &[
                "zganda.log",
                "zganda.log.01",
                "zganda.log.1",
                "zganda.log.1.gz",
                "zganda.log.2",
            ],
        ),
        // The file cannot be renamed, so it is emptied in its place.
        (
            "a directory has the older file's name",
            |_current, older| {
                fs::remove_file(older).unwrap();
                fs::create_dir_all(older).unwrap();
            },
            &["zganda.log", "zganda.log.1"],
        ),
    ];
    for (what, change, left) in table {
        let data = temp_dir();
        let opened = log::open_with_bound(data.path(), SMALL).unwrap();
        let (current, older) = files(data.path());
        let subscriber = Registry::default().with(opened.layer());
        tracing::subscriber::with_default(subscriber, || {
            opened.rotate();
            write_lines(30);
            assert!(older.is_file(), "{what}");
            change(&current, &older);
            write_lines(100);
        });
        assert_eq!(names(&log::directory(data.path())), left, "{what}");
        let mut kept = Vec::new();
        for file in [&older, &current] {
            if file.is_file() {
                assert!(fs::metadata(file).unwrap().len() <= SMALL, "{what}");
                kept.extend(numbers(file));
            }
        }
        let first = kept[0];
        assert!(first < 99, "{what}: several lines are kept");
        assert_eq!(kept, (first..100).collect::<Vec<_>>(), "{what}");
        for name in ["zganda.log.01", "zganda.log.1.gz", "zganda.log.2"] {
            if left.contains(&name) {
                let text = fs::read_to_string(current.with_file_name(name)).unwrap();
                assert_eq!(text, name, "{what}: it is as it was");
            }
        }
    }
}

#[test]
fn a_folder_that_is_deleted_stops_nothing() {
    let data = temp_dir();
    let opened = log::open_with_bound(data.path(), SMALL).unwrap();
    install(opened.layer());
    opened.rotate();
    write_lines(30);
    fs::remove_dir_all(log::directory(data.path())).unwrap();
    write_lines(100);
    assert!(!log::directory(data.path()).exists());
}

#[test]
fn a_line_break_in_a_value_or_the_message_is_escaped() {
    let data = temp_dir();
    install(log::open(data.path()).unwrap().layer());
    let forged = "a\nforged\r\u{1b}[2J\u{85}line";
    let escaped = "a\\nforged\\r\\u{1b}[2J\\u{85}line";
    tracing::info!(text = forged, "a text field");
    tracing::info!(shown = %forged, "a shown field");
    tracing::info!("{forged}");
    let text = fs::read_to_string(files(data.path()).0).unwrap();
    let said: Vec<&str> = text
        .lines()
        .map(|line| {
            line.split_once("integration::log ")
                .expect("a whole line")
                .1
        })
        .collect();
    assert_eq!(
        said,
        [
            format!("a text field text={escaped}"),
            format!("a shown field shown={escaped}"),
            escaped.to_owned(),
        ]
    );
}

/// A write that fails on a full disk can leave the beginning of a line.
#[test]
fn a_line_after_one_cut_short_is_whole() {
    let data = temp_dir();
    let opened = log::open_with_bound(data.path(), SMALL).unwrap();
    install(opened.layer());
    let (current, _older) = files(data.path());
    fs::write(&current, "2027-01-02T03:0").unwrap();
    write_lines(2);
    let text = fs::read_to_string(&current).unwrap();
    let (cut, rest) = text.split_once('\n').unwrap();
    assert_eq!(cut, "2027-01-02T03:0");
    assert_eq!(rest.lines().count(), 2, "{text}");
    assert!(
        rest.lines()
            .all(|line| line.contains(" INFO integration::log a line number=")),
        "{text}"
    );
    assert!(!text.contains("\n\n"), "{text}");
}

/// Every write to `/dev/full` fails as one to a full disk does.
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_stops_nothing_and_the_next_line_is_whole() {
    let data = temp_dir();
    let opened = log::open(data.path()).unwrap();
    install(opened.layer());
    opened.rotate();
    let (current, _older) = files(data.path());
    fs::remove_file(&current).unwrap();
    std::os::unix::fs::symlink("/dev/full", &current).unwrap();
    assert!(
        fs::write(&current, b"x").is_err(),
        "the device refuses a write"
    );
    write_lines(3);
    fs::remove_file(&current).unwrap();
    write_lines(1);
    assert_eq!(numbers(&current), [0]);
}

/// An event as the recording layer saw it.
#[derive(Debug)]
struct Seen {
    level: Level,
    message: String,
    fields: BTreeMap<&'static str, String>,
}

impl Seen {
    /// The names of the fields that hold a value.
    fn names(&self) -> Vec<&'static str> {
        self.fields.keys().copied().collect()
    }
}

impl Visit for Seen {
    fn record_str(&mut self, field: &Field, value: &str) {
        assert!(
            self.fields.insert(field.name(), value.to_owned()).is_none(),
            "one value for each field"
        );
    }

    fn record_debug(&mut self, field: &Field, value: &dyn core::fmt::Debug) {
        let text = format!("{value:?}");
        if field.name() == "message" {
            self.message = text;
        } else {
            self.record_str(field, &text);
        }
    }
}

/// A layer that sends each event to the test.
struct Recording(Sender<Seen>);

impl<S: Subscriber> Layer<S> for Recording {
    fn on_event(&self, event: &Logged<'_>, _context: Context<'_, S>) {
        let mut seen = Seen {
            level: *event.metadata().level(),
            message: String::new(),
            fields: BTreeMap::new(),
        };
        event.record(&mut seen);
        drop(self.0.send(seen));
    }
}

/// Installs a recording layer and returns what it sees.
fn recorded() -> Receiver<Seen> {
    let (sender, seen) = mpsc::channel();
    install(Recording(sender));
    seen
}

/// Overwrites every page of the store's file in `directory` but the first that `damaged` names.
fn damage(directory: &Path, damaged: impl Fn(&[u8]) -> bool) {
    let path = directory.join("zganda.sqlite3");
    let mut bytes = fs::read(&path).unwrap();
    let pages: Vec<&mut [u8]> = bytes
        .chunks_mut(PAGE)
        .skip(1)
        .filter(|page| damaged(page))
        .collect();
    assert!(!pages.is_empty(), "a page is damaged");
    for page in pages {
        page.fill(0xFF);
    }
    fs::write(path, bytes).unwrap();
}

/// Checks that `seen` names a damaged database file: its class and SQLite's result code.
fn assert_corrupt(seen: &Seen) {
    assert_eq!(seen.fields["class"], "Corrupt", "{seen:?}");
    let code: i32 = seen.fields["sqlite"].parse().unwrap();
    assert_eq!(code & 0xFF_i32, 11_i32, "{seen:?}");
}

#[test]
fn a_failed_view_is_logged_once_with_its_code() {
    let directory = filled(500);
    let contents = Contents::read(directory.path());
    let archive = contents.mailbox(KnownRole::Archive);
    let mut in_inbox = contents.message_in(contents.mailbox(KnownRole::Inbox));
    let seen = recorded();
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let window = front.first_window();
    // A commit makes the views read from the file again what they held in memory.
    let seq = toggle(&handle.writer(), &mut [&mut in_inbox]);
    handle.settle(seq).unwrap();
    damage(directory.path(), |_page| true);
    handle.send(Event::MailboxSelected {
        window,
        mailbox: archive,
    });
    front.until("the failure", |heard| {
        heard.windows[&window]
            .selected
            .as_ref()
            .is_some_and(|chosen| chosen.messages.failure.is_some())
    });
    let failed = front.windows[&window].selected.clone().unwrap().messages;
    stop(runtime);

    let logged: Vec<Seen> = seen.try_iter().collect();
    let [only] = logged.as_slice() else {
        panic!("one fault is one event: {logged:?}");
    };
    assert_eq!(
        (only.level, only.message.as_str()),
        (Level::WARN, "view failed")
    );
    assert_eq!(only.names(), ["class", "code", "sqlite", "view"]);
    assert_eq!(only.fields["code"], "ListUnreadable");
    assert_eq!(only.fields["code"], failed.failure.unwrap().name());
    assert_eq!(only.fields["view"], failed.view.get().to_string());
    assert_corrupt(only);
}

#[test]
fn a_refused_opening_is_logged() {
    let directory = filled(20);
    let seen = recorded();
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let _: WindowId = front.first_window();
    // Each window has two views, so the last of these windows has none.
    let windows = bounds::VIEWS_OPEN_MOST.div_ceil(2).saturating_add(1);
    for _ in 1..windows {
        handle.send(Event::WindowRequested);
    }
    front.until("the windows", |heard| heard.opened == windows);
    let first = seen.recv_timeout(BOUND).expect("a refused opening");
    let second = seen.recv_timeout(BOUND).expect("the other refused opening");
    for refused in [&first, &second] {
        assert_eq!(
            (refused.level, refused.message.as_str()),
            (Level::WARN, "view not opened")
        );
        assert_eq!(refused.names(), ["code", "view"]);
        assert_eq!(refused.fields["code"], "TooManyViews");
    }
    let last = front.windows.values().next_back().unwrap();
    let views = [
        last.mailboxes.view,
        last.selected.as_ref().unwrap().messages.view,
    ];
    let named = [&first, &second].map(|refused| refused.fields["view"].clone());
    assert_eq!(named, views.map(|view| view.get().to_string()));
    stop(runtime);
    assert_eq!(seen.try_iter().count(), 0, "each refusal is logged once");
}

#[test]
fn a_failed_request_is_logged() {
    let directory = temp_dir();
    let (store, _opened) = Store::open(directory.path()).unwrap();
    let writer = store.writer();
    let account = writer.assign_account().unwrap();
    let references = AssignList::new(vec![ServerRef::from_bytes(b"inbox").unwrap()]).unwrap();
    let inbox = writer.assign(account, &references).unwrap()[0];
    let operations = vec![put_account(account), put_inbox(account, inbox)];
    drop(
        writer
            .commit(Batch::new(operations, Vec::new()).unwrap())
            .unwrap(),
    );
    store.close().unwrap();
    // The one page that holds the mailbox's name without its role is of the index that gives the
    // order of a list, which nothing reads before the core asks for the inbox.
    damage(directory.path(), |page| {
        let holds = |text: &[u8]| page.windows(text.len()).any(|part| part == text);
        holds(b"Inbox") && !holds(b"inbox")
    });

    let seen = recorded();
    let (runtime, mut front) = running(directory.path());
    front.until("the failure", |heard| {
        heard.phase == Phase::Failed(RequestFailure::Store)
    });
    stop(runtime);
    let logged: Vec<Seen> = seen.try_iter().collect();
    let [only] = logged.as_slice() else {
        panic!("one fault is one event: {logged:?}");
    };
    assert_eq!(
        (only.level, only.message.as_str()),
        (Level::WARN, "request failed")
    );
    assert_eq!(only.names(), ["class", "code", "sqlite"]);
    assert_eq!(only.fields["code"], "DataUnreadable");
    assert_corrupt(only);
}
