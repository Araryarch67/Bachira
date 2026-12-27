"""What the window can ask for. Every question runs beside the window, so it never stands still."""
import json
import shutil
import traceback
from concurrent.futures import ThreadPoolExecutor

from PySide6.QtCore import QObject, Signal, Slot

from . import VERSION
from .core import activity, editor, files, flags, graphics, links, logs, mods, play, prefs, report, setup, sober, sound
from .core.files import Bad


def state():
    """everything the pages show that does not need the internet"""
    d = {"version": VERSION, "stage": setup.stage(), "how": setup.how(), "running": sober.running(), "look": graphics.look(), "card": logs.card(), "nvidia": graphics.nvidia(),
         "presets": [{"id": k, "name": p["name"], "note": p["note"]} for k, p in graphics.PRESETS.items()], "scales": graphics.SCALES, "speeds": graphics.speeds(graphics.screen()[2]), "quick": graphics.quick_speed(graphics.screen()[2]), "huds": [{"id": k, "name": n} for k, (n, _) in graphics.HUDS.items()], "hud_there": bool(shutil.which("mangoapp")), "screen": graphics.screen()[:3],
         "choices": [{"id": k, "name": n, "note": t, "options": [o for o, _ in opts]} for k, (n, t, opts) in flags.CHOICES.items()], "sound": sound.shown(), "mods": mods.shown(), "prefs": prefs.prefs(), "helpers": activity.helpers(), "links": links.ours(), "managed": editor.managed(), "allowed": flags.ALLOWED, "flags": [], "colors": prefs.colors(), "trouble": ""}
    try:
        c = sober.config()
        d["picked"] = flags.current()
        d["flags"] = editor.listed()
        d["switches"] = [{"id": k, "name": n, "note": t, "on": bool(c.get(k))} for k, (n, t) in sober.SWITCHES.items()]
    except Bad as e:
        d |= {"picked": {k: 0 for k in flags.CHOICES}, "switches": [], "trouble": str(e)}
    d["preset"] = graphics.which(d["look"], d["picked"])
    return d


def folder(what):
    """only these can be opened"""
    d = {"mods": files.paths.OVERLAY, "logs": files.paths.LOGS}[what]
    d.mkdir(parents=True, exist_ok=True)
    return d


ASKS = {
    "state": state, "running": sober.running,
    "example": activity.example,
    "activity": activity.shown, "forget": activity.forget, "helper": activity.helper, "extra": mods.extra, "back": mods.back,
    "flag": editor.put, "flag_drop": editor.drop, "flag_load": editor.load, "flag_text": editor.text, "flag_reset": editor.reset, "manage": editor.manage,
    "links": links.take, "report": report.make, "again": setup.again, "stage": play.stage,
    "open": lambda what: files.run("xdg-open", str(folder(what))),
    "play": play.start, "stop": play.stop,
    "look": lambda k, v: graphics.change(**{k: v}), "preset": graphics.preset, "sound_pick": sound.pick, "choose": lambda k, n: flags.choose(**{k: n}), "switch": sober.switch, "prefer": prefs.prefer,
    "font": mods.font, "pointer": mods.pointer, "sound": mods.sound, "pack": mods.pack, "pack_on": mods.pack_on, "pack_drop": mods.pack_drop,
}


class Core(QObject):
    answered = Signal(int, str)
    progress = Signal(float, str)

    def __init__(self):
        super().__init__()
        self.pool = ThreadPoolExecutor(6)       # reading, and the internet
        self.line = ThreadPoolExecutor(1)       # what changes something goes one after the other

    @Slot(int, str, str)
    def ask(self, number, what, args):
        def work():
            try:
                long = {"install": setup.install, "update": lambda tell: setup.install(tell, fresh=True), "studio": setup.studio}
                f = (lambda: long[what](self.progress.emit)) if what in long else ASKS[what]
                r = {"ok": f(*json.loads(args))}
            except Bad as e:
                r = {"error": str(e)}
            except Exception as e:
                traceback.print_exc()
                r = {"error": f"That did not work: {e}"}
            self.answered.emit(number, json.dumps(r))
        (self.pool if what in ("state", "running", "example", "activity", "flag_text", "report", "stage", "open") else self.line).submit(work)

    def close(self):
        self.pool.shutdown(wait=False, cancel_futures=True)
        self.line.shutdown(wait=True)           # what is being written is finished first
