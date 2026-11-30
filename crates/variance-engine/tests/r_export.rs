//! "Check in R" on the demo project: every results sheet the export covers gives an R script
//! and its data file, the others a clear message; when Rscript is available, each script runs
//! and reports that R and Variance agree on every value compared.

use std::process::Command;
use variance_core::SheetKind;
use variance_engine::Session;

#[test]
fn demo_results_are_checked_in_r() {
    let mut s = Session::default();
    s.load_demo().expect("demo project");
    let dir = std::env::temp_dir().join(format!("variance-r-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut scripts = Vec::new();
    for (french, suffix, header) in
        [(false, "en", "Variance — checking in R"), (true, "fr", "Variance — vérification dans R")]
    {
        s.prefs.r_script_french = french;
        s.prefs.guide_english = french;
        for id in s.sheets(SheetKind::Results) {
            let analysis = s.project.sheet(id).unwrap().as_results().unwrap().analysis.clone();
            match s.r_export_check(id) {
                Ok(()) => {
                    let path = dir.join(format!("{analysis}-{}-{suffix}.R", id.0));
                    let data = s.export_r(id, &path).expect("export for R");
                    let script = std::fs::read_to_string(&path).unwrap();
                    assert!(script.contains(header), "{analysis}: wrong script language");
                    assert!(script.contains("check("), "{analysis}: no comparison in the script");
                    assert!(script.ends_with("print(utils::sessionInfo())\n"));
                    assert!(data.exists(), "{analysis}: no data file");
                    assert_eq!(data.extension().unwrap(), "csv");
                    scripts.push((analysis, path));
                }
                Err(e) => {
                    let msg = e.to_string();
                    assert!(
                        msg.contains("does not cover") || msg.contains("locked"),
                        "{analysis}: unclear message '{msg}'"
                    );
                    assert!(
                        !variance_rexport::COVERED.contains(&analysis.as_str())
                            || msg.contains("does not cover"),
                        "{analysis}: a covered analysis was refused: {msg}"
                    );
                }
            }
        }
    }
    assert!(scripts.len() >= 8, "only {} demo sheets exported", scripts.len());
    let Ok(rscript) = variance_validate::rbridge::rscript() else {
        eprintln!("Rscript not found: the exported scripts are not run");
        return;
    };
    let has = |package: &str| {
        Command::new(&rscript)
            .arg("-e")
            .arg(format!("cat(requireNamespace('{package}', quietly = TRUE))"))
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("TRUE"))
    };
    let (has_lme4, has_survival) = (has("lme4"), has("survival") && has("MASS"));
    for (analysis, path) in &scripts {
        let script = std::fs::read_to_string(path).unwrap_or_default();
        if (!has_lme4 && script.contains("lme4::"))
            || (!has_survival && script.contains("library(survival)"))
        {
            eprintln!("{analysis}: not run, R lacks a package it needs");
            continue;
        }
        let out = Command::new(&rscript).arg(path).output().expect("cannot run Rscript");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{analysis}: R stopped\n{stderr}");
        assert!(
            stdout.contains("R and Variance agree on every value compared")
                || stdout.contains("R et Variance concordent sur toutes les valeurs comparées"),
            "{analysis}: R and Variance disagree ({})\n{stdout}",
            path.display()
        );
    }
    let names: Vec<&str> = scripts.iter().map(|(a, _)| a.as_str()).collect();
    eprintln!("{} scripts run in R and agreeing with Variance: {names:?}", scripts.len());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_r_script_executes_temp_export_and_parses_comparison() {
    let mut s = Session::default();
    s.load_demo().expect("demo project");
    let id = s
        .sheets(SheetKind::Results)
        .into_iter()
        .find(|&id| {
            s.project
                .sheet(id)
                .and_then(|sh| sh.as_results())
                .is_some_and(|r| r.analysis == "anova1")
        })
        .expect("demo has a one-way ANOVA results sheet");
    let (script_path, data_path) = s.export_r_to_temp(id).expect("temp R export");
    let export = s
        .prepare_r_export(id, &script_path.file_name().unwrap().to_string_lossy())
        .expect("R script preview");
    assert!(export.script.contains("Variance — checking in R"));
    assert_eq!(std::fs::read_to_string(&script_path).unwrap(), export.script);
    assert!(data_path.exists());
    let Some(rscript) = variance_engine::system::find_rscript() else {
        eprintln!("Rscript not found: live run_r_script check skipped");
        if let Some(dir) = script_path.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
        return;
    };
    let run = variance_engine::system::run_r_script(&rscript, &script_path, &data_path)
        .expect("run_r_script");
    assert!(run.success, "R failed: {}", run.stderr);
    assert!(run.all_agree(), "expected full agreement, got {:?}", run.rows);
    assert!(run.rows.len() >= 10, "expected >= 10 compared quantities, got {}", run.rows.len());
    assert!(run.format_tsv().starts_with("Quantity\tVariance\tR\tAgreement\n"));
    assert!(run.stdout.contains("R version "), "session information missing: {}", run.stdout);
    if let Some(dir) = script_path.parent() {
        let _ = std::fs::remove_dir_all(dir);
    }
}
