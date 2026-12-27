//! What Roblox lets you change about its picture. It keeps a list of allowed FastFlags and ignores all others:
//! https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569
use serde_json::{Value, json};

use crate::files::{self, Dict};
use crate::{Res, bad, sober};

pub const ALLOWED: [&str; 18] = [
    "DFIntCSGLevelOfDetailSwitchingDistance",
    "DFIntCSGLevelOfDetailSwitchingDistanceL12",
    "DFIntCSGLevelOfDetailSwitchingDistanceL23",
    "DFIntCSGLevelOfDetailSwitchingDistanceL34",
    "FFlagHandleAltEnterFullscreenManually",
    "DFFlagTextureQualityOverrideEnabled",
    "DFIntTextureQualityOverride",
    "FIntDebugForceMSAASamples",
    "DFFlagDisableDPIScale",
    "FFlagDebugGraphicsPreferD3D11",
    "FFlagDebugSkyGray",
    "DFFlagDebugPauseVoxelizer",
    "DFIntDebugFRMQualityLevelOverride",
    "FIntFRMMaxGrassDistance",
    "FIntFRMMinGrassDistance",
    "FFlagDebugGraphicsPreferVulkan",
    "FFlagDebugGraphicsPreferOpenGL",
    "FIntGrassMovementReducedMotionFactor",
];

/// a flag is on, or a number
#[derive(Clone, Copy)]
pub enum To {
    On,
    Is(i64),
}
use To::{Is, On};

impl From<To> for Value {
    fn from(t: To) -> Value {
        match t {
            On => json!(true),
            Is(n) => json!(n),
        }
    }
}

type Flags = &'static [(&'static str, To)];

/// one choice in the window is one or more flags; an empty one leaves it to Roblox
pub struct Choice {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub options: &'static [(&'static str, Flags)],
}

macro_rules! textures {
    ($n:literal) => {
        &[("DFFlagTextureQualityOverrideEnabled", On), ("DFIntTextureQualityOverride", Is($n))]
    };
}
macro_rules! edges {
    ($n:literal) => {
        &[("FIntDebugForceMSAASamples", Is($n))]
    };
}
macro_rules! level {
    ($n:literal) => {
        &[("DFIntDebugFRMQualityLevelOverride", Is($n))]
    };
}
macro_rules! grass {
    ($most:literal, $least:literal) => {
        &[("FIntFRMMaxGrassDistance", Is($most)), ("FIntFRMMinGrassDistance", Is($least))]
    };
}
macro_rules! detail {
    ($a:literal, $b:literal, $c:literal, $d:literal) => {
        &[
            ("DFIntCSGLevelOfDetailSwitchingDistance", Is($a)),
            ("DFIntCSGLevelOfDetailSwitchingDistanceL12", Is($b)),
            ("DFIntCSGLevelOfDetailSwitchingDistanceL23", Is($c)),
            ("DFIntCSGLevelOfDetailSwitchingDistanceL34", Is($d)),
        ]
    };
}

pub const CHOICES: [Choice; 6] = [
    Choice { id: "textures", name: "Textures", note: "How sharp surfaces are up close", options: &[("Roblox decides", &[]), ("Low", textures!(0)), ("Medium", textures!(2)), ("Best", textures!(3))] },
    Choice { id: "edges", name: "Smooth edges", note: "Removes the stairs on slanted lines", options: &[("Roblox decides", &[]), ("2x", edges!(2)), ("4x", edges!(4)), ("8x", edges!(8))] },
    Choice {
        id: "detail",
        name: "Detail far away",
        note: "From how far objects lose their shape",
        options: &[("Roblox decides", &[]), ("Near", detail!(0, 0, 0, 0)), ("Far", detail!(500, 500, 1000, 1500)), ("Very far", detail!(1000, 1000, 2000, 3000))],
    },
    Choice {
        id: "level",
        name: "Light and shadows",
        note: "The graphics level, no matter what the slider in the game says",
        options: &[("The slider", &[]), ("3", level!(3)), ("10", level!(10)), ("21", level!(21))],
    },
    Choice {
        id: "scaling",
        name: "Dense screens",
        note: "Whether the scale of the screen may make the picture coarser",
        options: &[("Roblox decides", &[]), ("Full quality", &[("DFFlagDisableDPIScale", On)])],
    },
    Choice { id: "grass", name: "Grass", note: "", options: &[("Roblox decides", &[]), ("Off", grass!(0, 0)), ("Far", grass!(500, 300))] },
];

/// all of them at once, in the order of CHOICES
pub const SETS: [(&str, &str, [i64; 6]); 3] = [("roblox", "Roblox decides", [0; 6]), ("fast", "Fast", [2, 0, 1, 1, 0, 1]), ("best", "Best", [3, 3, 3, 3, 1, 2])];

impl Choice {
    fn owns(&self, flag: &str) -> bool {
        self.options.iter().any(|(_, f)| f.iter().any(|(n, _)| *n == flag))
    }
}

pub fn ours(flag: &str) -> bool {
    CHOICES.iter().any(|c| c.owns(flag))
}

/// the chosen option of each, by its place; -1 when the flags were set to something else
pub fn current() -> Res<[i64; 6]> {
    let kept = files::part("flags_kept");
    let have = if kept.is_empty() { sober::fflags()? } else { kept };
    Ok(CHOICES.map(|c| {
        let now: Dict = have.iter().filter(|(k, _)| c.owns(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
        let fits = |f: Flags| f.len() == now.len() && f.iter().all(|(n, to)| now.get(*n) == Some(&Value::from(*to)));
        c.options.iter().position(|(_, f)| fits(f)).map_or(-1, |i| i as i64)
    }))
}

pub fn which(picked: &[i64; 6]) -> &'static str {
    SETS.iter().find(|s| s.2 == *picked).map_or("", |s| s.0)
}

pub fn together(name: &str) -> Res {
    match SETS.iter().find(|s| s.0 == name) {
        Some(s) => choose(&CHOICES.iter().map(|c| c.id).zip(s.2).collect::<Vec<_>>()),
        None => bad("There is no such choice"),
    }
}

pub fn choose(picks: &[(&str, i64)]) -> Res {
    if files::state().contains_key("flags_kept") {
        return bad("Flags are turned off. Turn them on under Flags first");
    }
    let mut have = sober::fflags()?;
    for (key, at) in picks {
        let Some(c) = CHOICES.iter().find(|c| c.id == *key) else { return bad("There is no such choice") };
        let Some((_, flags)) = usize::try_from(*at).ok().and_then(|i| c.options.get(i)) else { return bad("There is no such choice") };
        have.retain(|k, _| !c.owns(k));
        have.extend(flags.iter().map(|(n, to)| (n.to_string(), Value::from(*to))));
    }
    sober::change("fflags", have)
}
