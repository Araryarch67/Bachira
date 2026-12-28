//! What Flatpak knows, read from its folders. Asking the program itself takes a hundred times longer, so that is only done when they do not say.
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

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

/// Each start of a program is a group of processes for the system, and the group is there until the last one of them is gone
fn groups(id: &str) -> Vec<PathBuf> {
    // SAFETY: asks for a number and cannot fail
    let user = unsafe { libc::getuid() };
    let top = if cfg!(test) { paths::home().join("cgroup") } else { format!("/sys/fs/cgroup/user.slice/user-{user}.slice/user@{user}.service/app.slice").into() };
    let inside = |d: &Path| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect::<Vec<_>>();
    let start = format!("app-flatpak-{id}-");
    let ours = |d: &PathBuf| d.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(&start) && n.ends_with(".scope"));
    let first = inside(&top);
    let second = first.iter().filter(|d| d.extension().is_some_and(|e| e == "slice")).flat_map(|d| inside(d));
    second.chain(first.iter().cloned()).filter(ours).collect()
}

fn filled(group: &Path) -> bool {
    fs::read_to_string(group.join("cgroup.events")).is_ok_and(|t| t.lines().any(|l| l == "populated 1"))
}

/// closed, and yet something of it is still there
pub fn left(id: &str) -> bool {
    !running(id) && groups(id).iter().any(|g| filled(g))
}

/// Ends all of it, and tells whether it is really gone. What waits for a driver that hangs cannot be ended by anyone
pub fn end(id: &str) -> bool {
    run(&["flatpak", "kill", id]);
    let all = groups(id);
    for g in all.iter().filter(|g| filled(g)) {
        let _ = fs::write(g.join("cgroup.kill"), "1");
    }
    (0..if cfg!(test) { 1 } else { 50 }).any(|n| {
        if n > 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
        !running(id) && !all.iter().any(|g| filled(g))
    })
}
