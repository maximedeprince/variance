//! Multiple logistic regression: a binary outcome with several predictors; odds ratios and
//! ROC curve.

use super::{comparison_tab, forest_table, glm_warning, lr_rows, model_designs, predictors_of};
use crate::build::{ci, ci_label, int, num, p, txt, xy_table};
use crate::input::{is_categorical, mv_category};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_stats::logistic::{
    Family as GlmFamily, fit_glm, hosmer_lemeshow, reaches_cutoff, tied_probabilities,
};
use variance_stats::proportion::ProportionCi;
use variance_stats::roc::roc;

/// The options of the analysis *Multiple Logistic Regression*.
pub(super) fn multi_logistic_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("y", "Outcome variable (0/1)", "Model", ParamKind::Dataset(0)),
        ParamSpec::new("predictors", "Independent variables", "Model", ParamKind::Datasets),
        ParamSpec::new(
            "interactions",
            "Include two-way interactions",
            "Model",
            ParamKind::Bool(false),
        ),
        ParamSpec {
            help: "One term per line (or separated by commas): a variable (Age), an interaction (Age*Sex, Age*Sex*Dose) or a power (Age^2, Age^3). Names as in the table, case ignored. Empty: the variables chosen above (and their two-way interactions if asked).",
            ..ParamSpec::new("terms", "Model terms", "Model", ParamKind::MultiText(""))
        },
        ParamSpec {
            help: "Terms of the model to leave out of a simpler, nested model, separated by commas (for example Age*Sex). Both models are fitted to the same rows and compared. Empty: no comparison.",
            ..ParamSpec::new(
                "compare_without",
                "Compare with the same model without",
                "Compare",
                ParamKind::Text(""),
            )
        },
        ParamSpec::new(
            "cutoff",
            "Classification cutoff",
            "Options",
            ParamKind::Number { default: 0.5, min: 0.0, max: 1.0 },
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Multiple Logistic Regression*.
pub(super) fn run_multiple_logistic(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let t = input.table;
    let y_var = crate::input::dataset_param(input, "y", 0);
    let preds = predictors_of(input, y_var);
    if preds.is_empty() {
        return Err(input_err("choose at least one independent variable"));
    }
    let alpha = input.params.f64("alpha", 0.05);
    let (d, simpler) =
        model_designs(input, &[y_var], &preds, input.params.bool("interactions", false), true)?;
    let y: Vec<f64> = if is_categorical(t, y_var) {
        let (levels, codes) = mv_category(t, y_var);
        if levels.len() != 2 {
            return Err(input_err("the outcome must have exactly two values"));
        }
        d.rows.iter().map(|&r| if codes[r] == Some(1) { 1.0 } else { 0.0 }).collect()
    } else {
        d.rows.iter().map(|&r| t.value(y_var, 0, r).unwrap_or(f64::NAN)).collect()
    };
    let g = fit_glm(&d.x, &y, GlmFamily::Logistic, conf)?;
    let mut tab = ResultTab::new(
        "Parameter estimates",
        vec!["β".into(), "Std. Error".into(), ci_label(conf), "|z|".into(), "P value".into()],
    );
    for (i, n) in d.names.iter().enumerate() {
        tab.row(
            n.clone(),
            vec![num(g.coef[i]), num(g.se[i]), ci(g.ci[i]), num(g.z[i].abs()), p(g.p[i])],
        );
    }
    if let Some(w) = glm_warning(&g) {
        tab.row("Warning", vec![txt(w)]);
    }
    let mut or = ResultTab::new("Odds ratios", vec!["Odds ratio".into(), ci_label(conf)]);
    for (i, n) in d.names.iter().enumerate() {
        or.row(n.clone(), vec![num(g.exp_coef[i].0), ci(g.exp_coef[i].1)]);
    }
    let (tjur, mcf, cs, nag) = g.pseudo_r2(&y);
    let mut gof = ResultTab::new("Goodness of fit", vec!["Value".into(), "P value".into()]);
    gof.row("Tjur's R squared", vec![num(tjur)])
        .row("McFadden's R squared", vec![num(mcf)])
        .row("Cox-Snell's R squared", vec![num(cs)])
        .row("Nagelkerke's R squared", vec![num(nag)]);
    gof.row("Log likelihood ratio (G squared)", vec![num(g.lrt.0), p(g.lrt.2)]);
    if let Some((h, _, ph)) = hosmer_lemeshow(&y, &g.fitted, 10) {
        gof.row("Hosmer-Lemeshow statistic", vec![num(h), p(ph)]);
    }
    gof.row("AICc", vec![num(g.aicc)]);
    let prob = tied_probabilities(&g.fitted);
    let neg: Vec<f64> = (0..y.len()).filter(|&i| y[i] == 0.0).map(|i| prob[i]).collect();
    let pos: Vec<f64> = (0..y.len()).filter(|&i| y[i] == 1.0).map(|i| prob[i]).collect();
    let rocr = roc(&neg, &pos, conf, ProportionCi::default()).ok();
    if let Some(r) = &rocr {
        gof.row("Area under the ROC curve", vec![num(r.auc), p(r.p)]);
    }
    let cut = input.params.f64("cutoff", 0.5);
    let mut cls = ResultTab::new(
        "Classification",
        vec!["Predicted 0".into(), "Predicted 1".into(), "% correct".into()],
    );
    let count = |obs: f64, pred1: bool| {
        (0..y.len()).filter(|&i| y[i] == obs && reaches_cutoff(prob[i], cut) == pred1).count()
    };
    let (a, b) = (count(0.0, false), count(0.0, true));
    let (c, dd) = (count(1.0, false), count(1.0, true));
    cls.row("Observed 0", vec![int(a), int(b), num(100.0 * a as f64 / (a + b).max(1) as f64)]);
    cls.row("Observed 1", vec![int(c), int(dd), num(100.0 * dd as f64 / (c + dd).max(1) as f64)]);
    cls.row("Total", vec![int(a + c), int(b + dd), num(100.0 * (a + dd) as f64 / y.len() as f64)]);
    let mut book = ResultBook { tabs: vec![tab, or, gof, cls], ..Default::default() };
    if let Some((r, removed)) = &simpler {
        let gr = fit_glm(&r.x, &y, GlmFamily::Logistic, conf)?;
        let (test, pv) = lr_rows(gr.deviance - g.deviance, d.x.cols() - r.x.cols());
        book.tabs.push(comparison_tab(removed, test, pv, alpha, ("AICc", g.aicc, gr.aicc)));
    }
    if let Some(r) = rocr {
        let x: Vec<f64> = r.points.iter().map(|pt| 100.0 * (1.0 - pt.specificity)).collect();
        let s: Vec<f64> = r.points.iter().map(|pt| 100.0 * pt.sensitivity).collect();
        book.outputs.push(OutputTable {
            name: "ROC curve".into(),
            table: xy_table("100% - Specificity%", &x, &[("Sensitivity%".into(), s)]),
        });
    }
    // Forest plot of the odds ratios (the intercept is left out).
    let terms: Vec<usize> =
        (0..d.names.len()).filter(|&i| !d.names[i].eq_ignore_ascii_case("intercept")).collect();
    let names: Vec<String> = terms.iter().map(|&i| d.names[i].clone()).collect();
    let values: Vec<(f64, variance_stats::Interval)> =
        terms.iter().map(|&i| g.exp_coef[i]).collect();
    book.outputs.push(OutputTable {
        name: "Forest plot (odds ratios)".into(),
        table: forest_table(&names, &values, "Odds ratio"),
    });
    Ok(book)
}
