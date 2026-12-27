"""Sober and its settings. The login is never read."""
import json

from . import paths
from .files import Bad, run, write

SWITCHES = {
    "server_location_indicator_enabled": ("Where the server is", "Says the place when you join"),
    "enable_hidpi": ("Sharp on dense screens", "Draws every pixel of your screen when Bachira's frame is off"),
    "enable_gamemode": ("GameMode", "The processor gives the game priority"),
    "close_on_leave": ("Close after a game", "Leaving a game closes Roblox"),
    "discord_rpc_enabled": ("Show on Discord", "Your friends see what you play"),
    "discord_rpc_show_join_button": ("Join button on Discord", "Anyone who sees your profile can come along"),
    "allow_gamepad_permission": ("Gamepad", ""),
    "use_opengl": ("OpenGL instead of Vulkan", "Only when Roblox keeps crashing"),
}


def installed():
    return run("flatpak", "info", paths.APP)[0] == 0


def running():
    return paths.APP in run("flatpak", "ps", "--columns=application")[1].split()


def _split():
    try:
        text = paths.CONFIG.read_text()
    except OSError:
        return "", {}
    notes = [x for x in text.splitlines() if x.lstrip().startswith("//")]
    body = "\n".join(x for x in text.splitlines() if not x.lstrip().startswith("//"))
    try:
        d = json.loads(body or "{}")
        assert isinstance(d, dict)
    except (ValueError, AssertionError):
        raise Bad("Sober's settings file is broken. Delete it and open Sober once, then it makes a new one")
    return "\n".join(notes) + "\n" if notes else "", d


def config():
    return _split()[1]


def change(**values):
    notes, d = _split()
    if not d:
        raise Bad("Open Sober once first")
    d.update(values)
    write(paths.CONFIG, notes + json.dumps(d, indent=4) + "\n")


def switch(key, on):
    if key not in SWITCHES:
        raise Bad("There is no such setting")
    if key == "discord_rpc_enabled" and on:      # Sober lives in a box and has to be let through to Discord
        run("flatpak", "override", "--user", "--filesystem=xdg-run/discord-ipc-0", paths.APP)
    change(**{key: bool(on)})


def signed_in():
    """whether there is a login at all; only looks at the size of the file"""
    f = paths.DATA / "cookies"
    try:
        return f.stat().st_size > 0
    except OSError:
        return False
