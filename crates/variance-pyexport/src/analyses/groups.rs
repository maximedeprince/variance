//! Two-group comparisons (unpaired, Welch and paired t tests, t tests on logarithms,
//! Mann-Whitney, Wilcoxon and Kolmogorov-Smirnov tests), one-sample tests and row-by-row
//! multiple t tests.

use super::{
    Ctx, close_values, column_values, log10_rel_function, need_raw_values, p_adjust_function,
    row_values, trim_rows, wide_columns_csv,
};
use crate::script::{
    Csv, CsvField, PyScript, fill, find, find_prefix, find_suffix, interval, num, pybool, pynum,
    pystr, pystr_list, text, text_num, unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{ResultRow, ResultValue, RowStyle};

/// Python function of the Wilcoxon signed rank test, as Variance documents it.
pub(super) fn signed_rank_function(s: &mut PyScript) {
    s.note(
        "Test des rangs signés de Wilcoxon sur x − mu, tel que Variance le documente : avec la \
         méthode de Wilcoxon (pratt = False), les différences nulles sont écartées avant le \
         classement ; avec celle de Pratt, elles sont classées mais ne comptent dans aucune des \
         deux sommes. La P est exacte sans ex aequo ni zéro jusqu'à 50 différences (loi exacte \
         de la somme des rangs positifs) ; sinon c'est l'approximation normale corrigée des ex \
         aequo, sans correction de continuité. scipy.stats.wilcoxon traite les zéros et les \
         ex aequo autrement selon sa version : le calcul est donc écrit ici. L'estimation de \
         Hodges-Lehmann est la médiane des moyennes de Walsh ; son intervalle est formé de deux \
         de ces moyennes, de rangs k + 1 et m − k, avec k tiré de l'approximation normale.",
        "Wilcoxon signed rank test of x − mu, as Variance documents it: with Wilcoxon's method \
         (pratt = False), the zero differences are discarded before ranking; with Pratt's, they \
         are ranked but count in neither sum. The P value is exact without ties or zeros up to \
         50 differences (exact distribution of the sum of positive ranks); otherwise it is the \
         normal approximation corrected for ties, without continuity correction. \
         scipy.stats.wilcoxon handles zeros and ties differently depending on its version, so \
         the computation is written out here. The Hodges-Lehmann estimate is the median of the \
         Walsh averages; its interval is made of two of these averages, of ranks k + 1 and \
         m − k, with k from the normal approximation.",
    );
    s.code(
        r"def signed_rank(x, mu, pratt, alternative, conf):
    d = np.asarray(x, dtype=float) - mu
    used = d if pratt else d[d != 0]
    if len(used) == 0:
        raise ValueError('all differences are zero')
    r = stats.rankdata(np.abs(used))
    w_pos = float(np.sum(r[used > 0]))
    w_neg = float(np.sum(r[used < 0]))
    n = len(used)
    n0 = int(np.sum(used == 0))
    exact = len(np.unique(np.abs(used))) == n and n0 == 0 and n <= 50
    if exact:
        # Number of subsets of the ranks 1..n giving each sum of positive ranks.
        counts = np.zeros(n * (n + 1) // 2 + 1)
        counts[0] = 1.0
        for k in range(1, n + 1):
            counts[k:] = counts[k:] + counts[:-k]
        prob = counts / 2.0 ** n
        lower = np.cumsum(prob)              # P(W+ <= w)
        upper = np.cumsum(prob[::-1])[::-1]  # P(W+ >= w)
        w = int(round(w_pos))
        if alternative == 'greater':
            p = upper[w]
        elif alternative == 'less':
            p = lower[w]
        else:
            p = min(1.0, 2.0 * (upper[w] if w_pos > n * (n + 1) / 4 else lower[w]))
    else:
        _, ties = np.unique(np.abs(used), return_counts=True)
        mean_w = (n * (n + 1) - n0 * (n0 + 1)) / 4
        var_w = ((n * (n + 1) * (2 * n + 1) - n0 * (n0 + 1) * (2 * n0 + 1)) / 24
                 - np.sum(ties ** 3 - ties) / 48)
        z = (w_pos - mean_w) / math.sqrt(var_w)
        if alternative == 'greater':
            p = stats.norm.sf(z)
        elif alternative == 'less':
            p = stats.norm.cdf(z)
        else:
            p = min(1.0, 2.0 * stats.norm.sf(abs(z)))
    nd = len(d)
    i, j = np.triu_indices(nd)
    walsh = np.sort((d[i] + d[j]) / 2)
    m = len(walsh)
    k = math.floor(nd * (nd + 1) / 4
                   - stats.norm.ppf(0.5 + conf / 2) * math.sqrt(nd * (nd + 1) * (2 * nd + 1) / 24))
    k = min(max(k, 0), m - 1)
    return dict(p=float(p), exact=float(exact), w_pos=w_pos, w_neg=w_neg, w=w_pos - w_neg,
                median=float(np.median(d)), hl=float(np.median(walsh)) + mu,
                hl_lo=float(walsh[k]) + mu, hl_hi=float(walsh[m - k - 1]) + mu)
",
    );
}

/// Python function returning the P value of a t statistic for an alternative hypothesis.
fn t_p_function(s: &mut PyScript) {
    s.code(
        r"def t_p(t, df, alternative):
    if alternative == 'greater':
        return float(stats.t.sf(t, df))
    if alternative == 'less':
        return float(stats.t.cdf(t, df))
    return float(2 * stats.t.sf(abs(t), df))
",
    );
}

/// Title of a two-group comparison (French, English).
fn ttest_title(paired: bool, dist: &str, ks: bool, welch: bool) -> (&'static str, &'static str) {
    match (dist, paired) {
        ("nonparametric", true) => (
            "Comparaison de deux groupes - test de Wilcoxon (données appariées)",
            "Two-group comparison - Wilcoxon signed-rank test (paired)",
        ),
        ("nonparametric", false) if ks => (
            "Comparaison de deux groupes - test de Kolmogorov-Smirnov",
            "Two-group comparison - Kolmogorov-Smirnov test",
        ),
        ("nonparametric", false) => (
            "Comparaison de deux groupes - test de Mann-Whitney",
            "Two-group comparison - Mann-Whitney test",
        ),
        ("lognormal", true) => (
            "Comparaison de deux groupes - test t apparié sur les rapports",
            "Two-group comparison - ratio paired t test",
        ),
        (_, true) => {
            ("Comparaison de deux groupes - test t apparié", "Two-group comparison - paired t test")
        }
        ("lognormal", false) if welch => (
            "Comparaison de deux groupes - test t de Welch sur les logarithmes",
            "Two-group comparison - Welch's t test on logarithms",
        ),
        ("lognormal", false) => (
            "Comparaison de deux groupes - test t sur les logarithmes",
            "Two-group comparison - t test on logarithms",
        ),
        (_, false) if welch => (
            "Comparaison de deux groupes - test t de Welch",
            "Two-group comparison - Welch's t test",
        ),
        _ => (
            "Comparaison de deux groupes - test t non apparié",
            "Two-group comparison - unpaired t test",
        ),
    }
}

/// Exports a two-group comparison (`ttest`) to CSV + Python.
pub(crate) fn export_ttest(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data("This analysis needs two data sets with values.".into()));
    }
    need_raw_values(t)?;
    let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &analysed);
    let paired = ctx.s("design", "unpaired") == "paired";
    let dist = ctx.s("distribution", "normal");
    let ks = ctx.s("nonparam", "mann_whitney") == "ks";
    let welch = ctx.s("variances", "equal") == "welch";
    let names = unique_names(&[t.datasets[ia].title.clone(), t.datasets[ib].title.clone()]);
    let mut cols = if paired {
        vec![row_values(t, ia), row_values(t, ib)]
    } else {
        vec![column_values(t, ia), column_values(t, ib)]
    };
    trim_rows(&mut cols);
    let rel_logs = dist == "lognormal" && close_values(cols.iter().flatten().flatten());
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let (title_fr, title_en) = ttest_title(paired, dist, ks, welch);
    let mut s = ctx.script(title_fr, title_en);
    let (ta, tb) = (&t.datasets[ia].title, &t.datasets[ib].title);
    s.section("Les deux groupes comparés", "The two groups compared");
    s.note(
        &format!(
            "Colonne A : « {ta} » ; colonne B : « {tb} ». Variance calcule les différences \
             B − A : B est donc donnée en premier aux fonctions de SciPy."
        ),
        &format!(
            "Column A: \"{ta}\"; column B: \"{tb}\". Variance computes the differences B − A, \
             so B comes first in SciPy's functions."
        ),
    );
    s.code(&format!(
        "a = col_nums({})\nb = col_nums({})\nresults['n_a'] = int(np.sum(np.isfinite(a)))\n\
         results['n_b'] = int(np.sum(np.isfinite(b)))",
        pystr(&names[0]),
        pystr(&names[1])
    ));
    if paired {
        s.note(
            "Plan apparié : seules les lignes où A et B ont toutes deux une valeur forment des \
             paires.",
            "Paired design: only the rows where both A and B have a value form pairs.",
        );
        s.code("keep = np.isfinite(a) & np.isfinite(b)\na, b = a[keep], b[keep]");
    } else {
        s.note("Les valeurs manquantes sont retirées.", "Missing values are removed.");
        s.code("a = a[np.isfinite(a)]\nb = b[np.isfinite(b)]");
    }
    s.code(&format!("ALTERNATIVE = {}\nCONF = {}", pystr(ctx.alt()), pynum(ctx.conf())));
    let rows = ctx.book().rows("Results");
    match (dist, paired) {
        ("nonparametric", true) => wilcoxon_paired(ctx, &mut s, rows),
        ("nonparametric", false) if ks => kolmogorov_smirnov(&mut s, rows),
        ("nonparametric", false) => mann_whitney(ctx, &mut s, rows),
        (_, true) => paired_t(ctx, &mut s, rows, dist == "lognormal", rel_logs),
        _ => unpaired_t(ctx, &mut s, rows, welch, dist == "lognormal", rel_logs),
    }
    let sizes = ctx.book().section("Results", "Sample sizes");
    s.check(
        format!("Sample size, column A ({ta})"),
        "results['n_a']",
        num(find_prefix(sizes, "Sample size, column A"), 0),
    );
    s.check(
        format!("Sample size, column B ({tb})"),
        "results['n_b']",
        num(find_prefix(sizes, "Sample size, column B"), 0),
    );
    Ok(Export { script: s.finish(), data })
}

/// Logarithms of the two groups (relative to the first value of A for close values).
fn log_code(s: &mut PyScript, rel_logs: bool) {
    if rel_logs {
        log10_rel_function(s);
        s.code("la = log10_rel(a, a[0])\nlb = log10_rel(b, a[0])");
    } else {
        s.code("la = np.log10(a)\nlb = np.log10(b)");
    }
}

/// Python computation template for unpaired Student or Welch t tests.
const UNPAIRED_T_PY: &str = r"test = stats.ttest_ind(@x@, @y@, equal_var=@eq@, alternative=ALTERNATIVE)
print(test)
na, nb = len(@y@), len(@x@)
va, vb = np.var(@y@, ddof=1), np.var(@x@, ddof=1)
diff = np.mean(@x@) - np.mean(@y@)
if @eq@:
    df = na + nb - 2
    se = math.sqrt(((na - 1) * va + (nb - 1) * vb) / df * (1 / na + 1 / nb))
else:
    se = math.sqrt(va / na + vb / nb)
    df = (va / na + vb / nb) ** 2 / ((va / na) ** 2 / (na - 1) + (vb / nb) ** 2 / (nb - 1))
tq = stats.t.ppf(0.5 + CONF / 2, df)
results['p'] = float(test.pvalue)
results['t'] = float(test.statistic)
results['df'] = float(df)
results['mean_a'] = float(np.mean(a))
results['mean_b'] = float(np.mean(b))
results['r2'] = results['t'] ** 2 / (results['t'] ** 2 + df)
est = diff";

/// Emits an unpaired (Student or Welch, linear or lognormal) t test and its checks.
fn unpaired_t(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    rows: &[ResultRow],
    welch: bool,
    log: bool,
    rel_logs: bool,
) {
    if log {
        s.section("Logarithmes", "Logarithms");
        s.note(
            "Le test porte sur les logarithmes décimaux des valeurs (qui doivent être \
             positives) : 10^(différence des moyennes des logarithmes) est le rapport des \
             moyennes géométriques B/A.",
            "The test works on the base-10 logarithms of the values (which must be positive): \
             10^(difference of the means of the logarithms) is the ratio of the geometric means \
             B/A.",
        );
        log_code(s, rel_logs);
    }
    let (x, y) = if log { ("lb", "la") } else { ("b", "a") };
    s.section(
        if welch { "Test t de Welch" } else { "Test t non apparié" },
        if welch { "Welch's t test" } else { "Unpaired t test" },
    );
    if welch {
        s.note(
            "equal_var=False : test de Welch, qui ne suppose pas des écarts-types égaux (ses \
             degrés de liberté, de Welch-Satterthwaite, ne sont en général pas entiers).",
            "equal_var=False: Welch's test, which does not assume equal SDs (its \
             Welch-Satterthwaite degrees of freedom are usually not whole numbers).",
        );
    } else {
        s.note(
            "equal_var=True : test t de Student, qui suppose des écarts-types égaux.",
            "equal_var=True: Student's t test, which assumes equal SDs.",
        );
    }
    s.note(
        "Variance donne l'intervalle de confiance bilatéral, même pour un test unilatéral.",
        "Variance gives the two-sided confidence interval, even for a one-tailed test.",
    );
    t_p_function(s);
    s.code(&fill(UNPAIRED_T_PY, &[("x", x), ("y", y), ("eq", pybool(!welch))]));
    if log {
        s.code(
            "results['ratio'] = 10 ** diff\nresults['ci_lo'] = 10 ** (diff - tq * se)\n\
             results['ci_hi'] = 10 ** (diff + tq * se)",
        );
    } else {
        s.code(
            "results['diff'] = float(diff)\nresults['se'] = se\nresults['ci_lo'] = diff - tq * \
             se\nresults['ci_hi'] = diff + tq * se",
        );
    }
    s.check("P value", "results['p']", num(find(rows, "P value"), 0));
    s.check("t", "results['t']", num(find(rows, "t"), 0));
    s.check("df", "results['df']", num(find(rows, "df"), 0));
    s.check("Mean of column A", "results['mean_a']", num(find_prefix(rows, "Mean of column A"), 0));
    s.check("Mean of column B", "results['mean_b']", num(find_prefix(rows, "Mean of column B"), 0));
    if log {
        s.check(
            "Ratio of geometric means (B/A)",
            "results['ratio']",
            num(find(rows, "Ratio of geometric means (B/A)"), 0),
        );
    } else {
        s.check(
            "Difference between means (B - A)",
            "results['diff']",
            num(find(rows, "Difference between means (B - A)"), 0),
        );
        s.check(
            "SEM of the difference",
            "results['se']",
            num(find(rows, "SEM of the difference"), 0),
        );
    }
    check_interval(ctx, s, rows, "results['ci_lo']", "results['ci_hi']");
    s.check(
        "R squared (eta squared)",
        "results['r2']",
        num(find(rows, "R squared (eta squared)"), 0),
    );
    if !log {
        effect_size(ctx, s, false);
        tost(ctx, s);
    }
    f_test(ctx, s, x, y);
}

/// Checks both limits of the interval row labelled with the confidence level.
fn check_interval(ctx: &Ctx<'_>, s: &mut PyScript, rows: &[ResultRow], lo: &str, hi: &str) {
    let cl = ctx.ci_label();
    let (vlo, vhi) = interval(find(rows, &cl), 0);
    s.check(format!("{cl}, lower limit"), lo, vlo);
    s.check(format!("{cl}, upper limit"), hi, vhi);
}

/// Emits a paired (or ratio paired) t test, the pairing correlation and their checks.
fn paired_t(ctx: &Ctx<'_>, s: &mut PyScript, rows: &[ResultRow], log: bool, rel_logs: bool) {
    if log {
        s.section("Logarithmes", "Logarithms");
        s.note(
            "Le test t apparié sur les rapports porte sur les différences des logarithmes \
             décimaux, log10(B) − log10(A) = log10(B/A) : 10^moyenne est la moyenne géométrique \
             des rapports B/A.",
            "The ratio paired t test works on the differences of the base-10 logarithms, \
             log10(B) − log10(A) = log10(B/A): 10^mean is the geometric mean of the ratios B/A.",
        );
        log_code(s, rel_logs);
    }
    let (x, y) = if log { ("lb", "la") } else { ("b", "a") };
    s.section(
        if log { "Test t apparié sur les rapports" } else { "Test t apparié" },
        if log { "Ratio paired t test" } else { "Paired t test" },
    );
    s.note(
        "Le test porte sur les différences de chaque paire ; Variance donne l'intervalle de \
         confiance bilatéral, même pour un test unilatéral.",
        "The test works on the difference within each pair; Variance gives the two-sided \
         confidence interval, even for a one-tailed test.",
    );
    t_p_function(s);
    s.code(&fill(
        r"d = @x@ - @y@
test = stats.ttest_rel(@x@, @y@, alternative=ALTERNATIVE)
print(test)
n = len(d)
df = n - 1
se = np.std(d, ddof=1) / math.sqrt(n)
tq = stats.t.ppf(0.5 + CONF / 2, df)
results['p'] = float(test.pvalue)
results['t'] = float(test.statistic)
results['df'] = float(df)
results['n_pairs'] = n
results['r2'] = results['t'] ** 2 / (results['t'] ** 2 + df)
est = float(np.mean(d))",
        &[("x", x), ("y", y)],
    ));
    if log {
        s.code(
            "results['ratio'] = 10 ** np.mean(d)\nresults['ci_lo'] = 10 ** (np.mean(d) - tq * \
             se)\nresults['ci_hi'] = 10 ** (np.mean(d) + tq * se)",
        );
    } else {
        s.code(
            "results['mean_diff'] = float(np.mean(d))\nresults['sd_diff'] = float(np.std(d, \
             ddof=1))\nresults['se'] = float(se)\nresults['ci_lo'] = np.mean(d) - tq * se\n\
             results['ci_hi'] = np.mean(d) + tq * se",
        );
    }
    s.check("P value", "results['p']", num(find(rows, "P value"), 0));
    s.check("t", "results['t']", num(find(rows, "t"), 0));
    s.check("df", "results['df']", num(find(rows, "df"), 0));
    s.check("Number of pairs", "results['n_pairs']", num(find(rows, "Number of pairs"), 0));
    if log {
        s.check(
            "Geometric mean of ratios (B/A)",
            "results['ratio']",
            num(find(rows, "Geometric mean of ratios (B/A)"), 0),
        );
    } else {
        s.check(
            "Mean of differences (B - A)",
            "results['mean_diff']",
            num(find(rows, "Mean of differences (B - A)"), 0),
        );
        s.check("SD of differences", "results['sd_diff']", num(find(rows, "SD of differences"), 0));
        s.check("SEM of differences", "results['se']", num(find(rows, "SEM of differences"), 0));
    }
    check_interval(ctx, s, rows, "results['ci_lo']", "results['ci_hi']");
    s.check(
        "R squared (partial eta squared)",
        "results['r2']",
        num(find(rows, "R squared (partial eta squared)"), 0),
    );
    if !log {
        effect_size(ctx, s, true);
        tost(ctx, s);
    }
    check_pairing(ctx, s, x, y);
}

/// Emits the pairing effectiveness correlation check when present in Variance's results.
fn check_pairing(ctx: &Ctx<'_>, s: &mut PyScript, x: &str, y: &str) {
    let pairing = ctx.book().section("Results", "Effectiveness of the pairing");
    if pairing.is_empty() {
        return;
    }
    s.section("Efficacité de l'appariement", "Effectiveness of the pairing");
    s.note(
        "Corrélation de Pearson entre A et B, avec la P unilatérale (alternative \
         'greater') : une corrélation positive montre que l'appariement est utile.",
        "Pearson correlation between A and B, with the one-tailed P value (alternative \
         'greater'): a positive correlation shows that the pairing helps.",
    );
    s.code(&format!(
        "pairing = stats.pearsonr({y}, {x}, alternative='greater')\n\
         results['pair_r'] = float(pairing.statistic)\nresults['pair_p'] = float(pairing.pvalue)"
    ));
    s.check(
        "Correlation coefficient (r)",
        "results['pair_r']",
        num(find(pairing, "Correlation coefficient (r)"), 0),
    );
    s.check(
        "One-tailed P value (pairing)",
        "results['pair_p']",
        num(find(pairing, "One-tailed P value"), 0),
    );
}

/// Effect size: Cohen's d (or dz), Hedges' g and its approximate interval.
fn effect_size(ctx: &Ctx<'_>, s: &mut PyScript, paired: bool) {
    let rows = ctx.book().section("Results", "Effect size");
    if rows.is_empty() {
        return;
    }
    s.section("Taille d'effet", "Effect size");
    s.note(
        "g de Hedges = d × J, avec J = 1 − 3 / (4 ddl − 1) qui corrige le biais des petits \
         échantillons ; intervalle approché de g (Hedges et Olkin, 1985).",
        "Hedges' g = d × J, with J = 1 − 3 / (4 df − 1) correcting the bias of small samples; \
         approximate interval of g (Hedges and Olkin, 1985).",
    );
    if paired {
        s.code(
            "results['cohen_d'] = np.mean(d) / np.std(d, ddof=1)\n\
             results['hedges_g'] = results['cohen_d'] * (1 - 3 / (4 * (n - 1) - 1))\n\
             se_g = math.sqrt(1 / n + results['hedges_g'] ** 2 / (2 * n))",
        );
    } else {
        s.code(
            "df_e = na + nb - 2\nsd_pooled = math.sqrt(((na - 1) * va + (nb - 1) * vb) / df_e)\n\
             results['cohen_d'] = (np.mean(b) - np.mean(a)) / sd_pooled\n\
             results['hedges_g'] = results['cohen_d'] * (1 - 3 / (4 * df_e - 1))\n\
             se_g = math.sqrt((na + nb) / (na * nb) + results['hedges_g'] ** 2 / (2 * (na + nb)))",
        );
    }
    s.code(
        "z = stats.norm.ppf(0.5 + CONF / 2)\nresults['g_ci_lo'] = results['hedges_g'] - z * se_g\n\
         results['g_ci_hi'] = results['hedges_g'] + z * se_g",
    );
    if paired {
        s.check(
            "Cohen's dz",
            "results['cohen_d']",
            num(find(rows, "Cohen's dz (mean / SD of differences)"), 0),
        );
        s.check("Hedges' gz", "results['hedges_g']", num(find(rows, "Hedges' gz"), 0));
    } else {
        s.check(
            "Cohen's d",
            "results['cohen_d']",
            num(find(rows, "Cohen's d (difference / pooled SD)"), 0),
        );
        s.check("Hedges' g", "results['hedges_g']", num(find(rows, "Hedges' g"), 0));
    }
    let (lo, hi) = interval(find_suffix(rows, " of g (approximate)"), 0);
    s.check("CI of g, lower limit", "results['g_ci_lo']", lo);
    s.check("CI of g, upper limit", "results['g_ci_hi']", hi);
}

/// Equivalence test by two one-sided t tests on the estimated difference `est` (difference
/// between the means, or mean of the differences) with standard error `se` and `df` degrees
/// of freedom.
fn tost(ctx: &Ctx<'_>, s: &mut PyScript) {
    let rows = ctx.book().section("Results", "Equivalence test (TOST)");
    if rows.is_empty() {
        return;
    }
    s.section("Test d'équivalence (TOST)", "Equivalence test (TOST)");
    s.note(
        "Deux tests t unilatéraux (Schuirmann, 1987) avec la marge ± margin : la différence \
         est jugée équivalente à 0 si les deux P sont inférieures à alpha, c'est-à-dire si \
         l'intervalle à 100(1 − 2 alpha) % est compris entre les marges.",
        "Two one-sided t tests (Schuirmann, 1987) with the margin ± margin: the difference is \
         declared equivalent to 0 when both P values are below alpha, that is when the \
         100(1 − 2 alpha)% interval lies within the margins.",
    );
    s.code(&format!(
        "margin = {}\nalpha = {}\n\
         results['tost_p_low'] = t_p((est + margin) / se, df, 'greater')\n\
         results['tost_p_high'] = t_p((est - margin) / se, df, 'less')\n\
         results['tost_p'] = max(results['tost_p_low'], results['tost_p_high'])\n\
         tq_tost = stats.t.ppf(1 - alpha, df)\n\
         results['tost_ci_lo'] = est - tq_tost * se\nresults['tost_ci_hi'] = est + tq_tost * se",
        pynum(ctx.f("equivalence", 0.0)),
        pynum(ctx.f("alpha", 0.05)),
    ));
    s.check(
        "TOST: P value (difference > -margin)",
        "results['tost_p_low']",
        num(find_prefix(rows, "P value (difference >"), 0),
    );
    s.check(
        "TOST: P value (difference < margin)",
        "results['tost_p_high']",
        num(find_prefix(rows, "P value (difference <"), 0),
    );
    s.check(
        "TOST P value (larger of the two)",
        "results['tost_p']",
        num(find(rows, "TOST P value (larger of the two)"), 0),
    );
    let (lo, hi) = interval(find_suffix(rows, " of the difference"), 0);
    s.check("TOST interval, lower limit", "results['tost_ci_lo']", lo);
    s.check("TOST interval, upper limit", "results['tost_ci_hi']", hi);
}

/// F test of equal variances, when Variance shows it.
fn f_test(ctx: &Ctx<'_>, s: &mut PyScript, x: &str, y: &str) {
    let rows = ctx.book().section("Results", "F test of the variances");
    if rows.is_empty() {
        return;
    }
    s.section("Test F des variances", "F test of the variances");
    s.note(
        "F = plus grande variance / plus petite variance ; P = min(1, 2 × P(F ≥ F observé)).",
        "F = larger variance / smaller variance; P = min(1, 2 × P(F ≥ observed F)).",
    );
    s.code(&fill(
        r"if np.var(@y@, ddof=1) >= np.var(@x@, ddof=1):
    big, small = @y@, @x@
else:
    big, small = @x@, @y@
results['f_var'] = np.var(big, ddof=1) / np.var(small, ddof=1)
results['f_dfn'] = len(big) - 1
results['f_dfd'] = len(small) - 1
results['p_f'] = min(1.0, 2 * stats.f.sf(results['f_var'], results['f_dfn'], results['f_dfd']))",
        &[("x", x), ("y", y)],
    ));
    s.check("F (variances)", "results['f_var']", num(find(rows, "F"), 0));
    s.check("DFn", "results['f_dfn']", num(find(rows, "DFn"), 0));
    s.check("DFd", "results['f_dfd']", num(find(rows, "DFd"), 0));
    s.check("P value (F test)", "results['p_f']", num(find(rows, "P value"), 0));
}

/// Whether Variance computed an exact P value: 1 for "Exact", 0 for an approximation.
fn exact_flag(rows: &[ResultRow]) -> Option<f64> {
    text(find(rows, "P value method"), 0).map(|t| if t == "Exact" { 1.0 } else { 0.0 })
}

/// Emits the paired Wilcoxon signed rank test and its Hodges-Lehmann checks.
fn wilcoxon_paired(ctx: &Ctx<'_>, s: &mut PyScript, rows: &[ResultRow]) {
    s.section("Test de Wilcoxon pour données appariées", "Wilcoxon signed-rank test (paired)");
    signed_rank_function(s);
    s.note("Le test porte sur les différences B − A.", "The test works on the differences B − A.");
    s.code(&format!(
        "d = b - a\nw = signed_rank(d, 0.0, pratt={}, alternative=ALTERNATIVE, conf=CONF)\nprint(w)\n\
         results.update(w)\nresults['n_pairs'] = len(d)",
        pybool(ctx.b("pratt", false))
    ));
    s.check("P value", "results['p']", num(find(rows, "P value"), 0));
    s.check("Exact P value (1 = yes, 0 = approximation)", "results['exact']", exact_flag(rows));
    let sums = find(rows, "Positive and negative rank sums");
    s.check("Sum of positive ranks", "results['w_pos']", text_num(sums, 0, 0));
    s.check("Sum of negative ranks (shown negative)", "-results['w_neg']", text_num(sums, 0, 1));
    s.check("W (signed rank sum)", "results['w']", num(find(rows, "W (signed rank sum)"), 0));
    s.check("Number of pairs", "results['n_pairs']", num(find(rows, "Number of pairs"), 0));
    let med = ctx.book().section("Results", "Median of differences");
    s.check("Median of differences", "results['median']", num(find(med, "Median"), 0));
    s.check(
        "Hodges-Lehmann estimate",
        "results['hl']",
        num(find(med, "Hodges-Lehmann estimate"), 0),
    );
    let (lo, hi) = interval(find(med, &ctx.ci_label()), 0);
    s.check("Hodges-Lehmann interval, lower limit", "results['hl_lo']", lo);
    s.check("Hodges-Lehmann interval, upper limit", "results['hl_hi']", hi);
}

/// Emits the Mann-Whitney rank sum test and the Hodges-Lehmann estimate.
fn mann_whitney(ctx: &Ctx<'_>, s: &mut PyScript, rows: &[ResultRow]) {
    s.section("Test de Mann-Whitney", "Mann-Whitney test");
    s.note(
        "Variance calcule la P exacte quand il n'y a pas d'ex aequo et que chaque groupe a au \
         plus 50 valeurs ; sinon l'approximation normale ajustée pour les ex aequo (avec la \
         correction de continuité si elle est cochée). La méthode est donc donnée à \
         scipy.stats.mannwhitneyu, dont le choix automatique diffère.",
        "Variance computes the exact P value when there are no ties and each group has at most \
         50 values; otherwise the normal approximation adjusted for ties (with the continuity \
         correction when it is ticked). The method is therefore given to \
         scipy.stats.mannwhitneyu, whose automatic choice differs.",
    );
    s.code(&format!(
        "na, nb = len(a), len(b)\nexact = len(np.unique(np.concatenate([a, b]))) == na + nb and \
         na <= 50 and nb <= 50\n\
         test = stats.mannwhitneyu(b, a, alternative=ALTERNATIVE, use_continuity={},\n\
         \x20                         method='exact' if exact else 'asymptotic')\nprint(test)\n\
         ranks = stats.rankdata(np.concatenate([a, b]))\n\
         results['p'] = float(test.pvalue)\nresults['exact'] = float(exact)\n\
         results['rank_sum_a'] = float(np.sum(ranks[:na]))\n\
         results['rank_sum_b'] = float(np.sum(ranks[na:]))\n\
         u_a = results['rank_sum_a'] - na * (na + 1) / 2\nresults['u'] = min(u_a, na * nb - u_a)\n\
         results['median_a'] = float(np.median(a))\nresults['median_b'] = float(np.median(b))\n\
         results['median_diff'] = results['median_b'] - results['median_a']",
        pybool(ctx.b("continuity", false))
    ));
    s.check("P value", "results['p']", num(find(rows, "P value"), 0));
    s.check("Exact P value (1 = yes, 0 = approximation)", "results['exact']", exact_flag(rows));
    let sums = find(rows, "Rank sums (A, B)");
    s.check("Rank sum of A", "results['rank_sum_a']", text_num(sums, 0, 0));
    s.check("Rank sum of B", "results['rank_sum_b']", text_num(sums, 0, 1));
    s.check("Mann-Whitney U", "results['u']", num(find(rows, "Mann-Whitney U"), 0));
    s.check(
        "Median of column A",
        "results['median_a']",
        num(find_prefix(rows, "Median of column A"), 0),
    );
    s.check(
        "Median of column B",
        "results['median_b']",
        num(find_prefix(rows, "Median of column B"), 0),
    );
    s.check(
        "Difference: Actual (B - A)",
        "results['median_diff']",
        num(find(rows, "Difference: Actual (B - A)"), 0),
    );
    if find(rows, "Hodges-Lehmann difference").is_some() {
        s.section("Estimation de Hodges-Lehmann", "Hodges-Lehmann estimate");
        s.note(
            "Médiane de toutes les différences b − a ; son intervalle est formé des différences \
             triées de rangs k + 1 et m − k, avec k = partie entière de \
             na·nb/2 − z·√(na·nb·(na + nb + 1)/12).",
            "Median of all the differences b − a; its interval is made of the sorted differences \
             of ranks k + 1 and m − k, with k = integer part of \
             na·nb/2 − z·√(na·nb·(na + nb + 1)/12).",
        );
        s.code(
            "dd = np.sort((b[:, None] - a[None, :]).ravel())\nm = len(dd)\n\
             k = math.floor(na * nb / 2 - stats.norm.ppf(0.5 + CONF / 2) * math.sqrt(na * nb * \
             (na + nb + 1) / 12))\nk = min(max(k, 0), m - 1)\nresults['hl'] = float(np.median(dd))\n\
             results['hl_lo'] = float(dd[k])\nresults['hl_hi'] = float(dd[m - k - 1])",
        );
        s.check(
            "Hodges-Lehmann difference",
            "results['hl']",
            num(find(rows, "Hodges-Lehmann difference"), 0),
        );
        let (lo, hi) = interval(find(rows, &ctx.ci_label()), 0);
        s.check("Hodges-Lehmann interval, lower limit", "results['hl_lo']", lo);
        s.check("Hodges-Lehmann interval, upper limit", "results['hl_hi']", hi);
    }
}

/// Emits the two-sample Kolmogorov-Smirnov test with Stephens' P value approximation.
fn kolmogorov_smirnov(s: &mut PyScript, rows: &[ResultRow]) {
    s.section("Test de Kolmogorov-Smirnov", "Kolmogorov-Smirnov test");
    s.note(
        "D = plus grand écart entre les deux fonctions de répartition empiriques \
         (scipy.stats.ks_2samp). Variance calcule la P bilatérale de la loi asymptotique avec la \
         correction de Stephens : λ = (√ne + 0,12 + 0,11/√ne)·D, ne = na·nb/(na + nb) ; \
         ks_2samp donne une P exacte ou asymptotique sans cette correction. Le test est \
         toujours bilatéral.",
        "D = largest distance between the two empirical distribution functions \
         (scipy.stats.ks_2samp). Variance computes the two-sided P value of the asymptotic \
         distribution with Stephens' correction: λ = (√ne + 0.12 + 0.11/√ne)·D, \
         ne = na·nb/(na + nb); ks_2samp gives an exact or asymptotic P value without this \
         correction. The test is always two-sided.",
    );
    s.code(
        "na, nb = len(a), len(b)\nresults['d'] = float(stats.ks_2samp(a, b).statistic)\n\
         ne = na * nb / (na + nb)\nlam = (math.sqrt(ne) + 0.12 + 0.11 / math.sqrt(ne)) * results['d']\n\
         series = sum((-1) ** (j - 1) * math.exp(-2 * j * j * lam * lam) for j in range(1, 201))\n\
         results['p'] = 1.0 if lam < 0.2 else min(1.0, max(0.0, 2 * series))\n\
         results['median_diff'] = float(np.median(b) - np.median(a))\nprint(results['d'], results['p'])",
    );
    s.check("P value", "results['p']", num(find(rows, "P value"), 0));
    s.check("Kolmogorov-Smirnov D", "results['d']", num(find(rows, "Kolmogorov-Smirnov D"), 0));
    s.check(
        "Difference between medians (B - A)",
        "results['median_diff']",
        num(find(rows, "Difference between medians (B - A)"), 0),
    );
}

/// Exports one-sample tests (t test, t test on logarithms, Wilcoxon) to CSV + Python.
pub(crate) fn export_one_sample(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.is_empty() {
        return Err(PyExportError::Data("This analysis needs a data set with values.".into()));
    }
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| column_values(t, g.dataset)).collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let test = ctx.s("test", "t");
    let mu = ctx.f("mu", 0.0);
    let (fr, en) = match test {
        "wilcoxon" => ("Test à un échantillon - Wilcoxon", "One-sample test - Wilcoxon"),
        "ratio" => (
            "Test à un échantillon - test t sur les logarithmes",
            "One-sample test - t test on logarithms",
        ),
        _ => ("Test à un échantillon - test t", "One-sample test - t test"),
    };
    let mut s = ctx.script(fr, en);
    s.section("Valeur théorique et colonnes", "Hypothetical value and columns");
    s.note(
        "Chaque colonne est comparée séparément à la valeur théorique mu.",
        "Each column is compared separately with the hypothetical value mu.",
    );
    s.code(&format!(
        "mu = {}\ncolumns = {}\nALTERNATIVE = {}\nCONF = {}",
        pynum(mu),
        pystr_list(&names),
        pystr(ctx.alt()),
        pynum(ctx.conf())
    ));
    emit_one_sample_body(ctx, &mut s, &cols, test, mu);
    check_one_sample(ctx, &mut s, &titles, test);
    Ok(Export { script: s.finish(), data })
}

/// Emits the Python computation block for one-sample t, ratio, or Wilcoxon signed-rank tests.
fn emit_one_sample_body(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    cols: &[Vec<Option<f64>>],
    test: &str,
    mu: f64,
) {
    match test {
        "wilcoxon" => {
            s.section("Test des rangs signés de Wilcoxon", "Wilcoxon signed rank test");
            signed_rank_function(s);
            s.note(
                "W = somme des rangs positifs − somme des rangs négatifs des écarts x − mu ; \
                 l'écart affiché est médiane − mu, et l'intervalle celui de Hodges-Lehmann, \
                 dans les unités des données.",
                "W = sum of positive ranks − sum of negative ranks of the differences x − mu; \
                 the discrepancy shown is median − mu, and the interval is the Hodges-Lehmann \
                 interval, in the units of the data.",
            );
            s.code(&format!(
                "for j, name in enumerate(columns):\n\
                 \x20   x = col_nums(name)\n\
                 \x20   x = x[np.isfinite(x)]\n\
                 \x20   results[f'center_{{j}}'] = float(np.median(x))\n\
                 \x20   results[f'n_{{j}}'] = len(x)\n\
                 \x20   try:\n\
                 \x20       w = signed_rank(x, mu, pratt={}, alternative=ALTERNATIVE, conf=CONF)\n\
                 \x20   except ValueError:\n\
                 \x20       continue\n\
                 \x20   print(name, w)\n\
                 \x20   results[f'w_{{j}}'] = w['w']\n\
                 \x20   results[f'p_{{j}}'] = w['p']\n\
                 \x20   results[f'discrepancy_{{j}}'] = float(np.median(x)) - mu\n\
                 \x20   results[f'ci_lo_{{j}}'] = w['hl_lo']\n\
                 \x20   results[f'ci_hi_{{j}}'] = w['hl_hi']",
                pybool(ctx.b("pratt", false))
            ));
        }
        "ratio" => {
            let values: Vec<f64> =
                cols.iter().flatten().flatten().copied().chain(std::iter::once(mu)).collect();
            let rel = close_values(&values);
            s.section("Test t sur les logarithmes (rapport)", "t test on logarithms (ratio)");
            s.note(
                "Le test porte sur log10(x / mu) (valeurs et mu positifs) : 10^moyenne est le \
                 rapport de la moyenne géométrique à mu, et l'intervalle de ce rapport est \
                 10^intervalle.",
                "The test works on log10(x / mu) (positive values and mu): 10^mean is the ratio \
                 of the geometric mean to mu, and the interval of this ratio is 10^interval.",
            );
            if rel {
                log10_rel_function(s);
            }
            let lx = if rel { "log10_rel(x, mu)" } else { "np.log10(x / mu)" };
            s.code(&format!(
                "for j, name in enumerate(columns):\n\
                 \x20   x = col_nums(name)\n\
                 \x20   x = x[np.isfinite(x)]\n\
                 \x20   results[f'center_{{j}}'] = float(np.mean(x))\n\
                 \x20   results[f'n_{{j}}'] = len(x)\n\
                 \x20   if mu <= 0 or np.any(x <= 0) or len(x) < 2:\n\
                 \x20       continue\n\
                 \x20   lx = {lx}\n\
                 \x20   test = stats.ttest_1samp(lx, 0.0, alternative=ALTERNATIVE)\n\
                 \x20   print(name, test)\n\
                 \x20   se = np.std(lx, ddof=1) / math.sqrt(len(lx))\n\
                 \x20   tq = stats.t.ppf(0.5 + CONF / 2, len(lx) - 1)\n\
                 \x20   results[f't_{{j}}'] = float(test.statistic)\n\
                 \x20   results[f'df_{{j}}'] = len(lx) - 1\n\
                 \x20   results[f'p_{{j}}'] = float(test.pvalue)\n\
                 \x20   results[f'ratio_{{j}}'] = 10 ** np.mean(lx)\n\
                 \x20   results[f'ci_lo_{{j}}'] = 10 ** (np.mean(lx) - tq * se)\n\
                 \x20   results[f'ci_hi_{{j}}'] = 10 ** (np.mean(lx) + tq * se)"
            ));
        }
        _ => {
            s.section("Test t à un échantillon", "One-sample t test");
            s.note(
                "Variance affiche l'écart (moyenne − mu) et son intervalle de confiance \
                 bilatéral.",
                "Variance shows the discrepancy (mean − mu) and its two-sided confidence \
                 interval.",
            );
            s.code(
                "for j, name in enumerate(columns):\n\
                 \x20   x = col_nums(name)\n\
                 \x20   x = x[np.isfinite(x)]\n\
                 \x20   results[f'center_{j}'] = float(np.mean(x))\n\
                 \x20   results[f'n_{j}'] = len(x)\n\
                 \x20   if len(x) < 2:\n\
                 \x20       continue\n\
                 \x20   test = stats.ttest_1samp(x, mu, alternative=ALTERNATIVE)\n\
                 \x20   print(name, test)\n\
                 \x20   se = np.std(x, ddof=1) / math.sqrt(len(x))\n\
                 \x20   tq = stats.t.ppf(0.5 + CONF / 2, len(x) - 1)\n\
                 \x20   results[f't_{j}'] = float(test.statistic)\n\
                 \x20   results[f'df_{j}'] = len(x) - 1\n\
                 \x20   results[f'p_{j}'] = float(test.pvalue)\n\
                 \x20   results[f'discrepancy_{j}'] = float(np.mean(x)) - mu\n\
                 \x20   results[f'ci_lo_{j}'] = results[f'discrepancy_{j}'] - tq * se\n\
                 \x20   results[f'ci_hi_{j}'] = results[f'discrepancy_{j}'] + tq * se",
            );
        }
    }
}

/// Appends comparison checks for one-sample test results.
fn check_one_sample(ctx: &Ctx<'_>, s: &mut PyScript, titles: &[String], test: &str) {
    let rows = ctx.book().rows("Results");
    let cl = ctx.ci_label();
    for (j, title) in titles.iter().enumerate() {
        let key = |q: &str| format!("results['{q}_{j}']");
        let lab = |q: &str| format!("{q} ({title})");
        s.check(
            lab("Actual mean / median"),
            key("center"),
            num(find(rows, "Actual mean / median"), j),
        );
        s.check(lab("Number of values"), key("n"), num(find(rows, "Number of values"), j));
        if test == "wilcoxon" {
            s.check(
                lab("W (signed rank sum)"),
                key("w"),
                num(find(rows, "W (signed rank sum)"), j),
            );
        } else {
            s.check(lab("t"), key("t"), num(find(rows, "t"), j));
            s.check(lab("df"), key("df"), num(find(rows, "df"), j));
        }
        s.check(lab("P value"), key("p"), num(find(rows, "P value"), j));
        if test == "ratio" {
            s.check(
                lab("Ratio (geometric mean / theoretical)"),
                key("ratio"),
                num(find(rows, "Ratio (geometric mean / theoretical)"), j),
            );
        } else {
            s.check(lab("Discrepancy"), key("discrepancy"), num(find(rows, "Discrepancy"), j));
        }
        let (lo, hi) = interval(find(rows, &cl), j);
        s.check(lab(&format!("{cl}, lower limit")), key("ci_lo"), lo);
        s.check(lab(&format!("{cl}, upper limit")), key("ci_hi"), hi);
    }
}

/// Row-by-row multiple t / Mann-Whitney tests template.
const MULTIPLE_T_PY: &str = r"row_names = @rows@
paired = @paired@
test_kind = @test@
q_thresh = @q@
rows_col = np.array(raw_cols['Row'])
group_col = np.array(raw_cols['Group'])
rep_col = col_nums('Replicate')
value_col = col_nums('Value')
pooled = None
if not paired and test_kind == 'pooled':
    ss_p, df_p = 0.0, 0
    for rn in row_names:
        for g in ('A', 'B'):
            x = value_col[(rows_col == rn) & (group_col == g)]
            if len(x) > 1:
                xs = x - x[0]
                ss_p += float(np.sum((xs - np.mean(xs)) ** 2))
                df_p += len(x) - 1
    pooled = (ss_p / df_p, df_p)
out = []
for rn in row_names:
    in_a = (rows_col == rn) & (group_col == 'A')
    in_b = (rows_col == rn) & (group_col == 'B')
    a, b = value_col[in_a], value_col[in_b]
    if len(a) < 2 or len(b) < 2:
        continue
    ma, mb = a[0] + np.mean(a - a[0]), b[0] + np.mean(b - b[0])
    r = None
    if paired:
        rep_a = dict(zip(rep_col[in_a], a))
        rep_b = dict(zip(rep_col[in_b], b))
        common = [k for k in rep_a if k in rep_b]
        dd = np.array([rep_b[k] - rep_a[k] for k in common])
        if len(dd) >= 2 and np.std(dd, ddof=1) > 0:
            se = np.std(dd, ddof=1) / math.sqrt(len(dd))
            tv = np.mean(dd) / se
            dfv = len(dd) - 1
            r = (np.mean(dd), se, tv, dfv, 2 * stats.t.sf(abs(tv), dfv))
    elif test_kind == 'mann_whitney':
        n_a, n_b = len(a), len(b)
        allv = np.concatenate([a, b])
        rk = stats.rankdata(allv)
        ua = np.sum(rk[:n_a]) - n_a * (n_a + 1) / 2
        exact = len(np.unique(allv)) == len(allv) and n_a <= 50 and n_b <= 50
        _, ties = np.unique(allv, return_counts=True)
        nn = n_a + n_b
        if exact or n_a * n_b / 12 * ((nn + 1) - np.sum(ties ** 3 - ties) / (nn * (nn - 1))) > 0:
            pv = stats.mannwhitneyu(b, a, alternative='two-sided', use_continuity=False,
                                    method='exact' if exact else 'asymptotic').pvalue
            r = (np.median(b) - np.median(a), float('nan'), min(ua, n_a * n_b - ua),
                 float('nan'), pv)
    elif pooled is not None:
        sh = a[0]
        diff = np.mean(b - sh) - np.mean(a - sh)
        se = math.sqrt(pooled[0] * (1 / len(a) + 1 / len(b)))
        tv = diff / se
        r = (diff, se, tv, pooled[1], 2 * stats.t.sf(abs(tv), pooled[1]))
    else:
        sh = a[0]
        xa, xb = a - sh, b - sh
        va, vb = np.var(xa, ddof=1), np.var(xb, ddof=1)
        if test_kind == 'student':
            dfv = len(a) + len(b) - 2
            se = math.sqrt(((len(a) - 1) * va + (len(b) - 1) * vb) / dfv * (1 / len(a) + 1 / len(b)))
        else:
            se = math.sqrt(va / len(a) + vb / len(b))
            dfv = (va / len(a) + vb / len(b)) ** 2 / (
                (va / len(a)) ** 2 / (len(a) - 1) + (vb / len(b)) ** 2 / (len(b) - 1)) if se > 0 else 0
        if se > 0:
            res = stats.ttest_ind(xb, xa, equal_var=(test_kind == 'student'))
            r = (np.mean(xb) - np.mean(xa), se, res.statistic, dfv, res.pvalue)
    if r is not None:
        out.append((rn, ma, mb, r))
adjusted = p_adjust(np.array([x[3][4] for x in out]), @method@)
for k, (rn, ma, mb, r) in enumerate(out):
    results[f'discovery.{rn}'] = float(adjusted[k] <= q_thresh)
    results[f'p.{rn}'] = float(r[4])
    results[f'p_adj.{rn}'] = float(adjusted[k])
    results[f'mean_a.{rn}'] = float(ma)
    results[f'mean_b.{rn}'] = float(mb)
    results[f'diff.{rn}'] = float(r[0])
    results[f'se.{rn}'] = float(r[1])
    results[f'stat.{rn}'] = float(r[2])
    results[f'df.{rn}'] = float(r[3])";

/// Exports row-by-row multiple t tests (or Mann-Whitney tests) with their correction for
/// multiple comparisons to CSV + Python.
pub(crate) fn export_multiple_t(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &ctx.input.datasets);
    if ia == ib {
        return Err(PyExportError::Data("Choose two different data sets.".into()));
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), "Group".into(), "Replicate".into(), "Value".into()]);
    let mut row_names = Vec::new();
    for r in 0..t.n_rows {
        let title = t.row_titles.get(r).map_or("", String::as_str).trim();
        let title = if title.is_empty() { format!("Row {}", r + 1) } else { title.to_string() };
        let mut any = false;
        for (group, d) in [("A", ia), ("B", ib)] {
            for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
                if let Some(v) = sc.get(r).and_then(variance_core::Cell::num) {
                    csv.row(&[
                        CsvField::Text(&title),
                        CsvField::Text(group),
                        CsvField::Num(Some((k + 1) as f64)),
                        CsvField::Num(Some(v)),
                    ]);
                    any = true;
                }
            }
        }
        if any {
            row_names.push(title);
        }
    }
    if row_names.is_empty() {
        return Err(PyExportError::Data(
            "Multiple t tests need at least one row with values in both data sets.".into(),
        ));
    }
    let paired = ctx.s("design", "unpaired") == "paired";
    let test = ctx.s("test", "welch");
    let method = ctx.s("correction", "fdr_bky");
    let mut s = ctx.script("Tests t multiples (ligne par ligne)", "Multiple t tests (row by row)");
    s.section("Tests ligne par ligne", "Row-by-row tests");
    s.note(
        "Chaque ligne comportant au moins deux valeurs dans chacun des deux groupes est testée \
         (différence B − A, valeurs décalées de la première valeur de A pour garder leurs \
         chiffres), puis les P sont ajustées sur l'ensemble des lignes testées. « pooled » : \
         variance commune à toutes les lignes ; Mann-Whitney : P exacte sans ex aequo jusqu'à \
         50 valeurs par groupe, sinon approximation normale sans correction de continuité.",
        "Each row with at least two values in both groups is tested (difference B − A, values \
         shifted by the first value of A to keep their digits), then the P values are adjusted \
         across all tested rows. \"pooled\": variance shared by all rows; Mann-Whitney: exact P \
         value without ties up to 50 values per group, otherwise the normal approximation \
         without continuity correction.",
    );
    p_adjust_function(&mut s);
    s.code(&fill(
        MULTIPLE_T_PY,
        &[
            ("rows", &pystr_list(&row_names)),
            ("paired", pybool(paired)),
            ("test", &pystr(test)),
            ("q", &pynum(ctx.f("q", 1.0) / 100.0)),
            ("method", &pystr(method)),
        ],
    ));
    check_multiple_t(ctx, &mut s);
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Appends comparison checks for row-by-row multiple t / Mann-Whitney tests.
fn check_multiple_t(ctx: &Ctx<'_>, s: &mut PyScript) {
    for r in ctx
        .book()
        .rows("Multiple t tests")
        .iter()
        .filter(|r| r.style == RowStyle::Normal && r.cells.len() >= 9)
    {
        let nm = &r.label;
        let yes = matches!(r.cells.first(), Some(ResultValue::Text(t)) if t == "Yes");
        s.check(
            format!("{nm}: discovery"),
            format!("results[{}]", pystr(&format!("discovery.{nm}"))),
            Some(f64::from(u8::from(yes))),
        );
        for (col, key, label) in [
            (1, "p", "P value"),
            (2, "p_adj", "adjusted P / q value"),
            (3, "mean_a", "mean A"),
            (4, "mean_b", "mean B"),
            (5, "diff", "difference"),
            (6, "se", "SE"),
            (7, "stat", "statistic"),
            (8, "df", "df"),
        ] {
            s.check(
                format!("{nm}: {label}"),
                format!("results[{}]", pystr(&format!("{key}.{nm}"))),
                num(Some(r), col),
            );
        }
    }
}
