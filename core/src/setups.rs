//! Setups: speed, numbers on the picture and quality under one name, to change all of it at once or to hand it to a friend as a file.
//! A file from somebody else can only hold these things, and each of them is checked like one you set yourself.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::files::{self, Dict};
use crate::flags::ALLOWED;
use crate::run::run;
use crate::{Bad, Res, bad, editor, graphics, paths};

const MOST: usize = 30;

fn all() -> Vec<Value> {
    files::state().remove("setups").and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn name(v: &Value) -> &str {
    v["name"].as_str().unwrap_or("")
}

fn find(what: &str) -> Res<Value> {
    all().into_iter().find(|s| name(s) == what).ok_or(Bad("There is no such setup".into()))
}

fn now() -> Res<(Value, Value)> {
    let flags: Dict = editor::have()?.into_iter().filter(|(k, _)| ALLOWED.contains(&k.as_str())).collect();
    Ok((graphics::look().json().into(), flags.into()))
}

fn put(new: Value) -> Res {
    let mut list = all();
    match list.iter().position(|s| name(s) == name(&new)) {
        Some(i) => list[i] = new,
        None if list.len() >= MOST => return bad("These are many setups already. Remove one first"),
        None => list.push(new),
    }
    files::keep("setups", list)
}

fn neat(text: &str) -> Res<String> {
    let n: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(40).collect();
    if n.is_empty() { bad("Give it a name") } else { Ok(n) }
}

/// everything as it is now, under a name; the one that had it before is replaced
pub fn keep(called: &str) -> Res {
    let (look, flags) = now()?;
    put(json!({ "name": neat(called)?, "look": look, "flags": flags }))
}

pub fn take(called: &str) -> Res {
    let s = find(called)?;
    let flags = s["flags"].as_object().cloned().unwrap_or_default();
    // flags Roblox does not listen to belong to nobody's setup, so they stay
    let mut d: Dict = editor::have()?.into_iter().filter(|(k, _)| !ALLOWED.contains(&k.as_str())).collect();
    for (k, v) in flags {
        d.insert(k.clone(), editor::right(&k, &v)?);
    }
    editor::save(d)?;
    for (k, v) in s["look"].as_object().into_iter().flatten() {
        // MangoHud may be missing here, and that is no reason to leave out the rest
        let _ = graphics::change(k, v);
    }
    Ok(())
}

pub fn drop(called: &str) -> Res {
    let mut list = all();
    list.retain(|s| name(s) != called);
    files::keep("setups", list)
}

/// names, and the one that is set right now
pub fn shown() -> Value {
    let now = now().ok();
    let list = all();
    let at = list.iter().position(|s| now.as_ref().is_some_and(|(l, f)| s["look"] == *l && s["flags"] == *f));
    json!({ "names": list.iter().map(name).collect::<Vec<_>>(), "at": at.map_or(-1, |i| i as i64) })
}

/// writes it as a file to hand on
pub fn out(called: &str) -> Res<String> {
    let s = find(called)?;
    let folder = Some(PathBuf::from(run(&["xdg-user-dir", "DOWNLOAD"]).1.trim())).filter(|p| p.is_dir()).unwrap_or_else(paths::home);
    let safe: String = called.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let f = (1..).map(|n| folder.join(if n == 1 { format!("{safe}.bachira.json") } else { format!("{safe}-{n}.bachira.json") })).find(|f| !f.exists()).unwrap_or_default();
    files::write(&f, serde_json::to_string_pretty(&json!({ "bachira": "setup", "name": s["name"], "look": s["look"], "flags": s["flags"] }))?)?;
    Ok(f.to_string_lossy().into())
}

/// takes one from a file; it is only kept, not used yet
pub fn load(f: &str) -> Res<String> {
    let f = Path::new(f);
    if !f.is_file() || f.metadata()?.len() > 100_000 {
        return bad("This is not a setup of Bachira");
    }
    let s: Value = serde_json::from_slice(&std::fs::read(f)?).unwrap_or_default();
    if s["bachira"] != "setup" {
        return bad("This is not a setup of Bachira");
    }
    let mut flags = Dict::new();
    for (k, v) in s["flags"].as_object().into_iter().flatten() {
        flags.insert(k.clone(), editor::right(k, v)?);
    }
    let mut called = neat(name(&s))?;
    while all().iter().any(|s| name(s) == called) {
        called += " 2";
    }
    put(json!({ "name": called, "look": graphics::Look::from(s["look"].as_object().cloned().unwrap_or_default()).json(), "flags": flags }))?;
    Ok(called)
}
