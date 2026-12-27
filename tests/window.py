"""python3 tests/window.py [FOLDER]: opens every page and the start window without a screen, and fails on any complaint of Qt.
FOLDER is where Bachira is installed, for testing a package."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).resolve().parents[1]).resolve()
PAGES = ["", "activity", "picture", "flags", "look", "settings", "start window"]
ONE = """
import sys
sys.path.insert(0, sys.argv[1]); sys.dont_write_bytecode = True
from PySide6.QtCore import QTimer, qInstallMessageHandler
from PySide6.QtGui import QGuiApplication
from bachira import app
said = []
qInstallMessageHandler(lambda kind, where, text: said.append(text))
run = QGuiApplication.exec
app.QGuiApplication.exec = lambda *a: (QTimer.singleShot(4000, QGuiApplication.quit), run())[1]
code = app.splash() if sys.argv[2] == "start window" else app.show(sys.argv[2])
bad = [x for x in said if ".qml" in x or "module" in x]
print("\\n".join(bad or said if code else bad))
sys.exit(1 if code or bad else 0)
"""


def main():
    with tempfile.TemporaryDirectory() as home:
        env = {k: v for k, v in os.environ.items() if not k.startswith("XDG_") or k == "XDG_RUNTIME_DIR"}
        env |= {"HOME": home, "QT_QPA_PLATFORM": "offscreen", "QT_QUICK_BACKEND": "software"}
        jobs = [(p, subprocess.Popen([sys.executable, "-c", ONE, str(ROOT), p], env=env, cwd=home, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)) for p in PAGES]
        wrong = 0
        for page, job in jobs:
            try:
                said = job.communicate(timeout=60)[0].strip()
            except subprocess.TimeoutExpired:
                job.kill()
                said = "did not end"
            wrong += bool(job.returncode)
            print("FAIL" if job.returncode else "ok  ", page or "play", said if job.returncode else "")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
