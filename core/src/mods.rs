//! Fonts, pointer, sounds and packs. They lie beside Roblox and stand in for its files; Roblox itself stays as it is.
//! Bachira remembers what it put there and only ever takes that away again. A file that was already there is kept and comes back.
use std::collections::BTreeMap;
use std::fs;
use std::io::copy;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use zip::ZipArchive;

use crate::files::{self, Dict};
use crate::run::run;
use crate::{Bad, Res, bad, cursor, extras, paths};

pub const POINTERS: [&str; 2] = ["content/textures/Cursors/KeyboardMouse/ArrowCursor.png", "content/textures/Cursors/KeyboardMouse/ArrowFarCursor.png"];
const ROOTS: [&str; 3] = ["content", "ExtraContent", "PlatformContent"];
/// (id, name, its file in Roblox)
const SOUNDS: [(&str, &str, &str); 5] = [
    ("death", "When you die", "oof.ogg"),
    ("jump", "Jump", "action_jump.mp3"),
    ("land", "Landing", "action_jump_land.mp3"),
    ("steps", "Footsteps", "action_footsteps_plastic.mp3"),
    ("swim", "Swimming", "action_swim.mp3"),
];
const BIG: u64 = 1_000_000_000;

pub fn store() -> PathBuf {
    paths::mine().join("mods")
}

fn kept() -> PathBuf {
    paths::mine().join("kept")
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sum(f: &Path) -> Res<String> {
    let mut h = Sha1::new();
    copy(&mut fs::File::open(f)?, &mut h)?;
    Ok(hex(&h.finalize()))
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or("").into()
}

/// what was chosen, and in `own` the sums of the files Bachira put into Roblox
#[derive(Default)]
pub struct Mods {
    pub font: String,
    pub pointer: String,
    pub sounds: Dict,
    pub packs: Vec<Value>,
    pub extras: Vec<String>,
    pub own: Dict,
}

impl Mods {
    pub fn read() -> Mods {
        let d = Value::Object(files::part("mods"));
        let dict = |k: &str| d[k].as_object().cloned().unwrap_or_default();
        let list = |k: &str| d[k].as_array().cloned().unwrap_or_default();
        Mods {
            font: text(&d, "font"),
            pointer: text(&d, "pointer"),
            sounds: dict("sounds"),
            packs: list("packs"),
            extras: list("extras").iter().filter_map(|v| Some(v.as_str()?.into())).collect(),
            own: dict("own"),
        }
    }

    fn keep(self) -> Res {
        files::keep("mods", json!({ "font": self.font, "pointer": self.pointer, "sounds": self.sounds, "packs": self.packs, "extras": self.extras, "own": self.own }))
    }

    /// path in Roblox: the file that should be there. Later ones win
    fn wanted(&self) -> Res<BTreeMap<String, PathBuf>> {
        let mut out = BTreeMap::new();
        for p in self.packs.iter().filter(|p| p["on"] == true) {
            let base = store().join("packs").join(text(p, "id"));
            out.extend(files::below(&base).into_iter().map(|f| (f.to_string_lossy().into_owned(), base.join(&f))));
        }
        for k in &self.extras {
            out.extend(extras::here(k).into_iter().map(|(n, f)| (n.to_string(), f)));
        }
        if let Some(f) = files::starting(&store(), "font.").pop().filter(|_| !self.font.is_empty()) {
            out.extend(font_names()?.into_iter().map(|n| (n, f.clone())));
        }
        let f = store().join("pointer.png");
        if !self.pointer.is_empty() && f.is_file() {
            out.extend(POINTERS.map(|n| (n.to_string(), f.clone())));
        }
        for (id, _, name) in SOUNDS {
            let f = store().join("sounds").join(id);
            if self.sounds.contains_key(id) && f.is_file() {
                out.insert(format!("content/sounds/{name}"), f);
            }
        }
        Ok(out)
    }

    /// makes the folder as it should be; also after Roblox was updated
    pub fn settle(mut self) -> Res {
        let want = self.wanted()?;
        let gone: Vec<String> = self.own.keys().filter(|n| !want.contains_key(*n)).cloned().collect();
        for name in gone {
            let f = paths::overlay().join(&name);
            if f.is_file() && self.own[&name] == sum(&f)? {
                fs::remove_file(&f)?;
                let old = kept().join(&name);
                if old.is_file() {
                    files::shift(&old, &f)?;
                }
            }
            self.own.shift_remove(&name);
        }
        for (name, src) in want {
            let (f, s) = (paths::overlay().join(&name), sum(&src)?);
            if f.exists() {
                let now = sum(&f)?;
                if now == s {
                    self.own.entry(name).or_insert(s.into());
                    continue;
                }
                if self.own.get(&name) != Some(&json!(now)) {
                    files::shift(&f, &kept().join(&name))?;
                }
            }
            fs::create_dir_all(f.parent().unwrap_or(&f))?;
            copy(&mut fs::File::open(&src)?, &mut fs::File::create(&f)?)?;
            self.own.insert(name, s.into());
        }
        self.keep()
    }
}

/// the fonts of Roblox, without symbols and the letters of other languages
fn font_names() -> Res<Vec<String>> {
    let Some(apk) = paths::roblox() else { return bad("Open Roblox once first, so its files are there") };
    let z = ZipArchive::new(fs::File::open(apk)?).map_err(|_| Bad("The files of Roblox could not be read".into()))?;
    let letters = |n: &str| {
        let low = n.to_lowercase();
        !n.contains('/') && (low.ends_with(".ttf") || low.ends_with(".otf")) && !low.contains("emoji") && !low.contains("icon") && !low.starts_with("noto")
    };
    Ok(z.file_names().filter_map(|n| n.strip_prefix("assets/content/fonts/")).filter(|n| letters(n)).map(|n| format!("content/fonts/{n}")).collect())
}

fn take(src: &Path, to: &Path, kinds: &[&str], most: u64) -> Res {
    if !src.is_file() || !kinds.contains(&files::ending(src).as_str()) {
        return bad(format!("Choose a file that ends in {}", kinds.join(", ")));
    }
    if src.metadata()?.len() > most {
        return bad("That file is too large");
    }
    files::write(to, fs::read(src)?)
}

fn name_of(p: &str) -> String {
    Path::new(p).file_name().unwrap_or_default().to_string_lossy().into()
}

pub fn font(family: &str) -> Res {
    if !family.is_empty() {
        let (code, out) = run(&["fc-match", "-f", "%{file}\n%{family}", &format!("{family}:style=Regular")]);
        let (file, got) = out.split_once('\n').unwrap_or_default();
        if code != 0 || !got.to_lowercase().contains(&family.to_lowercase()) {
            return bad("This font is not installed");
        }
        font_names()?;
        let (src, new) = (Path::new(file), store().join("new"));
        take(src, &new, &[".ttf", ".otf"], 40_000_000)?;
        for old in files::starting(&store(), "font.") {
            fs::remove_file(old)?;
        }
        fs::rename(new, store().join(format!("font{}", files::ending(src))))?;
    }
    Mods { font: family.into(), ..Mods::read() }.settle()
}

/// nothing for the one of Roblox, "desktop", or a PNG
pub fn pointer(what: &str) -> Res {
    let to = store().join("pointer.png");
    if what == "desktop" {
        files::write(&to, cursor::desktop()?)?;
    } else if !what.is_empty() {
        if Path::new(what).is_file() && !fs::read(what)?.starts_with(b"\x89PNG\r\n\x1a\n") {
            return bad("This is not a PNG picture");
        }
        take(Path::new(what), &to, &[".png"], 4_000_000)?;
    }
    let mut m = Mods::read();
    m.extras.retain(|k| !k.starts_with("pointer"));
    m.pointer = if what == "desktop" { what.into() } else { name_of(what) };
    m.settle()
}

pub fn sound(key: &str, src: &str) -> Res {
    if !SOUNDS.iter().any(|s| s.0 == key) {
        return bad("There is no such sound");
    }
    let mut m = Mods::read();
    m.sounds.shift_remove(key);
    if !src.is_empty() {
        take(Path::new(src), &store().join("sounds").join(key), &[".ogg", ".mp3"], 10_000_000)?;
        m.sounds.insert(key.into(), name_of(src).into());
    }
    m.settle()
}

/// everything as Roblox made it; packs stay in the list, turned off
pub fn back() -> Res {
    let mut m = Mods { font: String::new(), pointer: String::new(), sounds: Dict::new(), extras: Vec::new(), ..Mods::read() };
    m.packs.iter_mut().for_each(|p| p["on"] = json!(false));
    m.settle()
}

/// where a file of a pack belongs in Roblox, or nothing
fn inside(name: &str) -> Res<Option<String>> {
    let name = name.replace('\\', "/");
    let parts: Vec<&str> = name.split('/').filter(|p| !p.is_empty()).collect();
    if name.starts_with('/') || parts.contains(&"..") {
        return bad("This pack wants to write outside of its folder, so it was not taken");
    }
    let at = parts.iter().rev().skip(1).rev().position(|p| ROOTS.contains(p));
    Ok(at.map(|i| parts[i..].iter().filter(|p| **p != ".").copied().collect::<Vec<_>>().join("/")))
}

pub fn pack(src: &str) -> Res {
    let src = Path::new(src);
    let open = || ZipArchive::new(fs::File::open(src).ok()?).ok();
    let mut z = open().ok_or(Bad("Choose a pack that is a .zip file".into()))?;
    let broken = || Bad("The pack is broken".into());
    let (mut members, mut size) = (Vec::new(), 0u64);
    for i in 0..z.len() {
        let f = z.by_index_raw(i).map_err(|_| broken())?;
        if !f.is_dir()
            && let Some(n) = inside(f.name())?
        {
            size = size.saturating_add(f.size());
            members.push((i, n));
        }
    }
    if members.is_empty() {
        return bad("This does not look like a pack for Roblox: it has no folder called content");
    }
    if size > BIG || members.len() > 20_000 {
        return bad("This pack is too large");
    }
    let mut m = Mods::read();
    let stem = src.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let words: Vec<String> = stem.to_lowercase().split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit()).filter(|w| !w.is_empty()).map(String::from).collect();
    let mut key: String = words.join("-").chars().take(40).collect();
    if key.is_empty() {
        key = "pack".into();
    }
    while m.packs.iter().any(|p| p["id"] == key) {
        key += "-2";
    }
    let base = store().join("packs").join(&key);
    if base.exists() {
        fs::remove_dir_all(&base)?;
    }
    let files = members.len();
    let done = (|| -> std::io::Result<()> {
        for (i, n) in members {
            let (mut f, to) = (z.by_index(i)?, base.join(n));
            fs::create_dir_all(to.parent().unwrap_or(&base))?;
            copy(&mut f, &mut fs::File::create(to)?)?;
        }
        Ok(())
    })();
    if done.is_err() {
        let _ = fs::remove_dir_all(&base);
        return Err(broken());
    }
    m.packs.push(json!({ "id": key, "name": stem, "files": files, "on": true }));
    m.settle()
}

pub fn pack_on(key: &str, on: bool) -> Res {
    let mut m = Mods::read();
    m.packs.iter_mut().filter(|p| p["id"] == key).for_each(|p| p["on"] = json!(on));
    m.settle()
}

pub fn pack_drop(key: &str) -> Res {
    let mut m = Mods::read();
    let all = m.packs.len();
    m.packs.retain(|p| p["id"] != key);
    if m.packs.len() == all {
        return bad("There is no such pack");
    }
    m.settle()?;
    let _ = fs::remove_dir_all(store().join("packs").join(key));
    Ok(())
}

pub fn shown() -> Value {
    let m = Mods::read();
    let extras: Dict = m.extras.iter().map(|k| k.split_once('-').unwrap_or((k, "on"))).map(|(k, v)| (k.into(), v.into())).collect();
    let sounds: Value = SOUNDS.iter().map(|(id, name, _)| json!({ "id": id, "name": name, "file": m.sounds.get(*id).cloned().unwrap_or(json!("")) })).collect();
    json!({ "font": m.font, "pointer": m.pointer, "packs": m.packs, "folder": paths::overlay().to_string_lossy(), "extras": extras, "sounds": sounds })
}
