//! Programs in which an AI works, and how each of them is told about Studio. Every one keeps its MCP servers in a file of its own, in its own
//! way; what else stands in there is left as it is. They all start `bachira mcp`, which finds Studio anew each time.
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde_json::{Value, json};
use toml_edit::{Array, DocumentMut, Item, Table, value};

use crate::files::{self, Dict};
use crate::run::{run_for, which};
use crate::{Bad, Res, bad, paths};

/// what Studio is called in all of them
const NAME: &str = "roblox-studio";

enum How {
    /// by the command it has for this, because its file is also written by itself all the time
    Claude,
    Toml,
    /// JSON: under this word, with these beside the command
    Json(&'static str, &'static [(&'static str, &'static str)]),
    /// JSON, with the command and its words in one list
    List,
}

struct Harness {
    id: &'static str,
    name: &'static str,
    /// it is here when one of these can be started, or its file is there
    commands: &'static [&'static str],
    file: PathBuf,
    how: How,
}

fn all() -> [Harness; 11] {
    let (home, set) = (paths::home(), paths::settings());
    let h = |id, name, commands, file, how| Harness { id, name, commands, file, how };
    const SAME: How = How::Json("mcpServers", &[]);
    let open = set.join("opencode");
    let open = if open.join("opencode.jsonc").exists() { open.join("opencode.jsonc") } else { open.join("opencode.json") };
    [
        h("claude", "Claude Code", &["claude"], home.join(".claude.json"), How::Claude),
        h("claude-desktop", "Claude Desktop", &["claude-desktop"], set.join("Claude/claude_desktop_config.json"), SAME),
        h("codex", "Codex", &["codex"], home.join(".codex/config.toml"), How::Toml),
        h("gemini", "Gemini CLI", &["gemini"], home.join(".gemini/settings.json"), SAME),
        h("antigravity", "Antigravity", &["antigravity"], home.join(".gemini/config/mcp_config.json"), SAME),
        h("opencode", "opencode", &["opencode"], open, How::List),
        h("cursor", "Cursor", &["cursor", "cursor-agent"], home.join(".cursor/mcp.json"), SAME),
        h("vscode", "VS Code", &["code"], set.join("Code/User/mcp.json"), How::Json("servers", &[("type", "stdio")])),
        h("windsurf", "Windsurf", &["windsurf"], home.join(".codeium/windsurf/mcp_config.json"), SAME),
        h("copilot", "Copilot CLI", &["copilot"], home.join(".copilot/mcp-config.json"), How::Json("mcpServers", &[("type", "local")])),
        h("qwen", "Qwen Code", &["qwen"], home.join(".qwen/settings.json"), SAME),
    ]
}

fn ours() -> String {
    paths::program().to_string_lossy().into_owned()
}

/// a window started from the menu does not always know the folder where some of them put themselves
fn found(command: &str) -> Option<String> {
    let own = paths::home().join(".local/bin").join(command);
    which(command).or_else(|| own.is_file().then_some(own)).map(|p| p.to_string_lossy().into_owned())
}

impl Harness {
    fn there(&self) -> bool {
        self.commands.iter().any(|c| found(c).is_some()) || !matches!(self.how, How::Claude) && self.file.is_file()
    }

    /// nothing when there is no file yet
    fn text(&self) -> Res<String> {
        match fs::read_to_string(&self.file) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
            t => Ok(t?),
        }
    }

    fn odd<T>(&self) -> Res<T> {
        bad(format!("The settings of {} have notes in them or are not as expected, so Bachira leaves them alone. Press Copy and put it there yourself", self.name))
    }

    fn json(&self) -> Res<Dict> {
        let text = self.text()?;
        if text.trim().is_empty() {
            return Ok(Dict::new());
        }
        match serde_json::from_str(&text) {
            Ok(Value::Object(d)) => Ok(d),
            _ => self.odd(),
        }
    }

    fn toml(&self) -> Res<DocumentMut> {
        self.text()?.parse().or_else(|_| self.odd())
    }

    fn word(&self) -> &'static str {
        match self.how {
            How::Json(word, _) => word,
            How::List => "mcp",
            How::Toml => "mcp_servers",
            How::Claude => "mcpServers",
        }
    }

    fn on(&self) -> bool {
        match self.how {
            How::Toml => self.toml().is_ok_and(|d| d.get(self.word()).and_then(|s| s.get(NAME)).is_some()),
            _ => self.json().is_ok_and(|d| d.get(self.word()).is_some_and(|s| s.get(NAME).is_some() || matches!(self.how, How::List) && s["servers"].get(NAME).is_some())),
        }
    }

    fn entry(&self) -> Value {
        match self.how {
            How::List => json!({ "type": "local", "command": [ours(), "mcp"], "enabled": true }),
            How::Json(_, beside) => {
                let mut d: Dict = beside.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
                d.insert("command".into(), ours().into());
                d.insert("args".into(), json!(["mcp"]));
                if self.id == "copilot" {
                    d.insert("tools".into(), json!(["*"]));
                }
                d.into()
            }
            _ => json!({ "command": ours(), "args": ["mcp"] }),
        }
    }

    /// a file that is only a link to another place stays one
    fn write(&self, text: String) -> Res {
        files::write(&fs::canonicalize(&self.file).unwrap_or_else(|_| self.file.clone()), text)
    }

    fn tie(&self, on: bool) -> Res {
        match self.how {
            How::Claude => self.by_command(on),
            How::Toml => {
                let mut d = self.toml()?;
                let mut parent = Table::new();
                parent.set_implicit(true);
                let Some(servers) = d.entry(self.word()).or_insert(Item::Table(parent)).as_table_like_mut() else { return self.odd() };
                if on {
                    let mut t = Table::new();
                    t.insert("command", value(ours()));
                    t.insert("args", value(Array::from_iter(["mcp"])));
                    servers.insert(NAME, Item::Table(t));
                } else {
                    servers.remove(NAME);
                }
                self.write(d.to_string())
            }
            _ => {
                let mut d = self.json()?;
                let Some(servers) = d.entry(self.word()).or_insert(json!({})).as_object_mut() else { return self.odd() };
                // opencode 2 has them one step deeper, and still reads the way of the first one, which knows only that
                if matches!(self.how, How::List)
                    && let Some(deeper) = servers.get_mut("servers").and_then(Value::as_object_mut)
                {
                    deeper.shift_remove(NAME);
                    if on {
                        deeper.insert(NAME.into(), json!({ "type": "local", "command": [ours(), "mcp"] }));
                    }
                } else if on {
                    servers.insert(NAME.into(), self.entry());
                } else {
                    servers.shift_remove(NAME);
                    if servers.is_empty() {
                        d.shift_remove(self.word());
                    }
                }
                self.write(files::pretty(&d) + "\n")
            }
        }
    }

    fn by_command(&self, on: bool) -> Res {
        let Some(program) = found(self.commands[0]) else { return bad(format!("{} is not installed", self.name)) };
        let no = || Bad(format!("{} did not take the change", self.name));
        if self.on() && run_for(30, &[&program, "mcp", "remove", "--scope", "user", NAME]).0 != 0 {
            return Err(no());
        }
        if on && run_for(30, &[&program, "mcp", "add", "--scope", "user", NAME, "--", &ours(), "mcp"]).0 != 0 {
            return Err(no());
        }
        Ok(())
    }
}

/// adds Studio to one of them, or takes it out again
pub fn tie(id: &str, on: bool) -> Res {
    match all().iter().find(|h| h.id == id) {
        Some(h) => h.tie(on),
        None => bad("There is no such program"),
    }
}

/// those that are on this computer
pub fn shown() -> Vec<Value> {
    all().iter().filter(|h| h.there()).map(|h| json!({ "id": h.id, "name": h.name, "on": h.on() })).collect()
}

/// for all others: the way most of them write it
pub fn words() -> String {
    files::pretty(&Dict::from_iter([("mcpServers".into(), json!({ NAME: { "command": ours(), "args": ["mcp"] } }))]))
}
