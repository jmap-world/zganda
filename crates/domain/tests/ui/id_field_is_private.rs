// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

use core::marker::PhantomData;
use core::num::NonZeroU64;

use zganda_domain::id::Id;

fn main() {
    let _id = Id::<u8>(NonZeroU64::MIN, PhantomData);
}
