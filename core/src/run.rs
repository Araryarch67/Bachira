//! Other programs: asking one something, and starting one that lives on.
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::graphics::EGL;

#[cfg(test)]
pub type Hook = Box<dyn FnMut(&[&str]) -> (i32, String)>;
#[cfg(test)]
thread_local! {
    pub static HOOK: std::cell::RefCell<Option<Hook>> = const { std::cell::RefCell::new(None) };
    pub static THERE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// how it ended and what it said; 127 when it could not be started or took too long
pub fn run(a: &[&str]) -> (i32, String) {
    run_for(20, a)
}

pub fn run_for(seconds: u64, a: &[&str]) -> (i32, String) {
    #[cfg(test)]
    return {
        let _ = seconds;
        HOOK.with(|h| h.borrow_mut().as_mut().map_or((127, String::new()), |f| f(a)))
    };
    #[cfg(not(test))]
    ask(seconds, a).unwrap_or((127, String::new()))
}

#[cfg_attr(test, allow(dead_code))]
fn ask(seconds: u64, a: &[&str]) -> Option<(i32, String)> {
    let mut p = Command::new(a[0]).args(&a[1..]).env_remove(EGL).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = p.stdout.take()?;
    let (tell, hear) = mpsc::channel();
    std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = out.read_to_end(&mut b);
        let _ = tell.send(b);
    });
    let Ok(b) = hear.recv_timeout(Duration::from_secs(seconds)) else {
        let _ = p.kill();
        let _ = p.wait();
        return None;
    };
    Some((p.wait().ok()?.code().unwrap_or(-1), String::from_utf8_lossy(&b).into_owned()))
}

pub fn which(name: &str) -> Option<PathBuf> {
    #[cfg(test)]
    return THERE.get().then(|| Path::new("/usr/bin").join(name));
    #[cfg(not(test))]
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| executable(p))
}

#[cfg_attr(test, allow(dead_code))]
fn executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// starts a program in a session of its own, so that it stays when Bachira is closed
pub fn start(a: &[String], log: Option<&Path>) -> std::io::Result<Child> {
    let file = std::fs::File::create(log.unwrap_or(Path::new("/dev/null")))?;
    let mut c = Command::new(&a[0]);
    c.args(&a[1..]).env_remove(EGL).stdin(Stdio::null()).stderr(file.try_clone()?).stdout(file);
    // SAFETY: setsid is safe to call between fork and exec
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    c.spawn()
}

/// two things at once; in tests one after the other, because their programs are only played in one thread
pub fn both<A: Send, B: Send>(a: impl FnOnce() -> A + Send, b: impl FnOnce() -> B) -> (A, B) {
    if cfg!(test) {
        return (a(), b());
    }
    std::thread::scope(|s| {
        let a = s.spawn(a);
        let b = b();
        (a.join().unwrap_or_else(|e| std::panic::resume_unwind(e)), b)
    })
}

pub fn nap(seconds: f64) {
    if !cfg!(test) {
        std::thread::sleep(Duration::from_secs_f64(seconds));
    }
}

/// cuts a command into words as a shell would; nothing when a quote does not end
pub fn words(text: &str) -> Option<Vec<String>> {
    let (mut out, mut word, mut quote) = (Vec::new(), None::<String>, None::<char>);
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some('"'), '\\') => {
                let n = chars.next()?;
                let w = word.get_or_insert_default();
                if !matches!(n, '"' | '\\') {
                    w.push('\\');
                }
                w.push(n);
            }
            (Some(_), c) => word.get_or_insert_default().push(c),
            (None, '\'' | '"') => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            (None, '\\') => word.get_or_insert_default().push(chars.next()?),
            (None, c) if c.is_ascii_whitespace() => out.extend(word.take()),
            (None, c) => word.get_or_insert_default().push(c),
        }
    }
    out.extend(word);
    quote.is_none().then_some(out)
}
