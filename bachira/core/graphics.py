"""Screen, cards and speed, and the frame. The frame (gamescope) is only there while something needs it: MangoHud or a limit. It shows Roblox
pixel for pixel; nothing is enlarged in it, because the mouse then no longer went as far as the hand."""
import json
import re
import shutil
from pathlib import Path

from . import files
from .files import Bad

START = {"fps": 0, "quick": False, "hud": "off", "card": "auto", "crisp": "off"}
# what MangoHud shows. It runs beside the game in the frame (mangoapp), nothing of it is loaded into Roblox
HUDS = {
    "off": ("Off", ""),
    "fps": ("FPS", "fps_only"),
    "more": ("More", "fps,frametime,frame_timing,gpu_stats,gpu_temp,cpu_stats,cpu_temp"),
    "all": ("Everything", "fps,frametime,frame_timing,gpu_stats,gpu_temp,gpu_power,gpu_core_clock,vram,cpu_stats,cpu_temp,cpu_power,ram,battery"),
}


def look():
    return START | {k: v for k, v in files.state().get("look", {}).items() if k in START}


def change(**values):
    from .crisp import LEVELS
    now = look()
    for k, v in values.items():
        if k not in START:
            raise Bad("There is no such setting")
        if k == "fps":
            v = max(0, min(500, int(v)))
        elif k == "hud":
            if v not in HUDS:
                raise Bad("There is no such setting")
            if v != "off" and not shutil.which("mangoapp"):
                raise Bad("MangoHud is not installed")
        elif k == "crisp":
            if v not in LEVELS:
                raise Bad("There is no such setting")
        elif k == "card":
            v = v if v in ("auto", "main") else "auto"
        else:
            v = bool(v)
        now[k] = v
    files.keep(look=now)
    return now


def screen():
    """pixels and hertz of the screen in use"""
    code, out = files.run("hyprctl", "monitors", "-j", t=3)
    if code == 0:
        try:
            m = next(m for m in json.loads(out) if m["focused"])
            w, h = (m["height"], m["width"]) if m["transform"] % 2 else (m["width"], m["height"])
            return w, h, round(m["refreshRate"]), m["scale"]
        except (ValueError, StopIteration, KeyError):
            pass
    for f in sorted(Path("/sys/class/drm").glob("card*-*/modes")):
        try:
            if (f.parent / "status").read_text().strip() == "connected" and (m := re.match(r"(\d+)x(\d+)", f.read_text())):
                return int(m[1]), int(m[2]), 60, 1.0
        except OSError:
            pass
    return 1920, 1080, 60, 1.0


def nvidia():
    """a laptop with two cards, of which one is from NVIDIA"""
    return Path("/proc/driver/nvidia/version").exists() and len(list(Path("/sys/class/drm").glob("renderD*"))) > 1


def desktop_card():
    """vendor:device of the card the screen hangs on, when there are several. The frame has to run on that one: handing the desktop pictures
    from the other card crashed a whole Hyprland session (Mesa on Intel, frame on NVIDIA). Only the game goes to the fast card."""
    drm = Path("/sys/class/drm")
    if len(list(drm.glob("renderD*"))) < 2:
        return ""
    for status in sorted(drm.glob("card*-*/status"), key=lambda p: "eDP" not in p.parent.name):
        try:
            if status.read_text().strip() == "connected":
                card = drm / status.parent.name.split("-")[0] / "device"
                return ":".join((card / k).read_text().strip().removeprefix("0x") for k in ("vendor", "device"))
        except OSError:
            pass
    return ""


def cards(now):
    if now["card"] == "main" or not nvidia():
        return {}
    return {"__NV_PRIME_RENDER_OFFLOAD": "1", "__VK_LAYER_NV_optimus": "NVIDIA_only", "__GLX_VENDOR_LIBRARY_NAME": "nvidia"}


def speeds(hz):
    """limits that fit the screen: every picture is then shown equally long"""
    return [round(hz / n) for n in range(2, 6) if hz / n >= 30]


def quick_speed(hz):
    """Low latency: half of a fast screen, 0 where that would be too slow. A card that has time left keeps no pictures waiting. Measured on a
    240 Hz laptop: 8.3 ms from the start of a picture to its end without a limit, 1.6 ms at 120. It helps only while the card can do more
    than the limit."""
    return round(hz / 2) if hz >= 200 else 0


def pace(now, hz):
    limits = [n for n in (now["fps"], quick_speed(hz) if now["quick"] else 0) if n]
    return min([hz, *limits])


def framed(now):
    return now["hud"] != "off" or now["quick"] or bool(now["fps"])


def size_of_menus(now, size=None):
    """in the frame the screen looks unscaled, so Roblox has to be told how large its menus should be"""
    return {"SDL_VIDEO_X11_SCALING_FACTOR": f"{(size or screen())[3]:.2f}"} if framed(now) else {}


def frame(now, size=None):
    """the words before the command of the game"""
    if not framed(now):
        return []
    if not shutil.which("gamescope"):
        raise Bad("MangoHud and limits need gamescope. Install it, or turn them off")
    w, h, hz, _ = size or screen()
    a = ["gamescope", "-W", str(w), "-H", str(h), "-w", str(w), "-h", str(h), "-r", str(pace(now, hz)), "-f"]
    if card := desktop_card():
        a += ["--prefer-vk-device", card]
    if now["hud"] != "off" and shutil.which("mangoapp"):
        a = ["env", f"MANGOHUD_CONFIG=legacy_layout=0,font_size={round(h / 50)},background_alpha=0.4,round_corners=10,{HUDS[now['hud']][1]}", *a, "--mangoapp"]
    return [*a, "--"]
