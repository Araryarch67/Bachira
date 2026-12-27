"""Follows the log of Roblox while it runs: which server you are on, and which ones you were on."""
import json
import re
import shlex
import subprocess
import time
from datetime import datetime, timezone

from . import files, games, paths, prefs, setup, sober
from .files import Bad
from .logs import CLOCK, GAME

BOOK = paths.MINE / "activity.json"
JOIN = re.compile(r"! Joining game '([0-9a-f-]{36})' place (\d+) at ([0-9.]+)")
ADDRESS = re.compile(r"UDMUX Address = ([0-9.]+)")
REFERRAL = re.compile(r"referral_page:([^,]+)")
LEFT = ("Time to disconnect replication data:", "leaveUGCGameInternal")


class Reader:
    """One line in, and perhaps something that happened out: "join" or "left"."""

    def __init__(self):
        self.now, self.kind, self.moved = None, "public", False

    def line(self, text):
        if "doTeleport" in text:
            self.moved = True
            if "ReservedServer" in text or re.search(r"JoinTypeId\S{0,6}(?:%3a|:)11", text, re.I):
                self.kind = "reserved"
        if (m := REFERRAL.search(text)) and self.now and "RequestPrivateGame" in m[1]:
            self.now["type"] = "private"
        if (m := ADDRESS.search(text)) and self.now:
            self.now["address"] = m[1]
        if m := JOIN.search(text):
            c = CLOCK.search(text)
            at = datetime.fromisoformat(c[1]).replace(tzinfo=timezone.utc).timestamp() if c else time.time()
            self.now = {"server": m[1], "place": m[2], "address": m[3], "at": int(at), "type": self.kind if self.moved else "public"}
            self.moved, self.kind = False, "public"
            return "join"
        if self.now and (any(x in text for x in LEFT) or (g := GAME.search(text)) and g[1] == "0"):
            return "left"
        return ""


def book():
    d = files.read_json(BOOK, {})
    return {"now": d.get("now"), "before": d.get("before", [])}


def _public(address):
    import ipaddress
    try:
        return ipaddress.ip_address(address).is_global
    except ValueError:
        return False


def where(address):
    """the city of a server; only asked when the person wants it"""
    if not prefs.prefs()["place"] or not _public(address):
        return ""
    from .web import ask
    try:
        d = ask(f"https://ipinfo.io/{address}/json")
        return ", ".join(str(d[k])[:40] for k in ("city", "country") if d.get(k))
    except Bad:
        return ""


def shown():
    d = book()
    if not sober.running():
        d["now"] = None
    rows = [x for x in [d["now"], *d["before"]] if x]
    names = {}
    for x in rows:
        if x["place"] not in names:
            names[x["place"]] = games.about(x["place"])
    dress = lambda x: x and {k: v for k, v in x.items() if k != "address"} | {"name": names[x["place"]]["name"], "picture": names[x["place"]]["picture"]}
    return {"now": dress(d["now"]), "before": [dress(x) for x in d["before"]]}


def example():
    """a picture to try the sliders on: the game played last"""
    d = book()
    last = d["now"] or next(iter(d["before"]), None)
    return games.about(last["place"] if last else games.SAMPLE)["picture"]


def forget():
    files.write(BOOK, json.dumps({"now": book()["now"], "before": []}))


# programs that start and stop together with Roblox
def helpers():
    return [h for h in files.state().get("helpers", []) if isinstance(h, dict) and h.get("run")]


def helper(at, name, command, close=True, on=True):
    """at: which one to change, -1 for a new one; an empty command takes it away"""
    all_, at = helpers(), int(at)
    if command.strip():
        try:
            if not shlex.split(command):
                raise ValueError
        except ValueError:
            raise Bad("This command has a quote that does not end")
        new = {"name": name.strip()[:60] or command.split()[0], "run": command.strip()[:1000], "close": bool(close), "on": bool(on)}
        all_ = [*all_, new] if not 0 <= at < len(all_) else [new if i == at else h for i, h in enumerate(all_)]
    elif 0 <= at < len(all_):
        all_.pop(at)
    files.keep(helpers=all_)


def _tell(title, text):
    files.run("notify-send", "-a", "Bachira", "-i", str(paths.ROOT / "data/bachira.svg"), title, text)


def _joined(now):
    game, want = games.about(now["place"]), prefs.prefs()
    now["where"] = where(now["address"])
    if want["tell"]:
        kind = {"private": "Private server", "reserved": "Reserved server"}.get(now["type"], "Public server")
        _tell(game["name"], kind + (" in " + now["where"] if now["where"] else ""))


def watch():
    """runs from the start of Roblox to its end"""
    until = time.time() + 60
    while not sober.running():
        if time.time() > until:
            return
        time.sleep(0.5)
    started = []
    for h in helpers():
        if h["on"]:
            try:
                started.append((h, subprocess.Popen(shlex.split(h["run"]), stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)))
            except OSError:
                _tell(h["name"], "This program could not be started")
    reader, before, f, name, checked, half = Reader(), book()["before"], None, None, 0, b""
    since = time.time() - 60
    def save():
        files.write(BOOK, json.dumps({"now": reader.now, "before": before[:40]}))
    def left():
        if reader.now:
            before.insert(0, reader.now | {"left": int(time.time())})
            reader.now = None
            save()
    save()
    while True:
        latest = (paths.LOGS / "latest.log")
        try:
            real = latest.resolve(strict=True)
            if real != name and real.stat().st_mtime > since:
                if f:
                    f.close()
                f, name, half = real.open("rb"), real, b""
        except OSError:
            pass
        *lines, half = (half + f.read()).split(b"\n") if f else (b"",)
        for line in lines:
            line = line.decode(errors="replace")
            if JOIN.search(line):               # from one server straight to the next
                left()
            what = reader.line(line)
            if what == "join":
                _joined(reader.now)
                save()
            elif what == "left":
                left()
            elif "UDMUX" in line and reader.now:
                save()
        if time.time() - checked > 4:
            checked = time.time()
            if not sober.running():
                break
        time.sleep(0.7)
    left()
    if f:
        f.close()
    for h, p in started:
        if h["close"] and p.poll() is None:
            p.terminate()
    if prefs.prefs()["fresh"]:
        try:
            setup.install(fresh=True)          # Sober is brought up to date once the game is over, never before it
        except Bad:
            pass
