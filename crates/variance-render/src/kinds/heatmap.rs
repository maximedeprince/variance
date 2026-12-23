//! Heat maps of grouped tables and of multiple variables.

use super::{analysis_tree, categorical};
use crate::display::{DisplayList, HAlign, Stroke, Tag, VAlign};
use crate::graph::{Area, Ctx};
use crate::metrics::text_width;
use variance_core::DataTable;
use variance_core::graph::GraphKind;
use variance_core::style::{Color, ColorMap};

/// Font size and step of labels written on rows `cell` points high: smaller labels first,
/// then one label out of `step`, so that labels never overlap.
pub(super) fn row_label_layout(cell: f32) -> (f32, usize) {
    let size = (cell * 0.9).clamp(5.0, 9.0);
    let step = ((size * 1.05) / cell.max(0.1)).ceil().max(1.0) as usize;
    (size, step)
}

/// Room taken right of the plotting area (row labels and color legend) and below it
/// (column labels, written at 45 degrees) by a heat map.
pub fn heatmap_margins(ctx: &Ctx<'_>) -> (f32, f32) {
    let t = ctx.table;
    let font = ctx.font(9.0);
    let rows = (0..t.used_rows()).map(|r| text_width(&t.row_label(r), &font)).fold(0.0, f32::max);
    let foreign = ctx.spec.datasets.iter().filter(|d| d.source.is_some());
    let foreign = foreign.filter_map(|d| ctx.table_of(d).datasets.get(d.dataset));
    let titles = t.datasets.iter().chain(foreign).map(|d| &d.title);
    let cols = titles.map(|title| text_width(title, &font)).fold(0.0, f32::max);
    let legend =
        if ctx.spec.legend.show { 10.0 + 23.0 + text_width("-0.000e-00", &font) } else { 0.0 };
    (4.0 + rows + legend + 6.0, 4.0 + cols * std::f32::consts::FRAC_1_SQRT_2 + 12.0)
}

/// Draws a heat map: a colored cell per value, with the row and column labels, the color
/// scale and, for multiple variables, the dendrogram of the rows.
pub(super) fn draw_heatmap(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area) {
    let t = ctx.table;
    let spec = ctx.spec;
    let mv = spec.kind == GraphKind::MvHeatmap;
    let Some(HeatmapValues { cols, mut rows, mut m }) = heatmap_values(ctx, mv) else { return };
    let mut dendro_w = 0.0;
    if mv && spec.heatmap.dendrograms && rows.len() > 2 {
        dendro_w = row_dendrogram(dl, ctx, area, &mut m, &mut rows);
    }
    let finite: Vec<f64> = m.iter().flatten().copied().filter(|v| v.is_finite()).collect();
    let (lo, hi) = if mv {
        (-2.5, 2.5)
    } else {
        finite.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)))
    };
    let cmap = spec.heatmap.effective_colormap(mv);
    let x0 = area.x + dendro_w;
    let cw = (area.w - dendro_w) / cols.len() as f32;
    let ch = area.h / rows.len() as f32;
    for (i, row) in m.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let color = if v.is_finite() {
                cmap.color((v - lo) / (hi - lo).max(1e-300))
            } else {
                Color::rgb(235, 235, 235)
            };
            let stroke = spec.heatmap.cell_borders.then(|| Stroke::solid(Color::WHITE, 0.5));
            dl.rect(
                x0 + cw * j as f32,
                area.y + ch * i as f32,
                cw,
                ch,
                Some(color),
                stroke,
                Tag::DataSet(cols[j].index),
            );
            if spec.heatmap.show_values && v.is_finite() {
                dl.text(
                    x0 + cw * (j as f32 + 0.5),
                    area.y + ch * (i as f32 + 0.5),
                    variance_core::format::format_sig(*v, 3),
                    ctx.font(8.0),
                    if (v - lo) / (hi - lo) > 0.6 { Color::BLACK } else { Color::WHITE },
                    HAlign::Center,
                    VAlign::Middle,
                    0.0,
                    Tag::DataSet(cols[j].index),
                );
            }
        }
    }
    let font = ctx.font(9.0);
    let (row_size, row_step) = row_label_layout(ch);
    let row_font = ctx.font(row_size);
    for (i, &r) in rows.iter().enumerate() {
        if i % row_step != 0 {
            continue;
        }
        dl.text(
            area.right() + 4.0,
            area.y + ch * (i as f32 + 0.5),
            t.row_label(r),
            row_font.clone(),
            spec.foreground,
            HAlign::Left,
            VAlign::Middle,
            0.0,
            Tag::XAxis,
        );
    }
    for (j, c) in cols.iter().enumerate() {
        dl.text(
            x0 + cw * (j as f32 + 0.5),
            area.bottom() + 4.0,
            c.table.datasets[c.dataset].title.clone(),
            font.clone(),
            spec.foreground,
            HAlign::Right,
            VAlign::Middle,
            45.0,
            Tag::YAxis,
        );
    }
    if spec.legend.show {
        gradient_legend(dl, ctx, area, &rows, (lo, hi), cmap);
    }
}

/// A column of a heat map: a data set, or a variable.
struct HeatmapColumn<'a> {
    /// Its table (a data set may come from another one).
    table: &'a DataTable,
    /// Its index in the table.
    dataset: usize,
    /// Its place among the plotted data sets, or its rank among the variables.
    index: usize,
}

impl HeatmapColumn<'_> {
    /// The mean of row `r`, NaN when it has no value.
    fn value(&self, r: usize) -> f64 {
        self.table.row_summary(self.dataset, r).map_or(f64::NAN, |s| s.mean)
    }
}

/// The values of a heat map.
struct HeatmapValues<'a> {
    /// The columns drawn.
    cols: Vec<HeatmapColumn<'a>>,
    /// Table rows with a value.
    rows: Vec<usize>,
    /// The values, one vector per row.
    m: Vec<Vec<f64>>,
}

/// The columns (variables or data sets), the rows with a value and the matrix of the
/// values; the variables of a multiple-variable table are standardized. `None` without
/// data.
fn heatmap_values<'a>(ctx: &Ctx<'a>, mv: bool) -> Option<HeatmapValues<'a>> {
    let t = ctx.table;
    let cols: Vec<HeatmapColumn<'_>> = if mv {
        (0..t.datasets.len())
            .filter(|&d| {
                !categorical(t, d)
                    && t.variable_type(d) != variance_core::table::VariableType::Label
            })
            .enumerate()
            .map(|(index, dataset)| HeatmapColumn { table: t, dataset, index })
            .collect()
    } else {
        let plotted = ctx.spec.datasets.iter().enumerate().filter(|(_, d)| d.visible);
        plotted
            .map(|(index, d)| HeatmapColumn { table: ctx.table_of(d), dataset: d.dataset, index })
            .filter(|c| c.dataset < c.table.datasets.len())
            .collect()
    };
    let n_rows = cols.iter().map(|c| c.table.used_rows()).fold(t.used_rows(), usize::max);
    let rows: Vec<usize> =
        (0..n_rows).filter(|&r| cols.iter().any(|c| c.value(r).is_finite())).collect();
    if rows.is_empty() || cols.is_empty() {
        return None;
    }
    let mut m: Vec<Vec<f64>> =
        rows.iter().map(|&r| cols.iter().map(|c| c.value(r)).collect()).collect();
    if mv {
        // Standardize each variable.
        for j in 0..cols.len() {
            let v: Vec<f64> = m.iter().map(|r| r[j]).filter(|x| x.is_finite()).collect();
            let (mu, s) =
                (variance_stats::descriptive::mean(&v), variance_stats::descriptive::sd(&v));
            for r in &mut m {
                r[j] = if s > 0.0 { (r[j] - mu) / s } else { 0.0 };
            }
        }
    }
    Some(HeatmapValues { cols, rows, m })
}

/// The dendrogram of the rows, left of the cells: the tree of the clustering analysis of
/// the table, or else a group-average clustering of the rows. The rows and the matrix are
/// put in the order of its leaves. Returns the width it takes (zero without a tree).
fn row_dendrogram(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    area: Area,
    m: &mut Vec<Vec<f64>>,
    rows: &mut Vec<usize>,
) -> f32 {
    let complete: Vec<Vec<f64>> = m
        .iter()
        .map(|r| r.iter().map(|v| if v.is_finite() { *v } else { 0.0 }).collect())
        .collect();
    let dist = variance_stats::cluster::distance_matrix(
        &complete,
        variance_stats::cluster::Distance::Euclidean,
    );
    let tree = analysis_tree(ctx, m.len()).map_or_else(
        || {
            variance_stats::cluster::hierarchical(
                &dist,
                variance_stats::cluster::Linkage::GroupAverage,
            )
        },
        Ok,
    );
    let Ok(tree) = tree else { return 0.0 };
    let dendro_w = area.w * 0.18;
    let order = tree.order.clone();
    *m = order.iter().map(|&i| m[i].clone()).collect();
    *rows = order.iter().map(|&i| rows[i]).collect();
    let cell_h = area.h / order.len() as f32;
    let pos_of = |leaf: usize| order.iter().position(|&o| o == leaf).unwrap_or(0) as f32;
    let hmax = tree.merges.last().map_or(1.0, |mm| mm.height).max(1e-12);
    let mut node_y: Vec<f32> = (0..tree.n).map(|l| area.y + cell_h * (pos_of(l) + 0.5)).collect();
    let mut node_x: Vec<f32> = vec![area.x + dendro_w; tree.n];
    for mm in &tree.merges {
        let x = area.x + dendro_w * (1.0 - (mm.height / hmax) as f32);
        let (ya, yb) = (node_y[mm.a], node_y[mm.b]);
        let st = Stroke::solid(ctx.spec.foreground, 0.75);
        dl.line((node_x[mm.a], ya), (x, ya), st.clone(), Tag::None);
        dl.line((node_x[mm.b], yb), (x, yb), st.clone(), Tag::None);
        dl.line((x, ya), (x, yb), st, Tag::None);
        node_y.push((ya + yb) / 2.0);
        node_x.push(x);
    }
    dendro_w
}

/// The color scale from `lo` to `hi`, right of the row labels.
fn gradient_legend(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    area: Area,
    rows: &[usize],
    (lo, hi): (f64, f64),
    cmap: ColorMap,
) {
    let (t, spec) = (ctx.table, ctx.spec);
    let font = ctx.font(9.0);
    let lx = area.right()
        + 4.0
        + rows.iter().map(|&r| text_width(&t.row_label(r), &font)).fold(0.0, f32::max)
        + 10.0;
    let lh = area.h * 0.6;
    for k in 0..40 {
        let f = k as f64 / 39.0;
        dl.rect(
            lx,
            area.y + lh * (1.0 - f as f32) - lh / 40.0,
            10.0,
            lh / 40.0 + 0.5,
            Some(cmap.color(f)),
            None,
            Tag::Legend,
        );
    }
    dl.text(
        lx + 13.0,
        area.y,
        variance_core::format::format_sig(hi, 3),
        font.clone(),
        spec.foreground,
        HAlign::Left,
        VAlign::Top,
        0.0,
        Tag::Legend,
    );
    dl.text(
        lx + 13.0,
        area.y + lh,
        variance_core::format::format_sig(lo, 3),
        font,
        spec.foreground,
        HAlign::Left,
        VAlign::Bottom,
        0.0,
        Tag::Legend,
    );
}
