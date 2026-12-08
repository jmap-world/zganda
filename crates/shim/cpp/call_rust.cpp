// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

#include "call_rust.h"

// The generated header defines `Callback` and its `run` method. It includes `call_rust.h`
// itself, so the declaration above it must not need the full type.
#include "zganda-shim/src/lib.cxx.h"

void zganda_call_rust(const Callback &callback)
{
    callback.run();
}
