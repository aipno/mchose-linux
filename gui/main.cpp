#include "backend.h"

#include <QFont>
#include <QGuiApplication>
#include <QIcon>
#include <QImage>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlError>
#include <QQuickWindow>
#include <QTimer>
#include <QUrl>

#include <cstdio>
#include <functional>
#include <memory>

int main(int argc, char *argv[])
{
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE"))
        qputenv("QT_QUICK_CONTROLS_STYLE", "Basic");

    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("MCHOSE HUB"));
    app.setApplicationVersion(QStringLiteral("0.1.0"));
    app.setOrganizationName(QStringLiteral("mchose-linux"));
    app.setWindowIcon(QIcon(QStringLiteral(":/qt/qml/MchoseGui/icons/app-icon.svg")));

    QFont font;
    font.setFamilies({QStringLiteral("MiSans"), QStringLiteral("Noto Sans CJK SC"),
                      QStringLiteral("Noto Sans"), QStringLiteral("sans-serif")});
    font.setPixelSize(14);
    app.setFont(font);

    Backend backend;
    QObject::connect(&app, &QGuiApplication::aboutToQuit, &backend,
                     [&backend] { backend.shutdown(); });

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("backend", &backend);
    QObject::connect(
        &engine, &QQmlApplicationEngine::objectCreationFailed, &app,
        [] { QCoreApplication::exit(-1); }, Qt::QueuedConnection);
    QObject::connect(&engine, &QQmlEngine::warnings, &engine,
                     [](const QList<QQmlError> &warnings) {
                         for (const QQmlError &error : warnings)
                             std::fprintf(stderr, "%s\n", qPrintable(error.toString()));
                     });

    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/MchoseGui/Main.qml")));
    if (engine.rootObjects().isEmpty())
        return 1;

    backend.refresh();

    // Hidden hook used by the packaging/docs workflow to capture the window
    // without depending on a compositor screenshot tool.
    const QString screenshotPath = qEnvironmentVariable("MCHOSE_SCREENSHOT");
    if (!screenshotPath.isEmpty()) {
        const int deviceIndex = qEnvironmentVariableIntValue("MCHOSE_DEVICE_INDEX");
        const int windowWidth = qEnvironmentVariableIntValue("MCHOSE_WINDOW_WIDTH");
        const int windowHeight = qEnvironmentVariableIntValue("MCHOSE_WINDOW_HEIGHT");
        const int delay = qEnvironmentVariableIsSet("MCHOSE_SCREENSHOT_DELAY")
                              ? qEnvironmentVariableIntValue("MCHOSE_SCREENSHOT_DELAY")
                              : 4500;

        QList<int> pages;
        const QString pagesEnv = qEnvironmentVariable("MCHOSE_SCREENSHOT_PAGES");
        if (pagesEnv.isEmpty()) {
            pages.append(qEnvironmentVariableIntValue("MCHOSE_SCREENSHOT_PAGE"));
        } else {
            for (const QString &value : pagesEnv.split(',', Qt::SkipEmptyParts))
                pages.append(value.trimmed().toInt());
        }

        if (deviceIndex > 0) {
            QTimer::singleShot(1200, &backend,
                               [&backend, deviceIndex] { backend.selectDevice(deviceIndex); });
        }

        QTimer::singleShot(delay, &app, [&app, &engine, pages, screenshotPath, windowWidth,
                                        windowHeight] {
            auto index = std::make_shared<int>(0);
            auto captureNext = std::make_shared<std::function<void()>>();
            *captureNext = [&app, &engine, pages, index, screenshotPath, captureNext, windowWidth,
                            windowHeight] {
                if (*index >= pages.size()) {
                    QCoreApplication::quit();
                    return;
                }
                if (engine.rootObjects().isEmpty()) {
                    app.exit(1);
                    return;
                }
                auto *window = qobject_cast<QQuickWindow *>(engine.rootObjects().first());
                if (!window) {
                    app.exit(1);
                    return;
                }

                if (windowWidth > 0 && windowHeight > 0)
                    window->resize(windowWidth, windowHeight);

                const int page = pages.at(*index);
                window->setProperty("currentPage", page);

                QTimer::singleShot(450, window, [window, page, pages, index, screenshotPath,
                                                 captureNext] {
                    const QString path = pages.size() > 1
                                             ? QStringLiteral("%1-%2.png")
                                                   .arg(screenshotPath)
                                                   .arg(page)
                                             : screenshotPath;
                    const QImage image = window->grabWindow();
                    if (!image.isNull() && image.save(path))
                        std::fprintf(stderr, "screenshot saved: %s\n",
                                     path.toLocal8Bit().constData());
                    else
                        std::fprintf(stderr, "screenshot failed: %s\n",
                                     path.toLocal8Bit().constData());
                    ++*index;
                    QTimer::singleShot(150, window, [captureNext] { (*captureNext)(); });
                });
            };
            (*captureNext)();
        });
    }

    return app.exec();
}
