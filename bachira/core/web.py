"""Asking Roblox. Nothing here knows who you are: no login, no cookie."""
import json
import urllib.error
import urllib.parse
import urllib.request

from .files import Bad


def ask(url, **query):
    q = {k: v for k, v in query.items() if v not in (None, "")}
    req = urllib.request.Request(url + ("?" + urllib.parse.urlencode(q) if q else ""), headers={"User-Agent": "Mozilla/5.0 Bachira", "Accept": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=15) as r:
            return json.loads(r.read(8_000_000))
    except urllib.error.HTTPError as e:
        raise Bad("Roblox wants a short break. Try again in a minute" if e.code == 429 else f"Roblox answered {e.code}")
    except ValueError:
        raise Bad("Roblox sent something unreadable")
    except OSError:
        raise Bad("No answer. Check the internet connection")
