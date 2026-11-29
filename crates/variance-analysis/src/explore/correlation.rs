//! Correlation (Pearson or Spearman) between data sets, as a matrix or for pairs.

use crate::build::{ci, ci_label, int, num, p, significant, stars};
use crate::input::{XySet, is_categorical, mv_numeric, xy_sets};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, tail_param,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::TableKind;
use variance_stats::Tail;
use variance_stats::correlation::{Correlation, pearson, spearman};

// ------------------------------------------------------------------ correlation
/// The options of the analysis *Correlation*.
pub(super) fn correlation_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "method",
            "Correlation coefficient",
            "Options",
            ParamKind::Choice {
                default: "pearson",
                options: &[
                    ("pearson", "Pearson (assume Gaussian distribution)"),
                    ("spearman", "Spearman (nonparametric)"),
                ],
            },
        ),
        ParamSpec::new(
            "missing",
            "Missing values",
            "Options",
            ParamKind::Choice {
                default: "pairwise",
                options: &[
                    ("pairwise", "Use all available pairs for each correlation"),
                    ("listwise", "Delete the entire row if any value is missing"),
                ],
            },
        ),
        tail_param(),
        confidence_param(),
        alpha_param(),
    ]
}

/// Runs the analysis *Correlation*.
pub(super) fn run_correlation(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let coef = Coefficient::read(input);
    let alpha = input.params.f64("alpha", 0.05);
    if t.kind == TableKind::XY {
        return Ok(xy_correlations(input, coef, alpha));
    }
    let (names, vars): (Vec<String>, Vec<Vec<f64>>) = if t.kind == TableKind::MultipleVariables {
        let ds: Vec<usize> =
            input.datasets.iter().copied().filter(|&d| !is_categorical(t, d)).collect();
        (
            ds.iter().map(|&d| t.datasets[d].title.clone()).collect(),
            ds.iter().map(|&d| mv_numeric(t, d)).collect(),
        )
    } else {
        (
            input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect(),
            input
                .datasets
                .iter()
                .map(|&d| {
                    (0..t.n_rows)
                        .map(|r| crate::input::row_value(t, d, r).unwrap_or(f64::NAN))
                        .collect()
                })
                .collect(),
        )
    };
    if vars.len() < 2 {
        return Err(input_err("correlation needs at least two variables"));
    }
    let listwise = input.params.str("missing", "pairwise") == "listwise";
    let data: Vec<Vec<f64>> = if listwise {
        let n = vars[0].len();
        let keep: Vec<usize> = (0..n)
            .filter(|&i| vars.iter().all(|v| v.get(i).is_some_and(|x| x.is_finite())))
            .collect();
        vars.iter().map(|v| keep.iter().map(|&i| v[i]).collect()).collect()
    } else {
        vars
    };
    Ok(matrices(&names, &data, coef))
}

/// The correlation coefficient asked for, with the tail of its test and the level of its
/// confidence interval.
#[derive(Clone, Copy)]
struct Coefficient {
    /// Spearman's rank correlation rather than Pearson's.
    spearman: bool,
    tail: Tail,
    conf: f64,
}

impl Coefficient {
    /// Reads the coefficient, the tail of the test and the confidence level.
    fn read(input: &AnalysisInput<'_>) -> Self {
        Self {
            spearman: input.params.str("method", "pearson") == "spearman",
            tail: crate::spec::read_tail(input.params),
            conf: read_confidence(input.params),
        }
    }

    /// The correlation of `x` and `y`.
    fn of(self, x: &[f64], y: &[f64]) -> variance_stats::StatsResult<Correlation> {
        if self.spearman {
            spearman(x, y, self.tail, self.conf)
        } else {
            pearson(x, y, self.tail, self.conf)
        }
    }

    /// The name of the coefficient, which also names its tab.
    fn name(self) -> &'static str {
        if self.spearman { "Spearman r" } else { "Pearson r" }
    }
}

/// The correlation of X and Y in each data set of an XY table, with the narrative results.
fn xy_correlations(input: &AnalysisInput<'_>, coef: Coefficient, alpha: f64) -> ResultBook {
    let sets = xy_sets(input.table, &input.datasets, true);
    let rs: Vec<_> = sets.iter().map(|s| coef.of(&s.x, &s.y).ok()).collect();
    let mut book = ResultBook::default();
    book.tabs.push(xy_tab(&sets, &rs, coef, alpha));
    book.tabs.extend(xy_story(input, &sets, &rs, coef));
    book
}

/// The coefficient of each data set (`rs`, `None` when it cannot be computed) with its
/// confidence interval and test.
fn xy_tab(sets: &[XySet], rs: &[Option<Correlation>], coef: Coefficient, alpha: f64) -> ResultTab {
    let mut tab = ResultTab::new(coef.name(), sets.iter().map(|s| s.name.clone()).collect());
    let row = |f: &dyn Fn(&Correlation) -> ResultValue| -> Vec<ResultValue> {
        rs.iter().map(|r| r.as_ref().map_or(ResultValue::Empty, f)).collect()
    };
    tab.row("r", row(&|c| num(c.r)));
    tab.row(ci_label(coef.conf), row(&|c| ci(c.ci)));
    tab.row("R squared", row(&|c| num(c.r_squared)));
    tab.row("P value", row(&|c| p(c.p)));
    tab.row("Significance code", row(&|c| stars(c.p)));
    tab.row(format!("Significant correlation (alpha={alpha})?"), row(&|c| significant(c.p, alpha)));
    tab.row("Number of XY pairs", row(&|c| int(c.n)));
    tab
}

/// Narrative results: whether X and Y are correlated in each data set.
fn xy_story(
    input: &AnalysisInput<'_>,
    sets: &[XySet],
    rs: &[Option<Correlation>],
    coef: Coefficient,
) -> Option<ResultTab> {
    let t = input.table;
    let spear = coef.spearman;
    let mut n = crate::narrative::Narrative::new(input.params);
    let digits = crate::spec::read_output(input.params).0;
    let level = ci_label(coef.conf).replace(" CI", " confidence interval");
    let method = if spear { "Spearman" } else { "Pearson" };
    let x = if t.x_title.trim().is_empty() { "X" } else { t.x_title.as_str() };
    for (s, c) in sets.iter().zip(rs) {
        let Some(c) = c else { continue };
        n.question(format!("Are {x} and {} correlated? ({method} correlation)", s.name));
        let r =
            crate::narrative::with_interval(c.r, Some((c.ci.lower, c.ci.upper)), &level, digits);
        n.say(if spear {
            format!("Spearman r = {r}.")
        } else {
            format!(
                "Pearson r = {r}; the two variables share {} of their variance (R squared = {}).",
                crate::narrative::percent(c.r_squared),
                variance_core::format::format_sig(c.r_squared, digits)
            )
        });
        n.test(
            c.p,
            "the two variables were not correlated in the population",
            "a correlation at least this strong",
            "The correlation is",
        );
    }
    n.finish()
}

/// The matrices of the coefficients, P values and confidence intervals of every pair of
/// variables, with the coefficients in a table ready for a heat map.
fn matrices(names: &[String], data: &[Vec<f64>], coef: Coefficient) -> ResultBook {
    let conf = coef.conf;
    let k = data.len();
    let mut rm = ResultTab::new(coef.name(), names.to_vec());
    let mut pm = ResultTab::new("P values", names.to_vec());
    let mut cm = ResultTab::new(format!("{} of r", ci_label(conf)), names.to_vec());
    let mut heat: Vec<(String, Vec<f64>)> =
        names.iter().map(|n| (n.clone(), vec![f64::NAN; k])).collect();
    for i in 0..k {
        let mut rr = Vec::new();
        let mut pr = Vec::new();
        let mut cr = Vec::new();
        for j in 0..k {
            if let Ok(c) = coef.of(&data[i], &data[j]) {
                rr.push(num(c.r));
                pr.push(if i == j { ResultValue::Empty } else { p(c.p) });
                cr.push(if i == j { ResultValue::Empty } else { ci(c.ci) });
                heat[j].1[i] = c.r;
            } else {
                rr.push(ResultValue::Empty);
                pr.push(ResultValue::Empty);
                cr.push(ResultValue::Empty);
            }
        }
        rm.row(names[i].clone(), rr);
        pm.row(names[i].clone(), pr);
        cm.row(names[i].clone(), cr);
    }
    ResultBook {
        tabs: vec![rm, pm, cm],
        outputs: vec![OutputTable {
            name: "Correlation matrix".into(),
            table: crate::build::grouped_table(names, &heat, TableKind::Grouped),
        }],
        ..Default::default()
    }
}
