//! What the old days looked and sounded like. Fetched when chosen, and only taken when it is exactly the known file.
use std::path::PathBuf;

use md5::Md5;
use sha2::{Digest, Sha256};

use crate::{Bad, Res, bad, files, mods, web};

const OLD: &str = "https://raw.githubusercontent.com/selvoxel/corestrap/9b92a0193f536c41f03a43613c31fbe56012b186/Bloxstrap/Resources/Mods/";
const EMOJI: &str = "https://github.com/selvoxel/rbxcustom-fontemojis/releases/download/my-phone-is-78-percent/";
const ARROW: &str = mods::POINTERS[0];
const FAR: &str = mods::POINTERS[1];
const TWEMOJI: &str = "content/fonts/TwemojiMozilla.ttf";
const EMPTY: &str = "6ad66a57e60366169151707faaac3f84bdec8f9f30b65a38da7055911e856b7f";

/// (where it goes in Roblox, where it comes from, its sum)
type File = (&'static str, &'static str, &'static str, &'static str);
pub const EXTRAS: [(&str, &[File]); 8] = [
    (
        "pointer-2006",
        &[
            (ARROW, OLD, "Cursor/From2006/ArrowCursor.png", "1dbe09f3a916b9d4ed9bf2f10d9efe10d2a195436f0e11e38037da5b67d4f3bd"),
            (FAR, OLD, "Cursor/From2006/ArrowFarCursor.png", "a087307985006e496ff3f974c4ed5ae76af76c19adc6da6722645ed658aa7ff7"),
        ],
    ),
    (
        "pointer-2013",
        &[
            (ARROW, OLD, "Cursor/From2013/ArrowCursor.png", "0ab24d553e82033f2333d6b6bbd22ba387f2a1a31565a1dba808ee50415f4934"),
            (FAR, OLD, "Cursor/From2013/ArrowFarCursor.png", "7ff3078f857af8d09824c1091170eb991cc3cc32798a17667d45c813fa606388"),
        ],
    ),
    ("avatar", &[("ExtraContent/places/Mobile.rbxl", OLD, "OldAvatarBackground.rbxl", "70604d44c691309d79035b2695a0ce2efcdc41adcc764e78542eefb52319e20f")]),
    (
        "sounds",
        &[
            ("content/sounds/action_footsteps_plastic.mp3", OLD, "Sounds/OldWalk.mp3", "11da1dda2276b4a29315b0f91ed6deb29d309e5ffe4fde256a80b86534043e28"),
            ("content/sounds/action_jump.mp3", OLD, "Sounds/OldJump.mp3", "7a6538ea47940710cec9e1695284e8eb751198324d089b26ed52992f69cc2607"),
            ("content/sounds/action_get_up.mp3", OLD, "Sounds/OldGetUp.mp3", "6134552f737b81230d42e17f3b32a8e30d0943cb2fab5f4fac756c2f0e3213bb"),
            ("content/sounds/action_falling.mp3", OLD, "Sounds/Empty.mp3", EMPTY),
            ("content/sounds/action_jump_land.mp3", OLD, "Sounds/Empty.mp3", EMPTY),
            ("content/sounds/action_swim.mp3", OLD, "Sounds/Empty.mp3", EMPTY),
            ("content/sounds/impact_water.mp3", OLD, "Sounds/Empty.mp3", EMPTY),
        ],
    ),
    ("emoji-11", &[(TWEMOJI, EMOJI, "Win1122H2SegoeUIEmoji.ttf", "d50758427673578ddf6c9edcdbf367f5")]),
    ("emoji-10", &[(TWEMOJI, EMOJI, "Win10April2018SegoeUIEmoji.ttf", "d8a7eecbebf9dfdf622db8ccda63aff5")]),
    ("emoji-8", &[(TWEMOJI, EMOJI, "Win8.1SegoeUIEmoji.ttf", "2b01c6caabbe95afc92aa63b9bf100f3")]),
    ("emoji-cat", &[(TWEMOJI, EMOJI, "Catmoji.ttf", "98138f398a8cde897074dd2b8d53eca0")]),
];

pub fn folder(key: &str) -> PathBuf {
    mods::store().join("extras").join(key)
}

/// the files of one of them that were fetched already
pub fn here(key: &str) -> Vec<(&'static str, PathBuf)> {
    let all = EXTRAS.iter().find(|e| e.0 == key).map_or(&[][..], |e| e.1);
    all.iter().map(|f| (f.0, folder(key).join(f.0))).filter(|(_, p)| p.is_file()).collect()
}

/// a file is what its sum says; the emoji are only known by the older kind of sum
pub fn right(b: &[u8], sum: &str) -> bool {
    let got = if sum.len() == 32 { mods::hex(&Md5::digest(b)) } else { mods::hex(&Sha256::digest(b)) };
    got == sum
}

/// kind: pointer, emoji, avatar or sounds; which: the one to take, or nothing
pub fn take(kind: &str, which: &str) -> Res {
    if !["pointer", "emoji", "avatar", "sounds"].contains(&kind) {
        return bad("There is no such thing");
    }
    let key = match (kind, which) {
        (_, "") => String::new(),
        ("pointer" | "emoji", w) => format!("{kind}-{w}"),
        _ => kind.into(),
    };
    if !key.is_empty() {
        let Some((_, all)) = EXTRAS.iter().find(|e| e.0 == key) else { return bad("There is no such thing") };
        for (name, from, file, sum) in *all {
            let f = folder(&key).join(name);
            if f.is_file() {
                continue;
            }
            let b = web::fetch(&format!("{from}{file}"), &[], 60, 20_000_000).map_err(|_| Bad("It could not be fetched. Check the internet connection".into()))?;
            if !right(&b, sum) {
                return bad("What came was not the known file, so it was not taken");
            }
            files::write(&f, b)?;
        }
    }
    let mut m = mods::Mods::read();
    m.extras.retain(|k| k.split('-').next() != Some(kind));
    m.extras.extend(Some(key).filter(|k| !k.is_empty()));
    if kind == "pointer" {
        m.pointer.clear();
    }
    m.settle()
}
