//! *Statistical analysis* paragraph for a manuscript (**Copy Methods**), written from the options
//! an analysis ran with and, when they are given, from its results: whether a P value was exact,
//! which test an automatic choice ran, whether repeated measures needed a mixed-effects model.
//!
//! This module holds what every paragraph shares (the options, the results, the closing
//! sentences and the phrases of the multiple comparisons); the sentences of each analysis are in
//! [`groups`] (group comparisons, proportions, survival), [`exploration`] and [`regression`].

mod exploration;
mod groups;
mod regression;

use crate::spec::{ParamSpec, read_confidence};
use crate::{AnalysisDef, Family, find};
use variance_core::format::format_general;
use variance_core::params::{ParamSet, ParamValue};
use variance_core::results::{ResultBook, ResultValue};

/// Builds a manuscript-ready *Statistical analysis* paragraph describing the analysis
/// `analysis_id` run with `params` (options left unset take their defaults), refined by its
/// computed results `book` when given, and citing `variance_version` (e.g. `"0.3.0"`).
#[must_use]
pub fn methods_paragraph(
    analysis_id: &str,
    params: &ParamSet,
    book: Option<&ResultBook>,
    variance_version: &str,
) -> String {
    let software = format!(
        "Analyses were performed with Variance v{variance_version} \
         ({}, https://github.com/maximedeprince/variance), open-source biostatistics software \
         whose calculations are checked against R and NIST reference datasets.",
        variance_core::CONCEPT_DOI_URL
    );
    let Some(def) = find(analysis_id) else {
        return software;
    };
    let w = Writer::new(def, params, book);
    let mut sentences = w.body();
    sentences.extend(w.closing());
    sentences.push(software);
    sentences.join(" ")
}

/// What a paragraph is written from: the analysis, its options (with the defaults of the
/// options left unset) and, when given, its results.
struct Writer<'a> {
    def: &'static AnalysisDef,
    schema: Vec<ParamSpec>,
    params: ParamSet,
    book: Option<&'a ResultBook>,
}

impl<'a> Writer<'a> {
    fn new(def: &'static AnalysisDef, params: &ParamSet, book: Option<&'a ResultBook>) -> Self {
        Self { def, schema: def.schema(), params: def.default_params().merged(params), book }
    }

    // ------------------------------------------------------------------ options
    /// Checks, in debug builds, that the analysis has the option `key`: a misspelt key would
    /// silently describe a default instead of the option chosen.
    fn check(&self, key: &str) {
        debug_assert!(self.has(key), "analysis {} has no option {key}", self.def.id);
    }

    /// Whether the analysis has the option `key`.
    fn has(&self, key: &str) -> bool {
        self.schema.iter().any(|s| s.key == key)
    }

    /// Value of a choice or text option.
    fn str(&self, key: &str) -> &str {
        self.check(key);
        self.params.str(key, "")
    }

    /// Value of a check box.
    fn flag(&self, key: &str) -> bool {
        self.check(key);
        self.params.bool(key, false)
    }

    /// Value of a numeric option, as typed (`0.05`, `95`).
    fn number(&self, key: &str) -> String {
        self.check(key);
        format_general(self.params.f64(key, 0.0))
    }

    /// Value of a numeric option given in percent, as a fraction (`5` → `0.05`).
    fn fraction(&self, key: &str) -> String {
        self.check(key);
        format_general((self.params.f64(key, 0.0) * 1e4).round() / 1e6)
    }

    /// Whether a numeric option is greater than zero.
    fn positive(&self, key: &str) -> bool {
        self.check(key);
        self.params.f64(key, 0.0) > 0.0
    }

    /// The confidence level in percent, as typed (`95`, `99.9`).
    fn confidence_level(&self) -> String {
        self.check("confidence");
        format_general((read_confidence(&self.params) * 1e4).round() / 1e2)
    }

    /// A name typed in the text option `key`, or `generic` while it keeps its default.
    fn name_or(&self, key: &str, generic: &str) -> String {
        let typed = self.str(key).trim();
        let default = self.schema.iter().find(|s| s.key == key).map(ParamSpec::default_value);
        if typed.is_empty() || default == Some(ParamValue::Text(typed.to_string())) {
            generic.to_string()
        } else {
            typed.to_string()
        }
    }

    /// Sentence on the tails of the P values, `greater` and `less` stating the alternative
    /// hypothesis of each one-tailed choice.
    fn tails(&self, greater: &str, less: &str) -> String {
        match self.str("tail") {
            "greater" => format!("P values were one-tailed (alternative hypothesis: {greater})."),
            "less" => format!("P values were one-tailed (alternative hypothesis: {less})."),
            _ => "P values were two-tailed.".into(),
        }
    }

    // ------------------------------------------------------------------ results
    /// Text of the first cell of the first result row labelled `label`, in any tab.
    fn result_text(&self, label: &str) -> Option<&'a str> {
        let row = self.book?.tabs.iter().find_map(|t| t.find(label))?;
        match row.cells.first() {
            Some(ResultValue::Text(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Whether the results are given and a row (or section) of them starts with `prefix`.
    fn result_has(&self, prefix: &str) -> bool {
        self.book.is_some_and(|b| {
            b.tabs.iter().any(|t| t.rows.iter().any(|r| r.label.starts_with(prefix)))
        })
    }

    /// Whether the results are given and have a tab named `name`.
    fn result_tab(&self, name: &str) -> bool {
        self.book.is_some_and(|b| b.tabs.iter().any(|t| t.name == name))
    }

    /// Whether the results, when given, have a tab named `name`; without results, whether the
    /// options ask for what the tab shows (`asked`).
    fn shows_tab(&self, name: &str, asked: bool) -> bool {
        if self.book.is_some() { self.result_tab(name) } else { asked }
    }

    /// Whether repeated measures were fitted by a mixed-effects model: as the results show,
    /// or, without them, when the options ask for it (`forced`).
    fn mixed_model_used(&self, forced: bool) -> bool {
        if self.book.is_some() { self.result_has("Mixed-effects model") } else { forced }
    }

    // ------------------------------------------------------------------ paragraph
    /// The sentences describing the procedure.
    fn body(&self) -> Vec<String> {
        match self.def.id {
            "ttest" => self.two_groups(),
            "one_sample" => self.one_sample(),
            "equivalence" => self.equivalence(),
            "anova1" => self.one_way(),
            "anova2" => self.two_way(),
            "anova3" => self.three_way(),
            "ancova" => self.covariance_analysis(),
            "multiple_t" => self.row_by_row(),
            "nested_t" | "nested_anova" => self.nested(),
            "contingency" => self.contingency(),
            "mcnemar" => vec![self.mcnemar()],
            "cochran_q" => self.cochran_q(),
            "cmh" => self.cmh(),
            "kappa" => vec![self.kappa()],
            "fleiss_kappa" => vec![Self::fleiss_kappa()],
            "icc" => vec![self.icc()],
            "ccc" => vec![Self::ccc()],
            "cronbach" => vec![self.cronbach()],
            "bland_altman" => vec![self.bland_altman()],
            "roc" => vec![self.roc()],
            "roc_compare" => self.roc_compare(),
            "survival" => self.survival(),
            "descriptive" => self.descriptive(),
            "normality" => self.normality(),
            "correlation" => self.correlation(),
            "partial_corr" => self.partial_corr(),
            "compare_expected" => vec![self.observed_expected()],
            "frequency" => vec![self.frequency()],
            "pca" => vec![self.pca()],
            "hclust" => vec![self.hierarchical_clustering()],
            "kmeans" => vec![self.k_means()],
            "outliers" => vec![self.outliers()],
            "pstack" => vec![self.p_value_set()],
            "nonlin" | "interpolate" => self.nonlinear(),
            "linear" => self.linear(),
            "deming" => vec![self.deming()],
            "passing_bablok" => vec![Self::passing_bablok()],
            "multiple_linear" => vec![self.multiple_linear()],
            "logistic_simple" | "multiple_logistic" => vec![self.logistic()],
            "cox" => vec![self.cox()],
            "spline" => vec![self.spline()],
            "monte_carlo" => vec![format!(
                "A Monte Carlo simulation was run with {} simulated data sets.",
                self.number("simulations")
            )],
            _ => vec![self.generic()],
        }
    }

    /// Sentence of the analyses without a dedicated description, by family.
    fn generic(&self) -> String {
        let name = self.def.name;
        match self.def.family {
            Family::DataProcessing => {
                format!("The data were processed with the \"{name}\" analysis.")
            }
            Family::Simulation => {
                let seed = if self.has("seed") && self.positive("seed") {
                    format!(" (random seed {})", self.number("seed"))
                } else {
                    String::new()
                };
                format!("The data were simulated with the \"{name}\" analysis{seed}.")
            }
            _ => format!("The data were analyzed with the \"{name}\" analysis."),
        }
    }

    /// The closing sentences shared by the analyses: the significance level and the level of
    /// the confidence intervals.
    fn closing(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.has("alpha") && self.reports_p_values() {
            out.push(format!(
                "P < {} was considered statistically significant.",
                self.number("alpha")
            ));
        }
        if self.has("confidence") && self.reports_intervals() {
            out.push(format!(
                "Confidence intervals were computed at the {}% level.",
                self.confidence_level()
            ));
        }
        out
    }

    /// Whether the significance level applies to the P values the analysis reports.
    fn reports_p_values(&self) -> bool {
        match self.def.id {
            // The level is stated with the method (Grubbs), or used by optional comparisons.
            "outliers" => false,
            "nonlin" | "interpolate" => {
                self.str("compare") != "none" || self.str("compare_sets") != "none"
            }
            _ => true,
        }
    }

    /// Whether the analysis reports confidence intervals the description does not name.
    fn reports_intervals(&self) -> bool {
        match self.def.id {
            "descriptive" => false,
            "fraction_total" => self.flag("ci"),
            _ => true,
        }
    }
}

// ------------------------------------------------------------------ phrases
/// Sentence of multiple comparisons: `scope` (a sentence start such as "Every pair of groups
/// was compared") completed by the test of the key `test`.
fn comparisons_sentence(scope: &str, test: &str) -> String {
    match test {
        "fdr_bky" | "fdr_bh" | "fdr_by" => format!(
            "{scope}, controlling the false discovery rate with {}.",
            adjustment_phrase(test)
        ),
        _ => format!("{scope} with {}.", test_phrase(test)),
    }
}

/// A multiple comparisons test after an ANOVA, by key.
fn test_phrase(key: &str) -> &'static str {
    match key {
        "sidak" => "Šídák's multiple comparisons test",
        "bonferroni" => "Bonferroni's multiple comparisons test",
        "holm_sidak" => "the Holm–Šídák multiple comparisons test",
        "hochberg" => "Hochberg's step-up multiple comparisons procedure",
        "dunnett" => "Dunnett's multiple comparisons test",
        "fisher" => "Fisher's LSD test, without correction for multiple comparisons",
        "newman_keuls" => "the Newman–Keuls test",
        "games_howell" => "the Games–Howell test",
        "dunnett_t3" => "Dunnett's T3 test",
        _ => "Tukey's multiple comparisons test",
    }
}

/// A correction of P values for multiple comparisons, by key.
fn adjustment_phrase(key: &str) -> &'static str {
    match key {
        "sidak" => "the Šídák correction",
        "holm" => "Holm's method",
        "holm_sidak" => "the Holm–Šídák method",
        "hochberg" => "Hochberg's step-up method",
        "fdr_bky" => "the two-stage step-up method of Benjamini, Krieger and Yekutieli",
        "fdr_bh" => "the method of Benjamini and Hochberg",
        "fdr_by" => "the method of Benjamini and Yekutieli",
        _ => "the Bonferroni correction",
    }
}

/// `a`, `a and b`, `a, b and c`.
fn list(items: &[&str]) -> String {
    join_with(items, "and")
}

/// `a`, `a or b`, `a, b or c`.
fn list_or(items: &[&str]) -> String {
    join_with(items, "or")
}

/// Items joined by commas, the last two by `word`.
fn join_with(items: &[&str], word: &str) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} {word} {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::ParamKind;
    use variance_core::results::ResultTab;

    fn methods(id: &str, options: &[(&str, &str)]) -> String {
        let mut p = ParamSet::new();
        for (k, v) in options {
            p.set_str(k, v);
        }
        methods_paragraph(id, &p, None, "0.3.0")
    }

    #[test]
    fn every_choice_of_every_analysis_gives_a_paragraph() {
        // Each option value of each analysis, alone and with every check box ticked: the
        // accessors assert that every key read exists, so a misspelt key fails here.
        for def in crate::registry() {
            let schema = def.schema();
            let mut all_ticked = def.default_params();
            for s in &schema {
                if matches!(s.kind, ParamKind::Bool(_)) {
                    all_ticked.set_bool(s.key, true);
                }
            }
            for base in [def.default_params(), all_ticked] {
                let text = methods_paragraph(def.id, &base, None, "0.3.0");
                assert!(text.contains("Variance v0.3.0"), "{}: {text}", def.id);
                for s in &schema {
                    if let ParamKind::Choice { options, .. } = s.kind {
                        for (value, _) in options {
                            let mut p = base.clone();
                            p.set_str(s.key, value);
                            let text = methods_paragraph(def.id, &p, None, "0.3.0");
                            let at = format!("{} {}={value}: {text}", def.id, s.key);
                            assert!(text.len() > 80, "{at}");
                            assert!(!text.contains("  ") && !text.contains(" ."), "{at}");
                            assert!(!text.contains(" ,") && !text.contains(".."), "{at}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn two_group_comparisons_follow_the_options() {
        let text = methods("ttest", &[]);
        assert!(text.contains("unpaired Student's t test (assuming equal SDs)"), "{text}");
        assert!(text.contains(variance_core::CONCEPT_DOI_URL), "{text}");
        assert!(text.contains("P values were two-tailed"), "{text}");
        assert!(text.contains("P < 0.05 was considered"), "{text}");
        assert!(text.contains("95% level"), "{text}");
        assert!(methods("ttest", &[("variances", "welch")]).contains("Welch's unpaired t test"));
        let paired = methods("ttest", &[("design", "paired")]);
        assert!(paired.contains("paired t test") && paired.contains("Cohen's dz"), "{paired}");
        let ratio = methods("ttest", &[("design", "paired"), ("distribution", "lognormal")]);
        assert!(ratio.contains("ratio paired t test"), "{ratio}");
        let wilcoxon = methods("ttest", &[("design", "paired"), ("distribution", "nonparametric")]);
        assert!(wilcoxon.contains("Wilcoxon matched-pairs signed-rank test"), "{wilcoxon}");
        assert!(wilcoxon.contains("Wilcoxon's method"), "{wilcoxon}");
        let mut mw = ParamSet::new();
        mw.set_str("distribution", "nonparametric");
        mw.set_bool("continuity", true);
        mw.set_str("tail", "less");
        let text = methods_paragraph("ttest", &mw, None, "0.3.0");
        assert!(text.contains("Mann–Whitney U test"), "{text}");
        assert!(text.contains("with a continuity correction"), "{text}");
        assert!(text.contains("one-tailed") && text.contains("smaller than the first"), "{text}");
        let ks = methods(
            "ttest",
            &[("distribution", "nonparametric"), ("nonparam", "ks"), ("tail", "greater")],
        );
        assert!(ks.contains("Kolmogorov–Smirnov") && ks.contains("two-tailed"), "{ks}");
        let mut alpha = ParamSet::new();
        alpha.set_f64("alpha", 0.01);
        alpha.set_f64("confidence", 99.0);
        let text = methods_paragraph("ttest", &alpha, None, "0.3.0");
        assert!(text.contains("P < 0.01") && text.contains("99% level"), "{text}");
    }

    #[test]
    fn the_results_refine_the_paragraph() {
        let mut tab = ResultTab::new("Results", vec!["Value".into()]);
        tab.row("P value method", vec![ResultValue::Text("Exact".into())]);
        let book = ResultBook { tabs: vec![tab], ..Default::default() };
        let mut p = ParamSet::new();
        p.set_str("distribution", "nonparametric");
        let text = methods_paragraph("ttest", &p, Some(&book), "0.3.0");
        assert!(text.contains("The P value was exact."), "{text}");

        let mut tab = ResultTab::new("ANOVA results", vec!["Value".into()]);
        tab.header("Mixed-effects model (REML)");
        let book = ResultBook { tabs: vec![tab], ..Default::default() };
        let mut p = ParamSet::new();
        p.set_str("design", "paired");
        let text = methods_paragraph("anova1", &p, Some(&book), "0.3.0");
        assert!(text.contains("mixed-effects model") && text.contains("compound symmetry"));
        let text = methods_paragraph("anova1", &p, None, "0.3.0");
        assert!(text.contains("Geisser–Greenhouse"), "{text}");

        let mut tab = ResultTab::new("Contingency results", vec!["Value".into()]);
        tab.header("Chi-square test");
        let book = ResultBook { tabs: vec![tab], ..Default::default() };
        let text = methods_paragraph("contingency", &ParamSet::new(), Some(&book), "0.3.0");
        assert!(text.contains("with the chi-square test."), "{text}");
        assert!(!text.contains("Fisher") && !text.contains("2 × 2 table,"), "{text}");
    }

    #[test]
    fn anova_comparisons_name_the_test_that_runs() {
        let text = methods("anova1", &[]);
        assert!(text.contains("ordinary one-way ANOVA"), "{text}");
        assert!(text.contains("Every pair of groups was compared with Tukey's"), "{text}");
        let control = methods("anova1", &[("comparisons", "control")]);
        assert!(control.contains("Dunnett's"), "{control}");
        let ranks = methods("anova1", &[("distribution", "nonparametric"), ("mc_test", "tukey")]);
        assert!(ranks.contains("Kruskal–Wallis") && ranks.contains("Bonferroni"), "{ranks}");
        let jt = methods(
            "anova1",
            &[
                ("distribution", "nonparametric"),
                ("nonparam", "jonckheere"),
                ("jt_alternative", "increasing"),
            ],
        );
        assert!(jt.contains("Jonckheere–Terpstra") && jt.contains("increasing trend"), "{jt}");
        let fdr = methods("anova1", &[("mc_test", "fdr_bh")]);
        assert!(fdr.contains("false discovery rate") && fdr.contains("Hochberg"), "{fdr}");
        let welch = methods("anova1", &[("sd", "unequal")]);
        assert!(welch.contains("Brown–Forsythe and Welch"), "{welch}");
        let two_way = methods("anova2", &[]);
        assert!(two_way.contains("ordinary two-way ANOVA"), "{two_way}");
        assert!(two_way.contains("including their interaction"), "{two_way}");
        assert!(two_way.contains("Šídák's"), "{two_way}");
        let named = methods("anova2", &[("row_name", "Time"), ("col_name", "Dose")]);
        assert!(named.contains("of Time and Dose"), "{named}");
        let three_way = methods("anova3", &[("comparisons", "all"), ("mc_test", "dunnett")]);
        assert!(three_way.contains("Šídák's"), "{three_way}");
    }

    #[test]
    fn row_by_row_tests_state_their_threshold() {
        let text = methods("multiple_t", &[]);
        assert!(text.contains("Welch's unpaired t test"), "{text}");
        assert!(text.contains("Q = 1%") && text.contains("Krieger"), "{text}");
        assert!(!text.contains("P < 0.05"), "{text}");
        let none = methods("multiple_t", &[("correction", "none")]);
        assert!(none.contains("not corrected") && none.contains("P ≤ 0.01"), "{none}");
    }

    #[test]
    fn other_analyses_follow_their_options() {
        let fisher = methods("contingency", &[]);
        assert!(fisher.contains("Fisher's exact test for 2 × 2 tables"), "{fisher}");
        assert!(methods("contingency", &[("test", "chi_yates")]).contains("Yates"));
        let normality = methods("normality", &[]);
        assert!(normality.contains("Shapiro–Wilk") && normality.contains("D'Agostino"));
        let mut few = ParamSet::new();
        for key in ["dagostino", "anderson", "ks"] {
            few.set_bool(key, false);
        }
        let text = methods_paragraph("normality", &few, None, "0.3.0");
        assert!(text.contains("the Shapiro–Wilk test.") && !text.contains("Anderson"), "{text}");
        let fit = methods("nonlin", &[("method", "robust"), ("outliers", "eliminate")]);
        assert!(fit.contains("Cauchy") && fit.contains("ROUT") && fit.contains("Agonist"), "{fit}");
        assert!(methods("one_sample", &[("test", "wilcoxon")]).contains("Wilcoxon signed-rank"));
        assert!(methods("multiple_linear", &[("method", "poisson")]).contains("Poisson"));
        let counts = methods("multiple_linear", &[("method", "negbin")]);
        assert!(counts.contains("negative binomial regression"), "{counts}");
        assert!(methods("multiple_logistic", &[]).contains("multiple logistic regression"));
        assert!(methods("nested_t", &[]).contains("nested t test"));
        assert!(methods("correlation", &[("method", "spearman")]).contains("Spearman"));
        assert!(methods("survival", &[]).contains("Kaplan–Meier"));
        assert!(methods("transform", &[]).contains("\"Transform\""));
        assert_eq!(list(&["a", "b", "c"]), "a, b and c");
        assert_eq!(list_or(&["a", "b"]), "a or b");
    }
}
