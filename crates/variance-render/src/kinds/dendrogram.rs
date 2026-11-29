//! Dendrograms of hierarchical clustering.

use super::{categorical, row_label_layout};
use crate::display::{DisplayList, HAlign, Stroke, Tag, VAlign};
use crate::graph::{Area, Ctx};
use crate::metrics::text_width;
use variance_core::style::Color;

// ============================================================ dendrogram
/// The dendrogram of the hierarchical clustering whose output table the graph shows (its
/// rows are already in dendrogram order: leaves are renumbered by row).
pub(super) fn analysis_tree(
    ctx: &Ctx<'_>,
    n_rows: usize,
) -> Option<variance_stats::cluster::Dendrogram> {
    if ctx.spec.source_output != Some(0) {
        return None;
    }
    let tree = ctx.book(ctx.spec.source)?.tree.as_ref()?;
    if tree.n != n_rows || tree.order.len() != n_rows {
        return None;
    }
    let mut pos = vec![0; tree.n];
    for (i, &leaf) in tree.order.iter().enumerate() {
        pos[leaf] = i;
    }
    let id = |c: usize| if c < tree.n { pos[c] } else { c };
    Some(variance_stats::cluster::Dendrogram {
        n: tree.n,
        merges: tree
            .merges
            .iter()
            .map(|&(a, b, height, size)| variance_stats::cluster::Merge {
                a: id(a),
                b: id(b),
                height,
                size,
            })
            .collect(),
        order: (0..tree.n).collect(),
    })
}

/// Draws the dendrogram of the rows, with their labels and the scale of the heights.
pub(super) fn draw_dendrogram(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area) {
    let t = ctx.table;
    let spec = ctx.spec;
    let cols: Vec<usize> = (0..t.datasets.len())
        .filter(|&d| {
            !categorical(t, d) && t.variable_type(d) != variance_core::table::VariableType::Label
        })
        .collect();
    let rows: Vec<usize> =
        (0..t.used_rows()).filter(|&r| cols.iter().all(|&c| t.value(c, 0, r).is_some())).collect();
    if rows.len() < 3 || cols.is_empty() {
        dl.text(
            area.x + area.w / 2.0,
            area.y + area.h / 2.0,
            "A dendrogram needs at least three complete rows",
            ctx.font(10.0),
            Color::rgb(130, 130, 130),
            HAlign::Center,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
        return;
    }
    let Some(tree) = row_tree(ctx, &cols, &rows) else { return };
    let font = ctx.font(9.0);
    let labels: Vec<String> = rows
        .iter()
        .map(|&r| {
            let l = t.row_label(r);
            if l.is_empty() { format!("{}", r + 1) } else { l }
        })
        .collect();
    let label_w = labels.iter().map(|l| text_width(l, &font)).fold(0.0, f32::max) + 6.0;
    let tree_w = (area.w - label_w).max(20.0);
    let cell_h = area.h / tree.order.len() as f32;
    let pos_of = |leaf: usize| tree.order.iter().position(|&o| o == leaf).unwrap_or(0) as f32;
    let hmax = tree.merges.last().map_or(1.0, |mm| mm.height).max(1e-12);
    let mut node_y: Vec<f32> = (0..tree.n).map(|l| area.y + cell_h * (pos_of(l) + 0.5)).collect();
    let mut node_x: Vec<f32> = vec![area.x + tree_w; tree.n];
    let st = Stroke::solid(spec.foreground, 0.9);
    for mm in &tree.merges {
        let x = area.x + tree_w * (1.0 - (mm.height / hmax) as f32);
        let (ya, yb) = (node_y[mm.a], node_y[mm.b]);
        dl.line((node_x[mm.a], ya), (x, ya), st.clone(), Tag::DataSet(0));
        dl.line((node_x[mm.b], yb), (x, yb), st.clone(), Tag::DataSet(0));
        dl.line((x, ya), (x, yb), st.clone(), Tag::DataSet(0));
        node_y.push((ya + yb) / 2.0);
        node_x.push(x);
    }
    let (leaf_size, leaf_step) = row_label_layout(cell_h);
    let leaf_font = ctx.font(leaf_size);
    for (leaf, label) in labels.iter().enumerate() {
        if !(pos_of(leaf) as usize).is_multiple_of(leaf_step) {
            continue;
        }
        dl.text(
            area.x + tree_w + 4.0,
            node_y[leaf],
            label.clone(),
            leaf_font.clone(),
            spec.foreground,
            HAlign::Left,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
    }
    height_scale(dl, ctx, area, tree_w, hmax);
}

/// The tree of the complete `rows`: the one of the clustering analysis whose output the
/// graph shows, or else a clustering of the standardized variables `cols`. `None` when the
/// clustering fails.
fn row_tree(
    ctx: &Ctx<'_>,
    cols: &[usize],
    rows: &[usize],
) -> Option<variance_stats::cluster::Dendrogram> {
    let t = ctx.table;
    // The tree of the clustering analysis whose output this is; otherwise standardized
    // variables, Euclidean distance, average linkage.
    let mut m: Vec<Vec<f64>> = rows
        .iter()
        .map(|&r| cols.iter().map(|&c| t.value(c, 0, r).unwrap_or(0.0)).collect())
        .collect();
    for j in 0..cols.len() {
        let v: Vec<f64> = m.iter().map(|r| r[j]).collect();
        let (mu, s) = (variance_stats::descriptive::mean(&v), variance_stats::descriptive::sd(&v));
        for r in &mut m {
            r[j] = if s > 0.0 { (r[j] - mu) / s } else { 0.0 };
        }
    }
    let dist =
        variance_stats::cluster::distance_matrix(&m, variance_stats::cluster::Distance::Euclidean);
    if let Some(tree) = analysis_tree(ctx, rows.len()) {
        return Some(tree);
    }
    variance_stats::cluster::hierarchical(&dist, variance_stats::cluster::Linkage::GroupAverage)
        .ok()
}

/// The scale of the merge heights below the tree, `tree_w` points wide, from `hmax` to 0.
fn height_scale(dl: &mut DisplayList, ctx: &Ctx<'_>, area: Area, tree_w: f32, hmax: f64) {
    let spec = ctx.spec;
    let st = Stroke::solid(spec.foreground, 0.9);
    // Height scale.
    let y = area.bottom() + 4.0;
    dl.line((area.x, y), (area.x + tree_w, y), st.clone(), Tag::None);
    for k in 0..=4 {
        let x = area.x + tree_w * k as f32 / 4.0;
        dl.line((x, y), (x, y + 3.0), st.clone(), Tag::None);
        let h = hmax * (1.0 - k as f64 / 4.0);
        dl.text(
            x,
            y + 4.0,
            variance_core::format::format_sig(h, 2),
            ctx.font(8.0),
            spec.foreground,
            HAlign::Center,
            VAlign::Top,
            0.0,
            Tag::None,
        );
    }
}
