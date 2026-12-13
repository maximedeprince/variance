//! Sentences of the group comparisons (t tests, ANOVA, nested designs), of the proportions
//! (contingency tables, McNemar's test, agreement, ROC curves) and of the survival curves.

use super::{Writer, adjustment_phrase, comparisons_sentence, list};
use variance_core::format::format_general;

impl Writer<'_> {
    // ------------------------------------------------------------------ two groups
    /// Two-group comparisons: t tests, rank tests, equivalence and effect size.
    pub(super) fn two_groups(&self) -> Vec<String> {
        let paired = self.str("design") == "paired";
        let dist = self.str("distribution");
        let mut s = Vec::new();
        if dist == "nonparametric" {
            s.extend(self.rank_tests(paired));
        } else {
            s.push(self.t_test(paired, dist == "lognormal"));
            if dist == "normal" {
                s.push(
                    if paired {
                        "Effect sizes were reported as Cohen's dz and Hedges' gz."
                    } else {
                        "Effect sizes were reported as Cohen's d and Hedges' g."
                    }
                    .into(),
                );
                if self.positive("equivalence") {
                    s.push(format!(
                        "Equivalence was tested with two one-sided tests (TOST) and equivalence \
                         margins of ±{}.",
                        self.number("equivalence")
                    ));
                }
            }
        }
        let ks = dist == "nonparametric" && !paired && self.str("nonparam") == "ks";
        s.push(if ks {
            // The Kolmogorov-Smirnov test is two-sided whatever the option.
            "P values were two-tailed.".into()
        } else {
            self.tails(
                "the second group is greater than the first",
                "the second group is smaller than the first",
            )
        });
        s
    }

    /// Sentence of a paired, unpaired or Welch t test, on logarithms for lognormal data.
    fn t_test(&self, paired: bool, lognormal: bool) -> String {
        if paired {
            return if lognormal {
                "The two paired groups were compared with a ratio paired t test (a paired t test \
                 on the logarithms of the values), reported as the geometric mean of the ratios."
                    .into()
            } else {
                "The two paired groups were compared with a paired t test.".into()
            };
        }
        let test = if self.str("variances") == "welch" {
            "Welch's unpaired t test (not assuming equal SDs)"
        } else {
            "an unpaired Student's t test (assuming equal SDs)"
        };
        if lognormal {
            format!(
                "The two groups were compared with {test} on the logarithms of the values, \
                 reported as the ratio of the geometric means."
            )
        } else {
            format!("The two groups were compared with {test}.")
        }
    }

    /// Sentences of the Wilcoxon signed-rank, Mann-Whitney or Kolmogorov-Smirnov test.
    fn rank_tests(&self, paired: bool) -> Vec<String> {
        let method = self.result_text("P value method");
        if paired {
            let pratt = self.flag("pratt");
            let zeros = if pratt {
                "zero differences were ranked, then dropped (Pratt's method)"
            } else {
                "pairs with a zero difference were excluded (Wilcoxon's method)"
            };
            let p = match method {
                Some("Exact") => "The P value was exact.".to_string(),
                Some(_) => {
                    "The P value came from the normal approximation, corrected for ties.".into()
                }
                None if pratt => "P values were exact for at most 50 differences without ties \
                                  or zeros, and otherwise came from the normal approximation, \
                                  corrected for ties and zeros."
                    .into(),
                None => "P values were exact for at most 50 nonzero differences without ties, \
                         and otherwise came from the normal approximation, corrected for ties."
                    .into(),
            };
            return vec![
                format!(
                    "The two paired groups were compared with the Wilcoxon matched-pairs \
                     signed-rank test; {zeros}."
                ),
                p,
            ];
        }
        if self.str("nonparam") == "ks" {
            return vec![
                "The distributions of the two groups were compared with the two-sample \
                 Kolmogorov–Smirnov test."
                    .into(),
            ];
        }
        let cc = if self.flag("continuity") { " with a continuity correction" } else { "" };
        let p = match method {
            Some("Exact") => "The P value was exact.".to_string(),
            Some(_) => {
                format!("The P value came from the normal approximation{cc}, corrected for ties.")
            }
            None => format!(
                "P values were exact when both groups had at most 50 values and no ties, and \
                 otherwise came from the normal approximation{cc}, corrected for ties."
            ),
        };
        vec!["The two groups were compared with the Mann–Whitney U test.".into(), p]
    }

    /// One-sample t test (on logarithms for the ratio test) or Wilcoxon signed-rank test.
    pub(super) fn one_sample(&self) -> Vec<String> {
        let mu = self.number("mu");
        let (test, statistic) = match self.str("test") {
            "wilcoxon" => {
                let ties = if self.flag("pratt") {
                    "values equal to it were ranked, then dropped (Pratt's method)"
                } else {
                    "values equal to it were excluded"
                };
                (
                    format!(
                        "Each column was compared with a hypothetical median of {mu} using the \
                         Wilcoxon signed-rank test; {ties}. P values were exact for at most 50 \
                         values without ties, and otherwise came from the normal approximation, \
                         corrected for ties."
                    ),
                    "the median",
                )
            }
            "ratio" => (
                format!(
                    "Each column was compared with a hypothetical value of {mu} using a \
                     one-sample t test on the logarithms of the values, reported as the ratio of \
                     the geometric mean to {mu}."
                ),
                "the geometric mean",
            ),
            _ => (
                format!(
                    "Each column was compared with a hypothetical value of {mu} using a \
                     one-sample t test."
                ),
                "the mean",
            ),
        };
        vec![
            test,
            self.tails(
                &format!("{statistic} is greater than {mu}"),
                &format!("{statistic} is smaller than {mu}"),
            ),
        ]
    }

    /// Equivalence (two one-sided t tests) or non-inferiority (one-sided t test).
    pub(super) fn equivalence(&self) -> Vec<String> {
        let ratio = self.str("scale") == "ratio";
        let (effect, lower, upper) = if ratio {
            ("the ratio of the geometric means", "ratio_lower", "ratio_upper")
        } else {
            ("the difference between the means", "lower", "upper")
        };
        let test = match self.str("design") {
            "paired" => "paired t tests",
            "one_sample" => "one-sample t tests",
            _ if self.str("variances") == "equal" => "unpaired t tests (assuming equal SDs)",
            _ => "Welch's t tests (not assuming equal SDs)",
        };
        let logs = if ratio { " on the logarithms of the values" } else { "" };
        let reference = if self.str("design") == "one_sample" {
            format!("the reference value {}", self.number("mu"))
        } else {
            "the reference group".into()
        };
        let first = match self.str("goal") {
            "equivalence" => format!(
                "Equivalence to {reference} was tested with two one-sided tests (TOST; \
                 Schuirmann, 1987), {test}{logs}, with margins of {} and {} for {effect}.",
                self.number(lower),
                self.number(upper)
            ),
            goal => {
                let (better, margin) =
                    if goal == "higher" { ("higher", lower) } else { ("lower", upper) };
                format!(
                    "Non-inferiority to {reference} was tested with one-sided {test}{logs}, with \
                     a margin of {} for {effect} ({better} values being better).",
                    self.number(margin)
                )
            }
        };
        let level =
            format_general(((1.0 - 2.0 * self.params.f64("alpha", 0.05)) * 1e4).round() / 1e2);
        vec![
            first,
            format!(
                "Each one-sided test was performed at the level {}, which amounts to comparing the \
                 {level}% confidence interval with the margins.",
                self.number("alpha")
            ),
        ]
    }

    // ------------------------------------------------------------------ ANOVA
    /// One-way ANOVA (ordinary, Brown-Forsythe and Welch, repeated measures, mixed model) or
    /// its rank versions, with the comparisons that follow.
    pub(super) fn one_way(&self) -> Vec<String> {
        let paired = self.str("design") == "paired";
        if self.str("distribution") == "nonparametric" {
            return self.one_way_ranks(paired);
        }
        let logs = if self.str("distribution") == "lognormal" {
            " on the logarithms of the values"
        } else {
            ""
        };
        let forced = self.str("rm_method") == "mixed" || self.str("covariance") != "cs";
        let mut s = vec![if paired && self.mixed_model_used(forced) {
            format!(
                "The repeated measures (one subject per row) were analyzed{logs} with a \
                 mixed-effects model fitted by restricted maximum likelihood (REML), using {}.",
                covariance_phrase(self.str("covariance"))
            )
        } else if paired {
            let sphericity = if self.str("sphericity") == "gg" {
                "with the Geisser–Greenhouse correction for lack of sphericity"
            } else {
                "assuming sphericity"
            };
            format!(
                "The repeated measures (one subject per row) were compared{logs} with a \
                 repeated-measures one-way ANOVA, {sphericity}."
            )
        } else if self.str("sd") == "unequal" {
            format!(
                "The groups were compared{logs} with the Brown–Forsythe and Welch one-way ANOVA \
                 tests, which do not assume equal SDs."
            )
        } else {
            format!("The groups were compared{logs} with an ordinary one-way ANOVA.")
        }];
        match self.str("comparisons") {
            "none" => {}
            // The test for trend follows the ordinary ANOVA only.
            "trend" => {
                if !paired {
                    s.push(
                        "A test for linear trend across the groups, in column order, followed."
                            .into(),
                    );
                }
            }
            which => {
                let control = which == "control";
                // Tukey's test, asked for comparisons with a control, gives Dunnett's.
                let test = match self.str("mc_test") {
                    "tukey" if control => "dunnett",
                    t => t,
                };
                let scope = if control {
                    "Each group was compared with the control group"
                } else {
                    "Every pair of groups was compared"
                };
                s.push(comparisons_sentence(scope, test));
            }
        }
        s
    }

    /// Kruskal-Wallis, Jonckheere-Terpstra or Friedman test, with Dunn's comparisons.
    fn one_way_ranks(&self, paired: bool) -> Vec<String> {
        let jt = !paired && self.str("nonparam") == "jonckheere";
        let mut s = vec![if paired {
            "The repeated measures (one subject per row) were compared with the Friedman test."
                .to_string()
        } else if jt {
            let alt = match self.str("jt_alternative") {
                "increasing" => "an increasing trend",
                "decreasing" => "a decreasing trend",
                _ => "a monotone trend (two-sided)",
            };
            let p_desc = match self.result_text("P value method") {
                Some("Exact") => " The P value was exact (Harding convolution).",
                Some(_) => " The P value used the tie-corrected normal approximation.",
                None => "",
            };
            format!(
                "An ordered trend across the groups (in column order) was tested with the \
                 Jonckheere–Terpstra test for {alt}.{p_desc}"
            )
        } else {
            "The groups were compared with the Kruskal–Wallis test.".to_string()
        }];
        let which = self.str("comparisons");
        if matches!(which, "all" | "control") {
            let scope = if which == "control" {
                "each group with the control group"
            } else {
                "every pair of groups"
            };
            // Dunn's z tests take the corrections that apply to P values; the other tests give
            // Dunn's usual Bonferroni correction.
            let adjustment = match self.str("mc_test") {
                "fisher" => "without correction for multiple comparisons".to_string(),
                key @ ("sidak" | "holm_sidak" | "hochberg" | "fdr_bky" | "fdr_bh" | "fdr_by") => {
                    format!("with P values adjusted by {}", adjustment_phrase(key))
                }
                _ => format!("with P values adjusted by {}", adjustment_phrase("bonferroni")),
            };
            s.push(format!("Dunn's test compared {scope}, {adjustment}."));
        }
        s
    }

    /// Two-way ANOVA: ordinary, repeated measures or mixed model, with its comparisons.
    pub(super) fn two_way(&self) -> Vec<String> {
        let rows = self.name_or("row_name", "the row factor");
        let cols = self.name_or("col_name", "the column factor");
        let model = if self.flag("interaction") {
            ", including their interaction"
        } else {
            ", without interaction (main effects only)"
        };
        let rm = self.str("rm");
        let forced =
            (rm == "rows" && self.str("covariance") != "cs") || self.str("rm_method") == "mixed";
        let design = if rm == "both" {
            "repeated measures on both factors".to_string()
        } else {
            format!("repeated measures on {rows}")
        };
        let effects = format!("The effects of {rows} and {cols} were analyzed with");
        let mut s = vec![if rm == "none" {
            format!("{effects} an ordinary two-way ANOVA (type III sums of squares){model}.")
        } else if self.mixed_model_used(forced) {
            let covariance = if rm == "rows" {
                format!(" and {}", covariance_phrase(self.str("covariance")))
            } else {
                String::new()
            };
            format!(
                "{effects} a mixed-effects model fitted by restricted maximum likelihood (REML), \
                 with {design}{covariance}{model}."
            )
        } else {
            format!("{effects} a two-way ANOVA with {design}{model}.")
        }];
        let which = self.str("comparisons");
        let scope = match which {
            "within_rows" => {
                format!("The levels of {cols} were compared pairwise within each level of {rows}")
            }
            "within_cols" => {
                format!("The levels of {rows} were compared pairwise within each level of {cols}")
            }
            "main_cols" => format!("The means of the levels of {cols} were compared pairwise"),
            "main_rows" => format!("The means of the levels of {rows} were compared pairwise"),
            _ => return s,
        };
        let family =
            if self.str("family") == "all" && matches!(which, "within_rows" | "within_cols") {
                " (all comparisons forming a single family)"
            } else {
                ""
            };
        s.push(comparisons_sentence(&format!("{scope}{family}"), self.str("mc_test")));
        s
    }

    /// Three-way ANOVA: ordinary, or a mixed-effects model with repeated measures.
    pub(super) fn three_way(&self) -> Vec<String> {
        let a = self.name_or("a_name", "factor A (rows)");
        let b = self.name_or("b_name", "factor B");
        let c = self.name_or("c_name", "factor C");
        let model = if self.flag("interaction") {
            ", including all their interactions"
        } else {
            ", without interactions (main effects only)"
        };
        let repeated: Vec<&str> =
            [("rm_a", a.as_str()), ("rm_b", b.as_str()), ("rm_c", c.as_str())]
                .into_iter()
                .filter(|(key, _)| self.flag(key))
                .map(|(_, name)| name)
                .collect();
        let effects = format!("The effects of {a}, {b} and {c} were analyzed with");
        let mut s = vec![if repeated.is_empty() {
            format!("{effects} an ordinary three-way ANOVA (type III sums of squares){model}.")
        } else {
            let subject = self.name_or("subject_name", "subject");
            format!(
                "{effects} a mixed-effects model fitted by restricted maximum likelihood (REML), \
                 with a random effect of the {subject} for the repeated measures on {}{model}.",
                list(&repeated)
            )
        }];
        let scheme = self.str("comparisons");
        let scope = match scheme {
            "all" => "Every pair of cells was compared".to_string(),
            "control" => {
                "Each cell was compared with the control cell (first row, first data set)".into()
            }
            "one_factor" => "Every pair of cells differing in a single factor was compared".into(),
            "below" => "Each cell of the first row was compared with the cell below it".into(),
            "rows" => format!("The means of the levels of {a} were compared pairwise"),
            "rows_control" => format!(
                "Each level of {a} was compared with the control level (row {})",
                self.number("control_row")
            ),
            _ => return s,
        };
        // Dunnett's test only applies to comparisons with a control; Šídák's test replaces it.
        let test = match self.str("mc_test") {
            "dunnett" if !matches!(scheme, "control" | "rows_control") => "sidak",
            t => t,
        };
        s.push(comparisons_sentence(&scope, test));
        s
    }

    /// One t test (or Mann-Whitney test) per row, corrected for multiple comparisons.
    pub(super) fn row_by_row(&self) -> Vec<String> {
        let test = if self.str("design") == "paired" {
            "a paired t test"
        } else {
            match self.str("test") {
                "pooled" => "an unpaired t test using an SD pooled over all rows",
                "student" => "an unpaired t test assuming equal SDs in the two groups",
                "mann_whitney" => "a Mann–Whitney test",
                _ => "Welch's unpaired t test (separate variances in each row)",
            }
        };
        // The option is the false discovery rate Q, or the significance level, in percent.
        let correction = match self.str("correction") {
            key @ ("fdr_bky" | "fdr_bh" | "fdr_by") => format!(
                "The false discovery rate was controlled at Q = {}% with {}; rows with q ≤ Q \
                 were reported as discoveries.",
                self.number("q"),
                adjustment_phrase(key)
            ),
            "none" => format!(
                "P values were not corrected for multiple comparisons; P ≤ {} was considered \
                 significant.",
                self.fraction("q")
            ),
            key => format!(
                "P values were adjusted for multiple comparisons with {}, and adjusted P ≤ {} was \
                 considered significant.",
                adjustment_phrase(key),
                self.fraction("q")
            ),
        };
        vec![
            format!(
                "Each row was analyzed separately, comparing the two data sets with {test}. \
                 P values were two-tailed."
            ),
            correction,
        ]
    }

    /// Nested t test or nested one-way ANOVA: mixed model, pooled replicates or unit means.
    pub(super) fn nested(&self) -> Vec<String> {
        // The test follows the number of groups in the results, the analysis without them.
        let t_test = if self.book.is_some() {
            self.result_has("Nested t test") || self.result_has("Unpaired t test")
        } else {
            self.def.id == "nested_t"
        };
        let (test, statistic) = if t_test {
            ("nested t test", "a t test")
        } else {
            ("nested one-way ANOVA", "an F test")
        };
        let mode = self.str("zero_variance");
        let pooled = self.result_has("The variance between subcolumns is zero");
        let reml = if self.book.is_some() {
            self.result_has("Nested t test (mixed")
                || self.result_has("Nested one-way ANOVA (mixed")
        } else {
            mode != "nobound"
        };
        let mut s = Vec::new();
        if reml || pooled {
            s.push(format!(
                "The groups were compared with a {test}: a mixed-effects model fitted by \
                 restricted maximum likelihood (REML), with the group as a fixed effect and the \
                 experimental unit (subcolumn) as a random effect; the group effect was tested by \
                 {statistic} with as many degrees of freedom as units minus groups."
            ));
            if pooled {
                s.push(
                    "As the variance between units was estimated as zero, the random term was \
                     removed and the pooled replicates were compared with an ordinary test."
                        .into(),
                );
            } else if mode == "remove" && self.book.is_none() {
                s.push(
                    "Had the variance between units been estimated as zero, the random term \
                     would have been removed and the pooled replicates compared."
                        .into(),
                );
            }
        } else {
            s.push(format!(
                "The groups were compared with a {test} on the mean of each experimental unit \
                 (subcolumn), the variance between units being estimated without bounds."
            ));
        }
        if t_test {
            // The Wald test of the mixed model is two-tailed.
            s.push(if reml && !pooled {
                "P values were two-tailed.".into()
            } else {
                self.tails(
                    "the second group is greater than the first",
                    "the second group is smaller than the first",
                )
            });
        } else if self.result_tab("Multiple comparisons") {
            // Comparisons with a control use the first group.
            let scope = if self.str("comparisons") == "control" {
                "Each group was compared with the first group"
            } else {
                "Every pair of groups was compared"
            };
            s.push(comparisons_sentence(scope, self.str("mc_test")));
        }
        s
    }

    // ------------------------------------------------------------------ proportions
    /// Contingency table: Fisher's exact test, chi-square tests, effect sizes.
    pub(super) fn contingency(&self) -> Vec<String> {
        let ran = if self.result_has("Fisher's exact test") {
            "fisher"
        } else if self.result_has("Chi-square with Yates") {
            "chi_yates"
        } else if self.result_has("Chi-square test for trend") {
            "trend"
        } else if self.result_has("Chi-square test") {
            "chi"
        } else {
            self.str("test")
        };
        let is_rc_fisher = ran == "fisher" && self.result_has("Calculation");
        let is_mc_fisher = is_rc_fisher && self.result_has("Simulated tables");
        let association = "The association between the rows and the columns was tested with";
        let mut s = vec![match ran {
            "fisher" if is_mc_fisher => format!(
                "{association} Fisher's exact test for R × C tables; because exact enumeration \
                 exceeded the work limit, the P value was estimated by Monte Carlo simulation \
                 (Patefield's algorithm, 20,000 tables, fixed seed)."
            ),
            "fisher" if is_rc_fisher => format!(
                "{association} Fisher's exact test for R × C tables (Freeman–Halton exact \
                 enumeration)."
            ),
            "fisher" => format!("{association} Fisher's exact test."),
            "chi_yates" => {
                format!("{association} the chi-square test with Yates' continuity correction.")
            }
            "chi" => format!("{association} the chi-square test."),
            "trend" => {
                "A trend across the rows was tested with the chi-square test for trend.".into()
            }
            _ => format!(
                "{association} Fisher's exact test for 2 × 2 tables and the chi-square test for \
                 larger tables."
            ),
        }];
        if matches!(ran, "fisher" | "auto") {
            s.push(
                if is_rc_fisher || self.str("tail") == "two" {
                    "Fisher's test was two-sided."
                } else {
                    "Fisher's test was one-sided."
                }
                .into(),
            );
        }
        if self.shows_tab("Effect size", true) {
            let effect = match self.str("effect") {
                "or" => "the odds ratio was",
                "diag" => {
                    "the sensitivity, specificity, predictive values and likelihood ratio were"
                }
                _ => {
                    "the relative risk, the difference between the proportions and the number \
                     needed to treat were"
                }
            };
            let proportions = match self.str("ci_method") {
                "exact" => "the Clopper–Pearson exact method",
                "wald" => "the Wald method",
                _ => "the Wilson score method",
            };
            s.push(format!(
                "For a 2 × 2 table, {effect} reported; confidence intervals of proportions used \
                 {proportions}."
            ));
        }
        s
    }

    /// McNemar's test of paired proportions.
    pub(super) fn mcnemar(&self) -> String {
        let test = if self.str("test") == "exact" {
            "McNemar's test, using the exact two-sided binomial test on the discordant pairs"
        } else if self.flag("continuity") {
            "McNemar's chi-square test with Edwards' continuity correction"
        } else {
            "McNemar's chi-square test without continuity correction"
        };
        format!("The paired proportions were compared with {test}.")
    }

    /// Cochran's Q test of repeated binary responses across matched conditions.
    pub(super) fn cochran_q(&self) -> Vec<String> {
        let mut s = vec![
            "Repeated binary responses across matched conditions were compared with Cochran's Q \
             test (asymptotic chi-square distribution), reporting per-condition Wilson score \
             confidence intervals."
                .into(),
        ];
        if self.flag("pairwise") {
            let pw = match self.str("pairwise_test") {
                "chi_cc" => "McNemar's continuity-corrected chi-square test",
                "chi" => "McNemar's uncorrected chi-square test",
                _ => "the exact two-sided binomial McNemar test on the discordant pairs",
            };
            let adj = match self.str("correction") {
                "bonferroni" => ", adjusted with the Bonferroni correction",
                "holm_sidak" => ", adjusted with the Holm–Šídák correction",
                "fdr_bh" => ", adjusted for the false discovery rate (Benjamini–Hochberg)",
                "none" => " without adjustment for multiple comparisons",
                _ => ", adjusted with the Holm–Bonferroni correction",
            };
            s.push(format!("Pairwise differences between conditions were tested with {pw}{adj}."));
        }
        s
    }

    /// Cochran–Mantel–Haenszel test on stratified 2×2 tables with Breslow–Day homogeneity test.
    pub(super) fn cmh(&self) -> Vec<String> {
        let cc = if self.flag("continuity") {
            "with continuity correction"
        } else {
            "without continuity correction"
        };
        let bd = if self.flag("tarone") {
            "the Breslow–Day test with Tarone's adjustment"
        } else {
            "the Breslow–Day test"
        };
        vec![
            format!(
                "Conditional association across stratified 2 × 2 tables was tested with the \
                 Cochran–Mantel–Haenszel chi-square test ({cc}), estimating the Mantel–Haenszel \
                 common odds ratio with its Robins–Breslow–Greenland confidence interval."
            ),
            format!("Homogeneity of the odds ratios across strata was assessed with {bd}."),
        ]
    }

    /// Cohen's kappa.
    pub(super) fn kappa(&self) -> String {
        let which = match self.str("weights") {
            "linear" => "a weighted kappa with linear weights (Cicchetti and Allison, 1971)",
            "quadratic" => "a weighted kappa with quadratic weights (Fleiss and Cohen, 1973)",
            _ => "Cohen's kappa",
        };
        format!(
            "Agreement between the two raters beyond chance was measured with {which}, with \
             the large-sample standard errors of Fleiss, Cohen and Everitt (1969) for its \
             confidence interval and for the z test of kappa = 0."
        )
    }

    /// Fleiss' kappa.
    pub(super) fn fleiss_kappa() -> String {
        "Agreement between the raters beyond chance was measured with Fleiss' kappa (Fleiss, \
         1971), overall and for each category, using the subjects rated by every rater. Its \
         standard error under the hypothesis of no agreement beyond chance (Fleiss, Nee and \
         Landis, 1979) gave the z tests and the confidence interval of kappa."
            .into()
    }

    /// Intraclass correlation.
    pub(super) fn icc(&self) -> String {
        let oneway = self.str("model") == "oneway";
        let average = self.str("unit") == "average";
        let agreement = oneway || self.str("type") != "consistency";
        let form = match (oneway, agreement, average) {
            (true, _, false) => "ICC(1)",
            (true, _, true) => "ICC(k)",
            (false, true, false) => "ICC(A,1)",
            (false, true, true) => "ICC(A,k)",
            (false, false, false) => "ICC(C,1)",
            (false, false, true) => "ICC(C,k)",
        };
        let model = match self.str("model") {
            "oneway" => "one-way random effects",
            "twoway_mixed" => "two-way mixed effects",
            _ => "two-way random effects",
        };
        let kind = if agreement { "absolute agreement" } else { "consistency" };
        let unit = if average { "mean of the raters" } else { "single rater" };
        let anova = if oneway {
            "a one-way analysis of variance"
        } else {
            "a two-way analysis of variance without interaction"
        };
        let sb = if average && agreement && !oneway {
            " The interval of the mean of the raters is the Spearman-Brown transform of the \
             interval of a single rater (Shrout and Fleiss, 1979)."
        } else {
            ""
        };
        format!(
            "Reliability was measured with the intraclass correlation coefficient {form} of \
             McGraw and Wong (1996) ({model}, {kind}, {unit}), computed by {anova} of the \
             subjects rated by every rater. Its confidence interval and the F test of ICC = \
             {r0} (one-tailed) follow McGraw and Wong (1996).{sb}",
            r0 = self.number("r0")
        )
    }

    /// Lin's concordance correlation coefficient.
    pub(super) fn ccc() -> String {
        "Agreement between the two measurement methods was summarized with Lin's concordance \
         correlation coefficient (ρc = r × Cb; Lin, 1989; erratum 2000), separating precision \
         (Pearson's correlation r) from accuracy (bias correction factor Cb, scale and location \
         shifts), with its confidence interval computed via the Fisher z-transformation."
            .into()
    }

    /// Cronbach's alpha and McDonald's omega internal consistency.
    pub(super) fn cronbach(&self) -> String {
        let rev = if self.str("reverse") == "auto" {
            ", after automatically reversing items negatively loaded on the first principal \
             component"
        } else {
            ""
        };
        format!(
            "Internal consistency was assessed on complete respondents{rev} with raw and \
             standardized Cronbach's alpha (exact Feldt confidence interval), corrected \
             item-total correlations, alpha-if-item-dropped, and McDonald's omega total from a \
             one-factor maximum-likelihood factor model."
        )
    }

    /// Analysis of covariance, with the comparisons of the adjusted means.
    pub(super) fn covariance_analysis(&self) -> Vec<String> {
        let at = if self.str("at") == "custom" {
            format!("at X = {}", self.number("at_value"))
        } else {
            "at the overall mean of the covariate".to_string()
        };
        let mut s = vec![
            format!(
                "The groups were compared with an analysis of covariance (ANCOVA), adjusting for \
                 the covariate (X){}.",
                self.replicates()
            ),
            format!(
                "The model assumes parallel lines, which was checked by testing the equality of \
                 the slopes; adjusted means were computed {at}."
            ),
        ];
        let which = self.str("comparisons");
        if which != "none" {
            let control = which == "control";
            // Tukey's test, asked for comparisons with a control, gives Šídák's.
            let test = match self.str("mc_test") {
                "tukey" if control => "sidak",
                t => t,
            };
            let scope = if control {
                "Each adjusted mean was compared with that of the control group"
            } else {
                "Every pair of adjusted means was compared"
            };
            s.push(comparisons_sentence(scope, test));
        }
        s
    }

    /// Bland-Altman analysis of agreement.
    pub(super) fn bland_altman(&self) -> String {
        let measure = match self.str("calc") {
            "diff_ba" => "the difference B − A",
            "ratio" => "the ratio A / B",
            "percent" => "the percentage difference 100 × (A − B) / mean",
            _ => "the difference A − B",
        };
        format!(
            "Agreement between the two methods was assessed with a Bland–Altman analysis of \
             {measure} against the mean of the two measurements, reporting the bias and the {}% \
             limits of agreement.",
            self.number("limits")
        )
    }

    /// ROC curve.
    pub(super) fn roc(&self) -> String {
        let direction = if self.str("direction") == "lower" { "lower" } else { "higher" };
        let area = if self.str("auc_ci") == "wald" {
            "a Wald confidence interval (area ± z·SE)"
        } else {
            "a score-type confidence interval (Newcombe)"
        };
        let proportions = if self.str("ci_method") == "exact" {
            "the Clopper–Pearson exact method"
        } else {
            "the Wilson score method"
        };
        format!(
            "Diagnostic performance was assessed with a receiver operating characteristic (ROC) \
             curve, {direction} values indicating the patients, reporting the area under the \
             curve (AUC) with {area}; confidence intervals of sensitivity and specificity used \
             {proportions}."
        )
    }

    /// Comparison of two or more ROC curves with DeLong's test.
    pub(super) fn roc_compare(&self) -> Vec<String> {
        let paired = self.str("design") != "unpaired";
        let direction = match self.str("direction") {
            "lower" => "lower values indicating patients",
            "auto" => "the direction chosen automatically per curve (AUC ≥ 0.5)",
            _ => "higher values indicating patients",
        };
        let first = if paired {
            format!(
                "Receiver operating characteristic (ROC) curves measured on the same subjects \
                 were compared with DeLong's nonparametric test for correlated curves \
                 ({direction}), excluding subjects with any missing marker."
            )
        } else {
            format!(
                "Independent receiver operating characteristic (ROC) curves were compared with \
                 DeLong's variance estimator and Student's t test with Welch–Satterthwaite \
                 degrees of freedom ({direction})."
            )
        };
        let mut s = vec![first];
        if self.shows_tab("Global test", true) {
            let adj = match self.str("correction") {
                "none" => "without correction for multiple comparisons".to_string(),
                key => format!("with P values adjusted by {}", adjustment_phrase(key)),
            };
            s.push(format!(
                "With three or more curves, an omnibus DeLong chi-square test of equal AUCs \
                 accompanied pairwise comparisons, {adj}."
            ));
        }
        s
    }

    // ------------------------------------------------------------------ survival
    /// Kaplan-Meier survival curves and their comparison.
    pub(super) fn survival(&self) -> Vec<String> {
        let mut s = vec![
            "Survival was estimated with the Kaplan–Meier method, with Greenwood standard errors \
             and confidence intervals computed on the log(−log) scale."
                .to_string(),
        ];
        let trend = if self.book.is_none() {
            " and, for three groups or more, the log-rank test for trend"
        } else if self.result_has("Log-rank test for trend") {
            " and the log-rank test for trend"
        } else {
            ""
        };
        s.push(format!(
            "Survival curves were compared with the log-rank (Mantel–Cox) test, the \
             Gehan–Breslow–Wilcoxon test{trend}."
        ));
        if self.shows_tab("Hazard ratio", true) {
            s.push(
                "Hazard ratios between two groups were computed by the Mantel–Haenszel and \
                 log-rank methods."
                    .into(),
            );
        }
        if self.flag("pairwise") {
            let adjustment = match self.str("correction") {
                "none" => "without correction for multiple comparisons".to_string(),
                key => format!("with P values adjusted by {}", adjustment_phrase(key)),
            };
            s.push(format!(
                "With three groups or more, every pair of curves was compared with a log-rank \
                 test, {adjustment}."
            ));
        }
        s
    }
}

/// The covariance structure of a mixed-effects model, by key.
fn covariance_phrase(key: &str) -> &'static str {
    match key {
        "random_slope" => "a correlated random intercept and slope per subject",
        "random_slope_diag" => "an uncorrelated random intercept and slope per subject",
        "ar1" => "a first-order autoregressive (AR(1)) covariance structure",
        "diag" => "a diagonal covariance structure (heterogeneous variances)",
        "unstructured" => "an unstructured covariance matrix",
        _ => "compound symmetry (a random intercept per subject)",
    }
}
