// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// Why this is C++: it exists only for `zganda-test-abort`'s `from-cpp` mode, which must show
// what a panic does in Rust that C++ called. No other program calls it.

#pragma once

// Defined in Rust; the bridge's generated header declares it in full.
struct Callback;

// Runs the Rust callback it is given, once, from C++.
void zganda_call_rust(const Callback &callback);
