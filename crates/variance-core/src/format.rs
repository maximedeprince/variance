//! Number and P value formatting shared by results, tables and graphs.

use serde::{Deserialize, Serialize};

/// Style used to display P values and significance summaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PValueStyle {
    /// Four decimals, "<0.0001" below 0.0001, asterisks up to ****.
    #[default]
    Standard,
    /// Six decimals, "<0.000001" below 0.000001, asterisks up to ****.
    Detailed,
    /// APA: no leading zero, two or three decimals, "<.001", asterisks up to ***.
    Apa,
    /// NEJM: two or three decimals, "<0.001", asterisks up to ***.
    Nejm,
}

impl PValueStyle {
    /// All styles.
    pub const ALL: [PValueStyle; 4] =
        [PValueStyle::Standard, PValueStyle::Detailed, PValueStyle::Apa, PValueStyle::Nejm];

    /// Description shown in parameter dialogs.
    pub fn label(self) -> &'static str {
        match self {
            PValueStyle::Standard => "Standard: 4 decimals, * to ****",
            PValueStyle::Detailed => "Detailed: 6 decimals, * to ****",
            PValueStyle::Apa => "APA: no leading zero, * to ***",
            PValueStyle::Nejm => "NEJM: 2 or 3 decimals, * to ***",
        }
    }

    /// Short identifier.
    pub fn key(self) -> &'static str {
        match self {
            PValueStyle::Standard => "standard",
            PValueStyle::Detailed => "detailed",
            PValueStyle::Apa => "apa",
            PValueStyle::Nejm => "nejm",
        }
    }

    /// Parses an identifier.
    pub fn from_key(k: &str) -> PValueStyle {
        Self::ALL.into_iter().find(|s| s.key() == k).unwrap_or_default()
    }
}

/// Formats a P value.
pub fn format_p(p: f64, style: PValueStyle) -> String {
    if !p.is_finite() {
        return String::new();
    }
    match style {
        PValueStyle::Standard => {
            if p < 0.0001 {
                "<0.0001".into()
            } else {
                format!("{p:.4}")
            }
        }
        PValueStyle::Detailed => {
            if p < 0.000_001 {
                "<0.000001".into()
            } else {
                format!("{p:.6}")
            }
        }
        PValueStyle::Nejm => {
            if p < 0.001 {
                "<0.001".into()
            } else {
                journal_p(p)
            }
        }
        PValueStyle::Apa => {
            if p < 0.001 {
                "<.001".into()
            } else {
                // No leading zero: a probability cannot exceed 1.
                journal_p(p).replacen("0.", ".", 1)
            }
        }
    }
}

/// Formats a P value after its `prefix` ("P = "): "P = 0.0123", but "P < 0.0001" when it is
/// below the smallest value shown (the sign replaces the equals sign of the prefix).
pub fn format_p_after(prefix: &str, p: f64, style: PValueStyle) -> String {
    let value = format_p(p, style);
    let symbol = prefix.trim_end();
    match (symbol.strip_suffix('='), value.strip_prefix('<')) {
        (Some(name), Some(bound)) => format!("{name}<{}{bound}", &prefix[symbol.len()..]),
        _ => format!("{prefix}{value}"),
    }
}

/// P value of the journal styles (APA, NEJM), at least 0.001: three decimals below 0.1
/// (0.033, 0.002, and 0.049 told from 0.05), two decimals from 0.1 on (0.12).
fn journal_p(p: f64) -> String {
    let three = format!("{p:.3}");
    if three.parse::<f64>().unwrap_or(p) >= 0.1 { format!("{p:.2}") } else { three }
}

/// Significance summary (ns, *, **, ***, ****).
pub fn significance(p: f64, style: PValueStyle) -> &'static str {
    if !p.is_finite() {
        return "";
    }
    let four = matches!(style, PValueStyle::Standard | PValueStyle::Detailed);
    if four && p < 0.0001 {
        "****"
    } else if p < 0.001 {
        "***"
    } else if p < 0.01 {
        "**"
    } else if p < 0.05 {
        "*"
    } else {
        "ns"
    }
}

/// General display of a stored number (up to 10 significant digits, no trailing zeros).
pub fn format_general(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if !(1e-6..1e15).contains(&a) {
        return format!("{v:.6e}").replace('e', "E");
    }
    let s = format!("{v:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    // Limit to 10 significant digits.
    let digits = s.chars().filter(char::is_ascii_digit).count();
    if digits > 12 { format_sig(v, 10) } else { s }
}

/// Formats with `sig` significant digits (no scientific notation for usual magnitudes).
pub fn format_sig(v: f64, sig: usize) -> String {
    if !v.is_finite() {
        return if v.is_nan() {
            String::new()
        } else if v > 0.0 {
            "∞".into()
        } else {
            "-∞".into()
        };
    }
    if v == 0.0 {
        return "0".into();
    }
    let sig = sig.clamp(1, 15);
    let mag = v.abs().log10().floor() as i32;
    if !(-5..15).contains(&mag) {
        return format!("{:.*e}", sig - 1, v).replace('e', "e");
    }
    let decimals = (sig as i32 - 1 - mag).max(0) as usize;
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Formats with a fixed number of decimals.
pub fn format_fixed(v: f64, decimals: usize) -> String {
    if !v.is_finite() {
        return String::new();
    }
    format!("{v:.decimals$}")
}

/// Formats an interval `a to b`.
pub fn format_interval(a: f64, b: f64, sig: usize) -> String {
    if !a.is_finite() && !b.is_finite() {
        return "(Very wide)".into();
    }
    let fa = if a.is_finite() { format_sig(a, sig) } else { "???".into() };
    let fb = if b.is_finite() { format_sig(b, sig) } else { "???".into() };
    format!("{fa} to {fb}")
}

/// Days since 1970-01-01 → `YYYY-MM-DD`.
pub fn format_date(days: f64) -> String {
    let z = days.floor() as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// `YYYY-MM-DD` (or `DD/MM/YYYY` / `MM/DD/YYYY` per `day_first`) → days since 1970-01-01.
pub fn parse_date(s: &str, day_first: bool) -> Option<f64> {
    let parts: Vec<i64> =
        s.split(['-', '/', '.']).map(|p| p.trim().parse().ok()).collect::<Option<Vec<_>>>()?;
    if parts.len() != 3 {
        return None;
    }
    let (y, m, d) = if parts[0] > 31 {
        (parts[0], parts[1], parts[2])
    } else if day_first {
        (parts[2], parts[1], parts[0])
    } else {
        (parts[2], parts[0], parts[1])
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) as f64)
}

/// Encodes a text field for the companion CSV. The generated verification scripts
/// strip one leading apostrophe when reading it, including from literal apostrophes.
/// Signed numbers and single signs (common biological labels) remain readable.
#[must_use]
pub fn encode_csv_text(text: &str) -> std::borrow::Cow<'_, str> {
    let trimmed = text.trim_start();
    let prefix = match trimmed.as_bytes().first() {
        Some(b'=' | b'@') => true,
        Some(b'+' | b'-') if trimmed.len() > 1 => {
            !trimmed.trim_end().replace(',', ".").parse::<f64>().is_ok_and(f64::is_finite)
        }
        _ => false,
    };
    if prefix || text.starts_with(['\'', '\t', '\r', '\n']) {
        format!("'{text}").into()
    } else {
        text.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p_values() {
        assert_eq!(format_p(0.03321, PValueStyle::Standard), "0.0332");
        assert_eq!(format_p(0.00001, PValueStyle::Standard), "<0.0001");
        for (prefix, small, usual) in [
            ("P = ", "P < 0.0001", "P = 0.0332"),
            ("p=", "p<0.0001", "p=0.0332"),
            ("P ", "P <0.0001", "P 0.0332"),
            ("", "<0.0001", "0.0332"),
        ] {
            assert_eq!(format_p_after(prefix, 0.00001, PValueStyle::Standard), small);
            assert_eq!(format_p_after(prefix, 0.03321, PValueStyle::Standard), usual);
        }
        // The examples of the labels of the styles.
        for (pv, apa, nejm) in [
            (0.1234, ".12", "0.12"),
            (0.0332, ".033", "0.033"),
            (0.0021, ".002", "0.002"),
            (0.0002, "<.001", "<0.001"),
            (0.0498, ".050", "0.050"),
            (0.0996, ".10", "0.10"),
            (0.001, ".001", "0.001"),
            (1.0, "1.00", "1.00"),
        ] {
            assert_eq!(format_p(pv, PValueStyle::Apa), apa, "{pv}");
            assert_eq!(format_p(pv, PValueStyle::Nejm), nejm, "{pv}");
        }
        assert_eq!(significance(0.00005, PValueStyle::Standard), "****");
        assert_eq!(significance(0.00005, PValueStyle::Nejm), "***");
        assert_eq!(significance(0.2, PValueStyle::Standard), "ns");
    }

    #[test]
    fn numbers_and_dates() {
        assert_eq!(format_sig(1.234_567_89, 4), "1.235");
        assert_eq!(format_sig(1234567.0, 4), "1234567");
        assert_eq!(format_sig(0.000123456, 3), "0.000123");
        assert_eq!(format_general(2.5), "2.5");
        assert_eq!(format_date(0.0), "1970-01-01");
        let d = parse_date("2030-01-02", false).unwrap();
        assert_eq!(format_date(d), "2030-01-02");
        assert_eq!(parse_date("1/2/2030", true), parse_date("2030-02-01", false));
    }

    #[test]
    fn csv_formula_neutralization() {
        assert_eq!(encode_csv_text("=SUM(A1:A5)"), "'=SUM(A1:A5)");
        assert_eq!(encode_csv_text("=cmd|' /C calc'!A0"), "'=cmd|' /C calc'!A0");
        assert_eq!(encode_csv_text("+SUM(1,2)"), "'+SUM(1,2)");
        assert_eq!(encode_csv_text("-1+1"), "'-1+1");
        assert_eq!(encode_csv_text("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(encode_csv_text("\t=1+1"), "'\t=1+1");
        assert_eq!(encode_csv_text("\r=1+1"), "'\r=1+1");
        // A literal apostrophe survives decoding, even next to a protected label.
        assert_eq!(encode_csv_text("'=SUM(A1:A5)"), "''=SUM(A1:A5)");
        assert_eq!(encode_csv_text("  =1+1"), "'  =1+1");
        // Plain signed numbers and bare biological control signs stay unchanged.
        assert_eq!(encode_csv_text("-3.5"), "-3.5");
        assert_eq!(encode_csv_text("-3,5"), "-3,5");
        assert_eq!(encode_csv_text("+1.2e-4"), "+1.2e-4");
        assert_eq!(encode_csv_text("-"), "-");
        assert_eq!(encode_csv_text("+"), "+");
        assert_eq!(encode_csv_text("Control"), "Control");
        assert_eq!(encode_csv_text(""), "");
    }
}
