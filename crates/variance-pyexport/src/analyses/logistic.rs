//! Simple and multiple binary logistic regression (binomial GLM with logit link via IRLS on
//! standardized predictors, Fisher information covariance, odds ratios, pseudo-R²,
//! Hosmer-Lemeshow goodness of fit, ROC AUC, classification table, and nested model comparison).

use super::multireg::{terms_py, variables_csv};
use super::{Ctx, xy_wide_csv};
use crate::script::{PyScript, find, interval, num, pynum, pystr, pystr_list};
use crate::{Export, PyExportError};
use std::collections::HashMap;
use variance_core::results::{ResultValue, RowStyle};

/// Shared binomial logistic IRLS solver (`NumPy` / `SciPy`) matching Variance's standardized
/// Householder QR iterations, step halving, tiny-coefficient zeroing, and separation detection.
const LOGISTIC_FIT_PY: &str = r"from scipy import linalg, special

def shift(u):
    return float(u[0] + np.mean(u - u[0]))

def log_lik_binom(y, mu):
    mc = np.clip(mu, 1e-15, 1.0 - 1e-15)
    return float(np.sum(y * np.log(mc) + (1.0 - y) * np.log(1.0 - mc)))

def qr_wls(Z, z_work, w):
    p = Z.shape[1]
    sw = np.sqrt(w)
    A = Z * sw[:, None]
    rhs = z_work * sw
    Q, R, piv = linalg.qr(A, mode='economic', pivoting=True)
    diag_r = np.abs(np.diag(R))
    if len(diag_r) == p and diag_r[0] > 0.0 and np.all(diag_r > 1e-12 * diag_r[0]):
        b_p = linalg.solve_triangular(R, Q.T @ rhs)
        b = np.empty(p, dtype=float)
        b[piv] = b_p
        Rinv = linalg.solve_triangular(R, np.eye(p))
        inv_p = Rinv @ Rinv.T
        inv = np.empty((p, p), dtype=float)
        inv[np.ix_(piv, piv)] = inv_p
        return b, inv
    return None

def logistic_fit(X, y):
    n, p = X.shape
    m = np.zeros(p, dtype=float)
    sc = np.ones(p, dtype=float)
    for j in range(1, p):
        m[j] = shift(X[:, j])
        rms = math.sqrt(float(np.mean((X[:, j] - m[j]) ** 2)))
        if rms > 0.0 and math.isfinite(rms):
            sc[j] = rms
    Z = (X - m) / sc
    Z[:, 0] = 1.0
    gam = np.zeros(p, dtype=float)
    yb = float(np.mean(y))
    if 0.0 < yb < 1.0:
        gam[0] = math.log(yb / (1.0 - yb))
    mu = special.expit(Z @ gam)
    dev = -2.0 * log_lik_binom(y, mu)
    converged = False
    for _ in range(100):
        w = np.maximum(mu * (1.0 - mu), 1e-12)
        eta = Z @ gam
        z_work = eta + (y - mu) / w
        step_res = qr_wls(Z, z_work, w)
        if step_res is not None:
            cand = step_res[0]
        else:
            xtwx = Z.T @ (Z * w[:, None])
            xtwz = Z.T @ (w * z_work)
            try:
                cand = linalg.solve(xtwx, xtwz)
            except linalg.LinAlgError:
                return None
        mu_n = special.expit(Z @ cand)
        dev_n = -2.0 * log_lik_binom(y, mu_n)
        for _ in range(30):
            if math.isfinite(dev_n) and dev_n <= dev + 1e-12 * (abs(dev) + 1.0):
                break
            cand = 0.5 * (cand + gam)
            mu_n = special.expit(Z @ cand)
            dev_n = -2.0 * log_lik_binom(y, mu_n)
        change = abs(dev - dev_n)
        moved = float(np.max(np.abs(cand - gam)))
        gam, mu, dev = cand, mu_n, dev_n
        if change < 1e-10 * (abs(dev) + 0.1) and moved < 1e-8:
            converged = True
            break
    small = (np.arange(p) >= 1) & (np.abs(gam) < 1e-10)
    if np.any(small):
        gam[small] = 0.0
        mu = special.expit(Z @ gam)
    w = np.maximum(mu * (1.0 - mu), 1e-12)
    eta = Z @ gam
    qr_fin = qr_wls(Z, eta + (y - mu) / w, w)
    Vz = qr_fin[1] if qr_fin is not None else np.linalg.pinv(Z.T @ (Z * w[:, None]))
    Tm = np.diag(1.0 / sc)
    if p > 1:
        Tm[0, 1:] = -m[1:] / sc[1:]
    b = Tm @ gam
    V = Tm @ Vz @ Tm.T
    sep = bool(np.any((mu < 1e-10) | (mu > 1.0 - 1e-10)))
    ll = log_lik_binom(y, mu)
    ll0 = log_lik_binom(y, np.full(n, yb, dtype=float))
    return dict(b=b, V=V, mu=mu, ll=ll, ll0=ll0, dev=-2.0 * ll, converged=converged, sep=sep)";

/// Hanley-McNeil ROC AUC, SE, score CI, and tie-corrected Mann-Whitney P value.
const ROC_AREA_PY: &str = r"def roc_area(cc, pp, conf):
    cc, pp = np.asarray(cc, dtype=float), np.asarray(pp, dtype=float)
    nC, nP = len(cc), len(pp)
    diff = pp[:, None] - cc[None, :]
    A = float(np.mean((diff > 0.0) + 0.5 * (diff == 0.0)))
    def se_at(th):
        v = (th * (1.0 - th)
             + (nP - 1) * (th / (2.0 - th) - th * th)
             + (nC - 1) * (2.0 * th * th / (1.0 + th) - th * th)) / (nP * nC)
        return math.sqrt(max(0.0, v))
    z = float(stats.norm.ppf(0.5 + conf / 2.0))
    def solve_b(inside, outside):
        if abs(A - outside) - z * se_at(outside) <= 0.0:
            return outside
        for _ in range(200):
            mid = 0.5 * (inside + outside)
            if abs(A - mid) - z * se_at(mid) > 0.0:
                outside = mid
            else:
                inside = mid
        return 0.5 * (inside + outside)
    N = nP + nC
    _, counts = np.unique(np.concatenate([cc, pp]), return_counts=True)
    t_corr = float(np.sum(counts.astype(float) ** 3 - counts.astype(float)))
    se0 = math.sqrt(((N + 1.0) - t_corr / (N * (N - 1.0))) / (12.0 * nP * nC))
    p = float(2.0 * stats.norm.sf(abs((A - 0.5) / se0))) if se0 > 0.0 else float('nan')
    return dict(auc=A, se=se_at(A), lo=solve_b(A, 0.0), hi=solve_b(A, 1.0), p=p)";

/// Per-dataset runner for simple logistic regression.
const SIMPLE_RUN_PY: &str = r"def run_simple(ycols, nm, do_roc):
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
    if len(np.unique(xa)) < 2 or not np.all((ya == 0.0) | (ya == 1.0)):
        return
    X = np.column_stack([np.ones(n, dtype=float), xa])
    fit = logistic_fit(X, ya)
    if fit is None:
        return
    def put(k, v):
        results[f'{k}.{nm}'] = float(v)
    put('n', n)
    if (not fit['converged']) or fit['sep']:
        put('warning', 1.0)
        return
    put('warning', 0.0)
    z = float(stats.norm.ppf(0.5 + CONF / 2.0))
    b0, b1 = float(fit['b'][0]), float(fit['b'][1])
    se0 = math.sqrt(max(0.0, float(fit['V'][0, 0])))
    se1 = math.sqrt(max(0.0, float(fit['V'][1, 1])))
    mu = fit['mu']
    put('b0', b0); put('b1', b1)
    put('x50', -np.float64(b0) / np.float64(b1))
    put('or', np.exp(b1))
    put('se_b0', se0); put('se_b1', se1)
    put('ci_b0_lo', b0 - z * se0); put('ci_b0_hi', b0 + z * se0)
    put('ci_b1_lo', b1 - z * se1); put('ci_b1_hi', b1 + z * se1)
    put('or_ci_lo', np.exp(b1 - z * se1)); put('or_ci_hi', np.exp(b1 + z * se1))
    put('tjur', float(np.mean(mu[ya == 1.0]) - np.mean(mu[ya == 0.0])))
    put('coxsnell', 1.0 - math.exp(2.0 * (fit['ll0'] - fit['ll']) / n))
    put('deviance', fit['dev'])
    chi = 2.0 * (fit['ll'] - fit['ll0'])
    put('lr_chi2', chi); put('lr_p', stats.chi2.sf(chi, 1))
    put('wald_p', 2.0 * stats.norm.sf(abs(np.float64(b1) / np.float64(se1))))
    if do_roc and np.any(ya == 0.0) and np.any(ya == 1.0):
        r = roc_area(mu[ya == 0.0], mu[ya == 1.0], CONF)
        put('auc', r['auc']); put('auc_se', r['se'])
        put('auc_ci_lo', r['lo']); put('auc_ci_hi', r['hi']); put('auc_p', r['p'])";

/// Checks one dataset column of simple logistic regression against `Main results`.
fn check_simple_set(ctx: &Ctx<'_>, s: &mut PyScript, j: usize, nm: &str) {
    let book = ctx.book();
    let tab = book.rows("Main results");
    let has_text = |r: Option<&variance_core::results::ResultRow>| {
        matches!(r.and_then(|r| r.cells.get(j)), Some(ResultValue::Text(_)))
    };
    if has_text(find(tab, "Could not fit")) {
        return;
    }
    let key = |q: &str| format!("results[{}]", pystr(&format!("{q}.{nm}")));
    let data_sec = book.section("Main results", "Data");
    s.check(format!("{nm}: N"), key("n"), num(find(data_sec, "Number of observations"), j));
    let warned = has_text(find(tab, "Warning"));
    s.check(
        format!("{nm}: convergence warning"),
        key("warning"),
        Some(f64::from(u8::from(warned))),
    );
    if warned {
        return;
    }
    let best = book.section("Main results", "Fitted parameters");
    let se_sec = book.section("Main results", "Std. Error");
    let ci_sec = book.section("Main results", &ctx.ci_label());
    let gof = book.section("Main results", "Goodness of fit");
    let lrt = book.section("Main results", "Likelihood ratio test");
    for (label, k) in [
        ("β0 (intercept)", "b0"),
        ("β1 (slope)", "b1"),
        ("X where Y = 50%", "x50"),
        ("Odds ratio (per unit X)", "or"),
    ] {
        s.check(format!("{nm}: {label}"), key(k), num(find(best, label), j));
    }
    s.check(format!("{nm}: SE(β0)"), key("se_b0"), num(find(se_sec, "β0"), j));
    s.check(format!("{nm}: SE(β1)"), key("se_b1"), num(find(se_sec, "β1"), j));
    for (label, k) in [("β0", "ci_b0"), ("β1", "ci_b1"), ("Odds ratio", "or_ci")] {
        let (lo, hi) = interval(find(ci_sec, label), j);
        s.check(format!("{nm}: {label} CI lower"), key(&format!("{k}_lo")), lo);
        s.check(format!("{nm}: {label} CI upper"), key(&format!("{k}_hi")), hi);
    }
    s.check(format!("{nm}: Tjur R²"), key("tjur"), num(find(gof, "Tjur's R squared"), j));
    s.check(
        format!("{nm}: Cox-Snell R²"),
        key("coxsnell"),
        num(find(gof, "Cox-Snell's R squared"), j),
    );
    s.check(format!("{nm}: Deviance"), key("deviance"), num(find(gof, "Deviance"), j));
    s.check(format!("{nm}: LR chi-square"), key("lr_chi2"), num(find(lrt, "Chi-square"), j));
    s.check(format!("{nm}: LR P value"), key("lr_p"), num(find(lrt, "P value"), j));
    s.check(format!("{nm}: Wald P value"), key("wald_p"), num(find(lrt, "Wald P value (β1)"), j));
    let auc = book.section("Main results", "Area under the ROC curve");
    if !auc.is_empty() {
        s.check(format!("{nm}: ROC AUC"), key("auc"), num(find(auc, "Area"), j));
        s.check(format!("{nm}: ROC SE"), key("auc_se"), num(find(auc, "Std. Error"), j));
        let (lo, hi) = interval(find(auc, &ctx.ci_label()), j);
        s.check(format!("{nm}: ROC CI lower"), key("auc_ci_lo"), lo);
        s.check(format!("{nm}: ROC CI upper"), key("auc_ci_hi"), hi);
        s.check(format!("{nm}: ROC P value"), key("auc_p"), num(find(auc, "P value"), j));
    }
}

/// Exports a simple logistic regression results sheet to CSV + Python.
pub(crate) fn export_simple(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    if sets.is_empty() {
        return Err(PyExportError::Data(
            "Simple logistic regression needs at least one XY data set.".into(),
        ));
    }
    let do_roc = ctx.b("roc", true);
    let mut s = ctx.script("Régression logistique simple", "Simple logistic regression");
    s.section("Régression logistique simple", "Simple logistic regression");
    s.note(
        "Régression logistique binomiale (lien logit) ajustée par IRLS QR sur X centré et réduit, \
         avec matrice d'information de Fisher aux estimations finales, rapport de cotes exp(β1), \
         pseudo-R² et aire sous la courbe ROC.",
        "Binomial logistic regression (logit link) fitted by QR IRLS on standardized X, with \
         Fisher information at the final estimates, odds ratio exp(β1), pseudo-R² and ROC AUC.",
    );
    s.code(&format!("np.seterr(all='ignore')\nCONF = {}", pynum(ctx.conf())));
    s.code(LOGISTIC_FIT_PY);
    if do_roc {
        s.code(ROC_AREA_PY);
    }
    s.code(SIMPLE_RUN_PY);
    let tab_cols = ctx.book().columns("Main results");
    for (j, set) in sets.iter().enumerate() {
        let nm = tab_cols.get(j).map_or(set.title.as_str(), String::as_str);
        s.code(&format!(
            "run_simple({}, {}, {})",
            pystr_list(&set.columns),
            pystr(nm),
            if do_roc { "True" } else { "False" },
        ));
        check_simple_set(ctx, &mut s, j, nm);
    }
    Ok(Export { script: s.finish(), data })
}

/// Design matrix builder + fit + diagnostics for multiple logistic regression.
const MULTI_LOGISTIC_PY: &str = r"complete = np.ones(len(raw_cols[Y_NAME]), dtype=bool)
values = {}
for name in raw_cols:
    if name in LEVELS:
        values[name] = np.array([v.strip() for v in raw_cols[name]])
        complete &= np.isin(values[name], LEVELS[name])
    else:
        values[name] = col_nums(name)
        complete &= np.isfinite(values[name])
values = {name: v[complete] for name, v in values.items()}
if Y_NAME in LEVELS:
    y = (values[Y_NAME] == LEVELS[Y_NAME][1]).astype(float)
else:
    y = values[Y_NAME].astype(float)
n = len(y)

def var_columns(name, power):
    if name in LEVELS:
        present = [lv for lv in LEVELS[name] if np.any(values[name] == lv)]
        return [(f'{name}[{lv}]', (values[name] == lv).astype(float)) for lv in present[1:]]
    return [(name if power == 1 else f'{name}^{power}', values[name] ** power)]

def build_design(terms):
    columns = [('Intercept', np.ones(n, dtype=float))]
    for term in terms:
        acc = [('', np.ones(n, dtype=float))]
        for name, power in term:
            acc = [(f'{an}:{vn}' if an else vn, av * vv)
                   for an, av in acc for vn, vv in var_columns(name, power)]
        columns += acc
    return [c[0] for c in columns], np.column_stack([c[1] for c in columns])

names, X = build_design(FULL_TERMS)
k = X.shape[1]
fit = logistic_fit(X, y)
results['n'] = float(n)
if fit is None or (not fit['converged']) or fit['sep']:
    results['warning'] = 1.0
else:
    results['warning'] = 0.0
    z = float(stats.norm.ppf(0.5 + CONF / 2.0))
    b, V, mu = fit['b'], fit['V'], fit['mu']
    se = np.sqrt(np.maximum(0.0, np.diag(V)))
    for j in range(k):
        idx = j + 1
        lo, hi = b[j] - z * se[j], b[j] + z * se[j]
        zv = abs(np.float64(b[j]) / np.float64(se[j]))
        results[f'b.{idx}'] = float(b[j]); results[f'se.{idx}'] = float(se[j])
        results[f'ci_lo.{idx}'] = float(lo); results[f'ci_hi.{idx}'] = float(hi)
        results[f'z.{idx}'] = float(zv); results[f'p.{idx}'] = float(2.0 * stats.norm.sf(zv))
        results[f'or.{idx}'] = float(np.exp(b[j]))
        results[f'or_ci_lo.{idx}'] = float(np.exp(lo)); results[f'or_ci_hi.{idx}'] = float(np.exp(hi))
    ll, ll0 = fit['ll'], fit['ll0']
    results['tjur'] = float(np.mean(mu[y == 1.0]) - np.mean(mu[y == 0.0]))
    results['mcfadden'] = float(1.0 - ll / ll0)
    results['coxsnell'] = float(1.0 - math.exp(2.0 * (ll0 - ll) / n))
    results['nagelkerke'] = float(results['coxsnell'] / (1.0 - math.exp(2.0 * ll0 / n)))
    results['g2'] = float(2.0 * (ll - ll0))
    results['g2_p'] = float(stats.chi2.sf(results['g2'], k - 1)) if k > 1 else float('nan')
    if n >= 20:
        order = np.argsort(mu, kind='stable')
        ps = mu[order]
        tie = np.concatenate([[False], np.abs(np.diff(ps)) <= 1e-12])
        distinct = 1 + int(np.sum(~tie[1:]))
        if distinct < 10:
            starts = np.flatnonzero(~tie)
            bounds = list(zip(starts.tolist(), starts[1:].tolist() + [n]))
        else:
            bounds = [(g * n // 10, (g + 1) * n // 10) for g in range(10)]
        if len(bounds) >= 3:
            hl = 0.0
            for lo_i, hi_i in bounds:
                sub = order[lo_i:hi_i]
                obs, exp_s = float(np.sum(y[sub])), float(np.sum(mu[sub]))
                den = exp_s * (1.0 - exp_s / len(sub))
                if den > 0.0:
                    hl += (obs - exp_s) ** 2 / den
            results['hl'] = hl
            results['hl_p'] = float(stats.chi2.sf(hl, len(bounds) - 2))
    results['aicc'] = float(-2.0 * ll + 2.0 * k + 2.0 * k * (k + 1) / np.float64(n - k - 1))
    # Probabilities equal up to rounding are ties, and reach the cutoff that they equal.
    order = np.argsort(mu, kind='stable')
    group = np.concatenate([[0], np.cumsum(np.diff(mu[order]) > 1e-12)])
    prob = mu.copy()
    prob[order] = mu[order][np.searchsorted(group, group)]
    if np.any(y == 0.0) and np.any(y == 1.0):
        r = roc_area(prob[y == 0.0], prob[y == 1.0], CONF)
        results['auc'] = r['auc']; results['auc_p'] = r['p']
    pr1 = prob >= CUTOFF - 1e-12
    a = float(np.sum((y == 0.0) & (~pr1))); bb = float(np.sum((y == 0.0) & pr1))
    cc = float(np.sum((y == 1.0) & (~pr1))); dd = float(np.sum((y == 1.0) & pr1))
    results['obs0_pred0'] = a; results['obs0_pred1'] = bb
    results['obs0_pct'] = 100.0 * a / max(a + bb, 1.0)
    results['obs1_pred0'] = cc; results['obs1_pred1'] = dd
    results['obs1_pct'] = 100.0 * dd / max(cc + dd, 1.0)
    results['total_pred0'] = a + cc; results['total_pred1'] = bb + dd
    results['total_pct'] = 100.0 * (a + dd) / n
    if SIMPLER_TERMS is not None:
        _, Xs = build_design(SIMPLER_TERMS)
        gs = logistic_fit(Xs, y)
        if gs is not None:
            ks = Xs.shape[1]
            chi = gs['dev'] - fit['dev']
            dfc = k - ks
            a_s = float(-2.0 * gs['ll'] + 2.0 * ks + 2.0 * ks * (ks + 1) / np.float64(n - ks - 1))
            a_f = results['aicc']
            results['cmp_chi2'] = float(chi); results['cmp_df'] = float(dfc)
            results['cmp_p'] = float(stats.chi2.sf(max(chi, 0.0), dfc))
            results['cmp_aicc_simple'] = a_s; results['cmp_aicc_full'] = a_f
            results['cmp_prob'] = float(100.0 / (1.0 + np.exp(0.5 * (a_f - a_s))))";

/// Checks multiple logistic regression estimates, odds ratios, GOF, classification, and comparison.
fn check_multiple(ctx: &Ctx<'_>, s: &mut PyScript) {
    let book = ctx.book();
    let est = book.rows("Parameter estimates");
    let cls = book.rows("Classification");
    let tot = find(cls, "Total");
    let n_obs: f64 = (0..2).filter_map(|j| num(tot, j)).sum();
    s.check("Number of observations", "results['n']", Some(n_obs));
    let warned = est.iter().any(|r| r.label == "Warning");
    s.check("Convergence warning", "results['warning']", Some(f64::from(u8::from(warned))));
    if warned {
        return;
    }
    for (i, r) in est.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        let k = i + 1;
        s.check(format!("{}: estimate", r.label), format!("results['b.{k}']"), num(Some(r), 0));
        s.check(format!("{}: SE", r.label), format!("results['se.{k}']"), num(Some(r), 1));
        let (lo, hi) = interval(Some(r), 2);
        s.check(format!("{}: CI lower", r.label), format!("results['ci_lo.{k}']"), lo);
        s.check(format!("{}: CI upper", r.label), format!("results['ci_hi.{k}']"), hi);
        s.check(format!("{}: |z|", r.label), format!("results['z.{k}']"), num(Some(r), 3));
        s.check(format!("{}: P value", r.label), format!("results['p.{k}']"), num(Some(r), 4));
    }
    for (i, r) in
        book.rows("Odds ratios").iter().filter(|r| r.style == RowStyle::Normal).enumerate()
    {
        let k = i + 1;
        s.check(format!("{}: OR", r.label), format!("results['or.{k}']"), num(Some(r), 0));
        let (lo, hi) = interval(Some(r), 1);
        s.check(format!("{}: OR CI lower", r.label), format!("results['or_ci_lo.{k}']"), lo);
        s.check(format!("{}: OR CI upper", r.label), format!("results['or_ci_hi.{k}']"), hi);
    }
    check_multiple_gof_cls(ctx, s);
}

/// Checks goodness of fit, classification table, and optional nested model comparison.
fn check_multiple_gof_cls(ctx: &Ctx<'_>, s: &mut PyScript) {
    let book = ctx.book();
    let gof = book.rows("Goodness of fit");
    for (label, key, with_p) in [
        ("Tjur's R squared", "tjur", false),
        ("McFadden's R squared", "mcfadden", false),
        ("Cox-Snell's R squared", "coxsnell", false),
        ("Nagelkerke's R squared", "nagelkerke", false),
        ("Log likelihood ratio (G squared)", "g2", true),
        ("Hosmer-Lemeshow statistic", "hl", true),
        ("AICc", "aicc", false),
        ("Area under the ROC curve", "auc", true),
    ] {
        if let Some(r) = find(gof, label) {
            s.check(label, format!("results['{key}']"), num(Some(r), 0));
            if with_p {
                s.check(
                    format!("{label}: P value"),
                    format!("results['{key}_p']"),
                    num(Some(r), 1),
                );
            }
        }
    }
    let cls = book.rows("Classification");
    for (label, key) in [("Observed 0", "obs0"), ("Observed 1", "obs1"), ("Total", "total")] {
        let r = find(cls, label);
        s.check(format!("{label}: pred 0"), format!("results['{key}_pred0']"), num(r, 0));
        s.check(format!("{label}: pred 1"), format!("results['{key}_pred1']"), num(r, 1));
        s.check(format!("{label}: % correct"), format!("results['{key}_pct']"), num(r, 2));
    }
    let cmp = book.rows("Comparison of models");
    for (label, key) in [
        ("Chi-square", "cmp_chi2"),
        ("df", "cmp_df"),
        ("P value", "cmp_p"),
        ("AICc (simpler model)", "cmp_aicc_simple"),
        ("AICc (full model)", "cmp_aicc_full"),
        ("Probability the full model is better (%)", "cmp_prob"),
    ] {
        if let Some(r) = find(cmp, label) {
            s.check(format!("Comparison: {label}"), format!("results['{key}']"), num(Some(r), 0));
        }
    }
}

/// Exports a multiple logistic regression results sheet to CSV + Python.
pub(crate) fn export_multiple(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let y_var = variance_analysis::input::dataset_param(ctx.input, "y", 0);
    let (full, simpler) = variance_analysis::model_terms(ctx.input, y_var)
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    let mut vars = vec![y_var];
    for term in &full {
        for &(v, _) in term {
            if !vars.contains(&v) {
                vars.push(v);
            }
        }
    }
    let (data, cols) = variables_csv(ctx, &vars);
    let names: HashMap<usize, String> = cols.iter().map(|c| (c.dataset, c.name.clone())).collect();
    let levels: Vec<String> = cols
        .iter()
        .filter(|c| !c.levels.is_empty())
        .map(|c| format!("{}: {}", pystr(&c.name), pystr_list(&c.levels)))
        .collect();
    let mut s = ctx.script("Régression logistique multiple", "Multiple logistic regression");
    s.section("Régression logistique multiple", "Multiple logistic regression");
    s.note(
        "Régression logistique binomiale (lien logit) ajustée par IRLS QR sur les prédicteurs \
         centrés et réduits, avec rapports de cotes, pseudo-R², test de Hosmer-Lemeshow, aire \
         sous la courbe ROC et tableau de classification.",
        "Binomial logistic regression (logit link) fitted by QR IRLS on standardized predictors, \
         with odds ratios, pseudo-R², Hosmer-Lemeshow test, ROC AUC and classification table.",
    );
    s.code(&format!(
        "np.seterr(all='ignore')\nY_NAME = {}\nLEVELS = {{{}}}\nFULL_TERMS = {}\n\
         SIMPLER_TERMS = {}\nCONF = {}\nCUTOFF = {}",
        pystr(&names[&y_var]),
        levels.join(", "),
        terms_py(&full, &names),
        simpler.as_ref().map_or_else(|| "None".to_string(), |t| terms_py(t, &names)),
        pynum(ctx.conf()),
        pynum(ctx.f("cutoff", 0.5)),
    ));
    s.code(LOGISTIC_FIT_PY);
    s.code(ROC_AREA_PY);
    s.code(MULTI_LOGISTIC_PY);
    check_multiple(ctx, &mut s);
    Ok(Export { script: s.finish(), data })
}
