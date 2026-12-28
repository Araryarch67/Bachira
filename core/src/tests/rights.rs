use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::time::Duration;

use super::*;
use crate::rights::Talk;

#[derive(Clone, Default)]
struct Said(Rc<RefCell<Vec<u8>>>);
impl Write for Said {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// a Studio that has these answers ready, one for each number
fn talk(answers: &[serde_json::Value]) -> (Talk, Said) {
    let (tell, lines) = channel();
    for a in answers {
        tell.send(a.to_string()).unwrap();
    }
    let said = Said::default();
    (Talk { lines, to: Some(Box::new(said.clone())), server: None, number: 0, patience: Duration::from_millis(50) }, said)
}

fn text(id: u32, d: serde_json::Value) -> serde_json::Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": { "content": [{ "type": "text", "text": d.to_string() }] } })
}

fn rights(id: u32, upload: bool, pass: bool) -> serde_json::Value {
    let p = |key: &str, on: bool| json!({ "key": key, "allowed": on });
    let all = [p("open-cloud:asset:write", upload), p("open-cloud:game-pass:write", pass), p("open-cloud:developer-product:write", true)];
    text(id, json!({ "experience": { "name": "Entropi", "permissions": all }, "requests_enabled": true, "upload_directories": [] }))
}

fn question() -> serde_json::Value {
    json!({ "jsonrpc": "2.0", "id": 0, "method": "elicitation/create", "params": { "message": "?" } })
}

#[test]
fn what_ai_may_do() {
    let (mut t, _) = talk(&[json!({ "id": 1, "result": {} }), text(2, json!({ "studios": [] })), text(3, json!({ "studios": [{ "id": "a", "name": "Place1" }] }))]);
    t.patience = Duration::from_secs(5);
    assert_eq!(t.start().unwrap(), ("a".into(), "Place1".into())); // it was too early once
    let (mut t, _) = talk(&[json!({ "id": 1, "result": {} }), text(2, json!({ "studios": [{ "id": "a", "name": null }] }))]);
    assert!(t.start().unwrap_err().0.starts_with("No place is open"));
    let (mut t, _) = talk(&[text(1, json!({ "error": "PLACE_NOT_PUBLISHED", "message": "x" })), rights(2, true, false)]);
    assert_eq!(t.shown("a", "Place1").unwrap()["published"], false);
    let d = t.shown("a", "Place1").unwrap();
    let on: Vec<_> = d["rights"].as_array().unwrap().iter().map(|r| (r["id"].as_str().unwrap(), r["on"] == true)).collect();
    assert_eq!((d["name"].as_str(), on), (Some("Entropi"), vec![("upload", true), ("sell", false)])); // both keys, and only those there are
    assert!(t.shown("a", "").is_err());
}

#[test]
fn yes_only_to_what_was_chosen() {
    let (mut t, said) = talk(&[question(), text(1, json!("ok")), rights(2, true, false)]);
    assert!(t.allow("a", "", "nothing", true).is_err() && said.0.borrow().is_empty());
    assert_eq!(t.allow("a", "", "upload", true).unwrap()["rights"][0]["on"], true);
    let all = String::from_utf8(said.0.borrow().clone()).unwrap();
    assert!(all.contains(r#""action":"accept""#) && all.contains(r#"{"permission":"open-cloud:asset:write","allowed":true}"#), "{all}");

    let (mut t, said) = talk(&[question(), rights(1, true, false)]);
    t.shown("a", "").unwrap(); // nobody chose anything here
    assert!(String::from_utf8(said.0.borrow().clone()).unwrap().contains(r#""action":"decline""#));

    let (mut t, _) = talk(&[text(1, json!("no")), rights(2, false, false)]);
    assert!(t.allow("a", "", "upload", true).is_err());
}
