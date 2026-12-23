//! Survival curves with their confidence bands, and the number at risk below them.

use super::{stepped, symbol_of};
use crate::display::{DisplayList, Font, Prim, Stroke, Tag};
use crate::graph::{Axes, Ctx};
use crate::metrics::text_width;
use crate::series::xy_series_in;
use variance_core::graph::{
    DataSetFormat, ErrorBarStyle, ErrorDirection, GraphKind, LineShape, RiskTableSpec,
};
use variance_core::style::Color;
use variance_core::table::TableKind;
use variance_stats::survival::{SurvivalObs, kaplan_meier};

/// The points of a survival curve: (time, survival).
pub(super) type Staircase = Vec<(f64, f64)>;

/// The error bars of a survival curve: (time, survival, lower end, upper end).
type ErrorSteps = Vec<(f64, f64, f64, f64)>;

/// Thickness of the staircase of a survival curve, in points.
pub(super) fn survival_line_width(fmt: &DataSetFormat) -> f32 {
    fmt.line.width.max(1.5)
}

/// Survival curves to draw: (plotted index, staircase points in percent, name).
pub(super) fn survival_curves(ctx: &Ctx<'_>) -> Vec<(usize, Staircase, String)> {
    let t = ctx.table;
    let spec = ctx.spec;
    let scale = if spec.y_axis.auto_range || spec.y_axis.max > 1.5 { 100.0 } else { 1.0 };
    if t.kind == TableKind::Survival {
        spec.datasets
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                if !d.visible {
                    return None;
                }
                let src = ctx.table_of(d);
                if d.dataset >= src.datasets.len() {
                    return None;
                }
                let obs: Vec<SurvivalObs> = (0..src.n_rows)
                    .filter_map(|r| {
                        Some(SurvivalObs {
                            time: src.x_value(r)?,
                            event: src.value(d.dataset, 0, r)? == 1.0,
                        })
                    })
                    .collect();
                let km = kaplan_meier(&obs, 0.95).ok()?;
                let mut pts = vec![(0.0, scale)];
                pts.extend(km.steps.iter().map(|s| (s.time, scale * s.survival)));
                Some((i, pts, src.datasets[d.dataset].title.clone()))
            })
            .collect()
    } else {
        // Output table of a survival analysis: staircase through the tabulated points.
        xy_series_in(Some(ctx.project), t, spec)
            .into_iter()
            .map(|s| (s.index, s.points.iter().map(|p| (p.x, p.y)).collect(), s.title))
            .collect()
    }
}

/// Standard error bars of the survival curves of raw survival data: (plotted index, steps
/// as time, survival, lower and upper end), in the units of [`survival_curves`].
fn survival_errors(ctx: &Ctx<'_>) -> Vec<(usize, ErrorSteps)> {
    let spec = ctx.spec;
    if ctx.table.kind != TableKind::Survival {
        return Vec::new();
    }
    let scale = if spec.y_axis.auto_range || spec.y_axis.max > 1.5 { 100.0 } else { 1.0 };
    spec.datasets
        .iter()
        .enumerate()
        .filter(|(_, d)| d.visible && d.format.error_bars.show)
        .filter_map(|(i, d)| {
            let t = ctx.table_of(d);
            if d.dataset >= t.datasets.len() {
                return None;
            }
            let obs: Vec<SurvivalObs> = (0..t.n_rows)
                .filter_map(|r| {
                    Some(SurvivalObs {
                        time: t.x_value(r)?,
                        event: t.value(d.dataset, 0, r)? == 1.0,
                    })
                })
                .collect();
            let km = kaplan_meier(&obs, 0.95).ok()?;
            let bars = km
                .steps
                .iter()
                .filter(|s| s.events > 0 && s.se.is_finite())
                .map(|s| {
                    let lo = (s.survival - s.se).clamp(0.0, 1.0);
                    let hi = (s.survival + s.se).clamp(0.0, 1.0);
                    (s.time, scale * s.survival, scale * lo, scale * hi)
                })
                .collect();
            Some((i, bars))
        })
        .collect()
}

/// Confidence bands of the Kaplan-Meier analyses attached to a survival graph, drawn as steps
/// (the graph draws the curves themselves).
fn draw_survival_bands(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes) {
    let scale = if ctx.spec.y_axis.auto_range || ctx.spec.y_axis.max > 1.5 { 100.0 } else { 1.0 };
    for (ci, c) in ctx.spec.curves.iter().enumerate() {
        let Some(curve) = ctx.book(c.results).and_then(|b| b.curves.get(c.curve)) else { continue };
        if !c.show_band || curve.lower.is_empty() || curve.lower.len() != curve.upper.len() {
            continue;
        }
        // The analysis gives percentages or fractions: those of the graph are used.
        let curve_scale = if curve.points.iter().any(|p| p.1 > 1.5) { 100.0 } else { 1.0 };
        let k = scale / curve_scale;
        let px = |pts: &[(f64, f64)]| -> Vec<(f32, f32)> {
            pts.iter()
                .filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(k * y)?)))
                .collect()
        };
        let mut poly = stepped(&px(&curve.upper), LineShape::Stepped);
        let mut lower = stepped(&px(&curve.lower), LineShape::Stepped);
        lower.reverse();
        poly.extend(lower);
        if poly.len() >= 3 {
            let color = c.line.color.unwrap_or_else(|| {
                curve
                    .dataset
                    .and_then(|d| ctx.spec.datasets.iter().position(|p| p.dataset == d))
                    .map_or(Color::rgb(90, 90, 90), |i| ctx.color(i))
            });
            dl.push(
                Prim::Polygon { points: poly, fill: Some(color.with_alpha(45)), stroke: None },
                Tag::Curve(ci),
            );
        }
    }
}

/// Draws the survival curves as staircases, with their confidence bands or error bars and the marks
/// of the censored subjects.
pub(super) fn draw_survival(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes) {
    draw_survival_bands(dl, ctx, axes);
    let kind = ctx.spec.kind;
    let errors = if kind == GraphKind::SurvivalErrors { survival_errors(ctx) } else { Vec::new() };
    for (i, pts, title) in survival_curves(ctx) {
        let color = ctx.color(i);
        let tag = Tag::DataSet(i);
        let fmt = &ctx.spec.datasets[i].format;
        let px: Vec<(f32, f32)> =
            pts.iter().filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(y)?))).collect();
        if kind == GraphKind::SurvivalPoints {
            // One symbol per step of the curve.
            for &(x, y) in px.iter().skip(1) {
                symbol_of(
                    dl,
                    fmt,
                    fmt.symbol,
                    x,
                    y,
                    fmt.symbol_size,
                    color,
                    fmt.symbol_filled,
                    tag,
                );
            }
            continue;
        }
        dl.polyline(
            stepped(&px, LineShape::Stepped),
            Stroke::dashed(color, survival_line_width(fmt), fmt.line.dash),
            tag,
        );
        if let Some((_, bars)) = errors.iter().find(|e| e.0 == i) {
            draw_errors(dl, axes, bars, (fmt, color), tag);
        }
        // Censoring ticks: from the raw data, or from the curves of the analysis whose
        // output table is plotted.
        let marks: Vec<(f64, f64)> = if ctx.table.kind == TableKind::Survival {
            let d = &ctx.spec.datasets[i];
            let t = ctx.table_of(d);
            (0..t.n_rows)
                .filter_map(|r| match (t.x_value(r), t.value(d.dataset, 0, r)) {
                    (Some(time), Some(0.0)) => Some((
                        time,
                        pts.iter().take_while(|p| p.0 <= time).last().map_or(pts[0].1, |p| p.1),
                    )),
                    _ => None,
                })
                .collect()
        } else {
            ctx.book(ctx.spec.source)
                .and_then(|b| b.curves.iter().find(|c| c.staircase && c.name == title))
                .map_or_else(Vec::new, |c| c.marks.clone())
        };
        for (time, y) in marks {
            if let (Some(x), Some(yp)) = (axes.x.to_px(time), axes.y.to_px(y)) {
                dl.line((x, yp - 4.0), (x, yp + 4.0), Stroke::solid(color, 1.0), tag);
            }
        }
    }
}

/// The error bars of a survival curve, in the format and the color of its data set.
fn draw_errors(
    dl: &mut DisplayList,
    axes: &Axes,
    bars: &[(f64, f64, f64, f64)],
    (fmt, color): (&DataSetFormat, Color),
    tag: Tag,
) {
    let eb = &fmt.error_bars;
    let st = Stroke::solid(eb.color.unwrap_or(color), eb.width);
    let cap = match eb.style {
        ErrorBarStyle::TBar => 3.0,
        ErrorBarStyle::ShortT => 1.5,
        ErrorBarStyle::Line | ErrorBarStyle::Band => 0.0,
    };
    let (below, above) = (eb.direction != ErrorDirection::Up, eb.direction != ErrorDirection::Down);
    for &(time, survival, lo, hi) in bars {
        let (from, to) = (if below { lo } else { survival }, if above { hi } else { survival });
        let (Some(x), Some(y0), Some(y1)) =
            (axes.x.to_px(time), axes.y.to_px(from), axes.y.to_px(to))
        else {
            continue;
        };
        dl.line((x, y0), (x, y1), st.clone(), tag);
        for (y, _) in [(y0, below), (y1, above)].into_iter().filter(|(_, end)| *end && cap > 0.0) {
            dl.line((x - cap, y), (x + cap, y), st.clone(), tag);
        }
    }
}

// ============================================================ number at risk
/// Title of the number-at-risk table.
pub(super) const RISK_TITLE: &str = "Number at risk";

/// Gap between the plot's left edge and the right edge of the number-at-risk row labels:
/// half of the widest count (counts are centred on their time, the first one on the
/// axis origin) plus a margin.
pub fn risk_label_gap(font: &Font) -> f32 {
    text_width("000", font) / 2.0 + 8.0
}

/// Width of the number-at-risk row labels (title and data-set names).
pub fn risk_label_width(ctx: &Ctx<'_>, rt: &RiskTableSpec) -> f32 {
    let font = ctx.font(rt.font_size);
    let t = ctx.table;
    let title = if rt.show_title { text_width(RISK_TITLE, &font.clone().bold()) } else { 0.0 };
    ctx.spec
        .datasets
        .iter()
        .filter(|d| d.visible && d.dataset < t.datasets.len())
        .map(|d| text_width(&t.datasets[d.dataset].title, &font))
        .fold(title, f32::max)
}
