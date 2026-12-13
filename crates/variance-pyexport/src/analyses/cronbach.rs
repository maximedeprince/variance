//! Cronbach's alpha (exact Feldt CI) and McDonald's omega total (1-factor ML via `SciPy`
//! `L-BFGS-B`) in Python (`NumPy` and `SciPy`).

use super::{Ctx, need_raw_values, row_values, trim_rows, wide_columns_csv};
use crate::script::{find, interval, num, pybool, pynum, pystr, pystr_list, unique_names};
use crate::{Export, PyExportError};
use variance_analysis::input::is_categorical;
use variance_core::table::{TableKind, VariableType};

/// Python implementation of Cronbach's alpha, Feldt CI and one-factor ML McDonald's omega.
const CRONBACH_PY: &str = r"from scipy import optimize

raw = np.column_stack([col_nums(c) for c in ITEM_COLS])
ok = np.all(np.isfinite(raw), axis=1)
X = raw[ok].copy()
n, k = X.shape

if AUTO_REVERSE:
    Xc0 = X - X[0, :]
    Xc0 = Xc0 - np.mean(Xc0, axis=0)
    sd0 = np.sqrt(np.sum(Xc0 ** 2, axis=0) / (n - 1))
    R0 = np.clip((Xc0.T @ Xc0) / ((n - 1) * np.outer(sd0, sd0)), -1.0, 1.0)
    np.fill_diagonal(R0, 1.0)
    _, V0 = np.linalg.eigh(R0)
    v1 = V0[:, -1].copy()
    s1 = float(np.sum(v1))
    if s1 < 0.0 or (s1 == 0.0 and v1[np.flatnonzero(v1 != 0)[0]] < 0.0):
        v1 = -v1
    for j in range(k):
        if v1[j] < 0.0:
            X[:, j] = (np.min(X[:, j]) + np.max(X[:, j])) - X[:, j]

Xc = X - X[0, :]
Xc = Xc - np.mean(Xc, axis=0)
S = (Xc.T @ Xc) / (n - 1)
sds = np.sqrt(np.diag(S))
R = np.clip(S / np.outer(sds, sds), -1.0, 1.0)
np.fill_diagonal(R, 1.0)
tot_c = np.sum(Xc, axis=1)
tot_var = float(np.sum(tot_c ** 2) / (n - 1))
alpha_raw = (k / (k - 1)) * (1.0 - float(np.sum(np.diag(S))) / tot_var)
r_bar = float(np.sum(R) - k) / (k * (k - 1))
alpha_std = (k * r_bar / (1.0 + (k - 1) * r_bar)) if (1.0 + (k - 1) * r_bar) > 0 else float('nan')

df1, df2 = float(n - 1), float((n - 1) * (k - 1))
tail_p = (1.0 - CONF) / 2.0
if alpha_raw < 1.0:
    ci_lo = 1.0 - (1.0 - alpha_raw) * float(stats.f.ppf(1.0 - tail_p, df1, df2))
    ci_hi = 1.0 - (1.0 - alpha_raw) * float(stats.f.ppf(tail_p, df1, df2))
else:
    ci_lo = ci_hi = 1.0

item_rest = {}
drop_raw = {}
for j, col in enumerate(ITEM_COLS):
    rest_c = tot_c - Xc[:, j]
    item_rest[col] = float(stats.pearsonr(Xc[:, j], rest_c)[0])
    if k > 2:
        idx = [m for m in range(k) if m != j]
        Sj = S[np.ix_(idx, idx)]
        drop_raw[col] = ((k - 1) / (k - 2)) * (1.0 - float(np.sum(np.diag(Sj))) / float(np.sum(Sj)))
    else:
        drop_raw[col] = float('nan')

omega_raw = omega_std = fa_chi2 = fa_p = float('nan')
if k >= 3:
    ev = np.linalg.eigvalsh(R)
    if ev[0] > 1e-10 * ev[-1]:
        ln_det_r = float(np.sum(np.log(ev)))
        def fa1_obj_grad(psi):
            inv_s = 1.0 / np.sqrt(psi)
            Sstar = R * np.outer(inv_s, inv_s)
            vals, vecs = np.linalg.eigh(Sstar)
            th1, v = float(vals[-1]), vecs[:, -1]
            if th1 > 1.0:
                lam = math.sqrt(th1 - 1.0) * np.sqrt(psi) * v
                fval = float(np.sum(np.log(psi)) + math.log(th1) + 1.0 + np.sum(1.0 / psi) - th1 - ln_det_r - k)
                grad = (psi + lam * lam - 1.0) / (psi * psi)
            else:
                fval = float(np.sum(np.log(psi)) + np.sum(1.0 / psi) - ln_det_r - k)
                grad = (psi - 1.0) / (psi * psi)
            return fval, grad
        smc = np.clip((1.0 - 0.5 / k) / np.diag(np.linalg.inv(R)), 0.005, 1.0)
        starts = [smc, np.full(k, 0.5), np.full(k, 0.2)]
        for j in range(k):
            st = np.full(k, 0.8); st[j] = 0.05
            starts.append(st)
        def at_minimum(res):
            # L-BFGS-B can report a failure at the minimum itself, when rounding stops its line
            # search: the slope decides (zero, except against a bound).
            g = np.where(((res.x <= 0.005) & (res.jac > 0)) | ((res.x >= 1.0) & (res.jac < 0)), 0.0, res.jac)
            return bool(res.success) or float(np.max(np.abs(g))) < 1e-5
        best = None
        for st in starts:
            res = optimize.minimize(fa1_obj_grad, st, jac=True, method='L-BFGS-B',
                                    bounds=[(0.005, 1.0)] * k, options={'ftol': 1e-15, 'gtol': 1e-10})
            ok = at_minimum(res)
            if best is None or (ok and not best_ok) or (ok == best_ok and res.fun < best.fun):
                best, best_ok = res, ok
        if best is not None and best_ok:
            psi = best.x
            inv_s = 1.0 / np.sqrt(psi)
            vals, vecs = np.linalg.eigh(R * np.outer(inv_s, inv_s))
            th1, v = float(vals[-1]), vecs[:, -1]
            L = math.sqrt(max(0.0, th1 - 1.0)) * np.sqrt(psi) * v
            if float(np.sum(L * sds)) < 0.0:
                L = -L
            omega_std = float(np.sum(L) ** 2 / (np.sum(L) ** 2 + np.sum(psi)))
            omega_raw = float(np.sum(L * sds) ** 2 / (np.sum(L * sds) ** 2 + np.sum(psi * sds ** 2)))
            if k >= 4 and n > k:
                dof = k * (k - 3) / 2.0
                scale = (n - 1.0) - (2.0 * k + 5.0) / 6.0 - 2.0 / 3.0
                fa_chi2 = max(0.0, scale * float(best.fun))
                fa_p = float(stats.chi2.sf(fa_chi2, dof))

results = dict(
    alpha_raw=alpha_raw, alpha_std=alpha_std, ci_lo=ci_lo, ci_hi=ci_hi, mean_r=r_bar,
    omega_raw=omega_raw, omega_std=omega_std, chi2=fa_chi2, p_fit=fa_p,
    item_rest=item_rest, drop_raw=drop_raw,
)
print(results)";

/// Resolves numeric item column indices matching `variance-analysis`.
fn item_cols(ctx: &Ctx<'_>) -> Result<Vec<usize>, PyExportError> {
    let t = ctx.table();
    let is_num = |d: usize| {
        d < t.datasets.len()
            && (t.kind != TableKind::MultipleVariables
                || (!is_categorical(t, d) && t.variable_type(d) != VariableType::Label))
    };
    let explicit = ctx.input.params.numbers("items");
    let cols: Vec<usize> = if explicit.is_empty() {
        ctx.input.datasets.iter().copied().filter(|&d| is_num(d)).collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if is_num(d) && !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if cols.len() < 2 {
        return Err(PyExportError::Data(
            "Reliability analysis needs at least two numeric item columns.".into(),
        ));
    }
    Ok(cols)
}

/// Exports Cronbach's alpha and McDonald's omega to CSV + Python.
pub(crate) fn export_cronbach(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    if t.kind != TableKind::MultipleVariables {
        need_raw_values(t)?;
    }
    let cols_idx = item_cols(ctx)?;
    let titles: Vec<String> = cols_idx.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut cols: Vec<Vec<Option<f64>>> = if t.kind == TableKind::MultipleVariables {
        cols_idx.iter().map(|&d| (0..t.n_rows).map(|r| t.value(d, 0, r)).collect()).collect()
    } else {
        cols_idx.iter().map(|&d| row_values(t, d)).collect()
    };
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let auto_reverse = ctx.s("reverse", "none") == "auto";
    let mut s = ctx
        .script("Alpha de Cronbach et oméga de McDonald", "Cronbach's alpha and McDonald's omega");
    s.section("Alpha de Cronbach et oméga de McDonald", "Cronbach's alpha and McDonald's omega");
    s.note(
        "Alpha brut et standardisé, intervalle exact de Feldt (1965), corrélation item-reste, \
         alpha si retiré et oméga total de McDonald par analyse factorielle à un facteur \
         (maximum de vraisemblance via scipy.optimize.minimize L-BFGS-B).",
        "Raw and standardized alpha, exact Feldt (1965) confidence interval, item-rest \
         correlation, alpha if dropped, and McDonald's omega total via one-factor \
         maximum-likelihood factor analysis (scipy.optimize.minimize L-BFGS-B).",
    );
    s.code(&format!(
        "ITEM_COLS = {}\nAUTO_REVERSE = {}\nCONF = {}",
        pystr_list(&names),
        pybool(auto_reverse),
        pynum(ctx.conf()),
    ));
    s.code(CRONBACH_PY);

    let sum = ctx.book().rows("Reliability");
    let cl = ctx.ci_label();
    s.check(
        "Cronbach's alpha (raw)",
        "results['alpha_raw']",
        num(find(sum, "Cronbach's alpha (raw)"), 0),
    );
    s.check("Standardized alpha", "results['alpha_std']", num(find(sum, "Standardized alpha"), 0));
    let (lo, hi) = interval(find(sum, &format!("{cl} of alpha (Feldt)")), 0);
    s.check(format!("{cl} of alpha (Feldt), lower limit"), "results['ci_lo']", lo);
    s.check(format!("{cl} of alpha (Feldt), upper limit"), "results['ci_hi']", hi);
    s.check(
        "Mean inter-item correlation",
        "results['mean_r']",
        num(find(sum, "Mean inter-item correlation"), 0),
    );
    if let Some(om_raw) = num(find(sum, "McDonald's omega total (raw)"), 0) {
        s.check("McDonald's omega total (raw)", "results['omega_raw']", Some(om_raw));
    }
    if let Some(om_std) = num(find(sum, "McDonald's omega total (standardized)"), 0) {
        s.check("McDonald's omega total (standardized)", "results['omega_std']", Some(om_std));
    }
    if let Some(chi2) = num(find(sum, "Goodness-of-fit chi-square"), 0) {
        s.check("Goodness-of-fit chi-square", "results['chi2']", Some(chi2));
        s.check(
            "Goodness-of-fit P value",
            "results['p_fit']",
            num(find(sum, "Goodness-of-fit P value"), 0),
        );
    }
    let items = ctx.book().rows("Item diagnostics");
    for (title, nm) in titles.iter().zip(&names) {
        if let Some(row) = find(items, title) {
            s.check(
                format!("Item-rest r ({title})"),
                format!("results['item_rest'][{}]", pystr(nm)),
                num(Some(row), 3),
            );
            if let Some(dr) = num(Some(row), 4) {
                s.check(
                    format!("Alpha if dropped ({title})"),
                    format!("results['drop_raw'][{}]", pystr(nm)),
                    Some(dr),
                );
            }
        }
    }
    Ok(Export { script: s.finish(), data })
}
