//! Just enough of D-Bus to ask for full power and to hold it. The program for that is written in Python and would stay open for the whole game.
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const NAME: &str = "net.hadess.PowerProfiles";
const PATH: &str = "/net/hadess/PowerProfiles";

fn pad(b: &mut Vec<u8>, to: usize) {
    b.resize(b.len().next_multiple_of(to), 0);
}

fn text(b: &mut Vec<u8>, t: &str) {
    pad(b, 4);
    b.extend((t.len() as u32).to_le_bytes());
    b.extend(t.as_bytes());
    b.push(0);
}

/// a call whose arguments are all text
pub fn call(serial: u32, to: &str, path: &str, face: &str, member: &str, args: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    args.iter().for_each(|a| text(&mut body, a));
    let mut fields = Vec::new();
    for (code, kind, t) in [(1, b'o', path), (2, b's', face), (3, b's', member), (6, b's', to)] {
        pad(&mut fields, 8);
        fields.extend([code, 1, kind, 0]);
        text(&mut fields, t);
    }
    if !args.is_empty() {
        pad(&mut fields, 8);
        fields.extend([8, 1, b'g', 0, args.len() as u8]);
        fields.extend(std::iter::repeat_n(b's', args.len()));
        fields.push(0);
    }
    let mut m = vec![b'l', 1, 0, 1];
    for n in [body.len() as u32, serial, fields.len() as u32] {
        m.extend(n.to_le_bytes());
    }
    m.extend(fields);
    pad(&mut m, 8);
    m.extend(body);
    m
}

/// the line to the system; what was asked for on it lasts until it is dropped
pub struct Line {
    s: UnixStream,
    serial: u32,
}

impl Line {
    fn open() -> Option<Line> {
        if cfg!(test) {
            return None;
        }
        let mut s = UnixStream::connect("/run/dbus/system_bus_socket").ok()?;
        s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        // SAFETY: asks for a number and cannot fail
        let me = unsafe { libc::getuid() }.to_string();
        let hex: String = me.bytes().map(|b| format!("{b:02x}")).collect();
        s.write_all(format!("\0AUTH EXTERNAL {hex}\r\n").as_bytes()).ok()?;
        let mut said = Vec::new();
        while !said.ends_with(b"\r\n") && said.len() < 200 {
            let mut one = [0];
            s.read_exact(&mut one).ok()?;
            said.push(one[0]);
        }
        if !said.starts_with(b"OK ") {
            return None;
        }
        s.write_all(b"BEGIN\r\n").ok()?;
        let mut line = Line { s, serial: 0 };
        line.ask("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello", &[])?;
        Some(line)
    }

    /// what the answer carries; nothing when it is an error
    fn ask(&mut self, to: &str, path: &str, face: &str, member: &str, args: &[&str]) -> Option<Vec<u8>> {
        self.serial += 1;
        self.s.write_all(&call(self.serial, to, path, face, member, args)).ok()?;
        loop {
            let mut head = [0; 16];
            self.s.read_exact(&mut head).ok()?;
            let n = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]) as usize;
            let (body, fields) = (n(4), n(12).checked_next_multiple_of(8)?);
            if head[0] != b'l' || body > 1 << 20 || fields > 1 << 20 {
                return None;
            }
            let mut rest = vec![0; fields + body];
            self.s.read_exact(&mut rest).ok()?;
            match head[1] {
                2 => return Some(rest.split_off(fields)),
                3 => return None,
                _ => {} // a signal, which nobody here waits for
            }
        }
    }
}

/// whether this computer has a mode with full power
pub fn power_there() -> bool {
    let all = Line::open().and_then(|mut l| l.ask(NAME, PATH, "org.freedesktop.DBus.Properties", "Get", &[NAME, "Profiles"]));
    all.is_some_and(|b| b.windows(11).any(|w| w == b"performance"))
}

pub fn hold_power() -> Option<Line> {
    let mut l = Line::open()?;
    l.ask(NAME, PATH, NAME, "HoldProfile", &["performance", "Roblox is open", "bachira"])?;
    Some(l)
}
