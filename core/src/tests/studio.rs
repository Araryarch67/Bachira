use super::*;
use crate::studio;

fn vinegar() -> PathBuf {
    paths::home().join(".var/app/org.vinegarhq.Vinegar")
}

/// a Studio that is open, as the system shows it
fn open(number: &str, version: &str, app: &str) {
    let d = paths::home().join("proc").join(number);
    files::write(&d.join("cmdline"), format!("Z:\\x\\versions\\{version}\\RobloxStudioBeta.exe\0")).unwrap();
    files::write(&d.join("environ"), format!("A=1\0FLATPAK_ID={app}\0")).unwrap();
}

#[test]
fn settings_of_vinegar() {
    let _h = home();
    let f = vinegar().join("config/vinegar/config.toml");
    studio::change("gamemode", &json!(false)).unwrap();
    assert_eq!(fs::read_to_string(&f).unwrap(), "[studio]\ngamemode = false\n");
    fs::write(&f, "# mine\ndebug = true\n[studio]\ndxvk = \"2.5\"\nlauncher = \"x\"\n[studio.fflags]\nFFlagA = true\n").unwrap();
    assert_eq!(studio::shown()["renderer"], "DXVK");
    studio::change("renderer", &json!("Vulkan")).unwrap();
    assert_eq!(fs::read_to_string(&f).unwrap(), "# mine\ndebug = true\n[studio]\nlauncher = \"x\"\nrenderer = \"Vulkan\"\n[studio.fflags]\nFFlagA = true\n");
    assert_eq!(studio::shown()["renderer"], "Vulkan");
    studio::change("renderer", &json!("DXVK")).unwrap();
    assert!(!fs::read_to_string(&f).unwrap().contains("renderer"));
    for (k, v) in [("renderer", json!("x")), ("launcher", json!("sh")), ("gamemode", json!("on"))] {
        assert!(studio::change(k, &v).is_err());
    }
    fs::write(&f, "[broken").unwrap();
    assert!(studio::change("gamemode", &json!(false)).is_err());
    assert_ne!(studio::shown()["trouble"], "");
    assert_eq!(fs::read_to_string(&f).unwrap(), "[broken");
}

#[test]
fn the_way_into_studio() {
    let _h = home();
    let data = vinegar().join("data/vinegar");
    assert!(studio::bridge().is_err());
    open("7", "version-aa11", "org.other.App");
    assert!(studio::bridge().is_err());
    // what Studio shows web pages with names it too
    files::write(&paths::home().join("proc/8/cmdline"), "C:\\msedgewebview2.exe\0--webview-exe-name=RobloxStudioBeta.exe\0").unwrap();
    files::write(&paths::home().join("proc/8/environ"), "FLATPAK_ID=org.vinegarhq.Vinegar\0").unwrap();
    assert!(studio::bridge().is_err());
    open("42", "version-aa11", "org.vinegarhq.Vinegar");
    files::write(&data.join("versions/version-bb22/StudioMCP.exe"), "").unwrap();
    assert!(studio::bridge().is_err()); // never the server of another version
    files::write(&data.join("versions/version-aa11/StudioMCP.exe"), "").unwrap();
    let a = studio::bridge().unwrap();
    assert_eq!(a[..4], ["flatpak", "enter", "42", "env"]);
    assert_eq!(a[4..7], ["--unset=WINESERVERSOCKET", "--unset=WINELOADERNOEXEC", "--unset=WINEPRELOADRESERVE"]);
    assert_eq!(a[7], format!("WINEPREFIX={}", data.join("prefixes/studio").display()));
    assert_eq!(a[10..], [data.join("kombucha/bin/wine"), data.join("versions/version-aa11/StudioMCP.exe")].map(|p| p.display().to_string()));
    files::write(&vinegar().join("config/vinegar/config.toml"), "[studio]\nwineroot = \"/opt/wine\"\n").unwrap();
    assert_eq!(studio::bridge().unwrap()[10], "/opt/wine/bin/wine");
}

#[test]
fn as_the_desktop_and_windows_do_it() {
    let _h = home();
    let f = vinegar().join("data/vinegar/prefixes/studio/user.reg");
    let registry = |new: &str, kind: u32, rest: &str| {
        format!(
            "WINE REGISTRY Version 2\n\n[Control Panel\\\\Colors] 1\n\"A\"=\"1\"\n\n[Control Panel\\\\Desktop] 17\n#time=1d\n{new}\"FontSmoothing\"=\"2\"\n\"FontSmoothingType\"=dword:{kind:08x}\n{rest}\n[Control Panel\\\\Desktop\\\\X] 1\n\"LogPixels\"=dword:00000001\n"
        )
    };
    let before = registry("", 1, "");
    let gamma = |n: u32| format!("\"FontSmoothingGamma\"=dword:{n:08x}\n");
    let dots = |n: u32| format!("\"LogPixels\"=dword:{n:08x}\n");
    assert_eq!(studio::desk(&before, &[("LogPixels", 154), ("FontSmoothingType", 2)]).unwrap(), registry(&dots(154), 2, ""));
    assert!(studio::desk("broken", &[("LogPixels", 154)]).is_none());

    let answer = |zero: bool| {
        move |a: &str| match a {
            "hyprctl j/getoption xwayland:force_zero_scaling" => (0, json!({ "bool": zero }).to_string()),
            "hyprctl j/monitors" => (0, json!([{ "focused": true, "width": 2560, "height": 1600, "transform": 0, "refreshRate": 240.0, "scale": 1.6 }]).to_string()),
            _ => (0, String::new()),
        }
    };
    run::THERE.set(true);
    let letters = vinegar().join("config/fontconfig/fonts.conf");
    let kind = |k: &str| fs::read_to_string(&letters).unwrap().matches(&format!("<const>{k}</const>")).count();
    let now = || fs::read_to_string(&f).unwrap();
    files::write(&f, &before).unwrap();
    programs(answer(false));
    studio::prepare().unwrap();
    assert_eq!(now(), registry(&gamma(1400), 2, "")); // the size is left alone
    assert_eq!(kind("rgb"), 2);
    files::write(&f, &before).unwrap();
    programs(answer(true));
    let d = paths::runtime().join(".flatpak/12");
    files::write(&d.join("info"), "[Application]\nname=org.vinegarhq.Vinegar\n").unwrap();
    files::write(&d.join("pid"), std::process::id().to_string()).unwrap();
    assert!(studio::prepare().is_err() && now() == before); // Wine would write over it
    fs::remove_dir_all(&d).unwrap();
    studio::prepare().unwrap();
    assert_eq!(now(), registry(&(dots(154) + &gamma(1400)), 2, ""));
    studio::change("size", &json!(200)).unwrap();
    studio::change("letters", &json!("plain")).unwrap();
    studio::prepare().unwrap();
    assert_eq!(now(), registry(&(dots(192) + &gamma(0)), 1, ""));
    assert_eq!(kind("none"), 2);
    fs::write(&letters, "mine").unwrap();
    studio::change("letters", &json!("windows")).unwrap();
    studio::prepare().unwrap();
    assert_eq!(fs::read_to_string(&letters).unwrap(), "mine");
    assert!([("size", json!(5000)), ("card", json!("x")), ("letters", json!("x"))].iter().all(|(k, v)| studio::change(k, v).is_err()));
}

#[test]
fn tools_wait_for_studio() {
    use std::time::{Duration, Instant};
    let long = |text: &str| {
        let (mut out, since) = (Vec::new(), Instant::now());
        studio::hand_on(text.as_bytes(), &mut out, since, Duration::from_millis(60)).unwrap();
        assert_eq!(out, text.as_bytes());
        since.elapsed().as_millis()
    };
    assert!(long("{\"method\":\"initialize\"}\n{\"method\":\"tools/list\"}\n") < 50);
    assert!(long("{\"method\":\"tools/call\"}\n{\"method\":\"tools/call\"}") >= 60);
}

#[test]
fn closed_for_good() {
    let _h = home();
    let said = programs(|_| (0, String::new()));
    let group = |n: &str| paths::home().join("cgroup/app-org.vinegarhq.Vinegar.slice").join(n);
    let (ours, other) = (group("app-flatpak-org.vinegarhq.Vinegar-12.scope"), group("app-flatpak-org.vinegarhq.VinegarX-1.scope"));
    for g in [&ours, &other] {
        files::write(&g.join("cgroup.events"), "populated 1\nfrozen 0\n").unwrap();
    }
    assert_ne!(studio::shown()["held"], "");
    assert!(studio::stop().is_err()); // it says so when something stays
    assert!(studio::prepare().is_err()); // and does not start another one on top
    assert!(said.borrow().iter().any(|s| s == "flatpak kill org.vinegarhq.Vinegar"));
    assert_eq!(fs::read_to_string(ours.join("cgroup.kill")).unwrap(), "1");
    assert!(!other.join("cgroup.kill").exists());
    files::write(&ours.join("cgroup.events"), "populated 0\nfrozen 0\n").unwrap();
    assert_eq!(studio::shown()["held"], "");
    studio::stop().unwrap();
    studio::prepare().unwrap();
}
