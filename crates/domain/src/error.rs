// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The crate's one error type, which wraps the error of each module.
//!
//! Every failure of this crate is the caller's: the value given is not valid, and giving it again
//! fails again.

use crate::address::AddressError;
use crate::change::ChangeError;
use crate::command::CommandError;
use crate::diff::DiffError;
use crate::domain_name::DomainNameError;
use crate::entity::{AccountError, EnvelopeError, MailboxError, MessageError};
use crate::id::IdError;
use crate::keyword::KeywordError;
use crate::kind::KindError;
use crate::mailbox_right::MailboxRightError;
use crate::mailbox_role::RoleError;
use crate::number::NumberError;
use crate::problems::Problems;
use crate::server_ref::ServerRefError;
use crate::service::ServiceError;
use crate::spoof::SpoofError;
use crate::text::TextError;
use crate::time::TimeError;

/// Why a value of the domain could not be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    /// A local identifier is not valid.
    #[error(transparent)]
    Id(#[from] Problems<IdError>),
    /// A server reference is not valid.
    #[error(transparent)]
    ServerRef(#[from] Problems<ServerRefError>),
    /// A number is not valid.
    #[error(transparent)]
    Number(#[from] Problems<NumberError>),
    /// A point in time is not valid.
    #[error(transparent)]
    Time(#[from] Problems<TimeError>),
    /// A text value is not valid.
    #[error(transparent)]
    Text(#[from] Problems<TextError>),
    /// A keyword is not valid.
    #[error(transparent)]
    Keyword(#[from] Problems<KeywordError>),
    /// A mailbox role is not valid.
    #[error(transparent)]
    Role(#[from] Problems<RoleError>),
    /// Text names no kind of entity.
    #[error(transparent)]
    Kind(#[from] Problems<KindError>),
    /// Text names no service.
    #[error(transparent)]
    Service(#[from] Problems<ServiceError>),
    /// Text names no mailbox right.
    #[error(transparent)]
    MailboxRight(#[from] Problems<MailboxRightError>),
    /// Text names no spoofing warning.
    #[error(transparent)]
    Spoof(#[from] Problems<SpoofError>),
    /// A domain name is not valid.
    #[error(transparent)]
    DomainName(#[from] Problems<DomainNameError>),
    /// An e-mail address is not valid.
    #[error(transparent)]
    Address(#[from] Problems<AddressError>),
    /// The parts of an account do not make one.
    #[error(transparent)]
    Account(#[from] Problems<AccountError>),
    /// The parts of a mailbox do not make one.
    #[error(transparent)]
    Mailbox(#[from] Problems<MailboxError>),
    /// The parts of a message do not make one.
    #[error(transparent)]
    Message(#[from] Problems<MessageError>),
    /// A part of an envelope is not valid.
    #[error(transparent)]
    Envelope(#[from] Problems<EnvelopeError>),
    /// Sets of identifiers are not changes, or two changes do not combine.
    #[error(transparent)]
    Change(#[from] Problems<ChangeError>),
    /// A diff cannot be built, or does not fit the state it is applied to.
    #[error(transparent)]
    Diff(#[from] Problems<DiffError>),
    /// The parts of a command do not make one.
    #[error(transparent)]
    Command(#[from] Problems<CommandError>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_error_is_written_as_it_is_inside_the_crate_error() {
        let problems = Problems::from(IdError::Zero);
        assert_eq!(
            DomainError::from(problems.clone()).to_string(),
            problems.to_string(),
            "the crate error adds nothing to the text of the module error",
        );
    }
}
