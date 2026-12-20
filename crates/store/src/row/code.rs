// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store's codes: the integer that stands for each member of a closed set, the bit that
//! stands for each member of a set of them, and the integer columns of identifiers, unsigned
//! numbers and times.
//!
//! Each code is written by one `match` and read by another, both without a wildcard arm, so that
//! a member added to a set stops the build here until it has a code. A code is never reused: a
//! file written by an older program must read the same.

use jiff::Timestamp;
use zganda_domain::entity::{Attachments, Header, Removal, Subscription};
use zganda_domain::id::Id;
use zganda_domain::mailbox_right::{MailboxRight, MailboxRights};
use zganda_domain::service::{Service, Services};

/// The code of a service.
pub(crate) const fn service_code(service: Service) -> i64 {
    match service {
        Service::MailStore => 1,
        Service::Submission => 2,
    }
}

/// The service of a code, or none for a number that is no service's code. No read decodes a
/// service, since a cursor is found by its whole key, so only the tests that keep the two
/// directions in step use it.
#[cfg(test)]
pub(crate) const fn service_of(code: i64) -> Option<Service> {
    match code {
        1 => Some(Service::MailStore),
        2 => Some(Service::Submission),
        _ => None,
    }
}

/// The bit of a service in a set of services.
const fn service_bit(service: Service) -> i64 {
    match service {
        Service::MailStore => 1,
        Service::Submission => 2,
    }
}

/// The bits of a set of services.
pub(crate) fn services_bits(services: Services) -> i64 {
    services
        .iter()
        .fold(0, |bits, service| bits | service_bit(service))
}

/// The set of services of some bits, or none when a bit stands for no service.
pub(crate) fn services_of(bits: i64) -> Option<Services> {
    let services: Services = Services::all()
        .iter()
        .filter(|service| bits & service_bit(*service) != 0)
        .collect();
    (services_bits(services) == bits).then_some(services)
}

/// The bit of a right in a set of rights.
const fn right_bit(right: MailboxRight) -> i64 {
    match right {
        MailboxRight::MayReadItems => 1,
        MailboxRight::MayAddItems => 2,
        MailboxRight::MayRemoveItems => 4,
        MailboxRight::MaySetSeen => 8,
        MailboxRight::MaySetKeywords => 16,
        MailboxRight::MayCreateChild => 32,
        MailboxRight::MayRename => 64,
        MailboxRight::MayDelete => 128,
        MailboxRight::MaySubmit => 256,
    }
}

/// The bits of a set of rights.
pub(crate) fn rights_bits(rights: MailboxRights) -> i64 {
    rights.iter().fold(0, |bits, right| bits | right_bit(right))
}

/// The set of rights of some bits, or none when a bit stands for no right.
pub(crate) fn rights_of(bits: i64) -> Option<MailboxRights> {
    let rights: MailboxRights = MailboxRights::all()
        .iter()
        .filter(|right| bits & right_bit(*right) != 0)
        .collect();
    (rights_bits(rights) == bits).then_some(rights)
}

/// The code of a subscription.
pub(crate) const fn subscription_code(subscription: Subscription) -> i64 {
    match subscription {
        Subscription::Subscribed => 1,
        Subscription::Unsubscribed => 2,
    }
}

/// The subscription of a code.
pub(crate) const fn subscription_of(code: i64) -> Option<Subscription> {
    match code {
        1 => Some(Subscription::Subscribed),
        2 => Some(Subscription::Unsubscribed),
        _ => None,
    }
}

/// The code of whether a message has attachments.
pub(crate) const fn attachments_code(attachments: Attachments) -> i64 {
    match attachments {
        Attachments::Present => 1,
        Attachments::Absent => 2,
    }
}

/// Whether a message has attachments, from its code.
pub(crate) const fn attachments_of(code: i64) -> Option<Attachments> {
    match code {
        1 => Some(Attachments::Present),
        2 => Some(Attachments::Absent),
        _ => None,
    }
}

/// The code of whether an identity may be removed.
pub(crate) const fn removal_code(removal: Removal) -> i64 {
    match removal {
        Removal::Allowed => 1,
        Removal::Refused => 2,
    }
}

/// Whether an identity may be removed, from its code.
pub(crate) const fn removal_of(code: i64) -> Option<Removal> {
    match code {
        1 => Some(Removal::Allowed),
        2 => Some(Removal::Refused),
        _ => None,
    }
}

/// The form of a header field and its value, which is stored only when the form is present.
pub(crate) const fn header_form<T>(header: &Header<T>) -> (i64, Option<&T>) {
    match header {
        Header::Absent => (1, None),
        Header::Unreadable => (2, None),
        Header::Present(value) => (3, Some(value)),
    }
}

/// The header field of a form and a value, or none when the value is there for a form that
/// has none, or missing for the form that has one.
pub(crate) fn header_of<T>(form: i64, value: Option<T>) -> Option<Header<T>> {
    match (form, value) {
        (1, None) => Some(Header::Absent),
        (2, None) => Some(Header::Unreadable),
        (3, Some(present)) => Some(Header::Present(present)),
        _ => None,
    }
}

/// The column of an identifier. SQLite's integers are signed, so an identifier above
/// `i64::MAX` has no column: the store never assigns one.
pub(crate) fn id_column<K>(id: Id<K>) -> Option<i64> {
    i64::try_from(id.get().get()).ok()
}

/// The identifier of a column, or none for a number that is no identifier.
pub(crate) fn id_of<K>(column: i64) -> Option<Id<K>> {
    Id::from_raw(u64::try_from(column).ok()?).ok()
}

/// The highest bit of 64, which moves an unsigned number into the signed range in order.
const SIGN_BIT: u64 = 1 << 63;

/// The column of an unsigned number that may use all 64 bits: the number minus 2^63, which
/// keeps the numbers' order, so that an index on the column sorts as the numbers do.
pub(crate) const fn ordered_column(number: u64) -> i64 {
    (number ^ SIGN_BIT).cast_signed()
}

/// The unsigned number of its column.
pub(crate) const fn ordered_of(column: i64) -> u64 {
    column.cast_unsigned() ^ SIGN_BIT
}

/// The two columns of an instant: whole seconds since the Unix epoch, and the nanoseconds left,
/// with the same sign as the seconds. Ordering by the pair orders the instants.
pub(crate) fn time_columns(timestamp: Timestamp) -> (i64, i64) {
    (
        timestamp.as_second(),
        i64::from(timestamp.subsec_nanosecond()),
    )
}

/// The instant of its two columns, or none when they are not the columns of an instant:
/// outside its range, or seconds and nanoseconds of opposite signs, which `time_columns` never
/// writes.
pub(crate) fn time_of(second: i64, nanosecond: i64) -> Option<Timestamp> {
    let timestamp = Timestamp::new(second, i32::try_from(nanosecond).ok()?).ok()?;
    (time_columns(timestamp) == (second, nanosecond)).then_some(timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_reads_back() {
        for service in Services::all().iter() {
            assert_eq!(
                service_of(service_code(service)),
                Some(service),
                "a service"
            );
        }
        for services in [
            Services::empty(),
            Services::only(Service::MailStore),
            Services::only(Service::Submission),
            Services::all(),
        ] {
            assert_eq!(
                services_of(services_bits(services)),
                Some(services),
                "a set of services"
            );
        }
        for right in MailboxRights::all().iter() {
            let rights = MailboxRights::only(right);
            assert_eq!(rights_of(rights_bits(rights)), Some(rights), "one right");
        }
        assert_eq!(rights_bits(MailboxRights::all()), 511, "nine bits");
        assert_eq!(rights_of(511), Some(MailboxRights::all()), "every right");
        for subscription in [Subscription::Subscribed, Subscription::Unsubscribed] {
            assert_eq!(
                subscription_of(subscription_code(subscription)),
                Some(subscription),
                "a subscription"
            );
        }
        for attachments in [Attachments::Present, Attachments::Absent] {
            assert_eq!(
                attachments_of(attachments_code(attachments)),
                Some(attachments),
                "attachments"
            );
        }
        for removal in [Removal::Allowed, Removal::Refused] {
            assert_eq!(
                removal_of(removal_code(removal)),
                Some(removal),
                "a removal"
            );
        }
        for header in [Header::Absent, Header::Unreadable, Header::Present(7_u8)] {
            let (form, value) = header_form(&header);
            assert_eq!(
                header_of(form, value.copied()),
                Some(header),
                "a header form"
            );
        }
    }

    #[test]
    fn a_number_outside_a_code_is_none() {
        for code in [0, 3, -1, i64::MAX] {
            assert_eq!(service_of(code), None, "no service");
            assert_eq!(subscription_of(code), None, "no subscription");
            assert_eq!(attachments_of(code), None, "no attachments");
            assert_eq!(removal_of(code), None, "no removal");
        }
        assert_eq!(services_of(4), None, "a bit of no service");
        assert_eq!(rights_of(512), None, "a bit of no right");
        assert_eq!(rights_of(-1), None, "every bit");
        assert_eq!(header_of(3, None::<u8>), None, "present with no value");
        assert_eq!(header_of(1, Some(7_u8)), None, "absent with a value");
        assert_eq!(header_of(4, None::<u8>), None, "no form");
        assert_eq!(id_of::<()>(0), None, "zero");
        assert_eq!(id_of::<()>(-1), None, "negative");
        assert_eq!(
            id_column(Id::<()>::from_raw(u64::MAX).unwrap()),
            None,
            "an identifier past what SQLite holds"
        );
        assert_eq!(time_of(1, -1), None, "opposite signs");
        assert_eq!(time_of(-1, 1), None, "opposite signs");
        assert_eq!(
            time_of(0, 1_000_000_000),
            None,
            "a whole second of nanoseconds"
        );
        assert_eq!(time_of(i64::MAX, 0), None, "past the range");
    }

    #[test]
    fn unsigned_numbers_keep_their_order() {
        let numbers = [0, 1, SIGN_BIT - 1, SIGN_BIT, u64::MAX - 1, u64::MAX];
        for pair in numbers.windows(2) {
            let [low, high] = [pair[0], pair[1]];
            assert!(
                ordered_column(low) < ordered_column(high),
                "{low} sorts before {high}"
            );
        }
        for number in numbers {
            assert_eq!(ordered_of(ordered_column(number)), number, "{number}");
        }
        assert_eq!(ordered_column(0), i64::MIN, "zero is the least column");
        assert_eq!(ordered_column(u64::MAX), i64::MAX, "the greatest number");
    }

    mod props {
        use proptest::prelude::*;

        use super::*;

        fn timestamp() -> impl Strategy<Value = Timestamp> {
            (
                Timestamp::MIN.as_second()..=Timestamp::MAX.as_second(),
                -999_999_999_i32..=999_999_999_i32,
            )
                .prop_filter_map("within the range", |(second, nanosecond)| {
                    Timestamp::new(second, nanosecond).ok()
                })
        }

        proptest! {
            #[test]
            fn times_keep_their_order(first in timestamp(), second in timestamp()) {
                let (one, other) = (time_columns(first), time_columns(second));
                prop_assert_eq!(one.cmp(&other), first.cmp(&second), "the pair orders as the time");
                prop_assert_eq!(time_of(one.0, one.1), Some(first), "the time reads back");
            }
        }
    }
}
