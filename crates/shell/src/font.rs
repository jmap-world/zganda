// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The application's font, which the text size of the program scales.
//!
//! Each size is worked out from the font the program started with, never from the one in force, so
//! that the rounding of one step is not carried into the next.

use core::cell::OnceCell;
use std::ptr;

use cxx_qt_lib::{QFont, QString};

use crate::kde::ffi::QApplication;

thread_local! {
    /// The font the application started with, on the GUI thread.
    static AT_START: OnceCell<QFont> = const { OnceCell::new() };
}

/// The application's font. The application object must exist.
#[must_use]
pub fn application() -> QFont {
    QApplication::font()
}

/// The font the application started with. The first call keeps it, so start-up makes that call
/// before anything changes the font.
pub(crate) fn at_start() -> QFont {
    AT_START.with(|kept| kept.get_or_init(application).clone())
}

/// Gives the application the font it started with at `percent` of its size.
pub(crate) fn zoom(percent: u16) {
    let font = scaled(&at_start(), percent);
    // SAFETY: a null class name is allowed, and means every widget.
    unsafe {
        QApplication::set_font(&font, ptr::null());
    }
}

/// `start` at `percent` of its size, in the unit its size is given in: pixels or points.
#[must_use]
pub fn scaled(start: &QFont, percent: u16) -> QFont {
    let mut font = start.clone();
    if percent == 100_u16 {
        return font;
    }
    let pixels = start.pixel_size();
    if pixels > 0_i32 {
        // Rounded to the nearest pixel, and never to none.
        let share = pixels
            .saturating_mul(i32::from(percent))
            .saturating_add(50_i32)
            .checked_div(100_i32)
            .unwrap_or(pixels);
        font.set_pixel_size(share.max(1_i32));
        return font;
    }
    // Qt's binding gives a size in points as a whole number only, and sets none. The text form of
    // a font holds it in full, as its second field. The family is the first, written as it is: one
    // with a comma would move the size, and Qt refuses to read an empty one. So the text is made
    // and read with a plain name in its place, and the families are put back afterwards.
    let families = start.families();
    font.set_family(&QString::from("plain"));
    let text = font.to_string();
    let mut fields: Vec<String> = text.split(',').map(str::to_owned).collect();
    if let Some(field) = fields.get_mut(1)
        && let Ok(points) = field.parse::<f64>()
    {
        *field = (points * f64::from(percent) / 100.0_f64).to_string();
        // Qt refuses only text it did not write, and the font then keeps its size.
        let _: bool = font.from_string(&QString::from(&fields.join(",")));
    }
    font.set_families(&families);
    font
}
