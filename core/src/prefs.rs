//! What this window remembers about itself.
use std::path::Path;

use serde_json::{Value, json};

use crate::files::{self, Dict};
use crate::{Res, bad, paths};

const STARTS: [&str; 5] = ["off", "honey", "strip", "black", "classic"];
const PICTURES: [&str; 5] = [".png", ".jpg", ".jpeg", ".webp", ".svg"];

fn first() -> Dict {
    let Value::Object(d) = json!({ "desktop": false, "light": false, "tell": true, "place": false, "confirm": true, "fresh": true, "power": false, "awake": false, "status": true, "start": "honey", "title": "", "icon": "", "back": "" })
    else {
        unreachable!()
    };
    d
}

pub fn prefs() -> Dict {
    let mut d = first();
    for (k, v) in files::part("prefs") {
        if let Some(now) = d.get_mut(&k).filter(|now| now.is_boolean() == v.is_boolean()) {
            *now = v;
        }
    }
    d
}

pub fn is(key: &str) -> bool {
    prefs()[key] == true
}

pub fn prefer(key: &str, to: &Value) -> Res {
    let mut all = prefs();
    let Some(now) = all.get_mut(key) else { return bad("There is no such setting") };
    if now.is_boolean() {
        *now = json!(to == &json!(true));
        return files::keep("prefs", all);
    }
    let mut word = to.as_str().unwrap_or("").to_string();
    if key == "start" && !STARTS.contains(&word.as_str()) {
        return bad("There is no such style");
    }
    if (key == "icon" || key == "back") && !word.is_empty() {
        word = picture(key, Path::new(&word))?;
    }
    *now = word.chars().take(300).collect::<String>().into();
    files::keep("prefs", all)
}

/// a copy of its own, so that the start window does not lose it
fn picture(key: &str, f: &Path) -> Res<String> {
    let end = files::ending(f);
    if !PICTURES.contains(&end.as_str()) || !f.is_file() || f.metadata()?.len() > 20_000_000 {
        return bad("Choose a picture");
    }
    let (b, folder) = (std::fs::read(f)?, paths::mine().join("start"));
    for old in files::starting(&folder, &format!("{key}-")) {
        let _ = std::fs::remove_file(old);
    }
    let new = folder.join(format!("{key}-{}{end}", files::now()));
    files::write(&new, b)?;
    Ok(new.to_string_lossy().into())
}

/// the colors of the desktop, or nothing when it has none. Ararya Shell paints them from the wallpaper
pub fn colors() -> Dict {
    let color = |v: &Value| v.as_str().is_some_and(|s| s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()));
    files::read_dict(&paths::home().join(".config/quickshell/colors.json")).into_iter().filter(|(_, v)| color(v)).collect()
}
