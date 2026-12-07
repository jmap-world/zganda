// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// Why this is C++ and not Rust: QQmlNetworkAccessManagerFactory is not a QObject, so CXX-Qt
// cannot subclass it (docs/REGISTER.md, "Shim files"). Everything else in zganda is Rust.
//
// The QML engine fetches remote content (an Image's source, an <img> in rich text) through the
// network access manager its factory creates. This factory's manager refuses every request
// without sending anything: no mail opened in zganda reaches the network behind the user's back.

#pragma once

#include <QQmlNetworkAccessManagerFactory>

class QNetworkAccessManager;
class QObject;
class QQmlEngine;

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

// Installs the refusing factory on the engine. Call it before the engine loads any QML: the
// engine creates its managers on first use. The factory lives for the whole process.
void zganda_install_refusing_factory(QQmlEngine &engine);
