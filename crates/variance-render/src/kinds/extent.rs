//! The range of the data of a graph, from which the ranges of its axes are chosen.

use super::{
    bubble_groups, ellipse_points, forest_rows, is_column, is_grouped, is_xy, separated,
    survival_curves,
};
use crate::graph::{Ctx, Extent};
use crate::series::{column_dists_in, grouped_dists_in, xy_series_in};
use variance_core::graph::{GraphKind, SeriesPlacement, YAxisSide};

// ============================================================ extent
/// Data extent of the graph (ranges and categories).
pub fn extent(ctx: &Ctx<'_>) -> Extent {
    let spec = ctx.spec;
    let t = ctx.table;
    let mut e = Extent::empty();
    let kind = spec.kind;
    if is_xy(kind) {
        xy_extent(ctx, &mut e);
    } else if is_column(kind) {
        column_extent(ctx, &mut e);
    } else if is_grouped(kind) {
        grouped_extent(ctx, &mut e);
    } else if kind.is_survival() {
        for (_, pts, _) in survival_curves(ctx) {
            for (x, y) in pts {
                e.add_x(x);
                e.add_y(y, false);
            }
        }
        e.add_x(0.0);
        e.add_y(0.0, false);
    } else if kind == GraphKind::Forest {
        let reference =
            if spec.y_axis.scale == variance_core::graph::AxisScale::Linear { 0.0 } else { 1.0 };
        for (label, est, lo, hi) in forest_rows(t) {
            e.categories.push(label);
            for v in [est, lo, hi] {
                e.add_y(v, false);
            }
        }
        e.add_y(reference, false);
    } else if kind == GraphKind::Bubble {
        bubble_extent(ctx, &mut e);
    }
    e.headroom = headroom(ctx);
    e
}

/// XY graphs: every point with its error bars (every replicate when they are drawn), and
/// the fitted curves.
fn xy_extent(ctx: &Ctx<'_>, e: &mut Extent) {
    let spec = ctx.spec;
    let t = ctx.table;
    let kind = spec.kind;
    for s in xy_series_in(Some(ctx.project), t, spec) {
        let right = spec.datasets[s.index].format.axis == YAxisSide::Right;
        for p in &s.points {
            e.add_x(p.x);
            if p.x_err.is_finite() {
                e.add_x(p.x - p.x_err);
                e.add_x(p.x + p.x_err);
            }
            e.add_y(p.y, right);
            e.add_y(p.lo, right);
            e.add_y(p.hi, right);
            // Every replicate is drawn.
            if kind.shows_replicates() {
                for v in &p.values {
                    e.add_y(*v, right);
                }
            }
        }
    }
    for c in &spec.curves {
        if let Some(curve) = ctx.book(c.results).and_then(|b| b.curves.get(c.curve)) {
            for &(x, y) in &curve.points {
                e.add_x(x);
                e.add_y(y, false);
            }
        }
    }
    e.include_zero = matches!(kind, GraphKind::XyBars | GraphKind::XySpikes | GraphKind::XyArea);
}

/// Column graphs: the categories, and the values that set the height of the marks.
fn column_extent(ctx: &Ctx<'_>, e: &mut Extent) {
    let spec = ctx.spec;
    let t = ctx.table;
    let kind = spec.kind;
    let dists = column_dists_in(Some(ctx.project), t, spec);
    let take = if kind == GraphKind::ColumnEstimation { 2 } else { dists.len() };
    for (_, title, d) in dists.iter().take(take) {
        e.categories.push(title.clone());
        for v in [d.lo, d.hi, d.center, d.min, d.max, d.wlo, d.whi] {
            e.add_y(v, false);
        }
    }
    if kind == GraphKind::ColumnEstimation && dists.len() >= 2 {
        let diff = dists[1].2.center - dists[0].2.center;
        e.add_y(dists[0].2.center + diff * 1.5, false);
        e.add_y(dists[0].2.center - diff.abs() * 0.5, false);
    }
    e.include_zero = matches!(kind, GraphKind::ColumnBar | GraphKind::ColumnScatterBar);
}

/// Grouped graphs: the categories (rows, or rows of each set when separated), and the
/// values or the stacks.
fn grouped_extent(ctx: &Ctx<'_>, e: &mut Extent) {
    let spec = ctx.spec;
    let t = ctx.table;
    let kind = spec.kind;
    let (rows, sets) = grouped_dists_in(Some(ctx.project), t, spec);
    if separated(kind) {
        for (_, title, _) in &sets {
            for r in &rows {
                e.categories.push(format!("{r}\n{title}"));
            }
        }
        e.categories = e.categories.iter().map(|c| c.replace('\n', " · ")).collect();
    } else {
        e.categories = rows.clone();
    }
    let is_stacked = |i: usize| {
        kind == GraphKind::GroupedStacked
            || spec.datasets.get(i).is_some_and(|d| d.placement == SeriesPlacement::Stacked)
    };
    let any_stacked = sets.iter().any(|(i, _, _)| is_stacked(*i));
    if any_stacked {
        for r in 0..rows.len() {
            let (mut pos, mut neg) = (0.0, 0.0);
            for (i, _, ds) in &sets {
                if is_stacked(*i) {
                    let v = ds[r].center;
                    if v.is_finite() {
                        if v >= 0.0 { pos += v } else { neg += v }
                    }
                }
            }
            e.add_y(pos, false);
            e.add_y(neg, false);
        }
    }
    for (i, _, ds) in &sets {
        if kind == GraphKind::GroupedStacked && is_stacked(*i) {
            continue;
        }
        for d in ds {
            for v in [d.lo, d.hi, d.center, d.min, d.max] {
                e.add_y(v, false);
            }
        }
    }
    e.include_zero = matches!(
        kind,
        GraphKind::GroupedInterleaved
            | GraphKind::GroupedStacked
            | GraphKind::GroupedSeparated
            | GraphKind::GroupedScatterBars
            | GraphKind::GroupedArea
    );
}

/// Bubble plots: the bubbles and the confidence ellipses of the groups.
fn bubble_extent(ctx: &Ctx<'_>, e: &mut Extent) {
    let spec = ctx.spec;
    let t = ctx.table;
    let b = &spec.bubble;
    for g in bubble_groups(t, b) {
        let ellipse = if b.ellipses {
            ellipse_points(
                &g.iter().map(|p| p.0).collect::<Vec<_>>(),
                &g.iter().map(|p| p.1).collect::<Vec<_>>(),
            )
        } else {
            None
        };
        // Confidence ellipses must fit inside the axes, like the bubbles themselves.
        for (x, y) in g.into_iter().chain(ellipse.unwrap_or_default()) {
            e.add_x(x);
            e.add_y(y, false);
        }
    }
}

/// Room above the data for the brackets of the comparisons and the letters, as a fraction
/// of the range.
fn headroom(ctx: &Ctx<'_>) -> f64 {
    let spec = ctx.spec;
    let mut head = 0.0;
    if let Some(p) = &spec.pairwise {
        let n = ctx.book(p.results).map_or(0, |b| {
            b.comparisons
                .iter()
                .filter(|c| p.threshold.is_none_or(|t| c.p <= t))
                .filter(|c| !p.hidden.contains(&(c.a, c.b)))
                .count()
        });
        head += 0.1 * n as f64;
    }
    if spec.letters.is_some() {
        head += 0.08;
    }
    head
}
