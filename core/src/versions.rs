//! Earlier versions of Sober, for when a new one does not work here. Flathub keeps them; going back turns off updates by Bachira until you
//! ask for one.
use serde_json::{Value, json};

use crate::run::{run, run_for};
use crate::setup::{self, Tell};
use crate::{Res, bad, files, paths, sober};

const MOST: usize = 12;

/// (commit, day) from the newest on
pub fn read(log: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for l in log.lines().map(str::trim) {
        if let Some(c) = l.strip_prefix("Commit:").map(str::trim).filter(|c| good(c)) {
            out.push((c.into(), String::new()));
        } else if let (Some(d), Some(last)) = (l.strip_prefix("Date:"), out.last_mut()) {
            last.1 = d.trim().chars().take(10).collect();
        }
    }
    out.retain(|v| !v.1.is_empty());
    out
}

fn good(commit: &str) -> bool {
    commit.len() == 64 && commit.bytes().all(|b| b.is_ascii_hexdigit())
}

fn now() -> String {
    run(&["flatpak", "info", "--show-commit", paths::APP]).1.trim().into()
}

pub fn held() -> bool {
    files::state().contains_key("held")
}

pub fn release() -> Res {
    let mut d = files::state();
    match d.shift_remove("held") {
        Some(_) => files::write(&paths::state(), files::pretty(&d)),
        None => Ok(()),
    }
}

/// asks Flathub, so it can take a moment
pub fn shown() -> Res<Value> {
    let from = run(&["flatpak", "info", "--show-origin", paths::APP]).1;
    let (code, log) = run_for(30, &["env", "LC_ALL=C.UTF-8", "flatpak", "remote-info", "--log", from.trim(), paths::APP]);
    let all = read(&log);
    if code != 0 || all.is_empty() {
        return bad("Flathub did not answer. Check the internet connection");
    }
    let rows: Vec<Value> = all.iter().take(MOST).enumerate().map(|(i, (c, d))| json!({ "id": c, "name": format!("{d}{}", if i == 0 { ", the newest" } else { "" }) })).collect();
    Ok(json!({ "all": rows, "at": now() }))
}

pub fn take(commit: &str, tell: Tell) -> Res {
    if !good(commit) {
        return bad("There is no such version");
    }
    if sober::running() {
        return bad("Close Roblox first");
    }
    if now() == commit {
        return Ok(());
    }
    setup::fetch(&["update", "--noninteractive", "-y", &format!("--commit={commit}"), paths::APP], paths::APP, tell)?;
    if now() != commit {
        return bad("Flathub did not hand out this version");
    }
    files::keep("held", commit)
}
