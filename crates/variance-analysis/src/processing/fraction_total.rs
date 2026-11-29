//! Each value divided by the total of its column, of its row, or by the grand total.

use crate::build::{ci_label, num};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::TableKind;
use variance_stats::proportion::{ProportionCi, proportion_ci};

// ------------------------------------------------------------------ fraction of total
/// The options of the analysis *Share of Total*.
pub(super) fn fraction_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "divide_by",
            "Divide by",
            "Options",
            ParamKind::Choice {
                default: "column",
                options: &[
                    ("column", "Its column total"),
                    ("row", "Its row total"),
                    ("grand", "The grand total"),
                ],
            },
        ),
        ParamSpec::new("as_percent", "Express as percentages", "Options", ParamKind::Bool(true)),
        ParamSpec::new(
            "ci",
            "Compute binomial confidence intervals (column totals)",
            "Options",
            ParamKind::Bool(true),
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Share of Total*.
pub(super) fn run_fraction_total(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let conf = read_confidence(input.params);
    let used = t.used_rows();
    let vals: Vec<Vec<f64>> = (0..used)
        .map(|r| {
            input
                .datasets
                .iter()
                .map(|&d| crate::input::row_value(t, d, r).unwrap_or(f64::NAN))
                .collect()
        })
        .collect();
    let col_tot: Vec<f64> = (0..input.datasets.len())
        .map(|j| vals.iter().map(|r| r[j]).filter(|v| v.is_finite()).sum())
        .collect();
    let row_tot: Vec<f64> = vals.iter().map(|r| r.iter().filter(|v| v.is_finite()).sum()).collect();
    let grand: f64 = col_tot.iter().sum();
    let scale = if input.params.bool("as_percent", true) { 100.0 } else { 1.0 };
    let mode = input.params.str("divide_by", "column");
    let names: Vec<String> = input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let rows: Vec<String> = (0..used).map(|r| t.row_label(r)).collect();
    let cols: Vec<(String, Vec<f64>)> = (0..names.len())
        .map(|j| {
            (
                names[j].clone(),
                (0..used)
                    .map(|i| {
                        scale * vals[i][j]
                            / match mode {
                                "row" => row_tot[i],
                                "grand" => grand,
                                _ => col_tot[j],
                            }
                    })
                    .collect(),
            )
        })
        .collect();
    // The denominators: column totals, row totals (last column) or the grand total.
    let mut headers = names.clone();
    if mode == "row" {
        headers.push("Total".into());
    }
    let mut tab = ResultTab::new("Share of total", headers);
    for (i, rn) in rows.iter().enumerate() {
        let mut cells: Vec<ResultValue> = cols.iter().map(|c| num(c.1[i])).collect();
        if mode == "row" {
            cells.push(num(row_tot[i]));
        }
        tab.row(rn.clone(), cells);
    }
    if mode != "row" {
        tab.row("Total", col_tot.iter().map(|v| num(*v)).collect());
    }
    if mode == "grand" {
        tab.row("Grand total", vec![num(grand)]);
    }
    let mut book = ResultBook { tabs: vec![tab], ..Default::default() };
    if input.params.bool("ci", true) && mode == "column" {
        let mut ct = ResultTab::new(format!("{} of fractions", ci_label(conf)), names.clone());
        for (i, rn) in rows.iter().enumerate() {
            ct.row(
                rn.clone(),
                (0..names.len())
                    .map(|j| {
                        let c =
                            proportion_ci(vals[i][j], col_tot[j], conf, ProportionCi::WilsonBrown);
                        crate::build::ci2(scale * c.lower, scale * c.upper)
                    })
                    .collect(),
            );
        }
        book.tabs.push(ct);
    }
    book.outputs.push(OutputTable {
        name: format!("Share of total of {}", input.input_name),
        table: crate::build::grouped_table(
            &rows,
            &cols,
            if t.kind == TableKind::PartsOfWhole {
                TableKind::PartsOfWhole
            } else {
                TableKind::Grouped
            },
        ),
    });
    Ok(book)
}
