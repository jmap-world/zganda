// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The seal of this crate's traits that other crates must not implement.
//!
//! The seal holds by convention only: a crate outside this one can name it, and must not
//! implement it. It is public, and hidden from the documentation, because a trait that is
//! private, or public inside a private module, cannot be a supertrait of a public trait without
//! the `unnameable_types` lint firing. It becomes a seal the compiler checks once a trait can be
//! declared implementable only inside its crate (RFC 3323, `impl(crate) trait`).

/// A type this crate lets implement its sealed traits.
pub trait Sealed {}
