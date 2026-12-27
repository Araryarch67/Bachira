//! While you play: full power, and a screen that does not go dark. Both are only borrowed from the system. They go back with the watcher,
//! however it ends, and then everything is as it was before.
use std::process::Child;

use crate::run::{self, which};
use crate::{bus, prefs};

/// the command that keeps the screen on for as long as it runs
pub fn awake() -> Option<Vec<String>> {
    if !prefs::is("awake") {
        return None;
    }
    let gnome = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME")) && which("gnome-session-inhibit").is_some();
    let a: &[&str] = if gnome {
        &["gnome-session-inhibit", "--app-id", "bachira", "--reason", "Roblox is open", "--inhibit", "idle", "sleep", "infinity"]
    } else {
        which("systemd-inhibit")?;
        &["systemd-inhibit", "--what=idle", "--who=Bachira", "--why=Roblox is open", "--mode=block", "sleep", "infinity"]
    };
    Some(a.iter().map(|w| w.to_string()).collect())
}

/// lets go when it is dropped
pub struct Hold {
    screen: Option<Child>,
    _power: Option<bus::Line>,
}

pub fn hold() -> Hold {
    Hold { screen: awake().and_then(|a| run::start(&a, None).ok()), _power: if prefs::is("power") { bus::hold_power() } else { None } }
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some(p) = &mut self.screen {
            // SAFETY: only a number is handed over. It leads a group of its own, in which `sleep` is too
            unsafe { libc::kill(-(p.id() as i32), libc::SIGTERM) };
            let _ = p.wait();
        }
    }
}
