//! Receiver operating characteristic (ROC) curve of a diagnostic test: the area under the
//! curve and the sensitivity and specificity at each threshold.

use crate::build::{ci, ci_label, int, num, p, txt, xy_table};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult};
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab};
use variance_stats::proportion::ProportionCi;
use variance_stats::roc::roc;

// ------------------------------------------------------------------ ROC
/// The options of the analysis *ROC Curve*.
pub(super) fn roc_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("controls", "Control values", "Options", ParamKind::Dataset(0)),
        ParamSpec::new("patients", "Patient values", "Options", ParamKind::Dataset(1)),
        ParamSpec::new(
            "direction",
            "Patients have",
            "Options",
            ParamKind::Choice {
                default: "higher",
                options: &[
                    ("higher", "Higher values than controls"),
                    ("lower", "Lower values than controls"),
                ],
            },
        ),
        ParamSpec {
            help: "Score type: the bounds are the areas θ at distance z·SE(θ) from the observed area (Newcombe, 2006); it stays within 0 to 1, also for an area of 1. Wald: area ± z·SE(area), as in many programs.",
            ..ParamSpec::new(
                "auc_ci",
                "CI of the area",
                "Options",
                ParamKind::Choice {
                    default: "score",
                    options: &[
                        ("score", "Score type (recommended)"),
                        ("wald", "Wald: area ± z·SE"),
                    ],
                },
            )
        },
        ParamSpec::new(
            "ci_method",
            "Confidence intervals of sensitivity/specificity",
            "Options",
            ParamKind::Choice {
                default: "wilson",
                options: &[("wilson", "Wilson score"), ("exact", "Clopper-Pearson")],
            },
        ),
        ParamSpec::new(
            "percent",
            "Report results as percentages",
            "Options",
            ParamKind::Bool(true),
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *ROC Curve*.
pub(super) fn run_roc(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let (ic, ip) = crate::input::pick_pair(input, "controls", "patients", &input.datasets);
    // With lower values in the patients, the values are negated: a patient is then "positive"
    // below the cutoff.
    let lower = input.params.str("direction", "higher") == "lower";
    let sign = if lower { -1.0 } else { 1.0 };
    let c: Vec<f64> = input.table.dataset_values(ic).iter().map(|v| sign * v).collect();
    let pt: Vec<f64> = input.table.dataset_values(ip).iter().map(|v| sign * v).collect();
    let method = if input.params.str("ci_method", "wilson") == "exact" {
        ProportionCi::ClopperPearson
    } else {
        ProportionCi::WilsonBrown
    };
    let r = roc(&c, &pt, conf, method)?;
    let pct = if input.params.bool("percent", true) { 100.0 } else { 1.0 };
    let mut area = ResultTab::new("Area under the ROC curve", vec!["Value".into()]);
    area.row("Area", vec![num(r.auc)])
        .row("Std. Error", vec![num(r.se)])
        .row(
            ci_label(conf),
            vec![ci(if input.params.str("auc_ci", "score") == "wald" { r.ci_wald } else { r.ci })],
        )
        .row("P value", vec![p(r.p)]);
    area.header("Data");
    area.row("Controls (Negative)", vec![int(r.n_controls)])
        .row("Patients (Positive)", vec![int(r.n_patients)]);
    let mut cut = ResultTab::new(
        "Sensitivity and specificity",
        vec![
            "Sensitivity".into(),
            ci_label(conf),
            "Specificity".into(),
            ci_label(conf),
            "Likelihood ratio".into(),
            "Likelihood ratio (negative)".into(),
            "Youden index".into(),
        ],
    );
    let inner = || r.points.iter().skip(1).take(r.points.len().saturating_sub(2));
    // Youden index J = sensitivity + specificity − 1, largest at the "best" cutoff (a
    // description of these data, to be validated on other data).
    let best = inner()
        .max_by(|a, b| (a.sensitivity + a.specificity).total_cmp(&(b.sensitivity + b.specificity)));
    let cutoff_text = |cut: f64| {
        format!(
            "{} {}",
            if lower { "<" } else { ">" },
            variance_core::format::format_sig(sign * cut, 5)
        )
    };
    if let Some(b) = best {
        area.header("Youden index");
        area.row("Maximum Youden index", vec![num(b.sensitivity + b.specificity - 1.0)])
            .row("Cutoff", vec![txt(cutoff_text(b.cutoff))]);
    }
    for pnt in inner() {
        cut.row(
            cutoff_text(pnt.cutoff),
            vec![
                num(pct * pnt.sensitivity),
                crate::build::ci2(pct * pnt.sensitivity_ci.lower, pct * pnt.sensitivity_ci.upper),
                num(pct * pnt.specificity),
                crate::build::ci2(pct * pnt.specificity_ci.lower, pct * pnt.specificity_ci.upper),
                num(pnt.likelihood_ratio),
                num((1.0 - pnt.sensitivity) / pnt.specificity),
                num(pnt.sensitivity + pnt.specificity - 1.0),
            ],
        );
    }
    let x: Vec<f64> = r.points.iter().map(|pnt| pct * (1.0 - pnt.specificity)).collect();
    let y: Vec<f64> = r.points.iter().map(|pnt| pct * pnt.sensitivity).collect();
    let line = Curve {
        name: "Random classifier".into(),
        dataset: None,
        points: vec![(0.0, 0.0), (pct, pct)],
        on_output: Some(0),
        ..Default::default()
    };
    Ok(ResultBook {
        tabs: vec![area, cut],
        outputs: vec![OutputTable {
            name: "ROC curve".into(),
            table: xy_table(
                if pct > 1.0 { "100% - Specificity%" } else { "1 - Specificity" },
                &x,
                &[(if pct > 1.0 { "Sensitivity%".into() } else { "Sensitivity".into() }, y)],
            ),
        }],
        curves: vec![line],
        ..Default::default()
    })
}
