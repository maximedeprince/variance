//! Verifies that all 104 built-in library equations evaluate identically in Variance and in R
//! across multiple X points, and that the AST-to-R translator preserves explicit, implicit, and
//! differential equations.

use std::process::Command;
use variance_analysis::equations::{LIBRARY, eval_rule, rule_values};
use variance_expr::Equation;
use variance_validate::rbridge;

#[test]
fn all_104_library_equations_match_r_evaluation() {
    let Ok(rscript) = rbridge::rscript() else {
        eprintln!("Rscript not found: 104-equation R verification skipped");
        return;
    };
    let xs = [0.25, 0.75, 1.5, 3.0, 6.0];
    let rule_vals = rule_values(&[0.5, 1.5, 3.0, 6.0], &[1.0, 2.5, 4.0, 5.5]);
    let mut r_script = String::from("out <- character(0)\n");
    let mut expected: Vec<(String, Vec<f64>)> = Vec::with_capacity(LIBRARY.len());

    for (idx, lib) in LIBRARY.iter().enumerate() {
        let eq = Equation::parse(lib.source).unwrap_or_else(|e| panic!("{}: {e}", lib.name));
        let params: Vec<f64> = eq
            .parameters()
            .iter()
            .enumerate()
            .map(|(k, name)| {
                let raw = lib
                    .init
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name))
                    .and_then(|(_, r)| eval_rule(r, &rule_vals))
                    .unwrap_or(1.5 + 0.1 * k as f64);
                if raw.is_finite() { raw } else { 1.5 }
            })
            .collect();
        let ys: Vec<f64> = xs.iter().map(|&x| eq.eval(x, &params)).collect();
        expected.push((lib.name.to_string(), ys));

        let fn_name = format!("eq_{idx}");
        r_script.push_str(&eq.to_r_function(&fn_name));
        r_script.push('\n');
        let p_str: Vec<String> = params.iter().map(|v| format!("{v:.17}")).collect();
        let x_str: Vec<String> = xs.iter().map(|v| format!("{v:.17}")).collect();
        r_script.push_str(&format!(
            "vals <- suppressWarnings({fn_name}(c({}), c({})))\n\
             out <- c(out, paste(sprintf(\"%.17g\", vals), collapse = \"\\t\"))\n",
            x_str.join(", "),
            p_str.join(", ")
        ));
    }
    r_script.push_str("cat(paste(out, collapse = \"\\n\"), \"\\n\", sep = \"\")\n");

    let dir = std::env::temp_dir().join(format!("variance-eq104-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let script_path = dir.join("check_104.R");
    std::fs::write(&script_path, &r_script).unwrap();

    let output = Command::new(&rscript)
        .args(["--no-init-file", "--no-restore"])
        .arg(&script_path)
        .output()
        .expect("run Rscript");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(output.status.success(), "R failed:\n{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), LIBRARY.len(), "expected 104 output lines from R");

    let mut checked_finite = 0usize;
    for ((name, ys), line) in expected.iter().zip(lines) {
        let r_vals: Vec<f64> = line
            .split('\t')
            .map(|tok| match tok.trim() {
                "NA" | "NaN" => f64::NAN,
                "Inf" => f64::INFINITY,
                "-Inf" => f64::NEG_INFINITY,
                s => s.parse::<f64>().unwrap_or(f64::NAN),
            })
            .collect();
        assert_eq!(r_vals.len(), xs.len(), "{name}: wrong count");
        for (k, (&v, &r)) in ys.iter().zip(&r_vals).enumerate() {
            if !v.is_finite() && !r.is_finite() {
                continue;
            }
            assert!(
                v.is_finite() && r.is_finite(),
                "{name} at x={}: finiteness mismatch (Variance={v}, R={r})",
                xs[k]
            );
            checked_finite += 1;
            let tol = 1e-10 * v.abs().max(r.abs()) + 1e-12;
            assert!(
                (v - r).abs() <= tol,
                "{name} at x={}: Variance={v} vs R={r} (diff={})",
                xs[k],
                (v - r).abs()
            );
        }
    }
    assert!(checked_finite >= 450, "only {checked_finite} finite evaluations checked");
    eprintln!(
        "All {} built-in library equations verified against R ({checked_finite} finite evaluations, 0 discrepancies)",
        LIBRARY.len()
    );
}
