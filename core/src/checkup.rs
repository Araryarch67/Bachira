//! Looks for the usual reasons why Roblox does not start or is slow in Sober, and mends what can be mended.
use std::ffi::CString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::run::which;
use crate::setup::{self, Tell};
use crate::{Res, bad, files, flatpak, graphics, logs, paths, sober};

const GL: &str = "org.freedesktop.Platform.GL.nvidia-";
const GB: u64 = 1_000_000_000;

struct Found {
    id: &'static str,
    name: &'static str,
    note: String,
    good: bool,
    /// what the button says, or nothing
    fix: &'static str,
}

/// the version of the NVIDIA driver, as in 620.85.02
pub fn driver(text: &str) -> Option<String> {
    let number = |w: &&str| w.contains('.') && w.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    text.lines().next()?.split_whitespace().find(number).map(String::from)
}

fn nvidia() -> Option<String> {
    if cfg!(test) { None } else { driver(&fs::read_to_string("/proc/driver/nvidia/version").ok()?) }
}

fn part(version: &str) -> String {
    format!("{GL}{}", version.replace('.', "-"))
}

/// Flatpak brings its own half of the driver, and both halves have to be the same version. After an update of the system they often are not
fn halves(version: &str) -> Found {
    let there = flatpak::runtime(&part(version));
    let note = if there { format!("Sober has the same one as your system: {version}") } else { format!("Your system has {version}, Sober does not. Roblox is then slow or does not start") };
    Found { id: "driver", name: "NVIDIA driver", note, good: there, fix: if there { "" } else { "Get it" } }
}

fn storage() -> PathBuf {
    paths::sober().join("cache/sober/rbx-storage")
}

fn size(folder: &Path) -> u64 {
    let one = |e: fs::DirEntry| match e.file_type() {
        Ok(t) if t.is_dir() => size(&e.path()),
        _ => e.metadata().map_or(0, |m| m.len()),
    };
    fs::read_dir(folder).into_iter().flatten().flatten().map(one).sum()
}

fn free(folder: &Path) -> Option<u64> {
    let at = folder.ancestors().find(|p| p.exists())?;
    let path = CString::new(at.as_os_str().as_bytes()).ok()?;
    // SAFETY: path ends in a zero and s is ours; it is only read when the call says it filled it
    unsafe {
        let mut s = std::mem::zeroed::<libc::statvfs>();
        (libc::statvfs(path.as_ptr(), &mut s) == 0).then(|| s.f_bavail as u64 * s.f_frsize as u64)
    }
}

fn gb(n: u64) -> String {
    format!("{:.1} GB", n as f64 / GB as f64)
}

fn permissions() -> Found {
    let good = sober::allowed();
    let note = if good { "Sober may use what you turned on" } else { "Discord or the gamepad is turned on, but Sober may not reach it. Roblox does not start like this" };
    Found { id: "allow", name: "Permissions", note: note.into(), good, fix: if good { "" } else { "Allow it" } }
}

fn room() -> Found {
    let (kept, free) = (size(&storage()), free(&paths::sober()).unwrap_or(u64::MAX));
    let low = free < 5 * GB;
    let note = if low { format!("Only {} left. Roblox keeps {} of games for later", gb(free), gb(kept)) } else { format!("Roblox keeps {} of games for later, so they load faster", gb(kept)) };
    Found { id: "room", name: "Room on the disk", note, good: !low, fix: if kept > GB / 10 { "Empty it" } else { "" } }
}

fn card() -> Option<Found> {
    let last = logs::card();
    let slow = last.to_lowercase().contains("llvmpipe");
    let note = if slow { "Last time the processor drew everything, because no graphics card was found".into() } else { format!("Last time Roblox used: {last}") };
    (!last.is_empty()).then_some(Found { id: "card", name: "Graphics card", note, good: !slow, fix: "" })
}

fn gamepad() -> Option<Found> {
    let there = !cfg!(test) && !files::starting(Path::new("/dev/input"), "js").is_empty();
    let on = sober::config().ok()?.get("allow_gamepad_permission") == Some(&json!(true));
    let note = if on { "Roblox may use it" } else { "One is connected, but Roblox may not use it" };
    there.then_some(Found { id: "gamepad", name: "Gamepad", note: note.into(), good: on, fix: if on { "" } else { "Allow it" } })
}

fn frame() -> Option<Found> {
    let there = which("gamescope").is_some();
    let note = if there { "Installed, so MangoHud and limits work" } else { "Not installed, and MangoHud or a limit is on. Roblox does not start like this" };
    graphics::framed(&graphics::look()).then_some(Found { id: "frame", name: "gamescope", note: note.into(), good: there, fix: if there { "" } else { "Turn them off" } })
}

fn settings() -> Found {
    let e = sober::config().err().map(|e| e.0);
    Found { id: "settings", name: "Settings of Sober", good: e.is_none(), note: e.unwrap_or("They can be read".into()), fix: "" }
}

pub fn shown() -> Value {
    let all = [nvidia().as_deref().map(halves), card(), frame(), gamepad(), Some(permissions()), Some(settings()), Some(room())];
    let mut all: Vec<Found> = all.into_iter().flatten().collect();
    all.sort_by_key(|f| f.good);
    all.iter().map(|f| json!({ "id": f.id, "name": f.name, "note": f.note, "good": f.good, "fix": f.fix })).collect()
}

pub fn mend(what: &str, tell: Tell) -> Res {
    match what {
        "driver" => match nvidia() {
            Some(v) => setup::install(&part(&v), false, tell),
            None => bad("There is no NVIDIA driver here"),
        },
        "allow" => sober::allow_missing(),
        "gamepad" => sober::switch("allow_gamepad_permission", true),
        "frame" => [("hud", json!("off")), ("quick", json!(false)), ("fps", json!(0))].iter().try_for_each(|(k, v)| graphics::change(k, v)),
        "room" if sober::running() => bad("Close Roblox first"),
        "room" => {
            for e in fs::read_dir(storage())?.flatten() {
                let p = e.path();
                if e.file_type()?.is_dir() { fs::remove_dir_all(p)? } else { fs::remove_file(p)? }
            }
            Ok(())
        }
        _ => bad("There is nothing to mend"),
    }
}
