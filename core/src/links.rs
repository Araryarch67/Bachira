//! Links on roblox.com: who opens them.
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use crate::run::{both, run};
use crate::{Res, bad, paths};

const LINKS: [&str; 2] = ["x-scheme-handler/roblox", "x-scheme-handler/roblox-player"];
const OURS: &str = "bachira-link.desktop";

/// what the person chose, which counts before everything else
fn written(kind: &str) -> Option<String> {
    let desk = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    let names = desk.split(':').filter(|d| !d.is_empty()).map(|d| format!("{d}-mimeapps.list")).chain(["mimeapps.list".to_string()]);
    names.filter_map(|n| std::fs::read_to_string(paths::settings().join(n)).ok()).find_map(|text| {
        let chosen = text.split("[Default Applications]").nth(1)?.split("\n[").next()?;
        let one = chosen.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == kind)?.1;
        one.split(';').map(str::trim).find(|v| !v.is_empty()).map(String::from)
    })
}

/// the answer is kept for a minute. Whoever asks while somebody else is still finding out waits for the same answer
static KNOWN: Mutex<Option<(Instant, bool)>> = Mutex::new(None);

pub fn ours() -> bool {
    if cfg!(test) {
        return find();
    }
    let Ok(mut known) = KNOWN.lock() else { return find() };
    match *known {
        Some((at, yes)) if at.elapsed().as_secs() < 60 => yes,
        _ => {
            let yes = find();
            *known = Some((Instant::now(), yes));
            yes
        }
    }
}

fn find() -> bool {
    let ask = |x| run(&["xdg-mime", "query", "default", x]).1.trim() == OURS;
    match (written(LINKS[0]), written(LINKS[1])) {
        (Some(a), Some(b)) => a == OURS && b == OURS,
        _ => {
            let (a, b) = both(|| ask(LINKS[0]), || ask(LINKS[1]));
            a && b
        }
    }
}

pub fn take(on: bool) -> Res {
    if on && ![paths::apps(), PathBuf::from("/usr/share/applications")].iter().any(|d| d.join(OURS).exists()) {
        return bad("Install Bachira first, then links can open it");
    }
    if let Ok(mut known) = KNOWN.lock() {
        *known = None;
    }
    let sober = format!("{}.desktop", paths::APP);
    match run(&["xdg-mime", "default", if on { OURS } else { &sober }, LINKS[0], LINKS[1]]).0 {
        0 => Ok(()),
        _ => bad("The desktop did not take the change"),
    }
}
