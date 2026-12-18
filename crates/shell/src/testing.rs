// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! What only test programs use, built with the feature `testing`.
//!
//! Qt's model tester, a recorder of a model's `dataChanged`, a stall detector of the event loop,
//! a probe that measures the lists in a window, a reader of a window's accessible tree, and an
//! application object to run them under.
//! The shipped program is built without the feature, so it links neither Qt Test nor these
//! declarations.

// `measure` is the measuring probe's code, plain Rust beside its bridge `probe`, `tester` the
// code that attaches Qt's model tester, beside its bridge `model_tester`, and `accessibility` the
// code that walks the accessible tree, beside its bridge `accessible`.
//
// Each bridge file sits in `src/` beside the crate's other bridges, as CXX-Qt builds a QML
// module only from bridge files in one directory, and every bridge of the crate is built with
// the module.
pub mod accessibility;
#[path = "accessible.rs"]
#[expect(
    clippy::shadow_reuse,
    reason = "this style lint fires in cxx's expansion of `text`, which takes its argument by \
              value, not in our code; the file holds declarations only"
)]
pub mod accessible;
#[path = "test_application.rs"]
pub mod app;
pub mod measure;
#[path = "model_tester.rs"]
#[expect(
    clippy::shadow_reuse,
    reason = "this style lint fires in cxx's expansion of the tester's constructor, which takes \
              its arguments by value, not in our code; the file holds declarations only"
)]
pub mod model_tester;
#[path = "measure_probe.rs"]
#[expect(
    clippy::shadow_reuse,
    clippy::multiple_inherent_impl,
    clippy::must_use_candidate,
    missing_debug_implementations,
    reason = "these style lints fire in CXX-Qt's expansion of the `frameSwapped` signal \
              declaration, not in our code; the file holds declarations only"
)]
pub mod probe;
#[path = "spy.rs"]
pub mod spy;
#[path = "stall.rs"]
pub mod stall;
pub mod tester;
