//! What Flatpak knows, read from its folders. Asking the program itself takes a hundred times longer, so that is only done when they do not say.
use std::fs;
use std::path::{Path, PathBuf};

use crate::paths;
use crate::run::run;

fn places() -> [PathBuf; 2] {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty() && !cfg!(test)).map(PathBuf::from);
    [set("FLATPAK_USER_DIR").unwrap_or_else(|| paths::data().join("flatpak")), set("FLATPAK_SYSTEM_DIR").unwrap_or_else(|| "/var/lib/flatpak".into())]
}

fn lies(what: &str) -> bool {
    let all = places();
    all[..if cfg!(test) { 1 } else { 2 }].iter().any(|d| d.join(what).exists())
}

pub fn app(id: &str) -> bool {
    lies(&format!("app/{id}/current/active")) || run(&["flatpak", "info", id]).0 == 0
}

pub fn runtime(id: &str) -> bool {
    lies(&format!("runtime/{id}/x86_64")) || run(&["flatpak", "list", "--runtime", "--columns=application"]).1.lines().any(|l| l.trim() == id)
}

/// Every running program has a folder with a number. They can stay behind after a crash, so the process has to be there as well
pub fn running(id: &str) -> bool {
    let name = format!("name={id}");
    let is = |d: &Path| fs::read_to_string(d.join("info")).is_ok_and(|t| t.lines().take(4).any(|l| l == name));
    let lives = |d: &Path| fs::read_to_string(d.join("pid")).is_ok_and(|p| p.trim().parse::<u32>().is_ok_and(|p| Path::new("/proc").join(p.to_string()).exists()));
    let all = fs::read_dir(paths::runtime().join(".flatpak")).into_iter().flatten().flatten();
    all.filter(|e| e.file_name().as_encoded_bytes().iter().all(u8::is_ascii_digit)).any(|e| is(&e.path()) && lives(&e.path()))
}
