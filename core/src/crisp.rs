//! Sharper lines, by Hyprland itself: its screen shader is on only while Roblox fills the screen and has the focus. Neither the game nor the
//! mouse has anything to do with it. A shader the user has set is left alone.
use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;

use crate::{Res, files, hypr, paths, sober};

pub const LEVELS: [(&str, f64); 3] = [("off", 0.0), ("soft", 0.35), ("strong", 0.7)];
const TEXT: &str = include_str!("crisp.frag");

pub fn file() -> PathBuf {
    paths::cache().join("crisp.frag")
}

fn set_now() -> String {
    let said = hypr::get("getoption decoration:screen_shader").unwrap_or_default()["str"].as_str().unwrap_or("").to_string();
    if said == "[[EMPTY]]" { String::new() } else { said }
}

fn set(path: &str) {
    let said = hypr::ask(&format!("/eval hl.config({{ decoration = {{ screen_shader = {} }} }})", json!(path)));
    if said.is_none_or(|s| s.trim() != "ok") {
        // a config in the old language has no eval
        hypr::ask(&format!("/keyword decoration:screen_shader {}", if path.is_empty() { "[[EMPTY]]" } else { path }));
    }
}

pub fn off() {
    if set_now() == file().to_string_lossy() {
        set("");
    }
}

fn playing() -> bool {
    hypr::front().is_some_and(|w| w.roblox && w.full)
}

/// lives as long as Roblox does
pub fn watch(level: &str) -> Res {
    let much = LEVELS.iter().find(|l| l.0 == level).map_or(0.0, |l| l.1);
    let ours = file().to_string_lossy().into_owned();
    if much == 0.0 || !hypr::there() || ![String::new(), ours.clone()].contains(&set_now()) {
        return Ok(());
    }
    files::write(&file(), TEXT.replace("@much@", &format!("{much:.2}")))?;
    let (mut on, mut last) = (false, files::now());
    let mut ear = hypr::Ear::default();
    while files::now() - last < 20 {
        if playing() != on {
            on = !on;
            set(if on { &ours } else { "" });
        }
        if on || sober::running() {
            last = files::now();
        }
        ear.wait(Duration::from_secs(5));
    }
    off();
    Ok(())
}
