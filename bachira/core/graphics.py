"""The picture. gamescope is a frame around the game: Roblox draws larger than the screen, the frame makes it finer, and a shader
sharpens the finished picture. Roblox itself is not touched, it only sees a larger screen."""
import json
import re
import shutil
from pathlib import Path

from . import files, flags, paths
from .files import Bad

TEMPLATE = Path(__file__).resolve().parents[2] / "data/picture.fx"
SCALES = [0.75, 1.0, 1.25, 1.5, 2.0]
START = {"frame": True, "scale": 1.5, "sharp": 45, "clarity": 35, "color": 25, "depth": 20, "fps": 0, "quick": False, "hud": "off", "card": "auto"}
# what MangoHud shows. It runs beside the game in the frame (mangoapp), nothing of it is loaded into Roblox
HUDS = {
    "off": ("Off", ""),
    "fps": ("FPS", "fps_only"),
    "more": ("More", "fps,frametime,frame_timing,gpu_stats,gpu_temp,cpu_stats,cpu_temp"),
    "all": ("Everything", "fps,frametime,frame_timing,gpu_stats,gpu_temp,gpu_power,gpu_core_clock,vram,cpu_stats,cpu_temp,cpu_power,ram,battery"),
}
PRESETS = {
    "light": {"name": "Light", "note": "For long battery life and weak cards", "look": {"scale": 0.75, "sharp": 40, "clarity": 15, "color": 15, "depth": 10}, "flags": {"textures": 2, "edges": 0, "detail": 0, "level": 0, "grass": 1}},
    "natural": {"name": "Natural", "note": "Finer, with the colors Roblox meant", "look": {"scale": 1.25, "sharp": 35, "clarity": 10, "color": 0, "depth": 0}, "flags": {"textures": 3, "edges": 2, "detail": 2, "level": 0, "grass": 0}},
    "clear": {"name": "Clear", "note": "Crisp lines and clear shapes", "look": {"scale": 1.5, "sharp": 45, "clarity": 35, "color": 25, "depth": 20}, "flags": {"textures": 3, "edges": 2, "detail": 3, "level": 3, "grass": 2}},
    "monster": {"name": "Monster", "note": "Everything your card can give", "look": {"scale": 2.0, "sharp": 55, "clarity": 50, "color": 40, "depth": 30}, "flags": {"textures": 3, "edges": 3, "detail": 3, "level": 3, "grass": 2}},
}


def look():
    return START | {k: v for k, v in files.state().get("look", {}).items() if k in START}


def change(**values):
    now = look()
    for k, v in values.items():
        if k not in START:
            raise Bad("There is no such setting")
        if k in ("sharp", "clarity", "color", "depth"):
            v = max(0, min(100, int(v)))
        elif k == "scale":
            v = min(SCALES, key=lambda s: abs(s - float(v)))
        elif k == "fps":
            v = max(0, min(500, int(v)))
        elif k == "hud":
            if v not in HUDS:
                raise Bad("There is no such setting")
            if v != "off" and not shutil.which("mangoapp"):
                raise Bad("MangoHud is not installed")
        elif k == "card":
            v = v if v in ("auto", "main") else "auto"
        else:
            v = bool(v)
        now[k] = v
    files.keep(look=now)
    return now


def preset(name):
    if name not in PRESETS:
        raise Bad("There is no such preset")
    p = PRESETS[name]
    flags.choose(**p["flags"])
    return change(frame=True, **p["look"])


def which(now, picked):
    """the preset that fits what is set, or nothing"""
    return next((k for k, p in PRESETS.items() if all(now[a] == b for a, b in p["look"].items()) and all(picked[a] == b for a, b in p["flags"].items())), "")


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


def shader(now):
    n = {"zoom": max(1.0, now["scale"]), "sharp": now["sharp"] / 100 * 1.5, "clarity": now["clarity"] / 100 * 0.9, "color": now["color"] / 100 * 0.8, "depth": now["depth"] / 100 * 0.6}
    text = TEMPLATE.read_text()
    for k, v in n.items():
        text = text.replace(f"@{k}@", f"{v:.4f}")
    return text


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
    240 Hz laptop at 3840x2400: 8.3 ms from the start of a picture to its end without a limit, 1.6 ms at 120. It helps only while the card
    can do more than the limit."""
    return round(hz / 2) if hz >= 200 else 0


def pace(now, hz):
    limits = [n for n in (now["fps"], quick_speed(hz) if now["quick"] else 0) if n]
    return min([hz, *limits])


def size_of_menus(now, size=None):
    """the frame looks like a large screen without scaling, so Roblox has to be told how large its menus should be"""
    if not now["frame"]:
        return {}
    return {"SDL_VIDEO_X11_SCALING_FACTOR": f"{max(1.0, (size or screen())[3] * now['scale']):.2f}"}


def frame(now, size=None):
    """the words before the command of the game"""
    if not now["frame"]:
        return []
    if not shutil.which("gamescope"):
        raise Bad("The picture settings need gamescope. Install it, or turn the frame off")
    w, h, hz, zoom = size or screen()
    a = ["gamescope", "-W", str(w), "-H", str(h), "-w", str(round(w * now["scale"] / 2) * 2), "-h", str(round(h * now["scale"] / 2) * 2), "-r", str(pace(now, hz)), "-f", "-F", "fsr" if now["scale"] < 1 else "linear"]
    # while a game holds the pointer, gamescope counts its way in the pixels of the large picture: at 5120 on a 1600 wide desktop the camera
    # turned 3.2 times too slowly. A free pointer is not touched by this
    a += ["-s", f"{zoom * now['scale']:.2f}"]
    if card := desktop_card():
        a += ["--prefer-vk-device", card]
    if now["scale"] < 1:
        a += ["--sharpness", str(round(20 - now["sharp"] / 5))]
    if any(now[k] for k in ("sharp", "clarity", "color", "depth")):
        files.write(paths.SHADERS / "Bachira.fx", shader(now))
        a += ["--reshade-effect", "Bachira.fx"]
    if now["hud"] != "off" and shutil.which("mangoapp"):
        a = ["env", f"MANGOHUD_CONFIG=legacy_layout=0,font_size={round(h / 50)},background_alpha=0.4,round_corners=10,{HUDS[now['hud']][1]}", *a, "--mangoapp"]
    return [*a, "--"]
