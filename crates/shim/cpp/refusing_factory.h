// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Why this is C++ and not Rust: QQmlNetworkAccessManagerFactory is not a QObject, so CXX-Qt
// cannot subclass it. Everything else in zganda is Rust.
//
// The QML engine fetches remote content (an Image's source, an <img> in rich text) through the
// network access manager its factory creates. This factory's manager refuses every request
// without sending anything: no mail opened in zganda reaches the network behind the user's back.

#pragma once

#include <QtQml/qtqmlglobal.h>

class QNetworkAccessManager;
class QObject;
class QQmlEngine;

// A Qt built without the feature `qml-network` gives its QML engine no way to the network and
// has no factory to replace: there the class below does not exist, and installing does nothing.
#if QT_CONFIG(qml_network)

#include <QQmlNetworkAccessManagerFactory>

namespace zganda
{

// Creates managers that answer every request with a reply already finished with
// QNetworkReply::ProtocolUnknownError. Stateless, so safe to call from the engine's threads.
class RefusingNetworkAccessManagerFactory final : public QQmlNetworkAccessManagerFactory
{
public:
    QNetworkAccessManager *create(QObject *parent) override;
};

}

#endif

// Installs the refusing factory on the engine. Call it before the engine loads any QML: the
// engine creates its managers on first use. The factory lives for the whole process.
void zganda_install_refusing_factory(QQmlEngine &engine);
