//! Shapes of the tables that the analyses need: the type of the table, the place of the data
//! in it, and the settings of the Start window that create it.

use crate::dialogs::welcome::{WelcomeState, YChoice};
use variance_engine::core::TableKind;

/// Shape of a table: its type and the place of the data in it.
pub(super) struct Shape {
    /// Type of the table.
    pub kind: TableKind,
    /// How to arrange the data.
    pub text: &'static str,
    /// Number of data sets that the analysis needs.
    pub at_least: usize,
    /// Number of data sets of a new table.
    pub datasets: usize,
    /// Number of subcolumns per data set of a new table.
    pub replicates: usize,
    /// How the values of a new table are entered.
    pub entry: YChoice,
    /// Example of the Start window that has this shape.
    pub sample: Option<usize>,
}

impl Shape {
    /// The Start window, ready to create a table of this shape.
    pub(super) fn new_table(&self) -> WelcomeState {
        WelcomeState {
            kind: self.kind,
            datasets: self.datasets,
            replicates: self.replicates,
            y_choice: self.entry,
            sample: self.sample.unwrap_or_default(),
            defaults_applied: true,
            ..WelcomeState::default()
        }
    }
}

/// One factor: a column per group.
const COLUMNS: Shape = Shape {
    kind: TableKind::Column,
    text: "One column per group, one value per row.",
    at_least: 2,
    datasets: 2,
    replicates: 1,
    entry: YChoice::Single,
    sample: Some(2),
};
/// A single column.
const COLUMN: Shape =
    Shape { text: "One column, one value per row.", at_least: 1, datasets: 1, ..COLUMNS };
/// One group.
pub(super) static ONE_COLUMN: Shape = COLUMN;
/// List of P values.
pub(super) static P_VALUES: Shape =
    Shape { text: "One column with the list of P values.", sample: None, ..COLUMN };
/// Groups to describe, whatever their number.
pub(super) static ANY_COLUMNS: Shape = Shape { at_least: 1, ..COLUMNS };
/// Two independent groups.
pub(super) static TWO_COLUMNS: Shape = COLUMNS;
/// Three independent groups or more.
pub(super) static MORE_COLUMNS: Shape =
    Shape { at_least: 3, datasets: 3, sample: Some(0), ..COLUMNS };
/// Controls and patients of a diagnostic test.
pub(super) static CONTROLS_AND_PATIENTS: Shape = Shape {
    text: "The values of the controls in the first column, those of the patients in the second.",
    sample: Some(5),
    ..COLUMNS
};

/// One factor, matched values: a subject per row.
const SUBJECTS: Shape = Shape {
    text: "One row per subject, one column per measurement.",
    entry: YChoice::Paired,
    sample: Some(1),
    ..COLUMNS
};
/// The same subjects measured twice.
pub(super) static TWICE: Shape = SUBJECTS;
/// The same volunteers under two treatments.
pub(super) static CROSSOVER: Shape = Shape { sample: Some(8), ..SUBJECTS };
/// The same subjects measured three times or more.
pub(super) static OVER_TIME: Shape =
    Shape { at_least: 3, datasets: 3, sample: Some(3), ..SUBJECTS };
/// The same samples measured by two methods.
pub(super) static TWO_METHODS: Shape =
    Shape { text: "One row per sample, one column per method.", sample: Some(4), ..SUBJECTS };
/// The same subjects measured by several raters.
pub(super) static RATER_COLUMNS: Shape = Shape {
    text: "One row per subject, one column per rater.",
    datasets: 3,
    sample: Some(7),
    ..SUBJECTS
};

/// Units measured several times each.
const UNITS: Shape = Shape {
    kind: TableKind::Nested,
    text: "One data set per group, one subcolumn per unit (an animal, a culture), and its measurements in rows.",
    replicates: 3,
    sample: Some(0),
    ..COLUMNS
};
/// Two groups of units.
pub(super) static TWO_NESTED: Shape = UNITS;
/// Three groups of units or more.
pub(super) static MORE_NESTED: Shape = Shape { at_least: 3, datasets: 3, sample: Some(1), ..UNITS };

/// Two factors.
const FACTORS: Shape = Shape {
    kind: TableKind::Grouped,
    text: "One factor in rows, the other in data sets, the replicates side by side.",
    replicates: 3,
    entry: YChoice::Replicates,
    sample: Some(0),
    ..COLUMNS
};
/// Two factors, every value from a different subject.
pub(super) static TWO_FACTORS: Shape = FACTORS;
/// Two factors, each subject measured in every row.
pub(super) static FOLLOWED_GROUPS: Shape = Shape {
    text: "The times in rows, one data set per group; each subcolumn follows one subject.",
    sample: Some(1),
    ..FACTORS
};
/// Two factors, each subject measured in every cell.
pub(super) static FOLLOWED_EVERYWHERE: Shape = Shape {
    text: "One factor in rows, the other in data sets; the same subcolumn is the same subject everywhere.",
    ..FACTORS
};
/// Three factors.
pub(super) static THREE_FACTORS: Shape = Shape {
    text: "Factor A in rows, and one data set per combination of the other two, in the order B1C1, B2C1, B1C2, B2C2.",
    at_least: 4,
    datasets: 4,
    sample: Some(2),
    ..FACTORS
};
/// Many variables measured in two groups of subjects.
pub(super) static VARIABLE_ROWS: Shape = Shape {
    text: "One variable per row, one data set per group, one subcolumn per subject.",
    sample: Some(3),
    ..FACTORS
};
/// Many variables measured twice in the same subjects.
pub(super) static VARIABLE_ROWS_TWICE: Shape = Shape {
    text: "One variable per row, one data set per measurement; the same subcolumn is the same subject in both.",
    sample: Some(3),
    ..FACTORS
};

/// Counts of subjects.
const COUNTS: Shape = Shape {
    kind: TableKind::Contingency,
    text: "One row per group, one column per outcome. The cells count subjects: no percentages.",
    sample: Some(0),
    ..COLUMNS
};
/// Two groups, two outcomes.
pub(super) static TWO_BY_TWO: Shape = COUNTS;
/// More groups or more categories.
pub(super) static MORE_COUNTS: Shape = Shape {
    text: "One row per group, one column per category. The cells count subjects: no percentages.",
    datasets: 3,
    sample: Some(1),
    ..COUNTS
};
/// Ordered groups, two outcomes.
pub(super) static DOSE_ROWS: Shape = Shape {
    text: "One row per dose, three at least, in increasing order; two columns, yes and no. The cells count subjects.",
    sample: None,
    ..COUNTS
};
/// Two answers of each subject.
pub(super) static PAIRS_OF_ANSWERS: Shape = Shape {
    text: "The first condition in rows, the second in columns, yes then no. The cells count the pairs.",
    sample: Some(2),
    ..COUNTS
};
/// Categories given by two raters.
pub(super) static TWO_RATERS: Shape = Shape {
    text: "The categories of the first rater in rows, those of the second in columns, in the same order. The cells count the cases.",
    datasets: 3,
    sample: Some(3),
    ..COUNTS
};
/// Results of a test against the true state.
pub(super) static TEST_AND_DISEASE: Shape = Shape {
    text: "The test in rows, positive then negative; the disease in columns, present then absent. The cells count subjects.",
    ..COUNTS
};
/// Categories counted once.
pub(super) static ONE_COUNT: Shape = Shape {
    kind: TableKind::PartsOfWhole,
    text: "One row per category, with the number counted.",
    at_least: 1,
    datasets: 1,
    ..COUNTS
};

/// Times until an event.
const TIMES: Shape = Shape {
    kind: TableKind::Survival,
    text: "One row per subject: the time in X, then 1 for the event or 0 if it has not happened, in the column of the group.",
    at_least: 1,
    sample: Some(0),
    ..COLUMNS
};
/// Times of any number of groups.
pub(super) static ANY_TIMES: Shape = TIMES;
/// Times of three groups or more.
pub(super) static MORE_TIMES: Shape = Shape { at_least: 3, datasets: 3, sample: Some(1), ..TIMES };

/// Y as a function of X.
const X_AND_Y: Shape = Shape {
    kind: TableKind::XY,
    text: "X in the first column, Y in the next one.",
    at_least: 1,
    datasets: 1,
    sample: Some(1),
    ..COLUMNS
};
/// A measurement that depends on X.
pub(super) static X_THEN_Y: Shape = X_AND_Y;
/// Two variables of the same subjects.
pub(super) static TWO_VARIABLES: Shape =
    Shape { text: "One row per subject: one variable in X, the other in Y.", ..X_AND_Y };
/// A yes or no that depends on X.
pub(super) static X_THEN_YES_OR_NO: Shape = Shape {
    text: "X in the first column, then Y coded 1 for yes and 0 for no.",
    sample: None,
    ..X_AND_Y
};
/// The same samples measured by two methods, to draw the line that links them.
pub(super) static METHODS_IN_XY: Shape = Shape {
    text: "One row per sample: one method in X, the other in Y.",
    sample: Some(7),
    ..X_AND_Y
};
/// Groups with the baseline of each subject.
pub(super) static BASELINE_AND_FINAL: Shape = Shape {
    text: "The baseline in X, the final value in Y, one data set per group.",
    at_least: 2,
    datasets: 3,
    sample: Some(9),
    ..X_AND_Y
};
/// Points to fit.
const POINTS: Shape = Shape {
    text: "The dose or the time in X, the response in Y, the replicates side by side.",
    replicates: 2,
    entry: YChoice::Replicates,
    sample: Some(0),
    ..X_AND_Y
};
/// Points of a curve.
pub(super) static CURVE: Shape = POINTS;
/// Points of a time course.
pub(super) static TIME_COURSE: Shape = Shape { sample: Some(2), ..POINTS };
/// Standards and unknowns of an assay.
pub(super) static STANDARDS: Shape = Shape {
    text: "The standards first, with their known amount in X; then the unknowns, with X left empty.",
    sample: Some(4),
    ..POINTS
};

/// Several variables of the same subjects.
const VARIABLES: Shape = Shape {
    kind: TableKind::MultipleVariables,
    text: "One row per subject, one column per variable.",
    datasets: 4,
    sample: Some(0),
    ..COLUMNS
};
/// A variable and those that may explain it.
pub(super) static OUTCOME_AND_VARIABLES: Shape = VARIABLES;
/// Two variables and those to adjust for.
pub(super) static ADJUSTED_VARIABLES: Shape = Shape { at_least: 3, sample: Some(7), ..VARIABLES };
/// Many variables to explore.
pub(super) static MANY_VARIABLES: Shape = Shape { datasets: 6, sample: Some(1), ..VARIABLES };
/// Numbers of events and the variables that may explain them.
pub(super) static EVENT_COUNTS: Shape = Shape { sample: Some(3), ..VARIABLES };
/// Numbers of events that vary a lot.
pub(super) static SCATTERED_COUNTS: Shape = Shape { sample: Some(5), ..VARIABLES };
/// Times until an event and the variables that may explain them.
pub(super) static TIMES_AND_VARIABLES: Shape = Shape {
    text: "One row per subject: the time, the event (1, or 0 if it has not happened), then one column per variable.",
    at_least: 3,
    sample: Some(2),
    ..VARIABLES
};
/// Yes or no of the same subjects under several conditions.
pub(super) static YES_OR_NO_COLUMNS: Shape = Shape {
    text: "One row per subject, one column per condition, coded 1 for yes and 0 for no.",
    at_least: 3,
    datasets: 3,
    sample: Some(9),
    ..VARIABLES
};
/// Counts of a two by two table per stratum.
pub(super) static STRATA_COUNTS: Shape = Shape {
    text: "One row per combination of stratum, group and outcome, with its number of subjects in the last column.",
    at_least: 4,
    sample: Some(10),
    ..VARIABLES
};
/// Stratum, group, and outcome of each subject.
pub(super) static STRATA_SUBJECTS: Shape = Shape {
    text: "One row per subject: the stratum, the group, then the outcome.",
    at_least: 3,
    datasets: 3,
    sample: None,
    ..VARIABLES
};
/// Categories given by several raters.
pub(super) static SEVERAL_RATERS: Shape =
    Shape { text: "One row per subject, one column per rater.", sample: Some(4), ..VARIABLES };
/// Answers to a questionnaire.
pub(super) static QUESTIONNAIRE: Shape = Shape {
    text: "One row per person, one column per item.",
    datasets: 8,
    sample: Some(8),
    ..VARIABLES
};
/// Diagnosis and markers of the same subjects.
pub(super) static MARKERS: Shape = Shape {
    text: "One row per subject: the diagnosis (1 for ill, 0 for not), then one column per marker.",
    at_least: 3,
    sample: Some(6),
    ..VARIABLES
};
