//! What Bachira adds around Sober: checkup, versions, times, volume, setups and the state of Roblox.
use std::cell::Cell;
use std::fs;

use serde_json::json;

use super::*;
use crate::{activity, bus, checkup, editor, files::day, flatpak, graphics, hold, links, prefs, setups, sound, status, times, versions};

const NEW: &str = "2525776066e5d34381c2cae2ef6108d98ffdaa700572e0974576ed09d372204b";
const OLD: &str = "1a6c532f7b03b14e15e97fae97d728fd4fc6f2e307860c671f6390d724696b52";

#[test]
fn versions_of_sober() {
    let _h = home();
    let log = format!("  Subject: x\n   Commit: {NEW}\n   Parent: {OLD}\n   Date: 2026-12-16 20:26:13 +0000\n History:\n\n  Commit: {OLD}\n  Date: 2026-11-26 17:36:05 +0000\n Commit: short\n");
    let all = versions::read(&log);
    assert_eq!(all, [(NEW.to_string(), "2026-12-16".to_string()), (OLD.to_string(), "2026-11-26".to_string())]);

    let now = Cell::new(NEW);
    let said = programs(move |a| {
        if a.contains("--commit=") {
            now.set(OLD);
        }
        (
            0,
            if a.contains("--show-commit") {
                now.get().into()
            } else if a.contains("remote-info") {
                log.clone()
            } else {
                String::new()
            },
        )
    });
    assert_eq!(versions::shown().unwrap()["at"], NEW);
    assert!(versions::take("--assumeyes", &mut |_, _| {}).is_err());
    versions::take(OLD, &mut |_, _| {}).unwrap();
    assert!(said.borrow().iter().any(|a| a.contains(&format!("--commit={OLD}"))));
    assert!(versions::held());
    versions::release().unwrap();
    assert!(!versions::held());
}

#[test]
fn an_old_version_is_not_updated_after_a_game() {
    for held in [false, true] {
        let _h = home();
        if held {
            files::keep("held", OLD).unwrap();
        }
        let left = Cell::new(1);
        run::THERE.set(true);
        let said = programs(move |a| (0, if a.contains("flatpak ps") && left.replace(left.get() - 1) > 0 { paths::APP.into() } else { String::new() }));
        activity::watch().unwrap();
        assert_eq!(said.borrow().iter().any(|a| a.starts_with("flatpak update")), !held);
    }
}

#[test]
fn time_played() {
    let _h = home();
    let now = files::now();
    let before = [json!({ "place": "1", "at": now - 90, "left": now - 30 })];
    times::add(&json!({ "place": "2", "at": now - 20, "left": now }), &before).unwrap();
    times::add(&json!({ "place": "2", "at": now - 20, "left": now }), &[]).unwrap();
    times::add(&json!({ "place": "9", "at": now }), &[]).unwrap();
    let s = times::shown(&[]);
    assert_eq!((&s["all"], &s["games"][0]["place"], &s["games"][1]["seconds"]), (&json!(100), &json!("1"), &json!(40)));
    assert_eq!(s["week"].as_array().unwrap().len(), 7);
    assert_eq!(s["week"][6]["day"], day(now).0);
    activity::forget().unwrap();
    assert_eq!(times::shown(&before)["all"], 0);
}

#[test]
fn past_midnight_counts_for_both_days() {
    let _h = home();
    let end = day(files::now() - 86_400).1;
    times::add(&json!({ "place": "1", "at": end - 100, "left": end + 50 }), &[]).unwrap();
    let s = times::shown(&[]);
    assert_eq!((&s["week"][5]["seconds"], &s["week"][6]["seconds"]), (&json!(100), &json!(50)));
}

#[test]
fn volume() {
    let _h = home();
    let away = Rc::new(Cell::new(false));
    let see = away.clone();
    let said = programs(move |a| match a {
        a if a.contains("sink-inputs") => {
            (0, json!([{ "index": 7, "properties": { "application.name": "Music" } }, { "index": 8, "properties": { "application.name": "ALSA plug-in [sober]" } }]).to_string())
        }
        a if a.contains("activewindow") => (0, json!({ "class": if see.get() { "editor" } else { paths::APP }, "fullscreen": 0 }).to_string()),
        _ => (0, String::new()),
    });
    let set = || said.borrow().iter().filter(|a| a.contains("set-sink")).cloned().collect::<Vec<_>>();
    let mut m = sound::Mixer::default();
    m.tick();
    assert!(set().is_empty());
    sound::loud("volume", &json!(50)).unwrap();
    sound::loud("hush", &json!(true)).unwrap();
    (0..9).for_each(|_| m.tick());
    away.set(true);
    m.tick();
    assert_eq!(set(), ["pactl set-sink-input-volume 8 50%", "pactl set-sink-input-volume 8 10%"]);
    sound::pick("speaker", "").unwrap();
    assert_eq!(sound::shown()["volume"], 50);
    assert!(sound::env().is_empty() && sound::loud("speaker", &json!(1)).is_err());
}

#[test]
fn what_is_held_while_playing() {
    let _h = home();
    run::THERE.set(true);
    assert!(hold::awake().is_none());
    prefs::prefer("awake", &json!(true)).unwrap();
    assert!(hold::awake().unwrap().ends_with(&["sleep".into(), "infinity".into()]));
    run::THERE.set(false);
    assert!(hold::awake().is_none());
}

/// checked against what `gdbus` sends
#[test]
fn a_call_on_the_bus() {
    let m = bus::call(7, "a.b", "/a", "a.b", "Do", &["x", "yz"]);
    let n = |at: usize| u32::from_le_bytes(m[at..at + 4].try_into().unwrap()) as usize;
    assert_eq!((&m[..4], n(4), n(8)), (&b"l\x01\0\x01"[..], 15, 7));
    assert_eq!(m.len(), (16 + n(12)).next_multiple_of(8) + 15);
    assert_eq!(&m[m.len() - 15..], b"\x01\0\0\0x\0\0\0\x02\0\0\0yz\0");
}

#[test]
fn flatpak_without_asking_it() {
    let _h = home();
    let d = paths::runtime().join(".flatpak");
    assert!(!flatpak::running(paths::APP));
    files::write(&d.join("12/info"), "[Application]\nname=org.vinegarhq.Sober\nruntime=x\n").unwrap();
    files::write(&d.join("12/pid"), "4294967295").unwrap();
    assert!(!flatpak::running(paths::APP));
    files::write(&d.join("12/pid"), std::process::id().to_string()).unwrap();
    assert!(flatpak::running(paths::APP) && !flatpak::running("org.vinegarhq"));
    assert!(!flatpak::app(paths::APP));
    fs::create_dir_all(paths::data().join("flatpak/app/org.vinegarhq.Sober/current/active")).unwrap();
    assert!(flatpak::app(paths::APP));
}

#[test]
fn who_opens_links() {
    let _h = home();
    let said = programs(|_| (0, "bachira-link.desktop\n".into()));
    assert!(links::ours());
    let f = paths::settings().join("mimeapps.list");
    let both = |x: &str| format!("[Added Associations]\nx-scheme-handler/roblox=no;\n[Default Applications]\nx-scheme-handler/roblox={x};\nx-scheme-handler/roblox-player={x}\n\n[Other]\n");
    said.borrow_mut().clear();
    files::write(&f, both("bachira-link.desktop")).unwrap();
    assert!(links::ours());
    files::write(&f, both("org.vinegarhq.Sober.desktop")).unwrap();
    assert!(!links::ours() && said.borrow().is_empty());
}

#[test]
fn setups_come_and_go() {
    let _h = home();
    graphics::change("fps", &json!(60)).unwrap();
    editor::put("FIntDebugForceMSAASamples", &json!(4)).unwrap();
    setups::keep("  Calm \n one ").unwrap();
    assert_eq!(setups::shown(), json!({ "names": ["Calm one"], "at": 0 }));
    graphics::change("fps", &json!(0)).unwrap();
    editor::reset().unwrap();
    assert_eq!(setups::shown()["at"], -1);
    setups::take("Calm one").unwrap();
    assert_eq!((graphics::look().fps, setups::shown()["at"].clone()), (60, json!(0)));

    let f = setups::out("Calm one").unwrap();
    assert_eq!(setups::load(&f).unwrap(), "Calm one 2");
    setups::drop("Calm one").unwrap();
    assert_eq!(setups::shown()["names"], json!(["Calm one 2"]));
    assert!(setups::take("Calm one").is_err() && setups::keep(" ").is_err());
}

#[test]
fn setups_of_others_bring_nothing_else() {
    let _h = home();
    let f = paths::home().join("x.json");
    let load = |v: serde_json::Value| {
        fs::write(&f, v.to_string()).unwrap();
        setups::load(&f.to_string_lossy())
    };
    assert!(load(json!({ "name": "x" })).is_err());
    assert!(load(json!({ "bachira": "setup", "name": "x", "flags": { "FFlagOther": true } })).is_err());
    load(json!({ "bachira": "setup", "name": "x", "look": { "fps": 99999, "hud": "all", "run": "rm" }, "helpers": [1], "flags": {} })).unwrap();
    setups::take("x").unwrap();
    assert_eq!((graphics::look().fps, graphics::look().hud, activity::helpers().len()), (500, "off".into(), 0));
}

#[test]
fn trouble_at_roblox() {
    let page = |code| json!({ "result": { "status": [{ "containers": [{ "name": "Games", "status_code": code }, { "name": "Talent", "status_code": 500 }] }, { "containers": [{ "name": "Games", "status_code": code }] }] } });
    assert_eq!(status::read(&page(100))["words"], "");
    assert_eq!(status::read(&page(200))["words"], "");
    assert_eq!(status::read(&page(500))["words"], "Roblox has trouble right now: Games");
    assert_eq!(status::read(&json!([]))["words"], "");
}

#[test]
fn checkup_finds_and_mends() {
    let _h = home();
    let good = |id: &str| checkup::shown().as_array().unwrap().iter().find(|f| f["id"] == id).map(|f| f["good"].clone());
    assert_eq!(checkup::driver("NVRM version: NVIDIA UNIX Open Kernel Module for x86_64  620.85.02  Release Build  (root@)\nGCC version:  gcc version 16.2.1").unwrap(), "620.85.02");
    assert_eq!((good("settings"), good("frame")), (Some(json!(true)), None));
    graphics::change("fps", &json!(60)).unwrap();
    assert_eq!(good("frame"), Some(json!(false)));
    checkup::mend("frame", &mut |_, _| {}).unwrap();
    assert_eq!(good("frame"), None);
    let f = paths::sober().join("cache/sober/rbx-storage/a/b");
    files::write(&f, "x").unwrap();
    sober(true);
    assert!(checkup::mend("room", &mut |_, _| {}).is_err());
    sober(false);
    checkup::mend("room", &mut |_, _| {}).unwrap();
    assert!(!f.exists() && checkup::mend("nothing", &mut |_, _| {}).is_err());
    fs::write(paths::config(), "{").unwrap();
    assert_eq!(good("settings"), Some(json!(false)));
}

#[test]
fn what_is_turned_on_is_also_allowed() {
    let _h = home();
    let given = Rc::new(std::cell::RefCell::new("[Context]\ndevices=dri;\n".to_string()));
    let box_ = given.clone();
    let said = programs(move |a| (0, if a.contains("--show-permissions") { box_.borrow().clone() } else { String::new() }));
    assert!(crate::sober::allowed());
    crate::sober::switch("discord_rpc_enabled", true).unwrap();
    crate::sober::switch("allow_gamepad_permission", true).unwrap();
    assert!(said.borrow().iter().any(|a| a == "flatpak override --user --device=input org.vinegarhq.Sober"));
    assert!(!crate::sober::allowed());
    *given.borrow_mut() = "[Context]\ndevices=dri;input;\nfilesystems=xdg-run/discord-ipc-0;\n".into();
    checkup::mend("allow", &mut |_, _| {}).unwrap();
    assert!(said.borrow().iter().any(|a| a == "flatpak override --user --filesystem=xdg-run/app/com.discordapp.Discord:create org.vinegarhq.Sober"));
    *given.borrow_mut() += "filesystems=xdg-run/app/com.discordapp.Discord:create;\n";
    assert!(crate::sober::allowed());
}
