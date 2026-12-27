//! Where everything lives.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const APP: &str = "org.vinegarhq.Sober";

#[cfg(test)]
thread_local!(pub static BOX: std::cell::RefCell<PathBuf> = std::cell::RefCell::default());

/// the folder of the person; in tests an empty one for each test
pub fn home() -> PathBuf {
    #[cfg(test)]
    return BOX.with(|b| b.borrow().clone());
    #[cfg(not(test))]
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| "/".into())
}

fn xdg(name: &str, or: &str) -> PathBuf {
    let set = if cfg!(test) { None } else { std::env::var_os(name).filter(|v| !v.is_empty()) };
    set.map(PathBuf::from).unwrap_or_else(|| home().join(or))
}

pub fn settings() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}

pub fn data() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share")
}

/// where running programs leave their notes, until the next start of the computer
pub fn runtime() -> PathBuf {
    if cfg!(test) {
        return home().join("run");
    }
    // SAFETY: asks for a number and cannot fail
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| format!("/run/user/{}", unsafe { libc::getuid() }).into())
}

pub fn sober() -> PathBuf {
    home().join(".var/app").join(APP)
}
pub fn config() -> PathBuf {
    sober().join("config/sober/config.json")
}
pub fn sober_data() -> PathBuf {
    sober().join("data/sober")
}
/// files in here stand in for the ones of Roblox
pub fn overlay() -> PathBuf {
    sober_data().join("asset_overlay")
}
pub fn logs() -> PathBuf {
    sober_data().join("sober_logs")
}
pub fn packages() -> PathBuf {
    sober_data().join("packages/x86_64/com.roblox.client")
}
pub fn mine() -> PathBuf {
    data().join("bachira")
}
pub fn state() -> PathBuf {
    mine().join("state.json")
}
pub fn cache() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache").join("bachira")
}
pub fn apps() -> PathBuf {
    data().join("applications")
}

/// this program, as it was found when it started
fn exe() -> &'static Path {
    static EXE: OnceLock<PathBuf> = OnceLock::new();
    EXE.get_or_init(|| std::env::current_exe().unwrap_or_else(|_| "bachira".into()))
}

/// the folder with `data` and `qml` in it: above the program once installed, and above `target` while working on it
pub fn root() -> PathBuf {
    exe().ancestors().skip(1).find(|p| p.join("data/bachira.svg").is_file()).unwrap_or(Path::new("/usr/lib/bachira")).into()
}

/// the program without a window, which lies beside the one with it
pub fn program() -> PathBuf {
    exe().with_file_name("bachira")
}

/// the package of Roblox that Sober fetched
pub fn roblox() -> Option<PathBuf> {
    let f = packages().join("base.apk");
    if f.is_file() {
        return Some(f);
    }
    let all = std::fs::read_dir(packages()).ok()?.flatten().map(|e| e.path());
    all.filter(|p| p.extension().is_some_and(|e| e == "apk")).max_by_key(|p| p.metadata().map_or(0, |m| m.len()))
}
