// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The part of an address after the `@`.

use core::fmt;
use core::net::{Ipv4Addr, Ipv6Addr};

use crate::domain_name::DomainName;

/// The part of an address after the `@`: a domain name, or an address literal of RFC 5321 §4.1.3.
///
/// A literal is valid in the standard, so it is kept rather than refused. No literal but IPv4
/// and IPv6 has a registered tag, so there is no other kind.
///
/// A host is private content: its `Debug` form names its type only, and it has no `Display`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Host {
    /// A domain name.
    Domain(DomainName),
    /// An IPv4 address, written `[192.0.2.1]`.
    Ipv4(Ipv4Addr),
    /// An IPv6 address, written `[IPv6:2001:db8::1]`.
    Ipv6(Ipv6Addr),
}

impl fmt::Debug for Host {
    /// Writes the type's name only, since the host is private content.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Host")
    }
}
