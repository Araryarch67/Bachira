//! Reading and writing, all or nothing.
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use crate::{Res, paths};

pub type Dict = Map<String, Value>;

/// the old file stays until the new one is complete
pub fn write(path: &Path, data: impl AsRef<[u8]>) -> Res {
    static NUMBER: AtomicU32 = AtomicU32::new(0);
    let folder = path.parent().unwrap_or(Path::new("/"));
    fs::create_dir_all(folder)?;
    let new = folder.join(format!(".{}.{}-{}", path.file_name().unwrap_or_default().to_string_lossy(), std::process::id(), NUMBER.fetch_add(1, Ordering::Relaxed)));
    let mode = fs::metadata(path).map_or(0o644, |m| m.permissions().mode() & 0o777);
    let done = (|| {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
        f.write_all(data.as_ref())?;
        f.set_permissions(fs::Permissions::from_mode(mode))?;
        fs::rename(&new, path)
    })();
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    Ok(done?)
}

pub fn read_dict(path: &Path) -> Dict {
    match fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        Some(Value::Object(d)) => d,
        _ => Dict::new(),
    }
}

pub fn pretty(d: &Dict) -> String {
    serde_json::to_string_pretty(d).unwrap_or_default()
}

pub fn state() -> Dict {
    read_dict(&paths::state())
}

/// one part of what Bachira remembers
pub fn part(name: &str) -> Dict {
    match state().remove(name) {
        Some(Value::Object(d)) => d,
        _ => Dict::new(),
    }
}

pub fn keep(name: &str, value: impl Into<Value>) -> Res {
    let mut d = state();
    d.insert(name.into(), value.into());
    write(&paths::state(), pretty(&d))
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// the clock on the wall
fn clock(at: i64) -> libc::tm {
    // SAFETY: a tm is only numbers and an empty one is valid; localtime_r fills it
    unsafe {
        let (at, mut t) = (at as libc::time_t, std::mem::zeroed::<libc::tm>());
        libc::localtime_r(&at, &mut t);
        t
    }
}

/// the time here, as 20261231-235959
pub fn stamp() -> String {
    let t = clock(now());
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec)
}

/// the day something was on, as 2026-12-31, and when that day ended
pub fn day(at: i64) -> (String, i64) {
    let mut t = clock(at);
    let name = format!("{:04}-{:02}-{:02}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday);
    (t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec, t.tm_isdst) = (t.tm_mday + 1, 0, 0, 0, -1);
    // SAFETY: t is a complete time, and mktime puts a day too many into the next month
    (name, unsafe { libc::mktime(&mut t) })
}

/// also from one disk to another
pub fn shift(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(p) = to.parent() {
        fs::create_dir_all(p)?;
    }
    match fs::rename(from, to) {
        Err(e) if e.kind() == ErrorKind::CrossesDevices => {
            if from.is_dir() {
                fs::create_dir_all(to)?;
                for e in fs::read_dir(from)? {
                    let e = e?;
                    shift(&e.path(), &to.join(e.file_name()))?;
                }
                fs::remove_dir(from)
            } else {
                fs::copy(from, to)?;
                fs::remove_file(from)
            }
        }
        r => r,
    }
}

/// every file below a folder, as paths inside of it
pub fn below(folder: &Path) -> Vec<PathBuf> {
    fn go(base: &Path, at: &Path, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(at).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                go(base, &p, out);
            } else if p.is_file() {
                out.extend(p.strip_prefix(base).map(Path::to_path_buf));
            }
        }
    }
    let mut out = Vec::new();
    go(folder, folder, &mut out);
    out
}

/// files in a folder whose names begin like this
pub fn starting(folder: &Path, with: &str) -> Vec<PathBuf> {
    fs::read_dir(folder).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(with)).map(|e| e.path()).collect()
}

/// the ending of a name with its dot, in small letters
pub fn ending(p: &Path) -> String {
    p.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy().to_lowercase()))
}

pub fn read_text(p: &Path) -> std::io::Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(p)?).into_owned())
}

/// at most this many bytes, or nothing when there are more
pub fn read_some(from: impl Read, most: u64) -> std::io::Result<Option<Vec<u8>>> {
    let mut b = Vec::new();
    from.take(most + 1).read_to_end(&mut b)?;
    Ok((b.len() as u64 <= most).then_some(b))
}
