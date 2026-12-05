//! Data processing exports: Transform (`transform`), Transform Concentrations (`transform_conc`),
//! Normalize (`normalize`), Remove Baseline (`baseline`), and Fraction of Total (`fraction_total`).

use super::{Ctx, column_values, trim_rows, wide_columns_csv};
use crate::Export;
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pybool, pynum, pystr, pystr_list, unique_names,
};
use variance_core::results::RowStyle;
use variance_core::table::{DataTable, TableKind, YFormat};

/// Short string identifier of a table's [`YFormat`] used by Python processing helpers.
pub(super) fn yfmt_tag(fmt: YFormat) -> &'static str {
    match fmt {
        YFormat::Replicates => "replicates",
        YFormat::MeanSd => "mean_sd",
        YFormat::MeanSdN => "mean_sd_n",
        YFormat::MeanSem => "mean_sem",
        YFormat::MeanSemN => "mean_sem_n",
        YFormat::MeanCv => "mean_cv",
        YFormat::MeanCvN => "mean_cv_n",
        YFormat::MeanPlusMinus => "mean_pm",
        YFormat::MeanUpperLower => "mean_ul",
    }
}

/// Exports any data table (XY, Column, Grouped, Replicates or Summary) to CSV preserving
/// `X` (if present) and every subcolumn of every selected data set.
pub(super) fn proc_csv(ctx: &Ctx<'_>) -> (String, bool, usize, Vec<Vec<String>>) {
    let t = ctx.table();
    let has_x = t.kind == TableKind::XY;
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let titles = unique_names(&raw_titles);
    let nsub = t.subcolumns().max(1);
    let mut header = Vec::new();
    if has_x {
        header.push("X".to_string());
    }
    let mut set_cols = Vec::with_capacity(ds.len());
    for (title, &d) in titles.iter().zip(ds) {
        let sc = t.datasets[d].subcolumns.len().max(1);
        let cols: Vec<String> = if sc == 1 {
            vec![title.clone()]
        } else {
            (1..=sc).map(|k| format!("{title} [{k}]")).collect()
        };
        header.extend(cols.iter().cloned());
        set_cols.push(cols);
    }
    let header = unique_names(&header);
    let mut at = usize::from(has_x);
    for cols in &mut set_cols {
        let n = cols.len();
        *cols = header[at..at + n].to_vec();
        at += n;
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    for r in 0..t.n_rows {
        let mut fields = Vec::new();
        if has_x {
            fields.push(CsvField::Num(t.x_value(r)));
        }
        for &d in ds {
            let sc = t.datasets[d].subcolumns.len().max(1);
            for k in 0..sc {
                fields.push(CsvField::Num(t.value(d, k, r)));
            }
        }
        csv.row(&fields);
    }
    (csv.finish(), has_x, nsub, set_cols)
}

/// Shared Python helpers unpacking `raw_cols` into per-dataset matrices `mats` and defining
/// summary-table affine propagation and output packing matching Variance's rules.
const PROC_UNPACK_PY: &str = r"np.seterr(all='ignore')
x_in = col_nums('X') if HAS_X else np.array([], dtype=float)
mats = [np.column_stack([col_nums(c) for c in cns]) if cns else np.zeros((0, 0), dtype=float)
        for cns in SET_COLS]
nr = len(x_in) if HAS_X else (mats[0].shape[0] if mats else 0)
nsub = mats[0].shape[1] if mats else 1

def proc_row_val(m, r):
    if FMT != 'replicates':
        v = float(m[r, 0])
        return v if math.isfinite(v) else float('nan')
    row = m[r, :]
    v = row[np.isfinite(row)]
    return float(v[0] + np.mean(v - v[0])) if len(v) else float('nan')

def proc_used_rows():
    if TITLED:
        return nr
    last = 0
    for r in range(nr):
        if (HAS_X and math.isfinite(x_in[r])) or any(np.any(np.isfinite(m[r, :])) for m in mats):
            last = r + 1
    return last

def fin(z):
    fz = float(z)
    return fz if math.isfinite(fz) else float('nan')

def summary_affine_row(m, r, a, b):
    mu = float(m[r, 0])
    if not math.isfinite(mu):
        return m
    e1 = float(m[r, 1]) if m.shape[1] >= 2 else float('nan')
    e2 = float(m[r, 2]) if m.shape[1] >= 3 else float('nan')
    m2 = float(np.float64(a) * np.float64(mu) + np.float64(b))
    n1, n2 = float('nan'), float('nan')
    if FMT in ('mean_sd', 'mean_sd_n', 'mean_sem', 'mean_sem_n'):
        n1 = abs(a) * e1
    elif FMT in ('mean_cv', 'mean_cv_n'):
        n1 = float(np.true_divide(abs(a) * e1 / 100.0 * abs(mu), abs(m2)) * 100.0)
    elif FMT == 'mean_pm':
        if math.isfinite(a) and a >= 0.0:
            n1, n2 = a * e1, a * e2
        else:
            n1, n2 = -a * e2, -a * e1
    elif FMT == 'mean_ul':
        u, l = a * e1 + b, a * e2 + b
        if math.isfinite(a) and a >= 0.0:
            n1, n2 = u, l
        else:
            n1, n2 = l, u
    m[r, 0] = fin(m2)
    if m.shape[1] >= 2 and (math.isfinite(e1) or FMT in ('mean_pm', 'mean_ul')):
        m[r, 1] = fin(n1)
    if FMT in ('mean_pm', 'mean_ul') and m.shape[1] >= 3:
        m[r, 2] = fin(n2)
    return m

def pack_output(res, out_mats, xo=None, nsub_o=None):
    if xo is not None:
        for r, xv in enumerate(xo):
            res[f'x.{r}'] = fin(xv)
    res['nsub'] = float((out_mats[0].shape[1] if out_mats else 1) if nsub_o is None else nsub_o)
    res['ndatasets'] = float(len(out_mats))
    for d, m in enumerate(out_mats):
        for sc in range(m.shape[1]):
            for r in range(m.shape[0]):
                res[f'y.{d}.{sc}.{r}'] = fin(m[r, sc])
    return res";

/// Emits shared Python helpers unpacking `raw_cols` into `mats`.
pub(super) fn emit_proc_unpack(
    s: &mut PyScript,
    has_x: bool,
    fmt: YFormat,
    titled: bool,
    set_cols: &[Vec<String>],
) {
    let col_lists: Vec<String> = set_cols.iter().map(|c| pystr_list(c)).collect();
    s.code(&format!(
        "HAS_X = {}\nFMT = {}\nTITLED = {}\nSET_COLS = [{}]",
        pybool(has_x),
        pystr(yfmt_tag(fmt)),
        pybool(titled),
        col_lists.join(", "),
    ));
    s.code(PROC_UNPACK_PY);
}

/// Checks sampled (or all, when small) cells of an output `DataTable` against `results`.
pub(super) fn check_output_table(s: &mut PyScript, out: &DataTable, max_rows: usize) {
    s.check("Output subcolumns", "results['nsub']", Some(out.subcolumns() as f64));
    s.check("Output data sets", "results['ndatasets']", Some(out.datasets.len() as f64));
    let nr = out.n_rows;
    let step = (nr / max_rows.max(1)).max(1);
    for r in (0..nr).step_by(step).chain((nr > 1).then(|| nr - 1)) {
        if r > 0 && r == nr - 1 && (nr - 1).is_multiple_of(step) {
            continue;
        }
        if out.kind.has_x() {
            match out.x_value(r) {
                Some(xv) => s.check(format!("X[{r}]"), format!("results['x.{r}']"), Some(xv)),
                None => s.check_empty(format!("X[{r}]"), format!("results['x.{r}']")),
            }
        }
        for (d, ds) in out.datasets.iter().enumerate() {
            for (sc, col) in ds.subcolumns.iter().enumerate() {
                match col.get(r).and_then(variance_core::Cell::num) {
                    Some(yv) => {
                        s.check(
                            format!("Y[{d},{sc},{r}]"),
                            format!("results['y.{d}.{sc}.{r}']"),
                            Some(yv),
                        );
                    }
                    None => s.check_empty(
                        format!("Y[{d},{sc},{r}]"),
                        format!("results['y.{d}.{sc}.{r}']"),
                    ),
                }
            }
        }
    }
}

/// Translates a user Variance expression (`y_expr` or `x_expr`) into an indented Python body on
/// scalar `(X, Y, K)`.
fn user_expr_py(expr: &str, target: &str, fallback: &str) -> String {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return format!("    return float({fallback})");
    }
    let prog = variance_expr::Program::compile(trimmed, &["X", "Y", "K"], target)
        .or_else(|_| variance_expr::Program::compile_expression(trimmed, &["X", "Y", "K"]));
    match prog {
        Ok(p) => format!("{}\n    return float(_res)", p.to_py_body(&["X", "Y", "K"], "[]", 4)),
        Err(_) => format!("    return float({fallback})"),
    }
}

/// Python body applying standard, pharmacological, or custom transforms to summary or replicate data.
const TRANSFORM_PY: &str = r"def round_away(x):
    fx = float(x)
    return 0.0 if fx == 0.0 else math.copysign(math.floor(abs(fx) + 0.5), fx)

def pharma_y(ph, y, x):
    y, x = np.float64(y), np.float64(x)
    if ph == 'hanes_woolf':
        return float(np.true_divide(x, y))
    if ph == 'lineweaver_burk':
        return float(np.true_divide(1.0, y))
    if ph == 'log_log':
        return float(np.log10(y))
    if ph == 'scatchard':
        return float(np.true_divide(y, x))
    if ph == 'hill':
        return float(np.log10(np.true_divide(y, np.float64(YMAX) - y)))
    return float(y)

def apply_y(y, x):
    y, x, k = np.float64(y), np.float64(x), np.float64(K_VAL)
    if YF == 'none': return float(y)
    if YF == 'y_k': return float(y * k)
    if YF == 'y_plus_k': return float(y + k)
    if YF == 'y_minus_k': return float(y - k)
    if YF == 'y_div_k': return float(np.true_divide(y, k))
    if YF == 'y2': return float(y * y)
    if YF == 'y_pow_k': return float(np.power(y, k))
    if YF == 'log': return float(np.log10(y))
    if YF == 'neglog': return float(-np.log10(y))
    if YF == 'ln': return float(np.log(y))
    if YF == 'log2': return float(np.log2(y))
    if YF == 'exp10': return float(np.power(10.0, y))
    if YF == 'exp': return float(np.exp(y))
    if YF == 'exp2': return float(np.power(2.0, y))
    if YF == 'inv': return float(np.true_divide(1.0, y))
    if YF == 'sqrt': return float(np.sqrt(y))
    if YF == 'logit': return float(np.log(np.true_divide(y, 1.0 - y)))
    if YF == 'probit': return float(stats.norm.ppf(float(y))) if (0.0 < float(y) < 1.0) else float('nan')
    if YF == 'sin': return float(np.sin(y))
    if YF == 'cos': return float(np.cos(y))
    if YF == 'tan': return float(np.tan(y))
    if YF == 'asin': return float(np.arcsin(y))
    if YF == 'abs': return float(np.abs(y))
    if YF == 'k_minus_y': return float(k - y)
    if YF == 'k_div_y': return float(np.true_divide(k, y))
    if YF == 'round_k':
        mm = 10.0 ** math.trunc(float(k))
        return float(round_away(float(y) * mm) / mm)
    if YF == 'y_div_x': return float(np.true_divide(y, x))
    if YF == 'y_minus_x': return float(y - x)
    if YF == 'y_plus_x': return float(y + x)
    if YF == 'y_times_x': return float(y * x)
    if YF == 'x_minus_y': return float(x - y)
    if YF == 'user': return uy(float(x), float(y), float(k))
    return float(y)

pharma_on = PHARMA != 'none'
is_sum = FMT != 'replicates'
def xrow(r):
    return float(x_in[r]) if (HAS_X and math.isfinite(x_in[r])) else float(r + 1)

out_mats = [m.copy() for m in mats]
if (not EACH_REP) and nsub > 1 and (not is_sum):
    out_mats = [np.array([[proc_row_val(m, r)] for r in range(m.shape[0])], dtype=float) for m in out_mats]

if is_sum:
    affine = (not pharma_on) and (YF in ('none', 'y_k', 'y_plus_k', 'y_minus_k', 'y_div_k', 'k_minus_y',
                                         'y_div_x', 'y_minus_x', 'y_plus_x', 'y_times_x', 'x_minus_y', 'zscore'))
    new_mats = []
    for m in out_mats:
        means = m[np.isfinite(m[:, 0]), 0]
        mm = float(np.mean(means)) if len(means) else float('nan')
        sdm = float(np.std(means, ddof=1)) if len(means) > 1 else float('nan')
        if affine:
            mc = m.copy()
            for r in range(mc.shape[0]):
                xv = xrow(r)
                ab_map = {
                    'y_k': (K_VAL, 0.0), 'y_plus_k': (1.0, K_VAL), 'y_minus_k': (1.0, -K_VAL),
                    'y_div_k': (float(np.true_divide(1.0, K_VAL)), 0.0), 'k_minus_y': (-1.0, K_VAL),
                    'y_div_x': (float(np.true_divide(1.0, xv)), 0.0), 'y_minus_x': (1.0, -xv),
                    'y_plus_x': (1.0, xv), 'y_times_x': (xv, 0.0), 'x_minus_y': (-1.0, xv),
                    'zscore': (float(np.true_divide(1.0, sdm)), float(np.true_divide(-mm, sdm))),
                }
                a, b = ab_map.get(YF, (1.0, 0.0))
                mc = summary_affine_row(mc, r, a, b)
            new_mats.append(mc)
        else:
            rk = stats.rankdata(means, method='average') if len(means) else np.array([], dtype=float)
            rk_map = {float(v): float(rk[i]) for i, v in enumerate(means)}
            out = np.full((m.shape[0], 3), np.nan, dtype=float)
            def g_fn(r, yv):
                xv = xrow(r)
                if pharma_on: return pharma_y(PHARMA, yv, xv)
                if YF == 'rank': return rk_map.get(float(yv), float('nan'))
                return apply_y(yv, xv)
            for r in range(m.shape[0]):
                mu = float(m[r, 0])
                if not math.isfinite(mu): continue
                e1 = float(m[r, 1]) if m.shape[1] >= 2 else float('nan')
                e2 = float(m[r, 2]) if m.shape[1] >= 3 else float('nan')
                rng = None
                if FMT in ('mean_sd', 'mean_sd_n', 'mean_sem', 'mean_sem_n'):
                    if math.isfinite(e1): rng = (mu - e1, mu + e1)
                elif FMT in ('mean_cv', 'mean_cv_n'):
                    if math.isfinite(e1): rng = (mu - e1 / 100.0 * abs(mu), mu + e1 / 100.0 * abs(mu))
                elif FMT == 'mean_pm':
                    if math.isfinite(e1) and math.isfinite(e2): rng = (mu - e2, mu + e1)
                else:
                    if math.isfinite(e1) and math.isfinite(e2): rng = (e2, e1)
                out[r, 0] = fin(g_fn(r, mu))
                if (pharma_on or YF != 'rank') and rng is not None:
                    a, b = g_fn(r, rng[0]), g_fn(r, rng[1])
                    if math.isfinite(a) and math.isfinite(b):
                        out[r, 1], out[r, 2] = max(a, b), min(a, b)
            new_mats.append(out)
    out_mats = new_mats
else:
    new_mats = []
    for m in out_mats:
        vals = m.ravel(order='F')
        vals = vals[np.isfinite(vals)]
        sh = float(vals[0]) if len(vals) else 0.0
        mu = sh + float(np.mean(vals - sh)) if len(vals) else float('nan')
        sdv = float(np.std(vals - sh, ddof=1)) if len(vals) > 1 else float('nan')
        rk = stats.rankdata(vals, method='average') if len(vals) else np.array([], dtype=float)
        rk_map = {float(v): float(rk[i]) for i, v in enumerate(vals)}
        out = m.copy()
        for r in range(m.shape[0]):
            for j in range(m.shape[1]):
                yv = float(m[r, j])
                if not math.isfinite(yv): continue
                xv = xrow(r)
                if pharma_on: v = pharma_y(PHARMA, yv, xv)
                elif YF == 'rank': v = rk_map.get(yv, float('nan'))
                elif YF == 'zscore': v = float(np.true_divide((yv - sh) - (mu - sh), sdv))
                else: v = apply_y(yv, xv)
                out[r, j] = fin(v)
        new_mats.append(out)
    out_mats = new_mats

xo = None
if HAS_X:
    xo = np.full(nr, np.nan, dtype=float)
    for r in range(nr):
        xv = float(x_in[r])
        if not math.isfinite(xv): continue
        x_np, k_np = np.float64(xv), np.float64(K_VAL)
        if pharma_on: nx = xv
        elif XF == 'log': nx = float(np.log10(x_np))
        elif XF == 'ln': nx = float(np.log(x_np))
        elif XF == 'inv': nx = float(np.true_divide(1.0, x_np))
        elif XF == 'sqrt': nx = float(np.sqrt(x_np))
        elif XF == 'x_k': nx = float(x_np * k_np)
        elif XF == 'x_plus_k': nx = float(x_np + k_np)
        elif XF == 'user': nx = ux(xv, float('nan'), K_VAL)
        else: nx = xv
        if PHARMA == 'lineweaver_burk': nx = float(np.true_divide(1.0, np.float64(nx)))
        elif PHARMA in ('log_log', 'hill'): nx = float(np.log10(np.float64(nx)))
        xo[r] = fin(nx)
    if PHARMA in ('eadie_hofstee', 'scatchard'):
        xs_p = []
        cols_p = [[] for _ in mats]
        for i, m in enumerate(mats):
            for r in range(nr):
                xv = float(x_in[r])
                if not math.isfinite(xv): continue
                if EACH_REP:
                    ys_r = m[r, :][np.isfinite(m[r, :])]
                else:
                    v0 = proc_row_val(m, r)
                    ys_r = [v0] if math.isfinite(v0) else []
                for yv in ys_r:
                    nxy = (float(np.true_divide(yv, xv)), float(yv)) if PHARMA == 'eadie_hofstee' else (float(yv), float(np.true_divide(yv, xv)))
                    if not (math.isfinite(nxy[0]) and math.isfinite(nxy[1])): continue
                    xs_p.append(nxy[0])
                    for j in range(len(cols_p)):
                        cols_p[j].append(nxy[1] if j == i else float('nan'))
        xo = np.array(xs_p, dtype=float)
        out_mats = [np.array(cc, dtype=float).reshape(-1, 1) for cc in cols_p]
    if INTERCHANGE and len(out_mats) == 1 and out_mats[0].shape[1] == 1:
        tmp = xo.copy()
        xo = out_mats[0][:, 0].copy()
        out_mats[0][:, 0] = tmp

results = pack_output(results, out_mats, xo)";

/// Exports the `transform` analysis (standard, pharmacological, or custom expression) to Python.
pub(crate) fn export_transform(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let uy_body = user_expr_py(ctx.s("y_expr", ""), "Y", "Y");
    let ux_body = user_expr_py(ctx.s("x_expr", ""), "X", "X");
    let mut s = ctx.script("Transformation des données", "Transform data");
    s.section("Transformation des données", "Transforming the data");
    s.note(
        "Transformation standard, pharmacologique ou par formule personnalisée, avec propagation \
         des barres d'erreur sur les tables résumées (Moyenne/ET/N).",
        "Standard, pharmacological or custom-expression transform, with error-bar propagation on \
         summary tables (Mean/SD/N).",
    );
    s.code("from scipy import special");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(&format!(
        "K_VAL = {}\nYF = {}\nXF = {}\nPHARMA = {}\nYMAX = {}\nEACH_REP = {}\nINTERCHANGE = {}\n\
         def uy(X, Y, K):\n{uy_body}\n\ndef ux(X, Y, K):\n{ux_body}",
        pynum(ctx.f("k", 1.0)),
        pystr(ctx.s("y_function", "log")),
        pystr(ctx.s("x_function", "none")),
        pystr(ctx.s("pharma", "none")),
        pynum(ctx.f("ymax", 100.0)),
        pybool(ctx.b("each_replicate", true)),
        pybool(ctx.b("interchange", false)),
    ));
    s.code(TRANSFORM_PY);
    if let Some(out) = ctx.book().book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Exports `transform_conc` (concentration X transformation) to CSV + Python.
pub(crate) fn export_transform_conc(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let zero_val = ctx.s("replace_zero", "").trim().parse::<f64>().unwrap_or(f64::NAN);
    let mut s = ctx.script("Transformation de concentrations", "Transform concentrations");
    s.section("Transformation des concentrations (X)", "Transform concentrations (X)");
    emit_proc_unpack(&mut s, has_x, t.y_format, false, &set_cols);
    s.code(&format!(
        "ZERO_REP = {}\nOP = {}\nK_VAL = {}\nLOG_M = {}\n\
         xo = np.full(nr, np.nan, dtype=float)\n\
         for r, xv in enumerate(x_in):\n\
         \x20   if not math.isfinite(xv):\n\
         \x20       continue\n\
         \x20   x = ZERO_REP if (xv == 0.0 and math.isfinite(ZERO_REP)) else float(xv)\n\
         \x20   if OP == 'multiply': x = float(np.float64(x) * np.float64(K_VAL))\n\
         \x20   elif OP == 'divide': x = float(np.true_divide(x, K_VAL))\n\
         \x20   if LOG_M == 'log10': x = float(np.log10(np.float64(x)))\n\
         \x20   elif LOG_M == 'ln': x = float(np.log(np.float64(x)))\n\
         \x20   elif LOG_M == 'log2': x = float(np.log2(np.float64(x)))\n\
         \x20   xo[r] = fin(x)\n\
         results['rows'] = float(np.sum(np.isfinite(xo)))\n\
         results = pack_output(results, mats, xo)",
        pynum(zero_val),
        pystr(ctx.s("operation", "none")),
        pynum(ctx.f("k", 1.0)),
        pystr(ctx.s("log", "log10")),
    ));
    let tab = ctx.book().rows("Transform concentrations");
    s.check("Rows transformed", "results['rows']", num(find(tab, "Rows transformed"), 0));
    if let Some(out) = ctx.book().book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Normalization computation in `NumPy` for replicate and summary tables.
const NORMALIZE_PY: &str = r"is_sum = FMT != 'replicates'
out_mats = [m.copy() for m in mats]
def mean_of(z):
    return float(z[0] + np.mean(z - z[0]))
for d, m in enumerate(out_mats):
    rows_l = []
    for r in range(m.shape[0]):
        z = np.array([m[r, 0]]) if is_sum else m[r, :]
        z = z[np.isfinite(z)]
        if len(z):
            rows_l.append(z)
    if not rows_l:
        results[f'zero.{d}'] = float('nan')
        results[f'hundred.{d}'] = float('nan')
        continue
    vals = np.concatenate(rows_l)
    Z = mean_of(rows_l[0]) if ZERO_M == 'first' else (ZV if ZERO_M == 'value' else float(np.min(vals)))
    if HUND_M == 'last': H = mean_of(rows_l[-1])
    elif HUND_M == 'value': H = HV
    elif HUND_M == 'sum': H = float(np.sum(vals))
    elif HUND_M == 'mean': H = mean_of(vals)
    else: H = float(np.max(vals))
    if HUND_M in ('sum', 'mean'):
        Z = 0.0
    if is_sum:
        a = float(np.true_divide(SCALE, H - Z))
        for r in range(m.shape[0]):
            m = summary_affine_row(m, r, a, -Z * a)
    else:
        m = np.true_divide(SCALE * (m - Z), H - Z)
        m[~np.isfinite(m)] = np.nan
    out_mats[d] = m
    results[f'zero.{d}'] = float(Z)
    results[f'hundred.{d}'] = float(H)
results = pack_output(results, out_mats, x_in if HAS_X else None)";

/// Exports `normalize` (0%–100% or 0–1 normalization) to CSV + Python.
pub(crate) fn export_normalize(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let scale = if ctx.b("as_fraction", false) { 1.0 } else { 100.0 };
    let mut s = ctx.script("Normalisation", "Normalize");
    s.section("Normalisation", "Normalization");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(&format!(
        "SCALE = {}\nZERO_M = {}\nHUND_M = {}\nZV = {}\nHV = {}",
        pynum(scale),
        pystr(ctx.s("zero", "smallest")),
        pystr(ctx.s("hundred", "largest")),
        pynum(ctx.f("zero_value", 0.0)),
        pynum(ctx.f("hundred_value", 100.0)),
    ));
    s.code(NORMALIZE_PY);
    let book = ctx.book();
    let tab = book.rows("Normalization");
    for j in 0..book.columns("Normalization").len() {
        s.check(
            format!("Set {}: 0%", j + 1),
            format!("results['zero.{j}']"),
            num(find(tab, "Zero (0%)"), j),
        );
        s.check(
            format!("Set {}: 100%", j + 1),
            format!("results['hundred.{j}']"),
            num(find(tab, "One hundred (100%)"), j),
        );
    }
    if let Some(out) = book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Remove baseline and column math computation in `NumPy`.
const BASELINE_PY: &str = r"used = proc_used_rows()
is_sum = FMT != 'replicates'
targets = [d for d in range(len(mats)) if d != BASE_C] if MODE == 'column' else list(range(len(mats)))
def apply_op(v, b):
    v, b = np.float64(v), np.float64(b)
    if CALC == 'ratio': return float(np.true_divide(v, b))
    if CALC == 'percent': return float(np.true_divide(100.0 * v, b))
    if CALC == 'percent_diff': return float(np.true_divide(100.0 * (v - b), b))
    if CALC == 'sum': return float(v + b)
    if CALC == 'product': return float(v * b)
    return float(v - b)

out_mats = []
for d in targets:
    m = mats[d].copy()
    def rv(r):
        return proc_row_val(m, r) if (0 <= r < nr) else float('nan')
    def mean_rows(rs):
        z = np.array([rv(r) for r in rs], dtype=float)
        z = z[np.isfinite(z)]
        return float(z[0] + np.mean(z - z[0])) if len(z) else float('nan')
    if MODE == 'first_row': row_b = rv(0)
    elif MODE == 'last_row': row_b = rv(used - 1)
    elif MODE == 'first_rows': row_b = mean_rows(range(min(N_ROWS, used)))
    elif MODE == 'last_rows': row_b = mean_rows(range(max(0, used - N_ROWS), used)) if used >= 1 else float('nan')
    else: row_b = float('nan')
    if MODE != 'column':
        results[f'base.{len(out_mats)}'] = row_b
    bm = mats[BASE_C]
    def bval(sc, r):
        if MODE != 'column': return row_b
        z = float(bm[r, min(sc, bm.shape[1] - 1)]) if (not is_sum) else float('nan')
        return z if math.isfinite(z) else proc_row_val(bm, r)
    if is_sum:
        for r in range(m.shape[0]):
            b = bval(0, r)
            ab_map = {
                'ratio': (float(np.true_divide(1.0, b)), 0.0),
                'percent': (float(np.true_divide(100.0, b)), 0.0),
                'percent_diff': (float(np.true_divide(100.0, b)), -100.0),
                'sum': (1.0, b),
                'product': (b, 0.0),
            }
            a_c, b_c = ab_map.get(CALC, (1.0, -b))
            m = summary_affine_row(m, r, a_c, b_c)
    else:
        for sc in range(m.shape[1]):
            for r in range(m.shape[0]):
                if not math.isfinite(m[r, sc]): continue
                m[r, sc] = fin(apply_op(m[r, sc], bval(sc, r)))
    out_mats.append(m)
results = pack_output(results, out_mats, x_in if HAS_X else None, nsub_o=nsub)";

/// Exports `baseline` (remove baseline and column math) to CSV + Python.
pub(crate) fn export_baseline(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let base_col = (ctx.f("column", 0.0).round() as usize).min(set_cols.len().saturating_sub(1));
    let n_rows = (ctx.f("n_rows", 3.0).round() as usize).max(1);
    let mut s =
        ctx.script("Ligne de base et calcul entre colonnes", "Remove baseline and column math");
    s.section("Soustraction de la ligne de base", "Remove baseline and column math");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(&format!(
        "MODE = {}\nCALC = {}\nBASE_C = {base_col}\nN_ROWS = {n_rows}",
        pystr(ctx.s("baseline", "column")),
        pystr(ctx.s("calc", "difference")),
    ));
    s.code(BASELINE_PY);
    let book = ctx.book();
    for (j, r) in
        book.rows("Baseline").iter().filter(|r| r.label.starts_with("Baseline of ")).enumerate()
    {
        s.check(r.label.clone(), format!("results['base.{j}']"), num(Some(r), 0));
    }
    if let Some(out) = book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Fraction of total + Wilson score CI computation in `NumPy` / `SciPy`.
const FRACTION_TOTAL_PY: &str = r"np.seterr(all='ignore')
m = np.column_stack([col_nums(c) for c in COLS_IN])
nr, k = m.shape
ct = np.nansum(m, axis=0)
rt = np.nansum(m, axis=1)
g = float(np.sum(ct))
for i in range(nr):
    for j in range(k):
        den = rt[i] if MODE == 'row' else (g if MODE == 'grand' else ct[j])
        results[f'frac.{i}.{j}'] = float(np.true_divide(SCALE * m[i, j], den))
    if MODE == 'row':
        results[f'rowtot.{i}'] = float(rt[i])
if MODE != 'row':
    for j in range(k):
        results[f'tot.{j}'] = float(ct[j])
if MODE == 'grand':
    results['grand'] = g
if DO_CI:
    z = float(stats.norm.ppf(0.5 + CONF / 2.0))
    z2 = z * z
    for i in range(nr):
        for j in range(k):
            n = float(ct[j])
            pr = float(np.true_divide(m[i, j], n))
            if n > 0.0 and math.isfinite(pr):
                ctr = (pr + z2 / (2.0 * n)) / (1.0 + z2 / n)
                hw = z / (1.0 + z2 / n) * math.sqrt(max(0.0, pr * (1.0 - pr) / n + z2 / (4.0 * n * n)))
                results[f'ci_lo.{i}.{j}'] = float(SCALE * max(0.0, ctr - hw))
                results[f'ci_hi.{i}.{j}'] = float(SCALE * min(1.0, ctr + hw))
            else:
                results[f'ci_lo.{i}.{j}'] = float('nan')
                results[f'ci_hi.{i}.{j}'] = float('nan')";

/// Appends comparison checks for `fraction_total` (fractions, totals, and Wilson CIs).
fn emit_fraction_checks(ctx: &Ctx<'_>, s: &mut PyScript, mode: &str) {
    let book = ctx.book();
    let tab = book.rows("Share of total");
    let by_row = mode == "row";
    let n_sets = book.columns("Share of total").len().saturating_sub(usize::from(by_row));
    let mut i = 0usize;
    for r in tab.iter().filter(|r| r.style == RowStyle::Normal) {
        match r.label.as_str() {
            "Total" => {
                for j in 0..n_sets {
                    s.check(
                        format!("Total (col {})", j + 1),
                        format!("results['tot.{j}']"),
                        num(Some(r), j),
                    );
                }
            }
            "Grand total" => s.check("Grand total", "results['grand']", num(Some(r), 0)),
            _ => {
                for j in 0..n_sets {
                    s.check(
                        format!("{} (col {})", r.label, j + 1),
                        format!("results['frac.{i}.{j}']"),
                        num(Some(r), j),
                    );
                }
                if by_row {
                    s.check(
                        format!("{}: row total", r.label),
                        format!("results['rowtot.{i}']"),
                        num(Some(r), n_sets),
                    );
                }
                i += 1;
            }
        }
    }
    let ci_tab = book.rows(&format!("{} of fractions", ctx.ci_label()));
    for (ri, r) in ci_tab.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        for j in 0..n_sets {
            let (lo, hi) = interval(Some(r), j);
            s.check_tol(
                format!("CI {} (col {}) lower", r.label, j + 1),
                format!("results['ci_lo.{ri}.{j}']"),
                lo,
                1e-6,
                1e-12,
            );
            s.check_tol(
                format!("CI {} (col {}) upper", r.label, j + 1),
                format!("results['ci_hi.{ri}.{j}']"),
                hi,
                1e-6,
                1e-12,
            );
        }
    }
}

/// Exports `fraction_total` (share of column, row, or grand total + Wilson CIs) to CSV + Python.
pub(crate) fn export_fraction_total(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut cols: Vec<Vec<Option<f64>>> = ds.iter().map(|&d| column_values(t, d)).collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mode = ctx.s("divide_by", "column");
    let scale = if ctx.b("as_percent", true) { 100.0 } else { 1.0 };
    let do_ci = mode == "column" && ctx.b("ci", true);
    let mut s = ctx.script("Fraction du total", "Fraction of total");
    s.section("Fraction du total", "Fraction of total");
    s.code(&format!(
        "COLS_IN = {}\nSCALE = {}\nMODE = {}\nDO_CI = {}\nCONF = {}",
        pystr_list(&names),
        pynum(scale),
        pystr(mode),
        pybool(do_ci),
        pynum(ctx.conf()),
    ));
    s.code(FRACTION_TOTAL_PY);
    emit_fraction_checks(ctx, &mut s, mode);
    Export { script: s.finish(), data }
}
