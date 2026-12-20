// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of the mail entities.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::entity::{Message, MessageParts};
    use zganda_testkit::generators::entity::message;

    proptest! {
        #[test]
        fn every_generated_message_rebuilds_from_its_own_parts(message in message()) {
            let parts = MessageParts {
                id: message.id(),
                account: message.account(),
                thread: message.thread(),
                mailboxes: message.mailboxes().clone(),
                keywords: message.keywords().clone(),
                size: message.size(),
                received_at: message.received_at(),
                attachments: message.attachments(),
                preview: message.preview().clone(),
                envelope: message.envelope().clone(),
            };
            prop_assert_eq!(Message::new(parts), Ok(message));
        }
    }
}
