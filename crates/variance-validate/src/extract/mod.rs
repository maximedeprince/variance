//! Named quantities read from Variance's result books.
//!
//! Each analysis has an extractor that walks the tabs and rows of its [`ResultBook`] and
//! records the quantities R also computes (statistic, df, P, estimates, SE, CI limits…),
//! under the same keys as the R script. Numbers stored in numeric cells keep their full
//! precision (t, df, F, `DFn`, `DFd` and chi-square are all in numeric cells); a number an
//! analysis would only show rounded inside a text cell is read from the text and flagged with
//! the number of significant digits shown ([`Ex::put_shown`]), so that the comparator allows
//! for that rounding and nothing more.

mod agreement;
mod cluster;
mod explore;
mod groups;
mod processing;
mod regression;
mod simulate;
mod survival;

use crate::case::{Case, Outcome};
use crate::num::Num;
use crate::{ValidateError, ValidateResult};
use variance_core::results::{ResultBook, ResultRow, ResultTab, ResultValue, RowStyle};

pub use variance_core::results::{
    find_row as find, find_row_prefix as find_prefix, numbers_in, parse_shown, section,
};

/// Units of a quantity (see [`Outcome::units`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Dimensionless (statistics, P values, proportions, ratios).
    None,
    /// Units of the analysed values.
    Data,
    /// Squared units of the analysed values (sums of squares, variances).
    Data2,
    /// Units of X.
    X,
    /// Units of Y per unit of X (slopes).
    Slope,
    /// X-intercept −a/b of a line: as precise as the slope of the same data set allows.
    XIntercept,
}

impl Unit {
    /// Short code stored in [`Outcome::units`].
    fn tag(self) -> Option<&'static str> {
        match self {
            Unit::None => None,
            Unit::Data => Some("d"),
            Unit::Data2 => Some("d2"),
            Unit::X => Some("x"),
            Unit::Slope => Some("s"),
            Unit::XIntercept => Some("x0"),
        }
    }
}

/// Extraction state for one case.
pub struct Ex<'a> {
    /// The case.
    pub case: &'a Case,
    /// Variance's results.
    pub book: &'a ResultBook,
    /// Quantities read so far.
    pub out: Outcome,
}

/// Result of an extraction step.
pub type ExResult<T> = ValidateResult<T>;

/// Builds a [`ValidateError::Extract`] from an extraction failure message.
pub(super) fn extract_err(msg: impl Into<String>) -> ValidateError {
    ValidateError::Extract(msg.into())
}

/// Reads a string parameter of the case, falling back to `default`.
pub(super) fn param<'c>(ex: &'c Ex<'_>, key: &str, default: &'c str) -> &'c str {
    ex.case.params.get(key).and_then(serde_json::Value::as_str).unwrap_or(default)
}

/// Two-sided confidence level of the case as a fraction in `(0, 1)`.
pub(super) fn confidence(ex: &Ex<'_>) -> f64 {
    let c = ex.case.params.get("confidence").and_then(serde_json::Value::as_f64).unwrap_or(95.0);
    if c > 1.0 { c / 100.0 } else { c }
}

/// Row/section label prefix for a confidence interval at fraction `conf` (e.g. `"95% CI"`).
pub(super) fn ci_label(conf: f64) -> String {
    let pct = conf * 100.0;
    if (pct - pct.round()).abs() < 1e-9 {
        format!("{}% CI", pct.round())
    } else {
        format!("{pct}% CI")
    }
}

/// Confidence interval label for the case's configured confidence level.
pub(super) fn conf_label(ex: &Ex<'_>) -> String {
    ci_label(confidence(ex))
}

/// Numeric content of a cell (`None` for an empty or non-numeric cell).
pub fn cell_f64(c: &ResultValue) -> Option<f64> {
    match c {
        ResultValue::Number(v) | ResultValue::P(v) => Some(*v),
        ResultValue::Integer(i) => Some(*i as f64),
        ResultValue::Text(s) => parse_shown(s),
        _ => None,
    }
}

/// Rows of a tab from the first header whose label starts with `prefix`.
pub fn section_prefix<'t>(tab: &'t ResultTab, prefix: &str) -> Option<&'t [ResultRow]> {
    let h = tab.rows.iter().find(|r| r.style == RowStyle::Header && r.label.starts_with(prefix))?;
    section(tab, &h.label.clone())
}

impl<'a> Ex<'a> {
    /// Tab by name.
    ///
    /// # Errors
    ///
    /// Returns [`ValidateError::Extract`] if no tab named `name` exists in the result book.
    pub fn tab(&self, name: &str) -> ExResult<&'a ResultTab> {
        self.book
            .tabs
            .iter()
            .find(|t| t.name == name)
            .ok_or_else(|| extract_err(format!("no tab '{name}'")))
    }

    /// Tab by name, if present.
    pub fn tab_opt(&self, name: &str) -> Option<&'a ResultTab> {
        self.book.tabs.iter().find(|t| t.name == name)
    }

    /// Records a value.
    pub fn put(&mut self, key: &str, v: f64, unit: Unit) {
        self.out.values.insert(key.to_string(), Num::of(v));
        if let Some(t) = unit.tag() {
            self.out.units.insert(key.to_string(), t.to_string());
        }
    }

    /// Records the content of a cell: a number, or NaN when the cell is empty (Variance
    /// leaves non-finite results empty).
    pub fn put_cell(&mut self, key: &str, c: Option<&ResultValue>, unit: Unit) {
        match c {
            Some(ResultValue::Text(s)) => {
                if let Some(v) = parse_shown(s) {
                    self.put(key, v, unit);
                } else {
                    self.put(key, f64::NAN, unit);
                }
            }
            Some(c) => self.put(key, cell_f64(c).unwrap_or(f64::NAN), unit),
            None => self.put(key, f64::NAN, unit),
        }
    }

    /// Records the cell `col` of row `row`.
    ///
    /// # Errors
    ///
    /// Returns [`ValidateError::Extract`] if `row` is `None`.
    pub fn put_row(
        &mut self,
        key: &str,
        row: Option<&ResultRow>,
        col: usize,
        unit: Unit,
    ) -> ExResult<()> {
        let row = row.ok_or_else(|| extract_err(format!("missing row for '{key}'")))?;
        self.put_cell(key, row.cells.get(col), unit);
        Ok(())
    }

    /// Records both limits of the interval in cell `col` of `row` as `<key>_lo` / `<key>_hi`.
    ///
    /// # Errors
    ///
    /// Returns [`ValidateError::Extract`] if `row` is `None`.
    pub fn put_interval(
        &mut self,
        key: &str,
        row: Option<&ResultRow>,
        col: usize,
        unit: Unit,
    ) -> ExResult<()> {
        let row = row.ok_or_else(|| extract_err(format!("missing row for '{key}'")))?;
        let (lo, hi) = match row.cells.get(col) {
            Some(ResultValue::Interval(a, b)) => (*a, *b),
            _ => (f64::NAN, f64::NAN),
        };
        self.put(&format!("{key}_lo"), lo, unit);
        self.put(&format!("{key}_hi"), hi, unit);
        Ok(())
    }

    /// Records both limits of the interval in cell `col` of `row` under the given keys.
    pub fn put_interval_as(
        &mut self,
        lo_key: &str,
        hi_key: &str,
        row: Option<&ResultRow>,
        col: usize,
        unit: Unit,
    ) {
        let (lo, hi) = match row.and_then(|r| r.cells.get(col)) {
            Some(ResultValue::Interval(a, b)) => (*a, *b),
            _ => (f64::NAN, f64::NAN),
        };
        self.put(lo_key, lo, unit);
        self.put(hi_key, hi, unit);
    }

    /// Records a value Variance displays as text with `sig` significant digits.
    pub fn put_shown(&mut self, key: &str, v: f64, sig: u8, unit: Unit) {
        self.put(key, v, unit);
        self.out.shown.insert(key.to_string(), sig);
    }

    /// Records a P value cell that may read ">0.1000" (a lower bound only).
    pub fn put_p_or_bound(&mut self, key: &str, c: Option<&ResultValue>) {
        if let Some(ResultValue::Text(s)) = c
            && let Some(b) = s.trim().strip_prefix('>')
            && let Ok(b) = b.trim().parse::<f64>()
        {
            self.out.above.insert(key.to_string(), b);
            return;
        }
        self.put_cell(key, c, Unit::None);
    }
}

/// Title of the j-th group of a case.
pub fn group_title(case: &Case, j: usize) -> String {
    use crate::case::TableSpec;
    let titles = match &case.table {
        TableSpec::Column { titles, .. }
        | TableSpec::Xy { titles, .. }
        | TableSpec::Grouped { titles, .. }
        | TableSpec::Contingency { titles, .. }
        | TableSpec::Survival { titles, .. }
        | TableSpec::Nested { titles, .. }
        | TableSpec::Summary { titles, .. } => titles.clone(),
        TableSpec::Mv { vars } => vars.iter().map(|v| v.name.clone()).collect(),
    };
    titles.get(j).cloned().unwrap_or_else(|| crate::tables::letter_title(j))
}

/// Reads the quantities of a result book.
///
/// # Errors
///
/// Returns [`ValidateError::Extract`] if the analysis has no registered extractor or if an
/// expected tab, section, or row is missing from `book`.
pub fn extract(case: &Case, book: &ResultBook) -> ExResult<Outcome> {
    let mut ex = Ex { case, book, out: Outcome::ok(&case.id) };
    match case.analysis.as_str() {
        "descriptive" => explore::descriptive(&mut ex)?,
        "correlation" => explore::correlation(&mut ex)?,
        "partial_corr" => explore::partial_corr(&mut ex)?,
        "normality" => explore::normality(&mut ex)?,
        "pca" => explore::pca(&mut ex)?,
        "ttest" => groups::ttest(&mut ex)?,
        "one_sample" => groups::one_sample(&mut ex)?,
        "equivalence" => groups::equivalence(&mut ex)?,
        "anova1" => groups::anova1(&mut ex)?,
        "anova2" => groups::anova2(&mut ex)?,
        "anova3" => groups::anova3(&mut ex)?,
        "multiple_t" => groups::multiple_t(&mut ex)?,
        "contingency" => groups::contingency(&mut ex)?,
        "mcnemar" => groups::mcnemar(&mut ex)?,
        "cochran_q" => groups::cochran_q(&mut ex)?,
        "cmh" => groups::cmh(&mut ex)?,
        "kappa" => agreement::kappa(&mut ex)?,
        "fleiss_kappa" => agreement::fleiss_kappa(&mut ex)?,
        "icc" => agreement::icc(&mut ex)?,
        "ccc" => agreement::ccc(&mut ex)?,
        "cronbach" => agreement::cronbach(&mut ex)?,
        "bland_altman" => groups::bland_altman(&mut ex)?,
        "roc" => groups::roc(&mut ex)?,
        "roc_compare" => groups::roc_compare(&mut ex)?,
        "linear" => regression::linear(&mut ex)?,
        "ancova" => groups::ancova(&mut ex)?,
        "deming" => regression::deming(&mut ex)?,
        "passing_bablok" => agreement::passing_bablok(&mut ex)?,
        "nested_t" | "nested_anova" => groups::nested(&mut ex)?,
        "fraction_total" => processing::fraction_total(&mut ex)?,
        "row_stats" => processing::row_stats(&mut ex)?,
        "outliers" => processing::outliers(&mut ex)?,
        "pstack" => processing::pstack(&mut ex)?,
        "compare_expected" => processing::compare_expected(&mut ex)?,
        "frequency" => processing::frequency(&mut ex)?,
        "auc" => processing::auc(&mut ex)?,
        "transform" | "transform_conc" => processing::transform(&mut ex)?,
        "normalize" => processing::normalize(&mut ex)?,
        "baseline" => processing::baseline(&mut ex)?,
        "smooth" => processing::smooth(&mut ex)?,
        "prune" => processing::prune(&mut ex)?,
        "transpose" => processing::transpose(&mut ex)?,
        "extract" => processing::extract(&mut ex)?,
        "select_transform" => processing::select_transform(&mut ex)?,
        "hclust" => cluster::hclust(&mut ex)?,
        "kmeans" => cluster::kmeans(&mut ex)?,
        "nonlin" => regression::nonlin(&mut ex)?,
        "interpolate" => regression::interpolate(&mut ex)?,
        "logistic_simple" => regression::logistic_simple(&mut ex)?,
        "cox" => regression::cox(&mut ex)?,
        "multiple_logistic" => regression::multiple_logistic(&mut ex)?,
        "multiple_linear" => regression::multiple_linear(&mut ex)?,
        "survival" => survival::survival(&mut ex)?,
        "spline" => simulate::spline(&mut ex)?,
        "plot_function" => simulate::plot_function(&mut ex)?,
        "sim_xy" => simulate::sim_xy(&mut ex)?,
        "sim_column" => simulate::sim_column(&mut ex)?,
        "sim_contingency" => simulate::sim_contingency(&mut ex)?,
        "monte_carlo" => simulate::monte_carlo(&mut ex)?,
        other => return Err(extract_err(format!("no extractor for analysis '{other}'"))),
    }
    Ok(ex.out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_text() {
        assert_eq!(numbers_in("t=2.345, df=18"), vec![2.345, 18.0]);
        assert_eq!(numbers_in("F (2, 27) = 3.456"), vec![2.0, 27.0, 3.456]);
        assert_eq!(numbers_in("-1.5e-7 ± 2e3"), vec![-1.5e-7, 2000.0]);
        assert_eq!(numbers_in("12.5, -3"), vec![12.5, -3.0]);
        assert_eq!(numbers_in("t=-0.5, df=3.2"), vec![-0.5, 3.2]);
    }
}
