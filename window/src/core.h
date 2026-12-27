// The one object the pages talk to. It only carries words between QML and Rust.
#pragma once
#include <QObject>
#include <QString>

extern "C" void bachira_ask(int number, const char *what, const char *args);

class Core : public QObject {
    Q_OBJECT
public:
    Q_INVOKABLE void ask(int number, const QString &what, const QString &args) { bachira_ask(number, what.toUtf8(), args.toUtf8()); }
signals:
    void answered(int number, const QString &text);
    void progress(double part, const QString &words);
};
