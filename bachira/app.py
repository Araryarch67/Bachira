"""The window."""
import signal
import sys
from pathlib import Path

from PySide6.QtCore import QUrl
from PySide6.QtGui import QGuiApplication, QIcon
from PySide6.QtQml import QQmlApplicationEngine
from PySide6.QtQuickControls2 import QQuickStyle

from .bridge import Core

HERE = Path(__file__).resolve().parent
DATA = HERE.parent / "data"


def _window(file, **words):
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    app = QGuiApplication(sys.argv[:1])
    app.setApplicationName("Bachira")
    app.setDesktopFileName("bachira")
    app.setWindowIcon(QIcon(str(DATA / "bachira.svg")))
    QQuickStyle.setStyle("Basic")
    core = Core()
    engine = QQmlApplicationEngine()
    c = engine.rootContext()
    c.setContextProperty("core", core)
    c.setContextProperty("dataDir", QUrl.fromLocalFile(str(DATA)).toString())
    for k in ("firstPage", "askPlace", "askServer"):
        c.setContextProperty(k, words.get(k, ""))
    engine.load(QUrl.fromLocalFile(str(HERE / "qml" / file)))
    if not engine.rootObjects():
        return 1
    code = app.exec()
    core.close()
    del engine
    return code


def show(page=""):
    return _window("Main.qml", firstPage=page)


def splash(place="", server=""):
    """the small window while Roblox starts; with a place it first asks whether to leave the game that is open"""
    return _window("Start.qml", askPlace=place, askServer=server)
