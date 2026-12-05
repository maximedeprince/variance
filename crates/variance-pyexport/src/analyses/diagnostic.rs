//! ROC curves and Bland-Altman method comparison.

use super::{Ctx, column_values, need_raw_values, row_values, trim_rows, wide_columns_csv};
use crate::script::{
    PyScript, find, find_prefix, find_suffix, interval, num, pybool, pynum, pystr, text_num,
    unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::RowStyle;

/// Python implementation of the ROC curve, Hanley-McNeil SE, score/Wald CI, and cutoffs.
const ROC_PY: &str = r"cc = col_nums(CTRL_COL)
pp = col_nums(PAT_COL)
cc = SGN * cc[np.isfinite(cc)]
pp = SGN * pp[np.isfinite(pp)]
nC, nP = len(cc), len(pp)
A = float(np.mean((pp[:, None] > cc[None, :]).astype(float) + 0.5 * (pp[:, None] == cc[None, :])))

def se_at(th):
    return math.sqrt((th * (1.0 - th) + (nP - 1) * (th / (2.0 - th) - th * th)
                      + (nC - 1) * (2.0 * th * th / (1.0 + th) - th * th)) / (nP * nC))

z = float(stats.norm.ppf(0.5 + CONF / 2.0))
se = se_at(A)
results.update(auc=A, se=se, n_controls=float(nC), n_patients=float(nP))
if WALD:
    results['auc_ci_lo'] = max(0.0, A - z * se)
    results['auc_ci_hi'] = min(1.0, A + z * se)
else:
    def gap(th):
        return abs(A - th) - z * se_at(th)
    def solve_bound(inside, outside):
        if gap(outside) <= 0.0:
            return outside
        for _ in range(200):
            mid = 0.5 * (inside + outside)
            if gap(mid) > 0.0:
                outside = mid
            else:
                inside = mid
        return 0.5 * (inside + outside)
    results['auc_ci_lo'] = solve_bound(A, 0.0)
    results['auc_ci_hi'] = solve_bound(A, 1.0)

N = nP + nC
_, tt = np.unique(np.concatenate([cc, pp]), return_counts=True)
se0 = math.sqrt(((N + 1) - float(np.sum(tt ** 3 - tt)) / (N * (N - 1))) / (12.0 * nP * nC))
results['p'] = float(2.0 * stats.norm.sf(abs((A - 0.5) / se0))) if se0 > 0.0 else 1.0

def prop_ci(k, n):
    if EXACT_CI:
        ci = stats.binomtest(int(k), int(n)).proportion_ci(confidence_level=CONF, method='exact')
        return float(ci.low), float(ci.high)
    ph = k / n
    den = 1.0 + z * z / n
    ctr = (ph + z * z / (2.0 * n)) / den
    hw = z * math.sqrt((ph * (1.0 - ph) + z * z / (4.0 * n)) / n) / den
    return max(0.0, ctr - hw), min(1.0, ctr + hw)

u = np.unique(np.concatenate([cc, pp]))
cuts = (0.5 * (u[:-1] + u[1:]))[::-1] if len(u) > 1 else np.array([], dtype=float)
best, best_sum = None, float('-inf')
for idx, cu in enumerate(cuts, start=1):
    tp = int(np.sum(pp > cu))
    tn = int(np.sum(cc <= cu))
    se_i, sp_i = tp / nP, tn / nC
    a_lo, a_hi = prop_ci(tp, nP)
    b_lo, b_hi = prop_ci(tn, nC)
    results[f'se.{idx}'] = PCT * se_i
    results[f'se_ci_lo.{idx}'] = PCT * a_lo
    results[f'se_ci_hi.{idx}'] = PCT * a_hi
    results[f'sp.{idx}'] = PCT * sp_i
    results[f'sp_ci_lo.{idx}'] = PCT * b_lo
    results[f'sp_ci_hi.{idx}'] = PCT * b_hi
    results[f'lr.{idx}'] = (se_i / (1.0 - sp_i)) if sp_i < 1.0 else (float('inf') if se_i > 0.0 else float('nan'))
    results[f'lrn.{idx}'] = ((1.0 - se_i) / sp_i) if sp_i > 0.0 else float('inf')
    results[f'j.{idx}'] = se_i + sp_i - 1.0
    if se_i + sp_i >= best_sum:
        best_sum, best = se_i + sp_i, idx
if best is not None:
    results['youden'] = best_sum - 1.0
    results['youden_cutoff'] = SGN * float(cuts[best - 1])";

/// Appends ROC curve comparison checks against Variance's results tabs.
fn check_roc(ctx: &Ctx<'_>, s: &mut PyScript) {
    let area = ctx.book().rows("Area under the ROC curve");
    s.check("Area under ROC curve", "results['auc']", num(find(area, "Area"), 0));
    s.check("Std. Error", "results['se']", num(find(area, "Std. Error"), 0));
    let (alo, ahi) = interval(find(area, &ctx.ci_label()), 0);
    s.check("AUC CI, lower", "results['auc_ci_lo']", alo);
    s.check("AUC CI, upper", "results['auc_ci_hi']", ahi);
    s.check("P value", "results['p']", num(find(area, "P value"), 0));
    s.check(
        "Controls (Negative)",
        "results['n_controls']",
        num(find(area, "Controls (Negative)"), 0),
    );
    s.check(
        "Patients (Positive)",
        "results['n_patients']",
        num(find(area, "Patients (Positive)"), 0),
    );
    if let Some(r) = find(area, "Maximum Youden index") {
        s.check("Maximum Youden index", "results['youden']", num(Some(r), 0));
    }
    if let Some(r) = find(area, "Cutoff") {
        s.check_tol(
            "Youden cutoff",
            "results['youden_cutoff']",
            text_num(Some(r), 0, 0),
            1e-3,
            1e-6,
        );
    }
    let cut = ctx.book().rows("Sensitivity and specificity");
    let lines: Vec<_> = cut.iter().filter(|r| r.style == RowStyle::Normal).collect();
    let step = (lines.len() / 20).max(1);
    for (idx, r) in lines.iter().enumerate() {
        if idx % step != 0 && idx + 1 != lines.len() {
            continue;
        }
        let k = idx + 1;
        s.check(format!("Cutoff {k}: sensitivity"), format!("results['se.{k}']"), num(Some(r), 0));
        s.check(format!("Cutoff {k}: specificity"), format!("results['sp.{k}']"), num(Some(r), 2));
        s.check(format!("Cutoff {k}: LR+"), format!("results['lr.{k}']"), num(Some(r), 4));
        s.check(format!("Cutoff {k}: Youden J"), format!("results['j.{k}']"), num(Some(r), 6));
    }
}

/// Exports a ROC curve to CSV + Python.
pub(crate) fn export_roc(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data(
            "ROC curve needs two columns (controls and patients).".into(),
        ));
    }
    let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let (ic, ip) =
        variance_analysis::input::pick_pair(ctx.input, "controls", "patients", &analysed);
    let names = unique_names(&[t.datasets[ic].title.clone(), t.datasets[ip].title.clone()]);
    let mut cols = vec![column_values(t, ic), column_values(t, ip)];
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let sgn = if ctx.s("direction", "higher") == "lower" { -1.0 } else { 1.0 };
    let wald = ctx.s("auc_ci", "score") == "wald";
    let pct = if ctx.b("percent", true) { 100.0 } else { 1.0 };
    let exact_ci = ctx.s("ci_method", "wilson") == "exact";
    let mut s = ctx.script("Courbe ROC", "ROC curve");
    s.section("Courbe ROC et aire sous la courbe", "ROC curve and area under the curve");
    s.note(
        "L'aire sous la courbe ROC (AUC) est la statistique de Mann-Whitney ; son erreur-type \
         suit Hanley et McNeil (1982). Les seuils sont les milieux entre valeurs distinctes \
         consécutives, classés du plus élevé au plus bas.",
        "The area under the ROC curve (AUC) is the Mann-Whitney statistic; its standard error \
         follows Hanley and McNeil (1982). Cutoffs are midpoints of consecutive distinct values, \
         ordered highest first.",
    );
    s.code(&format!(
        "CTRL_COL = {}\nPAT_COL = {}\nSGN = {}\nCONF = {}\nPCT = {}\nWALD = {}\nEXACT_CI = {}",
        pystr(&names[0]),
        pystr(&names[1]),
        pynum(sgn),
        pynum(ctx.conf()),
        pynum(pct),
        pybool(wald),
        pybool(exact_ci),
    ));
    s.code(ROC_PY);
    check_roc(ctx, &mut s);
    Ok(Export { script: s.finish(), data })
}

/// Python implementation of Bland-Altman bias, limits of agreement, and Bland & Altman (1999) CIs.
const BLAND_ALTMAN_PY: &str = r"a0, b0 = col_nums(COL_A), col_nums(COL_B)
keep = np.isfinite(a0) & np.isfinite(b0)
a, b = a0[keep], b0[keep]
avg = 0.5 * (a + b)
with np.errstate(divide='ignore', invalid='ignore'):
    if CALC == 'diff_ba':
        d = b - a
    elif CALC == 'ratio':
        d = a / b
    elif CALC == 'percent':
        d = 100.0 * (a - b) / avg
    else:
        d = a - b
ok = np.isfinite(d) & ((CALC != 'ratio') | (d > 0.0))
w = np.log1p((a[ok] - b[ok]) / b[ok]) if CALC == 'ratio' else d[ok]
back = math.exp if CALC == 'ratio' else (lambda v: float(v))
n = len(w)
m = float(w[0] + np.mean(w - w[0]))
sd_w = float(np.std(w - m, ddof=1))
z = float(stats.norm.ppf(0.5 + LEVEL / 2.0))
tq = float(stats.t.ppf(0.5 + CONF / 2.0, n - 1))
se_bias = sd_w / math.sqrt(n)
se_lim = sd_w * math.sqrt(1.0 / n + z * z / (2.0 * (n - 1)))
lo, hi = m - z * sd_w, m + z * sd_w
results.update(
    bias=back(m), sd=sd_w, n=float(n),
    bias_ci_lo=back(m - tq * se_bias), bias_ci_hi=back(m + tq * se_bias),
    loa_lo=back(lo), loa_hi=back(hi),
    loa_lo_ci_lo=back(lo - tq * se_lim), loa_lo_ci_hi=back(lo + tq * se_lim),
    loa_hi_ci_lo=back(hi - tq * se_lim), loa_hi_ci_hi=back(hi + tq * se_lim),
)";

/// Exports a Bland-Altman analysis to CSV + Python.
pub(crate) fn export_bland_altman(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data("Bland-Altman needs two data sets.".into()));
    }
    let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &analysed);
    let names = unique_names(&[t.datasets[ia].title.clone(), t.datasets[ib].title.clone()]);
    let mut cols = vec![row_values(t, ia), row_values(t, ib)];
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let calc = ctx.s("calc", "diff");
    let level = (ctx.f("limits", 95.0) / 100.0).clamp(0.5, 0.9999);
    let mut s =
        ctx.script("Comparaison de méthodes - Bland-Altman", "Method comparison - Bland-Altman");
    s.section("Analyse de Bland-Altman", "Bland-Altman analysis");
    s.note(
        "Biais moyen, écart-type des écarts, limites d'agrément (biais ± z·SD) et leurs \
         intervalles de confiance selon Bland et Altman (1999). Pour les rapports A/B, les \
         calculs sont faits sur l'échelle logarithmique puis ramenés par exponentiation.",
        "Mean bias, SD of differences, limits of agreement (bias ± z·SD) and their confidence \
         intervals per Bland and Altman (1999). For ratios A/B, calculations use the log scale \
         and are back-transformed with exp().",
    );
    s.code(&format!(
        "COL_A = {}\nCOL_B = {}\nCALC = {}\nLEVEL = {}\nCONF = {}",
        pystr(&names[0]),
        pystr(&names[1]),
        pystr(calc),
        pynum(level),
        pynum(ctx.conf()),
    ));
    s.code(BLAND_ALTMAN_PY);
    let tab = ctx.book().rows("Bias & Agreement");
    s.check("Bias", "results['bias']", num(find_prefix(tab, "Bias"), 0));
    s.check("SD of differences", "results['sd']", num(find_prefix(tab, "SD of"), 0));
    let (blo, bhi) = interval(find_suffix(tab, "CI of bias"), 0);
    s.check("CI of bias, lower", "results['bias_ci_lo']", blo);
    s.check("CI of bias, upper", "results['bias_ci_hi']", bhi);
    let (llo, lhi) = interval(find_suffix(tab, "Limits of Agreement"), 0);
    s.check("Lower limit of agreement", "results['loa_lo']", llo);
    s.check("Upper limit of agreement", "results['loa_hi']", lhi);
    let (lllo, llhi) = interval(find_suffix(tab, " of lower limit"), 0);
    s.check("CI of lower limit, lower", "results['loa_lo_ci_lo']", lllo);
    s.check("CI of lower limit, upper", "results['loa_lo_ci_hi']", llhi);
    let (hllo, hlhi) = interval(find_suffix(tab, " of upper limit"), 0);
    s.check("CI of upper limit, lower", "results['loa_hi_ci_lo']", hllo);
    s.check("CI of upper limit, upper", "results['loa_hi_ci_hi']", hlhi);
    s.check("Number of pairs", "results['n']", num(find(tab, "Number of pairs"), 0));
    Ok(Export { script: s.finish(), data })
}
