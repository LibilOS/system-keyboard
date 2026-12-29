// Unión mínima entre QML y el núcleo en Rust del teclado de LibilOS.
#include <LayerShellQt/Shell>
#include <LayerShellQt/Window>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickWindow>

#include "ensayo.h"

extern "C" {
void libilos_teclado_iniciar(void (*f)(void *, const char *), void *ctx);
void libilos_teclado_orden(const char *texto);
}

class Nucleo : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool depura MEMBER depura CONSTANT)
    Q_PROPERTY(QString base MEMBER base CONSTANT)
public:
    Q_INVOKABLE void orden(const QVariantMap &m) {
        libilos_teclado_orden(QJsonDocument(QJsonObject::fromVariantMap(m)).toJson(QJsonDocument::Compact).constData());
    }
    // Coloca el teclado sobre la interfaz del sistema. Debe llamarse antes de mostrarlo.
    Q_INVOKABLE void capa(QQuickWindow *w, int alto) {
        using L = LayerShellQt::Window;
        auto *l = L::get(w);
        l->setLayer(L::LayerOverlay);
        l->setExclusiveZone(base == QLatin1String("debian") ? alto : -1);
        l->setKeyboardInteractivity(L::KeyboardInteractivityNone);
        l->setScope(QStringLiteral("libilos-teclado"));
        l->setAnchors(L::Anchors(L::AnchorLeft) | L::AnchorRight | L::AnchorBottom);
#ifdef CAPA_CON_MEDIDA
        l->setDesiredSize(QSize(0, alto));
#endif
        if (alto > 0) w->setHeight(alto);
    }
    bool depura = qEnvironmentVariableIsSet("LIBILOS_DEPURA");
    QString base = qEnvironmentVariable("LIBILOS_BASE", QStringLiteral("debian"));
    static void recibir(void *yo, const char *texto) {
        const QByteArray b(texto);
        QMetaObject::invokeMethod(static_cast<Nucleo *>(yo), [yo, b] {
            emit static_cast<Nucleo *>(yo)->evento(QJsonDocument::fromJson(b).object().toVariantMap());
        }, Qt::QueuedConnection);
    }
signals:
    void evento(const QVariantMap &m);
};

int main(int argc, char **argv) {
    qputenv("QT_QPA_PLATFORM", "wayland");
    LayerShellQt::Shell::useLayerShell();
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("libilos-keyboard"));
    app.setDesktopFileName(QStringLiteral("org.libilos.Teclado"));
    app.setQuitOnLastWindowClosed(false);
    const int f = QFontDatabase::addApplicationFont(QStringLiteral(":/fuentes/Gabarito.ttf"));
    if (f >= 0) app.setFont(QFont(QFontDatabase::applicationFontFamilies(f).value(0)));
    QQuickWindow::setTextRenderType(QQuickWindow::QtTextRendering);
    QQuickWindow::setDefaultAlphaBuffer(true);

    Nucleo n;
    QQmlApplicationEngine e;
    e.rootContext()->setContextProperty(QStringLiteral("nucleo"), &n);
    e.load(QUrl(QStringLiteral("qrc:/qml/TecladoApp.qml")));
    if (e.rootObjects().isEmpty()) return 1;
    if (const auto r = qgetenv("LIBILOS_PRUEBA"); !r.isEmpty()) {
        ensayo::servir(QString::fromUtf8(r), &n, [&n](const QVariantMap &m) { emit n.evento(m); });
    }
    libilos_teclado_iniciar(&Nucleo::recibir, &n);
    const int r = app.exec();
    _exit(r);
}
#include "main.moc"
