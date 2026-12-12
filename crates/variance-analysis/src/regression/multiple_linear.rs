//! Multiple linear regression (least squares), Poisson regression, or negative binomial
//! regression with several predictors.

use super::{Design, comparison_tab, glm_warning, lr_rows, model_designs, predictors_of};
use crate::build::{ci, ci_label, int, num, p, txt, xy_table};
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::logistic::{Family as GlmFamily, fit_glm};
use variance_stats::multireg::{MultiRegFit, multiple_linear};
use variance_stats::negbin::fit_negbin;

/// The options of the analysis *Multiple Linear Regression*.
pub(super) fn multi_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new("y", "Dependent variable (Y)", "Model", ParamKind::Dataset(0)),
        ParamSpec {
            help: "Leave empty to use every other variable.",
            ..ParamSpec::new("predictors", "Independent variables", "Model", ParamKind::Datasets)
        },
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
        ParamSpec::new("intercept", "Include an intercept", "Model", ParamKind::Bool(true)),
        ParamSpec::new(
            "method",
            "Regression type",
            "Model",
            ParamKind::Choice {
                default: "ls",
                options: &[
                    ("ls", "Least squares"),
                    ("poisson", "Poisson (Y is a count)"),
                    ("negbin", "Negative binomial (overdispersed count)"),
                ],
            },
        ),
        confidence_param(),
    ]
}

/// Runs the analysis *Multiple Linear Regression*.
pub(super) fn run_multiple_linear(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let t = input.table;
    let y_var = crate::input::dataset_param(input, "y", 0);
    let preds = predictors_of(input, y_var);
    if preds.is_empty() {
        return Err(input_err("choose at least one independent variable"));
    }
    let intercept = input.params.bool("intercept", true);
    let alpha = input.params.f64("alpha", 0.05);
    let (d, simpler) = model_designs(
        input,
        &[y_var],
        &preds,
        input.params.bool("interactions", false),
        intercept,
    )?;
    let y: Vec<f64> = d.rows.iter().map(|&r| t.value(y_var, 0, r).unwrap_or(f64::NAN)).collect();
    let model = Model { d: &d, simpler: simpler.as_ref(), y: &y, intercept, conf, alpha };
    let mut book = ResultBook::default();
    let fitted = match input.params.str("method", "ls") {
        "poisson" => model.poisson(&mut book)?,
        "negbin" => model.negbin(&mut book)?,
        _ => model.least_squares(&mut book)?,
    };
    let resid: Vec<f64> = y.iter().zip(&fitted).map(|(a, b)| a - b).collect();
    book.outputs.push(OutputTable {
        name: "Actual vs predicted".into(),
        table: xy_table(
            "Predicted",
            &fitted,
            &[("Actual".into(), y.clone()), ("Residual".into(), resid)],
        ),
    });
    Ok(book)
}

/// The model to fit, and the simpler model it is compared with.
struct Model<'a> {
    d: &'a Design,
    /// The simpler model and the names of the terms it leaves out.
    simpler: Option<&'a (Design, String)>,
    /// The dependent variable, one value per row of `d`.
    y: &'a [f64],
    intercept: bool,
    conf: f64,
    alpha: f64,
}

impl Model<'_> {
    /// Poisson regression: the estimates with the goodness of fit, the rate ratios and the
    /// comparison with the simpler model. Returns the fitted values.
    fn poisson(&self, book: &mut ResultBook) -> AnalysisResult<Vec<f64>> {
        let (d, y, intercept, conf) = (self.d, self.y, self.intercept, self.conf);
        let mut tab = estimates_tab(conf);
        let g = fit_glm(&d.x, y, GlmFamily::Poisson, conf)?;
        for (i, n) in d.names.iter().enumerate() {
            tab.row(
                n.clone(),
                vec![
                    num(g.coef[i]),
                    num(g.se[i]),
                    ci(g.ci[i]),
                    num(g.z[i].abs()),
                    p(g.p[i]),
                    ResultValue::Empty,
                ],
            );
        }
        if let Some(w) = glm_warning(&g) {
            tab.row("Warning", vec![txt(w)]);
        }
        tab.header("Goodness of fit");
        tab.row("Deviance", vec![num(g.deviance)]);
        tab.row("Log likelihood", vec![num(g.log_likelihood)]);
        tab.row("AICc", vec![num(g.aicc)]);
        tab.row(
            if intercept {
                "Likelihood ratio χ² vs intercept only"
            } else {
                "Likelihood ratio χ² vs all coefficients zero"
            },
            vec![
                num(g.lrt.0),
                ResultValue::Empty,
                ResultValue::Empty,
                ResultValue::Empty,
                p(g.lrt.2),
            ],
        );
        let fitted = g.fitted.clone();
        let mut rr = ResultTab::new("Rate ratios", vec!["Rate ratio".into(), ci_label(conf)]);
        for (i, n) in d.names.iter().enumerate().skip(usize::from(intercept)) {
            rr.row(n.clone(), vec![num(g.exp_coef[i].0), ci(g.exp_coef[i].1)]);
        }
        book.tabs.push(tab);
        book.tabs.push(rr);
        if let Some((r, removed)) = self.simpler {
            let gr = fit_glm(&r.x, y, GlmFamily::Poisson, conf)?;
            let (test, pv) = lr_rows(gr.deviance - g.deviance, d.x.cols() - r.x.cols());
            book.tabs.push(comparison_tab(
                removed,
                test,
                pv,
                self.alpha,
                ("AICc", g.aicc, gr.aicc),
            ));
        }
        Ok(fitted)
    }

    /// Negative binomial (NB2) regression: estimates, dispersion θ, goodness of fit, rate
    /// ratios, overdispersion test vs Poisson, and optional nested model comparison.
    fn negbin(&self, book: &mut ResultBook) -> AnalysisResult<Vec<f64>> {
        let (d, y, intercept, conf) = (self.d, self.y, self.intercept, self.conf);
        let mut tab = estimates_tab(conf);
        let g = fit_negbin(&d.x, y, conf)?;
        for (i, n) in d.names.iter().enumerate() {
            tab.row(
                n.clone(),
                vec![
                    num(g.coef[i]),
                    num(g.se[i]),
                    ci(g.ci[i]),
                    num(g.z[i].abs()),
                    p(g.p[i]),
                    ResultValue::Empty,
                ],
            );
        }
        if g.poisson_boundary {
            tab.row(
                "Warning",
                vec![txt(
                    "The counts are no more variable than Poisson counts (θ at its upper limit): use the Poisson regression",
                )],
            );
        } else if !g.converged {
            tab.row("Warning", vec![txt("No convergence: the estimates are unreliable")]);
        }
        tab.header("Goodness of fit");
        tab.row("Dispersion (θ)", vec![num(g.theta)]);
        tab.row("SE of θ", vec![num(g.se_theta)]);
        tab.row("Overdispersion (α = 1/θ)", vec![num(g.alpha)]);
        tab.row("Deviance", vec![num(g.deviance)]);
        tab.row("Log likelihood", vec![num(g.log_likelihood)]);
        tab.row("AICc", vec![num(g.aicc)]);
        tab.row(
            if intercept {
                "Likelihood ratio χ² vs intercept only"
            } else {
                "Likelihood ratio χ² vs all coefficients zero"
            },
            vec![
                num(g.lrt.0),
                ResultValue::Empty,
                ResultValue::Empty,
                ResultValue::Empty,
                p(g.lrt.2),
            ],
        );
        tab.row(
            "Overdispersion test vs Poisson (LR χ²)",
            vec![
                num(g.lrt_poisson.0),
                ResultValue::Empty,
                ResultValue::Empty,
                ResultValue::Empty,
                p(g.lrt_poisson.1),
            ],
        );
        let fitted = g.fitted.clone();
        let mut rr = ResultTab::new("Rate ratios", vec!["Rate ratio".into(), ci_label(conf)]);
        for (i, n) in d.names.iter().enumerate().skip(usize::from(intercept)) {
            rr.row(n.clone(), vec![num(g.exp_coef[i].0), ci(g.exp_coef[i].1)]);
        }
        book.tabs.push(tab);
        book.tabs.push(rr);
        if let Some((r, removed)) = self.simpler {
            let gr = fit_negbin(&r.x, y, conf)?;
            let (test, pv) =
                lr_rows(2.0 * (g.log_likelihood - gr.log_likelihood), d.x.cols() - r.x.cols());
            book.tabs.push(comparison_tab(
                removed,
                test,
                pv,
                self.alpha,
                ("AICc", g.aicc, gr.aicc),
            ));
        }
        Ok(fitted)
    }

    /// Least squares: the estimates with the goodness of fit and the F test of the model,
    /// and the comparison with the simpler model. Returns the fitted values.
    fn least_squares(&self, book: &mut ResultBook) -> AnalysisResult<Vec<f64>> {
        let (d, y, intercept, conf) = (self.d, self.y, self.intercept, self.conf);
        let mut tab = estimates_tab(conf);
        let f = multiple_linear(&d.x, y, None, intercept.then_some(0), conf)?;
        for (i, n) in d.names.iter().enumerate() {
            tab.row(
                n.clone(),
                vec![
                    num(f.coef[i]),
                    num(f.se[i]),
                    ci(f.ci[i]),
                    num(f.t[i].abs()),
                    p(f.p[i]),
                    num(f.vif[i]),
                ],
            );
        }
        tab.header("Goodness of fit");
        tab.row("Degrees of freedom", vec![num(f.df)]);
        tab.row("Multiple R", vec![num(f.multiple_r)]);
        tab.row("R squared", vec![num(f.r_squared)]);
        tab.row("Adjusted R squared", vec![num(f.adj_r_squared)]);
        tab.row("Sum of squares", vec![num(f.ss_residual)]);
        tab.row("Sy.x", vec![num(f.syx)]);
        tab.row("RMSE", vec![num((f.ss_residual / f.n as f64).sqrt())]);
        tab.row("AICc", vec![num(f.aicc)]);
        tab.header("Is the model better than a horizontal line?");
        tab.row("F", vec![num(f.f_test.0)]);
        tab.row("DFn", vec![num(f.f_test.1)]);
        tab.row("DFd", vec![num(f.f_test.2)]);
        tab.row("P value", vec![p(f.f_test.3)]);
        tab.row("Number of observations", vec![int(f.n)]);
        let fitted = f.fitted.clone();
        book.tabs.push(tab);
        if let Some((r, removed)) = self.simpler {
            let fr = multiple_linear(&r.x, y, None, intercept.then_some(0), conf)?;
            book.tabs.push(extra_ss_test(&f, &fr, removed, self.alpha));
        }
        Ok(fitted)
    }
}

/// An empty tab of the parameter estimates.
fn estimates_tab(conf: f64) -> ResultTab {
    ResultTab::new(
        "Parameter estimates",
        vec![
            "Estimate".into(),
            "Std. Error".into(),
            ci_label(conf),
            "|t| or |z|".into(),
            "P value".into(),
            "VIF".into(),
        ],
    )
}

/// The extra sum-of-squares F test of the full least-squares model `f` against the simpler
/// model `fr`, which leaves out the terms `removed`.
fn extra_ss_test(f: &MultiRegFit, fr: &MultiRegFit, removed: &str, alpha: f64) -> ResultTab {
    let dfn = fr.df - f.df;
    // SS_simpler − SS_full of nested least-squares models fitted to the same rows is the
    // squared distance between their fitted values, here between their residuals: computed
    // this way, a small difference keeps its digits.
    let ss_diff: f64 = fr.residuals.iter().zip(&f.residuals).map(|(a, b)| (a - b).powi(2)).sum();
    let fstat = if dfn > 0.0 { (ss_diff / dfn) / (f.ss_residual / f.df) } else { f64::NAN };
    let pv = if fstat.is_nan() { f64::NAN } else { variance_stats::dist::f_sf(fstat, dfn, f.df) };
    let test = vec![
        ("Test".into(), txt("Extra sum-of-squares F test")),
        ("F".into(), num(fstat)),
        ("DFn".into(), num(dfn)),
        ("DFd".into(), num(f.df)),
        ("P value".into(), p(pv)),
        ("R squared (simpler model)".into(), num(fr.r_squared)),
        ("R squared (full model)".into(), num(f.r_squared)),
    ];
    comparison_tab(removed, test, pv, alpha, ("AICc", f.aicc, fr.aicc))
}
