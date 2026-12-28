//! What the window can ask for: a word and a list goes in, JSON comes out.
use serde_json::{Value, json};

use crate::run::{both, run, which};
use crate::setup::Tell;
use crate::{
    Bad, Res, VERSION, activity, bad, bus, checkup, editor, extras, flags, graphics, harness, hypr, links, logs, mods, paths, play, prefs, report, rights, setup, setups, sober, sound, status, studio,
    versions,
};

/// everything the pages show that does not need the internet
pub fn state() -> Value {
    let (screen, picked) = (graphics::screen(), flags::current());
    // these three ask other programs, so they go at the same time
    let ((links, power), sound) = both(|| both(links::ours, bus::power_there), sound::shown);
    let trouble = picked.as_ref().err().map_or("", |e| &e.0).to_string();
    let picked = picked.unwrap_or_default();
    let config = sober::config().unwrap_or_default();
    let switch = |(id, name, note): &(&str, &str, &str)| json!({ "id": id, "name": name, "note": note, "on": config.get(*id) == Some(&json!(true)) });
    let switches: Vec<Value> = if trouble.is_empty() { sober::SWITCHES.iter().map(switch).collect() } else { Vec::new() };
    let named = |id: &str, name: &str| json!({ "id": id, "name": name });
    json!({
        "version": VERSION, "stage": setup::stage(), "how": setup::how(), "running": sober::running(), "trouble": trouble,
        "look": graphics::look().json(), "card": logs::card(), "nvidia": graphics::nvidia(), "screen": [screen.w, screen.h, screen.hz],
        "speeds": graphics::speeds(screen.hz), "quick": graphics::quick_speed(screen.hz), "crisp_there": hypr::there(), "power_there": power, "setups": setups::shown(), "held": versions::held(),
        "huds": graphics::HUDS.iter().map(|h| named(h.0, h.1)).collect::<Vec<_>>(), "hud_there": which("mangoapp").is_some(),
        "choices": flags::CHOICES.iter().map(|c| json!({ "id": c.id, "name": c.name, "note": c.note, "options": c.options.iter().map(|o| o.0).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "sets": flags::SETS.iter().map(|s| named(s.0, s.1)).collect::<Vec<_>>(), "set": flags::which(&picked),
        "picked": flags::CHOICES.iter().map(|c| c.id.to_string()).zip(picked.map(Value::from)).collect::<Value>(),
        "managed": editor::managed(), "allowed": flags::ALLOWED, "flags": editor::listed().unwrap_or(json!([])), "switches": switches,
        "sound": sound, "mods": mods::shown(), "prefs": prefs::prefs(), "helpers": activity::helpers(), "links": links, "colors": prefs::colors(),
    })
}

/// only these can be opened
fn open(what: &str) -> Res {
    let d = match what {
        "mods" => paths::overlay(),
        "logs" => paths::logs(),
        "studio_logs" => studio::logs(),
        _ => return bad("There is no such folder"),
    };
    std::fs::create_dir_all(&d)?;
    run(&["xdg-open", &d.to_string_lossy()]);
    Ok(())
}

/// these only look, so they need not wait for one another
pub fn looks(what: &str) -> bool {
    matches!(what, "state" | "running" | "activity" | "flag_text" | "report" | "stage" | "open" | "status" | "checkup" | "versions" | "studio_shown" | "studio_rights")
}

pub fn ask(what: &str, args: &Value, tell: Tell) -> Res<Value> {
    let none = |r: Res| r.map(|()| Value::Null);
    let is = |i: usize| args[i].as_bool().unwrap_or(false);
    let word = |i: usize| match &args[i] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    let (a, b) = (&*word(0), &*word(1));
    match what {
        "state" => Ok(state()),
        "running" => Ok(sober::running().into()),
        "stage" => Ok(play::stage().into()),
        "play" => none(play::start(a, b, is(2))),
        "stop" => {
            play::stop();
            Ok(Value::Null)
        }
        "open" => none(open(a)),
        "report" => report::make(None).map(Value::from),

        "status" => status::shown(),
        "checkup" => Ok(checkup::shown()),
        "mend" => none(checkup::mend(a, tell)),
        "versions" => versions::shown(),
        "version" => none(versions::take(a, tell)),

        "setup_keep" => none(setups::keep(a)),
        "setup_take" => none(setups::take(a)),
        "setup_drop" => none(setups::drop(a)),
        "setup_out" => setups::out(a).map(Value::from),
        "setup_load" => setups::load(a).map(Value::from),

        "activity" => Ok(activity::shown()),
        "forget" => none(activity::forget()),
        "helper" => none(activity::helper(args[0].as_i64().unwrap_or(-1), b, &word(2), args[3] != false, args[4] != false)),

        "look" => none(graphics::change(a, &args[1])),
        "sound_pick" => none(sound::pick(a, b)),
        "loud" => none(sound::loud(a, &args[1])),
        "switch" => none(sober::switch(a, is(1))),
        "prefer" => none(prefs::prefer(a, &args[1])),
        "links" => none(links::take(is(0))),

        "choose" => none(flags::choose(&[(a, args[1].as_i64().unwrap_or(-1))])),
        "together" => none(flags::together(a)),
        "flag" => none(editor::put(a, &args[1])),
        "flag_drop" => none(editor::drop(a)),
        "flag_load" => editor::load(a),
        "flag_text" => editor::text().map(Value::from),
        "flag_reset" => none(editor::reset()),
        "manage" => none(editor::manage(is(0))),

        "font" => none(mods::font(a)),
        "pointer" => none(mods::pointer(a)),
        "sound" => none(mods::sound(a, b)),
        "extra" => none(extras::take(a, b)),
        "pack" => none(mods::pack(a)),
        "pack_on" => none(mods::pack_on(a, is(1))),
        "pack_drop" => none(mods::pack_drop(a)),
        "back" => none(mods::back()),

        "install" => none(setup::install(paths::APP, false, tell)),
        "update" => none(setup::install(paths::APP, true, tell).and_then(|()| versions::release())),
        "again" => none(setup::again()),

        "studio" => none(studio::open(tell)),
        "studio_shown" => Ok(studio::shown()),
        "studio_set" => none(studio::change(a, &args[1])),
        "studio_manage" => none(studio::manage()),
        "studio_update" => none(setup::install(studio::VINEGAR, true, tell)),
        "studio_tie" => none(harness::tie(a, is(1))),
        "studio_rights" => rights::shown(),
        "studio_allow" => rights::allow(a, is(1)),
        "studio_stop" => none(studio::stop()),
        _ => bad("There is no such question"),
    }
}

/// the same with text on both sides: {"ok": …} or {"error": …}
pub fn answer(what: &str, args: &str, tell: Tell) -> String {
    let r = serde_json::from_str(args).map_err(Bad::from).and_then(|a| ask(what, &a, tell));
    r.map_or_else(|e| json!({ "error": e.0 }), |v| json!({ "ok": v })).to_string()
}
