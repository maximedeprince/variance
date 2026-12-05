//! Additional descriptive & exploratory analyses: row statistics (`row_stats`), frequency
//! distributions (`frequency`), observed vs. expected frequencies (`compare_expected`),
//! Savitzky-Golay smoothing / derivatives / cumulative integral (`smooth`), P-value stack
//! adjustment (`pstack`), and outlier identification (`outliers`: ROUT & Grubbs).

use super::curves::check_xy_output;
use super::{Ctx, column_values, need_raw_values, trim_rows, wide_columns_csv, xy_wide_csv};
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pybool, pynum, pynum_list, pystr, pystr_list,
    unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Row-by-row summary statistics computation in `NumPy` / `SciPy`.
const ROW_STATS_PY: &str = r"row_col = raw_cols['Row']
val_col = col_nums('Value')
for idx, rl in enumerate(ROW_ORDER):
    x = np.array([val_col[k] for k, r in enumerate(row_col) if r == rl and math.isfinite(val_col[k])], dtype=float)
    n = len(x)
    sh = x[0]
    xs = x - sh
    m = float(np.mean(xs)) + sh
    results[f'mean.{idx}'] = m
    results[f'n.{idx}'] = float(n)
    results[f'sum.{idx}'] = float(np.sum(xs)) + n * sh
    if n >= 2:
        sdv = float(np.std(xs, ddof=1))
        sem = sdv / math.sqrt(n)
        tq = float(stats.t.ppf(0.5 + CONF / 2.0, n - 1))
        results[f'sd.{idx}'] = sdv
        results[f'sem.{idx}'] = sem
        results[f'ci_lo.{idx}'] = m - tq * sem
        results[f'ci_hi.{idx}'] = m + tq * sem
    else:
        for k in ('sd', 'sem', 'ci_lo', 'ci_hi'):
            results[f'{k}.{idx}'] = float('nan')";

/// Exports row-by-row summary statistics (Mean, SD, SEM, CI, N, Sum) to CSV + Python.
pub(crate) fn export_row_stats(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), "Value".into()]);
    let mut kept_rows = Vec::new();
    for r in 0..t.n_rows {
        let mut any = false;
        let rl = t.row_label(r);
        for &d in &ctx.input.datasets {
            for sc in &t.datasets[d].subcolumns {
                if let Some(v) = sc.get(r).and_then(variance_core::Cell::num) {
                    csv.row(&[CsvField::Text(&rl), CsvField::Num(Some(v))]);
                    any = true;
                }
            }
        }
        if any {
            kept_rows.push(rl);
        }
    }
    let data = csv.finish();
    let mut s = ctx.script("Statistiques par ligne", "Row statistics");
    s.section("Statistiques par ligne", "Row statistics");
    s.note(
        "Moyenne, écart-type, erreur-type, intervalle de confiance, effectif et somme sur toutes \
         les valeurs de chaque ligne (centrées autour de la première valeur pour préserver la \
         précision).",
        "Mean, SD, SEM, confidence interval, count and sum across all values of each row \
         (shifted by the first value to preserve precision).",
    );
    s.code(&format!("ROW_ORDER = {}\nCONF = {}", pystr_list(&kept_rows), pynum(ctx.conf())));
    s.code(ROW_STATS_PY);
    let book = ctx.book();
    let tab = book.rows("Row statistics");
    let cols = book.columns("Row statistics");
    let col = |nm: &str| cols.iter().position(|c| c == nm);
    let ci_col = col(&ctx.ci_label());
    for (i, r) in tab.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        for (key, name) in
            [("mean", "Mean"), ("sd", "SD"), ("sem", "SEM"), ("n", "N"), ("sum", "Sum")]
        {
            if let Some(c) = col(name) {
                s.check(
                    format!("{}: {name}", r.label),
                    format!("results['{key}.{i}']"),
                    num(Some(r), c),
                );
            }
        }
        if let Some(c) = ci_col {
            let (lo, hi) = interval(Some(r), c);
            s.check(format!("{}: CI lower", r.label), format!("results['ci_lo.{i}']"), lo);
            s.check(format!("{}: CI upper", r.label), format!("results['ci_hi.{i}']"), hi);
        }
    }
    Export { script: s.finish(), data }
}

/// Frequency distribution / histogram bin computation matching Variance's Freedman-Diaconis rule.
const FREQUENCY_PY: &str = r"def round_away(x):
    return np.sign(x) * np.floor(np.abs(x) + 0.5)

def q_type6(xs, p):
    m = len(xs)
    pos = p * (m + 1) - 1.0
    if pos <= 0.0:
        return float(xs[0])
    if pos >= m - 1:
        return float(xs[-1])
    lo = int(math.floor(pos))
    frac = pos - lo
    return float(xs[lo] * (1.0 - frac) + xs[lo + 1] * frac)

vals_l = [col_nums(cn)[np.isfinite(col_nums(cn))] for cn in COLS_IN]
allv = np.concatenate(vals_l) if vals_l else np.array([], dtype=float)
def tr(cnt):
    v = np.cumsum(cnt) if CUM_FLAG else cnt
    tot = float(np.sum(cnt))
    if OUTPUT_KIND == 'fractions':
        return v / tot
    if OUTPUT_KIND == 'percent':
        return 100.0 * v / tot
    return v

if MODE == 'none':
    centers = np.sort(np.unique(allv))
    out_vals = [tr(np.array([float(np.sum(cl == cx)) for cx in centers], dtype=float)) for cl in vals_l]
else:
    if MODE == 'width':
        w = WIDTH
    else:
        n = len(allv)
        w = 1.0
        if n >= 2:
            sa = np.sort(allv)
            iqr = q_type6(sa, 0.75) - q_type6(sa, 0.25)
            w0 = (2.0 * iqr / (n ** (1.0 / 3.0))) if iqr > 0.0 else (float(sa[-1] - sa[0]) / (math.log2(n) + 1.0))
            if w0 > 0.0:
                e = math.floor(math.log10(w0))
                f = w0 / (10.0 ** e)
                step = 1.0 if f < 1.5 else (2.0 if f < 2.25 else (2.5 if f < 3.5 else (5.0 if f < 7.5 else 10.0)))
                w = step * (10.0 ** e)
    first_c = FIRST_VAL if math.isfinite(FIRST_VAL) else float(round_away(np.min(allv) / w) * w)
    start = first_c - w / 2.0
    def pos(z):
        f = (z - start) / w
        r = round_away(f)
        return np.where(np.abs(f - r) <= 1e-9 * np.maximum(np.abs(r), 1.0), r, f)
    nb = int(math.floor(float(pos(np.max(allv))))) + 1
    centers = start + np.arange(nb, dtype=float) * w + w / 2.0
    out_vals = []
    for cl in vals_l:
        fp = pos(cl)
        fp = fp[fp >= 0.0]
        bins = np.minimum(np.floor(fp).astype(int), nb - 1)
        out_vals.append(tr(np.bincount(bins, minlength=nb).astype(float)))

results['classes'] = float(len(centers))
for kk, cx in enumerate(centers):
    results[f'center.{kk}'] = float(cx)
    for j, ov in enumerate(out_vals):
        results[f'val.{kk}.{j}'] = float(ov[kk])";

/// Exports a frequency distribution (histogram bins) analysis to CSV + Python.
pub(crate) fn export_frequency(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| column_values(t, g.dataset)).collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let first_val = ctx.s("first", "").trim().parse::<f64>().unwrap_or(f64::NAN);
    let mut s = ctx.script("Distribution des fréquences", "Frequency distribution");
    s.section("Distribution des fréquences", "Frequency distribution");
    s.note(
        "Répartition en classes (largeur automatique de Freedman-Diaconis ou largeur imposée), \
         effectifs, fractions ou pourcentages, cumulés ou non.",
        "Binning into classes (Freedman-Diaconis automatic width or fixed width), counts, \
         fractions or percentages, cumulative or not.",
    );
    s.code(&format!(
        "COLS_IN = {}\nMODE = {}\nOUTPUT_KIND = {}\nCUM_FLAG = {}\nWIDTH = {}\nFIRST_VAL = {}",
        pystr_list(&names),
        pystr(ctx.s("bins", "auto")),
        pystr(ctx.s("output", "counts")),
        pybool(ctx.b("cumulative", false)),
        pynum(ctx.f("width", 1.0)),
        pynum(first_val),
    ));
    s.code(FREQUENCY_PY);
    let book = ctx.book();
    let tab = book.rows("Frequency distribution");
    let hist = book.output("Histogram");
    let rows: Vec<_> = tab.iter().filter(|r| r.style == RowStyle::Normal).collect();
    s.check("Number of classes", "results['classes']", Some(rows.len() as f64));
    let step = (rows.len() / 20).max(1);
    for (k, r) in rows.iter().enumerate() {
        if k % step != 0 && k + 1 != rows.len() {
            continue;
        }
        if let Some(c) = hist.and_then(|h| h.table.x_value(k)) {
            s.check(format!("Class {} center", k + 1), format!("results['center.{k}']"), Some(c));
        }
        for (j, nm) in names.iter().enumerate() {
            s.check(
                format!("Class {} ({nm})", k + 1),
                format!("results['val.{k}.{j}']"),
                num(Some(r), j),
            );
        }
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports observed vs. expected frequencies (chi-square goodness of fit or exact binomial test).
pub(crate) fn export_compare_expected(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let d0 =
        *ctx.input.datasets.first().ok_or_else(|| PyExportError::Data("No data set.".into()))?;
    let mut cols = vec![column_values(t, d0)];
    trim_rows(&mut cols);
    let cname = t.datasets[d0].title.clone();
    let data = wide_columns_csv(std::slice::from_ref(&cname), &cols, ctx.opts.decimal_comma);
    let exp_nums: Vec<f64> = ctx
        .s("expected", "")
        .split([',', ';', '\n'])
        .filter_map(|part| part.trim().parse::<f64>().ok())
        .collect();
    let test = ctx.s("test", "auto");
    let mut s = ctx.script("Comparaison aux effectifs attendus", "Compare observed and expected");
    s.section("Effectifs observés et attendus", "Observed vs. expected frequencies");
    s.note(
        "Test d'ajustement du χ² de Pearson (ou test binomial exact de SciPy pour 2 catégories).",
        "Pearson chi-square goodness-of-fit test (or SciPy exact binomial test for 2 categories).",
    );
    s.code(&format!(
        "obs = col_nums({cn})\nobs = obs[np.isfinite(obs)]\n\
         e_in = np.array({exp_vec}, dtype=float)\n\
         if len(e_in) == 0:\n\x20   e_in = np.ones(len(obs), dtype=float)\n\
         N = float(np.sum(obs))\nE = e_in / float(np.sum(e_in)) * N\n\
         if len(obs) == 2 and {test} != 'chi':\n\
         \x20   results['p_binom'] = float(stats.binomtest(int(round(obs[0])), int(round(N)), E[0] / N).pvalue)\n\
         else:\n\
         \x20   chi = float(np.sum((obs - E) ** 2 / E))\n\
         \x20   dfv = float(len(obs) - 1)\n\
         \x20   results['chi2'] = chi; results['df'] = dfv; results['p'] = float(stats.chi2.sf(chi, dfv))\n\
         for i in range(len(obs)):\n\
         \x20   results[f'exp.{{i}}'] = float(E[i]); results[f'diff.{{i}}'] = float(obs[i] - E[i])",
        cn = pystr(&cname),
        exp_vec = pynum_list(&exp_nums, 14),
        test = pystr(test),
    ));
    let book = ctx.book();
    let chi_sec = book.section("Observed vs expected", "Chi-square goodness of fit");
    if !chi_sec.is_empty() {
        s.check("Chi-square", "results['chi2']", num(find(chi_sec, "Chi-square"), 0));
        s.check("df", "results['df']", num(find(chi_sec, "df"), 0));
        s.check("P value", "results['p']", num(find(chi_sec, "P value"), 0));
    }
    let bin_sec = book.section("Observed vs expected", "Binomial test");
    if !bin_sec.is_empty() {
        s.check(
            "Binomial P value",
            "results['p_binom']",
            num(find(bin_sec, "P value (two-sided)"), 0),
        );
    }
    for (i, r) in
        book.rows("Discrepancies").iter().filter(|r| r.style == RowStyle::Normal).enumerate()
    {
        s.check(format!("{}: expected", r.label), format!("results['exp.{i}']"), num(Some(r), 1));
        s.check(
            format!("{}: difference", r.label),
            format!("results['diff.{i}']"),
            num(Some(r), 2),
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Savitzky-Golay smoothing, numerical differentiation, and cumulative trapezoidal integration.
const SMOOTH_PY: &str = r"def sg_smooth(x, y, half, ord_max):
    n = len(y)
    if n == 0 or half == 0:
        return y.copy()
    out = np.empty(n, dtype=float)
    for i in range(n):
        lo = max(0, i - half)
        hi = min(n, i + half + 1)
        xw, yw = x[lo:hi], y[lo:hi]
        ord_i = min(ord_max, len(np.unique(xw)) - 1)
        step = (xw[-1] - xw[0]) / (hi - lo - 1) if (hi - lo) > 1 else 0.0
        if not (math.isfinite(step) and step > 0.0):
            step = 1.0
        tv = (xw - x[i]) / step
        X = np.column_stack([tv ** p for p in range(ord_i + 1)])
        keep = []
        for j in range(X.shape[1]):
            v = X[:, j]
            n0 = math.sqrt(float(np.sum(v * v)))
            if not (n0 > 0.0):
                continue
            if keep:
                Q, _ = np.linalg.qr(X[:, keep])
                rv = v - Q @ (Q.T @ v)
            else:
                rv = v
            if math.sqrt(float(np.sum(rv * rv))) > 1e-9 * n0:
                keep.append(j)
        b = np.linalg.lstsq(X[:, keep], yw, rcond=None)[0]
        out[i] = float(b[0]) if (len(b) > 0 and math.isfinite(b[0])) else float(y[i])
    return out

def deriv_num(x, y):
    n = len(x)
    if n < 2:
        return np.full(n, np.nan, dtype=float)
    out = np.empty(n, dtype=float)
    out[0] = (y[1] - y[0]) / (x[1] - x[0])
    out[-1] = (y[-1] - y[-2]) / (x[-1] - x[-2])
    if n > 2:
        out[1:-1] = (y[2:] - y[:-2]) / (x[2:] - x[:-2])
    return out

x_all = col_nums('X')
res = []
for ycs in SET_COLS:
    ym = np.column_stack([col_nums(c) for c in ycs])
    xs, yabs, all_y = [], [], []
    for i, xv in enumerate(x_all):
        if not math.isfinite(xv):
            continue
        vv = ym[i][np.isfinite(ym[i])]
        if len(vv) == 0:
            continue
        xs.append(float(xv))
        yabs.append(float(vv[0] + np.mean(vv - vv[0])))
        all_y.extend(vv.tolist())
    sh = all_y[0] if all_y else 0.0
    xa = np.array(xs, dtype=float)
    ya = np.array(yabs, dtype=float)
    yd = ya - sh
    order = np.argsort(xa, kind='stable')
    xa, yd, ya = xa[order], yd[order], ya[order]
    if OP == 'smooth' or SMOOTH_FIRST:
        yd = sg_smooth(xa, yd, HALF, ORD)
    if OP == 'd1':
        out_y = deriv_num(xa, yd)
    elif OP == 'd2':
        out_y = deriv_num(xa, deriv_num(xa, yd))
    elif OP == 'integral':
        yy = (yd + sh) if SMOOTH_FIRST else ya
        out_y = np.zeros(len(xa), dtype=float)
        acc = Y0
        for i in range(len(xa)):
            if i > 0:
                acc += 0.5 * (xa[i] - xa[i - 1]) * (yy[i] + yy[i - 1])
            out_y[i] = acc
    else:
        out_y = yd + sh
    res.append((xa, out_y))

xc = np.sort(np.unique(np.concatenate([r[0] for r in res]))) if res else np.array([], dtype=float)
results['nsub'] = 1.0
results['ndatasets'] = float(len(res))
for r, xv in enumerate(xc):
    results[f'x.{r}'] = float(xv)
for d, (rx, ry) in enumerate(res):
    pos_map = {float(v): idx for idx, v in reversed(list(enumerate(rx)))}
    for r, xv in enumerate(xc):
        idx = pos_map.get(float(xv))
        results[f'y.{d}.0.{r}'] = float(ry[idx]) if idx is not None else float('nan')";

/// Exports Savitzky-Golay smoothing, first/second derivative, or cumulative integral to Python.
pub(crate) fn export_smooth(ctx: &Ctx<'_>) -> Export {
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    let col_lists: Vec<String> = sets.iter().map(|st| pystr_list(&st.columns)).collect();
    let mut s = ctx.script("Lissage, dérivée et intégrale", "Smooth, differentiate and integrate");
    s.section("Lissage, dérivée ou intégrale", "Smoothing, derivative or integral");
    s.note(
        "Lissage polynomial local (Savitzky-Golay généralisé aux abscisses irrégulières), dérivée \
         première/seconde centrée ou intégrale cumulée par trapèzes.",
        "Local polynomial smoothing (generalized Savitzky-Golay on arbitrary X spacing), central \
         first/second derivative, or cumulative trapezoidal integral.",
    );
    s.code(&format!(
        "SET_COLS = [{}]\nOP = {}\nHALF = {}\nORD = {}\nSMOOTH_FIRST = {}\nY0 = {}",
        col_lists.join(", "),
        pystr(ctx.s("operation", "smooth")),
        ctx.f("neighbors", 2.0).round().max(0.0) as usize,
        ctx.s("order", "2").parse::<usize>().unwrap_or(2),
        pybool(ctx.b("smooth_first", false)),
        pynum(ctx.f("y0", 0.0)),
    ));
    s.code(SMOOTH_PY);
    if let Some(out) = ctx.book().book.outputs.first() {
        check_xy_output(&mut s, &out.table, 25);
    }
    Export { script: s.finish(), data }
}

/// P-value stack adjustment helper covering all 8 Variance methods (BKY, BH, BY, Bonferroni,
/// Holm, Hochberg, Šídák, Holm-Šídák).
const PSTACK_PY: &str = r"pv = col_nums(COL_NAME)
pv = pv[np.isfinite(pv)]
m = len(pv)
ps = np.sort(pv)
i = np.arange(1, m + 1, dtype=float)

def bky_count(p_s, ql):
    q1 = ql / (1.0 + ql)
    def up(thr):
        ok = np.flatnonzero(p_s <= thr * i)
        return int(ok[-1] + 1) if len(ok) else 0
    r1 = up(q1 / m)
    if r1 == 0 or r1 == m:
        return r1
    return up(q1 / (m - r1))

if METHOD == 'fdr_bh':
    adj = np.minimum(1.0, np.minimum.accumulate((m / i * ps)[::-1])[::-1])
elif METHOD == 'fdr_by':
    c = float(np.sum(1.0 / i))
    adj = np.minimum(1.0, np.minimum.accumulate((c * m / i * ps)[::-1])[::-1])
elif METHOD == 'bonferroni':
    adj = np.minimum(1.0, ps * m)
elif METHOD == 'holm':
    adj = np.minimum(1.0, np.maximum.accumulate((m - i + 1.0) * ps))
elif METHOD == 'hochberg':
    adj = np.minimum(1.0, np.minimum.accumulate(((m - i + 1.0) * ps)[::-1])[::-1])
elif METHOD == 'sidak':
    adj = 1.0 - (1.0 - ps) ** m
elif METHOD == 'holm_sidak':
    adj = np.maximum.accumulate(1.0 - (1.0 - ps) ** (m - i + 1.0))
else:
    adj = np.ones(m, dtype=float)
    lower = 0.0
    maxc = bky_count(ps, 1.0)
    for k in range(1, m + 1):
        if maxc < k:
            break
        lo, hi = lower, 1.0
        for _ in range(60):
            mid = 0.5 * (lo + hi)
            if bky_count(ps, mid) >= k:
                hi = mid
            else:
                lo = mid
        adj[k - 1] = min(hi, 1.0)
        lower = lo

results['discoveries'] = float(bky_count(ps, Q_RATE) if METHOD == 'fdr_bky' else int(np.sum(adj <= Q_RATE)))
for k in range(1, m + 1):
    results[f'adj.{k}'] = float(adj[k - 1])";

/// Exports P-value stack adjustment (FDR BKY/BH/BY, Bonferroni, Holm, Hochberg, Šídák,
/// Holm-Šídák) to CSV + Python.
pub(crate) fn export_pstack(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let d0 = *ctx
        .input
        .datasets
        .first()
        .ok_or_else(|| PyExportError::Data("No column of P values.".into()))?;
    let mut cols = vec![column_values(t, d0)];
    trim_rows(&mut cols);
    let cname = t.datasets[d0].title.clone();
    let data = wide_columns_csv(std::slice::from_ref(&cname), &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Analyse d'une liste de valeurs P", "Analyze a stack of P values");
    s.section("Ajustement d'une liste de valeurs P", "Adjusting a stack of P values");
    s.note(
        "Contrôle du FDR (Benjamini-Krieger-Yekutieli en deux étapes, BH, BY) ou du FWER \
         (Bonferroni, Holm, Hochberg, Šídák, Holm-Šídák).",
        "FDR control (two-stage Benjamini-Krieger-Yekutieli, BH, BY) or FWER control \
         (Bonferroni, Holm, Hochberg, Šídák, Holm-Šídák).",
    );
    s.code(&format!(
        "COL_NAME = {}\nMETHOD = {}\nQ_RATE = {}",
        pystr(&cname),
        pystr(ctx.s("approach", "fdr_bky")),
        pynum(ctx.f("q", 5.0) / 100.0),
    ));
    s.code(PSTACK_PY);
    let book = ctx.book();
    let rows: Vec<_> = book
        .rows("P value stack")
        .iter()
        .filter(|r| r.style == RowStyle::Normal && r.cells.len() >= 3)
        .collect();
    let step = (rows.len() / 25).max(1);
    for (idx, r) in rows.iter().enumerate() {
        if idx % step != 0 && idx + 1 != rows.len() {
            continue;
        }
        if let Some(ResultValue::Integer(rank)) = r.cells.first() {
            s.check(
                format!("Rank {rank}: adjusted P / q"),
                format!("results['adj.{rank}']"),
                num(Some(r), 2),
            );
        }
    }
    let sum = book.rows("Summary");
    let disc = find(sum, "Discoveries").or_else(|| find(sum, "Significant"));
    s.check("Discoveries / significant", "results['discoveries']", num(disc, 0));
    Ok(Export { script: s.finish(), data })
}

/// ROUT (Cauchy M-estimate + BH FDR) and single/iterative Grubbs outlier detector.
const OUTLIERS_PY: &str = r"def grubbs_one(x):
    n = len(x)
    if n < 3:
        return None
    sh = x[0]
    xs = x - sh
    m = float(np.mean(xs))
    sdv = float(np.std(xs, ddof=1))
    if not (sdv > 0.0):
        return None
    dev = np.abs(xs - m)
    k = int(np.argmax(dev))
    g = float(dev[k]) / sdv
    tq = float(stats.t.ppf(1.0 - ALPHA / (2.0 * n), n - 2))
    crit = (n - 1.0) / math.sqrt(n) * math.sqrt((tq * tq) / (n - 2.0 + tq * tq))
    return dict(index=k, g=g, crit=crit, out=(g > crit))

for j, cn in enumerate(COLS_IN):
    x = col_nums(cn)
    x = x[np.isfinite(x)]
    n = len(x)
    results[f'n.{j}'] = float(n)
    out_idx = []
    if METHOD == 'grubbs':
        gr = grubbs_one(x)
        if gr is not None:
            results[f'g.{j}'] = gr['g']
            results[f'gcrit.{j}'] = gr['crit']
            if gr['out']:
                out_idx = [gr['index']]
    elif METHOD == 'iterative':
        left = list(range(n))
        while True:
            gr = grubbs_one(x[left])
            if gr is None or not gr['out']:
                break
            out_idx.append(left.pop(gr['index']))
    elif n >= 3:
        sh = x[0]
        xs = x - sh
        loc = float(np.median(xs))
        kk = int(math.ceil(0.6827 * n))
        for _ in range(100):
            cc = max(2.385 * float(np.sort(np.abs(xs - loc))[kk - 1]), 1e-12)
            w = 1.0 / (1.0 + ((xs - loc) / cc) ** 2)
            nxt = float(np.sum(w * xs) / np.sum(w))
            done = abs(nxt - loc) < 1e-12 * (abs(loc) + cc)
            loc = nxt
            if done:
                break
        res = np.abs(xs - loc)
        rsdr = float(np.sort(res)[kk - 1]) * n / (n - 1.0)
        results[f'center.{j}'] = loc + sh
        if rsdr > 64.0 * np.finfo(float).eps * float(np.max(np.abs(x))):
            results[f'rsdr.{j}'] = rsdr
            pv = 2.0 * stats.t.sf(res / rsdr, n - 1)
            results[f'pmin.{j}'] = float(np.min(pv))
            order = np.argsort(-res, kind='stable')
            last = 0
            for r_i in range(1, n + 1):
                if pv[order[r_i - 1]] < Q_RATE * r_i / n:
                    last = r_i
            if last > 0:
                out_idx = order[:last].tolist()
    results[f'found.{j}'] = float(len(out_idx))
    results[f'outsum.{j}'] = float(np.sum(x[out_idx])) if out_idx else 0.0";

/// Exports `outliers` (ROUT, Grubbs, or iterative Grubbs outlier identification) to CSV + Python.
pub(crate) fn export_outliers(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut cols: Vec<Vec<Option<f64>>> = ds.iter().map(|&d| column_values(t, d)).collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Détection des valeurs aberrantes", "Identify outliers");
    s.section("Détection des valeurs aberrantes", "Identify outliers");
    s.note(
        "Méthode ROUT (estimation robuste de Cauchy + contrôle du FDR par Benjamini-Hochberg) \
         ou test de Grubbs (unique ou itératif).",
        "ROUT method (robust Cauchy M-estimate + Benjamini-Hochberg FDR control) or Grubbs' \
         test (single or iterative).",
    );
    s.code(&format!(
        "COLS_IN = {}\nMETHOD = {}\nALPHA = {}\nQ_RATE = {}",
        pystr_list(&names),
        pystr(ctx.s("method", "rout")),
        pynum(ctx.f("alpha", 0.05)),
        pynum(ctx.f("q", 1.0) / 100.0),
    ));
    s.code(OUTLIERS_PY);
    emit_outliers_checks(ctx, &mut s);
    Ok(Export { script: s.finish(), data })
}

/// Appends comparison checks for outlier identification (ROUT / Grubbs).
fn emit_outliers_checks(ctx: &Ctx<'_>, s: &mut PyScript) {
    let book = ctx.book();
    let tab = book.rows("Outliers");
    let n_sets = book.columns("Outliers").len();
    for j in 0..n_sets {
        s.check(
            format!("Col {}: N", j + 1),
            format!("results['n.{j}']"),
            num(find(tab, "Number of values"), j),
        );
        s.check(
            format!("Col {}: outliers found", j + 1),
            format!("results['found.{j}']"),
            num(find(tab, "Outliers found"), j),
        );
        for (key, label) in [
            ("center", "Robust center"),
            ("rsdr", "RSDR (robust SD of residuals)"),
            ("pmin", "P (most extreme value)"),
            ("g", "G (most extreme value)"),
        ] {
            if let Some(r) = find(tab, label) {
                s.check(
                    format!("Col {}: {label}", j + 1),
                    format!("results['{key}.{j}']"),
                    num(Some(r), j),
                );
            }
        }
        if let Some(r) = tab.iter().find(|r| r.label.starts_with("Critical G")) {
            s.check(
                format!("Col {}: Critical G", j + 1),
                format!("results['gcrit.{j}']"),
                num(Some(r), j),
            );
        }
    }
    if let Some(out) = book.output("Outliers") {
        for j in 0..n_sets {
            let sum: f64 = out.table.datasets.get(j).map_or(0.0, |d| {
                d.subcolumns.iter().flatten().filter_map(variance_core::Cell::num).sum()
            });
            s.check(
                format!("Col {}: sum of outliers", j + 1),
                format!("results['outsum.{j}']"),
                Some(sum),
            );
        }
    }
}
