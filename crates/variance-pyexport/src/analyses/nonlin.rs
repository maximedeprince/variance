//! Nonlinear regression (curve fitting) and standard-curve interpolation: translates any
//! library or custom equation (explicit, implicit, or differential) into `NumPy`/`SciPy` via
//! [`variance_expr::Equation::to_py_function`], fits with Levenberg-Marquardt, computes
//! asymptotic or profile-likelihood confidence intervals, and interpolates unknowns.

use super::{Ctx, XyColumns, xy_wide_csv};
use crate::script::{PyScript, find, interval, num, pybool, pynum, pynum_list, pystr, pystr_list};
use crate::{Export, PyExportError};
use variance_analysis::NonlinInfo;
use variance_core::results::{ResultValue, RowStyle};

/// Levenberg-Marquardt optimizer and optional standard-curve root finder.
const LM_PY: &str = r"def weight_resid(x, y, f):
    if WEIGHTING == 'rel':
        return (y - f) / np.abs(f)
    if WEIGHTING == 'powk':
        return (y - f) / np.power(np.abs(f), WEIGHT_K / 2.0)
    if WEIGHTING == 'invx':
        return (y - f) / np.sqrt(np.abs(x))
    if WEIGHTING == 'invx2':
        return (y - f) / np.abs(x)
    return y - f

def lm_fit(t0, lo, hi, resid_fn, free=None, maxit=1000):
    th = np.minimum(np.maximum(np.asarray(t0, dtype=float), lo), hi)
    if free is None:
        idx_f = np.arange(len(th))
    else:
        idx_f = np.flatnonzero(np.asarray(free, dtype=bool))
    nf = len(idx_f)
    r = resid_fn(th)
    if not np.all(np.isfinite(r)):
        return None
    ss = float(np.sum(r * r))
    if nf == 0:
        return dict(th=th, ss=ss, r=r, J=np.zeros((len(r), 0)))
    def jac_f(t):
        # Central differences kept within the bounds; as in Variance, a column stays zero
        # where the residuals cannot be computed.
        J = np.zeros((len(r), nf), dtype=float)
        for j, k in enumerate(idx_f):
            h = 1e-6 * max(abs(t[k]), 1e-6)
            tp, tm = t.copy(), t.copy()
            tp[k] = min(hi[k], t[k] + h)
            tm[k] = max(lo[k], t[k] - h)
            rp, rm = resid_fn(tp), resid_fn(tm)
            if tp[k] > tm[k] and np.all(np.isfinite(rp)) and np.all(np.isfinite(rm)):
                J[:, j] = (rp - rm) / (tp[k] - tm[k])
        return J
    J = jac_f(th)
    lam, small = 1e-3, 0
    for _ in range(maxit):
        A, g, improved = J.T @ J, -(J.T @ r), False
        while lam < 1e16:
            d = np.diag(A).copy()
            d[~(d > 0.0)] = 1.0
            try:
                step = np.linalg.solve(A + lam * np.diag(d), g)
            except np.linalg.LinAlgError:
                lam *= 10.0
                continue
            if not np.all(np.isfinite(step)):
                lam *= 10.0
                continue
            cand = th.copy()
            cand[idx_f] = np.minimum(np.maximum(th[idx_f] + step, lo[idx_f]), hi[idx_f])
            rc = resid_fn(cand)
            if np.all(np.isfinite(rc)):
                sn = float(np.sum(rc * rc))
                if sn <= ss:
                    rel = (ss - sn) / max(ss, 1e-300)
                    ms = float(np.max(np.abs(cand[idx_f] - th[idx_f]) / np.maximum(np.abs(th[idx_f]), 1e-10)))
                    th, r, ss = cand, rc, sn
                    lam = max(lam / 10.0, 1e-12)
                    improved = True
                    small = small + 1 if (rel < TOL or ms < 1e-12 or ss < 1e-300) else 0
                    break
            lam *= 10.0
        if not improved or small >= 2:
            break
        J = jac_f(th)
    return dict(th=th, ss=ss, r=r, J=jac_f(th))";

/// Standard-curve root finder matching Variance's 400-interval scan + Brent refinement.
const INTERP_PY: &str = r"from scipy import optimize

def interp_solve(fn, lo, hi):
    span = max(abs(hi - lo), 1e-12)
    a, b = lo - 0.1 * span, hi + 0.1 * span
    px, pv = a, float(fn(a))
    for i in range(1, 401):
        xx = a + (b - a) * i / 400.0
        vv = float(fn(xx))
        if math.isfinite(pv) and math.isfinite(vv) and pv * vv <= 0.0:
            if pv == 0.0:
                return px
            if vv == 0.0:
                return xx
            return float(optimize.brentq(fn, px, xx, xtol=1e-14))
        px, pv = xx, vv
    return float('nan')";

/// Profile-likelihood bound: steps outward from the best fit, then bisection. The sum of squares
/// can have several valleys: where a bound is about to be placed, the others are looked for, as in
/// Variance.
const PROFILE_BOUND_PY: &str = r"def profile_bound(i, direction, th, se, lo_b, hi_b, resid_g, target, fq, curves, near):
    nf = len(th)
    free_i = np.arange(nf) != i
    others = np.flatnonzero(free_i)
    step0 = se[i] if (math.isfinite(se[i]) and se[i] > 0.0) else max(abs(th[i]), 1.0) * 0.1
    reach = 100.0 * math.sqrt(fq) * se[i]
    if not (math.isfinite(reach) and reach > 0.0):
        reach = float('inf')
    def changed(t, j, value):
        t = t.copy()
        t[j] = value
        return t
    def lost(val, t):
        # A refit does not count when another parameter is so large that adding val to it loses
        # its digits.
        size = max(abs(val), step0)
        huge = free_i & (np.abs(t) > 1e13 * size)
        if not huge.any():
            return False
        here, moved = resid_g(t), resid_g(changed(t, i, val + 1e-3 * size))
        if not np.all(np.abs(here - moved) <= 1e-12 * np.maximum(np.abs(here), 1.0)):
            return False
        r = resid_g(np.where(huge, t * 1e-6, t))
        return not np.sum(r * r) < target
    def below(f):
        return f is not None and f['ss'] < target
    def refit(val, start, free=free_i, maxit=1000):
        f = lm_fit(changed(start, i, val), lo_b, hi_b, resid_g, free, maxit)
        return None if below(f) and lost(val, f['th']) else f
    def other_valley(val, inside):
        # Another valley below the target at val: each other parameter of the same data sets is
        # scanned, and the lowest points of the scan start a full refit.
        for j in near:
            free_j = free_i & (np.arange(nf) != j)
            scan = [refit(val, changed(th, j, th[j] * k), free_j, 100)
                    for k in (-10.0, -3.0, -1.0, -0.3, -0.1, -0.03, -0.01, 0.01, 0.03, 0.1, 0.3, 1.0, 3.0, 10.0)]
            ss = [float('inf')] + [float('inf') if f is None else f['ss'] for f in scan] + [float('inf')]
            starts = [f['th'] for k, f in enumerate(scan, 1)
                      if f is not None and math.isfinite(ss[k]) and ss[k] <= min(ss[k - 1], ss[k + 1])]
            starts += [changed(inside, j, inside[j] * k) for k in (10.0, 0.1, -0.1, -1.0, -10.0)]
            for s0 in starts:
                f = refit(val, s0, maxit=100)
                if below(f):
                    return f
        return None
    def follow(start, val, inside):
        # The refit at val reached by small steps, to stay in a narrow valley.
        for k in range(1, 17):
            f = refit(start + (val - start) * k / 16.0, inside)
            if not below(f):
                return None
            inside = f['th']
        return f
    def ill_conditioned(t):
        # After a change of valley, a crossing found where the curve amplifies the rounding of a
        # parameter 1e7 times is arbitrary.
        return any(np.any(np.abs(g - f) > 1e7 * 1e-9 * np.max(np.abs(f)))
                   for j in others for f, g in zip(curves(t), curves(changed(t, j, t[j] * (1.0 + 1e-9)))))
    unknown = direction * float('inf')
    prev, inside, step, growth, wary = th[i], th.copy(), step0, 1.6, False
    for _ in range(40):
        last = step >= reach
        cand = th[i] + direction * min(step, reach)
        if cand < lo_b[i] or cand > hi_b[i]:
            return unknown
        f = refit(cand, inside)
        if wary and not below(f):
            f = follow(prev, cand, inside) or other_valley(cand, inside)
        if below(f):
            if last:
                return unknown
            inside, prev, step, growth = f['th'], cand, step * growth, min(2.0 * growth - 1.0, 1.6)
            continue
        a, b = prev, cand
        for _ in range(40):
            m = 0.5 * (a + b)
            f = refit(m, inside)
            if below(f):
                a, inside = m, f['th']
            else:
                b = m
            if abs(b - a) <= 1e-7 * max(abs(m), 1e-12):
                break
        f = refit(b, inside)
        if not below(f):
            lower = other_valley(b, inside)
            if lower is None:
                return unknown if f is None or (wary and ill_conditioned(inside)) else 0.5 * (a + b)
            f = lower
        if abs(b - th[i]) >= reach:
            return unknown
        inside, prev, step, growth, wary = f['th'], b, 1.05 * abs(b - th[i]), 1.1, True
    return unknown";

/// Post-fit helper: covariance, asymptotic or profile-likelihood CI, goodness of fit, and optional
/// unknown interpolation for one fitted group.
const GROUP_RUN_PY: &str = r"def run_group(g_cols, g_names, idx_mat, fix_mat, th0, lo_b, hi_b, pn, with_interp):
    np_eq = len(pn)
    g_sets = []
    x_all = col_nums('X')
    for ycs in g_cols:
        ym = np.column_stack([col_nums(c) for c in ycs])
        xx, yy = [], []
        for i, xv in enumerate(x_all):
            if not math.isfinite(xv) or xv < RMIN or xv > RMAX:
                continue
            vv = ym[i][np.isfinite(ym[i])]
            if len(vv) == 0:
                continue
            if MEANS:
                xx.append(float(xv))
                yy.append(float(np.mean(vv)))
            else:
                xx.extend([float(xv)] * len(vv))
                yy.extend(vv.tolist())
        g_sets.append((np.array(xx, dtype=float), np.array(yy, dtype=float)))
    for nm, (sx, sy) in zip(g_names, g_sets):
        results[f'n_x.{nm}'] = float(len(np.unique(sx)))
        results[f'n_y.{nm}'] = float(len(sy))
    def local_p(th, si):
        return np.array([fix_mat[si][q] if idx_mat[si][q] is None else th[idx_mat[si][q]] for q in range(np_eq)], dtype=float)
    def resid_g(th):
        return np.concatenate([weight_resid(sx, sy, model_fn(sx, local_p(th, si))) for si, (sx, sy) in enumerate(g_sets)])
    n_tot = sum(len(sy) for _, sy in g_sets)
    nf = len(th0)
    fit_g = lm_fit(th0, lo_b, hi_b, resid_g) if n_tot > nf else None
    converged = False
    if fit_g is not None and nf > 0 and np.all(np.isfinite(fit_g['J'])):
        _, R, piv = linalg.qr(fit_g['J'], mode='economic', pivoting=True)
        diag_r = np.abs(np.diag(R))
        if len(diag_r) == nf and diag_r[0] > 0.0 and np.all(diag_r > 1e-12 * diag_r[0]):
            th, ss, dof = fit_g['th'], fit_g['ss'], n_tot - nf
            Rinv = linalg.solve_triangular(R, np.eye(nf))
            Ai_p = Rinv @ Rinv.T
            Ai = np.empty((nf, nf), dtype=float)
            Ai[np.ix_(piv, piv)] = Ai_p
            with np.errstate(all='ignore'):
                dep = 1.0 - 1.0 / (np.sum(fit_g['J'] ** 2, axis=0) * np.diag(Ai))
            yall = np.concatenate([sy for _, sy in g_sets])
            y_ss = float(np.sum((yall - np.mean(yall)) ** 2))
            if not (np.any(dep > 0.9999) or ss <= 1e-20 * y_ss):
                converged = True
    for nm in g_names:
        results[f'converged.{nm}'] = 1.0 if converged else 0.0
    if not converged:
        return
    se = np.sqrt(np.maximum(0.0, np.diag(Ai) * ss / dof))
    ci = np.full((nf, 2), np.nan)
    if SYMMETRIC:
        tq = float(stats.t.ppf(0.5 + CONF / 2.0, dof))
        ci[:, 0], ci[:, 1] = th - tq * se, th + tq * se
    else:
        fq = float(stats.f.ppf(CONF, 1, dof))
        target = ss * (1.0 + fq / dof)
        def curves(t):
            return [model_fn(sx, local_p(t, si)) for si, (sx, _) in enumerate(g_sets)]
        for i in range(nf):
            near = sorted({k for row in idx_mat if i in row for k in row if k is not None and k != i})
            for side, direction in enumerate((-1.0, 1.0)):
                ci[i, side] = profile_bound(i, direction, th, se, lo_b, hi_b, resid_g, target, fq, curves, near)
    kk = nf + 1
    aicc = n_tot * np.log(ss / n_tot) + 2.0 * kk + 2.0 * kk * (kk + 1) / np.float64(n_tot - kk - 1)
    for si, (nm, (sx, sy)) in enumerate(zip(g_names, g_sets)):
        for q, pname in enumerate(pn):
            fi = idx_mat[si][q]
            if fi is None:
                continue
            results[f'b_{pname}.{nm}'] = float(th[fi])
            results[f'se_{pname}.{nm}'] = float(se[fi])
            results[f'ci_lo_{pname}.{nm}'] = float(ci[fi, 0])
            results[f'ci_hi_{pname}.{nm}'] = float(ci[fi, 1])
        e = sy - model_fn(sx, local_p(th, si))
        results[f'df.{nm}'] = float(dof)
        results[f'ss.{nm}'] = float(ss)
        results[f'syx.{nm}'] = math.sqrt(ss / dof)
        results[f'aicc.{nm}'] = float(aicc)
        with np.errstate(all='ignore'):
            results[f'r2.{nm}'] = float(1.0 - np.sum(e * e) / np.sum((sy - np.mean(sy)) ** 2))
    if with_interp:
        # Every data set of the group, on its own curve (shared parameters included).
        for si, (ycs, nm, st) in enumerate(zip(g_cols, g_names, g_sets)):
            interpolate_set(ycs, nm, st, si, th, local_p, Ai, ss, dof)";

/// Standard-curve interpolation of the rows whose X is empty, on the curve of data set `si` of
/// its group (the band uses the covariance of every free parameter of the group).
const INTERP_SET_PY: &str = r"def interpolate_set(ycs, nm, st, si, th, local_p, Ai, ss, dof):
    sx, _ = st
    lo_x, hi_x = float(np.min(sx)), float(np.max(sx))
    V_p = Ai * ss / dof
    tq = float(stats.t.ppf(0.5 + CONF / 2.0, max(dof, 1)))
    nf = len(th)
    def curve_g(xx):
        f0 = float(model_fn(xx, local_p(th, si)))
        gg = np.empty(nf, dtype=float)
        for j in range(nf):
            h = 1e-6 * max(abs(th[j]), 1e-6)
            tp, tm = th.copy(), th.copy()
            tp[j] += h
            tm[j] -= h
            gg[j] = (float(model_fn(xx, local_p(tp, si))) - float(model_fn(xx, local_p(tm, si)))) / (2.0 * h)
        return f0, tq * math.sqrt(max(0.0, float(gg @ V_p @ gg)))
    x_all = col_nums('X')
    ym = np.column_stack([col_nums(c) for c in ycs])
    for i, xv in enumerate(x_all):
        if math.isfinite(xv):
            continue
        vv = ym[i][np.isfinite(ym[i])]
        if len(vv) == 0:
            continue
        uy = float(vv[0] + np.mean(vv - vv[0]))
        rl = raw_cols['Row'][i]
        x0 = interp_solve(lambda xx: float(model_fn(xx, local_p(th, si))) - uy, lo_x, hi_x)
        results[f'iy.{nm}.{rl}'] = uy
        results[f'ix.{nm}.{rl}'] = x0
        if not math.isfinite(x0):
            results[f'ix_lo.{nm}.{rl}'] = float('nan')
            results[f'ix_hi.{nm}.{rl}'] = float('nan')
        else:
            a = interp_solve(lambda xx: (lambda fg: fg[0] + fg[1] - uy)(curve_g(xx)), lo_x, hi_x)
            b = interp_solve(lambda xx: (lambda fg: fg[0] - fg[1] - uy)(curve_g(xx)), lo_x, hi_x)
            if not (math.isfinite(a) and math.isfinite(b)):
                results[f'ix_lo.{nm}.{rl}'] = float('-inf')
                results[f'ix_hi.{nm}.{rl}'] = float('inf')
            else:
                results[f'ix_lo.{nm}.{rl}'] = min(a, b, x0)
                results[f'ix_hi.{nm}.{rl}'] = max(a, b, x0)";

/// Emits the Python call fitting one group of data sets.
fn emit_group_call(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    info: &NonlinInfo,
    g_idx: usize,
    set_cols: &[XyColumns],
    with_interp: bool,
) {
    let grp = &info.groups[g_idx];
    let np = info.param_names.len();
    let ng = grp.sets.len();
    let tab_cols = ctx.book().columns("Main results");
    let mut idx_rows = Vec::with_capacity(ng);
    let mut fix_rows = Vec::with_capacity(ng);
    for si in 0..ng {
        let mut ir = Vec::with_capacity(np);
        let mut fr = Vec::with_capacity(np);
        for q in 0..np {
            match grp.mapping[si][q] {
                Ok(fi) => {
                    ir.push(fi.to_string());
                    fr.push("float('nan')".into());
                }
                Err(v) => {
                    ir.push("None".into());
                    fr.push(pynum(v));
                }
            }
        }
        idx_rows.push(format!("[{}]", ir.join(", ")));
        fix_rows.push(format!("[{}]", fr.join(", ")));
    }
    let col_lists: Vec<String> = grp
        .sets
        .iter()
        .map(|&si| {
            let ds_pos =
                ctx.input.datasets.iter().position(|&d| d == info.sets[si].dataset).unwrap_or(si);
            pystr_list(&set_cols[ds_pos].columns)
        })
        .collect();
    let set_names: Vec<String> = grp
        .sets
        .iter()
        .map(|&si| tab_cols.get(si).cloned().unwrap_or_else(|| info.sets[si].name.clone()))
        .collect();
    let lo_v: Vec<f64> = grp.bounds.iter().map(|b| b.0).collect();
    let hi_v: Vec<f64> = grp.bounds.iter().map(|b| b.1).collect();
    s.code(&format!(
        "run_group(\n\
         \x20   [{col_lists}], {g_names},\n\
         \x20   [{idx_rows}], [{fix_rows}],\n\
         \x20   np.array({th0}, dtype=float), np.array({lo_b}, dtype=float), np.array({hi_b}, dtype=float),\n\
         \x20   {pn}, {with_interp},\n\
         )",
        col_lists = col_lists.join(", "),
        g_names = pystr_list(&set_names),
        idx_rows = idx_rows.join(", "),
        fix_rows = fix_rows.join(", "),
        th0 = pynum_list(&grp.initial, 4),
        lo_b = pynum_list(&lo_v, 4),
        hi_b = pynum_list(&hi_v, 4),
        pn = pystr_list(&info.param_names),
        with_interp = pybool(with_interp),
    ));
}

/// Absolute tolerance of a value that the fit knows to a fraction of its standard error `se`, at
/// least `least`: the fit stops near the minimum, not on it, so a value close to zero has few
/// correct digits.
fn fit_tolerance(se: Option<f64>, least: f64) -> f64 {
    se.filter(|v| v.is_finite()).map_or(least, |v| least.max(1e-5 * v.abs()))
}

/// Half-width of an interval, when both limits are finite.
fn half_width(lo: Option<f64>, hi: Option<f64>) -> Option<f64> {
    Some(0.5 * (hi? - lo?)).filter(|v| v.is_finite())
}

/// Checks fitted nonlinear parameters, SEs, CIs, GOF, and optional interpolated unknowns.
fn check_nonlin(ctx: &Ctx<'_>, s: &mut PyScript, info: &NonlinInfo) {
    let book = ctx.book();
    let tab = book.rows("Main results");
    let cols = book.columns("Main results");
    let best = book.section("Main results", "Fitted parameters");
    let se_sec = book.section("Main results", "Std. Error");
    let ci_sec = book.section_prefix("Main results", &ctx.ci_label());
    let gof = book.section("Main results", "Goodness of Fit");
    let pts = book.section("Main results", "Number of points");
    let status = find(tab, "Status");
    let tol = 1e-4;
    // Data sets whose fit Variance reports as "Converged": the script reproduces only those,
    // so the other ones (ambiguous, perfect fit, constraint hit…) are checked on their counts.
    let mut converged_sets: Vec<&str> = Vec::new();
    for (j, set) in cols.iter().enumerate() {
        let key = |q: &str| format!("results[{}]", pystr(&format!("{q}.{set}")));
        let converged = matches!(
            status.and_then(|r| r.cells.get(j)),
            Some(ResultValue::Text(t)) if t == "Converged"
        );
        s.check(format!("{set}: X values"), key("n_x"), num(find(pts, "X values"), j));
        s.check(format!("{set}: Y values"), key("n_y"), num(find(pts, "Y values analyzed"), j));
        if !converged {
            continue;
        }
        converged_sets.push(set.as_str());
        for n in &info.param_names {
            if !matches!(find(best, n).and_then(|r| r.cells.get(j)), Some(ResultValue::Number(_))) {
                continue;
            }
            let se = num(find(se_sec, n), j);
            s.check_tol(
                format!("{set}: {n}"),
                key(&format!("b_{n}")),
                num(find(best, n), j),
                tol,
                fit_tolerance(se, 1e-8),
            );
            s.check_tol(
                format!("{set}: SE({n})"),
                key(&format!("se_{n}")),
                num(find(se_sec, n), j),
                1e-3,
                1e-8,
            );
            let (lo, hi) = interval(find(ci_sec, n), j);
            if lo.is_some_and(f64::is_finite) {
                s.check_tol(
                    format!("{set}: CI({n}) lower"),
                    key(&format!("ci_lo_{n}")),
                    lo,
                    1e-3,
                    fit_tolerance(se, 1e-6),
                );
            }
            if hi.is_some_and(f64::is_finite) {
                s.check_tol(
                    format!("{set}: CI({n}) upper"),
                    key(&format!("ci_hi_{n}")),
                    hi,
                    1e-3,
                    fit_tolerance(se, 1e-6),
                );
            }
        }
        s.check(format!("{set}: df"), key("df"), num(find(gof, "Degrees of Freedom"), j));
        s.check_tol(format!("{set}: R²"), key("r2"), num(find(gof, "R squared"), j), tol, 1e-6);
        s.check_tol(
            format!("{set}: SS"),
            key("ss"),
            num(find(gof, "Sum of Squares"), j),
            tol,
            1e-10,
        );
        s.check_tol(format!("{set}: Sy.x"), key("syx"), num(find(gof, "Sy.x"), j), tol, 1e-8);
        s.check_tol(format!("{set}: AICc"), key("aicc"), num(find(gof, "AICc"), j), tol, 1e-6);
    }
    check_interpolated(ctx, s, &converged_sets);
}

/// Checks interpolated X values and their confidence intervals when present, for the data
/// sets of `converged_sets` only (the script does not interpolate on a fit it rejects).
fn check_interpolated(ctx: &Ctx<'_>, s: &mut PyScript, converged_sets: &[&str]) {
    let itab = ctx.book().rows("Interpolated X values");
    let mut cur_set = String::new();
    for r in itab {
        if r.style == RowStyle::Header {
            cur_set = r.label.clone();
            continue;
        }
        if !converged_sets.contains(&cur_set.as_str()) {
            continue;
        }
        let k = |q: &str| format!("results[{}]", pystr(&format!("{q}.{cur_set}.{}", r.label)));
        s.check(format!("{cur_set} ({}): Y", r.label), k("iy"), num(Some(r), 0));
        let (lo, hi) = interval(Some(r), 2);
        let half = half_width(lo, hi);
        s.check_tol(
            format!("{cur_set} ({}): interpolated X", r.label),
            k("ix"),
            num(Some(r), 1),
            1e-3,
            fit_tolerance(half, 1e-6),
        );
        let near = fit_tolerance(half, 1e-5);
        s.check_tol(format!("{cur_set} ({}): CI X lower", r.label), k("ix_lo"), lo, 1e-2, near);
        s.check_tol(format!("{cur_set} ({}): CI X upper", r.label), k("ix_hi"), hi, 1e-2, near);
    }
}

/// Exports a nonlinear regression or standard-curve interpolation to CSV + Python.
pub(crate) fn export_nonlin(ctx: &Ctx<'_>, is_interp: bool) -> Result<Export, PyExportError> {
    let method = ctx.s("method", "ls");
    if method != "ls" {
        return Err(PyExportError::OptionNotCovered(format!(
            "nonlinear regression fitting method '{method}'"
        )));
    }
    let weighting = ctx.s("weighting", "none");
    if weighting == "sd" {
        return Err(PyExportError::OptionNotCovered(
            "1/SD² weighting in nonlinear regression".into(),
        ));
    }
    if ctx.s("outliers", "none") == "eliminate" {
        return Err(PyExportError::OptionNotCovered(
            "ROUT outlier elimination in nonlinear regression".into(),
        ));
    }
    let info = variance_analysis::nonlin_info(ctx.input)
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    let with_interp = is_interp || ctx.b("interpolate", is_interp);
    let (data, set_cols) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, true, with_interp);
    let rmin =
        variance_core::table::parse_number(ctx.s("range_min", "")).unwrap_or(f64::NEG_INFINITY);
    let rmax = variance_core::table::parse_number(ctx.s("range_max", "")).unwrap_or(f64::INFINITY);
    let tol = match ctx.s("strict", "medium") {
        "quick" => 1e-4,
        "strict" => 1e-15,
        _ => 1e-12,
    };
    let (fr, en) = if is_interp {
        ("Interpolation sur une courbe étalon", "Standard curve interpolation")
    } else {
        ("Régression non linéaire", "Nonlinear regression")
    };
    let mut s = ctx.script(fr, en);
    s.section("Modèle et algorithme d'ajustement", "Model and fitting algorithm");
    s.note(
        &format!(
            "Équation « {} » traduite en NumPy/SciPy, puis ajustée par Levenberg-Marquardt \
             (dérivées numériques centrées, pas h = 1e-6·max(|θ|, 1e-6)).",
            info.name
        ),
        &format!(
            "Equation \"{}\" translated to NumPy/SciPy, then fitted with Levenberg-Marquardt \
             (central finite differences, step h = 1e-6·max(|θ|, 1e-6)).",
            info.name
        ),
    );
    s.code("from scipy import linalg\nnp.seterr(all='ignore')");
    s.code(&info.eq.to_py_function("model_fn"));
    s.code(&format!(
        "WEIGHTING = {}\nWEIGHT_K = {}\nCONF = {}\nTOL = {}\nSYMMETRIC = {}\nMEANS = {}\nRMIN = {}\nRMAX = {}",
        pystr(weighting),
        pynum(ctx.f("weight_k", 1.0)),
        pynum(ctx.conf()),
        pynum(tol),
        pybool(ctx.s("ci_method", "profile") != "profile"),
        pybool(ctx.s("replicates", "each") == "mean"),
        pynum(rmin),
        pynum(rmax),
    ));
    s.code(LM_PY);
    if ctx.s("ci_method", "profile") == "profile" {
        s.code(PROFILE_BOUND_PY);
    }
    if with_interp {
        s.code(INTERP_PY);
        s.code(INTERP_SET_PY);
    }
    s.code(GROUP_RUN_PY);
    s.section("Ajustement des séries", "Fitting the data sets");
    for g_idx in 0..info.groups.len() {
        emit_group_call(ctx, &mut s, &info, g_idx, &set_cols, with_interp);
    }
    check_nonlin(ctx, &mut s, &info);
    Ok(Export { script: s.finish(), data })
}
