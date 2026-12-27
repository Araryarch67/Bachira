"""Reading and writing, all or nothing."""
import contextlib
import json
import os
import subprocess
import tempfile

from . import paths


class Bad(Exception):
    """Something the person should read."""


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, new = tempfile.mkstemp(dir=path.parent, prefix="." + path.name)
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data.encode() if isinstance(data, str) else data)
        os.chmod(new, path.stat().st_mode & 0o777 if path.exists() else 0o644)
        os.replace(new, path)
    except BaseException:
        with contextlib.suppress(OSError):
            os.unlink(new)
        raise


def read_json(path, default):
    try:
        d = json.loads(path.read_text())
        return d if isinstance(d, type(default)) else default
    except (OSError, ValueError):
        return default


def state():
    return read_json(paths.STATE, {})


def keep(**changes):
    write(paths.STATE, json.dumps(state() | changes, indent=2))


def run(*a, t=20):
    try:
        r = subprocess.run(a, capture_output=True, text=True, errors="replace", timeout=t, stdin=subprocess.DEVNULL)
        return r.returncode, r.stdout
    except (OSError, subprocess.TimeoutExpired):
        return 127, ""
