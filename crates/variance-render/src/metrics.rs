//! Text metrics. Widths follow the standard PDF Type 1 font metrics: Helvetica (Arial and
//! sans-serif), Times (Times New Roman, Georgia, and serif), and Courier (Courier New and
//! fixed-width), keeping layout consistent across screen and every export format.

use crate::display::{Font, HAlign, VAlign};

/// Standard graph font families offered in pickers across all platforms.
pub const GRAPH_FONTS: &[&str] = &[
    "Arial",
    "Helvetica",
    "Times New Roman",
    "Georgia",
    "Calibri",
    "Verdana",
    "Segoe UI",
    "Cambria",
    "Garamond",
    "Courier New",
    "Consolas",
];

/// Generic typographic family used to select PDF/PostScript base fonts and metric tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontCategory {
    /// Sans-serif (Helvetica / Arial metrics).
    Sans,
    /// Serif (Times-Roman / Times New Roman metrics).
    Serif,
    /// Fixed-width (Courier / Courier New metrics).
    Mono,
}

/// Advance widths of ASCII 32..=126 in Times-Roman, in 1/1000 em (Adobe AFM).
const TIMES_WIDTHS: [u16; 95] = [
    250, 333, 408, 500, 500, 833, 778, 180, 333, 333, 500, 564, 250, 333, 250,
    278, // ' '..'/'
    500, 500, 500, 500, 500, 500, 500, 500, 500, 500, // digits
    278, 278, 564, 564, 564, 444, 921, // ':'..'@'
    722, 667, 667, 722, 611, 556, 722, 722, 333, 389, 722, 611, 889, 722, 722, 556, 722, 667, 556,
    611, 722, 722, 944, 722, 722, 611, // A-Z
    333, 278, 333, 469, 500, 333, // '['..'`'
    444, 500, 444, 500, 444, 333, 500, 500, 278, 278, 500, 278, 778, 500, 500, 500, 500, 333, 389,
    278, 500, 500, 722, 500, 500, 444, // a-z
    480, 200, 480, 541, // '{'..'~'
];

/// Advance widths of ASCII 32..=126 in Times-Bold, in 1/1000 em (Adobe AFM).
const TIMES_BOLD_WIDTHS: [u16; 95] = [
    250, 333, 555, 500, 500, 1000, 833, 278, 333, 333, 500, 570, 250, 333, 250,
    278, // ' '..'/'
    500, 500, 500, 500, 500, 500, 500, 500, 500, 500, // digits
    333, 333, 570, 570, 570, 500, 930, // ':'..'@'
    722, 667, 722, 722, 667, 611, 778, 778, 389, 500, 778, 667, 944, 722, 778, 611, 778, 722, 556,
    667, 722, 722, 1000, 722, 722, 667, // A-Z
    333, 278, 333, 581, 500, 333, // '['..'`'
    500, 556, 444, 556, 444, 333, 500, 556, 278, 333, 556, 278, 833, 556, 500, 556, 556, 444, 389,
    333, 556, 500, 722, 500, 500, 444, // a-z
    394, 220, 394, 520, // '{'..'~'
];

/// Advance widths of ASCII 32..=126 in 1/1000 em.
const WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278,
    278, // ' '..'/'
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // digits
    278, 278, 584, 584, 584, 556, 1015, // ':'..'@'
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667,
    611, 722, 667, 944, 667, 667, 611, // A-Z
    278, 278, 278, 469, 556, 333, // '['..'`'
    556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500,
    278, 556, 500, 722, 500, 500, 500, // a-z
    334, 260, 334, 584, // '{'..'~'
];

/// Advance widths of ASCII 32..=126 in Helvetica-Bold, in 1/1000 em.
const BOLD_WIDTHS: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278,
    278, // ' '..'/'
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // digits
    333, 333, 584, 584, 584, 611, 975, // ':'..'@'
    722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667,
    611, 722, 667, 944, 667, 667, 611, // A-Z
    333, 278, 333, 584, 556, 333, // '['..'`'
    556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389, 556,
    333, 611, 556, 778, 556, 556, 500, // a-z
    389, 280, 389, 584, // '{'..'~'
];

/// Greek letters and mathematical symbols drawn with the standard Symbol font in PDF
/// and PostScript (Helvetica has no such glyphs): Unicode character, code in the Symbol
/// font encoding, advance width in 1/1000 em (Symbol AFM).
const SYMBOLS: &[(char, u8, u16)] = &[
    ('Α', 0x41, 722),
    ('Β', 0x42, 667),
    ('Γ', 0x47, 603),
    ('Δ', 0x44, 612),
    ('∆', 0x44, 612),
    ('Ε', 0x45, 611),
    ('Ζ', 0x5A, 611),
    ('Η', 0x48, 722),
    ('Θ', 0x51, 741),
    ('Ι', 0x49, 333),
    ('Κ', 0x4B, 722),
    ('Λ', 0x4C, 686),
    ('Μ', 0x4D, 889),
    ('Ν', 0x4E, 722),
    ('Ξ', 0x58, 645),
    ('Ο', 0x4F, 722),
    ('Π', 0x50, 768),
    ('Ρ', 0x52, 556),
    ('Σ', 0x53, 592),
    ('Τ', 0x54, 611),
    ('Υ', 0x55, 690),
    ('Φ', 0x46, 763),
    ('Χ', 0x43, 722),
    ('Ψ', 0x59, 795),
    ('Ω', 0x57, 768),
    ('\u{2126}', 0x57, 768),
    ('μ', 0x6D, 576),
    ('α', 0x61, 631),
    ('β', 0x62, 549),
    ('γ', 0x67, 411),
    ('δ', 0x64, 494),
    ('ε', 0x65, 439),
    ('ζ', 0x7A, 494),
    ('η', 0x68, 603),
    ('θ', 0x71, 521),
    ('ι', 0x69, 329),
    ('κ', 0x6B, 549),
    ('λ', 0x6C, 549),
    ('ν', 0x6E, 521),
    ('ξ', 0x78, 493),
    ('ο', 0x6F, 549),
    ('π', 0x70, 549),
    ('ρ', 0x72, 549),
    ('ς', 0x56, 439),
    ('σ', 0x73, 603),
    ('τ', 0x74, 439),
    ('υ', 0x75, 576),
    ('φ', 0x66, 521),
    ('χ', 0x63, 549),
    ('ψ', 0x79, 686),
    ('ω', 0x77, 686),
    ('ϕ', 0x6A, 603),
    ('≤', 0xA3, 549),
    ('≥', 0xB3, 549),
    ('≠', 0xB9, 549),
    ('≈', 0xBB, 549),
    ('≡', 0xBA, 549),
    ('∞', 0xA5, 713),
    ('√', 0xD6, 549),
    ('∑', 0xE5, 713),
    ('∏', 0xD5, 823),
    ('∫', 0xF2, 274),
    ('∂', 0xB6, 494),
    ('∇', 0xD1, 713),
    ('→', 0xAE, 987),
    ('←', 0xAC, 987),
    ('↑', 0xAD, 603),
    ('↓', 0xAF, 603),
    ('↔', 0xAB, 1042),
    ('⇒', 0xDE, 987),
    ('⇔', 0xDB, 1042),
    ('∈', 0xCE, 713),
    ('∉', 0xCF, 713),
    ('∀', 0x22, 713),
    ('∃', 0x24, 549),
    ('∝', 0xB5, 713),
    ('′', 0xA2, 247),
    ('″', 0xB2, 411),
    ('⋅', 0xD7, 250),
    ('∩', 0xC7, 768),
    ('∪', 0xC8, 768),
    ('⊂', 0xCC, 713),
    ('⊃', 0xC9, 713),
    ('∅', 0xC6, 823),
    ('∠', 0xD0, 768),
    ('ℵ', 0xC0, 823),
    ('♣', 0xA7, 753),
    ('♦', 0xA8, 753),
    ('♥', 0xA9, 753),
    ('♠', 0xAA, 753),
    ('◊', 0xE0, 494),
];

/// Code of a character in the Symbol font encoding, for glyphs Helvetica lacks.
pub fn symbol_code(c: char) -> Option<u8> {
    SYMBOLS.iter().find(|s| s.0 == c).map(|s| s.1)
}

/// Splits text into runs drawn with Helvetica (`false`) or with the Symbol font (`true`).
pub fn font_runs(text: &str) -> Vec<(bool, String)> {
    let mut runs: Vec<(bool, String)> = Vec::new();
    for c in text.chars() {
        let symbol = symbol_code(c).is_some();
        match runs.last_mut() {
            Some((s, run)) if *s == symbol => run.push(c),
            _ => runs.push((symbol, c.to_string())),
        }
    }
    runs
}

/// Width of a single character in em units.
fn char_width(c: char) -> f32 {
    let code = c as u32;
    if let Some(s) = SYMBOLS.iter().find(|s| s.0 == c) {
        s.2 as f32 / 1000.0
    } else if (32..=126).contains(&code) {
        WIDTHS[(code - 32) as usize] as f32 / 1000.0
    } else if c == '−' || c == '–' {
        0.584
    } else if c == '—' || c == '…' {
        1.0
    } else if c.is_alphabetic() {
        0.6
    } else {
        0.556
    }
}

/// Whether a family uses the fixed-width Courier metrics (and the Courier fonts of PDF and
/// PostScript): Courier, Courier New, any "mono" family, Consolas.
pub fn is_monospace(family: &str) -> bool {
    let f = family.to_ascii_lowercase();
    f.contains("courier") || f.contains("mono") || f.contains("consolas")
}

/// Whether a family uses serif metrics (Times-Roman in PDF and PostScript): Times, Times New
/// Roman, Georgia, Cambria, Garamond, Palatino, or any family containing "serif" (excluding
/// "sans-serif").
pub fn is_serif(family: &str) -> bool {
    let f = family.to_ascii_lowercase();
    f.contains("times")
        || f.contains("georgia")
        || f.contains("cambria")
        || f.contains("garamond")
        || f.contains("palatino")
        || (f.contains("serif") && !f.contains("sans"))
}

/// Generic typographic category of a font family name.
pub fn font_category(family: &str) -> FontCategory {
    if is_monospace(family) {
        FontCategory::Mono
    } else if is_serif(family) {
        FontCategory::Serif
    } else {
        FontCategory::Sans
    }
}

/// Advance of a character in em (Courier: 0.6 for every glyph it has; Times AFM for serif;
/// Helvetica AFM for sans-serif; Greek letters and symbols always come from the Symbol font).
fn advance(c: char, cat: FontCategory, bold: bool) -> f32 {
    let code = c as u32;
    if symbol_code(c).is_some() {
        return char_width(c);
    }
    match cat {
        FontCategory::Mono => 0.6,
        FontCategory::Serif => {
            if (32..=126).contains(&code) {
                let table = if bold { &TIMES_BOLD_WIDTHS } else { &TIMES_WIDTHS };
                table[(code - 32) as usize] as f32 / 1000.0
            } else {
                char_width(c) * if bold { 1.04 } else { 0.94 }
            }
        }
        FontCategory::Sans => {
            if bold && (32..=126).contains(&code) {
                BOLD_WIDTHS[(code - 32) as usize] as f32 / 1000.0
            } else if bold {
                char_width(c) * 1.06
            } else {
                char_width(c)
            }
        }
    }
}

/// Advance width (points) of each character, consistent with [`text_width`].
pub fn char_advances(text: &str, font: &Font) -> Vec<f32> {
    let cat = font_category(&font.family);
    text.chars().map(|c| advance(c, cat, font.bold) * font.size).collect()
}

/// Width of a string in points.
pub fn text_width(text: &str, font: &Font) -> f32 {
    let cat = font_category(&font.family);
    let w: f32 = text.chars().map(|c| advance(c, cat, font.bold)).sum();
    w * font.size
}

/// Ascent (cap height area) as a fraction of the font size.
pub const ASCENT: f32 = 0.72;
/// Descent as a fraction of the font size.
pub const DESCENT: f32 = 0.21;

/// Offsets of the start of the baseline of a text from its anchor point, in a Y-down space:
/// along the baseline, from the horizontal alignment, and down across it, from the vertical
/// alignment (see [`baseline_drop`]).
pub(crate) fn baseline_offsets(
    text: &str,
    font: &Font,
    halign: HAlign,
    valign: VAlign,
) -> (f32, f32) {
    let tw = text_width(text, font);
    let ox = match halign {
        HAlign::Left => 0.0,
        HAlign::Center => -tw / 2.0,
        HAlign::Right => -tw,
    };
    (ox, baseline_drop(font, valign))
}

/// Distance from the anchor point of a text down to its baseline, from its vertical
/// alignment.
pub(crate) fn baseline_drop(font: &Font, valign: VAlign) -> f32 {
    match valign {
        VAlign::Top => font.size * ASCENT,
        VAlign::Middle => font.size * (ASCENT - DESCENT) / 2.0,
        VAlign::Baseline => 0.0,
        VAlign::Bottom => -font.size * DESCENT,
    }
}

/// Axis-aligned bounding box `(x0, y0, x1, y1)` of a text item.
pub fn text_bounds(
    x: f32,
    y: f32,
    text: &str,
    font: &Font,
    halign: HAlign,
    valign: VAlign,
    angle: f32,
) -> (f32, f32, f32, f32) {
    let w = text_width(text, font);
    let h = font.size * (ASCENT + DESCENT);
    let left = match halign {
        HAlign::Left => 0.0,
        HAlign::Center => -w / 2.0,
        HAlign::Right => -w,
    };
    let top = match valign {
        VAlign::Top => 0.0,
        VAlign::Middle => -h / 2.0,
        VAlign::Baseline => -font.size * ASCENT,
        VAlign::Bottom => -h,
    };
    let corners = [(left, top), (left + w, top), (left, top + h), (left + w, top + h)];
    let (s, c) = (-angle).to_radians().sin_cos();
    let pts: Vec<(f32, f32)> =
        corners.iter().map(|&(u, v)| (x + u * c - v * s, y + u * s + v * c)).collect();
    let x0 = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let x1 = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let y0 = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let y1 = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    (x0, y0, x1, y1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths() {
        let f = Font::new("Arial", 10.0);
        assert!((text_width("0", &f) - 5.56).abs() < 1e-4);
        assert!(text_width("WWW", &f) > text_width("iii", &f));
        let (x0, _, x1, _) = text_bounds(0.0, 0.0, "abc", &f, HAlign::Center, VAlign::Middle, 0.0);
        assert!((x0 + x1).abs() < 1e-4);
        // Greek letters use the Symbol font and its widths.
        assert_eq!(symbol_code('α'), Some(0x61));
        assert!((text_width("α", &f) - 6.31).abs() < 1e-4);
        assert_eq!(
            font_runs("EC50 ± SD, α = 0.05"),
            vec![
                (false, "EC50 ± SD, ".to_string()),
                (true, "α".to_string()),
                (false, " = 0.05".to_string())
            ]
        );
        // Serif families use Times-Roman AFM metrics and export with Times in PDF/EPS/SVG.
        let times = Font::new("Times New Roman", 10.0);
        assert_eq!(font_category("Times New Roman"), FontCategory::Serif);
        assert_eq!(font_category("Georgia"), FontCategory::Serif);
        assert_eq!(font_category("Consolas"), FontCategory::Mono);
        assert!((text_width("0", &times) - 5.0).abs() < 1e-4);
        assert!(text_width("iii", &times) != text_width("iii", &f));
        let mut dl = crate::display::DisplayList::new(100.0, 40.0, None);
        dl.text(
            10.0,
            20.0,
            "Sample",
            times,
            variance_core::style::Color::BLACK,
            HAlign::Left,
            VAlign::Baseline,
            0.0,
            crate::display::Tag::None,
        );
        let svg = crate::svg::to_svg(&dl);
        assert!(svg.contains("Times New Roman") && svg.contains("serif"));
        let eps = crate::eps::to_eps(&dl);
        assert!(eps.contains("/Times-Roman"));
        let pdf = crate::pdf::to_pdf(&dl);
        assert!(pdf.windows(11).any(|w| w == b"Times-Roman"));
    }
}
