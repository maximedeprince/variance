//! Multiple comparisons after an ANOVA: Python code shared by the one- and two-way ANOVA,
//! and the comparison of the pairs with Variance's tables.

use super::p_adjust_function;
use crate::script::{PyScript, interval, num, pystr};
use variance_core::results::{ResultRow, ResultValue};

/// Whether the test uses the studentized range.
fn uses_range(test: &str) -> bool {
    matches!(test, "tukey" | "newman_keuls" | "games_howell")
}

/// Whether the test gives confidence intervals of the differences.
pub(super) fn has_ci(test: &str) -> bool {
    !matches!(test, "holm_sidak" | "hochberg" | "newman_keuls" | "fdr_bky" | "fdr_bh" | "fdr_by")
}

/// Name of a test in the comments.
fn test_name(test: &str) -> &'static str {
    match test {
        "tukey" => "Tukey",
        "sidak" => "Šídák",
        "bonferroni" => "Bonferroni",
        "holm_sidak" => "Holm-Šídák",
        "hochberg" => "Hochberg",
        "dunnett" => "Dunnett",
        "fisher" => "Fisher (LSD)",
        "newman_keuls" => "Newman-Keuls",
        "games_howell" => "Games-Howell",
        "dunnett_t3" => "Dunnett T3",
        "fdr_bky" => "FDR (Benjamini, Krieger, Yekutieli)",
        "fdr_bh" => "FDR (Benjamini, Hochberg)",
        "fdr_by" => "FDR (Benjamini, Yekutieli)",
        _ => "?",
    }
}

/// Density of a chi variable divided by the square root of its degrees of freedom, and the
/// integration helpers of Dunnett's and Dunnett T3's distributions.
const DUNNETT_HELPERS: &str = r"from scipy import integrate, optimize, special

def chi_density(s, df):
    # Density of chi(df) / sqrt(df).
    if s <= 0:
        return 0.0
    return math.exp(math.log(2) + (df / 2) * math.log(df / 2) - math.lgamma(df / 2)
                    + (df - 1) * math.log(s) - df * s * s / 2)

# Gauss-Legendre nodes on [-10, 10] weighted by the normal density, for the inner integral.
GL_X, GL_W = np.polynomial.legendre.leggauss(400)
GL_Z = 10.0 * GL_X
GL_WZ = 10.0 * GL_W * np.exp(-GL_Z ** 2 / 2) / math.sqrt(2 * math.pi)
";

/// Python lines computing `stat`, `p_adj`, `lo` and `hi` inside `compare_pairs()` for `test`,
/// after its helper functions (written to `s`).
fn method_body(s: &mut PyScript, test: &str) -> &'static str {
    match test {
        "tukey" | "games_howell" => {
            s.note(
                "q = |t|·√2 suit la loi de l'étendue studentisée de k moyennes \
                 (scipy.stats.studentized_range ; méthode de Tukey-Kramer pour des effectifs \
                 inégaux, ddl de Welch pour Games-Howell).",
                "q = |t|·√2 follows the distribution of the studentized range of k means \
                 (scipy.stats.studentized_range; Tukey-Kramer method for unequal sizes, Welch's \
                 df for Games-Howell).",
            );
            "    k = len(names)
    stat = np.abs(t) * math.sqrt(2)
    p_adj = np.array([stats.studentized_range.sf(q, k, d) for q, d in zip(stat, df)])
    crit = np.array([stats.studentized_range.ppf(conf, k, d) for d in df]) / math.sqrt(2)
    lo, hi = diff - crit * se, diff + crit * se"
        }
        "newman_keuls" => {
            s.note(
                "Newman-Keuls : q = |t|·√2 est comparé à l'étendue studentisée de r moyennes, r \
                 étant le nombre de moyennes entre les deux (bornes comprises) dans l'ordre \
                 croissant ; pas d'intervalle de confiance.",
                "Newman-Keuls: q = |t|·√2 is compared with the studentized range of r means, r \
                 being the number of means between the two (inclusive) in increasing order; no \
                 confidence interval.",
            );
            "    order = stats.rankdata(means, method='ordinal')
    steps = np.abs(order[i] - order[j]) + 1
    stat = np.abs(t) * math.sqrt(2)
    p_adj = np.array([stats.studentized_range.sf(q, max(r, 2), d)
                      for q, r, d in zip(stat, steps, df)])
    lo = hi = np.full(len(diff), float('nan'))"
        }
        "bonferroni" => {
            s.note(
                "Bonferroni : P ajustée = min(1, P × m) ; intervalle de Student au niveau \
                 1 − (1 − conf)/m.",
                "Bonferroni: adjusted P = min(1, P × m); Student interval at level \
                 1 − (1 − conf)/m.",
            );
            "    m = len(diff)
    stat = t
    p_adj = np.minimum(1.0, p_raw * m)
    crit = stats.t.ppf(1 - (1 - conf) / m / 2, df)
    lo, hi = diff - crit * se, diff + crit * se"
        }
        "sidak" => {
            s.note(
                "Šídák : P ajustée = 1 − (1 − P)^m ; intervalle de Student au niveau conf^(1/m).",
                "Šídák: adjusted P = 1 − (1 − P)^m; Student interval at level conf^(1/m).",
            );
            "    m = len(diff)
    stat = t
    p_adj = 1 - (1 - p_raw) ** m
    crit = stats.t.ppf(1 - (1 - conf ** (1 / m)) / 2, df)
    lo, hi = diff - crit * se, diff + crit * se"
        }
        "fisher" => {
            s.note(
                "Fisher (LSD) : tests t sans correction, intervalle de Student au niveau conf.",
                "Fisher (LSD): t tests without correction, Student interval at level conf.",
            );
            "    stat = t
    p_adj = p_raw
    crit = stats.t.ppf(1 - (1 - conf) / 2, df)
    lo, hi = diff - crit * se, diff + crit * se"
        }
        "dunnett" => emit_dunnett(s),
        "dunnett_t3" => emit_dunnett_t3(s),
        _ => {
            p_adjust_function(s);
            "    stat = t
    p_adj = p_adjust(p_raw, TEST)
    lo = hi = np.full(len(diff), float('nan'))"
        }
    }
}

/// Emits Dunnett's correlated-t distribution integration helpers and returns its pair-body code.
fn emit_dunnett(s: &mut PyScript) -> &'static str {
    s.note(
        "Dunnett (comparaisons au témoin, premier groupe de chaque paire) : les t sont \
         corrélés (coefficients λi·λj, λ = √(nj / (nj + n0))). La probabilité que le plus \
         grand |t| reste sous c est intégrée numériquement (loi normale, puis loi du χ \
         des ddl) ; la valeur critique est trouvée par optimize.brentq. \
         scipy.stats.dunnett (SciPy 1.11) estime cette loi par Monte-Carlo : elle n'est \
         pas assez précise pour la comparaison.",
        "Dunnett (comparisons with a control, the first group of each pair): the t \
         statistics are correlated (coefficients λi·λj, λ = √(nj / (nj + n0))). The \
         probability that the largest |t| stays below c is integrated numerically \
         (normal distribution, then chi distribution of the df); the critical value is \
         found with optimize.brentq. scipy.stats.dunnett (SciPy 1.11) estimates this \
         distribution by Monte Carlo, not accurately enough for the comparison.",
    );
    s.code(DUNNETT_HELPERS);
    s.code(
        r"def max_t_prob(c, lam, df):
    lam = np.asarray(lam, dtype=float)
    r = np.sqrt(1 - lam ** 2)
    def inner(cs):
        a = np.outer(GL_Z, lam)
        return float(np.sum(GL_WZ * np.prod(special.ndtr((cs - a) / r)
                                            - special.ndtr((-cs - a) / r), axis=1)))
    if not math.isfinite(df):
        return inner(c)
    return integrate.quad(lambda s: inner(c * s) * chi_density(s, df), 0, np.inf,
                          epsrel=1e-11, limit=1000)[0]
",
    );
    "    lam = np.sqrt(ns[j] / (ns[j] + ns[i[0]]))
    stat = t
    p_adj = np.array([1 - max_t_prob(abs(x), lam, df_err) for x in t])
    crit = optimize.brentq(lambda c: max_t_prob(c, lam, df_err) - conf, 0.01, 60, xtol=1e-12)
    lo, hi = diff - crit * se, diff + crit * se"
}

/// Emits Dunnett T3 studentized-maximum-modulus helper and returns its pair-body code.
fn emit_dunnett_t3(s: &mut PyScript) -> &'static str {
    s.note(
        "Dunnett T3 : |t| de Welch comparé au module maximum studentisé de m statistiques \
         (m = nombre de comparaisons), loi intégrée numériquement.",
        "Dunnett T3: Welch's |t| compared with the studentized maximum modulus of m \
         statistics (m = number of comparisons), distribution integrated numerically.",
    );
    s.code(DUNNETT_HELPERS);
    s.code(
        r"def max_modulus_prob(c, m, df):
    return integrate.quad(lambda s: (2 * special.ndtr(c * s) - 1) ** m * chi_density(s, df),
                          0, np.inf, epsrel=1e-12, limit=1000)[0]
",
    );
    "    m = len(diff)
    stat = t
    p_adj = np.array([1 - max_modulus_prob(abs(t[r]), m, df[r]) for r in range(m)])
    crit = np.array([optimize.brentq(lambda c: max_modulus_prob(c, m, df[r]) - conf, 0.01, 100,
                                     xtol=1e-12) for r in range(m)])
    lo, hi = diff - crit * se, diff + crit * se"
}

/// Defines `compare_pairs(groups, pairs, mse, df_err, conf)` for `test`: one entry per pair
/// (i, j) of groups, keyed "A vs. B", with the difference of the means i − j, its interval,
/// the adjusted P value, the standard error, the statistic, the degrees of freedom and the
/// unadjusted P value, computed as Variance documents them.
pub(super) fn compare_pairs_function(s: &mut PyScript, test: &str) {
    let name = test_name(test);
    s.note(
        &format!(
            "compare_pairs() compare les paires de groupes (i, j) par la différence des \
             moyennes i − j, avec la méthode {name}."
        ),
        &format!(
            "compare_pairs() compares the pairs of groups (i, j) through the difference of the \
             means i − j, with the {name} method."
        ),
    );
    let welch = matches!(test, "games_howell" | "dunnett_t3");
    if welch {
        s.note(
            "Cette méthode n'utilise pas l'écart-type commun : chaque paire a l'erreur standard \
             et les degrés de liberté du test de Welch.",
            "This method does not use the pooled SD: each pair has the standard error and the \
             degrees of freedom of Welch's test.",
        );
    } else {
        s.note(
            "Erreur standard de chaque différence : √(MSE · (1/ni + 1/nj)), MSE étant le carré \
             moyen résiduel de l'ANOVA, avec ses degrés de liberté.",
            "Standard error of each difference: √(MSE · (1/ni + 1/nj)), MSE being the residual \
             mean square of the ANOVA, with its degrees of freedom.",
        );
    }
    let body = method_body(s, test);
    let se_df = if welch {
        "    var = np.array([np.var(groups[g], ddof=1) for g in names])
    qa, qb = var[i] / ns[i], var[j] / ns[j]
    se = np.sqrt(qa + qb)
    df = (qa + qb) ** 2 / (qa ** 2 / (ns[i] - 1) + qb ** 2 / (ns[j] - 1))"
    } else {
        "    se = np.sqrt(mse * (1 / ns[i] + 1 / ns[j]))
    df = np.full(len(diff), float(df_err))"
    };
    s.code(&format!(
        "TEST = {test}\n\ndef compare_pairs(groups, pairs, mse, df_err, conf):\n\
         \x20   names = list(groups)\n\
         \x20   means = np.array([np.mean(groups[g]) for g in names])\n\
         \x20   ns = np.array([len(groups[g]) for g in names], dtype=float)\n\
         \x20   i = np.array([p[0] for p in pairs])\n\
         \x20   j = np.array([p[1] for p in pairs])\n\
         \x20   diff = means[i] - means[j]\n\
         {se_df}\n\
         \x20   t = diff / se\n\
         \x20   p_raw = 2 * stats.t.sf(np.abs(t), df)\n\
         {body}\n\
         \x20   return {{f'{{names[a]}} vs. {{names[b]}}': dict(\n\
         \x20       diff=diff[r], lo=lo[r], hi=hi[r], p_adj=p_adj[r], se=se[r], stat=stat[r],\n\
         \x20       df=df[r], p_raw=p_raw[r]) for r, (a, b) in enumerate(pairs)}}\n",
        test = pystr(test)
    ));
}

/// Defines `compare_contrasts(names, pairs, diff, se, df_err, conf)` for `test`: the same
/// dictionary as [`compare_pairs_function`], for differences between estimates of a model
/// (adjusted means) given with their standard errors.
pub(super) fn compare_contrasts_function(s: &mut PyScript, test: &str) {
    let name = test_name(test);
    s.note(
        &format!(
            "compare_contrasts() compare les paires de groupes (i, j) à partir des différences \
             estimées et de leurs erreurs standard, avec la méthode {name}."
        ),
        &format!(
            "compare_contrasts() compares the pairs of groups (i, j) from the estimated \
             differences and their standard errors, with the {name} method."
        ),
    );
    let body = method_body(s, test);
    s.code(&format!(
        "TEST = {test}\n\ndef compare_contrasts(names, pairs, diff, se, df_err, conf):\n\
         \x20   df = np.full(len(diff), float(df_err))\n\
         \x20   with np.errstate(divide='ignore', invalid='ignore'):\n\
         \x20       t = diff / se\n\
         \x20   p_raw = 2 * stats.t.sf(np.abs(t), df)\n\
         {body}\n\
         \x20   return {{f'{{names[a]}} vs. {{names[b]}}': dict(\n\
         \x20       diff=diff[r], lo=lo[r], hi=hi[r], p_adj=p_adj[r], se=se[r], stat=stat[r],\n\
         \x20       df=df[r], p_raw=p_raw[r]) for r, (a, b) in enumerate(pairs)}}\n",
        test = pystr(test)
    ));
}

/// Compares the pairs of a table of multiple comparisons of Variance with the Python
/// dictionary `frame` (keys "A vs. B"); `details` are the rows of the details tab.
pub(super) fn check_pairs(
    s: &mut PyScript,
    frame: &str,
    rows: &[ResultRow],
    details: &[ResultRow],
    test: &str,
    prefix: &str,
) {
    let range = uses_range(test);
    let ci = has_ci(test);
    for r in rows {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |col: &str| format!("{frame}[{}][{}]", pystr(&r.label), pystr(col));
        let label = |q: &str| format!("{prefix}{} - {q}", r.label);
        s.check(label("mean diff."), at("diff"), num(Some(r), 0));
        if ci {
            let (lo, hi) = interval(Some(r), 1);
            // Limits computed from quantiles found numerically: compared at the scale of the
            // half-width of their interval.
            let half = match r.cells.get(1) {
                Some(ResultValue::Interval(a, b)) if a.is_finite() && b.is_finite() => {
                    (b - a).abs() / 2.0
                }
                _ => 0.0,
            };
            s.check_tol(label("CI, lower limit"), at("lo"), lo, 1e-5, 1e-5 * half);
            s.check_tol(label("CI, upper limit"), at("hi"), hi, 1e-5, 1e-5 * half);
        }
        let pv = num(Some(r), 4);
        if range {
            s.check_tol(label("adjusted P"), at("p_adj"), pv, 1e-5, 1e-6);
        } else if matches!(test, "dunnett" | "dunnett_t3") {
            s.check_tol(label("adjusted P"), at("p_adj"), pv, 1e-5, 1e-9);
        } else {
            s.check(label("adjusted P"), at("p_adj"), pv);
        }
        if let Some(d) = details.iter().find(|d| d.label == r.label) {
            s.check(label("SE of difference"), at("se"), num(Some(d), 3));
            s.check(label("t or q"), at("stat"), num(Some(d), 4));
            s.check(label("DF"), at("df"), num(Some(d), 5));
            s.check(label("unadjusted P"), at("p_raw"), num(Some(d), 6));
        }
    }
}
