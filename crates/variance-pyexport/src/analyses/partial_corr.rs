//! Partial correlation (Pearson or Spearman) in Python (`NumPy` and `SciPy`).

use super::{Ctx, trim_rows, wide_columns_csv};
use crate::script::{find, interval, num, pybool, pynum, pystr, pystr_list, unique_names};
use crate::{Export, PyExportError};
use variance_analysis::input::{dataset_param, is_categorical};
use variance_core::table::VariableType;

/// Python computation of Pearson or Spearman partial correlation via QR-orthogonalized residuals.
const PARTIAL_PY: &str = r"from scipy import linalg

raw = np.column_stack([col_nums(c) for c in [X_COL, Y_COL] + Z_COLS])
ok = np.all(np.isfinite(raw), axis=1)
sub = raw[ok]
n = sub.shape[0]
x, y, Z = sub[:, 0], sub[:, 1], sub[:, 2:]

# Zero-order (simple) correlation on the same complete rows.
if USE_SPEARMAN:
    st_s = stats.spearmanr(x, y, alternative=ALTERNATIVE)
else:
    st_s = stats.pearsonr(x, y, alternative=ALTERNATIVE)
r_simple = max(-1.0, min(1.0, float(st_s[0])))
if abs(abs(r_simple) - 1.0) < 1e-13:
    r_simple = math.copysign(1.0, r_simple)
ci_s_lo = ci_s_hi = float('nan')
if n > 3 and abs(r_simple) < 1.0:
    half_s = float(stats.norm.ppf(0.5 + CONF / 2.0)) / math.sqrt(n - 3)
    ci_s_lo, ci_s_hi = math.tanh(math.atanh(r_simple) - half_s), math.tanh(math.atanh(r_simple) + half_s)

# Partial correlation on centered (or midrank-transformed) variables.
if USE_SPEARMAN:
    x = stats.rankdata(x)
    y = stats.rankdata(y)
    Z = np.column_stack([stats.rankdata(Z[:, j]) for j in range(Z.shape[1])])
xc = x - np.mean(x)
yc = y - np.mean(y)
Zc = Z - np.mean(Z, axis=0)
norms = np.linalg.norm(Zc, axis=0)
Zc = Zc[:, norms > 0] / norms[norms > 0]
Q_qr, R_qr, piv = linalg.qr(Zc, mode='economic', pivoting=True)
diag_r = np.abs(np.diag(R_qr))
q = int(np.sum(diag_r > 1e-9 * diag_r[0])) if len(diag_r) and diag_r[0] > 0 else 0
dropped = Z.shape[1] - q
Z_ind = Zc[:, piv[:q]]
coef_x, *_ = np.linalg.lstsq(Z_ind, xc, rcond=None)
rx = xc - Z_ind @ coef_x
coef_x2, *_ = np.linalg.lstsq(Z_ind, rx, rcond=None)
rx = rx - Z_ind @ coef_x2
coef_y, *_ = np.linalg.lstsq(Z_ind, yc, rcond=None)
ry = yc - Z_ind @ coef_y
coef_y2, *_ = np.linalg.lstsq(Z_ind, ry, rcond=None)
ry = ry - Z_ind @ coef_y2

r_part = max(-1.0, min(1.0, float(stats.pearsonr(rx, ry)[0])))
if abs(abs(r_part) - 1.0) < 1e-13:
    r_part = math.copysign(1.0, r_part)
df = float(n - 2 - q)
t_part = math.copysign(math.inf, r_part) if abs(r_part) >= 1.0 else r_part * math.sqrt(df / (1.0 - r_part * r_part))
if ALTERNATIVE == 'greater':
    p_part = float(stats.t.sf(t_part, df))
elif ALTERNATIVE == 'less':
    p_part = float(stats.t.cdf(t_part, df))
else:
    p_part = float(2.0 * stats.t.sf(abs(t_part), df))
ci_p_lo = ci_p_hi = float('nan')
if n > q + 3 and abs(r_part) < 1.0:
    half_p = float(stats.norm.ppf(0.5 + CONF / 2.0)) / math.sqrt(n - 3 - q)
    ci_p_lo, ci_p_hi = math.tanh(math.atanh(r_part) - half_p), math.tanh(math.atanh(r_part) + half_p)

results = dict(
    r=r_part, r2=r_part * r_part, ci_lo=ci_p_lo, ci_hi=ci_p_hi,
    t=t_part, df=df, p=p_part,
    r_simple=r_simple, ci_simple_lo=ci_s_lo, ci_simple_hi=ci_s_hi,
    p_simple=float(st_s[1]), n=float(n), rank_z=float(q), dropped_z=float(dropped),
)
print(results)";

/// Resolves `(x, y, controls)` column indices matching `variance-analysis`.
fn resolve_cols(ctx: &Ctx<'_>) -> Result<(usize, usize, Vec<usize>), PyExportError> {
    let t = ctx.table();
    let x = dataset_param(ctx.input, "x", 0);
    let y = dataset_param(ctx.input, "y", 1);
    let is_num = |d: usize| {
        d < t.datasets.len() && !is_categorical(t, d) && t.variable_type(d) != VariableType::Label
    };
    if x == y || !is_num(x) || !is_num(y) {
        return Err(PyExportError::Data(
            "Partial correlation needs two distinct numeric variables (X and Y).".into(),
        ));
    }
    let explicit = ctx.input.params.numbers("controls");
    let controls: Vec<usize> = if explicit.is_empty() {
        ctx.input.datasets.iter().copied().filter(|&d| d != x && d != y && is_num(d)).collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if d < t.datasets.len() && d != x && d != y && is_num(d) && !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if controls.is_empty() {
        return Err(PyExportError::Data(
            "Partial correlation needs at least one control variable.".into(),
        ));
    }
    Ok((x, y, controls))
}

/// Exports a partial correlation to CSV + Python.
pub(crate) fn export_partial_corr(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let (x_col, y_col, control_cols) = resolve_cols(ctx)?;
    let use_spearman = ctx.s("method", "pearson") == "spearman";

    let mut chosen = vec![x_col, y_col];
    chosen.extend_from_slice(&control_cols);
    let titles: Vec<String> = chosen.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut cols: Vec<Vec<Option<f64>>> =
        chosen.iter().map(|&d| (0..t.n_rows).map(|r| t.value(d, 0, r)).collect()).collect();
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script("Corrélation partielle", "Partial correlation");
    s.section("Corrélation partielle", "Partial correlation");
    s.note(
        "Régression linéaire de X et de Y sur les variables de contrôle (sur les rangs moyens \
         pour Spearman) avec détection de rang QR ; la corrélation de Pearson des résidus est \
         testée par une loi de Student à n − 2 − q ddl, avec intervalle de Fisher.",
        "Linear regression of X and Y on the control variables (on midranks for Spearman) with \
         QR rank detection; the Pearson correlation of the residuals is tested with Student's t \
         on n − 2 − q df, with a Fisher z confidence interval.",
    );
    s.code(&format!(
        "X_COL = {}\nY_COL = {}\nZ_COLS = {}\nUSE_SPEARMAN = {}\nALTERNATIVE = {}\nCONF = {}",
        pystr(&names[0]),
        pystr(&names[1]),
        pystr_list(&names[2..]),
        pybool(use_spearman),
        pystr(ctx.alt()),
        pynum(ctx.conf()),
    ));
    s.code(PARTIAL_PY);

    let rows = ctx.book().rows("Partial correlation");
    let sym = if use_spearman { "rs" } else { "r" };
    let cl = ctx.ci_label();
    s.check(format!("Partial {sym}"), "results['r']", num(find(rows, sym), 0));
    let (lo, hi) = interval(find(rows, &cl), 0);
    s.check(format!("{cl} of partial {sym}, lower limit"), "results['ci_lo']", lo);
    s.check(format!("{cl} of partial {sym}, upper limit"), "results['ci_hi']", hi);
    s.check("Partial R squared", "results['r2']", num(find(rows, "R squared"), 0));
    s.check("Partial t", "results['t']", num(find(rows, "t"), 0));
    s.check("Partial df", "results['df']", num(find(rows, "df"), 0));
    s.check("Partial P value", "results['p']", num(find(rows, "P value"), 0));
    s.check(format!("Simple {sym}"), "results['r_simple']", num(find(rows, sym), 1));
    let (slo, shi) = interval(find(rows, &cl), 1);
    s.check(format!("{cl} of simple {sym}, lower limit"), "results['ci_simple_lo']", slo);
    s.check(format!("{cl} of simple {sym}, upper limit"), "results['ci_simple_hi']", shi);
    s.check("Simple P value", "results['p_simple']", num(find(rows, "P value"), 1));
    s.check("Complete rows", "results['n']", num(find(rows, "Complete rows"), 0));
    s.check(
        "Independent control variables",
        "results['rank_z']",
        num(find(rows, "Independent control variables"), 0),
    );
    s.check(
        "Collinear or constant controls dropped",
        "results['dropped_z']",
        num(find(rows, "Collinear or constant controls dropped"), 0),
    );
    Ok(Export { script: s.finish(), data })
}
