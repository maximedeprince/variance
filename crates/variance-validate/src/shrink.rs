//! Reduction of a divergent case to a minimal form: values, rows, groups are removed and the
//! values rounded as long as the same discrepancy remains (same verdict, same first
//! quantity in error). Each round evaluates all candidate reductions with Variance and
//! with a single call to R.

use crate::case::{Case, MvVar, Outcome, SurvGroup, TableSpec, read_jsonl, write_jsonl};
use crate::compare::{CaseCheck, Verdict, check_case};
use crate::rng::{round_dec, round_sig};
use crate::{ValidateError, ValidateResult, rbridge, runner};
use std::path::Path;

/// Discrepancy fingerprint kept invariant during shrinking: verdict and first failing base key.
fn signature(c: &CaseCheck) -> (Verdict, String) {
    let key = c
        .keys
        .iter()
        .find(|k| !k.ok)
        .map(|k| k.key.split('.').next().unwrap_or(&k.key).to_string())
        .unwrap_or_default();
    (c.verdict, key)
}

/// Counts ASCII digits in the JSON representation of `spec` as a secondary simplicity metric.
fn digits(spec: &TableSpec) -> usize {
    let s = serde_json::to_string(spec).unwrap_or_default();
    s.chars().filter(char::is_ascii_digit).count()
}

/// Applies `f` to every numeric Y/time value in `spec`, returning a modified copy.
fn map_values(spec: &TableSpec, f: &dyn Fn(f64) -> f64) -> TableSpec {
    let mut t = spec.clone();
    match &mut t {
        TableSpec::Column { columns, .. } => {
            columns.iter_mut().flatten().flatten().for_each(|v| *v = f(*v));
        }
        TableSpec::Xy { y, .. } => {
            y.iter_mut().flatten().flatten().flatten().for_each(|v| *v = f(*v));
        }
        TableSpec::Grouped { cells, .. } => {
            cells.iter_mut().flatten().flatten().flatten().for_each(|v| *v = f(*v));
        }
        TableSpec::Survival { groups, .. } => {
            groups.iter_mut().flat_map(|g| g.time.iter_mut()).for_each(|v| *v = f(*v).abs());
        }
        TableSpec::Nested { groups, .. } => {
            groups.iter_mut().flatten().flatten().flatten().for_each(|v| *v = f(*v));
        }
        TableSpec::Mv { vars } => {
            vars.iter_mut().flat_map(|v| v.values.iter_mut()).flatten().for_each(|v| *v = f(*v));
        }
        TableSpec::Summary { y, .. } => {
            y.iter_mut().flatten().flatten().flatten().for_each(|v| *v = f(*v));
        }
        TableSpec::Contingency { .. } => {}
    }
    t
}

/// Candidate reductions for a [`TableSpec::Column`] table.
fn column_candidates(columns: &[Vec<Option<f64>>], titles: &[String], out: &mut Vec<TableSpec>) {
    let rows = columns.iter().map(Vec::len).max().unwrap_or(0);
    for i in 0..rows {
        let mut c = columns.to_vec();
        for col in &mut c {
            if i < col.len() {
                col.remove(i);
            }
        }
        out.push(TableSpec::Column { columns: c, titles: titles.to_vec() });
    }
    for j in 0..columns.len() {
        for i in 0..columns[j].len() {
            if columns[j][i].is_some() {
                let mut c = columns.to_vec();
                c[j].remove(i);
                out.push(TableSpec::Column { columns: c, titles: titles.to_vec() });
            }
        }
        if columns.len() > 1 {
            let mut c = columns.to_vec();
            c.remove(j);
            let mut t = titles.to_vec();
            if j < t.len() {
                t.remove(j);
            }
            out.push(TableSpec::Column { columns: c, titles: t });
        }
    }
}

/// Candidate reductions for a [`TableSpec::Xy`] table.
fn xy_candidates(
    x: &[Option<f64>],
    y: &[Vec<Vec<Option<f64>>>],
    titles: &[String],
    out: &mut Vec<TableSpec>,
) {
    for i in 0..x.len() {
        let mut xx = x.to_vec();
        xx.remove(i);
        let yy = y
            .iter()
            .map(|d| {
                d.iter().enumerate().filter(|(r, _)| *r != i).map(|(_, v)| v.clone()).collect()
            })
            .collect();
        out.push(TableSpec::Xy { x: xx, y: yy, titles: titles.to_vec() });
    }
    if y.len() > 1 {
        for d in 0..y.len() {
            let mut yy = y.to_vec();
            yy.remove(d);
            out.push(TableSpec::Xy { x: x.to_vec(), y: yy, titles: Vec::new() });
        }
    }
    let reps = y.iter().flatten().map(Vec::len).max().unwrap_or(0);
    if reps > 1 {
        for k in 0..reps {
            let yy = y
                .iter()
                .map(|d| {
                    d.iter()
                        .map(|r| {
                            r.iter()
                                .enumerate()
                                .filter(|(kk, _)| *kk != k)
                                .map(|(_, v)| *v)
                                .collect()
                        })
                        .collect()
                })
                .collect();
            out.push(TableSpec::Xy { x: x.to_vec(), y: yy, titles: titles.to_vec() });
        }
    }
}

/// Candidate reductions for a [`TableSpec::Grouped`] table.
fn grouped_candidates(
    rows: &[String],
    cells: &[Vec<Vec<Option<f64>>>],
    titles: &[String],
    out: &mut Vec<TableSpec>,
) {
    for i in 0..cells.len() {
        for j in 0..cells[i].len() {
            for k in 0..cells[i][j].len() {
                let mut c = cells.to_vec();
                c[i][j].remove(k);
                out.push(TableSpec::Grouped {
                    rows: rows.to_vec(),
                    cells: c,
                    titles: titles.to_vec(),
                });
            }
        }
    }
}

/// Candidate reductions for a [`TableSpec::Contingency`] table.
fn contingency_candidates(
    counts: &[Vec<f64>],
    rows: &[String],
    titles: &[String],
    out: &mut Vec<TableSpec>,
) {
    for i in 0..counts.len() {
        for j in 0..counts[i].len() {
            if counts[i][j] > 0.0 {
                let mut c = counts.to_vec();
                c[i][j] = (c[i][j] / 2.0).floor();
                out.push(TableSpec::Contingency {
                    counts: c,
                    rows: rows.to_vec(),
                    titles: titles.to_vec(),
                });
                let mut c = counts.to_vec();
                c[i][j] -= 1.0;
                out.push(TableSpec::Contingency {
                    counts: c,
                    rows: rows.to_vec(),
                    titles: titles.to_vec(),
                });
            }
        }
    }
}

/// Candidate reductions for a [`TableSpec::Survival`] table.
fn survival_candidates(groups: &[SurvGroup], titles: &[String], out: &mut Vec<TableSpec>) {
    for g in 0..groups.len() {
        for i in 0..groups[g].time.len() {
            let mut gs = groups.to_vec();
            gs[g].time.remove(i);
            gs[g].event.remove(i);
            out.push(TableSpec::Survival { groups: gs, titles: titles.to_vec() });
        }
        if groups.len() > 1 {
            let mut gs = groups.to_vec();
            gs.remove(g);
            out.push(TableSpec::Survival { groups: gs, titles: Vec::new() });
        }
    }
}

/// Candidate reductions for a [`TableSpec::Nested`] table.
fn nested_candidates(
    groups: &[Vec<Vec<Option<f64>>>],
    titles: &[String],
    out: &mut Vec<TableSpec>,
) {
    for j in 0..groups.len() {
        for u in 0..groups[j].len() {
            for i in 0..groups[j][u].len() {
                let mut gs = groups.to_vec();
                gs[j][u].remove(i);
                out.push(TableSpec::Nested { groups: gs, titles: titles.to_vec() });
            }
            let mut gs = groups.to_vec();
            gs[j].remove(u);
            out.push(TableSpec::Nested { groups: gs, titles: titles.to_vec() });
        }
    }
}

/// Candidate reductions for a [`TableSpec::Mv`] table.
fn mv_candidates(vars: &[MvVar], out: &mut Vec<TableSpec>) {
    let rows = vars.iter().map(|v| v.values.len().max(v.labels.len())).max().unwrap_or(0);
    for i in 0..rows {
        let mut vs = vars.to_vec();
        for v in &mut vs {
            if i < v.values.len() {
                v.values.remove(i);
            }
            if i < v.labels.len() {
                v.labels.remove(i);
            }
        }
        out.push(TableSpec::Mv { vars: vs });
    }
}

/// Candidate reductions for a [`TableSpec::Summary`] table.
fn summary_candidates(
    table: &str,
    format: &str,
    x: &[Option<f64>],
    y: &[Vec<Vec<Option<f64>>>],
    titles: &[String],
    out: &mut Vec<TableSpec>,
) {
    // Rows removed one at a time (every data set, and the X of an XY table).
    let rows = x.len().max(y.iter().map(Vec::len).max().unwrap_or(0));
    for i in 0..rows {
        let mut xx = x.to_vec();
        if i < xx.len() {
            xx.remove(i);
        }
        let mut yy = y.to_vec();
        for d in &mut yy {
            if i < d.len() {
                d.remove(i);
            }
        }
        out.push(TableSpec::Summary {
            table: table.to_string(),
            format: format.to_string(),
            x: xx,
            y: yy,
            titles: titles.to_vec(),
        });
    }
}

/// Candidate reductions of a table.
pub fn candidates(spec: &TableSpec) -> Vec<TableSpec> {
    let mut out = Vec::new();
    match spec {
        TableSpec::Column { columns, titles } => column_candidates(columns, titles, &mut out),
        TableSpec::Xy { x, y, titles } => xy_candidates(x, y, titles, &mut out),
        TableSpec::Grouped { rows, cells, titles } => {
            grouped_candidates(rows, cells, titles, &mut out);
        }
        TableSpec::Contingency { counts, rows, titles } => {
            contingency_candidates(counts, rows, titles, &mut out);
        }
        TableSpec::Survival { groups, titles } => survival_candidates(groups, titles, &mut out),
        TableSpec::Nested { groups, titles } => nested_candidates(groups, titles, &mut out),
        TableSpec::Mv { vars } => mv_candidates(vars, &mut out),
        TableSpec::Summary { table, format, x, y, titles } => {
            summary_candidates(table, format, x, y, titles, &mut out);
        }
    }
    for sig in [6, 3, 2, 1] {
        out.push(map_values(spec, &|v| round_sig(v, sig)));
    }
    out.push(map_values(spec, &|v| round_dec(v, 0)));
    out.retain(|t| t != spec);
    out
}

/// Evaluates cases with Variance and R, returning the comparisons in order.
fn evaluate(cases: &[Case], work: &Path) -> ValidateResult<Vec<CaseCheck>> {
    let cases_path = work.join("shrink-cases.jsonl");
    let r_path = work.join("shrink-r.jsonl");
    write_jsonl(&cases_path, cases)?;
    let variance = runner::run_all(cases, 4);
    rbridge::run_reference(&cases_path, &r_path, 1)?;
    let r: Vec<Outcome> = read_jsonl(&r_path)?;
    Ok(cases
        .iter()
        .zip(&variance)
        .map(|(c, g)| match r.iter().find(|o| o.id == c.id) {
            Some(ro) => check_case(c, g, ro, "R"),
            None => check_case(c, g, &Outcome::error(&c.id, "no R result"), "R"),
        })
        .collect())
}

/// Minimizes a divergent case. Returns the smallest case keeping the discrepancy and its
/// comparison.
///
/// # Errors
///
/// Returns [`ValidateError`] if `case` shows no discrepancy, or if creating `work`, reading/writing
/// temporary files or invoking R fails.
pub fn shrink(case: &Case, work: &Path, max_rounds: usize) -> ValidateResult<(Case, CaseCheck)> {
    std::fs::create_dir_all(work).map_err(|e| ValidateError::Io(e.to_string()))?;
    let first = evaluate(std::slice::from_ref(case), work)?.remove(0);
    if !first.verdict.is_discrepancy() {
        return Err(ValidateError::Other(format!(
            "case {} shows no discrepancy ({})",
            case.id,
            first.verdict.label()
        )));
    }
    let target = signature(&first);
    let mut best = (case.clone(), first);
    for round in 0..max_rounds {
        let cands: Vec<Case> = candidates(&best.0.table)
            .into_iter()
            .enumerate()
            .map(|(i, t)| Case {
                id: format!("{}~{round}.{i}", case.id),
                table: t,
                ..best.0.clone()
            })
            .collect();
        if cands.is_empty() {
            break;
        }
        let checks = evaluate(&cands, work)?;
        let size = |c: &Case| (c.table.size(), digits(&c.table));
        let pick = cands
            .into_iter()
            .zip(checks)
            .filter(|(_, ch)| signature(ch) == target)
            .min_by_key(|(c, _)| size(c));
        match pick {
            Some((c, ch)) if size(&c) < size(&best.0) => best = (c, ch),
            _ => break,
        }
    }
    let mut c = best.0;
    c.id = format!("{}-min", case.id);
    best.1.id.clone_from(&c.id);
    Ok((c, best.1))
}
