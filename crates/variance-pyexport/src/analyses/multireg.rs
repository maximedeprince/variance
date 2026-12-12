//! Multiple linear regression (least squares) and Poisson regression with model terms
//! (interactions, powers, categorical variables), VIF, rate ratios and the comparison of
//! nested models.

use super::Ctx;
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pybool, pynum, pystr, unique_names,
};
use crate::{Export, PyExportError};
use std::collections::HashMap;
use variance_analysis::ModelTerm;
use variance_core::results::RowStyle;

/// One column of the data file: its data set, its unique name and, for a categorical
/// variable, its levels in order.
pub(crate) struct Column {
    /// Index of the variable in the source table.
    pub(crate) dataset: usize,
    /// Unique CSV header name.
    pub(crate) name: String,
    /// Ordered levels for a categorical variable (empty for numeric variables).
    pub(crate) levels: Vec<String>,
}

/// CSV of the variables of the model, one line per row of the table with a value.
pub(crate) fn variables_csv(ctx: &Ctx<'_>, vars: &[usize]) -> (String, Vec<Column>) {
    let t = ctx.table();
    let raw: Vec<String> = vars.iter().map(|&v| t.datasets[v].title.clone()).collect();
    let cols: Vec<Column> = vars
        .iter()
        .zip(unique_names(&raw))
        .map(|(&dataset, name)| {
            let levels = if variance_analysis::input::is_categorical(t, dataset) {
                t.levels(dataset)
            } else {
                Vec::new()
            };
            Column { dataset, name, levels }
        })
        .collect();
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&cols.iter().map(|c| c.name.clone()).collect::<Vec<_>>());
    for r in 0..t.used_rows() {
        let texts: Vec<Option<String>> = cols
            .iter()
            .map(|c| if c.levels.is_empty() { None } else { t.category(c.dataset, r) })
            .collect();
        let nums: Vec<Option<f64>> = cols
            .iter()
            .map(|c| if c.levels.is_empty() { t.value(c.dataset, 0, r) } else { None })
            .collect();
        if texts.iter().all(Option::is_none) && nums.iter().all(Option::is_none) {
            continue;
        }
        let fields: Vec<CsvField<'_>> = cols
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if c.levels.is_empty() {
                    CsvField::Num(nums[i])
                } else {
                    CsvField::Text(texts[i].as_deref().unwrap_or(""))
                }
            })
            .collect();
        csv.row(&fields);
    }
    (csv.finish(), cols)
}

/// Python list of the terms: each term a list of `(variable, power)` factors.
pub(crate) fn terms_py(terms: &[ModelTerm], names: &HashMap<usize, String>) -> String {
    let items: Vec<String> = terms
        .iter()
        .map(|term| {
            let factors: Vec<String> =
                term.iter().map(|&(v, p)| format!("({}, {p})", pystr(&names[&v]))).collect();
            format!("[{}]", factors.join(", "))
        })
        .collect();
    format!("[{}]", items.join(", "))
}

/// Builds the design matrix of a list of terms, as Variance names its columns.
const DESIGN_PY: &str = r"complete = np.ones(len(raw_cols[Y_NAME]), dtype=bool)
values = {}
for name in raw_cols:
    if name in LEVELS:
        values[name] = np.array([v.strip() for v in raw_cols[name]])
        complete &= np.isin(values[name], LEVELS[name])
    else:
        values[name] = col_nums(name)
        complete &= np.isfinite(values[name])
values = {name: v[complete] for name, v in values.items()}
y = values[Y_NAME]
n = len(y)

def var_columns(name, power):
    # A categorical variable gives one indicator per level present after the first.
    if name in LEVELS:
        present = [lv for lv in LEVELS[name] if np.any(values[name] == lv)]
        return [(f'{name}[{lv}]', (values[name] == lv).astype(float)) for lv in present[1:]]
    return [(name if power == 1 else f'{name}^{power}', values[name] ** power)]

def build_design(terms, add_intercept):
    columns = [('Intercept', np.ones(n))] if add_intercept else []
    for term in terms:
        acc = [('', np.ones(n))]
        for name, power in term:
            acc = [(f'{an}:{vn}' if an else vn, av * vv)
                   for an, av in acc for vn, vv in var_columns(name, power)]
        columns += acc
    names = [c[0] for c in columns]
    return names, (np.column_stack([c[1] for c in columns]) if columns else np.zeros((n, 0)))

names, X = build_design(FULL_TERMS, INTERCEPT)
k = X.shape[1]
print(names)";

/// Least squares as Variance computes them.
const OLS_PY: &str = r"def shift(u):
    return u[0] + np.mean(u - u[0])

def qr_resid(M, v):
    # Residual of v projected on the columns of M (QR, whatever the scales of the columns).
    if M.shape[1] == 0:
        return v
    Q, _ = np.linalg.qr(M)
    return v - Q @ (Q.T @ v)

def kept_columns(M):
    # A column (almost) collinear with the previous ones is left out (tolerance 1e-9).
    keep = []
    for j in range(M.shape[1]):
        v = M[:, j]
        n0 = math.sqrt(np.sum(v * v))
        if not n0 > 0:
            continue
        r = qr_resid(M[:, keep], v)
        if math.sqrt(np.sum(r * r)) > 1e-9 * n0:
            keep.append(j)
    return keep

def least_squares(M, yv, add_intercept):
    keep = kept_columns(M)
    r = len(keep)
    Mk = M[:, keep]
    if add_intercept:
        m = np.array([0.0] + [shift(Mk[:, j]) for j in range(1, r)])
        sy = shift(yv)
    else:
        m, sy = np.zeros(r), 0.0
    Zc = Mk - m
    if add_intercept:
        Zc[:, 0] = 1.0
    yc = yv - sy
    sc = np.sqrt(np.sum(Zc ** 2, axis=0))
    Q, R = np.linalg.qr(Zc / sc)
    bs = np.linalg.solve(R, Q.T @ yc)
    e = yc - (Zc / sc) @ bs
    Rinv = np.linalg.inv(R)
    b1, V1 = bs / sc, (Rinv @ Rinv.T) / np.outer(sc, sc)
    Tm = np.eye(r)
    if add_intercept and r > 1:
        Tm[0, 1:] = -m[1:]
    b, V = Tm @ b1, Tm @ V1 @ Tm.T
    if add_intercept:
        b[0] += sy
    coef = np.full(M.shape[1], np.nan)
    coef[keep] = b
    cov = np.full((M.shape[1], M.shape[1]), np.nan)
    cov[np.ix_(keep, keep)] = V
    return dict(coef=coef, cov=cov, rss=np.sum(e * e), rank=r, keep=keep, yc=yc, e=e)

def vif(Mk, j, intercept_col):
    centered = lambda u: u - shift(u)
    tc = centered(Mk[:, j])
    tss = np.sum(tc ** 2)
    if not tss > 0:
        return float('nan')
    others = [c for c in range(Mk.shape[1]) if c != j and c not in intercept_col]
    Z = np.column_stack([np.ones(len(tc))] + [centered(Mk[:, c]) for c in others])
    Z = Z[:, kept_columns(Z)]
    rss = np.sum(qr_resid(Z, tc) ** 2)
    return float('inf') if rss <= 1e-18 * tss else float(tss / rss)

def ss_model(g):
    fc = g['yc'] - g['e']
    if g['rank'] - int(INTERCEPT) == 0:
        return 0.0
    return np.sum((fc - np.mean(g['yc'])) ** 2) if INTERCEPT else np.sum(fc ** 2)

def ss_total(g):
    return np.sum((g['yc'] - np.mean(g['yc'])) ** 2) if INTERCEPT else np.sum(y ** 2)

def aicc(rss, kk):
    return n * np.log(rss / n) + 2 * kk + 2 * kk * (kk + 1) / np.float64(n - kk - 1)

fit = least_squares(X, y, INTERCEPT)
dfr = n - fit['rank']
s2 = fit['rss'] / dfr
tq = stats.t.ppf(0.5 + CONF / 2, dfr)
est = {key: [] for key in ('b', 'se', 'ci_lo', 'ci_hi', 't', 'p', 'vif')}
for j in range(k):
    b = fit['coef'][j]
    se = math.sqrt(max(0.0, s2 * fit['cov'][j, j])) if np.isfinite(b) else float('nan')
    est['b'].append(b)
    est['se'].append(se)
    est['ci_lo'].append(b - tq * se)
    est['ci_hi'].append(b + tq * se)
    est['t'].append(abs(b / se))
    est['p'].append(float(2 * stats.t.sf(abs(b / se), dfr)))
    if not np.isfinite(b) or (INTERCEPT and j == 0):
        est['vif'].append(float('nan'))
    else:
        est['vif'].append(vif(X[:, fit['keep']], fit['keep'].index(j), [0] if INTERCEPT else []))
sst = ss_total(fit)
kp = fit['rank'] - int(INTERCEPT)
r2 = ss_model(fit) / sst
results.update(df=dfr, multiple_r=math.sqrt(max(r2, 0)), r2=r2,
               adj_r2=1 - (fit['rss'] / sst) * (n - int(INTERCEPT)) / dfr,
               ss=fit['rss'], syx=math.sqrt(s2), rmse=math.sqrt(fit['rss'] / n),
               aicc=aicc(fit['rss'], fit['rank'] + 1), dfn=kp, dfd=dfr, n=n)
results['f'] = (ss_model(fit) / kp) / s2 if kp > 0 else float('nan')
results['p_f'] = float(stats.f.sf(results['f'], kp, dfr)) if kp > 0 else float('nan')
if SIMPLER_TERMS is not None:
    _, Xs = build_design(SIMPLER_TERMS, INTERCEPT)
    g = least_squares(Xs, y, INTERCEPT)
    dfn = (n - g['rank']) - dfr
    fc = (np.sum((g['e'] - fit['e']) ** 2) / dfn) / (fit['rss'] / dfr) if dfn > 0 else float('nan')
    a_s, a_f = aicc(g['rss'], g['rank'] + 1), results['aicc']
    results.update(cmp_f=fc, cmp_dfn=dfn, cmp_dfd=dfr,
                   cmp_p=float(stats.f.sf(fc, dfn, dfr)) if dfn > 0 else float('nan'),
                   cmp_r2_simple=ss_model(g) / ss_total(g), cmp_r2_full=r2,
                   cmp_aicc_simple=a_s, cmp_aicc_full=a_f,
                   cmp_prob=100 / (1 + np.exp(0.5 * (a_f - a_s))))
print(est)
print(results)";

/// Poisson regression by iteratively reweighted least squares.
const POISSON_PY: &str = r"from scipy import special

def shift(u):
    return u[0] + np.mean(u - u[0])

def poisson_fit(M, yv, add_intercept):
    nc = M.shape[1]
    m, sc = np.zeros(nc), np.ones(nc)
    for j in range(nc):
        if add_intercept and j == 0:
            continue
        if add_intercept:
            m[j] = shift(M[:, j])
        rms = math.sqrt(np.mean((M[:, j] - m[j]) ** 2))
        if rms > 0:
            sc[j] = rms
    Z = (M - m) / sc
    if add_intercept:
        Z[:, 0] = 1.0
    gam = np.zeros(nc)
    if add_intercept:
        gam[0] = math.log(max(np.mean(yv), 1e-10))
    deviance = lambda mu: 2 * float(np.sum(np.where(yv > 0, yv * np.log(np.where(yv > 0, yv, 1) / mu)
                                                    - (yv - mu), mu)))
    dev = deviance(np.exp(Z @ gam))
    for _ in range(300):
        eta = Z @ gam
        mu = np.exp(eta)
        w = np.sqrt(mu)
        gam = np.linalg.lstsq(Z * w[:, None], (eta + (yv - mu) / mu) * w, rcond=None)[0]
        new = deviance(np.exp(Z @ gam))
        done = abs(new - dev) / (abs(new) + 0.1) < 1e-15
        dev = new
        if done:
            break
    # A coefficient at the level of rounding noise (below 1e-10 for a scaled predictor) is 0.
    small = (np.arange(nc) >= int(add_intercept)) & (np.abs(gam) < 1e-10)
    gam[small] = 0.0
    mu = np.exp(Z @ gam)
    Vz = np.linalg.inv(Z.T @ (Z * mu[:, None]))
    Tm = np.diag(1 / sc)
    if add_intercept and nc > 1:
        Tm[0, 1:] = -m[1:] / sc[1:]
    ll = float(np.sum(yv * np.log(np.maximum(mu, 1e-300)) - mu - special.gammaln(yv + 1)))
    return dict(b=Tm @ gam, V=Tm @ Vz @ Tm.T, ll=ll, dev=deviance(mu), k=nc)

def aicc(ll, kk):
    return -2 * ll + 2 * kk + 2 * kk * (kk + 1) / np.float64(n - kk - 1)

z = stats.norm.ppf(0.5 + CONF / 2)
fit = poisson_fit(X, y, INTERCEPT)
est = {key: [] for key in ('b', 'se', 'ci_lo', 'ci_hi', 't', 'p', 'rr', 'rr_ci_lo', 'rr_ci_hi')}
for j in range(k):
    b, se = fit['b'][j], math.sqrt(fit['V'][j, j])
    for key, v in (('b', b), ('se', se), ('ci_lo', b - z * se), ('ci_hi', b + z * se),
                   ('t', abs(b / se)), ('p', float(2 * stats.norm.sf(abs(b / se)))),
                   ('rr', np.exp(b)), ('rr_ci_lo', np.exp(b - z * se)),
                   ('rr_ci_hi', np.exp(b + z * se))):
        est[key].append(v)
if INTERCEPT:
    yb = np.mean(y)
    ll0 = float(np.sum(y * math.log(max(yb, 1e-300)) - yb - special.gammaln(y + 1)))
else:
    ll0 = float(np.sum(-1 - special.gammaln(y + 1)))
dfl = fit['k'] - int(INTERCEPT)
results.update(deviance=fit['dev'], loglik=fit['ll'], aicc=aicc(fit['ll'], fit['k']),
               lr_chi2=2 * (fit['ll'] - ll0))
results['lr_p'] = float(stats.chi2.sf(results['lr_chi2'], dfl)) if dfl > 0 else float('nan')
if SIMPLER_TERMS is not None:
    _, Xs = build_design(SIMPLER_TERMS, INTERCEPT)
    g = poisson_fit(Xs, y, INTERCEPT)
    chi, dfc = g['dev'] - fit['dev'], fit['k'] - Xs.shape[1]
    a_s, a_f = aicc(g['ll'], Xs.shape[1]), results['aicc']
    results.update(cmp_chi2=chi, cmp_df=dfc, cmp_p=float(stats.chi2.sf(max(chi, 0), dfc)),
                   cmp_aicc_simple=a_s, cmp_aicc_full=a_f,
                   cmp_prob=100 / (1 + np.exp(0.5 * (a_f - a_s))))
print(est)
print(results)";

/// Negative binomial (NB2) regression: the maximum of the likelihood over the coefficients and
/// `ln θ`, found by `scipy.optimize` from the Poisson estimates, then Newton steps to full precision.
const NEGBIN_PY: &str = r"from scipy import optimize, special

def shift(u):
    return u[0] + np.mean(u - u[0])

def nb_ll(yv, mu, th):
    m = np.maximum(mu, 1e-300)
    return float(np.sum(
        special.gammaln(yv + th) - special.gammaln(th) - special.gammaln(yv + 1)
        + np.where(yv > 0, yv * np.log(m / (m + th)), 0.0)
        - th * np.log1p(m / th)
    ))

def nb_dev(yv, mu, th):
    m = np.maximum(mu, 1e-300)
    return 2.0 * float(np.sum(
        np.where(yv > 0, yv * np.log(np.where(yv > 0, yv, 1.0) / m), 0.0)
        - (yv + th) * np.log1p((yv - m) / (m + th))
    ))

def score_info(yv, mu, th):
    # First and minus second derivative of the log-likelihood in theta (the differences of
    # digamma and trigamma functions are sums over 0..y-1)
    d1 = np.array([np.sum(1.0 / (th + np.arange(int(v)))) for v in yv])
    d2 = np.array([np.sum(1.0 / (th + np.arange(int(v))) ** 2) for v in yv])
    return (float(np.sum(d1 - np.log1p(mu / th) + (mu - yv) / (mu + th))),
            float(np.sum(d2 - 1.0 / th + 2.0 / (mu + th) - (yv + th) / (mu + th) ** 2)))

def theta_ml(yv, mu):
    # Maximum likelihood theta at fixed means (infinite: no more variable than Poisson counts)
    if score_info(yv, mu, 1e6)[0] > 0:
        return math.inf
    th = len(yv) / float(np.sum((yv / mu - 1) ** 2))
    for _ in range(200):
        sc, inf = score_info(yv, mu, th)
        step = max(sc / inf if inf > 0 else 0.5 * th * np.sign(sc), -0.5 * th)
        th += step
        if abs(step) < 1e-13 * th:
            break
    return th

def nb_fit(M, yv, add_intercept):
    nc = M.shape[1]
    m, sc = np.zeros(nc), np.ones(nc)
    for j in range(nc):
        if add_intercept and j == 0:
            continue
        if add_intercept:
            m[j] = shift(M[:, j])
        rms = math.sqrt(np.mean((M[:, j] - m[j]) ** 2))
        if rms > 0:
            sc[j] = rms
    Z = (M - m) / sc
    if add_intercept:
        Z[:, 0] = 1.0
    gam = np.zeros(nc)
    if add_intercept:
        gam[0] = math.log(max(np.mean(yv), 1e-10))
    # Initial Poisson fit
    for _ in range(100):
        eta = np.clip(Z @ gam, -700, 700)
        mu = np.exp(eta)
        w = np.sqrt(np.maximum(mu, 1e-12))
        new = np.linalg.lstsq(Z * w[:, None], (eta + (yv - mu) / np.maximum(mu, 1e-12)) * w, rcond=None)[0]
        if np.max(np.abs(new - gam)) < 1e-10:
            gam = new
            break
        gam = new
    mu_p = np.exp(np.clip(Z @ gam, -700, 700))
    ll_p = float(np.sum(yv * np.log(np.maximum(mu_p, 1e-300)) - mu_p - special.gammaln(yv + 1)))
    def means(v):
        return np.exp(np.clip(Z @ v[:nc], -700, 700))
    def minus_ll(v):
        return -nb_ll(yv, means(v), math.exp(min(v[nc], 100.0)))
    def gradient(v):
        mu, t = means(v), math.exp(min(v[nc], 100.0))
        return -np.append(Z.T @ (t * (yv - mu) / (t + mu)), t * score_info(yv, mu, t)[0])
    def hessian(v):
        mu, t = means(v), math.exp(min(v[nc], 100.0))
        sc_t, inf_t = score_info(yv, mu, t)
        H = np.empty((nc + 1, nc + 1))
        H[:nc, :nc] = Z.T @ (Z * (t * mu * (yv + t) / (t + mu) ** 2)[:, None])
        H[:nc, nc] = H[nc, :nc] = -Z.T @ (t * (yv - mu) * mu / (t + mu) ** 2)
        H[nc, nc] = t ** 2 * inf_t - t * sc_t
        return H
    v = np.append(gam, math.log(theta_ml(yv, mu_p)))
    v = optimize.minimize(minus_ll, v, jac=gradient, hess=hessian, method='trust-exact',
                          options=dict(gtol=1e-8, maxiter=2000)).x
    for _ in range(30):
        step = np.linalg.solve(hessian(v), -gradient(v))
        v = v + step
        if np.max(np.abs(step) / (np.abs(v) + 1.0)) < 1e-10:
            break
    gam, th, mu = v[:nc], math.exp(v[nc]), means(v)
    ll, se_th = nb_ll(yv, mu, th), 1.0 / math.sqrt(score_info(yv, mu, th)[1])
    w = th * mu / (th + mu)
    Vz = np.linalg.inv(Z.T @ (Z * w[:, None]))
    Tm = np.diag(1 / sc)
    if add_intercept and nc > 1:
        Tm[0, 1:] = -m[1:] / sc[1:]
    return dict(b=Tm @ gam, V=Tm @ Vz @ Tm.T, th=th, se_th=se_th, ll=ll, ll_p=ll_p, dev=nb_dev(yv, mu, th), k=nc)

def aicc_nb(ll, kk):
    kp = kk + 1
    return -2 * ll + 2 * kp + 2 * kp * (kp + 1) / np.float64(n - kp - 1) if n > kp + 1 else float('nan')

z = stats.norm.ppf(0.5 + CONF / 2)
fit = nb_fit(X, y, INTERCEPT)
est = {key: [] for key in ('b', 'se', 'ci_lo', 'ci_hi', 't', 'p', 'rr', 'rr_ci_lo', 'rr_ci_hi')}
for j in range(k):
    b, se = fit['b'][j], math.sqrt(fit['V'][j, j])
    for key, v in (('b', b), ('se', se), ('ci_lo', b - z * se), ('ci_hi', b + z * se),
                   ('t', abs(b / se)), ('p', float(2 * stats.norm.sf(abs(b / se)))),
                   ('rr', np.exp(b)), ('rr_ci_lo', np.exp(b - z * se)),
                   ('rr_ci_hi', np.exp(b + z * se))):
        est[key].append(v)
mu0 = np.full(n, max(np.mean(y), 1e-300) if INTERCEPT else 1.0)
th0 = theta_ml(y, mu0)
ll0 = nb_ll(y, mu0, th0) if math.isfinite(th0) else float(np.sum(y * np.log(mu0) - mu0 - special.gammaln(y + 1)))
dfl = fit['k'] - int(INTERCEPT)
lr_pois = max(2 * (fit['ll'] - fit['ll_p']), 0.0)
results.update(theta=fit['th'], se_theta=fit['se_th'], alpha=1.0 / fit['th'],
               deviance=fit['dev'], loglik=fit['ll'], aicc=aicc_nb(fit['ll'], fit['k']),
               lr_chi2=max(2 * (fit['ll'] - ll0), 0.0),
               lr_pois_chi2=lr_pois,
               lr_pois_p=float(0.5 * stats.chi2.sf(lr_pois, 1)) if lr_pois > 0 else 1.0)
results['lr_p'] = float(stats.chi2.sf(results['lr_chi2'], dfl)) if dfl > 0 else float('nan')
if SIMPLER_TERMS is not None:
    _, Xs = build_design(SIMPLER_TERMS, INTERCEPT)
    g = nb_fit(Xs, y, INTERCEPT)
    chi, dfc = 2 * (fit['ll'] - g['ll']), fit['k'] - Xs.shape[1]
    a_s, a_f = aicc_nb(g['ll'], Xs.shape[1]), results['aicc']
    results.update(cmp_chi2=chi, cmp_df=dfc, cmp_p=float(stats.chi2.sf(max(chi, 0), dfc)),
                   cmp_aicc_simple=a_s, cmp_aicc_full=a_f,
                   cmp_prob=100 / (1 + np.exp(0.5 * (a_f - a_s))))
print(est)
print(results)";

/// The section that fits the model, by the method chosen.
fn emit_fit(s: &mut PyScript, method: &str) {
    match method {
        "poisson" => {
            s.section("Régression de Poisson", "Poisson regression");
            s.note(
                "Modèle linéaire généralisé de Poisson (lien log) ajusté par moindres carrés \
                 itérativement repondérés sur les colonnes centrées et réduites, puis ramené à \
                 l'échelle d'origine ; covariance (Xᵀ diag(μ) X)⁻¹, statistiques z de Wald, \
                 rapports de taux exp(β). Le test du rapport de vraisemblance compare au modèle \
                 sans variable (ou à tous les coefficients nuls sans constante).",
                "Poisson generalized linear model (log link) fitted by iteratively reweighted least \
                 squares on the centered and scaled columns, then brought back to the original \
                 scale; covariance (Xᵀ diag(μ) X)⁻¹, Wald z statistics, rate ratios exp(β). The \
                 likelihood ratio test compares with the model without variable (or with every \
                 coefficient zero without constant).",
            );
            s.code(POISSON_PY);
        }
        "negbin" => {
            s.section("Régression binomiale négative", "Negative binomial regression");
            s.note(
                "Modèle binomial négatif (NB2, lien log, Var(Y) = μ + μ²/θ) : les coefficients et θ \
                 maximisent ensemble la vraisemblance (scipy.optimize, à partir des estimations \
                 de Poisson), sur les colonnes centrées et réduites, puis sont ramenés à \
                 l'échelle d'origine. Le test de surdispersion compare au modèle de Poisson \
                 (mélange 50:50 de χ² à 0 et 1 ddl).",
                "Negative binomial model (NB2, log link, Var(Y) = μ + μ²/θ): the coefficients and θ \
                 maximize the likelihood together (scipy.optimize, from the Poisson estimates), \
                 on the centered and scaled columns, then are brought back to the original \
                 scale. The overdispersion test compares with the Poisson model (50:50 mixture \
                 of χ² with 0 and 1 df).",
            );
            s.code(NEGBIN_PY);
        }
        _ => {
            s.section(
                "Régression linéaire multiple (moindres carrés)",
                "Multiple linear regression (least squares)",
            );
            s.note(
                "Comme Variance : les colonnes presque colinéaires aux précédentes sont écartées \
                 (tolérance 1e-9) ; les autres sont centrées et mises à l'échelle avant une \
                 décomposition QR, puis les estimations sont ramenées à l'échelle d'origine. Le VIF \
                 d'une colonne vaut SC totale / SC résiduelle de sa régression sur les autres.",
                "As Variance does: the columns almost collinear with the previous ones are left out \
                 (tolerance 1e-9); the others are centered and scaled before a QR decomposition, \
                 then the estimates are brought back to the original scale. The VIF of a column is \
                 total SS / residual SS of its regression on the others.",
            );
            s.code(OLS_PY);
        }
    }
}

/// Exports a multiple linear, Poisson, or negative binomial regression to CSV + Python.
pub(crate) fn export_multiple_linear(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let y_var = variance_analysis::input::dataset_param(ctx.input, "y", 0);
    let (full, simpler) = variance_analysis::model_terms(ctx.input, y_var)
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    let method = ctx.s("method", "ls");
    let is_count = matches!(method, "poisson" | "negbin");
    let est = ctx.book().rows("Parameter estimates");
    if is_count && est.iter().any(|r| r.label == "Warning") {
        return Err(PyExportError::OptionNotCovered(
            "a count regression fit that Variance flags as unreliable (no convergence or Poisson boundary)"
                .into(),
        ));
    }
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
    let (fr, en) = match method {
        "poisson" => ("Régression de Poisson", "Poisson regression"),
        "negbin" => ("Régression binomiale négative", "Negative binomial regression"),
        _ => ("Régression linéaire multiple", "Multiple linear regression"),
    };
    let mut s = ctx.script(fr, en);
    s.section("Les variables du modèle", "The variables of the model");
    s.note(
        "Variable dépendante Y et variables explicatives du modèle ; les lignes incomplètes \
         sont retirées. Une variable qualitative donne une indicatrice par niveau présent après \
         le premier ; une interaction est le produit de ses colonnes, une puissance celle de la \
         variable.",
        "Dependent variable Y and explanatory variables of the model; the incomplete rows are \
         removed. A categorical variable gives one indicator per level present after the first; \
         an interaction is the product of its columns, a power that of the variable.",
    );
    let levels: Vec<String> = cols
        .iter()
        .filter(|c| !c.levels.is_empty())
        .map(|c| {
            let lv: Vec<String> = c.levels.iter().map(|l| pystr(l)).collect();
            format!("{}: [{}]", pystr(&c.name), lv.join(", "))
        })
        .collect();
    s.code(&format!(
        "Y_NAME = {}\nLEVELS = {{{}}}\nFULL_TERMS = {}\nSIMPLER_TERMS = {}\nINTERCEPT = {}\nCONF = {}",
        pystr(&names[&y_var]),
        levels.join(", "),
        terms_py(&full, &names),
        simpler.as_ref().map_or_else(|| "None".to_string(), |t| terms_py(t, &names)),
        pybool(ctx.b("intercept", true)),
        pynum(ctx.conf())
    ));
    s.note(
        "Comme dans Variance, une division par zéro donne ∞ ou NaN au lieu d'arrêter le script.",
        "As in Variance, a division by zero gives ∞ or NaN instead of stopping the script.",
    );
    s.code("np.seterr(divide='ignore', invalid='ignore', over='ignore')");
    s.code(DESIGN_PY);
    emit_fit(&mut s, method);
    checks(ctx, &mut s, is_count);
    Ok(Export { script: s.finish(), data })
}

/// Compares the estimates, the goodness of fit, the rate ratios and the comparison of models.
fn checks(ctx: &Ctx<'_>, s: &mut PyScript, is_count: bool) {
    let est = ctx.book().rows("Parameter estimates");
    let first_header = est.iter().position(|r| r.style == RowStyle::Header).unwrap_or(est.len());
    let mut index = HashMap::new();
    let rows =
        est[..first_header].iter().filter(|r| r.style == RowStyle::Normal && r.label != "Warning");
    for (j, r) in rows.enumerate() {
        index.insert(r.label.clone(), j);
        let row = Some(r);
        s.check(format!("{}: estimate", r.label), format!("est['b'][{j}]"), num(row, 0));
        s.check(format!("{}: SE", r.label), format!("est['se'][{j}]"), num(row, 1));
        let (lo, hi) = interval(row, 2);
        s.check(format!("{}: CI lower limit", r.label), format!("est['ci_lo'][{j}]"), lo);
        s.check(format!("{}: CI upper limit", r.label), format!("est['ci_hi'][{j}]"), hi);
        s.check(format!("{}: |t| or |z|", r.label), format!("est['t'][{j}]"), num(row, 3));
        s.check(format!("{}: P value", r.label), format!("est['p'][{j}]"), num(row, 4));
        if !is_count {
            s.check(format!("{}: VIF", r.label), format!("est['vif'][{j}]"), num(row, 5));
        }
    }
    let rest = &est[first_header..];
    for (label, key) in [
        ("Degrees of freedom", "df"),
        ("Multiple R", "multiple_r"),
        ("R squared", "r2"),
        ("Adjusted R squared", "adj_r2"),
        ("Sum of squares", "ss"),
        ("Sy.x", "syx"),
        ("RMSE", "rmse"),
        ("Dispersion (θ)", "theta"),
        ("SE of θ", "se_theta"),
        ("Overdispersion (α = 1/θ)", "alpha"),
        ("AICc", "aicc"),
        ("F", "f"),
        ("DFn", "dfn"),
        ("DFd", "dfd"),
        ("P value", "p_f"),
        ("Number of observations", "n"),
        ("Deviance", "deviance"),
        ("Log likelihood", "loglik"),
    ] {
        if let Some(r) = find(rest, label) {
            // An R² of zero is rounding noise on either side.
            let absolute = if label.contains("squared") { 1e-12 } else { 0.0 };
            s.check_tol(label, format!("results['{key}']"), num(Some(r), 0), 1e-6, absolute);
        }
    }
    if let Some(r) = rest.iter().find(|r| r.label.starts_with("Likelihood ratio χ²")) {
        s.check("Likelihood ratio chi-square", "results['lr_chi2']", num(Some(r), 0));
        s.check("Likelihood ratio P value", "results['lr_p']", num(Some(r), 4));
    }
    if let Some(r) = find(rest, "Overdispersion test vs Poisson (LR χ²)") {
        // The difference of two log-likelihoods, close to zero without overdispersion.
        s.check_tol(
            "Overdispersion LR chi-square",
            "results['lr_pois_chi2']",
            num(Some(r), 0),
            1e-6,
            1e-9,
        );
        s.check("Overdispersion LR P value", "results['lr_pois_p']", num(Some(r), 4));
    }
    for r in ctx.book().rows("Rate ratios").iter().filter(|r| r.style == RowStyle::Normal) {
        let Some(&j) = index.get(&r.label) else { continue };
        s.check(format!("{}: rate ratio", r.label), format!("est['rr'][{j}]"), num(Some(r), 0));
        let (lo, hi) = interval(Some(r), 1);
        s.check(
            format!("{}: rate ratio, CI lower limit", r.label),
            format!("est['rr_ci_lo'][{j}]"),
            lo,
        );
        s.check(
            format!("{}: rate ratio, CI upper limit", r.label),
            format!("est['rr_ci_hi'][{j}]"),
            hi,
        );
    }
    let cmp = ctx.book().rows("Comparison of models");
    for (label, key) in [
        ("F", "cmp_f"),
        ("DFn", "cmp_dfn"),
        ("DFd", "cmp_dfd"),
        ("Chi-square", "cmp_chi2"),
        ("df", "cmp_df"),
        ("P value", "cmp_p"),
        ("R squared (simpler model)", "cmp_r2_simple"),
        ("R squared (full model)", "cmp_r2_full"),
        ("AICc (simpler model)", "cmp_aicc_simple"),
        ("AICc (full model)", "cmp_aicc_full"),
        ("Probability the full model is better (%)", "cmp_prob"),
    ] {
        if let Some(r) = find(cmp, label) {
            s.check(format!("Comparison: {label}"), format!("results['{key}']"), num(Some(r), 0));
        }
    }
}
