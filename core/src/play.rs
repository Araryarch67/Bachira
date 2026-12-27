//! Starting Roblox.
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use crate::run::{self, nap, run};
use crate::{Res, bad, files, graphics, mods, paths, prefs, sober, sound};

/// what Sober is told: nothing, a link from the browser as it is, or a game with a server or the code of a private one
pub fn link(place: &str, server: &str) -> Res<Option<String>> {
    if place.is_empty() {
        return Ok(None);
    }
    if let Some(rest) = place.strip_prefix("roblox:").or(place.strip_prefix("roblox-player:"))
        && (1..=6000).contains(&rest.len())
        && rest.bytes().all(|b| b.is_ascii_graphic())
    {
        return Ok(Some(place.into()));
    }
    let word = |s: &str| (8..=80).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if place.len() > 20 || !place.bytes().all(|b| b.is_ascii_digit()) || !server.is_empty() && !word(server) {
        return bad("That is not a game");
    }
    let id = server.len() == 36 && server.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f' | b'-'));
    let server = if server.is_empty() { String::new() } else { format!("&{}={server}", if id { "gameInstanceId" } else { "linkCode" }) };
    Ok(Some(format!("roblox://experiences/start?placeId={place}{server}")))
}

pub fn command(place: &str, server: &str) -> Res<Vec<String>> {
    let (now, screen) = (graphics::look(), graphics::screen());
    let env = [graphics::cards(&now, graphics::nvidia()), graphics::size_of_menus(&now, screen), sound::env()].concat();
    let mut a = graphics::frame(&now, screen, graphics::desktop_card())?;
    a.extend(["flatpak".into(), "run".into()]);
    a.extend(env.iter().map(|(k, v)| format!("--env={k}={v}")));
    a.push(paths::APP.into());
    a.extend(link(place, server)?);
    Ok(a)
}

/// runs something that lives on when this window is closed. `after` runs at its end, also when it is ended the hard way
fn beside(name: &str, a: Vec<String>, log: Option<&Path>, after: Option<String>) {
    let mut all: Vec<String> = ["systemd-run", "--user", "--collect", "--quiet"].map(String::from).into();
    all.extend([format!("--unit=bachira-{name}"), format!("--description=Bachira {name}")]);
    if let Some(l) = log {
        all.extend([format!("--property=StandardOutput=truncate:{}", l.display()), format!("--property=StandardError=append:{}", l.display())]);
    }
    all.extend(after.map(|a| format!("--property=ExecStopPost={a}")));
    all.push("--".into());
    all.extend(a.iter().cloned());
    if run(&all.iter().map(String::as_str).collect::<Vec<_>>()).0 != 0 {
        let _ = run::start(&a, log);
    }
}

/// a program that is still open after an update would start Roblox the old way
fn born() -> Option<(u64, i64)> {
    paths::program().metadata().ok().map(|m| (m.ino(), m.mtime()))
}
static BORN: OnceLock<Option<(u64, i64)>> = OnceLock::new();

/// to be called when the program starts
pub fn remember() {
    BORN.get_or_init(born);
}

pub fn start(place: &str, server: &str, instead: bool) -> Res {
    link(place, server)?;
    if BORN.get().is_some_and(|b| *b != born()) {
        return bad("Bachira was updated. Close this window and open it again");
    }
    if !sober::installed() {
        return bad("Sober is not installed yet");
    }
    if sober::running() {
        if !instead && prefs::is("confirm") {
            return bad("Roblox is open already");
        }
        stop();
    }
    if paths::roblox().is_some() {
        let _ = std::fs::remove_dir_all(paths::cache().join("roblox-before"));
    }
    let _ = mods::Mods::read().settle(); // a font that is gone should not keep anyone from playing
    let (a, log) = (command(place, server)?, paths::cache().join("last.log"));
    std::fs::create_dir_all(paths::cache())?;
    let me = |words: &[&str]| std::iter::once(paths::program().to_string_lossy().into_owned()).chain(words.iter().map(|w| w.to_string())).collect::<Vec<_>>();
    beside("game", a, Some(&log), None);
    beside("watch", me(&["watch"]), None, None);
    let level = graphics::look().crisp;
    if level != "off" {
        beside("crisp", me(&["crisp", &level]), None, Some(me(&["crisp", "off"]).join(" ")));
    }
    if prefs::prefs()["start"] != "off" {
        beside("start", me(&["splash"]), None, None);
    }
    Ok(())
}

pub fn stop() {
    run(&["flatpak", "kill", paths::APP]);
    for _ in 0..40 {
        if !sober::running() {
            break;
        }
        nap(0.2);
    }
    run(&["systemctl", "--user", "stop", "bachira-game"]);
    // the watcher writes down what was played, then goes by itself
    for _ in 0..20 {
        if run(&["systemctl", "--user", "is-active", "--quiet", "bachira-watch"]).0 != 0 {
            return;
        }
        nap(0.25);
    }
    run(&["systemctl", "--user", "stop", "bachira-watch"]);
}

/// how far the start is: 0 asked, 1 Sober runs, 2 Roblox loads, 3 there
pub fn stage() -> u8 {
    if !sober::running() {
        return 0;
    }
    let f = paths::logs().join("latest.log");
    let new = f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().unwrap_or_default() < Duration::from_secs(60));
    let text = if new { files::read_text(&f).unwrap_or_default() } else { String::new() };
    let has = |x: &str| text.contains(x);
    if has(r#""type":"game_loaded""#) || has("app_ready") {
        3
    } else if has("Vulkan Device") || has("[FLog::Graphics]") {
        2
    } else {
        1
    }
}
