//! Extraction of the clustering analyses.

use super::{Ex, ExResult, Unit, find};
use crate::case::TableSpec;
use variance_core::results::{ResultValue, RowStyle};

/// Position of an item in the table: a row ("Row 12" → 11) or a variable (its column).
fn item_position(ex: &Ex<'_>, label: &str) -> usize {
    if let Some(n) = label.strip_prefix("Row ").and_then(|s| s.parse::<usize>().ok()) {
        return n.saturating_sub(1);
    }
    match &ex.case.table {
        TableSpec::Mv { vars } => vars.iter().position(|v| v.name == label).unwrap_or(usize::MAX),
        _ => usize::MAX,
    }
}

/// Hierarchical clustering: number of items, cophenetic correlation, the merge heights
/// (sorted: their order does not depend on how a tie is broken), the sizes of the k clusters
/// (sorted) and the membership of each item, the clusters numbered by their first item in
/// table order.
///
/// # Errors
///
/// Returns an error if any expected clustering tab or summary row is missing.
pub fn hclust(ex: &mut Ex<'_>) -> ExResult<()> {
    let sum = ex.tab("Summary")?;
    ex.put_row("n_items", find(&sum.rows, "Items clustered"), 0, Unit::None)?;
    ex.put_row("coph", find(&sum.rows, "Cophenetic correlation coefficient"), 0, Unit::None)?;
    let fusion = ex.tab("Fusion table")?;
    let mut heights: Vec<f64> = fusion
        .rows
        .iter()
        .filter(|r| r.style == RowStyle::Normal)
        .map(|r| match r.cells.get(2) {
            Some(ResultValue::Number(v)) => *v,
            _ => f64::NAN,
        })
        .collect();
    heights.sort_by(f64::total_cmp);
    for (i, h) in heights.iter().enumerate() {
        ex.put(&format!("h.{i}"), *h, Unit::None);
    }
    let memb = ex.tab("Cluster membership")?;
    let mut items: Vec<(usize, String, i64)> = memb
        .rows
        .iter()
        .filter(|r| r.style == RowStyle::Normal)
        .map(|r| {
            let c = match r.cells.first() {
                Some(ResultValue::Integer(i)) => *i,
                _ => -1,
            };
            (item_position(ex, &r.label), r.label.clone(), c)
        })
        .collect();
    items.sort_by_key(|it| it.0);
    let mut order: Vec<i64> = Vec::new();
    for it in &items {
        if !order.contains(&it.2) {
            order.push(it.2);
        }
    }
    let mut sizes: Vec<usize> = vec![0; order.len()];
    for it in &items {
        let c = order.iter().position(|&c| c == it.2).unwrap_or(0);
        sizes[c] += 1;
        ex.put(&format!("memb.{}", it.1), c as f64, Unit::None);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    for (i, s) in sizes.iter().enumerate() {
        ex.put(&format!("size.{i}"), *s as f64, Unit::None);
    }
    Ok(())
}

/// K-means: total within and between sums of squares, mean silhouette, and for each cluster
/// (numbered by its first item in table order) its size, within SS and centroid, and for each
/// item its cluster, silhouette and distance to the centroid.
///
/// # Errors
///
/// Returns an error if any expected clustering tab or summary row is missing.
pub fn kmeans(ex: &mut Ex<'_>) -> ExResult<()> {
    let sum = ex.tab("Summary")?;
    ex.put_row("twss", find(&sum.rows, "Total within-cluster SS"), 0, Unit::None)?;
    ex.put_row("bss", find(&sum.rows, "Between-cluster SS"), 0, Unit::None)?;
    ex.put_row("sil", find(&sum.rows, "Mean silhouette width"), 0, Unit::None)?;
    let memb = ex.tab("Cluster membership")?;
    let mut items: Vec<(usize, &variance_core::results::ResultRow, i64)> = memb
        .rows
        .iter()
        .filter(|r| r.style == RowStyle::Normal)
        .map(|r| {
            let c = match r.cells.first() {
                Some(ResultValue::Integer(i)) => *i,
                _ => -1,
            };
            (item_position(ex, &r.label), r, c)
        })
        .collect();
    items.sort_by_key(|it| it.0);
    let mut order: Vec<i64> = Vec::new();
    for it in &items {
        if !order.contains(&it.2) {
            order.push(it.2);
        }
    }
    for (_, r, c) in &items {
        let canon = order.iter().position(|o| o == c).unwrap_or(0);
        ex.put(&format!("memb.{}", r.label), canon as f64, Unit::None);
        ex.put_cell(&format!("silh.{}", r.label), r.cells.get(1), Unit::None);
        ex.put_cell(&format!("dist.{}", r.label), r.cells.get(2), Unit::None);
    }
    let ct = ex.tab("Clusters")?;
    let centroid_rows: Vec<&variance_core::results::ResultRow> = ct
        .rows
        .iter()
        .skip_while(|r| !(r.style == RowStyle::Header && r.label == "Centroids"))
        .filter(|r| r.style == RowStyle::Normal)
        .collect();
    for (canon, c) in order.iter().enumerate() {
        let col = (*c - 1) as usize;
        ex.put_row(&format!("size.{canon}"), find(&ct.rows, "Size"), col, Unit::None)?;
        ex.put_row(&format!("wss.{canon}"), find(&ct.rows, "Within-cluster SS"), col, Unit::None)?;
        for (j, r) in centroid_rows.iter().enumerate() {
            ex.put_cell(&format!("centroid.{canon}.{j}"), r.cells.get(col), Unit::None);
        }
    }
    Ok(())
}
