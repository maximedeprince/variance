//! Deming (orthogonal) regression, spline / LOWESS curve fitting (`spline`), and plotting of
//! mathematical functions (`plot_function`) via [`variance_expr::Equation::to_py_function`].

use super::{Ctx, xy_wide_csv};
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pybool, pynum, pynum_list, pystr, pystr_list,
};
use crate::{Export, PyExportError};
use variance_core::DataTable;

/// Deming regression helper with leave-one-out jackknife standard errors.
const DEMING_PY: &str = r"def deming_fit(x, y, lam):
    x = np.asarray(x, dtype=float)
    y = np.asarray(y, dtype=float)
    n = len(x)
    xm = x[0] + float(np.mean(x - x[0]))
    ym = y[0] + float(np.mean(y - y[0]))
    dx, dy = x - xm, y - ym
    sxx = float(np.sum(dx * dx)) / (n - 1)
    syy = float(np.sum(dy * dy)) / (n - 1)
    sxy = float(np.sum(dx * dy)) / (n - 1)
    d = syy - lam * sxx
    r = math.sqrt(d * d + 4.0 * lam * sxy * sxy)
    if d >= 0.0:
        b = float(np.float64(d + r) / np.float64(2.0 * sxy))
    else:
        b = float(np.float64(2.0 * lam * sxy) / np.float64(r - d))
    return np.array([b, ym - b * xm], dtype=float)

def run_deming(ycols, nm):
    x_all = col_nums('X')
    xx, yy = [], []
    for cn in ycols:
        yv = col_nums(cn)
        ok = np.isfinite(x_all) & np.isfinite(yv)
        xx.extend(x_all[ok].tolist())
        yy.extend(yv[ok].tolist())
    n = len(xx)
    if n < 3:
        return
    xa, ya = np.array(xx, dtype=float), np.array(yy, dtype=float)
    f = deming_fit(xa, ya, LAMBDA)
    jk = np.array([deming_fit(np.delete(xa, i), np.delete(ya, i), LAMBDA) for i in range(n)], dtype=float)
    jm = np.mean(jk, axis=0)
    se = np.sqrt((n - 1.0) / n * np.sum((jk - jm) ** 2, axis=0))
    tq = float(stats.t.ppf(0.5 + CONF / 2.0, n - 2))
    results[f'slope.{nm}'] = float(f[0])
    results[f'intercept.{nm}'] = float(f[1])
    results[f'x_intercept.{nm}'] = float(-np.float64(f[1]) / np.float64(f[0]))
    results[f'se_slope.{nm}'] = float(se[0])
    results[f'se_intercept.{nm}'] = float(se[1])
    results[f'ci_slope_lo.{nm}'] = float(f[0] - tq * se[0])
    results[f'ci_slope_hi.{nm}'] = float(f[0] + tq * se[0])
    results[f'ci_intercept_lo.{nm}'] = float(f[1] - tq * se[1])
    results[f'ci_intercept_hi.{nm}'] = float(f[1] + tq * se[1])
    results[f'n.{nm}'] = float(n)";

/// Appends Deming regression comparison checks for one dataset column `j`.
fn check_deming_set(ctx: &Ctx<'_>, s: &mut PyScript, j: usize, nm: &str) {
    let book = ctx.book();
    let best = book.section("Main results", "Fitted parameters");
    let se_rows = book.section("Main results", "Std. Error (jackknife)");
    let ci_rows = book.section("Main results", &ctx.ci_label());
    let all_rows = book.rows("Main results");
    let key = |q: &str| format!("results[{}]", pystr(&format!("{q}.{nm}")));
    s.check(format!("{nm}: Slope"), key("slope"), num(find(best, "Slope"), j));
    s.check(format!("{nm}: Y-intercept"), key("intercept"), num(find(best, "Y-intercept"), j));
    s.check(format!("{nm}: X-intercept"), key("x_intercept"), num(find(best, "X-intercept"), j));
    s.check(format!("{nm}: SE of slope"), key("se_slope"), num(find(se_rows, "Slope"), j));
    s.check(
        format!("{nm}: SE of Y-intercept"),
        key("se_intercept"),
        num(find(se_rows, "Y-intercept"), j),
    );
    let (slo, shi) = interval(find(ci_rows, "Slope"), j);
    s.check(format!("{nm}: CI slope lower"), key("ci_slope_lo"), slo);
    s.check(format!("{nm}: CI slope upper"), key("ci_slope_hi"), shi);
    let (ilo, ihi) = interval(find(ci_rows, "Y-intercept"), j);
    s.check(format!("{nm}: CI Y-intercept lower"), key("ci_intercept_lo"), ilo);
    s.check(format!("{nm}: CI Y-intercept upper"), key("ci_intercept_hi"), ihi);
    s.check(
        format!("{nm}: Number of XY pairs"),
        key("n"),
        num(find(all_rows, "Number of XY pairs"), j),
    );
}

/// Exports a Deming regression results sheet to CSV + Python.
pub(crate) fn export_deming(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    if sets.is_empty() {
        return Err(PyExportError::Data(
            "Deming regression needs at least one XY data set.".into(),
        ));
    }
    let lambda = if ctx.s("errors", "equal") == "known" {
        let sx = ctx.f("sd_x", 1.0);
        let sy = ctx.f("sd_y", 1.0);
        (sy / sx).powi(2)
    } else {
        1.0
    };
    let mut s = ctx.script("Régression de Deming", "Deming regression");
    s.section("Régression de Deming", "Deming regression");
    s.note(
        "Régression orthogonale (ou de Deming pour un rapport de variances d'erreur λ = (σy/σx)² \
         donné). Les erreurs-types et intervalles de confiance sont calculés par jackknife.",
        "Orthogonal regression (or Deming regression for a given error-variance ratio λ = \
         (σy/σx)²). Standard errors and confidence intervals are computed by jackknife.",
    );
    s.code(&format!(
        "np.seterr(all='ignore')\nLAMBDA = {}\nCONF = {}",
        pynum(lambda),
        pynum(ctx.conf())
    ));
    s.code(DEMING_PY);
    let tab_cols = ctx.book().columns("Main results");
    for (j, set) in sets.iter().enumerate() {
        let nm = tab_cols.get(j).map_or(set.title.as_str(), String::as_str);
        s.code(&format!("run_deming({}, {})", pystr_list(&set.columns), pystr(nm)));
        check_deming_set(ctx, &mut s, j, nm);
    }
    Ok(Export { script: s.finish(), data })
}

/// Shared piecewise-linear interpolation helper.
const LINEAR_INTERP_PY: &str = r"def linear_interp(xs, ys, t):
    n = len(xs)
    if n == 0:
        return float('nan')
    if n == 1:
        return float(ys[0])
    k = int(np.searchsorted(xs, t, side='right'))
    i = 0 if k == 0 else (n - 2 if k >= n else k - 1)
    x0, x1 = float(xs[i]), float(xs[i + 1])
    if x1 == x0:
        return float(ys[i])
    return float(ys[i] + (ys[i + 1] - ys[i]) * (t - x0) / (x1 - x0))";

/// Akima piecewise-cubic interpolation helper matching Variance.
const AKIMA_PY: &str = r"def eval_curve(x, y, grid):
    n = len(x)
    if n < 3:
        return np.array([linear_interp(x, y, float(v)) for v in grid], dtype=float)
    sl = np.diff(y) / np.diff(x)
    s0 = 2.0 * sl[0] - sl[1]
    sm1 = 2.0 * s0 - sl[0]
    sn = 2.0 * sl[-1] - sl[-2]
    sn1 = 2.0 * sn - sl[-1]
    sl = np.concatenate([[sm1, s0], sl, [sn, sn1]])
    t = np.empty(n, dtype=float)
    for i in range(n):
        m1, m2, m3, m4 = sl[i], sl[i + 1], sl[i + 2], sl[i + 3]
        w1, w2 = abs(m4 - m3), abs(m2 - m1)
        t[i] = 0.5 * (m2 + m3) if (w1 + w2 < 1e-300) else (w1 * m2 + w2 * m3) / (w1 + w2)
    out = np.empty(len(grid), dtype=float)
    for gi, v in enumerate(grid):
        k = int(np.searchsorted(x, v, side='right'))
        i = 0 if k == 0 else (n - 2 if k >= n else k - 1)
        h = x[i + 1] - x[i]
        d = (y[i + 1] - y[i]) / h
        u = v - x[i]
        c2 = (3.0 * d - 2.0 * t[i] - t[i + 1]) / h
        c3 = (t[i] + t[i + 1] - 2.0 * d) / (h * h)
        out[gi] = y[i] + t[i] * u + c2 * u * u + c3 * u * u * u
    return out";

/// Cleveland LOWESS smoother matching Variance's 3 robustness iterations.
const LOWESS_PY: &str = r"def eval_curve(x, y, grid):
    n = len(x)
    if n < 3:
        return np.array([linear_interp(x, y, float(v)) for v in grid], dtype=float)
    y_scale = max(float(np.max(y) - np.min(y)), float(np.max(np.abs(y))), 1.0)
    r = min(n, max(2, int(math.ceil(SMOOTHING * n))))
    robust = np.ones(n, dtype=float)
    fitted = np.zeros(n, dtype=float)
    for it in range(4):
        for i in range(n):
            d = np.abs(x - x[i])
            h = max(float(np.sort(d)[r - 1]), 1e-300)
            u = d / h
            w = np.where(u < 1.0, ((1.0 - u ** 3) ** 3) * robust, 0.0)
            dx, dy = x - x[i], y - y[i]
            sw = float(np.sum(w))
            swx = float(np.sum(w * dx))
            swy = float(np.sum(w * dy))
            swxx = float(np.sum(w * dx * dx))
            swxy = float(np.sum(w * dx * dy))
            den = sw * swxx - swx * swx
            if abs(den) > 1e-12 * sw * max(swxx, 1e-300):
                b = (sw * swxy - swx * swy) / den
                fitted[i] = y[i] + (swy - b * swx) / sw
            elif sw > 0.0:
                fitted[i] = y[i] + swy / sw
            else:
                fitted[i] = y[i]
        if it == 3:
            break
        res = np.abs(y - fitted)
        sc = float(np.sort(res)[n // 2])
        if sc <= 1e-12 * y_scale:
            break
        u = res / (6.0 * sc)
        robust = np.where(u < 1.0, (1.0 - u * u) ** 2, 0.0)
    return np.array([linear_interp(x, fitted, float(v)) for v in grid], dtype=float)";

/// Least-squares cubic spline on the B-splines of `SciPy`, with fewer knots when the X values are
/// few.
const SMOOTHING_SPLINE_PY: &str = r"from scipy import interpolate

def quantile_type6(xs, p):
    m = len(xs)
    pos = p * (m + 1) - 1.0
    if pos <= 0.0:
        return float(xs[0])
    if pos >= m - 1:
        return float(xs[-1])
    lo = int(math.floor(pos))
    frac = pos - lo
    return float(xs[lo] * (1.0 - frac) + xs[lo + 1] * frac)

def eval_curve(x, y, grid):
    if len(x) < KNOTS + 4:
        raise ValueError('too few points for this number of knots')
    a, w = float(np.min(x)), float(np.max(x) - np.min(x)) or 1.0
    # X brought to 0-1: sorted values, distinct values and degree of the pieces.
    u = np.sort((x - a) / w)
    distinct = u[np.concatenate([[True], np.diff(u) > 1e-9])].tolist()
    p = min(3, len(distinct) - 1)
    inner = []
    for k in range(1, KNOTS + 1):
        q = quantile_type6(u, k / (KNOTS + 1.0))
        if p == 3 and q - (inner[-1] if inner else 0.0) > 1e-9 and 1.0 - q > 1e-9:
            inner.append(q)
    def with_ends():
        return [0.0] * (p + 1) + inner + [1.0] * (p + 1)
    def determined(t):
        # Schoenberg-Whitney: each B-spline needs an X value of its own where it is not zero.
        last, values = len(t) - p - 2, iter(distinct)
        for j in range(last + 1):
            v = next((v for v in values if j == 0 or v > t[j] + 1e-9), None)
            if v is None or (j < last and v >= t[j + p + 1] - 1e-9):
                return False
        return True
    # Otherwise the outermost knots are left out: the largest, then the smallest, and so on.
    side = -1
    while not determined(with_ends()):
        inner.pop(side)
        side = -1 - side
    t = np.array(with_ends())
    design = interpolate.BSpline(t, np.eye(len(t) - p - 1), p)
    cf = np.linalg.lstsq(design((x - a) / w), y, rcond=None)[0]
    return design(np.minimum((grid - a) / w, 1.0)) @ cf";

/// Shared spline driver loop evaluating all datasets onto a common X grid.
const SPLINE_RUN_PY: &str = r"x_all = col_nums('X')
curves = []
for ycs in SET_COLS:
    ym = np.column_stack([col_nums(c) for c in ycs])
    xs, ys = [], []
    for i, xv in enumerate(x_all):
        if not math.isfinite(xv):
            continue
        vv = ym[i][np.isfinite(ym[i])]
        if len(vv) == 0:
            continue
        if SMOOTHING_MODE:
            xs.extend([float(xv)] * len(vv))
            ys.extend(vv.tolist())
        else:
            xs.append(float(xv))
            ys.append(float(vv[0] + np.mean(vv - vv[0])))
    if len(xs) < 2:
        continue
    xa, ya = np.array(xs, dtype=float), np.array(ys, dtype=float)
    order = np.argsort(xa, kind='stable')
    xa, ya = xa[order], ya[order]
    if not SMOOTHING_MODE:
        ux, inv = np.unique(xa, return_inverse=True)
        ya = np.array([float(np.mean(ya[inv == idx])) for idx in range(len(ux))], dtype=float)
        xa = ux
    if len(xa) < 2:
        continue
    grid = np.linspace(xa[0], xa[-1], N_PTS)
    try:
        vals = eval_curve(xa, ya, grid)
    except Exception:
        vals = None
    if vals is not None:
        curves.append((grid, np.asarray(vals, dtype=float)))
lo = min(float(c[0][0]) for c in curves)
hi = max(float(c[0][-1]) for c in curves)
xc = np.linspace(lo, hi, N_PTS)
results['nsub'] = 1.0
results['ndatasets'] = float(len(curves))
for r, xv in enumerate(xc):
    results[f'x.{r}'] = float(xv)
for d, (cg, cv) in enumerate(curves):
    a, b = float(cg[0]), float(cg[-1])
    tol = 1e-12 * max(abs(b - a), 1.0)
    for r, xv in enumerate(xc):
        if a - tol <= xv <= b + tol:
            yv = linear_interp(cg, cv, min(max(float(xv), a), b))
        else:
            yv = float('nan')
        results[f'y.{d}.0.{r}'] = yv";

/// Checks sampled rows of a single-subcolumn XY output table (`x.r`, `y.d.0.r`).
pub(crate) fn check_xy_output(s: &mut PyScript, out_tab: &DataTable, max_rows: usize) {
    let nr = out_tab.n_rows;
    let step = (nr / max_rows.max(1)).max(1);
    for r in (0..nr).step_by(step).chain((nr > 1).then(|| nr - 1)) {
        if r > 0 && r == nr - 1 && (nr - 1).is_multiple_of(step) {
            continue;
        }
        if let Some(xv) = out_tab.x_value(r) {
            s.check(format!("X[{r}]"), format!("results['x.{r}']"), Some(xv));
        }
        for d in 0..out_tab.datasets.len() {
            if let Some(yv) = out_tab.value(d, 0, r) {
                s.check_tol(
                    format!("{}[{r}]", out_tab.datasets[d].title),
                    format!("results['y.{d}.0.{r}']"),
                    Some(yv),
                    1e-5,
                    1e-8,
                );
            }
        }
    }
}

/// Emits the Python curve evaluator matching `method`.
fn emit_spline_method(s: &mut PyScript, method: &str, knots: usize, smoothing: f64) {
    s.code(LINEAR_INTERP_PY);
    match method {
        "akima" => s.code(AKIMA_PY),
        "lowess" => {
            s.code(&format!("SMOOTHING = {}", pynum(smoothing)));
            s.code(LOWESS_PY);
        }
        "smoothing" => {
            s.code(&format!("KNOTS = {knots}"));
            s.code(SMOOTHING_SPLINE_PY);
        }
        "segments" => {
            s.code(
                "def eval_curve(x, y, grid):\n\
                 \x20   return np.array([linear_interp(x, y, float(v)) for v in grid], dtype=float)",
            );
        }
        _ => {
            s.code(
                "from scipy import interpolate\n\
                 def eval_curve(x, y, grid):\n\
                 \x20   if len(x) == 2:\n\
                 \x20       return np.array([linear_interp(x, y, float(v)) for v in grid], dtype=float)\n\
                 \x20   return interpolate.CubicSpline(x, y, bc_type='natural')(grid)",
            );
        }
    }
}

/// Exports a spline / LOWESS curve analysis to CSV + Python.
pub(crate) fn export_spline(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    if sets.is_empty() {
        return Err(PyExportError::Data("Spline/LOWESS needs at least one XY data set.".into()));
    }
    let method = ctx.s("method", "cubic");
    let smoothing_mode = matches!(method, "lowess" | "smoothing");
    let n_pts = (ctx.f("points", 200.0).round() as usize).clamp(10, 5000);
    let knots = (ctx.f("knots", 4.0).round() as usize).max(1);
    let smooth_frac = ctx.f("smoothing", 0.33);
    let mut s = ctx.script("Spline / LOWESS", "Spline / LOWESS");
    s.section("Spline ou courbe LOWESS", "Spline or LOWESS curve");
    s.note(
        "Lissage ou interpolation de chaque série XY sur une grille commune (spline cubique \
         naturelle SciPy, Akima, LOWESS, spline de lissage ou segments).",
        "Smoothing or interpolation of each XY data set on a common grid (SciPy natural cubic \
         spline, Akima, LOWESS, smoothing spline, or line segments).",
    );
    emit_spline_method(&mut s, method, knots, smooth_frac);
    let col_lists: Vec<String> = sets.iter().map(|st| pystr_list(&st.columns)).collect();
    s.code(&format!(
        "SET_COLS = [{}]\nSMOOTHING_MODE = {}\nN_PTS = {n_pts}",
        col_lists.join(", "),
        pybool(smoothing_mode),
    ));
    s.code(SPLINE_RUN_PY);
    if let Some(out) = ctx.book().book.outputs.first() {
        check_xy_output(&mut s, &out.table, 25);
    }
    Ok(Export { script: s.finish(), data })
}

/// Parses `"key = value"` parameter overrides for `plot_function`.
fn parse_kv(text: &str) -> Vec<(String, f64)> {
    text.lines()
        .filter_map(|line| {
            let (k, v) = line.split_once('=')?;
            let val = v.trim().parse::<f64>().ok()?;
            val.is_finite().then(|| (k.trim().to_ascii_lowercase(), val))
        })
        .collect()
}

/// Evaluates `model_fn` over the X grid with optional 1st/2nd derivatives or trapezoidal integral.
const PLOT_FN_RUN_PY: &str = r"xs = col_nums('X')
def deriv_num(x, y):
    m = len(x)
    out = np.full(m, np.nan, dtype=float)
    if m < 2:
        return out
    out[0] = (y[1] - y[0]) / (x[1] - x[0])
    out[-1] = (y[-1] - y[-2]) / (x[-1] - x[-2])
    if m > 2:
        out[1:-1] = (y[2:] - y[:-2]) / (x[2:] - x[:-2])
    return out

cols = []
for pv in RUNS:
    ys = np.broadcast_to(np.asarray(model_fn(xs, pv), dtype=float), xs.shape).copy()
    cols.append(ys)
    if DERIV_MODE == 'd1':
        cols.append(deriv_num(xs, ys))
    elif DERIV_MODE == 'd2':
        cols.append(deriv_num(xs, deriv_num(xs, ys)))
    elif DERIV_MODE == 'integral':
        ig = np.zeros(len(xs), dtype=float)
        acc = 0.0
        for i in range(1, len(xs)):
            acc += 0.5 * (xs[i] - xs[i - 1]) * (ys[i] + ys[i - 1])
            ig[i] = acc
        cols.append(ig)

results['nsub'] = 1.0
results['ndatasets'] = float(len(cols))
for r, xv in enumerate(xs):
    results[f'x.{r}'] = float(xv)
for d, col in enumerate(cols):
    for r, yv in enumerate(col):
        results[f'y.{d}.0.{r}'] = float(yv)";

/// Exports a `plot_function` results sheet to CSV (X grid) + Python using `Equation::to_py_function`.
pub(crate) fn export_plot_function(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (eq, eq_name) =
        variance_analysis::resolve_equation(ctx.input, "equation", "custom_equation")
            .map_err(|e| PyExportError::Data(e.to_string()))?;
    let a = ctx.f("x_start", -5.0);
    let b = ctx.f("x_end", 5.0);
    let n = (ctx.f("segments", 200.0).round() as usize).clamp(2, 10000);
    let kv = parse_kv(ctx.s("values", ""));
    let pnames = eq.parameters();
    let base_p: Vec<f64> = pnames
        .iter()
        .map(|pn| {
            let low = pn.to_ascii_lowercase();
            kv.iter().find(|(k, _)| *k == low).map_or(1.0, |(_, v)| *v)
        })
        .collect();
    let fp = ctx.s("family_param", "").trim().to_ascii_lowercase();
    let fv: Vec<f64> = ctx
        .s("family_values", "")
        .split([',', ';'])
        .filter_map(|t| t.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .collect();
    let fp_idx = if !fp.is_empty() && !fv.is_empty() {
        pnames.iter().position(|pn| pn.to_ascii_lowercase() == fp)
    } else {
        None
    };
    let runs: Vec<Vec<f64>> = match fp_idx {
        Some(idx) => fv
            .iter()
            .map(|&v| {
                let mut p = base_p.clone();
                p[idx] = v;
                p
            })
            .collect(),
        None => vec![base_p],
    };
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["X".into()]);
    for i in 0..=n {
        csv.row(&[CsvField::Num(Some(a + (b - a) * (i as f64) / (n as f64)))]);
    }
    let data = csv.finish();
    let mut s = ctx.script("Courbe d'une fonction", "Plot a function");
    s.section("Évaluation de la fonction", "Evaluating the function");
    s.note(
        &format!("Équation « {eq_name} » traduite en NumPy/SciPy et évaluée sur la grille X."),
        &format!("Equation \"{eq_name}\" translated to NumPy/SciPy and evaluated on the X grid."),
    );
    s.code("np.seterr(all='ignore')");
    s.code(&eq.to_py_function("model_fn"));
    let run_vecs: Vec<String> = runs.iter().map(|r| pynum_list(r, 4)).collect();
    s.code(&format!(
        "RUNS = [{}]\nDERIV_MODE = {}",
        run_vecs.join(", "),
        pystr(ctx.s("derivative", "none")),
    ));
    s.code(PLOT_FN_RUN_PY);
    if let Some(out) = ctx.book().book.outputs.first() {
        check_xy_output(&mut s, &out.table, 25);
    }
    Ok(Export { script: s.finish(), data })
}
