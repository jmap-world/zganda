// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The place a sync resumes from, and the key that says whose it is.
//!
//! A server hands out a state token after each batch of changes. The token is kept as opaque
//! bytes, since no form of one server's token may be assumed of another's.

use core::fmt;

use crate::entity::Account;
use crate::id::Id;
use crate::problems::Problems;
use crate::service::Service;

/// The most octets a cursor holds.
///
/// JMAP states have no stated bound; real ones are tens of octets.
pub const CURSOR_MAX_OCTETS: usize = 4_096;

/// A cursor: one to [`CURSOR_MAX_OCTETS`] opaque octets.
///
/// The octets are a server's to interpret and are compared byte by byte, never read as text.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cursor(Box<[u8]>);

/// Why octets are not a cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum CursorError {
    /// There are no octets.
    #[error("a cursor holds at least one octet")]
    Empty,
    /// There are more than [`CURSOR_MAX_OCTETS`] octets.
    #[error("a cursor holds at most {CURSOR_MAX_OCTETS} octets")]
    TooLong,
}

impl Cursor {
    /// The cursor made of a copy of `bytes`.
    ///
    /// # Errors
    ///
    /// [`CursorError::Empty`] when `bytes` is empty, and [`CursorError::TooLong`] when it holds
    /// more than [`CURSOR_MAX_OCTETS`] octets.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Problems<CursorError>> {
        if bytes.is_empty() {
            return Err(Problems::from(CursorError::Empty));
        }
        if bytes.len() > CURSOR_MAX_OCTETS {
            return Err(Problems::from(CursorError::TooLong));
        }
        Ok(Self(Box::from(bytes)))
    }

    /// The octets.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Cursor {
    /// Writes the number of octets only: a server may build them from content, so they are kept
    /// out of logs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cursor({} octets)", self.0.len())
    }
}

/// The most octets a cursor scope holds.
///
/// A scope names a data type, a mailbox or a collection, as a server reference does.
pub const CURSOR_SCOPE_MAX_OCTETS: usize = 1_024;

/// A cursor scope: one to [`CURSOR_SCOPE_MAX_OCTETS`] opaque octets.
///
/// The octets are a server's to interpret and are compared byte by byte, never read as text.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CursorScope(Box<[u8]>);

/// Why octets are not a cursor scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum CursorScopeError {
    /// There are no octets.
    #[error("a cursor scope holds at least one octet")]
    Empty,
    /// There are more than [`CURSOR_SCOPE_MAX_OCTETS`] octets.
    #[error("a cursor scope holds at most {CURSOR_SCOPE_MAX_OCTETS} octets")]
    TooLong,
}

impl CursorScope {
    /// The cursor scope made of a copy of `bytes`.
    ///
    /// # Errors
    ///
    /// [`CursorScopeError::Empty`] when `bytes` is empty, and [`CursorScopeError::TooLong`] when
    /// it holds more than [`CURSOR_SCOPE_MAX_OCTETS`] octets.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Problems<CursorScopeError>> {
        if bytes.is_empty() {
            return Err(Problems::from(CursorScopeError::Empty));
        }
        if bytes.len() > CURSOR_SCOPE_MAX_OCTETS {
            return Err(Problems::from(CursorScopeError::TooLong));
        }
        Ok(Self(Box::from(bytes)))
    }

    /// The octets.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for CursorScope {
    /// Writes the number of octets only: a server may build them from content, so they are kept
    /// out of logs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CursorScope({} octets)", self.0.len())
    }
}

/// What a cursor belongs to: an account, one of its services and a scope within the service.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CursorKey {
    account: Id<Account>,
    service: Service,
    scope: CursorScope,
}

impl CursorKey {
    /// The key of the cursor of `scope` in `service` of `account`.
    #[must_use]
    pub const fn new(account: Id<Account>, service: Service, scope: CursorScope) -> Self {
        Self {
            account,
            service,
            scope,
        }
    }

    /// The account the cursor belongs to.
    #[must_use]
    pub const fn account(&self) -> Id<Account> {
        self.account
    }

    /// The service the cursor belongs to.
    #[must_use]
    pub const fn service(&self) -> Service {
        self.service
    }

    /// The scope within the service.
    #[must_use]
    pub const fn scope(&self) -> &CursorScope {
        &self.scope
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_holds_one_to_4096_octets() {
        assert_eq!(
            Cursor::from_bytes(&[]),
            Err(Problems::from(CursorError::Empty)),
            "no octets is refused",
        );
        let longest = vec![7_u8; CURSOR_MAX_OCTETS];
        assert_eq!(
            Cursor::from_bytes(&longest).map(|cursor| cursor.as_bytes().len()),
            Ok(4_096),
            "4,096 octets are kept",
        );
        let too_long = vec![7_u8; CURSOR_MAX_OCTETS + 1];
        assert_eq!(
            Cursor::from_bytes(&too_long),
            Err(Problems::from(CursorError::TooLong)),
            "4,097 octets are refused",
        );
    }

    #[test]
    fn a_cursor_scope_holds_one_to_1024_octets() {
        assert_eq!(
            CursorScope::from_bytes(&[]),
            Err(Problems::from(CursorScopeError::Empty)),
            "no octets is refused",
        );
        let longest = vec![7_u8; CURSOR_SCOPE_MAX_OCTETS];
        assert_eq!(
            CursorScope::from_bytes(&longest).map(|scope| scope.as_bytes().len()),
            Ok(1_024),
            "1,024 octets are kept",
        );
        let too_long = vec![7_u8; CURSOR_SCOPE_MAX_OCTETS + 1];
        assert_eq!(
            CursorScope::from_bytes(&too_long),
            Err(Problems::from(CursorScopeError::TooLong)),
            "1,025 octets are refused",
        );
    }

    #[test]
    fn the_octets_read_back_as_given() {
        let bytes = [0_u8, 255, 3, 0];
        assert_eq!(
            Cursor::from_bytes(&bytes).map(|cursor| cursor.as_bytes().to_vec()),
            Ok(bytes.to_vec()),
            "a cursor",
        );
        assert_eq!(
            CursorScope::from_bytes(&bytes).map(|scope| scope.as_bytes().to_vec()),
            Ok(bytes.to_vec()),
            "a scope",
        );
    }

    #[test]
    fn debug_prints_only_the_length() {
        let cursor = Cursor::from_bytes(b"secret").unwrap();
        let scope = CursorScope::from_bytes(b"secret").unwrap();
        let key = CursorKey::new(Id::from_raw(1).unwrap(), Service::MailStore, scope.clone());
        assert_eq!(format!("{cursor:?}"), "Cursor(6 octets)", "a cursor");
        assert_eq!(format!("{scope:?}"), "CursorScope(6 octets)", "a scope");
        assert!(!format!("{key:?}").contains("secret"), "a key");
    }

    #[test]
    fn a_key_returns_its_parts_and_orders_by_account_service_scope() {
        let account = Id::from_raw(1).unwrap();
        let a = CursorScope::from_bytes(b"a").unwrap();
        let b = CursorScope::from_bytes(b"b").unwrap();
        let key = CursorKey::new(account, Service::Submission, a.clone());
        assert_eq!(key.account(), account, "account");
        assert_eq!(key.service(), Service::Submission, "service");
        assert_eq!(key.scope(), &a, "scope");
        assert!(
            key < CursorKey::new(account, Service::Submission, b),
            "scope orders"
        );
        assert!(
            CursorKey::new(account, Service::MailStore, a.clone()) < key,
            "service orders before scope",
        );
        assert!(
            CursorKey::new(Id::from_raw(2).unwrap(), Service::MailStore, a) > key,
            "account orders first",
        );
    }
}
