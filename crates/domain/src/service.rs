// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The kinds of service an account binds.
//!
//! The set is closed, so that a service added later stops the build wherever a decision depends
//! on which services an account has.

use crate::problems::Problems;

/// A kind of service an account binds.
#[derive(
    Debug,
    PartialOrd,
    Ord,
    Hash,
    enumset::EnumSetType,
    strum::Display,
    strum::EnumString,
    strum::EnumIter,
)]
#[strum(
    serialize_all = "kebab-case",
    parse_err_ty = Problems<ServiceError>,
    parse_err_fn = unknown_service
)]
pub enum Service {
    /// The store of mailboxes and messages.
    MailStore,
    /// The service that sends messages.
    Submission,
}

/// The services an account binds.
pub type Services = enumset::EnumSet<Service>;

/// Why text is not a service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum ServiceError {
    /// The text names no service.
    #[error("the text names no service")]
    Unknown,
}

/// The error of reading text that names no [`Service`], which carries nothing of the text.
fn unknown_service(_text: &str) -> Problems<ServiceError> {
    Problems::from(ServiceError::Unknown)
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

    #[test]
    fn text_that_names_no_service_is_refused_with_the_module_error() {
        assert_eq!(
            "calendar".parse::<Service>(),
            Err(Problems::from(ServiceError::Unknown)),
            "the text is not a service, and the error carries none of it",
        );
    }

    #[test]
    fn service_text_reads_back() {
        for service in Service::iter() {
            assert_eq!(
                service.to_string().parse::<Service>(),
                Ok(service),
                "a service reads back from its text"
            );
        }
        assert_eq!(enumset::EnumSet::<Service>::all().len(), 2, "two services");
    }

    #[test]
    fn service_text_form() {
        let text = Service::iter()
            .map(|service| service.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!("service_text_form", text);
    }
}
