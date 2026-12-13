//! Extraction of analysis-ready data from data tables.

use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::table::{Cell, DataTable, VariableType};
use variance_stats::descriptive::SummaryData;
use variance_stats::survival::SurvivalObs;

/// One group (column) of values.
#[derive(Debug, Clone)]
pub struct Group {
    /// Data set index.
    pub dataset: usize,
    /// Title.
    pub name: String,
    /// Raw values (empty when entered as summary data).
    pub values: Vec<f64>,
    /// Summary (from raw values or entered directly).
    pub summary: SummaryData,
    /// Whether the summary was entered (no raw data).
    pub from_summary: bool,
}

/// Groups of a column-like table (each selected data set is a group). Summary formats
/// (mean/SD/N) use the first row.
pub fn groups(input: &AnalysisInput<'_>) -> Vec<Group> {
    let t = input.table;
    input
        .datasets
        .iter()
        .map(|&d| {
            let name = t.datasets[d].title.clone();
            if t.is_summary_format() {
                let s = (0..t.n_rows).find_map(|r| t.row_summary(d, r));
                let summary = s.map_or(SummaryData { mean: f64::NAN, sd: f64::NAN, n: 0.0 }, |s| {
                    SummaryData { mean: s.mean, sd: s.sd, n: s.n }
                });
                Group { dataset: d, name, values: Vec::new(), summary, from_summary: true }
            } else {
                let values = t.dataset_values(d);
                Group {
                    dataset: d,
                    name,
                    summary: SummaryData::from_values(&values),
                    values,
                    from_summary: false,
                }
            }
        })
        .filter(|g| g.from_summary || !g.values.is_empty())
        .collect()
}

/// Value of a row of a data set: the single value, or the mean of replicates.
pub fn row_value(t: &DataTable, ds: usize, row: usize) -> Option<f64> {
    t.row_summary(ds, row).map(|s| s.mean).filter(|v| v.is_finite())
}

/// Rows where both data sets have a value (paired designs).
pub fn paired(t: &DataTable, a: usize, b: usize) -> (Vec<f64>, Vec<f64>) {
    let mut xa = Vec::new();
    let mut xb = Vec::new();
    for r in 0..t.n_rows {
        if let (Some(u), Some(v)) = (row_value(t, a, r), row_value(t, b, r)) {
            xa.push(u);
            xb.push(v);
        }
    }
    (xa, xb)
}

/// Complete rows across several data sets (repeated measures): `rows[i][j]`.
pub fn complete_rows(t: &DataTable, datasets: &[usize]) -> (Vec<Vec<f64>>, Vec<usize>) {
    let mut rows = Vec::new();
    let mut idx = Vec::new();
    for r in 0..t.n_rows {
        let vals: Option<Vec<f64>> = datasets.iter().map(|&d| row_value(t, d, r)).collect();
        if let Some(v) = vals {
            rows.push(v);
            idx.push(r);
        }
    }
    (rows, idx)
}

/// XY data of one data set.
#[derive(Debug, Clone, Default)]
pub struct XySet {
    /// Data set index.
    pub dataset: usize,
    /// Title.
    pub name: String,
    /// X values.
    pub x: Vec<f64>,
    /// Y values.
    pub y: Vec<f64>,
    /// SD of each Y (NaN when unknown).
    pub sd: Vec<f64>,
    /// Source row of each point.
    pub rows: Vec<usize>,
}

/// XY points of the selected data sets. With `means`, replicates are averaged (one point
/// per row); otherwise each replicate is a point.
pub fn xy_sets(t: &DataTable, datasets: &[usize], means: bool) -> Vec<XySet> {
    datasets
        .iter()
        .map(|&d| {
            let mut s =
                XySet { dataset: d, name: t.datasets[d].title.clone(), ..Default::default() };
            for r in 0..t.n_rows {
                let Some(x) = t.x_value(r).or_else(|| (!t.kind.has_x()).then_some((r + 1) as f64))
                else {
                    continue;
                };
                let Some(sum) = t.row_summary(d, r) else { continue };
                if means || sum.values.is_empty() {
                    if sum.mean.is_finite() {
                        s.x.push(x);
                        s.y.push(sum.mean);
                        s.sd.push(sum.sd);
                        s.rows.push(r);
                    }
                } else {
                    for v in &sum.values {
                        s.x.push(x);
                        s.y.push(*v);
                        // SD of the replicates of the row (weighting by 1/SD²).
                        s.sd.push(sum.sd);
                        s.rows.push(r);
                    }
                }
            }
            s
        })
        .collect()
}

/// Rows of a data set that have Y values but no X (unknowns to interpolate).
pub fn unknown_ys(t: &DataTable, ds: usize) -> Vec<(usize, f64)> {
    (0..t.n_rows)
        .filter(|&r| t.x.get(r).is_none_or(Cell::is_empty))
        .filter_map(|r| row_value(t, ds, r).map(|y| (r, y)))
        .collect()
}

/// Rows of a grouped table: `cells[row][column]` = replicate values.
#[derive(Debug, Clone)]
pub struct Grouped {
    /// Row titles.
    pub rows: Vec<String>,
    /// Column (data set) titles.
    pub cols: Vec<String>,
    /// Replicates.
    pub cells: Vec<Vec<Vec<f64>>>,
}

/// Extracts a grouped table (rows that contain at least one value).
pub fn grouped(t: &DataTable, datasets: &[usize]) -> Grouped {
    let mut rows = Vec::new();
    let mut cells = Vec::new();
    for r in 0..t.n_rows {
        let row: Vec<Vec<f64>> = datasets
            .iter()
            .map(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .filter_map(|s| s.get(r).and_then(Cell::num))
                    .collect()
            })
            .collect();
        if row.iter().any(|c| !c.is_empty()) {
            rows.push(t.row_label(r));
            cells.push(row);
        }
    }
    Grouped { rows, cols: datasets.iter().map(|&d| t.datasets[d].title.clone()).collect(), cells }
}

/// Survival data: one group per data set; Y = 1 means event, 0 means censored.
///
/// # Errors
///
/// An input error for a negative time, a code other than 1 or 0, or a table without
/// survival data.
pub fn survival_groups(
    t: &DataTable,
    datasets: &[usize],
) -> AnalysisResult<Vec<(String, Vec<SurvivalObs>)>> {
    let mut out = Vec::new();
    for &d in datasets {
        let mut obs = Vec::new();
        for r in 0..t.n_rows {
            let (Some(time), Some(code)) = (t.x_value(r), t.value(d, 0, r)) else { continue };
            if time < 0.0 {
                return Err(input_err(format!(
                    "survival times cannot be negative (row {}{})",
                    r + 1,
                    if t.x_format == variance_core::table::XFormat::StartEndDates {
                        ": end date before the start date"
                    } else {
                        ""
                    }
                )));
            }
            let event = match code {
                1.0 => true,
                0.0 => false,
                _ => {
                    return Err(input_err(format!(
                        "survival codes must be 1 (event) or 0 (censored); found {code} in '{}'",
                        t.datasets[d].title
                    )));
                }
            };
            obs.push(SurvivalObs { time, event });
        }
        if !obs.is_empty() {
            out.push((t.datasets[d].title.clone(), obs));
        }
    }
    if out.is_empty() {
        return Err(input_err("no survival data: enter times in X and 1/0 codes in the data sets"));
    }
    Ok(out)
}

/// Numeric variable of a multiple-variables table (NaN when missing), one entry per row.
pub fn mv_numeric(t: &DataTable, ds: usize) -> Vec<f64> {
    (0..t.n_rows).map(|r| t.value(ds, 0, r).unwrap_or(f64::NAN)).collect()
}

/// Categorical variable: (levels, level index of each row).
pub fn mv_category(t: &DataTable, ds: usize) -> (Vec<String>, Vec<Option<usize>>) {
    let levels = t.levels(ds);
    let codes = (0..t.n_rows)
        .map(|r| t.category(ds, r).and_then(|c| levels.iter().position(|l| *l == c)))
        .collect();
    (levels, codes)
}

/// Whether a variable of a multiple-variables table is categorical.
pub fn is_categorical(t: &DataTable, ds: usize) -> bool {
    t.variable_type(ds) == VariableType::Categorical
}

/// Ordered distinct levels of a discrete column, filtered to values present in `observed`.
/// Numeric-only columns are sorted numerically (so `0, 1` is canonical); categorical text
/// columns preserve the table's declared or first-appearance level order.
pub fn ordered_levels(t: &DataTable, col: usize, observed: &[String]) -> Vec<String> {
    let mut levels: Vec<String> = Vec::new();
    for lvl in t.levels(col) {
        if observed.contains(&lvl) && !levels.contains(&lvl) {
            levels.push(lvl);
        }
    }
    for v in observed {
        if !levels.contains(v) {
            levels.push(v.clone());
        }
    }
    if !is_categorical(t, col)
        && let Some(nums) =
            levels.iter().map(|s| s.trim().parse::<f64>().ok()).collect::<Option<Vec<_>>>()
    {
        let mut pairs: Vec<(f64, String)> = nums.into_iter().zip(levels).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        return pairs.into_iter().map(|(_, s)| s).collect();
    }
    levels
}

/// Variables of a multiple-variables table that hold ratings, one per rater: the selected
/// data sets except row labels (variables of type Label).
pub fn rater_variables(t: &DataTable, datasets: &[usize]) -> Vec<usize> {
    datasets.iter().copied().filter(|&d| t.variable_type(d) != VariableType::Label).collect()
}

/// Rows of a multiple-variables table that are complete for the given variables.
pub fn mv_complete_rows(t: &DataTable, vars: &[usize]) -> Vec<usize> {
    let used = t.used_rows();
    (0..used)
        .filter(|&r| {
            vars.iter().all(|&v| {
                if is_categorical(t, v) {
                    t.category(v, r).is_some()
                } else {
                    t.value(v, 0, r).is_some()
                }
            })
        })
        .collect()
}

/// Data set index chosen by a parameter (clamped to the table).
pub fn dataset_param(input: &AnalysisInput<'_>, key: &str, default: usize) -> usize {
    input.params.usize(key, default).min(input.table.datasets.len().saturating_sub(1))
}

/// The two data sets compared by an analysis with "A" and "B" parameters, among the data
/// sets `among` (those analysed): the parameters when both designate data sets of that list
/// and differ; otherwise the first data sets of the list. Without this, analysing columns B
/// and C with the default parameters (A and B) would compare a column with itself.
pub fn pick_pair(input: &AnalysisInput<'_>, ka: &str, kb: &str, among: &[usize]) -> (usize, usize) {
    let first = among.first().copied().unwrap_or(0);
    let a = input.params.usize(ka, usize::MAX);
    let a = if among.contains(&a) { a } else { first };
    let b = input.params.usize(kb, usize::MAX);
    let b = if among.contains(&b) && b != a {
        b
    } else {
        among.iter().copied().find(|&d| d != a).unwrap_or(a)
    };
    (a, b)
}

/// Data set indices chosen by a list parameter (empty → all selected data sets).
pub fn datasets_param(input: &AnalysisInput<'_>, key: &str) -> Vec<usize> {
    let v: Vec<usize> = input
        .params
        .numbers(key)
        .iter()
        .map(|x| *x as usize)
        .filter(|&d| d < input.table.datasets.len())
        .collect();
    if v.is_empty() { input.datasets.clone() } else { v }
}

/// Requires at least `n` groups.
///
/// # Errors
///
/// An input error when there are fewer groups.
pub fn need_groups(groups: &[Group], n: usize) -> AnalysisResult<()> {
    if groups.len() < n {
        return Err(input_err(format!("this analysis needs at least {n} data set(s) with values")));
    }
    Ok(())
}
