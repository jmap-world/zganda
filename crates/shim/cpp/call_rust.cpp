// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#include "call_rust.h"

// The generated header defines `Callback` and its `run` method. It includes `call_rust.h`
// itself, so the declaration above it must not need the full type.
#include "zganda-shim/src/lib.cxx.h"

void zganda_call_rust(const Callback &callback)
{
    callback.run();
}
