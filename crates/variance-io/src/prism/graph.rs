//! Best-effort import of Prism 10+ graph sheets from a `.prism` ZIP archive.
//!
//! Reads user-owned graph metadata (title, linked table / data sets, mapped [`GraphKind`],
//! axis titles, scales, manual ranges, legend visibility, and bar orientation). Unsupported or
//! analysis-only graphs are skipped gracefully without failing the project import.

use serde_json::Value;
use std::collections::HashMap;
use variance_core::graph::{Axis, AxisScale, GraphKind, GraphSpec, Orientation};
use variance_core::ids::SheetId;
use variance_core::table::TableKind;

/// Mapping from Prism data sheet, table, and dataset UIDs to imported Variance tables.
#[derive(Default)]
pub(super) struct TableIndex {
    /// Prism data sheet UID -> imported Variance table target.
    pub(super) sheets: HashMap<String, TableTarget>,
    /// Prism `table.uid` -> imported Variance table target.
    pub(super) tables: HashMap<String, TableTarget>,
    /// Prism dataset UID -> `(imported Variance table target, dataset index)`.
    pub(super) datasets: HashMap<String, (TableTarget, usize)>,
}

/// Imported Variance table referenced by a Prism graph.
#[derive(Clone, Copy)]
pub(super) struct TableTarget {
    /// Variance sheet identifier.
    pub(super) sheet_id: SheetId,
    /// Variance table type.
    pub(super) table_kind: TableKind,
    /// Number of Y data sets in the imported table.
    pub(super) dataset_count: usize,
}

/// Attempts to build a Variance [`GraphSpec`] and sheet name from a parsed Prism graph JSON object.
///
/// Returns `None` if the graph does not reference any imported data table (for example, an
/// analysis-only graph whose source analysis was not imported).
pub(super) fn import_graph(
    json: &Value,
    fallback_title: &str,
    index: &TableIndex,
) -> Option<(String, GraphSpec)> {
    let (target, explicit_datasets) = resolve_source_table(json, index)?;
    let datasets: Vec<usize> = if explicit_datasets.is_empty() {
        (0..target.dataset_count).collect()
    } else {
        explicit_datasets
    };

    let sheet_title = extract_text(json.get("title"))
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fallback_title.to_string());
    let plot_title = extract_text(json.get("graphTitle"))
        .or_else(|| extract_text(json.get("plotTitle")))
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| sheet_title.clone());

    let mut spec = GraphSpec::new(target.sheet_id, target.table_kind, &datasets);
    spec.title = plot_title;

    let hints = collect_type_hints(json);
    let kind = map_graph_kind(target.table_kind, &hints);
    spec.set_kind(kind);

    if hints.iter().any(|h| h.contains("horizontal"))
        || json
            .get("orientation")
            .and_then(Value::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("horizontal"))
    {
        spec.orientation = Orientation::Horizontal;
    }

    if let Some(show_legend) = extract_legend_visibility(json) {
        spec.legend.show = show_legend;
    }

    apply_axis_from_keys(json, &["xAxis", "x"], &mut spec.x_axis);
    apply_axis_from_keys(json, &["yAxis", "yLeftAxis", "leftYAxis", "y"], &mut spec.y_axis);
    apply_axis_from_keys(json, &["y2Axis", "yRightAxis", "rightYAxis"], &mut spec.y2_axis);

    Some((sheet_title, spec))
}

/// Resolves the linked Variance table and optional subset of dataset indices referenced by `json`.
fn resolve_source_table(json: &Value, index: &TableIndex) -> Option<(TableTarget, Vec<usize>)> {
    let mut matched_target: Option<TableTarget> = None;
    let mut matched_datasets: Vec<usize> = Vec::new();
    let mut referenced_ids = Vec::new();
    collect_candidate_ids(json, &mut referenced_ids, 0, false);

    for id in &referenced_ids {
        if let Some(&(target, ds_idx)) = index.datasets.get(id) {
            match matched_target {
                None => {
                    matched_target = Some(target);
                    if !matched_datasets.contains(&ds_idx) {
                        matched_datasets.push(ds_idx);
                    }
                }
                Some(existing) if existing.sheet_id == target.sheet_id => {
                    if !matched_datasets.contains(&ds_idx) {
                        matched_datasets.push(ds_idx);
                    }
                }
                Some(_) => {}
            }
        }
    }
    if let Some(target) = matched_target {
        return Some((target, matched_datasets));
    }

    for id in &referenced_ids {
        if let Some(&target) = index.tables.get(id).or_else(|| index.sheets.get(id)) {
            return Some((target, Vec::new()));
        }
    }
    None
}

/// Recursively collects string UIDs from table/dataset reference fields (depth-bounded).
///
/// Generic `"uid"` and `"id"` keys are only collected once inside an explicit data-reference
/// container (`datasets`, `series`, `table`, etc.) so a graph's own UID or unrelated axis/style
/// identifiers are never mistaken for a source table or dataset reference.
fn collect_candidate_ids(val: &Value, out: &mut Vec<String>, depth: usize, in_data_context: bool) {
    if depth > 6 {
        return;
    }
    match val {
        Value::Object(map) => {
            for (k, v) in map {
                let kl = k.to_ascii_lowercase();
                let is_explicit_ref = matches!(
                    kl.as_str(),
                    "dataset"
                        | "datasets"
                        | "datasetuid"
                        | "datasetid"
                        | "plotteddatasets"
                        | "tableuid"
                        | "tableid"
                        | "sourcetable"
                        | "datatable"
                        | "datasheet"
                        | "datasheetuid"
                        | "data"
                        | "series"
                        | "curves"
                        | "plots"
                );
                let is_generic_id = in_data_context && matches!(kl.as_str(), "uid" | "id");
                let accept = is_explicit_ref || is_generic_id;
                match v {
                    Value::String(s) if accept && !s.is_empty() && s.len() <= 80 => {
                        out.push(s.clone());
                    }
                    Value::Array(arr) if is_explicit_ref => {
                        for item in arr {
                            match item {
                                Value::String(s) if !s.is_empty() && s.len() <= 80 => {
                                    out.push(s.clone());
                                }
                                _ => collect_candidate_ids(item, out, depth + 1, true),
                            }
                        }
                    }
                    Value::Object(_) | Value::Array(_) if is_explicit_ref => {
                        collect_candidate_ids(v, out, depth + 1, true);
                    }
                    Value::Object(_) if kl == "graph" || kl == "plot" => {
                        collect_candidate_ids(v, out, depth + 1, false);
                    }
                    _ => {}
                }
            }
        }
        Value::Array(arr) if in_data_context => {
            for item in arr {
                collect_candidate_ids(item, out, depth + 1, true);
            }
        }
        _ => {}
    }
}

/// Extracts plain text from either `"text"` or `{"string": "text"}`.
fn extract_text(val: Option<&Value>) -> Option<String> {
    match val? {
        Value::String(s) => Some(s.clone()),
        Value::Object(map) => map.get("string").and_then(Value::as_str).map(ToString::to_string),
        _ => None,
    }
}

/// Collects lowercase graph-type hint strings from top-level and nested `graph` fields.
fn collect_type_hints(json: &Value) -> Vec<String> {
    let mut hints = Vec::new();
    let keys = ["graphType", "type", "plotType", "subType", "chartType", "style", "appearance"];
    for root in [Some(json), json.get("graph"), json.get("plot")].into_iter().flatten() {
        for key in keys {
            if let Some(s) = root.get(key).and_then(Value::as_str) {
                hints.push(s.to_ascii_lowercase());
            }
        }
    }
    hints
}

/// Maps Prism graph-type hint strings to the closest native Variance [`GraphKind`] for `table_kind`.
fn map_graph_kind(table_kind: TableKind, hints: &[String]) -> GraphKind {
    let has = |needle: &str| hints.iter().any(|h| h.contains(needle));
    match table_kind {
        TableKind::XY => map_xy_kind(has),
        TableKind::Column => map_column_kind(has),
        TableKind::Grouped => map_grouped_kind(has),
        TableKind::Contingency => {
            if has("stack") {
                GraphKind::GroupedStacked
            } else {
                GraphKind::GroupedInterleaved
            }
        }
        TableKind::Survival if has("error") => GraphKind::SurvivalErrors,
        TableKind::Survival if has("point") || has("symbol") => GraphKind::SurvivalPoints,
        TableKind::Survival => GraphKind::Survival,
        TableKind::PartsOfWhole if has("donut") || has("doughnut") => GraphKind::Donut,
        TableKind::PartsOfWhole if has("bar") || has("stack") => GraphKind::PartsStacked,
        TableKind::PartsOfWhole if has("dot") || has("matrix") => GraphKind::DotMatrix,
        TableKind::PartsOfWhole => GraphKind::Pie,
        TableKind::MultipleVariables if has("heat") => GraphKind::MvHeatmap,
        TableKind::MultipleVariables if has("forest") => GraphKind::Forest,
        TableKind::MultipleVariables => GraphKind::Bubble,
        TableKind::Nested if has("violin") => GraphKind::ColumnViolin,
        TableKind::Nested if has("box") => GraphKind::ColumnBox,
        TableKind::Nested if has("bar") => GraphKind::ColumnScatterBar,
        TableKind::Nested => GraphKind::NestedSuperPlot,
    }
}

/// Maps XY graph hints to a Variance XY [`GraphKind`].
fn map_xy_kind(has: impl Fn(&str) -> bool) -> GraphKind {
    if has("area") {
        GraphKind::XyArea
    } else if has("bar") || has("spike") {
        GraphKind::XyBars
    } else if has("stair") || has("step") {
        GraphKind::XyStaircase
    } else if has("line") && !has("point") && !has("symbol") && !has("scatter") {
        GraphKind::XyLines
    } else if (has("point") || has("scatter") || has("symbol")) && !has("line") {
        GraphKind::XyPoints
    } else {
        GraphKind::XyPointsLines
    }
}

/// Maps Column graph hints to a Variance column [`GraphKind`].
fn map_column_kind(has: impl Fn(&str) -> bool) -> GraphKind {
    if has("raincloud") {
        GraphKind::ColumnRaincloud
    } else if has("violin") && has("box") {
        GraphKind::ColumnBoxViolin
    } else if has("violin") {
        GraphKind::ColumnViolin
    } else if has("box") || has("whisker") {
        GraphKind::ColumnBox
    } else if has("before") || has("after") || has("paired") {
        GraphKind::ColumnBeforeAfter
    } else if has("float") {
        GraphKind::ColumnFloatingBar
    } else if has("bar") && (has("dot") || has("point") || has("scatter")) {
        GraphKind::ColumnScatterBar
    } else if has("bar") {
        GraphKind::ColumnBar
    } else if has("scatter") || has("dot") {
        GraphKind::ColumnScatter
    } else {
        GraphKind::ColumnScatterBar
    }
}

/// Maps Grouped graph hints to a Variance grouped [`GraphKind`].
fn map_grouped_kind(has: impl Fn(&str) -> bool) -> GraphKind {
    if has("heat") {
        GraphKind::GroupedHeatmap
    } else if has("stack") {
        GraphKind::GroupedStacked
    } else if has("violin") {
        GraphKind::GroupedViolin
    } else if has("box") || has("whisker") {
        GraphKind::GroupedBox
    } else if has("line") || has("point") {
        GraphKind::GroupedPointsLines
    } else if has("scatter") && has("bar") {
        GraphKind::GroupedScatterBars
    } else if has("scatter") || has("dot") {
        GraphKind::GroupedScatter
    } else if has("separat") {
        GraphKind::GroupedSeparated
    } else {
        GraphKind::GroupedInterleaved
    }
}

/// Reads legend visibility when explicitly specified.
fn extract_legend_visibility(json: &Value) -> Option<bool> {
    if let Some(b) = json.get("showLegend").and_then(Value::as_bool) {
        return Some(b);
    }
    let legend = json.get("legend").or_else(|| json.get("graph").and_then(|g| g.get("legend")))?;
    legend.get("visible").or_else(|| legend.get("show")).and_then(Value::as_bool)
}

/// Applies axis title, scale, and optional manual bounds from the first matching axis object.
fn apply_axis_from_keys(json: &Value, keys: &[&str], axis: &mut Axis) {
    let containers = [
        Some(json),
        json.get("axes"),
        json.get("graph"),
        json.get("graph").and_then(|g| g.get("axes")),
    ];
    let found = containers
        .into_iter()
        .flatten()
        .find_map(|obj| keys.iter().find_map(|k| obj.get(*k)).filter(|v| v.is_object()));
    let Some(ax) = found else { return };

    if let Some(title) = extract_text(ax.get("title"))
        && !title.trim().is_empty()
    {
        axis.title = title;
    }
    if let Some(scale) = ax
        .get("scale")
        .or_else(|| ax.get("scaleType"))
        .or_else(|| ax.get("transform"))
        .and_then(Value::as_str)
    {
        let sl = scale.to_ascii_lowercase();
        axis.scale = if sl.contains("log10") || sl == "log" {
            AxisScale::Log10
        } else if sl.contains("log2") {
            AxisScale::Log2
        } else if sl == "ln" || sl.contains("loge") || sl.contains("natural") {
            AxisScale::Ln
        } else if sl.contains("prob") {
            AxisScale::Probability
        } else {
            AxisScale::Linear
        };
    }

    let auto = ax
        .get("autoRange")
        .or_else(|| ax.get("automaticRange"))
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let min = ax.get("min").or_else(|| ax.get("minimum")).and_then(Value::as_f64);
    let max = ax.get("max").or_else(|| ax.get("maximum")).and_then(Value::as_f64);
    if !auto
        && let (Some(lo), Some(hi)) = (min, max)
        && lo.is_finite()
        && hi.is_finite()
        && lo < hi
    {
        axis.auto_range = false;
        axis.min = lo;
        axis.max = hi;
    }
}
