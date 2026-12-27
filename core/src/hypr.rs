//! What Hyprland knows about the window in front.
use serde_json::Value;

use crate::paths;
use crate::run::{run_for, which};

pub struct Front {
    /// it is the one of Roblox, or the frame around it
    pub roblox: bool,
    pub full: bool,
}

pub fn there() -> bool {
    which("hyprctl").is_some() && run_for(3, &["hyprctl", "version"]).0 == 0
}

pub fn get(a: &[&str]) -> Option<Value> {
    let (0, out) = run_for(3, a) else { return None };
    serde_json::from_str(&out).ok()
}

/// nothing when Hyprland did not answer
pub fn front() -> Option<Front> {
    let w = get(&["hyprctl", "-j", "activewindow"])?;
    Some(Front {
        roblox: w["class"] == paths::APP || w["class"] == "gamescope" && w["title"].as_str().is_some_and(|t| t.contains("Sober")),
        full: w["fullscreen"].as_i64().unwrap_or(0) != 0 || w["fullscreen"] == true,
    })
}
