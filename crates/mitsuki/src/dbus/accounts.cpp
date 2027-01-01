#include <QtCore/QByteArray>
#include <QtCore/QString>
#include <QtCore/QVariantList>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>
#include <QtDBus/QDBusObjectPath>
#include <QtDBus/QDBusVariant>
#include <unistd.h>

namespace {

constexpr int kTimeoutMs = 1000;

QVariant call(const QString& path, const char* iface, const char* method, const QVariantList& args) {
    QDBusMessage msg = QDBusMessage::createMethodCall(
        QStringLiteral("org.freedesktop.Accounts"),
        path,
        QString::fromLatin1(iface),
        QString::fromLatin1(method));
    msg.setArguments(args);
    const QDBusMessage reply = QDBusConnection::systemBus().call(msg, QDBus::Block, kTimeoutMs);
    return reply.type() == QDBusMessage::ReplyMessage ? reply.arguments().value(0) : QVariant();
}

} // namespace

extern "C" const char* mitsuki_accounts_icon_file() {
    static QByteArray icon;
    const QVariant user = call(
        QStringLiteral("/org/freedesktop/Accounts"), "org.freedesktop.Accounts", "FindUserById",
        {static_cast<qlonglong>(getuid())});
    if (!user.isValid()) {
        return "";
    }
    const QVariant value = call(
        user.value<QDBusObjectPath>().path(), "org.freedesktop.DBus.Properties", "Get",
        {QStringLiteral("org.freedesktop.Accounts.User"), QStringLiteral("IconFile")});
    icon = value.value<QDBusVariant>().variant().toString().toUtf8();
    return icon.constData();
}
