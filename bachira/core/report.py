"""For when something is wrong: settings and what the last start said, in one file. No login, no names, no logs of Roblox."""
import json
import platform
import re
import time
import zipfile
from pathlib import Path

from . import files, graphics, logs, paths, prefs, setup, sober
from .files import Bad


def _clean(text):
    text = text.replace(str(Path.home()), "~")
    text = re.sub(r"roblox(-player)?:\S+", "roblox:...", text)
    return re.sub(r"\b\d{1,3}(\.\d{1,3}){3}\b", "0.0.0.0", text)


def make(folder=None):
    folder = Path(folder or files.run("xdg-user-dir", "DOWNLOAD")[1].strip() or Path.home())
    out = folder / f"bachira-report-{time.strftime('%Y%m%d-%H%M%S')}.zip"
    try:
        flags = sober.config()
    except Bad as e:
        flags = {"error": str(e)}
    try:
        last = (paths.CACHE / "last.log").read_text(errors="replace")[-200_000:]
    except OSError:
        last = ""
    about = {"system": platform.platform(), "stage": setup.stage(), "screen": graphics.screen(), "card": logs.card(), "nvidia": graphics.nvidia(), "sober": files.run("flatpak", "info", "--show-commit", paths.APP)[1].strip()[:12],
             "gamescope": bool(files.run("gamescope", "--version")[0] != 127), "look": graphics.look(), "prefs": {k: v for k, v in prefs.prefs().items() if k not in ("icon", "back", "title")}}
    try:
        with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("about.json", json.dumps(about, indent=2))
            z.writestr("sober.json", _clean(json.dumps(flags, indent=2)))
            z.writestr("last-start.log", _clean(last))
    except OSError:
        raise Bad("The report could not be written to " + str(folder))
    return str(out)
