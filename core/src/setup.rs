//! Getting Roblox: Sober from Flathub, for this user only, so no password is needed. Roblox itself is fetched by Sober when it opens for the
//! first time; what it asks there is for the person to answer.
use std::fs::File;
use std::io::Read;
use std::os::fd::{FromRawFd, OwnedFd};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use regex_lite::Regex;

use crate::run::{self, run_for, which};
use crate::{Bad, Res, bad, files, paths, sober};

const FLATHUB: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";
const STUDIO: &str = "org.vinegarhq.Vinegar";
const HOW: [(&str, &str); 4] = [("arch", "sudo pacman -S flatpak"), ("debian", "sudo apt install flatpak"), ("fedora", "sudo dnf install flatpak"), ("suse", "sudo zypper install flatpak")];

/// told how far it is, from 0 to 1, and what is being done
pub type Tell<'a> = &'a mut dyn FnMut(f64, &str);

/// what is still missing: flatpak, sober, roblox, login, or nothing
pub fn stage() -> &'static str {
    if which("flatpak").is_none() {
        "flatpak"
    } else if !sober::installed() {
        "sober"
    } else if paths::roblox().is_none() {
        "roblox"
    } else if !sober::signed_in() {
        "login"
    } else {
        ""
    }
}

/// the command that brings flatpak here
pub fn how() -> &'static str {
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default().to_lowercase();
    HOW.iter().find(|(k, _)| text.contains(k)).map_or("", |h| h.1)
}

/// how far flatpak is by what it said last: 45% of 2/3 is a little less than half
pub fn part(said: &str) -> Option<f64> {
    static PERCENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d{1,3})%").expect("tested"));
    static STEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d{1,4})/(\d{1,4})").expect("tested"));
    let part = PERCENT.captures_iter(said).last()?[1].parse::<f64>().ok()? / 100.0;
    let step = STEP.captures_iter(said).last().and_then(|m| Some((m[1].parse::<f64>().ok()?, m[2].parse::<f64>().ok()?)));
    let part = step.filter(|(_, of)| *of > 0.0 && *of < 50.0).map_or(part, |(n, of)| (n - 1.0 + part) / of);
    Some(part.clamp(0.0, 1.0))
}

/// flatpak only counts along when it thinks somebody is watching
fn terminal() -> std::io::Result<(File, OwnedFd)> {
    let (mut ours, mut theirs) = (0, 0);
    // SAFETY: both numbers are valid places to write to, the rest may be null
    if unsafe { libc::openpty(&mut ours, &mut theirs, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: openpty just gave us these two, nobody else has them
    unsafe {
        libc::fcntl(ours, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(theirs, libc::F_SETFD, libc::FD_CLOEXEC);
        Ok((File::from_raw_fd(ours), OwnedFd::from_raw_fd(theirs)))
    }
}

pub fn install(app: &str, fresh: bool, tell: Tell) -> Res {
    if which("flatpak").is_none() {
        return bad(format!("flatpak is missing. {}", how()));
    }
    let there = run::run(&["flatpak", "info", app]).0 == 0;
    if there && !fresh {
        return Ok(());
    }
    tell(0.0, "Asking Flathub");
    if !there && run_for(60, &["flatpak", "remote-add", "--user", "--if-not-exists", "flathub", FLATHUB]).0 != 0 {
        return bad("Flathub did not answer. Check the internet connection");
    }
    let words: &[&str] = if there { &["update", "--noninteractive", "-y", app] } else { &["install", "--user", "--noninteractive", "-y", "flathub", app] };
    fetch(words, app, tell)
}

/// lets flatpak work and tells how far it is; afterwards the program has to be there
pub fn fetch(words: &[&str], app: &str, tell: Tell) -> Res {
    if cfg!(test) {
        return if run::run(&[&["flatpak"], words].concat()).0 == 0 { Ok(()) } else { bad("It could not be installed") };
    }
    let (mut ours, theirs) = terminal()?;
    let mut p = Command::new("flatpak").args(words).env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).stderr(theirs.try_clone()?).stdout(theirs).spawn()?;
    static PAINT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[A-Za-z]").expect("tested"));
    let (mut said, mut last, mut b) = (String::new(), String::new(), [0; 4096]);
    while let Ok(n @ 1..) = ours.read(&mut b) {
        said += &String::from_utf8_lossy(&b[..n]);
        let from = said.char_indices().rev().nth(3999).map_or(0, |c| c.0);
        said.drain(..from);
        if let Some(n) = part(&said) {
            tell(n, "Fetching what is needed");
        }
        if let Some(l) = PAINT.replace_all(&said, "").split(['\n', '\r']).map(str::trim).rfind(|l| l.to_lowercase().starts_with("error")) {
            last = l.into();
        }
    }
    if !p.wait()?.success() || run::run(&["flatpak", "info", app]).0 != 0 {
        let why = if last.is_empty() { "It could not be installed" } else { &last };
        return bad(why.replace("error: ", "").chars().take(200).collect::<String>());
    }
    tell(1.0, "Done");
    Ok(())
}

/// Roblox Studio runs in Vinegar, from the makers of Sober
pub fn studio(tell: Tell) -> Res {
    install(STUDIO, false, tell)?;
    run::start(&["flatpak", "run", STUDIO].map(String::from), None).map(|_| ()).map_err(Bad::from)
}

/// lets Sober fetch Roblox anew. The old one is kept aside until the new one is there
pub fn again() -> Res {
    if sober::running() {
        return bad("Close Roblox first");
    }
    if !paths::packages().is_dir() {
        return Ok(());
    }
    let aside = paths::cache().join("roblox-before");
    let _ = std::fs::remove_dir_all(&aside);
    Ok(files::shift(&paths::packages(), &aside)?)
}
