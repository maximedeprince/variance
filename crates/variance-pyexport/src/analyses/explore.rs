//! Principal component analysis (PCA) and area under the curve (AUC).

use super::{Ctx, xy_wide_csv};
use crate::script::{
    Csv, CsvField, PyScript, find, num, pybool, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Python implementation of standardized or centered PCA matching Variance's sign convention.
const PCA_PY: &str = r"X_all = np.column_stack([col_nums(c) for c in headers])
X0 = X_all[:, :N_VARS]
varying = [j for j in range(N_VARS)
           if np.any(np.isfinite(X0[:, j]))
           and np.any(X0[np.isfinite(X0[:, j]), j] != X0[np.isfinite(X0[:, j]), j][0])]
keep_cols = varying + ([X_all.shape[1] - 1] if X_all.shape[1] > N_VARS else [])
complete = np.all(np.isfinite(X_all[:, keep_cols]), axis=1)
X = X_all[complete][:, varying]
n, k = X.shape
Z = X - X[0, :]
Z = Z - np.mean(Z, axis=0)
if STD:
    sd_z = np.sqrt(np.sum(Z ** 2, axis=0) / (n - 1))
    Z = Z / sd_z
C = (Z.T @ Z) / (n - 1)
lam, V = np.linalg.eigh(C)
lam = lam[::-1].copy()
V = V[:, ::-1].copy()
lam[lam <= 1e-12 * np.max(lam)] = 0.0
for j in range(k):
    mx = np.max(np.abs(V[:, j]))
    i = int(np.flatnonzero(np.abs(V[:, j]) >= mx * (1.0 - 1e-9))[0])
    if V[i, j] < 0.0:
        V[:, j] = -V[:, j]
tot = float(np.sum(lam))
prop = lam / tot
cum = np.cumsum(prop)
for j in range(k):
    results[f'eigen.{j + 1}'] = float(lam[j])
    results[f'prop.{j + 1}'] = float(100.0 * prop[j])
    results[f'cum.{j + 1}'] = float(100.0 * cum[j])
if SEL == 'kaiser':
    m_sel = int(np.sum(lam > 1.0))
elif SEL == 'threshold':
    m_sel = int(np.sum(lam > TH))
elif SEL == 'fixed':
    m_sel = min(int(math.floor(TH)), k)
elif SEL == 'variance':
    hit = np.flatnonzero(cum >= TH / 100.0 - 1e-12)
    m_sel = int(hit[0]) + 1 if len(hit) else k
else:
    m_sel = None
if m_sel is not None:
    results['selected'] = float(max(1, m_sel))
scores = Z @ V
for j in range(k):
    for i in range(k):
        results[f'vec.{i + 1}.{j + 1}'] = float(V[i, j])
        results[f'load.{i + 1}.{j + 1}'] = float(V[i, j] * math.sqrt(lam[j]))
    if j < 2:
        for r in range(n):
            results[f'score{j + 1}.{r + 1}'] = float(scores[r, j])";

/// Writes selected continuous variables of `t` into a wide CSV (skipping completely empty rows).
fn mv_numeric_csv(ctx: &Ctx<'_>, vars: &[usize]) -> String {
    let t = ctx.table();
    let raw: Vec<String> = vars.iter().map(|&v| t.datasets[v].title.clone()).collect();
    let names = unique_names(&raw);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&names);
    for r in 0..t.used_rows() {
        let vals: Vec<Option<f64>> = vars.iter().map(|&d| t.value(d, 0, r)).collect();
        if vals.iter().all(Option::is_none) {
            continue;
        }
        let fields: Vec<CsvField<'_>> = vals.into_iter().map(CsvField::Num).collect();
        csv.row(&fields);
    }
    csv.finish()
}

/// Appends comparison checks for PCA components, loadings, eigenvectors, and PC1/PC2 scores.
fn check_pca(ctx: &Ctx<'_>, s: &mut PyScript, sel: &str) {
    let book = ctx.book();
    let sum = book.rows("Components");
    let ncols = book.columns("Components").len();
    for (label, key) in [
        ("Eigenvalue", "eigen"),
        ("Proportion of variance (%)", "prop"),
        ("Cumulative proportion (%)", "cum"),
    ] {
        let r = find(sum, label);
        for k in 0..ncols {
            s.check(
                format!("PC{}: {label}", k + 1),
                format!("results['{key}.{}']", k + 1),
                num(r, k),
            );
        }
    }
    if sel != "parallel"
        && let Some(r) = find(sum, "Selected")
    {
        let yes =
            r.cells.iter().filter(|c| matches!(c, ResultValue::Text(t) if t == "Yes")).count();
        s.check("Selected components", "results['selected']", Some(yes as f64));
    }
    // Components of equal variance (or of zero variance) can be turned freely among
    // themselves: their directions are not determined, and not compared.
    let eigen: Vec<f64> = (0..ncols).filter_map(|k| num(find(sum, "Eigenvalue"), k)).collect();
    let determined = |k: usize| {
        let largest = eigen.iter().copied().fold(1e-300, f64::max);
        eigen.get(k).is_some_and(|a| {
            eigen.iter().enumerate().all(|(j, b)| j == k || (a - b).abs() >= 1e-6 * largest)
        })
    };
    for (tab_name, key) in [("Loadings", "load"), ("Eigenvectors", "vec")] {
        let rows = book.rows(tab_name);
        let nc = book.columns(tab_name).len();
        for (j, r) in rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
            for k in (0..nc.min(3)).filter(|&k| determined(k)) {
                s.check(
                    format!("{tab_name} ({}, PC{})", r.label, k + 1),
                    format!("results['{key}.{}.{}']", j + 1, k + 1),
                    num(Some(r), k),
                );
            }
        }
    }
    if let Some(o) = book.output("Score plot") {
        let nr = o.table.n_rows;
        let step = (nr / 10).max(1);
        for r in (0..nr).step_by(step) {
            if let Some(v1) = o.table.x_value(r).filter(|_| determined(0)) {
                s.check(
                    format!("Score PC1 (row {})", r + 1),
                    format!("results['score1.{}']", r + 1),
                    Some(v1),
                );
            }
            if let Some(v2) = o.table.value(0, 0, r).filter(|_| determined(1)) {
                s.check(
                    format!("Score PC2 (row {})", r + 1),
                    format!("results['score2.{}']", r + 1),
                    Some(v2),
                );
            }
        }
    }
}

/// Exports a PCA to CSV + Python.
pub(crate) fn export_pca(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let dep_name = ctx.s("dependent", "").trim().to_string();
    let dependent: Option<usize> = (!dep_name.is_empty())
        .then(|| t.datasets.iter().position(|d| d.title.eq_ignore_ascii_case(&dep_name)))
        .flatten();
    let vars: Vec<usize> = variance_analysis::input::datasets_param(ctx.input, "variables")
        .into_iter()
        .filter(|&d| {
            !variance_analysis::input::is_categorical(t, d)
                && t.variable_type(d) != variance_core::table::VariableType::Label
                && Some(d) != dependent
        })
        .collect();
    if vars.len() < 2 {
        return Err(PyExportError::Data("PCA needs at least two continuous variables.".into()));
    }
    let mut csv_vars = vars.clone();
    if let Some(dep) = dependent {
        csv_vars.push(dep);
    }
    let data = mv_numeric_csv(ctx, &csv_vars);
    let std = ctx.s("method", "standardize") != "center";
    let sel = ctx.s("selection", "parallel");
    let threshold = ctx.f("threshold", 1.0);
    let mut s = ctx.script("Analyse en composantes principales", "Principal component analysis");
    s.section("Analyse en composantes principales (ACP)", "Principal component analysis (PCA)");
    s.note(
        "Décomposition spectrale de la matrice de corrélation (variables standardisées) ou de \
         covariance (variables centrées uniquement) sur les lignes complètes. Le signe de chaque \
         vecteur propre rend positive sa plus grande coordonnée en valeur absolue.",
        "Eigendecomposition of the correlation matrix (standardized variables) or covariance \
         matrix (centered only) on complete rows. Each eigenvector is oriented so its largest \
         coordinate in magnitude is positive.",
    );
    s.code(&format!(
        "N_VARS = {}\nSTD = {}\nSEL = {}\nTH = {}",
        vars.len(),
        pybool(std),
        pystr(sel),
        pynum(threshold),
    ));
    s.code(PCA_PY);
    check_pca(ctx, &mut s, sel);
    Ok(Export { script: s.finish(), data })
}

/// Python implementation of trapezoidal AUC and baseline-relative peak detection.
const AUC_PY: &str = r"x_all = col_nums('X')
for k0, ycs in enumerate(SET_COLS):
    ym = np.column_stack([col_nums(c) for c in ycs])
    xx, yy = [], []
    for i, xv in enumerate(x_all):
        if not math.isfinite(xv):
            continue
        vv = ym[i][np.isfinite(ym[i])]
        if len(vv):
            xx.append(float(xv))
            yy.append(float(np.mean(vv)))
    xx = np.array(xx, dtype=float)
    yy = np.array(yy, dtype=float)
    order = np.argsort(xx, kind='mergesort')
    xx, yy = xx[order], yy[order]
    n0 = max(1, min(N_BASE, len(yy)))
    if BASE_MODE == 'first':
        base = float(np.mean(yy[:n0]))
    elif BASE_MODE == 'last':
        base = float(np.mean(yy[-n0:]))
    else:
        base = BASE_VAL
    results[f'baseline.{k0}'] = base
    n = len(xx)
    if n < 2:
        for nm in ('total', 'positive', 'negative', 'peaks'):
            results[f'{nm}.{k0}'] = float('nan')
        continue
    pos, neg, peaks, cur = 0.0, 0.0, [], None
    def flush_pk(st, en, bl, ar):
        seg = (base - yy[st:en + 1]) if bl else (yy[st:en + 1] - base)
        return dict(height=max(0.0, float(np.max(seg))), area=ar, below=bl, npts=en - st + 1)
    for i in range(n - 1):
        a, b, dx = yy[i] - base, yy[i + 1] - base, xx[i + 1] - xx[i]
        if a * b < 0.0:
            tv = a / (a - b)
            segs = [(0.5 * a * tv * dx, a < 0.0), (0.5 * b * (1.0 - tv) * dx, b < 0.0)]
        else:
            segs = [(0.5 * (a + b) * dx, (a + b) < 0.0)]
        for kk, (ar, bl) in enumerate(segs):
            if bl:
                neg -= ar
            else:
                pos += ar
            if cur is not None and cur['below'] == bl:
                cur['area'] += abs(ar)
            else:
                if cur is not None:
                    peaks.append(flush_pk(cur['start'], i, cur['below'], cur['area']))
                cur = dict(start=(i + 1) if (cur is not None and kk == 1) else i, below=bl, area=abs(ar))
    if cur is not None:
        peaks.append(flush_pk(cur['start'], n - 1, cur['below'], cur['area']))
    peaks = [q for q in peaks if q['npts'] >= MIN_PTS]
    hs = [q['height'] for q in peaks if BELOW_OK or not q['below']]
    hmax = max(hs) if hs else 0.0
    kept = [q for q in peaks if q['height'] > 0.0 and q['height'] >= FRAC * hmax and (BELOW_OK or not q['below'])]
    results[f'total.{k0}'] = pos - neg
    results[f'positive.{k0}'] = pos
    results[f'negative.{k0}'] = neg
    results[f'peaks.{k0}'] = float(len(kept))
    results[f'peak_area.{k0}'] = float(sum(q['area'] for q in kept))";

/// Exports an area under the curve to CSV + Python.
pub(crate) fn export_auc(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    if sets.is_empty() {
        return Err(PyExportError::Data("Area under curve needs at least one XY data set.".into()));
    }
    let col_lists: Vec<String> = sets.iter().map(|st| pystr_list(&st.columns)).collect();
    let base_mode = ctx.s("baseline", "value");
    let base_val = ctx.f("value", 0.0);
    let n_base = ctx.f("n", 3.0).round().max(1.0) as usize;
    let below = ctx.b("below", false);
    let min_pts = ctx.f("min_points", 1.0).round().max(1.0) as usize;
    let min_h = ctx.f("min_height", 10.0) / 100.0;
    let mut s = ctx.script("Aire sous la courbe (AUC)", "Area under curve (AUC)");
    s.section("Aire sous la courbe (AUC) et pics", "Area under the curve (AUC) and peaks");
    s.note(
        "Intégration trapézoïdale par rapport à la ligne de base (en découpant les segments qui \
         traversent la ligne de base), puis filtrage des pics selon le nombre minimal de points \
         et la hauteur minimale.",
        "Trapezoidal integration relative to the baseline (splitting segments that cross the \
         baseline), then filtering peaks by minimum point count and minimum height.",
    );
    s.code(&format!(
        "SET_COLS = [{}]\nBASE_MODE = {}\nBASE_VAL = {}\nN_BASE = {}\nBELOW_OK = {}\nMIN_PTS = {}\nFRAC = {}",
        col_lists.join(", "),
        pystr(base_mode),
        pynum(base_val),
        n_base,
        pybool(below),
        min_pts,
        pynum(min_h),
    ));
    s.code(AUC_PY);
    let tab = ctx.book().rows("Area under curve");
    let cols = ctx.book().columns("Area under curve");
    for (j, nm) in cols.iter().enumerate() {
        for (key, label) in [
            ("baseline", "Baseline"),
            ("total", "Total Area"),
            ("positive", "Positive area"),
            ("negative", "Negative area"),
            ("peaks", "Number of peaks"),
        ] {
            s.check(
                format!("{nm}: {label}"),
                format!("results['{key}.{j}']"),
                num(find(tab, label), j),
            );
        }
    }
    Ok(Export { script: s.finish(), data })
}
