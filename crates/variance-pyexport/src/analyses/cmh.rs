//! Cochran–Mantel–Haenszel test on stratified 2×2 tables, Mantel–Haenszel common odds ratio
//! (Robins–Breslow–Greenland CI), and Breslow–Day test of homogeneity (with optional Tarone
//! adjustment).

use super::Ctx;
use crate::script::{
    Csv, CsvField, find, interval, num, pybool, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_analysis::input::{dataset_param, ordered_levels};
use variance_core::results::section;

/// Standalone `NumPy`/`SciPy` computation of CMH, Robins–Breslow–Greenland CI, and Breslow–Day.
const CMH_PY: &str = r#"s_raw = raw_cols[STRATUM_COL]
e_raw = raw_cols[EXPOSURE_COL]
o_raw = raw_cols[OUTCOME_COL]
w_raw = col_nums(COUNT_COL) if COUNTS_MODE else np.ones(len(s_raw), dtype=float)

K = len(STRATA_LEVELS)
s_map = {v: i for i, v in enumerate(STRATA_LEVELS)}
e_map = {v: i for i, v in enumerate(EXPOSURE_LEVELS)}
o_map = {v: i for i, v in enumerate(OUTCOME_LEVELS)}
tables = np.zeros((K, 2, 2), dtype=float)
n_excluded = 0
for sv, ev, ov, w in zip(s_raw, e_raw, o_raw, w_raw):
    if sv in s_map and ev in e_map and ov in o_map and math.isfinite(float(w)):
        tables[s_map[sv], e_map[ev], o_map[ov]] += float(w)
    else:
        n_excluded += 1

z_crit = float(stats.norm.ppf(0.5 + CONF / 2.0))
def woolf(m):
    a, b, c, d = float(m[0, 0]), float(m[0, 1]), float(m[1, 0]), float(m[1, 1])
    if a + b <= 0 or c + d <= 0 or a + c <= 0 or b + d <= 0:
        return float('nan'), float('nan'), float('nan'), False
    raw = (a * d) / (b * c) if b * c > 0 else (float('inf') if a * d > 0 else float('nan'))
    if a * b * c * d == 0:
        a, b, c, d = a + 0.5, b + 0.5, c + 0.5, d + 0.5
    adj = (a * d) / (b * c)
    se = math.sqrt(1.0 / a + 1.0 / b + 1.0 / c + 1.0 / d)
    return raw, math.exp(math.log(adj) - z_crit * se), math.exp(math.log(adj) + z_crit * se), True

sum_a = sum_e = sum_v = 0.0
s_num = s_den = sum_pr = sum_ps_qr = sum_qs = 0.0
inf_indices = []
for k in range(K):
    a, b, c, d = (float(tables[k, 0, 0]), float(tables[k, 0, 1]),
                  float(tables[k, 1, 0]), float(tables[k, 1, 1]))
    n = a + b + c + d
    r1, r2, c1, c2 = a + b, c + d, a + c, b + d
    if r1 > 0 and r2 > 0 and c1 > 0 and c2 > 0:
        inf_indices.append(k)
    if n > 0:
        sum_a += a
        sum_e += r1 * c1 / n
        if n > 1:
            sum_v += r1 * r2 * c1 * c2 / (n * n * (n - 1.0))
        rk, sk = a * d / n, b * c / n
        pk, qk = (a + d) / n, (b + c) / n
        s_num += rk
        s_den += sk
        sum_pr += pk * rk
        sum_ps_qr += pk * sk + qk * rk
        sum_qs += qk * sk

corr = 0.5 if USE_CC else 0.0
cmh_chi2 = max(0.0, abs(sum_a - sum_e) - corr) ** 2 / sum_v
cmh_p = float(stats.chi2.sf(cmh_chi2, 1.0))
common_or = s_num / s_den if s_den > 0 else (float('inf') if s_num > 0 else float('nan'))
if s_num > 0 and s_den > 0:
    var_log = (sum_pr / (2.0 * s_num * s_num)
               + sum_ps_qr / (2.0 * s_num * s_den)
               + sum_qs / (2.0 * s_den * s_den))
    se_log = math.sqrt(max(0.0, var_log))
    cor_lo = math.exp(math.log(common_or) - z_crit * se_log)
    cor_hi = math.exp(math.log(common_or) + z_crit * se_log)
else:
    cor_lo = cor_hi = float('nan')

pooled = tables.sum(axis=0)
cr_or, cr_lo, cr_hi, _ = woolf(pooled)

bd_chi2 = bd_df = bd_p = float('nan')
if len(inf_indices) >= 2 and math.isfinite(common_or) and common_or > 0:
    x2_raw = sum_d = sum_var = 0.0
    ok_bd = True
    for k in inf_indices:
        a, b, c, d = (float(tables[k, 0, 0]), float(tables[k, 0, 1]),
                      float(tables[k, 1, 0]), float(tables[k, 1, 1]))
        n1, n2, m1 = a + b, c + d, a + c
        qa = 1.0 - common_or
        qb = n2 - m1 + common_or * (n1 + m1)
        qc = -common_or * m1 * n1
        disc = math.sqrt(max(0.0, qb * qb - 4.0 * qa * qc))
        ta = (-2.0 * qc) / (qb + disc) if qb >= 0 else (-qb + disc) / (2.0 * qa)
        tb, tc, td = n1 - ta, m1 - ta, n2 - m1 + ta
        if ta <= 0 or tb <= 0 or tc <= 0 or td <= 0:
            ok_bd = False
            break
        va = 1.0 / (1.0 / ta + 1.0 / tb + 1.0 / tc + 1.0 / td)
        x2_raw += (a - ta) ** 2 / va
        sum_d += a - ta
        sum_var += va
    if ok_bd and sum_var > 0:
        bd_chi2 = max(0.0, x2_raw - sum_d * sum_d / sum_var) if USE_TARONE else x2_raw
        bd_df = float(len(inf_indices) - 1)
        bd_p = float(stats.chi2.sf(bd_chi2, bd_df))

results['cmh_chi2'] = cmh_chi2
results['cmh_p'] = cmh_p
results['common_or'] = common_or
results['common_or_ci_lo'] = cor_lo
results['common_or_ci_hi'] = cor_hi
results['crude_or'] = cr_or
results['crude_or_ci_lo'] = cr_lo
results['crude_or_ci_hi'] = cr_hi
results['bd_chi2'] = bd_chi2
results['bd_df'] = bd_df
results['bd_p'] = bd_p
results['n_total'] = float(tables.sum())
results['n_strata'] = K
results['n_inf'] = len(inf_indices)
results['n_excluded'] = n_excluded
for k, nm in enumerate(STRATA_LEVELS):
    sor, slo, shi, _ = woolf(tables[k])
    results[f'or.{nm}'] = sor
    results[f'or_lo.{nm}'] = slo
    results[f'or_hi.{nm}'] = shi
print(f"CMH X2 = {cmh_chi2:.6g}, P = {cmh_p:.6g}, Common OR = {common_or:.6g}, BD X2 = {bd_chi2:.6g} (P = {bd_p:.6g})")"#;

/// Prepared companion CSV and ordered category levels for a CMH export.
struct PreparedCmh {
    csv: String,
    col_names: Vec<String>,
    strata_levels: Vec<String>,
    exp_levels: Vec<String>,
    out_levels: Vec<String>,
    counts_mode: bool,
}

/// Builds the companion CSV and collects ordered levels matching `variance-analysis`.
fn prepare_data(ctx: &Ctx<'_>) -> Result<PreparedCmh, PyExportError> {
    let t = ctx.table();
    let counts_mode = ctx.s("layout", "counts") != "raw";
    let need = if counts_mode { 4 } else { 3 };
    if t.datasets.len() < need {
        return Err(PyExportError::Data(
            "Stratified 2×2 tables need stratum, exposure, outcome.".into(),
        ));
    }
    let s_col = dataset_param(ctx.input, "stratum", 0);
    let e_col = dataset_param(ctx.input, "exposure", 1);
    let o_col = dataset_param(ctx.input, "outcome", 2);
    let c_col = counts_mode.then(|| dataset_param(ctx.input, "count", 3));
    let mut cols = vec![s_col, e_col, o_col];
    if let Some(c) = c_col {
        cols.push(c);
    }
    let raw_titles: Vec<String> = cols.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let col_names = unique_names(&raw_titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&col_names);

    let mut s_obs = Vec::new();
    let mut e_obs = Vec::new();
    let mut o_obs = Vec::new();
    for r in 0..t.used_rows() {
        let sv = t.category(s_col, r);
        let ev = t.category(e_col, r);
        let ov = t.category(o_col, r);
        let cv = c_col.map(|c| t.value(c, 0, r));
        if sv.is_none() && ev.is_none() && ov.is_none() && cv.flatten().is_none() {
            continue;
        }
        let mut fields: Vec<CsvField<'_>> = vec![
            CsvField::Text(sv.as_deref().unwrap_or("")),
            CsvField::Text(ev.as_deref().unwrap_or("")),
            CsvField::Text(ov.as_deref().unwrap_or("")),
        ];
        if let Some(w) = cv {
            fields.push(CsvField::Num(w));
        }
        csv.row(&fields);
        if let (Some(s), Some(e), Some(o)) = (sv, ev, ov)
            && cv.is_none_or(|w| w.is_some())
        {
            s_obs.push(s);
            e_obs.push(e);
            o_obs.push(o);
        }
    }
    let strata_levels = ordered_levels(t, s_col, &s_obs);
    let exp_levels = ordered_levels(t, e_col, &e_obs);
    let out_levels = ordered_levels(t, o_col, &o_obs);
    Ok(PreparedCmh {
        csv: csv.finish(),
        col_names,
        strata_levels,
        exp_levels,
        out_levels,
        counts_mode,
    })
}

/// Exports a Cochran–Mantel–Haenszel results sheet to CSV + Python.
pub(crate) fn export(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let PreparedCmh { csv: data, col_names, strata_levels, exp_levels, out_levels, counts_mode } =
        prepare_data(ctx)?;
    let conf = ctx.conf();
    let use_cc = ctx.b("continuity", true);
    let use_tarone = ctx.b("tarone", true);

    let mut s = ctx.script(
        "Tables 2×2 stratifiées — Cochran-Mantel-Haenszel",
        "Stratified 2×2 tables — Cochran-Mantel-Haenszel",
    );
    s.section(
        "Test de Cochran-Mantel-Haenszel et homogénéité de Breslow-Day",
        "Cochran-Mantel-Haenszel and Breslow-Day tests",
    );
    s.note(
        "Test χ² de Cochran-Mantel-Haenszel, rapport des cotes commun avec IC de \
         Robins-Breslow-Greenland, et test d'homogénéité de Breslow-Day (ajustement de Tarone).",
        "Cochran-Mantel-Haenszel chi-square test, common odds ratio with Robins-Breslow-Greenland \
         CI, and Breslow-Day test of homogeneity (with optional Tarone adjustment).",
    );
    let count_expr = if counts_mode { pystr(&col_names[3]) } else { "None".into() };
    s.code(&format!(
        "COUNTS_MODE = {}\nSTRATUM_COL = {}\nEXPOSURE_COL = {}\nOUTCOME_COL = {}\n\
         COUNT_COL = {}\nSTRATA_LEVELS = {}\nEXPOSURE_LEVELS = {}\nOUTCOME_LEVELS = {}\n\
         USE_CC = {}\nUSE_TARONE = {}\nCONF = {}\n{CMH_PY}",
        pybool(counts_mode),
        pystr(&col_names[0]),
        pystr(&col_names[1]),
        pystr(&col_names[2]),
        count_expr,
        pystr_list(&strata_levels),
        pystr_list(&exp_levels),
        pystr_list(&out_levels),
        pybool(use_cc),
        pybool(use_tarone),
        pynum(conf),
    ));

    let main_tab = ctx.book().tab("Mantel-Haenszel test");
    let main = main_tab.map_or(&[][..], |t| &t.rows[..]);
    let cmh_sec = main_tab.and_then(|t| section(t, "Cochran-Mantel-Haenszel test")).unwrap_or(main);
    let or_sec = main_tab.and_then(|t| section(t, "Odds ratio")).unwrap_or(main);
    let bd_sec =
        main_tab.and_then(|t| section(t, "Breslow-Day test of homogeneity")).unwrap_or(&[]);
    s.check("CMH chi-square", "results['cmh_chi2']", num(find(cmh_sec, "CMH chi-square"), 0));
    s.check("CMH P value", "results['cmh_p']", num(find(cmh_sec, "P value"), 0));
    s.check(
        "Common odds ratio",
        "results['common_or']",
        num(find(or_sec, "Common odds ratio (Mantel-Haenszel)"), 0),
    );
    let ci_row = find(
        or_sec,
        &format!("{} of common odds ratio (Robins-Breslow-Greenland)", ctx.ci_label()),
    );
    let (cor_lo, cor_hi) = interval(ci_row, 0);
    s.check("Common OR CI (low)", "results['common_or_ci_lo']", cor_lo);
    s.check("Common OR CI (high)", "results['common_or_ci_hi']", cor_hi);
    s.check(
        "Crude odds ratio",
        "results['crude_or']",
        num(find(or_sec, "Crude (pooled) odds ratio"), 0),
    );
    let cr_row = find(or_sec, &format!("{} of crude odds ratio (Woolf)", ctx.ci_label()));
    let (cr_lo, cr_hi) = interval(cr_row, 0);
    s.check("Crude OR CI (low)", "results['crude_or_ci_lo']", cr_lo);
    s.check("Crude OR CI (high)", "results['crude_or_ci_hi']", cr_hi);
    if let Some(bd_x2) = num(find(bd_sec, "Breslow-Day chi-square"), 0) {
        s.check("Breslow-Day chi-square", "results['bd_chi2']", Some(bd_x2));
        s.check("Breslow-Day df", "results['bd_df']", num(find(bd_sec, "df"), 0));
        s.check("Breslow-Day P value", "results['bd_p']", num(find(bd_sec, "P value"), 0));
    }
    let st_rows = ctx.book().rows("Strata");
    for (label, key) in [
        ("Total observations", "n_total"),
        ("Strata", "n_strata"),
        ("Informative strata", "n_inf"),
        ("Incomplete rows excluded", "n_excluded"),
    ] {
        s.check(label, format!("results['{key}']"), num(find(main, label), 0));
    }
    for nm in &strata_levels {
        if let Some(r) = find(st_rows, nm) {
            s.check(
                format!("OR ({nm})"),
                format!("results[{}]", pystr(&format!("or.{nm}"))),
                num(Some(r), 5),
            );
            let (lo, hi) = interval(Some(r), 6);
            for (bound, value) in [("lo", lo), ("hi", hi)] {
                s.check(
                    format!("OR CI {bound} ({nm})"),
                    format!("results[{}]", pystr(&format!("or_{bound}.{nm}"))),
                    value,
                );
            }
        }
    }

    Ok(Export { script: s.finish(), data })
}
