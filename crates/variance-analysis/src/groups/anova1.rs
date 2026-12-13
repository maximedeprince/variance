//! One-way ANOVA (ordinary, Welch, Brown-Forsythe, repeated measures, mixed model) and its
//! nonparametric versions (Kruskal-Wallis, Friedman), with the tests that follow.

use super::{
    covariance_param, descriptive_tab, f_cells, f_rows, mc_params, mc_tab, mc_test, residuals_tab,
    rm_method_param,
};
use crate::build::{ci_label, int, num, p, significant, stars, txt};
use crate::input::{Group, complete_rows, groups, need_groups};
use crate::spec::{ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::params::ParamSet;
use variance_core::results::{
    OutputTable, PlotComparison, ResultBook, ResultTab, ResultValue, RowStyle,
};
use variance_stats::Interval;
use variance_stats::Tail;
use variance_stats::anova::{self};
use variance_stats::descriptive::{SummaryData, mean, sd};
use variance_stats::multcomp::{self, GroupStats, McTest};
use variance_stats::nonparam::{
    KSampleRankTest, dunn, friedman, jonckheere_terpstra, kruskal_wallis,
};
use variance_stats::padjust::{PAdjust, adjust};

/// Narrative of a one-way ANOVA (or of its nonparametric counterpart), from its results tab.
fn anova1_story(tab: Option<&ResultTab>, params: &ParamSet, groups: usize) -> Option<ResultTab> {
    use crate::narrative::{Narrative, number_in, p_in, percent};
    let tab = tab?;
    let mut n = Narrative::new(params);
    let digits = crate::spec::read_output(params).0;
    let test = tab
        .rows
        .iter()
        .take_while(|r| r.label != "P value")
        .filter(|r| r.style == RowStyle::Header)
        .last()
        .map_or("ANOVA", |r| r.label.as_str());
    let test = match test {
        "ANOVA summary" => "one-way ANOVA",
        "Repeated measures ANOVA" => "repeated measures one-way ANOVA",
        "Mixed-effects model (REML)" => "mixed-effects model",
        t => t,
    };
    let pv = p_in(tab, None, "P value", 0)?;
    if test.contains("Jonckheere") {
        n.question(format!(
            "Is there a monotone trend across the {groups} ordered groups? ({test})"
        ));
        n.test(
            pv,
            "there were no ordered trend across the groups",
            "a trend this strong (or stronger)",
            "The ordered trend is",
        );
        return n.finish();
    }
    let ranks = test.contains("Kruskal") || test.contains("Friedman");
    n.question(format!("Do the {groups} groups differ? ({test})"));
    if let Some(r2) = number_in(tab, "R squared") {
        n.say(format!(
            "The differences between the groups account for {} of the total variance (R squared = {}).",
            percent(r2),
            variance_core::format::format_sig(r2, digits)
        ));
    }
    let null = if ranks {
        "all the groups came from populations with the same distribution"
    } else {
        "all the groups had the same population mean"
    };
    n.test(pv, null, "differences this large (or larger)", "The differences are");
    if let Some(pm) = p_in(tab, Some("Effectiveness of the matching"), "P value", 0) {
        n.matching(pm);
    }
    n.finish()
}

// ------------------------------------------------------------------ one-way ANOVA
/// The options of the analysis *One-Way ANOVA*.
pub(super) fn anova1_params() -> Vec<ParamSpec> {
    let mut v = vec![
        ParamSpec::new(
            "design",
            "Experimental design",
            "Experimental Design",
            ParamKind::Choice {
                default: "unpaired",
                options: &[
                    ("unpaired", "No pairing (independent groups)"),
                    ("paired", "Paired or repeated measures (one subject per row)"),
                ],
            },
        ),
        ParamSpec::new(
            "distribution",
            "Distribution of the residuals",
            "Experimental Design",
            ParamKind::Choice {
                default: "normal",
                options: &[
                    ("normal", "Gaussian: ANOVA"),
                    ("lognormal", "Lognormal: ANOVA on logarithms"),
                    (
                        "nonparametric",
                        "Not Gaussian: nonparametric test (Kruskal-Wallis / Friedman)",
                    ),
                ],
            },
        ),
        ParamSpec::new(
            "nonparam",
            "Independent nonparametric test",
            "Experimental Design",
            ParamKind::Choice {
                default: "kruskal",
                options: &[
                    ("kruskal", "Kruskal-Wallis test (any difference)"),
                    ("jonckheere", "Jonckheere-Terpstra test (ordered trend across columns)"),
                ],
            },
        )
        .disabled_when(&[("design", &["paired"]), ("distribution", &["normal", "lognormal"])]),
        ParamSpec::new(
            "jt_alternative",
            "Jonckheere-Terpstra alternative",
            "Experimental Design",
            ParamKind::Choice {
                default: "two",
                options: &[
                    ("two", "Two-sided (increasing or decreasing trend)"),
                    ("increasing", "Increasing trend across columns"),
                    ("decreasing", "Decreasing trend across columns"),
                ],
            },
        )
        .disabled_when(&[
            ("design", &["paired"]),
            ("distribution", &["normal", "lognormal"]),
            ("nonparam", &["kruskal"]),
        ]),
        ParamSpec::new(
            "sd",
            "Equal SDs assumed",
            "Experimental Design",
            ParamKind::Choice {
                default: "equal",
                options: &[
                    ("equal", "Equal SDs: ordinary ANOVA"),
                    ("unequal", "Unequal SDs: Brown-Forsythe and Welch ANOVA"),
                ],
            },
        ),
        rm_method_param(),
        covariance_param()
            .disabled_when(&[("design", &["unpaired"]), ("distribution", &["nonparametric"])]),
        ParamSpec::new(
            "sphericity",
            "Repeated measures: assume sphericity?",
            "RM Design",
            ParamKind::Choice {
                default: "gg",
                options: &[
                    ("assume", "Assumed: no correction"),
                    ("gg", "Not assumed: Geisser-Greenhouse correction"),
                ],
            },
        ),
    ];
    v.extend(mc_params("Multiple Comparisons"));
    v.push(confidence_param());
    v.push(alpha_param());
    v
}

/// The tab of the test, which starts with the name of the table analysed.
fn results_tab(input: &AnalysisInput<'_>) -> ResultTab {
    let mut tab = ResultTab::new("ANOVA results", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab
}

/// Runs the analysis *One-Way ANOVA*.
pub(super) fn run_anova1(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let design = OneWay::read(input)?;
    if design.dist == "nonparametric" {
        return design.rank_test();
    }
    let mut book = ResultBook::default();
    let tab = results_tab(input);
    let (mse, df_err) = if design.use_mixed_model() {
        design.mixed_model(&mut book, tab)?
    } else if design.paired {
        design.repeated_measures(&mut book, tab)?
    } else {
        design.ordinary(&mut book, tab)?
    };
    if !design.pairs.is_empty() {
        let test = mc_test(input.params.str("mc_test", "tukey"));
        let test = if design.comparisons == "control" && test == McTest::Tukey {
            McTest::Dunnett
        } else {
            test
        };
        let comps = multcomp::compare(
            &design.stats(),
            &design.pairs,
            mse,
            df_err,
            test,
            design.alpha,
            design.conf,
        );
        mc_tab(
            &mut book,
            "Multiple comparisons",
            (&design.names, &design.datasets),
            &comps,
            test,
            design.conf,
            input.params.bool("letters", true),
        );
    }
    residuals_tab(&mut book, &design.residuals(), design.alpha);
    book.tabs.push(descriptive_tab(&design.groups));
    book.outputs.push(means_plot(&design.groups, design.conf));
    let story = anova1_story(book.tabs.first(), input.params, design.groups.len());
    book.tabs.extend(story);
    Ok(book)
}

/// A one-way design as read from the input: the groups, the values analysed, and the
/// options that choose the test and the comparisons.
struct OneWay<'a> {
    input: &'a AnalysisInput<'a>,
    conf: f64,
    alpha: f64,
    /// Distribution of the residuals: `normal`, `lognormal` or `nonparametric`.
    dist: &'a str,
    /// The groups; on logarithms for a lognormal distribution.
    groups: Vec<Group>,
    names: Vec<String>,
    datasets: Vec<usize>,
    /// The values of the statistics: the logarithms relative to `log_ref` for a lognormal
    /// distribution, the values themselves otherwise.
    values: Vec<Vec<f64>>,
    /// Common value of the relative logarithms (lognormal distribution).
    log_ref: f64,
    /// Paired or repeated measures (one subject per row).
    paired: bool,
    /// Comparisons asked for: `all`, `control`, `trend` or `none`.
    comparisons: &'a str,
    /// The pairs of groups compared.
    pairs: Vec<(usize, usize)>,
}

impl<'a> OneWay<'a> {
    /// Reads the groups and the options, with the logarithms of a lognormal analysis; fails when
    /// the data do not suit a one-way ANOVA.
    fn read(input: &'a AnalysisInput<'a>) -> AnalysisResult<Self> {
        let conf = read_confidence(input.params);
        let alpha = input.params.f64("alpha", 0.05);
        let mut gs = groups(input);
        need_groups(&gs, 2)?;
        if gs.iter().any(|g| g.from_summary) {
            return Err(input_err(
                "one-way ANOVA needs raw replicate values (summary data entry is not supported here)",
            ));
        }
        let dist = input.params.str("distribution", "normal");
        // The statistics on logarithms use logarithms relative to a common value (none of
        // them depends on it), computed so that values sharing many leading digits keep the
        // digits of their ratios; the summaries shown keep the logarithms themselves.
        let log_ref = gs.iter().find_map(|g| g.values.first().copied()).unwrap_or(1.0);
        let mut stat_values: Option<Vec<Vec<f64>>> = None;
        if dist == "lognormal" {
            if gs.iter().flat_map(|g| g.values.iter()).any(|v| *v <= 0.0) {
                return Err(input_err("lognormal ANOVA needs positive values"));
            }
            stat_values = Some(
                gs.iter().map(|g| variance_stats::log10_relative(&g.values, log_ref)).collect(),
            );
            for g in &mut gs {
                g.values = g.values.iter().map(|v| v.log10()).collect();
                g.summary = SummaryData::from_values(&g.values);
            }
        }
        let names: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
        let datasets: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
        let values: Vec<Vec<f64>> =
            stat_values.unwrap_or_else(|| gs.iter().map(|g| g.values.clone()).collect());
        let comparisons = input.params.str("comparisons", "all");
        let control = datasets
            .iter()
            .position(|&d| d == crate::input::dataset_param(input, "control", datasets[0]))
            .unwrap_or(0);
        let pairs = match comparisons {
            "control" => multcomp::vs_control(gs.len(), control),
            "none" | "trend" => Vec::new(),
            _ => multcomp::all_pairs(gs.len()),
        };
        Ok(OneWay {
            input,
            conf,
            alpha,
            dist,
            groups: gs,
            names,
            datasets,
            values,
            log_ref,
            paired: input.params.str("design", "unpaired") == "paired",
            comparisons,
            pairs,
        })
    }

    /// Kruskal-Wallis, Jonckheere-Terpstra (independent groups) or Friedman (repeated
    /// measures) test, with Dunn's multiple comparisons.
    fn rank_test(&self) -> AnalysisResult<ResultBook> {
        if !self.paired && self.input.params.str("nonparam", "kruskal") == "jonckheere" {
            return self.jonckheere_test();
        }
        let (input, alpha, names, datasets) = (self.input, self.alpha, &self.names, &self.datasets);
        let mut book = ResultBook::default();
        let mut tab = results_tab(input);
        let (test, friedman_design) = if self.paired {
            let (rows, _) = complete_rows(input.table, datasets);
            (friedman(&rows)?, true)
        } else {
            (kruskal_wallis(&self.values)?, false)
        };
        tab.header(if friedman_design { "Friedman test" } else { "Kruskal-Wallis test" });
        tab.row("P value", vec![p(test.p)]);
        tab.row("P value method", vec![txt("Approximate")]);
        tab.row("Significance code", vec![stars(test.p)]);
        tab.row(
            format!("Medians differ significantly at α = {alpha}"),
            vec![significant(test.p, alpha)],
        );
        tab.row("Number of groups", vec![int(self.groups.len())]);
        tab.row(
            if friedman_design { "Friedman statistic" } else { "Kruskal-Wallis statistic" },
            vec![num(test.statistic)],
        );
        tab.header("Data summary");
        for (n, r) in names.iter().zip(&test.mean_ranks) {
            tab.row(format!("Mean rank of {n}"), vec![num(*r)]);
        }
        book.tabs.push(tab);
        self.append_dunn(&mut book, &test, friedman_design);
        book.tabs.push(descriptive_tab(&self.groups));
        let story = anova1_story(book.tabs.first(), input.params, self.groups.len());
        book.tabs.extend(story);
        Ok(book)
    }

    /// Jonckheere-Terpstra trend test for ordered independent groups, with optional Dunn's
    /// pairwise comparisons.
    fn jonckheere_test(&self) -> AnalysisResult<ResultBook> {
        let (input, alpha, names) = (self.input, self.alpha, &self.names);
        let tail = match input.params.str("jt_alternative", "two") {
            "increasing" => Tail::Greater,
            "decreasing" => Tail::Less,
            _ => Tail::Two,
        };
        let jt = jonckheere_terpstra(&self.values, tail)?;
        let mut book = ResultBook::default();
        let mut tab = results_tab(input);
        tab.header("Jonckheere-Terpstra test");
        tab.row("P value", vec![p(jt.p)]);
        tab.row("P value method", vec![txt(if jt.exact { "Exact" } else { "Approximate" })]);
        tab.row(
            "Alternative",
            vec![txt(match tail {
                Tail::Two => "Two-sided",
                Tail::Greater => "Increasing trend",
                Tail::Less => "Decreasing trend",
            })],
        );
        tab.row("Significance code", vec![stars(jt.p)]);
        tab.row(format!("Trend significant at α = {alpha}"), vec![significant(jt.p, alpha)]);
        tab.row("Number of groups", vec![int(self.groups.len())]);
        tab.row("Jonckheere-Terpstra statistic (J)", vec![num(jt.statistic)]);
        tab.row("Standardized J (z)", vec![num(jt.z)]);
        tab.header("Data summary");
        for (n, r) in names.iter().zip(&jt.mean_ranks) {
            tab.row(format!("Mean rank of {n}"), vec![num(*r)]);
        }
        book.tabs.push(tab);
        let dunn_holder = KSampleRankTest {
            statistic: jt.statistic,
            df: (self.groups.len().saturating_sub(1)) as f64,
            p: jt.p,
            mean_ranks: jt.mean_ranks,
            rank_sums: Vec::new(),
            n: jt.n,
            dunn_variance: jt.dunn_variance,
        };
        self.append_dunn(&mut book, &dunn_holder, false);
        book.tabs.push(descriptive_tab(&self.groups));
        let story = anova1_story(book.tabs.first(), input.params, self.groups.len());
        book.tabs.extend(story);
        Ok(book)
    }

    /// Appends Dunn's multiple comparisons tab and plot comparisons when requested.
    fn append_dunn(&self, book: &mut ResultBook, test: &KSampleRankTest, friedman_design: bool) {
        if self.pairs.is_empty() {
            return;
        }
        let (input, alpha, names, datasets) = (self.input, self.alpha, &self.names, &self.datasets);
        let d = dunn(test, &self.pairs, friedman_design);
        // Dunn's z tests, corrected by the method chosen; the methods that do not apply
        // to ranks (Tukey, Dunnett, Newman-Keuls…) give Dunn's usual Bonferroni correction.
        let method = match input.params.str("mc_test", "tukey") {
            "sidak" => PAdjust::Sidak,
            "holm_sidak" => PAdjust::HolmSidak,
            "hochberg" => PAdjust::Hochberg,
            "fdr_bky" => PAdjust::TwoStageBky,
            "fdr_bh" => PAdjust::BenjaminiHochberg,
            "fdr_by" => PAdjust::BenjaminiYekutieli,
            "fisher" => PAdjust::None,
            _ => PAdjust::Bonferroni,
        };
        let adj = adjust(&d.iter().map(|c| c.p).collect::<Vec<_>>(), method);
        let mut mt = ResultTab::new(
            "Multiple comparisons",
            vec![
                "Difference of mean ranks".into(),
                "Significant?".into(),
                "Summary".into(),
                "Adjusted P Value".into(),
            ],
        );
        mt.row(format!("Dunn's multiple comparisons test ({})", method.label()), vec![]);
        for (c, a) in d.iter().zip(&adj) {
            mt.row(
                format!("{} vs. {}", names[c.i], names[c.j]),
                // As in the other tables of multiple comparisons: adjusted P ≤ alpha.
                vec![
                    num(c.mean_rank_diff),
                    if a.is_finite() {
                        crate::build::yes_no(*a <= alpha)
                    } else {
                        ResultValue::Empty
                    },
                    stars(*a),
                    p(*a),
                ],
            );
            book.comparisons.push(PlotComparison {
                a: datasets[c.i],
                b: datasets[c.j],
                row: None,
                p: *a,
            });
        }
        book.tabs.push(mt);
    }

    /// Mean, size and variance of each group for the multiple comparisons: the means of the
    /// values minus a common value, so that the differences compared keep their digits when
    /// the values share many leading digits.
    fn stats(&self) -> Vec<GroupStats> {
        let shift0 = self.values.iter().find_map(|v| v.first().copied()).unwrap_or(0.0);
        self.values
            .iter()
            .map(|v| GroupStats {
                mean: mean(&v.iter().map(|x| x - shift0).collect::<Vec<_>>()),
                n: v.len() as f64,
                variance: sd(v).powi(2),
            })
            .collect()
    }

    /// Whether repeated measures are analysed by a mixed-effects model: when asked, when a
    /// non-default covariance structure is selected, or automatically when rows lack a value.
    fn use_mixed_model(&self) -> bool {
        let (table, datasets) = (self.input.table, &self.datasets);
        let partial_rows = (0..table.n_rows)
            .filter(|&r| {
                let present = datasets
                    .iter()
                    .filter(|&&d| crate::input::row_value(table, d, r).is_some())
                    .count();
                present > 0 && present < datasets.len()
            })
            .count();
        let rm_method = self.input.params.str("rm_method", "auto");
        let cov = self.input.params.str("covariance", "cs");
        self.paired
            && (cov != "cs" || rm_method == "mixed" || (rm_method == "auto" && partial_rows > 0))
    }

    /// Mixed-effects model (REML) with a configurable covariance structure (compound symmetry,
    /// random slopes, AR(1), diagonal, or unstructured). Returns the residual variance and its
    /// degrees of freedom for multiple comparisons.
    fn mixed_model(&self, book: &mut ResultBook, mut tab: ResultTab) -> AnalysisResult<(f64, f64)> {
        use variance_stats::mixed::{CovarianceStructure, fit_mixed_structured};
        let (table, datasets, alpha) = (self.input.table, &self.datasets, self.alpha);
        let k = datasets.len();
        let structure = CovarianceStructure::from_key(self.input.params.str("covariance", "cs"));
        let (mut y, mut x, mut subject, mut occasion, mut slope) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for r in 0..table.n_rows {
            for (j, &d) in datasets.iter().enumerate() {
                if let Some(v) = crate::input::row_value(table, d, r) {
                    let mut row = vec![0.0; k];
                    row[0] = 1.0;
                    if j > 0 {
                        row[j] = 1.0;
                    }
                    y.push(if self.dist == "lognormal" {
                        variance_stats::log10_ratio(v, self.log_ref)
                    } else {
                        v
                    });
                    x.push(row);
                    subject.push(r);
                    occasion.push(j);
                    slope.push(j as f64);
                }
            }
        }
        let sm = fit_mixed_structured(&y, &x, &subject, &occasion, &slope, structure)?;
        let m = &sm.base;
        let (f, df1) = m.wald_f(&(1..k).collect::<Vec<_>>())?;
        let df2 = (m.n - m.subjects - (k - 1)) as f64;
        let pv = variance_stats::dist::f_sf(f, df1, df2);
        tab.header("Mixed-effects model (REML)");
        if structure == CovarianceStructure::CompoundSymmetry {
            tab.row(
                "Sphericity assumed (equal variances of the differences)",
                vec![txt("No (compound symmetry of the random intercept)")],
            );
        } else {
            tab.row("Covariance structure", vec![txt(structure.label())]);
        }
        f_rows(&mut tab, "F", f, df1, df2);
        tab.row("P value", vec![p(pv)]);
        tab.row("Significance code", vec![stars(pv)]);
        tab.row(format!("Significant at α = {alpha}"), vec![significant(pv, alpha)]);
        self.write_covariance_rows(&mut tab, &sm);
        let (chi, p_lrt) = sm.covariance_lrt();
        tab.header("Effectiveness of the matching");
        tab.row("Chi-square (likelihood ratio)", vec![num(chi)]);
        tab.row("P value", vec![p(p_lrt)]);
        tab.row("Significant matching at α", vec![significant(p_lrt, alpha)]);
        tab.header("Data summary");
        tab.row("Subjects (rows)", vec![int(m.subjects)]);
        tab.row("Number of values analysed", vec![int(m.n)]);
        tab.row("Missing values", vec![int(m.subjects * k - m.n)]);
        tab.row("Restricted log-likelihood", vec![num(m.reml_log_lik)]);
        book.tabs.push(tab);
        Ok((m.sigma2, df2))
    }

    /// Writes the variance/covariance parameter rows of a fitted structured mixed model.
    fn write_covariance_rows(
        &self,
        tab: &mut ResultTab,
        sm: &variance_stats::mixed::StructuredMixedModel,
    ) {
        use variance_stats::mixed::CovarianceStructure;
        let m = &sm.base;
        tab.header("Random effects");
        match sm.structure {
            CovarianceStructure::CompoundSymmetry => {
                tab.row("SD of subjects", vec![num(m.sigma2_subject.sqrt())]);
                tab.row("Variance of subjects", vec![num(m.sigma2_subject)]);
                tab.row("SD of the residual", vec![num(m.sigma2.sqrt())]);
                tab.row("Variance of the residual", vec![num(m.sigma2)]);
            }
            CovarianceStructure::RandomSlope | CovarianceStructure::RandomSlopeDiagonal => {
                tab.row("SD of subjects", vec![num(m.sigma2_subject.sqrt())]);
                tab.row("Variance of subjects", vec![num(m.sigma2_subject)]);
                tab.row("SD of slopes", vec![num(sm.sigma2_slope.sqrt())]);
                tab.row("Variance of slopes", vec![num(sm.sigma2_slope)]);
                if sm.structure == CovarianceStructure::RandomSlope {
                    tab.row("Correlation (intercept, slope)", vec![num(sm.corr_intercept_slope)]);
                }
                tab.row("SD of the residual", vec![num(m.sigma2.sqrt())]);
                tab.row("Variance of the residual", vec![num(m.sigma2)]);
            }
            CovarianceStructure::Ar1 => {
                tab.row("AR(1) correlation (rho)", vec![num(sm.rho_ar1)]);
                tab.row("SD of the residual", vec![num(m.sigma2.sqrt())]);
                tab.row("Variance of the residual", vec![num(m.sigma2)]);
            }
            CovarianceStructure::Diagonal | CovarianceStructure::Unstructured => {
                tab.row("SD of the residual", vec![num(m.sigma2.sqrt())]);
                tab.row("Variance of the residual", vec![num(m.sigma2)]);
                for (name, &var) in self.names.iter().zip(&sm.occasion_variances) {
                    tab.row(format!("Variance ({name})"), vec![num(var)]);
                }
            }
        }
    }

    /// Repeated measures ANOVA on the complete rows, with or without the Geisser-Greenhouse
    /// correction. Returns the mean square and the degrees of freedom of the error.
    fn repeated_measures(
        &self,
        book: &mut ResultBook,
        mut tab: ResultTab,
    ) -> AnalysisResult<(f64, f64)> {
        let alpha = self.alpha;
        let (rows, _) = complete_rows(self.input.table, &self.datasets);
        let rows: Vec<Vec<f64>> = if self.dist == "lognormal" {
            rows.iter()
                .map(|r| r.iter().map(|&v| variance_stats::log10_ratio(v, self.log_ref)).collect())
                .collect()
        } else {
            rows
        };
        let r = anova::rm_one_way(&rows)?;
        let gg = self.input.params.str("sphericity", "gg") == "gg";
        tab.header("Repeated measures ANOVA");
        tab.row(
            "Sphericity assumed (equal variances of the differences)",
            vec![txt(if gg { "No" } else { "Yes" })],
        );
        tab.row("F", vec![num(r.treatment.f)]);
        tab.row("P value", vec![p(if gg { r.p_gg } else { r.treatment.p })]);
        tab.row("Significance code", vec![stars(if gg { r.p_gg } else { r.treatment.p })]);
        tab.row(
            format!("Significant at α = {alpha}"),
            vec![significant(if gg { r.p_gg } else { r.treatment.p }, alpha)],
        );
        tab.row("Geisser-Greenhouse's epsilon", vec![num(r.epsilon)]);
        tab.row("R squared", vec![num(r.r_squared)]);
        tab.header("Effectiveness of the matching");
        tab.row("F", vec![num(r.subjects.f)]);
        tab.row("P value", vec![p(r.subjects.p)]);
        tab.row("Significant matching at α", vec![significant(r.subjects.p, alpha)]);
        let mut at = ResultTab::new(
            "ANOVA table",
            vec!["SS".into(), "DF".into(), "MS".into(), "F".into(), "DFd".into(), "P value".into()],
        );
        for row in [&r.treatment, &r.subjects, &r.residual] {
            let [fc, dfd] = f_cells(row.f, row.f_df.1);
            at.row(
                row.source.clone(),
                vec![num(row.ss), num(row.df), num(row.ms), fc, dfd, p(row.p)],
            );
        }
        at.row(
            "Total",
            vec![num(r.ss_total), num(r.n_subjects as f64 * self.groups.len() as f64 - 1.0)],
        );
        book.tabs.push(tab);
        book.tabs.push(at);
        Ok((r.residual.ms, r.residual.df))
    }

    /// Ordinary one-way ANOVA, with the Brown-Forsythe and Welch ANOVA for unequal SDs, the
    /// tests of equal variances and the test for linear trend. Returns the mean square and
    /// the degrees of freedom of the error.
    fn ordinary(&self, book: &mut ResultBook, mut tab: ResultTab) -> AnalysisResult<(f64, f64)> {
        let (values, alpha) = (&self.values, self.alpha);
        let r = anova::one_way(values)?;
        let unequal = self.input.params.str("sd", "equal") == "unequal";
        tab.header("ANOVA summary");
        tab.row("F", vec![num(r.between.f)]);
        tab.row("P value", vec![p(r.between.p)]);
        tab.row("Significance code", vec![stars(r.between.p)]);
        tab.row(
            format!("Means differ significantly at α = {alpha}"),
            vec![significant(r.between.p, alpha)],
        );
        tab.row("R squared", vec![num(r.r_squared)]);
        if unequal {
            if let Ok((f, d1, d2, pv)) = anova::brown_forsythe_anova(values) {
                tab.header("Brown-Forsythe ANOVA test");
                f_rows(&mut tab, "F*", f, d1, d2);
                tab.row("P value", vec![p(pv)]);
            }
            if let Ok((f, d1, d2, pv)) = anova::welch_anova(values) {
                tab.header("Welch's ANOVA test");
                f_rows(&mut tab, "W", f, d1, d2);
                tab.row("P value", vec![p(pv)]);
            }
        }
        if let Some((f, d1, d2, pv)) = r.brown_forsythe {
            tab.header("Brown-Forsythe test (equal variances)");
            f_rows(&mut tab, "F", f, d1, d2);
            tab.row("P value", vec![p(pv)]);
            tab.row(
                format!("SDs differ significantly at α = {alpha}"),
                vec![significant(pv, alpha)],
            );
        }
        if let Some((chi, df, pv)) = r.bartlett {
            tab.header("Bartlett's test");
            tab.row("Bartlett's statistic (corrected)", vec![num(chi)]);
            tab.row("DF", vec![num(df)]);
            tab.row("P value", vec![p(pv)]);
        }
        let mut at = ResultTab::new(
            "ANOVA table",
            vec!["SS".into(), "DF".into(), "MS".into(), "F".into(), "DFd".into(), "P value".into()],
        );
        let b = &r.between;
        let [fc, dfd] = f_cells(b.f, b.f_df.1);
        at.row(b.source.clone(), vec![num(b.ss), num(b.df), num(b.ms), fc, dfd, p(b.p)]);
        at.row(r.within.source.clone(), vec![num(r.within.ss), num(r.within.df), num(r.within.ms)]);
        at.row("Total", vec![num(r.ss_total), num(r.df_total)]);
        if self.comparisons == "trend"
            && let Some(lt) = anova::linear_trend(values, r.within.ms, r.within.df, r.ss_total)
        {
            let mut tt = ResultTab::new("Test for linear trend", vec!["Value".into()]);
            tt.row("Slope", vec![num(lt.slope)])
                .row("R squared", vec![num(lt.r_squared)])
                .row("F (1, DFd)", vec![num(lt.f)])
                .row("P value", vec![p(lt.p)])
                .row(
                    format!("Is there a linear trend (P < {alpha})?"),
                    vec![significant(lt.p, alpha)],
                );
            book.tabs.push(tt);
        }
        book.tabs.insert(0, at);
        book.tabs.insert(0, tab);
        Ok((r.within.ms, r.within.df))
    }

    /// Residuals: each value minus its group mean; with matching (repeated measures), minus
    /// the effects of its row and of its group.
    fn residuals(&self) -> Vec<f64> {
        if self.paired {
            let (rows, _) = complete_rows(self.input.table, &self.datasets);
            let k = self.datasets.len() as f64;
            let col_means: Vec<f64> = (0..self.datasets.len())
                .map(|j| mean(&rows.iter().map(|r| r[j]).collect::<Vec<_>>()))
                .collect();
            let grand = mean(&col_means);
            rows.iter()
                .flat_map(|r| {
                    let row_mean = r.iter().sum::<f64>() / k;
                    r.iter()
                        .zip(&col_means)
                        .map(move |(v, c)| v - row_mean - c + grand)
                        .collect::<Vec<_>>()
                })
                .collect()
        } else {
            self.values
                .iter()
                .flat_map(|v| {
                    let m = mean(v);
                    v.iter().map(move |x| x - m)
                })
                .collect()
        }
    }
}

/// Data set mean plot: the mean of each group with its confidence interval.
fn means_plot(gs: &[Group], confidence: f64) -> OutputTable {
    let names: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let values: Vec<(f64, Interval)> = gs
        .iter()
        .map(|g| {
            let s = &g.summary;
            let half = if s.n > 1.0 {
                variance_stats::dist::t_crit_two(1.0 - confidence, s.n - 1.0) * s.sem()
            } else {
                f64::NAN
            };
            (s.mean, Interval::new(s.mean - half, s.mean + half))
        })
        .collect();
    OutputTable {
        name: format!("Forest plot: data set means ({})", ci_label(confidence)),
        table: crate::regression::forest_table(&names, &values, "Mean"),
    }
}
