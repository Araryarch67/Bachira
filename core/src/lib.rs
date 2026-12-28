//! Everything Bachira does, without a window. One file for each subject; `ask` is the door the window knocks on.
pub mod activity;
pub mod ask;
pub mod bus;
pub mod checkup;
pub mod crisp;
pub mod cursor;
pub mod editor;
pub mod extras;
pub mod files;
pub mod flags;
pub mod flatpak;
pub mod games;
pub mod graphics;
pub mod harness;
pub mod hold;
pub mod hypr;
pub mod links;
pub mod logs;
pub mod mods;
pub mod paths;
pub mod play;
pub mod prefs;
pub mod report;
pub mod rights;
pub mod run;
pub mod setup;
pub mod setups;
pub mod sober;
pub mod sound;
pub mod status;
pub mod studio;
pub mod times;
pub mod versions;
pub mod web;

#[cfg(test)]
mod tests;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Something the person should read.
#[derive(Debug, Clone, PartialEq)]
pub struct Bad(pub String);

pub type Res<T = ()> = Result<T, Bad>;

pub fn bad<T>(words: impl Into<String>) -> Res<T> {
    Err(Bad(words.into()))
}

impl std::fmt::Display for Bad {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<std::io::Error> for Bad {
    fn from(e: std::io::Error) -> Self {
        Bad(format!("That did not work: {e}"))
    }
}
