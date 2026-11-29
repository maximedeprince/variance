//! Forest plots: one estimate per row with its confidence interval.

use super::{Plane, symbol};
use crate::display::{DisplayList, Stroke, Tag};
use crate::graph::{Axes, Ctx};
use variance_core::DataTable;
use variance_core::style::SymbolShape;

// ============================================================ forest plot
/// Rows of a forest plot: label, estimate, lower and upper confidence limits (data sets 1
/// to 3 of the table; rows without an estimate are skipped).
pub(super) fn forest_rows(t: &DataTable) -> Vec<(String, f64, f64, f64)> {
    let v = |d: usize, r: usize| {
        if d < t.datasets.len() { t.value(d, 0, r).unwrap_or(f64::NAN) } else { f64::NAN }
    };
    (0..t.used_rows())
        .filter_map(|r| {
            let est = v(0, r);
            est.is_finite().then(|| {
                let (lo, hi) = (v(1, r), v(2, r));
                (
                    t.row_label(r),
                    est,
                    if lo.is_finite() { lo } else { est },
                    if hi.is_finite() { hi } else { est },
                )
            })
        })
        .collect()
}

/// Draws a forest plot: the estimate of each row with its confidence interval, and the dashed
/// reference line (no effect: 0, or 1 on a logarithmic axis).
pub(super) fn draw_forest(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes) {
    let spec = ctx.spec;
    let p = Plane { axes, horizontal: true };
    let color = ctx.color(0);
    let rows = forest_rows(ctx.table);
    let reference =
        if spec.y_axis.scale == variance_core::graph::AxisScale::Linear { 0.0 } else { 1.0 };
    if let Some(v) = p.val(reference) {
        let (c0, c1) = (p.cat(-0.5), p.cat(rows.len() as f64 - 0.5));
        p.line(
            dl,
            c0,
            v,
            c1,
            v,
            Stroke::dashed(spec.foreground, 0.8, variance_core::style::LineDash::Dash),
            Tag::None,
        );
    }
    let size = spec.datasets.first().map_or(7.0, |d| d.format.symbol_size + 1.0);
    for (r, (_, est, lo, hi)) in rows.iter().enumerate() {
        let c = p.cat(r as f64);
        let tag = Tag::DataSet(0);
        p.line(dl, c, p.valc(*lo), c, p.valc(*hi), Stroke::solid(color, 1.4), tag);
        for v in [*lo, *hi] {
            p.line(dl, c - 3.0, p.valc(v), c + 3.0, p.valc(v), Stroke::solid(color, 1.2), tag);
        }
        if let Some(x) = p.val(*est) {
            let (px, py) = p.pt(c, x);
            symbol(dl, SymbolShape::Square, px, py, size, color, true, tag);
        }
    }
}
