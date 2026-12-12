//! Two-group comparisons: unpaired (pooled or Welch), paired and ratio t tests,
//! Mann-Whitney, Wilcoxon and Kolmogorov-Smirnov tests, with effect sizes and equivalence
//! tests (TOST).

use super::{descriptive_tab, f_rows, residuals_tab};
use crate::build::{ci, ci_label, int, num, p, significant, stars, txt};
use crate::input::{Group, complete_rows, groups, need_groups, paired};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_tail, tail_param,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::params::ParamSet;
use variance_core::results::{
    OutputTable, PlotComparison, ResultBook, ResultTab, ResultValue, RowStyle,
};
use variance_stats::descriptive::{SummaryData, mean, median};
use variance_stats::nonparam::{self};
use variance_stats::ttest;
use variance_stats::{Interval, Tail};

// ------------------------------------------------------------------ t tests
/// The options of the analysis *Two-Group Comparisons*.
pub(super) fn ttest_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "design",
            "Experimental design",
            "Experimental Design",
            ParamKind::Choice {
                default: "unpaired",
                options: &[("unpaired", "Unpaired"), ("paired", "Paired")],
            },
        ),
        ParamSpec::new(
            "distribution",
            "Distribution of the data",
            "Experimental Design",
            ParamKind::Choice {
                default: "normal",
                options: &[
                    ("normal", "Gaussian: parametric test"),
                    ("lognormal", "Lognormal: test on logarithms (ratio)"),
                    ("nonparametric", "Not Gaussian: nonparametric test"),
                ],
            },
        ),
        ParamSpec::new(
            "variances",
            "Unpaired parametric test",
            "Experimental Design",
            ParamKind::Choice {
                default: "equal",
                options: &[
                    ("equal", "Unpaired t test (equal SDs)"),
                    ("welch", "Welch's t test (unequal SDs)"),
                ],
            },
        ),
        ParamSpec::new(
            "nonparam",
            "Unpaired nonparametric test",
            "Experimental Design",
            ParamKind::Choice {
                default: "mann_whitney",
                options: &[
                    ("mann_whitney", "Mann-Whitney test (ranks)"),
                    ("ks", "Kolmogorov-Smirnov test (distributions)"),
                ],
            },
        ),
        ParamSpec {
            help: "Applies to the normal approximation only. Variance uses an exact P value when both samples have at most 50 values and all ranks are distinct.",
            ..ParamSpec::new(
                "continuity",
                "Mann-Whitney: apply continuity correction",
                "Experimental Design",
                ParamKind::Bool(false),
            )
            .disabled_when(&[
                ("design", &["paired"]),
                ("distribution", &["normal", "lognormal"]),
                ("nonparam", &["ks"]),
            ])
        },
        ParamSpec::new(
            "pratt",
            "Wilcoxon: handle zero differences with Pratt's method",
            "Experimental Design",
            ParamKind::Bool(false),
        ),
        ParamSpec::new("a", "First column (A)", "Experimental Design", ParamKind::Dataset(0)),
        ParamSpec::new("b", "Second column (B)", "Experimental Design", ParamKind::Dataset(1)),
        tail_param(),
        confidence_param(),
        alpha_param(),
        ParamSpec {
            help: "Two one-sided t tests (TOST, Schuirmann 1987): the means are declared equivalent when the difference B − A is shown to lie between −margin and +margin, that is when the 100(1 − 2α)% confidence interval of the difference lies within the margins. 0 = no equivalence test.",
            ..ParamSpec::new(
                "equivalence",
                "Equivalence margin (± difference B − A)",
                "Options",
                ParamKind::Number { default: 0.0, min: 0.0, max: 1e300 },
            )
        },
    ]
}

/// Effect size of a t test: Cohen's d (or dz for paired data), Hedges' g corrected for
/// small samples, and an approximate confidence interval of g (Hedges and Olkin, 1985).
fn effect_size_rows(
    tab: &mut ResultTab,
    d: f64,
    n_eff: f64,
    df: f64,
    se2_extra: f64,
    conf: f64,
    paired: bool,
) {
    use variance_stats::dist::{Continuous, Normal};
    if !d.is_finite() || df < 2.0 {
        return;
    }
    // Small-sample correction J = 1 − 3 / (4·df − 1).
    let g = d * (1.0 - 3.0 / (4.0 * df - 1.0));
    let se = (n_eff + g * g * se2_extra).sqrt();
    let z = Normal::STANDARD.quantile(0.5 + conf / 2.0);
    tab.header("Effect size");
    if paired {
        tab.row("Cohen's dz (mean / SD of differences)", vec![num(d)]);
        tab.row("Hedges' gz", vec![num(g)]);
    } else {
        tab.row("Cohen's d (difference / pooled SD)", vec![num(d)]);
        tab.row("Hedges' g", vec![num(g)]);
    }
    tab.row(
        format!("{} of g (approximate)", ci_label(conf)),
        vec![crate::build::ci2(g - z * se, g + z * se)],
    );
}

/// Equivalence test by two one-sided t tests (TOST) for a difference with its standard
/// error and degrees of freedom.
fn tost_rows(tab: &mut ResultTab, diff: f64, se: f64, df: f64, margin: f64, alpha: f64) {
    use variance_stats::dist::{Continuous, StudentT};
    use variance_stats::ttest::{Margins, margin_tests};
    let valid = margin > 0.0 && se > 0.0 && df > 0.0;
    if !valid {
        return;
    }
    let margins = Margins { lower: Some(-margin), upper: Some(margin) };
    let tests = margin_tests(diff, se, df, margins);
    let half = StudentT::new(df).quantile(1.0 - alpha) * se;
    tab.header("Equivalence test (TOST)");
    tab.row("Equivalence margins", vec![crate::build::ci2(-margin, margin)]);
    tab.row(
        format!("{} of the difference", ci_label(1.0 - 2.0 * alpha)),
        vec![crate::build::ci2(diff - half, diff + half)],
    );
    tab.row(
        format!("P value (difference > {})", variance_core::format::format_general(-margin)),
        vec![p(tests.p_lower)],
    );
    tab.row(
        format!("P value (difference < {})", variance_core::format::format_general(margin)),
        vec![p(tests.p_upper)],
    );
    tab.row("TOST P value (larger of the two)", vec![p(tests.p)]);
    tab.row(format!("Equivalent (both P < {alpha})?"), vec![crate::build::yes_no(tests.p < alpha)]);
}

/// Runs the analysis *Two-Group Comparisons*.
pub(super) fn run_ttest(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let pair = TwoGroups::read(input)?;
    let mut tab = ResultTab::new("Results", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.row(
        format!("Column B: {}", pair.b.name),
        vec![txt(format!("vs. Column A: {}", pair.a.name))],
    );
    let mut book = ResultBook::default();
    if pair.dist == "nonparametric" {
        pair.rank_test_rows(&mut tab)?;
    } else if pair.paired {
        pair.paired_rows(&mut tab, &mut book)?;
    } else {
        pair.unpaired_rows(&mut tab)?;
    }
    tab.header("Sample sizes");
    tab.row(format!("Sample size, column A ({})", pair.a.name), vec![num(pair.a.summary.n)]);
    tab.row(format!("Sample size, column B ({})", pair.b.name), vec![num(pair.b.summary.n)]);
    let pv = tab
        .find("P value")
        .and_then(|r| r.cells.first())
        .and_then(ResultValue::as_f64)
        .unwrap_or(f64::NAN);
    book.comparisons.push(PlotComparison { a: pair.ia, b: pair.ib, row: None, p: pv });
    let story =
        ttest_story(&tab, input.params, (&pair.a.name, &pair.b.name), (pair.dist, pair.paired), pv);
    book.tabs.insert(0, tab);
    if pair.dist != "nonparametric" {
        residuals_tab(&mut book, &pair.residuals(), pair.alpha);
    }
    book.tabs.push(descriptive_tab(&[pair.a, pair.b]));
    book.tabs.extend(story);
    Ok(book)
}

/// The two groups compared and the options of the comparison.
struct TwoGroups<'a> {
    input: &'a AnalysisInput<'a>,
    conf: f64,
    alpha: f64,
    tail: Tail,
    /// Data sets of columns A and B.
    ia: usize,
    ib: usize,
    a: Group,
    b: Group,
    paired: bool,
    /// Distribution of the data: `normal`, `lognormal` or `nonparametric`.
    dist: &'a str,
}

impl<'a> TwoGroups<'a> {
    /// Reads the two groups compared and the options; fails when they cannot be compared as asked.
    fn read(input: &'a AnalysisInput<'a>) -> AnalysisResult<Self> {
        let gs = groups(input);
        need_groups(&gs, 2)?;
        let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
        let (ia, ib) = crate::input::pick_pair(input, "a", "b", &analysed);
        let a = gs.iter().find(|g| g.dataset == ia).cloned().unwrap_or_else(|| gs[0].clone());
        let b = gs.iter().find(|g| g.dataset == ib).cloned().unwrap_or_else(|| gs[1].clone());
        Ok(TwoGroups {
            input,
            conf: read_confidence(input.params),
            alpha: input.params.f64("alpha", 0.05),
            tail: read_tail(input.params),
            ia,
            ib,
            a,
            b,
            paired: input.params.str("design", "unpaired") == "paired",
            dist: input.params.str("distribution", "normal"),
        })
    }

    /// The rows every test shares: its P value, its significance and its tails.
    fn summarize_p(&self, tab: &mut ResultTab, pv: f64) {
        self.summarize_p_with_tail(tab, pv, self.tail);
    }

    /// [`Self::summarize_p`] for a test whose P value has the tails `tail`, whatever the option.
    fn summarize_p_with_tail(&self, tab: &mut ResultTab, pv: f64, tail: Tail) {
        let alpha = self.alpha;
        let p_label = match tail {
            Tail::Two => "Two-tailed",
            _ => "One-tailed",
        };
        tab.row("P value", vec![p(pv)]);
        tab.row("Significance code", vec![stars(pv)]);
        tab.row(format!("Difference significant at α = {alpha}"), vec![significant(pv, alpha)]);
        tab.row("P value tails", vec![txt(p_label)]);
    }

    /// Wilcoxon signed-rank test (paired), Kolmogorov-Smirnov or Mann-Whitney test.
    fn rank_test_rows(&self, tab: &mut ResultTab) -> AnalysisResult<()> {
        let (input, conf, tail) = (self.input, self.conf, self.tail);
        let (ga, gb) = (&self.a, &self.b);
        if self.paired {
            let (a, b) = paired(input.table, self.ia, self.ib);
            let d: Vec<f64> = a.iter().zip(&b).map(|(x, y)| y - x).collect();
            let r = nonparam::wilcoxon_signed_rank(
                &d,
                0.0,
                input.params.bool("pratt", false),
                tail,
                conf,
            )?;
            tab.header("Wilcoxon signed-rank test (paired)");
            self.summarize_p(tab, r.p);
            tab.row(
                "P value method",
                vec![txt(if r.exact { "Exact" } else { "Gaussian approximation" })],
            );
            tab.row(
                "Positive and negative rank sums",
                vec![txt(format!("{}, {}", r.rank_sums.0, -r.rank_sums.1))],
            );
            tab.row("W (signed rank sum)", vec![num(r.statistic)]);
            tab.row("Number of pairs", vec![int(d.len())]);
            tab.header("Median of differences");
            tab.row("Median", vec![num(r.median_difference)]);
            if let Some((hl, c)) = r.hodges_lehmann {
                tab.row("Hodges-Lehmann estimate", vec![num(hl)]);
                tab.row(ci_label(conf), vec![ci(c)]);
            }
        } else if input.params.str("nonparam", "mann_whitney") == "ks" {
            let r = nonparam::ks_two_sample(&ga.values, &gb.values)?;
            tab.header("Kolmogorov-Smirnov test");
            // The Kolmogorov-Smirnov P value is two-sided whatever the option.
            self.summarize_p_with_tail(tab, r.p, Tail::Two);
            tab.row("Kolmogorov-Smirnov D", vec![num(r.statistic)]);
            tab.row("Difference between medians (B - A)", vec![num(r.median_difference)]);
        } else {
            let continuity = input.params.bool("continuity", false);
            let r = nonparam::mann_whitney_with_correction(
                &ga.values, &gb.values, tail, conf, continuity,
            )?;
            tab.header("Mann Whitney test");
            self.summarize_p(tab, r.p);
            let method = match (r.exact, continuity) {
                (true, _) => "Exact",
                (false, true) => "Approximate (with continuity correction)",
                (false, false) => "Approximate",
            };
            tab.row("P value method", vec![txt(method)]);
            tab.row("Rank sums (A, B)", vec![txt(format!("{}, {}", r.rank_sums.0, r.rank_sums.1))]);
            tab.row("Mann-Whitney U", vec![num(r.statistic)]);
            tab.header("Difference between medians");
            tab.row(format!("Median of column A ({})", ga.name), vec![num(median(&ga.values))]);
            tab.row(format!("Median of column B ({})", gb.name), vec![num(median(&gb.values))]);
            tab.row("Difference: Actual (B - A)", vec![num(r.median_difference)]);
            if let Some((hl, c)) = r.hodges_lehmann {
                tab.row("Hodges-Lehmann difference", vec![num(hl)]);
                tab.row(ci_label(conf), vec![ci(c)]);
            }
        }
        Ok(())
    }

    /// Paired t test (or ratio paired t test), with the effect size, the equivalence test,
    /// the effectiveness of the pairing, and the differences in an output table.
    fn paired_rows(&self, tab: &mut ResultTab, book: &mut ResultBook) -> AnalysisResult<()> {
        let (input, conf, alpha, dist) = (self.input, self.conf, self.alpha, self.dist);
        let (a, b) = paired(input.table, self.ia, self.ib);
        let r = if dist == "lognormal" {
            ttest::paired_ratio(&a, &b, self.tail, conf)?
        } else {
            ttest::paired(&a, &b, self.tail, conf)?
        };
        tab.header(if dist == "lognormal" { "Ratio paired t test" } else { "Paired t test" });
        self.summarize_p(tab, r.p);
        tab.row("t", vec![num(r.t)]);
        tab.row("df", vec![num(r.df)]);
        tab.row("Number of pairs", vec![int(a.len())]);
        tab.header("Size of the difference");
        if dist == "lognormal" {
            tab.row("Geometric mean of ratios (B/A)", vec![num(r.difference)]);
        } else {
            tab.row("Mean of differences (B - A)", vec![num(r.difference)]);
            tab.row("SD of differences", vec![num(r.se * (a.len() as f64).sqrt())]);
            tab.row("SEM of differences", vec![num(r.se)]);
        }
        tab.row(ci_label(conf), vec![ci(r.ci)]);
        tab.row("R squared (partial eta squared)", vec![num(r.r_squared)]);
        if dist != "lognormal" {
            let n = a.len() as f64;
            let sd_d = r.se * n.sqrt();
            effect_size_rows(
                tab,
                r.difference / sd_d,
                1.0 / n,
                n - 1.0,
                1.0 / (2.0 * n),
                conf,
                true,
            );
            tost_rows(tab, r.difference, r.se, r.df, input.params.f64("equivalence", 0.0), alpha);
        }
        if let Some((rp, pp)) = r.pairing {
            tab.header("Effectiveness of the pairing");
            tab.row("Correlation coefficient (r)", vec![num(rp)]);
            tab.row("One-tailed P value", vec![p(pp)]);
            tab.row("Pairing significantly effective", vec![significant(pp, alpha)]);
        }
        let d: Vec<f64> = a.iter().zip(&b).map(|(x, y)| y - x).collect();
        book.outputs.push(OutputTable {
            name: "Differences".into(),
            table: crate::build::column_table(&[("Difference (B - A)".into(), d)]),
        });
        Ok(())
    }

    /// Unpaired t test (pooled or Welch, on logarithms for lognormal data), with the effect
    /// size, the equivalence test and the F test of the variances.
    fn unpaired_rows(&self, tab: &mut ResultTab) -> AnalysisResult<()> {
        let (input, conf, alpha, dist) = (self.input, self.conf, self.alpha, self.dist);
        let (ga, gb) = (&self.a, &self.b);
        let welch = input.params.str("variances", "equal") == "welch";
        let (sa, sb) = if dist == "lognormal" {
            if ga.values.iter().chain(&gb.values).any(|v| *v <= 0.0) {
                return Err(input_err("lognormal test needs positive values"));
            }
            // Logarithms relative to a common value (the ratio of the geometric means does
            // not depend on it), computed so that values sharing many leading digits keep the
            // digits of their ratios.
            let s = ga.values.first().copied().unwrap_or(1.0);
            let la = variance_stats::log10_relative(&ga.values, s);
            let lb = variance_stats::log10_relative(&gb.values, s);
            (SummaryData::from_values(&la), SummaryData::from_values(&lb))
        } else if ga.from_summary || gb.from_summary {
            (ga.summary, gb.summary)
        } else {
            // Summaries of the values minus a common value: the difference of the means keeps
            // its digits when the values share many leading digits (the means shown are those
            // of the raw values).
            let s = ga.values.first().copied().unwrap_or(0.0);
            let shifted =
                |v: &[f64]| SummaryData::from_values(&v.iter().map(|x| x - s).collect::<Vec<_>>());
            (shifted(&ga.values), shifted(&gb.values))
        };
        let r = ttest::unpaired_summary(sa, sb, welch, self.tail, conf)?;
        tab.header(if welch { "Welch's t test" } else { "Unpaired t test" });
        self.summarize_p(tab, r.p);
        tab.row("t", vec![num(r.t)]);
        tab.row("df", vec![num(r.df)]);
        tab.header("Size of the difference");
        tab.row(format!("Mean of column A ({})", ga.name), vec![num(ga.summary.mean)]);
        tab.row(format!("Mean of column B ({})", gb.name), vec![num(gb.summary.mean)]);
        if dist == "lognormal" {
            let ratio = 10f64.powf(r.difference);
            tab.row("Ratio of geometric means (B/A)", vec![num(ratio)]);
            tab.row(
                ci_label(conf),
                vec![ci(Interval::new(10f64.powf(r.ci.lower), 10f64.powf(r.ci.upper)))],
            );
        } else {
            tab.row("Difference between means (B - A)", vec![num(r.difference)]);
            tab.row("SEM of the difference", vec![num(r.se)]);
            tab.row(ci_label(conf), vec![ci(r.ci)]);
        }
        tab.row("R squared (eta squared)", vec![num(r.r_squared)]);
        if dist != "lognormal" {
            let (na, nb) = (ga.summary.n, gb.summary.n);
            let pooled = (((na - 1.0) * ga.summary.sd.powi(2)
                + (nb - 1.0) * gb.summary.sd.powi(2))
                / (na + nb - 2.0))
                .sqrt();
            effect_size_rows(
                tab,
                r.difference / pooled,
                (na + nb) / (na * nb),
                na + nb - 2.0,
                1.0 / (2.0 * (na + nb)),
                conf,
                false,
            );
            tost_rows(tab, r.difference, r.se, r.df, input.params.f64("equivalence", 0.0), alpha);
        }
        if let Some((f, d1, d2, pf)) = r.f_test {
            tab.header("F test of the variances");
            f_rows(tab, "F", f, d1, d2);
            tab.row("P value", vec![p(pf)]);
            tab.row(format!("Difference significant at α = {alpha}"), vec![significant(pf, alpha)]);
        }
        Ok(())
    }

    /// Residuals of the parametric tests: the differences minus their mean (paired), or each
    /// value minus its group mean; on the logarithms for lognormal data.
    fn residuals(&self) -> Vec<f64> {
        let log_ref = self.a.values.first().copied().unwrap_or(1.0);
        let log = |v: &[f64]| -> Vec<f64> {
            if self.dist == "lognormal" {
                variance_stats::log10_relative(v, log_ref)
            } else {
                v.to_vec()
            }
        };
        if self.paired {
            let (rows, _) = complete_rows(self.input.table, &[self.ia, self.ib]);
            let d: Vec<f64> = rows
                .iter()
                .map(|r| {
                    let v = log(r);
                    v[1] - v[0]
                })
                .collect();
            let m = mean(&d);
            d.iter().map(|x| x - m).collect()
        } else {
            [&self.a, &self.b]
                .iter()
                .flat_map(|g| {
                    let v = log(&g.values);
                    let m = mean(&v);
                    v.into_iter().map(move |x| x - m)
                })
                .collect()
        }
    }
}

/// Narrative of a t test (or of its nonparametric counterpart), from its results tab.
fn ttest_story(
    tab: &ResultTab,
    params: &ParamSet,
    (a, b): (&str, &str),
    (dist, paired): (&str, bool),
    pv: f64,
) -> Option<ResultTab> {
    use crate::narrative::{Narrative, number_in, p_in};
    let mut n = Narrative::new(params);
    let digits = crate::spec::read_output(params).0;
    let test = tab
        .rows
        .iter()
        .take_while(|r| r.label != "P value")
        .filter(|r| r.style == RowStyle::Header)
        .last()
        .map_or("t test", |r| r.label.as_str());
    n.question(format!("Do {b} and {a} differ? ({test})"));
    if dist == "normal" {
        let difference = if paired {
            number_in(tab, "Mean of differences (B - A)")
        } else {
            number_in(tab, &format!("Mean of column B ({b})"))
                .zip(number_in(tab, &format!("Mean of column A ({a})")))
                .map(|(mb, ma)| mb - ma)
        };
        let interval = tab
            .rows
            .iter()
            .skip_while(|r| r.label != "Size of the difference")
            .find(|r| r.label.ends_with("% CI"))
            .and_then(|r| match r.cells.first() {
                Some(ResultValue::Interval(lo, hi)) => Some((r.label.clone(), *lo, *hi)),
                _ => None,
            });
        if let Some(d) = difference.filter(|d| d.is_finite()) {
            let f = |v: f64| variance_core::format::format_sig(v, digits);
            let what = if paired {
                "the mean of the differences"
            } else {
                "the difference between the means"
            };
            let mut text = format!("{b} minus {a}: {what} is {}", f(d));
            if let Some((label, lo, hi)) = interval {
                let level = label.trim_end_matches(" CI");
                text.push_str(&format!(" ({level} confidence interval: {} to {})", f(lo), f(hi)));
            }
            text.push('.');
            n.say(text);
        }
    }
    let null = match (dist, paired) {
        ("nonparametric", true) => "the differences had a population median of zero".to_string(),
        ("nonparametric", false) => "the two populations had the same distribution".to_string(),
        ("lognormal", true) => "the ratios had a population geometric mean of 1".to_string(),
        ("lognormal", false) => "the two populations had the same geometric mean".to_string(),
        (_, true) => "the differences had a population mean of zero".to_string(),
        _ => "the two populations had the same mean".to_string(),
    };
    n.test(pv, &null, "a difference this large (or larger)", "The difference is");
    if let Some(pm) = p_in(tab, Some("Effectiveness of the pairing"), "One-tailed P value", 0) {
        n.matching(pm);
    }
    n.finish()
}
