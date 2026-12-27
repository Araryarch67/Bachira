// Opens a QML file, and hands answers from Rust to it.
#include "core.h"
#include "core.moc.h"

#include <QElapsedTimer>
#include <QFile>
#include <QGuiApplication>
#include <QIcon>
#include <QMutex>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickItem>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QTimer>
#include <QUrl>
#include <csignal>
#include <cstdio>

static QMutex lock;
static Core *core = nullptr; // only there while the window is

static int complaints = 0;
static void listen(QtMsgType, const QMessageLogContext &, const QString &text) {
    std::fprintf(stderr, "%s\n", qPrintable(text));
    if (text.contains(QLatin1String(".qml")) || text.contains(QLatin1String("module"))) ++complaints;
}

// These two are called from the threads of Rust. A queued call waits until the window has time for it.
extern "C" void bachira_answer(int number, const char *text) {
    QMutexLocker hold(&lock);
    if (core) QMetaObject::invokeMethod(core, [c = core, number, t = QString::fromUtf8(text)] { emit c->answered(number, t); }, Qt::QueuedConnection);
}
extern "C" void bachira_progress(double part, const char *words) {
    QMutexLocker hold(&lock);
    if (core) QMetaObject::invokeMethod(core, [c = core, part, w = QString::fromUtf8(words)] { emit c->progress(part, w); }, Qt::QueuedConnection);
}

static void scroll(QQuickItem *in, int down) {
    for (QQuickItem *i : in->childItems()) {
        if (i->inherits("QQuickFlickable") && i->height() > 400) i->setProperty("contentY", down);
        else scroll(i, down);
    }
}

// For checks: scrolls the page down, or saves what the window shows
static void look(QObject *top, int down, const QString &file) {
    auto *w = qobject_cast<QQuickWindow *>(top);
    if (!w) return;
    if (!file.isEmpty()) w->grabWindow().save(file);
    if (down) scroll(w->contentItem(), down);
}

// For checks: how much memory this process has for itself, with its share of what others use too
static void weigh() {
    QFile f(QStringLiteral("/proc/self/smaps_rollup"));
    if (!f.open(QIODevice::ReadOnly)) return;
    for (const QByteArray &l : f.readAll().split('\n'))
        if (l.startsWith("Pss:") || l.startsWith("Private_Dirty:")) std::fprintf(stderr, "%s\n", l.simplified().constData());
}

extern "C" int bachira_window(const char *root, const char *file, const char *page, const char *place, const char *server, int check) {
    std::signal(SIGINT, SIG_DFL);
    QElapsedTimer clock;
    clock.start();
    static char name[] = "bachira";
    static char *words[] = {name, nullptr};
    static int count = 1;
    if (check) qInstallMessageHandler(listen);
    QGuiApplication app(count, words);
    const QString top = QString::fromUtf8(root);
    app.setApplicationName(QStringLiteral("Bachira"));
    app.setDesktopFileName(QStringLiteral("bachira"));
    app.setWindowIcon(QIcon(top + QStringLiteral("/data/bachira.svg")));
    QQuickStyle::setStyle(QStringLiteral("Basic"));

    Core here;
    core = &here;
    int code = 1;
    {
        QQmlApplicationEngine engine;
        QQmlContext *c = engine.rootContext();
        c->setContextProperty(QStringLiteral("core"), &here);
        c->setContextProperty(QStringLiteral("dataDir"), QUrl::fromLocalFile(top + QStringLiteral("/data")).toString());
        c->setContextProperty(QStringLiteral("firstPage"), QString::fromUtf8(page));
        c->setContextProperty(QStringLiteral("askPlace"), QString::fromUtf8(place));
        c->setContextProperty(QStringLiteral("askServer"), QString::fromUtf8(server));
        engine.load(QUrl::fromLocalFile(top + QStringLiteral("/qml/") + QString::fromUtf8(file)));
        if (!engine.rootObjects().isEmpty()) {
            if (check) {
                QObject *w = engine.rootObjects().constFirst();
                if (auto *q = qobject_cast<QQuickWindow *>(w)) {
                    QObject::connect(q, &QQuickWindow::frameSwapped, q, [clock] { std::fprintf(stderr, "first frame after %lld ms\n", clock.elapsed()); }, Qt::ConnectionType(Qt::DirectConnection | Qt::SingleShotConnection));
                    QObject::connect(&here, &Core::answered, q, [clock](int n) { if (n == 1) std::fprintf(stderr, "page ready after %lld ms\n", clock.elapsed()); });
                }
                QTimer::singleShot(check * 2 / 3, w, [w] { look(w, qEnvironmentVariableIntValue("BACHIRA_SCROLL"), {}); });
                QTimer::singleShot(check, w, [w] { look(w, 0, qEnvironmentVariable("BACHIRA_PICTURE")); weigh(); QCoreApplication::quit(); });
            }
            code = app.exec();
        }
    }
    QMutexLocker hold(&lock);
    core = nullptr;
    return complaints ? 1 : code;
}
