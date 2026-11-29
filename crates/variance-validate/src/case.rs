//! Test cases and results, exchanged as JSON Lines with the R script.
//!
//! A case holds the data at the level an analysis uses them (columns, XY points, cells of a
//! grouped table, counts, survival times…), the analysis identifier in Variance's registry
//! and its parameters. Variance builds a data table from it (`tables.rs`); the R script
//! reads the same JSON and calls the equivalent R functions.

use crate::num::Num;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::Path;

/// One test case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Case {
    /// Unique identifier (`<analysis>-<seed tag>-<index>`).
    pub id: String,
    /// Identifier of the analysis in Variance's registry.
    pub analysis: String,
    /// Short summary of the options (groups the cases in the report).
    pub variant: String,
    /// Shape of the data (normal, ties, tiny…).
    pub shape: String,
    /// Seed the data were generated from.
    #[serde(default)]
    pub seed: u64,
    /// Origin of the data: `generated`, `R:<dataset>` or `NIST:<dataset>`.
    #[serde(default = "generated")]
    pub source: String,
    /// The data.
    pub table: TableSpec,
    /// Parameters of the analysis (keys of its parameter schema).
    #[serde(default)]
    pub params: BTreeMap<String, Value>,
    /// Certified values (NIST StRD), compared with Variance's results like R's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub certified: BTreeMap<String, Num>,
}

/// Default serde value for [`Case::source`].
fn generated() -> String {
    "generated".into()
}

/// Data of a case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TableSpec {
    /// Column table: one data set per column, `columns[j][i]` = row `i` of column `j`
    /// (`null` = missing). Paired designs keep the subjects on the same rows.
    Column {
        /// Values.
        columns: Vec<Vec<Option<f64>>>,
        /// Titles (default A, B, C…).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
    /// XY table: `y[d][i][k]` = replicate `k` of row `i` of data set `d`.
    Xy {
        /// X of each row (`null` = unknown to interpolate).
        x: Vec<Option<f64>>,
        /// Y values.
        y: Vec<Vec<Vec<Option<f64>>>>,
        /// Titles of the data sets.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
    /// Grouped table: `cells[i][j][k]` = replicate `k` of row `i` and data set `j`.
    Grouped {
        /// Row titles (levels of the row factor).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rows: Vec<String>,
        /// Values.
        cells: Vec<Vec<Vec<Option<f64>>>>,
        /// Data set titles (levels of the column factor).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
    /// Nested table: `groups[j][u][i]` = replicate `i` of the experimental unit (subcolumn)
    /// `u` of group (data set) `j`.
    Nested {
        /// Values.
        groups: Vec<Vec<Vec<Option<f64>>>>,
        /// Group titles.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
    /// Contingency table of counts, `counts[i][j]`.
    Contingency {
        /// Counts.
        counts: Vec<Vec<f64>>,
        /// Row titles.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rows: Vec<String>,
        /// Column titles.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
    /// Survival data: one group per data set.
    Survival {
        /// Groups.
        groups: Vec<SurvGroup>,
        /// Group titles.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
    /// Multiple-variables table: one variable per column.
    Mv {
        /// Variables.
        vars: Vec<MvVar>,
    },
    /// Table of means and errors: `y[d][i]` = the subcolumns of row `i` of data set `d`,
    /// the mean first (then SD, SEM or %CV and N; + and − errors; or upper and lower limits).
    Summary {
        /// Kind of table: `xy`, `grouped` or `column`.
        table: String,
        /// Y format: `mean_sd`, `mean_sem`, `mean_cv`, `mean_sd_n`, `mean_sem_n`, `mean_cv_n`,
        /// `mean_pm` (mean, + error, − error) or `mean_ul` (mean, upper and lower limits).
        format: String,
        /// X of each row (XY tables).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        x: Vec<Option<f64>>,
        /// Values.
        y: Vec<Vec<Vec<Option<f64>>>>,
        /// Titles of the data sets.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        titles: Vec<String>,
    },
}

/// Subjects of one survival group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurvGroup {
    /// Times.
    pub time: Vec<f64>,
    /// 1 = event, 0 = censored.
    pub event: Vec<u8>,
}

/// One variable of a multiple-variables table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MvVar {
    /// Name (column title).
    pub name: String,
    /// Numeric values (continuous variables), `null` = missing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<Option<f64>>,
    /// Labels (categorical variables), `null` = missing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<Option<String>>,
    /// Ordered levels of a categorical variable (first = reference).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<String>,
}

impl MvVar {
    /// Whether the variable is categorical.
    pub fn categorical(&self) -> bool {
        !self.labels.is_empty()
    }
}

/// Status of a computation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Results computed.
    Ok,
    /// The engine refused the data or failed (not computable).
    Error,
    /// The reference script does not cover this variant.
    Unsupported,
}

/// Results of one engine (Variance or R) on one case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// Case identifier.
    pub id: String,
    /// Status.
    pub status: Status,
    /// Error message.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Named quantities (statistic, df, P, estimates, SE, CI limits…).
    #[serde(default)]
    pub values: BTreeMap<String, Num>,
    /// Values that Variance only displays as text, with this many significant digits.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shown: BTreeMap<String, u8>,
    /// Unit of a value: `d` data units, `d2` squared data units, `x` units of X, `s` units
    /// of Y per unit of X. Absent: dimensionless.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub units: BTreeMap<String, String>,
    /// Values Variance only bounds from below (a P value shown as ">0.1000").
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub above: BTreeMap<String, f64>,
    /// Warnings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

impl Outcome {
    /// Empty successful outcome.
    pub fn ok(id: &str) -> Self {
        Outcome {
            id: id.to_string(),
            status: Status::Ok,
            message: String::new(),
            values: BTreeMap::new(),
            shown: BTreeMap::new(),
            units: BTreeMap::new(),
            above: BTreeMap::new(),
            warnings: Vec::new(),
        }
    }

    /// Failed outcome.
    pub fn error(id: &str, message: impl Into<String>) -> Self {
        Outcome { status: Status::Error, message: message.into(), ..Outcome::ok(id) }
    }
}

/// Reads a JSON Lines file.
///
/// # Errors
///
/// Returns [`crate::ValidateError::Io`] if opening or reading the file fails, or
/// [`crate::ValidateError::Parse`] if a line is not valid JSON for `T`.
pub fn read_jsonl<T: for<'de> Deserialize<'de>>(path: &Path) -> crate::ValidateResult<Vec<T>> {
    let f = std::fs::File::open(path)
        .map_err(|e| crate::ValidateError::Io(format!("{}: {e}", path.display())))?;
    let mut out = Vec::new();
    for (i, line) in std::io::BufReader::new(f).lines().enumerate() {
        let line =
            line.map_err(|e| crate::ValidateError::Io(format!("{}: {e}", path.display())))?;
        if line.trim().is_empty() {
            continue;
        }
        out.push(serde_json::from_str(&line).map_err(|e| {
            crate::ValidateError::Parse(format!("{}, line {}: {e}", path.display(), i + 1))
        })?);
    }
    Ok(out)
}

/// Writes a JSON Lines file.
///
/// # Errors
///
/// Returns [`crate::ValidateError::Io`] if creating parent folders or writing fails, or
/// [`crate::ValidateError::Parse`] if serializing an item fails.
pub fn write_jsonl<T: Serialize>(path: &Path, items: &[T]) -> crate::ValidateResult<()> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
    {
        std::fs::create_dir_all(dir)
            .map_err(|e| crate::ValidateError::Io(format!("{}: {e}", dir.display())))?;
    }
    let f = std::fs::File::create(path)
        .map_err(|e| crate::ValidateError::Io(format!("{}: {e}", path.display())))?;
    let mut w = std::io::BufWriter::new(f);
    for it in items {
        serde_json::to_writer(&mut w, it)
            .map_err(|e| crate::ValidateError::Parse(e.to_string()))?;
        w.write_all(b"\n").map_err(|e| crate::ValidateError::Io(e.to_string()))?;
    }
    w.flush().map_err(|e| crate::ValidateError::Io(e.to_string()))
}

/// Scales of a case's data, used to set the absolute floor of the tolerances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scales {
    /// Largest absolute analysed value (Y).
    pub y: f64,
    /// Typical within-group standard deviation of Y (0 for constant data).
    pub spread: f64,
    /// Largest absolute X.
    pub x: f64,
    /// Range of X.
    pub x_range: f64,
    /// Number of values.
    pub n: usize,
}

/// Sample standard deviation of `v` (`NaN` when fewer than two values).
fn sd(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return f64::NAN;
    }
    let m = v.iter().sum::<f64>() / v.len() as f64;
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
}

/// Pooled within-group standard deviation across `groups`.
fn pooled(groups: &[Vec<f64>]) -> f64 {
    let (mut ss, mut df) = (0.0, 0.0);
    for g in groups {
        let s = sd(g);
        if s.is_finite() {
            ss += s * s * (g.len() - 1) as f64;
            df += (g.len() - 1) as f64;
        }
    }
    if df > 0.0 { (ss / df).sqrt() } else { 0.0 }
}

impl TableSpec {
    /// Analysed values grouped as the analysis would see them (for the scales).
    fn value_groups(&self) -> (Vec<Vec<f64>>, Vec<f64>) {
        let flat = |v: &[Option<f64>]| v.iter().flatten().copied().collect::<Vec<f64>>();
        match self {
            TableSpec::Column { columns, .. } => {
                (columns.iter().map(|c| flat(c)).collect(), Vec::new())
            }
            TableSpec::Xy { x, y, .. } => (
                y.iter()
                    .map(|d| d.iter().flat_map(|r| r.iter().flatten().copied()).collect())
                    .collect(),
                x.iter().flatten().copied().collect(),
            ),
            TableSpec::Grouped { cells, .. } => {
                (cells.iter().flat_map(|row| row.iter().map(|c| flat(c))).collect(), Vec::new())
            }
            TableSpec::Nested { groups, .. } => (
                groups
                    .iter()
                    .map(|g| g.iter().flat_map(|u| u.iter().flatten().copied()).collect())
                    .collect(),
                Vec::new(),
            ),
            TableSpec::Contingency { counts, .. } => {
                (vec![counts.iter().flatten().copied().collect()], Vec::new())
            }
            TableSpec::Survival { groups, .. } => {
                (groups.iter().map(|g| g.time.clone()).collect(), Vec::new())
            }
            TableSpec::Mv { vars } => (
                vars.iter().filter(|v| !v.categorical()).map(|v| flat(&v.values)).collect(),
                Vec::new(),
            ),
            TableSpec::Summary { x, y, .. } => (
                y.iter()
                    .map(|d| d.iter().filter_map(|r| r.first().copied().flatten()).collect())
                    .collect(),
                x.iter().flatten().copied().collect(),
            ),
        }
    }

    /// Scales of the data.
    pub fn scales(&self) -> Scales {
        let (groups, x) = self.value_groups();
        let all: Vec<f64> = groups.iter().flatten().copied().collect();
        let y = all.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let mut spread = pooled(&groups);
        if spread == 0.0 || !spread.is_finite() {
            spread = sd(&all);
        }
        if !spread.is_finite() {
            spread = 0.0;
        }
        let xmax = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let (lo, hi) =
            x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
        Scales { y, spread, x: xmax, x_range: if hi > lo { hi - lo } else { 0.0 }, n: all.len() }
    }

    /// Number of values (size measure used when minimizing a case).
    pub fn size(&self) -> usize {
        match self {
            TableSpec::Survival { groups, .. } => groups.iter().map(|g| g.time.len()).sum(),
            TableSpec::Mv { vars } => vars
                .iter()
                .map(|v| v.values.iter().flatten().count() + v.labels.iter().flatten().count())
                .sum(),
            TableSpec::Xy { x, y, .. } | TableSpec::Summary { x, y, .. } => {
                x.iter().flatten().count() + y.iter().flatten().flatten().flatten().count()
            }
            _ => self.value_groups().0.iter().map(Vec::len).sum(),
        }
    }
}
