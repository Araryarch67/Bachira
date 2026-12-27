"""What Sober writes down while Roblox runs. Only a few lines are looked at."""
import re

from . import paths

CLOCK = re.compile(r"Roblox: (\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)")
GAME = re.compile(r'"place_id":\s*"(\d+)"[^\n]*?"type":\s*"game_loaded"')
CARD = re.compile(r"Vulkan Device: ([^\n]*[A-Za-z][^\n]*)")


def card():
    """the graphics card Roblox used last"""
    try:
        names = [m for m in CARD.findall((paths.LOGS / "latest.log").read_text(errors="replace")) if not re.match(r"Vendor|Driver|API", m)]
        return names[-1].strip() if names else ""
    except OSError:
        return ""
