// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Each effect of the core, given to the service that performs it. Neither `match` here has a
//! wildcard arm, so a new effect or a new kind of view stops the build until it has a performer.

use std::path::PathBuf;
use std::sync::Arc;

use zganda_app::{CloseView, Effect, Event, Folder, OpenFolder, OpenView};
use zganda_domain::id::Id;
use zganda_domain::view::{AggregateDefinition, ListDefinition, RecordDefinition, ViewDefinition};
use zganda_store::{Sink, ViewFault};

use crate::failure::{open_failure, view_database, view_failure};
use crate::inbox::{Item, Sender};
use crate::lookup::{self, Question};
use crate::port::ViewsPort;
use crate::shell::Shell;
use crate::view::Outlet;

/// What performs the core's effects.
pub(crate) struct Services {
    /// Opens and closes views.
    pub(crate) views: Arc<dyn ViewsPort>,
    /// Answers questions to the store.
    pub(crate) lookup: lookup::Queue,
    /// Where replies and the ends of views go.
    pub(crate) inbox: Sender,
    /// The folder of the log files.
    pub(crate) log_folder: PathBuf,
}

/// Hands `effect` to its performer. It waits for the store only: for room in the queue of the
/// views or in that of the lookup thread.
pub(crate) fn route(effect: Effect, services: &Services, shell: &mut dyn Shell) {
    match effect {
        Effect::OpenView(OpenView { view, definition }) => open(view, definition, services, shell),
        Effect::CloseView(CloseView { view }) => services.views.close(view),
        Effect::OpenFolder(OpenFolder { window, folder }) => {
            let path = match folder {
                Folder::Log => &services.log_folder,
            };
            shell.open_folder(window, folder, path);
        }
        Effect::ListAccounts(request) => services
            .lookup
            .ask(Question::Accounts(request), services.inbox.clone()),
        Effect::FindMailbox(request) => services
            .lookup
            .ask(Question::Mailbox(request), services.inbox.clone()),
    }
}

/// Opens `view` in the store, sending to the shell's outlet of its kind.
fn open(
    view: Id<ViewDefinition>,
    definition: ViewDefinition,
    services: &Services,
    shell: &mut dyn Shell,
) {
    let Services {
        views,
        lookup: _,
        inbox,
        log_folder: _,
    } = services;
    let opened = match definition {
        ViewDefinition::List(ListDefinition::Messages(list)) => {
            views.open_messages(view, list, watched(view, shell.messages(view), inbox))
        }
        ViewDefinition::List(ListDefinition::Mailboxes(list)) => {
            views.open_mailboxes(view, list, watched(view, shell.mailboxes(view), inbox))
        }
        ViewDefinition::Record(RecordDefinition::Mailbox(mailbox)) => {
            views.open_mailbox(view, mailbox, watched(view, shell.mailbox(view), inbox))
        }
        ViewDefinition::Record(RecordDefinition::Message(message)) => {
            views.open_message(view, message, watched(view, shell.message(view), inbox))
        }
        ViewDefinition::Aggregate(count @ AggregateDefinition::MessageCount(_)) => {
            views.open_count(view, count, watched(view, shell.count(view), inbox))
        }
    };
    if let Err(error) = opened {
        let failure = open_failure(error);
        tracing::warn!(code = failure.name(), view = view.get(), "view not opened");
        inbox.send(Item::Event(Event::ViewFailed { view, failure }));
    }
}

/// The store's sink over a shell's outlet: the shell takes the items, and the core is told how the
/// view ended.
struct Watched<T> {
    view: Id<ViewDefinition>,
    outlet: Box<dyn Outlet<T>>,
    inbox: Sender,
}

/// The sink of `view` over `outlet`.
fn watched<T: 'static>(
    view: Id<ViewDefinition>,
    outlet: Box<dyn Outlet<T>>,
    inbox: &Sender,
) -> Box<dyn Sink<T>> {
    Box::new(Watched {
        view,
        outlet,
        inbox: inbox.clone(),
    })
}

impl<T> Sink<T> for Watched<T> {
    fn offer(&mut self, item: T) -> Result<(), T> {
        self.outlet.offer(item)
    }

    fn ended(&mut self, fault: ViewFault) {
        let Self {
            view,
            outlet: _,
            inbox,
        } = self;
        let failure = view_failure(fault);
        let (class, sqlite) = view_database(fault).unzip();
        tracing::warn!(
            code = failure.name(),
            view = view.get(),
            class = class.map(tracing::field::debug),
            sqlite,
            "view failed"
        );
        inbox.send(Item::Event(Event::ViewFailed {
            view: *view,
            failure,
        }));
    }
}

#[cfg(test)]
mod tests {
    use core::num::NonZeroU64;

    use zganda_app::{ViewFailure, WindowId};
    use zganda_domain::view::{
        Direction, ListView, MailboxFilter, MailboxSort, MessageFilter, MessageSort, MessageSortKey,
    };
    use zganda_store::OpenError;

    use super::*;
    use crate::inbox::{self, Receiver};
    use crate::sync::thread;
    use crate::tests::stand_in::{
        Call, Log, Opened, RecordingShell, Sinks, StandInReader, StandInViews, ViewKind,
        find_mailbox, id, list_accounts,
    };

    const SCHEDULES: usize = 100;

    /// The services on the stand-in, and what shows what they did.
    struct Bench {
        log: Log,
        sinks: Sinks,
        services: Services,
        receiver: Receiver,
        shell: RecordingShell,
    }

    impl Bench {
        /// A bench whose views answer every opening with `refusal`, when there is one.
        fn new(refusal: Option<OpenError>) -> Self {
            let log = Log::default();
            let sinks = Sinks::default();
            let (unwoken, receiver) = inbox::open();
            let (lookup, _thread) = lookup::start(Box::new(StandInReader::new(&log))).unwrap();
            let views = StandInViews {
                log: log.clone(),
                sinks: sinks.clone(),
                refusal,
            };
            Self {
                services: Services {
                    views: Arc::new(views),
                    lookup,
                    inbox: unwoken.waking(thread::current()),
                    log_folder: PathBuf::from("data/log"),
                },
                shell: RecordingShell::new(&log),
                log,
                sinks,
                receiver,
            }
        }

        fn route(&mut self, effect: Effect) {
            route(effect, &self.services, &mut self.shell);
        }
    }

    fn open_view(view: u64, definition: ViewDefinition) -> Effect {
        Effect::OpenView(OpenView {
            view: id(view),
            definition,
        })
    }

    fn mailbox_list() -> ViewDefinition {
        ViewDefinition::List(ListDefinition::Mailboxes(ListView::new(
            MailboxFilter::new(id(1)),
            MailboxSort::ServerOrderThenName,
        )))
    }

    #[test]
    fn each_kind_of_view_gets_its_outlet_and_is_opened_with_it() {
        shuttle::check_random(
            || {
                let filter = MessageFilter::new(id(2), None);
                let sort = MessageSort::new(MessageSortKey::ReceivedAt, Direction::Descending);
                let table = [
                    (
                        ViewKind::Messages,
                        ViewDefinition::List(ListDefinition::Messages(ListView::new(
                            filter.clone(),
                            sort,
                        ))),
                    ),
                    (ViewKind::Mailboxes, mailbox_list()),
                    (
                        ViewKind::Mailbox,
                        ViewDefinition::Record(RecordDefinition::Mailbox(id(3))),
                    ),
                    (
                        ViewKind::Message,
                        ViewDefinition::Record(RecordDefinition::Message(id(4))),
                    ),
                    (
                        ViewKind::Count,
                        ViewDefinition::Aggregate(AggregateDefinition::MessageCount(filter)),
                    ),
                ];
                for (kind, definition) in table {
                    let mut bench = Bench::new(None);
                    bench.route(open_view(7, definition.clone()));
                    bench.sinks.take(id(7)).unwrap().offer_one();
                    assert_eq!(
                        bench.log.calls(),
                        [
                            Call::OutletAsked(kind, id(7)),
                            Call::Opened(Opened {
                                kind,
                                view: id(7),
                                definition,
                            }),
                            Call::Offered(kind, id(7)),
                        ]
                    );
                }
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_refused_opening_comes_back_as_view_failed() {
        shuttle::check_random(
            || {
                let mut bench = Bench::new(Some(OpenError::TooManyViews));
                bench.route(open_view(7, mailbox_list()));
                assert_eq!(
                    bench.receiver.take(),
                    Some(Item::Event(Event::ViewFailed {
                        view: id(7),
                        failure: ViewFailure::TooManyViews,
                    }))
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_view_that_ends_sends_view_failed_once() {
        shuttle::check_random(
            || {
                let mut bench = Bench::new(None);
                bench.route(open_view(7, mailbox_list()));
                bench
                    .sinks
                    .take(id(7))
                    .unwrap()
                    .end(ViewFault::TooManyRows { most: 10_000 });
                let Bench {
                    log,
                    sinks: _,
                    services,
                    receiver,
                    shell: _shell,
                } = bench;
                assert_eq!(
                    receiver.take(),
                    Some(Item::Event(Event::ViewFailed {
                        view: id(7),
                        failure: ViewFailure::TooManyRows,
                    }))
                );
                drop(services);
                assert_eq!(receiver.take(), None, "the core is told once");
                assert!(
                    !log.calls()
                        .contains(&Call::Offered(ViewKind::Mailboxes, id(7))),
                    "the outlet is told nothing"
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn closing_closes_in_the_store() {
        shuttle::check_random(
            || {
                let mut bench = Bench::new(None);
                bench.route(Effect::CloseView(CloseView { view: id(7) }));
                assert_eq!(bench.log.calls(), [Call::ViewClosed(id(7))]);
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_folder_goes_to_the_shell_with_its_path() {
        shuttle::check_random(
            || {
                let mut bench = Bench::new(None);
                let window = Some(WindowId::new(NonZeroU64::MIN));
                bench.route(Effect::OpenFolder(OpenFolder {
                    window,
                    folder: Folder::Log,
                }));
                assert_eq!(
                    bench.log.calls(),
                    [Call::FolderAsked(
                        window,
                        Folder::Log,
                        PathBuf::from("data/log")
                    )]
                );
            },
            SCHEDULES,
        );
    }

    #[test]
    fn a_question_goes_to_the_lookup_queue() {
        shuttle::check_random(
            || {
                let mut bench = Bench::new(None);
                let request = list_accounts();
                bench.route(Effect::ListAccounts(request.clone()));
                assert_eq!(
                    bench.receiver.take(),
                    Some(Item::Reply(request.resolve(Ok(Vec::new()))))
                );
                let found = find_mailbox(id(3));
                bench.route(Effect::FindMailbox(found.clone()));
                assert_eq!(
                    bench.receiver.take(),
                    Some(Item::Reply(found.resolve(Ok(None))))
                );
            },
            SCHEDULES,
        );
    }
}
