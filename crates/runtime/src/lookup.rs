// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The thread that reads the store for the core, so that the core's thread does not wait for the
//! disk.

use zganda_app::{FindMailbox, ListAccounts, RequestFailure};
use zganda_kit::{Reply, Request};
use zganda_store::StoreError;

use crate::StartError;
use crate::failure::{request_failure, store_database};
use crate::inbox::{Item, Sender};
use crate::port::ReadPort;
use crate::sync::mpsc;
use crate::sync::thread::{Builder, JoinHandle};

/// The most questions that wait to be read. The core asks few at once, and when the queue is full
/// its thread waits for the disk, which is the brake wanted.
pub(crate) const LOOKUP_QUEUE: usize = 16;

/// The name of the thread, as debuggers and crash reports show it.
const THREAD_NAME: &str = "zganda-lookup";

/// What the core asks of the store.
#[derive(Debug)]
pub(crate) enum Question {
    /// Which accounts there are.
    Accounts(Request<ListAccounts>),
    /// Which mailbox of an account has a role.
    Mailbox(Request<FindMailbox>),
}

/// A question, with where its reply goes.
#[derive(Debug)]
struct Asked {
    question: Question,
    reply_to: Sender,
}

/// Starts the thread, which reads through `reader`. It answers what is in the queue and ends once
/// the queue is dropped.
pub(crate) fn start(reader: Box<dyn ReadPort>) -> Result<(Queue, JoinHandle<()>), StartError> {
    let (questions, asked) = mpsc::sync_channel(LOOKUP_QUEUE);
    let thread = Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || run(reader, &asked))
        .map_err(|_spawn_error| StartError::Thread)?;
    Ok((Queue { questions }, thread))
}

/// The end of the queue that asks. Dropping it ends the thread.
#[derive(Debug)]
pub(crate) struct Queue {
    questions: mpsc::SyncSender<Asked>,
}

impl Queue {
    /// Puts `question` in the queue, waiting while it is full. The reply is sent to `reply_to`.
    pub(crate) fn ask(&self, question: Question, reply_to: Sender) {
        self.questions
            .send(Asked { question, reply_to })
            .expect("the lookup thread takes questions until its queue is dropped");
    }
}

/// Answers each question in turn until the queue is dropped.
fn run(mut reader: Box<dyn ReadPort>, asked: &mpsc::Receiver<Asked>) {
    for Asked { question, reply_to } in asked {
        reply_to.send(Item::Reply(answer(reader.as_mut(), &question)));
    }
}

/// The reply to one question.
fn answer(reader: &mut dyn ReadPort, question: &Question) -> Reply {
    match question {
        Question::Accounts(request) => {
            request.resolve(reader.accounts().map_err(|error| failed(&error)))
        }
        Question::Mailbox(request) => {
            let FindMailbox { account, role } = request.operation();
            request.resolve(
                reader
                    .mailbox_of_role(*account, role)
                    .map_err(|error| failed(&error)),
            )
        }
    }
}

/// The code of a read that failed, which is logged here.
fn failed(error: &StoreError) -> RequestFailure {
    let failure = request_failure(error);
    let (class, sqlite) = store_database(error).unzip();
    tracing::warn!(
        code = failure.name(),
        class = class.map(tracing::field::debug),
        sqlite,
        "request failed"
    );
    failure
}

#[cfg(test)]
mod tests {
    use zganda_domain::mailbox_role::{KnownRole, MailboxRole};

    use super::*;
    use crate::inbox;
    use crate::sync::thread;
    use crate::tests::stand_in::{Call, Log, StandInReader, find_mailbox, id, list_accounts};

    const SCHEDULES: usize = 100;

    /// What the thread, reading through `reader`, replies to `question`.
    fn reply_to(reader: StandInReader, question: Question) -> Option<Item> {
        let (unwoken, receiver) = inbox::open();
        let (queue, thread) = start(Box::new(reader)).unwrap();
        queue.ask(question, unwoken.waking(thread::current()));
        let reply = receiver.take();
        drop(queue);
        thread.join().unwrap();
        reply
    }

    #[test]
    fn the_accounts_are_read_to_the_end() {
        shuttle::check_random(
            || {
                let request = list_accounts();
                let reader = StandInReader {
                    pages: vec![vec![id(1), id(2)], vec![id(3), id(4)], vec![id(5)]],
                    ..StandInReader::new(&Log::default())
                };
                let all = (1..=5).map(id).collect();
                assert_eq!(
                    reply_to(reader, Question::Accounts(request.clone())),
                    Some(Item::Reply(request.resolve(Ok(all))))
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_mailbox_of_a_role_is_answered() {
        shuttle::check_random(
            || {
                let log = Log::default();
                let request = find_mailbox(id(3));
                let reader = StandInReader {
                    mailbox: Some(id(9)),
                    ..StandInReader::new(&log)
                };
                assert_eq!(
                    reply_to(reader, Question::Mailbox(request.clone())),
                    Some(Item::Reply(request.resolve(Ok(Some(id(9))))))
                );
                assert_eq!(
                    log.calls(),
                    [
                        Call::MailboxOfRole(id(3), MailboxRole::Known(KnownRole::Inbox)),
                        Call::ReaderDropped,
                    ]
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_read_that_fails_is_the_request_s_code() {
        shuttle::check_random(
            || {
                let failing = || StandInReader {
                    failure: Some(StoreError::Closed),
                    ..StandInReader::new(&Log::default())
                };
                let accounts = list_accounts();
                assert_eq!(
                    reply_to(failing(), Question::Accounts(accounts.clone())),
                    Some(Item::Reply(accounts.resolve(Err(RequestFailure::Store))))
                );
                let mailbox = find_mailbox(id(3));
                assert_eq!(
                    reply_to(failing(), Question::Mailbox(mailbox.clone())),
                    Some(Item::Reply(mailbox.resolve(Err(RequestFailure::Store))))
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn the_thread_ends_when_its_queue_closes() {
        shuttle::check_random(
            || {
                let log = Log::default();
                let (queue, thread) = start(Box::new(StandInReader::new(&log))).unwrap();
                drop(queue);
                thread.join().unwrap();
                assert_eq!(log.calls(), [Call::ReaderDropped]);
            },
            SCHEDULES,
        );
    }
}
