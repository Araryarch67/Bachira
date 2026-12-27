//! The mouse pointer of your desktop, as a picture Roblox can use: 64 by 64, with the tip in the middle.
use std::io::Write;
use std::path::PathBuf;

use flate2::{Compression, Crc, write::ZlibEncoder};

use crate::run::run_for;
use crate::{Bad, Res, paths};

const SIDE: usize = 64;

fn folders() -> [PathBuf; 3] {
    [paths::home().join(".local/share/icons"), paths::home().join(".icons"), "/usr/share/icons".into()]
}

fn file(theme: &str, seen: &mut Vec<String>) -> Option<PathBuf> {
    if theme.contains('/') || seen.iter().any(|s| s == theme) {
        return None;
    }
    seen.push(theme.into());
    let here = folders().into_iter().flat_map(|b| ["left_ptr", "default"].map(|n| b.join(theme).join("cursors").join(n))).find(|f| f.exists());
    here.or_else(|| {
        let next = folders().iter().find_map(|b| {
            let text = std::fs::read_to_string(b.join(theme).join("index.theme")).ok()?;
            Some(text.lines().find_map(|l| l.strip_prefix("Inherits="))?.split(',').next()?.trim().to_string())
        })?;
        file(&next, seen)
    })
}

pub fn png(w: usize, h: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        let mut crc = Crc::new();
        crc.update(kind);
        crc.update(data);
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(kind);
        out.extend(data);
        out.extend(crc.sum().to_be_bytes());
    };
    let size = [(w as u32).to_be_bytes(), (h as u32).to_be_bytes()].concat();
    chunk(b"IHDR", &[&size[..], &[8, 6, 0, 0, 0]].concat());
    let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
    for row in rgba.chunks(w * 4) {
        z.write_all(&[0]).and_then(|()| z.write_all(row)).expect("memory takes everything");
    }
    chunk(b"IDAT", &z.finish().expect("memory takes everything"));
    chunk(b"IEND", b"");
    out
}

/// the picture in an Xcursor file that is closest to 32 pixels, put on a page with its tip in the middle
pub fn page(b: &[u8]) -> Option<Vec<u8>> {
    let n = |at: usize| Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize);
    if b.get(..4)? != b"Xcur" {
        return None;
    }
    let head = n(4)?;
    let toc = (0..n(12)?.min(5000)).map(|i| Some((n(head + 12 * i)?, n(head + 12 * i + 4)?, n(head + 12 * i + 8)?))).collect::<Option<Vec<_>>>()?;
    let at = toc.iter().filter(|t| t.0 == 0xFFFD_0002).min_by_key(|t| t.1.abs_diff(32))?.2;
    let (w, h, hx, hy) = (n(at + 16)?, n(at + 20)?, n(at + 24)?, n(at + 28)?);
    if w.checked_mul(h)? > 1 << 16 {
        return None;
    }
    let px = b.get(at + 36..at + 36 + w * h * 4)?;
    let mut page = vec![0; SIDE * SIDE * 4];
    for (i, p) in px.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = ((SIDE / 2 + i % w).wrapping_sub(hx), (SIDE / 2 + i / w).wrapping_sub(hy));
        let a = u32::from(p[3]);
        if x < SIDE && y < SIDE && a > 0 {
            // the file has its colors multiplied with how solid they are, a PNG has not
            let c = |v: u8| (u32::from(v) * 255 / a).min(255) as u8;
            page[(y * SIDE + x) * 4..][..4].copy_from_slice(&[c(p[2]), c(p[1]), c(p[0]), p[3]]);
        }
    }
    Some(page)
}

pub fn desktop() -> Res<Vec<u8>> {
    let theme = std::env::var("XCURSOR_THEME")
        .ok()
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| run_for(4, &["gsettings", "get", "org.gnome.desktop.interface", "cursor-theme"]).1.trim().trim_matches('\'').into());
    let theme = if theme.is_empty() { "default" } else { &theme };
    let f = file(theme, &mut Vec::new()).ok_or(Bad("No pointer of the desktop was found".into()))?;
    let page = page(&std::fs::read(f)?).ok_or(Bad("The pointer of the desktop could not be read".into()))?;
    Ok(png(SIDE, SIDE, &page))
}
