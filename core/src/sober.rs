//! Sober and its settings. The login is never read.
use serde::Serialize;
use serde_json::Value;

use crate::files::{self, Dict};
use crate::run::run;
use crate::{Bad, Res, bad, flatpak, paths};

/// (key in the file of Sober, name, note)
pub const SWITCHES: [(&str, &str, &str); 8] = [
    ("server_location_indicator_enabled", "Where the server is", "Says the place when you join"),
    ("enable_hidpi", "Sharp on dense screens", "Draws every pixel of your screen"),
    ("enable_gamemode", "GameMode", "The processor gives the game priority"),
    ("close_on_leave", "Close after a game", "Leaving a game closes Roblox"),
    ("discord_rpc_enabled", "Show on Discord", "Your friends see what you play"),
    ("discord_rpc_show_join_button", "Join button on Discord", "Anyone who sees your profile can come along"),
    ("allow_gamepad_permission", "Gamepad", ""),
    ("use_opengl", "OpenGL instead of Vulkan", "Only when Roblox keeps crashing"),
];

pub fn installed() -> bool {
    flatpak::app(paths::APP)
}

pub fn running() -> bool {
    if cfg!(test) {
        return run(&["flatpak", "ps", "--columns=application"]).1.split_whitespace().any(|x| x == paths::APP);
    }
    flatpak::running(paths::APP)
}

/// the notes at the top, which JSON does not know, and the settings
fn split() -> Res<(String, Dict)> {
    let Ok(text) = std::fs::read_to_string(paths::config()) else { return Ok(Default::default()) };
    let (notes, body): (Vec<_>, Vec<_>) = text.lines().partition(|x| x.trim_start().starts_with("//"));
    let body = body.join("\n");
    if body.is_empty() {
        return Ok(Default::default());
    }
    match serde_json::from_str(&body) {
        Ok(Value::Object(d)) => Ok((notes.iter().map(|n| format!("{n}\n")).collect(), d)),
        _ => bad("Sober's settings file is broken. Delete it and open Sober once, then it makes a new one"),
    }
}

pub fn config() -> Res<Dict> {
    Ok(split()?.1)
}

pub fn change(key: &str, value: impl Into<Value>) -> Res {
    let (notes, mut d) = split()?;
    if d.is_empty() {
        return bad("Open Sober once first");
    }
    d.insert(key.into(), value.into());
    files::write(&paths::config(), format!("{notes}{}\n", wide(&d)))
}

/// JSON as Sober writes it, four spaces deep
pub fn wide(d: &Dict) -> String {
    let mut out = Vec::new();
    let mut to = serde_json::Serializer::with_formatter(&mut out, serde_json::ser::PrettyFormatter::with_indent(b"    "));
    d.serialize(&mut to).expect("a dictionary can always be written");
    String::from_utf8(out).unwrap_or_default()
}

/// what Sober hands to Roblox
pub fn fflags() -> Res<Dict> {
    Ok(match config()?.remove("fflags") {
        Some(Value::Object(d)) => d,
        _ => Dict::new(),
    })
}

/// Sober lives in a box. With one of these on and without what it needs, Sober only shows a window about permissions and Roblox does not start
const NEEDS: [(&str, &[(&str, &str)]); 2] =
    [("discord_rpc_enabled", &[("filesystem", "xdg-run/app/com.discordapp.Discord:create"), ("filesystem", "xdg-run/discord-ipc-0")]), ("allow_gamepad_permission", &[("device", "input")])];

fn allow(what: &[(&str, &str)]) -> Res {
    let words: Vec<String> = what.iter().map(|(kind, name)| format!("--{kind}={name}")).collect();
    let a: Vec<&str> = ["flatpak", "override", "--user"].into_iter().chain(words.iter().map(String::as_str)).chain([paths::APP]).collect();
    if run(&a).0 == 0 { Ok(()) } else { bad("Sober could not be given this permission") }
}

/// permissions that are needed by what is turned on, and are not there
fn missing() -> Vec<(&'static str, &'static str)> {
    let (Ok(c), (0, box_)) = (config(), run(&["flatpak", "info", "--show-permissions", paths::APP])) else { return Vec::new() };
    let given: Vec<&str> = box_.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| ["filesystems", "devices"].contains(k)).flat_map(|(_, v)| v.split(';')).collect();
    let all = NEEDS.iter().filter(|(k, _)| c.get(*k) == Some(&true.into())).flat_map(|n| n.1);
    all.filter(|(kind, name)| !given.contains(name) && !(*kind == "device" && given.contains(&"all"))).copied().collect()
}

pub fn allowed() -> bool {
    missing().is_empty()
}

pub fn allow_missing() -> Res {
    let m = missing();
    if m.is_empty() { Ok(()) } else { allow(&m) }
}

pub fn switch(key: &str, on: bool) -> Res {
    if !SWITCHES.iter().any(|s| s.0 == key) {
        return bad("There is no such setting");
    }
    if on && let Some((_, what)) = NEEDS.iter().find(|n| n.0 == key) {
        allow(what)?;
    }
    change(key, on)
}

/// whether there is a login at all; only looks at the size of the file
pub fn signed_in() -> bool {
    paths::sober_data().join("cookies").metadata().is_ok_and(|m| m.len() > 0)
}

impl From<serde_json::Error> for Bad {
    fn from(_: serde_json::Error) -> Self {
        Bad("This is not valid JSON".into())
    }
}
