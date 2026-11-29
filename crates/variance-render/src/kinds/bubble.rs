//! Bubble plots, with the confidence ellipse or the hull of each group.

use super::{bubble_radius, categorical};
use crate::display::{DisplayList, HAlign, Prim, Stroke, Tag, VAlign};
use crate::graph::{Axes, Ctx};
use variance_core::DataTable;
use variance_core::graph::BubbleSpec;
use variance_core::style::ColorMap;

// ============================================================ Bubble
/// Rows of a bubble plot with both coordinates, in data units, grouped by level of the
/// categorical colour variable (one group for all rows when colours are not categorical).
pub(super) fn bubble_groups(t: &DataTable, b: &BubbleSpec) -> Vec<Vec<(f64, f64)>> {
    let color_cat = b.color.filter(|&c| categorical(t, c));
    let levels = color_cat.map_or(Vec::new(), |c| t.levels(c));
    let mut groups = vec![Vec::new(); levels.len().max(1)];
    for r in 0..t.used_rows() {
        if let (Some(x), Some(y)) = (t.value(b.x, 0, r), t.value(b.y, 0, r)) {
            let lvl = color_cat
                .and_then(|c| t.category(c, r))
                .and_then(|v| levels.iter().position(|l| *l == v))
                .unwrap_or(0);
            groups[lvl].push((x, y));
        }
    }
    groups
}

/// The confidence ellipse of the points (`xs`, `ys`), from their covariance, as a closed polygon;
/// `None` when it cannot be computed (fewer than three points).
pub(super) fn ellipse_points(xs: &[f64], ys: &[f64]) -> Option<Vec<(f64, f64)>> {
    let n = xs.len();
    if n < 3 {
        return None;
    }
    let (mx, my) = (xs.iter().sum::<f64>() / n as f64, ys.iter().sum::<f64>() / n as f64);
    let sxx = xs.iter().map(|x| (x - mx).powi(2)).sum::<f64>() / (n - 1) as f64;
    let syy = ys.iter().map(|y| (y - my).powi(2)).sum::<f64>() / (n - 1) as f64;
    let sxy = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / (n - 1) as f64;
    let tr = sxx + syy;
    let det = sxx * syy - sxy * sxy;
    let disc = (tr * tr / 4.0 - det).max(0.0).sqrt();
    let (l1, l2) = (tr / 2.0 + disc, (tr / 2.0 - disc).max(0.0));
    let theta = if sxy.abs() < 1e-300 {
        if sxx >= syy { 0.0 } else { std::f64::consts::FRAC_PI_2 }
    } else {
        (l1 - sxx).atan2(sxy)
    };
    let k = 5.991_464_547_107_979f64.sqrt(); // chi-square(2) 95 %
    Some(
        (0..=64)
            .map(|i| {
                let t = i as f64 / 64.0 * std::f64::consts::TAU;
                let (a, b) = (k * l1.sqrt() * t.cos(), k * l2.sqrt() * t.sin());
                (mx + a * theta.cos() - b * theta.sin(), my + a * theta.sin() + b * theta.cos())
            })
            .collect(),
    )
}

/// The convex hull of the points, in order around it.
fn convex_hull(mut pts: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut lower: Vec<(f32, f32)> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<(f32, f32)> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Draws a bubble plot: the outlines of the groups, then a bubble per row, colored and sized by the
/// variables chosen, with its label.
pub(super) fn draw_bubble(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes) {
    let t = ctx.table;
    let b = &ctx.spec.bubble;
    let color_cat = b.color.filter(|&c| categorical(t, c));
    // Ellipses and hulls first, so that they stay behind the bubbles.
    group_outlines(dl, ctx, axes, color_cat.is_some());
    let rows: Vec<usize> = (0..t.used_rows())
        .filter(|&r| t.value(b.x, 0, r).is_some() && t.value(b.y, 0, r).is_some())
        .collect();
    let size_vals: Vec<f64> = b.size.map_or(Vec::new(), |s| {
        rows.iter().map(|&r| t.value(s, 0, r).unwrap_or(f64::NAN)).collect()
    });
    let (smin, smax) = size_vals
        .iter()
        .filter(|v| v.is_finite())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, c), &v| (a.min(v), c.max(v)));
    let levels = color_cat.map_or(Vec::new(), |c| t.levels(c));
    let cont: Vec<f64> = b.color.filter(|_| color_cat.is_none()).map_or(Vec::new(), |c| {
        rows.iter().map(|&r| t.value(c, 0, r).unwrap_or(f64::NAN)).collect()
    });
    let (cmin, cmax) = cont
        .iter()
        .filter(|v| v.is_finite())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, c), &v| (a.min(v), c.max(v)));
    for (k, &r) in rows.iter().enumerate() {
        let (x, y) = (t.value(b.x, 0, r).unwrap_or(0.0), t.value(b.y, 0, r).unwrap_or(0.0));
        let (Some(px), Some(py)) = (axes.x.to_px(x), axes.y.to_px(y)) else { continue };
        let color = if let Some(c) = color_cat {
            let lvl =
                t.category(c, r).and_then(|v| levels.iter().position(|l| *l == v)).unwrap_or(0);
            ctx.scheme.color(lvl)
        } else if !cont.is_empty() {
            ColorMap::Viridis.color((cont[k] - cmin) / (cmax - cmin).max(1e-300))
        } else {
            ctx.color(0)
        };
        let radius = if size_vals.is_empty() || !size_vals[k].is_finite() {
            4.0
        } else {
            bubble_radius(size_vals[k], smin, smax)
        };
        dl.push(
            Prim::Circle {
                cx: px,
                cy: py,
                r: radius,
                fill: Some(color.with_alpha(170)),
                stroke: Some(Stroke::solid(color, 0.8)),
            },
            Tag::DataSet(0),
        );
        if let Some(l) = b.label
            && let Some(text) = t.category(l, r)
        {
            dl.text(
                px + radius + 2.0,
                py,
                text,
                ctx.font(8.0),
                ctx.spec.foreground,
                HAlign::Left,
                VAlign::Middle,
                0.0,
                Tag::DataSet(0),
            );
        }
    }
}

/// The confidence ellipse and the convex hull of each group of points, when asked; each
/// group in its color when a categorical variable colors the bubbles.
fn group_outlines(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, categorical_color: bool) {
    let t = ctx.table;
    let b = &ctx.spec.bubble;
    for (lvl, g) in bubble_groups(t, b).iter().enumerate() {
        let color = if categorical_color { ctx.scheme.color(lvl) } else { ctx.color(0) };
        if b.ellipses {
            let xs: Vec<f64> = g.iter().map(|p| p.0).collect();
            let ys: Vec<f64> = g.iter().map(|p| p.1).collect();
            if let Some(e) = ellipse_points(&xs, &ys) {
                let pts: Vec<(f32, f32)> = e
                    .iter()
                    .filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(y)?)))
                    .collect();
                dl.push(
                    Prim::Polygon {
                        points: pts,
                        fill: Some(color.with_alpha(35)),
                        stroke: Some(Stroke::solid(color, 1.0)),
                    },
                    Tag::None,
                );
            }
        }
        if b.hulls {
            let pts: Vec<(f32, f32)> =
                g.iter().filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(y)?))).collect();
            let h = convex_hull(pts);
            if h.len() >= 3 {
                dl.push(
                    Prim::Polygon {
                        points: h,
                        fill: Some(color.with_alpha(25)),
                        stroke: Some(Stroke::dashed(
                            color,
                            1.0,
                            variance_core::style::LineDash::Dash,
                        )),
                    },
                    Tag::None,
                );
            }
        }
    }
}
