// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! What only test programs use, built with the feature `testing`.
//!
//! Qt's model tester, a recorder of a model's `dataChanged`, a stall detector of the event loop,
//! and an application object to run them under. The shipped program is built without the feature, so it links neither Qt Test nor these
//! declarations.

// Each bridge file sits in `src/` beside the crate's other bridges, as CXX-Qt builds a QML
// module only from bridge files in one directory, and every bridge of the crate is built with
// the module.
#[path = "test_application.rs"]
pub mod app;
#[path = "spy.rs"]
pub mod spy;
#[path = "stall.rs"]
pub mod stall;
#[path = "tester.rs"]
pub mod tester;
