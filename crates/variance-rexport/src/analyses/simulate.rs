//! Simulation analyses: random XY data (`sim_xy`), random groups (`sim_column`),
//! random 2×2 contingency table (`sim_contingency`), and Monte Carlo simulation (`monte_carlo`).

use super::{CH_SIMULATE, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names, wide};
use crate::rcode::{rnum, rnum_vec, rstr};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_core::results::{ResultValue, RowStyle};
use variance_core::table::DataTable;
use variance_expr::Equation;

/// R helpers computing type-6 quantiles and theoretical distribution moments.
const R_SIM_HELPERS: &str = r#"q_type6 <- function(x, p) as.numeric(stats::quantile(x, probs = p, type = 6, names = FALSE))
sim_dist_targets <- function(err, mu, sd_p, df_p, n) {
  if (err == "cauchy") {
    return(list(med = mu, iqr = 2 * sd_p,
                tol_med = 6 * (pi * sd_p / 2) / sqrt(n),
                tol_iqr = 6 * (3.5 * sd_p) / sqrt(n)))
  }
  if (err == "gaussian") {
    return(list(mean = mu, sd = sd_p, tol_mean = 6 * sd_p / sqrt(n), tol_sd = 6 * sd_p / sqrt(2 * n)))
  }
  if (err == "relative") {
    s <- abs(mu) * sd_p / 100
    return(list(mean = mu, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s / sqrt(2 * n)))
  }
  if (err == "double") {
    s <- sqrt(5.95 * sd_p^2); kurt <- 3 * (0.95 + 500) / (5.95^2)
    return(list(mean = mu, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s * sqrt(kurt / (4 * n))))
  }
  if (err == "poisson") {
    lam <- max(mu, 0); s <- sqrt(lam); kurt <- 3 + if (lam > 0) 1 / lam else 0
    return(list(mean = lam, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s * sqrt(kurt / (4 * n))))
  }
  if (err == "t") {
    s <- sd_p * sqrt(df_p / (df_p - 2))
    kurt <- if (df_p > 4) 3 + 6 / (df_p - 4) else 30
    return(list(mean = mu, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s * sqrt(kurt / (4 * n))))
  }
  list(mean = mu, sd = 0, tol_mean = 0, tol_sd = 0)
}"#;

/// Computes type-6 quantile of a sorted slice (matching `variance_stats::descriptive::percentile`).
fn quantile_type6(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    if n == 1 {
        return sorted[0];
    }
    let h = (n as f64 + 1.0) * p;
    if h <= 1.0 {
        return sorted[0];
    }
    if h >= n as f64 {
        return sorted[n - 1];
    }
    let lo = h.floor();
    let i = lo as usize - 1;
    sorted[i] + (h - lo) * (sorted[i + 1] - sorted[i])
}

/// Computes empirical mean, SD, median, and IQR (type-6 quartiles) of `vals`.
fn empirical_moments(vals: &[f64]) -> (f64, f64, f64, f64) {
    let n = vals.len();
    if n == 0 {
        return (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    }
    let mean = vals.iter().sum::<f64>() / n as f64;
    let sd = if n > 1 {
        (vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
    } else {
        f64::NAN
    };
    let mut s = vals.to_vec();
    s.sort_by(f64::total_cmp);
    (mean, sd, quantile_type6(&s, 0.5), quantile_type6(&s, 0.75) - quantile_type6(&s, 0.25))
}

/// Computes theoretical `6 * SE` tolerances matching `sim_dist_targets` in R.
fn dist_tolerances(err: &str, mu: f64, sd_p: f64, df_p: f64, n: f64) -> (f64, f64) {
    match err {
        "cauchy" => {
            (6.0 * (std::f64::consts::PI * sd_p / 2.0) / n.sqrt(), 6.0 * (3.5 * sd_p) / n.sqrt())
        }
        "gaussian" => (6.0 * sd_p / n.sqrt(), 6.0 * sd_p / (2.0 * n).sqrt()),
        "relative" => {
            let s = mu.abs() * sd_p / 100.0;
            (6.0 * s / n.sqrt(), 6.0 * s / (2.0 * n).sqrt())
        }
        "double" => {
            let s = (5.95 * sd_p * sd_p).sqrt();
            let kurt = 3.0 * (0.95 + 500.0) / (5.95 * 5.95);
            (6.0 * s / n.sqrt(), 6.0 * s * (kurt / (4.0 * n)).sqrt())
        }
        "poisson" => {
            let lam = mu.max(0.0);
            let s = lam.sqrt();
            let kurt = 3.0 + if lam > 0.0 { 1.0 / lam } else { 0.0 };
            (6.0 * s / n.sqrt(), 6.0 * s * (kurt / (4.0 * n)).sqrt())
        }
        "t" => {
            let s = sd_p * (df_p / (df_p - 2.0)).sqrt();
            let kurt = if df_p > 4.0 { 3.0 + 6.0 / (df_p - 4.0) } else { 30.0 };
            (6.0 * s / n.sqrt(), 6.0 * s * (kurt / (4.0 * n)).sqrt())
        }
        _ => (0.0, 0.0),
    }
}

/// Exports a simulated XY output table in long format (`Row, X, Dataset, Replicate, Y`).
fn sim_xy_long_csv(out: &DataTable, decimal_comma: bool) -> String {
    let mut csv = Csv::new(decimal_comma);
    csv.header(&["Row".into(), "X".into(), "Dataset".into(), "Replicate".into(), "Y".into()]);
    let nr = out.used_rows();
    for r in 0..nr {
        let x = out.x_value(r);
        for (d, ds) in out.datasets.iter().enumerate() {
            for (s, col) in ds.subcolumns.iter().enumerate() {
                let y = col.get(r).and_then(variance_core::Cell::num);
                if y.is_some() {
                    csv.line(&[
                        Field::Num(Some((r + 1) as f64)),
                        Field::Num(x),
                        Field::Num(Some((d + 1) as f64)),
                        Field::Num(Some((s + 1) as f64)),
                        Field::Num(y),
                    ]);
                }
            }
        }
    }
    csv.finish()
}

/// Parses parameter values for `sim_xy` identically to `variance-analysis::simulate`.
fn sim_xy_param_values(ctx: &Ctx<'_>, names: &[String]) -> Vec<f64> {
    let text = ctx.s("values", "");
    names
        .iter()
        .map(|n| {
            text.lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, _)| k.trim().eq_ignore_ascii_case(n))
                .and_then(|(_, v)| variance_expr::eval_constant(v).ok())
                .unwrap_or(1.0)
        })
        .collect()
}

/// Appends comparison checks for `sim_xy` (exact deterministic cells or moment checks).
#[allow(clippy::too_many_arguments)]
fn emit_sim_xy_checks(
    s: &mut Script,
    t: &DataTable,
    eq: &Equation,
    xs: &[f64],
    p_vals: &[f64],
    err: &str,
    sd_p: f64,
    df_p: f64,
    outliers: f64,
    reps: usize,
) {
    let nr = t.used_rows();
    let step = (nr / 15).max(1);
    s.check("Number of X rows", "results$nrows", Expected::Value(nr as f64));
    if err == "none" && outliers == 0.0 {
        for r in (0..nr).step_by(step) {
            if let Some(x) = t.x_value(r) {
                s.check(
                    format!("X (row {})", r + 1),
                    format!("results[['x.{r}']]"),
                    Expected::Value(x),
                );
            }
            for (d, ds) in t.datasets.iter().enumerate() {
                for (rep, col) in ds.subcolumns.iter().enumerate() {
                    if let Some(y) = col.get(r).and_then(variance_core::Cell::num) {
                        s.check(
                            format!("Y set {} rep {} (row {})", d + 1, rep + 1, r + 1),
                            format!("results[['y.{d}.{rep}.{r}']]"),
                            Expected::Value(y),
                        );
                    }
                }
            }
        }
        return;
    }
    let check_theory = outliers == 0.0 && reps >= 30 && (err != "t" || df_p > 2.0);
    let src = if check_theory { "theory" } else { "results" };
    for r in (0..nr).step_by(step) {
        if let Some(x) = t.x_value(r) {
            s.check(
                format!("X (row {})", r + 1),
                format!("results[['x.{r}']]"),
                Expected::Value(x),
            );
        }
        let vals: Vec<f64> = t
            .datasets
            .first()
            .map(|ds| {
                ds.subcolumns
                    .iter()
                    .filter_map(|c| c.get(r).and_then(variance_core::Cell::num))
                    .collect()
            })
            .unwrap_or_default();
        s.check(
            format!("Row {} replicate count", r + 1),
            format!("results[['row_n.{r}']]"),
            Expected::Value(vals.len() as f64),
        );
        let (mean, sd, med, iqr) = empirical_moments(&vals);
        let mu_true = xs.get(r).map_or(0.0, |&x| eq.eval(x, p_vals));
        let (tol_loc, tol_sc) = dist_tolerances(err, mu_true, sd_p, df_p, vals.len().max(1) as f64);
        let (lt, st) = if check_theory { (tol_loc, tol_sc) } else { (0.0, 0.0) };
        if err == "cauchy" {
            s.check_tol(
                format!("Row {} median", r + 1),
                format!("{src}[['row_med.{r}']]"),
                Expected::Value(med),
                1e-6,
                lt,
            );
            s.check_tol(
                format!("Row {} IQR", r + 1),
                format!("{src}[['row_iqr.{r}']]"),
                Expected::Value(iqr),
                1e-6,
                st,
            );
        } else {
            s.check_tol(
                format!("Row {} mean", r + 1),
                format!("{src}[['row_mean.{r}']]"),
                Expected::Value(mean),
                1e-6,
                lt,
            );
            s.check_tol(
                format!("Row {} SD", r + 1),
                format!("{src}[['row_sd.{r}']]"),
                Expected::Value(sd),
                1e-6,
                st,
            );
        }
    }
}

/// Exports a `sim_xy` (Random XY Data) results sheet to CSV and R.
pub fn export_sim_xy(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let out = ctx
        .book
        .book
        .outputs
        .first()
        .ok_or_else(|| RExportError::Data("No simulated XY output table found.".into()))?;
    let (eq, _name) = variance_analysis::resolve_equation(ctx.input, "equation", "custom_equation")
        .map_err(|e| RExportError::Data(e.to_string()))?;
    let p_names = eq.parameters().to_vec();
    let p_vals = sim_xy_param_values(ctx, &p_names);
    let err = ctx.s("error", "gaussian");
    let (sd_p, df_p, outliers) =
        (ctx.params.f64("sd", 1.0), ctx.params.f64("df", 3.0), ctx.params.f64("outliers", 0.0));
    let (n_sets, reps) =
        (ctx.params.usize("datasets", 1).max(1), ctx.params.usize("replicates", 1).max(1));
    let xs: Vec<f64> = if ctx.s("x_source", "generate") == "table" && ctx.table().kind.has_x() {
        (0..ctx.table().n_rows).filter_map(|r| ctx.table().x_value(r)).collect()
    } else {
        let (a, st, n) = (
            ctx.params.f64("x_start", 0.0),
            ctx.params.f64("x_step", 1.0),
            ctx.params.usize("x_count", 10).max(1),
        );
        (0..n).map(|i| a + st * i as f64).collect()
    };
    let data = sim_xy_long_csv(&out.table, ctx.opts.decimal_comma);
    let det = err == "none" && outliers == 0.0;

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Données XY simulées par Variance (format long : ligne, X, jeu de données, réplicat, Y).",
            "Simulated XY data generated by Variance (long format: row, X, dataset, replicate, Y).",
        ),
    );
    s.section("Simulation de données XY", "XY data simulation");
    s.note(
        "Équation théorique, grille des valeurs de X et vérification des valeurs simulées \
         (exacte sans bruit, ou moments empiriques face aux paramètres théoriques avec bruit).",
        "Theoretical equation, X grid, and verification of the simulated data (exact when \
         noise-free, or empirical moments compared with theoretical distribution parameters \
         under random error).",
    );
    s.code(&eq.to_r_function("model_fn"));
    s.code(R_SIM_HELPERS);
    s.code(&format!(
        r#"xs <- {xs}; p_true <- {p_vals}; ys_true <- model_fn(xs, p_true)
err <- {err}; sd_p <- {sd_p}; df_p <- {df_p}; n_sets <- {n_sets}L; reps <- {reps}L
results <- list(nrows = length(xs)); theory <- list()
for (i in seq_along(xs)) {{
  idx <- i - 1L; results[[sprintf("x.%d", idx)]] <- xs[i]
  if ({det}) {{
    for (d in seq_len(n_sets)) for (r in seq_len(reps)) results[[sprintf("y.%d.%d.%d", d - 1L, r - 1L, idx)]] <- ys_true[i]
  }} else {{
    vals <- data$Y[data$Row == i & data$Dataset == 1L]; vals <- vals[is.finite(vals)]
    results[[sprintf("row_n.%d", idx)]] <- length(vals)
    tg <- sim_dist_targets(err, ys_true[i], sd_p, df_p, max(length(vals), 1L))
    if (err == "cauchy") {{
      results[[sprintf("row_med.%d", idx)]] <- q_type6(vals, 0.5)
      results[[sprintf("row_iqr.%d", idx)]] <- q_type6(vals, 0.75) - q_type6(vals, 0.25)
      theory[[sprintf("row_med.%d", idx)]] <- tg$med; theory[[sprintf("row_iqr.%d", idx)]] <- tg$iqr
    }} else {{
      results[[sprintf("row_mean.%d", idx)]] <- mean(vals)
      results[[sprintf("row_sd.%d", idx)]] <- if (length(vals) > 1L) stats::sd(vals) else NaN
      theory[[sprintf("row_mean.%d", idx)]] <- tg$mean; theory[[sprintf("row_sd.%d", idx)]] <- tg$sd
    }}
  }}
}}"#,
        xs = rnum_vec(&xs),
        p_vals = rnum_vec(&p_vals),
        err = rstr(&err),
        sd_p = rnum(sd_p),
        df_p = rnum(df_p),
        det = if det { "TRUE" } else { "FALSE" },
    ));
    emit_sim_xy_checks(&mut s, &out.table, &eq, &xs, &p_vals, &err, sd_p, df_p, outliers, reps);
    Ok(ctx.finish(
        s,
        ctx.tr("Simulation de données XY", "XY data simulation").to_string(),
        CH_SIMULATE,
        data,
    ))
}

/// Parses group means identically to `variance-analysis::simulate::run_column`.
fn parse_means(text: &str) -> Vec<f64> {
    let means: Vec<f64> = if text.contains(';') {
        text.split([';', ' ', '\t'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| variance_core::table::parse_number(&s.replace(',', ".")))
            .collect()
    } else {
        text.split([',', ' ', '\t'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(variance_core::table::parse_number)
            .collect()
    };
    if means.is_empty() { vec![10.0] } else { means }
}

/// Appends comparison checks for `sim_column`.
#[allow(clippy::too_many_arguments)]
fn emit_sim_column_checks(
    s: &mut Script,
    t: &DataTable,
    names: &[String],
    means: &[f64],
    err: &str,
    sd_p: f64,
    df_p: f64,
    outliers: f64,
    n: usize,
) {
    if err == "none" && outliers == 0.0 {
        let nr = t.used_rows();
        s.check("Number of rows", "results$nrows", Expected::Value(nr as f64));
        let step = (nr / 15).max(1);
        for (d, name) in names.iter().enumerate() {
            for r in (0..nr).step_by(step) {
                if let Some(v) = t.value(d, 0, r) {
                    s.check(
                        format!("{name} (row {})", r + 1),
                        format!("results[['y.{d}.0.{r}']]"),
                        Expected::Value(v),
                    );
                }
            }
        }
        return;
    }
    let check_theory = outliers == 0.0 && n >= 30 && (err != "t" || df_p > 2.0);
    let src = if check_theory { "theory" } else { "results" };
    s.check("Number of groups", "results$ndatasets", Expected::Value(t.datasets.len() as f64));
    for (d, (ds, name)) in t.datasets.iter().zip(names).enumerate() {
        let vals: Vec<f64> =
            ds.subcolumns.iter().flatten().filter_map(variance_core::Cell::num).collect();
        s.check(
            format!("{name}: N"),
            format!("results[['n.{d}']]"),
            Expected::Value(vals.len() as f64),
        );
        let (mean, sd, med, iqr) = empirical_moments(&vals);
        let mu = means[d % means.len()];
        let (tol_loc, tol_sc) = dist_tolerances(err, mu, sd_p, df_p, vals.len().max(1) as f64);
        let (lt, st) = if check_theory { (tol_loc, tol_sc) } else { (0.0, 0.0) };
        if err == "cauchy" {
            s.check_tol(
                format!("{name}: median"),
                format!("{src}[['med.{d}']]"),
                Expected::Value(med),
                1e-6,
                lt,
            );
            s.check_tol(
                format!("{name}: IQR"),
                format!("{src}[['iqr.{d}']]"),
                Expected::Value(iqr),
                1e-6,
                st,
            );
        } else {
            s.check_tol(
                format!("{name}: mean"),
                format!("{src}[['mean.{d}']]"),
                Expected::Value(mean),
                1e-6,
                lt,
            );
            s.check_tol(
                format!("{name}: SD"),
                format!("{src}[['sd.{d}']]"),
                Expected::Value(sd),
                1e-6,
                st,
            );
        }
    }
}

/// Exports a `sim_column` (Random Groups) results sheet to CSV and R.
pub fn export_sim_column(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let out = ctx
        .book
        .book
        .outputs
        .first()
        .ok_or_else(|| RExportError::Data("No simulated column output table found.".into()))?;
    let t = &out.table;
    let (k, n) = (ctx.params.usize("datasets", 3).max(1), ctx.params.usize("n", 10).max(1));
    let means = parse_means(&ctx.s("means", "10"));
    let err = ctx.s("error", "gaussian");
    let (sd_p, df_p, outliers) =
        (ctx.params.f64("sd", 1.0), ctx.params.f64("df", 3.0), ctx.params.f64("outliers", 0.0));
    let det = err == "none" && outliers == 0.0;
    let names = unique_names(&t.datasets.iter().map(|d| d.title.clone()).collect::<Vec<_>>());
    let cols: Vec<Vec<Option<f64>>> = (0..t.datasets.len())
        .map(|d| (0..t.used_rows()).map(|r| t.value(d, 0, r)).collect())
        .collect();
    let data = wide(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Groupes simulés par Variance (une colonne par groupe).",
            "Simulated groups generated by Variance (one column per group).",
        ),
    );
    s.section("Simulation de groupes", "Group data simulation");
    s.code(R_SIM_HELPERS);
    s.code(&format!(
        r#"k <- {k}L; n_val <- {n}L; means <- {means}; err <- {err}; sd_p <- {sd_p}; df_p <- {df_p}
results <- list(); theory <- list()
if ({det}) {{
  results$nrows <- n_val
  for (d in seq_len(k)) {{
    mu <- means[((d - 1L) %% length(means)) + 1L]
    for (r in seq_len(n_val)) results[[sprintf("y.%d.0.%d", d - 1L, r - 1L)]] <- mu
  }}
}} else {{
  results$ndatasets <- ncol(data)
  for (d in seq_len(ncol(data))) {{
    idx <- d - 1L; mu <- means[((d - 1L) %% length(means)) + 1L]
    vals <- data[[d]]; vals <- vals[is.finite(vals)]
    results[[sprintf("n.%d", idx)]] <- length(vals)
    tg <- sim_dist_targets(err, mu, sd_p, df_p, max(length(vals), 1L))
    if (err == "cauchy") {{
      results[[sprintf("med.%d", idx)]] <- q_type6(vals, 0.5)
      results[[sprintf("iqr.%d", idx)]] <- q_type6(vals, 0.75) - q_type6(vals, 0.25)
      theory[[sprintf("med.%d", idx)]] <- tg$med; theory[[sprintf("iqr.%d", idx)]] <- tg$iqr
    }} else {{
      results[[sprintf("mean.%d", idx)]] <- mean(vals)
      results[[sprintf("sd.%d", idx)]] <- if (length(vals) > 1L) stats::sd(vals) else NaN
      theory[[sprintf("mean.%d", idx)]] <- tg$mean; theory[[sprintf("sd.%d", idx)]] <- tg$sd
    }}
  }}
}}"#,
        means = rnum_vec(&means),
        err = rstr(&err),
        sd_p = rnum(sd_p),
        df_p = rnum(df_p),
        det = if det { "TRUE" } else { "FALSE" },
    ));
    emit_sim_column_checks(&mut s, t, &names, &means, &err, sd_p, df_p, outliers, n);
    Ok(ctx.finish(
        s,
        ctx.tr("Simulation de groupes", "Group data simulation").to_string(),
        CH_SIMULATE,
        data,
    ))
}

/// Appends comparison checks for `sim_contingency`.
#[allow(clippy::too_many_arguments)]
fn emit_sim_contingency_checks(
    s: &mut Script,
    design: &str,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    n1: f64,
    n2: f64,
    p1: f64,
    p2: f64,
    pr1: f64,
) {
    let (row1, row2, col1, col2) = (a + b, c + d, a + c, b + d);
    let total = n1 + n2;
    let check_theory = n1 >= 30.0 && n2 >= 30.0;
    s.check("Total subjects", "theory$total", Expected::Value(row1 + row2));
    match design {
        "case_control" => {
            s.check("Column 1 total", "theory$n1", Expected::Value(col1));
            s.check("Column 2 total", "theory$n2", Expected::Value(col2));
            let t1 = if check_theory { 6.0 * (p1 * (1.0 - p1) / n1).sqrt() } else { 0.0 };
            let t2 = if check_theory { 6.0 * (p2 * (1.0 - p2) / n2).sqrt() } else { 0.0 };
            let (e1, e2) = if check_theory {
                ("theory$p1", "theory$p2")
            } else {
                ("results$p1_hat", "results$p2_hat")
            };
            s.check_tol("Column 1 proportion", e1, Expected::Value(a / col1), 1e-6, t1);
            s.check_tol("Column 2 proportion", e2, Expected::Value(b / col2), 1e-6, t2);
        }
        "cross_sectional" => {
            let tr = if check_theory { 6.0 * (pr1 * (1.0 - pr1) / total).sqrt() } else { 0.0 };
            let t1 = if check_theory {
                6.0 * (p1 * (1.0 - p1) / (total * pr1).max(1.0)).sqrt()
            } else {
                0.0
            };
            let t2 = if check_theory {
                6.0 * (p2 * (1.0 - p2) / (total * (1.0 - pr1)).max(1.0)).sqrt()
            } else {
                0.0
            };
            let (er, e1, e2) = if check_theory {
                ("theory$pr1", "theory$p1", "theory$p2")
            } else {
                ("results$p_row1_hat", "results$p1_hat", "results$p2_hat")
            };
            s.check_tol("Row 1 proportion", er, Expected::Value(row1 / (row1 + row2)), 1e-6, tr);
            s.check_tol("Row 1 outcome proportion", e1, Expected::Value(a / row1), 1e-6, t1);
            s.check_tol("Row 2 outcome proportion", e2, Expected::Value(c / row2), 1e-6, t2);
        }
        _ => {
            s.check("Row 1 total", "theory$n1", Expected::Value(row1));
            s.check("Row 2 total", "theory$n2", Expected::Value(row2));
            let t1 = if check_theory { 6.0 * (p1 * (1.0 - p1) / n1).sqrt() } else { 0.0 };
            let t2 = if check_theory { 6.0 * (p2 * (1.0 - p2) / n2).sqrt() } else { 0.0 };
            let (e1, e2) = if check_theory {
                ("theory$p1", "theory$p2")
            } else {
                ("results$p1_hat", "results$p2_hat")
            };
            s.check_tol("Row 1 proportion", e1, Expected::Value(a / row1), 1e-6, t1);
            s.check_tol("Row 2 proportion", e2, Expected::Value(c / row2), 1e-6, t2);
        }
    }
}

/// Exports a `sim_contingency` (Random 2×2 Table) results sheet to CSV and R.
pub fn export_sim_contingency(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let out =
        ctx.book.book.outputs.first().ok_or_else(|| {
            RExportError::Data("No simulated contingency output table found.".into())
        })?;
    let t = &out.table;
    let (a, b) = (t.value(0, 0, 0).unwrap_or(f64::NAN), t.value(1, 0, 0).unwrap_or(f64::NAN));
    let (c, d) = (t.value(0, 0, 1).unwrap_or(f64::NAN), t.value(1, 0, 1).unwrap_or(f64::NAN));
    let design = ctx.s("design", "prospective");
    let (n1, n2) = (ctx.params.f64("n1", 100.0), ctx.params.f64("n2", 100.0));
    let (p1, p2, pr1) =
        (ctx.params.f64("p1", 0.3), ctx.params.f64("p2", 0.15), ctx.params.f64("p_row1", 0.5));
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), t.datasets[0].title.clone(), t.datasets[1].title.clone()]);
    csv.line(&[Field::Text(&t.row_label(0)), Field::Num(Some(a)), Field::Num(Some(b))]);
    csv.line(&[Field::Text(&t.row_label(1)), Field::Num(Some(c)), Field::Num(Some(d))]);
    let data = csv.finish();

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        true,
        (
            "Table 2×2 simulée par Variance.",
            "Simulated 2×2 contingency table generated by Variance.",
        ),
    );
    s.section("Simulation d'une table 2×2", "2×2 contingency table simulation");
    s.note(
        "Vérification des marges fixes du plan d'étude et de la cohérence des proportions \
         observées avec les probabilités binomiales configurées (marge 6 × SE).",
        "Checks the fixed study-design margins and verifies that the observed proportions are \
         consistent with the configured binomial probabilities (within 6 × SE).",
    );
    s.code(&format!(
        r#"M <- as.matrix(data)
a <- M[1L, 1L]; b <- M[1L, 2L]; cc <- M[2L, 1L]; dd <- M[2L, 2L]
row1 <- a + b; row2 <- cc + dd; col1 <- a + cc; col2 <- b + dd; tot <- row1 + row2
design <- {design}; n1 <- {n1}; n2 <- {n2}; p1 <- {p1}; p2 <- {p2}; pr1 <- {pr1}
results <- list(total = tot)
theory <- list(total = n1 + n2, n1 = n1, n2 = n2, p1 = p1, p2 = p2, pr1 = pr1)
if (design == "case_control") {{
  results$col1 <- col1; results$col2 <- col2; results$p1_hat <- a / col1; results$p2_hat <- b / col2
}} else if (design == "cross_sectional") {{
  results$p_row1_hat <- row1 / tot; results$p1_hat <- a / row1; results$p2_hat <- cc / row2
}} else {{
  results$row1 <- row1; results$row2 <- row2; results$p1_hat <- a / row1; results$p2_hat <- cc / row2
}}"#,
        design = rstr(&design),
        n1 = rnum(n1),
        n2 = rnum(n2),
        p1 = rnum(p1),
        p2 = rnum(p2),
        pr1 = rnum(pr1),
    ));
    emit_sim_contingency_checks(&mut s, &design, a, b, c, d, n1, n2, p1, p2, pr1);
    Ok(ctx.finish(
        s,
        ctx.tr("Simulation d'une table 2×2", "2×2 contingency table simulation").to_string(),
        CH_SIMULATE,
        data,
    ))
}

/// Checks if a column of `Tabulated values` matches the criterion metric (same count and hits).
fn find_criterion_column(
    t: &DataTable,
    col_names: &[String],
    hit_label: &str,
    cond: &str,
    thresh: f64,
    expected_eval: usize,
    expected_hits: usize,
) -> Option<String> {
    let want = hit_label.trim().to_ascii_lowercase();
    if want.is_empty() {
        return None;
    }
    for (d, name) in col_names.iter().enumerate() {
        let low = name.trim().to_ascii_lowercase();
        let name_matches = low == want
            || low.starts_with(&format!("{want} ["))
            || low.starts_with(&format!("{want} ("));
        if !name_matches {
            continue;
        }
        let vals: Vec<f64> = (0..t.n_rows).filter_map(|r| t.value(d, 0, r)).collect();
        let hits = vals
            .iter()
            .filter(|&&v| match cond {
                "le" => v <= thresh,
                "gt" => v > thresh,
                "ge" => v >= thresh,
                _ => v < thresh,
            })
            .count();
        if vals.len() == expected_eval && hits == expected_hits {
            return Some(name.clone());
        }
    }
    None
}

/// Summary counts read from a Monte Carlo simulation results book.
struct McCounts {
    requested: f64,
    completed: f64,
    failed: f64,
    has_crit: bool,
    evaluated: f64,
    hits: f64,
}

/// Exports the tabulated Monte Carlo simulations CSV (or fallback summary row) and returns
/// `(csv, col_names, matching_criterion_column)`.
fn build_mc_csv(
    ctx: &Ctx<'_>,
    counts: &McCounts,
    hit_val: &str,
    hit_cond: &str,
    hit_thresh: f64,
) -> (String, Vec<String>, Option<String>) {
    if let Some(out) = ctx.book.output("Tabulated values") {
        let t = &out.table;
        let names = unique_names(&t.datasets.iter().map(|d| d.title.clone()).collect::<Vec<_>>());
        let cols: Vec<Vec<Option<f64>>> = (0..t.datasets.len())
            .map(|d| (0..t.n_rows).map(|r| t.value(d, 0, r)).collect())
            .collect();
        let cc = counts
            .has_crit
            .then(|| {
                find_criterion_column(
                    t,
                    &names,
                    hit_val,
                    hit_cond,
                    hit_thresh,
                    counts.evaluated as usize,
                    counts.hits as usize,
                )
            })
            .flatten();
        (wide(&names, &cols, ctx.opts.decimal_comma), names, cc)
    } else {
        let mut csv = Csv::new(ctx.opts.decimal_comma);
        csv.header(&["completed".into(), "failed".into(), "evaluated".into(), "hits".into()]);
        csv.line(&[
            Field::Num(Some(counts.completed)),
            Field::Num(Some(counts.failed)),
            Field::Num(Some(counts.evaluated)),
            Field::Num(Some(counts.hits)),
        ]);
        (csv.finish(), Vec::new(), None)
    }
}

/// Appends comparison checks for `monte_carlo` (counts, criterion, Wilson CI, and summary rows).
fn emit_monte_carlo_checks(ctx: &Ctx<'_>, s: &mut Script, col_names: &[String], c: &McCounts) {
    s.check("Simulations completed", "results$completed", Expected::Value(c.completed));
    s.check("Simulations failed", "results$failed", Expected::Value(c.failed));
    if c.has_crit {
        let crit = ctx.book.rows("Criterion");
        s.check("Simulations evaluated", "results$evaluated", Expected::Value(c.evaluated));
        s.check("Simulations meeting criterion", "results$hits", Expected::Value(c.hits));
        s.check(
            "Proportion meeting criterion",
            "results$hit_prop",
            cell(find(crit, "Proportion meeting the criterion"), 0),
        );
        let (lo, hi) = interval(find(crit, "95% CI of the proportion (Wilson score)"), 0);
        s.check("95% Wilson CI (lower)", "results$ci_lo", lo);
        s.check("95% Wilson CI (upper)", "results$ci_hi", hi);
    }
    let sum_rows = ctx.book.rows("Summary");
    for (j, r) in sum_rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        if j >= col_names.len() || matches!(r.cells.first(), Some(ResultValue::Text(_))) {
            continue;
        }
        let idx = j + 1;
        s.check(format!("{}: Mean", r.label), format!("results[['mean.{idx}']]"), cell(Some(r), 0));
        s.check(format!("{}: SD", r.label), format!("results[['sd.{idx}']]"), cell(Some(r), 1));
        s.check(
            format!("{}: 2.5th pct", r.label),
            format!("results[['q025.{idx}']]"),
            cell(Some(r), 2),
        );
        s.check(
            format!("{}: Median", r.label),
            format!("results[['med.{idx}']]"),
            cell(Some(r), 3),
        );
        s.check(
            format!("{}: 97.5th pct", r.label),
            format!("results[['q975.{idx}']]"),
            cell(Some(r), 4),
        );
        s.check(format!("{}: N", r.label), format!("results[['n.{idx}']]"), cell(Some(r), 5));
    }
}

/// Exports a `monte_carlo` (Monte Carlo Simulation) results sheet to CSV and R.
pub fn export_monte_carlo(ctx: &Ctx<'_>) -> Export {
    let sims = ctx.book.rows("Simulations");
    let crit = ctx.book.rows("Criterion");
    let counts = McCounts {
        requested: cell(find(sims, "Simulations requested"), 0).value().unwrap_or(0.0),
        completed: cell(find(sims, "Simulations completed"), 0).value().unwrap_or(0.0),
        failed: cell(find(sims, "Simulations failed"), 0).value().unwrap_or(0.0),
        has_crit: !crit.is_empty() && find(crit, "Proportion meeting the criterion").is_some(),
        evaluated: cell(find(crit, "Simulations with that result"), 0).value().unwrap_or(0.0),
        hits: cell(find(crit, "Simulations meeting the criterion"), 0).value().unwrap_or(0.0),
    };
    let (hit_val, hit_cond, hit_thresh) = (
        ctx.s("hit_value", "P value"),
        ctx.s("hit_condition", "lt"),
        ctx.params.f64("hit_threshold", 0.05),
    );
    let has_tab = ctx.book.output("Tabulated values").is_some();
    let (data, col_names, crit_col) = build_mc_csv(ctx, &counts, &hit_val, &hit_cond, hit_thresh);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Résultats tabulés de chaque simulation Monte Carlo (une ligne par simulation).",
            "Tabulated results from each Monte Carlo simulation (one row per simulation).",
        ),
    );
    s.section("Synthèse Monte Carlo et critère", "Monte Carlo summary and criterion");
    s.note(
        "Recalcul dans R des moyennes, écarts-types et percentiles (méthode type 6), du taux \
         de succès au critère et de l'intervalle de confiance de Wilson à 95 %.",
        "Recomputes in R the means, standard deviations, and percentiles (type-6 method), the \
         criterion hit rate, and the 95% Wilson score confidence interval.",
    );
    let op = match hit_cond.as_str() {
        "le" => "<=",
        "gt" => ">",
        "ge" => ">=",
        _ => "<",
    };
    let crit_code = if let Some(ref cc) = crit_col {
        format!(
            "x_crit <- data[[{cc}]]; x_crit <- x_crit[is.finite(x_crit)]\nevaluated <- length(x_crit)\nhits <- sum(x_crit {op} {th})",
            cc = rstr(cc),
            th = rnum(hit_thresh),
        )
    } else {
        format!(
            "evaluated <- {ev}; hits <- {hi}",
            ev = rnum(counts.evaluated),
            hi = rnum(counts.hits)
        )
    };
    let completed_expr = if has_tab { "nrow(data)" } else { "data$completed[1]" };
    s.code(&format!(
        r#"q_type6 <- function(x, p) as.numeric(stats::quantile(x, probs = p, type = 6, names = FALSE))
completed <- {completed_expr}; failed <- {req} - completed
results <- list(completed = completed, failed = failed)
if ({has_tab}) {{
  for (j in seq_along(data)) {{
    x <- data[[j]]; x <- x[is.finite(x)]; nm <- names(data)[j]
    results[[paste0("n.", j)]] <- length(x)
    results[[paste0("mean.", j)]] <- if (length(x) > 0L) mean(x) else NaN
    results[[paste0("sd.", j)]] <- if (length(x) > 1L) stats::sd(x) else NaN
    results[[paste0("q025.", j)]] <- if (length(x) > 0L) q_type6(x, 0.025) else NaN
    results[[paste0("med.", j)]] <- if (length(x) > 0L) q_type6(x, 0.5) else NaN
    results[[paste0("q975.", j)]] <- if (length(x) > 0L) q_type6(x, 0.975) else NaN
    if (grepl("Difference between means", nm, fixed = TRUE)) results$diff_mean <- mean(x)
  }}
}}
if ({has_crit}) {{
  {crit_code}
  p_hat <- hits / evaluated; z <- stats::qnorm(0.975); z2 <- z^2
  denom <- 1 + z2 / evaluated; center <- (p_hat + z2 / (2 * evaluated)) / denom
  half <- (z / denom) * sqrt(p_hat * (1 - p_hat) / evaluated + z2 / (4 * evaluated^2))
  results$evaluated <- evaluated; results$hits <- hits; results$hit_prop <- p_hat
  results$ci_lo <- max(0, center - half); results$ci_hi <- min(1, center + half)
}}"#,
        req = rnum(counts.requested),
        has_tab = if has_tab { "TRUE" } else { "FALSE" },
        has_crit = if counts.has_crit { "TRUE" } else { "FALSE" },
    ));
    emit_monte_carlo_checks(ctx, &mut s, &col_names, &counts);
    ctx.finish(
        s,
        ctx.tr("Simulation Monte Carlo", "Monte Carlo simulation").to_string(),
        CH_SIMULATE,
        data,
    )
}
