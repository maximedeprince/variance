//! Contingency tables (Fisher's exact test, chi-square with or without Yates' correction,
//! chi-square test for trend, effect sizes of a 2×2 table) and McNemar's test.

use super::Ctx;
use crate::script::{
    Csv, CsvField, PyScript, find, find_prefix, find_suffix, interval, num, pynum, pystr,
    unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::ResultRow;

/// CSV of a table of counts: the first column names the rows, one column per data set.
pub(super) fn counts_csv(
    ctx: &Ctx<'_>,
    rows: &[String],
    cols: &[String],
    counts: &[Vec<f64>],
) -> String {
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    let mut header = vec![String::new()];
    header.extend(cols.iter().cloned());
    csv.header(&header);
    for (name, row) in rows.iter().zip(counts) {
        let mut fields = vec![CsvField::Text(name)];
        fields.extend(row.iter().map(|&v| CsvField::Num(Some(v))));
        csv.row(&fields);
    }
    csv.finish()
}

/// Python code reading the table of counts.
pub(super) const READ_COUNTS: &str = "row_names = raw_cols[headers[0]]\n\
counts = np.column_stack([col_nums(h) for h in headers[1:]])\nprint(counts)";

/// The Wilson score interval of a proportion (the interval of R's prop.test without
/// continuity correction), as Python function `wilson()`.
const WILSON_PY: &str = r"def wilson(x, n, conf):
    if n == 0:
        return float('nan'), float('nan')
    z = stats.norm.ppf(0.5 + conf / 2)
    p = x / n
    center = (p + z * z / (2 * n)) / (1 + z * z / n)
    half = z / (1 + z * z / n) * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return max(0.0, center - half), min(1.0, center + half)";

/// The exact Clopper-Pearson interval of a proportion (quantiles of the beta distribution),
/// as Python function `clopper_pearson()`.
const CLOPPER_PEARSON_PY: &str = r"def clopper_pearson(x, n, conf):
    if n == 0:
        return float('nan'), float('nan')
    a = 1 - conf
    lower = 0.0 if x <= 0 else float(stats.beta.ppf(a / 2, x, n - x + 1))
    upper = 1.0 if x >= n else float(stats.beta.ppf(1 - a / 2, x + 1, n - x))
    return lower, upper";

/// Exports a contingency table analysis to CSV + Python.
pub(crate) fn export_contingency(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let mut counts: Vec<Vec<f64>> = Vec::new();
    let mut row_names = Vec::new();
    for r in 0..t.n_rows {
        let row: Vec<f64> =
            ctx.input.datasets.iter().map(|&d| t.value(d, 0, r).unwrap_or(f64::NAN)).collect();
        if row.iter().all(|v| v.is_finite()) {
            counts.push(row);
            row_names.push(t.row_label(r));
        }
    }
    if counts.len() < 2 || counts[0].len() < 2 {
        return Err(PyExportError::Data(
            "Enter counts in at least two rows and two columns.".into(),
        ));
    }
    let rows = unique_names(&row_names);
    let titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let cols = unique_names(&titles);
    let data = counts_csv(ctx, &rows, &cols, &counts);
    let is_2x2 = counts.len() == 2 && counts[0].len() == 2;
    let test = match ctx.s("test", "auto") {
        "auto" if is_2x2 => "fisher",
        "auto" => "chi",
        other => other,
    };
    let (fr, en) = match test {
        "fisher" => (
            "Table de contingence - test exact de Fisher",
            "Contingency table - Fisher's exact test",
        ),
        "trend" => (
            "Table de contingence - test du χ² de tendance",
            "Contingency table - chi-square test for trend",
        ),
        "chi_yates" => (
            "Table de contingence - χ² avec la correction de Yates",
            "Contingency table - chi-square with Yates' correction",
        ),
        _ => ("Table de contingence - test du χ²", "Contingency table - chi-square test"),
    };
    let mut s = ctx.script(fr, en);
    s.section("La table des effectifs", "The table of counts");
    s.note(
        "La première colonne du fichier donne le nom des lignes, les autres les effectifs.",
        "The first column of the file gives the names of the rows, the others the counts.",
    );
    s.code(READ_COUNTS);
    let main = ctx.book().rows("Contingency results");
    match test {
        "fisher" if is_2x2 => fisher(ctx, &mut s, main),
        "fisher" => fisher_rc(&mut s, main),
        "trend" => trend(&mut s, main),
        _ => chi_square(ctx, &mut s, main, test == "chi_yates"),
    }
    if is_2x2 {
        effect_sizes(ctx, &mut s);
    }
    Ok(Export { script: s.finish(), data })
}

/// Emits Fisher's exact test of a 2×2 table.
fn fisher(ctx: &Ctx<'_>, s: &mut PyScript, main: &[ResultRow]) {
    s.section("Test exact de Fisher", "Fisher's exact test");
    s.note(
        "P exacte de la loi hypergéométrique de la case (1, 1), marges fixées. Unilatéral \
         « greater » : rapport des cotes > 1, P(X ≥ a). Bilatéral : somme des probabilités \
         des tables au plus aussi probables que la table observée, à une tolérance relative de \
         1e-7 près comme R (scipy.stats.fisher_exact compare à 1e-14 près et peut s'en écarter \
         sur les grandes tables).",
        "Exact P value of the hypergeometric distribution of cell (1, 1), margins fixed. \
         One-tailed \"greater\": odds ratio > 1, P(X ≥ a). Two-tailed: sum of the probabilities \
         of the tables at most as likely as the observed one, within a relative tolerance of \
         1e-7 as R (scipy.stats.fisher_exact compares within 1e-14 and may differ on large \
         tables).",
    );
    s.code(&format!(
        r"ALTERNATIVE = {}
a, b, c, d = (int(v) for v in counts.ravel())
n, row1, col1 = a + b + c + d, a + b, a + c
k = np.arange(max(0, col1 - (c + d)), min(row1, col1) + 1)
probs = stats.hypergeom.pmf(k, n, col1, row1)
if k.size == 1:
    p = 1.0  # Fixed margins allow only the observed table (also when n = 0).
elif ALTERNATIVE == 'greater':
    p = probs[k >= a].sum()
elif ALTERNATIVE == 'less':
    p = probs[k <= a].sum()
else:
    p = probs[probs <= stats.hypergeom.pmf(a, n, col1, row1) * (1 + 1e-7)].sum()
results['p'] = min(1.0, float(p))
print(stats.fisher_exact([[a, b], [c, d]], alternative=ALTERNATIVE))",
        pystr(ctx.alt())
    ));
    s.check("P value", "results['p']", num(find(main, "P value"), 0));
}

/// Emits Fisher's exact test for a general R×C table (exact Freeman-Halton enumeration when
/// Variance computed the exact P value, or draws from `SciPy`'s `random_table` distribution
/// when Variance fell back
/// to fixed-seed Monte Carlo simulation).
fn fisher_rc(s: &mut PyScript, main: &[ResultRow]) {
    let is_mc = find(main, "Simulated tables").is_some();
    s.section("Test exact de Fisher (R×C)", "Fisher's exact test (R×C)");
    if is_mc {
        s.note(
            "Table trop grande pour une énumération exacte : Variance estime la P bilatérale par \
             simulation de Monte-Carlo (algorithme de Patefield, 20 000 tables, graine fixe). \
             scipy.stats.random_table utilise son propre tirage (50 000 \
             tables), les deux valeurs concordent à l'erreur d'échantillonnage près.",
            "Table too large for exact enumeration: Variance estimates the two-sided P value by \
             Monte Carlo simulation (Patefield's algorithm, 20,000 tables, fixed seed). \
             scipy.stats.random_table uses its own random draws (50,000 \
             tables), so the two values agree within Monte Carlo sampling error.",
        );
        s.code(
            r"used = counts[counts.sum(axis=1) > 0][:, counts.sum(axis=0) > 0].astype(int)
batch = max(1, min(1024, 1_000_000 // used.size))
rng = np.random.default_rng(20260400)
distribution = stats.random_table(used.sum(axis=1), used.sum(axis=0))
limit = distribution.logpmf(used) + math.log1p(1e-7)
extreme = 0
draws = 50000
for start in range(0, draws, batch):
    tables = distribution.rvs(size=min(batch, draws - start), random_state=rng)
    extreme += np.count_nonzero(distribution.logpmf(tables) <= limit)
results['p'] = (extreme + 1) / (draws + 1)
print(results['p'])",
        );
        s.check_tol("P value", "results['p']", num(find(main, "P value"), 0), 0.0, 0.03);
    } else {
        s.note(
            "Test exact de Fisher-Freeman-Halton sur une table R×C (toujours bilatéral) : somme \
             des probabilités des tables à marges fixées au plus aussi probables que la table \
             observée, à une tolérance relative de 1e-7 près comme R.",
            "Exact Fisher-Freeman-Halton test on an R×C table (always two-sided): sum of the \
             probabilities of all tables with the same margins at most as likely as the observed \
             one, within a relative tolerance of 1e-7 as R.",
        );
        s.code(
            r#"used = counts[counts.sum(axis=1) > 0][:, counts.sum(axis=0) > 0].astype(int)
if used.shape[0] < 2 or used.shape[1] < 2:
    results['p'] = 1.0
else:
    if used.shape[0] > used.shape[1]:
        used = used.T
    row_tot = np.sort(used.sum(axis=1)).tolist()
    col_tot = np.sort(used.sum(axis=0)).tolist()
    n_tot = int(sum(row_tot))
    from functools import lru_cache
    @lru_cache(maxsize=100_000)
    def log_factorial(value):
        return math.lgamma(value + 1)
    log_const = sum(log_factorial(v) for v in row_tot) + sum(log_factorial(v) for v in col_tot) - log_factorial(n_tot)
    threshold = log_const - sum(log_factorial(int(v)) for v in used.ravel()) + math.log(1.0 + 1e-7)
    r, c = len(row_tot), len(col_tot)
    row_suf = [0] * (r + 1)
    row_lf_suf = [0.0] * (r + 1)
    row_xlnx_suf = [0.0] * (r + 1)
    xlnx = lambda v: 0.0 if v <= 1 else v * math.log(v)
    for idx in range(r - 1, -1, -1):
        rv = row_tot[idx]
        row_suf[idx] = row_suf[idx + 1] + rv
        row_lf_suf[idx] = row_lf_suf[idx + 1] + log_factorial(rv)
        row_xlnx_suf[idx] = row_xlnx_suf[idx + 1] + xlnx(rv)
    rem_c = list(col_tot)
    p_sum = [0.0]
    def visit(i, j, rem_r, lf_acc):
        if i == r - 1:
            lp = log_const - (lf_acc + sum(log_factorial(v) for v in rem_c))
            if lp <= threshold:
                p_sum[0] += math.exp(lp)
            return
        if j == 0 and i > 0:
            rem_tot = row_suf[i]
            lf_lb = row_xlnx_suf[i] + sum(xlnx(v) for v in rem_c) - xlnx(rem_tot) - rem_tot
            if log_const - (lf_acc + lf_lb) <= threshold:
                block_lp = log_const - lf_acc - row_lf_suf[i] - sum(log_factorial(v) for v in rem_c) + log_factorial(rem_tot)
                p_sum[0] += math.exp(block_lp)
                return
        if j == c - 1:
            if rem_r <= rem_c[j]:
                rem_c[j] -= rem_r
                visit(i + 1, 0, row_tot[i + 1], lf_acc + log_factorial(rem_r))
                rem_c[j] += rem_r
            return
        other_cols = sum(rem_c[j + 1:])
        lo = max(0, rem_r - other_cols, rem_c[j] - row_suf[i + 1])
        hi = min(rem_r, rem_c[j])
        for x in range(lo, hi + 1):
            rem_c[j] -= x
            visit(i, j + 1, rem_r - x, lf_acc + log_factorial(x))
            rem_c[j] += x
    visit(0, 0, row_tot[0], 0.0)
    results['p'] = min(1.0, p_sum[0])
print(f"Exact R x C Fisher P = {results['p']:.12g}")"#,
        );
        s.check("P value", "results['p']", num(find(main, "P value"), 0));
    }
}

/// Emits the chi-square test for trend.
fn trend(s: &mut PyScript, main: &[ResultRow]) {
    s.section("Test du χ² de tendance", "Chi-square test for trend");
    s.note(
        "Les lignes sont ordonnées (scores 1, 2, 3…) et la première colonne compte les \
         événements : test de Cochran-Armitage d'une évolution linéaire de leur proportion, \
         χ² = [Σ si (xi − ni p)]² / (p (1 − p) [Σ ni si² − (Σ ni si)² / N]) à 1 ddl (le \
         prop.trend.test de R).",
        "The rows are ordered (scores 1, 2, 3…) and the first column counts the events: \
         Cochran-Armitage test of a linear change of their proportion, χ² = [Σ si (xi − ni p)]² \
         / (p (1 − p) [Σ ni si² − (Σ ni si)² / N]) with 1 df (R's prop.trend.test).",
    );
    s.code(
        r"x = counts[:, 0]
n_i = counts.sum(axis=1)
score = np.arange(1, len(x) + 1, dtype=float)
p_bar = x.sum() / n_i.sum()
num_t = np.sum(score * (x - n_i * p_bar))
var_t = p_bar * (1 - p_bar) * (np.sum(n_i * score ** 2) - np.sum(n_i * score) ** 2 / n_i.sum())
results['chi2'] = float(num_t ** 2 / var_t)
results['p'] = float(stats.chi2.sf(results['chi2'], 1))",
    );
    s.check("Chi-square", "results['chi2']", num(find(main, "Chi-square"), 0));
    s.check("P value", "results['p']", num(find(main, "P value"), 0));
}

/// Emits the chi-square test (with Yates' correction when asked) and the expected counts.
fn chi_square(ctx: &Ctx<'_>, s: &mut PyScript, main: &[ResultRow], yates: bool) {
    s.section("Test du χ²", "Chi-square test");
    s.note(
        "Les lignes et les colonnes de total nul n'apportent aucune information : le test \
         porte sur les autres (comme le précise le guide). scipy.stats.chi2_contingency \
         n'applique la correction de Yates qu'à une table à 1 ddl (2×2). Effectifs attendus = \
         total de la ligne × total de la colonne / total général.",
        "Rows and columns with a zero total carry no information: the test is computed on the \
         others (as the guide says). scipy.stats.chi2_contingency applies Yates' correction only \
         to a table with 1 df (2×2). Expected counts = row total × column total / grand total.",
    );
    s.code(&format!(
        r"used = counts[counts.sum(axis=1) > 0][:, counts.sum(axis=0) > 0]
test = stats.chi2_contingency(used, correction={})
print(test)
results['chi2'], results['p'], results['df'] = float(test[0]), float(test[1]), int(test[2])
expected = np.outer(counts.sum(axis=1), counts.sum(axis=0)) / counts.sum()
print(expected)",
        if yates { "True" } else { "False" }
    ));
    // A statistic of exactly 0 (Yates' correction) against rounding noise.
    s.check_tol("Chi-square", "results['chi2']", num(find(main, "Chi-square"), 0), 1e-6, 1e-10);
    s.check("df", "results['df']", num(find(main, "df"), 0));
    s.check("P value", "results['p']", num(find(main, "P value"), 0));
    for (i, row) in ctx.book().rows("Expected counts").iter().enumerate() {
        for j in 0..row.cells.len() {
            s.check(
                format!("Expected count ({}, {})", row.label, j + 1),
                format!("expected[{i}, {j}]"),
                num(Some(row), j),
            );
        }
    }
}

/// Emits the effect sizes of a 2×2 table: relative risk, odds ratio, or diagnostic measures.
fn effect_sizes(ctx: &Ctx<'_>, s: &mut PyScript) {
    let eff = ctx.book().rows("Effect size");
    if eff.is_empty() {
        return;
    }
    s.section("Taille de l'effet (table 2×2)", "Effect size (2×2 table)");
    s.note(
        "Cases de la table : a = ligne 1, colonne 1 ; b = ligne 1, colonne 2 ; c = ligne 2, \
         colonne 1 ; d = ligne 2, colonne 2.",
        "Cells of the table: a = row 1, column 1; b = row 1, column 2; c = row 2, column 1; \
         d = row 2, column 2.",
    );
    s.note(
        "Comme dans Variance, une division par zéro donne ∞ ou NaN (nombres de NumPy) au lieu \
         d'arrêter le script.",
        "As in Variance, a division by zero gives ∞ or NaN (NumPy numbers) instead of stopping \
         the script.",
    );
    s.code(&format!(
        "np.seterr(divide='ignore', invalid='ignore')\n\
         a, b, c, d = (np.float64(v) for v in counts.ravel())\n\
         CONF = {}\nz = stats.norm.ppf(0.5 + CONF / 2)",
        pynum(ctx.conf())
    ));
    match ctx.s("effect", "rr") {
        "or" => {
            odds_ratio(s);
            s.code(
                "results['or_inv'] = 1 / results['or']\n\
                 results['or_inv_ci_lo'] = 1 / results['or_ci_hi']\n\
                 results['or_inv_ci_hi'] = 1 / results['or_ci_lo']",
            );
            effect_check(s, eff, "Odds ratio", "or", true);
            effect_check(s, eff, "1 / odds ratio", "or_inv", true);
        }
        "diag" => diagnostic(ctx, s, eff),
        _ => relative_risk(s, eff),
    }
}

/// Emits the odds ratio and its Woolf interval.
fn odds_ratio(s: &mut PyScript) {
    s.note(
        "Rapport des cotes (a·d)/(b·c), intervalle de Woolf sur son logarithme ; si une case est \
         nulle, 0,5 est ajouté à chaque case (correction de Haldane) pour le rapport et son \
         intervalle, sauf le rapport affiché qui reste (a·d)/(b·c).",
        "Odds ratio (a·d)/(b·c), Woolf interval on its logarithm; when a cell is zero, 0.5 is \
         added to every cell (Haldane's correction) for the ratio and its interval, except the \
         ratio shown which stays (a·d)/(b·c).",
    );
    s.code(
        r"cells = np.array([a, b, c, d])
if np.any(cells == 0):
    cells = cells + 0.5
log_or = math.log(cells[0] * cells[3] / (cells[1] * cells[2]))
se_log_or = math.sqrt(np.sum(1 / cells))
results['or'] = a * d / (b * c)
results['or_ci_lo'] = math.exp(log_or - z * se_log_or)
results['or_ci_hi'] = math.exp(log_or + z * se_log_or)",
    );
}

/// Emits the relative risk, the attributable risk (Newcombe interval), the number needed to
/// treat and the odds ratio.
fn relative_risk(s: &mut PyScript, eff: &[ResultRow]) {
    s.note(
        "Risque relatif (a/(a + b)) / (c/(c + d)), intervalle sur son logarithme (non calculable \
         sans événement dans une ligne) ; différence des proportions avec l'intervalle hybride \
         de Newcombe, formé des intervalles de Wilson de chaque proportion ; nombre de sujets à \
         traiter = 1 / |différence|.",
        "Relative risk (a/(a + b)) / (c/(c + d)), interval on its logarithm (not computable \
         without event in a row); difference of the proportions with Newcombe's hybrid interval, \
         made of the Wilson intervals of each proportion; number needed to treat = 1 / \
         |difference|.",
    );
    s.code(WILSON_PY);
    s.code(
        r"p1, p2 = a / (a + b), c / (c + d)
results['rr'] = p1 / p2
if a > 0 and c > 0:
    se_log_rr = math.sqrt(1 / a - 1 / (a + b) + 1 / c - 1 / (c + d))
    results['rr_ci_lo'] = math.exp(math.log(results['rr']) - z * se_log_rr)
    results['rr_ci_hi'] = math.exp(math.log(results['rr']) + z * se_log_rr)
else:
    results['rr_ci_lo'] = results['rr_ci_hi'] = float('nan')
results['rr_inv'] = 1 / results['rr']
results['rr_inv_ci_lo'] = 1 / results['rr_ci_hi']
results['rr_inv_ci_hi'] = 1 / results['rr_ci_lo']
w1, w2 = wilson(a, a + b, CONF), wilson(c, c + d, CONF)
results['rd'] = p1 - p2
results['rd_ci_lo'] = results['rd'] - math.sqrt((p1 - w1[0]) ** 2 + (w2[1] - p2) ** 2)
results['rd_ci_hi'] = results['rd'] + math.sqrt((w1[1] - p1) ** 2 + (p2 - w2[0]) ** 2)
results['nnt'] = 1 / abs(results['rd'])",
    );
    odds_ratio(s);
    effect_check(s, eff, "Relative risk", "rr", true);
    effect_check(s, eff, "1 / relative risk", "rr_inv", true);
    effect_check(s, eff, "Attributable risk (difference)", "rd", true);
    effect_check(s, eff, "Number needed to treat (or harm)", "nnt", false);
    effect_check(s, eff, "Odds ratio", "or", true);
}

/// Emits the measures of a diagnostic test (sensitivity, specificity, predictive values,
/// likelihood ratio).
fn diagnostic(ctx: &Ctx<'_>, s: &mut PyScript, eff: &[ResultRow]) {
    let (fr, en, code, function) = match ctx.s("ci_method", "wilson") {
        "exact" => (
            "intervalles exacts de Clopper-Pearson",
            "exact Clopper-Pearson intervals",
            CLOPPER_PEARSON_PY,
            "clopper_pearson",
        ),
        "wald" => (
            "intervalles de Wald, p ± z·√(p(1 − p)/n), ramenés dans [0 ; 1]",
            "Wald intervals, p ± z·√(p(1 − p)/n), brought back into [0; 1]",
            r"def wald(x, n, conf):
    if n == 0:
        return float('nan'), float('nan')
    p = x / n
    half = stats.norm.ppf(0.5 + conf / 2) * math.sqrt(p * (1 - p) / n)
    return max(0.0, p - half), min(1.0, p + half)",
            "wald",
        ),
        _ => ("intervalles de Wilson (score)", "Wilson (score) intervals", WILSON_PY, "wilson"),
    };
    s.note(
        &format!(
            "Sensibilité a/(a + c), spécificité d/(b + d), valeurs prédictives positive a/(a + b) \
             et négative d/(c + d), avec des {fr} ; rapport de vraisemblance = sensibilité / \
             (1 − spécificité)."
        ),
        &format!(
            "Sensitivity a/(a + c), specificity d/(b + d), positive a/(a + b) and negative \
             d/(c + d) predictive values, with {en}; likelihood ratio = sensitivity / (1 − \
             specificity)."
        ),
    );
    s.code(code);
    s.code(&format!(
        r"for key, x, n in (('sens', a, a + c), ('spec', d, b + d), ('ppv', a, a + b),
                  ('npv', d, c + d)):
    results[key] = x / n if n > 0 else float('nan')
    results[key + '_ci_lo'], results[key + '_ci_hi'] = {function}(x, n, CONF)
results['lr'] = results['sens'] / (1 - results['spec'])"
    ));
    effect_check(s, eff, "Sensitivity", "sens", true);
    effect_check(s, eff, "Specificity", "spec", true);
    effect_check(s, eff, "Positive predictive value", "ppv", true);
    effect_check(s, eff, "Negative predictive value", "npv", true);
    effect_check(s, eff, "Likelihood ratio", "lr", false);
}

/// Checks one effect size and, when asked, the limits of its interval (second column).
fn effect_check(s: &mut PyScript, eff: &[ResultRow], label: &str, key: &str, with_ci: bool) {
    let row = find(eff, label);
    s.check(label, format!("results['{key}']"), num(row, 0));
    if with_ci {
        let (lo, hi) = interval(row, 1);
        s.check(format!("{label}, CI lower limit"), format!("results['{key}_ci_lo']"), lo);
        s.check(format!("{label}, CI upper limit"), format!("results['{key}_ci_hi']"), hi);
    }
}

/// Exports McNemar's test of a paired 2×2 table to CSV + Python.
pub(crate) fn export_mcnemar(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    // As Variance: the first two data sets, and their first two rows with both counts.
    let cols: Vec<usize> = ctx.input.datasets.iter().copied().take(2).collect();
    let rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| cols.iter().all(|&d| t.value(d, 0, r).is_some()))
        .take(2)
        .collect();
    if cols.len() < 2 || rows.len() < 2 {
        return Err(PyExportError::Data("McNemar's test requires a 2 × 2 table of pairs.".into()));
    }
    let counts: Vec<Vec<f64>> = rows
        .iter()
        .map(|&r| cols.iter().map(|&d| t.value(d, 0, r).unwrap_or(0.0)).collect())
        .collect();
    let row_names = unique_names(&rows.iter().map(|&r| t.row_label(r)).collect::<Vec<_>>());
    let col_names =
        unique_names(&cols.iter().map(|&d| t.datasets[d].title.clone()).collect::<Vec<_>>());
    let data = counts_csv(ctx, &row_names, &col_names, &counts);
    let corr = if ctx.b("continuity", true) { 1.0 } else { 0.0 };
    let mut s = ctx.script("Test de McNemar", "McNemar's test");
    s.section("La table des paires", "The table of pairs");
    s.note(
        "Lignes = première condition (+, −), colonnes = seconde condition (+, −) ; seules les \
         paires discordantes b (+ puis −) et c (− puis +) renseignent sur la différence.",
        "Rows = first condition (+, −), columns = second condition (+, −); only the discordant \
         pairs b (+ then −) and c (− then +) tell about the difference.",
    );
    s.code(READ_COUNTS);
    s.section("Test de McNemar", "McNemar's test");
    s.note(
        "Test binomial exact sur les paires discordantes (scipy.stats.binomtest), χ² de McNemar \
         (|b − c| − correction)² / (b + c) à 1 ddl, rapport de cotes b/c avec l'intervalle \
         exact tiré de celui de Clopper-Pearson de b/(b + c), et différence des proportions \
         marginales avec l'intervalle de Wald.",
        "Exact binomial test on the discordant pairs (scipy.stats.binomtest), McNemar's \
         chi-square (|b − c| − correction)² / (b + c) with 1 df, odds ratio b/c with the exact \
         interval derived from the Clopper-Pearson interval of b/(b + c), and difference of the \
         marginal proportions with the Wald interval.",
    );
    s.code(CLOPPER_PEARSON_PY);
    s.code(&format!(
        r"np.seterr(divide='ignore', invalid='ignore')
CONF = {conf}
CORRECTION = {corr}
a, b, c, d = (int(v) for v in counts.ravel())
n, disc = a + b + c + d, b + c
results['b'], results['c'], results['n'] = b, c, n
results['p_exact'] = float(stats.binomtest(b, disc, 0.5).pvalue) if disc > 0 else 1.0
results['chi2'] = max(0.0, abs(b - c) - CORRECTION) ** 2 / disc if disc > 0 else float('nan')
results['p_chi'] = float(stats.chi2.sf(results['chi2'], 1)) if disc > 0 else float('nan')
if disc > 0:
    results['or'] = b / c if c > 0 else float('inf')
    odds = lambda q: q / (1 - q) if q < 1 else float('inf')
    lo, hi = clopper_pearson(b, disc, CONF)
    results['or_ci_lo'], results['or_ci_hi'] = odds(lo), odds(hi)
nf = np.float64(n)
results['p1'], results['p2'], results['diff'] = (a + b) / nf, (a + c) / nf, (b - c) / nf
se_diff = np.sqrt(max(0.0, disc - (b - c) ** 2 / nf)) / nf
z = stats.norm.ppf(0.5 + CONF / 2)
results['diff_ci_lo'] = results['diff'] - z * se_diff
results['diff_ci_hi'] = results['diff'] + z * se_diff
print(results)",
        conf = pynum(ctx.conf()),
        corr = pynum(corr)
    ));
    let tab = ctx.book().rows("McNemar's test");
    s.check("Discordant pairs (b)", "results['b']", num(find_suffix(tab, "(b)"), 0));
    s.check("Discordant pairs (c)", "results['c']", num(find_suffix(tab, "(c)"), 0));
    s.check(
        "Exact P value (binomial, two-tailed)",
        "results['p_exact']",
        num(find(tab, "Exact P value (binomial, two-tailed)"), 0),
    );
    s.check("Chi-square", "results['chi2']", num(find_prefix(tab, "Chi-square, df = 1"), 0));
    s.check("P value (chi-square)", "results['p_chi']", num(find(tab, "P value (chi-square)"), 0));
    s.check("Odds ratio (b / c)", "results['or']", num(find(tab, "Odds ratio (b / c)"), 0));
    let (lo, hi) = interval(find_suffix(tab, "of the odds ratio (exact)"), 0);
    s.check("Odds ratio, CI lower limit", "results['or_ci_lo']", lo);
    s.check("Odds ratio, CI upper limit", "results['or_ci_hi']", hi);
    s.check(
        "Proportion in the first condition (row 1)",
        "results['p1']",
        num(find_suffix(tab, "in the first condition (row 1)"), 0),
    );
    s.check(
        "Proportion in the second condition (column 1)",
        "results['p2']",
        num(find_suffix(tab, "in the second condition (column 1)"), 0),
    );
    s.check(
        "Difference (first − second)",
        "results['diff']",
        num(find(tab, "Difference (first − second)"), 0),
    );
    let (lo, hi) = interval(find_suffix(tab, "of the difference (Wald)"), 0);
    s.check("Difference, CI lower limit", "results['diff_ci_lo']", lo);
    s.check("Difference, CI upper limit", "results['diff_ci_hi']", hi);
    s.check("Number of pairs", "results['n']", num(find(tab, "Number of pairs"), 0));
    Ok(Export { script: s.finish(), data })
}
