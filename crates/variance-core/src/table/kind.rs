//! The table types and the formats of their columns: X values (numbers, dates, elapsed
//! times) and Y values (replicates or summary data).

use serde::{Deserialize, Serialize};

/// The eight data table types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableKind {
    /// Each point has an X and a Y.
    XY,
    /// One grouping variable; each column is a group.
    Column,
    /// Two grouping variables (rows × columns).
    Grouped,
    /// Counts of subjects by group (rows) and outcome (columns).
    Contingency,
    /// One row per subject: time and event/censoring code.
    Survival,
    /// Mutually exclusive categories of a whole.
    PartsOfWhole,
    /// Rows are individuals, columns are variables.
    MultipleVariables,
    /// Hierarchical data (subcolumns nested within groups).
    Nested,
}

impl TableKind {
    /// All kinds in display order.
    pub const ALL: [TableKind; 8] = [
        TableKind::XY,
        TableKind::Column,
        TableKind::Grouped,
        TableKind::Contingency,
        TableKind::Survival,
        TableKind::PartsOfWhole,
        TableKind::MultipleVariables,
        TableKind::Nested,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            TableKind::XY => "XY",
            TableKind::Column => "One factor",
            TableKind::Grouped => "Two factors",
            TableKind::Contingency => "Contingency",
            TableKind::Survival => "Survival",
            TableKind::PartsOfWhole => "Proportions",
            TableKind::MultipleVariables => "Multivariable",
            TableKind::Nested => "Nested",
        }
    }

    /// One-line description shown in the "new table" dialog.
    pub fn description(self) -> &'static str {
        match self {
            TableKind::XY => "One row per X value, with one or more Y values.",
            TableKind::Column => "One grouping variable. Each column defines a group.",
            TableKind::Grouped => {
                "Two grouping variables: one defines the rows, the other the columns."
            }
            TableKind::Contingency => {
                "Rows are treatments or exposures, columns are outcomes; cells are counts."
            }
            TableKind::Survival => {
                "Each row is a subject: elapsed time and whether the event occurred (1) or the subject was censored (0)."
            }
            TableKind::PartsOfWhole => {
                "Values are parts of a whole: mutually exclusive categories."
            }
            TableKind::MultipleVariables => {
                "Each row is an individual, each column a variable (continuous, categorical or label)."
            }
            TableKind::Nested => {
                "Hierarchical data: technical replicates nested within experimental replicates."
            }
        }
    }

    /// Whether the table has an X column.
    pub fn has_x(self) -> bool {
        matches!(self, TableKind::XY | TableKind::Survival)
    }

    /// Whether data sets can have several subcolumns.
    pub fn supports_subcolumns(self) -> bool {
        matches!(self, TableKind::XY | TableKind::Grouped | TableKind::Nested | TableKind::Column)
    }
}

/// Format of the X column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum XFormat {
    /// Plain numbers.
    #[default]
    Numbers,
    /// Numbers with an error value (horizontal error bars).
    NumbersWithError,
    /// Calendar dates (stored as days since 1970-01-01).
    Dates,
    /// Elapsed times.
    ElapsedTime,
    /// Survival tables: the start date of each subject in X and its end date in a second
    /// column; the time is the difference, in the unit of [`DataTable::date_unit`].
    StartEndDates,
}

/// Unit of the times computed from start and end dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DateUnit {
    /// Days.
    #[default]
    Days,
    /// Weeks (7 days).
    Weeks,
    /// Months (30.4375 days, a twelfth of an average year).
    Months,
    /// Years (365.25 days).
    Years,
}

impl DateUnit {
    /// Every unit, in menu order.
    pub const ALL: [DateUnit; 4] =
        [DateUnit::Days, DateUnit::Weeks, DateUnit::Months, DateUnit::Years];

    /// Length in days.
    pub fn days(self) -> f64 {
        match self {
            DateUnit::Days => 1.0,
            DateUnit::Weeks => 7.0,
            DateUnit::Months => 365.25 / 12.0,
            DateUnit::Years => 365.25,
        }
    }

    /// Name in the dialogs (plural, lower case).
    pub fn label(self) -> &'static str {
        match self {
            DateUnit::Days => "days",
            DateUnit::Weeks => "weeks",
            DateUnit::Months => "months",
            DateUnit::Years => "years",
        }
    }
}

/// How replicate or summary values are entered in each data set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum YFormat {
    /// Raw replicate values side by side (`replicates` subcolumns).
    #[default]
    Replicates,
    /// Mean and SD.
    MeanSd,
    /// Mean and SEM.
    MeanSem,
    /// Mean and %CV.
    MeanCv,
    /// Mean, SD and N.
    MeanSdN,
    /// Mean, SEM and N.
    MeanSemN,
    /// Mean, %CV and N.
    MeanCvN,
    /// Mean, +error, −error.
    MeanPlusMinus,
    /// Mean, upper limit, lower limit.
    MeanUpperLower,
}

impl YFormat {
    /// All formats.
    pub const ALL: [YFormat; 9] = [
        YFormat::Replicates,
        YFormat::MeanSd,
        YFormat::MeanSem,
        YFormat::MeanCv,
        YFormat::MeanSdN,
        YFormat::MeanSemN,
        YFormat::MeanCvN,
        YFormat::MeanPlusMinus,
        YFormat::MeanUpperLower,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            YFormat::Replicates => "Replicate values",
            YFormat::MeanSd => "Mean, SD",
            YFormat::MeanSem => "Mean, SEM",
            YFormat::MeanCv => "Mean, %CV",
            YFormat::MeanSdN => "Mean, SD, N",
            YFormat::MeanSemN => "Mean, SEM, N",
            YFormat::MeanCvN => "Mean, %CV, N",
            YFormat::MeanPlusMinus => "Mean, +error, -error",
            YFormat::MeanUpperLower => "Mean, upper limit, lower limit",
        }
    }

    /// Number of subcolumns for summary formats (`None` for replicates).
    pub fn fixed_subcolumns(self) -> Option<usize> {
        match self {
            YFormat::Replicates => None,
            YFormat::MeanSd | YFormat::MeanSem | YFormat::MeanCv => Some(2),
            _ => Some(3),
        }
    }

    /// Titles of the subcolumns for summary formats.
    pub fn subcolumn_titles(self) -> &'static [&'static str] {
        match self {
            YFormat::Replicates => &[],
            YFormat::MeanSd => &["Mean", "SD"],
            YFormat::MeanSem => &["Mean", "SEM"],
            YFormat::MeanCv => &["Mean", "%CV"],
            YFormat::MeanSdN => &["Mean", "SD", "N"],
            YFormat::MeanSemN => &["Mean", "SEM", "N"],
            YFormat::MeanCvN => &["Mean", "%CV", "N"],
            YFormat::MeanPlusMinus => &["Mean", "+Error", "-Error"],
            YFormat::MeanUpperLower => &["Mean", "Upper", "Lower"],
        }
    }
}

/// Type of a variable in a multiple-variables table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VariableType {
    /// Decided from the content (text → categorical, numbers → continuous).
    #[default]
    Auto,
    /// Numeric variable.
    Continuous,
    /// Categorical variable (levels).
    Categorical,
    /// Row label (not analysed).
    Label,
}

impl VariableType {
    /// All types.
    pub const ALL: [VariableType; 4] = [
        VariableType::Auto,
        VariableType::Continuous,
        VariableType::Categorical,
        VariableType::Label,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            VariableType::Auto => "Auto",
            VariableType::Continuous => "Continuous",
            VariableType::Categorical => "Categorical",
            VariableType::Label => "Label",
        }
    }
}
