//! Layout of the notes of info sheets for printing and exports: light markup (bold,
//! italic, underline, scripts, size, color, fixed width, web links), left, right and
//! first-line indents, tab stops, line spacing and word wrap.

use crate::display::{DisplayList, Font, HAlign, Stroke, Tag, VAlign};
use crate::metrics::char_advances;
use variance_core::info::NotesFormat;
use variance_core::markup::{self, RunStyle, Script};
use variance_core::style::Color;

/// Color of web links.
pub const LINK_COLOR: Color = Color::rgb(0x05, 0x63, 0xC1);

/// Points per inch.
const PT: f32 = 72.0;

/// A piece of a line drawn with one font.
#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    /// Offset from the left edge of the text column (points).
    pub x: f32,
    /// Text.
    pub text: String,
    /// Font.
    pub font: Font,
    /// Color.
    pub color: Color,
    /// Underlined (underline markup or web link).
    pub underline: bool,
    /// Baseline shift, positive upwards (superscripts and subscripts).
    pub rise: f32,
    /// Width (points).
    pub width: f32,
}

/// A laid-out line.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Line {
    /// Fragments, left to right.
    pub fragments: Vec<Fragment>,
    /// Distance from the top of the line to its baseline.
    pub baseline: f32,
    /// Height of the line, line spacing included.
    pub height: f32,
}

/// Font, color and position of a run.
struct RunLook {
    font: Font,
    color: Color,
    underline: bool,
    rise: f32,
    /// Size before the reduction of scripts, for the line height.
    base: f32,
}

/// The font, color and position of a run of text in the format of the notes.
fn look(style: &RunStyle, f: &NotesFormat) -> RunLook {
    let base = style.size.unwrap_or(f.size).max(1.0);
    let family = if style.mono { "Courier New" } else { f.font.family() };
    let size = if style.script == Script::Normal { base } else { base * 0.7 };
    let font = Font {
        family: family.to_string(),
        size,
        bold: style.bold || f.bold,
        italic: style.italic || f.italic,
    };
    let color = if style.link { LINK_COLOR } else { style.color.unwrap_or(f.color) };
    let rise = match style.script {
        Script::Normal => 0.0,
        Script::Super => base * 0.35,
        Script::Sub => -base * 0.15,
    };
    RunLook { font, color, underline: style.underline || style.link, rise, base }
}

/// A character with its run and advance.
struct Glyph {
    c: char,
    run: usize,
    width: f32,
}

/// Lays out the notes in a column `width` points wide.
pub fn layout(text: &str, f: &NotesFormat, width: f32) -> Vec<Line> {
    let mut f = f.clone();
    f.clamp();
    let mut looks: Vec<RunLook> = Vec::new();
    let mut paragraphs: Vec<Vec<Glyph>> = vec![Vec::new()];
    for (run, style) in markup::runs(text) {
        let l = look(&style, &f);
        let advances = char_advances(&run, &l.font);
        let k = looks.len();
        looks.push(l);
        for (c, width) in run.chars().zip(advances) {
            match c {
                '\n' => paragraphs.push(Vec::new()),
                '\r' => {}
                _ => {
                    if let Some(p) = paragraphs.last_mut() {
                        p.push(Glyph { c, run: k, width });
                    }
                }
            }
        }
    }
    let geometry = Geometry {
        left: f.left_indent * PT,
        first: f.paragraph_indent * PT,
        usable: (width - (f.left_indent + f.right_indent) * PT).max(36.0),
        tab: (f.tab_spacing * PT).max(3.6),
        spacing: f.line_spacing,
        empty: f.size,
    };
    let mut lines = Vec::new();
    for p in &paragraphs {
        paragraph(p, &looks, &geometry, &mut lines);
    }
    lines
}

/// The layout of the lines of a paragraph: margins, indents, tab stops and spacing.
struct Geometry {
    left: f32,
    first: f32,
    usable: f32,
    tab: f32,
    spacing: f32,
    empty: f32,
}

/// Breaks a paragraph into lines (greedy, at spaces and tabs; a word longer than the
/// column is cut).
fn paragraph(glyphs: &[Glyph], looks: &[RunLook], g: &Geometry, out: &mut Vec<Line>) {
    if glyphs.is_empty() {
        out.push(line(&[], &[], looks, g, 0.0));
        return;
    }
    let mut start = 0;
    let mut first = true;
    while start < glyphs.len() {
        let indent = if first { g.first } else { 0.0 };
        let avail = (g.usable - indent).max(18.0);
        let mut x = 0.0;
        let mut xs = Vec::new();
        let mut last_break = None;
        let mut i = start;
        while i < glyphs.len() {
            let gl = &glyphs[i];
            let w = if gl.c == '\t' {
                // Next tab stop, measured from the left edge of the column.
                let pos = g.left + indent + x;
                ((pos / g.tab).floor() + 1.0) * g.tab - pos
            } else {
                gl.width
            };
            if x + w > avail && i > start && gl.c != ' ' {
                break;
            }
            xs.push(x);
            x += w;
            if gl.c == ' ' || gl.c == '\t' {
                last_break = Some(i + 1);
            }
            i += 1;
        }
        let end = if i >= glyphs.len() {
            glyphs.len()
        } else {
            last_break.filter(|&b| b > start).unwrap_or(i.max(start + 1))
        };
        out.push(line(&glyphs[start..end], &xs[..end - start], looks, g, g.left + indent));
        start = end;
        first = false;
    }
}

/// Groups the glyphs of a line into fragments and computes its height.
fn line(glyphs: &[Glyph], xs: &[f32], looks: &[RunLook], g: &Geometry, x0: f32) -> Line {
    let mut fragments: Vec<Fragment> = Vec::new();
    let mut base: f32 = 0.0;
    let mut open = false;
    for (gl, &x) in glyphs.iter().zip(xs) {
        let l = &looks[gl.run];
        base = base.max(l.base);
        if gl.c == '\t' {
            open = false;
            continue;
        }
        match fragments.last_mut() {
            Some(fr)
                if open
                    && fr.font == l.font
                    && fr.color == l.color
                    && fr.rise == l.rise
                    && fr.underline == l.underline =>
            {
                fr.text.push(gl.c);
                fr.width += gl.width;
            }
            _ => {
                fragments.push(Fragment {
                    x: x0 + x,
                    text: gl.c.to_string(),
                    font: l.font.clone(),
                    color: l.color,
                    underline: l.underline,
                    rise: l.rise,
                    width: gl.width,
                });
                open = true;
            }
        }
    }
    // Spaces at the end of a line are not drawn (nor underlined).
    while let Some(fr) = fragments.last_mut() {
        let trimmed = fr.text.trim_end_matches(' ');
        if trimmed.len() == fr.text.len() {
            break;
        }
        let removed = fr.text.len() - trimmed.len();
        let per = char_advances(" ", &fr.font).first().copied().unwrap_or(0.0);
        fr.width = (fr.width - per * removed as f32).max(0.0);
        fr.text.truncate(trimmed.len());
        if fr.text.is_empty() {
            fragments.pop();
        } else {
            break;
        }
    }
    let base = if base > 0.0 { base } else { g.empty };
    let height = base * 1.2 * g.spacing;
    Line { fragments, baseline: height - base * 0.3, height }
}

/// Draws a line whose top is at `y`, the column starting at `x`.
pub fn draw_line(dl: &mut DisplayList, line: &Line, x: f32, y: f32) {
    for fr in &line.fragments {
        let by = y + line.baseline - fr.rise;
        dl.text(
            x + fr.x,
            by,
            fr.text.clone(),
            fr.font.clone(),
            fr.color,
            HAlign::Left,
            VAlign::Baseline,
            0.0,
            Tag::None,
        );
        if fr.underline {
            let uy = by + fr.font.size * 0.12;
            dl.line(
                (x + fr.x, uy),
                (x + fr.x + fr.width, uy),
                Stroke::solid(fr.color, (fr.font.size * 0.06).max(0.4)),
                Tag::None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_indents_tabs_and_wrapping() {
        let f = NotesFormat {
            left_indent: 1.0,
            paragraph_indent: 0.5,
            tab_spacing: 1.0,
            ..Default::default()
        };
        let lines = layout("<b>Bold</b> and CO<sub>2</sub>\ta\n\nnext", &f, 500.0);
        assert_eq!(lines.len(), 3);
        let first = &lines[0];
        // First line: left indent + paragraph indent.
        assert_eq!(first.fragments[0].x, 108.0);
        assert!(first.fragments[0].font.bold && first.fragments[0].text == "Bold");
        let sub = first.fragments.iter().find(|fr| fr.text == "2").unwrap();
        assert!(sub.rise < 0.0 && sub.font.size < 11.0);
        // The tab moves "a" to the next stop (multiple of 72 pt from the column edge).
        let a = first.fragments.last().unwrap();
        assert_eq!(a.text, "a");
        assert_eq!(a.x % 72.0, 0.0);
        // Empty paragraph, then a paragraph without first-line indent override.
        assert!(lines[1].fragments.is_empty());
        assert_eq!(lines[2].fragments[0].x, 108.0);
        // Long text wraps inside the column, continuation lines at the left indent.
        let long = "word ".repeat(80);
        let wrapped = layout(&long, &f, 300.0);
        assert!(wrapped.len() > 3);
        assert_eq!(wrapped[1].fragments[0].x, 72.0);
        for l in &wrapped {
            let right = l.fragments.last().map_or(0.0, |fr| fr.x + fr.width);
            assert!(right <= 300.0 + 0.01, "{right}");
        }
        // Double spacing doubles the line height.
        let double = NotesFormat { line_spacing: 2.0, ..Default::default() };
        assert!(
            (layout("x", &double, 300.0)[0].height - 2.0 * layout("x", &f, 300.0)[0].height).abs()
                < 1e-3
        );
    }

    #[test]
    fn links_are_blue_and_underlined() {
        let lines = layout("see https://example.org now", &NotesFormat::default(), 400.0);
        let link = lines[0].fragments.iter().find(|fr| fr.text.starts_with("https")).unwrap();
        assert!(link.underline && link.color == LINK_COLOR);
        let mut dl = DisplayList::new(500.0, 500.0, None);
        draw_line(&mut dl, &lines[0], 40.0, 40.0);
        assert!(dl.items.len() >= 4); // three fragments and one underline
    }
}
