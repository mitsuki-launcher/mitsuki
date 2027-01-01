#include <QtCore/QByteArray>
#include <QtCore/QString>
#include <QtCore/QVariantList>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>

namespace {

constexpr int kTimeoutMs = 5000;

QDBusMessage call(const char* method, const QVariantList& args = {}) {
    QDBusMessage msg = QDBusMessage::createMethodCall(
        QStringLiteral("org.freedesktop.login1"),
        QStringLiteral("/org/freedesktop/login1"),
        QStringLiteral("org.freedesktop.login1.Manager"),
        QString::fromLatin1(method));
    msg.setArguments(args);
    return QDBusConnection::systemBus().call(msg, QDBus::Block, kTimeoutMs);
}

} // namespace

extern "C" bool mitsuki_login1_allows(const char* method) {
    const QDBusMessage reply = call(method);
    return reply.type() == QDBusMessage::ReplyMessage
        && reply.arguments().value(0).toString() == QLatin1String("yes");
}

extern "C" const char* mitsuki_login1_request(const char* method) {
    static QByteArray error;
    const bool interactive = false;
    const QDBusMessage reply = call(method, QVariantList{QVariant(interactive)});
    error = reply.type() == QDBusMessage::ErrorMessage ? reply.errorMessage().toUtf8() : QByteArray();
    return error.constData();
}
