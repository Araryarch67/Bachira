//! bachira                        opens the window
//! bachira play [PLACE [SERVER]]  starts Roblox, or a game right away; a link from roblox.com works too
//! bachira studio                 opens Roblox Studio, and gets it (Vinegar) first when it is missing
//! bachira mcp                    connects a program that speaks MCP with the Studio that is open; the program starts this by itself
//! bachira report                 writes a file that helps to find out what is wrong
//! bachira checkup                looks for the usual reasons why Roblox is slow or does not start
//! bachira setup NAME             changes to a setup you kept
//! bachira stop                   closes Roblox
//! bachira install                gets Roblox (Sober) from Flathub
//! bachira back                   gives Roblox its own fonts, pointer and sounds back
//! bachira settle                 puts fonts, pointer and packs back in place
//! bachira ask WHAT [JSON]        what the window asks, for finding mistakes
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

use bachira_core::{Bad, Res, VERSION, activity, ask, checkup, crisp, mods, paths, play, prefs, report, setup, setups, sober, studio};

/// the window is a program of its own, so that nothing here has to carry Qt around
fn window(words: &[&str]) -> Res {
    let e = Command::new(paths::program().with_file_name("bachira-window")).args(words).exec();
    Err(Bad(format!("The window could not be opened: {e}")))
}

fn help() {
    for line in include_str!("main.rs").lines().map_while(|l| l.strip_prefix("//! ")) {
        println!("{line}");
    }
}

fn go(what: &str, rest: &[String]) -> Res<u8> {
    let word = |i: usize| rest.get(i).map_or("", String::as_str);
    match what {
        "" | "activity" | "flags" | "look" | "upkeep" | "settings" => window(&["show", what])?,
        "play" => {
            play::link(word(0), word(1))?;
            if ["flatpak", "sober"].contains(&setup::stage()) {
                window(&["show", ""])?;
            }
            if sober::running() && prefs::is("confirm") {
                window(&["start", word(0), word(1)])?;
            }
            play::start(word(0), word(1), false)?;
        }
        "splash" => window(&["start"])?,
        "watch" => activity::watch()?,
        "crisp" if word(0) == "off" => crisp::off(),
        "crisp" => crisp::watch(word(0))?,
        "studio" => studio::open(&mut |_, _| {})?,
        "mcp" => return studio::serve(),
        "report" => println!("{}", report::make(None)?),
        "checkup" => {
            for f in checkup::shown().as_array().into_iter().flatten() {
                println!("{} {}: {}", if f["good"] == true { "ok " } else { "BAD" }, f["name"].as_str().unwrap_or(""), f["note"].as_str().unwrap_or(""));
            }
        }
        "setup" => setups::take(word(0))?,
        "stop" => play::stop(),
        "install" => {
            setup::install(paths::APP, false, &mut |part, words| {
                print!("\r{words}  {:.0}%   ", part * 100.0);
                let _ = std::io::stdout().flush();
            })?;
            println!("\nReady. Open Roblox once to finish: bachira play");
        }
        "settle" => mods::Mods::read().settle()?,
        "back" => mods::back()?,
        // an AI program can start this too, and must not agree to its own wishes
        "ask" if word(0) == "studio_allow" => return Err(Bad("This is agreed to in the window only: Studio, What AI may do".into())),
        "ask" => println!("{}", ask::answer(word(0), if rest.len() > 1 { word(1) } else { "[]" }, &mut |_, _| {})),
        "--version" | "-V" => println!("Bachira {VERSION}"),
        "help" | "--help" | "-h" => help(),
        _ => {
            help();
            return Ok(2);
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    play::remember();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (what, rest) = a.split_first().map_or(("", &[][..]), |(w, r)| (w.as_str(), r));
    go(what, rest).map_or_else(
        |e| {
            eprintln!("{e}");
            ExitCode::FAILURE
        },
        ExitCode::from,
    )
}
