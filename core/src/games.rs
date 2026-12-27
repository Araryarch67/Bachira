//! Names and pictures for the games in the activity list. Choosing a game happens in Roblox.
use serde_json::{Value, json};

use crate::files::{self, now};
use crate::{Res, paths, web};

const WEEK: i64 = 7 * 86400;

pub struct Game {
    pub name: String,
    pub picture: String,
}

fn picture(universe: &str) -> Res<String> {
    let d = web::ask("https://thumbnails.roblox.com/v1/games/multiget/thumbnails", &[("universeIds", universe), ("size", "768x432"), ("format", "Png"), ("countPerUniverse", "1")])?;
    let url = d["data"].as_array().into_iter().flatten().flat_map(|g| g["thumbnails"].as_array().into_iter().flatten()).filter_map(|t| t["imageUrl"].as_str());
    Ok(url.filter(|u| u.starts_with("https://")).map(String::from).next().unwrap_or_default())
}

fn ask(place: &str) -> Res<Option<Game>> {
    let Some(universe) = web::ask(&format!("https://apis.roblox.com/universes/v1/places/{place}/universe"), &[])?["universeId"].as_u64().map(|n| n.to_string()) else { return Ok(None) };
    let d = web::ask("https://games.roblox.com/v1/games", &[("universeIds", &universe)])?;
    let name = d["data"][0]["name"].as_str().filter(|n| !n.is_empty()).map_or_else(|| format!("Game {place}"), String::from);
    Ok(Some(Game { name, picture: picture(&universe)? }))
}

/// name and picture of a place, kept for a week; never fails, a game without a name is still a game
pub fn about(place: &str) -> Game {
    let none = Game { name: format!("Game {place}"), picture: String::new() };
    if place.is_empty() || place.len() > 20 || !place.bytes().all(|b| b.is_ascii_digit()) {
        return none;
    }
    let known = paths::cache().join("games.json");
    let read = |g: &Value| Some(Game { name: g["name"].as_str()?.into(), picture: g["picture"].as_str()?.into() });
    let all = files::read_dict(&known);
    let had = all.get(place).and_then(read);
    if had.is_some() && now() - all[place]["at"].as_i64().unwrap_or(0) < WEEK {
        return had.unwrap_or(none);
    }
    let Ok(Some(g)) = ask(place) else { return had.unwrap_or(none) };
    let mut all = files::read_dict(&known);
    all.insert(place.into(), json!({ "name": g.name, "picture": g.picture, "at": now() }));
    let _ = files::write(&known, Value::from(all).to_string());
    g
}
