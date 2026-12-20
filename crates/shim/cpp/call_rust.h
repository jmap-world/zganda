// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Why this is C++: it exists only for `zganda-test-abort`'s `from-cpp` mode, which must show
// what a panic does in Rust that C++ called. No other program calls it.

#pragma once

// Defined in Rust; the bridge's generated header declares it in full.
struct Callback;

// Runs the Rust callback it is given, once, from C++.
void zganda_call_rust(const Callback &callback);
