//! `variance-validate` — compares Variance's analyses with R on generated cases.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use variance_validate::case::{Case, Outcome, read_jsonl, write_jsonl};
use variance_validate::compare::{CaseCheck, check_all};
use variance_validate::{
    ValidateError, ValidateResult, generator, golden, rbridge, report, runner, shrink,
};

/// Usage banner printed by `help` and on unknown subcommands.
const USAGE: &str = "\
Differential validation of Variance against R

USAGE:
    variance-validate <COMMAND> [OPTIONS]

COMMANDS:
    generate  --suite <core|all|ids> --seed <n> --count <n> --out <cases.jsonl>
    run       --cases <cases.jsonl> --out <variance.jsonl> [--threads <n>]
    reference --cases <cases.jsonl> --out <r.jsonl> [--jobs <n>]
    compare   --cases <cases.jsonl> --variance <variance.jsonl> --r <r.jsonl> --out-dir <dir>
    campaign  --suite <s> --seed <n> --count <n> --out-dir <dir> [--jobs <n>] [--threads <n>]
              generate + run + reference + compare; exit code 1 if a discrepancy remains
    replay    --cases <cases.jsonl> --id <case id> [--tables]
              run one case with Variance and R (--tables: Variance's result tables too)
    shrink    --cases <cases.jsonl> --id <case id> [--out <min.jsonl>]
    freeze    --dir <campaign dir> --out <validation/golden> [--per-analysis <n>] [--per-variant <n>]
    golden    [--dir <validation/golden>]               check the frozen cases (no R needed)
";

/// Returns the argument immediately following `name`, if present.
fn opt(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// Returns the required option `name`, or an error if absent.
fn need(args: &[String], name: &str) -> ValidateResult<String> {
    opt(args, name).ok_or_else(|| ValidateError::Other(format!("missing option {name}")))
}

/// Parses an integer option `name`, falling back to `default` when omitted.
fn num(args: &[String], name: &str, default: usize) -> ValidateResult<usize> {
    match opt(args, name) {
        Some(v) => {
            v.parse().map_err(|_| ValidateError::Other(format!("{name}: not a number: {v}")))
        }
        None => Ok(default),
    }
}

/// Default worker count matching available hardware threads.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, std::num::NonZero::get)
}

/// Compares Variance and reference outcomes, writing `divergences.jsonl` and the HTML/MD reports.
fn compare_and_report(
    cases_path: &Path,
    cases: &[Case],
    variance: &[Outcome],
    r: &[Outcome],
    out_dir: &Path,
    extra: Vec<String>,
) -> ValidateResult<Vec<CaseCheck>> {
    let checks = check_all(cases, variance, r);
    std::fs::create_dir_all(out_dir).map_err(|e| ValidateError::Io(e.to_string()))?;
    let bad: Vec<&CaseCheck> = checks.iter().filter(|c| c.verdict.is_discrepancy()).collect();
    write_jsonl(&out_dir.join("divergences.jsonl"), &bad)?;
    let resolutions =
        std::fs::read_to_string(rbridge::repo_root().join("validation").join("DISCREPANCIES.md"))
            .ok();
    let mut lines = extra;
    lines.push(format!("{} cases, {} comparisons", cases.len(), checks.len()));
    if let Some(v) = r.iter().find_map(|o| o.values.get("__r_version").map(|_| o.message.clone())) {
        lines.push(v);
    }
    let ctx = report::Context {
        lines,
        cases_path: cases_path.display().to_string().replace('\\', "/"),
        resolutions,
    };
    let md = report::markdown(&checks, &ctx);
    std::fs::write(out_dir.join("report.md"), &md).map_err(|e| ValidateError::Io(e.to_string()))?;
    std::fs::write(out_dir.join("report.html"), report::html(&md))
        .map_err(|e| ValidateError::Io(e.to_string()))?;
    Ok(checks)
}

/// Returns `(total_checks, discrepancy_count)`.
fn summary(checks: &[CaseCheck]) -> (usize, usize) {
    let bad = checks.iter().filter(|c| c.verdict.is_discrepancy()).count();
    (checks.len(), bad)
}

/// Executes the `run` subcommand (Variance batch execution or timing profile).
fn cmd_run(args: &[String]) -> ValidateResult<bool> {
    let cases: Vec<Case> = read_jsonl(Path::new(&need(args, "--cases")?))?;
    if args.iter().any(|a| a == "--timing") {
        runner::quiet_panics();
        let mut times: Vec<(f64, &Case)> = cases
            .iter()
            .map(|c| {
                let t = Instant::now();
                let _ = runner::run_case(c);
                (t.elapsed().as_secs_f64(), c)
            })
            .collect();
        times.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (s, c) in times.iter().take(15) {
            println!("{s:8.3} s  {}  {}  [{}]  size {}", c.id, c.variant, c.shape, c.table.size());
        }
        return Ok(true);
    }
    let t = Instant::now();
    let out = runner::run_all(&cases, num(args, "--threads", threads())?);
    write_jsonl(Path::new(&need(args, "--out")?), &out)?;
    println!("{} cases run in {:.1} s", out.len(), t.elapsed().as_secs_f64());
    Ok(true)
}

/// Executes the `campaign` subcommand (generate + run + reference + compare).
fn cmd_campaign(args: &[String]) -> ValidateResult<bool> {
    let dir = PathBuf::from(need(args, "--out-dir")?);
    std::fs::create_dir_all(&dir).map_err(|e| ValidateError::Io(e.to_string()))?;
    let suite = need(args, "--suite")?;
    let seed = num(args, "--seed", 1)? as u64;
    let count = num(args, "--count", 1000)?;
    let t = Instant::now();
    let cases = generator::generate(&suite, seed, count);
    let cases_path = dir.join("cases.jsonl");
    write_jsonl(&cases_path, &cases)?;
    println!("{} cases generated", cases.len());
    let variance = runner::run_all(&cases, num(args, "--threads", threads())?);
    write_jsonl(&dir.join("variance.jsonl"), &variance)?;
    println!("Variance: {:.1} s", t.elapsed().as_secs_f64());
    let r_path = dir.join("r.jsonl");
    rbridge::run_reference(&cases_path, &r_path, num(args, "--jobs", threads())?)?;
    let r: Vec<Outcome> = read_jsonl(&r_path)?;
    println!("R: {:.1} s", t.elapsed().as_secs_f64());
    let extra = vec![format!("Suite `{suite}`, seed {seed}")];
    let checks = compare_and_report(&cases_path, &cases, &variance, &r, &dir, extra)?;
    let (n, bad) = summary(&checks);
    println!("{n} comparisons, {bad} discrepancies — report: {}", dir.join("report.md").display());
    Ok(bad == 0)
}

/// Executes the `replay` subcommand on a single case.
fn cmd_replay(args: &[String]) -> ValidateResult<bool> {
    let cases: Vec<Case> = read_jsonl(Path::new(&need(args, "--cases")?))?;
    let id = need(args, "--id")?;
    let case = cases
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| ValidateError::Other(format!("no case '{id}'")))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&case).map_err(|e| ValidateError::Parse(e.to_string()))?
    );
    let variance = runner::run_case(&case);
    if args.iter().any(|a| a == "--tables") {
        println!("--- Variance tables\n{}", runner::tables_text(&case));
    }
    println!(
        "--- Variance\n{}",
        serde_json::to_string_pretty(&variance).map_err(|e| ValidateError::Parse(e.to_string()))?
    );
    let work = std::env::temp_dir().join("variance-validate-replay");
    std::fs::create_dir_all(&work).map_err(|e| ValidateError::Io(e.to_string()))?;
    write_jsonl(&work.join("case.jsonl"), std::slice::from_ref(&case))?;
    rbridge::run_reference(&work.join("case.jsonl"), &work.join("r.jsonl"), 1)?;
    let r: Vec<Outcome> = read_jsonl(&work.join("r.jsonl"))?;
    if let Some(ro) = r.first() {
        println!(
            "--- R\n{}",
            serde_json::to_string_pretty(ro).map_err(|e| ValidateError::Parse(e.to_string()))?
        );
        let check = variance_validate::compare::check_case(&case, &variance, ro, "R");
        println!("--- verdict: {}", check.verdict.label());
        for k in check.keys.iter().filter(|k| !k.ok) {
            println!(
                "  {}: Variance {} / R {} (×{:.3} tolerance, {})",
                k.key, k.variance, k.reference, k.ratio, k.how
            );
        }
    }
    Ok(true)
}

/// Executes the `shrink` subcommand to minimize a divergent case.
fn cmd_shrink(args: &[String]) -> ValidateResult<bool> {
    let cases: Vec<Case> = read_jsonl(Path::new(&need(args, "--cases")?))?;
    let id = need(args, "--id")?;
    let case = cases
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| ValidateError::Other(format!("no case '{id}'")))?;
    let work = std::env::temp_dir().join("variance-validate-shrink");
    let (min, check) = shrink::shrink(&case, &work, 40)?;
    println!("{}", serde_json::to_string(&min).map_err(|e| ValidateError::Parse(e.to_string()))?);
    println!(
        "verdict: {} ({} values instead of {})",
        check.verdict.label(),
        min.table.size(),
        case.table.size()
    );
    for k in check.keys.iter().filter(|k| !k.ok) {
        println!("  {}: Variance {} / R {}", k.key, k.variance, k.reference);
    }
    if let Some(out) = opt(args, "--out") {
        write_jsonl(Path::new(&out), std::slice::from_ref(&min))?;
    }
    Ok(true)
}

/// Dispatches a CLI subcommand; returns `Ok(true)` on clean pass and `Ok(false)` when discrepancies remain.
fn run(args: &[String]) -> ValidateResult<bool> {
    let cmd = args.first().map_or("help", String::as_str);
    match cmd {
        "generate" => {
            let cases = generator::generate(
                &need(args, "--suite")?,
                num(args, "--seed", 1)? as u64,
                num(args, "--count", 1000)?,
            );
            write_jsonl(Path::new(&need(args, "--out")?), &cases)?;
            println!("{} cases written", cases.len());
        }
        "run" => return cmd_run(args),
        "reference" => {
            rbridge::run_reference(
                Path::new(&need(args, "--cases")?),
                Path::new(&need(args, "--out")?),
                num(args, "--jobs", threads())?,
            )?;
        }
        "compare" => {
            let cases_path = PathBuf::from(need(args, "--cases")?);
            let cases: Vec<Case> = read_jsonl(&cases_path)?;
            let variance: Vec<Outcome> = read_jsonl(Path::new(&need(args, "--variance")?))?;
            let r: Vec<Outcome> = read_jsonl(Path::new(&need(args, "--r")?))?;
            let checks = compare_and_report(
                &cases_path,
                &cases,
                &variance,
                &r,
                Path::new(&need(args, "--out-dir")?),
                Vec::new(),
            )?;
            let (n, bad) = summary(&checks);
            println!("{n} comparisons, {bad} discrepancies");
            return Ok(bad == 0);
        }
        "campaign" => return cmd_campaign(args),
        "replay" => return cmd_replay(args),
        "shrink" => return cmd_shrink(args),
        "freeze" => {
            let dir = PathBuf::from(need(args, "--dir")?);
            let cases: Vec<Case> = read_jsonl(&dir.join("cases.jsonl"))?;
            let variance: Vec<Outcome> = read_jsonl(&dir.join("variance.jsonl"))?;
            let r: Vec<Outcome> = read_jsonl(&dir.join("r.jsonl"))?;
            let checks = check_all(&cases, &variance, &r);
            let n = golden::freeze(
                &cases,
                &r,
                &checks,
                Path::new(&need(args, "--out")?),
                num(args, "--per-analysis", 400)?,
                num(args, "--per-variant", 6)?,
            )?;
            println!("{n} cases frozen");
        }
        "golden" => {
            let dir = opt(args, "--dir").map_or_else(
                || rbridge::repo_root().join("validation").join("golden"),
                PathBuf::from,
            );
            let checks = golden::check_dir(&dir)?;
            let (n, bad) = summary(&checks);
            for c in checks.iter().filter(|c| c.verdict.is_discrepancy()).take(20) {
                println!("{} ({}): {} {}", c.id, c.variant, c.verdict.label(), c.message);
            }
            println!("{n} frozen cases, {bad} discrepancies");
            return Ok(bad == 0);
        }
        "help" | "--help" | "-h" => print!("{USAGE}"),
        other => return Err(ValidateError::Other(format!("unknown command '{other}'\n\n{USAGE}"))),
    }
    Ok(true)
}

/// Entry point of `variance-validate`.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
