// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One written sequence of what a front end does, and the edges of it.

use std::collections::BTreeSet;
use std::sync::mpsc;
use std::thread;

use zganda_app::{
    Change, Event, Folder, Notice, Phase, Selected, ViewFailure, WindowChange, WindowId,
};
use zganda_domain::diff::ListDiff;
use zganda_domain::entity::{Mailbox, Message};
use zganda_domain::id::Id;
use zganda_domain::mailbox_role::KnownRole;
use zganda_domain::view::ViewDefinition;
use zganda_runtime::testing::{Batch, Operation};
use zganda_runtime::view::{ListSent, RowIds};

use crate::recorder::{BOUND, FolderAsked, Front, Kind, Offered};
use crate::support::{Contents, filled, running, stop, toggle, toggled};

/// The messages of the store: enough for every mailbox to hold some.
const MESSAGES: u64 = 500;

/// The view of `window`'s mailboxes and that of its selected mailbox's messages.
fn panes(front: &Front, window: WindowId) -> (Id<ViewDefinition>, Id<ViewDefinition>) {
    let shown = &front.windows[&window];
    let chosen = shown.selected.as_ref().expect("a mailbox is selected");
    (shown.mailboxes.view, chosen.messages.view)
}

/// The identifiers a mailbox list begins with, each with its row.
fn mailbox_rows(front: &Front, view: Id<ViewDefinition>) -> Vec<Id<Mailbox>> {
    let Offered::Mailboxes(sent) = front.item(view) else {
        panic!("a mailbox list is offered mailbox lists");
    };
    let ListDiff::Reset(reset) = sent.diff else {
        panic!("a view begins with a reset: {sent:?}");
    };
    assert_eq!(sent.rows.len(), reset.ids().len(), "a row for each mailbox");
    assert!(sent.rows.iter().all(|(_, row)| row.is_ok()));
    reset.ids().to_vec()
}

/// The identifiers a message list begins with.
fn message_ids(front: &Front, view: Id<ViewDefinition>) -> Vec<Id<Message>> {
    let Offered::Messages(ListSent::Diff(ListDiff::Reset(reset))) = front.item(view) else {
        panic!("a view begins with a reset");
    };
    reset.ids().to_vec()
}

/// Whether the one item is a change of rows.
fn is_changed(items: &[Offered]) -> bool {
    matches!(
        items,
        [Offered::Messages(ListSent::Diff(ListDiff::Changed(_)))]
    )
}

#[test]
fn the_written_sequence() {
    let directory = filled(MESSAGES);
    let contents = Contents::read(directory.path());
    let archive = contents.mailbox(KnownRole::Archive);
    let mut in_inbox = contents.message_in(contents.mailbox(KnownRole::Inbox));
    let mut in_archive = contents.message_in(archive);
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();

    // Starting ends in the ready phase and one window.
    let first = front.first_window();
    assert_eq!(front.phase, Phase::Ready);
    assert!(
        matches!(
            front.changes.as_slice(),
            [Change::Phase(Phase::Ready), Change::WindowOpened(_, _)]
        ),
        "{:?}",
        front.changes
    );

    // The window's two views send what they hold.
    let (mailboxes, inbox_messages) = panes(&front, first);
    assert_eq!(front.views[&mailboxes].0, Kind::Mailboxes);
    assert_eq!(front.views[&inbox_messages].0, Kind::Messages);
    let listed = mailbox_rows(&front, mailboxes);
    assert_eq!(
        listed.iter().collect::<BTreeSet<_>>(),
        contents.mailbox_ids().iter().collect::<BTreeSet<_>>()
    );
    let ids = message_ids(&front, inbox_messages);
    let asked: Vec<Id<Message>> = ids.iter().copied().take(3).collect();
    assert_eq!(asked.len(), 3, "the inbox holds several messages");
    handle
        .rows(inbox_messages, RowIds::new(asked.clone()).unwrap())
        .unwrap();
    let Offered::Messages(ListSent::Rows(rows)) = front.item(inbox_messages) else {
        panic!("the rows asked for");
    };
    assert_eq!(rows.iter().map(|(id, _)| *id).collect::<Vec<_>>(), asked);

    // A second window has views of its own.
    handle.send(Event::WindowRequested);
    front.until("the second window", |heard| heard.opened == 2);
    let second = *front.windows.keys().last().unwrap();
    assert_ne!(second, first);
    let (second_mailboxes, second_messages) = panes(&front, second);
    let four = BTreeSet::from([mailboxes, inbox_messages, second_mailboxes, second_messages]);
    assert_eq!(four.len(), 4);
    assert_eq!(mailbox_rows(&front, second_mailboxes), listed);
    assert_eq!(message_ids(&front, second_messages), ids);

    // Selecting another mailbox gives a new view, and the old one hears no more.
    assert!(listed.contains(&archive));
    handle.send(Event::MailboxSelected {
        window: first,
        mailbox: archive,
    });
    front.until("the selection", |heard| {
        panes(heard, first).1 != inbox_messages
    });
    let (_, archive_messages) = panes(&front, first);
    assert!(
        matches!(
            front.changes.last(),
            Some(Change::Window(window, WindowChange::Selected(Some(Selected { mailbox, messages: _ }))))
                if *window == first && *mailbox == archive
        ),
        "{:?}",
        front.changes
    );
    assert_eq!(front.views[&archive_messages].0, Kind::Messages);
    front.forget_offered();
    let seq = toggle(&handle.writer(), &mut [&mut in_inbox]);
    handle.settle(seq).unwrap();
    assert!(front.offered(inbox_messages).is_empty());
    assert!(front.let_go(inbox_messages), "the old view is closed");
    assert!(is_changed(&front.offered(second_messages)));
    front.forget_offered();

    // A commit reaches the one view it touches.
    let archived = toggle(&handle.writer(), &mut [&mut in_archive]);
    handle.settle(archived).unwrap();
    assert!(is_changed(&front.offered(archive_messages)));
    for view in front.views.keys().filter(|view| **view != archive_messages) {
        assert!(front.offered(*view).is_empty(), "{view:?}");
    }

    // A window closes.
    handle.send(Event::WindowClosed(second));
    front.until("the closed window", |heard| heard.closed == 1);
    assert_eq!(front.changes.last(), Some(&Change::WindowClosed(second)));

    stop(runtime);
}

/// The front end lets go of every outlet while commits keep the views sending.
#[test]
fn stop_with_the_front_end_gone() {
    let directory = filled(200);
    let contents = Contents::read(directory.path());
    let mut message = contents.message_in(contents.mailbox(KnownRole::Inbox));
    let (runtime, mut front) = running(directory.path());
    let _: WindowId = front.first_window();
    drop(front);
    let writer = runtime.handle().writer();
    let (begun, committing) = mpsc::channel();
    let committer = thread::spawn(move || {
        let mut next = move || {
            message = toggled(&message);
            let put = Operation::PutMessage(Box::new(message.clone()));
            Batch::new(vec![put], Vec::new()).unwrap()
        };
        assert!(writer.commit(next()).unwrap().seq.get() > 0);
        begun.send(()).unwrap();
        for _ in 1..200_u16 {
            // The store closes while this runs, and refuses what comes after.
            drop(writer.commit(next()));
        }
    });
    committing.recv_timeout(BOUND).expect("a first commit");
    stop(runtime);
    committer.join().unwrap();
}

#[test]
fn fifty_selections_in_a_row_end_on_the_last() {
    let directory = filled(MESSAGES);
    let contents = Contents::read(directory.path());
    let archive = contents.mailbox(KnownRole::Archive);
    let sent = contents.mailbox(KnownRole::Sent);
    let mut in_archive = contents.message_in(archive);
    let mut in_sent = contents.message_in(sent);
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let first = front.first_window();
    handle.send(Event::WindowRequested);
    front.until("the second window", |heard| heard.opened == 2);
    let (mailboxes, _) = panes(&front, first);
    let second = *front.windows.keys().last().unwrap();
    let (second_mailboxes, second_messages) = panes(&front, second);

    for mailbox in [archive, sent].into_iter().cycle().take(50) {
        handle.send(Event::MailboxSelected {
            window: first,
            mailbox,
        });
    }
    let selections = |heard: &Front| {
        heard
            .changes
            .iter()
            .filter(|change| matches!(change, Change::Window(_, WindowChange::Selected(_))))
            .count()
    };
    front.until("fifty selections", |heard| selections(heard) == 50);
    let chosen = front.windows[&first].selected.clone().unwrap();
    assert_eq!(chosen.mailbox, sent, "the fiftieth selection");
    let last = chosen.messages.view;

    let writer = handle.writer();
    let seq = toggle(&writer, &mut [&mut in_archive, &mut in_sent]);
    handle.settle(seq).unwrap();
    front.forget_offered();
    // The second window keeps its view of the inbox, which nothing here touches.
    let open = BTreeSet::from([mailboxes, second_mailboxes, second_messages, last]);
    let closed: Vec<Id<ViewDefinition>> = front
        .views
        .keys()
        .copied()
        .filter(|view| !open.contains(view))
        .collect();
    assert_eq!(closed.len(), 50, "the inbox and forty-nine selections");
    assert!(closed.iter().all(|view| front.let_go(*view)));

    let again = toggle(&writer, &mut [&mut in_archive, &mut in_sent]);
    handle.settle(again).unwrap();
    assert!(is_changed(&front.offered(last)));
    for view in front.views.keys().filter(|view| **view != last) {
        assert!(front.offered(*view).is_empty(), "{view:?}");
    }
    stop(runtime);
}

#[test]
fn a_window_closed_twice_changes_nothing_more() {
    let directory = filled(200);
    let contents = Contents::read(directory.path());
    let mut in_inbox = contents.message_in(contents.mailbox(KnownRole::Inbox));
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let first = front.first_window();
    handle.send(Event::WindowRequested);
    front.until("the second window", |heard| heard.opened == 2);
    let second = *front.windows.keys().last().unwrap();
    let (second_mailboxes, second_messages) = panes(&front, second);

    handle.send(Event::WindowClosed(first));
    handle.send(Event::WindowClosed(first));
    // A third window shows that the core has handled both.
    handle.send(Event::WindowRequested);
    front.until("the third window", |heard| heard.opened == 3);
    let closings: Vec<&Change> = front
        .changes
        .iter()
        .filter(|change| matches!(change, Change::WindowClosed(_)))
        .collect();
    assert_eq!(closings, [&Change::WindowClosed(first)]);
    assert_eq!(panes(&front, second), (second_mailboxes, second_messages));

    let before = message_ids(&front, second_messages);
    assert_ne!(before, []);
    let seq = toggle(&handle.writer(), &mut [&mut in_inbox]);
    handle.settle(seq).unwrap();
    assert!(is_changed(&front.offered(second_messages)));
    stop(runtime);
}

/// The folder of the log files, asked for in `window`.
const fn log_asked(window: Option<WindowId>) -> Event {
    Event::FolderAsked {
        window,
        folder: Folder::Log,
    }
}

#[test]
fn the_open_effect_reaches_the_shell_with_the_log_folder() {
    let directory = filled(200);
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let first = front.first_window();
    handle.send(log_asked(Some(first)));
    handle.send(log_asked(None));
    front.until("both folders", |heard| heard.folders.len() == 2);
    let asked = |window| FolderAsked {
        window,
        folder: Folder::Log,
        path: directory.path().join("log"),
    };
    assert_eq!(front.folders, [asked(Some(first)), asked(None)]);
    stop(runtime);
}

#[test]
fn a_refusal_becomes_a_notice_in_the_window_that_asked() {
    let directory = filled(200);
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let first = front.first_window();
    handle.send(Event::WindowRequested);
    front.until("the second window", |heard| heard.opened == 2);
    let second = *front.windows.keys().last().unwrap();

    handle.send(log_asked(Some(second)));
    front.until("the folder", |heard| heard.folders.len() == 1);
    let refused = front.folders[0].clone();
    handle.send(Event::FolderNotOpened {
        window: refused.window,
        folder: refused.folder,
    });
    front.until("the notice", |heard| {
        !heard.windows[&second].frame.notices.is_empty()
    });
    assert_eq!(
        front.changes.last(),
        Some(&Change::Window(
            second,
            WindowChange::Notices(vec![Notice::LogFolderNotOpened])
        ))
    );
    assert_eq!(front.windows[&first].frame.notices, []);
    stop(runtime);
}

#[test]
fn asking_again_opens_a_failed_view_again() {
    let directory = filled(MESSAGES);
    let (runtime, mut front) = running(directory.path());
    let handle = runtime.handle();
    let first = front.first_window();
    let (_, old) = panes(&front, first);
    let ids = message_ids(&front, old);

    handle.send(Event::ViewFailed {
        view: old,
        failure: ViewFailure::Store,
    });
    front.until("the failure", |heard| {
        let chosen = heard.windows[&first].selected.as_ref().unwrap();
        chosen.messages.failure == Some(ViewFailure::Store)
    });
    handle.send(Event::ReconnectAsked(first));
    front.until("the new view", |heard| panes(heard, first).1 != old);
    let (_, new) = panes(&front, first);
    assert_eq!(message_ids(&front, new), ids);
    let wanted: Vec<Id<Message>> = ids.iter().copied().take(3).collect();
    handle
        .rows(new, RowIds::new(wanted.clone()).unwrap())
        .unwrap();
    let Offered::Messages(ListSent::Rows(rows)) = front.item(new) else {
        panic!("the rows asked for");
    };
    assert_eq!(rows.iter().map(|(id, _)| *id).collect::<Vec<_>>(), wanted);
    assert!(front.let_go(old), "the old view is closed");
    stop(runtime);
}
