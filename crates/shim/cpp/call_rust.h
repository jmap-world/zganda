// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// Why this is C++: it exists only for `zganda-test-abort`'s `from-cpp` mode, which must show
// what a panic does in Rust that C++ called (spec §9.6). No other program calls it.

#pragma once

#include "rust/cxx.h"

// Calls the Rust function it is given, once, from C++.
inline void zganda_call_rust(rust::Fn<void()> function)
{
    function();
}
