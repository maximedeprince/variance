//! The entries of the legend, and the extra legends beside it (bubble sizes and the color
//! scale of heat maps).

use super::{categorical, survival_curves, survival_line_width};
use crate::display::{DisplayList, HAlign, Prim, Stroke, Tag, VAlign};
use crate::graph::{Ctx, LegendEntry};
use crate::metrics::text_width;
use crate::series::grouped_dists_in;
use variance_core::DataTable;
use variance_core::graph::{GraphKind, PlottedDataSet};
use variance_core::style::{Color, ColorMap, SymbolShape};

// ============================================================ legend
/// Legend entries for the graph.
pub fn legend_entries(ctx: &Ctx<'_>) -> Vec<LegendEntry> {
    let mut entries = legend_entries_in_order(ctx);
    if ctx.spec.legend.reverse {
        entries.reverse();
    }
    entries
}

/// The entries of the legend, in the order of the data sets.
fn legend_entries_in_order(ctx: &Ctx<'_>) -> Vec<LegendEntry> {
    let spec = ctx.spec;
    let t = ctx.table;
    if spec.transpose && spec.kind.is_grouped() {
        return transposed_entries(ctx);
    }
    match spec.kind {
        GraphKind::NestedSuperPlot => superplot_entries(ctx),
        k if k.is_column() => Vec::new(),
        GraphKind::Pie | GraphKind::Donut | GraphKind::PartsStacked | GraphKind::DotMatrix => (0
            ..t.used_rows())
            .map(|r| LegendEntry {
                label: t.row_label(r),
                color: ctx.scheme.color(r),
                symbol: None,
                line: false,
                tag: Tag::Legend,
                ..LegendEntry::default()
            })
            .collect(),
        GraphKind::GroupedHeatmap
        | GraphKind::MvHeatmap
        | GraphKind::Forest
        | GraphKind::Dendrogram => Vec::new(),
        GraphKind::Bubble => bubble_entries(ctx),
        k if k.is_survival() => survival_curves(ctx)
            .iter()
            .filter(|(i, _, _)| spec.datasets[*i].in_legend)
            .map(|(i, _, name)| survival_entry(ctx, *i, name))
            .collect(),
        _ => spec
            .datasets
            .iter()
            .enumerate()
            .filter(|(_, d)| d.visible && d.in_legend && d.dataset < ctx.table_of(d).datasets.len())
            .map(|(i, d)| dataset_entry(ctx, i, d))
            .collect(),
    }
}

/// Legend entries for a `SuperPlot`: one color + shape entry per biological replicate subcolumn.
fn superplot_entries(ctx: &Ctx<'_>) -> Vec<LegendEntry> {
    let mut n_sub = 0usize;
    for d in ctx.spec.datasets.iter().filter(|d| d.visible) {
        if let Some(ds) = ctx.table_of(d).datasets.get(d.dataset) {
            n_sub = n_sub.max(ds.subcolumns.len());
        }
    }
    if n_sub <= 1 {
        return Vec::new();
    }
    let first_ds = ctx
        .spec
        .datasets
        .iter()
        .find(|d| d.visible)
        .and_then(|d| ctx.table_of(d).datasets.get(d.dataset));
    (0..n_sub)
        .map(|sub| {
            let label = first_ds
                .and_then(|ds| ds.subcolumn_titles.get(sub))
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map_or_else(|| format!("Replicate {}", sub + 1), ToString::to_string);
            let shape =
                super::column::SUPERPLOT_SHAPES[sub % super::column::SUPERPLOT_SHAPES.len()];
            LegendEntry {
                label,
                color: ctx.scheme.color(sub),
                symbol: Some(shape),
                line: false,
                tag: Tag::Legend,
                filled: true,
                border: Some((Color::BLACK, 0.9)),
                line_style: None,
            }
        })
        .collect()
}

/// The text of the legend entry of `d`: its own, or else the title of the data set.
fn entry_text(d: &PlottedDataSet, title: &str) -> String {
    if d.legend_text.trim().is_empty() { title.to_string() } else { d.legend_text.clone() }
}

/// The entry of the survival curve of the plotted data set `i`: its symbol when the curve is
/// drawn as points, or else its line.
fn survival_entry(ctx: &Ctx<'_>, i: usize, title: &str) -> LegendEntry {
    let d = &ctx.spec.datasets[i];
    let fmt = &d.format;
    let color = ctx.color(i);
    let points = ctx.spec.kind == GraphKind::SurvivalPoints;
    LegendEntry {
        label: entry_text(d, title),
        color,
        symbol: points.then_some(fmt.symbol),
        line: !points,
        tag: Tag::DataSet(i),
        filled: fmt.symbol_filled,
        border: Some((fmt.symbol_border.unwrap_or(color), fmt.symbol_border_width)),
        line_style: Some((color, survival_line_width(fmt))),
    }
}

/// Transposed grouped graphs: one entry per row of the table.
fn transposed_entries(ctx: &Ctx<'_>) -> Vec<LegendEntry> {
    let spec = ctx.spec;
    let t = ctx.table;
    let bars = matches!(
        spec.kind,
        GraphKind::GroupedInterleaved
            | GraphKind::GroupedStacked
            | GraphKind::GroupedSeparated
            | GraphKind::GroupedBox
            | GraphKind::GroupedViolin
            | GraphKind::GroupedArea
    );
    grouped_dists_in(Some(ctx.project), t, spec)
        .1
        .into_iter()
        .map(|(i, title, _)| LegendEntry {
            label: title,
            color: ctx.color(i),
            symbol: (!bars).then_some(SymbolShape::Circle),
            line: false,
            tag: Tag::DataSet(i),
            ..LegendEntry::default()
        })
        .collect()
}

/// Bubble plots colored by a categorical variable: one entry per level.
fn bubble_entries(ctx: &Ctx<'_>) -> Vec<LegendEntry> {
    let b = &ctx.spec.bubble;
    let t = ctx.table;
    let Some(cv) = b.color.filter(|&c| b.color_legend && categorical(t, c)) else {
        return Vec::new();
    };
    t.levels(cv)
        .into_iter()
        .enumerate()
        .map(|(i, l)| LegendEntry {
            label: l,
            color: ctx.scheme.color(i),
            symbol: Some(SymbolShape::Circle),
            line: false,
            tag: Tag::Legend,
            ..LegendEntry::default()
        })
        .collect()
}

/// The entry of the plotted data set `d` (number `i`): its symbol, or its bar color, and
/// its connecting line or fitted curve.
fn dataset_entry(ctx: &Ctx<'_>, i: usize, d: &PlottedDataSet) -> LegendEntry {
    let spec = ctx.spec;
    let t = ctx.table_of(d);
    let k = spec.kind;
    let bars = matches!(
        k,
        GraphKind::GroupedInterleaved
            | GraphKind::GroupedStacked
            | GraphKind::GroupedSeparated
            | GraphKind::XyBars
            | GraphKind::GroupedBox
            | GraphKind::GroupedViolin
            | GraphKind::GroupedArea
    );
    // A data set with a fitted curve shows the curve through its symbol.
    let curve = spec.curves.iter().find(|c| {
        c.line.show
            && ctx
                .book(c.results)
                .and_then(|b| b.curves.get(c.curve))
                .is_some_and(|cv| cv.dataset == Some(d.dataset))
    });
    let connecting = d.format.line.show
        && !matches!(
            k,
            GraphKind::XyPoints
                | GraphKind::XyReplicates
                | GraphKind::GroupedScatter
                | GraphKind::GroupedScatterBars
                | GraphKind::GroupedSuperimposed
                | GraphKind::GroupedSeparatedScatter
                | GraphKind::XySpikes
        );
    let color = ctx.color(i);
    LegendEntry {
        label: entry_text(d, &t.datasets[d.dataset].title),
        color,
        symbol: if bars {
            None
        } else if d.format.show_symbols {
            Some(d.format.symbol)
        } else {
            None
        },
        line: !bars && (connecting || curve.is_some()),
        tag: Tag::DataSet(i),
        filled: d.format.symbol_filled,
        border: Some((d.format.symbol_border.unwrap_or(color), d.format.symbol_border_width)),
        line_style: if connecting {
            Some((d.format.line.color.unwrap_or(color), d.format.line.width))
        } else {
            curve.map(|c| (c.line.color.unwrap_or(color), c.line.width))
        },
    }
}

// ============================================================ bubble legends
/// Range of a continuous bubble variable.
fn bubble_range(t: &DataTable, var: usize) -> Option<(f64, f64)> {
    let (lo, hi) = (0..t.used_rows())
        .filter_map(|r| t.value(var, 0, r))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
}

/// Radius (points) of a bubble for value `v` of a size variable spanning `lo..hi`.
pub(crate) fn bubble_radius(v: f64, lo: f64, hi: f64) -> f32 {
    3.0 + 12.0 * (((v - lo) / (hi - lo).max(1e-300)).clamp(0.0, 1.0).sqrt() as f32)
}

/// Width needed right of the plot by the gradient (continuous color) and size legends of
/// a bubble plot, 0 when there is none or when the legend is hidden.
pub fn extra_legend_width(ctx: &Ctx<'_>) -> f32 {
    if ctx.spec.kind != GraphKind::Bubble || !ctx.spec.legend.show {
        return 0.0;
    }
    let b = &ctx.spec.bubble;
    let t = ctx.table;
    let font = ctx.font(ctx.spec.legend.font_size);
    let mut w: f32 = 0.0;
    if let Some(c) = b.color.filter(|&c| b.color_legend && !categorical(t, c))
        && let Some((lo, hi)) = bubble_range(t, c)
    {
        let labels =
            [variance_core::format::format_sig(lo, 3), variance_core::format::format_sig(hi, 3)];
        let lw = labels.iter().map(|l| text_width(l, &font)).fold(0.0, f32::max);
        w = w.max((16.0 + lw).max(text_width(&t.datasets[c].title, &font)) + 12.0);
    }
    if let Some(sv) = b.size.filter(|_| b.size_legend)
        && let Some((lo, hi)) = bubble_range(t, sv)
    {
        let lw = text_width(&variance_core::format::format_sig(hi, 3), &font);
        w = w.max(
            (2.0 * bubble_radius(hi, lo, hi) + 8.0 + lw)
                .max(text_width(&t.datasets[sv].title, &font))
                + 12.0,
        );
    }
    w
}

/// Draws the gradient and size legends of a bubble plot from `(x, y)` downwards.
pub fn draw_extra_legends(dl: &mut DisplayList, ctx: &Ctx<'_>, x: f32, y: f32) {
    if ctx.spec.kind != GraphKind::Bubble {
        return;
    }
    let y = color_scale_legend(dl, ctx, x, y);
    size_legend(dl, ctx, x, y);
}

/// The color scale of a continuous color variable of a bubble plot, from `y` down; returns
/// the height reached.
fn color_scale_legend(dl: &mut DisplayList, ctx: &Ctx<'_>, x: f32, mut y: f32) -> f32 {
    let b = &ctx.spec.bubble;
    let t = ctx.table;
    let fs = ctx.spec.legend.font_size;
    let font = ctx.font(fs);
    let fg = ctx.spec.foreground;
    let fmt = |v: f64| variance_core::format::format_sig(v, 3);
    if let Some(c) = b.color.filter(|&c| b.color_legend && !categorical(t, c))
        && let Some((lo, hi)) = bubble_range(t, c)
    {
        dl.text(
            x,
            y,
            t.datasets[c].title.clone(),
            font.clone().bold(),
            fg,
            HAlign::Left,
            VAlign::Top,
            0.0,
            Tag::Legend,
        );
        y += fs * 1.5;
        let (bar_h, steps) = (80.0, 32);
        for k in 0..steps {
            // Top = highest value unless reversed.
            let f = k as f64 / (steps - 1) as f64;
            let frac = if b.reverse_color_legend { f } else { 1.0 - f };
            let color = ColorMap::Viridis.color(frac);
            dl.rect(
                x,
                y + bar_h * k as f32 / steps as f32,
                12.0,
                bar_h / steps as f32 + 0.3,
                Some(color),
                None,
                Tag::Legend,
            );
        }
        dl.rect(x, y, 12.0, bar_h, None, Some(Stroke::solid(fg, 0.5)), Tag::Legend);
        let (top, bottom) = if b.reverse_color_legend { (lo, hi) } else { (hi, lo) };
        dl.text(
            x + 16.0,
            y,
            fmt(top),
            font.clone(),
            fg,
            HAlign::Left,
            VAlign::Top,
            0.0,
            Tag::Legend,
        );
        dl.text(
            x + 16.0,
            y + bar_h,
            fmt(bottom),
            font.clone(),
            fg,
            HAlign::Left,
            VAlign::Bottom,
            0.0,
            Tag::Legend,
        );
        y += bar_h + fs * 1.2;
    }
    y
}

/// Bubbles of the smallest, middle and largest sizes of the size variable, from `y` down.
fn size_legend(dl: &mut DisplayList, ctx: &Ctx<'_>, x: f32, mut y: f32) {
    let b = &ctx.spec.bubble;
    let t = ctx.table;
    let fs = ctx.spec.legend.font_size;
    let font = ctx.font(fs);
    let fg = ctx.spec.foreground;
    let fmt = |v: f64| variance_core::format::format_sig(v, 3);
    if let Some(sv) = b.size.filter(|_| b.size_legend)
        && let Some((lo, hi)) = bubble_range(t, sv)
    {
        dl.text(
            x,
            y,
            t.datasets[sv].title.clone(),
            font.clone().bold(),
            fg,
            HAlign::Left,
            VAlign::Top,
            0.0,
            Tag::Legend,
        );
        y += fs * 1.6;
        let mut values = [lo, (lo + hi) / 2.0, hi];
        if b.reverse_size_legend {
            values.reverse();
        }
        let rmax = bubble_radius(hi, lo, hi);
        for v in values {
            let r = bubble_radius(v, lo, hi);
            let cy = y + r.max(fs * 0.5);
            dl.push(
                Prim::Circle {
                    cx: x + rmax,
                    cy,
                    r,
                    fill: Some(Color::rgb(150, 150, 150).with_alpha(120)),
                    stroke: Some(Stroke::solid(fg, 0.6)),
                },
                Tag::Legend,
            );
            dl.text(
                x + 2.0 * rmax + 6.0,
                cy,
                fmt(v),
                font.clone(),
                fg,
                HAlign::Left,
                VAlign::Middle,
                0.0,
                Tag::Legend,
            );
            y += 2.0 * r.max(fs * 0.5) + 4.0;
        }
    }
}
