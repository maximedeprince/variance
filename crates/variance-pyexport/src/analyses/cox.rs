//! Cox proportional hazards regression (Newton-Raphson on the partial likelihood with Efron or
//! Breslow ties), hazard ratios, global LR/Wald/Score tests, Harrell's C concordance,
//! Grambsch-Therneau Schoenfeld proportional-hazards test, and nested model comparison.

use super::Ctx;
use super::multireg::{terms_py, variables_csv};
use crate::script::{PyScript, find, interval, num, pynum, pystr, pystr_list, text_num};
use crate::{Export, PyExportError};
use std::collections::HashMap;
use variance_analysis::ModelTerm;
use variance_core::results::RowStyle;

/// Pure `NumPy` / `SciPy` Cox partial-likelihood optimizer (Efron and Breslow ties), global
/// tests, Harrell's C concordance, and Grambsch-Therneau Schoenfeld residuals.
const COX_FIT_PY: &str = r"from scipy import linalg

def shift(u):
    return float(u[0] + np.mean(u - u[0]))

def partial_lik(time, event, X, beta, ties):
    n, p = X.shape
    eta = X @ beta
    r = np.exp(eta)
    ll = 0.0
    grad = np.zeros(p, dtype=float)
    info = np.zeros((p, p), dtype=float)
    s0 = 0.0
    s1 = np.zeros(p, dtype=float)
    s2 = np.zeros((p, p), dtype=float)
    i = n
    while i > 0:
        t = time[i - 1]
        j = i
        while j > 0 and time[j - 1] == t:
            j -= 1
        rj = r[j:i]
        Xj = X[j:i]
        s0 += float(np.sum(rj))
        s1 += rj @ Xj
        s2 += (Xj * rj[:, None]).T @ Xj
        ev = event[j:i]
        d = int(np.sum(ev))
        if d > 0:
            re = rj[ev]
            Xe = Xj[ev]
            ll += float(np.sum(eta[j:i][ev]))
            grad += np.sum(Xe, axis=0)
            d0 = float(np.sum(re))
            d1 = re @ Xe
            d2 = (Xe * re[:, None]).T @ Xe
            for l_idx in range(d):
                frac = 0.0 if ties == 'breslow' else (l_idx / d)
                a0 = s0 - frac * d0
                if not a0 > 0.0:  # coefficient too large for the exponential: step refused
                    return float('nan'), grad, info
                ll -= math.log(a0)
                m = (s1 - frac * d1) / a0
                grad -= m
                info += (s2 - frac * d2) / a0 - np.outer(m, m)
        i = j
    return ll, grad, info

def cov_of(info):
    p = info.shape[0]
    vals, vecs = np.linalg.eigh(0.5 * (info + info.T))
    tol = float(np.max(np.abs(vals))) * 1e-12 * p
    out = np.zeros((p, p), dtype=float)
    for k_i, lam in enumerate(vals):
        v = vecs[:, k_i]
        if lam > tol:
            out += np.outer(v, v) / lam
        else:
            big = np.abs(v) > 1e-8
            mask = np.outer(big, big)
            out = np.where(mask, out + np.inf * np.sign(np.outer(v, v)), out)
    return out

def cox_fit(times, events, X_raw, ties):
    n, p = X_raw.shape
    order = np.argsort(times, kind='stable')
    t = times[order]
    e = events[order]
    X0 = X_raw[order]
    centers = np.array([shift(X0[:, j]) for j in range(p)], dtype=float)
    scales = np.array([math.sqrt(float(np.mean((X0[:, j] - centers[j]) ** 2))) for j in range(p)], dtype=float)
    if np.any(~(scales > 0.0) | ~np.isfinite(scales)):
        return None
    Xs = (X0 - centers) / scales
    ll0, g0, info0 = partial_lik(t, e, Xs, np.zeros(p, dtype=float), ties)
    beta = np.zeros(p, dtype=float)
    ll, grad, info = ll0, g0, info0
    converged = False
    for _ in range(50):
        try:
            step = linalg.solve(info, grad, assume_a='pos')
        except linalg.LinAlgError:
            try:
                step = linalg.solve(info, grad)
            except linalg.LinAlgError:
                break
        factor, accepted = 1.0, False
        for _ in range(20):
            cand = beta + factor * step
            ll_n, g_n, i_n = partial_lik(t, e, Xs, cand, ties)
            # A coefficient too large for the sums of exp(b.x): the information overflows first.
            usable = math.isfinite(ll_n) and np.all(np.isfinite(g_n)) and np.all(np.isfinite(i_n))
            if usable and ll_n >= ll - 1e-12:
                gain = ll_n - ll
                moved = float(np.max(np.abs(factor * step)))
                beta, ll, grad, info = cand, ll_n, g_n, i_n
                accepted = True
                if abs(gain) < 1e-10 and moved < 1e-8:
                    factor = 0.0
                break
            factor *= 0.5
        if (not accepted) or factor == 0.0:
            converged = True
            break
    cov_s = cov_of(info)
    b = beta / scales
    V = cov_s / np.outer(scales, scales)
    wald = float(beta @ info @ beta)
    score = float(g0 @ np.linalg.pinv(info0) @ g0)
    lp = Xs @ beta
    conc, comp = 0.0, 0.0
    for i in np.flatnonzero(e):
        later = t > t[i]
        comp += float(np.sum(later))
        conc += float(np.sum(lp[i] > lp[later])) + 0.5 * float(np.sum(lp[i] == lp[later]))
    c_idx = conc / comp if comp > 0.0 else float('nan')
    return dict(b=b, V=V, ll=ll, ll0=ll0, lrt=2.0 * (ll - ll0), wald=wald, score=score,
                c_index=c_idx, converged=converged, t=t, e=e, X0=X0, centers=centers, ties=ties)

def schoenfeld_ph(fit):
    t, e, X0, b, V, ties = fit['t'], fit['e'], fit['X0'], fit['b'], fit['V'], fit['ties']
    n, p = X0.shape
    c = np.array([shift(X0[:, k]) for k in range(p)], dtype=float)
    Xc = X0 - c
    risk = np.exp(Xc @ b)
    idx = np.flatnonzero(e)
    d = len(idx)
    if d < 3:
        return None
    raw, g = [], []
    a = 0
    while a < d:
        t0 = t[idx[a]]
        b_i = a
        while b_i < d and t[idx[b_i]] == t0:
            b_i += 1
        m = b_i - a
        at_risk = t >= t0
        den = float(np.sum(risk[at_risk]))
        num_v = risk[at_risk] @ Xc[at_risk]
        if ties == 'efron' and m > 1:
            tied = idx[a:b_i]
            dden = float(np.sum(risk[tied]))
            dnum = risk[tied] @ Xc[tied]
            exp_x = np.mean([(num_v - (r_i / m) * dnum) / (den - (r_i / m) * dden) for r_i in range(m)], axis=0)
        else:
            exp_x = num_v / den
        rk = (a + b_i + 1) / 2.0
        for i in idx[a:b_i]:
            raw.append(Xc[i] - exp_x)
            g.append(rk)
        a = b_i
    raw = np.asarray(raw, dtype=float)
    g = np.asarray(g, dtype=float)
    gc = g - float(np.mean(g))
    sgg = float(np.sum(gc * gc))
    scaled = b[None, :] + d * (raw @ V)
    u = gc @ raw
    vu = V @ u
    tests = []
    for k in range(p):
        col = scaled[:, k]
        cc = col - float(np.mean(col))
        scc = float(np.sum(cc * cc))
        rho = float(np.sum(gc * cc)) / math.sqrt(sgg * scc) if scc > 0.0 else 0.0
        chi = float(d * (vu[k] ** 2) / (V[k, k] * sgg))
        tests.append((rho, chi, float(stats.chi2.sf(chi, 1))))
    g_chi = float(d * (u @ vu) / sgg)
    return tests, g_chi, float(stats.chi2.sf(g_chi, p))";

/// Design construction and result extraction for Cox regression.
const COX_RUN_PY: &str = r"complete = np.ones(len(raw_cols[T_NAME]), dtype=bool)
values = {}
for name in raw_cols:
    if name in LEVELS:
        values[name] = np.array([v.strip() for v in raw_cols[name]])
        complete &= np.isin(values[name], LEVELS[name])
    else:
        values[name] = col_nums(name)
        complete &= np.isfinite(values[name])
values = {name: v[complete] for name, v in values.items()}
time_v = values[T_NAME].astype(float)
event_v = values[E_NAME].astype(float) == 1.0
n = len(time_v)

def var_columns(name, power):
    if name in LEVELS:
        present = [lv for lv in LEVELS[name] if np.any(values[name] == lv)]
        return [(f'{name}[{lv}]', (values[name] == lv).astype(float)) for lv in present[1:]]
    return [(name if power == 1 else f'{name}^{power}', values[name] ** power)]

def build_design(terms):
    columns = []
    for term in terms:
        acc = [('', np.ones(n, dtype=float))]
        for name, power in term:
            acc = [(f'{an}:{vn}' if an else vn, av * vv)
                   for an, av in acc for vn, vv in var_columns(name, power)]
        columns += acc
    return [c[0] for c in columns], (np.column_stack([c[1] for c in columns]) if columns else np.zeros((n, 0)))

names, X = build_design(FULL_TERMS)
pdim = X.shape[1]
results['n'] = float(n)
results['events'] = float(np.sum(event_v))
fit = cox_fit(time_v, event_v, X, TIES) if pdim > 0 else None
if fit is None:
    results['warning'] = 1.0
else:
    se = np.sqrt(np.maximum(0.0, np.diag(fit['V'])))
    sdx = np.std(X, axis=0, ddof=1) if n > 1 else np.ones(pdim, dtype=float)
    warn = (not fit['converged']) or bool(np.any((se * sdx > 50.0) | (np.abs(fit['b']) * sdx > 15.0)))
    results['warning'] = 1.0 if warn else 0.0
    if not warn:
        z = float(stats.norm.ppf(0.5 + CONF / 2.0))
        b = fit['b']
        for k in range(pdim):
            idx = k + 1
            lo, hi = b[k] - z * se[k], b[k] + z * se[k]
            zv = abs(np.float64(b[k]) / np.float64(se[k]))
            results[f'b.{idx}'] = float(b[k]); results[f'se.{idx}'] = float(se[k])
            results[f'ci_lo.{idx}'] = float(lo); results[f'ci_hi.{idx}'] = float(hi)
            results[f'z.{idx}'] = float(zv); results[f'p.{idx}'] = float(2.0 * stats.norm.sf(zv))
            results[f'hr.{idx}'] = float(np.exp(b[k]))
            results[f'hr_ci_lo.{idx}'] = float(np.exp(lo)); results[f'hr_ci_hi.{idx}'] = float(np.exp(hi))
        results['lr_chi2'] = fit['lrt']; results['lr_df'] = float(pdim)
        results['lr_p'] = float(stats.chi2.sf(fit['lrt'], pdim))
        results['wald_chi2'] = fit['wald']; results['wald_df'] = float(pdim)
        results['wald_p'] = float(stats.chi2.sf(fit['wald'], pdim))
        results['score_chi2'] = fit['score']; results['score_df'] = float(pdim)
        results['score_p'] = float(stats.chi2.sf(fit['score'], pdim))
        results['loglik'] = fit['ll']; results['m2ll'] = -2.0 * fit['ll']
        results['aic'] = -2.0 * fit['ll'] + 2.0 * pdim; results['c_index'] = fit['c_index']
        ph = schoenfeld_ph(fit)
        if ph is not None:
            ph_tests, g_chi, g_p = ph
            for k, (rho, chi, pv) in enumerate(ph_tests):
                idx = k + 1
                results[f'ph_rho.{idx}'] = rho; results[f'ph_chi2.{idx}'] = chi; results[f'ph_p.{idx}'] = pv
            results['ph_global_chi2'] = g_chi; results['ph_global_p'] = g_p
        if SIMPLER_TERMS is not None:
            _, Xs = build_design(SIMPLER_TERMS)
            ks = Xs.shape[1]
            ll_r = fit['ll0'] if ks == 0 else cox_fit(time_v, event_v, Xs, TIES)['ll']
            chi = 2.0 * (fit['ll'] - ll_r)
            dfc = pdim - ks
            a_s = -2.0 * ll_r + 2.0 * ks
            a_f = results['aic']
            results['cmp_chi2'] = float(chi); results['cmp_df'] = float(dfc)
            results['cmp_p'] = float(stats.chi2.sf(max(chi, 0.0), dfc))
            results['cmp_aic_simple'] = float(a_s); results['cmp_aic_full'] = float(a_f)
            results['cmp_prob'] = float(100.0 / (1.0 + np.exp(0.5 * (a_f - a_s))))";

/// Checks Cox regression estimates, hazard ratios, global tests, PH test, and model comparison.
fn check_cox(ctx: &Ctx<'_>, s: &mut PyScript) {
    let book = ctx.book();
    let est = book.rows("Parameter estimates");
    let tests = book.rows("Model tests");
    let se_row = find(tests, "Subjects / events");
    s.check("Subjects", "results['n']", text_num(se_row, 0, 0));
    s.check("Events", "results['events']", text_num(se_row, 0, 1));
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
        book.rows("Hazard ratios").iter().filter(|r| r.style == RowStyle::Normal).enumerate()
    {
        let k = i + 1;
        s.check(format!("{}: HR", r.label), format!("results['hr.{k}']"), num(Some(r), 0));
        let (lo, hi) = interval(Some(r), 1);
        s.check(format!("{}: HR CI lower", r.label), format!("results['hr_ci_lo.{k}']"), lo);
        s.check(format!("{}: HR CI upper", r.label), format!("results['hr_ci_hi.{k}']"), hi);
    }
    check_cox_tests_ph(ctx, s);
}

/// Checks Cox global model tests, Schoenfeld proportional-hazards tests, and nested comparison.
fn check_cox_tests_ph(ctx: &Ctx<'_>, s: &mut PyScript) {
    let book = ctx.book();
    let tests = book.rows("Model tests");
    for (label, key) in [
        ("Partial likelihood ratio test", "lr"),
        ("Wald test", "wald"),
        ("Score (logrank) test", "score"),
    ] {
        let r = find(tests, label);
        s.check(format!("{label}: chi-square"), format!("results['{key}_chi2']"), num(r, 0));
        s.check(format!("{label}: df"), format!("results['{key}_df']"), num(r, 1));
        s.check(format!("{label}: P value"), format!("results['{key}_p']"), num(r, 2));
    }
    s.check(
        "Partial log likelihood",
        "results['loglik']",
        num(find(tests, "Partial log likelihood"), 0),
    );
    s.check("-2*Log likelihood", "results['m2ll']", num(find(tests, "-2*Log likelihood"), 0));
    s.check("AIC", "results['aic']", num(find(tests, "AIC"), 0));
    s.check("Harrell's C", "results['c_index']", num(find(tests, "Harrell's C (concordance)"), 0));
    let mut k = 0usize;
    for r in book.rows("Proportional hazards").iter().filter(|r| r.style == RowStyle::Normal) {
        if r.label == "Global test" {
            s.check("PH global chi-square", "results['ph_global_chi2']", num(Some(r), 1));
            s.check("PH global P value", "results['ph_global_p']", num(Some(r), 2));
        } else {
            k += 1;
            s.check(
                format!("PH {}: rho", r.label),
                format!("results['ph_rho.{k}']"),
                num(Some(r), 0),
            );
            s.check(
                format!("PH {}: chi-square", r.label),
                format!("results['ph_chi2.{k}']"),
                num(Some(r), 1),
            );
            s.check(
                format!("PH {}: P value", r.label),
                format!("results['ph_p.{k}']"),
                num(Some(r), 2),
            );
        }
    }
    let cmp = book.rows("Comparison of models");
    for (label, key) in [
        ("Chi-square", "cmp_chi2"),
        ("df", "cmp_df"),
        ("P value", "cmp_p"),
        ("AIC (simpler model)", "cmp_aic_simple"),
        ("AIC (full model)", "cmp_aic_full"),
        ("Probability the full model is better (%)", "cmp_prob"),
    ] {
        if let Some(r) = find(cmp, label) {
            s.check(format!("Comparison: {label}"), format!("results['{key}']"), num(Some(r), 0));
        }
    }
}

/// Resolves full and optional simpler covariate terms for Cox regression (excluding `event_var`
/// from the default term list when no explicit `terms` are given).
fn cox_terms(
    ctx: &Ctx<'_>,
    time_var: usize,
    event_var: usize,
) -> Result<(Vec<ModelTerm>, Option<Vec<ModelTerm>>), PyExportError> {
    let (mut full, mut simpler) = variance_analysis::model_terms(ctx.input, time_var)
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    if ctx.s("terms", "").trim().is_empty() {
        full.retain(|tm| !(tm.len() == 1 && tm[0].0 == event_var));
        if let Some(ref mut s_terms) = simpler {
            s_terms.retain(|tm| !(tm.len() == 1 && tm[0].0 == event_var));
        }
    }
    if full.is_empty() {
        return Err(PyExportError::Data("Cox regression needs at least one covariate.".into()));
    }
    Ok((full, simpler))
}

/// Exports a Cox proportional hazards regression results sheet to CSV + Python.
pub(crate) fn export_cox(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let time_var = variance_analysis::input::dataset_param(ctx.input, "time", 0);
    let event_var = variance_analysis::input::dataset_param(ctx.input, "event", 1);
    let (full, simpler) = cox_terms(ctx, time_var, event_var)?;
    let mut vars = vec![time_var, event_var];
    for term in &full {
        for &(v, _) in term {
            if !vars.contains(&v) {
                vars.push(v);
            }
        }
    }
    let (data, cols) = variables_csv(ctx, &vars);
    let names: HashMap<usize, String> = cols.iter().map(|c| (c.dataset, c.name.clone())).collect();
    let levels: Vec<String> = cols[2..]
        .iter()
        .filter(|c| !c.levels.is_empty())
        .map(|c| format!("{}: {}", pystr(&c.name), pystr_list(&c.levels)))
        .collect();
    let ties = if ctx.s("ties", "efron") == "breslow" { "breslow" } else { "efron" };
    let mut s = ctx.script("Régression de Cox", "Cox proportional hazards regression");
    s.section("Régression de Cox à risques proportionnels", "Cox proportional hazards regression");
    s.note(
        "Modèle de Cox ajusté en NumPy/SciPy par Newton-Raphson sur la vraisemblance partielle \
         (ex aequo selon Efron ou Breslow) sur les covariables centrées et réduites, avec indice C \
         de Harrell et test de Grambsch-Therneau sur les résidus de Schoenfeld.",
        "Cox model fitted in NumPy/SciPy by Newton-Raphson on the partial likelihood (Efron or \
         Breslow ties) on standardized covariates, with Harrell's C index and Grambsch-Therneau \
         test on Schoenfeld residuals.",
    );
    s.code(&format!(
        "np.seterr(all='ignore')\nT_NAME = {}\nE_NAME = {}\nLEVELS = {{{}}}\n\
         FULL_TERMS = {}\nSIMPLER_TERMS = {}\nTIES = {}\nCONF = {}",
        pystr(&names[&time_var]),
        pystr(&names[&event_var]),
        levels.join(", "),
        terms_py(&full, &names),
        simpler.as_ref().map_or_else(|| "None".to_string(), |t| terms_py(t, &names)),
        pystr(ties),
        pynum(ctx.conf()),
    ));
    s.code(COX_FIT_PY);
    s.code(COX_RUN_PY);
    check_cox(ctx, &mut s);
    Ok(Export { script: s.finish(), data })
}
