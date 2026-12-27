//! While you play: full power, and a screen that does not go dark. Small programs beside the watcher ask the system for it. They go together
//! with the watcher, however it ends, and then the system is as it was before.
use std::process::Child;

use crate::run::{self, which};
use crate::{prefs, run::run};

/// whether this computer can be told to use full power
pub fn power_there() -> bool {
    which("powerprofilesctl").is_some() && run(&["powerprofilesctl", "list"]).1.contains("performance:")
}

/// the commands that hold what the person wants held
pub fn commands() -> Vec<Vec<String>> {
    let forever = ["sleep", "infinity"];
    let mut all: Vec<Vec<&str>> = Vec::new();
    if prefs::is("power") && power_there() {
        all.push(vec!["powerprofilesctl", "launch", "-p", "performance", "-r", "Roblox is open", "-i", "bachira"]);
    }
    if prefs::is("awake") {
        let gnome = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME")) && which("gnome-session-inhibit").is_some();
        if gnome {
            all.push(vec!["gnome-session-inhibit", "--app-id", "bachira", "--reason", "Roblox is open", "--inhibit", "idle"]);
        } else if which("systemd-inhibit").is_some() {
            all.push(vec!["systemd-inhibit", "--what=idle", "--who=Bachira", "--why=Roblox is open", "--mode=block"]);
        }
    }
    all.iter().map(|a| a.iter().chain(&forever).map(|w| w.to_string()).collect()).collect()
}

/// lets go when it is dropped
pub struct Hold(Vec<Child>);

pub fn hold() -> Hold {
    Hold(commands().iter().filter_map(|a| run::start(a, None).ok()).collect())
}

impl Drop for Hold {
    fn drop(&mut self) {
        for p in &mut self.0 {
            // SAFETY: only a number is handed over. Each of them leads a group of its own, in which `sleep` is too
            unsafe { libc::kill(-(p.id() as i32), libc::SIGTERM) };
            let _ = p.wait();
        }
    }
}
