//! What "Which Test?" recommends: an analysis, the settings that make it the right one, and
//! the shape of the table that it needs.

use super::shapes::{ONE_COLUMN, Shape};
use variance_engine::analysis::spec::{ParamKind, ParamSpec};
use variance_engine::analysis::{AnalysisDef, find};
use variance_engine::core::table::DataTable;
use variance_engine::core::{ParamSet, TableKind};

/// A setting and its value: the key of the setting and that of the option (`true` or `false`
/// for a check box).
pub(super) type Setting = (&'static str, &'static str);

/// Settings that choose the two data sets to compare, in the analyses that take only two.
const PAIR: [&str; 4] = ["a", "b", "controls", "patients"];

/// An analysis recommended by the help.
pub(super) struct Advice {
    /// Name of the test.
    pub name: &'static str,
    /// What makes it the one to choose rather than the other analyses that suit the answers.
    pub when: &'static str,
    /// Why it answers the question, in one or two sentences.
    pub why: &'static str,
    /// Identifier of the analysis.
    pub analysis: &'static str,
    /// Settings on which the choice depends.
    pub settings: &'static [Setting],
    /// Settings that only the user can fill in: a known value, a margin, the variables.
    pub to_fill: &'static [&'static str],
    /// Table that holds the data.
    pub table: &'static Shape,
    /// Whether the analysis also accepts means computed elsewhere, with their SD and n.
    pub from_means: bool,
    /// Whether to say that the application has no nonparametric version of this analysis.
    pub no_ranks: bool,
}

/// An analysis without anything particular: the base of the others.
pub(super) const PLAIN: Advice = Advice {
    name: "",
    when: "",
    why: "",
    analysis: "",
    settings: &[],
    to_fill: &[],
    table: &ONE_COLUMN,
    from_means: false,
    no_ranks: false,
};

/// Whether a table of the project suits an analysis as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fit {
    /// The analysis can run on it.
    Suits,
    /// The analysis does not accept this type of table.
    OtherType,
    /// Right type, but nothing entered yet.
    Empty,
    /// Right type, but too few data sets filled in: how many there are, and how many it takes.
    TooFew(usize, usize),
    /// Right type, but means computed elsewhere where the analysis needs the values.
    OnlyMeans,
}

impl Advice {
    /// Definition of the analysis.
    pub(super) fn def(&self) -> Option<&'static AnalysisDef> {
        find(self.analysis)
    }

    /// Whether `table` suits the analysis as it is.
    pub(super) fn fit(&self, table: &DataTable) -> Fit {
        if !self.def().is_some_and(|def| def.accepts(table.kind)) {
            return Fit::OtherType;
        }
        // The X column of an XY table is one more variable.
        let columns = |kind: TableKind, n: usize| n + usize::from(kind == TableKind::XY);
        let used = table.used_datasets().len();
        let there = columns(table.kind, used);
        let needed = columns(self.table.kind, self.table.at_least);
        if used == 0 {
            Fit::Empty
        } else if there < needed {
            Fit::TooFew(there, needed)
        } else if table.kind == TableKind::Column && table.is_summary_format() && !self.from_means {
            Fit::OnlyMeans
        } else {
            Fit::Suits
        }
    }

    /// Writes the settings of the choice into `params`: those of the answers given on the way
    /// (`answered`), then those of the analysis.
    pub(super) fn apply(&self, answered: &[Setting], params: &mut ParamSet) {
        let schema = self.def().map(AnalysisDef::schema).unwrap_or_default();
        for &(key, value) in answered.iter().chain(self.settings) {
            match schema.iter().find(|spec| spec.key == key).map(|spec| &spec.kind) {
                Some(ParamKind::Bool(_)) => params.set_bool(key, value == "true"),
                Some(_) => params.set_str(key, value),
                None => {}
            }
        }
    }

    /// The settings to show, in the order of the parameters of the analysis: the label of
    /// each one, and its value (`None`: the user has to fill it in). With `pick_two`, the
    /// table has more data sets than an analysis of two groups compares.
    pub(super) fn shown(
        &self,
        answered: &[Setting],
        pick_two: bool,
    ) -> Vec<(&'static str, Option<&'static str>)> {
        let Some(def) = self.def() else { return Vec::new() };
        let mut params = def.default_params();
        self.apply(answered, &mut params);
        let value_of = |spec: &ParamSpec| {
            answered.iter().chain(self.settings).find(|(key, _)| *key == spec.key).map(|(_, v)| *v)
        };
        let to_fill = |key: &str| self.to_fill.contains(&key) || (pick_two && PAIR.contains(&key));
        def.schema()
            .iter()
            .filter(|spec| !spec.is_disabled(&params))
            .filter_map(|spec| match value_of(spec) {
                Some(value) => Some((spec.label, Some(option_label(spec, value)))),
                None => to_fill(spec.key).then_some((spec.label, None)),
            })
            .collect()
    }
}

/// Text of the option `value` of a setting.
fn option_label(spec: &ParamSpec, value: &'static str) -> &'static str {
    match &spec.kind {
        ParamKind::Choice { options, .. } => {
            options.iter().find(|(key, _)| *key == value).map_or(value, |(_, label)| label)
        }
        ParamKind::Bool(_) if value == "true" => "Yes",
        ParamKind::Bool(_) => "No",
        _ => value,
    }
}
