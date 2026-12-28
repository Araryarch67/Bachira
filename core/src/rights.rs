//! What AI programs may do with the game that is open in Studio. Roblox keeps this for every game, and Studio tells it and changes it by the
//! same MCP server the programs use. Without this, one finds out only when a program is refused in the middle of its work.
//! A change is agreed to by the person at the window, and never by a program: see `ask` in main.rs.
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::{Bad, Res, VERSION, bad, studio};

/// those that come up when making a game, of nearly two hundred. The rest is in Studio
const RIGHTS: [(&str, &str, &str, &[&str]); 6] = [
    ("upload", "Upload", "Images, models and sounds, to your account", &["open-cloud:asset:write"]),
    ("publish", "Publish the game", "Players get what it made", &["open-cloud:universe-places:write"]),
    ("game", "Change the game's page", "Its name, description and settings", &["open-cloud:universe:write"]),
    ("sell", "Passes and products", "Make them, and change what they cost", &["open-cloud:game-pass:write", "open-cloud:developer-product:write"]),
    ("badges", "Badges", "Make and change them", &["open-cloud:badge:write"]),
    ("saved", "Change saved data", "What the game remembers of its players", &["open-cloud:universe-datastores.objects:create", "open-cloud:universe-datastores.objects:update"]),
];

const SILENT: &str = "Studio does not answer. Turn on its MCP server first: Assistant, Assistant Settings, MCP Servers, Enable Studio as MCP server";

/// one talk with the MCP server of Studio
pub struct Talk {
    pub lines: Receiver<String>,
    /// taken away at the end, which is how the server hears that it is over
    pub to: Option<Box<dyn Write>>,
    pub server: Option<Child>,
    pub number: u64,
    pub patience: Duration,
}

impl Talk {
    fn open() -> Res<Self> {
        let mut p = studio::connect(Stdio::piped())?;
        let (Some(to), Some(from)) = (p.stdin.take(), p.stdout.take()) else { return bad("That did not work") };
        let (tell, lines) = channel();
        std::thread::spawn(move || BufReader::new(from).lines().map_while(Result::ok).try_for_each(|l| tell.send(l)));
        Ok(Self { lines, to: Some(Box::new(to)), server: Some(p), number: 0, patience: Duration::from_secs(20) })
    }

    fn send(&mut self, d: &Value) -> Res {
        let Some(to) = &mut self.to else { return bad(SILENT) };
        writeln!(to, "{d}")?;
        Ok(to.flush()?)
    }

    /// `agreed`: a person said yes to just this, so the question Studio asks back is answered with it. Otherwise the answer is no
    fn ask(&mut self, method: &str, params: Value, agreed: bool) -> Res<Value> {
        self.number += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": self.number, "method": method, "params": params }))?;
        let until = Instant::now() + self.patience;
        while let Ok(line) = self.lines.recv_timeout(until.saturating_duration_since(Instant::now())) {
            let Ok(d) = serde_json::from_str::<Value>(&line) else { continue };
            if d["method"] == "elicitation/create" {
                let answer = if agreed { json!({ "action": "accept", "content": {} }) } else { json!({ "action": "decline" }) };
                self.send(&json!({ "jsonrpc": "2.0", "id": d["id"], "result": answer }))?;
            } else if d.get("method").is_none() && d["id"] == self.number {
                return d.get("result").cloned().ok_or_else(|| Bad(d["error"]["message"].as_str().unwrap_or(SILENT).into()));
            }
        }
        bad(SILENT)
    }

    /// what a tool says, as text
    fn tool(&mut self, name: &str, args: Value, agreed: bool) -> Res<String> {
        let d = self.ask("tools/call", json!({ "name": name, "arguments": args }), agreed)?;
        Ok(d["content"][0]["text"].as_str().unwrap_or_default().into())
    }

    /// says hello, and waits until Studio has found the server: which Studio, and what it calls its place
    pub fn start(&mut self) -> Res<(String, String)> {
        let me = json!({ "protocolVersion": "2025-06-18", "capabilities": { "elicitation": { "form": {} } }, "clientInfo": { "name": "Bachira", "version": VERSION } });
        self.ask("initialize", me, false)?;
        self.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        let until = Instant::now() + self.patience / 2;
        loop {
            let d: Value = serde_json::from_str(&self.tool("list_roblox_studios", json!({}), false)?).unwrap_or_default();
            let text = |key: &str| d["studios"][0][key].as_str().map(String::from);
            if let Some(id) = text("id") {
                // at its start page, or still opening one
                return text("name").map(|name| (id, name)).ok_or_else(|| Bad("No place is open in Studio yet. Open one, then look again".into()));
            }
            if Instant::now() > until {
                return bad(SILENT);
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    pub fn shown(&mut self, id: &str, name: &str) -> Res<Value> {
        let text = self.tool("get_permissions", json!({ "studio_id": id }), false)?;
        let d: Value = serde_json::from_str(&text).unwrap_or_default();
        if d["error"] == "PLACE_NOT_PUBLISHED" {
            return Ok(json!({ "name": name, "published": false, "rights": [], "folders": [] }));
        }
        let e = &d["experience"];
        let Some(all) = e["permissions"].as_array() else { return bad(d["message"].as_str().unwrap_or("Studio did not tell what is allowed")) };
        let allowed = |key: &str| all.iter().find(|p| p["key"] == key).map(|p| p["allowed"] == true);
        // one that Roblox has no longer is left out
        let rights = RIGHTS.iter().filter_map(|(id, name, note, keys)| {
            let on = keys.iter().map(|k| allowed(k)).collect::<Option<Vec<_>>>()?.into_iter().all(|on| on);
            Some(json!({ "id": id, "name": name, "note": note, "on": on }))
        });
        Ok(json!({
            "name": e["name"].as_str().unwrap_or(name), "published": true, "rights": rights.collect::<Vec<_>>(),
            "folders": d["upload_directories"].as_array().cloned().unwrap_or_default(), "asks": d["requests_enabled"] != false,
        }))
    }

    /// a person agreed to this. Tells what is allowed afterwards
    pub fn allow(&mut self, id: &str, name: &str, right: &str, on: bool) -> Res<Value> {
        let Some(r) = RIGHTS.iter().find(|r| r.0 == right) else { return bad("There is no such permission") };
        let changes: Vec<_> = r.3.iter().map(|k| json!({ "permission": k, "allowed": on })).collect();
        let said = self.tool("request_permission_change", json!({ "studio_id": id, "changes": changes, "reason": "Chosen in Bachira." }), true)?;
        let now = self.shown(id, name)?;
        // what counts is what Roblox says now
        if now["rights"].as_array().is_some_and(|l| l.iter().any(|x| x["id"] == right && x["on"] == on)) { Ok(now) } else { bad(format!("Studio did not change it. {said}")) }
    }
}

/// the server goes by itself once nobody talks to it any more. One that hangs is not left behind
impl Drop for Talk {
    fn drop(&mut self) {
        self.to = None;
        let Some(mut p) = self.server.take() else { return };
        std::thread::spawn(move || {
            for _ in 0..30 {
                if !matches!(p.try_wait(), Ok(None)) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = p.kill();
            let _ = p.wait();
        });
    }
}

pub fn shown() -> Res<Value> {
    let mut t = Talk::open()?;
    let (id, name) = t.start()?;
    t.shown(&id, &name)
}

pub fn allow(right: &str, on: bool) -> Res<Value> {
    let mut t = Talk::open()?;
    let (id, name) = t.start()?;
    t.allow(&id, &name, right, on)
}
