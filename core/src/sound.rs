//! Which speakers and microphone Roblox uses. Sober speaks to the sound system through PulseAudio's words, so naming a device is enough.
//! A device that is not there any more is no trouble: the sound then goes where all sound goes.
use serde_json::{Value, json};

use crate::run::{both, run_for};
use crate::{Res, bad, files, graphics::Env, hypr, paths};

/// (kind, how pactl calls them, how Sober is told)
const KINDS: [(&str, &str, &str); 2] = [("speaker", "sinks", "PULSE_SINK"), ("mic", "sources", "PULSE_SOURCE")];

fn there(kind: &str, list: &str) -> Vec<(String, String)> {
    let (code, out) = run_for(4, &["pactl", "-f", "json", "list", list]);
    let rows: Vec<Value> = if code == 0 { serde_json::from_str(&out).unwrap_or_default() } else { Vec::new() };
    let ids = rows.iter().filter_map(|d| Some((d["name"].as_str()?, d["description"].as_str().unwrap_or(""))));
    ids.filter(|(id, _)| kind == "speaker" || !id.ends_with(".monitor")).map(|(id, name)| (id.into(), if name.is_empty() { id } else { name }.chars().take(80).collect())).collect()
}

fn picked(kind: &str) -> String {
    files::part("sound").get(kind).and_then(Value::as_str).unwrap_or("").into()
}

/// the devices of each kind; one that was chosen and is unplugged stays in the list
pub fn shown() -> Value {
    let [a, b] = KINDS;
    let (a, b) = both(|| there(a.0, a.1), || there(b.0, b.1));
    let mut all: Value = KINDS
        .iter()
        .zip([a, b])
        .map(|((kind, _, _), mut rows)| {
            let now = picked(kind);
            if !now.is_empty() && !rows.iter().any(|r| r.0 == now) {
                rows.push((now.clone(), "Not connected right now".into()));
            }
            rows.insert(0, (String::new(), "Like everything else".into()));
            let rows: Value = rows.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect();
            (kind.to_string(), json!({ "devices": rows, "at": now }))
        })
        .collect();
    all["volume"] = volume().into();
    all["hush"] = hush().into();
    all
}

pub fn pick(kind: &str, name: &str) -> Res {
    let Some((_, list, _)) = KINDS.iter().find(|k| k.0 == kind) else { return bad("This device is not there") };
    if !name.is_empty() && name != picked(kind) && !there(kind, list).iter().any(|r| r.0 == name) {
        return bad("This device is not there");
    }
    let mut d = files::part("sound");
    d.insert(kind.into(), name.into());
    files::keep("sound", d)
}

pub fn env() -> Env {
    KINDS.iter().map(|k| (k.2, picked(k.0))).filter(|(_, v)| !v.is_empty()).collect()
}

/// how loud Roblox is among everything else, in percent
fn volume() -> u32 {
    files::part("sound").get("volume").and_then(Value::as_u64).map_or(100, |n| n.min(100) as u32)
}

/// whether it gets quiet while another window is in front
fn hush() -> bool {
    files::part("sound").get("hush") == Some(&json!(true))
}

pub fn loud(key: &str, v: &Value) -> Res {
    let mut d = files::part("sound");
    match key {
        "volume" => d.insert(key.into(), v.as_i64().unwrap_or(100).clamp(0, 100).into()),
        "hush" => d.insert(key.into(), v.as_bool().unwrap_or(false).into()),
        _ => return bad("There is no such setting"),
    };
    d.insert("touched".into(), true.into());
    files::keep("sound", d)
}

/// Sober plays through ALSA, which calls itself "ALSA plug-in [sober]" there.
/// These are the numbers under which the sound system knows what Roblox plays
fn streams() -> Vec<u64> {
    let (0, out) = run_for(4, &["pactl", "-f", "json", "list", "sink-inputs"]) else { return Vec::new() };
    let all: Vec<Value> = serde_json::from_str(&out).unwrap_or_default();
    let ours = |p: &Value| p.as_object().is_some_and(|p| p.values().any(|v| v.as_str().is_some_and(|v| v.contains(paths::APP) || v == "sober" || v.ends_with("[sober]"))));
    all.iter().filter(|s| ours(&s["properties"])).filter_map(|s| s["index"].as_u64()).collect()
}

/// Keeps Roblox as loud as wanted while it runs. It only speaks up when something changed, so a mixer can still be used.
#[derive(Default)]
pub struct Mixer {
    known: Vec<u64>,
    last: Option<u32>,
    turn: u32,
}

impl Mixer {
    pub fn tick(&mut self) {
        // the sound system remembers how loud Roblox was, so it has to be told 100 as well once it was something else
        if files::part("sound").get("touched") != Some(&json!(true)) {
            return;
        }
        let away = hush() && hypr::front().is_some_and(|w| !w.roblox);
        let want = if away { volume() / 5 } else { volume() };
        let changed = self.last != Some(want);
        self.turn += 1;
        if !changed && !self.turn.is_multiple_of(if self.known.is_empty() { 4 } else { 20 }) {
            return;
        }
        let now = streams();
        for s in now.iter().filter(|s| changed || !self.known.contains(s)) {
            run_for(4, &["pactl", "set-sink-input-volume", &s.to_string(), &format!("{want}%")]);
        }
        self.known = now;
        self.last = Some(want);
    }
}
