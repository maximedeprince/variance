//! Cox proportional hazards regression: the hazard ratios of several covariates.

use super::{Design, comparison_tab, forest_table, lr_rows, model_designs, predictors_of};
use crate::build::{ci, ci_label, num, p, txt, xy_table};
use crate::spec::{ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::cox::{CoxFit, Schoenfeld, Ties, cox};

/// The options of the analysis *Cox Proportional Hazards Regression*.
pub(super) fn cox_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("time", "Elapsed time variable", "Model", ParamKind::Dataset(0)),
        ParamSpec::new(
            "event",
            "Event variable (1 = event, 0 = censored)",
            "Model",
            ParamKind::Dataset(1),
        ),
        ParamSpec::new("predictors", "Covariates", "Model", ParamKind::Datasets),
        ParamSpec::new(
            "ties",
            "Ties",
            "Model",
            ParamKind::Choice {
                default: "efron",
                options: &[("efron", "Efron"), ("breslow", "Breslow")],
            },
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
        confidence_param(),
        alpha_param(),
    ]
}

/// Runs the analysis *Cox Proportional Hazards Regression*.
pub(super) fn run_cox(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let t = input.table;
    let tv = crate::input::dataset_param(input, "time", 0);
    let ev = crate::input::dataset_param(input, "event", 1);
    let preds: Vec<usize> = predictors_of(input, tv).into_iter().filter(|&p| p != ev).collect();
    if preds.is_empty() {
        return Err(input_err("choose at least one covariate"));
    }
    let (d, simpler) = model_designs(input, &[tv, ev], &preds, false, false)?;
    let times: Vec<f64> = d.rows.iter().map(|&r| t.value(tv, 0, r).unwrap_or(f64::NAN)).collect();
    if let Some(&r) =
        d.rows.iter().find(|&&r| !matches!(t.value(ev, 0, r), Some(v) if v == 0.0 || v == 1.0))
    {
        return Err(input_err(format!(
            "the event variable must be 1 (event) or 0 (censored); row {} has another value",
            r + 1
        )));
    }
    if times.iter().any(|&x| x < 0.0) {
        return Err(input_err("elapsed times cannot be negative"));
    }
    let events: Vec<bool> = d.rows.iter().map(|&r| t.value(ev, 0, r) == Some(1.0)).collect();
    let ties =
        if input.params.str("ties", "efron") == "breslow" { Ties::Breslow } else { Ties::Efron };
    let f = cox(&times, &events, &d.x, ties, conf)?;
    let mut book = ResultBook {
        tabs: vec![estimates_tab(&d, &f, conf), hazard_ratios_tab(&d, &f, conf), tests_tab(&f)],
        ..Default::default()
    };
    // Proportional hazards: Schoenfeld residuals and Grambsch-Therneau test.
    if let Ok(sch) = variance_stats::cox::schoenfeld(&times, &events, &d.x, &f) {
        proportional_hazards(&mut book, &d.names, &sch, alpha);
    }
    book.outputs.push(OutputTable {
        name: "Forest plot (hazard ratios)".into(),
        table: forest_table(&d.names, &f.hazard_ratios, "Hazard ratio"),
    });
    // First, so that the graph made with the analysis shows it.
    book.outputs.insert(0, predicted_survival(&d, &f));
    if let Some((r, removed)) = &simpler {
        // Without any covariate, the simpler model is the null model.
        let (ll_r, k_r) = if r.x.cols() == 0 {
            (f.log_likelihood_null, 0)
        } else {
            (cox(&times, &events, &r.x, ties, conf)?.log_likelihood, r.x.cols())
        };
        let (test, pv) = lr_rows(2.0 * (f.log_likelihood - ll_r), d.x.cols() - k_r);
        let aic_r = -2.0 * ll_r + 2.0 * k_r as f64;
        book.tabs.push(comparison_tab(removed, test, pv, alpha, ("AIC", f.aic, aic_r)));
    }
    Ok(book)
}

/// The coefficients with their standard errors, confidence intervals and Wald tests, and a
/// warning for a coefficient that may be infinite or a fit that did not converge.
fn estimates_tab(d: &Design, f: &CoxFit, conf: f64) -> ResultTab {
    let mut tab = ResultTab::new(
        "Parameter estimates",
        vec!["β".into(), "Std. Error".into(), ci_label(conf), "|z|".into(), "P value".into()],
    );
    for (i, n) in d.names.iter().enumerate() {
        tab.row(
            n.clone(),
            vec![num(f.coef[i]), num(f.se[i]), ci(f.ci[i]), num(f.z[i].abs()), p(f.p[i])],
        );
    }
    // Monotone likelihood (a covariate separates the events from the censored times): the
    // coefficient grows without bound, with an enormous standard error.
    let n_rows = d.x.rows() as f64;
    for (j, name) in d.names.iter().enumerate() {
        let m = (0..d.x.rows()).map(|i| d.x[(i, j)]).sum::<f64>() / n_rows;
        let sd = ((0..d.x.rows()).map(|i| (d.x[(i, j)] - m).powi(2)).sum::<f64>()
            / (n_rows - 1.0).max(1.0))
        .sqrt();
        if f.se[j] * sd > 50.0 || f.coef[j].abs() * sd > 15.0 {
            tab.row(
                "Warning",
                vec![txt(format!(
                    "{name}: the coefficient may be infinite (monotone likelihood); its hazard \
                     ratio and tests are unreliable"
                ))],
            );
        }
    }
    if !f.converged {
        tab.row("Warning", vec![txt(format!("No convergence after {} iterations", f.iterations))]);
    }
    tab
}

/// The hazard ratio of each covariate with its confidence interval.
fn hazard_ratios_tab(d: &Design, f: &CoxFit, conf: f64) -> ResultTab {
    let mut hr = ResultTab::new("Hazard ratios", vec!["Hazard ratio".into(), ci_label(conf)]);
    for (i, n) in d.names.iter().enumerate() {
        hr.row(n.clone(), vec![num(f.hazard_ratios[i].0), ci(f.hazard_ratios[i].1)]);
    }
    hr
}

/// The global tests of the model (likelihood ratio, Wald and score tests) and its goodness
/// of fit.
fn tests_tab(f: &CoxFit) -> ResultTab {
    let mut tests =
        ResultTab::new("Model tests", vec!["Statistic".into(), "DF".into(), "P value".into()]);
    tests.row("Partial likelihood ratio test", vec![num(f.lrt.0), num(f.lrt.1), p(f.lrt.2)]);
    tests.row("Wald test", vec![num(f.wald.0), num(f.wald.1), p(f.wald.2)]);
    tests.row("Score (logrank) test", vec![num(f.score.0), num(f.score.1), p(f.score.2)]);
    tests.header("Goodness of fit");
    tests.row("Partial log likelihood", vec![num(f.log_likelihood)]);
    tests.row("-2*Log likelihood", vec![num(-2.0 * f.log_likelihood)]);
    tests.row("AIC", vec![num(f.aic)]);
    tests.row("Harrell's C (concordance)", vec![num(f.concordance)]);
    tests.row("Subjects / events", vec![txt(format!("{} / {}", f.n, f.n_events))]);
    tests
}

/// The test of the proportional hazards on the scaled Schoenfeld residuals of each
/// covariate, with the scaled and raw residuals in tables ready to graph.
fn proportional_hazards(book: &mut ResultBook, names: &[String], sch: &Schoenfeld, alpha: f64) {
    let mut ph = ResultTab::new(
        "Proportional hazards",
        vec![
            "Correlation with time".into(),
            "Chi-square".into(),
            "P value".into(),
            "Proportional?".into(),
        ],
    );
    ph.header("Test of the scaled Schoenfeld residuals (Grambsch-Therneau, rank of time)");
    for (i, n) in names.iter().enumerate() {
        let (rho, chi, pv) = sch.tests[i];
        ph.row(
            n.clone(),
            vec![num(rho), num(chi), p(pv), txt(if pv < alpha { "No" } else { "Yes" })],
        );
    }
    ph.row(
        "Global test",
        vec![
            ResultValue::Empty,
            num(sch.global.0),
            p(sch.global.2),
            txt(if sch.global.2 < alpha { "No" } else { "Yes" }),
        ],
    );
    book.tabs.push(ph);
    let cols: Vec<(String, Vec<f64>)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.clone(), sch.scaled.iter().map(|r| r[i]).collect()))
        .collect();
    book.outputs.push(OutputTable {
        name: "Scaled Schoenfeld residuals".into(),
        table: xy_table("Time", &sch.times, &cols),
    });
    let raw: Vec<(String, Vec<f64>)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.clone(), sch.raw.iter().map(|r| r[i]).collect()))
        .collect();
    book.outputs.push(OutputTable {
        name: "Schoenfeld residuals".into(),
        table: xy_table("Time", &sch.times, &raw),
    });
}

/// The survival curve predicted for a subject with the mean of every covariate, in percent.
fn predicted_survival(d: &Design, f: &CoxFit) -> OutputTable {
    let means: Vec<f64> = (0..d.x.cols())
        .map(|j| (0..d.x.rows()).map(|i| d.x[(i, j)]).sum::<f64>() / d.x.rows() as f64)
        .collect();
    let curve = f.survival_curve(&means);
    let x: Vec<f64> = curve.iter().map(|c| c.0).collect();
    let y: Vec<f64> = curve.iter().map(|c| 100.0 * c.1).collect();
    OutputTable {
        name: "Predicted survival (mean covariates)".into(),
        table: xy_table("Time", &x, &[("Survival %".into(), y)]),
    }
}
