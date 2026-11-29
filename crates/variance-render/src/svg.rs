//! SVG export.

use crate::display::{DisplayList, HAlign, Prim, Stroke};
use std::fmt::Write;
use variance_core::style::Color;

/// A color as `rgb(r,g,b)`.
fn color(c: Color) -> String {
    format!("rgb({},{},{})", c.r, c.g, c.b)
}

/// The opacity attribute `name` of a color; empty for an opaque color.
fn alpha_attr(name: &str, c: Color) -> String {
    if c.a == 255 { String::new() } else { format!(" {name}=\"{:.3}\"", c.a as f32 / 255.0) }
}

/// The fill attributes of a shape (`none` without fill).
fn fill_attrs(fill: Option<Color>) -> String {
    match fill {
        Some(c) if c.a > 0 => format!(" fill=\"{}\"{}", color(c), alpha_attr("fill-opacity", c)),
        _ => " fill=\"none\"".to_string(),
    }
}

/// The stroke attributes of a shape: color, opacity, width and dash pattern.
fn stroke_attrs(st: Option<&Stroke>) -> String {
    match st {
        Some(s) if s.width > 0.0 && s.color.a > 0 => {
            let mut a = format!(
                " stroke=\"{}\" stroke-width=\"{:.2}\"{}",
                color(s.color),
                s.width,
                alpha_attr("stroke-opacity", s.color)
            );
            if !s.dash.is_empty() {
                let d: Vec<String> = s.dash.iter().map(|v| format!("{v:.2}")).collect();
                let _ = write!(a, " stroke-dasharray=\"{}\"", d.join(","));
            }
            a.push_str(" stroke-linejoin=\"round\" stroke-linecap=\"butt\"");
            a
        }
        _ => " stroke=\"none\"".to_string(),
    }
}

/// Escapes XML special characters.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The points attribute of a polyline or polygon.
fn points(pts: &[(f32, f32)]) -> String {
    pts.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ")
}

/// Converts a display list to an SVG document.
pub fn to_svg(dl: &DisplayList) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.2}pt\" height=\"{:.2}pt\" viewBox=\"0 0 {:.2} {:.2}\">",
        dl.width, dl.height, dl.width, dl.height
    );
    if let Some(bg) = dl.background {
        let _ = writeln!(
            s,
            "<rect x=\"0\" y=\"0\" width=\"{:.2}\" height=\"{:.2}\"{}/>",
            dl.width,
            dl.height,
            fill_attrs(Some(bg))
        );
    }
    for it in &dl.items {
        match &it.prim {
            Prim::Image { x, y, w, h, data } => match crate::picture::data_uri(data) {
                Some(uri) => {
                    let _ = writeln!(
                        s,
                        "<image x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" preserveAspectRatio=\"none\" href=\"{uri}\"/>"
                    );
                }
                None => {
                    let _ = writeln!(
                        s,
                        "<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"rgb(225,225,225)\"/>"
                    );
                }
            },
            Prim::Line { points: p, stroke } => {
                let _ = writeln!(
                    s,
                    "<polyline points=\"{}\" fill=\"none\"{}/>",
                    points(p),
                    stroke_attrs(Some(stroke))
                );
            }
            Prim::Polygon { points: p, fill, stroke } => {
                let _ = writeln!(
                    s,
                    "<polygon points=\"{}\"{}{}/>",
                    points(p),
                    fill_attrs(*fill),
                    stroke_attrs(stroke.as_ref())
                );
            }
            Prim::Rect { x, y, w, h, fill, stroke } => {
                if fill.is_some_and(|c| c.a == 0) && stroke.is_none() {
                    continue;
                }
                let _ = writeln!(
                    s,
                    "<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\"{}{}/>",
                    fill_attrs(*fill),
                    stroke_attrs(stroke.as_ref())
                );
            }
            Prim::Circle { cx, cy, r, fill, stroke } => {
                let _ = writeln!(
                    s,
                    "<circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\"{}{}/>",
                    fill_attrs(*fill),
                    stroke_attrs(stroke.as_ref())
                );
            }
            Prim::Text { .. } => text_element(&mut s, &it.prim),
        }
    }
    s.push_str("</svg>\n");
    s
}

/// A text element, anchored and rotated as the primitive asks.
fn text_element(s: &mut String, prim: &Prim) {
    let Prim::Text { x, y, text, font, color: c, halign, valign, angle } = prim else {
        return;
    };
    let anchor = match halign {
        HAlign::Left => "start",
        HAlign::Center => "middle",
        HAlign::Right => "end",
    };
    // Baseline offset computed explicitly for maximal renderer compatibility.
    let dy = crate::metrics::baseline_drop(font, *valign);
    let transform = if *angle == 0.0 {
        String::new()
    } else {
        format!(" transform=\"rotate({:.2} {x:.2} {y:.2})\"", -angle)
    };
    let _ = writeln!(
        s,
        "<text x=\"{x:.2}\" y=\"{:.2}\" font-family=\"{}, {}\" font-size=\"{:.2}\"{}{} text-anchor=\"{anchor}\" fill=\"{}\"{}{}>{}</text>",
        y + dy,
        escape(&font.family),
        match crate::metrics::font_category(&font.family) {
            crate::metrics::FontCategory::Mono => "Courier, monospace",
            crate::metrics::FontCategory::Serif => "Times New Roman, Times, serif",
            crate::metrics::FontCategory::Sans => "Helvetica, sans-serif",
        },
        font.size,
        if font.bold { " font-weight=\"bold\"" } else { "" },
        if font.italic { " font-style=\"italic\"" } else { "" },
        color(*c),
        alpha_attr("fill-opacity", *c),
        transform,
        escape(text)
    );
}
