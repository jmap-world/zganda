// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#include "compiled_qml.h"

#include <QUrl>

#include <QtQml/private/qqmlmetatype_p.h>

std::size_t zganda_compiled_function_count(const QUrl &url)
{
    auto status = QQmlMetaType::CachedUnitLookupError::NoError;
    const QQmlPrivate::CachedQmlUnit *unit = QQmlMetaType::findCachedCompilationUnit(url, QQmlMetaType::AcceptUntyped, &status);
    if (unit == nullptr || unit->aotCompiledFunctions == nullptr) {
        return 0;
    }
    // An entry with no function ends the array.
    std::size_t count = 0;
    while (unit->aotCompiledFunctions[count].functionPtr != nullptr) {
        ++count;
    }
    return count;
}
