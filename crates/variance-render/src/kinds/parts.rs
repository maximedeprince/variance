//! Parts of a whole: pie and donut charts, stacked parts and dot matrices.

use crate::display::{DisplayList, HAlign, Prim, Stroke, Tag, VAlign};
use crate::graph::{Area, Ctx};
use variance_core::graph::{Center, GraphKind};
use variance_core::style::Color;

/// The parts of the whole: the row and the value of each positive value of the data set
/// shown. The row gives the color of the part, the one of its legend entry.
fn part_values(ctx: &Ctx<'_>) -> Vec<(usize, f64)> {
    let t = ctx.table;
    let d = ctx.spec.parts_shown();
    (0..t.used_rows())
        .filter_map(|r| {
            Some((
                r,
                crate::series::summarize(
                    &[t.row_summary(d, r)?.mean],
                    Center::default(),
                    variance_core::graph::ErrorKind::None,
                )
                .0,
            ))
        })
        .filter(|(_, v)| v.is_finite() && *v > 0.0)
        .collect()
}

/// Draws a pie or a donut chart, with the percentage of each slice when asked.
pub(super) fn draw_pie(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area) {
    let parts = part_values(ctx);
    let total: f64 = parts.iter().map(|p| p.1).sum();
    if total <= 0.0 {
        return;
    }
    let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
    let r = area.w.min(area.h) / 2.0 * 0.85;
    let hole = if ctx.spec.kind == GraphKind::Donut {
        r * ctx.spec.pie.hole.clamp(0.05, 0.9)
    } else {
        0.0
    };
    let mut start = ctx.spec.pie.start_angle.to_radians() as f64 - std::f64::consts::FRAC_PI_2;
    for (i, &(row, v)) in parts.iter().enumerate() {
        let sweep = v / total * std::f64::consts::TAU;
        let mid = start + sweep / 2.0;
        let explode = if ctx.spec.pie.exploded.contains(&row) { r * 0.08 } else { 0.0 };
        let (ox, oy) = (cx + explode * mid.cos() as f32, cy + explode * mid.sin() as f32);
        let steps = ((sweep / std::f64::consts::TAU) * 120.0).ceil().max(2.0) as usize;
        let mut pts: Vec<(f32, f32)> = (0..=steps)
            .map(|k| {
                let a = start + sweep * k as f64 / steps as f64;
                (ox + r * a.cos() as f32, oy + r * a.sin() as f32)
            })
            .collect();
        if hole > 0.0 {
            pts.extend((0..=steps).rev().map(|k| {
                let a = start + sweep * k as f64 / steps as f64;
                (ox + hole * a.cos() as f32, oy + hole * a.sin() as f32)
            }));
        } else {
            pts.push((ox, oy));
        }
        let color = ctx.scheme.color(row);
        dl.push(
            Prim::Polygon {
                points: pts,
                fill: Some(color),
                stroke: Some(Stroke::solid(Color::WHITE, 1.0)),
            },
            Tag::DataSet(i),
        );
        if ctx.spec.pie.show_percent {
            let lr = if hole > 0.0 { (r + hole) / 2.0 } else { r * 0.62 };
            let text = format!("{:.0}%", 100.0 * v / total);
            dl.text(
                ox + lr * mid.cos() as f32,
                oy + lr * mid.sin() as f32,
                text,
                ctx.font(10.0).bold(),
                Color::WHITE,
                HAlign::Center,
                VAlign::Middle,
                0.0,
                Tag::DataSet(i),
            );
        }
        start += sweep;
    }
}

/// Draws the parts stacked in a single bar.
pub(super) fn draw_parts_stacked(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area) {
    let parts = part_values(ctx);
    let total: f64 = parts.iter().map(|p| p.1).sum();
    let (x, w) = (area.x + area.w * 0.3, area.w * 0.4);
    let mut y = area.bottom();
    for (i, &(row, v)) in parts.iter().enumerate() {
        let h = (v / total) as f32 * area.h;
        dl.rect(
            x,
            y - h,
            w,
            h,
            Some(ctx.scheme.color(row)),
            Some(Stroke::solid(Color::WHITE, 1.0)),
            Tag::DataSet(i),
        );
        dl.text(
            x + w + 6.0,
            y - h / 2.0,
            format!("{:.1}%", 100.0 * v / total),
            ctx.font(10.0),
            ctx.spec.foreground,
            HAlign::Left,
            VAlign::Middle,
            0.0,
            Tag::DataSet(i),
        );
        y -= h;
    }
}

/// Draws a matrix of 100 dots shared out between the parts (largest remainders).
pub(super) fn draw_dot_matrix(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area) {
    let parts = part_values(ctx);
    let total: f64 = parts.iter().map(|p| p.1).sum();
    if total <= 0.0 {
        return;
    }
    // Largest remainder allocation of 100 dots.
    let raw: Vec<f64> = parts.iter().map(|p| p.1 / total * 100.0).collect();
    let mut counts: Vec<usize> = raw.iter().map(|v| v.floor() as usize).collect();
    let mut rem: Vec<(usize, f64)> =
        raw.iter().enumerate().map(|(i, v)| (i, v - v.floor())).collect();
    rem.sort_by(|a, b| b.1.total_cmp(&a.1));
    let missing = 100usize.saturating_sub(counts.iter().sum());
    for (i, _) in rem.iter().take(missing) {
        counts[*i] += 1;
    }
    let cell = area.w.min(area.h) / 10.0;
    let r = cell * 0.38;
    let mut k = 0;
    for (cat, (&c, &(row, _))) in counts.iter().zip(&parts).enumerate() {
        for _ in 0..c {
            let (line, col) = (k / 10, k % 10);
            let cx = area.x + (area.w - cell * 10.0) / 2.0 + cell * (col as f32 + 0.5);
            let cy = area.y + cell * (9 - line) as f32 + cell / 2.0;
            dl.push(
                Prim::Circle { cx, cy, r, fill: Some(ctx.scheme.color(row)), stroke: None },
                Tag::DataSet(cat),
            );
            k += 1;
        }
    }
}
