//! Nested t test and nested one-way ANOVA: the mixed model with a random intercept per
//! experimental unit (REML), the pooled replicates when the variance between units is zero,
//! or the analysis of the unit means.

use super::{Ctx, need_raw_values};
use crate::script::{
    Csv, CsvField, PyScript, find, interval, num, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{ResultRow, RowStyle};

/// The computation Variance used, read from the header of its results.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Path {
    /// Mixed model (REML).
    Mixed,
    /// Ordinary test on the pooled replicates.
    Pooled,
    /// Ordinary test on the unit means, variance components by the method of moments.
    UnitMeans,
}

/// The path of Variance's results and the header of their main section.
fn detect_path(rows: &[ResultRow]) -> Option<(Path, String)> {
    rows.iter().filter(|r| r.style == RowStyle::Header).find_map(|r| {
        let path = if r.label.ends_with("(mixed model, REML)") {
            Path::Mixed
        } else if r.label.ends_with("on the pooled replicates") {
            Path::Pooled
        } else if r.label == "Nested t test" || r.label == "Nested one-way ANOVA" {
            Path::UnitMeans
        } else {
            return None;
        };
        Some((path, r.label.clone()))
    })
}

/// Long CSV `(Group, Unit, Value)`, one line per replicate; returns it with the names of the
/// groups that have data.
fn nested_csv(ctx: &Ctx<'_>) -> Result<(String, Vec<String>), PyExportError> {
    let t = ctx.table();
    let titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let titles = unique_names(&titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Group".to_string(), "Unit".to_string(), "Value".to_string()]);
    let mut names = Vec::new();
    let mut unit = 0usize;
    for (gi, &d) in ctx.input.datasets.iter().enumerate() {
        let mut has_data = false;
        for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
            let values: Vec<f64> = sc.iter().filter_map(variance_core::Cell::num).collect();
            if values.is_empty() {
                continue;
            }
            has_data = true;
            unit += 1;
            let label = format!("U{unit}_S{}", k + 1);
            for v in values {
                csv.row(&[
                    CsvField::Text(&titles[gi]),
                    CsvField::Text(&label),
                    CsvField::Num(Some(v)),
                ]);
            }
        }
        if has_data {
            names.push(titles[gi].clone());
        }
    }
    if names.len() < 2 {
        return Err(PyExportError::Data(
            "Nested analyses need at least two groups with data.".into(),
        ));
    }
    Ok((csv.finish(), names))
}

/// The restricted likelihood of the random-intercept model, profiled on the ratio λ of the
/// variance between units to the residual variance, and its maximization.
const REML_PY: &str = r"X = np.zeros((N, g))
X[:, 0] = 1.0
for k in range(1, g):
    X[group_index == k, k] = 1.0
n_i = np.bincount(unit_index).astype(float)
SX = np.zeros((n_units, g))
np.add.at(SX, unit_index, X)
SY = np.bincount(unit_index, weights=ys)

def reml(lam):
    # V = I + lam Z Z' (one block per unit): V^-1 = I - c 11' in each block.
    c = lam / (1 + lam * n_i)
    W = X.T @ X - (SX.T * c) @ SX
    u = X.T @ ys - (SX.T * c) @ SY
    beta = np.linalg.solve(W, u)
    e = ys - X @ beta
    r = float(e @ e - np.sum(c * np.bincount(unit_index, weights=e, minlength=n_units) ** 2))
    dof = N - g
    s2 = max(r / dof, 1e-300)
    loglik = -0.5 * (dof * math.log(2 * math.pi * s2) + float(np.sum(np.log1p(lam * n_i)))
                     + float(np.linalg.slogdet(W)[1]) + dof)
    return loglik, beta, W, r

def profile(theta):
    try:
        return reml(math.exp(theta))[0]
    except (np.linalg.LinAlgError, OverflowError, ValueError):
        return -math.inf

# A grid of theta = ln(lam), extended while the likelihood still rises, then a refinement
# around its best point; lam = 0 (no variance between units) when it does better.
best, theta = -12.0, -12.0
while theta <= 8.0 + 1e-9:
    if profile(theta) > profile(best):
        best = theta
    theta += 0.5
while best >= theta - 0.5 - 1e-9 and theta <= 60.0:
    if profile(theta) > profile(best):
        best = theta
    theta += 0.5
opt = optimize.minimize_scalar(lambda t: -profile(t), bounds=(best - 0.5, best + 0.5),
                               method='bounded', options={'xatol': 1e-10})
loglik_null = reml(0.0)[0]
lam = 0.0 if loglik_null > profile(opt.x) else math.exp(opt.x)
loglik_fit, beta, W, r = reml(lam)
s2 = r / (N - g)
cov = s2 * np.linalg.inv(W)";

/// Exports a nested t test or nested one-way ANOVA to CSV + Python.
pub(crate) fn export_nested(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    need_raw_values(ctx.table())?;
    let (data, names) = nested_csv(ctx)?;
    let rows = ctx.book().rows("Nested results");
    let Some((path, header)) = detect_path(rows) else {
        return Err(PyExportError::Data("No nested results to compare.".into()));
    };
    let g = names.len();
    let (fr, en) = if g == 2 {
        ("Test t niché", "Nested t test")
    } else {
        ("ANOVA à un facteur nichée", "Nested one-way ANOVA")
    };
    let mut s = ctx.script(fr, en);
    s.section("Groupes et unités expérimentales", "Groups and experimental units");
    s.note(
        "Une ligne par réplicat : Group = groupe, Unit = unité expérimentale (une sous-colonne), \
         Value = la valeur mesurée. Les calculs portent sur les valeurs moins la première, ce \
         qui ne change que la constante du modèle et garde tous les chiffres des écarts.",
        "One line per replicate: Group = group, Unit = experimental unit (a subcolumn), Value = \
         the measured value. The computations use the values minus the first one, which changes \
         only the constant of the model and keeps all the digits of the differences.",
    );
    s.code(&format!(
        "group_levels = {}\ngroup_of = raw_cols['Group']\nunit_of = raw_cols['Unit']\n\
         value = col_nums('Value')\nys = value - value[0]\n\
         group_index = np.array([group_levels.index(x) for x in group_of])\n\
         units = list(dict.fromkeys(unit_of))\n\
         unit_index = np.array([units.index(x) for x in unit_of])\n\
         unit_group = np.array([group_index[unit_index == u][0] for u in range(len(units))])\n\
         N, g, n_units = len(ys), len(group_levels), len(units)\n\
         ALTERNATIVE = {}\nCONF = {}",
        pystr_list(&names),
        pystr(ctx.alt()),
        pynum(ctx.conf())
    ));
    match path {
        Path::Mixed => mixed(&mut s, g),
        Path::Pooled => pooled(&mut s, g),
        Path::UnitMeans => unit_means(&mut s, g),
    }
    checks(ctx, &mut s, path, &header);
    Ok(Export { script: s.finish(), data })
}

/// Python function of the ordinary comparison of two or more groups (t test with equal SDs,
/// or one-way ANOVA), filling `results`.
fn ordinary_test(s: &mut PyScript) {
    s.code(
        r"def compare(samples):
    if len(samples) == 2:
        a, b = samples
        tt = stats.ttest_ind(b, a, equal_var=True, alternative=ALTERNATIVE)
        df = len(a) + len(b) - 2
        sp2 = (np.sum((a - np.mean(a)) ** 2) + np.sum((b - np.mean(b)) ** 2)) / df
        se = math.sqrt(sp2 * (1 / len(a) + 1 / len(b)))
        half = stats.t.ppf(0.5 + CONF / 2, df) * se
        results['t'], results['df'], results['p'] = float(tt.statistic), df, float(tt.pvalue)
        results['diff'] = float(np.mean(b) - np.mean(a))
        results['ci_lo'], results['ci_hi'] = results['diff'] - half, results['diff'] + half
    else:
        fit = stats.f_oneway(*samples)
        results['f'], results['p'] = float(fit.statistic), float(fit.pvalue)
        results['dfn'] = len(samples) - 1
        results['dfd'] = sum(len(v) for v in samples) - len(samples)",
    );
}

/// Emits the mixed model (REML) and its Wald test.
fn mixed(s: &mut PyScript, g: usize) {
    s.section("Modèle mixte (REML)", "Mixed model (REML)");
    s.note(
        "Modèle valeur ~ groupe + (1 | unité) : groupes fixes, une constante aléatoire par unité \
         expérimentale, estimé par maximum de vraisemblance restreinte (REML). SciPy n'a pas de \
         modèle mixte : la vraisemblance restreinte est écrite ici, profilée sur le rapport λ = \
         σ²(unités) / σ² et maximisée sur ln λ (comme Variance), λ = 0 quand l'absence de \
         variance entre unités fait mieux (statsmodels MixedLM, ou lme4 dans R, donnent le même \
         ajustement).",
        "Model value ~ group + (1 | unit): fixed groups, a random constant per experimental \
         unit, fitted by restricted maximum likelihood (REML). SciPy has no mixed model: the \
         restricted likelihood is written here, profiled on the ratio λ = σ²(units) / σ² and \
         maximized over ln λ (as Variance does), λ = 0 when no variance between units does \
         better (statsmodels MixedLM, or lme4 in R, give the same fit).",
    );
    s.code("from scipy import optimize");
    s.code(REML_PY);
    s.note(
        "Test de Wald des effets des groupes, avec (nombre d'unités − nombre de groupes) ddl ; \
         la P du test t est toujours bilatérale. Test du rapport de vraisemblance de la \
         variance entre unités : σ² = 0 est au bord de l'espace des paramètres, d'où la moitié \
         de la queue du χ² à 1 ddl.",
        "Wald test of the group effects, with (number of units − number of groups) df; the P \
         value of the t test is always two-tailed. Likelihood ratio test of the variance between \
         units: σ² = 0 lies on the edge of the parameter space, hence half the tail of the \
         chi-square with 1 df.",
    );
    if g == 2 {
        s.code(
            r"df2 = n_units - g
se = math.sqrt(cov[1, 1])
results['t'] = float(beta[1] / se)
results['df'] = df2
results['p'] = float(2 * stats.t.sf(abs(results['t']), df2))
results['diff'] = float(beta[1])
half = stats.t.ppf(0.5 + CONF / 2, df2) * se
results['ci_lo'], results['ci_hi'] = results['diff'] - half, results['diff'] + half",
        );
    } else {
        s.code(
            r"df2 = n_units - g
b = beta[1:]
results['f'] = float(b @ np.linalg.solve(cov[1:, 1:], b)) / (g - 1)
results['dfn'], results['dfd'] = g - 1, df2
results['p'] = float(stats.f.sf(results['f'], g - 1, df2))",
        );
    }
    s.code(
        r"results['var_units'] = lam * s2
results['var_within'] = s2
results['icc'] = results['var_units'] / (results['var_units'] + s2)
results['lrt_chi2'] = max(0.0, 2 * (loglik_fit - loglik_null))
results['lrt_p'] = float(0.5 * stats.chi2.sf(results['lrt_chi2'], 1))
results['n_units'] = n_units
print(results)",
    );
}

/// Emits the ordinary test on the pooled replicates.
fn pooled(s: &mut PyScript, g: usize) {
    s.section("Réplicats réunis", "Pooled replicates");
    s.note(
        "Variance a estimé nulle la variance entre unités et l'option choisie retire alors le \
         terme aléatoire : tous les réplicats sont comparés par un test ordinaire.",
        "Variance estimated a zero variance between units and the option chosen then removes the \
         random term: every replicate is compared by an ordinary test.",
    );
    ordinary_test(s);
    s.code(&format!("compare([ys[group_index == k] for k in range({g})])\nprint(results)"));
}

/// Emits the ordinary test on the unit means and the variance components by the method of
/// moments.
fn unit_means(s: &mut PyScript, g: usize) {
    s.section("Moyennes des unités", "Unit means");
    s.note(
        "Les moyennes des unités expérimentales sont comparées par un test ordinaire. Variance \
         procède ainsi avec l'option NOBOUND (variance non bornée), ou quand le modèle mixte ne \
         peut pas être estimé (aucune variabilité entre réplicats d'une même unité).",
        "The means of the experimental units are compared by an ordinary test. Variance does so \
         with the NOBOUND option (unbounded variance), or when the mixed model cannot be fitted \
         (no variability between the replicates of a unit).",
    );
    ordinary_test(s);
    s.code(&format!(
        "unit_values = [ys[unit_index == u] for u in range(n_units)]\n\
         means = [np.array([np.mean(unit_values[u]) for u in range(n_units) if unit_group[u] == k])\n\
         \x20        for k in range({g})]\n\
         compare(means)"
    ));
    s.note(
        "Composantes de la variance par la méthode des moments (la variance entre unités peut \
         être négative) : variance des réplicats dans leurs unités, et (CM des unités − variance \
         des réplicats) / n̄, avec n̄ = nombre de réplicats / nombre d'unités.",
        "Variance components by the method of moments (the variance between units may be \
         negative): variance of the replicates within their units, and (MS of the units − \
         variance of the replicates) / n̄, with n̄ = number of replicates / number of units.",
    );
    s.code(
        r"within_ss = sum(float(np.sum((v - np.mean(v)) ** 2)) for v in unit_values)
within_df = sum(len(v) - 1 for v in unit_values)
results['var_within'] = within_ss / within_df if within_df > 0 else float('nan')
n_bar = N / n_units
df_units = sum(len(m) - 1 for m in means)
ss_units = sum(float(np.sum((m - np.mean(m)) ** 2)) for m in means)
ms_units = n_bar * ss_units / df_units if df_units > 0 else float('nan')
results['var_units'] = (ms_units - results['var_within']) / n_bar
results['n_units'] = n_units
print(results)",
    );
}

/// Compares the results of the path with Variance's.
fn checks(ctx: &Ctx<'_>, s: &mut PyScript, path: Path, header: &str) {
    let sec = ctx.book().section("Nested results", header);
    // The REML optimum is found by two different optimizers: a looser tolerance.
    let tol = if path == Path::Mixed { 1e-5 } else { 1e-6 };
    if find(sec, "t").is_some() {
        s.check_tol("t", "results['t']", num(find(sec, "t"), 0), tol, 1e-9);
        s.check("df", "results['df']", num(find(sec, "df"), 0));
        s.check_tol("P value", "results['p']", num(find(sec, "P value"), 0), tol, 1e-12);
        let diff = find(sec, "Difference between means (B - A)");
        s.check_tol(
            "Difference between means (B - A)",
            "results['diff']",
            num(diff, 0),
            tol,
            1e-12,
        );
        let label = ctx.ci_label();
        let (lo, hi) = interval(find(sec, &label), 0);
        s.check_tol(format!("{label}, lower limit"), "results['ci_lo']", lo, tol, 1e-12);
        s.check_tol(format!("{label}, upper limit"), "results['ci_hi']", hi, tol, 1e-12);
    } else {
        s.check_tol("F", "results['f']", num(find(sec, "F"), 0), tol, 1e-9);
        s.check("DFn", "results['dfn']", num(find(sec, "DFn"), 0));
        s.check("DFd", "results['dfd']", num(find(sec, "DFd"), 0));
        s.check_tol("P value", "results['p']", num(find(sec, "P value"), 0), tol, 1e-12);
    }
    let vc = ctx.book().section_prefix("Nested results", "Variance components");
    if vc.is_empty() {
        return;
    }
    let within = num(find(vc, "Variance within subcolumns (replicates)"), 0);
    let scale = within.map_or(0.0, f64::abs).max(1e-12);
    s.check_tol(
        "Variance between subcolumns (units)",
        "results['var_units']",
        num(find(vc, "Variance between subcolumns (units)"), 0),
        tol,
        1e-6 * scale,
    );
    s.check_tol(
        "Variance within subcolumns (replicates)",
        "results['var_within']",
        within,
        tol,
        0.0,
    );
    if path == Path::Mixed {
        s.check_tol(
            "Intraclass correlation",
            "results['icc']",
            num(find(vc, "Intraclass correlation"), 0),
            tol,
            1e-6,
        );
        s.check_tol(
            "Likelihood ratio chi-square (variance between subcolumns)",
            "results['lrt_chi2']",
            num(find(vc, "Likelihood ratio χ² (variance between subcolumns)"), 0),
            tol,
            1e-5,
        );
        s.check_tol(
            "P value (variance between subcolumns)",
            "results['lrt_p']",
            num(find(vc, "P value (variance between subcolumns)"), 0),
            tol,
            1e-5,
        );
    }
    s.check(
        "Number of experimental units",
        "results['n_units']",
        num(find(vc, "Number of experimental units"), 0),
    );
}
