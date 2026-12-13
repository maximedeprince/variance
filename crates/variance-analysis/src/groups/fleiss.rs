//! Fleiss' kappa: agreement between several raters who classify the same subjects into the
//! same categories, beyond the agreement expected by chance.

use super::kappa::landis_koch;
use crate::build::{ci, ci_label, int, num, p, stars, txt};
use crate::input::rater_variables;
use crate::narrative::{Narrative, percent};
use crate::spec::{ParamSpec, confidence_param, read_confidence, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{ResultBook, ResultTab, ResultValue};
use variance_stats::agreement::{FleissKappa, fleiss_kappa};

/// The options of the analysis *Fleiss' Kappa (Several Raters)*.
pub(super) fn fleiss_params() -> Vec<ParamSpec> {
    vec![confidence_param()]
}

/// The ratings of a multiple-variables table, one variable per rater: the categories used
/// and, for each subject rated by every rater, the number of ratings in each category.
struct Ratings {
    /// Number of raters (variables).
    raters: usize,
    categories: Vec<String>,
    counts: Vec<Vec<f64>>,
    /// Subjects with at least one rating but not rated by every rater (left out).
    incomplete: usize,
}

/// Reads the ratings of the selected variables (row labels excepted): text or numbers, each
/// distinct value being a category. The categories follow the order of the levels of the
/// variables, or the numerical order when they are all numbers.
fn read_ratings(input: &AnalysisInput<'_>) -> AnalysisResult<Ratings> {
    let t = input.table;
    let raters = rater_variables(t, &input.datasets);
    if raters.len() < 2 {
        return Err(input_err("Fleiss' kappa needs at least two variables (one column per rater)"));
    }
    let mut rows = Vec::new();
    let mut incomplete = 0;
    for r in 0..t.used_rows() {
        let ratings: Vec<Option<String>> = raters.iter().map(|&d| t.category(d, r)).collect();
        if ratings.iter().all(Option::is_some) {
            rows.push(ratings.into_iter().flatten().collect::<Vec<_>>());
        } else if ratings.iter().any(Option::is_some) {
            incomplete += 1;
        }
    }
    if rows.is_empty() {
        return Err(input_err("no subject is rated by every rater"));
    }
    let mut categories: Vec<String> = Vec::new();
    for &d in &raters {
        for level in t.levels(d) {
            if !categories.contains(&level) && rows.iter().any(|row| row.contains(&level)) {
                categories.push(level);
            }
        }
    }
    let numbers: Option<Vec<f64>> = categories.iter().map(|c| c.trim().parse().ok()).collect();
    if let Some(numbers) = numbers {
        let mut pairs: Vec<(f64, String)> = numbers.into_iter().zip(categories).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        categories = pairs.into_iter().map(|(_, c)| c).collect();
    }
    let counts = rows
        .iter()
        .map(|row| {
            categories.iter().map(|c| row.iter().filter(|x| *x == c).count() as f64).collect()
        })
        .collect();
    Ok(Ratings { raters: raters.len(), categories, counts, incomplete })
}

/// Runs the analysis *Fleiss' Kappa (Several Raters)*.
pub(super) fn run_fleiss(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let ratings = read_ratings(input)?;
    let conf = read_confidence(input.params);
    let r = fleiss_kappa(&ratings.counts, conf)?;
    let mut tab = ResultTab::new("Kappa", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.header("Agreement");
    tab.row("Observed agreement", vec![num(r.observed)]);
    tab.row("Agreement expected by chance", vec![num(r.expected)]);
    tab.row("Kappa", vec![num(r.kappa)]);
    tab.row(format!("{} of kappa", ci_label(conf)), vec![ci(r.ci)]);
    tab.row("Strength of agreement (Landis and Koch, 1977)", vec![txt(landis_koch(r.kappa))]);
    tab.header("Test of kappa = 0");
    tab.row("Standard error if kappa = 0", vec![num(r.se0)]);
    tab.row("z", vec![num(r.z)]);
    tab.row("P value (two-tailed)", vec![p(r.p)]);
    tab.row("Significance code", vec![stars(r.p)]);
    tab.header("Sample size");
    tab.row("Number of subjects", vec![int(r.subjects)]);
    tab.row("Subjects left out (a rating is missing)", vec![int(ratings.incomplete)]);
    tab.row("Number of raters", vec![int(ratings.raters)]);
    tab.row("Number of categories", vec![int(ratings.categories.len())]);
    let mut each = ResultTab::new(
        "Each category",
        vec![
            "Proportion of ratings".into(),
            "Kappa".into(),
            "Standard error if kappa = 0".into(),
            "z".into(),
            "P value (two-tailed)".into(),
            "Significance code".into(),
        ],
    );
    for (name, c) in ratings.categories.iter().zip(&r.categories) {
        each.row(
            name.as_str(),
            vec![num(c.proportion), num(c.kappa), num(c.se0), num(c.z), p(c.p), stars(c.p)],
        );
    }
    let mut book = ResultBook { tabs: vec![tab, each], ..Default::default() };
    book.tabs.extend(fleiss_story(&r, &ratings, input, conf));
    Ok(book)
}

/// Narrative results: the agreement, kappa with its interval and its test, and the
/// categories on which the raters agree best and least.
fn fleiss_story(
    r: &FleissKappa,
    ratings: &Ratings,
    input: &AnalysisInput<'_>,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let f = |v: f64| format_sig(v, read_output(input.params).0);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question(format!("How well do the {} raters agree, beyond chance?", ratings.raters));
    n.say(format!(
        "For a subject, {} of the pairs of ratings agree on average, where {} would be expected by chance alone.",
        percent(r.observed),
        percent(r.expected)
    ));
    let interval = if let ResultValue::Interval(a, b) = ci(r.ci) {
        format!(" ({level}: {} to {})", f(a), f(b))
    } else {
        String::new()
    };
    n.say(format!(
        "Kappa = {}{interval}: agreement {} on the scale of Landis and Koch (1977).",
        f(r.kappa),
        landis_koch(r.kappa).to_lowercase()
    ));
    n.test(
        r.p,
        "the raters agreed only by chance",
        "a kappa at least this far from 0",
        "The agreement beyond chance is",
    );
    let ranked: Vec<(&String, f64)> = ratings
        .categories
        .iter()
        .zip(&r.categories)
        .filter(|(_, c)| c.kappa.is_finite())
        .map(|(name, c)| (name, c.kappa))
        .collect();
    let best = ranked.iter().max_by(|a, b| a.1.total_cmp(&b.1));
    let worst = ranked.iter().min_by(|a, b| a.1.total_cmp(&b.1));
    if let (Some(best), Some(worst)) = (best, worst)
        && ranked.len() > 2
        && best.1 > worst.1
    {
        n.say(format!(
            "The raters agree best on the category {} (kappa = {}) and least on the category {} (kappa = {}).",
            best.0,
            f(best.1),
            worst.0,
            f(worst.1)
        ));
    }
    n.finish()
}
