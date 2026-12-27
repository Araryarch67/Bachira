"""Fonts, pointer, sounds and packs. They lie beside Roblox and stand in for its files; Roblox itself stays as it is.
Bachira remembers what it put there and only ever takes that away again. A file that was already there is kept and comes back."""
import hashlib
import re
import shutil
import urllib.request
import zipfile
from pathlib import Path

from . import cursor, files, paths
from .files import Bad

STORE = paths.MINE / "mods"
KEPT = paths.MINE / "kept"
ROOTS = ("content", "ExtraContent", "PlatformContent")
POINTERS = ["content/textures/Cursors/KeyboardMouse/ArrowCursor.png", "content/textures/Cursors/KeyboardMouse/ArrowFarCursor.png"]
SOUNDS = {"death": ("When you die", "oof.ogg"), "jump": ("Jump", "action_jump.mp3"), "land": ("Landing", "action_jump_land.mp3"), "steps": ("Footsteps", "action_footsteps_plastic.mp3"), "swim": ("Swimming", "action_swim.mp3")}
OLD = "https://raw.githubusercontent.com/selvoxel/corestrap/9b92a0193f536c41f03a43613c31fbe56012b186/Bloxstrap/Resources/Mods/"
EMOJI = "https://github.com/selvoxel/rbxcustom-fontemojis/releases/download/my-phone-is-78-percent/"
# what the old days looked and sounded like. Fetched when chosen, and only taken when it is exactly the known file
EXTRAS = {
    "pointer-2006": {POINTERS[0]: (OLD + "Cursor/From2006/ArrowCursor.png", "1dbe09f3a916b9d4ed9bf2f10d9efe10d2a195436f0e11e38037da5b67d4f3bd"), POINTERS[1]: (OLD + "Cursor/From2006/ArrowFarCursor.png", "a087307985006e496ff3f974c4ed5ae76af76c19adc6da6722645ed658aa7ff7")},
    "pointer-2013": {POINTERS[0]: (OLD + "Cursor/From2013/ArrowCursor.png", "0ab24d553e82033f2333d6b6bbd22ba387f2a1a31565a1dba808ee50415f4934"), POINTERS[1]: (OLD + "Cursor/From2013/ArrowFarCursor.png", "7ff3078f857af8d09824c1091170eb991cc3cc32798a17667d45c813fa606388")},
    "avatar": {"ExtraContent/places/Mobile.rbxl": (OLD + "OldAvatarBackground.rbxl", "70604d44c691309d79035b2695a0ce2efcdc41adcc764e78542eefb52319e20f")},
    "sounds": {f"content/sounds/{n}.mp3": (OLD + f"Sounds/{f}.mp3", h) for n, f, h in (
        ("action_footsteps_plastic", "OldWalk", "11da1dda2276b4a29315b0f91ed6deb29d309e5ffe4fde256a80b86534043e28"), ("action_jump", "OldJump", "7a6538ea47940710cec9e1695284e8eb751198324d089b26ed52992f69cc2607"),
        ("action_get_up", "OldGetUp", "6134552f737b81230d42e17f3b32a8e30d0943cb2fab5f4fac756c2f0e3213bb"), *((n, "Empty", "6ad66a57e60366169151707faaac3f84bdec8f9f30b65a38da7055911e856b7f") for n in ("action_falling", "action_jump_land", "action_swim", "impact_water")))},
    **{"emoji-" + k: {"content/fonts/TwemojiMozilla.ttf": (EMOJI + f, h)} for k, f, h in (("11", "Win1122H2SegoeUIEmoji.ttf", "d50758427673578ddf6c9edcdbf367f5"), ("10", "Win10April2018SegoeUIEmoji.ttf", "d8a7eecbebf9dfdf622db8ccda63aff5"),
        ("8", "Win8.1SegoeUIEmoji.ttf", "2b01c6caabbe95afc92aa63b9bf100f3"), ("cat", "Catmoji.ttf", "98138f398a8cde897074dd2b8d53eca0"))},
}
STAYS = re.compile(r"emoji|icon|^noto", re.I)       # symbols, and the letters of other languages
BIG = 1_000_000_000


def _all():
    return {"font": "", "pointer": "", "sounds": {}, "packs": [], "extras": [], "own": {}} | files.state().get("mods", {})


def _font_names():
    apk = paths.roblox()
    if not apk:
        raise Bad("Open Roblox once first, so its files are there")
    with zipfile.ZipFile(apk) as z:
        return [n[len("assets/"):] for n in z.namelist() if re.fullmatch(r"assets/content/fonts/[^/]+\.(ttf|otf)", n, re.I) and not STAYS.search(n.rsplit("/", 1)[-1])]


def _wanted(m):
    """path in Roblox: the file that should be there. Later ones win"""
    out = {}
    for p in m["packs"]:
        if p["on"]:
            base = STORE / "packs" / p["id"]
            out |= {str(f.relative_to(base)): f for f in base.rglob("*") if f.is_file()}
    for k in m["extras"]:
        base = STORE / "extras" / k
        out |= {n: base / n for n in EXTRAS.get(k, {}) if (base / n).is_file()}
    if m["font"] and (f := next(STORE.glob("font.*"), None)):
        out |= {n: f for n in _font_names()}
    if m["pointer"] and (f := STORE / "pointer.png").is_file():
        out |= {n: f for n in POINTERS}
    for k in m["sounds"]:
        if k in SOUNDS and (f := STORE / "sounds" / k).is_file():
            out["content/sounds/" + SOUNDS[k][1]] = f
    return out


def _sum(f):
    with f.open("rb") as x:
        return hashlib.file_digest(x, "sha1").hexdigest()


def settle(m=None):
    """makes the folder as it should be; also after Roblox was updated"""
    m = m or _all()
    want, own = _wanted(m), dict(m["own"])
    for name in list(own):
        if name in want:
            continue
        f = paths.OVERLAY / name
        if f.is_file() and _sum(f) == own[name]:
            f.unlink()
            if (KEPT / name).is_file():
                shutil.move(KEPT / name, f)
        own.pop(name)
    for name, src in want.items():
        f, s = paths.OVERLAY / name, _sum(src)
        if f.exists():
            if _sum(f) == s:
                own.setdefault(name, s)
                continue
            if own.get(name) != _sum(f):
                (KEPT / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.move(f, KEPT / name)
        f.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, f)
        own[name] = s
    files.keep(mods=m | {"own": own})


def _take(src, to, kinds, most):
    src = Path(src)
    if not src.is_file() or src.suffix.lower() not in kinds:
        raise Bad("Choose a file that ends in " + ", ".join(kinds))
    if src.stat().st_size > most:
        raise Bad("That file is too large")
    to.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, to)


def font(family):
    m = _all()
    if family:
        code, out = files.run("fc-match", "-f", "%{file}\n%{family}", f"{family}:style=Regular")
        file, _, got = out.partition("\n")
        if code or family.lower() not in got.lower():
            raise Bad("This font is not installed")
        _font_names()
        new = STORE / ("new" + Path(file).suffix.lower())
        _take(file, new, (".ttf", ".otf"), 40_000_000)
        for old in STORE.glob("font.*"):
            old.unlink()
        new.rename(STORE / ("font" + new.suffix))
    settle(m | {"font": family})


def pointer(what):
    """"" for the one of Roblox, "desktop", or a PNG"""
    if what == "desktop":
        files.write(STORE / "pointer.png", cursor.desktop())
    elif what:
        _take(what, STORE / "pointer.png", (".png",), 4_000_000)
        if (STORE / "pointer.png").read_bytes()[:8] != b"\x89PNG\r\n\x1a\n":
            raise Bad("This is not a PNG picture")
    m = _all()
    settle(m | {"extras": [k for k in m["extras"] if not k.startswith("pointer")], "pointer": "" if not what else "desktop" if what == "desktop" else Path(what).name})


def sound(key, src):
    if key not in SOUNDS:
        raise Bad("There is no such sound")
    m = _all()
    now = {k: v for k, v in m["sounds"].items() if k != key}
    if src:
        _take(src, STORE / "sounds" / key, (".ogg", ".mp3"), 10_000_000)
        now[key] = Path(src).name
    settle(m | {"sounds": now})


def extra(kind, which):
    """kind: pointer, emoji, avatar or sounds; which: the one to take, or nothing"""
    key = f"{kind}-{which}" if kind in ("pointer", "emoji") and which else kind if which else ""
    if key and key not in EXTRAS:
        raise Bad("There is no such thing")
    for name, (url, right) in EXTRAS.get(key, {}).items():
        f = STORE / "extras" / key / name
        if f.is_file():
            continue
        try:
            with urllib.request.urlopen(url, timeout=30) as r:
                b = r.read(20_000_000)
        except OSError:
            raise Bad("It could not be fetched. Check the internet connection")
        if hashlib.new("md5" if len(right) == 32 else "sha256", b).hexdigest() != right:
            raise Bad("What came was not the known file, so it was not taken")
        files.write(f, b)
    m = _all()
    kept = [k for k in m["extras"] if k.split("-")[0] != kind]
    settle(m | {"extras": [*kept, key] if key else kept} | ({"pointer": ""} if kind == "pointer" else {}))


def back():
    """everything as Roblox made it; packs stay in the list, turned off"""
    m = _all()
    settle(m | {"font": "", "pointer": "", "sounds": {}, "extras": [], "packs": [p | {"on": False} for p in m["packs"]]})


def _inside(name):
    """where a file of a pack belongs in Roblox, or nothing"""
    parts = [p for p in name.replace("\\", "/").split("/") if p]
    if ".." in parts or name.startswith("/"):
        raise Bad("This pack wants to write outside of its folder, so it was not taken")
    at = next((i for i, p in enumerate(parts[:-1]) if p in ROOTS), None)
    return None if at is None else "/".join(parts[at:])


def pack(src):
    src = Path(src)
    try:
        z = zipfile.ZipFile(src)
    except (zipfile.BadZipFile, OSError):
        raise Bad("Choose a pack that is a .zip file")
    with z:
        members = [(i, _inside(i.filename)) for i in z.infolist() if not i.is_dir()]
        members = [(i, n) for i, n in members if n]
        if not members:
            raise Bad("This does not look like a pack for Roblox: it has no folder called content")
        if sum(i.file_size for i, _ in members) > BIG or len(members) > 20000:
            raise Bad("This pack is too large")
        m = _all()
        key = re.sub(r"[^a-z0-9]+", "-", src.stem.lower()).strip("-")[:40] or "pack"
        while any(p["id"] == key for p in m["packs"]):
            key += "-2"
        base = STORE / "packs" / key
        if base.exists():
            shutil.rmtree(base)
        try:
            for i, n in members:
                (base / n).parent.mkdir(parents=True, exist_ok=True)
                with z.open(i) as a, (base / n).open("wb") as b:
                    shutil.copyfileobj(a, b)
        except (zipfile.BadZipFile, OSError, RuntimeError):
            shutil.rmtree(base, ignore_errors=True)
            raise Bad("The pack is broken")
    settle(m | {"packs": [*m["packs"], {"id": key, "name": src.stem, "files": len(members), "on": True}]})


def pack_on(key, on):
    m = _all()
    settle(m | {"packs": [p | {"on": bool(on)} if p["id"] == key else p for p in m["packs"]]})


def pack_drop(key):
    m = _all()
    if not any(p["id"] == key for p in m["packs"]):
        raise Bad("There is no such pack")
    settle(m | {"packs": [p for p in m["packs"] if p["id"] != key]})
    shutil.rmtree(STORE / "packs" / key, ignore_errors=True)


def shown():
    m = _all()
    return {"font": m["font"], "pointer": m["pointer"], "packs": m["packs"], "folder": str(paths.OVERLAY), "extras": {k.split("-")[0]: k.partition("-")[2] or "on" for k in m["extras"]}, "sounds": [{"id": k, "name": n, "file": m["sounds"].get(k, "")} for k, (n, _) in SOUNDS.items()]}
