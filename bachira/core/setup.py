"""Getting Roblox: Sober from Flathub, for this user only, so no password is needed. Roblox itself is fetched by Sober when it opens for the first
time; what it asks there is for the person to answer."""
import os
import pty
import re
import shutil
import subprocess

from . import paths, sober
from .files import Bad, run

FLATHUB = "https://dl.flathub.org/repo/flathub.flatpakrepo"
HOW = {"arch": "sudo pacman -S flatpak", "debian": "sudo apt install flatpak", "fedora": "sudo dnf install flatpak", "suse": "sudo zypper install flatpak"}


def stage():
    """what is still missing: flatpak, sober, roblox, login, or nothing"""
    if not shutil.which("flatpak"):
        return "flatpak"
    if not sober.installed():
        return "sober"
    if not paths.roblox():
        return "roblox"
    return "" if sober.signed_in() else "login"


def how():
    """the command that brings flatpak here"""
    try:
        text = open("/etc/os-release").read().lower()
    except OSError:
        return ""
    return next((c for k, c in HOW.items() if k in text), "")


STUDIO = "org.vinegarhq.Vinegar"


def install(tell=lambda part, words: None, app=paths.APP, fresh=False):
    if not shutil.which("flatpak"):
        raise Bad("flatpak is missing. " + how())
    there = run("flatpak", "info", app)[0] == 0
    if there and not fresh:
        return
    tell(0, "Asking Flathub")
    if not there and run("flatpak", "remote-add", "--user", "--if-not-exists", "flathub", FLATHUB, t=60)[0]:
        raise Bad("Flathub did not answer. Check the internet connection")
    ours, theirs = pty.openpty()          # flatpak only counts along when it thinks somebody is watching
    p = subprocess.Popen(["flatpak", "update", "--noninteractive", "-y", app] if there else ["flatpak", "install", "--user", "--noninteractive", "-y", "flathub", app], stdin=subprocess.DEVNULL, stdout=theirs, stderr=theirs, env={**os.environ, "LC_ALL": "C.UTF-8"})
    os.close(theirs)
    said, last = "", ""
    while True:
        try:
            b = os.read(ours, 4096)
        except OSError:
            break
        if not b:
            break
        said = (said + b.decode(errors="replace"))[-4000:]
        if m := re.findall(r"(\d{1,3})%", said):
            n = re.findall(r"(\d+)/(\d+)", said)
            part = int(m[-1]) / 100
            if n and 0 < int(n[-1][1]) < 50:
                part = (int(n[-1][0]) - 1 + part) / int(n[-1][1])
            tell(min(1, max(0, part)), "Fetching what is needed")
        lines = [x.strip() for x in re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", said).splitlines() if x.strip()]
        last = next((x for x in reversed(lines) if x.lower().startswith("error")), last)
    os.close(ours)
    if p.wait() or run("flatpak", "info", app)[0]:
        raise Bad((last or "It could not be installed").replace("error: ", "")[:200])
    tell(1, "Done")


def studio(tell):
    """Roblox Studio runs in Vinegar, from the makers of Sober"""
    install(tell, STUDIO)
    subprocess.Popen(["flatpak", "run", STUDIO], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)


def again():
    """lets Sober fetch Roblox anew. The old one is kept aside until the new one is there"""
    if sober.running():
        raise Bad("Close Roblox first")
    if not paths.PACKAGES.is_dir():
        return
    aside = paths.CACHE / "roblox-before"
    shutil.rmtree(aside, ignore_errors=True)
    aside.parent.mkdir(parents=True, exist_ok=True)
    shutil.move(paths.PACKAGES, aside)
