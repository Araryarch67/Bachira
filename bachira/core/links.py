"""Links on roblox.com: who opens them."""
from pathlib import Path

from . import files, paths
from .files import Bad

LINKS = ("x-scheme-handler/roblox", "x-scheme-handler/roblox-player")
OURS, SOBER = "bachira-link.desktop", paths.APP + ".desktop"


def ours():
    return all(files.run("xdg-mime", "query", "default", x)[1].strip() == OURS for x in LINKS)


def take(on):
    if on and not any((d / OURS).exists() for d in (paths.APPS, Path("/usr/share/applications"))):
        raise Bad("Install Bachira first, then links can open it")
    if files.run("xdg-mime", "default", OURS if on else SOBER, *LINKS)[0]:
        raise Bad("The desktop did not take the change")
