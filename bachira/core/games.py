"""Names and pictures for the games in the activity list. Choosing a game happens in Roblox."""
import json
import re
import time

from . import files, paths
from .files import Bad
from .web import ask

KNOWN = paths.CACHE / "games.json"
SAMPLE = "4924922222"            # for the example on the Picture page while nothing was played yet


def _picture(universe):
    d = ask("https://thumbnails.roblox.com/v1/games/multiget/thumbnails", universeIds=universe, size="768x432", format="Png", countPerUniverse=1)
    return next((t["imageUrl"] for g in d.get("data") or [] for t in g.get("thumbnails") or [] if str(t.get("imageUrl")).startswith("https://")), "")


def about(place):
    """name and picture of a place, kept for a week; never fails, a game without a name is still a game"""
    place = str(place)
    none = {"name": f"Game {place}", "picture": ""}
    if not re.fullmatch(r"\d{1,20}", place):
        return none
    had = files.read_json(KNOWN, {}).get(place)
    if had and time.time() - had.get("at", 0) < 7 * 86400:
        return had
    try:
        universe = ask(f"https://apis.roblox.com/universes/v1/places/{place}/universe").get("universeId")
        if not universe:
            return had or none
        name = (ask("https://games.roblox.com/v1/games", universeIds=universe).get("data") or [{}])[0].get("name")
        card = {"name": name or none["name"], "picture": _picture(universe), "at": int(time.time())}
    except Bad:
        return had or none
    files.write(KNOWN, json.dumps(files.read_json(KNOWN, {}) | {place: card}))
    return card
