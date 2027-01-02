// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Never loaded. It names the QML modules the program reaches only at run time, so that the import
// scanner links them into a program whose QML modules are static libraries: those of the Qt Quick
// Controls style, which is chosen by name, and those a test imports in QML it writes as it runs.
import QtQuick
import QtQuick.Controls
import QtQuick.Templates
import Qt.labs.platform
import org.kde.desktop
import org.kde.desktop.private
import org.kde.kirigami.actioncollection
import org.kde.kirigami.settings
import org.kde.kitemmodels
import org.kde.qqc2desktopstyle.private
import org.kde.sonnet

Item {}
