//! Dates and elapsed times in tables. A date is stored as days since 1970-01-01 (with a
//! fraction for the time of day) and an elapsed time as hours; this module reads them as
//! typed and writes them back.

use super::parse_number;

/// Ambiguous dates such as 1/2/2030 are read month first (2 January) when set; day first
/// otherwise (the application copies its preference here).
pub static MONTH_FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Days since 1970-01-01 of a date of the proleptic Gregorian calendar.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Short name of a month (1 = January).
fn month_name(m: i64) -> &'static str {
    const NAMES: [&str; 12] =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    NAMES[((m - 1).clamp(0, 11)) as usize]
}

/// A date (days since 1970-01-01) as "1 Jan", or as "Jan 2026" with `month_year`.
pub fn format_date_short(days: f64, month_year: bool) -> String {
    if !days.is_finite() {
        return String::new();
    }
    let (y, m, d) = civil_from_days(days.floor() as i64);
    if month_year { format!("{} {y}", month_name(m)) } else { format!("{d} {}", month_name(m)) }
}

/// Date (year, month, day) of a number of days since 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Reads a date — 2024-03-01, 01/03/2024 (day or month first, see [`MONTH_FIRST`]),
/// 1.3.2024, two-digit years, optionally followed by a time hh:mm[:ss] — as days since
/// 1970-01-01 (the time is the fraction of the day).
pub fn parse_date(s: &str) -> Option<f64> {
    let s = s.trim();
    let (date, time) = match s.split_once([' ', 'T']) {
        Some((d, t)) => (d, Some(t.trim())),
        None => (s, None),
    };
    let parts: Vec<&str> = date.split(['-', '/', '.']).collect();
    if parts.len() != 3
        || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let n: Vec<i64> = parts.iter().map(|p| p.parse().unwrap_or(0)).collect();
    let (y, m, d) = if parts[0].len() == 4 {
        (n[0], n[1], n[2])
    } else {
        let year = if parts[2].len() <= 2 {
            if n[2] < 70 { 2000 + n[2] } else { 1900 + n[2] }
        } else {
            n[2]
        };
        if MONTH_FIRST.load(std::sync::atomic::Ordering::Relaxed) {
            (year, n[0], n[1])
        } else {
            (year, n[1], n[0])
        }
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Reject 31 April and the like.
    let days = days_from_civil(y, m, d);
    if civil_from_days(days) != (y, m, d) {
        return None;
    }
    let fraction = match time {
        Some(t) if !t.is_empty() => parse_elapsed(t)? / 24.0,
        _ => 0.0,
    };
    Some(days as f64 + fraction)
}

/// Writes a date stored as days since 1970-01-01: 2024-03-01 (with hh:mm when it has a
/// time).
pub fn format_date(days: f64) -> String {
    if !days.is_finite() {
        return String::new();
    }
    let whole = days.floor();
    let (y, m, d) = civil_from_days(whole as i64);
    let minutes = ((days - whole) * 1440.0).round() as i64;
    if minutes == 0 || minutes == 1440 {
        format!("{y:04}-{m:02}-{d:02}")
    } else {
        format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", minutes / 60, minutes % 60)
    }
}

/// Reads an elapsed time — h:mm, h:mm:ss, or a number of hours — as hours.
pub fn parse_elapsed(s: &str) -> Option<f64> {
    let s = s.trim();
    if !s.contains(':') {
        return parse_number(s);
    }
    let negative = s.starts_with('-');
    let parts: Vec<&str> = s.trim_start_matches('-').split(':').collect();
    if parts.len() > 3 || parts.iter().any(|p| p.trim().is_empty()) {
        return None;
    }
    let mut hours = 0.0;
    for (k, p) in parts.iter().enumerate() {
        let v = parse_number(p)?;
        hours += v / 60f64.powi(k as i32);
    }
    Some(if negative { -hours } else { hours })
}

/// Writes hours as h:mm (h:mm:ss when there are seconds).
pub fn format_elapsed(hours: f64) -> String {
    if !hours.is_finite() {
        return String::new();
    }
    let sign = if hours < 0.0 { "-" } else { "" };
    let total = (hours.abs() * 3600.0).round() as i64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if s == 0 { format!("{sign}{h}:{m:02}") } else { format!("{sign}{h}:{m:02}:{s:02}") }
}
