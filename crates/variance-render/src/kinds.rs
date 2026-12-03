//! Data painters for every graph type.

use crate::display::{DisplayList, HAlign, Stroke, Tag, VAlign};
use crate::graph::{Area, Axes, Ctx};
use crate::series::{column_dists_in, grouped_dists_in};
use variance_core::DataTable;
use variance_core::graph::{BarLabels, GraphKind, Orientation};

mod annotations;
mod bubble;
mod column;
mod dendrogram;
mod extent;
mod forest;
mod grouped;
mod heatmap;
mod legend;
mod marks;
mod parts;
mod survival;
mod xy;

pub use annotations::annotations;
use bubble::{bubble_groups, draw_bubble, ellipse_points};
use column::draw_column;
use dendrogram::{analysis_tree, draw_dendrogram};
pub use extent::extent;
use forest::{draw_forest, forest_rows};
use grouped::draw_grouped;
pub use heatmap::heatmap_margins;
use heatmap::{draw_heatmap, row_label_layout};
pub(crate) use legend::bubble_radius;
pub use legend::{draw_extra_legends, extra_legend_width, legend_entries};
use marks::{
    BarStyle, Plane, bar, dot_offsets, error_bar, low_high, replicate_points, violin_outline,
};
pub use marks::{symbol, symbol_of, symbol_with};
use parts::{draw_dot_matrix, draw_parts_stacked, draw_pie};
use survival::{RISK_TITLE, draw_survival, survival_curves};
pub use survival::{risk_label_gap, risk_label_width};
use xy::{clip_polyline, draw_xy, stepped};

/// Whether bars/boxes are drawn horizontally.
pub fn is_horizontal(spec: &variance_core::GraphSpec) -> bool {
    if spec.kind == GraphKind::Forest {
        return true;
    }
    spec.orientation == Orientation::Horizontal
        && matches!(
            spec.kind,
            GraphKind::ColumnBar
                | GraphKind::ColumnScatterBar
                | GraphKind::ColumnBox
                | GraphKind::ColumnFloatingBar
                | GraphKind::GroupedInterleaved
                | GraphKind::GroupedStacked
                | GraphKind::GroupedSeparated
                | GraphKind::GroupedBox
        )
}

/// Whether the graph plots XY data.
fn is_xy(kind: GraphKind) -> bool {
    matches!(
        kind,
        GraphKind::XyPoints
            | GraphKind::XyPointsLines
            | GraphKind::XyLines
            | GraphKind::XySpikes
            | GraphKind::XyArea
            | GraphKind::XyBars
            | GraphKind::XyReplicates
            | GraphKind::XyReplicatesConnected
            | GraphKind::XyReplicatesMeans
            | GraphKind::XyStaircase
    )
}

/// Whether the graph is a column graph (one category per data set).
fn is_column(kind: GraphKind) -> bool {
    matches!(
        kind,
        GraphKind::ColumnScatter
            | GraphKind::ColumnScatterBar
            | GraphKind::ColumnBar
            | GraphKind::ColumnBox
            | GraphKind::ColumnViolin
            | GraphKind::ColumnBeforeAfter
            | GraphKind::ColumnMeanError
            | GraphKind::ColumnFloatingBar
            | GraphKind::ColumnEstimation
            | GraphKind::ColumnLowHigh
            | GraphKind::ColumnBoxViolin
            | GraphKind::ColumnRaincloud
            | GraphKind::NestedSuperPlot
    )
}

/// Whether the graph is a grouped graph (rows by data sets).
fn is_grouped(kind: GraphKind) -> bool {
    matches!(
        kind,
        GraphKind::GroupedInterleaved
            | GraphKind::GroupedStacked
            | GraphKind::GroupedSeparated
            | GraphKind::GroupedScatter
            | GraphKind::GroupedPointsLines
            | GraphKind::GroupedBox
            | GraphKind::GroupedScatterBars
            | GraphKind::GroupedSuperimposed
            | GraphKind::GroupedSeparatedScatter
            | GraphKind::GroupedLowHigh
            | GraphKind::GroupedViolin
            | GraphKind::GroupedArea
            | GraphKind::GroupedReplicatesConnected
    )
}

/// Grouped graphs with one block of rows per data set.
fn separated(kind: GraphKind) -> bool {
    matches!(kind, GraphKind::GroupedSeparated | GraphKind::GroupedSeparatedScatter)
}

/// Grouped graphs drawing every data set at the place of its row (not side by side).
fn superimposed(kind: GraphKind) -> bool {
    matches!(
        kind,
        GraphKind::GroupedStacked
            | GraphKind::GroupedPointsLines
            | GraphKind::GroupedSuperimposed
            | GraphKind::GroupedArea
            | GraphKind::GroupedReplicatesConnected
    )
}

/// Whether the data set `ds` is a categorical variable.
pub(crate) fn categorical(t: &DataTable, ds: usize) -> bool {
    t.variable_type(ds) == variance_core::table::VariableType::Categorical
}

// ============================================================ main dispatch
/// Draws the data of a graph with axes.
pub fn draw(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, area: Area) {
    draw_data(dl, ctx, axes, area);
    if ctx.spec.identity_line && is_xy(ctx.spec.kind) {
        draw_identity_line(dl, ctx, axes, area);
    }
    if let Some(labels) = &ctx.spec.bar_labels {
        draw_bar_labels(dl, ctx, axes, labels);
    }
}

/// Line of identity (Y = X) across the common range of both axes.
fn draw_identity_line(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, area: Area) {
    let (x0, x1) = (axes.x.min.min(axes.x.max), axes.x.min.max(axes.x.max));
    let (y0, y1) = (axes.y.min.min(axes.y.max), axes.y.min.max(axes.y.max));
    let (lo, hi) = (x0.max(y0), x1.min(y1));
    if lo >= hi {
        return;
    }
    let n = 64;
    let pts: Vec<(f32, f32)> = (0..=n)
        .filter_map(|k| {
            let v = lo + (hi - lo) * k as f64 / n as f64;
            Some((axes.x.to_px(v)?, axes.y.to_px(v)?))
        })
        .collect();
    for seg in clip_polyline(&pts, area) {
        dl.polyline(
            seg,
            Stroke::dashed(ctx.spec.foreground, 0.8, variance_core::style::LineDash::Dash),
            Tag::None,
        );
    }
}

/// Value (and/or count) written above each bar.
fn draw_bar_labels(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, labels: &BarLabels) {
    let spec = ctx.spec;
    let p = Plane { axes, horizontal: is_horizontal(spec) };
    let font = ctx.font(labels.font_size);
    let text_of = |center: f64, n: usize| {
        let mut parts = Vec::new();
        if labels.value && center.is_finite() {
            let v = match labels.decimals {
                Some(d) => format!("{center:.*}", d as usize),
                None => variance_core::format::format_sig(center, 3),
            };
            let v = if labels.thousands { crate::scale::group_thousands(&v) } else { v };
            parts.push(format!("{}{v}{}", labels.prefix, labels.suffix));
        }
        if labels.count && n > 0 {
            parts.push(format!("n={n}"));
        }
        parts.join(" ")
    };
    let show_err = spec.error_kind != variance_core::graph::ErrorKind::None && !labels.inside;
    let color = labels.color.unwrap_or(spec.foreground);
    let mut put = |c: f32, top: f64, text: String| {
        if text.is_empty() || !top.is_finite() {
            return;
        }
        let v = p.valc(top);
        // Above the bar (or the error bar), or inside its top; across or along the bar.
        let (x, y, ha, va, angle) = match (p.horizontal, labels.vertical, labels.inside) {
            (true, _, false) => (v + 4.0, c, HAlign::Left, VAlign::Middle, 0.0),
            (true, _, true) => (v - 4.0, c, HAlign::Right, VAlign::Middle, 0.0),
            (false, false, false) => (c, v - 3.0, HAlign::Center, VAlign::Bottom, 0.0),
            (false, false, true) => (c, v + 3.0, HAlign::Center, VAlign::Top, 0.0),
            (false, true, false) => (c, v - 3.0, HAlign::Left, VAlign::Middle, 90.0),
            (false, true, true) => (c, v + 3.0, HAlign::Right, VAlign::Middle, 90.0),
        };
        dl.text(x, y, text, font.clone(), color, ha, va, angle, Tag::None);
    };
    if matches!(spec.kind, GraphKind::ColumnBar | GraphKind::ColumnScatterBar) {
        for (pos, (_, _, d)) in
            column_dists_in(Some(ctx.project), ctx.table, spec).iter().enumerate()
        {
            let top = if show_err && d.hi.is_finite() { d.hi.max(d.center) } else { d.center };
            put(p.cat(pos as f64), top, text_of(d.center, d.values.len()));
        }
    } else if matches!(
        spec.kind,
        GraphKind::GroupedInterleaved | GraphKind::GroupedSeparated | GraphKind::GroupedStacked
    ) {
        let (rows, sets) = grouped_dists_in(Some(ctx.project), ctx.table, spec);
        let n = sets.len().max(1);
        let group_w = p.width() * spec.bar_width;
        let bw = group_w / n as f32;
        if spec.kind == GraphKind::GroupedStacked {
            for r in 0..rows.len() {
                let total: f64 =
                    sets.iter().map(|s| s.2[r].center).filter(|v| v.is_finite() && *v > 0.0).sum();
                let count: usize = sets.iter().map(|s| s.2[r].values.len()).sum();
                put(p.cat(r as f64), total, text_of(total, count));
            }
        } else {
            for (k, (_, _, dists)) in sets.iter().enumerate() {
                for (r, d) in dists.iter().enumerate() {
                    let c = if spec.kind == GraphKind::GroupedSeparated {
                        p.cat((k * rows.len() + r) as f64)
                    } else {
                        p.cat(r as f64) - group_w / 2.0 + bw * (k as f32 + 0.5)
                    };
                    let top =
                        if show_err && d.hi.is_finite() { d.hi.max(d.center) } else { d.center };
                    put(c, top, text_of(d.center, d.values.len()));
                }
            }
        }
    }
}

/// Draws the data in the style of the graph type.
fn draw_data(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, area: Area) {
    let kind = ctx.spec.kind;
    if is_xy(kind) {
        draw_xy(dl, ctx, axes, area);
    } else if is_column(kind) {
        draw_column(dl, ctx, axes);
    } else if is_grouped(kind) {
        draw_grouped(dl, ctx, axes);
    } else if kind.is_survival() {
        draw_survival(dl, ctx, axes);
    } else if kind == GraphKind::Bubble {
        draw_bubble(dl, ctx, axes);
    } else if kind == GraphKind::Forest {
        draw_forest(dl, ctx, axes);
    }
}

// ============================================================ graphs without axes
/// Draws pies, donuts, stacked parts, dot matrices and heat maps.
pub fn draw_no_axes(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area) {
    match ctx.spec.kind {
        GraphKind::Pie | GraphKind::Donut => draw_pie(dl, ctx, area),
        GraphKind::PartsStacked => draw_parts_stacked(dl, ctx, area),
        GraphKind::DotMatrix => draw_dot_matrix(dl, ctx, area),
        GraphKind::GroupedHeatmap | GraphKind::MvHeatmap => draw_heatmap(dl, ctx, area),
        GraphKind::Dendrogram => draw_dendrogram(dl, ctx, area),
        _ => {}
    }
}
