use super::*;
use crate::harness;

fn on(id: &str) -> Option<bool> {
    harness::shown().iter().find(|h| h["id"] == id).map(|h| h["on"] == true)
}

#[test]
fn only_those_that_are_here() {
    let _h = home();
    assert!(harness::shown().is_empty());
    files::write(&paths::home().join(".cursor/mcp.json"), "").unwrap();
    files::write(&paths::home().join(".gemini/config/mcp_config.json"), "").unwrap();
    assert_eq!((on("cursor"), on("antigravity"), on("gemini"), on("claude")), (Some(false), Some(false), None, None));
    run::THERE.set(true);
    assert_eq!(harness::shown().len(), 11);
    assert!(harness::tie("nothing", true).is_err());
}

#[test]
fn claude_code_by_its_command() {
    let _h = home();
    let said = programs(|_| (0, String::new()));
    assert!(harness::tie("claude", true).is_err() && said.borrow().is_empty());
    run::THERE.set(true);
    harness::tie("claude", true).unwrap();
    assert!(said.borrow()[0].starts_with("/usr/bin/claude mcp add --scope user roblox-studio -- ") && said.borrow()[0].ends_with("bachira mcp"));
    files::write(&paths::home().join(".claude.json"), r#"{"mcpServers": {"roblox-studio": {}}}"#).unwrap();
    assert_eq!(on("claude"), Some(true));
    harness::tie("claude", false).unwrap();
    assert_eq!(said.borrow().last().unwrap(), "/usr/bin/claude mcp remove --scope user roblox-studio");
}

/// everything else in the files stays, and each gets it in its own way
#[test]
fn into_the_file_and_out_again() {
    let _h = home();
    let (home, set) = (paths::home(), paths::settings());
    let read = |f: &PathBuf| serde_json::from_str::<serde_json::Value>(&fs::read_to_string(f).unwrap()).unwrap();
    let json = [
        ("claude-desktop", set.join("Claude/claude_desktop_config.json"), "/mcpServers"),
        ("gemini", home.join(".gemini/settings.json"), "/mcpServers"),
        ("antigravity", home.join(".gemini/config/mcp_config.json"), "/mcpServers"),
        ("cursor", home.join(".cursor/mcp.json"), "/mcpServers"),
        ("windsurf", home.join(".codeium/windsurf/mcp_config.json"), "/mcpServers"),
        ("copilot", home.join(".copilot/mcp-config.json"), "/mcpServers"),
        ("qwen", home.join(".qwen/settings.json"), "/mcpServers"),
        ("vscode", set.join("Code/User/mcp.json"), "/servers"),
        ("opencode", set.join("opencode/opencode.json"), "/mcp"),
    ];
    for (id, f, at) in &json {
        harness::tie(id, true).unwrap(); // also where there is no file yet
        assert_eq!(on(id), Some(true), "{id}");
        let e = read(f).pointer(at).unwrap()["roblox-studio"].clone();
        let words = if *id == "opencode" { e["command"].clone() } else { json!([e["command"], e["args"][0]]) };
        assert!(words[0].as_str().unwrap().ends_with("bachira") && words[1] == "mcp", "{id}");
        let before = json!({ "z": 1, &at[1..]: { "other": { "command": "x" } }, "a": [2] });
        fs::write(f, before.to_string()).unwrap();
        harness::tie(id, true).unwrap();
        harness::tie(id, false).unwrap();
        assert_eq!(read(f).to_string(), before.to_string(), "{id}");
        fs::write(f, "{ // a note\n }").unwrap();
        assert!(harness::tie(id, true).is_err());
        assert_eq!(fs::read_to_string(f).unwrap(), "{ // a note\n }");
    }

    let f = home.join(".codex/config.toml");
    let before = "# mine\nmodel = \"x\"\n\n[mcp_servers.other]\ncommand = \"y\"\n";
    files::write(&f, before).unwrap();
    harness::tie("codex", true).unwrap();
    let text = fs::read_to_string(&f).unwrap();
    assert!(text.starts_with(before) && text.contains("[mcp_servers.roblox-studio]\ncommand = ") && text.ends_with("args = [\"mcp\"]\n"));
    assert_eq!(on("codex"), Some(true));
    harness::tie("codex", false).unwrap();
    assert_eq!(fs::read_to_string(&f).unwrap(), before);
}

#[test]
fn a_link_stays_a_link() {
    let _h = home();
    let (f, real) = (paths::home().join(".cursor/mcp.json"), paths::home().join("dotfiles/mcp.json"));
    files::write(&real, "{}").unwrap();
    fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&real, &f).unwrap();
    harness::tie("cursor", true).unwrap();
    assert!(f.is_symlink() && fs::read_to_string(&real).unwrap().contains("roblox-studio"));
}

#[test]
fn both_ways_of_opencode() {
    let _h = home();
    let f = paths::settings().join("opencode/opencode.json");
    let before = json!({ "mcp": { "servers": { "other": { "type": "local", "command": ["x"] } } } });
    files::write(&f, before.to_string()).unwrap();
    let read = || serde_json::from_str::<serde_json::Value>(&fs::read_to_string(&f).unwrap()).unwrap();
    harness::tie("opencode", true).unwrap();
    assert_eq!((read()["mcp"]["servers"]["roblox-studio"]["command"][1].clone(), on("opencode")), (json!("mcp"), Some(true)));
    harness::tie("opencode", false).unwrap();
    assert_eq!((read(), on("opencode")), (before, Some(false)));
}
