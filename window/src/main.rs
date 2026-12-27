//! bachira-window show [PAGE]             the window
//! bachira-window start [PLACE [SERVER]]  the small one while Roblox starts; with a place it first asks whether to leave the game that is open
//!
//! Opened by `bachira`. With BACHIRA_CHECK=4000 it closes after four seconds, and fails when Qt complained about a page;
//! BACHIRA_PICTURE=file.png saves what it showed, and BACHIRA_SCROLL=600 scrolls down first.
use std::ffi::{CStr, CString, c_char, c_double, c_int};
use std::panic::catch_unwind;
use std::process::ExitCode;
use std::sync::{Mutex, mpsc};
use std::thread;

use bachira_core::{ask, graphics, links, paths, play};

unsafe extern "C" {
    fn bachira_window(root: *const c_char, file: *const c_char, page: *const c_char, place: *const c_char, server: *const c_char, check: c_int) -> c_int;
    fn bachira_answer(number: c_int, text: *const c_char);
    fn bachira_progress(part: c_double, words: *const c_char);
}

struct Question {
    number: c_int,
    what: String,
    args: String,
}

/// what changes something goes one after the other
static LINE: Mutex<Option<mpsc::Sender<Question>>> = Mutex::new(None);

fn c(text: &str) -> CString {
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

fn work(q: &Question) {
    let text = catch_unwind(|| {
        // SAFETY: the words live until the call is over; the other side copies them
        ask::answer(&q.what, &q.args, &mut |part, words| unsafe { bachira_progress(part, c(words).as_ptr()) })
    });
    let text = text.unwrap_or_else(|_| r#"{"error":"That did not work"}"#.into());
    // SAFETY: as above
    unsafe { bachira_answer(q.number, c(&text).as_ptr()) }
}

/// Called by the window, and returns at once: the work is done beside it, so it never stands still.
#[unsafe(no_mangle)]
extern "C" fn bachira_ask(number: c_int, what: *const c_char, args: *const c_char) {
    // SAFETY: core.h always hands over two complete strings
    let [what, args] = [what, args].map(|p| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned());
    let q = Question { number, what, args };
    if ask::looks(&q.what) {
        thread::spawn(move || work(&q));
    } else if let Some(line) = LINE.lock().ok().as_deref().and_then(Option::as_ref) {
        let _ = line.send(q);
    }
}

fn main() -> ExitCode {
    if let Some(file) = graphics::driver_of_window() {
        // SAFETY: nothing else runs yet that could read it at the same time
        unsafe { std::env::set_var(graphics::EGL, file) };
    }
    play::remember();
    thread::spawn(links::ours); // takes longest, so it is found out while Qt gets ready
    let a: Vec<String> = std::env::args().skip(1).collect();
    let word = |i: usize| c(a.get(i).map_or("", String::as_str));
    let start = a.first().is_some_and(|w| w == "start");
    let (page, place, server) = if start { (c(""), word(1), word(2)) } else { (word(1), c(""), c("")) };
    let check = std::env::var("BACHIRA_CHECK").ok().and_then(|v| v.parse().ok()).unwrap_or(0);

    let (line, questions) = mpsc::channel::<Question>();
    *LINE.lock().expect("nobody else is here yet") = Some(line);
    let worker = thread::spawn(move || questions.iter().for_each(|q| work(&q)));

    let (root, file) = (c(&paths::root().to_string_lossy()), c(if start { "Start.qml" } else { "Main.qml" }));
    // SAFETY: all strings live until the window is closed
    let code = unsafe { bachira_window(root.as_ptr(), file.as_ptr(), page.as_ptr(), place.as_ptr(), server.as_ptr(), check) };

    LINE.lock().expect("the window is closed").take(); // what is being written is finished first
    let _ = worker.join();
    ExitCode::from(code as u8)
}
