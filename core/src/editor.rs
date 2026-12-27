//! The flag editor: one flag at a time, or many as JSON. Only names Roblox listens to are taken, the others would do nothing.
use serde_json::{Value, json};

use crate::files::{self, Dict};
use crate::flags::{ALLOWED, ours};
use crate::{Res, bad, paths, sober};

const MANY: usize = 200_000;

pub fn managed() -> bool {
    !files::state().contains_key("flags_kept")
}

pub fn have() -> Res<Dict> {
    if managed() { sober::fflags() } else { Ok(files::part("flags_kept")) }
}

pub fn save(d: Dict) -> Res {
    if managed() { sober::change("fflags", d) } else { files::keep("flags_kept", d) }
}

/// a value as a person would write it
fn plain(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_string)
}

pub fn listed() -> Res<Value> {
    let mut all: Vec<_> = have()?.into_iter().collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(all.iter().map(|(k, v)| json!({ "name": k, "value": plain(v), "heard": ALLOWED.contains(&k.as_str()), "preset": ours(k) })).collect())
}

pub fn right(name: &str, value: &Value) -> Res<Value> {
    if !ALLOWED.contains(&name) {
        return bad(format!("Roblox does not listen to {}", if name.is_empty() { "a flag without a name" } else { name }));
    }
    let text = plain(value).trim().to_lowercase();
    if name.contains("Flag") {
        return text.parse::<bool>().map(Value::from).or_else(|_| bad(format!("{name} is either true or false")));
    }
    let n: Result<i128, _> = text.parse();
    n.map(|n| json!(n.clamp(i32::MIN.into(), i32::MAX.into()) as i64)).or_else(|_| bad(format!("{name} needs a whole number")))
}

pub fn put(name: &str, value: &Value) -> Res {
    let mut d = have()?;
    d.insert(name.trim().into(), right(name.trim(), value)?);
    save(d)
}

pub fn drop(name: &str) -> Res {
    let mut d = have()?;
    d.shift_remove(name);
    save(d)
}

/// takes a whole JSON; says how many came in and how many Roblox would ignore
pub fn load(text: &str) -> Res<Value> {
    if text.len() > MANY {
        return bad("That is far too much");
    }
    let Value::Object(d) = serde_json::from_str(text)? else { return bad("This is not a list of flags") };
    let all = d.len();
    let good = d.into_iter().filter(|(k, _)| ALLOWED.contains(&k.as_str())).map(|(k, v)| Ok((k.clone(), right(&k, &v)?))).collect::<Res<Dict>>()?;
    let taken = good.len();
    if taken > 0 {
        let mut d = have()?;
        d.extend(good);
        save(d)?;
    }
    Ok(json!({ "taken": taken, "ignored": all - taken }))
}

pub fn text() -> Res<String> {
    Ok(sober::wide(&have()?))
}

pub fn reset() -> Res {
    save(Dict::new())
}

/// off: Roblox gets none of them, and Bachira keeps them for later
pub fn manage(on: bool) -> Res {
    if on == managed() {
        return Ok(());
    }
    if !on {
        files::keep("flags_kept", have()?)?;
        return sober::change("fflags", Dict::new());
    }
    sober::change("fflags", have()?)?;
    let mut d = files::state();
    d.shift_remove("flags_kept");
    files::write(&paths::state(), files::pretty(&d))
}
