//! Analysis of covariance (ANCOVA): groups compared after adjustment for a covariate, from an
//! XY table (X = covariate, one data set per group), with the adjusted means, their
//! comparisons and the test of parallel lines.

use super::{f_cells, f_rows, mc_tab, mc_test, residuals_tab};
use crate::build::{ci, ci_label, int, num, p, significant, stars, txt};
use crate::input::{XySet, xy_sets};
use crate::narrative::{Narrative, percent};
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_output,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab};
use variance_stats::ancova::{Ancova, Effect, ancova};
use variance_stats::multcomp::{self, McTest};

/// The multiple comparisons offered, by key: those that only need the differences of the
/// adjusted means and their standard errors.
const MC_TESTS: &[(&str, &str)] = &[
    ("tukey", "Tukey (recommended for all pairs)"),
    ("sidak", "Šídák (recommended against a control)"),
    ("bonferroni", "Bonferroni"),
    ("holm_sidak", "Holm-Šídák"),
    ("hochberg", "Hochberg (step-up)"),
    ("fisher", "Fisher's LSD (no correction)"),
    ("fdr_bky", "FDR, two-stage method of Benjamini, Krieger and Yekutieli"),
    ("fdr_bh", "FDR: Benjamini and Hochberg"),
    ("fdr_by", "FDR: Benjamini and Yekutieli"),
];

/// The options of the analysis *Analysis of Covariance (ANCOVA)*.
pub(super) fn ancova_params() -> Vec<ParamSpec> {
    let tab = "Multiple Comparisons";
    vec![
        ParamSpec::new(
            "replicates",
            "Replicates",
            "Options",
            ParamKind::Choice {
                default: "each",
                options: &[
                    ("each", "Each replicate as a separate point"),
                    ("mean", "The mean of the replicates only"),
                ],
            },
        ),
        ParamSpec {
            help: "The adjusted means are the heights of the parallel lines at this value of the covariate. The differences between them do not depend on it.",
            ..ParamSpec::new(
                "at",
                "Adjusted means computed at",
                "Options",
                ParamKind::Choice {
                    default: "mean",
                    options: &[
                        ("mean", "The mean of the covariate over all the groups"),
                        ("custom", "The value of X below"),
                    ],
                },
            )
        },
        ParamSpec::new(
            "at_value",
            "Value of X",
            "Options",
            ParamKind::Number { default: 0.0, min: -1e300, max: 1e300 },
        )
        .disabled_when(&[("at", &["mean"])]),
        confidence_param(),
        alpha_param(),
        ParamSpec::new(
            "comparisons",
            "Multiple comparisons",
            tab,
            ParamKind::Choice {
                default: "all",
                options: &[
                    ("none", "No multiple comparisons"),
                    ("all", "Every pair of adjusted means"),
                    ("control", "Each adjusted mean against a control group"),
                ],
            },
        ),
        ParamSpec::new("control", "Control group", tab, ParamKind::Dataset(0))
            .disabled_when(&[("comparisons", &["none", "all"])]),
        ParamSpec {
            help: "Tukey's test is meant for all the pairs: against a control group, Šídák's test is used in its place.",
            ..ParamSpec::new(
                "mc_test",
                "Test",
                tab,
                ParamKind::Choice { default: "tukey", options: MC_TESTS },
            )
            .disabled_when(&[("comparisons", &["none"])])
        },
        ParamSpec::new("letters", "Compute compact letter display", tab, ParamKind::Bool(true))
            .disabled_when(&[("comparisons", &["none", "control"])]),
    ]
}

/// Runs the analysis *Analysis of Covariance (ANCOVA)*.
pub(super) fn run_ancova(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);
    let means = input.params.str("replicates", "each") == "mean";
    let sets: Vec<XySet> = xy_sets(input.table, &input.datasets, means)
        .into_iter()
        .filter(|s| !s.x.is_empty())
        .collect();
    if sets.len() < 2 {
        return Err(input_err(
            "the analysis of covariance needs at least two data sets (one per group) with X and Y values",
        ));
    }
    if let Some(s) = sets.iter().find(|s| s.x.len() < 2) {
        return Err(input_err(format!(
            "each group needs at least two points with X and Y ('{}' has only one)",
            s.name
        )));
    }
    let data: Vec<(Vec<f64>, Vec<f64>)> = sets.iter().map(|s| (s.x.clone(), s.y.clone())).collect();
    let fit = ancova(&data)?;
    let at = if input.params.str("at", "mean") == "custom" {
        input.params.f64("at_value", 0.0)
    } else {
        fit.grand_mean_x
    };
    let names: Vec<String> = sets.iter().map(|s| s.name.clone()).collect();
    let mut book = ResultBook {
        tabs: vec![
            main_tab(input, &fit, at, conf, alpha),
            anova_table(&fit),
            means_tab(&fit, &names, at, conf),
        ],
        ..Default::default()
    };
    comparisons(&mut book, input, &fit, &sets, &names, (alpha, conf, at));
    residuals_tab(&mut book, &fit.residuals, alpha);
    let adjusted: Vec<(f64, variance_stats::Interval)> = (0..sets.len())
        .map(|i| {
            let (m, se) = fit.adjusted_mean(i, at);
            (m, fit.interval(m, se, conf))
        })
        .collect();
    book.outputs.push(OutputTable {
        name: format!("Forest plot: adjusted means ({})", ci_label(conf)),
        table: crate::regression::forest_table(&names, &adjusted, "Adjusted mean"),
    });
    book.curves = parallel_lines(&fit, &sets);
    book.tabs.extend(story(input, &fit, &names, at));
    Ok(book)
}

/// The main tab: the test of the groups, the common slope and its test, the test of parallel
/// lines, the goodness of fit and the sizes.
fn main_tab(input: &AnalysisInput<'_>, a: &Ancova, at: f64, conf: f64, alpha: f64) -> ResultTab {
    let mut tab = ResultTab::new("ANCOVA results", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.header("Groups, adjusted for the covariate");
    f_rows(&mut tab, "F", a.group.f, a.group.df, a.df_residual);
    tab.row("P value", vec![p(a.group.p)]);
    tab.row("Significance code", vec![stars(a.group.p)]);
    tab.row(
        format!("Adjusted means differ significantly at α = {alpha}"),
        vec![significant(a.group.p, alpha)],
    );
    tab.row("Partial eta squared", vec![num(a.group.partial_eta2)]);
    tab.header("Covariate");
    tab.row("Common slope", vec![num(a.slope)]);
    tab.row("Standard error of the slope", vec![num(a.se_slope)]);
    tab.row(
        format!("{} of the slope", ci_label(conf)),
        vec![ci(a.interval(a.slope, a.se_slope, conf))],
    );
    f_rows(&mut tab, "F", a.covariate.f, a.covariate.df, a.df_residual);
    tab.row("P value", vec![p(a.covariate.p)]);
    tab.row("Significance code", vec![stars(a.covariate.p)]);
    tab.row("Partial eta squared", vec![num(a.covariate.partial_eta2)]);
    tab.header("Parallel lines (equal slopes)");
    if let Some(s) = a.slopes {
        f_rows(&mut tab, "F", s.f, s.df1, s.df2);
        tab.row("P value", vec![p(s.p)]);
        tab.row("Significance code", vec![stars(s.p)]);
        tab.row(
            format!("Slopes differ significantly at α = {alpha}"),
            vec![significant(s.p, alpha)],
        );
    } else {
        tab.row("P value", vec![txt("Not enough points to compare the slopes")]);
    }
    tab.header("Goodness of Fit");
    tab.row("R squared", vec![num(a.r_squared)]);
    tab.row("SD of the residuals", vec![num(a.ms_residual().sqrt())]);
    tab.header("Data summary");
    tab.row("Number of groups", vec![int(a.groups.len())]);
    tab.row("Number of points", vec![int(a.n)]);
    tab.row("Adjusted means computed at X =", vec![num(at)]);
    tab
}

/// The ANOVA table: each effect adjusted for the other one, and its partial eta squared.
fn anova_table(a: &Ancova) -> ResultTab {
    let mut tab = ResultTab::new(
        "ANCOVA table",
        ["SS", "DF", "MS", "F", "DFd", "P value", "Summary", "Partial eta squared"]
            .map(String::from)
            .to_vec(),
    );
    let mut effect = |name: &str, e: &Effect| {
        let [f, dfd] = f_cells(e.f, a.df_residual);
        tab.row(
            name,
            vec![
                num(e.ss),
                num(e.df),
                num(e.ss / e.df),
                f,
                dfd,
                p(e.p),
                stars(e.p),
                num(e.partial_eta2),
            ],
        );
    };
    effect("Groups", &a.group);
    effect("Covariate", &a.covariate);
    tab.row("Residual", vec![num(a.ss_residual), num(a.df_residual), num(a.ms_residual())]);
    tab.row("Total", vec![num(a.ss_total), num(a.n as f64 - 1.0)]);
    tab
}

/// The adjusted mean of each group, next to its raw mean, its mean covariate and the slope of
/// its own line.
fn means_tab(a: &Ancova, names: &[String], at: f64, conf: f64) -> ResultTab {
    let mut tab = ResultTab::new(
        "Adjusted means",
        vec![
            "Number of points".into(),
            "Mean of X".into(),
            "Mean of Y".into(),
            "Adjusted mean".into(),
            "Standard error".into(),
            ci_label(conf),
            "Slope of the group alone".into(),
        ],
    );
    for (i, (name, g)) in names.iter().zip(&a.groups).enumerate() {
        let (m, se) = a.adjusted_mean(i, at);
        tab.row(
            name.clone(),
            vec![
                int(g.n),
                num(g.mean_x),
                num(g.mean_y),
                num(m),
                num(se),
                ci(a.interval(m, se, conf)),
                num(g.slope),
            ],
        );
    }
    tab
}

/// The multiple comparisons of the adjusted means asked for by the options, with the
/// significance and confidence levels and the value of the covariate `(alpha, conf, at)`.
fn comparisons(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    a: &Ancova,
    sets: &[XySet],
    names: &[String],
    (alpha, conf, at): (f64, f64, f64),
) {
    let datasets: Vec<usize> = sets.iter().map(|s| s.dataset).collect();
    let against_control = input.params.str("comparisons", "all") == "control";
    let pairs = match input.params.str("comparisons", "all") {
        "none" => return,
        "control" => {
            let chosen = crate::input::dataset_param(input, "control", datasets[0]);
            let control = datasets.iter().position(|&d| d == chosen).unwrap_or(0);
            multcomp::vs_control(sets.len(), control)
        }
        _ => multcomp::all_pairs(sets.len()),
    };
    let test = match mc_test(input.params.str("mc_test", "tukey")) {
        McTest::Tukey if against_control => McTest::Sidak,
        t => t,
    };
    let estimates: Vec<(usize, usize, f64, f64, f64)> = pairs
        .iter()
        .map(|&(i, j)| {
            let (d, se) = a.difference(i, j);
            (i, j, d, se, a.df_residual)
        })
        .collect();
    let comps = multcomp::compare_contrasts(&estimates, sets.len(), test, alpha, conf);
    let letters = !against_control && input.params.bool("letters", true);
    mc_tab(book, "Multiple comparisons", (names, &datasets), &comps, test, conf, letters);
    if let Some(details) = book.tabs.iter_mut().find(|t| t.name == "Multiple comparisons (details)")
    {
        for (row, c) in details.rows.iter_mut().zip(&comps) {
            for (cell, group) in row.cells.iter_mut().zip([c.i, c.j]) {
                *cell = num(a.adjusted_mean(group, at).0);
            }
        }
    }
    // Brackets and letters sit above the groups of a column graph; the graph of this analysis
    // is an XY graph, where the groups are lines.
    book.comparisons.clear();
    book.letters.clear();
}

/// The parallel lines fitted, each across the range of X of its group.
fn parallel_lines(a: &Ancova, sets: &[XySet]) -> Vec<Curve> {
    sets.iter()
        .enumerate()
        .map(|(i, s)| {
            let (lo, hi) =
                s.x.iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
            Curve {
                name: format!("{} line", s.name),
                dataset: Some(s.dataset),
                points: [lo, hi].iter().map(|&x| (x, a.adjusted_mean(i, x).0)).collect(),
                ..Default::default()
            }
        })
        .collect()
}

/// Narrative results: are the lines parallel, do the adjusted means differ, does the covariate
/// matter.
fn story(input: &AnalysisInput<'_>, a: &Ancova, names: &[String], at: f64) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let digits = read_output(input.params).0;
    let f = |v: f64| format_sig(v, digits);
    let not_parallel = a.slopes.is_some_and(|s| n.significant(s.p));
    n.question("Is the effect of the covariate the same in every group?");
    if let Some(s) = a.slopes {
        n.test(
            s.p,
            "the lines of the groups were parallel in the populations",
            "slopes at least this different",
            "The difference between the slopes is",
        );
        if not_parallel {
            n.say(
                "The gap between the groups therefore changes with the covariate, and a single \
                 adjusted difference does not describe it: look at the graph, and compare the \
                 groups over ranges of X.",
            );
        }
    } else {
        n.say("There are not enough points to compare the slopes of the groups.");
    }
    n.question(format!("Do the {} groups differ, once adjusted for the covariate?", names.len()));
    let shown: Vec<String> = (0..names.len())
        .map(|i| format!("{}: {}", names[i], f(a.adjusted_mean(i, at).0)))
        .collect();
    n.say(format!("Adjusted means at X = {}: {}.", f(at), shown.join("; ")));
    n.test(
        a.group.p,
        "all the groups had the same mean at a given value of the covariate",
        "differences this large (or larger)",
        "The differences between the adjusted means are",
    );
    n.question("Does the covariate explain the response?");
    n.say(format!(
        "Within the groups, Y changes by {} for each unit of X (common slope); the covariate accounts for {} of the variation the groups leave unexplained.",
        f(a.slope),
        percent(a.covariate.partial_eta2)
    ));
    n.test(
        a.covariate.p,
        "Y did not depend on X within the groups",
        "a slope at least this far from zero",
        "The effect of the covariate is",
    );
    n.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_that_do_not_apply_are_greyed_out() {
        let specs = ancova_params();
        let find = |key: &str| specs.iter().find(|s| s.key == key).unwrap();
        let mut params = crate::spec::defaults(&specs);
        assert!(find("at_value").is_disabled(&params) && find("control").is_disabled(&params));
        assert!(!find("letters").is_disabled(&params));
        params.set_str("at", "custom");
        params.set_str("comparisons", "control");
        assert!(!find("at_value").is_disabled(&params) && !find("control").is_disabled(&params));
        assert!(find("letters").is_disabled(&params));
    }
}
