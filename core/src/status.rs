//! Whether Roblox itself has trouble right now, from its public status page. Asked without an account, at most every two minutes.
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::files::now;
use crate::{Res, prefs, web};

const PAGE: &str = "https://4277980205320394.hostedstatus.com/1.0/status/59db90dbcdeb2f04dadcf16d";
/// parts that matter to somebody who wants to play
const PARTS: [&str; 6] = ["Mobile App", "Games", "Game Join", "Avatar", "Asset Delivery", "Website"];
static KNOWN: Mutex<Option<(i64, Value)>> = Mutex::new(None);

pub fn read(d: &Value) -> Value {
    let parts = d["result"]["status"].as_array().into_iter().flatten().flat_map(|s| s["containers"].as_array().into_iter().flatten());
    // 100 is fine and 200 is planned work; from 300 on something is slow or gone
    let mut sick: Vec<(&str, i64)> = parts.filter_map(|c| Some((c["name"].as_str()?, c["status_code"].as_i64()?))).filter(|(n, c)| PARTS.contains(n) && *c >= 300).collect();
    sick.sort_by_key(|s| PARTS.iter().position(|p| *p == s.0));
    sick.dedup_by_key(|s| s.0);
    let words = match &sick[..] {
        [] => String::new(),
        all => format!("Roblox has trouble right now: {}", all.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")),
    };
    json!({ "words": words })
}

pub fn shown() -> Res<Value> {
    if !prefs::is("status") {
        return Ok(json!({ "words": "" }));
    }
    if let Some((at, v)) = KNOWN.lock().ok().and_then(|k| k.clone()).filter(|k| now() - k.0 < 120) {
        let _ = at;
        return Ok(v);
    }
    let v = read(&web::ask(PAGE, &[])?);
    if let Ok(mut k) = KNOWN.lock() {
        *k = Some((now(), v.clone()));
    }
    Ok(v)
}
