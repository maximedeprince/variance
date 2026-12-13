//! Equivalence and non-inferiority tests: each group compared with a reference group (or with
//! a reference value) by one-sided t tests against margins chosen in advance, on the
//! difference of the means or on the ratio of the geometric means.

use super::residuals_tab;
use crate::build::{ci, ci_label, int, num, p, significant, txt};
use crate::input::{Group, groups, need_groups, paired};
use crate::narrative::Narrative;
use crate::spec::{ParamKind, ParamSpec, alpha_param, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::params::ParamSet;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_stats::descriptive::{SummaryData, mean};
use variance_stats::ttest::{self, Margins, TTest, margin_tests};
use variance_stats::{Interval, Tail};

/// The options of the analysis *Equivalence and Non-Inferiority Tests*.
pub(super) fn equivalence_params() -> Vec<ParamSpec> {
    let (design, margins) = ("Experimental Design", "Margins");
    vec![
        ParamSpec::new(
            "design",
            "Experimental design",
            design,
            ParamKind::Choice {
                default: "unpaired",
                options: &[
                    ("unpaired", "Independent groups, against a reference group"),
                    ("paired", "Paired or crossover data, against a reference group"),
                    ("one_sample", "Each group against a reference value"),
                ],
            },
        ),
        ParamSpec::new("reference", "Reference group", design, ParamKind::Dataset(0))
            .disabled_when(&[("design", &["one_sample"])]),
        ParamSpec::new(
            "mu",
            "Reference value",
            design,
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        )
        .disabled_when(&[("design", &["unpaired", "paired"])]),
        ParamSpec::new(
            "variances",
            "Standard deviations of the groups",
            design,
            ParamKind::Choice {
                default: "welch",
                options: &[("welch", "May differ (Welch)"), ("equal", "Assumed equal")],
            },
        )
        .disabled_when(&[("design", &["paired", "one_sample"])]),
        ParamSpec::new(
            "goal",
            "What the test must show",
            margins,
            ParamKind::Choice {
                default: "equivalence",
                options: &[
                    ("equivalence", "Equivalence: the effect lies between two margins"),
                    ("higher", "Non-inferiority, higher values being better"),
                    ("lower", "Non-inferiority, lower values being better"),
                ],
            },
        ),
        ParamSpec {
            help: "The ratio is computed on the logarithms, as in bioequivalence studies; the values must be positive.",
            ..ParamSpec::new(
                "scale",
                "Compare",
                margins,
                ParamKind::Choice {
                    default: "difference",
                    options: &[
                        ("difference", "The difference of the means"),
                        ("ratio", "The ratio of the geometric means"),
                    ],
                },
            )
        },
        ParamSpec {
            help: "In the units of the data, for the difference group − reference. Choose it before seeing the data: it is the largest loss that would not matter.",
            ..ParamSpec::new(
                "lower",
                "Lower margin of the difference",
                margins,
                ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
            )
            .disabled_when(&[("scale", &["ratio"]), ("goal", &["lower"])])
        },
        ParamSpec::new(
            "upper",
            "Upper margin of the difference",
            margins,
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        )
        .disabled_when(&[("scale", &["ratio"]), ("goal", &["higher"])]),
        ParamSpec::new(
            "ratio_lower",
            "Lower margin of the ratio",
            margins,
            ParamKind::Number { default: 0.8, min: 1e-300, max: 1e300 },
        )
        .disabled_when(&[("scale", &["difference"]), ("goal", &["lower"])]),
        ParamSpec::new(
            "ratio_upper",
            "Upper margin of the ratio",
            margins,
            ParamKind::Number { default: 1.25, min: 1e-300, max: 1e300 },
        )
        .disabled_when(&[("scale", &["difference"]), ("goal", &["higher"])]),
        ParamSpec {
            help: "Level of each one-sided test. The confidence interval shown has the level 100(1 − 2α)%: 90% for α = 0.05, 95% for α = 0.025.",
            ..alpha_param()
        },
    ]
}

/// What is asked of the comparisons: the options of the analysis, read and checked.
struct Question<'a> {
    design: &'a str,
    /// Test on the logarithms (ratio of the geometric means).
    ratio: bool,
    welch: bool,
    /// The margins, in the units shown (differences or ratios).
    lower: Option<f64>,
    upper: Option<f64>,
    alpha: f64,
}

impl<'a> Question<'a> {
    /// Reads the options; refuses margins that are missing or in the wrong order.
    fn read(params: &'a ParamSet) -> AnalysisResult<Self> {
        let goal = params.str("goal", "equivalence");
        let ratio = params.str("scale", "difference") == "ratio";
        let (lo, hi, none) = if ratio {
            (params.f64("ratio_lower", 0.8), params.f64("ratio_upper", 1.25), 1.0)
        } else {
            (params.f64("lower", 0.0), params.f64("upper", 0.0), 0.0)
        };
        if ratio && (lo <= 0.0 || hi <= 0.0) {
            return Err(input_err("the margins of a ratio must be positive"));
        }
        let (lower, upper) = match goal {
            "higher" => (Some(lo), None),
            "lower" => (None, Some(hi)),
            _ => (Some(lo), Some(hi)),
        };
        if let (Some(l), Some(u)) = (lower, upper) {
            if l >= u {
                return Err(input_err(
                    "enter the equivalence margins: the lower margin must be below the upper one",
                ));
            }
        } else if lower.or(upper) == Some(none) {
            return Err(input_err(format!(
                "enter the non-inferiority margin: {none} would test a plain difference"
            )));
        }
        Ok(Question {
            design: params.str("design", "unpaired"),
            ratio,
            welch: params.str("variances", "welch") == "welch",
            lower,
            upper,
            alpha: params.f64("alpha", 0.05),
        })
    }

    /// Level of the confidence interval that decides like the tests: 1 − 2α.
    fn confidence(&self) -> f64 {
        1.0 - 2.0 * self.alpha
    }

    /// The margins on the scale of the test (logarithms for a ratio).
    fn margins(&self) -> Margins {
        let scale = |m: f64| if self.ratio { m.log10() } else { m };
        Margins { lower: self.lower.map(scale), upper: self.upper.map(scale) }
    }

    /// An estimate or a limit in the units shown.
    fn shown(&self, v: f64) -> f64 {
        if self.ratio { 10f64.powf(v) } else { v }
    }

    fn shown_interval(&self, i: Interval) -> Interval {
        Interval::new(self.shown(i.lower), self.shown(i.upper))
    }
}

/// One group compared with the reference.
struct Comparison {
    name: String,
    /// Number of values of the group (of pairs for paired data) and of the reference.
    n: (f64, f64),
    /// Means of the group and of the reference (geometric means for a ratio).
    means: (f64, f64),
    /// The two-tailed t test, on the scale of the test, with the interval at 1 − 2α.
    test: TTest,
    /// The one-sided tests against the margins.
    against: ttest::MarginTests,
    residuals: Vec<f64>,
}

/// Values minus a common value, or logarithms of their ratios to it: neither the difference nor
/// the ratio depends on it, and values that share many leading digits keep their digits.
fn centered(values: &[f64], s: f64, ratio: bool) -> Vec<f64> {
    if ratio {
        variance_stats::log10_relative(values, s)
    } else {
        values.iter().map(|v| v - s).collect()
    }
}

/// Mean in the units of the data: arithmetic, or geometric for a ratio.
fn shown_mean(values: &[f64], ratio: bool) -> f64 {
    if !ratio {
        return mean(values);
    }
    let s = values.first().copied().unwrap_or(f64::NAN);
    s * 10f64.powf(mean(&variance_stats::log10_relative(values, s)))
}

/// Values minus their mean.
fn deviations(values: &[f64]) -> Vec<f64> {
    let m = mean(values);
    values.iter().map(|v| v - m).collect()
}

/// Compares `group` with the reference group, or with the reference value `mu`.
fn compare(
    input: &AnalysisInput<'_>,
    q: &Question<'_>,
    group: &Group,
    reference: Option<&Group>,
    mu: f64,
) -> Result<Comparison, String> {
    let conf = q.confidence();
    let positive = |v: &[f64]| !q.ratio || v.iter().all(|x| *x > 0.0);
    let refused = "a ratio needs positive values".to_string();
    let (test, n, means, residuals) = match reference {
        None => {
            if !positive(&group.values) || !positive(&[mu]) {
                return Err(refused);
            }
            let d = centered(&group.values, mu, q.ratio);
            let t = ttest::one_sample(&d, 0.0, Tail::Two, conf).map_err(|e| e.to_string())?;
            let n = group.values.len() as f64;
            (t, (n, f64::NAN), (shown_mean(&group.values, q.ratio), mu), deviations(&d))
        }
        Some(r) if q.design == "paired" => {
            let (a, b) = paired(input.table, r.dataset, group.dataset);
            if !positive(&a) || !positive(&b) {
                return Err(refused);
            }
            let s = a.first().copied().unwrap_or(1.0);
            let (la, lb) = (centered(&a, s, q.ratio), centered(&b, s, q.ratio));
            let t = ttest::paired(&la, &lb, Tail::Two, conf).map_err(|e| e.to_string())?;
            let d: Vec<f64> = la.iter().zip(&lb).map(|(x, y)| y - x).collect();
            let n = a.len() as f64;
            let means = (shown_mean(&b, q.ratio), shown_mean(&a, q.ratio));
            (t, (n, n), means, deviations(&d))
        }
        Some(r) if r.from_summary || group.from_summary => {
            let t = ttest::unpaired_summary(r.summary, group.summary, q.welch, Tail::Two, conf)
                .map_err(|e| e.to_string())?;
            let n = (group.summary.n, r.summary.n);
            (t, n, (group.summary.mean, r.summary.mean), Vec::new())
        }
        Some(r) => {
            if !positive(&r.values) || !positive(&group.values) {
                return Err(refused);
            }
            let s = r.values.first().copied().unwrap_or(1.0);
            let (la, lb) = (centered(&r.values, s, q.ratio), centered(&group.values, s, q.ratio));
            let (sa, sb) = (SummaryData::from_values(&la), SummaryData::from_values(&lb));
            let t = ttest::unpaired_summary(sa, sb, q.welch, Tail::Two, conf)
                .map_err(|e| e.to_string())?;
            let means = (shown_mean(&group.values, q.ratio), shown_mean(&r.values, q.ratio));
            (t, (sb.n, sa.n), means, deviations(&lb))
        }
    };
    let against = margin_tests(test.difference, test.se, test.df, q.margins());
    Ok(Comparison { name: group.name.clone(), n, means, test, against, residuals })
}

/// Runs the analysis *Equivalence and Non-Inferiority Tests*.
pub(super) fn run_equivalence(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let q = Question::read(input.params)?;
    let all = groups(input);
    let one_sample = q.design == "one_sample";
    need_groups(&all, if one_sample { 1 } else { 2 })?;
    if all.iter().any(|g| g.from_summary) && (q.ratio || q.design != "unpaired") {
        return Err(input_err(
            "means entered with their SD and N can only be compared as independent groups, on the difference of the means",
        ));
    }
    let chosen = crate::input::dataset_param(input, "reference", 0);
    let reference = if one_sample {
        None
    } else {
        Some(all.iter().position(|g| g.dataset == chosen).unwrap_or(0))
    };
    let mu = input.params.f64("mu", 0.0);
    let tested: Vec<&Group> =
        all.iter().enumerate().filter(|(i, _)| Some(*i) != reference).map(|(_, g)| g).collect();
    let reference = reference.map(|i| &all[i]);
    let rows: Vec<Result<Comparison, String>> =
        tested.iter().map(|g| compare(input, &q, g, reference, mu)).collect();
    // When no comparison can be made, what prevents the first one is an error of the analysis.
    if let (Some(Err(e)), true) = (rows.first(), rows.iter().all(Result::is_err)) {
        return Err(input_err(e.clone()));
    }
    let names: Vec<String> = tested.iter().map(|g| g.name.clone()).collect();
    let mut book = ResultBook {
        tabs: vec![main_tab(input, &q, &names, &rows, reference, mu)],
        ..Default::default()
    };
    let done: Vec<&Comparison> = rows.iter().flatten().collect();
    if !done.is_empty() && done.iter().all(|c| !c.residuals.is_empty()) {
        let mut residuals: Vec<f64> = done.iter().flat_map(|c| c.residuals.clone()).collect();
        if let Some(r) = reference.filter(|_| q.design == "unpaired") {
            let s = r.values.first().copied().unwrap_or(1.0);
            residuals.splice(0..0, deviations(&centered(&r.values, s, q.ratio)));
        }
        residuals_tab(&mut book, &residuals, q.alpha);
    }
    let effects: Vec<(f64, Interval)> =
        done.iter().map(|c| (q.shown(c.test.difference), q.shown_interval(c.test.ci))).collect();
    if !effects.is_empty() {
        let labels: Vec<String> = done.iter().map(|c| c.name.clone()).collect();
        let what = if q.ratio { "Ratio to the reference" } else { "Difference from the reference" };
        book.outputs.push(OutputTable {
            name: format!("Forest plot: {} ({})", what.to_lowercase(), ci_label(q.confidence())),
            table: crate::regression::forest_table(&labels, &effects, what),
        });
    }
    book.tabs.extend(story(input.params, &q, &done, reference, mu));
    Ok(book)
}

/// The main tab: one column per group compared with the reference.
fn main_tab(
    input: &AnalysisInput<'_>,
    q: &Question<'_>,
    names: &[String],
    rows: &[Result<Comparison, String>],
    reference: Option<&Group>,
    mu: f64,
) -> ResultTab {
    let mut tab = ResultTab::new("Equivalence results", names.to_vec());
    let cell = |f: &dyn Fn(&Comparison) -> ResultValue| -> Vec<ResultValue> {
        rows.iter().map(|r| r.as_ref().map_or_else(|e| txt(e.clone()), f)).collect()
    };
    let every = |v: &ResultValue| vec![v.clone(); names.len()];
    tab.row("Input table", every(&txt(input.input_name)));
    let mean_label = if q.ratio { "Geometric mean" } else { "Mean" };
    let is_paired = q.design == "paired";
    if let Some(r) = reference {
        tab.row("Reference group", every(&txt(r.name.clone())));
        tab.row(format!("{mean_label} of the reference"), cell(&|c| num(c.means.1)));
        tab.row(format!("{mean_label} of the group"), cell(&|c| num(c.means.0)));
        if is_paired {
            tab.row("Number of pairs", cell(&|c| int(c.n.0 as usize)));
        } else {
            tab.row("Number of values of the reference", cell(&|c| num(c.n.1)));
            tab.row("Number of values of the group", cell(&|c| num(c.n.0)));
        }
    } else {
        tab.row("Reference value", every(&num(mu)));
        tab.row(format!("{mean_label} of the group"), cell(&|c| num(c.means.0)));
        tab.row("Number of values of the group", cell(&|c| num(c.n.0)));
    }
    tab.header("Size of the effect");
    if q.ratio {
        tab.row("Ratio (group / reference)", cell(&|c| num(q.shown(c.test.difference))));
    } else {
        tab.row("Difference (group - reference)", cell(&|c| num(c.test.difference)));
        tab.row("Standard error of the difference", cell(&|c| num(c.test.se)));
    }
    tab.row(ci_label(q.confidence()), cell(&|c| ci(q.shown_interval(c.test.ci))));
    tab.row("df", cell(&|c| num(c.test.df)));
    let alpha = q.alpha;
    if let (Some(l), Some(u)) = (q.lower, q.upper) {
        tab.header("Equivalence (two one-sided t tests)");
        tab.row("Equivalence margins", every(&ci(Interval::new(l, u))));
        tab.row("t against the lower margin", cell(&|c| num(c.against.t_lower)));
        tab.row("P value against the lower margin", cell(&|c| p(c.against.p_lower)));
        tab.row("t against the upper margin", cell(&|c| num(c.against.t_upper)));
        tab.row("P value against the upper margin", cell(&|c| p(c.against.p_upper)));
        tab.row("P value of the test (larger of the two)", cell(&|c| p(c.against.p)));
        tab.row(format!("Equivalent at α = {alpha}"), cell(&|c| significant(c.against.p, alpha)));
    } else {
        tab.header("Non-inferiority (one-sided t test)");
        let margin = q.lower.or(q.upper).unwrap_or(f64::NAN);
        tab.row("Non-inferiority margin", every(&num(margin)));
        let lower = q.lower.is_some();
        tab.row(
            "t against the margin",
            cell(&|c| num(if lower { c.against.t_lower } else { c.against.t_upper })),
        );
        tab.row("P value of the test", cell(&|c| p(c.against.p)));
        tab.row(format!("Non-inferior at α = {alpha}"), cell(&|c| significant(c.against.p, alpha)));
    }
    tab.header("Usual test of a difference (two-tailed t test)");
    tab.row("t", cell(&|c| num(c.test.t)));
    tab.row("P value", cell(&|c| p(c.test.p)));
    tab.row(format!("Different at α = {alpha}"), cell(&|c| significant(c.test.p, alpha)));
    tab
}

/// Narrative results: for each group, the effect with its interval, the decision of the test,
/// and what it means together with the usual test of a difference.
fn story(
    params: &ParamSet,
    q: &Question<'_>,
    done: &[&Comparison],
    reference: Option<&Group>,
    mu: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(params);
    let digits = read_output(params).0;
    let f = |v: f64| format_sig(v, digits);
    let to = reference.map_or_else(|| f(mu), |r| r.name.clone());
    let equivalence = q.lower.is_some() && q.upper.is_some();
    let level = ci_label(q.confidence()).replace(" CI", " confidence interval");
    for c in done {
        let shown = with_effect(q, c, &level, digits);
        let (region, short) = match (q.lower, q.upper) {
            (Some(l), Some(u)) => {
                (format!("between {} and {}", f(l), f(u)), format!("equivalent to {to}"))
            }
            (Some(l), None) => (format!("above {}", f(l)), format!("not inferior to {to}")),
            (_, u) => {
                (format!("below {}", f(u.unwrap_or(f64::NAN))), format!("not inferior to {to}"))
            }
        };
        n.question(format!("Is {} {short}?", c.name));
        n.say(shown);
        let shows = n.significant(c.against.p);
        let differs = n.significant(c.test.p);
        n.say(if shows {
            format!(
                "{} The whole interval lies {region}: {} is {short} within this margin.",
                n.p_value(c.against.p),
                c.name
            )
        } else {
            format!(
                "{} The interval goes beyond the margin (the effect had to lie {region}): the data do not show that {} is {short}.",
                n.p_value(c.against.p),
                c.name
            )
        });
        n.say(match (shows, differs) {
            (true, true) => "The usual test also finds a difference: it exists, but it is too small to matter given the margin.",
            (true, false) => "The usual test finds no difference, which agrees.",
            (false, true) => "The usual test finds a difference.",
            (false, false) if equivalence => {
                "The usual test finds no difference either: the data are inconclusive, and the absence of a significant difference is not evidence of equivalence. A larger study would be needed."
            }
            (false, false) => {
                "The usual test finds no difference either: the data are inconclusive. A larger study would be needed."
            }
        });
    }
    n.finish()
}

/// Sentence of the effect of one group with its confidence interval.
fn with_effect(q: &Question<'_>, c: &Comparison, level: &str, digits: usize) -> String {
    let i = q.shown_interval(c.test.ci);
    let value = crate::narrative::with_interval(
        q.shown(c.test.difference),
        Some((i.lower, i.upper)),
        level,
        digits,
    );
    if q.ratio {
        format!("The ratio of {} to the reference is {value}.", c.name)
    } else {
        format!("The difference between {} and the reference is {value}.", c.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margins_must_be_chosen_and_ordered() {
        let mut params = crate::spec::defaults(&equivalence_params());
        let refused = |p: &ParamSet| Question::read(p).err().map(|e| e.to_string());
        assert!(refused(&params).unwrap().contains("enter the equivalence margins"));
        params.set_f64("lower", -2.0);
        params.set_f64("upper", 3.0);
        assert!(refused(&params).is_none());
        params.set_str("goal", "higher");
        assert!(refused(&params).is_none());
        params.set_f64("lower", 0.0);
        assert!(refused(&params).unwrap().contains("non-inferiority margin"));
        params.set_str("scale", "ratio");
        params.set_str("goal", "equivalence");
        let q = Question::read(&params).unwrap();
        assert_eq!((q.lower, q.upper), (Some(0.8), Some(1.25)));
        let m = q.margins();
        // 0.80 and 1.25 are symmetric on the logarithms.
        assert!((m.lower.unwrap() + m.upper.unwrap()).abs() < 1e-15);
    }

    #[test]
    fn options_that_do_not_apply_are_greyed_out() {
        let specs = equivalence_params();
        let disabled = |params: &ParamSet| -> Vec<&str> {
            specs.iter().filter(|s| s.is_disabled(params)).map(|s| s.key).collect()
        };
        let mut params = crate::spec::defaults(&specs);
        assert_eq!(disabled(&params), ["mu", "ratio_lower", "ratio_upper"]);
        params.set_str("design", "one_sample");
        params.set_str("goal", "lower");
        assert_eq!(
            disabled(&params),
            ["reference", "variances", "lower", "ratio_lower", "ratio_upper"]
        );
    }
}
