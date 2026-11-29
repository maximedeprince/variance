//! Many P values corrected for multiplicity: false discovery rate (q values) or familywise
//! error.

use crate::build::{int, p, txt, xy_table};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_stats::padjust::{PAdjust, adjust, bky_discoveries};

// ------------------------------------------------------------------ stack of P values
/// The options of the analysis *Multiple P Values (FDR)*.
pub(super) fn pstack_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "approach",
            "Approach",
            "Options",
            ParamKind::Choice {
                default: "fdr_bky",
                options: &[
                    ("fdr_bky", "FDR, two-stage method of Benjamini, Krieger and Yekutieli"),
                    ("fdr_bh", "FDR: Benjamini and Hochberg"),
                    ("fdr_by", "FDR: Benjamini and Yekutieli"),
                    ("bonferroni", "Bonferroni"),
                    ("sidak", "Šídák"),
                    ("holm", "Holm"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("hochberg", "Hochberg (step-up)"),
                ],
            },
        ),
        ParamSpec::new(
            "q",
            "Desired FDR Q or alpha (%)",
            "Options",
            ParamKind::Number { default: 5.0, min: 0.001, max: 50.0 },
        ),
    ]
}

/// Runs the analysis *Multiple P Values (FDR)*.
pub(super) fn run_pstack(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let d = input.datasets.first().copied().ok_or_else(|| input_err("no data set"))?;
    let rows: Vec<usize> = (0..t.n_rows).filter(|&r| t.value(d, 0, r).is_some()).collect();
    let pv: Vec<f64> = rows.iter().filter_map(|&r| t.value(d, 0, r)).collect();
    if pv.iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err(input_err("P values must be between 0 and 1"));
    }
    let method = match input.params.str("approach", "fdr_bky") {
        "fdr_bh" => PAdjust::BenjaminiHochberg,
        "fdr_by" => PAdjust::BenjaminiYekutieli,
        "bonferroni" => PAdjust::Bonferroni,
        "sidak" => PAdjust::Sidak,
        "holm" => PAdjust::Holm,
        "holm_sidak" => PAdjust::HolmSidak,
        "hochberg" => PAdjust::Hochberg,
        _ => PAdjust::TwoStageBky,
    };
    let q = input.params.f64("q", 5.0) / 100.0;
    let adj = adjust(&pv, method);
    let disc = if method == PAdjust::TwoStageBky {
        bky_discoveries(&pv, q)
    } else {
        adj.iter().map(|a| *a <= q).collect()
    };
    let mut order: Vec<usize> = (0..pv.len()).collect();
    order.sort_by(|&a, &b| pv[a].total_cmp(&pv[b]));
    let label = if method.is_fdr() { "q value" } else { "Adjusted P" };
    let mut tab = ResultTab::new(
        "P value stack",
        vec![
            "Rank".into(),
            "P value".into(),
            label.into(),
            if method.is_fdr() { "Discovery?".into() } else { "Significant?".into() },
        ],
    );
    tab.row(method.label(), vec![]);
    for (rank, &i) in order.iter().enumerate() {
        tab.row(
            t.row_label(rows[i]),
            vec![int(rank + 1), p(pv[i]), p(adj[i]), txt(if disc[i] { "Yes" } else { "No" })],
        );
    }
    let mut summary = ResultTab::new("Summary", vec!["Value".into()]);
    summary.row("Count of P values", vec![int(pv.len())]).row(
        if method.is_fdr() { "Discoveries" } else { "Significant" },
        vec![int(disc.iter().filter(|d| **d).count())],
    );
    let x: Vec<f64> = (1..=pv.len()).map(|i| i as f64).collect();
    let y: Vec<f64> = order.iter().map(|&i| pv[i]).collect();
    let out = xy_table("Rank", &x, &[("P value".into(), y)]);
    Ok(ResultBook {
        tabs: vec![summary, tab],
        outputs: vec![OutputTable { name: "P values in order".into(), table: out }],
        ..Default::default()
    })
}
