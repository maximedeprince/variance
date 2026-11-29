//! The annotations placed by the user: texts (with hooks to results and constants),
//! lines, shapes, embedded tables and pictures.

use crate::display::{DisplayList, Font, HAlign, Prim, Stroke, Tag, VAlign};
use crate::metrics::text_width;
use variance_core::graph::{Annotation, Arrows, TableSource, TextAlign};
use variance_core::style::Color;
use variance_core::table::GridCol;
use variance_core::{Project, SheetId};

/// Replaces `{info:Name}` and `{result:Sheet|tab|row|col}` hooks by their values.
pub fn resolve_hooks(project: &Project, text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            out.push_str(&rest[start..]);
            return out;
        };
        let hook = &after[..end];
        let value = if let Some(name) = hook.strip_prefix("info:") {
            project.info_constant(name.trim())
        } else if let Some(spec) = hook.strip_prefix("result:") {
            let parts: Vec<&str> = spec.split('|').collect();
            (parts.len() == 4)
                .then(|| {
                    let sheet = project
                        .sheets
                        .iter()
                        .find(|s| s.name.eq_ignore_ascii_case(parts[0].trim()))?;
                    let book = sheet.as_results()?.book.as_ref()?;
                    let tab: usize = parts[1].trim().parse().ok()?;
                    let col: usize = parts[3].trim().parse().ok()?;
                    let v = book.lookup(tab, parts[2].trim(), col)?;
                    Some(v.display(book.digits.max(1), book.p_style))
                })
                .flatten()
        } else {
            None
        };
        match value {
            Some(v) => out.push_str(&v),
            None => out.push_str(&rest[start..start + end + 2]),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Cells of an embedded table: header row first, then at most `max_rows` rows.
pub fn embedded_cells(
    project: &Project,
    source: SheetId,
    output: Option<usize>,
    part: TableSource,
    max_rows: usize,
) -> Vec<Vec<String>> {
    match part {
        TableSource::ResultsTab(i) => {
            let Some(book) = project.sheet(source).and_then(|s| s.as_results()?.book.as_ref())
            else {
                return Vec::new();
            };
            let Some(tab) = book.tabs.get(i) else { return Vec::new() };
            let mut rows =
                vec![std::iter::once(String::new()).chain(tab.columns.iter().cloned()).collect()];
            for r in tab.rows.iter().take(max_rows) {
                let mut row = vec![r.label.clone()];
                row.extend(r.cells.iter().map(|c| c.display(book.digits.max(1), book.p_style)));
                rows.push(row);
            }
            rows
        }
        TableSource::Data => {
            let Some(t) = project.table(source, output) else { return Vec::new() };
            let cols = t.grid_columns();
            let header: Vec<String> = cols
                .iter()
                .map(|c| match c {
                    GridCol::RowTitle => String::new(),
                    GridCol::X => t.x_title.clone(),
                    GridCol::XError => "Err-X".into(),
                    GridCol::Y(d, sub) => {
                        let ds = &t.datasets[*d];
                        if ds.subcolumns.len() > 1 {
                            format!("{} {}", ds.title, sub + 1)
                        } else {
                            ds.title.clone()
                        }
                    }
                })
                .collect();
            let mut rows = vec![header];
            for r in 0..t.used_rows().min(max_rows) {
                rows.push(cols.iter().map(|c| t.cell(*c, r).display()).collect());
            }
            rows
        }
    }
}

/// Points of a rectangle with rounded corners (clockwise from the top-left arc).
fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let corners = [
        (x + w - r, y + r, -90.0f32),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
        (x + r, y + r, 180.0),
    ];
    let mut pts = Vec::with_capacity(40);
    for (cx, cy, start) in corners {
        for k in 0..=8 {
            let a = (start + 90.0 * k as f32 / 8.0).to_radians();
            pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}

/// Draws a free annotation with origin `(ox, oy)`.
pub fn draw_annotation(
    dl: &mut DisplayList,
    project: &Project,
    a: &Annotation,
    ox: f32,
    oy: f32,
    tag: Tag,
    family: &str,
) {
    match a {
        Annotation::Text { .. } => {
            text_annotation(dl, project, a, (ox, oy), (tag, family));
        }
        Annotation::Line { .. } => line_annotation(dl, a, (ox, oy), (tag, family)),
        Annotation::Rect { x, y, w, h, stroke, fill, radius } => {
            if *radius > 0.0 {
                dl.push(
                    Prim::Polygon {
                        points: rounded_rect(ox + x, oy + y, *w, *h, *radius),
                        fill: *fill,
                        stroke: Some(Stroke::solid(*stroke, 1.0)),
                    },
                    tag,
                );
            } else {
                dl.rect(ox + x, oy + y, *w, *h, *fill, Some(Stroke::solid(*stroke, 1.0)), tag);
            }
        }
        Annotation::Ellipse { x, y, w, h, stroke, fill, arc: Some((start, sweep)) } => {
            // Open arc of the ellipse, counter-clockwise on screen (y grows downwards).
            let (cx, cy) = (ox + x + w / 2.0, oy + y + h / 2.0);
            let n = ((sweep.abs() / 5.0).ceil() as usize).clamp(2, 144);
            let pts: Vec<(f32, f32)> = (0..=n)
                .map(|i| {
                    let t = (start + sweep * i as f32 / n as f32).to_radians();
                    (cx + w / 2.0 * t.cos(), cy - h / 2.0 * t.sin())
                })
                .collect();
            let _ = fill;
            dl.polyline(pts, Stroke::solid(*stroke, 1.0), tag);
        }
        Annotation::Ellipse { x, y, w, h, stroke, fill, arc: None } => {
            let (cx, cy) = (ox + x + w / 2.0, oy + y + h / 2.0);
            let pts: Vec<(f32, f32)> = (0..48)
                .map(|i| {
                    let t = i as f32 / 48.0 * std::f32::consts::TAU;
                    (cx + w / 2.0 * t.cos(), cy + h / 2.0 * t.sin())
                })
                .collect();
            dl.push(
                Prim::Polygon {
                    points: pts,
                    fill: *fill,
                    stroke: Some(Stroke::solid(*stroke, 1.0)),
                },
                tag,
            );
        }
        Annotation::Table { .. } => {
            table_annotation(dl, project, a, (ox, oy), (tag, family));
        }
        Annotation::Image { x, y, w, h, data, border, crop, quarter_turns } => {
            let bytes = crate::picture::transformed(data, *crop, *quarter_turns)
                .unwrap_or_else(|| std::sync::Arc::new(data.clone()));
            dl.image(ox + x, oy + y, *w, *h, bytes, tag);
            if *border {
                dl.rect(ox + x, oy + y, *w, *h, None, Some(Stroke::solid(Color::BLACK, 0.75)), tag);
            }
        }
        Annotation::Group { items, .. } => {
            for item in items {
                draw_annotation(dl, project, item, ox, oy, tag, family);
            }
        }
    }
}

/// A text annotation, once its hooks to results and constants are resolved: one or more
/// lines, possibly rotated, boxed, filled and underlined.
fn text_annotation(
    dl: &mut DisplayList,
    project: &Project,
    a: &Annotation,
    (ox, oy): (f32, f32),
    (tag, family): (Tag, &str),
) {
    let Annotation::Text {
        x,
        y,
        text,
        size,
        color,
        bold,
        italic,
        angle,
        boxed,
        underline,
        align,
        fill,
    } = a
    else {
        return;
    };
    let t = resolve_hooks(project, text);
    let font = Font { family: family.to_string(), size: *size, bold: *bold, italic: *italic };
    let lines: Vec<&str> = if t.is_empty() { vec![""] } else { t.lines().collect() };
    let line_heights: Vec<f32> =
        lines.iter().map(|l| crate::richtext::line_height(l, &font)).collect();
    let total_h: f32 = line_heights.iter().sum();
    let width = lines.iter().map(|l| crate::richtext::width(l, &font)).fold(0.0, f32::max);
    let halign = match align {
        TextAlign::Left => HAlign::Left,
        TextAlign::Center => HAlign::Center,
        TextAlign::Right => HAlign::Right,
    };
    // Box (unrotated text only): background then border.
    let left = match align {
        TextAlign::Left => ox + x,
        TextAlign::Center => ox + x - width / 2.0,
        TextAlign::Right => ox + x - width,
    };
    let (bx, by, bw, bh) = (left - 3.0, oy + y - 2.0, width + 6.0, total_h + 4.0);
    if *angle == 0.0 && (fill.is_some() || *boxed) {
        dl.rect(bx, by, bw, bh, *fill, boxed.then(|| Stroke::solid(*color, 0.75)), tag);
    }
    let (sin, cos) = angle.to_radians().sin_cos();
    let mut y_acc = 0.0f32;
    for (l, lh) in lines.iter().zip(&line_heights) {
        // Successive lines move perpendicular to the (rotated) baseline.
        let (lx, ly) = (ox + x + sin * y_acc, oy + y + cos * y_acc);
        crate::richtext::draw(
            dl,
            lx,
            ly,
            l,
            font.clone(),
            *color,
            halign,
            VAlign::Top,
            *angle,
            tag,
        );
        if *underline && *angle == 0.0 && !l.is_empty() {
            let m = crate::richtext::measure(l, &font);
            let x0 = match align {
                TextAlign::Left => lx,
                TextAlign::Center => lx - m.width / 2.0,
                TextAlign::Right => lx - m.width,
            };
            let base = ly + m.ascent + size * 0.08;
            dl.line(
                (x0, base),
                (x0 + m.width, base),
                Stroke::solid(*color, (size / 16.0).max(0.5)),
                tag,
            );
        }
        y_acc += *lh;
    }
}

/// A line annotation, with its label along it and its arrowheads.
fn line_annotation(
    dl: &mut DisplayList,
    a: &Annotation,
    (ox, oy): (f32, f32),
    (tag, family): (Tag, &str),
) {
    let Annotation::Line { x1, y1, x2, y2, color, width, dash, arrows, label } = a else {
        return;
    };
    let (a1, b1) = (ox + x1, oy + y1);
    let (a2, b2) = (ox + x2, oy + y2);
    dl.line((a1, b1), (a2, b2), Stroke::dashed(*color, *width, *dash), tag);
    if !label.trim().is_empty() {
        // Upright text centered above the middle of the line, along it.
        let mut angle = -(b2 - b1).atan2(a2 - a1).to_degrees();
        if angle > 90.0 {
            angle -= 180.0;
        } else if angle < -90.0 {
            angle += 180.0;
        }
        let (s, c) = angle.to_radians().sin_cos();
        let lift = 2.0 + width;
        let (mx, my) = ((a1 + a2) / 2.0 - lift * s, (b1 + b2) / 2.0 - lift * c);
        let font = Font::new(family, 10.0);
        dl.text(mx, my, label.clone(), font, *color, HAlign::Center, VAlign::Bottom, angle, tag);
    }
    let head = |dl: &mut DisplayList, tip: (f32, f32), from: (f32, f32)| {
        let ang = (tip.1 - from.1).atan2(tip.0 - from.0);
        let l = 6.0 + 2.0 * width;
        let p1 = (tip.0 - l * (ang - 0.4).cos(), tip.1 - l * (ang - 0.4).sin());
        let p2 = (tip.0 - l * (ang + 0.4).cos(), tip.1 - l * (ang + 0.4).sin());
        dl.push(Prim::Polygon { points: vec![tip, p1, p2], fill: Some(*color), stroke: None }, tag);
    };
    if matches!(arrows, Arrows::End | Arrows::Both) {
        head(dl, (a2, b2), (a1, b1));
    }
    if matches!(arrows, Arrows::Start | Arrows::Both) {
        head(dl, (a1, b1), (a2, b2));
    }
}

/// A table embedded in the graph: the cells of a data table or of a results tab, with a
/// grid or a line under the header.
fn table_annotation(
    dl: &mut DisplayList,
    project: &Project,
    a: &Annotation,
    (ox, oy): (f32, f32),
    (tag, family): (Tag, &str),
) {
    let Annotation::Table { x, y, source, output, part, size, grid, bold_header, max_rows } = a
    else {
        return;
    };
    let cells = embedded_cells(project, *source, *output, *part, *max_rows);
    let font = Font::new(family, *size);
    let bold = font.clone().bold();
    let ncols = cells.iter().map(Vec::len).max().unwrap_or(0);
    if ncols == 0 {
        dl.text(
            ox + x,
            oy + y,
            "(empty table)",
            font,
            Color::rgb(130, 130, 130),
            HAlign::Left,
            VAlign::Top,
            0.0,
            tag,
        );
        return;
    }
    let pad = size * 0.4;
    let widths: Vec<f32> = (0..ncols)
        .map(|c| {
            cells
                .iter()
                .enumerate()
                .map(|(r, row)| {
                    row.get(c).map_or(0.0, |t| {
                        text_width(t, if r == 0 && *bold_header { &bold } else { &font })
                    })
                })
                .fold(0.0, f32::max)
                + 2.0 * pad
        })
        .collect();
    let rh = size * 1.45;
    let total_w: f32 = widths.iter().sum();
    let total_h = rh * cells.len() as f32;
    let (x0, y0) = (ox + x, oy + y);
    dl.rect(x0, y0, total_w, total_h, Some(Color::WHITE), None, tag);
    for (r, row) in cells.iter().enumerate() {
        let mut cx = x0;
        for (c, text) in row.iter().enumerate() {
            let numeric = r > 0 && c > 0 && variance_core::table::parse_number(text).is_some();
            let f = if r == 0 && *bold_header { bold.clone() } else { font.clone() };
            let (tx, ha) = if numeric {
                (cx + widths[c] - pad, HAlign::Right)
            } else {
                (cx + pad, HAlign::Left)
            };
            dl.text(
                tx,
                y0 + rh * (r as f32 + 0.5),
                text.clone(),
                f,
                Color::BLACK,
                ha,
                VAlign::Middle,
                0.0,
                tag,
            );
            cx += widths[c];
        }
    }
    let st = Stroke::solid(Color::rgb(90, 90, 90), 0.5);
    dl.rect(x0, y0, total_w, total_h, None, Some(st.clone()), tag);
    if *grid {
        let mut cx = x0;
        for w in widths.iter().take(ncols - 1) {
            cx += w;
            dl.line((cx, y0), (cx, y0 + total_h), st.clone(), tag);
        }
        for r in 1..cells.len() {
            let ly = y0 + rh * r as f32;
            dl.line((x0, ly), (x0 + total_w, ly), st.clone(), tag);
        }
    } else if cells.len() > 1 {
        dl.line((x0, y0 + rh), (x0 + total_w, y0 + rh), st, tag);
    }
}
