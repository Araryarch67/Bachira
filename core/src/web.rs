//! Asking others. Nothing here knows who you are: no login, no cookie.
use std::time::Duration;

use serde_json::Value;

use crate::{Bad, Res, bad, files};

#[cfg(test)]
thread_local!(pub static ANSWER: std::cell::RefCell<Option<Value>> = const { std::cell::RefCell::new(None) });
#[cfg(test)]
thread_local!(pub static ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

const NOBODY: &str = "No answer. Check the internet connection";

pub fn fetch(url: &str, query: &[(&str, &str)], seconds: u64, most: u64) -> Res<Vec<u8>> {
    if cfg!(test) {
        return Ok(b"something else".into());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(seconds))).https_only(true).build().into();
    let q = agent.get(url).query_pairs(query.iter().copied()).header("User-Agent", "Mozilla/5.0 Bachira").header("Accept", "application/json, */*");
    match q.call() {
        Ok(mut r) => match files::read_some(r.body_mut().as_reader(), most) {
            Ok(Some(b)) => Ok(b),
            Ok(None) => bad("The answer was too long"),
            Err(_) => bad(NOBODY),
        },
        Err(ureq::Error::StatusCode(429)) => bad("Roblox wants a short break. Try again in a minute"),
        Err(ureq::Error::StatusCode(n)) => bad(format!("The answer was only the number {n}")),
        Err(_) => bad(NOBODY),
    }
}

pub fn ask(url: &str, query: &[(&str, &str)]) -> Res<Value> {
    #[cfg(test)]
    return {
        let _ = (url, query);
        ASKED.set(ASKED.get() + 1);
        ANSWER.with(|a| a.borrow().clone()).ok_or(Bad(NOBODY.into()))
    };
    #[cfg(not(test))]
    serde_json::from_slice(&fetch(url, query, 15, 8_000_000)?).map_err(|_| Bad("The answer was unreadable".into()))
}
