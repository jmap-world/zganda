// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#include "refusing_factory.h"

#include <QQmlEngine>

#if QT_CONFIG(qml_network)

#include <QMetaObject>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QNetworkRequest>
#include <QString>

namespace
{

// A reply that is finished before anyone sees it, with an error and no data. Its signals are
// queued, so that a caller connecting to them after the request returns still receives them.
class RefusedReply final : public QNetworkReply
{
public:
    RefusedReply(QNetworkAccessManager::Operation operation, const QNetworkRequest &request, QObject *parent)
        : QNetworkReply(parent)
    {
        setRequest(request);
        setUrl(request.url());
        setOperation(operation);
        setError(QNetworkReply::ProtocolUnknownError, QStringLiteral("zganda refuses every network request"));
        setFinished(true);
        open(QIODevice::ReadOnly);
        QMetaObject::invokeMethod(
            this,
            [this] {
                Q_EMIT errorOccurred(QNetworkReply::ProtocolUnknownError);
                Q_EMIT finished();
            },
            Qt::QueuedConnection);
    }

    void abort() override
    {
    }

protected:
    qint64 readData(char *, qint64) override
    {
        return -1;
    }
};

// Never opens a connection: every request, whatever its scheme or operation, becomes a refused
// reply. The outgoing data of an upload is not read.
class RefusingNetworkAccessManager final : public QNetworkAccessManager
{
public:
    using QNetworkAccessManager::QNetworkAccessManager;

protected:
    QNetworkReply *createRequest(Operation operation, const QNetworkRequest &request, QIODevice *) override
    {
        return new RefusedReply(operation, request, this);
    }
};

}

QNetworkAccessManager *zganda::RefusingNetworkAccessManagerFactory::create(QObject *parent)
{
    return new RefusingNetworkAccessManager(parent);
}

void zganda_install_refusing_factory(QQmlEngine &engine)
{
    // The engine does not own its factory, and may create managers until it is destroyed.
    static zganda::RefusingNetworkAccessManagerFactory factory;
    engine.setNetworkAccessManagerFactory(&factory);
}

#else

void zganda_install_refusing_factory(QQmlEngine &)
{
}

#endif
