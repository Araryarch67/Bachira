//! How long you played: every day, and every game. Written down when a server is left, and kept only here.
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::files::{self, Dict, day};
use crate::{Res, games, paths};

const DAYS: usize = 60;

fn file() -> PathBuf {
    paths::mine().join("times.json")
}

fn part(d: &Dict, name: &str) -> Dict {
    d.get(name).and_then(Value::as_object).cloned().unwrap_or_default()
}

fn more(d: &mut Dict, key: &str, seconds: i64) {
    let had = d.get(key).and_then(Value::as_i64).unwrap_or(0);
    d.insert(key.into(), had.saturating_add(seconds).into());
}

fn put(d: &Dict, place: &str, from: i64, to: i64) -> Dict {
    let (mut days, mut all) = (part(d, "days"), part(d, "games"));
    let mut at = from;
    while at < to && to - from < 7 * 86400 {
        // what goes past midnight belongs to both days
        let (name, end) = day(at);
        more(&mut days, &name, end.min(to) - at);
        at = end.max(at + 1);
    }
    more(&mut all, place, (to - from).max(0));
    let mut names: Vec<String> = days.keys().cloned().collect();
    names.sort();
    let old = names.len().saturating_sub(DAYS);
    names[..old].iter().for_each(|n| {
        days.shift_remove(n);
    });
    let Value::Object(d) = json!({ "days": days, "games": all }) else { unreachable!() };
    d
}

fn save(d: Dict) -> Res {
    files::write(&file(), Value::Object(d).to_string())
}

/// the first time, with the servers that are remembered from before
fn read(before: &[Value]) -> Dict {
    if file().exists() {
        return files::read_dict(&file());
    }
    let sound = |x: &Value| Some((x["place"].as_str()?.to_string(), x["at"].as_i64()?, x["left"].as_i64()?));
    before.iter().filter_map(sound).fold(Dict::new(), |d, (p, a, l)| put(&d, &p, a, l))
}

/// `before` are the servers from before this one
pub fn add(left: &Value, before: &[Value]) -> Res {
    let (Some(place), Some(from), Some(to)) = (left["place"].as_str(), left["at"].as_i64(), left["left"].as_i64()) else { return Ok(()) };
    save(put(&read(before), place, from, to))
}

pub fn forget() -> Res {
    save(Dict::new())
}

/// the last seven days, and the games you played longest
pub fn shown(before: &[Value]) -> Value {
    let d = read(before);
    let (days, all) = (part(&d, "days"), part(&d, "games"));
    let mut at = day(files::now()).1 - 43_200; // noon, so that a change of the clocks does not skip a day
    let mut week: Vec<Value> = (0..7)
        .map(|_| {
            let name = day(at).0;
            at -= 86_400;
            json!({ "day": name, "seconds": days.get(&name).and_then(Value::as_i64).unwrap_or(0) })
        })
        .collect();
    week.reverse();
    let mut games: Vec<(&String, i64)> = all.iter().map(|(k, v)| (k, v.as_i64().unwrap_or(0))).collect();
    games.sort_by_key(|g| -g.1);
    let sum: i64 = games.iter().map(|g| g.1).sum();
    let top: Vec<Value> = games
        .iter()
        .take(5)
        .map(|(p, s)| {
            let g = games::about(p);
            json!({ "place": p, "name": g.name, "picture": g.picture, "seconds": s })
        })
        .collect();
    json!({ "week": week, "games": top, "all": sum })
}
