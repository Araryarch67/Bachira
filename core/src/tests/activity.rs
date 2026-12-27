use std::cell::Cell;
use std::os::unix::fs::symlink;

use serde_json::json;

use super::*;
use crate::activity::{self as a, Reader, Said};
use crate::{logs, prefs};

const ID: &str = "00000000-1111-2222-3333-444444444444";

fn lines(place: &str) -> [String; 2] {
    [
        format!("info: Roblox: 2026-12-27T07:00:00.000Z,1.0 [FLog::Output] ! Joining game '{ID}' place {place} at 10.0.0.1"),
        "[FLog::Network] UDMUX Address = 128.116.1.1, Port = 5 | RCC Server Address = 10.0.0.1, Port = 6".into(),
    ]
}

#[test]
fn join_and_leave() {
    let mut r = Reader::default();
    assert_eq!(lines("123").map(|l| r.line(&l)), [Said::Joined, Said::Address]);
    assert_eq!(r.now.as_ref().unwrap(), &json!({ "server": ID, "place": "123", "address": "128.116.1.1", "at": 1798354800, "type": "public" }));
    r.line("[FLog::GameJoinLoadTime] Report game_join_loadtime: referral_page:RequestPrivateGame, universeid:1");
    assert_eq!(r.now.as_ref().unwrap()["type"], "private");
    assert_eq!(r.line(r#"{"place_id":"0","x":1,"type":"game_loaded"}"#), Said::Left);
    assert_eq!(r.line("[FLog::Network] Time to disconnect replication data: 0.1"), Said::Left);
}

#[test]
fn reserved_server() {
    let mut r = Reader::default();
    r.line("doTeleport url: joinScriptUrl%22JoinTypeId%22%3a11");
    r.line(&lines("1")[0]);
    assert_eq!(r.now.as_ref().unwrap()["type"], "reserved");
    r.line(&lines("1")[0]);
    assert_eq!(r.now.unwrap()["type"], "public");
}

#[test]
fn clock_and_card() {
    let _h = home();
    assert_eq!(logs::clock("x Roblox: 1970-01-01T00:00:01.5Z"), Some(1));
    assert_eq!(logs::clock("x Roblox: 2024-02-29T12:00:00.5Z"), Some(1709208000));
    assert_eq!(logs::clock("Roblox: soon"), None);
    files::write(&paths::logs().join("latest.log"), "Vulkan Device: RTX 9\nVulkan Device: Vendor 1\nVulkan Device: 7\n").unwrap();
    assert_eq!(logs::card(), "RTX 9");
}

#[test]
fn a_whole_evening() {
    let _h = home();
    let (one, two) = (lines("123").join("\n"), lines("456").join("\n"));
    files::write(&paths::logs().join("a.log"), format!("{one}\n{two}\nleaveUGCGameInternal\n")).unwrap();
    symlink("a.log", paths::logs().join("latest.log")).unwrap();
    prefs::prefer("fresh", &json!(false)).unwrap();
    let left = Cell::new(1);
    let said = programs(move |x| {
        let open = x.contains("flatpak ps") && left.replace(left.get() - 1) > 0;
        (0, if open { paths::APP.into() } else { String::new() })
    });
    a::watch().unwrap();
    let (now, before) = a::book();
    assert_eq!(now, None);
    assert_eq!(before.iter().map(|x| x["place"].as_str().unwrap()).collect::<Vec<_>>(), ["456", "123"]);
    assert!(before[0]["left"].as_i64() > before[0]["at"].as_i64());
    assert_eq!(said.borrow().iter().filter(|x| x.starts_with("notify-send") && x.ends_with("Public server")).count(), 2);
    a::forget().unwrap();
    assert!(a::book().1.is_empty());
}

#[test]
fn place_is_only_asked_when_wanted() {
    let _h = home();
    web::ANSWER.with(|a| *a.borrow_mut() = Some(json!({ "city": "Singapore", "country": "SG" })));
    assert_eq!(a::place("128.116.1.1"), "");
    prefs::prefer("place", &json!(true)).unwrap();
    for private in ["10.0.0.1", "127.0.0.1", "100.64.0.1", "::1", "x"] {
        assert_eq!(a::place(private), "");
    }
    assert_eq!(web::ASKED.get(), 0);
    assert_eq!(a::place("128.116.1.1"), "Singapore, SG");
}

#[test]
fn names_of_games_are_remembered() {
    let _h = home();
    assert_eq!(crate::games::about("12").name, "Game 12");
    web::ANSWER.with(|a| *a.borrow_mut() = Some(json!({ "universeId": 5, "data": [{ "name": "Chess", "thumbnails": [{ "imageUrl": "https://x/y.png" }] }] })));
    assert_eq!(crate::games::about("12").picture, "https://x/y.png");
    web::ANSWER.with(|a| *a.borrow_mut() = None);
    assert_eq!(crate::games::about("12").name, "Chess");
    let asked = web::ASKED.get();
    crate::games::about("../x");
    assert_eq!(web::ASKED.get(), asked);
}

#[test]
fn helpers() {
    let _h = home();
    a::helper(-1, "Music", "player --quiet", true, true).unwrap();
    a::helper(0, "Music", "player", false, false).unwrap();
    assert_eq!(a::helpers(), [json!({ "name": "Music", "run": "player", "close": false, "on": false })]);
    assert!(a::helper(-1, "x", "a 'b", true, true).is_err());
    a::helper(0, "", "", true, true).unwrap();
    assert!(a::helpers().is_empty());
}
