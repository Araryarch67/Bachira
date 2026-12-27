use std::fs;

use serde_json::json;

use super::*;
use crate::flags::{self, ALLOWED, CHOICES, SETS};
use crate::{editor, prefs, sober as so, sound};

fn at(id: &str) -> i64 {
    flags::current().unwrap()[CHOICES.iter().position(|c| c.id == id).unwrap()]
}

fn fflags() -> serde_json::Value {
    so::fflags().unwrap().into()
}

#[test]
fn config_keeps_its_notes() {
    let _h = home();
    so::switch("enable_hidpi", true).unwrap();
    assert!(fs::read_to_string(paths::config()).unwrap().starts_with("// keep me\n{\n    \"fflags\""));
    assert_eq!(so::config().unwrap()["enable_hidpi"], true);
    assert!(so::switch("cookies", true).is_err());
}

#[test]
fn broken_config_stays() {
    let _h = home();
    fs::write(paths::config(), "{ broken").unwrap();
    assert!(so::switch("enable_hidpi", true).is_err());
    assert_eq!(fs::read_to_string(paths::config()).unwrap(), "{ broken");
}

#[test]
fn choices() {
    let _h = home();
    flags::choose(&[("textures", 3), ("edges", 2)]).unwrap();
    assert_eq!((at("textures"), at("edges")), (3, 2));
    flags::choose(&[("textures", 0)]).unwrap();
    assert_eq!(fflags(), json!({ "FFlagExample": true, "FIntDebugForceMSAASamples": 4 }));
    for wrong in [("textures", 9), ("textures", -1), ("nothing", 0)] {
        assert!(flags::choose(&[wrong]).is_err());
    }
    let mut all = CHOICES.iter().flat_map(|c| c.options).flat_map(|o| o.1).map(|f| f.0);
    assert!(all.all(|f| ALLOWED.contains(&f)));
    editor::put("DFIntTextureQualityOverride", &json!("1")).unwrap();
    assert_eq!(at("textures"), -1);
}

#[test]
fn sets() {
    let _h = home();
    for (id, _, _) in SETS {
        flags::together(id).unwrap();
        assert_eq!(flags::which(&flags::current().unwrap()), id);
    }
    assert!(flags::together("none").is_err());
}

#[test]
fn flag_editor() {
    let _h = home();
    editor::put("FFlagDebugSkyGray", &json!("True")).unwrap();
    editor::put(" FIntDebugForceMSAASamples", &json!(" 8 ")).unwrap();
    editor::put("FIntFRMMaxGrassDistance", &json!("99999999999999")).unwrap();
    assert_eq!(fflags()["FIntFRMMaxGrassDistance"], i32::MAX);
    for (name, v) in [("FFlagDebugSkyGray", "5"), ("FIntDebugForceMSAASamples", "many"), ("FFlagSomethingElse", "true"), ("", "")] {
        assert!(editor::put(name, &json!(v)).is_err());
    }
    assert_eq!(editor::load(r#"{"DFIntTextureQualityOverride": 2, "FFlagNope": true}"#).unwrap(), json!({ "taken": 1, "ignored": 1 }));
    assert!(editor::load("[1]").is_err() && editor::load("{").is_err());
    let d: serde_json::Value = serde_json::from_str(&editor::text().unwrap()).unwrap();
    assert_eq!(d["DFIntTextureQualityOverride"], 2);
}

#[test]
fn all_flags_off_and_on() {
    let _h = home();
    flags::choose(&[("edges", 3)]).unwrap();
    editor::manage(false).unwrap();
    assert_eq!(fflags(), json!({}));
    assert_eq!(at("edges"), 3);
    assert!(flags::choose(&[("edges", 1)]).is_err());
    editor::drop("FFlagExample").unwrap();
    editor::manage(true).unwrap();
    assert_eq!(fflags(), json!({ "FIntDebugForceMSAASamples": 8 }));
    assert!(editor::managed());
}

#[test]
fn preferences() {
    let _h = home();
    prefs::prefer("start", &json!("black")).unwrap();
    prefs::prefer("title", &json!("é".repeat(999))).unwrap();
    assert_eq!(prefs::prefs()["title"].as_str().unwrap().chars().count(), 300);
    for (key, v) in [("start", json!("pink")), ("icon", json!("/etc/passwd")), ("nope", json!(1))] {
        assert!(prefs::prefer(key, &v).is_err());
    }
    let f = paths::home().join("a.PNG");
    fs::write(&f, "x").unwrap();
    prefs::prefer("icon", &json!(f)).unwrap();
    fs::remove_file(f).unwrap();
    assert!(Path::new(prefs::prefs()["icon"].as_str().unwrap()).is_file());
}

#[test]
fn sound_devices() {
    let _h = home();
    programs(|_| (0, json!([{ "name": "a", "description": "Headset" }, { "name": "a.monitor" }]).to_string()));
    sound::pick("speaker", "a").unwrap();
    assert!(sound::pick("mic", "a.monitor").is_err() && sound::pick("lamp", "a").is_err());
    assert_eq!(sound::env(), [("PULSE_SINK", "a".to_string())]);
    programs(|_| (127, String::new()));
    assert_eq!(sound::shown()["speaker"]["devices"][1]["name"], "Not connected right now");
    assert!(crate::play::command("", "").unwrap().contains(&"--env=PULSE_SINK=a".to_string()));
}
