"""The mouse pointer of your desktop, as a picture Roblox can use: 64 by 64, with the tip in the middle."""
import os
import struct
import zlib
from pathlib import Path

from .files import Bad, run


def _file(theme, seen=()):
    for base in (Path.home() / ".local/share/icons", Path.home() / ".icons", Path("/usr/share/icons")):
        for name in ("left_ptr", "default"):
            if (f := base / theme / "cursors" / name).exists():
                return f
    for base in (Path.home() / ".local/share/icons", Path.home() / ".icons", Path("/usr/share/icons")):
        try:
            for line in (base / theme / "index.theme").read_text().splitlines():
                if line.startswith("Inherits=") and (n := line[9:].split(",")[0].strip()) not in (*seen, theme):
                    return _file(n, (*seen, theme))
        except OSError:
            pass
    return None


def png(w, h, rgba):
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    rows = b"".join(b"\0" + bytes(rgba[y * w * 4:(y + 1) * w * 4]) for y in range(h))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


def desktop():
    theme = os.environ.get("XCURSOR_THEME") or run("gsettings", "get", "org.gnome.desktop.interface", "cursor-theme", t=4)[1].strip().strip("'") or "default"
    f = _file(theme)
    if not f:
        raise Bad("No pointer of the desktop was found")
    b = f.read_bytes()
    try:
        if b[:4] != b"Xcur":
            raise ValueError
        head, _, n = struct.unpack_from("<3I", b, 4)
        toc = [struct.unpack_from("<3I", b, head + 12 * i) for i in range(min(n, 5000))]
        at = min((t for t in toc if t[0] == 0xFFFD0002), key=lambda t: abs(t[1] - 32))[2]
        w, h, hx, hy = struct.unpack_from("<4I", b, at + 16)
        if w * h > 1 << 16:
            raise ValueError
        px = b[at + 36:at + 36 + w * h * 4]
        page = bytearray(64 * 64 * 4)
        for y in range(h):
            for x in range(w):
                tx, ty = 32 + x - hx, 32 + y - hy
                if 0 <= tx < 64 and 0 <= ty < 64:
                    bl, g, r, a = px[(y * w + x) * 4:(y * w + x) * 4 + 4]
                    if a:
                        page[(ty * 64 + tx) * 4:(ty * 64 + tx) * 4 + 4] = bytes((min(255, r * 255 // a), min(255, g * 255 // a), min(255, bl * 255 // a), a))
    except (ValueError, struct.error):
        raise Bad("The pointer of the desktop could not be read")
    return png(64, 64, page)
