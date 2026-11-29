//! Frozen reference results (`validation/golden/*.jsonl`): cases with the results R gave,
//! checked by `cargo test` without R so that a regression in Variance is caught at once.

use crate::case::{Case, Outcome, read_jsonl, write_jsonl};
use crate::compare::{CaseCheck, check_case};
use crate::runner;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// One frozen case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Golden {
    /// The case.
    pub case: Case,
    /// R's results.
    pub r: Outcome,
}

/// Whether a case asks for multiple comparisons computed by numerical integration.
fn expensive(case: &Case) -> bool {
    let p = |k: &str| case.params.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
    let integrated = matches!(
        p("mc_test"),
        "tukey" | "dunnett" | "games_howell" | "dunnett_t3" | "newman_keuls"
    );
    integrated && !matches!(p("comparisons"), "none" | "trend" | "")
}

/// Selects a stratified sample of cases whose R results agree with Variance (or that both
/// refuse): at most `per_variant` per (analysis, variant, shape), at most `per_analysis` per
/// analysis. Writes one file per analysis.
///
/// # Errors
///
/// Returns [`crate::ValidateError`] if creating `dir` or writing any golden JSONL file fails.
pub fn freeze(
    cases: &[Case],
    r: &[Outcome],
    checks: &[CaseCheck],
    dir: &Path,
    per_analysis: usize,
    per_variant: usize,
) -> crate::ValidateResult<usize> {
    let r_by: BTreeMap<&str, &Outcome> = r.iter().map(|o| (o.id.as_str(), o)).collect();
    let ok: std::collections::HashSet<&str> = checks
        .iter()
        .filter(|c| {
            c.oracle == "R"
                && matches!(
                    c.verdict,
                    crate::compare::Verdict::Agree | crate::compare::Verdict::BothRefuse
                )
        })
        .map(|c| c.id.as_str())
        .collect();
    let mut by_analysis: BTreeMap<&str, Vec<Golden>> = BTreeMap::new();
    let mut strata: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for case in cases {
        if !ok.contains(case.id.as_str()) {
            continue;
        }
        let Some(ro) = r_by.get(case.id.as_str()) else { continue };
        let list = by_analysis.entry(case.analysis.as_str()).or_default();
        if list.len() >= per_analysis {
            continue;
        }
        let key = (case.analysis.clone(), case.variant.clone(), case.shape.clone());
        let n = strata.entry(key).or_default();
        // Comparisons computed by numerical integration (studentized range, multivariate t)
        // are slow in an unoptimized test build: one case per stratum keeps `cargo test` fast.
        let limit = if expensive(case) { 1 } else { per_variant };
        if *n >= limit {
            continue;
        }
        *n += 1;
        list.push(Golden { case: case.clone(), r: (*ro).clone() });
    }
    std::fs::create_dir_all(dir).map_err(|e| crate::ValidateError::Io(e.to_string()))?;
    let mut total = 0;
    for (a, list) in &by_analysis {
        total += list.len();
        write_jsonl(&dir.join(format!("{a}.jsonl")), list)?;
    }
    Ok(total)
}

/// Runs Variance on every frozen case of a folder and compares with R's frozen results.
///
/// # Errors
///
/// Returns [`crate::ValidateError`] if reading `dir` or parsing any `.jsonl` file fails.
pub fn check_dir(dir: &Path) -> crate::ValidateResult<Vec<CaseCheck>> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| crate::ValidateError::Io(format!("{}: {e}", dir.display())))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    files.sort();
    let mut checks = Vec::new();
    for f in files {
        let goldens: Vec<Golden> = read_jsonl(&f)?;
        let cases: Vec<Case> = goldens.iter().map(|g| g.case.clone()).collect();
        let variance = runner::run_all(
            &cases,
            std::thread::available_parallelism().map_or(4, std::num::NonZero::get),
        );
        for (g, o) in goldens.iter().zip(&variance) {
            checks.push(check_case(&g.case, o, &g.r, "R"));
        }
    }
    Ok(checks)
}
