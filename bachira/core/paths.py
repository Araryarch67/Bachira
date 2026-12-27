"""Where everything lives."""
import os
from pathlib import Path

HOME = Path.home()
APP = "org.vinegarhq.Sober"
SOBER = HOME / ".var/app" / APP
CONFIG = SOBER / "config/sober/config.json"
DATA = SOBER / "data/sober"
OVERLAY = DATA / "asset_overlay"            # files in here stand in for the ones of Roblox
LOGS = DATA / "sober_logs"
PACKAGES = DATA / "packages/x86_64/com.roblox.client"

_data = Path(os.environ.get("XDG_DATA_HOME") or HOME / ".local/share")
MINE = _data / "bachira"
STATE = MINE / "state.json"
CACHE = Path(os.environ.get("XDG_CACHE_HOME") or HOME / ".cache") / "bachira"
SHADERS = HOME / ".local/share/gamescope/reshade/Shaders"      # gamescope looks here and nowhere else, whatever XDG says
APPS = _data / "applications"


ROOT = Path(__file__).resolve().parents[2]
SELF = ROOT / "bin/bachira"


def roblox():
    """the package of Roblox that Sober fetched, or None"""
    f = PACKAGES / "base.apk"
    if f.is_file():
        return f
    return max(PACKAGES.glob("*.apk"), key=lambda p: p.stat().st_size, default=None) if PACKAGES.is_dir() else None
