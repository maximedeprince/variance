//! Intraclass correlation: reliability of quantitative ratings given by several raters (or
//! instruments, or occasions) to the same subjects.

use crate::build::{ci, ci_label, int, num, p, stars, txt};
use crate::input::{complete_rows, row_value};
use crate::narrative::Narrative;
use crate::spec::{ParamKind, ParamSpec, confidence_param, read_confidence, read_output};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{ResultBook, ResultTab, ResultValue};
use variance_stats::agreement::{Icc, IccAnova, IccModel, IccType, IccUnit, icc_anova};

/// The options of the analysis *Intraclass Correlation (ICC)*.
pub(super) fn icc_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "One-way: each subject is rated by different raters. Two-way: the same raters rate every subject; random when they stand for other possible raters, mixed when they are the only raters of interest. Random and mixed give the same numbers but not the same conclusion.",
            ..ParamSpec::new(
                "model",
                "Model",
                "Options",
                ParamKind::Choice {
                    default: "twoway_random",
                    options: &[
                        ("oneway", "One-way random: each subject has its own raters"),
                        (
                            "twoway_random",
                            "Two-way random: the same raters, drawn from many possible ones",
                        ),
                        (
                            "twoway_mixed",
                            "Two-way mixed: the same raters, the only ones of interest",
                        ),
                    ],
                },
            )
        },
        ParamSpec {
            help: "Absolute agreement counts a rater who scores systematically higher than the others as a disagreement; consistency only asks the raters to rank the subjects alike. The one-way model always measures absolute agreement.",
            ..ParamSpec::new(
                "type",
                "Type",
                "Options",
                ParamKind::Choice {
                    default: "agreement",
                    options: &[
                        ("agreement", "Absolute agreement: the raters give the same values"),
                        ("consistency", "Consistency: the raters move together, shifts allowed"),
                    ],
                },
            )
            .disabled_when(&[("model", &["oneway"])])
        },
        ParamSpec {
            help: "Single rater: the reliability of one rating, for a study where each subject will be rated once. Mean of the raters: the reliability of the mean of as many ratings as there are raters here.",
            ..ParamSpec::new(
                "unit",
                "Unit",
                "Options",
                ParamKind::Choice {
                    default: "single",
                    options: &[("single", "Single rater"), ("average", "Mean of the raters")],
                },
            )
        },
        ParamSpec {
            help: "The F test compares the ICC with this value: 0 tests whether there is any reliability at all, a higher value whether the reliability exceeds a minimum.",
            ..ParamSpec::new(
                "r0",
                "ICC under the null hypothesis",
                "Options",
                ParamKind::Number { default: 0.0, min: 0.0, max: 0.99 },
            )
        },
        confidence_param(),
    ]
}

/// Reliability according to the benchmarks of Koo and Li (2016).
fn koo_li(icc: f64) -> &'static str {
    match icc {
        v if v < 0.5 => "Poor",
        v if v < 0.75 => "Moderate",
        v if v <= 0.9 => "Good",
        _ => "Excellent",
    }
}

/// The ICC chosen by the options, its names and the description of the model.
struct Choice {
    model: IccModel,
    kind: IccType,
    unit: IccUnit,
    /// "One-way random effects", "Two-way random effects" or "Two-way mixed effects".
    model_name: &'static str,
    /// Form of McGraw and Wong (1996): ICC(1), ICC(k), ICC(A,1), ICC(C,k)…
    form: String,
    /// Form of Shrout and Fleiss (1979), when the model and type have one.
    shrout_fleiss: Option<String>,
}

impl Choice {
    fn read(input: &AnalysisInput<'_>, k: usize) -> Choice {
        let model_key = input.params.str("model", "twoway_random");
        let oneway = model_key == "oneway";
        let kind = if !oneway && input.params.str("type", "agreement") == "consistency" {
            IccType::Consistency
        } else {
            IccType::Agreement
        };
        let unit = if input.params.str("unit", "single") == "average" {
            IccUnit::Average
        } else {
            IccUnit::Single
        };
        let u = if unit == IccUnit::Average { k.to_string() } else { "1".into() };
        let form = match (oneway, kind) {
            (true, _) => format!("ICC({u})"),
            (false, IccType::Agreement) => format!("ICC(A,{u})"),
            (false, IccType::Consistency) => format!("ICC(C,{u})"),
        };
        let sf = if unit == IccUnit::Average { "k" } else { "1" };
        let shrout_fleiss = match (model_key, kind) {
            ("oneway", _) => Some(format!("ICC(1,{sf})")),
            ("twoway_random", IccType::Agreement) => Some(format!("ICC(2,{sf})")),
            ("twoway_mixed", IccType::Consistency) => Some(format!("ICC(3,{sf})")),
            _ => None,
        };
        Choice {
            model: if oneway { IccModel::OneWay } else { IccModel::TwoWay },
            kind,
            unit,
            model_name: match model_key {
                "oneway" => "One-way random effects",
                "twoway_mixed" => "Two-way mixed effects",
                _ => "Two-way random effects",
            },
            form,
            shrout_fleiss,
        }
    }
}

/// Runs the analysis *Intraclass Correlation (ICC)*.
pub(super) fn run_icc(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let raters = &input.datasets;
    if raters.len() < 2 {
        return Err(input_err("the intraclass correlation needs at least two data sets (raters)"));
    }
    let (rows, _) = complete_rows(t, raters);
    let incomplete = (0..t.n_rows)
        .filter(|&r| {
            let given = raters.iter().filter(|&&d| row_value(t, d, r).is_some()).count();
            given > 0 && given < raters.len()
        })
        .count();
    if rows.len() < 2 {
        return Err(input_err(
            "the intraclass correlation needs at least two subjects (rows) rated by every rater",
        ));
    }
    let anova = icc_anova(&rows)?;
    let conf = read_confidence(input.params);
    let r0 = input.params.f64("r0", 0.0).clamp(0.0, 0.99);
    let choice = Choice::read(input, raters.len());
    let r = anova.icc(choice.model, choice.kind, choice.unit, r0, conf);
    let mut tab = ResultTab::new("ICC", vec!["Value".into()]);
    tab.row("Input table", vec![txt(input.input_name)]);
    tab.row("Model", vec![txt(choice.model_name)]);
    tab.row(
        "Type",
        vec![txt(match choice.kind {
            IccType::Agreement => "Absolute agreement",
            IccType::Consistency => "Consistency",
        })],
    );
    tab.row(
        "Unit",
        vec![txt(match choice.unit {
            IccUnit::Single => "Single rater".to_string(),
            IccUnit::Average => format!("Mean of {} raters", raters.len()),
        })],
    );
    tab.row("Form (McGraw and Wong, 1996)", vec![txt(choice.form.as_str())]);
    if let Some(sf) = &choice.shrout_fleiss {
        tab.row("Form (Shrout and Fleiss, 1979)", vec![txt(sf.as_str())]);
    }
    tab.header("Intraclass correlation");
    tab.row("ICC", vec![num(r.value)]);
    tab.row(format!("{} of ICC", ci_label(conf)), vec![ci(r.ci)]);
    tab.row("Reliability (Koo and Li, 2016)", vec![txt(koo_li(r.value))]);
    tab.header("Test of ICC = r0");
    tab.row("r0", vec![num(r0)]);
    super::f_rows(&mut tab, "F", r.f, r.df1, r.df2);
    tab.row("P value (one-tailed, ICC > r0)", vec![p(r.p)]);
    tab.row("Significance code", vec![stars(r.p)]);
    tab.header("Analysis of variance");
    tab.row("Mean square between subjects", vec![num(anova.ms_subjects)]);
    if choice.model == IccModel::OneWay {
        tab.row("Mean square within subjects", vec![num(anova.ms_within)]);
    } else {
        tab.row("Mean square between raters", vec![num(anova.ms_raters)]);
        tab.row("Residual mean square", vec![num(anova.ms_error)]);
    }
    tab.header("Sample size");
    tab.row("Number of subjects", vec![int(anova.subjects)]);
    tab.row("Subjects left out (a value is missing)", vec![int(incomplete)]);
    tab.row("Number of raters", vec![int(anova.raters)]);
    let mut book = ResultBook { tabs: vec![tab, all_forms(&anova, conf)], ..Default::default() };
    book.tabs.extend(icc_story(&r, &choice, r0, input, conf));
    Ok(book)
}

/// The six forms of Shrout and Fleiss (1979), with their intervals and F tests of ICC = 0.
fn all_forms(anova: &IccAnova, conf: f64) -> ResultTab {
    use IccModel::{OneWay, TwoWay};
    use IccType::{Agreement, Consistency};
    use IccUnit::{Average, Single};
    let mut tab = ResultTab::new(
        "All forms",
        vec![
            "ICC".into(),
            ci_label(conf),
            "F".into(),
            "DFn".into(),
            "DFd".into(),
            "P value".into(),
        ],
    );
    for (label, model, kind, unit) in [
        ("ICC(1,1): one-way random, single rater", OneWay, Agreement, Single),
        ("ICC(2,1): two-way random, absolute agreement, single rater", TwoWay, Agreement, Single),
        ("ICC(3,1): two-way mixed, consistency, single rater", TwoWay, Consistency, Single),
        ("ICC(1,k): one-way random, mean of the raters", OneWay, Agreement, Average),
        (
            "ICC(2,k): two-way random, absolute agreement, mean of the raters",
            TwoWay,
            Agreement,
            Average,
        ),
        ("ICC(3,k): two-way mixed, consistency, mean of the raters", TwoWay, Consistency, Average),
    ] {
        let r = anova.icc(model, kind, unit, 0.0, conf);
        tab.row(label, vec![num(r.value), ci(r.ci), num(r.f), num(r.df1), num(r.df2), p(r.p)]);
    }
    tab
}

/// Narrative results: the ICC with its interval on the scale of Koo and Li, and its test.
fn icc_story(
    r: &Icc,
    choice: &Choice,
    r0: f64,
    input: &AnalysisInput<'_>,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let f = |v: f64| format_sig(v, read_output(input.params).0);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    n.question("How reliable are the ratings?");
    let what = match (choice.kind, choice.unit, choice.model) {
        (_, IccUnit::Single, IccModel::OneWay) => "the ratings of a single rater",
        (_, IccUnit::Average, IccModel::OneWay) => "the mean of the raters",
        (IccType::Agreement, IccUnit::Single, _) => {
            "the ratings of a single rater, systematic differences between raters included"
        }
        (IccType::Agreement, IccUnit::Average, _) => {
            "the mean of the raters, systematic differences between raters included"
        }
        (IccType::Consistency, IccUnit::Single, _) => {
            "the ratings of a single rater, systematic differences between raters left aside"
        }
        (IccType::Consistency, IccUnit::Average, _) => {
            "the mean of the raters, systematic differences between raters left aside"
        }
    };
    let interval = if let ResultValue::Interval(a, b) = ci(r.ci) {
        let range = if koo_li(a) == koo_li(b) {
            "; the whole interval lies in the same category".to_string()
        } else {
            format!(
                "; the interval goes from {} to {} reliability",
                koo_li(a).to_lowercase(),
                koo_li(b).to_lowercase()
            )
        };
        (format!(" ({level}: {} to {})", f(a), f(b)), range)
    } else {
        (String::new(), String::new())
    };
    n.say(format!(
        "{} = {}{} for {what}: {} reliability on the scale of Koo and Li (2016){}.",
        choice.form,
        f(r.value),
        interval.0,
        koo_li(r.value).to_lowercase(),
        interval.1
    ));
    n.test(
        r.p,
        &format!("the true ICC were {}", f(r0)),
        "an ICC this large (or larger)",
        &format!("The excess of the ICC over {} is", f(r0)),
    );
    n.finish()
}
