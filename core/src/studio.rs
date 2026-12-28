//! Roblox Studio, which runs in Vinegar, from the makers of Sober: opening it, a few settings of Vinegar, and the way in for programs that
//! speak MCP, such as Claude Code. Studio brings its own MCP server, a program for Windows; here it only gets started at the right place.
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use regex_lite::Regex;
use serde_json::{Value, json};
use toml_edit::{DocumentMut, Item, Table, TableLike, value};

use crate::run;
use crate::setup::{self, Tell};
use crate::{Bad, Res, bad, files, flatpak, graphics, harness, hypr, paths};

pub const VINEGAR: &str = "org.vinegarhq.Vinegar";
const SERVER: &str = "StudioMCP.exe";

/// (name in the file of Vinegar, name). The first one is what Vinegar takes by itself
const RENDERERS: [(&str, &str); 5] =
    [("DXVK", "DXVK, the usual one"), ("DXVK-Sarek", "DXVK for older cards"), ("Vulkan", "Vulkan"), ("D3D11", "Direct3D 11 by Wine"), ("D3D11FL10", "Direct3D 10 by Wine")];
/// both are on as long as the file does not say otherwise
const SWITCHES: [(&str, &str, &str); 2] = [("gamemode", "GameMode", "The processor gives Studio priority"), ("discord_rpc", "Show on Discord", "Your friends see what you work on")];

/// how large Studio is, in percent; 0 is as the desktop has it
const SIZES: [u64; 7] = [0, 100, 125, 150, 175, 200, 250];

/// stands in the file for letters, so that one the person wrote is left alone
const OURS: &str = "Written by Bachira, from the Studio page";

fn folder() -> PathBuf {
    paths::home().join(".var/app").join(VINEGAR)
}
fn data() -> PathBuf {
    folder().join("data/vinegar")
}
fn config() -> PathBuf {
    folder().join("config/vinegar/config.toml")
}
pub fn logs() -> PathBuf {
    folder().join("cache/vinegar/logs")
}

/// a missing file is an empty one, as it is for Vinegar
fn read() -> Res<DocumentMut> {
    let text = match fs::read_to_string(config()) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        text => text?,
    };
    text.parse().map_err(|_| Bad("Vinegar's settings file is broken. Mend or delete it, then Vinegar makes a new one".into()))
}

fn part(d: &DocumentMut) -> Option<&dyn TableLike> {
    d.get("studio")?.as_table_like()
}

/// what Bachira itself remembers about Studio: its size, its letters, and the card it runs on
fn size() -> u64 {
    files::part("studio").get("size").and_then(Value::as_u64).filter(|n| SIZES.contains(n)).unwrap_or(0)
}
fn saving() -> bool {
    files::part("studio").get("card") == Some(&json!("main"))
}

fn plain() -> bool {
    files::part("studio").get("letters") == Some(&json!("plain"))
}

fn remember(key: &str, to: &Value) -> Res {
    let good = match key {
        "size" => to.as_u64().is_some_and(|n| SIZES.contains(&n)),
        "letters" => to == "windows" || to == "plain",
        _ => to == "auto" || to == "main",
    };
    if !good {
        return bad("There is no such setting");
    }
    let mut d = files::part("studio");
    d.insert(key.into(), to.clone());
    files::keep("studio", d)
}

/// The registry of Wine with these numbers about the desktop in it. Nothing when it is not as expected
pub fn desk(registry: &str, set: &[(&str, u32)]) -> Option<String> {
    let start = registry.find("\n[Control Panel\\\\Desktop]")? + 1;
    let end = registry[start..].find("\n[").map_or(registry.len(), |n| start + n);
    let mut part: Vec<String> = registry[start..end].lines().map(String::from).collect();
    for (name, n) in set {
        let (begin, line) = (format!("\"{name}\"="), format!("\"{name}\"=dword:{n:08x}"));
        match part.iter().position(|l| l.starts_with(&begin)) {
            Some(at) => part[at] = line,
            None => {
                let at = part.iter().skip(1).position(|l| !l.starts_with('#')).map_or(part.len(), |n| n + 1);
                part.insert(at, line);
            }
        }
    }
    let tail = if registry[start..end].ends_with('\n') { "\n" } else { "" };
    Some(format!("{}{}{tail}{}", &registry[..start], part.join("\n"), &registry[end..]))
}

fn letters() -> PathBuf {
    folder().join("config/fontconfig/fonts.conf")
}

/// Wine listens to this file more than to its registry, and the box of Vinegar says grey
fn rule(plain: bool) -> String {
    let edit = |target| format!("  <match target=\"{target}\"><edit name=\"rgba\" mode=\"assign\"><const>{}</const></edit></match>\n", if plain { "none" } else { "rgb" });
    format!("<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n<!-- {OURS} -->\n<fontconfig>\n{}{}</fontconfig>\n", edit("pattern"), edit("font"))
}

/// Files that have to change before Studio starts. Vinegar takes the slow card on laptops where both cards have a plug for the inner screen,
/// and Wine does not know how large the desktop shows things, nor how Windows draws letters
fn due() -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    if let (Some(seat), Ok(mut d)) = (graphics::seat(!saving()), read())
        && let Some(t) = d.entry("studio").or_insert(Item::Table(Table::new())).as_table_like_mut()
        && t.get("gpu").and_then(Item::as_str) != Some(&seat)
    {
        t.insert("gpu", value(seat));
        out.push((config(), d.to_string()));
    }
    let percent = match size() {
        0 if hypr::unscaled() => (graphics::screen().scale * 100.0).round() as u64,
        n => n,
    };
    let registry = data().join("prefixes/studio/user.reg");
    let (rule, now) = (rule(plain()), fs::read_to_string(letters()));
    let ours = match &now {
        Ok(t) => t.contains(OURS) && *t != rule,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound && !plain(),
    };
    if ours {
        out.push((letters(), rule));
    }
    // Windows smooths letters in the colors of the screen, and a little darker; Wine only in grey, which looks thin
    let mut set = if plain() { vec![("FontSmoothingType", 1), ("FontSmoothingGamma", 0)] } else { vec![("FontSmoothingType", 2), ("FontSmoothingGamma", 1400)] };
    if percent > 0 {
        set.push(("LogPixels", (percent as f64 * 0.96).round() as u32));
    }
    if let Ok(old) = fs::read_to_string(&registry)
        && let Some(new) = desk(&old, &set)
        && new != old
    {
        out.push((registry, new));
    }
    out
}

/// what Vinegar takes by itself is left out of its file, as Vinegar does it too
pub fn change(key: &str, to: &Value) -> Res {
    if ["size", "card", "letters"].contains(&key) {
        return remember(key, to);
    }
    let new = match to {
        Value::String(s) if key == "renderer" && RENDERERS.iter().any(|r| r.0 == s) => (s != RENDERERS[0].0).then(|| value(s)),
        Value::Bool(on) if SWITCHES.iter().any(|s| s.0 == key) => (!on).then(|| value(false)),
        _ => return bad("There is no such setting"),
    };
    let mut d = read()?;
    let Some(t) = d.entry("studio").or_insert(Item::Table(Table::new())).as_table_like_mut() else { return bad("Vinegar's settings file is broken") };
    if key == "renderer" {
        t.remove("dxvk"); // from older versions, and it would win
    }
    match new {
        Some(v) => drop(t.insert(key, v)),
        None => drop(t.remove(key)),
    }
    files::write(&config(), d.to_string())
}

pub fn installed() -> bool {
    flatpak::app(VINEGAR)
}

pub fn prepare() -> Res {
    if process().is_some() {
        return Ok(()); // one more window of the Studio that is open
    }
    // the next one would wait for the same thing, and hang as well
    if flatpak::left(VINEGAR) {
        stop()?;
    }
    let due = due();
    // Vinegar has read its settings already, and Wine would write its registry over ours
    if !due.is_empty() && flatpak::running(VINEGAR) {
        return bad("Vinegar is still open. Close it first, so that Studio gets the right size and graphics card");
    }
    due.iter().try_for_each(|(file, text)| files::write(file, text))
}

/// gets Vinegar when it is missing; Vinegar then fetches Studio by itself
pub fn open(tell: Tell) -> Res {
    setup::install(VINEGAR, false, tell)?;
    prepare()?;
    vinegar(&[])
}

/// Vinegar's own window, with everything it can do
pub fn manage() -> Res {
    if installed() { vinegar(&["manage"]) } else { bad("Vinegar is not installed yet") }
}

fn vinegar(words: &[&str]) -> Res {
    let a: Vec<String> = ["flatpak", "run", VINEGAR].iter().chain(words).map(|w| w.to_string()).collect();
    run::start(&a, None).map(|_| ()).map_err(Bad::from)
}

const HELD: &str = "Studio is closed, but the system does not let go of it. Mostly the graphics driver hangs then. Only restarting the computer helps, so save your other work first";

pub fn stop() -> Res {
    if flatpak::end(VINEGAR) { Ok(()) } else { bad(HELD) }
}

/// the Studio that is open: its number, and the version it was started from
fn process() -> Option<(u32, String)> {
    let proc = if cfg!(test) { paths::home().join("proc") } else { "/proc".into() };
    let ours = format!("FLATPAK_ID={VINEGAR}");
    fs::read_dir(proc).ok()?.flatten().find_map(|e| {
        let number = e.file_name().to_str()?.parse().ok()?;
        let line = files::read_text(&e.path().join("cmdline")).ok().filter(|l| l.split('\0').next().is_some_and(|w| w.trim_end().ends_with("RobloxStudioBeta.exe")))?;
        let there = fs::read(e.path().join("environ")).ok()?.split(|b| *b == 0).any(|v| v == ours.as_bytes());
        there.then(|| (number, version(&line).unwrap_or_default()))
    })
}

fn version(line: &str) -> Option<String> {
    static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"version-[0-9a-z]+").expect("tested"));
    Some(VERSION.find(line)?.as_str().into())
}

/// the MCP server of this version, or else the newest one that is there
fn server(version: &str) -> Option<PathBuf> {
    let all = data().join("versions");
    let here = |d: PathBuf| Some(d.join(SERVER)).filter(|f| f.is_file());
    let newest = || fs::read_dir(&all).ok()?.flatten().filter_map(|e| here(e.path())).max_by_key(|f| f.metadata().and_then(|m| m.modified()).ok());
    if version.is_empty() { newest() } else { here(all.join(version)) }
}

fn wine() -> PathBuf {
    let own = read().ok().and_then(|d| part(&d)?.get("wineroot")?.as_str().map(PathBuf::from)).filter(|p| p.is_absolute());
    own.unwrap_or_else(|| data().join("kombucha")).join("bin/wine")
}

/// The command that connects a program with the Studio that is open. It has to go into the very box Studio runs in: in a second box beside it
/// Wine would start twice on the same files, and Studio freezes (vinegarhq/vinegar#1013)
pub fn bridge() -> Res<Vec<String>> {
    let Some((number, version)) = process() else { return bad("Roblox Studio is not open. Open it first, then connect again") };
    let Some(server) = server(&version) else { return bad("This version of Studio has no MCP server. Close Studio and open it again, so that it gets updated") };
    let set = [format!("WINEPREFIX={}", data().join("prefixes/studio").display()), "WINEDEBUG=-all".into(), "WINEDLLOVERRIDES=winemenubuilder.exe,mscoree,mshtml=".into()];
    let text = |p: &Path| p.to_string_lossy().into_owned();
    // `flatpak enter` takes over everything Studio was started with. These Wine only means for the program itself: with them, the next
    // one looks for a connection it does not have, and stops with "Bad server socket"
    let without = ["WINESERVERSOCKET", "WINELOADERNOEXEC", "WINEPRELOADRESERVE"].map(|v| format!("--unset={v}"));
    Ok(["flatpak".into(), "enter".into(), number.to_string(), "env".into()].into_iter().chain(without).chain(set).chain([text(&wine()), text(&server)]).collect())
}

/// Hands everything on, line by line. Studio looks for its server every three seconds, and a tool that is asked for earlier would answer
/// that no Studio is open; so the first ones wait until it had the time
pub fn hand_on(mut from: impl BufRead, mut to: impl Write, since: Instant, first: Duration) -> std::io::Result<()> {
    let mut line = Vec::new();
    while from.read_until(b'\n', &mut line)? > 0 {
        if String::from_utf8_lossy(&line).contains("\"tools/call\"") {
            std::thread::sleep(first.saturating_sub(since.elapsed()));
        }
        to.write_all(&line)?;
        to.flush()?;
        line.clear();
    }
    Ok(())
}

pub fn connect(out: Stdio) -> Res<Child> {
    let a = bridge()?;
    Ok(Command::new(&a[0]).args(&a[1..]).stdin(Stdio::piped()).stdout(out).spawn()?)
}

/// connects the program that started this one with Studio, until one of them goes
pub fn serve() -> Res<u8> {
    let mut p = connect(Stdio::inherit())?;
    let Some(to) = p.stdin.take() else { return bad("That did not work") };
    let since = Instant::now();
    std::thread::spawn(move || hand_on(std::io::stdin().lock(), to, since, Duration::from_millis(3500)));
    Ok(p.wait()?.code().unwrap_or(1) as u8)
}

pub fn shown() -> Value {
    let (d, at) = (read(), process());
    let trouble = d.as_ref().err().map_or("", |e| &e.0).to_string();
    let d = d.unwrap_or_default();
    let get = |key| part(&d).and_then(|t| t.get(key));
    let renderer = get("renderer").and_then(Item::as_str).filter(|_| get("dxvk").is_none()).unwrap_or(RENDERERS[0].0);
    json!({
        "there": installed(), "open": at.is_some(), "running": at.is_some() || flatpak::running(VINEGAR), "held": if at.is_none() && flatpak::left(VINEGAR) { HELD } else { "" }, "trouble": trouble,
        "size": size().to_string(), "sizes": SIZES.iter().map(|n| json!({ "id": n.to_string(), "name": if *n == 0 { "Like the desktop".into() } else { format!("{n}%") } })).collect::<Vec<_>>(),
        "saving": saving(), "plain": plain(), "cards": graphics::nvidia(),
        "renderer": renderer, "renderers": RENDERERS.iter().map(|r| json!({ "id": r.0, "name": r.1 })).collect::<Vec<_>>(),
        "switches": SWITCHES.iter().map(|(id, name, note)| json!({ "id": id, "name": name, "note": note, "on": get(id).and_then(Item::as_bool).unwrap_or(true) })).collect::<Vec<_>>(),
        "server": server("").is_some(), "harnesses": harness::shown(), "words": harness::words(),
    })
}
