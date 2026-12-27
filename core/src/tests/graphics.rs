use serde_json::json;

use super::*;
use crate::graphics::{self as g, Look, Screen};
use crate::{crisp, cursor, play};

const LAPTOP: Screen = Screen { w: 2560, h: 1600, hz: 240, scale: 1.6 };

fn after<'a>(a: &'a [String], word: &str) -> &'a str {
    &a[a.iter().position(|x| x == word).unwrap() + 1]
}

#[test]
fn frame_only_when_needed_and_pixel_for_pixel() {
    let _h = home();
    assert!(g::frame(&Look::default(), LAPTOP, None).unwrap().is_empty());
    let now = Look { fps: 120, ..Look::default() };
    assert!(g::frame(&now, LAPTOP, None).is_err());
    run::THERE.set(true);
    let a = g::frame(&now, LAPTOP, None).unwrap();
    assert_eq!(["-W", "-w", "-H", "-h", "-r"].map(|w| after(&a, w)), ["2560", "2560", "1600", "1600", "120"]);
    assert!(!a.contains(&"-s".into()));
}

/// a frame on the other card froze the whole desktop once
#[test]
fn frame_on_the_card_of_the_screen() {
    let _h = home();
    run::THERE.set(true);
    let now = Look { quick: true, ..Look::default() };
    let a = g::frame(&now, LAPTOP, Some("8086:7d67".into())).unwrap();
    assert_eq!(after(&a, "--prefer-vk-device"), "8086:7d67");
    assert!(!a.join(" ").contains("NV"));
    assert_eq!(g::cards(&now, true)[0].0, "__NV_PRIME_RENDER_OFFLOAD");
    assert!(g::cards(&Look { card: "main".into(), ..now }, true).is_empty());
}

#[test]
fn pace() {
    assert_eq!(g::speeds(240), [120, 80, 60, 48]);
    for (fps, quick, hz, want) in [(0, false, 240, 240), (60, false, 240, 60), (0, true, 240, 120), (60, true, 240, 60), (0, true, 144, 144)] {
        assert_eq!(g::pace(&Look { fps, quick, ..Look::default() }, hz), want);
    }
}

#[test]
fn menus_keep_their_size() {
    let _h = home();
    run::THERE.set(true);
    programs(|a| match a {
        "hyprctl monitors -j" => (0, json!([{ "focused": true, "width": 2560, "height": 1600, "transform": 0, "refreshRate": 240.0, "scale": 1.6 }]).to_string()),
        _ => (1, String::new()),
    });
    assert_eq!(g::screen(), LAPTOP);
    g::change("hud", &json!("fps")).unwrap();
    let a = play::command("", "").unwrap();
    assert!(a.contains(&"--env=SDL_VIDEO_X11_SCALING_FACTOR=1.60".into()));
    assert!(a[0] == "env" && a.contains(&"--mangoapp".into()));
    g::change("hud", &json!("off")).unwrap();
    assert_eq!(play::command("", "").unwrap(), ["flatpak", "run", paths::APP]);
}

#[test]
fn limits() {
    let _h = home();
    g::change("fps", &json!(9000)).unwrap();
    assert_eq!(g::look().fps, 500);
    for (key, v) in [("wrong", json!(1)), ("hud", json!("wrong")), ("hud", json!("all")), ("crisp", json!("very"))] {
        assert!(g::change(key, &v).is_err());
    }
}

/// the picture page of the first version left other words behind
#[test]
fn old_settings_do_no_harm() {
    let _h = home();
    files::keep("look", json!({ "frame": true, "scale": 2.0, "sharp": 55, "fps": "many", "hud": "fps" })).unwrap();
    assert_eq!(g::look(), Look { hud: "fps".into(), ..Look::default() });
}

#[test]
fn sharper_lines_leave_other_shaders_alone() {
    let _h = home();
    run::THERE.set(true);
    let hypr = |mine: String| {
        programs(move |a| match a {
            a if a.contains("getoption") => (0, json!({ "str": mine }).to_string()),
            a if a.contains("activewindow") => (0, json!({ "fullscreen": 2, "class": paths::APP }).to_string()),
            _ => (0, "ok".into()),
        })
    };
    let said = hypr("/somebody/else.frag".into());
    crisp::watch("soft").unwrap();
    crisp::off();
    assert!(!said.borrow().iter().any(|a| a.contains("eval")));
    let said = hypr(crisp::file().to_string_lossy().into());
    crisp::off();
    assert!(said.borrow().last().unwrap().contains(r#"screen_shader = """#));
}

#[test]
fn pointer_of_the_desktop() {
    // one picture of 2 by 1: red and see-through, its tip at 1,0
    let n = |v: &[u32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let mut b = b"Xcur".to_vec();
    b.extend(n(&[16, 0x10000, 1, 0xFFFD_0002, 32, 28]));
    b.extend(n(&[36, 0xFFFD_0002, 32, 1, 2, 1, 1, 0, 50]));
    b.extend([0, 0, 128, 128, 0, 0, 0, 0]);
    let page = cursor::page(&b).unwrap();
    assert_eq!(page[(32 * 64 + 31) * 4..][..8], [255, 0, 0, 128, 0, 0, 0, 0]);
    for cut in [0, 5, 20, 30, b.len() - 1] {
        assert!(cursor::page(&b[..cut]).is_none());
    }
    assert!(cursor::png(64, 64, &page).starts_with(b"\x89PNG"));
}
