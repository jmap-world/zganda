// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A server's own identifier of an entity.
//!
//! A server names each entity in its own way. The reference is kept as opaque bytes, compared
//! byte by byte and never read as text or number here, so that no form of one server is assumed
//! of another.

use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;

use crate::problems::Problems;

/// The most octets a server reference holds.
///
/// JMAP allows 255 (RFC 8620 §1.2). The larger bound leaves a backend room to join several of a
/// server's values into one reference.
pub const SERVER_REF_MAX_OCTETS: usize = 1_024;

/// A server's identifier of a `K`: one to [`SERVER_REF_MAX_OCTETS`] opaque octets.
///
/// Its traits are written by hand, so that none of them is asked of `K`, which is a marker only.
/// It has no text form, since the octets need not be text.
pub struct ServerRef<K>(Box<[u8]>, PhantomData<fn() -> K>);

/// Why octets are not a server reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
pub enum ServerRefError {
    /// There are no octets.
    #[error("a server reference holds at least one octet")]
    Empty,
    /// There are more than [`SERVER_REF_MAX_OCTETS`] octets.
    #[error("a server reference holds at most {SERVER_REF_MAX_OCTETS} octets")]
    TooLong,
}

impl<K> ServerRef<K> {
    /// The reference made of a copy of `bytes`.
    ///
    /// # Errors
    ///
    /// [`ServerRefError::Empty`] when `bytes` is empty, and [`ServerRefError::TooLong`] when it
    /// holds more than [`SERVER_REF_MAX_OCTETS`] octets.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Problems<ServerRefError>> {
        if bytes.is_empty() {
            return Err(Problems::from(ServerRefError::Empty));
        }
        if bytes.len() > SERVER_REF_MAX_OCTETS {
            return Err(Problems::from(ServerRefError::TooLong));
        }
        Ok(Self(Box::from(bytes), PhantomData))
    }

    /// The reference's octets.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl<K> Clone for ServerRef<K> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<K> PartialEq for ServerRef<K> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<K> Eq for ServerRef<K> {}

impl<K> PartialOrd for ServerRef<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K> Ord for ServerRef<K> {
    /// Orders references by their octets, as bytes, not as text.
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<K> Hash for ServerRef<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<K> fmt::Debug for ServerRef<K> {
    /// Writes the number of octets only. The octets are a server's to interpret, and some
    /// servers build them from content, so they are kept out of logs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ServerRef({} octets)", self.0.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_reference_holds_one_to_1024_octets() {
        assert_eq!(
            ServerRef::<()>::from_bytes(&[]),
            Err(Problems::from(ServerRefError::Empty)),
            "no octets is refused",
        );
        assert_eq!(
            ServerRef::<()>::from_bytes(b"a").map(|server_ref| server_ref.as_bytes().to_vec()),
            Ok(b"a".to_vec()),
            "one octet is kept",
        );
        let longest = vec![7_u8; SERVER_REF_MAX_OCTETS];
        assert_eq!(
            ServerRef::<()>::from_bytes(&longest).map(|server_ref| server_ref.as_bytes().len()),
            Ok(SERVER_REF_MAX_OCTETS),
            "1,024 octets are kept",
        );
        let too_long = vec![7_u8; SERVER_REF_MAX_OCTETS + 1];
        assert_eq!(
            ServerRef::<()>::from_bytes(&too_long),
            Err(Problems::from(ServerRefError::TooLong)),
            "1,025 octets are refused",
        );
    }

    #[test]
    fn a_server_reference_debug_prints_only_its_length() {
        let server_ref = ServerRef::<()>::from_bytes(b"secret").unwrap();
        assert_eq!(
            format!("{server_ref:?}"),
            "ServerRef(6 octets)",
            "the octets do not appear in the debug form",
        );
    }

    fn hash_of<T: Hash>(value: &T) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn references_compare_and_hash_by_their_octets() {
        let a = ServerRef::<()>::from_bytes(b"a").unwrap();
        let b = ServerRef::<()>::from_bytes(b"b").unwrap();
        assert_eq!(a, a.clone(), "the same octets");
        assert_ne!(a, b, "other octets");
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Less), "ordered by octets");
        assert_eq!(
            hash_of(&a),
            hash_of(&a.clone()),
            "equal references hash alike"
        );
        assert_ne!(hash_of(&a), hash_of(&b), "the octets are hashed");
    }
}
