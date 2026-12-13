//! Descriptive statistics and normality tests of each column.

use super::{Ctx, column_values, need_raw_values, trim_rows, wide_columns_csv};
use crate::script::{
    PyScript, find, interval, num, pybool, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_core::TableKind;
use variance_core::results::RowStyle;

/// Rows of the descriptive statistics compared with a key of `describe()`.
fn plain_rows(cl: &str) -> Vec<(String, &'static str)> {
    vec![
        ("Number of values".into(), "n"),
        ("Minimum".into(), "min"),
        ("10% Percentile".into(), "p10"),
        ("25% Percentile".into(), "q1"),
        ("Median".into(), "median"),
        ("75% Percentile".into(), "q3"),
        ("90% Percentile".into(), "p90"),
        ("Maximum".into(), "max"),
        ("Range".into(), "range"),
        ("Mean".into(), "mean"),
        ("Std. Deviation".into(), "sd"),
        ("Standard error of the mean".into(), "sem"),
        (format!("Lower {cl} of mean"), "ci_mean_lo"),
        (format!("Upper {cl} of mean"), "ci_mean_hi"),
        ("Lower CI of median".into(), "ci_median_lo"),
        ("Upper CI of median".into(), "ci_median_hi"),
        ("Actual confidence level of median CI (%)".into(), "ci_median_level"),
        ("Coefficient of variation (%)".into(), "cv_pct"),
        ("Skewness".into(), "skew"),
        ("Kurtosis".into(), "kurt"),
        ("Geometric mean".into(), "geomean"),
        ("Geometric SD factor".into(), "geosd_factor"),
        ("Harmonic mean".into(), "harmmean"),
        ("Quadratic mean".into(), "quadmean"),
        ("Median absolute deviation".into(), "mad"),
        ("Sum".into(), "sum"),
    ]
}

/// Python function computing every statistic Variance can show for a column.
const DESCRIBE_PY: &str = r"def describe(x, conf):
    x = np.sort(x[np.isfinite(x)])
    n = len(x)
    def q(p):
        # Method 6 (Weibull): interpolation at rank (n + 1)p.
        return float(np.quantile(x, p, method='weibull'))
    def ci_t(v):
        if len(v) < 2:
            return (float('nan'), float('nan'))
        h = stats.t.ppf(0.5 + conf / 2, len(v) - 1) * np.std(v, ddof=1) / math.sqrt(len(v))
        return (np.mean(v) - h, np.mean(v) + h)
    # Median: order statistics of ranks l and n - l + 1, l being the largest rank with
    # P(B <= l - 1) <= alpha / 2 for B ~ Binomial(n, 1/2).
    med_lo = med_hi = med_level = float('nan')
    if n >= 2:
        l = 0
        for cand in range(1, n // 2 + 1):
            if stats.binom.cdf(cand - 1, n, 0.5) <= (1 - conf) / 2:
                l = cand
            else:
                break
        if l == 0:
            med_lo, med_hi, med_level = x[0], x[-1], 1 - 2 * 0.5 ** n
        else:
            med_lo, med_hi = x[l - 1], x[n - l]
            med_level = 1 - 2 * stats.binom.cdf(l - 1, n, 0.5)
    # Deviations from a central value keep their digits when the values are large and close.
    d = x - x[math.ceil(n / 2) - 1]
    sdv = float(np.std(d, ddof=1)) if n >= 2 else float('nan')
    dc = d - np.mean(d)
    m2, m3, m4 = np.mean(dc ** 2), np.mean(dc ** 3), np.mean(dc ** 4)
    ok = math.isfinite(sdv) and sdv > 0
    skew = m3 / m2 ** 1.5 * math.sqrt(n * (n - 1)) / (n - 2) if n >= 3 and ok else float('nan')
    kurt = (((n + 1) * (m4 / m2 ** 2 - 3) + 6) * (n - 1) / ((n - 2) * (n - 3))
            if n >= 4 and ok else float('nan'))
    ci_mean = ci_t(x)
    geo = (float('nan'),) * 4
    harm = (float('nan'),) * 3
    if n > 0 and x[0] > 0:
        lg = np.log(x)
        ci_l = ci_t(lg)
        geo = (math.exp(np.mean(lg)), math.exp(np.std(lg, ddof=1)) if n >= 2 else float('nan'),
               math.exp(ci_l[0]), math.exp(ci_l[1]))
        ch = ci_t(1 / x)
        harm = (1 / np.mean(1 / x),) + ((1 / ch[1], 1 / ch[0]) if math.isfinite(ch[0]) and ch[0] > 0
                                        else (float('nan'), float('nan')))
    cq = ci_t(x ** 2)
    return dict(
        n=n, min=x[0], p10=q(0.10), q1=q(0.25), median=float(np.median(x)), q3=q(0.75),
        p90=q(0.90), max=x[-1], range=x[-1] - x[0], mean=float(np.mean(x)), sd=sdv,
        sem=sdv / math.sqrt(n), ci_mean_lo=ci_mean[0], ci_mean_hi=ci_mean[1],
        ci_median_lo=med_lo, ci_median_hi=med_hi, ci_median_level=100 * med_level,
        cv_pct=100 * sdv / np.mean(x), skew=skew, kurt=kurt,
        geomean=geo[0], geosd_factor=geo[1], ci_geo_lo=geo[2], ci_geo_hi=geo[3],
        harmmean=harm[0], ci_harm_lo=harm[1], ci_harm_hi=harm[2],
        quadmean=math.sqrt(np.mean(x ** 2)), ci_quad_lo=math.sqrt(max(0.0, cq[0])),
        ci_quad_hi=math.sqrt(cq[1]) if cq[1] >= 0 else float('nan'),
        mad=float(np.median(np.abs(x - np.median(x)))), sum=float(np.sum(x)))
";

/// Exports descriptive statistics to CSV + Python.
pub(crate) fn export_descriptive(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let (titles, mut cols): (Vec<String>, Vec<Vec<Option<f64>>>) =
        if t.kind == TableKind::MultipleVariables {
            ctx.input
                .datasets
                .iter()
                .filter(|&&d| !variance_analysis::input::is_categorical(t, d))
                .map(|&d| {
                    (t.datasets[d].title.clone(), (0..t.n_rows).map(|r| t.value(d, 0, r)).collect())
                })
                .unzip()
        } else {
            need_raw_values(t)?;
            variance_analysis::input::groups(ctx.input)
                .into_iter()
                .filter(|g| !g.from_summary)
                .map(|g| (g.name.clone(), column_values(t, g.dataset)))
                .unzip()
        };
    if titles.is_empty() {
        return Err(PyExportError::Data("There are no values to describe.".into()));
    }
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script("Statistiques descriptives", "Descriptive statistics");
    s.section("Fonction de description", "Description function");
    s.note(
        "describe() calcule pour une colonne toutes les statistiques que Variance peut \
         afficher, avec ses méthodes : percentiles par la méthode 6 (interpolation au rang \
         (n + 1)p) ; intervalle de la moyenne par la loi de Student, de la médiane par les \
         statistiques d'ordre (loi binomiale) avec son niveau réel ; asymétrie et aplatissement \
         corrigés pour la taille de l'échantillon ; moyennes géométrique et harmonique \
         (valeurs positives) et quadratique, avec l'intervalle de la moyenne des logarithmes, \
         des inverses ou des carrés ramené dans les unités des données ; écart absolu médian \
         sans facteur d'échelle.",
        "describe() computes for one column every statistic Variance can show, with its \
         methods: percentiles by method 6 (interpolation at rank (n + 1)p); interval of the \
         mean from Student's distribution, of the median from the order statistics (binomial \
         distribution) with its actual level; skewness and kurtosis corrected for the sample \
         size; geometric and harmonic means (positive values) and quadratic mean, with the \
         interval of the mean of the logarithms, of the reciprocals or of the squares brought \
         back to the units of the data; median absolute deviation without scale factor.",
    );
    s.code(DESCRIBE_PY);
    s.section("Statistiques de chaque colonne", "Statistics of each column");
    s.code(&format!(
        "columns = {}\nCONF = {}\nfor name in columns:\n\
         \x20   x = col_nums(name)\n\
         \x20   if np.any(np.isfinite(x)):\n\
         \x20       results[name] = describe(x, CONF)\n\
         \x20       print(name, results[name])",
        pystr_list(&names),
        pynum(ctx.conf())
    ));
    let rows = ctx.book().rows("Descriptive statistics");
    let cl = ctx.ci_label();
    let var_cols =
        ctx.book().tab("Descriptive statistics").map(|t| t.columns.clone()).unwrap_or_default();
    for (name, title) in names.iter().zip(&titles) {
        let Some(j) = var_cols.iter().position(|c| c == title) else { continue };
        let at = |k: &str| format!("results[{}][{}]", pystr(name), pystr(k));
        for (label, key) in plain_rows(&cl) {
            let Some(row) = find(rows, &label) else { continue };
            s.check(format!("{label} ({title})"), at(key), num(Some(row), j));
        }
        for (label, key) in [
            (format!("{cl} of geometric mean"), "ci_geo"),
            (format!("{cl} of harmonic mean"), "ci_harm"),
            (format!("{cl} of quadratic mean"), "ci_quad"),
        ] {
            let Some(row) = find(rows, &label) else { continue };
            let (lo, hi) = interval(Some(row), j);
            s.check(format!("{label}, lower limit ({title})"), at(&format!("{key}_lo")), lo);
            s.check(format!("{label}, upper limit ({title})"), at(&format!("{key}_hi")), hi);
        }
    }
    Ok(Export { script: s.finish(), data })
}

/// Python functions of the normality tests Variance runs.
const NORMALITY_PY: &str = r"def ln_rel(x, s):
    r = x / s
    return np.where((r >= 0.5) & (r <= 2), np.log1p((x - s) / s), np.log(x) - np.log(s))

def dagostino_k2(y):
    # scipy.stats.normaltest: skewness and kurtosis tests combined (D'Agostino-Pearson).
    res = stats.normaltest(y)
    if float(stats.skew(y)) == 0.0:
        # Symmetric values: the statistic of the skewness test is 0, but scipy replaces it.
        k2 = float(stats.kurtosistest(y).statistic) ** 2
        return k2, float(stats.chi2.sf(k2, 2))
    return float(res.statistic), float(res.pvalue)

def ad_test(y):
    # A2 from scipy.stats.anderson, A2* = A2 (1 + 0.75/n + 2.25/n^2) and the P value of
    # D'Agostino and Stephens (1986).
    n = len(y)
    a = float(stats.anderson(y, dist='norm').statistic) * (1 + 0.75 / n + 2.25 / n ** 2)
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a ** 2)
    elif a >= 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a ** 2)
    elif a >= 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a ** 2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a ** 2)
    return a, min(max(p, 0.0), 1.0)

def shapiro_w(y):
    res = stats.shapiro(y)
    return float(res.statistic), float(res.pvalue)

def ks_lillie(y):
    # Kolmogorov-Smirnov distance to the fitted normal distribution, P value of Lilliefors
    # by the approximation of Dallal and Wilkinson (1986).
    xs = np.sort(y)
    n = len(xs)
    f = stats.norm.cdf((xs - np.mean(xs)) / np.std(xs, ddof=1))
    i = np.arange(1, n + 1)
    d = max(np.max(i / n - f), np.max(f - (i - 1) / n))
    kd = d * (n / 100) ** 0.49 if n > 100 else d
    nd = min(n, 100)
    p = math.exp(-7.01256 * kd ** 2 * (nd + 2.78019) + 2.99587 * kd * math.sqrt(nd + 2.78019)
                 - 0.122119 + 0.974598 / math.sqrt(nd) + 1.67997 / nd)
    return float(d), min(max(p, 0.0), 1.0)
";

/// Exports normality and lognormality tests to CSV + Python.
pub(crate) fn export_normality(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.is_empty() {
        return Err(PyExportError::Data(
            "Normality tests need at least one column with values.".into(),
        ));
    }
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| column_values(t, g.dataset)).collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script("Tests de normalité", "Normality tests");
    s.section("Tests de normalité", "Normality tests");
    s.note(
        "Quatre tests : D'Agostino-Pearson (K²), Anderson-Darling (A²*), Shapiro-Wilk (W) et \
         Kolmogorov-Smirnov (Lilliefors). Les valeurs sont décalées de leur première valeur \
         pour garder toute leur précision ; les tests de lognormalité portent sur leurs \
         logarithmes.",
        "Four tests: D'Agostino-Pearson (K²), Anderson-Darling (A²*), Shapiro-Wilk (W) and \
         Kolmogorov-Smirnov (Lilliefors). The values are shifted by their first value to keep \
         all their precision; the lognormality tests work on their logarithms.",
    );
    s.code(NORMALITY_PY);
    let tab_cols = ctx.book().tab("Normality tests").map(|t| t.columns.clone()).unwrap_or_default();
    let out_names: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(j, n)| tab_cols.get(j).cloned().unwrap_or_else(|| n.clone()))
        .collect();
    s.code(&format!(
        r"columns = {cols}
out_names = {outs}
tests_on = dict(dagostino={dag}, ad={ad}, sw={sw}, ks={ks})
tests = dict(dagostino=(8, dagostino_k2), ad=(8, ad_test), sw=(3, shapiro_w), ks=(5, ks_lillie))

def run_set(x, prefix, nm):
    n = len(x)
    identical = n == 0 or np.all(x == x[0])
    y = x - x[0] if n else x
    for key, (n_min, fn) in tests.items():
        if not tests_on[key]:
            continue
        ok = n >= n_min and not identical and (key != 'sw' or n <= 5000)
        stat, p = fn(y) if ok else (float('nan'), float('nan'))
        results[f'{{prefix}}{{key}}_stat.{{nm}}'] = stat
        results[f'{{prefix}}{{key}}_p.{{nm}}'] = p

for name, nm in zip(columns, out_names):
    x = col_nums(name)
    x = x[np.isfinite(x)]
    results[f'n.{{nm}}'] = len(x)
    if {norm}:
        run_set(x, '', nm)
    if {log} and len(x) and np.all(x > 0):
        run_set(ln_rel(x, x[0]), 'log_', nm)
    if {lik} and len(x) >= 3 and np.all(x > 0) and np.any(x != x[0]):
        n = len(x)
        def var_ml(u):
            w = u - u[0]
            return np.sum((w - np.mean(w)) ** 2) / n
        l1 = -n / 2 * (math.log(2 * math.pi * var_ml(x)) + 1)
        l2 = -n / 2 * (math.log(2 * math.pi * var_ml(ln_rel(x, x[0]))) + 1) - np.sum(np.log(x))
        mx = max(l1, l2)
        e1, e2 = math.exp(l1 - mx), math.exp(l2 - mx)
        results[f'prob_normal.{{nm}}'] = e1 / (e1 + e2)
        results[f'prob_lognormal.{{nm}}'] = e2 / (e1 + e2)",
        cols = pystr_list(&names),
        outs = pystr_list(&out_names),
        dag = pybool(ctx.b("dagostino", true)),
        ad = pybool(ctx.b("anderson", true)),
        sw = pybool(ctx.b("shapiro", true)),
        ks = pybool(ctx.b("ks", true)),
        norm = pybool(ctx.b("normal", true)),
        log = pybool(ctx.b("lognormal", false)),
        lik = pybool(ctx.b("likelihood", false)),
    ));
    check_normality(ctx, &mut s, &out_names);
    Ok(Export { script: s.finish(), data })
}

/// Appends comparison checks for normality/lognormality tests and likelihood comparison.
fn check_normality(ctx: &Ctx<'_>, s: &mut PyScript, out_names: &[String]) {
    let tests = [
        ("D'Agostino-Pearson test", "dagostino"),
        ("Anderson-Darling test", "ad"),
        ("Shapiro-Wilk test", "sw"),
        ("Kolmogorov-Smirnov test", "ks"),
    ];
    for (header, prefix) in [("Normal distribution", ""), ("Lognormal distribution", "log_")] {
        let rows = ctx.book().section("Normality tests", header);
        for (label, key) in tests {
            let Some(pos) = rows.iter().position(|r| {
                r.style == RowStyle::Normal && r.label == format!("{label}: statistic")
            }) else {
                continue;
            };
            let p_row = rows[pos + 1..].iter().find(|r| r.label == "P value");
            for (j, nm) in out_names.iter().enumerate() {
                s.check_tol(
                    format!("{nm} ({header}): {label}"),
                    format!("results[{}]", pystr(&format!("{prefix}{key}_stat.{nm}"))),
                    num(Some(&rows[pos]), j),
                    1e-4,
                    1e-8,
                );
                // A P value shown as a bound (">0.1000") is not compared.
                s.check_tol(
                    format!("{nm} ({header}): {label} P value"),
                    format!("results[{}]", pystr(&format!("{prefix}{key}_p.{nm}"))),
                    num(p_row, j),
                    1e-4,
                    1e-8,
                );
            }
        }
    }
    let lik = ctx.book().section("Normality tests", "Likelihood comparison");
    for (label, key) in
        [("Probability of normal", "prob_normal"), ("Probability of lognormal", "prob_lognormal")]
    {
        if let Some(r) = find(lik, label) {
            for (j, nm) in out_names.iter().enumerate() {
                s.check(
                    format!("{nm}: {label}"),
                    format!("results[{}]", pystr(&format!("{key}.{nm}"))),
                    num(Some(r), j),
                );
            }
        }
    }
    if let Some(r) = find(ctx.book().rows("Normality tests"), "Number of values") {
        for (j, nm) in out_names.iter().enumerate() {
            s.check(
                format!("{nm}: N"),
                format!("results[{}]", pystr(&format!("n.{nm}"))),
                num(Some(r), j),
            );
        }
    }
}
