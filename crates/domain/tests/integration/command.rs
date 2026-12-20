// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of commands and their expansion.

#[cfg(test)]
mod props {
    use proptest::prelude::*;
    use zganda_domain::command::{
        AccountFacts, Action, Command, MailStoreOperation, Operation, expand,
    };
    use zganda_domain::entity::Message;
    use zganda_domain::id::Id;
    use zganda_testkit::generators::command::{account_facts_for, command};

    /// A command with facts drawn for it.
    fn command_and_facts() -> impl Strategy<Value = (Command, AccountFacts)> {
        command().prop_flat_map(|command| {
            let facts = account_facts_for(&command);
            (Just(command), facts)
        })
    }

    /// Every message the command names, in order.
    fn named(command: &Command) -> Vec<Id<Message>> {
        let messages = match command.action() {
            Action::SetKeywords(set) => set.messages(),
            Action::Move(moved) => moved.messages(),
            Action::Delete(delete) => delete.messages(),
        };
        messages.iter().copied().collect()
    }

    /// Every message of every operation, sorted, with repeats kept.
    fn covered(operations: &[Operation]) -> Vec<Id<Message>> {
        let mut all: Vec<Id<Message>> = operations
            .iter()
            .flat_map(|operation| {
                let messages = match operation {
                    Operation::MailStore(
                        MailStoreOperation::SetKeywords {
                            messages,
                            add: _,
                            remove: _,
                        }
                        | MailStoreOperation::ReplaceMailbox {
                            messages,
                            from: _,
                            to: _,
                        }
                        | MailStoreOperation::FileAlone {
                            messages,
                            mailbox: _,
                        }
                        | MailStoreOperation::Destroy { messages },
                    ) => messages,
                };
                messages.iter().copied()
            })
            .collect();
        all.sort_unstable();
        all
    }

    proptest! {
        #[test]
        fn expand_never_returns_an_empty_list((command, facts) in command_and_facts()) {
            // The list's type holds at least one operation; what remains to check is that each
            // message of the command is in exactly one of them.
            let operations: Vec<Operation> = expand(&command, &facts).into_iter().collect();
            prop_assert!(!operations.is_empty());
            prop_assert_eq!(covered(&operations), named(&command));
        }

        #[test]
        fn expand_is_deterministic((command, facts) in command_and_facts()) {
            prop_assert_eq!(expand(&command, &facts), expand(&command, &facts));
        }
    }
}
