//! Cochran's Q test for repeated binary responses across matched conditions, with per-condition
//! Wilson score confidence intervals and pairwise McNemar post-hoc comparisons.

use super::{Ctx, need_raw_values, row_values, trim_rows, wide_columns_csv};
use crate::script::{find, interval, num, pybool, pynum, pystr, pystr_list, unique_names};
use crate::{Export, PyExportError};
use variance_analysis::input::is_categorical;
use variance_core::table::{TableKind, VariableType};

/// Standalone `NumPy`/`SciPy` computation of Cochran's Q, Wilson intervals, and pairwise McNemar.
const COCHRAN_PY: &str = r#"cols = [col_nums(c) for c in COND_COLS]
X = np.column_stack(cols)
X = X[np.all(np.isfinite(X), axis=1)]
n, k = X.shape
C = X.sum(axis=0)
R = X.sum(axis=1)
T = C.sum()
den = float(np.sum(R * (k - R)))
Q = float(k * (k - 1) * np.sum((C - T / k) ** 2) / den)
df = float(k - 1)
p_val = float(stats.chi2.sf(Q, df))
n_disc = int(np.sum((R > 0) & (R < k)))

z = float(stats.norm.ppf(0.5 + CONF / 2))
def wilson(x, m):
    p = x / m
    center = (p + z * z / (2 * m)) / (1 + z * z / m)
    half = z / (1 + z * z / m) * math.sqrt(p * (1 - p) / m + z * z / (4 * m * m))
    lo = 0.0 if x <= 0 else max(0.0, center - half)
    hi = 1.0 if x >= m else min(1.0, center + half)
    return lo, hi

results['q'] = Q
results['df'] = df
results['p'] = p_val
results['n'] = float(n)
results['n_disc'] = float(n_disc)
for j, nm in enumerate(COND_COLS):
    lo, hi = wilson(float(C[j]), float(n))
    results[f'prop.{nm}'] = float(C[j] / n)
    results[f'prop_lo.{nm}'] = lo
    results[f'prop_hi.{nm}'] = hi

if DO_PAIRWISE:
    raw_p = []
    pair_keys = []
    for i in range(k):
        for j in range(i + 1, k):
            b = int(np.sum((X[:, i] == 1) & (X[:, j] == 0)))
            c_cnt = int(np.sum((X[:, i] == 0) & (X[:, j] == 1)))
            disc = b + c_cnt
            if disc == 0:
                pv = 1.0
            elif PW_TEST == 'exact':
                pv = float(stats.binomtest(b, disc, 0.5).pvalue)
            elif PW_TEST == 'chi_cc':
                s = max(0.0, abs(b - c_cnt) - 1.0) ** 2 / disc
                pv = float(stats.chi2.sf(s, 1))
            else:
                s = (b - c_cnt) ** 2 / disc
                pv = float(stats.chi2.sf(s, 1))
            raw_p.append(pv)
            pair_keys.append(f'{COND_COLS[i]} vs. {COND_COLS[j]}')
    m = len(raw_p)
    arr = np.array(raw_p, dtype=float)
    if CORRECTION == 'none':
        adj_p = arr
    elif CORRECTION == 'bonferroni':
        adj_p = np.minimum(1.0, arr * m)
    elif CORRECTION == 'fdr_bh':
        ord_idx = np.argsort(arr)
        adj_p = np.empty(m)
        prev = 1.0
        for rank in range(m, 0, -1):
            idx = ord_idx[rank - 1]
            prev = min(prev, arr[idx] * m / rank)
            adj_p[idx] = min(1.0, prev)
    else:
        ord_idx = np.argsort(arr)
        adj_p = np.empty(m)
        prev = 0.0
        for rank, idx in enumerate(ord_idx):
            rem = m - rank
            v = 1.0 - (1.0 - arr[idx]) ** rem if CORRECTION == 'holm_sidak' else arr[idx] * rem
            prev = max(prev, min(1.0, v))
            adj_p[idx] = prev
    for key, rp, ap in zip(pair_keys, raw_p, adj_p):
        results[f'pw_p.{key}'] = float(rp)
        results[f'pw_padj.{key}'] = float(ap)
print(f"Cochran's Q = {Q:.6g}, df = {df:.0f}, P = {p_val:.6g}")"#;

/// Resolves the selected binary condition column indices matching `variance-analysis`.
fn cond_cols(ctx: &Ctx<'_>) -> Result<Vec<usize>, PyExportError> {
    let t = ctx.table();
    let is_num = |d: usize| {
        d < t.datasets.len()
            && (t.kind != TableKind::MultipleVariables
                || (!is_categorical(t, d) && t.variable_type(d) != VariableType::Label))
    };
    let explicit = ctx.input.params.numbers("conditions");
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
            "Cochran's Q test needs at least two binary (0/1) columns.".into(),
        ));
    }
    Ok(cols)
}

/// Exports a Cochran's Q results sheet to CSV + Python.
pub(crate) fn export(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let cols = cond_cols(ctx)?;
    let raw_titles: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut series: Vec<Vec<Option<f64>>> = cols.iter().map(|&d| row_values(t, d)).collect();
    trim_rows(&mut series);
    let data = wide_columns_csv(&names, &series, ctx.opts.decimal_comma);

    let conf = ctx.conf();
    let do_pairwise = ctx.b("pairwise", true);
    let pw_test = ctx.s("pairwise_test", "exact");
    let correction = ctx.s("correction", "holm");

    let mut s = ctx.script("Test Q de Cochran", "Cochran's Q test");
    s.section(
        "Test Q de Cochran et comparaisons de McNemar",
        "Cochran's Q test and McNemar comparisons",
    );
    s.note(
        "Q = k(k − 1) Σ (C_j − T/k)² / Σ R_i(k − R_i), loi asymptotique du χ² à k − 1 ddl ; intervalles de Wilson par condition et comparaisons par paires de McNemar.",
        "Q = k(k − 1) Σ (C_j − T/k)² / Σ R_i(k − R_i), asymptotic chi-square with k − 1 df; Wilson intervals per condition and pairwise McNemar comparisons.",
    );
    s.code(&format!(
        "COND_COLS = {}\nCONF = {}\nDO_PAIRWISE = {}\nPW_TEST = {}\nCORRECTION = {}\n{COCHRAN_PY}",
        pystr_list(&names),
        pynum(conf),
        pybool(do_pairwise),
        pystr(pw_test),
        pystr(correction),
    ));

    let main = ctx.book().rows("Cochran's Q test");
    s.check("Cochran's Q", "results['q']", num(find(main, "Cochran's Q"), 0));
    s.check("df", "results['df']", num(find(main, "df"), 0));
    s.check("P value", "results['p']", num(find(main, "P value"), 0));
    s.check("Complete subjects", "results['n']", num(find(main, "Complete subjects"), 0));
    s.check("Discordant subjects", "results['n_disc']", num(find(main, "Discordant subjects"), 0));

    let conds = ctx.book().rows("Conditions");
    for (orig, nm) in raw_titles.iter().zip(&names) {
        if let Some(row) = find(conds, orig) {
            s.check(
                format!("{orig}: proportion"),
                format!("results[{}]", pystr(&format!("prop.{nm}"))),
                num(Some(row), 2),
            );
            let (lo, hi) = interval(Some(row), 3);
            s.check(
                format!("{orig}: CI lower"),
                format!("results[{}]", pystr(&format!("prop_lo.{nm}"))),
                lo,
            );
            s.check(
                format!("{orig}: CI upper"),
                format!("results[{}]", pystr(&format!("prop_hi.{nm}"))),
                hi,
            );
        }
    }

    if do_pairwise {
        let pw = ctx.book().rows("Pairwise McNemar");
        for i in 0..names.len() {
            for j in (i + 1)..names.len() {
                let row_label = format!("{} vs. {}", raw_titles[i], raw_titles[j]);
                let key_suffix = format!("{} vs. {}", names[i], names[j]);
                if let Some(row) = find(pw, &row_label) {
                    s.check(
                        format!("{row_label}: raw P"),
                        format!("results[{}]", pystr(&format!("pw_p.{key_suffix}"))),
                        num(Some(row), 3),
                    );
                    s.check(
                        format!("{row_label}: adjusted P"),
                        format!("results[{}]", pystr(&format!("pw_padj.{key_suffix}"))),
                        num(Some(row), 4),
                    );
                }
            }
        }
    }

    Ok(Export { script: s.finish(), data })
}
