//! Screen, cards and speed, and the frame. The frame (gamescope) is only there while something needs it: MangoHud or a limit. It shows Roblox
//! pixel for pixel; nothing is enlarged in it, because the mouse then no longer went as far as the hand.
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::files::{self, Dict};
use crate::run::which;
use crate::{Res, bad, crisp, hypr};

/// what MangoHud shows: (id, name, its words). It runs beside the game in the frame (mangoapp), nothing of it is loaded into Roblox
pub const HUDS: [(&str, &str, &str); 4] = [
    ("off", "Off", ""),
    ("fps", "FPS", "fps_only"),
    ("more", "More", "fps,frametime,frame_timing,gpu_stats,gpu_temp,cpu_stats,cpu_temp"),
    ("all", "Everything", "fps,frametime,frame_timing,gpu_stats,gpu_temp,gpu_power,gpu_core_clock,vram,cpu_stats,cpu_temp,cpu_power,ram,battery"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub fps: u32,
    pub quick: bool,
    pub hud: String,
    pub card: String,
    pub crisp: String,
}

impl Default for Look {
    fn default() -> Self {
        Look { fps: 0, quick: false, hud: "off".into(), card: "auto".into(), crisp: "off".into() }
    }
}

impl Look {
    pub fn json(&self) -> Dict {
        let Value::Object(d) = json!({ "fps": self.fps, "quick": self.quick, "hud": self.hud, "card": self.card, "crisp": self.crisp }) else { unreachable!() };
        d
    }
}

pub fn look() -> Look {
    files::part("look").into()
}

/// anything that does not belong there is left at its default
impl From<Dict> for Look {
    fn from(d: Dict) -> Look {
        let or = Look::default();
        let word = |k: &str, or: String| d.get(k).and_then(Value::as_str).map_or(or, str::to_string);
        Look {
            fps: d.get("fps").and_then(Value::as_u64).map_or(0, |n| n.min(500) as u32),
            quick: d.get("quick").and_then(Value::as_bool).unwrap_or(false),
            hud: word("hud", or.hud),
            card: word("card", or.card),
            crisp: word("crisp", or.crisp),
        }
    }
}

pub fn change(key: &str, v: &Value) -> Res {
    let (mut now, word) = (look(), v.as_str().unwrap_or("").to_string());
    match key {
        "fps" => now.fps = v.as_i64().unwrap_or(0).clamp(0, 500) as u32,
        "quick" => now.quick = v.as_bool().unwrap_or(false),
        "card" => now.card = if word == "main" { word } else { "auto".into() },
        "hud" if HUDS.iter().any(|h| h.0 == word) => {
            if word != "off" && which("mangoapp").is_none() {
                return bad("MangoHud is not installed");
            }
            now.hud = word;
        }
        "crisp" if crisp::LEVELS.iter().any(|l| l.0 == word) => now.crisp = word,
        _ => return bad("There is no such setting"),
    }
    files::keep("look", now.json())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub w: u32,
    pub h: u32,
    pub hz: u32,
    pub scale: f64,
}

/// pixels and hertz of the screen in use
pub fn screen() -> Screen {
    hyprland().or_else(plugged).unwrap_or(Screen { w: 1920, h: 1080, hz: 60, scale: 1.0 })
}

fn hyprland() -> Option<Screen> {
    let all = hypr::get("monitors")?;
    let m = all.as_array()?.iter().find(|m| m["focused"] == true)?;
    let (w, h) = (m["width"].as_u64()? as u32, m["height"].as_u64()? as u32);
    let (w, h) = if m["transform"].as_u64()? % 2 == 1 { (h, w) } else { (w, h) };
    Some(Screen { w, h, hz: m["refreshRate"].as_f64()?.round() as u32, scale: m["scale"].as_f64()? })
}

/// the plugs of all graphics cards that have a screen on them, the one of a laptop first
fn plugs() -> Vec<PathBuf> {
    if cfg!(test) {
        return Vec::new();
    }
    let mut all: Vec<_> = files::starting(Path::new("/sys/class/drm"), "card").into_iter().filter(|p| fs::read_to_string(p.join("status")).is_ok_and(|s| s.trim() == "connected")).collect();
    all.sort_by_key(|p| (!p.to_string_lossy().contains("eDP"), p.clone()));
    all
}

fn plugged() -> Option<Screen> {
    plugs().iter().find_map(|p| {
        let modes = fs::read_to_string(p.join("modes")).ok()?;
        let (w, h) = modes.lines().next()?.split_once('x')?;
        let h: String = h.chars().take_while(char::is_ascii_digit).collect();
        Some(Screen { w: w.parse().ok()?, h: h.parse().ok()?, hz: 60, scale: 1.0 })
    })
}

fn several_cards() -> bool {
    files::starting(Path::new("/sys/class/drm"), "renderD").len() > 1
}

/// a laptop with two cards, of which one is from NVIDIA
pub fn nvidia() -> bool {
    !cfg!(test) && Path::new("/proc/driver/nvidia/version").exists() && several_cards()
}

/// where the card from NVIDIA, or else the other one, sits on such a laptop, as in 0000:01:00.0
pub fn seat(fast: bool) -> Option<String> {
    if !nvidia() {
        return None;
    }
    let mut all = files::starting(Path::new("/sys/class/drm"), "card");
    all.retain(|p| !p.to_string_lossy().contains('-'));
    let card = all.into_iter().map(|p| p.join("device")).find(|d| fs::read_to_string(d.join("vendor")).is_ok_and(|v| (v.trim() == "0x10de") == fast))?;
    Some(fs::canonicalize(card).ok()?.file_name()?.to_str()?.into())
}

/// vendor:device of the card the screen hangs on, when there are several. The frame has to run on that one: handing the desktop pictures
/// from the other card crashed a whole Hyprland session (Mesa on Intel, frame on NVIDIA). Only the game goes to the fast card.
pub fn desktop_card() -> Option<String> {
    let card = card_of_screen()?;
    let id = |k| Some(fs::read_to_string(card.join(k)).ok()?.trim().trim_start_matches("0x").to_string());
    Some(format!("{}:{}", id("vendor")?, id("device")?))
}

fn card_of_screen() -> Option<PathBuf> {
    if cfg!(test) || !several_cards() {
        return None;
    }
    plugs().iter().find_map(|p| Some(p.with_file_name(p.file_name()?.to_str()?.split('-').next()?).join("device")))
}

pub const EGL: &str = "__EGL_VENDOR_LIBRARY_FILENAMES";

/// Drivers for the window of Bachira. Where the desktop is drawn by another card, the one from NVIDIA would be loaded and woken up for
/// nothing. Only said when it is certain: the screen hangs on the other card, and the computer started with that one.
pub fn driver_of_window() -> Option<&'static str> {
    const MESA: &str = "/usr/share/glvnd/egl_vendor.d/50_mesa.json";
    let card = card_of_screen()?;
    let is = |k: &str, v: &str| fs::read_to_string(card.join(k)).is_ok_and(|t| t.trim() == v);
    (std::env::var_os(EGL).is_none() && is("boot_vga", "1") && !is("vendor", "0x10de") && Path::new(MESA).exists()).then_some(MESA)
}

pub type Env = Vec<(&'static str, String)>;

pub fn cards(now: &Look, nvidia: bool) -> Env {
    if now.card == "main" || !nvidia {
        return Vec::new();
    }
    vec![("__NV_PRIME_RENDER_OFFLOAD", "1".into()), ("__VK_LAYER_NV_optimus", "NVIDIA_only".into()), ("__GLX_VENDOR_LIBRARY_NAME", "nvidia".into())]
}

/// limits that fit the screen: every picture is then shown equally long
pub fn speeds(hz: u32) -> Vec<u32> {
    (2..6).map(|n| f64::from(hz) / f64::from(n)).filter(|n| *n >= 30.0).map(|n| n.round() as u32).collect()
}

/// Low latency: half of a fast screen, 0 where that would be too slow. A card that has time left keeps no pictures waiting. Measured on a
/// 240 Hz laptop: 8.3 ms from the start of a picture to its end without a limit, 1.6 ms at 120. It helps only while the card can do more
/// than the limit.
pub fn quick_speed(hz: u32) -> u32 {
    if hz >= 200 { (f64::from(hz) / 2.0).round() as u32 } else { 0 }
}

pub fn pace(now: &Look, hz: u32) -> u32 {
    let limits = [now.fps, if now.quick { quick_speed(hz) } else { 0 }];
    limits.into_iter().filter(|n| *n > 0).fold(hz, u32::min)
}

pub fn framed(now: &Look) -> bool {
    now.hud != "off" || now.quick || now.fps > 0
}

/// in the frame the screen looks unscaled, so Roblox has to be told how large its menus should be
pub fn size_of_menus(now: &Look, s: Screen) -> Env {
    if framed(now) { vec![("SDL_VIDEO_X11_SCALING_FACTOR", format!("{:.2}", s.scale))] } else { Vec::new() }
}

/// the words before the command of the game
pub fn frame(now: &Look, s: Screen, card: Option<String>) -> Res<Vec<String>> {
    if !framed(now) {
        return Ok(Vec::new());
    }
    if which("gamescope").is_none() {
        return bad("MangoHud and limits need gamescope. Install it, or turn them off");
    }
    let hud = HUDS.iter().find(|h| h.0 == now.hud && h.0 != "off").filter(|_| which("mangoapp").is_some());
    let mut a: Vec<String> = Vec::new();
    if let Some(h) = hud {
        let size = (f64::from(s.h) / 50.0).round();
        a.extend(["env".into(), format!("MANGOHUD_CONFIG=legacy_layout=0,font_size={size},background_alpha=0.4,round_corners=10,{}", h.2)]);
    }
    let (w, h, r) = (s.w.to_string(), s.h.to_string(), pace(now, s.hz).to_string());
    a.extend(["gamescope", "-W", &w, "-H", &h, "-w", &w, "-h", &h, "-r", &r, "-f"].map(String::from));
    a.extend(card.into_iter().flat_map(|c| ["--prefer-vk-device".into(), c]));
    a.extend(hud.map(|_| "--mangoapp".into()));
    a.push("--".into());
    Ok(a)
}
