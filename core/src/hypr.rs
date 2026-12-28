//! What Hyprland knows about the window in front. It is spoken to directly, without starting a program for every question.
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::paths;

pub struct Front {
    /// it is the one of Roblox, or the frame around it
    pub roblox: bool,
    pub full: bool,
}

fn door(name: &str) -> Option<PathBuf> {
    Some(paths::runtime().join("hypr").join(std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?).join(name))
}

/// "/word" for a plain answer, "j/word" for JSON
pub fn ask(what: &str) -> Option<String> {
    if cfg!(test) {
        return Some(crate::run::run(&["hyprctl", what])).filter(|r| r.0 == 0).map(|r| r.1);
    }
    let mut s = UnixStream::connect(door(".socket.sock")?).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    s.write_all(what.as_bytes()).ok()?;
    let mut said = String::new();
    s.read_to_string(&mut said).ok()?;
    Some(said)
}

pub fn get(what: &str) -> Option<Value> {
    serde_json::from_str(&ask(&format!("j/{what}"))?).ok()
}

pub fn there() -> bool {
    ask("/version").is_some()
}

/// windows of X11, which Wine makes, are shown pixel for pixel and have to be large enough by themselves
pub fn unscaled() -> bool {
    get("getoption xwayland:force_zero_scaling").is_some_and(|o| o["bool"] == true || o["int"] == 1)
}

/// nothing when Hyprland did not answer
pub fn front() -> Option<Front> {
    let w = get("activewindow")?;
    Some(Front {
        roblox: w["class"] == paths::APP || w["class"] == "gamescope" && w["title"].as_str().is_some_and(|t| t.contains("Sober")),
        full: w["fullscreen"].as_i64().unwrap_or(0) != 0 || w["fullscreen"] == true,
    })
}

/// Hears when another window comes to the front, so that nobody has to ask again and again
pub struct Ear(Option<UnixStream>);

impl Default for Ear {
    fn default() -> Ear {
        Ear(if cfg!(test) { None } else { door(".socket2.sock").and_then(|d| UnixStream::connect(d).ok()) })
    }
}

impl Ear {
    /// comes back when something about windows changed, or after this time
    pub fn wait(&mut self, most: Duration) {
        let (end, mut b) = (Instant::now() + most, [0; 4096]);
        while let Some(s) = &mut self.0 {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() || s.set_read_timeout(Some(left)).is_err() {
                return;
            }
            match s.read(&mut b) {
                Ok(0) => self.0 = None,
                Ok(n) if ["activewindow", "fullscreen", "closewindow"].iter().any(|w| String::from_utf8_lossy(&b[..n]).contains(w)) => return,
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return,
            }
        }
        crate::run::nap(end.saturating_duration_since(Instant::now()).min(Duration::from_millis(700)).as_secs_f64());
    }
}
