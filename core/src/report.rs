//! For when something is wrong: settings and what the last start said, in one file. No login, no names, no logs of Roblox.
use std::io::Write;
use std::path::{Path, PathBuf};

use regex_lite::Regex;
use serde_json::{Value, json};
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::run::{run, which};
use crate::{Bad, Res, VERSION, files, graphics, logs, paths, prefs, setup, sober};

fn clean(text: &str) -> String {
    let text = text.replace(&*paths::home().to_string_lossy(), "~");
    let re = |r| Regex::new(r).expect("tested");
    let text = re(r"roblox(-player)?:\S+").replace_all(&text, "roblox:...").into_owned();
    re(r"\b\d{1,3}(\.\d{1,3}){3}\b").replace_all(&text, "0.0.0.0").into_owned()
}

fn system() -> String {
    let read = |f: &str| std::fs::read_to_string(f).unwrap_or_default();
    let os = read("/etc/os-release").lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("Linux").trim_matches('"').to_string();
    format!("{os}, Linux {}", read("/proc/sys/kernel/osrelease").trim())
}

pub fn make(folder: Option<PathBuf>) -> Res<String> {
    let folder = folder.unwrap_or_else(|| Some(PathBuf::from(run(&["xdg-user-dir", "DOWNLOAD"]).1.trim())).filter(|p| p.is_dir()).unwrap_or_else(paths::home));
    let out = folder.join(format!("bachira-report-{}.zip", files::stamp()));
    let settings = sober::config().map(Value::Object).unwrap_or_else(|e| json!({ "error": e.0 }));
    let last = files::read_text(&paths::cache().join("last.log")).unwrap_or_default();
    let last = &last[last.char_indices().rev().nth(199_999).map_or(0, |c| c.0)..];
    let s = graphics::screen();
    let mut prefs = prefs::prefs();
    prefs.retain(|k, _| !["icon", "back", "title"].contains(&k.as_str()));
    let about = json!({
        "bachira": VERSION, "system": system(), "stage": setup::stage(), "screen": [s.w, s.h, s.hz, s.scale], "card": logs::card(), "nvidia": graphics::nvidia(),
        "sober": run(&["flatpak", "info", "--show-commit", paths::APP]).1.trim().chars().take(12).collect::<String>(),
        "gamescope": which("gamescope").is_some(), "look": graphics::look().json(), "prefs": prefs,
    });
    let text = |v: &Value| serde_json::to_string_pretty(v).unwrap_or_default();
    write(&out, &[("about.json", text(&about)), ("sober.json", clean(&text(&settings))), ("last-start.log", clean(last))])
        .map_err(|_| Bad(format!("The report could not be written to {}", folder.display())))?;
    Ok(out.to_string_lossy().into())
}

fn write(out: &Path, parts: &[(&str, String)]) -> std::io::Result<()> {
    let mut z = ZipWriter::new(std::fs::File::create(out)?);
    for (name, text) in parts {
        z.start_file(*name, SimpleFileOptions::default())?;
        z.write_all(text.as_bytes())?;
    }
    z.finish()?;
    Ok(())
}
