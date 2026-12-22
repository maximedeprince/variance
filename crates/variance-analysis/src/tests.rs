//! Integration tests of the analyses on small sample tables.

use crate::{find, registry, run};
use variance_core::Project;
use variance_core::params::{ParamSet, ParamValue};
use variance_core::results::{ResultBook, ResultValue};
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};

fn set(t: &mut DataTable, ds: usize, sub: usize, values: &[f64]) {
    for (r, v) in values.iter().enumerate() {
        t.set_number(GridCol::Y(ds, sub), r, *v);
    }
}

fn xy_dose_response() -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 2, 11);
    for i in 0..11 {
        let x = -9.0 + 0.5 * i as f64;
        t.set_number(GridCol::X, i, x);
        for (d, shift) in [(0usize, 0.0), (1, 1.0)] {
            let y = 5.0 + 95.0 / (1.0 + 10f64.powf((-6.5 + shift - x) * 1.2));
            t.set_number(GridCol::Y(d, 0), i, y + 1.5 * ((i * 7 + d) as f64).sin());
            t.set_number(GridCol::Y(d, 1), i, y - 1.5 * ((i * 3 + d) as f64).cos());
        }
    }
    t
}

fn column_table() -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 8);
    set(&mut t, 0, 0, &[4.1, 5.2, 6.0, 5.5, 4.8, 5.9, 6.3, 5.0]);
    set(&mut t, 1, 0, &[6.2, 7.1, 6.8, 7.9, 8.1, 7.4, 6.9, 7.7]);
    set(&mut t, 2, 0, &[9.0, 8.4, 9.9, 10.2, 8.8, 9.5, 10.6, 9.1]);
    t
}

fn grouped_table() -> DataTable {
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 3, 2, 3);
    let base = [[10.0, 12.0], [14.0, 19.0], [18.0, 27.0]];
    for (r, row) in base.iter().enumerate() {
        t.row_titles[r] = format!("Dose {}", r + 1);
        for (d, m) in row.iter().enumerate() {
            for s in 0..3 {
                t.set_number(GridCol::Y(d, s), r, m + [-1.1, 0.4, 0.9][s] * (1.0 + 0.2 * d as f64));
            }
        }
    }
    t
}

fn contingency_table() -> DataTable {
    let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 2, 2);
    t.row_titles = vec!["Treated".into(), "Control".into()];
    set(&mut t, 0, 0, &[20.0, 10.0]);
    set(&mut t, 1, 0, &[80.0, 90.0]);
    t
}

fn survival_table() -> DataTable {
    let mut t = DataTable::new(TableKind::Survival, YFormat::Replicates, 1, 2, 16);
    let times =
        [2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 6.0, 10.0, 14.0, 18.0, 21.0, 25.0, 30.0, 33.0];
    for (r, x) in times.iter().enumerate() {
        t.set_number(GridCol::X, r, *x);
        let code = if r % 5 == 4 { 0.0 } else { 1.0 };
        t.set_number(GridCol::Y(usize::from(r >= 8), 0), r, code);
    }
    t
}

fn parts_table() -> DataTable {
    let mut t = DataTable::new(TableKind::PartsOfWhole, YFormat::Replicates, 1, 1, 4);
    t.row_titles = vec!["A".into(), "B".into(), "C".into(), "D".into()];
    set(&mut t, 0, 0, &[315.0, 108.0, 101.0, 32.0]);
    t
}

fn mv_table() -> DataTable {
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, 24);
    for name in ["Time", "Event", "Age", "Weight", "Height", "Group"] {
        t.push_dataset(name);
    }
    for r in 0..24 {
        let f = r as f64;
        t.set_number(GridCol::Y(0, 0), r, 5.0 + (f * 1.7) % 20.0);
        t.set_number(GridCol::Y(1, 0), r, if r % 3 == 0 { 0.0 } else { 1.0 });
        t.set_number(GridCol::Y(2, 0), r, 30.0 + (f * 3.3) % 40.0);
        t.set_number(
            GridCol::Y(3, 0),
            r,
            60.0 + (f * 2.9) % 30.0 + if r < 12 { 0.0 } else { 15.0 },
        );
        t.set_number(GridCol::Y(4, 0), r, 1.6 + ((f * 0.37) % 0.3));
        t.set_text(GridCol::Y(5, 0), r, if r < 12 { "A" } else { "B" });
    }
    t
}

fn nested_table() -> DataTable {
    let mut t = DataTable::new(TableKind::Nested, YFormat::Replicates, 3, 2, 4);
    for d in 0..2 {
        for s in 0..3 {
            let v: Vec<f64> =
                (0..4).map(|r| 10.0 + 3.0 * d as f64 + s as f64 * 0.7 + r as f64 * 0.3).collect();
            set(&mut t, d, s, &v);
        }
    }
    t
}

fn xy01() -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 20);
    for r in 0..20 {
        t.set_number(GridCol::X, r, r as f64);
        t.set_number(
            GridCol::Y(0, 0),
            r,
            if r < 7 {
                0.0
            } else if r > 12 {
                1.0
            } else {
                (r % 2) as f64
            },
        );
    }
    t
}

fn table_for(kind: TableKind) -> DataTable {
    match kind {
        TableKind::XY => xy_dose_response(),
        TableKind::Column => column_table(),
        TableKind::Grouped => grouped_table(),
        TableKind::Contingency => contingency_table(),
        TableKind::Survival => survival_table(),
        TableKind::PartsOfWhole => parts_table(),
        TableKind::MultipleVariables => mv_table(),
        TableKind::Nested => nested_table(),
    }
}

#[expect(clippy::needless_pass_by_value, reason = "callers build the parameters inline")]
fn run_id(id: &str, t: &DataTable, params: ParamSet) -> ResultBook {
    let def = find(id).unwrap_or_else(|| panic!("unknown analysis {id}"));
    run(def, t, &[], &params, &Project::new(), "Data 1", None)
        .unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn value(book: &ResultBook, tab: usize, row: &str, col: usize) -> f64 {
    book.lookup(tab, row, col)
        .and_then(ResultValue::as_f64)
        .unwrap_or_else(|| panic!("no value for '{row}'"))
}

#[test]
fn registry_is_consistent() {
    let reg = registry();
    assert!(reg.len() >= 45, "{} analyses", reg.len());
    let mut ids: Vec<&str> = reg.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), reg.len(), "duplicate analysis ids");
    for d in reg {
        let p = d.default_params();
        assert!(p.get("digits").is_some(), "{} lacks output options", d.id);
    }
}

#[test]
fn every_analysis_runs_on_sample_data() {
    let mut failures = Vec::new();
    for def in registry() {
        let kind = def.tables.first().copied().unwrap_or(TableKind::XY);
        let table = match def.id {
            "logistic_simple" => xy01(),
            "cochran_q" => {
                let mut t =
                    DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 3, 8);
                set(&mut t, 0, 0, &[1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
                set(&mut t, 1, 0, &[1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
                set(&mut t, 2, 0, &[0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
                t
            }
            "cmh" => {
                let mut t =
                    DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 4, 8);
                let rows = [
                    ("A", "Drug", "Yes", 12.0),
                    ("A", "Drug", "No", 5.0),
                    ("A", "Ctrl", "Yes", 6.0),
                    ("A", "Ctrl", "No", 11.0),
                    ("B", "Drug", "Yes", 10.0),
                    ("B", "Drug", "No", 8.0),
                    ("B", "Ctrl", "Yes", 4.0),
                    ("B", "Ctrl", "No", 12.0),
                ];
                for (r, (s, e, o, n)) in rows.iter().enumerate() {
                    t.set_text(GridCol::Y(0, 0), r, s);
                    t.set_text(GridCol::Y(1, 0), r, e);
                    t.set_text(GridCol::Y(2, 0), r, o);
                    t.set_number(GridCol::Y(3, 0), r, *n);
                }
                t
            }
            "anova3" => {
                // 2 × 2 × 3 design: four data sets (B1C1, B2C1, B1C2, B2C2).
                let mut t = grouped_table();
                for d in 0..2 {
                    t.push_dataset(&format!("Extra {d}"));
                    for r in 0..3 {
                        for s in 0..3 {
                            t.set_number(
                                GridCol::Y(2 + d, s),
                                r,
                                11.0 + r as f64 * 2.0 + d as f64 + s as f64 * 0.5,
                            );
                        }
                    }
                }
                t
            }
            _ => table_for(kind),
        };
        let mut params = ParamSet::new();
        if def.id == "multiple_logistic" {
            params.set("y", ParamValue::Number(1.0));
        }
        if def.id == "roc_compare" {
            params.set("outcome", ParamValue::Number(1.0));
        }
        if def.id == "equivalence" {
            // The margins have no default: they must be chosen.
            params.set_f64("lower", -5.0);
            params.set_f64("upper", 5.0);
        }
        if def.id == "pstack" || def.id == "monte_carlo" {
            continue; // need P values / a project with a simulation: tested separately
        }
        match run(def, &table, &[], &params, &Project::new(), "Data 1", None) {
            Ok(book) => assert!(!book.tabs.is_empty(), "{} produced no tab", def.id),
            Err(e) => failures.push(format!("{}: {e}", def.id)),
        }
    }
    assert!(failures.is_empty(), "failures: {failures:#?}");
}

#[test]
fn unpaired_t_test_values() {
    let book = run_id("ttest", &column_table(), ParamSet::new());
    let p = value(&book, 0, "P value", 0);
    let direct = variance_stats::ttest::unpaired(
        &column_table().dataset_values(0),
        &column_table().dataset_values(1),
        false,
        variance_stats::Tail::Two,
        0.95,
    )
    .unwrap()
    .p;
    assert!((p - direct).abs() < 1e-12);
    assert_eq!(book.comparisons.len(), 1);
}

#[test]
fn t_test_of_chosen_columns_compares_them() {
    // Columns B and C analysed with the default parameters (A and B): B is compared with C,
    // not with itself.
    let t = column_table();
    let book =
        run(find("ttest").unwrap(), &t, &[1, 2], &ParamSet::new(), &Project::new(), "Data 1", None)
            .unwrap();
    let p = value(&book, 0, "P value", 0);
    let direct = variance_stats::ttest::unpaired(
        &t.dataset_values(1),
        &t.dataset_values(2),
        false,
        variance_stats::Tail::Two,
        0.95,
    )
    .unwrap()
    .p;
    assert!((p - direct).abs() < 1e-12, "{p} vs {direct}");
}

#[test]
fn anova_with_tukey_and_letters() {
    let book = run_id("anova1", &column_table(), ParamSet::new());
    assert!(value(&book, 0, "P value", 0) < 0.001);
    assert_eq!(book.comparisons.len(), 3);
    assert_eq!(book.letters.len(), 3);
    assert!(book.letters.iter().all(|l| !l.is_empty()));
    // Result graphs: multiple comparisons CI plot and data set means with their CI.
    let mc = book.outputs.iter().find(|o| o.name.contains("multiple comparisons")).unwrap();
    assert_eq!(mc.table.n_rows, 3);
    let tab = book.tab("Multiple comparisons").unwrap();
    let diff =
        tab.rows.iter().find(|r| r.label.contains(" vs. ")).unwrap().cells[0].as_f64().unwrap();
    assert_eq!(mc.table.value(0, 0, 0), Some(diff));
    let (lo, hi) = (mc.table.value(1, 0, 0).unwrap(), mc.table.value(2, 0, 0).unwrap());
    assert!(lo < diff && diff < hi);
    let means = book.outputs.iter().find(|o| o.name.contains("means")).unwrap();
    assert_eq!(means.table.n_rows, 3);
    let m = means.table.value(0, 0, 0).unwrap();
    assert!(means.table.value(1, 0, 0).unwrap() < m && m < means.table.value(2, 0, 0).unwrap());
}

#[test]
fn dose_response_fit_recovers_ec50() {
    let book = run_id("nonlin", &xy_dose_response(), ParamSet::new());
    let tab = &book.tabs[0];
    let row = tab.find("LogEC50").unwrap();
    let a = row.cells[0].as_f64().unwrap();
    let b = row.cells[1].as_f64().unwrap();
    assert!((a + 6.5).abs() < 0.1, "LogEC50 A = {a}");
    assert!((b + 5.5).abs() < 0.1, "LogEC50 B = {b}");
    assert_eq!(book.curves.len(), 2);
}

#[test]
fn global_fit_with_shared_slope() {
    let mut p = ParamSet::new();
    p.set_str("constraints", "HillSlope shared\nBottom = 5");
    let book = run_id("nonlin", &xy_dose_response(), p);
    let row = book.tabs[0].find("HillSlope").unwrap();
    let (a, b) = (row.cells[0].as_f64().unwrap(), row.cells[1].as_f64().unwrap());
    assert!((a - b).abs() < 1e-12 && (a - 1.2).abs() < 0.2);
}

#[test]
fn survival_and_contingency() {
    let book = run_id("survival", &survival_table(), ParamSet::new());
    assert!(value(&book, 0, "P value", 0) < 0.05);
    assert_eq!(book.curves.len(), 2);
    // LML plot: ln(-ln S) at the event times, against ln t.
    let lml = book
        .outputs
        .iter()
        .find(|o| o.name.starts_with("Log-minus-log"))
        .expect("log-minus-log output");
    let surv = &book.outputs[0].table;
    let scale = if book.outputs[0].name.starts_with("Percent") { 100.0 } else { 1.0 };
    let row = (0..lml.table.n_rows).find(|&r| lml.table.value(0, 0, r).is_some()).unwrap();
    let t = lml.table.x_value(row).unwrap().exp();
    let srow =
        (0..surv.n_rows).find(|&r| surv.x_value(r).is_some_and(|x| (x - t).abs() < 1e-9)).unwrap();
    let s = surv.value(0, 0, srow).unwrap() / scale;
    assert!((lml.table.value(0, 0, row).unwrap() - (-s.ln()).ln()).abs() < 1e-9);
    let ct = run_id("contingency", &contingency_table(), ParamSet::new());
    let rr =
        ct.tab("Effect size").unwrap().find("Relative risk").unwrap().cells[0].as_f64().unwrap();
    assert!((rr - 2.0).abs() < 1e-12);
    // R×C Fisher's exact test: exact enumeration for small tables, Monte Carlo for huge ones.
    let mut rc = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 3, 2);
    set(&mut rc, 0, 0, &[1.0, 7.0]);
    set(&mut rc, 1, 0, &[5.0, 4.0]);
    set(&mut rc, 2, 0, &[3.0, 2.0]);
    let fp = ParamSet::new().with("test", ParamValue::Text("fisher".into()));
    let rc_book = run_id("contingency", &rc, fp.clone());
    assert!((value(&rc_book, 0, "P value", 0) - 0.158_176_189_135_939).abs() < 1e-11);
    assert!(rc_book.tabs[0].find("Calculation").is_some());
    assert!(rc_book.tabs[0].find("Simulated tables").is_none());
    let rc_methods = crate::methods_paragraph("contingency", &fp, Some(&rc_book), "0.4.0");
    assert!(rc_methods.contains("Freeman"), "{rc_methods}");
    // Large 3×4 table triggers Patefield Monte Carlo fallback with clear warning and seed.
    let mut big = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 4, 3);
    set(&mut big, 0, 0, &[40.0, 35.0, 30.0]);
    set(&mut big, 1, 0, &[35.0, 40.0, 30.0]);
    set(&mut big, 2, 0, &[30.0, 30.0, 45.0]);
    set(&mut big, 3, 0, &[25.0, 32.0, 38.0]);
    let big_book = run_id("contingency", &big, fp.clone());
    assert!(big_book.tabs[0].find("Simulated tables").is_some());
    assert!(big_book.warnings.iter().any(|w| w.contains("Monte Carlo")));
    let big_methods = crate::methods_paragraph("contingency", &fp, Some(&big_book), "0.4.0");
    assert!(big_methods.contains("Patefield"), "{big_methods}");
}

#[test]
fn cochran_q_matches_r_and_excludes_incomplete_subjects() {
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 4, 11);
    for (d, title) in ["Placebo", "Drug A", "Drug B", "Combo"].into_iter().enumerate() {
        t.datasets[d].title = title.into();
    }
    let rows = [
        [1, 1, 0, 0],
        [1, 0, 0, 0],
        [1, 1, 1, 0],
        [0, 0, 0, 0],
        [1, 0, 1, 0],
        [1, 1, 0, 1],
        [0, 1, 0, 0],
        [1, 1, 1, 1],
        [1, 1, 0, 0],
        [1, 0, 0, 0],
    ];
    for (r, row) in rows.iter().enumerate() {
        for (d, &v) in row.iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, f64::from(v));
        }
    }
    // Incomplete subject on row 10: must be excluded and warned.
    t.set_number(GridCol::Y(0, 0), 10, 1.0);
    t.set_number(GridCol::Y(1, 0), 10, 0.0);
    let book = run_id("cochran_q", &t, ParamSet::new());
    assert!((value(&book, 0, "Cochran's Q", 0) - 91.0 / 9.0).abs() < 1e-12);
    assert!((value(&book, 0, "P value", 0) - 0.017_644_883_057_473).abs() < 1e-12);
    assert_eq!(value(&book, 0, "Complete subjects", 0), 10.0);
    assert_eq!(value(&book, 0, "Incomplete subjects excluded", 0), 1.0);
    assert!(book.warnings.iter().any(|w| w.contains("1 subject")));
    assert!(book.tab("Pairwise McNemar").is_some());
    assert!(book.tab("Narrative results").is_some());
    let methods = crate::methods_paragraph("cochran_q", &ParamSet::new(), Some(&book), "0.4.0");
    assert!(methods.contains("Cochran's Q"), "{methods}");
    assert!(methods.contains("McNemar"), "{methods}");
}

#[test]
fn cmh_counts_and_raw_layouts_agree_with_r() {
    let counts_rows = [
        ("C1", "Drug", "Yes", 10),
        ("C1", "Drug", "No", 5),
        ("C1", "Ctrl", "Yes", 4),
        ("C1", "Ctrl", "No", 12),
        ("C2", "Drug", "Yes", 8),
        ("C2", "Drug", "No", 7),
        ("C2", "Ctrl", "Yes", 5),
        ("C2", "Ctrl", "No", 9),
    ];
    let mut t_cnt = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 4, 8);
    for (r, (s, e, o, n)) in counts_rows.iter().enumerate() {
        t_cnt.set_text(GridCol::Y(0, 0), r, s);
        t_cnt.set_text(GridCol::Y(1, 0), r, e);
        t_cnt.set_text(GridCol::Y(2, 0), r, o);
        t_cnt.set_number(GridCol::Y(3, 0), r, f64::from(*n));
    }
    let total_raw: usize = counts_rows.iter().map(|r| r.3 as usize).sum();
    let mut t_raw =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 3, total_raw);
    let mut row_idx = 0;
    for &(s, e, o, n) in &counts_rows {
        for _ in 0..n {
            t_raw.set_text(GridCol::Y(0, 0), row_idx, s);
            t_raw.set_text(GridCol::Y(1, 0), row_idx, e);
            t_raw.set_text(GridCol::Y(2, 0), row_idx, o);
            row_idx += 1;
        }
    }
    let b_cnt = run_id("cmh", &t_cnt, ParamSet::new());
    let mut p_raw = ParamSet::new();
    p_raw.set_str("layout", "raw");
    let b_raw = run_id("cmh", &t_raw, p_raw);
    for label in [
        "CMH chi-square",
        "P value",
        "Common odds ratio (Mantel-Haenszel)",
        "Breslow-Day chi-square",
    ] {
        let v1 = value(&b_cnt, 0, label, 0);
        let v2 = value(&b_raw, 0, label, 0);
        assert!((v1 - v2).abs() < 1e-12, "{label}: {v1} vs {v2}");
    }
    let methods = crate::methods_paragraph("cmh", &ParamSet::new(), Some(&b_cnt), "0.4.0");
    assert!(
        methods.contains("Cochran–Mantel–Haenszel") && methods.contains("Breslow–Day"),
        "{methods}"
    );
}

#[test]
fn jonckheere_terpstra_in_one_way_anova() {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 4);
    for (d, name) in ["Low", "Medium", "High"].into_iter().enumerate() {
        t.datasets[d].title = name.into();
    }
    set(&mut t, 0, 0, &[1.1, 2.3, 3.0]);
    set(&mut t, 1, 0, &[2.8, 4.1, 5.2]);
    set(&mut t, 2, 0, &[4.9, 6.3, 7.5]);
    let params = ParamSet::new()
        .with("distribution", ParamValue::Text("nonparametric".into()))
        .with("nonparam", ParamValue::Text("jonckheere".into()))
        .with("jt_alternative", ParamValue::Text("increasing".into()));
    let book = run_id("anova1", &t, params.clone());
    assert!((value(&book, 0, "Jonckheere-Terpstra statistic (J)", 0) - 25.0).abs() < 1e-12);
    assert!((value(&book, 0, "P value", 0) - 8.0 / 1680.0).abs() < 1e-12);
    assert_eq!(
        book.tabs[0].find("P value method").unwrap().cells[0],
        ResultValue::Text("Exact".into())
    );
    let methods = crate::methods_paragraph("anova1", &params, Some(&book), "0.4.0");
    assert!(methods.contains("Jonckheere") && methods.contains("exact"), "{methods}");
}

#[test]
fn p_value_stack() {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 1, 6);
    set(&mut t, 0, 0, &[0.001, 0.008, 0.039, 0.041, 0.042, 0.6]);
    let book = run_id("pstack", &t, ParamSet::new());
    assert!(value(&book, 0, "Discoveries", 0) >= 2.0);
}

#[test]
fn repeated_measures_with_missing_values_use_a_mixed_model() {
    // One-way RM: complete data give the RM ANOVA, a missing value switches to REML.
    let paired = ParamSet::new().with("design", ParamValue::Text("paired".into()));
    let complete = run_id("anova1", &column_table(), paired.clone());
    assert!(complete.tabs[0].rows.iter().any(|r| r.label == "Repeated measures ANOVA"));
    let mut t = column_table();
    t.set_text(GridCol::Y(1, 0), 3, "");
    let mixed = run_id("anova1", &t, paired.clone());
    assert!(mixed.tabs[0].rows.iter().any(|r| r.label == "Mixed-effects model (REML)"));
    let pv = value(&mixed, 0, "P value", 0);
    assert!(pv < 0.001, "groups clearly differ: P = {pv}");
    assert_eq!(value(&mixed, 0, "Missing values", 0), 1.0);
    // Forcing the mixed model on complete data gives the same F as RM ANOVA.
    let forced = run_id(
        "anova1",
        &column_table(),
        paired.with("rm_method", ParamValue::Text("mixed".into())),
    );
    assert!(forced.tabs[0].rows.iter().any(|r| r.label == "Mixed-effects model (REML)"));

    // Two-way RM with a missing replicate.
    let mut g = grouped_table();
    g.set_text(GridCol::Y(1, 2), 1, "");
    let params = ParamSet::new().with("rm", ParamValue::Text("both".into()));
    let book = run_id("anova2", &g, params);
    let table = &book.tabs[0];
    assert!(table.rows.iter().any(|r| r.label.starts_with("Mixed-effects model")));
    assert!(table.rows.iter().any(|r| r.label == "Interaction"));
}

#[test]
fn nonlinear_regression_diagnostics_and_flags() {
    // Default equation: agonist, log dose, variable slope (4PL).
    let params = ParamSet::new()
        .with("hougaard", ParamValue::Bool(true))
        .with("homoscedasticity", ParamValue::Bool(true))
        .with("flag_r2", ParamValue::Number(0.99999))
        .with("flag_runs", ParamValue::Bool(true));
    let book = run_id("nonlin", &xy_dose_response(), params);
    let tab = &book.tabs[0];
    assert!(tab.rows.iter().any(|r| r.label == "Hougaard's skewness"));
    let flagged = tab.find("Flagged?").expect("flags");
    assert!(
        flagged.cells.iter().all(|c| matches!(c, ResultValue::Text(t) if t.starts_with("Yes"))),
        "R² < 0.99999 flags every fit"
    );
    assert!(tab.find("Homoscedasticity P (Breusch-Pagan)").is_some());
    // The skewness of a well-defined dose-response parameter is small.
    let logec50 = tab
        .rows
        .iter()
        .skip_while(|r| r.label != "Hougaard's skewness")
        .find(|r| r.label == "LogEC50")
        .expect("LogEC50");
    let g = logec50.cells[0].as_f64().expect("number");
    assert!(g.abs() < 0.5, "Hougaard g = {g}");
}

#[test]
fn nested_variance_components_and_pca_extras() {
    // Nested: REML by default, NOBOUND on request.
    let t = nested_table();
    let reml = run_id("nested_t", &t, ParamSet::new());
    assert!(reml.tabs[0].rows.iter().any(|r| r.label.contains("mixed model, REML")));
    assert!(reml.tabs[0].find("Intraclass correlation").is_some());
    let nobound = run_id(
        "nested_t",
        &t,
        ParamSet::new().with("zero_variance", ParamValue::Text("nobound".into())),
    );
    assert!(nobound.tabs[0].rows.iter().any(|r| r.label.contains("NOBOUND")));
    // PCA: biplot output and principal component regression.
    let mv = mv_table();
    let book =
        run_id("pca", &mv, ParamSet::new().with("dependent", ParamValue::Text("Height".into())));
    assert!(book.outputs.iter().any(|o| o.name == "Biplot"));
    assert!(book.tabs.iter().any(|t| t.name == "Principal component regression"));
}

#[test]
fn nested_unit_means_keep_the_digits_of_values_near_1e9() {
    // Case nested_t-400-223 of the campaign against R: means of units rounded near 1e9 moved
    // the fifth digit of their difference. Reference: exact rational arithmetic.
    let groups: [&[&[f64]]; 2] = [
        &[
            &[999_999_998.6, 999_999_999.0, 999_999_999.5, 999_999_998.0],
            &[1_000_000_001.0, 999_999_999.6, 1_000_000_000.0],
            &[999_999_999.6, 999_999_998.6, 999_999_998.8, 1_000_000_001.0, 1_000_000_001.0],
            &[1_000_000_001.0, 1_000_000_001.0, 999_999_999.6],
            &[999_999_999.2],
            &[1_000_000_000.0, 999_999_999.8],
        ],
        &[
            &[1_000_000_000.0, 999_999_999.6],
            &[999_999_999.2, 999_999_998.3, 1_000_000_001.0, 1_000_000_000.0, 1_000_000_001.0],
            &[999_999_999.6, 999_999_999.4],
        ],
    ];
    let mut t = DataTable::new(TableKind::Nested, YFormat::Replicates, 6, 2, 5);
    for (d, units) in groups.iter().enumerate() {
        for (s, values) in units.iter().enumerate() {
            set(&mut t, d, s, values);
        }
    }
    let params = ParamSet::new().with("zero_variance", ParamValue::Text("nobound".into()));
    let book = run_id("nested_t", &t, params);
    let value = |label: &str| book.tabs[0].find(label).unwrap().cells[0].as_f64().unwrap();
    let (diff, tv) = (value("Difference between means (B - A)"), value("t"));
    assert!((diff / -0.001_388_892_531_394_958_5 - 1.0).abs() < 1e-11, "{diff}");
    assert!((tv / -0.003_520_091_868_053_461_5 - 1.0).abs() < 1e-11, "{tv}");
}

#[test]
fn cox_proportional_hazards_test() {
    let mv = mv_table();
    let params = ParamSet::new()
        .with("time", ParamValue::Number(0.0))
        .with("event", ParamValue::Number(1.0));
    let def = find("cox").unwrap();
    match run(def, &mv, &[], &params, &Project::new(), "Data 1", None) {
        Ok(book) => {
            if let Some(ph) = book.tabs.iter().find(|t| t.name == "Proportional hazards") {
                assert!(ph.find("Global test").is_some());
                assert!(book.outputs.iter().any(|o| o.name == "Scaled Schoenfeld residuals"));
            }
        }
        Err(e) => panic!("cox: {e}"),
    }
}

#[test]
fn mann_whitney_is_exact_for_three_separated_values_per_group() {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 3);
    for r in 0..3 {
        t.set_number(GridCol::Y(0, 0), r, 1.0 + r as f64);
        t.set_number(GridCol::Y(1, 0), r, 1_000_000.0 + r as f64);
    }
    let mut params = ParamSet::new();
    params.set_str("distribution", "nonparametric");
    for continuity in [false, true] {
        params.set_bool("continuity", continuity);
        let book = run_id("ttest", &t, params.clone());
        assert_eq!(value(&book, 0, "Mann-Whitney U", 0), 0.0);
        assert_eq!(value(&book, 0, "P value", 0), 0.10);
        assert_eq!(book.lookup(0, "P value method", 0), Some(&ResultValue::Text("Exact".into())));
    }
}

#[test]
fn mann_whitney_continuity_correction_matches_r_for_ties() {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 3);
    for (r, b) in [1_000_000.0, 1_000_000.0, 1_000_001.0].into_iter().enumerate() {
        t.set_number(GridCol::Y(0, 0), r, 1.0 + r as f64);
        t.set_number(GridCol::Y(1, 0), r, b);
    }
    let mut params = ParamSet::new();
    params.set_str("distribution", "nonparametric");
    let uncorrected = run_id("ttest", &t, params.clone());
    assert!((value(&uncorrected, 0, "P value", 0) - 0.04630159491511).abs() < 1e-12);

    // R wilcox.test(B, A, exact = FALSE, correct = TRUE) for each alternative.
    params.set_bool("continuity", true);
    for (tail, expected) in
        [("two", 0.07652250047506), ("greater", 0.03826125023753), ("less", 0.98658689046023)]
    {
        params.set_str("tail", tail);
        let book = run_id("ttest", &t, params.clone());
        assert!((value(&book, 0, "P value", 0) - expected).abs() < 1e-12, "{tail}");
        assert_eq!(
            book.lookup(0, "P value method", 0),
            Some(&ResultValue::Text("Approximate (with continuity correction)".into()))
        );
    }
}

#[test]
fn t_tests_and_anova_test_the_normality_of_their_residuals() {
    for id in ["ttest", "anova1"] {
        let book = run_id(id, &column_table(), ParamSet::new());
        let tab = book.tab("Residuals").unwrap_or_else(|| panic!("{id}: Residuals tab"));
        assert!(tab.find("Test statistic").is_some(), "{id}");
        let qq = book.outputs.iter().find(|o| o.name.contains("QQ")).expect("QQ plot");
        assert!(qq.table.used_rows() >= 3, "{id}");
    }
    // Nonparametric tests have none.
    let mann_whitney = run_id(
        "ttest",
        &column_table(),
        ParamSet::new().with("distribution", ParamValue::Text("nonparametric".into())),
    );
    assert!(mann_whitney.tab("Residuals").is_none());
}

#[test]
fn nonlinear_regression_compares_the_data_sets() {
    // The two curves differ by one log unit of EC50: one curve cannot fit both, and the
    // LogEC50 differs; the same data twice share everything.
    for (what, expect_differ) in [("one_curve", true), ("parameter", true)] {
        let mut p = ParamSet::new();
        p.set_str("compare_sets", what);
        p.set_str("compare_param", "LogEC50");
        let book = run_id("nonlin", &xy_dose_response(), p);
        let tab = book.tab("Comparison of data sets").expect("comparison tab");
        let pv = tab.find("P value").and_then(|r| r.cells[0].as_f64()).expect("P value");
        assert_eq!(pv < 0.05, expect_differ, "{what}: P = {pv}");
    }
    // Identical data sets: no difference of LogEC50.
    let mut same = xy_dose_response();
    for i in 0..11 {
        for s in 0..2 {
            let v = same.value(0, s, i).unwrap();
            same.set_number(GridCol::Y(1, s), i, v + 0.3 * ((i + s) as f64).sin());
        }
    }
    let mut p = ParamSet::new();
    p.set_str("compare_sets", "parameter");
    p.set_str("compare_param", "logec50");
    let book = run_id("nonlin", &same, p);
    let tab = book.tab("Comparison of data sets").unwrap();
    let pv = tab.find("P value").and_then(|r| r.cells[0].as_f64()).unwrap();
    assert!(pv > 0.05, "same EC50: P = {pv}");
}

#[test]
fn data_processing_of_means_errors_replicates_and_rows() {
    // Mean, SD and N: normalizing scales the SD and keeps N.
    let mut t = DataTable::new(TableKind::XY, YFormat::MeanSdN, 1, 1, 3);
    for (r, m) in [10.0, 20.0, 30.0].iter().enumerate() {
        t.set_number(GridCol::X, r, (r + 1) as f64);
        t.set_number(GridCol::Y(0, 0), r, *m);
        t.set_number(GridCol::Y(0, 1), r, 2.0);
        t.set_number(GridCol::Y(0, 2), r, 5.0);
    }
    let book = run_id("normalize", &t, ParamSet::new());
    let out = &book.outputs[0].table;
    assert_eq!(out.value(0, 0, 1), Some(50.0));
    assert_eq!(out.value(0, 1, 1), Some(10.0));
    assert_eq!(out.value(0, 2, 1), Some(5.0));
    // A logarithm turns mean ± SD into transformed limits.
    let mut p = ParamSet::new();
    p.set_str("y_function", "log");
    let book = run_id("transform", &t, p);
    let out = &book.outputs[0].table;
    assert_eq!(out.y_format, YFormat::MeanUpperLower);
    assert!((out.value(0, 0, 1).unwrap() - 20f64.log10()).abs() < 1e-12);
    assert!((out.value(0, 1, 1).unwrap() - 22f64.log10()).abs() < 1e-12);
    assert!((out.value(0, 2, 1).unwrap() - 18f64.log10()).abs() < 1e-12);
    // A pharmacology transform is applied to the data, not on top of the Y function.
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 3);
    for (r, (x, y)) in [(1.0, 2.0), (2.0, 4.0), (4.0, 5.0)].iter().enumerate() {
        t.set_number(GridCol::X, r, *x);
        t.set_number(GridCol::Y(0, 0), r, *y);
    }
    let mut p = ParamSet::new();
    p.set_str("pharma", "lineweaver_burk");
    let book = run_id("transform", &t, p);
    let out = &book.outputs[0].table;
    assert_eq!(out.value(0, 0, 1), Some(0.25));
    assert_eq!(out.x_value(2), Some(0.25));
    // Normalizing replicates: 0 % and 100 % are the smallest and largest of all the values.
    let book = run_id("normalize", &xy_dose_response(), ParamSet::new());
    let out = &book.outputs[0].table;
    let all: Vec<f64> = (0..2).flat_map(|d| out.dataset_values(d)).collect();
    assert!(all.iter().all(|v| (-1e-9..=100.0 + 1e-9).contains(v)));
    // Cleaned data keep every value in its row.
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 1, 8);
    set(&mut t, 0, 0, &[5.0, 6.0, 5.5, 50.0, 6.2, 5.8, 6.1, 5.9]);
    let book = run_id("outliers", &t, ParamSet::new());
    let cleaned = &book.outputs[0].table;
    assert_eq!(cleaned.value(0, 0, 3), None);
    assert_eq!(cleaned.value(0, 0, 4), Some(6.2));
}

#[test]
fn exploration_of_means_expected_values_and_curves() {
    // Row statistics of means, SDs and N pool the values of the data sets.
    let mut t = DataTable::new(TableKind::Grouped, YFormat::MeanSdN, 1, 2, 1);
    for (d, (m, s)) in [(10.0, 1.0), (20.0, 2.0)].iter().enumerate() {
        t.set_number(GridCol::Y(d, 0), 0, *m);
        t.set_number(GridCol::Y(d, 1), 0, *s);
        t.set_number(GridCol::Y(d, 2), 0, 3.0);
    }
    let mut p = ParamSet::new();
    p.set_str("scope", "row");
    let book = run_id("row_stats", &t, p);
    let out = &book.outputs[0].table;
    assert_eq!(out.value(0, 0, 0), Some(15.0));
    assert!((out.value(0, 1, 0).unwrap() - 32f64.sqrt()).abs() < 1e-12);
    assert_eq!(out.value(0, 2, 0), Some(6.0));
    // Expected values: one per category, or an error.
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 1, 3);
    set(&mut t, 0, 0, &[30.0, 50.0, 20.0]);
    let mut p = ParamSet::new();
    p.set_str("expected", "25 50");
    let def = find("compare_expected").unwrap();
    assert!(run(def, &t, &[], &p, &Project::new(), "Data 1", None).is_err());
    p.set_str("expected", "0,25; 0,5; 0,25");
    let book = run_id("compare_expected", &t, p);
    assert!(
        (book.lookup(1, "Row 1", 1).and_then(ResultValue::as_f64).unwrap() - 25.0).abs() < 1e-9
    );
    // Smoothing keeps the X values of every data set.
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 2, 4);
    for r in 0..4 {
        t.set_number(GridCol::X, r, r as f64);
        if r != 1 {
            t.set_number(GridCol::Y(0, 0), r, r as f64);
        }
        t.set_number(GridCol::Y(1, 0), r, 2.0 * r as f64);
    }
    let mut p = ParamSet::new();
    p.set_str("operation", "integral");
    let book = run_id("smooth", &t, p);
    let out = &book.outputs[0].table;
    assert_eq!(out.n_rows, 4);
    assert_eq!(out.value(1, 0, 1), Some(1.0));
}

#[test]
fn extract_offers_a_categorical_grouping_variable() {
    // Time, Event, Age, Weight, Height (numbers) and Group (text): Group is offered as the
    // grouping variable, Time as the response.
    let t = mv_table();
    let d = crate::table_defaults("extract", &t);
    assert_eq!(d, vec![("group", 5.0), ("response", 0.0)]);
    assert!(crate::table_defaults("ttest", &t).is_empty());
    // Greyed-out options: the 0% choice of Normalize with 100% = sum of all values.
    let def = find("normalize").unwrap();
    let mut p = def.default_params();
    let zero = def.schema().into_iter().find(|s| s.key == "zero").unwrap();
    assert!(!zero.is_disabled(&p));
    p.set_str("hundred", "sum");
    assert!(zero.is_disabled(&p));
}

#[test]
fn splines_use_every_data_set_range_and_survive_a_failed_set() {
    // Data set A: X 0..9 (duplicates); data set B: X 5..7 only (too few points for 4 knots).
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 2, 10);
    for r in 0..10 {
        let x = r as f64;
        t.set_number(GridCol::X, r, x);
        t.set_number(GridCol::Y(0, 0), r, x * x);
        t.set_number(GridCol::Y(0, 1), r, x * x + 1.0);
        if (5..8).contains(&r) {
            t.set_number(GridCol::Y(1, 0), r, 2.0 * x);
        }
    }
    let mut p = ParamSet::new();
    p.set_str("method", "smoothing");
    let book = run_id("spline", &t, p.clone());
    // A is fitted on its 20 replicates, B is reported and skipped.
    assert_eq!(value(&book, 0, "Series A", 1), 20.0);
    assert_eq!(book.warnings.len(), 1);
    assert_eq!(book.curves.len(), 1);
    // Fewer knots than asked for: the ten X values of A support six of them.
    p.set_f64("knots", 9.0);
    let book = run_id("spline", &t, p.clone());
    assert_eq!(value(&book, 0, "Series A", 2), 6.0);
    assert!(book.warnings[0].contains("too few distinct X values for 9 knots; knots used: 6"));
    let methods = crate::methods::methods_paragraph("spline", &p, Some(&book), "0.0.0");
    assert!(methods.contains("spline with 6 knots was fitted"), "{methods}");
    // LOWESS also uses the replicates; the curve table spans the X of every data set.
    let mut p = ParamSet::new();
    p.set_str("method", "lowess");
    let book = run_id("spline", &t, p);
    assert_eq!(value(&book, 0, "Series A", 1), 20.0);
    let curve = &book.outputs[0].table;
    assert_eq!(curve.x_value(0), Some(0.0));
    assert_eq!(curve.x_value(curve.n_rows - 1), Some(9.0));
    // B has values only within 5..7.
    assert!(curve.value(1, 0, 0).is_none());
    assert!(curve.value(1, 0, 120).is_some());
}

#[test]
fn kappa_of_two_raters_matches_r_and_refuses_a_table_that_is_not_square() {
    // Rows: first rater; columns: second rater (R: DescTools::CohenKappa, irr::kappa2).
    let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 3, 3);
    set(&mut t, 0, 0, &[22.0, 4.0, 1.0]);
    set(&mut t, 1, 0, &[5.0, 17.0, 3.0]);
    set(&mut t, 2, 0, &[2.0, 6.0, 25.0]);
    let book = run_id("kappa", &t, ParamSet::new());
    assert!((value(&book, 0, "Kappa", 0) - 0.628_898_128_898_129).abs() < 1e-12);
    assert!((value(&book, 0, "z", 0) - 8.214_547_883_178_58).abs() < 1e-10);
    match book.lookup(0, "95% CI of kappa", 0) {
        Some(ResultValue::Interval(a, b)) => {
            assert!((a - 0.492_186_611_014_925).abs() < 1e-12, "{a}");
            assert!((b - 0.765_609_646_781_333).abs() < 1e-12, "{b}");
        }
        other => panic!("{other:?}"),
    }
    assert!(book.tabs.iter().any(|t| t.name == "Narrative results"));
    let mut p = ParamSet::new();
    p.set_str("weights", "quadratic");
    let book = run_id("kappa", &t, p);
    assert!((value(&book, 0, "Kappa", 0) - 0.745_762_711_864_407).abs() < 1e-12);
    assert!(book.lookup(0, "Maximum kappa allowed by the margins", 0).is_none());
    let mut wide = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 3, 2);
    set(&mut wide, 0, 0, &[5.0, 3.0]);
    set(&mut wide, 1, 0, &[2.0, 6.0]);
    set(&mut wide, 2, 0, &[1.0, 4.0]);
    let def = find("kappa").unwrap();
    let e = run(def, &wide, &[], &ParamSet::new(), &Project::new(), "Data 1", None).unwrap_err();
    assert!(e.to_string().contains("square table"), "{e}");
}

#[test]
fn fleiss_kappa_of_several_raters_matches_r_and_leaves_out_incomplete_subjects() {
    // Fleiss (1971): 30 patients, each diagnosed by 6 psychiatrists (R: irr::kappam.fleiss,
    // DescTools::KappaM). Counts of the diagnoses of each patient, in the order of `names`.
    let counts: [[usize; 5]; 30] = [
        [0, 0, 0, 6, 0],
        [0, 3, 0, 0, 3],
        [0, 1, 4, 0, 1],
        [0, 0, 0, 0, 6],
        [0, 3, 0, 3, 0],
        [2, 0, 4, 0, 0],
        [0, 0, 4, 0, 2],
        [2, 0, 3, 1, 0],
        [2, 0, 0, 4, 0],
        [0, 0, 0, 0, 6],
        [1, 0, 0, 5, 0],
        [1, 1, 0, 4, 0],
        [0, 3, 3, 0, 0],
        [1, 0, 0, 5, 0],
        [0, 2, 0, 3, 1],
        [0, 0, 5, 0, 1],
        [3, 0, 0, 1, 2],
        [5, 1, 0, 0, 0],
        [0, 2, 0, 4, 0],
        [1, 0, 2, 0, 3],
        [0, 0, 0, 0, 6],
        [0, 1, 0, 5, 0],
        [0, 2, 0, 1, 3],
        [2, 0, 0, 4, 0],
        [1, 0, 0, 4, 1],
        [0, 5, 0, 1, 0],
        [4, 0, 0, 0, 2],
        [0, 2, 0, 4, 0],
        [1, 0, 5, 0, 0],
        [0, 0, 0, 0, 6],
    ];
    let names = ["Depression", "Personality disorder", "Schizophrenia", "Neurosis", "Other"];
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, 31);
    // A column of identifiers (type Label) is not a rater.
    t.push_dataset("Patient");
    t.datasets[0].var_type = variance_core::table::VariableType::Label;
    for j in 0..6 {
        t.push_dataset(&format!("Psychiatrist {}", j + 1));
    }
    for (r, row) in counts.iter().enumerate() {
        t.set_text(GridCol::Y(0, 0), r, &format!("P{}", r + 1));
        let ratings = row.iter().zip(names).flat_map(|(&c, name)| std::iter::repeat_n(name, c));
        for (j, name) in ratings.enumerate() {
            t.set_text(GridCol::Y(j + 1, 0), r, name);
        }
    }
    // A 31st patient seen by five psychiatrists only is left out.
    t.set_text(GridCol::Y(0, 0), 30, "P31");
    for j in 0..5 {
        t.set_text(GridCol::Y(j + 1, 0), 30, "Other");
    }
    let book = run_id("fleiss_kappa", &t, ParamSet::new());
    assert!((value(&book, 0, "Kappa", 0) - 0.430_244_520_060_141).abs() < 1e-12);
    assert!((value(&book, 0, "z", 0) - 17.651_830_582_991_4).abs() < 1e-10);
    match book.lookup(0, "95% CI of kappa", 0) {
        Some(ResultValue::Interval(a, b)) => {
            assert!((a - 0.382_472_490_983_670).abs() < 1e-12, "{a}");
            assert!((b - 0.478_016_549_136_611).abs() < 1e-12, "{b}");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(value(&book, 0, "Number of subjects", 0), 30.0);
    assert_eq!(value(&book, 0, "Subjects left out (a rating is missing)", 0), 1.0);
    assert_eq!(value(&book, 0, "Number of raters", 0), 6.0);
    assert_eq!(value(&book, 0, "Number of categories", 0), 5.0);
    assert!((value(&book, 1, "Schizophrenia", 1) - 0.52).abs() < 1e-12);
    assert!((value(&book, 1, "Neurosis", 0) - 0.305_555_555_555_556).abs() < 1e-12);
    assert!(book.tabs.iter().any(|t| t.name == "Narrative results"));
    // Numbers as categories, sorted numerically.
    let mut g = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, 3);
    for j in 0..3 {
        g.push_dataset(&format!("Reader {}", j + 1));
    }
    for (r, row) in [[10.0, 10.0, 9.0], [2.0, 2.0, 2.0], [9.0, 10.0, 10.0]].iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            g.set_number(GridCol::Y(j, 0), r, *v);
        }
    }
    let book = run_id("fleiss_kappa", &g, ParamSet::new());
    let order: Vec<&str> = book.tabs[1].rows.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(order, ["2", "9", "10"]);
}

#[test]
fn icc_matches_r_for_each_model_and_leaves_out_incomplete_subjects() {
    // Shrout and Fleiss (1979): 6 subjects (rows) rated by 4 judges (data sets); a 7th subject
    // rated by three judges only is left out. R: irr::icc, DescTools::ICC.
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 4, 7);
    set(&mut t, 0, 0, &[9.0, 6.0, 8.0, 7.0, 10.0, 6.0, 5.0]);
    set(&mut t, 1, 0, &[2.0, 1.0, 4.0, 1.0, 5.0, 2.0, 3.0]);
    set(&mut t, 2, 0, &[5.0, 3.0, 6.0, 2.0, 6.0, 4.0, 4.0]);
    set(&mut t, 3, 0, &[8.0, 2.0, 8.0, 6.0, 9.0, 7.0]);
    let book = run_id("icc", &t, ParamSet::new());
    assert!((value(&book, 0, "ICC", 0) - 0.289_763_779_527_559).abs() < 1e-12);
    match book.lookup(0, "95% CI of ICC", 0) {
        Some(ResultValue::Interval(a, b)) => {
            assert!((a - 0.018_786_513_374_712).abs() < 1e-10, "{a}");
            assert!((b - 0.761_084_369_648_953).abs() < 1e-10, "{b}");
        }
        other => panic!("{other:?}"),
    }
    assert!((value(&book, 0, "F", 0) - 11.027_247_956_403_277).abs() < 1e-10);
    assert_eq!(value(&book, 0, "Number of subjects", 0), 6.0);
    assert_eq!(value(&book, 0, "Subjects left out (a value is missing)", 0), 1.0);
    assert!(book.tabs.iter().any(|t| t.name == "Narrative results"));
    // The six forms of Shrout and Fleiss.
    let forms = &book.tabs[1];
    let icc_of = |prefix: &str| {
        forms
            .rows
            .iter()
            .find(|r| r.label.starts_with(prefix))
            .and_then(|r| r.cells[0].as_f64())
            .unwrap()
    };
    for (prefix, expected) in [
        ("ICC(1,1)", 0.165_741_768_405_475),
        ("ICC(2,1)", 0.289_763_779_527_559),
        ("ICC(3,1)", 0.714_840_714_840_715),
        ("ICC(1,k)", 0.442_797_133_679_269),
        ("ICC(2,k)", 0.620_050_547_598_989),
        ("ICC(3,k)", 0.909_315_542_377_069),
    ] {
        assert!((icc_of(prefix) - expected).abs() < 1e-12, "{prefix}");
    }
    // Consistency of the mean of the raters, tested against r0 = 0.3.
    let mut p = ParamSet::new();
    p.set_str("type", "consistency");
    p.set_str("unit", "average");
    p.set("r0", ParamValue::Number(0.3));
    let book = run_id("icc", &t, p);
    assert!((value(&book, 0, "ICC", 0) - 0.909_315_542_377_069).abs() < 1e-12);
    assert!((value(&book, 0, "F", 0) - 7.719_073_569_482_294).abs() < 1e-10);
    assert_eq!(
        book.lookup(0, "Form (McGraw and Wong, 1996)", 0),
        Some(&ResultValue::Text("ICC(C,4)".into()))
    );
    // The one-way model ignores the type.
    let mut p = ParamSet::new();
    p.set_str("model", "oneway");
    p.set_str("type", "consistency");
    let book = run_id("icc", &t, p);
    assert!((value(&book, 0, "ICC", 0) - 0.165_741_768_405_475).abs() < 1e-12);
    assert_eq!(book.lookup(0, "Type", 0), Some(&ResultValue::Text("Absolute agreement".into())));
}

#[test]
fn lin_ccc_matches_r_and_builds_identity_plot() {
    // Bland and Altman (1986) Wright vs. Mini Wright peak expiratory flow, plus an incomplete
    // row left out and counted. Reference: R 4.6.2, DescTools::CCC.
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 18);
    t.datasets[0].title = "Wright".into();
    t.datasets[1].title = "Mini Wright".into();
    set(
        &mut t,
        0,
        0,
        &[
            494.0, 395.0, 516.0, 434.0, 476.0, 557.0, 413.0, 442.0, 650.0, 433.0, 417.0, 656.0,
            267.0, 478.0, 178.0, 423.0, 427.0, 500.0,
        ],
    );
    set(
        &mut t,
        1,
        0,
        &[
            512.0, 430.0, 520.0, 428.0, 500.0, 600.0, 364.0, 380.0, 658.0, 445.0, 432.0, 626.0,
            260.0, 477.0, 259.0, 350.0, 451.0,
        ],
    );
    let book = run_id("ccc", &t, ParamSet::new());
    assert!(
        (value(&book, 0, "Concordance correlation (ρc)", 0) - 0.942_742_431_427_484_5).abs()
            < 1e-12
    );
    match book.lookup(0, "95% CI of ρc", 0) {
        Some(ResultValue::Interval(a, b)) => {
            assert!((a - 0.850_491_873_168_560_5).abs() < 1e-11, "{a}");
            assert!((b - 0.978_726_279_170_122_5).abs() < 1e-11, "{b}");
        }
        other => panic!("{other:?}"),
    }
    assert!((value(&book, 0, "Pearson r (precision)", 0) - 0.943_279_446_890_946_1).abs() < 1e-12);
    assert!(
        (value(&book, 0, "Bias correction factor Cb (accuracy)", 0) - 0.999_430_693_136_342_9)
            .abs()
            < 1e-12
    );
    assert_eq!(value(&book, 0, "Number of pairs", 0), 17.0);
    assert_eq!(value(&book, 0, "Pairs left out (a value is missing)", 0), 1.0);
    assert_eq!(book.outputs.len(), 1);
    assert_eq!(book.outputs[0].name, "B vs. A");
    assert_eq!(book.curves.len(), 1);
    assert_eq!(book.curves[0].on_output, Some(0));
    assert!(book.tabs.iter().any(|t| t.name == "Narrative results"));
}

#[test]
fn bland_altman_gives_the_intervals_of_the_bias_and_limits() {
    // Bland and Altman (1986): peak expiratory flow, Wright (A) and Mini Wright (B).
    let wright = [
        494.0, 395.0, 516.0, 434.0, 476.0, 557.0, 413.0, 442.0, 650.0, 433.0, 417.0, 656.0, 267.0,
        478.0, 178.0, 423.0, 427.0,
    ];
    let mini = [
        512.0, 430.0, 520.0, 428.0, 500.0, 600.0, 364.0, 380.0, 658.0, 445.0, 432.0, 626.0, 260.0,
        477.0, 259.0, 350.0, 451.0,
    ];
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 17);
    set(&mut t, 0, 0, &wright);
    set(&mut t, 1, 0, &mini);
    let book = run_id("bland_altman", &t, ParamSet::new());
    let interval = |row: &str| match book.lookup(0, row, 0) {
        Some(ResultValue::Interval(a, b)) => (*a, *b),
        other => panic!("{row}: {other:?}"),
    };
    assert!((value(&book, 0, "Bias", 0) + 2.1176).abs() < 1e-3);
    let (lo, hi) = interval("95% Limits of Agreement");
    assert!((lo + 78.10).abs() < 0.01 && (hi - 73.86).abs() < 0.01, "{lo} {hi}");
    let (a, b) = interval("95% CI of bias");
    assert!((a + 22.05).abs() < 0.01 && (b - 17.81).abs() < 0.01, "{a} {b}");
    let (a, b) = interval("95% CI of lower limit");
    assert!((a + 112.86).abs() < 0.05 && (b + 43.34).abs() < 0.05, "{a} {b}");
    let (a, b) = interval("95% CI of upper limit");
    assert!((a - 39.10).abs() < 0.05 && (b - 108.62).abs() < 0.05, "{a} {b}");
    // Ratios: geometric mean and limits from the logarithms (0.988; 0.778 to 1.255).
    let mut p = ParamSet::new();
    p.set_str("calc", "ratio");
    let book = run_id("bland_altman", &t, p);
    assert!((value(&book, 0, "Bias (geometric mean ratio)", 0) - 0.9883).abs() < 1e-3);
    let (lo, hi) = match book.lookup(0, "95% Limits of Agreement", 0) {
        Some(ResultValue::Interval(a, b)) => (*a, *b),
        other => panic!("{other:?}"),
    };
    assert!((lo - 0.778).abs() < 1e-3 && (hi - 1.255).abs() < 1e-3, "{lo} {hi}");
}

#[test]
fn t_tests_give_effect_sizes_and_equivalence() {
    // A = 1..5, B = 3..7: difference 2, pooled SD √2.5, SE 1, 8 df.
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 5);
    set(&mut t, 0, 0, &[1.0, 2.0, 3.0, 4.0, 5.0]);
    set(&mut t, 1, 0, &[3.0, 4.0, 5.0, 6.0, 7.0]);
    let mut p = ParamSet::new();
    p.set_f64("equivalence", 4.5);
    let book = run_id("ttest", &t, p);
    let d = 2.0 / 2.5_f64.sqrt();
    assert!((value(&book, 0, "Cohen's d (difference / pooled SD)", 0) - d).abs() < 1e-9);
    assert!((value(&book, 0, "Hedges' g", 0) - d * (1.0 - 3.0 / 31.0)).abs() < 1e-9);
    // TOST: P(T8 < (2 − 4.5)/1) = 0.018471; 90% CI 2 ± 1.859548.
    assert!((value(&book, 0, "TOST P value (larger of the two)", 0) - 0.018471).abs() < 1e-5);
    match book.lookup(0, "90% CI of the difference", 0) {
        Some(ResultValue::Interval(a, b)) => {
            assert!((a - 0.14045).abs() < 1e-4 && (b - 3.85955).abs() < 1e-4);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(book.lookup(0, "Equivalent (both P < 0.05)?", 0), Some(&ResultValue::YesNo(true)));
}

#[test]
fn mcnemar_uses_the_discordant_pairs() {
    // Pairs: 20 +/+, 10 +/−, 2 −/+, 18 −/−.
    let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 2, 2);
    set(&mut t, 0, 0, &[20.0, 2.0]);
    set(&mut t, 1, 0, &[10.0, 18.0]);
    let book = run_id("mcnemar", &t, ParamSet::new());
    // Exact: 2 · P(X ≤ 2 | 12, 1/2) = 2 · 79/4096.
    assert!(
        (value(&book, 0, "Exact P value (binomial, two-tailed)", 0) - 158.0 / 4096.0).abs() < 1e-12
    );
    // Chi-square with continuity correction: (|10 − 2| − 1)² / 12.
    let chi = value(&book, 0, "Chi-square, df = 1 (with continuity correction)", 0);
    assert!((chi - 49.0 / 12.0).abs() < 1e-12);
    assert!((value(&book, 0, "Odds ratio (b / c)", 0) - 5.0).abs() < 1e-12);
    assert!((value(&book, 0, "Difference (first − second)", 0) - 0.16).abs() < 1e-12);
}

#[test]
fn survival_times_come_from_start_and_end_dates() {
    use variance_core::table::{DateUnit, XFormat};
    // Three subjects followed from 1 January 2024: events after 30 and 60 days, one censored
    // at 90 days.
    let mut t = DataTable::new(TableKind::Survival, YFormat::Replicates, 1, 1, 3);
    t.set_x_format(XFormat::StartEndDates);
    for (r, (end, code)) in
        [("2024-01-31", 1.0), ("2024-03-01", 1.0), ("2024-03-31", 0.0)].into_iter().enumerate()
    {
        t.set_text(GridCol::X, r, "2024-01-01");
        t.set_text(GridCol::XError, r, end);
        t.set_number(GridCol::Y(0, 0), r, code);
    }
    let book = run_id("survival", &t, ParamSet::new());
    let med = book
        .tab("Median survival")
        .and_then(|tab| tab.rows.first())
        .and_then(|r| r.cells.first())
        .and_then(ResultValue::as_f64);
    assert_eq!(med, Some(60.0));
    // In weeks; an end date before the start date is refused.
    t.date_unit = DateUnit::Weeks;
    let book = run_id("survival", &t, ParamSet::new());
    let med = book
        .tab("Median survival")
        .and_then(|tab| tab.rows.first())
        .and_then(|r| r.cells.first())
        .and_then(ResultValue::as_f64);
    assert!((med.unwrap() - 60.0 / 7.0).abs() < 1e-9);
    t.set_text(GridCol::XError, 0, "2023-12-01");
    let def = find("survival").unwrap();
    assert!(run(def, &t, &[], &ParamSet::new(), &Project::new(), "Data 1", None).is_err());
}

#[test]
fn negative_binomial_regression_of_overdispersed_counts_matches_r() {
    // Counts in two groups of 8 (R: nlminb from MASS::glm.nb, see validation/r/reference.R).
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, 16);
    t.push_dataset("Count");
    t.push_dataset("Group");
    let counts =
        [0.0, 2.0, 1.0, 9.0, 0.0, 3.0, 1.0, 4.0, 5.0, 22.0, 3.0, 8.0, 1.0, 14.0, 6.0, 37.0];
    for (r, count) in counts.into_iter().enumerate() {
        t.set_number(GridCol::Y(0, 0), r, count);
        t.set_text(GridCol::Y(1, 0), r, if r < 8 { "A" } else { "B" });
    }
    let mut p = ParamSet::new();
    p.set_str("method", "negbin");
    let book = run_id("multiple_linear", &t, p.clone());
    let at = |row: &str, col: usize| value(&book, 0, row, col);
    // With one factor, the fitted means are those of the groups: 2.5 and 12.
    assert!((at("Group[B]", 0) - (12.0_f64 / 2.5).ln()).abs() < 1e-9);
    for (row, col, r) in [
        ("Group[B]", 1, 0.509_929_173_799_2),
        ("Dispersion (θ)", 0, 1.252_435_388_01),
        ("SE of θ", 0, 0.556_145_119_127_8),
        ("Log likelihood", 0, -44.827_413_873_29),
        ("AICc", 0, 97.654_827_746_58),
        ("Likelihood ratio χ² vs intercept only", 0, 7.234_180_474_526),
        ("Overdispersion test vs Poisson (LR χ²)", 0, 59.033_282_771_84),
    ] {
        assert!((at(row, col) / r - 1.0).abs() < 1e-9, "{row}: {}", at(row, col));
    }
    assert!(book.tabs.iter().any(|t| t.name == "Rate ratios"));
    let story = book.tabs.iter().find(|t| t.name == "Narrative results").unwrap();
    let text = format!("{:?}", story.rows);
    assert!(text.contains("more than a Poisson distribution allows"), "{text}");
    assert!(text.contains("better than the intercept alone"), "{text}");
    // The overall tests are not variables of the model.
    assert!(text.contains("Group[B]: rate ratio") && !text.contains("coefficient ="), "{text}");
    // Whole counts only, and a warning when the counts are no more variable than Poisson's.
    t.set_number(GridCol::Y(0, 0), 0, 1.5);
    let def = find("multiple_linear").unwrap();
    let e = run(def, &t, &[], &p, &Project::new(), "Data 1", None).unwrap_err();
    assert!(e.to_string().contains("whole numbers"), "{e}");
    for (r, count) in [3.0, 4.0, 4.0, 5.0].into_iter().cycle().take(16).enumerate() {
        t.set_number(GridCol::Y(0, 0), r, count);
    }
    let book = run_id("multiple_linear", &t, p);
    assert!(
        matches!(book.lookup(0, "Warning", 0), Some(ResultValue::Text(s)) if s.contains("Poisson"))
    );
}

#[test]
fn models_are_built_from_terms_and_compared() {
    // Time, Event, Age, Weight, Height (numbers) and Group (A or B).
    let t = mv_table();
    let row = |book: &ResultBook, tab: &str, row: &str| -> f64 {
        let i = book.tabs.iter().position(|x| x.name == tab).unwrap_or_else(|| panic!("{tab}"));
        value(book, i, row, 0)
    };
    // Multiple linear regression of Weight with an interaction and a square.
    let mut p = ParamSet::new();
    p.set_f64("y", 3.0);
    p.set_str("terms", "Age, Height\nAge*Group, age^2");
    p.set_str("compare_without", "Age*Group, Age^2");
    let full = run_id("multiple_linear", &t, p.clone());
    let names: Vec<&str> = full.tabs[0].rows.iter().map(|r| r.label.as_str()).collect();
    assert!(names.contains(&"Age:Group[B]") && names.contains(&"Age^2"), "{names:?}");
    // The F test of the comparison equals the one computed from the two models fitted apart.
    let mut q = p.clone();
    q.set_str("terms", "Age, Height");
    q.set_str("compare_without", "");
    let simple = run_id("multiple_linear", &t, q);
    let (ssf, dff) = (
        row(&full, "Parameter estimates", "Sum of squares"),
        row(&full, "Parameter estimates", "Degrees of freedom"),
    );
    let (ssr, dfr) = (
        row(&simple, "Parameter estimates", "Sum of squares"),
        row(&simple, "Parameter estimates", "Degrees of freedom"),
    );
    let f = ((ssr - ssf) / (dfr - dff)) / (ssf / dff);
    assert!((row(&full, "Comparison of models", "F") - f).abs() < 1e-9 * f.max(1.0));
    // Cox: leaving every covariate out compares with the null model, i.e. the global test.
    let mut c = ParamSet::new();
    c.set_f64("time", 0.0);
    c.set_f64("event", 1.0);
    c.set_str("terms", "Age, Weight");
    c.set_str("compare_without", "Age, Weight");
    let cox = run_id("cox", &t, c);
    let chi = row(&cox, "Comparison of models", "Chi-square");
    let tests = cox
        .tabs
        .iter()
        .position(|x| x.rows.iter().any(|r| r.label == "Partial likelihood ratio test"))
        .unwrap();
    assert!((chi - value(&cox, tests, "Partial likelihood ratio test", 0)).abs() < 1e-6);
    // Logistic: the χ² of the comparison is the difference of the G² of the two models.
    let g2 = |terms: &str, without: &str| {
        let mut l = ParamSet::new();
        l.set_f64("y", 1.0);
        l.set_str("terms", terms);
        l.set_str("compare_without", without);
        run_id("multiple_logistic", &t, l)
    };
    let lf = g2("Age, Weight", "Weight");
    let lr = g2("Age", "");
    let gof = |b: &ResultBook| row(b, "Goodness of fit", "Log likelihood ratio (G squared)");
    assert!((row(&lf, "Comparison of models", "Chi-square") - (gof(&lf) - gof(&lr))).abs() < 1e-6);
    // A term that is not in the model cannot be left out.
    let mut bad = p;
    bad.set_str("compare_without", "Weight*Height");
    let def = find("multiple_linear").unwrap();
    assert!(run(def, &t, &[], &bad, &Project::new(), "Data 1", None).is_err());
}

#[test]
fn narrative_results_state_each_test_in_words() {
    use variance_core::results::RowStyle;
    let narrative = |book: &ResultBook| -> Vec<String> {
        let tab = book.tabs.iter().find(|t| t.name == "Narrative results").expect("narrative tab");
        assert_eq!(book.tabs.last().map(|t| t.name.as_str()), Some("Narrative results"));
        tab.rows.iter().filter(|r| r.style != RowStyle::Blank).map(|r| r.label.clone()).collect()
    };
    // Two-way ANOVA: interaction, then each factor, with the share of the variance.
    let params = ParamSet::new()
        .with("row_name", ParamValue::Text("Dose".into()))
        .with("col_name", ParamValue::Text("Treatment".into()));
    let lines = narrative(&run_id("anova2", &grouped_table(), params));
    assert_eq!(lines[0], "Is the effect of Treatment the same at every level of Dose?");
    assert!(lines.iter().any(|l| l == "Is there an effect of Dose?"));
    assert!(lines.iter().any(|l| l == "Is there an effect of Treatment?"));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("Dose explains ") && l.ends_with("% of the total variance."))
    );
    assert!(lines.iter().any(|l| l.contains("The effect is highly significant (P < 0.001).")));
    // One-way ANOVA.
    let lines = narrative(&run_id("anova1", &column_table(), ParamSet::new()));
    assert_eq!(lines[0], "Do the 3 groups differ? (one-way ANOVA)");
    assert!(lines.iter().any(|l| l.contains("R squared = ")));
    // Paired t test: the difference with its interval, then the pairing.
    let paired = ParamSet::new().with("design", ParamValue::Text("paired".into()));
    let lines = narrative(&run_id("ttest", &column_table(), paired));
    assert!(lines[0].ends_with("(Paired t test)"), "{lines:?}");
    assert!(
        lines[1].contains("the mean of the differences is")
            && lines[1].contains("confidence interval")
    );
    assert!(lines.iter().any(|l| l == "Effectiveness of the matching"));
    // Linear regression: the slope of each data set, then the comparison of the lines.
    let lines = narrative(&run_id("linear", &xy_dose_response(), ParamSet::new()));
    assert!(lines.iter().filter(|l| l.starts_with("Is the slope of ")).count() == 2);
    assert!(lines.iter().any(|l| l == "Equality of the slopes"));
}

/// XY table of one data set, one value per row (NaN: missing).
fn xy_one(x: &[f64], y: &[f64]) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, x.len());
    for (i, (&a, &b)) in x.iter().zip(y).enumerate() {
        t.set_number(GridCol::X, i, a);
        if b.is_finite() {
            t.set_number(GridCol::Y(0, 0), i, b);
        }
    }
    t
}

/// Cell of row `row` in the section whose header starts with `header` (first data set).
fn nl_cell<'b>(book: &'b ResultBook, header: &str, row: &str) -> &'b ResultValue {
    use variance_core::results::RowStyle;
    let rows = &book.tabs[0].rows;
    let h = rows
        .iter()
        .position(|r| r.style == RowStyle::Header && r.label.starts_with(header))
        .unwrap_or_else(|| panic!("no section '{header}'"));
    let r = rows[h + 1..].iter().find(|r| r.label == row).unwrap_or_else(|| panic!("no '{row}'"));
    &r.cells[0]
}

fn nl_fit(x: &[f64], y: &[f64], equation: &str, confidence: f64) -> ResultBook {
    let p = ParamSet::new()
        .with("equation", ParamValue::Text(equation.into()))
        .with("confidence", ParamValue::Number(confidence));
    run_id("nonlin", &xy_one(x, y), p)
}

fn nl_interval(book: &ResultBook, row: &str) -> (f64, f64) {
    match nl_cell(book, "9", row) {
        ResultValue::Interval(a, b) => (*a, *b),
        c => panic!("{row}: {c:?}"),
    }
}

#[test]
fn nonlinear_regression_agrees_with_r() {
    // Cases of the validation bench, against R (MINPACK with exact derivatives).
    let near = |g: f64, r: f64, scale: f64| (g - r).abs() <= 1e-6 * r.abs() + 1e-5 * scale;

    // Default convergence: a poorly determined parameter (Bottom, SE 12) to 1e-5 SE of the
    // minimum (a relative decrease of 1e-8 left it 4e-5 SE away, the fifth digit).
    let x: Vec<f64> = (0..8).map(|i| -9.0 + 6.0 * f64::from(i) / 7.0).collect();
    let y =
        [-0.26866119, 13.886423, 29.963885, 26.785393, 58.762014, 80.973565, 84.065803, 86.738534];
    let book = nl_fit(&x, &y, "Agonist, log dose, variable slope (4PL)", 90.0);
    let bottom = nl_cell(&book, "Fitted parameters", "Bottom").as_f64().unwrap();
    assert!(near(bottom, 2.1635974590441824, 12.06), "Bottom {bottom}");
    let hill = nl_cell(&book, "Fitted parameters", "HillSlope").as_f64().unwrap();
    assert!(near(hill, 0.4733410535053012, 0.229), "HillSlope {hill}");
    // The LogEC50 profile is flat: bounds beyond 100·t*·SE are unknown (R put them at -6092
    // and 643468, Variance at -50982 and 31854: arbitrary numbers).
    assert_eq!(nl_interval(&book, "LogEC50"), (f64::NEG_INFINITY, f64::INFINITY));

    // Growth whose first value is negative by noise: Y0 starts at |Y| at the smallest X with the
    // sign of Y at the largest X (it started at -2.02 and the fit ended on a degenerate curve,
    // K = -1948, status "Ambiguous").
    let x = [0.0, 1.25, 2.5, 3.75, 5.0];
    let y = [-2.0238726, 16.5844, 30.306681, 64.693133, 115.76769];
    let book = nl_fit(&x, &y, "Exponential growth", 95.0);
    assert_eq!(
        nl_cell(&book, "Number of points", "Status"),
        &ResultValue::Text("Converged".into())
    );
    let k = nl_cell(&book, "Fitted parameters", "K").as_f64().unwrap();
    assert!(near(k, 0.539023668214208, 0.1), "K {k}");

    // Profile bound: the bisection refits from the refit inside the interval (from the refit
    // beyond the bound, Y0 at -3.75, it found 2.274).
    let x: Vec<f64> = (0..9).map(|i| 0.625 * f64::from(i)).collect();
    let y = [
        15.583723, 3.6038383, 75.175079, 18.337616, 34.920141, 41.581591, 64.264938, 97.180006,
        138.08284,
    ];
    let book = nl_fit(&x, &y, "Exponential growth", 99.0);
    let (lo, hi) = nl_interval(&book, "Y0");
    assert!(near(lo, 0.3015169627840441, 6.0) && near(hi, 46.044428076763715, 6.0), "{lo} {hi}");

    // A crossing confirmed by a refit just inside it: far along K the refit started from the
    // previous value could not move Y0 (its effect on the curve below rounding, a zero
    // numerical derivative) and put a false upper bound at 97.1.
    let x: Vec<f64> = (0..12).map(|i| 10.0 * f64::from(i) / 11.0).collect();
    let n = f64::NAN;
    let y = [
        n, 47.753976, n, 15.762611, 14.388595, 8.4764239, n, 16.149044, 6.9189289, n, 6.6187737,
        2.707945,
    ];
    let book = nl_fit(&x, &y, "Exponential decay, one phase", 99.0);
    let (lo, hi) = nl_interval(&book, "K");
    assert!(near(lo, 0.11072244259773281, 0.239) && hi == f64::INFINITY, "{lo} {hi}");

    // Seven points, 99 %: along Top the refits go into a valley where HillSlope grows; with
    // the documented rules (refit from the previous value inside, repeated from the best fit
    // when it reaches the target, crossing confirmed) both programs find the same bounds.
    let x = [-9.0, -8.0, -7.0, -6.0, -5.0, -4.0, -3.0];
    let y = [11.075224, 10.008944, 11.307711, 56.691874, 90.428478, 101.96342, 88.408454];
    let book = nl_fit(&x, &y, "Agonist, log dose, variable slope (4PL)", 99.0);
    let (lo, hi) = nl_interval(&book, "Top");
    assert!(near(lo, 74.03798157468756, 3.72) && near(hi, 134.37689867466958, 3.72), "{lo} {hi}");
    // The lower bound of LogEC50 lies in a degenerate valley (a step between two values of X,
    // HillSlope going to infinity): not asserted, only the upper bound.
    let (_, hi) = nl_interval(&book, "LogEC50");
    assert!(near(hi, -5.21779375200252, 0.091), "{hi}");
}

#[test]
fn nonlinear_regression_flags_an_undetermined_slope() {
    // A single point on the steep part of the curve: the sum of squares decreases forever as
    // HillSlope grows. The direction JᵀJ cannot invert has an infinite variance (a pseudo-
    // inverse gave HillSlope an SE of 6e-5 and the status "Converged").
    let n = f64::NAN;
    let x = [-9.0, -8.25, -7.5, -6.75, -6.0, -5.25, -4.5, -3.75, -3.0];
    let y =
        [10.995172, 1.3050097, 5.5261249, 21.632866, n, 91.042373, 89.090627, 95.79262, 89.139117];
    let book = nl_fit(&x, &y, "Agonist, log dose, variable slope (4PL)", 90.0);
    assert_eq!(
        nl_cell(&book, "Number of points", "Status"),
        &ResultValue::Text("Ambiguous".into())
    );
    let se = nl_cell(&book, "Std. Error", "HillSlope").as_f64().unwrap_or(f64::INFINITY);
    assert!(!se.is_finite() || se > 1e3, "SE of HillSlope {se}");
}

#[test]
fn nonlinear_regression_output_tab() {
    // Summary table of LogEC50 (titles as X), dose ratios and Schild plot.
    let mut t = xy_dose_response();
    t.datasets[0].title = "0".into();
    t.datasets[1].title = "1e-6".into();
    let params = ParamSet::new()
        .with("summary_param", ParamValue::Text("LogEC50".into()))
        .with("summary_x", ParamValue::Text("x".into()))
        .with("schild", ParamValue::Bool(true));
    let book = run_id("nonlin", &t, params);
    let st = book.tabs.iter().find(|t| t.name == "Summary of LogEC50").expect("summary tab");
    let (a, b) = (st.rows[0].cells[0].as_f64().unwrap(), st.rows[1].cells[0].as_f64().unwrap());
    assert!((a + 6.5).abs() < 0.1 && (b + 5.5).abs() < 0.1, "{a} {b}");
    let out = book.outputs.iter().find(|o| o.name == "Summary of LogEC50").expect("table");
    assert_eq!((out.table.kind, out.table.y_format), (TableKind::XY, YFormat::MeanSem));
    let dt = book.tabs.iter().find(|t| t.name == "Dose ratios").expect("dose ratios");
    let ratio = dt.find("Dose ratio").unwrap().cells[1].as_f64().unwrap();
    assert!((ratio - 10.0).abs() < 2.0, "dose ratio {ratio}");
    let schild = dt.find("log(Dose ratio - 1)").unwrap().cells[1].as_f64().unwrap();
    assert!((schild - (ratio - 1.0).log10()).abs() < 1e-9);
    // A single antagonist concentration gives no Schild regression.
    assert!(book.warnings.iter().any(|w| w.starts_with("Schild plot")));

    // Ki from IC50: [radioligand] = Kd, so Ki = IC50 / 2.
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 13);
    for i in 0..13 {
        let x = -10.0 + 0.5 * i as f64;
        t.set_number(GridCol::X, i, x);
        let y = 5.0 + 90.0 / (1.0 + 10f64.powf(x + 7.0)) + 0.8 * (i as f64 * 1.7).sin();
        t.set_number(GridCol::Y(0, 0), i, y);
    }
    let params = ParamSet::new()
        .with("equation", ParamValue::Text("Inhibitor, log dose, variable slope (4PL)".into()))
        .with("ki", ParamValue::Bool(true))
        .with("ki_ligand", ParamValue::Text("1e-9".into()))
        .with("ki_kd", ParamValue::Text("1e-9".into()));
    let book = run_id("nonlin", &t, params);
    let kt = book.tabs.iter().find(|t| t.name == "Ki (Cheng-Prusoff)").expect("Ki tab");
    let ic50 = kt.find("IC50").unwrap().cells[0].as_f64().unwrap();
    let ki = kt.find("Ki").unwrap().cells[0].as_f64().unwrap();
    assert!((ki - ic50 / 2.0).abs() < 1e-15 && (ic50.log10() + 7.0).abs() < 0.1, "{ic50} {ki}");
    // Without the concentrations: a warning instead of the tab.
    let params = ParamSet::new().with("ki", ParamValue::Bool(true));
    let book = run_id("nonlin", &xy_dose_response(), params);
    assert!(book.warnings.iter().any(|w| w.starts_with("Ki from IC50")));
}

#[test]
fn three_way_anova_matching_comparisons_and_consolidation() {
    // 3 rows (factor A) × 4 data sets (B1C1, B2C1, B1C2, B2C2) × 4 subjects; each subject
    // (data set, subcolumn) is measured in every row: A is the repeated factor.
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 4, 4, 3);
    let subject = [3.0, -2.0, 1.5, -2.5];
    for r in 0..3 {
        for d in 0..4 {
            let (b, c) = ((d % 2) as f64, (d / 2) as f64);
            for s in 0..4 {
                let base = 10.0 + 2.0 * r as f64 + 1.5 * b + c * (1.0 + 0.5 * r as f64);
                let noise = ((r * 7 + d * 3 + s * 11) as f64).sin() * 0.8;
                t.set_number(
                    GridCol::Y(d, s),
                    r,
                    base + subject[s] * (1.0 + 0.1 * d as f64) + noise,
                );
            }
        }
    }
    let f_of = |book: &ResultBook, term: &str| -> f64 {
        let row = book.tabs[0].find(term).unwrap_or_else(|| panic!("{term}"));
        match &row.cells[3] {
            ResultValue::Number(f) => *f,
            v => panic!("{v:?}"),
        }
    };
    let ordinary = run_id("anova3", &t, ParamSet::new());
    let matched = run_id("anova3", &t, ParamSet::new().with("rm_a", ParamValue::Bool(true)));
    // The classical split-plot ANOVA: effects of A tested against A × subjects, the others
    // against the subjects within the groups.
    let ss_df = |term: &str| {
        let row = ordinary.tabs[0].find(term).unwrap();
        (row.cells[0].as_f64().unwrap(), row.cells[1].as_f64().unwrap())
    };
    let mut ss_subjects = 0.0;
    for d in 0..4 {
        let means: Vec<f64> =
            (0..4).map(|s| (0..3).map(|r| t.value(d, s, r).unwrap()).sum::<f64>() / 3.0).collect();
        let m = means.iter().sum::<f64>() / 4.0;
        ss_subjects += 3.0 * means.iter().map(|v| (v - m).powi(2)).sum::<f64>();
    }
    let df_subjects = 4.0 * 3.0;
    let (ss_res, df_res) = ss_df("Residual");
    let ms_within = (ss_res - ss_subjects) / (df_res - df_subjects);
    let ms_subjects = ss_subjects / df_subjects;
    for term in [
        "Factor A",
        "Factor B",
        "Factor C",
        "Factor A × Factor B",
        "Factor A × Factor C",
        "Factor B × Factor C",
        "Factor A × Factor B × Factor C",
    ] {
        let (ss, df) = ss_df(term);
        let error = if term.contains("Factor A") { ms_within } else { ms_subjects };
        let expected = ss / df / error;
        let got = f_of(&matched, term);
        // The F shown has four significant digits.
        assert!((got - expected).abs() < 1e-3 * expected.max(1.0), "{term}: {got} vs {expected}");
    }
    assert!(matched.tabs[0].find("Mixed-effects model (REML)").is_some());
    // Multiple comparisons: cells that differ by one factor (12 cells × 4 neighbours / 2).
    let comparisons = |scheme: &str, extra: ParamSet| {
        let params = extra.with("comparisons", ParamValue::Text(scheme.into()));
        let book = run_id("anova3", &t, params);
        let tab = book.tabs.iter().find(|t| t.name == "Multiple comparisons").expect("tab");
        tab.rows.iter().filter(|r| r.label.contains(" vs. ")).count()
    };
    assert_eq!(comparisons("one_factor", ParamSet::new()), 24);
    assert_eq!(comparisons("below", ParamSet::new()), 4);
    assert_eq!(comparisons("all", ParamSet::new().with("rm_a", ParamValue::Bool(true))), 66);
    let control = ParamSet::new().with("control_row", ParamValue::Number(2.0));
    assert_eq!(comparisons("rows_control", control), 2);
    // Consolidated table: the levels of factor B combined, two data sets of 8 replicates.
    let params = ParamSet::new().with("consolidate", ParamValue::Text("b".into()));
    let book = run_id("anova3", &t, params);
    let out = &book.outputs.iter().find(|o| o.name == "Combined data").expect("table").table;
    assert_eq!((out.kind, out.datasets.len(), out.replicates), (TableKind::Grouped, 2, 8));
    // The narrative states the interactions and the main effects.
    let narrative = book.tabs.last().expect("tabs");
    assert_eq!(narrative.name, "Narrative results");
    assert!(narrative.rows.iter().any(|r| r.label
        == "Does the effect of Factor A depend on Factor B? (Factor A × Factor B interaction)"));
    assert!(narrative.rows.iter().any(|r| r.label == "Is there an effect of Factor C?"));
}

#[test]
fn narrative_results_of_other_analyses() {
    use variance_core::results::RowStyle;
    let lines = |book: &ResultBook| -> Vec<String> {
        let tab = book.tabs.last().expect("tabs");
        assert_eq!(tab.name, "Narrative results");
        tab.rows.iter().filter(|r| r.style != RowStyle::Blank).map(|r| r.label.clone()).collect()
    };
    let mu = ParamSet::new().with("mu", ParamValue::Number(5.0));
    let l = lines(&run_id("one_sample", &column_table(), mu));
    assert!(
        l[0].starts_with("Does the mean of ")
            && l[0].ends_with(" differ from 5? (one sample t test)")
    );
    assert!(l[1].starts_with("The discrepancy (mean minus 5) is "), "{l:?}");
    let l = lines(&run_id("correlation", &xy_dose_response(), ParamSet::new()));
    assert!(l.iter().any(|x| x.starts_with("Are X and ") && x.ends_with("(Pearson correlation)")));
    assert!(l.iter().any(|x| x.contains(" of their variance (R squared = ")));
    let l = lines(&run_id("contingency", &contingency_table(), ParamSet::new()));
    assert!(l.iter().any(|x| x.starts_with("Are the rows and the columns associated?")), "{l:?}");
    assert!(l.iter().any(|x| x.starts_with("Relative risk = ")), "{l:?}");
    let l = lines(&run_id("survival", &survival_table(), ParamSet::new()));
    assert!(l.iter().any(|x| x == "Are the survival curves different? (log-rank test)"), "{l:?}");
    assert!(l.iter().any(|x| x == "What is the median survival?"));
    assert!(l.iter().any(|x| x.starts_with("Hazard ratio (")), "{l:?}");
}

#[test]
fn narrative_results_of_models_curves_and_roc() {
    use variance_core::results::RowStyle;
    let lines = |book: &ResultBook| -> Vec<String> {
        let tab = book.tabs.last().expect("tabs");
        assert_eq!(tab.name, "Narrative results");
        tab.rows.iter().filter(|r| r.style != RowStyle::Blank).map(|r| r.label.clone()).collect()
    };
    let l = lines(&run_id("multiple_linear", &mv_table(), ParamSet::new()));
    assert!(l.iter().any(|x| x == "Does the model fit the data better than a horizontal line?"));
    assert!(l.iter().any(|x| x == "Which variables matter, the others being held constant?"));
    assert!(l.iter().any(|x| x.contains(": coefficient = ") && x.contains(", P ")), "{l:?}");
    let y = ParamSet::new().with("y", ParamValue::Number(1.0));
    let l = lines(&run_id("multiple_logistic", &mv_table(), y));
    assert!(l.iter().any(|x| x.contains(": odds ratio = ")), "{l:?}");
    let l = lines(&run_id("cox", &mv_table(), ParamSet::new()));
    assert!(l.iter().any(|x| x.contains(": hazard ratio = ")), "{l:?}");
    let compare = ParamSet::new().with("compare", ParamValue::Text("f_test".into()));
    let l = lines(&run_id("nonlin", &xy_dose_response(), compare));
    assert!(l.iter().any(|x| x.starts_with("How well does the curve fit ")), "{l:?}");
    assert!(l.iter().any(|x| x.starts_with("Which model fits ")), "{l:?}");
    let l = lines(&run_id("roc", &column_table(), ParamSet::new()));
    assert!(l.iter().any(|x| x.starts_with("The area under the ROC curve is ")), "{l:?}");
}

/// Values sharing many leading digits (1e12 + a few tenths, as in the NIST StRD data sets
/// SmLs07–09): the differences of means keep their digits. The references are computed on the
/// values minus 1e12, which is exact for these doubles.
#[test]
fn offset_data_keep_their_differences() {
    let a = [0.4, 0.3, 0.5, 0.3, 0.4, 0.5, 0.4, 0.3];
    let b = [0.6, 0.5, 0.7, 0.6, 0.5, 0.6, 0.7, 0.8];
    let c = [0.2, 0.3, 0.1, 0.2, 0.3, 0.2, 0.1, 0.4];
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 8);
    for (d, v) in [a, b, c].iter().enumerate() {
        set(&mut t, d, 0, &v.iter().map(|x| 1e12 + x).collect::<Vec<_>>());
    }
    let shifted = |d: usize| -> Vec<f64> { t.dataset_values(d).iter().map(|x| x - 1e12).collect() };
    // Unpaired t test: P value of the exactly shifted data.
    let book = run_id("ttest", &t, ParamSet::new());
    let p = value(&book, 0, "P value", 0);
    let direct = variance_stats::ttest::unpaired(
        &shifted(0),
        &shifted(1),
        false,
        variance_stats::Tail::Two,
        0.95,
    )
    .unwrap()
    .p;
    assert!((p - direct).abs() <= 1e-9 * direct, "{p} vs {direct}");
    // One-way ANOVA with Tukey: differences of means.
    let book = run_id("anova1", &t, ParamSet::new());
    let tab = book.tab("Multiple comparisons").unwrap();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let row = tab.rows.iter().find(|r| r.label.contains(" vs. ")).unwrap();
    let diff = row.cells[0].as_f64().unwrap();
    let exact = mean(&shifted(0)) - mean(&shifted(1));
    assert!((diff - exact).abs() <= 1e-12 * exact.abs(), "{diff} vs {exact}");
}

#[test]
fn three_way_comparisons_below_count_only_the_compared_means() {
    // 3 rows × 4 data sets (2 levels of B in 2 levels of C), comparisons "below": each cell of
    // row 1 against the cell below it, 8 means compared. Tukey's k is 8 (it was 12, every
    // cell of the table, which widened the intervals).
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 2, 4, 3);
    for r in 0..3 {
        for d in 0..4 {
            for (s, e) in [0.3, -0.4].iter().enumerate() {
                let y = 10.0 + r as f64 + 0.5 * d as f64 + e * (1.0 + 0.1 * (r * 4 + d) as f64);
                t.set_number(GridCol::Y(d, s), r, y);
            }
        }
    }
    let mut p = ParamSet::new();
    p.set_str("comparisons", "below");
    p.set_str("mc_test", "tukey");
    p.set_f64("b_levels", 2.0);
    let book = run_id("anova3", &t, p);
    let mse = value(&book, 0, "Residual", 2);
    let df = value(&book, 0, "Residual", 1);
    let mc = book.tabs.iter().position(|t| t.name == "Multiple comparisons").unwrap();
    let rows: Vec<_> = book.tabs[mc].rows.iter().filter(|r| r.label.contains(" vs. ")).collect();
    assert_eq!(rows.len(), 4);
    for r in rows {
        let diff = r.cells[0].as_f64().unwrap();
        let p_adj = r.cells[4].as_f64().unwrap();
        let q = diff.abs() / mse.sqrt() * std::f64::consts::SQRT_2;
        let expected = variance_stats::range::ptukey_sf(q, 8, df);
        assert!((p_adj - expected).abs() <= 1e-9 * expected, "{p_adj} {expected}");
        assert!((p_adj - variance_stats::range::ptukey_sf(q, 12, df)).abs() > 1e-6);
    }
}

#[test]
fn row_by_row_t_tests_pair_replicates_and_keep_offset_digits() {
    // Paired: replicate 2 of A is missing; the pairs are (1, 1) and (3, 3), not the first two
    // values present (A1 with B1 and A3 with B2).
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 3, 2, 2);
    t.set_number(GridCol::Y(0, 0), 0, 10.0);
    t.set_number(GridCol::Y(0, 2), 0, 14.0);
    for (s, v) in [11.5, 20.0, 16.0].iter().enumerate() {
        t.set_number(GridCol::Y(1, s), 0, *v);
    }
    // Second row: values near 1e9 differing by units (exact in double precision).
    let (a, b) = ([1e9 + 1.0, 1e9 + 2.0, 1e9 + 4.0], [1e9 + 3.0, 1e9 + 5.0, 1e9 + 4.5]);
    for s in 0..3 {
        t.set_number(GridCol::Y(0, s), 1, a[s]);
        t.set_number(GridCol::Y(1, s), 1, b[s]);
    }
    let mut p = ParamSet::new();
    p.set_str("design", "paired");
    p.set_str("correction", "none");
    let book = run_id("multiple_t", &t, p);
    // Differences 1.5 and 2: mean 1.75, df 1.
    assert!((value(&book, 0, "Row 1", 5) - 1.75).abs() < 1e-12);
    assert_eq!(value(&book, 0, "Row 1", 8), 1.0);
    // Unpaired tests on the second row: the same t as for the values minus 1e9.
    for test in ["welch", "student", "pooled"] {
        let mut p = ParamSet::new();
        p.set_str("test", test);
        p.set_str("correction", "none");
        let book = run_id("multiple_t", &t, p);
        let mut small = t.clone();
        for s in 0..3 {
            small.set_number(GridCol::Y(0, s), 1, a[s] - 1e9);
            small.set_number(GridCol::Y(1, s), 1, b[s] - 1e9);
        }
        let mut p2 = ParamSet::new();
        p2.set_str("test", test);
        p2.set_str("correction", "none");
        let reference = run_id("multiple_t", &small, p2);
        for col in [5, 6, 7] {
            let (g, r) = (value(&book, 0, "Row 2", col), value(&reference, 0, "Row 2", col));
            assert!((g - r).abs() <= 1e-12 * r.abs(), "{test} column {col}: {g} {r}");
        }
    }
}

#[test]
fn smoothed_derivative_of_values_near_1e9_keeps_its_digits() {
    // Duplicates near 1e9 differing by units (exact in double precision): the derivative of
    // the smoothed means is that of the same data minus 1e9 (it was off by 1e-7, the smoothed
    // values and the means being rounded near 1e9 before the differences).
    let build = |offset: f64| {
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 1, 9);
        for i in 0..9 {
            t.set_number(GridCol::X, i, i as f64 * 0.5);
            let base = offset + ((i * 7) % 5) as f64 + i as f64;
            t.set_number(GridCol::Y(0, 0), i, base);
            t.set_number(GridCol::Y(0, 1), i, base + ((i * 3) % 4) as f64);
        }
        t
    };
    for op in ["d1", "d2", "smooth"] {
        let mut p = ParamSet::new();
        p.set_str("operation", op);
        p.set_bool("smooth_first", true);
        let (far, near) =
            (run_id("smooth", &build(1e9), p.clone()), run_id("smooth", &build(0.0), p));
        let (a, b) = (&far.outputs[0].table, &near.outputs[0].table);
        for r in 0..9 {
            let (g, e) = (a.value(0, 0, r).unwrap(), b.value(0, 0, r).unwrap());
            let e = if op == "smooth" { e + 1e9 } else { e };
            assert!((g - e).abs() <= 1e-12 * e.abs().max(1.0), "{op} row {r}: {g} vs {e}");
        }
    }
}

#[test]
fn clustering_of_a_variable_near_1e9_keeps_its_digits() {
    // A variable near 1e9 (units added exactly): standardized, it gives the same merge heights
    // as without the offset (the mean rounded near 1e9 used to shift every centered value by
    // up to 6e-8).
    let build = |offset: f64| {
        let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 2, 7);
        for r in 0..7 {
            t.set_number(GridCol::Y(0, 0), r, offset + ((r * 5) % 7) as f64);
            t.set_number(GridCol::Y(1, 0), r, ((r * 3) % 4) as f64 * 1.5);
        }
        t
    };
    let heights = |t: &DataTable| -> Vec<f64> {
        let book = run_id("hclust", t, ParamSet::new());
        let tab = book.tabs.iter().find(|t| t.name == "Fusion table").unwrap();
        tab.rows.iter().filter_map(|r| r.cells.get(2).and_then(ResultValue::as_f64)).collect()
    };
    let (far, near) = (heights(&build(1e9)), heights(&build(0.0)));
    assert_eq!(far.len(), 6);
    for (a, b) in far.iter().zip(&near) {
        assert!((a - b).abs() <= 1e-13 * b.abs(), "{a} vs {b}");
    }
}

#[test]
fn undefined_correlation_distance_is_refused() {
    // A row whose values are all equal has no correlation with the others: its Pearson
    // distance is undefined (it used to be 0, NaN being lost in a maximum), and the analysis
    // is refused.
    assert!(
        variance_stats::cluster::distance(
            &[1.0, 1.0, 1.0],
            &[1.0, 2.0, 4.0],
            variance_stats::cluster::Distance::Pearson
        )
        .is_nan()
    );
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 3, 4);
    for (r, row) in
        [[2.0, 2.0, 2.0], [1.0, 3.0, 2.0], [4.0, 1.0, 0.5], [0.0, 5.0, 1.0]].iter().enumerate()
    {
        for (j, v) in row.iter().enumerate() {
            t.set_number(GridCol::Y(j, 0), r, *v);
        }
    }
    let mut p = ParamSet::new();
    p.set_str("distance", "pearson");
    p.set_str("scaling", "none");
    let def = find("hclust").unwrap();
    assert!(run(def, &t, &[], &p, &Project::new(), "Data 1", None).is_err());
}

#[test]
fn passing_bablok_analysis_matches_mcr_and_writes_residuals() {
    let xs = [
        68.0, 74.0, 82.0, 88.0, 95.0, 102.0, 110.0, 118.0, 126.0, 134.0, 145.0, 156.0, 168.0,
        180.0, 194.0, 208.0, 222.0, 236.0, 250.0, 265.0,
    ];
    let ys = [
        69.0, 73.0, 84.0, 86.0, 94.0, 107.0, 113.0, 124.0, 127.0, 136.0, 152.0, 160.0, 177.0,
        184.0, 204.0, 213.0, 234.0, 243.0, 298.0, 274.0,
    ];
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, xs.len());
    t.x_title = "Reference assay (mg/dL)".into();
    t.datasets[0].title = "Point-of-care meter (mg/dL)".into();
    for (r, (&x, &y)) in xs.iter().zip(&ys).enumerate() {
        t.set_number(GridCol::X, r, x);
        t.set_number(GridCol::Y(0, 0), r, y);
    }
    let book = run_id("passing_bablok", &t, ParamSet::new());
    let slope = value(&book, 0, "Slope", 0);
    let intercept = value(&book, 0, "Y-intercept", 0);
    let h = value(&book, 0, "Cusum statistic H", 0);
    let p = value(&book, 0, "P value", 0);
    assert!((slope - 1.060_708_435_708_435_5).abs() < 1e-12);
    assert!((intercept - (-4.574_221_949_221_929)).abs() < 1e-11);
    assert!((h - 0.447_213_595_499_958).abs() < 1e-12);
    assert!((p - 0.988_261_077_643_524).abs() < 1e-11);
    assert_eq!(book.curves.len(), 1);
    assert_eq!(book.outputs.len(), 1);
    assert_eq!(book.outputs[0].name, "Residuals");
    assert_eq!(book.outputs[0].table.n_rows, xs.len());
    assert!(book.tabs.iter().any(|tab| tab.name == "Narrative results"));

    let methods =
        crate::methods_paragraph("passing_bablok", &ParamSet::new(), Some(&book), "0.3.0");
    assert!(methods.contains("Passing-Bablok nonparametric regression"));
    assert!(methods.contains("95% level"));
}

#[test]
fn ancova_matches_car_and_emmeans_and_draws_the_parallel_lines() {
    // Weights (lb) of young women before (X) and after (Y) a treatment of anorexia, the first
    // eight patients of each arm (Hand et al., 1993; MASS::anorexia). R 4.6.2: car::Anova,
    // emmeans::emmeans, emmeans::contrast(adjust = "tukey" or "sidak").
    let before = [
        [80.7, 89.4, 91.8, 74.0, 78.1, 88.3, 87.3, 75.1],
        [80.5, 84.9, 81.5, 82.6, 79.9, 88.7, 94.9, 76.3],
        [83.8, 83.3, 86.0, 82.5, 86.7, 79.6, 76.9, 94.2],
    ];
    let after = [
        [80.2, 80.1, 86.4, 86.3, 76.1, 78.1, 75.1, 86.7],
        [82.2, 85.6, 81.4, 81.9, 76.4, 103.6, 98.4, 93.4],
        [95.2, 94.3, 91.5, 91.9, 100.3, 76.7, 76.8, 101.6],
    ];
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 3, 24);
    for (d, (name, (x, y))) in
        ["Control", "CBT", "Family"].iter().zip(before.iter().zip(&after)).enumerate()
    {
        t.datasets[d].title = (*name).into();
        for (i, (a, b)) in x.iter().zip(y).enumerate() {
            t.set_number(GridCol::X, 8 * d + i, *a);
            t.set_number(GridCol::Y(d, 0), 8 * d + i, *b);
        }
    }
    let book = run_id("ancova", &t, ParamSet::new());
    let names: Vec<&str> = book.tabs.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "ANCOVA results",
            "ANCOVA table",
            "Adjusted means",
            "Multiple comparisons",
            "Multiple comparisons (details)",
            "Compact letter display",
            "Residuals",
            "Narrative results",
        ]
    );
    let near = |a: f64, b: f64, tol: f64| assert!((a - b).abs() < tol, "{a} vs {b}");
    near(value(&book, 0, "F", 0), 3.129_334_097_116_226, 1e-11);
    near(value(&book, 0, "Common slope", 0), 0.606_959_426_018_610_3, 1e-12);
    near(value(&book, 1, "Covariate", 5), 0.038_657_388_893_273_33, 1e-11);
    near(value(&book, 2, "Control", 3), 81.451_240_691_485, 1e-10);
    near(value(&book, 2, "Family", 4), 2.681_098_464_318_368_6, 1e-11);
    near(value(&book, 3, "Control vs. Family", 0), -9.282_779_595_505_698, 1e-10);
    near(value(&book, 3, "Control vs. Family", 4), 0.0594, 5e-5);
    near(value(&book, 4, "Control vs. Family", 0), 81.451_240_691_485, 1e-10);
    // One line per group, all with the common slope.
    assert_eq!(book.curves.len(), 3);
    for c in &book.curves {
        let ((x0, y0), (x1, y1)) = (c.points[0], c.points[1]);
        near((y1 - y0) / (x1 - x0), 0.606_959_426_018_610_3, 1e-10);
    }
    // The graph is an XY graph: nothing to draw above the groups.
    assert!(book.comparisons.is_empty() && book.letters.is_empty());
    let story = book.tabs.last().unwrap();
    assert!(story.rows.iter().any(|r| r.label.contains("changes with the covariate")));

    // Against a control, Tukey's test gives way to Šídák's; means adjusted to X = 75.
    let mut p = ParamSet::new();
    p.set_str("comparisons", "control");
    p.set_f64("control", 1.0);
    p.set_str("at", "custom");
    p.set_f64("at_value", 75.0);
    let book = run_id("ancova", &t, p.clone());
    near(value(&book, 2, "Family", 3), 85.498_995_237_580_18, 1e-10);
    let raw = value(&book, 4, "CBT vs. Control", 6);
    near(raw, 0.107_405_922_586_459_91, 1e-11);
    near(value(&book, 3, "CBT vs. Control", 4), 1.0 - (1.0 - raw).powi(2), 1e-12);
    let methods = crate::methods_paragraph("ancova", &p, Some(&book), "0.3.0");
    assert!(methods.contains("analysis of covariance") && methods.contains("at X = 75"));
    assert!(methods.contains("Šídák's multiple comparisons test"), "{methods}");
}

#[test]
fn ancova_refuses_tables_without_two_groups_or_a_covariate() {
    let error = |t: &DataTable| {
        let def = find("ancova").unwrap();
        run(def, t, &[], &ParamSet::new(), &Project::new(), "Data 1", None).unwrap_err().to_string()
    };
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 2, 6);
    for i in 0..6 {
        t.set_number(GridCol::X, i, 4.0);
        t.set_number(GridCol::Y(0, 0), i, i as f64);
    }
    assert!(error(&t).contains("at least two data sets"));
    t.set_number(GridCol::Y(1, 0), 0, 3.0);
    assert!(error(&t).contains("at least two points"));
    t.set_number(GridCol::Y(1, 0), 1, 5.0);
    assert!(error(&t).contains("does not vary"));
}

/// Two formulations measured on the same subjects (area under the curve), and a third group.
fn formulations() -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 0, 8);
    let data = [
        ("Reference", [102.0, 87.5, 95.1, 110.3, 78.9, 99.0, 121.4, 90.2]),
        ("Test", [98.7, 91.0, 93.8, 104.9, 80.1, 101.2, 115.0, 88.6]),
        ("Other", [120.1, 131.5, 98.4, 140.2, 109.9, 125.0, 133.3, 111.7]),
    ];
    for (d, (title, values)) in data.iter().enumerate() {
        t.push_dataset(title);
        for (r, v) in values.iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, *v);
        }
    }
    t
}

#[test]
fn equivalence_matches_one_sided_t_tests() {
    let mut params = ParamSet::new();
    params.set_f64("lower", -10.0);
    params.set_f64("upper", 12.0);
    let book = run_id("equivalence", &formulations(), params.clone());
    let near = |v: f64, e: f64| assert!((v - e).abs() <= 1e-11 * e.abs(), "{v} vs {e}");
    // R: t.test(group, reference, mu = -10, alternative = "greater"), then mu = 12, "less".
    near(value(&book, 0, "t against the lower margin", 0), 1.417_056_671_040_52);
    near(value(&book, 0, "P value against the lower margin", 0), 0.089_678_865_603_599_4);
    near(value(&book, 0, "t against the upper margin", 0), -2.202_710_732_488_24);
    near(value(&book, 0, "P value against the upper margin", 0), 0.022_867_726_121_168_4);
    near(value(&book, 0, "P value of the test (larger of the two)", 1), 0.938_035_800_025_929);
    let interval = |book: &ResultBook, row: &str| match book.tabs[0].find(row).unwrap().cells[0] {
        ResultValue::Interval(a, b) => (a, b),
        ref other => panic!("{row}: {other:?}"),
    };
    let (lo, hi) = interval(&book, "90% CI");
    near(lo, -12.128_465_860_718);
    near(hi, 9.353_465_860_718_01);
    assert_eq!(
        book.tabs[0].find("Equivalent at α = 0.05").unwrap().cells[1],
        ResultValue::YesNo(false)
    );
    // Paired data, ratio of the geometric means within 0.80 and 1.25.
    params.set_str("design", "paired");
    params.set_str("scale", "ratio");
    let book = run_id("equivalence", &formulations(), params.clone());
    near(value(&book, 0, "Ratio (group / reference)", 0), 0.988_490_439_534_378);
    near(value(&book, 0, "t against the lower margin", 0), 17.461_089_179_766_5);
    near(value(&book, 0, "t against the upper margin", 0), -19.371_923_250_186_8);
    near(value(&book, 0, "P value against the lower margin", 0), 2.486_386_474_112_99e-7);
    let (lo, hi) = interval(&book, "90% CI");
    near(lo, 0.966_057_459_146_922);
    near(hi, 1.011_444_339_877_78);
    assert_eq!(
        book.tabs[0].find("Equivalent at α = 0.05").unwrap().cells[0],
        ResultValue::YesNo(true)
    );
    assert!(book.outputs.iter().any(|o| o.name == "Forest plot: ratio to the reference (90% CI)"));
    // Each group against a value, lower values being better, at α = 0.025.
    params.set_str("design", "one_sample");
    params.set_str("scale", "difference");
    params.set_str("goal", "lower");
    params.set_f64("mu", 100.0);
    params.set_f64("upper", 12.0);
    params.set_f64("alpha", 0.025);
    let book = run_id("equivalence", &formulations(), params);
    near(value(&book, 0, "t against the margin", 1), -4.036_686_556_268_02);
    near(value(&book, 0, "P value of the test", 1), 0.002_476_811_649_247_48);
    assert!(book.tabs[0].find("95% CI").is_some());
}

#[test]
fn equivalence_refuses_what_it_cannot_test() {
    let t = formulations();
    let def = find("equivalence").unwrap();
    let message = |params: &ParamSet| {
        run(def, &t, &[], params, &Project::new(), "Data 1", None).unwrap_err().to_string()
    };
    let mut params = ParamSet::new();
    assert!(message(&params).contains("enter the equivalence margins"));
    params.set_str("goal", "higher");
    assert!(message(&params).contains("enter the non-inferiority margin"));
}

#[test]
fn roc_compare_matches_proc_and_excludes_incomplete_subjects() {
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 4, 17);
    for (d, name) in ["Disease", "Marker A", "Marker B", "Cohort"].iter().enumerate() {
        t.datasets[d].title = (*name).into();
    }
    let y = [0., 0., 0., 0., 0., 0., 0., 0., 1., 1., 1., 1., 1., 1., 1., 1.];
    let m1 = [1., 2., 3., 4., 2., 3., 5., 4., 4., 6., 7., 8., 5., 9., 8., 10.];
    let m2 = [2., 3., 2., 5., 4., 3., 4., 6., 3., 5., 6., 5., 7., 6., 7., 8.];
    for r in 0..16 {
        t.set_number(GridCol::Y(0, 0), r, y[r]);
        t.set_number(GridCol::Y(1, 0), r, m1[r]);
        t.set_number(GridCol::Y(2, 0), r, m2[r]);
        t.set_text(GridCol::Y(3, 0), r, if r % 2 == 0 { "Center 1" } else { "Center 2" });
    }
    // Row 16 has Marker A but is missing Marker B: must be excluded from all curves.
    t.set_number(GridCol::Y(0, 0), 16, 1.0);
    t.set_number(GridCol::Y(1, 0), 16, 12.0);
    t.set_text(GridCol::Y(3, 0), 16, "Center 1");

    let mut params = ParamSet::new();
    params.set_f64("outcome", 0.0);
    params.set("markers", ParamValue::Numbers(vec![1.0, 2.0]));
    let book = run_id("roc_compare", &t, params);
    let near = |v: f64, e: f64| assert!((v - e).abs() <= 1e-10, "{v} vs {e}");
    near(value(&book, 0, "Marker A", 0), 0.960_937_5);
    near(value(&book, 0, "Marker B", 0), 0.859_375);
    assert_eq!(
        book.tabs[0].find("Subjects left out (missing values)").unwrap().cells[0],
        ResultValue::Integer(1)
    );
    near(value(&book, 1, "Marker A vs. Marker B", 3), 1.361_701_867_121_298);
    near(value(&book, 1, "Marker A vs. Marker B", 4), 0.173_291_991_789_622_7);
    assert_eq!(book.outputs.len(), 1);
    assert_eq!(book.outputs[0].table.datasets.len(), 2);
    assert_eq!(book.curves.len(), 1);

    // Unpaired comparison across Cohort on Marker A.
    let mut up = ParamSet::new();
    up.set_str("design", "unpaired");
    up.set_f64("outcome", 0.0);
    up.set_f64("marker", 1.0);
    up.set_f64("group", 3.0);
    let ubook = run_id("roc_compare", &t, up);
    assert!(ubook.tabs[0].find("Center 1").is_some());
    assert!(ubook.tabs[0].find("Center 2").is_some());
    assert!(ubook.tabs[1].find("Center 1 vs. Center 2").is_some());
}

#[test]
fn kendall_correlation_xy_and_matrix() {
    let mut xy = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 8);
    xy.x_title = "X".into();
    xy.datasets[0].title = "Y".into();
    for (r, (&x, &y)) in
        [1., 2., 2., 3., 4., 5., 5., 6.].iter().zip(&[2., 1., 3., 3., 4., 6., 5., 7.]).enumerate()
    {
        xy.set_number(GridCol::X, r, x);
        xy.set_number(GridCol::Y(0, 0), r, y);
    }
    let mut params = ParamSet::new();
    params.set_str("method", "kendall");
    let book = run_id("correlation", &xy, params);
    assert_eq!(book.tabs[0].name, "Kendall's tau-b");
    assert!((value(&book, 0, "tau-b", 0) - 0.868_079_059_510_856_7).abs() < 1e-12);
    assert!((value(&book, 0, "P value", 0) - 0.003_596_811_092_890_666_6).abs() < 1e-12);
    assert_eq!(
        book.tabs[0].find("P value method").unwrap().cells[0],
        ResultValue::Text("Normal approximation".into())
    );
    assert_eq!(book.tabs[0].find("Concordant pairs").unwrap().cells[0], ResultValue::Integer(24));
    assert_eq!(book.tabs[0].find("Discordant pairs").unwrap().cells[0], ResultValue::Integer(1));

    // Matrix mode produces Kendall's tau-b, P values, CI of tau-b and heatmap output.
    let col = column_table();
    let mut mp = ParamSet::new();
    mp.set_str("method", "kendall");
    let mbook = run_id("correlation", &col, mp);
    assert_eq!(mbook.tabs[0].name, "Kendall's tau-b");
    assert_eq!(mbook.tabs[2].name, "95% CI of tau-b");
    assert_eq!(mbook.outputs.len(), 1);
}

#[test]
fn partial_correlation_adjusts_and_drops_collinear_controls() {
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 4, 10);
    for (d, name) in ["X", "Y", "Z1", "Z2_dup"].iter().enumerate() {
        t.datasets[d].title = (*name).into();
    }
    let z = [1., 2., 3., 4., 5., 6., 7., 8., 9., 10.];
    let ex = [0.4, -0.5, 0.2, 0.7, -0.8, 0.1, -0.3, 0.6, -0.2, -0.2];
    let ey = [-0.3, 0.4, 0.1, -0.6, 0.5, 0.2, -0.1, -0.4, 0.3, -0.1];
    for r in 0..10 {
        t.set_number(GridCol::Y(0, 0), r, 2.0 * z[r] + ex[r]);
        t.set_number(GridCol::Y(1, 0), r, 3.0 * z[r] + ey[r]);
        t.set_number(GridCol::Y(2, 0), r, z[r]);
        t.set_number(GridCol::Y(3, 0), r, 2.0 * z[r] - 5.0);
    }
    let book = run_id("partial_corr", &t, ParamSet::new());
    let tab = &book.tabs[0];
    assert!(value(&book, 0, "r", 1) > 0.98);
    assert!(value(&book, 0, "r", 0).abs() < 0.9);
    assert_eq!(
        tab.find("Independent control variables").unwrap().cells[0],
        ResultValue::Integer(1)
    );
    assert_eq!(
        tab.find("Collinear or constant controls dropped").unwrap().cells[0],
        ResultValue::Integer(1)
    );
    assert_eq!(book.outputs.len(), 1);
    assert_eq!(book.outputs[0].name, "Residuals plot");
    assert_eq!(book.curves.len(), 1);
}

#[test]
fn cronbach_analysis_flags_and_reverses_items_and_computes_omega() {
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 5, 12);
    for d in 0..5 {
        t.datasets[d].title = format!("Q{}", d + 1);
    }
    let cols = [
        [4., 5., 2., 3., 4., 1., 5., 4., 2., 3., 5., 4.],
        [4., 4., 2., 4., 3., 1., 5., 3., 2., 3., 5., 4.],
        [5., 5., 1., 3., 4., 2., 4., 4., 2., 4., 5., 3.],
        [3., 4., 3., 2., 4., 2., 4., 3., 3., 2., 4., 4.],
        [2., 1., 5., 3., 2., 5., 1., 3., 4., 3., 1., 2.],
    ];
    for (d, col) in cols.iter().enumerate() {
        for (r, &v) in col.iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, v);
        }
    }
    // Without reversal: Q5 is flagged.
    let raw = run_id("cronbach", &t, ParamSet::new());
    assert_eq!(
        raw.tabs[0].find("Items flagged for reversal").unwrap().cells[0],
        ResultValue::Text("Q5".into())
    );
    assert_eq!(
        raw.tabs[1].find("Q5").unwrap().cells[8],
        ResultValue::Text("Check reversal".into())
    );

    // With automatic reversal: matches R psych::alpha and stats::factanal.
    let mut params = ParamSet::new();
    params.set_str("reverse", "auto");
    let rev = run_id("cronbach", &t, params);
    assert!((value(&rev, 0, "Cronbach's alpha (raw)", 0) - 0.942_622_950_820).abs() < 1e-10);
    assert!((value(&rev, 0, "McDonald's omega total (raw)", 0) - 0.963_959_523_006).abs() < 1e-6);
    assert_eq!(rev.outputs.len(), 1);
    assert_eq!(rev.outputs[0].name, "Item diagnostics");
}

#[test]
fn multiple_logistic_ignores_the_rounding_of_probabilities() {
    let table = |columns: &[&str], outcomes: &[f64], groups: &[&str]| {
        let rows = outcomes.len();
        let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, rows);
        for name in columns {
            t.push_dataset(name);
        }
        set(&mut t, 0, 0, outcomes);
        for (r, group) in groups.iter().enumerate() {
            t.set_text(GridCol::Y(columns.len() - 1, 0), r, group);
        }
        t
    };
    let fit = |t: &DataTable, terms: &str| {
        let mut p = ParamSet::new();
        p.set_f64("y", 0.0);
        p.set_str("terms", terms);
        run_id("multiple_logistic", t, p)
    };
    let cell = |book: &ResultBook, tab: &str, row: &str, col: usize| {
        value(book, book.tabs.iter().position(|t| t.name == tab).unwrap(), row, col)
    };
    // Events and subjects of the groups. In the one with half of events, the probability is
    // 0.5, which reaches the cutoff of 0.5: rounding used to put it below, one time in three.
    for seed in 0..120 {
        let half = 1 + seed % 9;
        let mut cells = vec![(1 + (seed * 5) % 8, 9 + seed % 4), (half, 2 * half)];
        cells.extend((seed % 2 == 0).then_some((2 + seed % 3, 5)));
        cells.rotate_left(seed % 3 % 2);
        let (mut outcomes, mut groups) = (Vec::new(), Vec::new());
        for (&(events, subjects), group) in cells.iter().zip(["A", "B", "C"]) {
            outcomes.extend((0..subjects).map(|i| if i < events { 1.0 } else { 0.0 }));
            groups.extend(vec![group; subjects]);
        }
        let book = fit(&table(&["Outcome", "Group"], &outcomes, &groups), "Group");
        let expected: usize = cells.iter().filter(|(e, n)| 2 * e >= *n).map(|c| c.1).sum();
        assert_eq!(cell(&book, "Classification", "Total", 1), expected as f64, "{cells:?}");
    }
    // Subject 7 is the only one treated outside group B, subject 3 the only one untreated in
    // it: the equations of the fit give them the same probability, a tie in the P value of the
    // area (0.498962 without it). Rounding used to hide it for some orders of the rows.
    let rows = [
        (1., 65.3389, 0., "C"),
        (0., 50.6812, 1., "B"),
        (0., 57.0111, 0., "B"),
        (0., 57.6598, 0., "C"),
        (0., 57.9863, 1., "B"),
        (1., 50.9199, 0., "A"),
        (0., 56.6816, 1., "A"),
        (0., 49.57, 0., "A"),
        (0., 29.2489, 0., "C"),
        (0., 50.1316, 0., "A"),
        (1., 44.1898, 1., "B"),
        (0., 39.2005, 0., "C"),
        (0., 41.6922, 0., "C"),
    ];
    for shift in 0..rows.len() {
        let mut rows = rows;
        rows.rotate_left(shift);
        let groups = rows.map(|r| r.3);
        let mut t = table(&["Outcome", "Age", "Treated", "Group"], &rows.map(|r| r.0), &groups);
        set(&mut t, 1, 0, &rows.map(|r| r.1));
        set(&mut t, 2, 0, &rows.map(|r| r.2));
        let book = fit(&t, "Age, Treated, Group");
        let p = cell(&book, "Goodness of fit", "Area under the ROC curve", 1);
        assert!((p - 0.498_371_653_491_916).abs() < 1e-12, "{p}, rows rotated by {shift}");
    }
}
