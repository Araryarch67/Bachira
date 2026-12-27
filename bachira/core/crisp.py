"""Sharper lines, by Hyprland itself: its screen shader is on only while Roblox fills the screen and has the focus. Neither the game nor the
mouse has anything to do with it. A shader the user has set is left alone."""
import json
import shutil
import time

from . import files, paths, sober

LEVELS = {"off": 0, "soft": 0.35, "strong": 0.7}
FILE = paths.CACHE / "crisp.frag"
TEXT = """#version 300 es
// Bachira: sharper lines. A pixel moves away from its neighbors, but never beyond the lightest and darkest of them, so there are no halos
precision highp float;
in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;
void main() {
    vec4 c = texture(tex, v_texcoord);
    vec2 p = 1.0 / vec2(textureSize(tex, 0));
    vec3 a = texture(tex, v_texcoord + vec2(p.x, 0.0)).rgb, b = texture(tex, v_texcoord - vec2(p.x, 0.0)).rgb;
    vec3 d = texture(tex, v_texcoord + vec2(0.0, p.y)).rgb, e = texture(tex, v_texcoord - vec2(0.0, p.y)).rgb;
    vec3 low = min(c.rgb, min(min(a, b), min(d, e))), high = max(c.rgb, max(max(a, b), max(d, e)));
    fragColor = vec4(clamp(c.rgb + (4.0 * c.rgb - a - b - d - e) * @much@, low, high), c.a);
}
"""


def there():
    return shutil.which("hyprctl") is not None and files.run("hyprctl", "version", t=3)[0] == 0


def _now():
    try:
        d = json.loads(files.run("hyprctl", "-j", "getoption", "decoration:screen_shader", t=3)[1])
        said = str(d.get("str", ""))
        return "" if said == "[[EMPTY]]" else said
    except (ValueError, AttributeError):
        return ""


def _set(path):
    code, said = files.run("hyprctl", "eval", f"hl.config({{ decoration = {{ screen_shader = {json.dumps(str(path))} }} }})", t=3)
    if code or said.strip() != "ok":            # a config in the old language has no eval
        files.run("hyprctl", "keyword", "decoration:screen_shader", str(path) or "[[EMPTY]]", t=3)


def off():
    if _now() == str(FILE):
        _set("")


def _playing():
    try:
        w = json.loads(files.run("hyprctl", "-j", "activewindow", t=3)[1])
        return bool(w.get("fullscreen")) and (w.get("class") == paths.APP or w.get("class") == "gamescope" and "Sober" in w.get("title", ""))
    except (ValueError, AttributeError):
        return False


def watch(level):
    """lives as long as Roblox does"""
    if not LEVELS.get(level) or not there() or _now() not in ("", str(FILE)):
        return
    files.write(FILE, TEXT.replace("@much@", f"{LEVELS[level]:.2f}"))
    is_on, last = False, time.time()
    try:
        while time.time() - last < 20:
            if _playing() != is_on:
                is_on = not is_on
                _set(FILE if is_on else "")
            if is_on or sober.running():
                last = time.time()
            time.sleep(0.7)
    finally:
        off()
