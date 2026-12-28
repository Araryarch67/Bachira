//! Needs no internet, no Sober and no screen. Each test has an empty home of its own, and other programs are only played.
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::json;
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::{files, paths, run, web};

mod activity;
mod better;
mod graphics;
mod harness;
mod mods;
mod rights;
mod settings;
mod start;
mod studio;

const FONTS: [&str; 5] = ["Builder.otf", "RobloxEmoji.ttf", "TwemojiMozilla.ttf", "NotoSansThai.ttf", "Gotham.ttf"];

/// an empty home with a Sober in it, gone again at the end of the test
pub struct Home(PathBuf);

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn home() -> Home {
    static NUMBER: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("bachira-test-{}-{}", std::process::id(), NUMBER.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(&d).unwrap();
    paths::BOX.with(|b| *b.borrow_mut() = d.clone());
    run::HOOK.with(|h| *h.borrow_mut() = None);
    run::THERE.set(false);
    web::ANSWER.with(|a| *a.borrow_mut() = None);
    web::ASKED.set(0);
    files::write(&paths::config(), "// keep me\n{\"fflags\": {\"FFlagExample\": true}, \"enable_hidpi\": false, \"close_on_leave\": false}\n").unwrap();
    let all: Vec<_> = FONTS.iter().map(|f| (format!("assets/content/fonts/{f}"), &b"x"[..])).collect();
    zip(&paths::packages().join("base.apk"), &all.iter().map(|(n, b)| (n.as_str(), *b)).collect::<Vec<_>>());
    Home(d)
}

pub fn zip(to: &Path, parts: &[(&str, &[u8])]) {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    let mut z = ZipWriter::new(fs::File::create(to).unwrap());
    for (n, b) in parts {
        z.start_file(*n, SimpleFileOptions::default()).unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap();
}

/// other programs answer like this from now on; gives back everything they were asked
pub fn programs(mut answer: impl FnMut(&str) -> (i32, String) + 'static) -> Rc<RefCell<Vec<String>>> {
    let said = Rc::new(RefCell::new(Vec::new()));
    let keep = said.clone();
    run::HOOK.with(|h| {
        *h.borrow_mut() = Some(Box::new(move |a| {
            let line = a.join(" ");
            keep.borrow_mut().push(line.clone());
            answer(&line)
        }));
    });
    said
}

/// Sober is installed; and open, or not
pub fn sober(open: bool) -> Rc<RefCell<Vec<String>>> {
    programs(move |a| (if a.contains("is-active") { 3 } else { 0 }, if open && a.contains("flatpak ps") { paths::APP.into() } else { String::new() }))
}

pub fn overlay(name: &str) -> Option<String> {
    fs::read_to_string(paths::overlay().join(name)).ok()
}

#[test]
fn a_file_is_whole_or_as_before() {
    let _h = home();
    let f = paths::mine().join("x");
    files::write(&f, "one").unwrap();
    files::write(&f, "two").unwrap();
    assert_eq!(fs::read_to_string(&f).unwrap(), "two");
    assert_eq!(fs::read_dir(paths::mine()).unwrap().count(), 1);
    files::write(&paths::state(), "{ broken").unwrap();
    assert!(files::state().is_empty());
}

#[test]
fn words_like_a_shell() {
    let w = |t: &str| run::words(t).map(|w| w.join("|"));
    assert_eq!(w(r#"a 'b c' "d \"e" f\ g '' h#i"#).unwrap(), r#"a|b c|d "e|f g||h#i"#);
    assert_eq!(w("  ").unwrap(), "");
    assert_eq!([w("a 'b"), w("a \"b"), w("a \\")], [None, None, None]);
}

#[test]
fn every_question_is_answered() {
    let _h = home();
    let ask = |w: &str, a| crate::ask::ask(w, &a, &mut |_, _| {});
    let s = ask("state", json!([])).unwrap();
    assert_eq!((&s["stage"], &s["set"], &s["picked"]["edges"], &s["trouble"]), (&json!("flatpak"), &json!("roblox"), &json!(0), &json!("")));
    fs::write(paths::config(), "{ broken").unwrap();
    assert_ne!(ask("state", json!([])).unwrap()["trouble"], "");
    assert!(ask("nonsense", json!([])).is_err());
    assert_eq!(crate::ask::answer("running", "[]", &mut |_, _| {}), r#"{"ok":false}"#);
    assert!(crate::ask::answer("running", "[", &mut |_, _| {}).contains("error"));
}
