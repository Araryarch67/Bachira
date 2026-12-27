//! Follows the log of Roblox while it runs: which server you are on, and which ones you were on.
use std::fs::File;
use std::io::Read;
use std::net::IpAddr;
use std::path::PathBuf;
use std::process::Child;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use regex_lite::Regex;
use serde_json::{Value, json};

use crate::files::{self, now};
use crate::run::{self, nap};
use crate::{Res, bad, games, hold, logs, paths, prefs, setup, sober, sound, times, versions, web};

/// server, place and address
static JOIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"! Joining game '([0-9a-f-]{36})' place (\d+) at ([0-9.]+)").expect("tested"));
static KIND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)JoinTypeId\S{0,6}(?:%3a|:)11").expect("tested"));
const LEFT: [&str; 2] = ["Time to disconnect replication data:", "leaveUGCGameInternal"];
const MOST: usize = 40;

fn book_file() -> PathBuf {
    paths::mine().join("activity.json")
}

/// the server you are on, if any, and those before it
pub fn book() -> (Option<Value>, Vec<Value>) {
    let d = files::read_dict(&book_file());
    (d.get("now").filter(|n| n.is_object()).cloned(), d.get("before").and_then(Value::as_array).cloned().unwrap_or_default())
}

fn save(now: &Option<Value>, before: &[Value]) -> Res {
    files::write(&book_file(), json!({ "now": now, "before": before }).to_string())
}

#[derive(Debug, PartialEq)]
pub enum Said {
    Nothing,
    Joined,
    Address,
    Left,
}

/// One line in, and perhaps something that happened out.
#[derive(Default)]
pub struct Reader {
    pub now: Option<Value>,
    reserved: bool,
    moved: bool,
}

fn after<'a>(text: &'a str, words: &str) -> Option<&'a str> {
    text.split_once(words).map(|x| x.1)
}

pub fn joins(text: &str) -> bool {
    text.contains("! Joining game '") && JOIN.is_match(text)
}

impl Reader {
    pub fn line(&mut self, text: &str) -> Said {
        if text.contains("doTeleport") {
            self.moved = true;
            self.reserved |= text.contains("ReservedServer") || KIND.is_match(text);
        }
        if joins(text)
            && let Some(m) = JOIN.captures(text)
        {
            let kind = if self.moved && self.reserved { "reserved" } else { "public" };
            self.now = Some(json!({ "server": &m[1], "place": &m[2], "address": &m[3], "at": logs::clock(text).unwrap_or_else(now), "type": kind }));
            (self.moved, self.reserved) = (false, false);
            return Said::Joined;
        }
        let Some(now) = &mut self.now else { return Said::Nothing };
        if after(text, "referral_page:").is_some_and(|r| r.split(',').next().is_some_and(|r| r.contains("RequestPrivateGame"))) {
            now["type"] = json!("private");
        }
        if let Some(a) = after(text, "UDMUX Address = ") {
            now["address"] = a.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().into();
            return Said::Address;
        }
        // Roblox is back in its menu when the place it loaded is number 0
        let menu = text.contains(r#""game_loaded""#) && after(text, r#""place_id":"#).is_some_and(|p| p.trim_start().starts_with(r#""0""#));
        if menu || LEFT.iter().any(|x| text.contains(x)) { Said::Left } else { Said::Nothing }
    }
}

fn public(address: &str) -> bool {
    match address.parse() {
        Ok(IpAddr::V4(a)) => {
            let [x, y, z, _] = a.octets();
            let shared = x == 100 && (64..128).contains(&y);
            let tests = x == 198 && (y == 18 || y == 19) || (x, y, z) == (192, 0, 0);
            !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_documentation() || shared || tests || x == 0 || x >= 224)
        }
        Ok(IpAddr::V6(a)) => a.segments()[0] & 0xe000 == 0x2000 && a.segments()[..2] != [0x2001, 0xdb8],
        Err(_) => false,
    }
}

/// the city of a server; only asked when the person wants it
pub fn place(address: &str) -> String {
    if !prefs::is("place") || !public(address) {
        return String::new();
    }
    let d = web::ask(&format!("https://ipinfo.io/{address}/json"), &[]).unwrap_or_default();
    ["city", "country"].iter().filter_map(|k| d[k].as_str()).filter(|x| !x.is_empty()).map(|x| x.chars().take(40).collect::<String>()).collect::<Vec<_>>().join(", ")
}

fn word<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}

pub fn shown() -> Value {
    let (now, before) = book();
    let dress = |x: &Value| {
        let (g, mut x) = (games::about(word(x, "place")), x.clone());
        x["name"] = g.name.into();
        x["picture"] = g.picture.into();
        if let Some(d) = x.as_object_mut() {
            d.shift_remove("address");
        }
        x
    };
    json!({ "now": now.filter(|_| sober::running()).as_ref().map(dress), "before": before.iter().map(dress).collect::<Vec<_>>(), "times": times::shown(&before) })
}

pub fn forget() -> Res {
    times::forget()?;
    save(&book().0, &[])
}

/// programs that start and stop together with Roblox
pub fn helpers() -> Vec<Value> {
    let all = files::state().remove("helpers");
    all.as_ref().and_then(Value::as_array).into_iter().flatten().filter(|h| !word(h, "run").is_empty()).cloned().collect()
}

/// at: which one to change, -1 for a new one; an empty command takes it away
pub fn helper(at: i64, name: &str, command: &str, close: bool, on: bool) -> Res {
    let (mut all, command) = (helpers(), command.trim());
    let at = usize::try_from(at).ok().filter(|i| *i < all.len());
    if command.is_empty() {
        at.map(|i| all.remove(i));
        return files::keep("helpers", all);
    }
    let Some(words) = run::words(command).filter(|w| !w.is_empty()) else { return bad("This command has a quote that does not end") };
    let name = if name.trim().is_empty() { &words[0] } else { name.trim() };
    let new = json!({ "name": name.chars().take(60).collect::<String>(), "run": command.chars().take(1000).collect::<String>(), "close": close, "on": on });
    match at {
        Some(i) => all[i] = new,
        None => all.push(new),
    }
    files::keep("helpers", all)
}

fn tell(title: &str, text: &str) {
    run::run(&["notify-send", "-a", "Bachira", "-i", &paths::root().join("data/bachira.svg").to_string_lossy(), title, text]);
}

fn joined(now: &mut Value) {
    let city = place(word(now, "address"));
    if prefs::is("tell") {
        let kind = match word(now, "type") {
            "private" => "Private server",
            "reserved" => "Reserved server",
            _ => "Public server",
        };
        tell(&games::about(word(now, "place")).name, &if city.is_empty() { kind.into() } else { format!("{kind} in {city}") });
    }
    now["where"] = city.into();
}

/// the newest log, line by line as it grows
struct Log {
    since: SystemTime,
    name: Option<PathBuf>,
    file: Option<File>,
    half: Vec<u8>,
}

impl Log {
    fn lines(&mut self) -> Vec<String> {
        if let Ok(real) = paths::logs().join("latest.log").canonicalize()
            && self.name.as_ref() != Some(&real)
            && real.metadata().and_then(|m| m.modified()).is_ok_and(|t| t > self.since)
        {
            self.file = File::open(&real).ok();
            self.name = Some(real);
            self.half.clear();
        }
        let Some(f) = &mut self.file else { return Vec::new() };
        let _ = f.read_to_end(&mut self.half);
        let Some(end) = self.half.iter().rposition(|b| *b == b'\n') else { return Vec::new() };
        let whole: Vec<u8> = self.half.drain(..=end).collect();
        self.half.shrink_to(1 << 16);
        whole.split(|b| *b == b'\n').map(|l| String::from_utf8_lossy(l).into_owned()).collect()
    }
}

/// writes down that the server was left
fn leave(now: &mut Option<Value>, before: &mut Vec<Value>) -> Res {
    if let Some(mut x) = now.take() {
        x["left"] = files::now().into();
        times::add(&x, before)?;
        before.insert(0, x);
        before.truncate(MOST);
        save(now, before)?;
    }
    Ok(())
}

/// runs from the start of Roblox to its end
pub fn watch() -> Res {
    let until = now() + 60;
    while !sober::running() {
        if now() > until {
            return Ok(());
        }
        nap(0.5);
    }
    let mut started: Vec<(bool, Child)> = Vec::new();
    for h in helpers().iter().filter(|h| h["on"] == true) {
        match run::words(word(h, "run")).filter(|w| !w.is_empty()).and_then(|w| run::start(&w, None).ok()) {
            Some(p) => started.push((h["close"] == true, p)),
            None => tell(word(h, "name"), "This program could not be started"),
        }
    }
    let held = hold::hold();
    let mut mixer = sound::Mixer::default();
    let (mut reader, mut before) = (Reader::default(), book().1);
    let mut log = Log { since: SystemTime::now() - Duration::from_secs(60), name: None, file: None, half: Vec::new() };
    save(&None, &before)?;
    let mut checked = 0;
    loop {
        for line in log.lines() {
            if joins(&line) {
                leave(&mut reader.now, &mut before)?; // from one server straight to the next
            }
            match reader.line(&line) {
                Said::Joined => {
                    reader.now.iter_mut().for_each(joined);
                    save(&reader.now, &before)?;
                }
                Said::Address => save(&reader.now, &before)?,
                Said::Left => leave(&mut reader.now, &mut before)?,
                Said::Nothing => {}
            }
        }
        mixer.tick();
        if now() - checked > 4 {
            checked = now();
            if !sober::running() {
                break;
            }
        }
        if cfg!(test) {
            checked = 0;
        }
        nap(0.7);
    }
    leave(&mut reader.now, &mut before)?;
    for (close, p) in &mut started {
        if *close && matches!(p.try_wait(), Ok(None)) {
            // SAFETY: our own child, which has not been waited for yet, so the number is still its own
            unsafe { libc::kill(p.id() as i32, libc::SIGTERM) };
        }
    }
    drop(held);
    if prefs::is("fresh") && !versions::held() {
        let _ = setup::install(paths::APP, true, &mut |_, _| {}); // Sober is brought up to date once the game is over, never before it
    }
    Ok(())
}
