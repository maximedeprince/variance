//! Encapsulated PostScript export (standard Helvetica fonts).

use crate::display::{DisplayList, HAlign, Prim, Stroke, VAlign};
use crate::metrics::{ASCENT, DESCENT, font_runs, symbol_code, text_width};
use std::fmt::Write;
use variance_core::style::Color;

/// A PostScript string literal of `s`: parentheses and backslashes escaped, the minus sign written
/// as a hyphen, other characters outside ASCII replaced by `?`.
fn ps_string(s: &str) -> String {
    let mut out = String::from("(");
    for c in s.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '−' => out.push('-'),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push('?'),
        }
    }
    out.push(')');
    out
}

/// Upper-case hexadecimal digits of the bytes, two per byte (PostScript `<…>` strings).
fn hex_digits(bytes: impl IntoIterator<Item = u8>) -> String {
    let mut hex = String::new();
    for b in bytes {
        let _ = write!(hex, "{b:02X}");
    }
    hex
}

/// Sets the current color (RGB).
fn set_color(s: &mut String, c: Color) {
    let _ = writeln!(
        s,
        "{:.3} {:.3} {:.3} setrgbcolor",
        c.r as f32 / 255.0,
        c.g as f32 / 255.0,
        c.b as f32 / 255.0
    );
}

/// Sets the color, the width and the dash pattern of the lines.
fn set_stroke(s: &mut String, st: &Stroke) {
    set_color(s, st.color);
    let _ = writeln!(s, "{:.2} setlinewidth", st.width);
    let d: Vec<String> = st.dash.iter().map(|v| format!("{v:.2}")).collect();
    let _ = writeln!(s, "[{}] 0 setdash", d.join(" "));
}

/// Converts a display list to EPS.
pub fn to_eps(dl: &DisplayList) -> String {
    let h = dl.height;
    let y = |v: f32| h - v;
    let mut s = String::new();
    let _ = writeln!(s, "%!PS-Adobe-3.0 EPSF-3.0");
    let _ =
        writeln!(s, "%%BoundingBox: 0 0 {} {}", dl.width.ceil() as i32, dl.height.ceil() as i32);
    let _ = writeln!(s, "%%HiResBoundingBox: 0 0 {:.2} {:.2}", dl.width, dl.height);
    let _ = writeln!(s, "%%Creator: Variance");
    let _ = writeln!(s, "%%EndComments");
    if let Some(bg) = dl.background.filter(|c| c.a > 0) {
        set_color(&mut s, bg);
        let _ = writeln!(s, "0 0 {:.2} {:.2} rectfill", dl.width, dl.height);
    }
    let path = |s: &mut String, pts: &[(f32, f32)], close: bool| {
        for (i, (px, py)) in pts.iter().enumerate() {
            let _ =
                writeln!(s, "{px:.2} {:.2} {}", y(*py), if i == 0 { "moveto" } else { "lineto" });
        }
        if close {
            s.push_str("closepath\n");
        }
    };
    for it in &dl.items {
        match &it.prim {
            Prim::Line { points, stroke } => {
                s.push_str("newpath\n");
                path(&mut s, points, false);
                set_stroke(&mut s, stroke);
                s.push_str("stroke\n");
            }
            Prim::Polygon { points, fill, stroke } => {
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    s.push_str("newpath\n");
                    path(&mut s, points, true);
                    set_color(&mut s, f);
                    s.push_str("fill\n");
                }
                if let Some(st) = stroke {
                    s.push_str("newpath\n");
                    path(&mut s, points, true);
                    set_stroke(&mut s, st);
                    s.push_str("stroke\n");
                }
            }
            Prim::Rect { x, y: ry, w, h: rh, fill, stroke } => {
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    set_color(&mut s, f);
                    let _ = writeln!(s, "{x:.2} {:.2} {w:.2} {rh:.2} rectfill", y(ry + rh));
                }
                if let Some(st) = stroke {
                    set_stroke(&mut s, st);
                    let _ = writeln!(s, "{x:.2} {:.2} {w:.2} {rh:.2} rectstroke", y(ry + rh));
                }
            }
            Prim::Circle { cx, cy, r, fill, stroke } => {
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    set_color(&mut s, f);
                    let _ = writeln!(s, "newpath {cx:.2} {:.2} {r:.2} 0 360 arc fill", y(*cy));
                }
                if let Some(st) = stroke {
                    set_stroke(&mut s, st);
                    let _ = writeln!(s, "newpath {cx:.2} {:.2} {r:.2} 0 360 arc stroke", y(*cy));
                }
            }
            Prim::Text { .. } => text_item(&mut s, &it.prim, h),
            Prim::Image { .. } => image_item(&mut s, &it.prim, h),
        }
    }
    s.push_str("showpage\n%%EOF\n");
    s
}

/// A text in its rotated frame, run by run; `h` is the height of the page (the Y axis of
/// PostScript points up).
fn text_item(s: &mut String, prim: &Prim, h: f32) {
    let Prim::Text { x, y: ty, text, font, color, halign, valign, angle } = prim else {
        return;
    };
    let y = |v: f32| h - v;
    let name = match crate::metrics::font_category(&font.family) {
        crate::metrics::FontCategory::Serif => match (font.bold, font.italic) {
            (true, true) => "Times-BoldItalic",
            (true, false) => "Times-Bold",
            (false, true) => "Times-Italic",
            _ => "Times-Roman",
        }
        .to_string(),
        cat => {
            let family =
                if cat == crate::metrics::FontCategory::Mono { "Courier" } else { "Helvetica" };
            let style = match (font.bold, font.italic) {
                (true, true) => "-BoldOblique",
                (true, false) => "-Bold",
                (false, true) => "-Oblique",
                _ => "",
            };
            format!("{family}{style}")
        }
    };
    let w = text_width(text, font);
    let dx = match halign {
        HAlign::Left => 0.0,
        HAlign::Center => -w / 2.0,
        HAlign::Right => -w,
    };
    let dy = match valign {
        VAlign::Top => -font.size * ASCENT,
        VAlign::Middle => -font.size * (ASCENT - DESCENT) / 2.0,
        VAlign::Baseline => 0.0,
        VAlign::Bottom => font.size * DESCENT,
    };
    set_color(s, *color);
    let _ =
        write!(s, "gsave {x:.2} {:.2} translate {angle:.2} rotate {dx:.2} {dy:.2} moveto", y(*ty));
    // Each run advances the current point; Greek letters and mathematical
    // signs use the Symbol font.
    for (symbol, run) in font_runs(text) {
        if symbol {
            let hex = hex_digits(run.chars().filter_map(symbol_code));
            let _ = write!(s, " /Symbol findfont {:.2} scalefont setfont <{hex}> show", font.size);
        } else {
            let _ = write!(
                s,
                " /{name} findfont {:.2} scalefont setfont {} show",
                font.size,
                ps_string(&run)
            );
        }
    }
    s.push_str(" grestore\n");
}

/// A picture as hexadecimal RGB samples on white, or a gray placeholder when it cannot be
/// decoded; `h` is the height of the page.
fn image_item(s: &mut String, prim: &Prim, h: f32) {
    let Prim::Image { x, y: iy, w, h: ih, data } = prim else {
        return;
    };
    let y = |v: f32| h - v;
    if let Some((pw, ph, rgb)) = crate::picture::decode_rgb_on_white(data) {
        let _ = writeln!(
            s,
            "gsave {x:.2} {:.2} translate {w:.2} {ih:.2} scale /DeviceRGB setcolorspace",
            y(iy + ih)
        );
        let _ = writeln!(
            s,
            "<< /ImageType 1 /Width {pw} /Height {ph} /BitsPerComponent 8 /Decode [0 1 0 1 0 1] /ImageMatrix [{pw} 0 0 -{ph} 0 {ph}] /DataSource currentfile /ASCIIHexDecode filter >> image"
        );
        for line in rgb.chunks(36) {
            let hex = hex_digits(line.iter().copied());
            s.push_str(&hex);
            s.push('\n');
        }
        s.push_str(">\ngrestore\n");
    } else {
        set_color(s, Color::rgb(225, 225, 225));
        let _ = writeln!(s, "{x:.2} {:.2} {w:.2} {ih:.2} rectfill", y(iy + ih));
    }
}
