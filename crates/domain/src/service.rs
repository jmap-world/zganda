// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The kinds of service an account binds.
//!
//! The set is closed, so that a service added later stops the build wherever a decision depends
//! on which services an account has.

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
#[strum(serialize_all = "kebab-case")]
pub enum Service {
    /// The store of mailboxes and messages.
    MailStore,
    /// The service that sends messages.
    Submission,
}

/// The services an account binds.
pub type Services = enumset::EnumSet<Service>;

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator as _;

    use super::*;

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
