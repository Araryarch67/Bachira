"""The flag editor: one flag at a time, or many as JSON. Only names Roblox listens to are taken, the others would do nothing."""
import json

from . import files, sober
from .files import Bad
from .flags import ALLOWED, OURS

MANY = 200_000


def managed():
    return "flags_kept" not in files.state()


def listed():
    have = (sober.config().get("fflags") or {}) if managed() else files.state()["flags_kept"]
    return [{"name": k, "value": json.dumps(v) if not isinstance(v, str) else v, "heard": k in ALLOWED, "preset": k in OURS} for k, v in sorted(have.items())]


def _right(name, value):
    if name not in ALLOWED:
        raise Bad(f"Roblox does not listen to {name or 'a flag without a name'}")
    text = str(value).strip()
    if "Flag" in name:
        if text.lower() not in ("true", "false"):
            raise Bad(f"{name} is either true or false")
        return text.lower() == "true"
    try:
        return max(-2**31, min(2**31 - 1, int(text)))
    except ValueError:
        raise Bad(f"{name} needs a whole number")


def _save(have):
    if managed():
        sober.change(fflags=have)
    else:
        files.keep(flags_kept=have)


def _have():
    return dict((sober.config().get("fflags") or {}) if managed() else files.state()["flags_kept"])


def put(name, value):
    _save(_have() | {name.strip(): _right(name.strip(), value)})


def drop(name):
    have = _have()
    have.pop(name, None)
    _save(have)


def load(text):
    """takes a whole JSON; says how many came in and how many Roblox would ignore"""
    if len(text) > MANY:
        raise Bad("That is far too much")
    try:
        d = json.loads(text)
    except ValueError:
        raise Bad("This is not valid JSON")
    if not isinstance(d, dict):
        raise Bad("This is not a list of flags")
    good = {k: _right(k, v) for k, v in d.items() if k in ALLOWED}
    if good:
        _save(_have() | good)
    return {"taken": len(good), "ignored": len(d) - len(good)}


def text():
    return json.dumps(_have(), indent=4)


def reset():
    _save({})


def manage(on):
    """off: Roblox gets none of them, and Bachira keeps them for later"""
    if bool(on) == managed():
        return
    if on:
        kept = files.state()["flags_kept"]
        sober.change(fflags=kept)
        files.write(files.paths.STATE, json.dumps({k: v for k, v in files.state().items() if k != "flags_kept"}, indent=2))
    else:
        kept = _have()
        files.keep(flags_kept=kept)
        sober.change(fflags={})
