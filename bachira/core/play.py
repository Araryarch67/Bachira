"""Starting Roblox."""
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

from . import files, graphics, mods, paths, prefs, sober, sound
from .files import Bad


URI = re.compile(r"roblox(-player)?:[!-~]{1,6000}")
UUID = re.compile(r"[0-9a-f-]{36}")


def link(place="", server=""):
    """what Sober is told: nothing, a link from the browser as it is, or a game with a server or the code of a private one"""
    place, server = str(place), str(server or "")
    if not place:
        return []
    if URI.fullmatch(place):
        return [place]
    if not re.fullmatch(r"\d{1,20}", place) or server and not re.fullmatch(r"[\w-]{8,80}", server):
        raise Bad("That is not a game")
    return [f"roblox://experiences/start?placeId={place}" + (f"&{'gameInstanceId' if UUID.fullmatch(server) else 'linkCode'}={server}" if server else "")]


def command(place="", server=""):
    now = graphics.look()
    size = graphics.screen()
    env = graphics.cards(now) | graphics.size_of_menus(now, size) | sound.env()
    return [*graphics.frame(now, size), "flatpak", "run", *(f"--env={k}={v}" for k, v in env.items()), paths.APP, *link(place, server)]


def beside(name, a, log=None, after=None):
    """runs something that lives on when this window is closed"""
    out = [f"--property=StandardOutput=truncate:{log}", f"--property=StandardError=append:{log}"] if log else []
    if after:                           # also when it is ended the hard way
        out.append("--property=ExecStopPost=" + " ".join(after))
    if files.run("systemd-run", "--user", "--collect", "--quiet", f"--unit=bachira-{name}", f"--description=Bachira {name}", *out, "--", *a)[0]:
        with open(log or os.devnull, "w") as f:
            subprocess.Popen(a, stdin=subprocess.DEVNULL, stdout=f, stderr=f, start_new_session=True)


def _born():
    try:
        s = Path(__file__).stat()
        return s.st_ino, s.st_mtime
    except OSError:
        return None


BORN = _born()


def start(place="", server="", instead=False, splash=True):
    link(place, server)
    if _born() != BORN:                 # a window from before an update would start Roblox the old way
        raise Bad("Bachira was updated. Close this window and open it again")
    if not sober.installed():
        raise Bad("Sober is not installed yet")
    if sober.running():
        if not instead and prefs.prefs()["confirm"]:
            raise Bad("Roblox is open already")
        stop()
    shutil.rmtree(paths.CACHE / "roblox-before", ignore_errors=True) if paths.roblox() else None
    try:
        mods.settle()
    except (Bad, OSError):
        pass                            # a font that is gone should not keep anyone from playing
    a = command(place, server)
    log = paths.CACHE / "last.log"
    log.parent.mkdir(parents=True, exist_ok=True)
    beside("game", a, log)
    beside("watch", [str(paths.SELF), "watch"])
    if (level := graphics.look()["crisp"]) != "off":
        beside("crisp", [str(paths.SELF), "crisp", level], after=[str(paths.SELF), "crisp", "off"])
    if splash and prefs.prefs()["start"] != "off":
        beside("start", [str(paths.SELF), "splash"])


def stop():
    files.run("flatpak", "kill", paths.APP)
    for _ in range(40):
        if not sober.running():
            break
        time.sleep(0.2)
    files.run("systemctl", "--user", "stop", "bachira-game")
    for _ in range(20):                 # the watcher writes down what was played, then goes by itself
        if files.run("systemctl", "--user", "is-active", "--quiet", "bachira-watch")[0]:
            return
        time.sleep(0.25)
    files.run("systemctl", "--user", "stop", "bachira-watch")


def stage():
    """how far the start is: 0 asked, 1 Sober runs, 2 Roblox loads, 3 there"""
    if not sober.running():
        return 0
    f = paths.LOGS / "latest.log"
    try:
        if time.time() - f.stat().st_mtime > 60:
            return 1
        text = f.read_text(errors="replace")
    except OSError:
        return 1
    return 3 if '"type":"game_loaded"' in text or "app_ready" in text else 2 if "Vulkan Device" in text or "[FLog::Graphics]" in text else 1
