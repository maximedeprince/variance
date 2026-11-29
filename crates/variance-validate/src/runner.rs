//! Runs Variance on the cases, through the analysis registry exactly as the application
//! does (defaults merged with the parameters, panics caught).

use crate::case::{Case, Outcome, Status};
use crate::{extract, tables};
use serde_json::Value;
use std::cell::RefCell;
use std::sync::Once;
use variance_core::params::{ParamSet, ParamValue};
use variance_core::results::ResultsSheet;
use variance_core::table::{DataTable, TableKind, YFormat};
use variance_core::{Project, SheetContent, SheetId};

thread_local! {
    static LAST_PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Replaces the default panic message (printed on stderr for every caught panic) by a note
/// kept for the case being run, so that a crash inside an analysis is reported in its
/// outcome instead of flooding the console.
pub fn quiet_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "panic".to_string()
            };
            let at = info
                .location()
                .map(|l| format!(" at {}:{}", l.file(), l.line()))
                .unwrap_or_default();
            LAST_PANIC.with(|p| *p.borrow_mut() = Some(format!("{msg}{at}")));
        }));
    });
}

/// Parameters of a case as a Variance parameter set.
pub fn params_of(case: &Case) -> ParamSet {
    let mut p = ParamSet::new();
    for (k, v) in &case.params {
        match v {
            Value::Bool(b) => p.set_bool(k, *b),
            Value::Number(n) => p.set_f64(k, n.as_f64().unwrap_or(f64::NAN)),
            Value::String(s) => p.set_str(k, s),
            Value::Array(a) => {
                p.set(k, ParamValue::Numbers(a.iter().filter_map(Value::as_f64).collect()));
            }
            _ => {}
        }
    }
    p
}

/// Variance's result tables of a case, as text (one line per row), for investigations.
pub fn tables_text(case: &Case) -> String {
    let Some(def) = variance_analysis::find(&case.analysis) else {
        return format!("unknown analysis '{}'", case.analysis);
    };
    let table = tables::build(&case.table);
    let params = params_of(case);
    let project = Project::new();
    match variance_analysis::run(def, &table, &[], &params, &project, "Data", None) {
        Ok(book) => {
            let mut out = String::new();
            for tab in &book.tabs {
                out.push_str(&format!("[{}] {}\n", tab.name, tab.columns.join(" | ")));
                for r in &tab.rows {
                    let cells: Vec<String> = r.cells.iter().map(|c| format!("{c:?}")).collect();
                    out.push_str(&format!("  {:?} {}: {}\n", r.style, r.label, cells.join(" | ")));
                }
            }
            for w in &book.warnings {
                out.push_str(&format!("warning: {w}\n"));
            }
            out
        }
        Err(e) => format!("error: {e}"),
    }
}

/// Builds the synthetic project required by `monte_carlo` (a dummy data table, a simulation
/// results sheet, and a target analysis sheet) and returns `(project, sim_sheet_id, mc_params)`.
///
/// # Panics
///
/// Panics if adding the synthetic sheets to an empty [`Project`] fails.
pub fn build_monte_carlo_project(case: &Case, params: &ParamSet) -> (Project, SheetId, ParamSet) {
    let mut project = Project::new();
    let data = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 2);
    let data_id = project.add_sheet("Data", SheetContent::Data(data)).expect("add data sheet");

    let sim_analysis =
        case.params.get("sim_analysis").and_then(Value::as_str).unwrap_or("sim_column").to_string();
    let target_analysis =
        case.params.get("target_analysis").and_then(Value::as_str).unwrap_or("ttest").to_string();

    let mut sim_params = ParamSet::new();
    let mut target_params = ParamSet::new();
    let mut mc_params = ParamSet::new();
    for (k, v) in &params.0 {
        if let Some(rest) = k.strip_prefix("sim_") {
            if rest != "analysis" {
                sim_params.0.insert(rest.to_string(), v.clone());
            }
        } else if let Some(rest) = k.strip_prefix("target_") {
            if rest != "analysis" {
                target_params.0.insert(rest.to_string(), v.clone());
            }
        } else {
            mc_params.0.insert(k.clone(), v.clone());
        }
    }

    let sim_sheet = ResultsSheet::new(&sim_analysis, data_id, sim_params);
    let sim_id = project
        .add_sheet("Simulation", SheetContent::Results(sim_sheet))
        .expect("add simulation sheet");

    let mut target_sheet = ResultsSheet::new(&target_analysis, sim_id, target_params);
    target_sheet.input_output = Some(0);
    let _ = project.add_sheet("Target", SheetContent::Results(target_sheet));

    (project, sim_id, mc_params)
}

/// Runs one case.
pub fn run_case(case: &Case) -> Outcome {
    let Some(def) = variance_analysis::find(&case.analysis) else {
        return Outcome::error(&case.id, format!("unknown analysis '{}'", case.analysis));
    };
    let table = tables::build(&case.table);
    let params = params_of(case);
    let (project, input_id, run_params) = if case.analysis == "monte_carlo" {
        let (p, sid, mp) = build_monte_carlo_project(case, &params);
        (p, Some(sid), mp)
    } else {
        (Project::new(), None, params)
    };
    LAST_PANIC.with(|p| *p.borrow_mut() = None);
    match variance_analysis::run(def, &table, &[], &run_params, &project, "Data", input_id) {
        Ok(book) => match extract::extract(case, &book) {
            Ok(mut out) => {
                out.warnings = book.warnings.clone();
                out
            }
            Err(e) => Outcome {
                status: Status::Error,
                message: format!("extraction: {e}"),
                ..Outcome::ok(&case.id)
            },
        },
        Err(e) => {
            let mut msg = e.to_string();
            if let Some(p) = LAST_PANIC.with(|p| p.borrow_mut().take()) {
                msg.push_str(&format!(" [panic: {p}]"));
            }
            Outcome::error(&case.id, msg)
        }
    }
}

/// Runs all cases on `threads` threads, keeping their order. Each thread takes the next case
/// not yet started, so that a few slow cases do not hold up a whole block.
pub fn run_all(cases: &[Case], threads: usize) -> Vec<Outcome> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    quiet_panics();
    let threads = threads.max(1).min(cases.len().max(1));
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, Outcome)> = Vec::with_capacity(cases.len());
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= cases.len() {
                            break;
                        }
                        mine.push((i, run_case(&cases[i])));
                    }
                    mine
                })
            })
            .collect();
        for h in handles {
            done.extend(h.join().unwrap_or_default());
        }
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, o)| o).collect()
}
