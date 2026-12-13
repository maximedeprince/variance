//! Nested designs: groups of experimental units with technical replicates; nested t test
//! and nested one-way ANOVA.

use super::{f_rows, mc_params, mc_tab, mc_test};
use crate::build::{ci, ci_label, int, num, p, significant, stars, txt};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_tail, tail_param,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{PlotComparison, ResultBook, ResultTab};
use variance_stats::Interval;
use variance_stats::anova::{self};
use variance_stats::descriptive::{mean, sd};
use variance_stats::mixed::MixedModel;
use variance_stats::multcomp::{self, GroupStats};
use variance_stats::ttest;

// ------------------------------------------------------------------ nested
/// The options of the analyses *Nested t Test* and *Nested One-way ANOVA*.
pub(super) fn nested_params() -> Vec<ParamSpec> {
    let mut v = vec![
        ParamSpec::new(
            "zero_variance",
            "When the variance between subcolumns is estimated as zero or negative",
            "Options",
            ParamKind::Choice {
                default: "keep",
                options: &[
                    ("keep", "Keep the random term (mixed model, REML; recommended)"),
                    ("remove", "Remove the random term and pool the replicates"),
                    (
                        "nobound",
                        "Allow a negative variance (NOBOUND, as SAS): analysis of the subcolumn means",
                    ),
                ],
            },
        ),
        tail_param(),
        confidence_param(),
        alpha_param(),
    ];
    v.extend(mc_params("Multiple Comparisons"));
    v
}

/// Runs the analyses *Nested t Test* and *Nested One-way ANOVA*.
pub(super) fn run_nested(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let nested = Nested::read(input)?;
    let mut book = ResultBook::default();
    let mut tab = ResultTab::new("Nested results", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    let mode = input.params.str("zero_variance", "keep");
    // Mixed model: groups fixed, subcolumns (experimental units) random.
    let mixed = (mode != "nobound")
        .then(|| {
            variance_stats::mixed::fit_random_intercept(&nested.y, &nested.x, &nested.unit).ok()
        })
        .flatten();
    let zero_term =
        mixed.as_ref().is_some_and(|m| m.sigma2_subject <= 1e-10 * m.sigma2.max(1e-300));
    if let Some(m) = mixed.as_ref().filter(|_| !(mode == "remove" && zero_term)) {
        nested.mixed_model_rows(m, &mut tab, &mut book)?;
    } else if mode == "remove" && zero_term {
        nested.pooled_rows(&mut tab, &mut book)?;
    } else {
        nested.unit_means_rows(&mut tab, &mut book)?;
        nested.moment_components_rows(&mut tab);
    }
    book.tabs.insert(0, tab);
    Ok(book)
}

/// A nested design: groups (data sets) of experimental units (subcolumns), each measured by
/// technical replicates.
struct Nested<'a> {
    input: &'a AnalysisInput<'a>,
    conf: f64,
    alpha: f64,
    /// The mean of each experimental unit, group by group, minus the first value of the table:
    /// only their differences are used, and they keep the digits that means rounded near 1e9
    /// would lose.
    unit_means: Vec<Vec<f64>>,
    /// Titles and indices of the groups with data.
    names: Vec<String>,
    datasets: Vec<usize>,
    /// Sum of squares and degrees of freedom of the replicates within their units.
    within_ss: f64,
    within_df: f64,
    /// The design of the mixed model: every replicate (`y`), its fixed effects (`x`: the
    /// intercept and the group) and its unit.
    y: Vec<f64>,
    x: Vec<Vec<f64>>,
    unit: Vec<usize>,
    /// The replicates of each group, pooled.
    values: Vec<Vec<f64>>,
}

impl<'a> Nested<'a> {
    /// Reads the experimental units (the subcolumns) of each group and their means; fails when the
    /// data do not suit a nested analysis.
    fn read(input: &'a AnalysisInput<'a>) -> AnalysisResult<Self> {
        let t = input.table;
        let conf = read_confidence(input.params);
        let alpha = input.params.f64("alpha", 0.05);
        // Each subcolumn of a data set is an experimental unit; its mean is analysed.
        let mut unit_means: Vec<Vec<f64>> = Vec::new();
        let mut names = Vec::new();
        let mut datasets = Vec::new();
        let mut within_ss = 0.0;
        let mut within_df = 0.0;
        let mut first = None;
        for &d in &input.datasets {
            let mut means = Vec::new();
            for sc in &t.datasets[d].subcolumns {
                let v: Vec<f64> = sc.iter().filter_map(variance_core::Cell::num).collect();
                if !v.is_empty() {
                    let origin = *first.get_or_insert(v[0]);
                    let v: Vec<f64> = v.iter().map(|x| x - origin).collect();
                    let m = mean(&v);
                    within_ss += v.iter().map(|x| (x - m).powi(2)).sum::<f64>();
                    within_df += v.len() as f64 - 1.0;
                    means.push(m);
                }
            }
            if !means.is_empty() {
                unit_means.push(means);
                names.push(t.datasets[d].title.clone());
                datasets.push(d);
            }
        }
        if unit_means.len() < 2 {
            return Err(input_err("nested analyses need at least two groups with data"));
        }
        let g = datasets.len();
        let (mut y, mut x, mut unit, mut values) =
            (Vec::new(), Vec::new(), Vec::new(), vec![Vec::new(); g]);
        let mut unit_id = 0;
        for (gi, &d) in datasets.iter().enumerate() {
            for sc in &t.datasets[d].subcolumns {
                let v: Vec<f64> = sc.iter().filter_map(variance_core::Cell::num).collect();
                if v.is_empty() {
                    continue;
                }
                for &val in &v {
                    let mut row = vec![0.0; g];
                    row[0] = 1.0;
                    if gi > 0 {
                        row[gi] = 1.0;
                    }
                    y.push(val);
                    x.push(row);
                    unit.push(unit_id);
                    values[gi].push(val);
                }
                unit_id += 1;
            }
        }
        Ok(Nested {
            input,
            conf,
            alpha,
            unit_means,
            names,
            datasets,
            within_ss,
            within_df,
            y,
            x,
            unit,
            values,
        })
    }

    /// Wald tests of the fixed group effects of the mixed model (denominator df = units −
    /// groups), and its variance components.
    fn mixed_model_rows(
        &self,
        m: &MixedModel,
        tab: &mut ResultTab,
        book: &mut ResultBook,
    ) -> AnalysisResult<()> {
        let (conf, alpha, datasets) = (self.conf, self.alpha, &self.datasets);
        let g = datasets.len();
        let df2 = (m.subjects - g) as f64;
        let label = if g == 2 {
            "Nested t test (mixed model, REML)"
        } else {
            "Nested one-way ANOVA (mixed model, REML)"
        };
        tab.header(label);
        if g == 2 {
            let (b, se) = (m.beta[1], m.cov_beta[(1, 1)].sqrt());
            let tv = b / se;
            let pv = variance_stats::dist::t_p_two(tv, df2);
            let tc = variance_stats::dist::t_crit_two(1.0 - conf, df2);
            tab.row("t", vec![num(tv)]);
            tab.row("df", vec![num(df2)]);
            tab.row("P value", vec![p(pv)]);
            tab.row("Significance code", vec![stars(pv)]);
            tab.row(format!("Difference significant at α = {alpha}"), vec![significant(pv, alpha)]);
            tab.row("Difference between means (B - A)", vec![num(b)]);
            tab.row(ci_label(conf), vec![ci(Interval::new(b - tc * se, b + tc * se))]);
            book.comparisons.push(PlotComparison {
                a: datasets[0],
                b: datasets[1],
                row: None,
                p: pv,
            });
        } else {
            let (f, df1) = m.wald_f(&(1..g).collect::<Vec<_>>())?;
            let pv = variance_stats::dist::f_sf(f, df1, df2);
            f_rows(tab, "F", f, df1, df2);
            tab.row("P value", vec![p(pv)]);
            tab.row("Significance code", vec![stars(pv)]);
            tab.row(format!("Significant at α = {alpha}"), vec![significant(pv, alpha)]);
        }
        tab.header("Variance components (REML)");
        tab.row("Variance between subcolumns (units)", vec![num(m.sigma2_subject)]);
        tab.row("Variance within subcolumns (replicates)", vec![num(m.sigma2)]);
        let icc = m.sigma2_subject / (m.sigma2_subject + m.sigma2);
        tab.row("Intraclass correlation", vec![num(icc)]);
        let (chi, p_lrt) = m.subject_lrt();
        tab.row("Likelihood ratio χ² (variance between subcolumns)", vec![num(chi)]);
        tab.row("P value (variance between subcolumns)", vec![p(p_lrt)]);
        tab.row("Number of experimental units", vec![int(m.subjects)]);
        Ok(())
    }

    /// The variance between units is zero: the random term is removed and every replicate is
    /// analysed by an ordinary t test or one-way ANOVA.
    fn pooled_rows(&self, tab: &mut ResultTab, book: &mut ResultBook) -> AnalysisResult<()> {
        let (input, conf, alpha, values, datasets) =
            (self.input, self.conf, self.alpha, &self.values, &self.datasets);
        tab.row("The variance between subcolumns is zero: the random term was removed and the replicates pooled.", vec![]);
        if datasets.len() == 2 {
            let r = ttest::unpaired(&values[0], &values[1], false, read_tail(input.params), conf)?;
            tab.header("Unpaired t test on the pooled replicates");
            tab.row("t", vec![num(r.t)]);
            tab.row("df", vec![num(r.df)]);
            tab.row("P value", vec![p(r.p)]);
            tab.row("Significance code", vec![stars(r.p)]);
            tab.row(
                format!("Difference significant at α = {alpha}"),
                vec![significant(r.p, alpha)],
            );
            tab.row("Difference between means (B - A)", vec![num(r.difference)]);
            tab.row(ci_label(conf), vec![ci(r.ci)]);
            book.comparisons.push(PlotComparison {
                a: datasets[0],
                b: datasets[1],
                row: None,
                p: r.p,
            });
        } else {
            let r = anova::one_way(values)?;
            tab.header("One-way ANOVA on the pooled replicates");
            f_rows(tab, "F", r.between.f, r.between.df, r.within.df);
            tab.row("P value", vec![p(r.between.p)]);
            tab.row("Significance code", vec![stars(r.between.p)]);
            tab.row(format!("Significant at α = {alpha}"), vec![significant(r.between.p, alpha)]);
        }
        Ok(())
    }

    /// NOBOUND: the means of the units analysed by a t test or a one-way ANOVA (with its
    /// multiple comparisons).
    fn unit_means_rows(&self, tab: &mut ResultTab, book: &mut ResultBook) -> AnalysisResult<()> {
        let (input, conf, alpha, unit_means, datasets) =
            (self.input, self.conf, self.alpha, &self.unit_means, &self.datasets);
        tab.row(
            "Analysis of the means of each subcolumn (experimental unit), variance unbounded (NOBOUND)",
            vec![],
        );
        if unit_means.len() == 2 {
            let r = ttest::unpaired(
                &unit_means[0],
                &unit_means[1],
                false,
                read_tail(input.params),
                conf,
            )?;
            tab.header("Nested t test");
            tab.row("t", vec![num(r.t)]);
            tab.row("df", vec![num(r.df)]);
            tab.row("P value", vec![p(r.p)]);
            tab.row("Significance code", vec![stars(r.p)]);
            tab.row(
                format!("Difference significant at α = {alpha}"),
                vec![significant(r.p, alpha)],
            );
            tab.row("Difference between means (B - A)", vec![num(r.difference)]);
            tab.row(ci_label(conf), vec![ci(r.ci)]);
            book.comparisons.push(PlotComparison {
                a: datasets[0],
                b: datasets[1],
                row: None,
                p: r.p,
            });
        } else {
            let r = anova::one_way(unit_means)?;
            tab.header("Nested one-way ANOVA");
            f_rows(tab, "F", r.between.f, r.between.df, r.within.df);
            tab.row("P value", vec![p(r.between.p)]);
            tab.row("Significance code", vec![stars(r.between.p)]);
            tab.row(format!("Significant at α = {alpha}"), vec![significant(r.between.p, alpha)]);
            let stats: Vec<GroupStats> = unit_means
                .iter()
                .map(|m| GroupStats { mean: mean(m), n: m.len() as f64, variance: sd(m).powi(2) })
                .collect();
            let pairs = if input.params.str("comparisons", "all") == "control" {
                multcomp::vs_control(stats.len(), 0)
            } else {
                multcomp::all_pairs(stats.len())
            };
            if input.params.str("comparisons", "all") != "none" {
                let test = mc_test(input.params.str("mc_test", "tukey"));
                let comps =
                    multcomp::compare(&stats, &pairs, r.within.ms, r.within.df, test, alpha, conf);
                mc_tab(
                    book,
                    "Multiple comparisons",
                    (&self.names, datasets),
                    &comps,
                    test,
                    conf,
                    input.params.bool("letters", true),
                );
            }
        }
        Ok(())
    }

    /// Variance components by the method of moments (the variance between units may be
    /// negative).
    fn moment_components_rows(&self, tab: &mut ResultTab) {
        let unit_means = &self.unit_means;
        let units: Vec<f64> = unit_means.iter().flatten().copied().collect();
        let var_within =
            if self.within_df > 0.0 { self.within_ss / self.within_df } else { f64::NAN };
        let n_bar = self.y.len() as f64 / units.len().max(1) as f64;
        let ms_units = {
            let mut ss = 0.0;
            let mut df = 0.0;
            for m in unit_means {
                let gm = mean(m);
                ss += m.iter().map(|v| (v - gm).powi(2)).sum::<f64>();
                df += m.len() as f64 - 1.0;
            }
            if df > 0.0 { n_bar * ss / df } else { f64::NAN }
        };
        let var_units = (ms_units - var_within) / n_bar;
        tab.header("Variance components (method of moments, unbounded)");
        tab.row("Variance between subcolumns (units)", vec![num(var_units)]);
        tab.row("Variance within subcolumns (replicates)", vec![num(var_within)]);
        tab.row("Number of experimental units", vec![int(units.len())]);
    }
}
