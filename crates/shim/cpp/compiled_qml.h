// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Why this is C++: the QML engine's table of compiled files can be read only through Qt's private
// C++ API. Only test programs use it, so it is built with the feature `testing` alone.

#pragma once

#include <cstddef>

class QUrl;

// How many functions and bindings of the QML file at `url` were compiled to C++ and registered
// with the QML engine: 0 when nothing is registered for the URL, or only bytecode is.
std::size_t zganda_compiled_function_count(const QUrl &url);
