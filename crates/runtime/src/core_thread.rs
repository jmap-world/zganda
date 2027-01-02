// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The thread that owns the core: its model, its pending replies and its last view model.

use std::path::PathBuf;
use std::sync::Arc;

use zganda_app::{Client, Model};
use zganda_kit::{Core, Input, Step};

use crate::StartError;
use crate::inbox::{Item, Receiver, Unwoken};
use crate::lookup;
use crate::port::ViewsPort;
use crate::router::{Services, route};
use crate::shell::Shell;
use crate::sync::thread::{self, Builder, JoinHandle};

/// The name of the thread, as debuggers and crash reports show it.
const THREAD_NAME: &str = "zganda-core";

/// Starts the thread, which takes from `receiver` until it is told to stop.
pub(crate) fn start(
    unwoken: Unwoken,
    receiver: Receiver,
    views: Arc<dyn ViewsPort>,
    lookup: lookup::Queue,
    shell: Box<dyn Shell>,
    log_folder: PathBuf,
) -> Result<JoinHandle<()>, StartError> {
    Builder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            let services = Services {
                views,
                lookup,
                inbox: unwoken.waking(thread::current()),
                log_folder,
            };
            run(&receiver, services, shell);
        })
        .map_err(|_spawn_error| StartError::Thread)
}

/// Runs the core on each item in turn, until the word to stop.
fn run(receiver: &Receiver, services: Services, mut shell: Box<dyn Shell>) {
    // A shell starts from the same first view model, so it is not told of it.
    let (mut core, _first) = Core::new(Client, Model::default());
    while let Some(item) = receiver.take() {
        let input = match item {
            Item::Event(event) => Input::Event(event),
            Item::Reply(reply) => Input::Reply(reply),
            Item::Stop => break,
        };
        let Step { effects, changes } = core.handle(input);
        // The effects go first, so that the shell has a view's outlet before the change that names
        // the view.
        for effect in effects {
            route(effect, &services, shell.as_mut());
        }
        if !changes.is_empty() {
            shell.changes(changes);
        }
    }
    // The front end goes before the services it is fed by. The lookup thread ends once the
    // services, which hold its queue, are dropped.
    drop(shell);
    drop(services);
}
