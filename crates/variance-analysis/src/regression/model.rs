//! Model terms of the multiple regressions: the variables and interactions chosen, their
//! design columns, and the tabs shared by the multiple linear, logistic and Cox
//! regressions (model comparison, likelihood ratio tests, forest plot table).

use crate::build::{int, num, p, txt};
use crate::input::{is_categorical, mv_category, mv_complete_rows};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{ResultTab, ResultValue};
use variance_core::table::TableKind;
use variance_stats::linalg::Matrix;

// ------------------------------------------------------------------ multiple regression helpers
/// The design matrix of a model: the rows used, one column per term, and the names of the terms.
pub(super) struct Design {
    pub(super) rows: Vec<usize>,
    pub(super) x: Matrix,
    pub(super) names: Vec<String>,
}

/// A term of a model: variables multiplied together, each with a power (Age, Age*Sex, Age^2).
#[derive(Debug, Clone, PartialEq)]
struct Term {
    pub(super) factors: Vec<(usize, u32)>,
}

impl Term {
    /// The main effect of the variable `v`.
    fn main(v: usize) -> Self {
        Term { factors: vec![(v, 1)] }
    }

    /// The same term whatever the order of its factors.
    fn key(&self) -> Vec<(usize, u32)> {
        let mut k = self.factors.clone();
        k.sort_unstable();
        k
    }

    /// The name of the term, from the titles of its variables (Age*Sex, Age^2).
    fn label(&self, t: &variance_core::DataTable) -> String {
        self.factors
            .iter()
            .map(|&(v, k)| {
                let n = t.datasets[v].title.clone();
                if k > 1 { format!("{n}^{k}") } else { n }
            })
            .collect::<Vec<_>>()
            .join("*")
    }
}

/// Variable named in a model term: its title, case ignored, spaces and underscores alike.
fn find_variable(t: &variance_core::DataTable, name: &str) -> Option<usize> {
    let norm = |s: &str| s.trim().to_lowercase().replace(' ', "_");
    let target = norm(name);
    t.datasets.iter().position(|d| norm(&d.title) == target)
}

/// Model terms written by the user: one per line or separated by commas or semicolons, the
/// factors joined by * (or :), a power written ^2 or ^3.
fn parse_terms(t: &variance_core::DataTable, text: &str) -> AnalysisResult<Vec<Term>> {
    let mut out: Vec<Term> = Vec::new();
    for raw in text.split(['\n', ',', ';']) {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let mut factors: Vec<(usize, u32)> = Vec::new();
        for part in raw.split(['*', ':']) {
            let part = part.trim();
            let (name, power) = match part.rsplit_once('^') {
                Some((n, k)) => (
                    n.trim(),
                    k.trim().parse::<u32>().map_err(|_| {
                        input_err(format!("model term '{raw}': the power must be 2 or 3"))
                    })?,
                ),
                None => (part, 1),
            };
            let v = find_variable(t, name).ok_or_else(|| {
                input_err(format!("model term '{raw}': no variable named '{name}'"))
            })?;
            if power == 0 || power > 3 {
                return Err(input_err(format!("model term '{raw}': the power must be 2 or 3")));
            }
            if power > 1 && is_categorical(t, v) {
                return Err(input_err(format!(
                    "model term '{raw}': a categorical variable has no power"
                )));
            }
            match factors.iter_mut().find(|f| f.0 == v) {
                // Age*Age is Age^2.
                Some(f) => f.1 += power,
                None => factors.push((v, power)),
            }
        }
        let term = Term { factors };
        if !out.iter().any(|o| o.key() == term.key()) {
            out.push(term);
        }
    }
    Ok(out)
}

/// The terms of a model given by its variables: each variable, then (if asked) every two-way
/// interaction.
fn default_terms(predictors: &[usize], interactions: bool) -> Vec<Term> {
    let mut v: Vec<Term> = predictors.iter().map(|&p| Term::main(p)).collect();
    if interactions {
        for a in 0..predictors.len() {
            for b in a + 1..predictors.len() {
                v.push(Term { factors: vec![(predictors[a], 1), (predictors[b], 1)] });
            }
        }
    }
    v
}

/// Design matrix of a list of terms: a categorical variable gives one dummy column per level
/// after the first, a product of factors every combination of their columns; with an
/// intercept if asked. On `rows`, or on the rows complete for every variable used.
fn term_design(
    input: &AnalysisInput<'_>,
    required: &[usize],
    terms: &[Term],
    intercept: bool,
    rows: Option<&[usize]>,
) -> AnalysisResult<Design> {
    let t = input.table;
    let mut vars: Vec<usize> = terms.iter().flat_map(|tm| tm.factors.iter().map(|f| f.0)).collect();
    vars.extend_from_slice(required);
    vars.sort_unstable();
    vars.dedup();
    let rows = match rows {
        Some(r) => r.to_vec(),
        None => mv_complete_rows(t, &vars),
    };
    let var_columns = |v: usize| -> Vec<(String, Vec<f64>)> {
        let name = t.datasets[v].title.clone();
        if is_categorical(t, v) {
            let (levels, codes) = mv_category(t, v);
            // Only the levels present in the rows analysed: a level without any subject would
            // give a column of zeros (or, for the reference level, columns whose sum is 1),
            // and a model that cannot be estimated. The reference is the first level present.
            levels
                .iter()
                .enumerate()
                .filter(|(li, _)| rows.iter().any(|&r| codes[r] == Some(*li)))
                .skip(1)
                .map(|(li, level)| {
                    (
                        format!("{name}[{level}]"),
                        rows.iter()
                            .map(|&r| if codes[r] == Some(li) { 1.0 } else { 0.0 })
                            .collect(),
                    )
                })
                .collect()
        } else {
            vec![(name, rows.iter().map(|&r| t.value(v, 0, r).unwrap_or(f64::NAN)).collect())]
        }
    };
    let mut columns: Vec<(String, Vec<f64>)> = Vec::new();
    for term in terms {
        let mut acc: Vec<(String, Vec<f64>)> = vec![(String::new(), vec![1.0; rows.len()])];
        for &(v, k) in &term.factors {
            let cols = var_columns(v);
            let mut next = Vec::with_capacity(acc.len() * cols.len());
            for (an, av) in &acc {
                for (cn, cv) in &cols {
                    let name = if k > 1 { format!("{cn}^{k}") } else { cn.clone() };
                    let name = if an.is_empty() { name } else { format!("{an}:{name}") };
                    let vals = av.iter().zip(cv).map(|(a, c)| a * c.powi(k as i32)).collect();
                    next.push((name, vals));
                }
            }
            acc = next;
        }
        columns.extend(acc);
    }
    if rows.len() < columns.len() + usize::from(intercept) + 1 {
        return Err(input_err("not enough complete rows for this model"));
    }
    let mut names = Vec::new();
    if intercept {
        names.push("Intercept".to_string());
    }
    names.extend(columns.iter().map(|c| c.0.clone()));
    let data: Vec<Vec<f64>> = (0..rows.len())
        .map(|i| {
            let mut r = Vec::with_capacity(names.len());
            if intercept {
                r.push(1.0);
            }
            r.extend(columns.iter().map(|c| c.1[i]));
            r
        })
        .collect();
    Ok(Design { rows, x: Matrix::from_rows(&data), names })
}

/// The design of the model (the terms written, otherwise the variables chosen) and, when a
/// comparison is asked, the design of the simpler model on the same rows, with the terms left
/// out.
pub(super) fn model_designs(
    input: &AnalysisInput<'_>,
    required: &[usize],
    predictors: &[usize],
    interactions: bool,
    intercept: bool,
) -> AnalysisResult<(Design, Option<(Design, String)>)> {
    let t = input.table;
    let text = input.params.str("terms", "").trim().to_string();
    let terms = if text.is_empty() {
        default_terms(predictors, interactions)
    } else {
        parse_terms(t, &text)?
    };
    if terms.is_empty() {
        return Err(input_err("the model has no term"));
    }
    let full = term_design(input, required, &terms, intercept, None)?;
    let without = input.params.str("compare_without", "").trim().to_string();
    if without.is_empty() {
        return Ok((full, None));
    }
    let removed = parse_terms(t, &without)?;
    let missing: Vec<String> = removed
        .iter()
        .filter(|r| !terms.iter().any(|tm| tm.key() == r.key()))
        .map(|r| r.label(t))
        .collect();
    if !missing.is_empty() {
        return Err(input_err(format!(
            "not a term of the model, so it cannot be left out: {}",
            missing.join(", ")
        )));
    }
    let kept: Vec<Term> =
        terms.iter().filter(|tm| !removed.iter().any(|r| r.key() == tm.key())).cloned().collect();
    let simpler = term_design(input, required, &kept, intercept, Some(&full.rows))?;
    let label = removed.iter().map(|r| r.label(t)).collect::<Vec<_>>().join(", ");
    Ok((full, Some((simpler, label))))
}

/// One model term as `(variable_index, power)` factors.
pub(crate) type FactorTerm = Vec<(usize, u32)>;

/// Full model terms and optional simpler-model terms for `compare_without`.
pub(crate) type ResolvedTerms = (Vec<FactorTerm>, Option<Vec<FactorTerm>>);

/// Resolves the model terms (and optional simpler-model terms for `compare_without`) as lists
/// of `(variable_index, power)` factors.
pub(crate) fn resolved_terms(
    input: &AnalysisInput<'_>,
    y_var: usize,
) -> AnalysisResult<ResolvedTerms> {
    let t = input.table;
    let preds = predictors_of(input, y_var);
    let interactions = input.params.bool("interactions", false);
    let text = input.params.str("terms", "").trim().to_string();
    let terms =
        if text.is_empty() { default_terms(&preds, interactions) } else { parse_terms(t, &text)? };
    if terms.is_empty() {
        return Err(input_err("the model has no term"));
    }
    let full = terms.iter().map(|tm| tm.factors.clone()).collect();
    let without = input.params.str("compare_without", "").trim().to_string();
    if without.is_empty() {
        return Ok((full, None));
    }
    let removed = parse_terms(t, &without)?;
    let kept: Vec<Vec<(usize, u32)>> = terms
        .iter()
        .filter(|tm| !removed.iter().any(|r| r.key() == tm.key()))
        .map(|tm| tm.factors.clone())
        .collect();
    Ok((full, Some(kept)))
}

/// Comparison of the model with a simpler, nested model fitted to the same rows: the test,
/// the model preferred at `alpha`, and the information criteria with the probability that the
/// full model is the better one (Akaike weights).
pub(super) fn comparison_tab(
    removed: &str,
    test: Vec<(String, ResultValue)>,
    pv: f64,
    alpha: f64,
    (criterion, full, simpler): (&str, f64, f64),
) -> ResultTab {
    let mut tab = ResultTab::new("Comparison of models", vec!["Value".into()]);
    tab.row("Simpler model", vec![txt(format!("without {removed}"))]);
    for (label, v) in test {
        tab.row(label, vec![v]);
    }
    tab.row(
        format!("Preferred model (alpha = {alpha})"),
        vec![txt(if pv < alpha { "Full model" } else { "Simpler model" })],
    );
    tab.row(format!("{criterion} (simpler model)"), vec![num(simpler)]);
    tab.row(format!("{criterion} (full model)"), vec![num(full)]);
    let w = 1.0 / (1.0 + (0.5 * (full - simpler)).exp());
    tab.row("Probability the full model is better (%)", vec![num(100.0 * w)]);
    tab
}

/// Likelihood ratio test of a nested model: χ², degrees of freedom and P value.
pub(super) fn lr_rows(chi2: f64, df: usize) -> (Vec<(String, ResultValue)>, f64) {
    let pv = variance_stats::dist::chi2_sf(chi2.max(0.0), df as f64);
    (
        vec![
            ("Test".into(), txt("Likelihood ratio test")),
            ("Chi-square".into(), num(chi2)),
            ("df".into(), int(df)),
            ("P value".into(), p(pv)),
        ],
        pv,
    )
}

/// The predictors chosen, without the dependent variable `y`; by default, every other data set
/// analysed.
pub(super) fn predictors_of(input: &AnalysisInput<'_>, y: usize) -> Vec<usize> {
    let chosen: Vec<usize> = input
        .params
        .numbers("predictors")
        .iter()
        .map(|v| *v as usize)
        .filter(|&v| v < input.table.datasets.len() && v != y)
        .collect();
    if chosen.is_empty() {
        input
            .datasets
            .iter()
            .copied()
            .filter(|&d| {
                d != y && input.table.variable_type(d) != variance_core::table::VariableType::Label
            })
            .collect()
    } else {
        chosen
    }
}

/// Output table of a forest plot: one row per term, data sets estimate, lower, upper.
pub(crate) fn forest_table(
    names: &[String],
    values: &[(f64, variance_stats::Interval)],
    estimate: &str,
) -> variance_core::DataTable {
    let mut t = variance_core::DataTable::new(
        TableKind::Grouped,
        variance_core::table::YFormat::Replicates,
        1,
        0,
        names.len(),
    );
    for title in [estimate, "Lower limit", "Upper limit"] {
        t.push_dataset(title);
    }
    for (r, (name, (v, ci))) in names.iter().zip(values).enumerate() {
        t.row_titles[r] = name.clone();
        for (d, x) in [*v, ci.lower, ci.upper].into_iter().enumerate() {
            if x.is_finite() {
                t.set_number(variance_core::table::GridCol::Y(d, 0), r, x);
            }
        }
    }
    t
}
