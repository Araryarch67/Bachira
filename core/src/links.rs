//! Links on roblox.com: who opens them.
use std::path::PathBuf;

use crate::run::run;
use crate::{Res, bad, paths};

const LINKS: [&str; 2] = ["x-scheme-handler/roblox", "x-scheme-handler/roblox-player"];
const OURS: &str = "bachira-link.desktop";

pub fn ours() -> bool {
    LINKS.iter().all(|x| run(&["xdg-mime", "query", "default", x]).1.trim() == OURS)
}

pub fn take(on: bool) -> Res {
    if on && ![paths::apps(), PathBuf::from("/usr/share/applications")].iter().any(|d| d.join(OURS).exists()) {
        return bad("Install Bachira first, then links can open it");
    }
    let sober = format!("{}.desktop", paths::APP);
    match run(&["xdg-mime", "default", if on { OURS } else { &sober }, LINKS[0], LINKS[1]]).0 {
        0 => Ok(()),
        _ => bad("The desktop did not take the change"),
    }
}
