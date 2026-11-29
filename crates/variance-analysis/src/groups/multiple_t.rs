//! Row-by-row t tests: one test per row, with a false discovery rate or familywise
//! correction, and a volcano plot.

use crate::build::{num, p, txt, xy_table};
use crate::input::{Grouped, grouped};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_stats::Tail;
use variance_stats::descriptive::mean;
use variance_stats::nonparam::{self};
use variance_stats::padjust::{PAdjust, adjust};
use variance_stats::ttest;

// ------------------------------------------------------------------ multiple t tests
/// The options of the analysis *Row-by-Row t Tests*.
pub(super) fn multiple_t_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("a", "First data set (A)", "Experimental Design", ParamKind::Dataset(0)),
        ParamSpec::new("b", "Second data set (B)", "Experimental Design", ParamKind::Dataset(1)),
        ParamSpec::new(
            "design",
            "Design",
            "Experimental Design",
            ParamKind::Choice {
                default: "unpaired",
                options: &[("unpaired", "Unpaired"), ("paired", "Paired (replicates are matched)")],
            },
        ),
        ParamSpec::new(
            "test",
            "Test",
            "Experimental Design",
            ParamKind::Choice {
                default: "welch",
                options: &[
                    ("welch", "Welch t test (individual variances per row)"),
                    ("pooled", "Unpaired t test, assume same SD for every row"),
                    ("student", "Unpaired t test per row (same SD in both groups)"),
                    ("mann_whitney", "Mann-Whitney test (nonparametric)"),
                ],
            },
        ),
        ParamSpec::new(
            "correction",
            "Multiple comparisons",
            "Multiple Comparisons",
            ParamKind::Choice {
                default: "fdr_bky",
                options: &[
                    ("fdr_bky", "FDR, two-stage method of Benjamini, Krieger and Yekutieli"),
                    ("fdr_bh", "FDR: Benjamini and Hochberg"),
                    ("fdr_by", "FDR: Benjamini and Yekutieli"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("hochberg", "Hochberg (step-up)"),
                    ("sidak", "Šídák-Bonferroni"),
                    ("bonferroni", "Bonferroni-Dunn"),
                    ("none", "No correction"),
                ],
            },
        ),
        ParamSpec::new(
            "q",
            "Desired FDR (Q, %) or alpha (%)",
            "Multiple Comparisons",
            ParamKind::Number { default: 1.0, min: 0.001, max: 50.0 },
        ),
    ]
}

/// Runs the analysis *Row-by-Row t Tests*.
pub(super) fn run_multiple_t(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let (ia, ib) = crate::input::pick_pair(input, "a", "b", &input.datasets);
    if ia == ib {
        return Err(input_err("choose two different data sets"));
    }
    let g = grouped(input.table, &[ia, ib]);
    let rows = row_tests(input, &g, ia, ib);
    if rows.is_empty() {
        return Err(input_err("no row has at least two values in both data sets"));
    }
    let method = match input.params.str("correction", "fdr_bky") {
        "fdr_bh" => PAdjust::BenjaminiHochberg,
        "fdr_by" => PAdjust::BenjaminiYekutieli,
        "holm_sidak" => PAdjust::HolmSidak,
        "hochberg" => PAdjust::Hochberg,
        "sidak" => PAdjust::Sidak,
        "bonferroni" => PAdjust::Bonferroni,
        "none" => PAdjust::None,
        _ => PAdjust::TwoStageBky,
    };
    let q = input.params.f64("q", 1.0) / 100.0;
    let adj = adjust(&rows.iter().map(|r| r.p).collect::<Vec<_>>(), method);
    Ok(ResultBook {
        tabs: vec![results_tab(&g, &rows, &adj, method, q)],
        outputs: vec![volcano_plot(&rows, &adj)],
        ..Default::default()
    })
}

/// The test of one row: both means, their difference and its standard error.
struct RowTest {
    name: String,
    ma: f64,
    mb: f64,
    diff: f64,
    se: f64,
    /// t ratio (or Mann-Whitney U).
    stat: f64,
    df: f64,
    p: f64,
}

/// One test per row of data sets A and B (`g`), for the rows with at least two values in
/// both; a row whose test fails is left out.
fn row_tests(input: &AnalysisInput<'_>, g: &Grouped, ia: usize, ib: usize) -> Vec<RowTest> {
    let t = input.table;
    // Table rows of `g` (those with a value in A or B), for the pairs of replicates.
    let row_index: Vec<usize> = (0..t.n_rows)
        .filter(|&r| {
            [ia, ib].iter().any(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .any(|s| s.get(r).and_then(variance_core::Cell::num).is_some())
            })
        })
        .collect();
    let paired_design = input.params.str("design", "unpaired") == "paired";
    let test = input.params.str("test", "welch");
    // Pooled SD over all rows when requested.
    let pooled = if test == "pooled" {
        let (mut ss, mut df) = (0.0, 0.0);
        for row in &g.cells {
            for c in row {
                if c.len() > 1 {
                    let m = mean(c);
                    ss += c.iter().map(|v| (v - m).powi(2)).sum::<f64>();
                    df += c.len() as f64 - 1.0;
                }
            }
        }
        Some((ss / df, df))
    } else {
        None
    };
    let mut rows: Vec<RowTest> = Vec::new();
    for (r, name) in g.rows.iter().enumerate() {
        let (a, b) = (&g.cells[r][0], &g.cells[r][1]);
        if a.len() < 2 || b.len() < 2 {
            continue;
        }
        let res = if paired_design {
            // Replicate i of A with replicate i of B: pairs with a missing member are left out
            // (taking the first values present shifted the pairs after a missing value).
            let row = row_index[r];
            let reps = t.datasets[ia].subcolumns.len().min(t.datasets[ib].subcolumns.len());
            let (pa, pb): (Vec<f64>, Vec<f64>) = (0..reps)
                .filter_map(|s| {
                    let v = |d: usize| {
                        t.datasets[d].subcolumns[s].get(row).and_then(variance_core::Cell::num)
                    };
                    v(ia).zip(v(ib))
                })
                .unzip();
            ttest::paired(&pa, &pb, Tail::Two, 0.95).map(|x| (x.difference, x.se, x.t, x.df, x.p))
        } else if test == "mann_whitney" {
            nonparam::mann_whitney(a, b, Tail::Two, 0.95)
                .map(|x| (x.median_difference, f64::NAN, x.statistic, f64::NAN, x.p))
        } else if let Some((var, df)) = pooled {
            // Difference of the means of the values minus a common value (exact subtraction).
            let s = a[0];
            let shifted = |v: &[f64]| mean(&v.iter().map(|x| x - s).collect::<Vec<_>>());
            let diff = shifted(b) - shifted(a);
            let se = (var * (1.0 / a.len() as f64 + 1.0 / b.len() as f64)).sqrt();
            let tt = diff / se;
            Ok((diff, se, tt, df, variance_stats::dist::t_p_two(tt, df)))
        } else {
            ttest::unpaired(a, b, test == "welch", Tail::Two, 0.95)
                .map(|x| (x.difference, x.se, x.t, x.df, x.p))
        };
        if let Ok((diff, se, stat, df, pv)) = res {
            rows.push(RowTest {
                name: name.clone(),
                ma: mean(a),
                mb: mean(b),
                diff,
                se,
                stat,
                df,
                p: pv,
            });
        }
    }
    rows
}

/// The tab of the tests: a discovery (FDR) or a significant difference (familywise
/// correction) at the level `q`, with the raw and adjusted P values.
fn results_tab(g: &Grouped, rows: &[RowTest], adj: &[f64], method: PAdjust, q: f64) -> ResultTab {
    let label = if method.is_fdr() { "Discovery?" } else { "Significant?" };
    let mut tab = ResultTab::new(
        "Multiple t tests",
        vec![
            label.into(),
            "P value".into(),
            if method.is_fdr() { "q value".into() } else { "Adjusted P".into() },
            format!("Mean of {}", g.cols[0]),
            format!("Mean of {}", g.cols[1]),
            "Difference".into(),
            "SE of difference".into(),
            "t ratio / U".into(),
            "df".into(),
        ],
    );
    tab.row(format!("Correction: {}", method.label()), vec![]);
    for (r, a) in rows.iter().zip(adj) {
        tab.row(
            r.name.clone(),
            vec![
                txt(if *a <= q { "Yes" } else { "No" }),
                p(r.p),
                p(*a),
                num(r.ma),
                num(r.mb),
                num(r.diff),
                num(r.se),
                num(r.stat),
                num(r.df),
            ],
        );
    }
    tab
}

/// Volcano plot: −log10 of the raw and adjusted P values against the difference.
fn volcano_plot(rows: &[RowTest], adj: &[f64]) -> OutputTable {
    let x: Vec<f64> = rows.iter().map(|r| r.diff).collect();
    let y: Vec<f64> = rows.iter().map(|r| -r.p.log10()).collect();
    let y2: Vec<f64> = adj.iter().map(|a| -a.log10()).collect();
    let mut out = xy_table(
        "Difference",
        &x,
        &[("-log10(P value)".into(), y), ("-log10(adjusted P)".into(), y2)],
    );
    out.row_titles = rows.iter().map(|r| r.name.clone()).collect();
    out.row_titles.resize(out.n_rows, String::new());
    OutputTable { name: "Volcano plot".into(), table: out }
}
