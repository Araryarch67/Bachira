"""Which speakers and microphone Roblox uses. Sober speaks to the sound system through PulseAudio's words, so naming a device is enough.
A device that is not there any more is no trouble: the sound then goes where all sound goes."""
import json

from . import files
from .files import Bad

KINDS = {"speaker": ("sinks", "PULSE_SINK"), "mic": ("sources", "PULSE_SOURCE")}


def _there(kind):
    code, out = files.run("pactl", "-f", "json", "list", KINDS[kind][0], t=4)
    try:
        rows = json.loads(out) if code == 0 else []
        return [{"id": str(d["name"]), "name": str(d.get("description") or d["name"])[:80]} for d in rows if kind == "speaker" or not str(d["name"]).endswith(".monitor")]
    except (ValueError, KeyError, TypeError):
        return []


def picked():
    return {"speaker": "", "mic": ""} | {k: str(v) for k, v in files.state().get("sound", {}).items() if k in KINDS}


def shown():
    """the devices of each kind; one that was chosen and is unplugged stays in the list"""
    now, out = picked(), {}
    for kind in KINDS:
        rows = _there(kind)
        if now[kind] and not any(r["id"] == now[kind] for r in rows):
            rows.append({"id": now[kind], "name": "Not connected right now"})
        out[kind] = {"devices": [{"id": "", "name": "Like everything else"}, *rows], "at": now[kind]}
    return out


def pick(kind, name):
    if kind not in KINDS or name and name not in [r["id"] for r in _there(kind)] + [picked()[kind]]:
        raise Bad("This device is not there")
    files.keep(sound=picked() | {kind: name})


def env():
    now = picked()
    return {var: now[kind] for kind, (_, var) in KINDS.items() if now[kind]}
