use std::fs;
use std::io::Read;

use super::*;
use crate::{play, report, setup};

const ID: &str = "00000000-1111-2222-3333-444444444444";

#[test]
fn links() {
    let link = |p, s| play::link(p, s).map(Option::unwrap_or_default);
    assert!(link("12", ID).unwrap().ends_with(&format!("gameInstanceId={ID}")));
    assert!(link("12", "abcdefgh123").unwrap().contains("linkCode=abcdefgh123"));
    assert_eq!(link("roblox-player:1+launchmode:play", "").unwrap(), "roblox-player:1+launchmode:play");
    for wrong in ["--command=sh", "roblox:a b", "roblox:", "http://x", "12;ls", "roblox:x\n--y"] {
        assert!(link(wrong, "").is_err());
    }
    assert!(link("12", "a&b=c&d=e").is_err());
}

#[test]
fn open_already() {
    let _h = home();
    let said = sober(true);
    assert!(play::start("12", "", false).is_err());
    assert!(!said.borrow().iter().any(|a| a.contains("kill")));
    play::start("12", "", true).unwrap();
    let said = said.borrow();
    assert!(said.iter().any(|a| a == "flatpak kill org.vinegarhq.Sober"));
    let units: Vec<_> = said.iter().filter(|a| a.starts_with("systemd-run")).filter_map(|a| a.split("--unit=bachira-").nth(1)?.split(' ').next()).collect();
    assert_eq!(units, ["game", "watch", "start"]);
}

#[test]
fn report_keeps_secrets() {
    let _h = home();
    let here = paths::home();
    files::write(&paths::cache().join("last.log"), format!("{}/x roblox-player:1+gameinfo:SECRET 128.116.1.1", here.display())).unwrap();
    let f = report::make(Some(here.clone())).unwrap();
    let mut z = zip::ZipArchive::new(fs::File::open(f).unwrap()).unwrap();
    let mut text = String::new();
    for i in 0..z.len() {
        z.by_index(i).unwrap().read_to_string(&mut text).unwrap();
    }
    assert!(text.contains("~/x roblox:... 0.0.0.0"));
    for x in ["SECRET", "128.116", &here.to_string_lossy()] {
        assert!(!text.contains(x));
    }
}

#[test]
fn roblox_anew() {
    let _h = home();
    sober(true);
    assert!(setup::again().is_err());
    sober(false);
    setup::again().unwrap();
    assert!(paths::roblox().is_none());
    assert!(paths::cache().join("roblox-before/base.apk").exists());
}

#[test]
fn how_far_flatpak_is() {
    for (said, want) in [("", None), ("45%", Some(0.45)), ("Installing 2/4… 50%", Some(0.375)), ("999%", Some(1.0)), ("3/0 10%", Some(0.1))] {
        assert_eq!(setup::part(said), want);
    }
}
