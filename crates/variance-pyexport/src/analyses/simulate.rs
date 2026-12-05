//! Simulation analyses: random XY data (`sim_xy`), random groups (`sim_column`),
//! random 2×2 contingency table (`sim_contingency`), and Monte Carlo simulation (`monte_carlo`).

use super::{Ctx, wide_columns_csv};
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pybool, pynum, pynum_list, pystr, pystr_list,
    unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{ResultValue, RowStyle};
use variance_core::table::DataTable;
use variance_expr::Equation;

/// Shared Python helpers computing type-6 quantiles and theoretical distribution moments.
const SIM_HELPERS_PY: &str = r"def q_type6(x, p):
    xs = np.sort(x)
    m = len(xs)
    if m == 0:
        return float('nan')
    if m == 1:
        return float(xs[0])
    h = (m + 1) * p
    if h <= 1.0:
        return float(xs[0])
    if h >= m:
        return float(xs[-1])
    lo = int(math.floor(h))
    return float(xs[lo - 1] + (h - lo) * (xs[lo] - xs[lo - 1]))

def sim_dist_targets(err, mu, sd_p, df_p):
    if err == 'cauchy':
        return dict(med=mu, iqr=2.0 * sd_p)
    if err == 'gaussian':
        return dict(mean=mu, sd=sd_p)
    if err == 'relative':
        return dict(mean=mu, sd=abs(mu) * sd_p / 100.0)
    if err == 'double':
        return dict(mean=mu, sd=math.sqrt(5.95 * sd_p * sd_p))
    if err == 'poisson':
        lam = max(mu, 0.0)
        return dict(mean=lam, sd=math.sqrt(lam))
    if err == 't':
        return dict(mean=mu, sd=sd_p * math.sqrt(df_p / (df_p - 2.0)))
    return dict(mean=mu, sd=0.0)";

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

/// Computes theoretical `6 * SE` tolerances for simulated error distributions.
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
                    csv.row(&[
                        CsvField::Num(Some((r + 1) as f64)),
                        CsvField::Num(x),
                        CsvField::Num(Some((d + 1) as f64)),
                        CsvField::Num(Some((s + 1) as f64)),
                        CsvField::Num(y),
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

/// Simulation parameters bundled for check generation.
struct SimDist<'a> {
    err: &'a str,
    sd_p: f64,
    df_p: f64,
    outliers: f64,
    n_rep: usize,
}

/// Appends comparison checks for `sim_xy` (exact deterministic cells or moment checks).
fn emit_sim_xy_checks(
    s: &mut PyScript,
    t: &DataTable,
    eq: &Equation,
    xs: &[f64],
    p_vals: &[f64],
    dist: &SimDist<'_>,
) {
    let nr = t.used_rows();
    let step = (nr / 15).max(1);
    s.check("Number of X rows", "results['nrows']", Some(nr as f64));
    if dist.err == "none" && dist.outliers == 0.0 {
        for r in (0..nr).step_by(step) {
            if let Some(x) = t.x_value(r) {
                s.check(format!("X (row {})", r + 1), format!("results['x.{r}']"), Some(x));
            }
            for (d, ds) in t.datasets.iter().enumerate() {
                for (rep, col) in ds.subcolumns.iter().enumerate() {
                    if let Some(y) = col.get(r).and_then(variance_core::Cell::num) {
                        s.check(
                            format!("Y set {} rep {} (row {})", d + 1, rep + 1, r + 1),
                            format!("results['y.{d}.{rep}.{r}']"),
                            Some(y),
                        );
                    }
                }
            }
        }
        return;
    }
    let check_theory =
        dist.outliers == 0.0 && dist.n_rep >= 30 && (dist.err != "t" || dist.df_p > 2.0);
    let src = if check_theory { "theory" } else { "results" };
    for r in (0..nr).step_by(step) {
        if let Some(x) = t.x_value(r) {
            s.check(format!("X (row {})", r + 1), format!("results['x.{r}']"), Some(x));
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
            format!("results['row_n.{r}']"),
            Some(vals.len() as f64),
        );
        let (mean, sd, med, iqr) = empirical_moments(&vals);
        let mu_true = xs.get(r).map_or(0.0, |&x| eq.eval(x, p_vals));
        let (tol_loc, tol_sc) =
            dist_tolerances(dist.err, mu_true, dist.sd_p, dist.df_p, vals.len().max(1) as f64);
        let (lt, st) = if check_theory { (tol_loc, tol_sc) } else { (1e-6, 1e-6) };
        if dist.err == "cauchy" {
            s.check_tol(
                format!("Row {} median", r + 1),
                format!("{src}['row_med.{r}']"),
                Some(med),
                1e-6,
                lt,
            );
            s.check_tol(
                format!("Row {} IQR", r + 1),
                format!("{src}['row_iqr.{r}']"),
                Some(iqr),
                1e-6,
                st,
            );
        } else {
            s.check_tol(
                format!("Row {} mean", r + 1),
                format!("{src}['row_mean.{r}']"),
                Some(mean),
                1e-6,
                lt,
            );
            s.check_tol(
                format!("Row {} SD", r + 1),
                format!("{src}['row_sd.{r}']"),
                Some(sd),
                1e-6,
                st,
            );
        }
    }
}

/// Exports a `sim_xy` (Random XY Data) results sheet to CSV + Python.
pub(crate) fn export_sim_xy(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let out = ctx
        .book()
        .book
        .outputs
        .first()
        .ok_or_else(|| PyExportError::Data("No simulated XY output table found.".into()))?;
    let (eq, _name) = variance_analysis::resolve_equation(ctx.input, "equation", "custom_equation")
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    let p_names = eq.parameters().to_vec();
    let p_vals = sim_xy_param_values(ctx, &p_names);
    let err = ctx.s("error", "gaussian");
    let dist = SimDist {
        err,
        sd_p: ctx.f("sd", 1.0),
        df_p: ctx.f("df", 3.0),
        outliers: ctx.f("outliers", 0.0),
        n_rep: ctx.input.params.usize("replicates", 1).max(1),
    };
    let n_sets = ctx.input.params.usize("datasets", 1).max(1);
    let xs: Vec<f64> = if ctx.s("x_source", "generate") == "table" && ctx.table().kind.has_x() {
        (0..ctx.table().n_rows).filter_map(|r| ctx.table().x_value(r)).collect()
    } else {
        let (a, st, n) = (
            ctx.f("x_start", 0.0),
            ctx.f("x_step", 1.0),
            ctx.input.params.usize("x_count", 10).max(1),
        );
        (0..n).map(|i| a + st * i as f64).collect()
    };
    let data = sim_xy_long_csv(&out.table, ctx.opts.decimal_comma);
    let det = err == "none" && dist.outliers == 0.0;
    let mut s = ctx.script("Simulation de données XY", "XY data simulation");
    s.section("Simulation de données XY", "XY data simulation");
    s.note(
        "Équation théorique, grille des valeurs de X et vérification des valeurs simulées \
         (exacte sans bruit, ou moments empiriques face aux paramètres théoriques avec bruit).",
        "Theoretical equation, X grid, and verification of the simulated data (exact when \
         noise-free, or empirical moments compared with theoretical distribution parameters \
         under random error).",
    );
    s.code("np.seterr(all='ignore')");
    s.code(&eq.to_py_function("model_fn"));
    s.code(SIM_HELPERS_PY);
    s.code(&format!(
        "xs = np.array({}, dtype=float)\np_true = np.array({}, dtype=float)\n\
         ys_true = np.broadcast_to(np.asarray(model_fn(xs, p_true), dtype=float), xs.shape).copy()\n\
         ERR = {}\nSD_P = {}\nDF_P = {}\nN_SETS = {n_sets}\nREPS = {}\nDET = {}\n\
         row_col = col_nums('Row')\nds_col = col_nums('Dataset')\ny_col = col_nums('Y')\n\
         results['nrows'] = float(len(xs))\ntheory = {{}}\n\
         for idx, xv in enumerate(xs):\n\
         \x20   results[f'x.{{idx}}'] = float(xv)\n\
         \x20   if DET:\n\
         \x20       for d in range(N_SETS):\n\
         \x20           for r in range(REPS):\n\
         \x20               results[f'y.{{d}}.{{r}}.{{idx}}'] = float(ys_true[idx])\n\
         \x20   else:\n\
         \x20       vals = y_col[(row_col == (idx + 1)) & (ds_col == 1) & np.isfinite(y_col)]\n\
         \x20       results[f'row_n.{{idx}}'] = float(len(vals))\n\
         \x20       tg = sim_dist_targets(ERR, float(ys_true[idx]), SD_P, DF_P)\n\
         \x20       if ERR == 'cauchy':\n\
         \x20           results[f'row_med.{{idx}}'] = q_type6(vals, 0.5)\n\
         \x20           results[f'row_iqr.{{idx}}'] = q_type6(vals, 0.75) - q_type6(vals, 0.25)\n\
         \x20           theory[f'row_med.{{idx}}'] = tg['med']; theory[f'row_iqr.{{idx}}'] = tg['iqr']\n\
         \x20       else:\n\
         \x20           results[f'row_mean.{{idx}}'] = float(np.mean(vals)) if len(vals) else float('nan')\n\
         \x20           results[f'row_sd.{{idx}}'] = float(np.std(vals, ddof=1)) if len(vals) > 1 else float('nan')\n\
         \x20           theory[f'row_mean.{{idx}}'] = tg['mean']; theory[f'row_sd.{{idx}}'] = tg['sd']",
        pynum_list(&xs, 14),
        pynum_list(&p_vals, 18),
        pystr(err),
        pynum(dist.sd_p),
        pynum(dist.df_p),
        dist.n_rep,
        pybool(det),
    ));
    emit_sim_xy_checks(&mut s, &out.table, &eq, &xs, &p_vals, &dist);
    Ok(Export { script: s.finish(), data })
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
fn emit_sim_column_checks(
    s: &mut PyScript,
    t: &DataTable,
    names: &[String],
    means: &[f64],
    dist: &SimDist<'_>,
) {
    if dist.err == "none" && dist.outliers == 0.0 {
        let nr = t.used_rows();
        s.check("Number of rows", "results['nrows']", Some(nr as f64));
        let step = (nr / 15).max(1);
        for (d, name) in names.iter().enumerate() {
            for r in (0..nr).step_by(step) {
                if let Some(v) = t.value(d, 0, r) {
                    s.check(
                        format!("{name} (row {})", r + 1),
                        format!("results['y.{d}.0.{r}']"),
                        Some(v),
                    );
                }
            }
        }
        return;
    }
    let check_theory =
        dist.outliers == 0.0 && dist.n_rep >= 30 && (dist.err != "t" || dist.df_p > 2.0);
    let src = if check_theory { "theory" } else { "results" };
    s.check("Number of groups", "results['ndatasets']", Some(t.datasets.len() as f64));
    for (d, (ds, name)) in t.datasets.iter().zip(names).enumerate() {
        let vals: Vec<f64> =
            ds.subcolumns.iter().flatten().filter_map(variance_core::Cell::num).collect();
        s.check(format!("{name}: N"), format!("results['n.{d}']"), Some(vals.len() as f64));
        let (mean, sd, med, iqr) = empirical_moments(&vals);
        let mu = means[d % means.len()];
        let (tol_loc, tol_sc) =
            dist_tolerances(dist.err, mu, dist.sd_p, dist.df_p, vals.len().max(1) as f64);
        let (lt, st) = if check_theory { (tol_loc, tol_sc) } else { (1e-6, 1e-6) };
        if dist.err == "cauchy" {
            s.check_tol(
                format!("{name}: median"),
                format!("{src}['med.{d}']"),
                Some(med),
                1e-6,
                lt,
            );
            s.check_tol(format!("{name}: IQR"), format!("{src}['iqr.{d}']"), Some(iqr), 1e-6, st);
        } else {
            s.check_tol(
                format!("{name}: mean"),
                format!("{src}['mean.{d}']"),
                Some(mean),
                1e-6,
                lt,
            );
            s.check_tol(format!("{name}: SD"), format!("{src}['sd.{d}']"), Some(sd), 1e-6, st);
        }
    }
}

/// Exports a `sim_column` (Random Groups) results sheet to CSV + Python.
pub(crate) fn export_sim_column(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let out = ctx
        .book()
        .book
        .outputs
        .first()
        .ok_or_else(|| PyExportError::Data("No simulated column output table found.".into()))?;
    let t = &out.table;
    let k = ctx.input.params.usize("datasets", 3).max(1);
    let n = ctx.input.params.usize("n", 10).max(1);
    let means = parse_means(ctx.s("means", "10"));
    let err = ctx.s("error", "gaussian");
    let dist = SimDist {
        err,
        sd_p: ctx.f("sd", 1.0),
        df_p: ctx.f("df", 3.0),
        outliers: ctx.f("outliers", 0.0),
        n_rep: n,
    };
    let det = err == "none" && dist.outliers == 0.0;
    let names = unique_names(&t.datasets.iter().map(|d| d.title.clone()).collect::<Vec<_>>());
    let cols: Vec<Vec<Option<f64>>> = (0..t.datasets.len())
        .map(|d| (0..t.used_rows()).map(|r| t.value(d, 0, r)).collect())
        .collect();
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Simulation de groupes", "Group data simulation");
    s.section("Simulation de groupes", "Group data simulation");
    s.code(SIM_HELPERS_PY);
    s.code(&format!(
        "COLS_IN = {}\nK_VAL = {k}\nN_VAL = {n}\nMEANS = {}\nERR = {}\nSD_P = {}\nDF_P = {}\nDET = {}\n\
         theory = {{}}\n\
         if DET:\n\
         \x20   results['nrows'] = float(N_VAL)\n\
         \x20   for d in range(K_VAL):\n\
         \x20       mu = MEANS[d % len(MEANS)]\n\
         \x20       for r in range(N_VAL):\n\
         \x20           results[f'y.{{d}}.0.{{r}}'] = float(mu)\n\
         else:\n\
         \x20   results['ndatasets'] = float(len(COLS_IN))\n\
         \x20   for idx, cn in enumerate(COLS_IN):\n\
         \x20       mu = MEANS[idx % len(MEANS)]\n\
         \x20       vals = col_nums(cn); vals = vals[np.isfinite(vals)]\n\
         \x20       results[f'n.{{idx}}'] = float(len(vals))\n\
         \x20       tg = sim_dist_targets(ERR, mu, SD_P, DF_P)\n\
         \x20       if ERR == 'cauchy':\n\
         \x20           results[f'med.{{idx}}'] = q_type6(vals, 0.5)\n\
         \x20           results[f'iqr.{{idx}}'] = q_type6(vals, 0.75) - q_type6(vals, 0.25)\n\
         \x20           theory[f'med.{{idx}}'] = tg['med']; theory[f'iqr.{{idx}}'] = tg['iqr']\n\
         \x20       else:\n\
         \x20           results[f'mean.{{idx}}'] = float(np.mean(vals)) if len(vals) else float('nan')\n\
         \x20           results[f'sd.{{idx}}'] = float(np.std(vals, ddof=1)) if len(vals) > 1 else float('nan')\n\
         \x20           theory[f'mean.{{idx}}'] = tg['mean']; theory[f'sd.{{idx}}'] = tg['sd']",
        pystr_list(&names),
        pynum_list(&means, 8),
        pystr(err),
        pynum(dist.sd_p),
        pynum(dist.df_p),
        pybool(det),
    ));
    emit_sim_column_checks(&mut s, t, &names, &means, &dist);
    Ok(Export { script: s.finish(), data })
}

/// Parameters and realized counts of a simulated 2×2 contingency table.
struct Sim2x2<'a> {
    design: &'a str,
    counts: [f64; 4],
    n1: f64,
    n2: f64,
    p1: f64,
    p2: f64,
    pr1: f64,
}

/// Appends comparison checks for `sim_contingency`.
fn emit_sim_contingency_checks(s: &mut PyScript, sim: &Sim2x2<'_>) {
    let [a, b, c, d] = sim.counts;
    let (row1, row2, col1, col2) = (a + b, c + d, a + c, b + d);
    let total = sim.n1 + sim.n2;
    let check_theory = sim.n1 >= 30.0 && sim.n2 >= 30.0;
    s.check("Total subjects", "theory['total']", Some(row1 + row2));
    match sim.design {
        "case_control" => {
            s.check("Column 1 total", "theory['n1']", Some(col1));
            s.check("Column 2 total", "theory['n2']", Some(col2));
            let t1 =
                if check_theory { 6.0 * (sim.p1 * (1.0 - sim.p1) / sim.n1).sqrt() } else { 1e-6 };
            let t2 =
                if check_theory { 6.0 * (sim.p2 * (1.0 - sim.p2) / sim.n2).sqrt() } else { 1e-6 };
            let (e1, e2) = if check_theory {
                ("theory['p1']", "theory['p2']")
            } else {
                ("results['p1_hat']", "results['p2_hat']")
            };
            s.check_tol("Column 1 proportion", e1, Some(a / col1), 1e-6, t1);
            s.check_tol("Column 2 proportion", e2, Some(b / col2), 1e-6, t2);
        }
        "cross_sectional" => {
            let tr =
                if check_theory { 6.0 * (sim.pr1 * (1.0 - sim.pr1) / total).sqrt() } else { 1e-6 };
            let t1 = if check_theory {
                6.0 * (sim.p1 * (1.0 - sim.p1) / (total * sim.pr1).max(1.0)).sqrt()
            } else {
                1e-6
            };
            let t2 = if check_theory {
                6.0 * (sim.p2 * (1.0 - sim.p2) / (total * (1.0 - sim.pr1)).max(1.0)).sqrt()
            } else {
                1e-6
            };
            let (er, e1, e2) = if check_theory {
                ("theory['pr1']", "theory['p1']", "theory['p2']")
            } else {
                ("results['p_row1_hat']", "results['p1_hat']", "results['p2_hat']")
            };
            s.check_tol("Row 1 proportion", er, Some(row1 / (row1 + row2)), 1e-6, tr);
            s.check_tol("Row 1 outcome proportion", e1, Some(a / row1), 1e-6, t1);
            s.check_tol("Row 2 outcome proportion", e2, Some(c / row2), 1e-6, t2);
        }
        _ => {
            s.check("Row 1 total", "theory['n1']", Some(row1));
            s.check("Row 2 total", "theory['n2']", Some(row2));
            let t1 =
                if check_theory { 6.0 * (sim.p1 * (1.0 - sim.p1) / sim.n1).sqrt() } else { 1e-6 };
            let t2 =
                if check_theory { 6.0 * (sim.p2 * (1.0 - sim.p2) / sim.n2).sqrt() } else { 1e-6 };
            let (e1, e2) = if check_theory {
                ("theory['p1']", "theory['p2']")
            } else {
                ("results['p1_hat']", "results['p2_hat']")
            };
            s.check_tol("Row 1 proportion", e1, Some(a / row1), 1e-6, t1);
            s.check_tol("Row 2 proportion", e2, Some(c / row2), 1e-6, t2);
        }
    }
}

/// Exports a `sim_contingency` (Random 2×2 Table) results sheet to CSV + Python.
pub(crate) fn export_sim_contingency(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let out = ctx.book().book.outputs.first().ok_or_else(|| {
        PyExportError::Data("No simulated contingency output table found.".into())
    })?;
    let t = &out.table;
    let a = t.value(0, 0, 0).unwrap_or(f64::NAN);
    let b = t.value(1, 0, 0).unwrap_or(f64::NAN);
    let c = t.value(0, 0, 1).unwrap_or(f64::NAN);
    let d = t.value(1, 0, 1).unwrap_or(f64::NAN);
    let sim = Sim2x2 {
        design: ctx.s("design", "prospective"),
        counts: [a, b, c, d],
        n1: ctx.f("n1", 100.0),
        n2: ctx.f("n2", 100.0),
        p1: ctx.f("p1", 0.3),
        p2: ctx.f("p2", 0.15),
        pr1: ctx.f("p_row1", 0.5),
    };
    let col_hdr =
        unique_names(&["Row".into(), t.datasets[0].title.clone(), t.datasets[1].title.clone()]);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&col_hdr);
    csv.row(&[CsvField::Text(&t.row_label(0)), CsvField::Num(Some(a)), CsvField::Num(Some(b))]);
    csv.row(&[CsvField::Text(&t.row_label(1)), CsvField::Num(Some(c)), CsvField::Num(Some(d))]);
    let data = csv.finish();
    let mut s = ctx.script("Simulation d'une table 2×2", "2×2 contingency table simulation");
    s.section("Simulation d'une table 2×2", "2×2 contingency table simulation");
    s.note(
        "Vérification des marges fixes du plan d'étude et de la cohérence des proportions \
         observées avec les probabilités binomiales configurées (marge 6 × SE).",
        "Checks the fixed study-design margins and verifies that the observed proportions are \
         consistent with the configured binomial probabilities (within 6 × SE).",
    );
    s.code(&format!(
        "c0, c1 = col_nums({c0}), col_nums({c1})\n\
         a, b, cc, dd = float(c0[0]), float(c1[0]), float(c0[1]), float(c1[1])\n\
         row1, row2, col1, col2 = a + b, cc + dd, a + cc, b + dd\ntot = row1 + row2\n\
         DESIGN = {design}\nN1, N2, P1, P2, PR1 = {n1}, {n2}, {p1}, {p2}, {pr1}\n\
         results['total'] = tot\n\
         theory = dict(total=N1 + N2, n1=N1, n2=N2, p1=P1, p2=P2, pr1=PR1)\n\
         if DESIGN == 'case_control':\n\
         \x20   results['col1'] = col1; results['col2'] = col2\n\
         \x20   results['p1_hat'] = a / col1; results['p2_hat'] = b / col2\n\
         elif DESIGN == 'cross_sectional':\n\
         \x20   results['p_row1_hat'] = row1 / tot; results['p1_hat'] = a / row1; results['p2_hat'] = cc / row2\n\
         else:\n\
         \x20   results['row1'] = row1; results['row2'] = row2\n\
         \x20   results['p1_hat'] = a / row1; results['p2_hat'] = cc / row2",
        c0 = pystr(&col_hdr[1]),
        c1 = pystr(&col_hdr[2]),
        design = pystr(sim.design),
        n1 = pynum(sim.n1),
        n2 = pynum(sim.n2),
        p1 = pynum(sim.p1),
        p2 = pynum(sim.p2),
        pr1 = pynum(sim.pr1),
    ));
    emit_sim_contingency_checks(&mut s, &sim);
    Ok(Export { script: s.finish(), data })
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

/// Exports the tabulated Monte Carlo simulations CSV (or fallback summary row).
fn build_mc_csv(
    ctx: &Ctx<'_>,
    counts: &McCounts,
    hit_val: &str,
    hit_cond: &str,
    hit_thresh: f64,
) -> (String, Vec<String>, Option<String>) {
    if let Some(out) = ctx.book().output("Tabulated values") {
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
        (wide_columns_csv(&names, &cols, ctx.opts.decimal_comma), names, cc)
    } else {
        let mut csv = Csv::new(ctx.opts.decimal_comma);
        csv.header(&["completed".into(), "failed".into(), "evaluated".into(), "hits".into()]);
        csv.row(&[
            CsvField::Num(Some(counts.completed)),
            CsvField::Num(Some(counts.failed)),
            CsvField::Num(Some(counts.evaluated)),
            CsvField::Num(Some(counts.hits)),
        ]);
        (csv.finish(), Vec::new(), None)
    }
}

/// Appends comparison checks for `monte_carlo` (counts, criterion, Wilson CI, and summary rows).
fn emit_monte_carlo_checks(ctx: &Ctx<'_>, s: &mut PyScript, col_names: &[String], c: &McCounts) {
    let book = ctx.book();
    s.check("Simulations completed", "results['completed']", Some(c.completed));
    s.check("Simulations failed", "results['failed']", Some(c.failed));
    if c.has_crit {
        let crit = book.rows("Criterion");
        s.check("Simulations evaluated", "results['evaluated']", Some(c.evaluated));
        s.check("Simulations meeting criterion", "results['hits']", Some(c.hits));
        s.check(
            "Proportion meeting criterion",
            "results['hit_prop']",
            num(find(crit, "Proportion meeting the criterion"), 0),
        );
        let (lo, hi) = interval(find(crit, "95% CI of the proportion (Wilson score)"), 0);
        s.check("95% Wilson CI (lower)", "results['ci_lo']", lo);
        s.check("95% Wilson CI (upper)", "results['ci_hi']", hi);
    }
    for (j, r) in book.rows("Summary").iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        if j >= col_names.len() || matches!(r.cells.first(), Some(ResultValue::Text(_))) {
            continue;
        }
        let idx = j + 1;
        s.check(format!("{}: Mean", r.label), format!("results['mean.{idx}']"), num(Some(r), 0));
        s.check(format!("{}: SD", r.label), format!("results['sd.{idx}']"), num(Some(r), 1));
        s.check(
            format!("{}: 2.5th pct", r.label),
            format!("results['q025.{idx}']"),
            num(Some(r), 2),
        );
        s.check(format!("{}: Median", r.label), format!("results['med.{idx}']"), num(Some(r), 3));
        s.check(
            format!("{}: 97.5th pct", r.label),
            format!("results['q975.{idx}']"),
            num(Some(r), 4),
        );
        s.check(format!("{}: N", r.label), format!("results['n.{idx}']"), num(Some(r), 5));
    }
}

/// Exports a `monte_carlo` (Monte Carlo Simulation) results sheet to CSV + Python.
pub(crate) fn export_monte_carlo(ctx: &Ctx<'_>) -> Export {
    let book = ctx.book();
    let sims = book.rows("Simulations");
    let crit = book.rows("Criterion");
    let counts = McCounts {
        requested: num(find(sims, "Simulations requested"), 0).unwrap_or(0.0),
        completed: num(find(sims, "Simulations completed"), 0).unwrap_or(0.0),
        failed: num(find(sims, "Simulations failed"), 0).unwrap_or(0.0),
        has_crit: !crit.is_empty() && find(crit, "Proportion meeting the criterion").is_some(),
        evaluated: num(find(crit, "Simulations with that result"), 0).unwrap_or(0.0),
        hits: num(find(crit, "Simulations meeting the criterion"), 0).unwrap_or(0.0),
    };
    let (hit_val, hit_cond, hit_thresh) =
        (ctx.s("hit_value", "P value"), ctx.s("hit_condition", "lt"), ctx.f("hit_threshold", 0.05));
    let has_tab = book.output("Tabulated values").is_some();
    let (data, col_names, crit_col) = build_mc_csv(ctx, &counts, hit_val, hit_cond, hit_thresh);
    let mut s = ctx.script("Simulation Monte Carlo", "Monte Carlo simulation");
    s.section("Synthèse Monte Carlo et critère", "Monte Carlo summary and criterion");
    s.note(
        "Recalcul en NumPy/SciPy des moyennes, écarts-types et percentiles (méthode type 6), du \
         taux de succès au critère et de l'intervalle de confiance de Wilson à 95 %.",
        "Recomputes in NumPy/SciPy the means, standard deviations, and percentiles (type-6 \
         method), the criterion hit rate, and the 95% Wilson score confidence interval.",
    );
    s.code(SIM_HELPERS_PY);
    let op = match hit_cond {
        "le" => "<=",
        "gt" => ">",
        "ge" => ">=",
        _ => "<",
    };
    let crit_code = if let Some(ref cc) = crit_col {
        format!(
            "    x_crit = col_nums({cc}); x_crit = x_crit[np.isfinite(x_crit)]\n\
             \x20   evaluated = float(len(x_crit))\n\
             \x20   hits = float(np.sum(x_crit {op} {th}))",
            cc = pystr(cc),
            th = pynum(hit_thresh),
        )
    } else {
        format!("    evaluated = {}\n    hits = {}", pynum(counts.evaluated), pynum(counts.hits))
    };
    let completed_expr = if has_tab {
        "float(len(raw_cols[headers[0]])) if headers else 0.0"
    } else {
        "float(col_nums('completed')[0])"
    };
    s.code(&format!(
        "completed = {completed_expr}\nfailed = {req} - completed\n\
         results['completed'] = completed; results['failed'] = failed\n\
         if {has_tab}:\n\
         \x20   for j, nm in enumerate(headers, start=1):\n\
         \x20       x = col_nums(nm); x = x[np.isfinite(x)]\n\
         \x20       results[f'n.{{j}}'] = float(len(x))\n\
         \x20       results[f'mean.{{j}}'] = float(np.mean(x)) if len(x) else float('nan')\n\
         \x20       results[f'sd.{{j}}'] = float(np.std(x, ddof=1)) if len(x) > 1 else float('nan')\n\
         \x20       results[f'q025.{{j}}'] = q_type6(x, 0.025) if len(x) else float('nan')\n\
         \x20       results[f'med.{{j}}'] = q_type6(x, 0.5) if len(x) else float('nan')\n\
         \x20       results[f'q975.{{j}}'] = q_type6(x, 0.975) if len(x) else float('nan')\n\
         if {has_crit}:\n\
         {crit_code}\n\
         \x20   p_hat = hits / evaluated\n\
         \x20   z = float(stats.norm.ppf(0.975)); z2 = z * z\n\
         \x20   denom = 1.0 + z2 / evaluated\n\
         \x20   center = (p_hat + z2 / (2.0 * evaluated)) / denom\n\
         \x20   half = (z / denom) * math.sqrt(p_hat * (1.0 - p_hat) / evaluated + z2 / (4.0 * evaluated * evaluated))\n\
         \x20   results['evaluated'] = evaluated; results['hits'] = hits; results['hit_prop'] = p_hat\n\
         \x20   results['ci_lo'] = max(0.0, center - half); results['ci_hi'] = min(1.0, center + half)",
        req = pynum(counts.requested),
        has_tab = pybool(has_tab),
        has_crit = pybool(counts.has_crit),
    ));
    emit_monte_carlo_checks(ctx, &mut s, &col_names, &counts);
    Export { script: s.finish(), data }
}
