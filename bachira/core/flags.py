"""What Roblox lets you change about its picture. It keeps a list of allowed FastFlags and ignores all others:
https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569"""
from . import files, sober
from .files import Bad

ALLOWED = """DFIntCSGLevelOfDetailSwitchingDistance DFIntCSGLevelOfDetailSwitchingDistanceL12 DFIntCSGLevelOfDetailSwitchingDistanceL23
DFIntCSGLevelOfDetailSwitchingDistanceL34 FFlagHandleAltEnterFullscreenManually DFFlagTextureQualityOverrideEnabled DFIntTextureQualityOverride
FIntDebugForceMSAASamples DFFlagDisableDPIScale FFlagDebugGraphicsPreferD3D11 FFlagDebugSkyGray DFFlagDebugPauseVoxelizer
DFIntDebugFRMQualityLevelOverride FIntFRMMaxGrassDistance FIntFRMMinGrassDistance FFlagDebugGraphicsPreferVulkan
FFlagDebugGraphicsPreferOpenGL FIntGrassMovementReducedMotionFactor""".split()

_far = ["DFIntCSGLevelOfDetailSwitchingDistance" + x for x in ("", "L12", "L23", "L34")]


def _tex(n): return {"DFFlagTextureQualityOverrideEnabled": True, "DFIntTextureQualityOverride": n}
def _dist(*n): return dict(zip(_far, n))


# one choice in the window is one or more flags; {} leaves it to Roblox
CHOICES = {
    "textures": ("Textures", "How sharp surfaces are up close", [("Roblox decides", {}), ("Low", _tex(0)), ("Medium", _tex(2)), ("Best", _tex(3))]),
    "edges": ("Smooth edges", "Removes the stairs on slanted lines", [("Roblox decides", {}), *((f"{n}x", {"FIntDebugForceMSAASamples": n}) for n in (2, 4, 8))]),
    "detail": ("Detail far away", "From how far objects lose their shape", [("Roblox decides", {}), ("Near", _dist(0, 0, 0, 0)), ("Far", _dist(500, 500, 1000, 1500)), ("Very far", _dist(1000, 1000, 2000, 3000))]),
    "level": ("Light and shadows", "The graphics level, no matter what the slider in the game says", [("The slider", {}), *((str(n), {"DFIntDebugFRMQualityLevelOverride": n}) for n in (3, 10, 21))]),
    "scaling": ("Dense screens", "Whether the scale of the screen may make the picture coarser", [("Roblox decides", {}), ("Full quality", {"DFFlagDisableDPIScale": True})]),
    "grass": ("Grass", "", [("Roblox decides", {}), ("Off", {"FIntFRMMaxGrassDistance": 0, "FIntFRMMinGrassDistance": 0}), ("Far", {"FIntFRMMaxGrassDistance": 500, "FIntFRMMinGrassDistance": 300})]),
}
# all of them at once
SETS = {
    "roblox": ("Roblox decides", dict.fromkeys(CHOICES, 0)),
    "fast": ("Fast", {"textures": 2, "edges": 0, "detail": 1, "level": 1, "scaling": 0, "grass": 1}),
    "best": ("Best", {"textures": 3, "edges": 3, "detail": 3, "level": 3, "scaling": 1, "grass": 2}),
}
OURS = {f for _, _, options in CHOICES.values() for _, flags in options for f in flags}


def current():
    """the chosen option of each, by its place; -1 when the flags were set to something else"""
    have = files.state().get("flags_kept") or sober.config().get("fflags") or {}
    out = {}
    for key, (_, _, options) in CHOICES.items():
        mine = {f for _, flags in options for f in flags}
        now = {k: v for k, v in have.items() if k in mine}
        out[key] = next((i for i, (_, flags) in enumerate(options) if flags == now), -1)
    return out


def which(picked):
    return next((k for k, (_, s) in SETS.items() if s == picked), "")


def together(name):
    if name not in SETS:
        raise Bad("There is no such choice")
    choose(**SETS[name][1])


def choose(**picks):
    if "flags_kept" in files.state():
        raise Bad("Flags are turned off. Turn them on under Flags first")
    have = dict(sober.config().get("fflags") or {})
    for key, at in picks.items():
        if key not in CHOICES or not 0 <= int(at) < len(CHOICES[key][2]):
            raise Bad("There is no such choice")
        options = CHOICES[key][2]
        for f in {f for _, flags in options for f in flags}:
            have.pop(f, None)
        have.update(options[int(at)][1])
    sober.change(fflags=have)
