#include "backend.h"

#include <QGuiApplication>
#include <QQmlContext>
#include <QQmlError>
#include <QQuickView>
#include <QUrl>

#include <cstdio>

int main(int argc, char *argv[])
{
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE"))
        qputenv("QT_QUICK_CONTROLS_STYLE", "Basic");

    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("MCHOSE"));
    app.setOrganizationName(QStringLiteral("mchose-linux"));

    QQuickView view;
    Backend backend;
    QObject::connect(&app, &QGuiApplication::aboutToQuit, &backend,
                     [&backend] { backend.shutdown(); });
    view.rootContext()->setContextProperty("backend", &backend);
    view.setSource(QUrl(QStringLiteral("qrc:/Main.qml")));

    if (view.status() == QQuickView::Error) {
        for (const QQmlError &error : view.errors())
            std::fprintf(stderr, "%s\n", qPrintable(error.toString()));
        return 1;
    }

    view.setTitle(QStringLiteral("MCHOSE"));
    view.setResizeMode(QQuickView::SizeRootObjectToView);
    view.resize(980, 820);
    view.setMinimumSize(QSize(760, 600));
    view.show();

    backend.refresh();
    const int status = app.exec();
    view.setSource(QUrl());
    backend.shutdown();
    return status;
}
