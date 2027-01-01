// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A value whose type the holder does not name.

use core::any::Any;
use core::fmt;

use crate::plain::Plain;

/// What a [`Value`] can do with the value it holds, whatever its type.
trait Erased: Any + Send + fmt::Debug {
    fn clone_value(&self) -> Box<dyn Erased>;

    /// Whether `other` has the same type and is equal.
    fn equals(&self, other: &dyn Any) -> bool;
}

impl<T: Plain> Erased for T {
    fn clone_value(&self) -> Box<dyn Erased> {
        Box::new(self.clone())
    }

    fn equals(&self, other: &dyn Any) -> bool {
        other.downcast_ref::<Self>() == Some(self)
    }
}

/// A boxed [`Plain`] value, which is itself plain.
///
/// `Value` meets the bound of `Erased` itself, so the methods are called on what the box holds,
/// through an explicit `*self.0`.
pub(crate) struct Value(Box<dyn Erased>);

impl Value {
    pub(crate) fn new<T: Plain>(value: T) -> Self {
        Self(Box::new(value))
    }

    /// The value, if it is a `T`.
    pub(crate) fn take<T: Plain>(self) -> Option<T> {
        let any: Box<dyn Any> = self.0;
        any.downcast::<T>().ok().map(|value| *value)
    }
}

impl Clone for Value {
    fn clone(&self) -> Self {
        Self((*self.0).clone_value())
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        (*self.0).equals(&*other.0)
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_equals_only_the_same_type_and_value() {
        let value = Value::new(3_u32);
        assert_eq!(value.clone(), value, "a clone is equal");
        assert_eq!(Value::new(3_u32), value, "the same type and value");
        assert_ne!(Value::new(4_u32), value, "another value");
        assert_ne!(Value::new(3_u64), value, "another type");
        assert_eq!(
            format!("{value:?}"),
            format!("{:?}", 3_u32),
            "the inner value is printed"
        );
    }

    #[test]
    fn a_value_gives_back_its_own_type_alone() {
        assert_eq!(Value::new(3_u32).take::<u32>(), Some(3), "its own type");
        assert_eq!(Value::new(3_u32).take::<u64>(), None, "another type");
    }
}
