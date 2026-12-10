// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
