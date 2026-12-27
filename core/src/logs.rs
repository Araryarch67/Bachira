//! What Sober writes down while Roblox runs. Only a few lines are looked at.
use crate::{files, paths};

/// the graphics card Roblox used last
pub fn card() -> String {
    let text = files::read_text(&paths::logs().join("latest.log")).unwrap_or_default();
    let mut names = text.lines().filter_map(|l| l.split_once("Vulkan Device: ")).map(|(_, n)| n.trim());
    names.rfind(|n| n.contains(|c: char| c.is_ascii_alphabetic()) && !["Vendor", "Driver", "API"].iter().any(|x| n.starts_with(x))).unwrap_or("").into()
}

/// the time at the start of a line of Roblox, in seconds since 1970
pub fn clock(line: &str) -> Option<i64> {
    let t = line.split_once("Roblox: ")?.1.get(..19)?;
    let n = |a: usize, b: usize| t.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    // days since 1970, counting years from March so that the leap day comes last
    let y = if m <= 2 { y - 1 } else { y };
    let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468;
    Some(days * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)?)
}
