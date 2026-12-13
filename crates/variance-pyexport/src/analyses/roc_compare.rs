//! Comparison of two or more ROC curves with DeLong's test (paired markers on the same
//! subjects or independent groups).

use super::{Ctx, p_adjust_function};
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_analysis::input::{dataset_param, is_categorical, mv_category};
use variance_core::table::{DataTable, VariableType};

/// Python DeLong helpers (placements, sample covariance, omnibus Wald test).
const DELONG_HELPERS_PY: &str = r"def delong_placements(ctrl, pat, direction):
    ctrl = np.asarray(ctrl, dtype=float)
    pat = np.asarray(pat, dtype=float)
    n, m = len(ctrl), len(pat)
    cs = np.sort(ctrl)
    ps = np.sort(pat)
    v10 = (np.searchsorted(cs, pat, side='left')
           + 0.5 * (np.searchsorted(cs, pat, side='right') - np.searchsorted(cs, pat, side='left'))) / n
    v01 = ((m - np.searchsorted(ps, ctrl, side='right'))
           + 0.5 * (np.searchsorted(ps, ctrl, side='right') - np.searchsorted(ps, ctrl, side='left'))) / m
    auc_hi = float(np.mean(v10))
    flip = (direction == 'lower') or (direction == 'auto' and auc_hi < 0.5 - 1e-12)
    if flip:
        return 1.0 - auc_hi, 1.0 - v10, 1.0 - v01, n, m
    return auc_hi, v10, v01, n, m


def delong_global(diffs, cov_mat):
    q = len(diffs)
    if q == 0 or not np.all(np.isfinite(diffs)) or not np.all(np.isfinite(cov_mat)):
        return float('nan'), q, float('nan')
    vals, vecs = np.linalg.eigh(0.5 * (cov_mat + cov_mat.T))
    tol = 1e-12 * max(float(np.max(vals)), 1e-30)
    proj = vecs.T @ diffs
    keep = vals > tol
    if np.any((~keep) & (np.abs(proj) > 1e-12)):
        return float('inf'), q, 0.0
    rank = int(np.sum(keep))
    if rank == 0:
        return 0.0, 0, 1.0
    chi2 = float(np.sum(proj[keep] ** 2 / vals[keep]))
    return chi2, rank, float(min(1.0, stats.chi2.sf(chi2, rank)))";

/// Paired DeLong comparison in Python (`NumPy` / `SciPy`).
const PAIRED_PY: &str = r"y_raw = col_nums(OUTCOME_COL)
complete = np.isfinite(y_raw)
marker_arrays = [col_nums(mk) for mk in MARKER_COLS]
for arr in marker_arrays:
    complete &= np.isfinite(arr)
is_case = y_raw[complete] == 1.0
pls = [delong_placements(arr[complete][~is_case], arr[complete][is_case], DIRECTION)
       for arr in marker_arrays]
k = len(pls)
nc, npat = pls[0][3], pls[0][4]
z_crit = float(stats.norm.ppf(0.5 + CONF / 2.0))
for i, (auc_i, v10, v01, _, _) in enumerate(pls, start=1):
    var_i = max(0.0, float(np.var(v10, ddof=1)) / npat + float(np.var(v01, ddof=1)) / nc) if (nc >= 2 and npat >= 2) else float('nan')
    se_i = math.sqrt(var_i) if np.isfinite(var_i) else float('nan')
    results[f'auc_{i}'] = auc_i
    results[f'se_{i}'] = se_i
    results[f'ci_lo_{i}'] = max(0.0, min(1.0, auc_i - z_crit * se_i)) if np.isfinite(se_i) else float('nan')
    results[f'ci_hi_{i}'] = max(0.0, min(1.0, auc_i + z_crit * se_i)) if np.isfinite(se_i) else float('nan')

pair_p = []
pair_idx = 0
for i in range(k):
    for j in range(i + 1, k):
        pair_idx += 1
        diff = pls[i][0] - pls[j][0]
        if nc < 2 or npat < 2:
            se = stat = pv = lo = hi = float('nan')
        else:
            d10 = pls[i][1] - pls[j][1]
            d01 = pls[i][2] - pls[j][2]
            se = math.sqrt(max(0.0, float(np.var(d10, ddof=1)) / npat + float(np.var(d01, ddof=1)) / nc))
            if se == 0.0:
                if diff == 0.0:
                    stat, pv, lo, hi = 0.0, 1.0, 0.0, 0.0
                else:
                    stat, pv, lo, hi = math.copysign(float('inf'), diff), 0.0, diff, diff
            else:
                stat = diff / se
                pv = float(min(1.0, 2.0 * stats.norm.sf(abs(stat))))
                lo, hi = diff - z_crit * se, diff + z_crit * se
        pair_p.append(pv)
        results[f'diff_{pair_idx}'] = diff
        results[f'pse_{pair_idx}'] = se
        results[f'stat_{pair_idx}'] = stat
        results[f'p_{pair_idx}'] = pv
        results[f'pci_lo_{pair_idx}'] = lo
        results[f'pci_hi_{pair_idx}'] = hi

for idx, adj in enumerate(p_adjust(pair_p, CORRECTION), start=1):
    results[f'padj_{idx}'] = float(adj)

if k >= 3:
    if nc >= 2 and npat >= 2:
        diffs = np.array([pls[0][0] - pls[r][0] for r in range(1, k)], dtype=float)
        d10_m = np.column_stack([pls[0][1] - pls[r][1] for r in range(1, k)])
        d01_m = np.column_stack([pls[0][2] - pls[r][2] for r in range(1, k)])
        cov_m = np.cov(d10_m, rowvar=False, ddof=1) / npat + np.cov(d01_m, rowvar=False, ddof=1) / nc
        chi2, df_g, p_g = delong_global(diffs, np.atleast_2d(cov_m))
    else:
        chi2, df_g, p_g = float('nan'), k - 1, float('nan')
    results['global_chi2'] = chi2
    results['global_df'] = float(df_g)
    results['global_p'] = p_g";

/// Unpaired DeLong comparison in Python (`NumPy` / `SciPy`), matching pROC's Student t df.
const UNPAIRED_PY: &str = r"y_raw = col_nums(OUTCOME_COL)
x_raw = col_nums(MARKER_COL)
g_raw = np.array([v.strip() for v in raw_cols[GROUP_COL]])
complete = np.isfinite(y_raw) & np.isfinite(x_raw) & (g_raw != '')
y_c, x_c, g_c = y_raw[complete], x_raw[complete], g_raw[complete]
z_crit = float(stats.norm.ppf(0.5 + CONF / 2.0))
pls, variances, ns = [], [], []
for i, gname in enumerate(GROUP_NAMES, start=1):
    mask = g_c == gname
    is_case = y_c[mask] == 1.0
    pl = delong_placements(x_c[mask][~is_case], x_c[mask][is_case], DIRECTION)
    pls.append(pl)
    auc_i, v10, v01, nc, npat = pl
    ns.append(nc + npat)
    var_i = max(0.0, float(np.var(v10, ddof=1)) / npat + float(np.var(v01, ddof=1)) / nc) if (nc >= 2 and npat >= 2) else float('nan')
    variances.append(var_i)
    se_i = math.sqrt(var_i) if np.isfinite(var_i) else float('nan')
    results[f'auc_{i}'] = auc_i
    results[f'se_{i}'] = se_i
    results[f'ci_lo_{i}'] = max(0.0, min(1.0, auc_i - z_crit * se_i)) if np.isfinite(se_i) else float('nan')
    results[f'ci_hi_{i}'] = max(0.0, min(1.0, auc_i + z_crit * se_i)) if np.isfinite(se_i) else float('nan')

k = len(pls)
pair_p = []
pair_idx = 0
for i in range(k):
    for j in range(i + 1, k):
        pair_idx += 1
        diff = pls[i][0] - pls[j][0]
        vi, vj = variances[i], variances[j]
        if not (np.isfinite(vi) and np.isfinite(vj)):
            se = stat = df_w = pv = lo = hi = float('nan')
        elif vi + vj == 0.0:
            se = 0.0
            stat = float('nan') if diff == 0.0 else math.copysign(float('inf'), diff)
            df_w = pv = lo = hi = float('nan')
        else:
            v = vi + vj
            se = math.sqrt(v)
            df_w = v * v / (vi * vi / (ns[i] - 1) + vj * vj / (ns[j] - 1))
            stat = diff / se
            pv = float(min(1.0, 2.0 * stats.t.sf(abs(stat), df_w)))
            tc = float(stats.t.ppf(0.5 + CONF / 2.0, df_w))
            lo, hi = diff - tc * se, diff + tc * se
        pair_p.append(pv)
        results[f'diff_{pair_idx}'] = diff
        results[f'pse_{pair_idx}'] = se
        results[f'stat_{pair_idx}'] = stat
        results[f'df_{pair_idx}'] = df_w
        results[f'p_{pair_idx}'] = pv
        results[f'pci_lo_{pair_idx}'] = lo
        results[f'pci_hi_{pair_idx}'] = hi

for idx, adj in enumerate(p_adjust(pair_p, CORRECTION), start=1):
    results[f'padj_{idx}'] = float(adj)

if k >= 3:
    q = k - 1
    diffs = np.array([pls[0][0] - pls[r][0] for r in range(1, k)], dtype=float)
    cov_m = np.full((q, q), variances[0], dtype=float) + np.diag(variances[1:])
    chi2, df_g, p_g = delong_global(diffs, cov_m)
    results['global_chi2'] = chi2
    results['global_df'] = float(df_g)
    results['global_p'] = p_g";

/// Reads binary outcome as numeric 0/1 options (handling 2-level categorical columns).
fn outcome_values(t: &DataTable, col: usize) -> Result<Vec<Option<f64>>, PyExportError> {
    if col >= t.datasets.len() {
        return Err(PyExportError::Data("Missing diagnosis variable.".into()));
    }
    let n = t.used_rows();
    if is_categorical(t, col) {
        let (levels, codes) = mv_category(t, col);
        if levels.len() != 2 {
            return Err(PyExportError::Data("Diagnosis variable must have two categories.".into()));
        }
        Ok((0..n)
            .map(|r| codes.get(r).copied().flatten().map(|c| if c == 1 { 1.0 } else { 0.0 }))
            .collect())
    } else {
        Ok((0..n).map(|r| t.value(col, 0, r)).collect())
    }
}

/// Exports *Compare ROC Curves (DeLong)* to CSV + Python.
pub(crate) fn export_roc_compare(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let paired = ctx.s("design", "paired") != "unpaired";
    let outcome_col = dataset_param(ctx.input, "outcome", 0);
    let outcome = outcome_values(t, outcome_col)?;
    let direction = ctx.s("direction", "higher");
    let correction = ctx.s("correction", "holm");

    let (data, curve_names, setup_py) = if paired {
        build_paired(ctx, t, outcome_col, &outcome)?
    } else {
        build_unpaired(ctx, t, outcome_col, &outcome)?
    };

    let mut s = ctx.script("Comparaison de courbes ROC (DeLong)", "Compare ROC curves (DeLong)");
    s.section("Comparaison de courbes ROC (DeLong)", "ROC curve comparison (DeLong)");
    s.note(
        "Estimateur non paramétrique de DeLong (1988) par valeurs de placement (Sun et Xu, 2014). \
         Pour des groupes indépendants, les tests par paires utilisent la loi de Student avec \
         degrés de liberté de Welch-Satterthwaite (comme pROC).",
        "Nonparametric DeLong (1988) estimator via placement values (Sun and Xu, 2014). For \
         independent groups, pairwise tests use Student's t with Welch-Satterthwaite degrees of \
         freedom (matching pROC).",
    );
    p_adjust_function(&mut s);
    s.code(DELONG_HELPERS_PY);
    s.code(&format!(
        "{setup_py}\nDIRECTION = {}\nCORRECTION = {}\nCONF = {}\n{}",
        pystr(direction),
        pystr(correction),
        pynum(ctx.conf()),
        if paired { PAIRED_PY } else { UNPAIRED_PY }
    ));
    append_checks(ctx, &mut s, &curve_names, paired);
    Ok(Export { script: s.finish(), data })
}

/// Builds CSV and Python setup constants for paired ROC comparison.
fn build_paired(
    ctx: &Ctx<'_>,
    t: &DataTable,
    outcome_col: usize,
    outcome: &[Option<f64>],
) -> Result<(String, Vec<String>, String), PyExportError> {
    let raw = ctx.input.params.numbers("markers");
    let cols: Vec<usize> = if raw.is_empty() {
        ctx.input
            .datasets
            .iter()
            .copied()
            .filter(|&d| d != outcome_col && t.variable_type(d) == VariableType::Continuous)
            .collect()
    } else {
        raw.iter()
            .map(|&v| v as usize)
            .filter(|&d| d < t.datasets.len() && d != outcome_col)
            .collect()
    };
    if cols.len() < 2 {
        return Err(PyExportError::Data("At least two markers are needed.".into()));
    }
    let titles: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut header_raw = vec![t.datasets[outcome_col].title.clone()];
    header_raw.extend(titles.iter().cloned());
    let header = unique_names(&header_raw);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    for (r, &y) in outcome.iter().enumerate() {
        let vals: Vec<Option<f64>> = cols.iter().map(|&d| t.value(d, 0, r)).collect();
        if y.is_none() && vals.iter().all(Option::is_none) {
            continue;
        }
        let mut row = Vec::with_capacity(1 + cols.len());
        row.push(CsvField::Num(y));
        row.extend(vals.into_iter().map(CsvField::Num));
        csv.row(&row);
    }
    let setup =
        format!("OUTCOME_COL = {}\nMARKER_COLS = {}", pystr(&header[0]), pystr_list(&header[1..]));
    Ok((csv.finish(), titles, setup))
}

/// Builds CSV and Python setup constants for unpaired ROC comparison.
fn build_unpaired(
    ctx: &Ctx<'_>,
    t: &DataTable,
    outcome_col: usize,
    outcome: &[Option<f64>],
) -> Result<(String, Vec<String>, String), PyExportError> {
    let marker_col = dataset_param(ctx.input, "marker", 1);
    let group_col = dataset_param(ctx.input, "group", 2);
    if marker_col >= t.datasets.len() || group_col >= t.datasets.len() {
        return Err(PyExportError::Data("Missing marker or grouping variable.".into()));
    }
    let mut levels = t.levels(group_col);
    let numbers: Option<Vec<f64>> = levels.iter().map(|c| c.trim().parse().ok()).collect();
    if let Some(numbers) = numbers {
        let mut pairs: Vec<(f64, String)> = numbers.into_iter().zip(levels).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        levels = pairs.into_iter().map(|(_, c)| c).collect();
    }
    let header = unique_names(&[
        t.datasets[outcome_col].title.clone(),
        t.datasets[marker_col].title.clone(),
        t.datasets[group_col].title.clone(),
    ]);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    let mut present_groups = Vec::new();
    for (r, &y) in outcome.iter().enumerate() {
        let x = t.value(marker_col, 0, r);
        let g = t.category(group_col, r);
        if y.is_none() && x.is_none() && g.is_none() {
            continue;
        }
        if y.is_some()
            && x.is_some()
            && let Some(ref gv) = g
            && !present_groups.contains(gv)
        {
            present_groups.push(gv.clone());
        }
        csv.row(&[CsvField::Num(y), CsvField::Num(x), CsvField::Text(g.as_deref().unwrap_or(""))]);
    }
    let group_names: Vec<String> =
        levels.into_iter().filter(|l| present_groups.contains(l)).collect();
    let setup = format!(
        "OUTCOME_COL = {}\nMARKER_COL = {}\nGROUP_COL = {}\nGROUP_NAMES = {}",
        pystr(&header[0]),
        pystr(&header[1]),
        pystr(&header[2]),
        pystr_list(&group_names),
    );
    Ok((csv.finish(), group_names, setup))
}

/// Appends comparison checks against Variance's result tabs.
fn append_checks(ctx: &Ctx<'_>, s: &mut PyScript, names: &[String], paired: bool) {
    let areas = ctx.book().rows("Areas under the ROC curves");
    for (i, name) in names.iter().enumerate() {
        let k = i + 1;
        let row = find(areas, name);
        s.check(format!("{name}: AUC"), format!("results['auc_{k}']"), num(row, 0));
        s.check(format!("{name}: SE"), format!("results['se_{k}']"), num(row, 1));
        let (lo, hi) = interval(row, 2);
        s.check(format!("{name}: CI lower"), format!("results['ci_lo_{k}']"), lo);
        s.check(format!("{name}: CI upper"), format!("results['ci_hi_{k}']"), hi);
    }
    let pairs_tab = ctx.book().rows("Pairwise comparisons");
    let mut idx = 0usize;
    for i in 0..names.len() {
        for j in (i + 1)..names.len() {
            idx += 1;
            let label = format!("{} vs. {}", names[i], names[j]);
            let row = find(pairs_tab, &label);
            s.check(format!("{label}: diff"), format!("results['diff_{idx}']"), num(row, 0));
            s.check(format!("{label}: SE"), format!("results['pse_{idx}']"), num(row, 1));
            let (lo, hi) = interval(row, 2);
            s.check(format!("{label}: CI lower"), format!("results['pci_lo_{idx}']"), lo);
            s.check(format!("{label}: CI upper"), format!("results['pci_hi_{idx}']"), hi);
            s.check(format!("{label}: stat"), format!("results['stat_{idx}']"), num(row, 3));
            if paired {
                s.check(format!("{label}: P"), format!("results['p_{idx}']"), num(row, 4));
                s.check(format!("{label}: Adj P"), format!("results['padj_{idx}']"), num(row, 5));
            } else {
                s.check(format!("{label}: df"), format!("results['df_{idx}']"), num(row, 4));
                s.check(format!("{label}: P"), format!("results['p_{idx}']"), num(row, 5));
                s.check(format!("{label}: Adj P"), format!("results['padj_{idx}']"), num(row, 6));
            }
        }
    }
    if names.len() >= 3 {
        let gtab = ctx.book().rows("Global test");
        s.check("Global chi-square", "results['global_chi2']", num(find(gtab, "Chi-square"), 0));
        s.check("Global df", "results['global_df']", num(find(gtab, "df"), 0));
        s.check("Global P value", "results['global_p']", num(find(gtab, "P value"), 0));
    }
}
