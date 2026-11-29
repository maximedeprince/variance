//! Mean, SD and N of each row.

use crate::build::{ci, ci_label, int, num, txt};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::{DataTable, GridCol, RowSummary, TableKind, YFormat};
use variance_stats::descriptive::{mean, sd};

// ------------------------------------------------------------------ row statistics
/// The options of the analysis *Per-Row Summary*.
pub(super) fn row_stats_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "scope",
            "Calculate",
            "Options",
            ParamKind::Choice {
                default: "row",
                options: &[
                    ("row", "Statistics of the entire row (all data sets)"),
                    ("each", "Statistics of each data set (replicates)"),
                ],
            },
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Per-Row Summary*.
pub(super) fn run_row_stats(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let mut book = ResultBook::default();
    let tab = if input.params.str("scope", "row") == "row" {
        let (tab, out) = whole_rows(input);
        book.outputs.push(OutputTable { name: "Row means".into(), table: out });
        tab
    } else {
        each_data_set(input)
    };
    book.tabs.insert(0, tab);
    Ok(book)
}

/// The statistics of the values of each row, all data sets together, with the row means
/// (mean, SD and N) in a table ready to graph.
fn whole_rows(input: &AnalysisInput<'_>) -> (ResultTab, DataTable) {
    let t = input.table;
    let used = t.used_rows();
    let conf = read_confidence(input.params);
    let mut tab = ResultTab::new(
        "Row statistics",
        vec!["Mean".into(), "SD".into(), "SEM".into(), "N".into(), "Sum".into(), ci_label(conf)],
    );
    let mut out = DataTable::new(
        if t.kind.has_x() { TableKind::XY } else { TableKind::Grouped },
        YFormat::MeanSdN,
        1,
        1,
        used,
    );
    out.datasets[0].title = "Row mean".into();
    out.x_title = t.x_title.clone();
    let summary = t.is_summary_format();
    let mut means_only = false;
    for r in 0..used {
        out.row_titles[r] = t.row_label(r);
        if t.kind.has_x() {
            out.x[r] = t.x[r].clone();
        }
        // Means and errors: the values of the row are pooled from each data set's mean,
        // SD and N; without N, each data set counts as one value, its mean.
        let parts: Vec<RowSummary> = if summary {
            input.datasets.iter().filter_map(|&d| t.row_summary(d, r)).collect()
        } else {
            Vec::new()
        };
        let pooled = summary
            && !parts.is_empty()
            && parts
                .iter()
                .all(|p| p.n.is_finite() && p.n >= 1.0 && (p.sd.is_finite() || p.n == 1.0));
        let v: Vec<f64> = if summary {
            parts.iter().map(|p| p.mean).collect()
        } else {
            input
                .datasets
                .iter()
                .flat_map(|&d| t.datasets[d].subcolumns.iter().filter_map(move |s| s[r].num()))
                .collect()
        };
        if v.is_empty() {
            continue;
        }
        means_only |= summary && !pooled;
        let (m, s, n, sum, c) = if pooled {
            pooled_stats(&parts, conf)
        } else {
            let c = variance_stats::descriptive::ci_mean(&v, conf).map_or(ResultValue::Empty, ci);
            (mean(&v), sd(&v), v.len() as f64, v.iter().sum(), c)
        };
        tab.row(
            t.row_label(r),
            vec![num(m), num(s), num(s / n.sqrt()), int(n as usize), num(sum), c],
        );
        out.set_number(GridCol::Y(0, 0), r, m);
        if s.is_finite() {
            out.set_number(GridCol::Y(0, 1), r, s);
        }
        out.set_number(GridCol::Y(0, 2), r, n);
    }
    if summary {
        tab.row(
            "Note",
            vec![txt(if means_only {
                "Without N, each data set counts as one value (its mean)"
            } else {
                "Values pooled from the mean, SD and N of each data set"
            })],
        );
    }
    (tab, out)
}

/// Mean, SD, N, sum and confidence interval of the mean of a row of means and errors,
/// pooled from the mean, SD and N of each data set (`parts`).
fn pooled_stats(parts: &[RowSummary], conf: f64) -> (f64, f64, f64, f64, ResultValue) {
    let n: f64 = parts.iter().map(|p| p.n).sum();
    let sum: f64 = parts.iter().map(|p| p.n * p.mean).sum();
    let m = sum / n;
    let ss: f64 = parts
        .iter()
        .map(|p| {
            let within = if p.n > 1.0 { (p.n - 1.0) * p.sd * p.sd } else { 0.0 };
            within + p.n * (p.mean - m).powi(2)
        })
        .sum();
    let s = if n > 1.0 { (ss / (n - 1.0)).sqrt() } else { f64::NAN };
    let c = if n > 1.0 {
        use variance_stats::dist::Continuous;
        let h =
            variance_stats::dist::StudentT::new(n - 1.0).quantile(0.5 + conf / 2.0) * s / n.sqrt();
        ci(variance_stats::Interval::new(m - h, m + h))
    } else {
        ResultValue::Empty
    };
    (m, s, n, sum, c)
}

/// Mean ± SD (n) of each data set in each row.
fn each_data_set(input: &AnalysisInput<'_>) -> ResultTab {
    let t = input.table;
    let mut tab = ResultTab::new(
        "Row statistics",
        input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect(),
    );
    for r in 0..t.used_rows() {
        let cells = input
            .datasets
            .iter()
            .map(|&d| {
                t.row_summary(d, r).map_or(ResultValue::Empty, |s| {
                    let digits = crate::spec::read_output(input.params).0;
                    txt(format!(
                        "{} ± {} (n={})",
                        variance_core::format::format_sig(s.mean, digits),
                        variance_core::format::format_sig(s.sd, digits),
                        s.n
                    ))
                })
            })
            .collect();
        tab.row(t.row_label(r), cells);
    }
    tab
}
