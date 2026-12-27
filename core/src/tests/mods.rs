use std::fs;

use serde_json::json;

use super::*;
use crate::{extras, mods as m};

const ARROW: &str = m::POINTERS[0];

fn pack(name: &str, parts: &[(&str, &[u8])]) -> String {
    let f = paths::home().join(format!("{name}.zip"));
    zip(&f, parts);
    f.to_string_lossy().into()
}

fn fonts() -> Vec<String> {
    let mut all: Vec<_> = files::below(&paths::overlay()).iter().map(|p| p.to_string_lossy().into_owned()).collect();
    all.sort();
    all
}

#[test]
fn font() {
    let _h = home();
    let src = paths::home().join("Mine.ttf");
    fs::write(&src, "mine").unwrap();
    programs(move |_| (0, format!("{}\nMine", src.display())));
    m::font("Mine").unwrap();
    assert!(m::font("Other").is_err());
    assert_eq!(fonts(), ["content/fonts/Builder.otf", "content/fonts/Gotham.ttf"]);
    m::font("").unwrap();
    assert!(fonts().is_empty());
}

#[test]
fn what_was_there_comes_back() {
    let _h = home();
    files::write(&paths::overlay().join(ARROW), "theirs").unwrap();
    m::pack(&pack("Arrow", &[(&format!("Some folder/{ARROW}"), b"pack"), ("readme.txt", b"no")])).unwrap();
    assert_eq!(overlay(ARROW).unwrap(), "pack");
    assert_eq!(m::shown()["packs"][0]["files"], 1);
    m::pack_on("arrow", false).unwrap();
    assert_eq!(overlay(ARROW).unwrap(), "theirs");
}

#[test]
fn changed_by_the_person_stays() {
    let _h = home();
    m::pack(&pack("Two", &[(ARROW, b"pack")])).unwrap();
    m::pack(&pack("Two", &[(ARROW, b"later")])).unwrap();
    assert_eq!(overlay(ARROW).unwrap(), "later");
    m::pack_drop("two-2").unwrap();
    assert_eq!(overlay(ARROW).unwrap(), "pack");
    fs::write(paths::overlay().join(ARROW), "mine now").unwrap();
    m::pack_drop("two").unwrap();
    assert_eq!(overlay(ARROW).unwrap(), "mine now");
    assert!(m::pack_drop("two").is_err());
}

#[test]
fn bad_packs() {
    let _h = home();
    for name in ["content/../../../out.txt", "/content/out.txt", "content\\..\\..\\out.txt", "a.txt"] {
        assert!(m::pack(&pack("Evil", &[("content/good.txt", b"x"), (name, b"x")])).is_err() || name == "a.txt");
    }
    assert!(m::pack(&pack("Nothing", &[("a.txt", b"x")])).is_err());
    fs::write(paths::home().join("no.zip"), "no").unwrap();
    assert!(m::pack(&paths::home().join("no.zip").to_string_lossy()).is_err());
    assert!(!files::below(&paths::home()).iter().any(|p| p.ends_with("out.txt")));
}

#[test]
fn extras_are_only_the_known_files() {
    let _h = home();
    assert!(extras::take("emoji", "11").unwrap_err().0.contains("not the known file"));
    assert!(extras::take("emoji", "../x").is_err() && extras::take("", "11").is_err());
    for f in extras::EXTRAS[0].1 {
        files::write(&extras::folder("pointer-2006").join(f.0), "old").unwrap();
    }
    extras::take("pointer", "2006").unwrap();
    assert_eq!(overlay(ARROW).unwrap(), "old");
    assert_eq!(m::shown()["extras"], json!({ "pointer": "2006" }));
    m::back().unwrap();
    assert!(overlay(ARROW).is_none());
    assert!(extras::right(b"", "d41d8cd98f00b204e9800998ecf8427e"));
    assert!(extras::right(b"", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"));
}

#[test]
fn own_pictures_and_sounds() {
    let _h = home();
    let f = paths::home().join("a.png");
    fs::write(&f, "text").unwrap();
    assert!(m::pointer(&f.to_string_lossy()).is_err());
    fs::write(&f, b"\x89PNG\r\n\x1a\nx").unwrap();
    m::pointer(&f.to_string_lossy()).unwrap();
    assert_eq!((m::shown()["pointer"].clone(), paths::overlay().join(ARROW).exists()), (json!("a.png"), true));
    let s = paths::home().join("a.ogg");
    fs::write(&s, "oof").unwrap();
    m::sound("death", &s.to_string_lossy()).unwrap();
    assert_eq!(overlay("content/sounds/oof.ogg").unwrap(), "oof");
    m::sound("death", "").unwrap();
    assert!(overlay("content/sounds/oof.ogg").is_none());
}
