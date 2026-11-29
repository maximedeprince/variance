//! Frequency distributions: histograms or cumulative distributions.

use crate::build::{num, xy_table};
use crate::input::{groups, need_groups};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_stats::freq::{FreqOutput, auto_bin_width, frequency_distribution, transform_counts};

// ------------------------------------------------------------------ frequency distribution
/// The options of the analysis *Frequency Distribution*.
pub(super) fn frequency_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "output",
            "Tabulate",
            "Options",
            ParamKind::Choice {
                default: "counts",
                options: &[
                    ("counts", "Data points"),
                    ("fractions", "Relative frequencies (fractions)"),
                    ("percent", "Relative frequencies (percentages)"),
                ],
            },
        ),
        ParamSpec::new(
            "cumulative",
            "Create cumulative distribution",
            "Options",
            ParamKind::Bool(false),
        ),
        ParamSpec::new(
            "bins",
            "Bins",
            "Options",
            ParamKind::Choice {
                default: "auto",
                options: &[
                    ("auto", "Automatic bin width"),
                    ("width", "Bin width below"),
                    ("none", "No bins: each distinct value"),
                ],
            },
        ),
        ParamSpec::new(
            "width",
            "Bin width",
            "Options",
            ParamKind::Number { default: 1.0, min: 1e-300, max: 1e300 },
        ),
        ParamSpec::new(
            "first",
            "Center of first bin (empty = automatic)",
            "Options",
            ParamKind::Text(""),
        ),
    ]
}

/// Runs the analysis *Frequency Distribution*.
pub(super) fn run_frequency(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let gs: Vec<_> = groups(input).into_iter().filter(|g| !g.from_summary).collect();
    if gs.is_empty() && input.table.is_summary_format() {
        return Err(input_err(
            "a frequency distribution needs individual values, not means and errors",
        ));
    }
    need_groups(&gs, 1)?;
    let mut warnings = Vec::new();
    let all: Vec<f64> = gs.iter().flat_map(|g| g.values.iter().copied()).collect();
    let output = match input.params.str("output", "counts") {
        "fractions" => FreqOutput::Fractions,
        "percent" => FreqOutput::Percentages,
        _ => FreqOutput::Counts,
    };
    let cum = input.params.bool("cumulative", false);
    let mode = input.params.str("bins", "auto");
    let (centers, cols): (Vec<f64>, Vec<(String, Vec<f64>)>) = if mode == "none" {
        let mut xs: Vec<f64> = all.clone();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        let cols = gs
            .iter()
            .map(|g| {
                (
                    g.name.clone(),
                    transform_counts(
                        &xs.iter()
                            .map(|x| g.values.iter().filter(|v| *v == x).count() as f64)
                            .collect::<Vec<_>>(),
                        output,
                        cum,
                    ),
                )
            })
            .collect();
        (xs, cols)
    } else {
        let width =
            if mode == "width" { input.params.f64("width", 1.0) } else { auto_bin_width(&all) };
        let first =
            variance_core::table::parse_number(input.params.str("first", "")).or_else(|| {
                all.iter()
                    .copied()
                    .fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.min(v))))
                    .map(|mn| (mn / width).round() * width)
            });
        let template = frequency_distribution(&all, width, first);
        if let Some(b) = template.first() {
            let lost = all.iter().filter(|v| **v < b.lower).count();
            if lost > 0 {
                warnings.push(format!(
                    "{lost} values below the first bin (lower limit {}) are not counted: choose \
                     a smaller center for the first bin",
                    variance_core::format::format_sig(b.lower, 6)
                ));
            }
        }
        let centers: Vec<f64> = template.iter().map(|b| b.center).collect();
        let cols = gs
            .iter()
            .map(|g| {
                let bins = frequency_distribution(&g.values, width, first);
                let counts: Vec<f64> = centers
                    .iter()
                    .map(|c| {
                        bins.iter()
                            .find(|b| (b.center - c).abs() < width * 1e-6)
                            .map_or(0.0, |b| b.count)
                    })
                    .collect();
                (g.name.clone(), transform_counts(&counts, output, cum))
            })
            .collect();
        (centers, cols)
    };
    let mut tab =
        ResultTab::new("Frequency distribution", cols.iter().map(|c| c.0.clone()).collect());
    for (i, x) in centers.iter().enumerate() {
        tab.row(
            variance_core::format::format_sig(*x, 6),
            cols.iter().map(|c| num(c.1[i])).collect(),
        );
    }
    Ok(ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable {
            name: "Histogram".into(),
            table: xy_table("Bin center", &centers, &cols),
        }],
        warnings,
        ..Default::default()
    })
}
