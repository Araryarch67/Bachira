"""What this window remembers about itself."""
import json
import re
import time
from pathlib import Path

from . import files
from .files import Bad

START = {"desktop": False, "light": False, "tell": True, "place": False, "confirm": True, "fresh": True,
         "start": "honey", "title": "", "icon": "", "back": ""}
STARTS = ("off", "honey", "strip", "black", "classic")
SHELL = Path.home() / ".config/quickshell/colors.json"        # Ararya Shell paints this from the wallpaper


def prefs():
    return START | {k: v for k, v in files.state().get("prefs", {}).items() if k in START}


def prefer(key, on):
    if key not in START:
        raise Bad("There is no such setting")
    if isinstance(START[key], bool):
        on = bool(on)
    elif key == "start" and on not in STARTS:
        raise Bad("There is no such style")
    elif key in ("icon", "back") and on:
        f = Path(on)
        if f.suffix.lower() not in (".png", ".jpg", ".jpeg", ".webp", ".svg") or not f.is_file() or f.stat().st_size > 20_000_000:
            raise Bad("Choose a picture")
        new = files.paths.MINE / "start" / (key + "-" + str(int(time.time())) + f.suffix.lower())
        for old in new.parent.glob(key + "-*"):
            old.unlink()
        files.write(new, f.read_bytes())
        on = str(new)
    files.keep(prefs=prefs() | {key: on if isinstance(on, bool) else str(on)[:300]})


def colors():
    """the colors of the desktop, or nothing when it has none"""
    try:
        d = json.loads(SHELL.read_text())
        return {k: v for k, v in d.items() if re.fullmatch(r"#[0-9a-fA-F]{6}", str(v))}
    except (OSError, ValueError, AttributeError):
        return {}
