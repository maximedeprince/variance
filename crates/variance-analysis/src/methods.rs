//! Manuscript-ready *Statistical Analysis / Methods* paragraph generator for any registered
//! Variance analysis.

use crate::find;
use variance_core::params::ParamSet;
use variance_core::results::ResultBook;

/// Builds a concise, manuscript-ready *Statistical Analysis* paragraph describing `analysis_id`
/// with its active `params`, optional computed `book`, and `variance_version` (e.g. `"0.3.0"`).
#[must_use]
pub fn methods_paragraph(
    analysis_id: &str,
    params: &ParamSet,
    book: Option<&ResultBook>,
    variance_version: &str,
) -> String {
    let alpha = params.f64("alpha", 0.05);
    let conf_pct = ((1.0 - alpha) * 100.0).round();
    let tails = if params.str("tails", "two") == "one" { "one-tailed" } else { "two-tailed" };
    let body = methods_body(analysis_id, params, tails);
    let threshold = if reports_p_values(analysis_id, book) {
        format!(
            " Statistical significance was defined as P < {alpha} with {conf_pct:.0}% confidence intervals."
        )
    } else {
        String::new()
    };

    format!(
        "{body}{threshold} Analyses were performed in Variance v{variance_version} \
         (open-source biostatistics software validated against R and NIST reference datasets)."
    )
}

/// Core methodological sentence describing the chosen statistical procedure.
fn methods_body(analysis_id: &str, params: &ParamSet, tails: &str) -> String {
    match analysis_id {
        "ttest" => ttest_sentence(params, tails),
        "onesample" => one_sample_sentence(params, tails),
        "anova1" => anova1_sentence(params),
        "anova2" | "anova3" => multiway_anova_sentence(analysis_id, params),
        "nested_ttest" => {
            format!("Nested two-group comparisons were evaluated using a hierarchical mixed-effects nested t test ({tails}).")
        }
        "nested_anova" => {
            "Nested multi-group comparisons were evaluated using a hierarchical mixed-effects nested one-way ANOVA.".into()
        }
        "multiple_t" => {
            let corr = params.str("correction", "bh");
            format!(
                "Row-by-row group comparisons were performed with multiple {tails} t tests adjusted for multiplicity using the {} procedure.",
                correction_label(corr)
            )
        }
        "nonlin" => nonlin_sentence(params),
        "linear" => {
            "Linear relationships were modeled by ordinary least-squares simple linear regression with slope and intercept confidence intervals.".into()
        }
        "deming" => {
            "Method comparison regression was performed using Deming regression accounting for measurement error in both X and Y.".into()
        }
        "multiple_linear" => {
            "Multivariable continuous outcomes were analyzed by ordinary least-squares multiple linear regression.".into()
        }
        "logistic" => {
            "Binary outcomes were modeled by maximum-likelihood multiple logistic regression with odds ratios and confidence intervals.".into()
        }
        "poisson" => {
            "Count outcomes were modeled by maximum-likelihood Poisson regression with incidence rate ratios and confidence intervals.".into()
        }
        "cox" => {
            "Time-to-event outcomes with covariates were analyzed using Cox proportional-hazards regression with hazard ratios and confidence intervals.".into()
        }
        "survival" => survival_sentence(params),
        "correlation" => correlation_sentence(params, tails),
        "contingency" | "mcnemar" => contingency_sentence(analysis_id, params, tails),
        "roc" => {
            "Diagnostic discrimination was evaluated by receiver operating characteristic (ROC) curve analysis with area under the curve (AUC) and confidence intervals.".into()
        }
        "bland_altman" => {
            "Agreement between measurement methods was assessed by Bland–Altman analysis reporting mean bias and 95% limits of agreement.".into()
        }
        "normality" => {
            "Distributional normality was evaluated using D'Agostino–Pearson, Shapiro–Wilk, Anderson–Darling, and Kolmogorov–Smirnov tests.".into()
        }
        "pca" => {
            "Dimensionality reduction was performed by principal component analysis (PCA) on the selected variables.".into()
        }
        "descriptive" => {
            "Continuous variables were summarized using parametric (mean, SD, SEM, confidence intervals) and nonparametric (median, quartiles, IQR) descriptive statistics.".into()
        }
        _ => {
            let name = find(analysis_id).map_or(analysis_id, |d| d.name);
            format!("Data were analyzed using {name}.")
        }
    }
}

/// Returns whether an analysis produces hypothesis-test P values and confidence thresholds.
fn reports_p_values(analysis_id: &str, book: Option<&ResultBook>) -> bool {
    book.is_some_and(|b| {
        b.tabs.iter().any(|t| {
            t.rows.iter().any(|r| {
                r.label.to_ascii_lowercase().contains("p value")
                    || r.label.to_ascii_lowercase().contains("p-value")
            })
        })
    }) || matches!(
        analysis_id,
        "ttest"
            | "onesample"
            | "anova1"
            | "anova2"
            | "anova3"
            | "nested_ttest"
            | "nested_anova"
            | "multiple_t"
            | "survival"
            | "correlation"
            | "contingency"
            | "mcnemar"
            | "logistic"
            | "cox"
            | "poisson"
            | "multiple_linear"
            | "linear"
    )
}

/// Sentence for two-group comparisons (`ttest`).
fn ttest_sentence(params: &ParamSet, tails: &str) -> String {
    let paired = params.bool("paired", false);
    let parametric = params.bool("parametric", true);
    let welch = params.bool("welch", false);
    let continuity = params.bool("continuity", false);
    match (paired, parametric) {
        (false, true) if welch => format!(
            "Two-group comparisons were performed using an unpaired {tails} Welch's t test (not assuming equal variances)."
        ),
        (false, true) => format!(
            "Two-group comparisons were performed using an unpaired {tails} Student's t test."
        ),
        (true, true) => {
            format!(
                "Paired group comparisons were performed using a {tails} paired Student's t test."
            )
        }
        (false, false) => {
            let corr = if continuity {
                "with continuity correction for the normal approximation"
            } else {
                "without continuity correction for the normal approximation"
            };
            format!(
                "Two-group nonparametric comparisons were performed using a {tails} Mann–Whitney U test ({corr})."
            )
        }
        (true, false) => format!(
            "Paired nonparametric comparisons were performed using a {tails} Wilcoxon matched-pairs signed-rank test."
        ),
    }
}

/// Sentence for one-sample comparisons (`onesample`).
fn one_sample_sentence(params: &ParamSet, tails: &str) -> String {
    let hypo = params.f64("hypothetical", 0.0);
    if params.bool("parametric", true) {
        format!(
            "Samples were compared against a hypothetical value of {hypo} using a {tails} one-sample t test."
        )
    } else {
        format!(
            "Samples were compared against a hypothetical median of {hypo} using a {tails} Wilcoxon signed-rank test."
        )
    }
}

/// Sentence for one-way ANOVA / Kruskal–Wallis (`anova1`).
fn anova1_sentence(params: &ParamSet) -> String {
    let parametric = params.bool("parametric", true);
    let rm = params.bool("repeated", false);
    let welch = params.bool("welch", false);
    let posthoc = params.str("posthoc", "tukey");
    let test = match (rm, parametric) {
        (false, true) if welch => "Brown–Forsythe and Welch one-way ANOVA",
        (false, true) => "ordinary one-way ANOVA",
        (true, true) => "repeated-measures one-way ANOVA",
        (false, false) => "Kruskal–Wallis test",
        (true, false) => "Friedman test",
    };
    if posthoc.is_empty() || posthoc == "none" {
        format!("Multi-group comparisons were performed using {test}.")
    } else {
        format!(
            "Multi-group comparisons were performed using {test} followed by {} post-hoc multiple-comparison tests.",
            posthoc_label(posthoc)
        )
    }
}

/// Sentence for two-way and three-way ANOVA (`anova2`, `anova3`).
fn multiway_anova_sentence(id: &str, params: &ParamSet) -> String {
    let way = if id == "anova3" { "three-way" } else { "two-way" };
    let posthoc = params.str("posthoc", "tukey");
    let rm = params.str("rm", "none");
    let design = if rm == "none" || rm.is_empty() {
        format!("ordinary {way} ANOVA")
    } else {
        format!("repeated-measures / mixed-effects {way} ANOVA")
    };
    if posthoc.is_empty() || posthoc == "none" {
        format!("Factorial group comparisons were performed using {design}.")
    } else {
        format!(
            "Factorial group comparisons were performed using {design} with {} multiple-comparison adjustment.",
            posthoc_label(posthoc)
        )
    }
}

/// Sentence for nonlinear regression (`nonlin`).
fn nonlin_sentence(params: &ParamSet) -> String {
    let eq_id = params.str("equation", "agonist_4pl");
    let eq_name = crate::equations::find(eq_id).map_or(eq_id, |e| e.name);
    let robust = params.bool("robust", false);
    let method = if robust {
        "robust nonlinear regression (Lorentzian loss)"
    } else {
        "ordinary least-squares nonlinear regression"
    };
    format!("Curves were fitted to the \"{eq_name}\" model using {method}.")
}

/// Sentence for survival analysis (`survival`).
fn survival_sentence(params: &ParamSet) -> String {
    let test = match params.str("test", "logrank") {
        "gehan" => "Gehan–Breslow–Wilcoxon",
        "trend" => "log-rank test for trend",
        _ => "log-rank (Mantel–Cox)",
    };
    format!(
        "Survival distributions were estimated by the Kaplan–Meier method and compared with the {test} test."
    )
}

/// Sentence for correlation (`correlation`).
fn correlation_sentence(params: &ParamSet, tails: &str) -> String {
    let method = match params.str("method", "pearson") {
        "spearman" => "Spearman rank correlation",
        "kendall" => "Kendall's tau-b rank correlation",
        _ => "Pearson correlation",
    };
    format!("Associations between continuous variables were evaluated using {tails} {method}.")
}

/// Sentence for contingency table analyses (`contingency`, `mcnemar`).
fn contingency_sentence(id: &str, params: &ParamSet, tails: &str) -> String {
    if id == "mcnemar" {
        return "Paired categorical proportions were compared using McNemar's test.".into();
    }
    let test = match params.str("test", "fisher") {
        "chi2" => "chi-square test",
        "chi2_yates" => "chi-square test with Yates's continuity correction",
        _ => "Fisher's exact test",
    };
    format!("Categorical associations were analyzed using a {tails} {test}.")
}

/// Human-readable label for a post-hoc multiple-comparison key.
fn posthoc_label(key: &str) -> &str {
    match key {
        "tukey" => "Tukey's",
        "dunnett" => "Dunnett's",
        "bonferroni" => "Bonferroni",
        "sidak" | "holm_sidak" => "Holm–Šídák",
        "dunn" => "Dunn's",
        "games_howell" => "Games–Howell",
        "bh" | "fdr" => "Benjamini–Hochberg FDR",
        other => other,
    }
}

/// Human-readable label for a multiple-testing correction key.
fn correction_label(key: &str) -> &str {
    match key {
        "bonferroni" => "Bonferroni",
        "holm" | "holm_sidak" => "Holm–Šídák",
        "bky" => "two-stage Benjamini–Krieger–Yekutieli FDR",
        _ => "Benjamini–Hochberg FDR",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_methods_for_every_registered_analysis() {
        for def in crate::registry() {
            let text = methods_paragraph(def.id, &def.default_params(), None, "0.3.0");
            assert!(text.contains("Variance v0.3.0"), "missing version for {}", def.id);
            assert!(text.len() > 40, "too short for {}: {text}", def.id);
        }
    }

    #[test]
    fn ttest_methods_reflects_welch_and_mann_whitney_continuity() {
        let mut p = ParamSet::new();
        p.set_bool("welch", true);
        assert!(methods_paragraph("ttest", &p, None, "0.3.0").contains("Welch's t test"));

        let mut mw = ParamSet::new();
        mw.set_bool("parametric", false);
        mw.set_bool("continuity", true);
        let text = methods_paragraph("ttest", &mw, None, "0.3.0");
        assert!(text.contains("Mann–Whitney U test"));
        assert!(text.contains("with continuity correction"));
    }
}
