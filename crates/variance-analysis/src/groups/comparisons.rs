//! Multiple comparisons after an ANOVA: the tests offered (Tukey, Šídák, Dunnett, FDR…),
//! their parameters, and the tab of the comparisons.

use crate::build::{ci, ci_label, num, p, stars, txt};
use crate::spec::{ParamKind, ParamSpec};
use variance_core::results::{OutputTable, PlotComparison, ResultBook, ResultTab, ResultValue};
use variance_stats::Interval;
use variance_stats::multcomp::{Comparison, LetterStyle, McTest, compact_letters};
use variance_stats::padjust::PAdjust;

// ------------------------------------------------------------------ shared multiple comparisons
/// The multiple comparisons tests offered, by key.
const MC_TESTS: &[(&str, &str)] = &[
    ("tukey", "Tukey (recommended for all pairs)"),
    ("sidak", "Šídák"),
    ("bonferroni", "Bonferroni"),
    ("holm_sidak", "Holm-Šídák"),
    ("hochberg", "Hochberg (step-up)"),
    ("dunnett", "Dunnett (compare with control)"),
    ("fisher", "Fisher's LSD (no correction)"),
    ("newman_keuls", "Newman-Keuls (discouraged)"),
    ("games_howell", "Games-Howell (unequal SDs)"),
    ("dunnett_t3", "Dunnett T3 (unequal SDs)"),
    ("fdr_bky", "FDR, two-stage method of Benjamini, Krieger and Yekutieli"),
    ("fdr_bh", "FDR: Benjamini and Hochberg"),
    ("fdr_by", "FDR: Benjamini and Yekutieli"),
];

/// The options of the multiple comparisons, in the dialog tab `tab`.
pub(super) fn mc_params(tab: &'static str) -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "comparisons",
            "Multiple comparisons",
            tab,
            ParamKind::Choice {
                default: "all",
                options: &[
                    ("none", "No multiple comparisons"),
                    ("all", "Every pair of column means"),
                    ("control", "Each column mean against a control column"),
                    ("trend", "Linear trend of the means across the columns"),
                ],
            },
        ),
        ParamSpec::new("control", "Control column", tab, ParamKind::Dataset(0)),
        ParamSpec::new(
            "mc_test",
            "Test",
            tab,
            ParamKind::Choice { default: "tukey", options: MC_TESTS },
        ),
        ParamSpec::new("letters", "Compute compact letter display", tab, ParamKind::Bool(true)),
    ]
}

/// The multiple comparisons test of a key of [`MC_TESTS`] (Tukey by default).
pub(super) fn mc_test(key: &str) -> McTest {
    match key {
        "sidak" => McTest::Sidak,
        "bonferroni" => McTest::Bonferroni,
        "holm_sidak" => McTest::HolmSidak,
        "hochberg" => McTest::Hochberg,
        "dunnett" => McTest::Dunnett,
        "fisher" => McTest::FisherLsd,
        "newman_keuls" => McTest::NewmanKeuls,
        "games_howell" => McTest::GamesHowell,
        "dunnett_t3" => McTest::DunnettT3,
        "fdr_bky" => McTest::FdrBky,
        "fdr_bh" => McTest::FdrBh,
        "fdr_by" => McTest::FdrBy,
        _ => McTest::Tukey,
    }
}

/// The adjustment of the P values that matches a multiple comparisons test, for the comparisons
/// computed from P values.
pub(super) fn padjust_of(test: McTest) -> PAdjust {
    match test {
        McTest::Bonferroni => PAdjust::Bonferroni,
        McTest::Sidak
        | McTest::Tukey
        | McTest::Dunnett
        | McTest::GamesHowell
        | McTest::DunnettT3
        | McTest::NewmanKeuls => PAdjust::Sidak,
        McTest::HolmSidak => PAdjust::HolmSidak,
        McTest::Hochberg => PAdjust::Hochberg,
        McTest::FisherLsd => PAdjust::None,
        McTest::FdrBky => PAdjust::TwoStageBky,
        McTest::FdrBh => PAdjust::BenjaminiHochberg,
        McTest::FdrBy => PAdjust::BenjaminiYekutieli,
    }
}

/// Appends a multiple-comparisons tab and fills the book's comparisons and letters; the
/// groups compared are given by their names and their data sets.
pub(super) fn mc_tab(
    book: &mut ResultBook,
    title: &str,
    (names, datasets): (&[String], &[usize]),
    comps: &[Comparison],
    test: McTest,
    confidence: f64,
    want_letters: bool,
) {
    let q = test.is_fdr();
    let mut cols = vec![
        "Mean Diff.".to_string(),
        ci_label(confidence),
        if q { "Discovery?".into() } else { "Significant?".into() },
        "Summary".into(),
        if q { "q value".into() } else { "Adjusted P Value".into() },
    ];
    if !test.has_ci() {
        cols[1] = "SE of difference".into();
    }
    let mut tab = ResultTab::new(title, cols);
    tab.row(format!("{} multiple comparisons test", test.label()), vec![]);
    for c in comps {
        let ci_cell = if test.has_ci() { c.ci.map_or(ResultValue::Empty, ci) } else { num(c.se) };
        tab.row(
            format!("{} vs. {}", names[c.i], names[c.j]),
            vec![
                num(c.diff),
                ci_cell,
                txt(if c.significant { "Yes" } else { "No" }),
                stars(c.p_adjusted),
                p(c.p_adjusted),
            ],
        );
        book.comparisons.push(PlotComparison {
            a: datasets[c.i],
            b: datasets[c.j],
            row: None,
            p: c.p_adjusted,
        });
    }
    book.tabs.push(tab);
    book.tabs.push(details_tab(title, names, comps));
    // Multiple comparisons CI plot: each mean difference with its confidence interval.
    if test.has_ci() {
        let rows: Vec<(String, (f64, Interval))> = comps
            .iter()
            .filter_map(|c| Some((format!("{} vs. {}", names[c.i], names[c.j]), (c.diff, c.ci?))))
            .collect();
        if !rows.is_empty() {
            let (labels, values): (Vec<String>, Vec<_>) = rows.into_iter().unzip();
            book.outputs.push(OutputTable {
                name: format!("Forest plot: multiple comparisons ({})", ci_label(confidence)),
                table: crate::regression::forest_table(&labels, &values, "Mean Diff."),
            });
        }
    }
    if want_letters && comps.len() == names.len() * (names.len().saturating_sub(1)) / 2 {
        compact_letter_display(book, names, comps);
    }
}

/// The details of each comparison: difference, its standard error, the statistic of the
/// test, its degrees of freedom and the P value before adjustment.
fn details_tab(title: &str, names: &[String], comps: &[Comparison]) -> ResultTab {
    let mut details = ResultTab::new(
        format!("{title} (details)"),
        vec![
            "Mean 1".into(),
            "Mean 2".into(),
            "Mean Diff.".into(),
            "SE of difference".into(),
            "t or q".into(),
            "DF".into(),
            "Unadjusted P".into(),
        ],
    );
    for c in comps {
        details.row(
            format!("{} vs. {}", names[c.i], names[c.j]),
            vec![
                ResultValue::Empty,
                ResultValue::Empty,
                num(c.diff),
                num(c.se),
                num(c.statistic),
                num(c.df),
                p(c.p_unadjusted),
            ],
        );
    }
    details
}

/// Compact letter display of the comparisons of all pairs: groups that share a letter do
/// not differ significantly.
fn compact_letter_display(book: &mut ResultBook, names: &[String], comps: &[Comparison]) {
    let sig: Vec<(usize, usize)> =
        comps.iter().filter(|c| c.significant).map(|c| (c.i, c.j)).collect();
    let order: Vec<usize> = (0..names.len()).collect();
    let letters = compact_letters(names.len(), &sig, &order, LetterStyle::Lower);
    let mut lt = ResultTab::new("Compact letter display", vec!["Letters".into()]);
    for (n, l) in names.iter().zip(&letters) {
        lt.row(n.clone(), vec![txt(l.clone())]);
    }
    book.tabs.push(lt);
    book.letters = letters;
}
