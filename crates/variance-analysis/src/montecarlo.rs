//! Monte Carlo simulation: a simulation is repeated many times with new random values,
//! each simulated data set is analysed exactly like an existing analysis of the
//! simulation analyses it, and chosen results are tabulated; a criterion (e.g. P < 0.05)
//! gives the proportion of simulations that meet it (e.g. the power of a test).

use crate::build::{ci, int, num, txt};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisDef, AnalysisInput, AnalysisResult, Family, GraphHint, find, input_err, run};
use variance_core::Project;
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultsSheet};
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_stats::proportion::{ProportionCi, proportion_ci};

/// Identifier of this analysis.
pub const ID: &str = "monte_carlo";

/// Analyses whose results can be repeated by a Monte Carlo analysis.
const SIMULATIONS: &[&str] = &["sim_xy", "sim_column", "sim_contingency"];

/// At most this many results are tabulated when none are named.
const MAX_DEFAULT_VALUES: usize = 24;

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![AnalysisDef {
        id: ID,
        name: "Monte Carlo Simulation",
        family: Family::Simulation,
        tables: &[],
        description: "Repeat a simulation and the analysis of its data many times; tabulate \
                      results and count the simulations that meet a criterion (e.g. the \
                      power of a test).",
        params,
        run: run_monte_carlo,
        graph: GraphHint::None,
    }]
}

/// The comparisons of the criterion, by key, with their symbol.
const CONDITIONS: &[(&str, &str)] = &[("lt", "<"), ("le", "≤"), ("gt", ">"), ("ge", "≥")];

/// The options of the analysis *Monte Carlo Simulation*.
fn params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "simulations",
            "Number of simulations",
            "Simulations",
            ParamKind::Integer { default: 1000, min: 1, max: 1_000_000 },
        ),
        ParamSpec {
            help: "0 = a seed drawn when the analysis is created, kept when it is recalculated (Run Simulation Again draws a new one).",
            ..ParamSpec::new(
                "seed",
                "Random seed",
                "Simulations",
                ParamKind::Integer { default: 0, min: 0, max: 1 << 40 },
            )
        },
        ParamSpec {
            help: "Name of a results sheet analysing the simulated data; empty = the first one.",
            ..ParamSpec::new(
                "analysis",
                "Analysis to repeat",
                "Values to collect",
                ParamKind::Text(""),
            )
        },
        ParamSpec {
            help: "Row labels of the results, separated by ';' (empty = every value of the \
                   first results tab).",
            ..ParamSpec::new(
                "values",
                "Results to tabulate",
                "Values to collect",
                ParamKind::Text(""),
            )
        },
        ParamSpec {
            help: "Row label of the result the criterion applies to; empty = no criterion.",
            ..ParamSpec::new(
                "hit_value",
                "Count a simulation when the result",
                "Criterion",
                ParamKind::Text("P value"),
            )
        },
        ParamSpec::new(
            "hit_condition",
            "is",
            "Criterion",
            ParamKind::Choice { default: "lt", options: CONDITIONS },
        ),
        ParamSpec::new(
            "hit_threshold",
            "than",
            "Criterion",
            ParamKind::Number { default: 0.05, min: -1e300, max: 1e300 },
        ),
    ]
}

/// A tabulated result: the cell `column` of the row `label` of the results tab `tab`.
#[derive(Debug, Clone, PartialEq)]
struct ValueKey {
    tab: String,
    label: String,
    column: usize,
    title: String,
}

impl ValueKey {
    /// The value of this cell in `book`, when the tab, the row and a number are there.
    fn read(&self, book: &ResultBook) -> Option<f64> {
        let tab = book.tabs.iter().find(|t| t.name == self.tab)?;
        tab.find(&self.label)?.cells.get(self.column)?.as_f64()
    }
}

/// Every numeric cell of the rows named `labels` (or of the first tab when `labels` is
/// empty), as stable keys.
fn value_keys(book: &ResultBook, labels: &[String]) -> Vec<ValueKey> {
    let mut keys = Vec::new();
    let tabs: Vec<&ResultTab> = if labels.is_empty() {
        book.tabs.iter().take(1).collect()
    } else {
        book.tabs.iter().collect()
    };
    for tab in tabs {
        for row in &tab.rows {
            let wanted = labels.is_empty()
                || labels.iter().any(|l| l.eq_ignore_ascii_case(row.label.trim()));
            if !wanted || keys.iter().any(|k: &ValueKey| k.tab == tab.name && k.label == row.label)
            {
                continue;
            }
            let numeric: Vec<usize> =
                (0..row.cells.len()).filter(|&c| row.cells[c].as_f64().is_some()).collect();
            for &c in &numeric {
                let title = match (numeric.len() > 1, tab.columns.get(c)) {
                    (true, Some(col)) if !col.is_empty() => format!("{} ({col})", row.label.trim()),
                    _ => row.label.trim().to_string(),
                };
                keys.push(ValueKey {
                    tab: tab.name.clone(),
                    label: row.label.clone(),
                    column: c,
                    title,
                });
            }
        }
    }
    if labels.is_empty() {
        keys.truncate(MAX_DEFAULT_VALUES);
    }
    // The same row name in two tabs (the P value of a test and that of the normality of its
    // residuals): the tab name tells the columns apart.
    let titles: Vec<String> = keys.iter().map(|k| k.title.clone()).collect();
    for k in &mut keys {
        if titles.iter().filter(|t| **t == k.title).count() > 1 {
            k.title = format!("{} [{}]", k.title, k.tab);
        }
    }
    keys
}

/// First numeric value of the first row named `label`, in any tab.
fn first_value(book: &ResultBook, label: &str) -> Option<f64> {
    book.tabs
        .iter()
        .flat_map(|t| t.rows.iter())
        .filter(|r| r.label.trim().eq_ignore_ascii_case(label))
        .find_map(|r| r.cells.iter().find_map(variance_core::results::ResultValue::as_f64))
}

/// The simulation analysed by this Monte Carlo sheet, the analysis repeated on its data,
/// and their definitions.
struct Chain<'p> {
    sim: &'p ResultsSheet,
    target: &'p ResultsSheet,
    sim_def: &'static AnalysisDef,
    target_def: &'static AnalysisDef,
    /// The data the simulation reads.
    sim_input: &'p DataTable,
}

impl<'p> Chain<'p> {
    /// Finds the simulation (the input of this sheet) and the analysis to repeat: the one
    /// named by the user, or else the first analysis of the simulated data.
    fn read(input: &AnalysisInput<'p>) -> AnalysisResult<Self> {
        let project: &'p Project = input.project;
        let sim_id = input.input_id.ok_or_else(|| {
            input_err("a Monte Carlo analysis analyses the results of a simulation of the project")
        })?;
        let sim = project
            .sheet(sim_id)
            .and_then(|s| s.as_results())
            .filter(|r| SIMULATIONS.contains(&r.analysis.as_str()))
            .ok_or_else(|| {
                input_err(
                    "choose the results of a simulation (Random XY Data, Random Groups or \
                     Random 2×2 Table) as the data of a Monte Carlo analysis",
                )
            })?;
        let wanted = input.params.str("analysis", "").trim();
        let target = project
            .sheets
            .iter()
            .filter_map(|s| Some((s, s.as_results()?)))
            .filter(|(_, r)| r.input == sim_id && r.analysis != ID)
            .find(|(s, _)| wanted.is_empty() || s.name.eq_ignore_ascii_case(wanted))
            .map(|(_, r)| r)
            .ok_or_else(|| {
                input_err(if wanted.is_empty() {
                    "analyse the simulated data first (e.g. with a t test): the Monte Carlo \
                     analysis repeats that analysis on every simulated data set"
                        .to_string()
                } else {
                    format!("no analysis named '{wanted}' analyses these simulated data")
                })
            })?;
        let sim_def = find(&sim.analysis).ok_or_else(|| input_err("unknown simulation"))?;
        let target_def = find(&target.analysis)
            .ok_or_else(|| input_err(format!("unknown analysis '{}'", target.analysis)))?;
        let sim_input = project
            .table(sim.input, sim.input_output)
            .ok_or_else(|| input_err("the data used by the simulation no longer exist"))?;
        Ok(Self { sim, target, sim_def, target_def, sim_input })
    }

    /// One simulation, from `seed`, and the analysis of its data.
    fn simulate_once(&self, project: &Project, seed: u64) -> AnalysisResult<ResultBook> {
        let mut sim_params = self.sim.params.clone();
        sim_params.set_f64("seed", seed as f64);
        let book = run(
            self.sim_def,
            self.sim_input,
            &self.sim.datasets,
            &sim_params,
            project,
            "Simulation",
            Some(self.sim.input),
        )?;
        let data = book
            .outputs
            .into_iter()
            .nth(self.target.input_output.unwrap_or(0))
            .ok_or_else(|| input_err("the simulation produced no data"))?;
        run(
            self.target_def,
            &data.table,
            &self.target.datasets,
            &self.target.params,
            project,
            "Simulated data",
            None,
        )
    }

    /// Repeats the simulation `n` times, from the seed after `base`, with the analysis of
    /// each simulated data set; tabulates the results named `labels` (see `value_keys`) and
    /// counts the simulations that meet the criterion.
    fn repeat(
        &self,
        project: &Project,
        (n, base): (usize, u64),
        labels: &[String],
        criterion: &Criterion<'_>,
    ) -> Tally {
        let mut tally = Tally {
            keys: Vec::new(),
            columns: Vec::new(),
            completed: 0,
            evaluated: 0,
            hits: 0,
            first_error: None,
        };
        for k in 0..n {
            let book = match self.simulate_once(project, base + k as u64 + 1) {
                Ok(b) => b,
                Err(e) => {
                    tally.first_error.get_or_insert_with(|| e.to_string());
                    continue;
                }
            };
            if tally.keys.is_empty() {
                tally.keys = value_keys(&book, labels);
                tally.columns = vec![Vec::new(); tally.keys.len()];
                // Simulations that failed before this one have no values.
                for col in &mut tally.columns {
                    col.resize(tally.completed, f64::NAN);
                }
            }
            for (key, col) in tally.keys.iter().zip(&mut tally.columns) {
                col.push(key.read(&book).unwrap_or(f64::NAN));
            }
            if !criterion.label.is_empty()
                && let Some(v) = first_value(&book, &criterion.label)
            {
                tally.evaluated += 1;
                tally.hits += usize::from(criterion.is_met(v));
            }
            tally.completed += 1;
        }
        tally
    }
}

/// The criterion counted: a result compared with a threshold (e.g. P value < 0.05).
struct Criterion<'a> {
    /// Name of the row of the result; empty without criterion.
    label: String,
    threshold: f64,
    /// `lt`, `le`, `gt` or `ge` (see `CONDITIONS`).
    condition: &'a str,
}

impl<'a> Criterion<'a> {
    /// Reads the criterion from the options.
    fn read(input: &AnalysisInput<'a>) -> Self {
        Self {
            label: input.params.str("hit_value", "").trim().to_string(),
            threshold: input.params.f64("hit_threshold", 0.05),
            condition: input.params.str("hit_condition", "lt"),
        }
    }

    /// Whether the value `v` meets the criterion.
    fn is_met(&self, v: f64) -> bool {
        match self.condition {
            "le" => v <= self.threshold,
            "gt" => v > self.threshold,
            "ge" => v >= self.threshold,
            _ => v < self.threshold,
        }
    }
}

/// What the repeated simulations gave.
struct Tally {
    /// The results tabulated, found in the first simulation analysed.
    keys: Vec<ValueKey>,
    /// Their values: one column per result, one value per simulation completed.
    columns: Vec<Vec<f64>>,
    /// Simulations whose analysis succeeded.
    completed: usize,
    /// Simulations whose results include the value of the criterion.
    evaluated: usize,
    /// Simulations that meet the criterion.
    hits: usize,
    /// Message of the first simulation that failed.
    first_error: Option<String>,
}

/// Runs the analysis *Monte Carlo Simulation*.
fn run_monte_carlo(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let chain = Chain::read(input)?;
    let n = input.params.usize("simulations", 1000).clamp(1, 1_000_000);
    // Seeds stay below 2^53 so that they are stored exactly; 0 means "automatic".
    let base = match input.params.usize("seed", 0) as u64 {
        0 => input.params.f64("auto_seed", 1.0) as u64,
        s => s,
    } % (1 << 40);
    let labels: Vec<String> = input
        .params
        .str("values", "")
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let criterion = Criterion::read(input);
    let tally = chain.repeat(input.project, (n, base), &labels, &criterion);
    if tally.completed == 0 {
        return Err(input_err(format!(
            "every simulation failed: {}",
            tally.first_error.unwrap_or_else(|| "no result".into())
        )));
    }
    if tally.keys.is_empty() && criterion.label.is_empty() {
        return Err(input_err(format!(
            "none of the results to tabulate was found in '{}'",
            chain.target_def.name
        )));
    }
    let mut book = ResultBook::default();
    book.tabs.push(summary_tab(&tally));
    if !criterion.label.is_empty() {
        book.tabs.push(criterion_tab(&criterion, &tally, chain.target_def.name));
    }
    book.tabs.push(simulations_tab(&chain, (n, base), &tally));
    if !tally.keys.is_empty() {
        book.outputs
            .push(OutputTable { name: "Tabulated values".into(), table: tabulated_values(&tally) });
    }
    Ok(book)
}

/// The distribution of every tabulated result: mean, SD, median and 95 % range.
fn summary_tab(tally: &Tally) -> ResultTab {
    let mut summary = ResultTab::new(
        "Summary",
        vec![
            "Mean".into(),
            "SD".into(),
            "2.5th percentile".into(),
            "Median".into(),
            "97.5th percentile".into(),
            "N".into(),
        ],
    );
    for (key, col) in tally.keys.iter().zip(&tally.columns) {
        let mut v: Vec<f64> = col.iter().copied().filter(|x| x.is_finite()).collect();
        if v.is_empty() {
            summary.row(key.title.clone(), vec![txt("no value")]);
            continue;
        }
        v.sort_by(f64::total_cmp);
        let m = v.len() as f64;
        let mean = v.iter().sum::<f64>() / m;
        let sd = if v.len() > 1 {
            (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (m - 1.0)).sqrt()
        } else {
            f64::NAN
        };
        let q = |p: f64| variance_stats::descriptive::percentile(&v, p);
        summary.row(
            key.title.clone(),
            vec![num(mean), num(sd), num(q(0.025)), num(q(0.5)), num(q(0.975)), int(v.len())],
        );
    }
    summary
}

/// The proportion of the simulations that meet the criterion, with its confidence
/// interval; `target` names the analysis repeated.
fn criterion_tab(criterion: &Criterion<'_>, tally: &Tally, target: &str) -> ResultTab {
    let Criterion { label: hit_label, threshold, condition } = criterion;
    let (evaluated, hits) = (tally.evaluated, tally.hits);
    let symbol = CONDITIONS.iter().find(|c| c.0 == *condition).map_or("<", |c| c.1);
    let mut tab = ResultTab::new("Criterion", vec!["Value".into()]);
    tab.row("Criterion", vec![txt(format!("{hit_label} {symbol} {threshold}"))]);
    if evaluated == 0 {
        tab.row("Simulations with that result", vec![int(0)]);
        tab.row(
            "Note",
            vec![txt(format!("'{hit_label}' was not found in the results of '{target}'"))],
        );
    } else {
        let interval =
            proportion_ci(hits as f64, evaluated as f64, 0.95, ProportionCi::WilsonBrown);
        tab.row("Simulations with that result", vec![int(evaluated)])
            .row("Simulations meeting the criterion", vec![int(hits)])
            .row("Proportion meeting the criterion", vec![num(hits as f64 / evaluated as f64)])
            .row("95% CI of the proportion (Wilson score)", vec![ci(interval)]);
    }
    tab
}

/// What was repeated, how many times, the first seed and the first failure.
fn simulations_tab(chain: &Chain<'_>, (n, base): (usize, u64), tally: &Tally) -> ResultTab {
    let mut tab = ResultTab::new("Simulations", vec!["Value".into()]);
    tab.row("Simulation repeated", vec![txt(chain.sim_def.name)])
        .row("Analysis repeated", vec![txt(chain.target_def.name)])
        .row("Simulations requested", vec![int(n)])
        .row("Simulations completed", vec![int(tally.completed)])
        .row("Simulations failed", vec![int(n - tally.completed)])
        .row("First random seed", vec![int(base as usize + 1)]);
    if let Some(e) = &tally.first_error {
        tab.row("First failure", vec![txt(e.clone())]);
    }
    tab
}

/// The tabulated values: one data set per result, one row per simulation completed.
fn tabulated_values(tally: &Tally) -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 0, tally.completed);
    for (key, col) in tally.keys.iter().zip(&tally.columns) {
        let d = t.datasets.len();
        t.push_dataset(&key.title);
        for (r, v) in col.iter().enumerate() {
            if v.is_finite() {
                t.set_number(GridCol::Y(d, 0), r, *v);
            }
        }
    }
    t
}
