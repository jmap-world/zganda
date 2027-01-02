// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A window's frame as QML reads it: each value of the core's as the window object's, and back for
//! what QML hands to a method, and the writing of each property.

use core::pin::Pin;

use cxx_qt::CxxQtType as _;
use cxx_qt_lib::QList;
use zganda_app::{Details, Divider, Frame, Notice, ReadingPane, Span, TreePane};

use super::window_object::qobject;
use crate::write::write_if_differs;

/// Every variant of an enum, in an array. It builds only while each variant is listed, as the
/// `match` has no arm for any other.
macro_rules! every {
    ($kind:ident: $($variant:ident),+) => {{
        const _: fn($kind) = |kind| match kind {
            $($kind::$variant => {})+
        };
        [$($kind::$variant),+]
    }};
}
#[cfg(feature = "testing")]
pub(crate) use every;

/// A place of the reading pane as QML names it.
pub(super) const fn place_code(place: ReadingPane) -> qobject::ReadingPane {
    match place {
        ReadingPane::Beside => qobject::ReadingPane::Beside,
        ReadingPane::Below => qobject::ReadingPane::Below,
        ReadingPane::Hidden => qobject::ReadingPane::Hidden,
    }
}

/// The place QML named, if it is one.
pub(super) fn place_of(code: qobject::ReadingPane) -> Option<ReadingPane> {
    every!(ReadingPane: Beside, Below, Hidden)
        .into_iter()
        .find(|&place| place_code(place) == code)
}

/// What the details panel does, as QML names it.
pub(super) const fn details_code(details: Details) -> qobject::Details {
    match details {
        Details::Automatic => qobject::Details::Automatic,
        Details::Open => qobject::Details::Open,
        Details::Closed => qobject::Details::Closed,
    }
}

/// What QML asked of the details panel, if it is something the panel does.
pub(super) fn details_of(code: qobject::Details) -> Option<Details> {
    every!(Details: Automatic, Open, Closed)
        .into_iter()
        .find(|&details| details_code(details) == code)
}

/// A divider as QML names it.
const fn divider_code(divider: Divider) -> qobject::Divider {
    match divider {
        Divider::Tree => qobject::Divider::TreeDivider,
        Divider::List => qobject::Divider::ListDivider,
        Divider::ListBelow => qobject::Divider::ListBelowDivider,
    }
}

/// The divider QML named, if it is one.
pub(super) fn divider_of(code: qobject::Divider) -> Option<Divider> {
    every!(Divider: Tree, List, ListBelow)
        .into_iter()
        .find(|&divider| divider_code(divider) == code)
}

/// A notice as QML names it.
pub(crate) const fn notice_code(notice: Notice) -> qobject::Notice {
    match notice {
        Notice::LogFolderNotOpened => qobject::Notice::LogFolderNotOpened,
    }
}

/// The notice QML named, if it is one.
pub(super) fn notice_of(code: qobject::Notice) -> Option<Notice> {
    every!(Notice: LogFolderNotOpened)
        .into_iter()
        .find(|&notice| notice_code(notice) == code)
}

/// A size as QML reads it; 0 for none, which is half of what there is.
pub(super) fn tenths(size: Option<Span>) -> i32 {
    size.map_or(0_i32, |span| i32::from(span.tenths()))
}

/// Writes every property of the frame.
pub(super) fn show_frame(mut shown: Pin<&mut qobject::ZgandaWindow>, frame: Frame) {
    let Frame {
        reading_pane,
        tree,
        details,
        tree_width,
        list_width,
        list_height,
        notices,
    } = frame;
    show_place(shown.as_mut(), reading_pane);
    show_tree_pane(shown.as_mut(), tree);
    show_details(shown.as_mut(), details);
    show_tree_width(shown.as_mut(), tree_width);
    show_list_width(shown.as_mut(), list_width);
    show_list_height(shown.as_mut(), list_height);
    show_notices(shown, &notices);
}

/// Shows where the reading pane is.
pub(super) fn show_place(mut shown: Pin<&mut qobject::ZgandaWindow>, place: ReadingPane) {
    if write_if_differs(
        &mut shown.as_mut().rust_mut().reading_pane,
        place_code(place),
    ) {
        shown.reading_pane_changed();
    }
}

/// Shows whether the tree of mailboxes shows.
pub(super) fn show_tree_pane(mut shown: Pin<&mut qobject::ZgandaWindow>, tree: TreePane) {
    let visible = match tree {
        TreePane::Shown => true,
        TreePane::Hidden => false,
    };
    if write_if_differs(&mut shown.as_mut().rust_mut().tree_shown, visible) {
        shown.tree_shown_changed();
    }
}

/// Shows what the details panel does.
pub(super) fn show_details(mut shown: Pin<&mut qobject::ZgandaWindow>, details: Details) {
    if write_if_differs(
        &mut shown.as_mut().rust_mut().details,
        details_code(details),
    ) {
        shown.details_changed();
    }
}

/// Shows the width of the tree of mailboxes.
pub(super) fn show_tree_width(mut shown: Pin<&mut qobject::ZgandaWindow>, width: Span) {
    if write_if_differs(
        &mut shown.as_mut().rust_mut().tree_width,
        tenths(Some(width)),
    ) {
        shown.tree_width_changed();
    }
}

/// Shows the width of the message list.
pub(super) fn show_list_width(mut shown: Pin<&mut qobject::ZgandaWindow>, width: Span) {
    if write_if_differs(
        &mut shown.as_mut().rust_mut().list_width,
        tenths(Some(width)),
    ) {
        shown.list_width_changed();
    }
}

/// Shows the height of the message list.
pub(super) fn show_list_height(mut shown: Pin<&mut qobject::ZgandaWindow>, height: Option<Span>) {
    if write_if_differs(&mut shown.as_mut().rust_mut().list_height, tenths(height)) {
        shown.list_height_changed();
    }
}

/// Shows the window's notices, the oldest first.
pub(super) fn show_notices(mut shown: Pin<&mut qobject::ZgandaWindow>, notices: &[Notice]) {
    let codes: QList<i32> = notices
        .iter()
        .map(|&notice| notice_code(notice).repr)
        .collect();
    if write_if_differs(&mut shown.as_mut().rust_mut().notices, codes) {
        shown.notices_changed();
    }
}
