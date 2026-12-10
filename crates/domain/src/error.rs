// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The crate's one error type, which wraps the error of each module.
//!
//! Every failure of this crate is the caller's: the value given is not valid, and giving it again
//! fails again.

use crate::id::IdError;
use crate::problems::Problems;
use crate::server_ref::ServerRefError;

/// Why a value of the domain could not be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    /// A local identifier is not valid.
    #[error(transparent)]
    Id(#[from] Problems<IdError>),
    /// A server reference is not valid.
    #[error(transparent)]
    ServerRef(#[from] Problems<ServerRefError>),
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
