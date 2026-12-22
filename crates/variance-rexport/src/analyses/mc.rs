//! Multiple comparisons and adjusted P values: R code shared by the one- and two-way
//! ANOVA, and the comparison of the pairs with Variance's tables.

use crate::book::{cell, interval};
use crate::rcode::rstr;
use crate::script::{ROUNDING, Script};
use variance_core::results::{ResultRow, ResultValue};

/// Whether the test uses the studentized range (R's `ptukey`/`qtukey`, documented as
/// accurate to about 4 decimal places).
pub fn uses_range(test: &str) -> bool {
    matches!(test, "tukey" | "newman_keuls" | "games_howell")
}

/// Whether the test gives confidence intervals of the differences.
pub fn has_ci(test: &str) -> bool {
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

/// Defines the R functions an adjustment method needs, if any.
pub fn adjust_functions(s: &mut Script, method: &str) {
    match method {
        "holm_sidak" => {
            s.note(
                "Holm-Šídák : les P sont classées de la plus petite à la plus grande ; celle de \
                 rang r devient 1 − (1 − P)^(m − r + 1), puis chaque P ajustée est au moins \
                 égale à la précédente.",
                "Holm-Šídák: the P values are sorted from the smallest to the largest; the one \
                 of rank r becomes 1 − (1 − P)^(m − r + 1), then each adjusted P value is at \
                 least the previous one.",
            );
            s.code(
                r"holm_sidak <- function(p) {
  ok <- !is.na(p)  # undefined P values are left out of the family
  if (!all(ok)) { if (any(ok)) p[ok] <- holm_sidak(p[ok]); return(p) }
  m <- length(p); o <- order(p); out <- numeric(m); running <- 0
  for (r in seq_len(m)) {
    running <- max(running, 1 - (1 - p[o[r]])^(m - r + 1))
    out[o[r]] <- running
  }
  out
}",
            );
        }
        "fdr_bky" => {
            s.note(
                "Méthode en deux étapes de Benjamini, Krieger et Yekutieli (2006) : la valeur q \
                 d'une comparaison est le plus petit taux Q pour lequel la procédure la déclare \
                 découverte (la première étape estime le nombre d'hypothèses nulles vraies). \
                 Les seuils candidats sont ceux où le nombre de découvertes change.",
                "Two-stage method of Benjamini, Krieger and Yekutieli (2006): the q value of a \
                 comparison is the smallest rate Q at which the procedure declares it a \
                 discovery (the first stage estimates the number of true null hypotheses). The \
                 candidate thresholds are those where the number of discoveries changes.",
            );
            s.code(
                r"fdr_bky <- function(p) {
  ok <- !is.na(p)  # undefined P values are left out of the family
  if (!all(ok)) { if (any(ok)) p[ok] <- fdr_bky(p[ok]); return(p) }
  m <- length(p)
  o <- order(p); s <- p[o]
  smin <- rev(cummin(rev(s / seq_len(m))))
  count_at <- function(t) {
    r1 <- sum(smin * m <= t)
    if (r1 == 0 || r1 == m) return(r1)
    sum(smin * (m - r1) <= t)
  }
  cands <- sort(unique(c(smin * m, as.vector(outer(smin, m - seq_len(m - 1))))))
  cands <- cands[cands <= 0.5 + 1e-15]
  counts <- vapply(cands, count_at, 0)
  q <- numeric(m)
  for (k in seq_len(m)) {
    ok <- which(counts >= k)
    q[k] <- if (length(ok)) min(1, cands[ok[1]] / (1 - cands[ok[1]])) else 1
  }
  out <- numeric(m); out[o] <- q
  out
}",
            );
        }
        _ => {}
    }
}

/// R expression of the P values `p` adjusted by `method`.
pub fn adjust_expr(method: &str, p: &str) -> String {
    match method {
        "bonferroni" => format!("pmin(1, {p} * length({p}))"),
        "sidak" => format!("1 - (1 - {p})^length({p})"),
        "holm_sidak" => format!("holm_sidak({p})"),
        "hochberg" => format!("p.adjust({p}, \"hochberg\")"),
        "fdr_bh" => format!("p.adjust({p}, \"BH\")"),
        "fdr_by" => format!("p.adjust({p}, \"BY\")"),
        "fdr_bky" => format!("fdr_bky({p})"),
        _ => p.to_string(),
    }
}

/// Comment explaining an adjustment method.
pub fn adjust_note(s: &mut Script, method: &str) {
    let (fr, en) = match method {
        "bonferroni" => (
            "Bonferroni : P ajustée = min(1, P × m), m étant le nombre de comparaisons.",
            "Bonferroni: adjusted P = min(1, P × m), m being the number of comparisons.",
        ),
        "sidak" => (
            "Šídák : P ajustée = 1 − (1 − P)^m, m étant le nombre de comparaisons.",
            "Šídák: adjusted P = 1 − (1 − P)^m, m being the number of comparisons.",
        ),
        "hochberg" => (
            "Hochberg (méthode descendante) : p.adjust(\"hochberg\").",
            "Hochberg (step-up method): p.adjust(\"hochberg\").",
        ),
        "fdr_bh" => (
            "Taux de fausses découvertes de Benjamini et Hochberg : valeurs q de \
             p.adjust(\"BH\").",
            "False discovery rate of Benjamini and Hochberg: q values of p.adjust(\"BH\").",
        ),
        "fdr_by" => (
            "Taux de fausses découvertes de Benjamini et Yekutieli : valeurs q de \
             p.adjust(\"BY\").",
            "False discovery rate of Benjamini and Yekutieli: q values of p.adjust(\"BY\").",
        ),
        "none" => ("Aucune correction : P non ajustées.", "No correction: unadjusted P values."),
        _ => return,
    };
    s.note(fr, en);
}

/// Emits numerical integration helpers for the studentized range when any df is below 2.
fn small_df_range_functions(s: &mut Script) {
    s.note(
        "ptukey() et qtukey() de R demandent au moins 2 degrés de liberté. Ici certains en \
         ont moins : la loi de l'étendue studentisée est alors intégrée numériquement \
         (étendue de k variables normales, puis loi du χ des ddl).",
        "R's ptukey() and qtukey() need at least 2 degrees of freedom. Here some have fewer: \
         the distribution of the studentized range is then integrated numerically (range of \
         k normal variables, then chi distribution of the df).",
    );
    s.code(
        r"chi_density <- function(s, df) {
  exp(log(2) + (df / 2) * log(df / 2) - lgamma(df / 2) + (df - 1) * log(s) - df * s^2 / 2)
}
range_upper <- function(w, k) {
  if (w <= 0) return(1)
  integrate(function(z) {
    a <- pnorm(z, lower.tail = FALSE); u <- pnorm(z + w, lower.tail = FALSE); b <- a - u
    s <- 0
    for (i in 0:(k - 2)) s <- s + a^i * b^(k - 2 - i)
    k * dnorm(z) * u * s
  }, -Inf, Inf, rel.tol = 1e-10, subdivisions = 2000L)$value
}
tukey_upper <- function(q, k, df) {
  if (df >= 2) return(ptukey(q, k, df, lower.tail = FALSE))
  integrate(function(s) vapply(s, function(x) range_upper(q * x, k) * chi_density(x, df), 0),
            0, Inf, rel.tol = 1e-9, subdivisions = 2000L)$value
}
tukey_quantile <- function(conf, k, df) {
  if (df >= 2) return(qtukey(conf, k, df))
  uniroot(function(q) tukey_upper(q, k, df) - (1 - conf), c(1e-3, 1e4), tol = 1e-12)$root
}",
    );
    s.blank();
}

/// Emits the Dunnett or Dunnett T3 numerical integration helpers and returns their pair body.
fn dunnett_code(s: &mut Script, test: &str) -> &'static str {
    if test == "dunnett" {
        s.note(
            "Dunnett (comparaisons à un témoin, le groupe i de chaque paire) : les \
             statistiques t sont corrélées (coefficients λi·λj, λ = √(nj / (nj + n0))). R \
             n'a pas de fonction de base pour cette loi : la probabilité que le plus grand \
             |t| reste sous c est intégrée numériquement (sur la loi normale, puis sur la \
             loi du χ des ddl), et la valeur critique est trouvée par uniroot().",
            "Dunnett (comparisons with a control, group i of each pair): the t statistics \
             are correlated (coefficients λi·λj, λ = √(nj / (nj + n0))). R has no base \
             function for this distribution: the probability that the largest |t| stays \
             below c is integrated numerically (over the normal distribution, then over the \
             chi distribution of the df), and the critical value is found with uniroot().",
        );
        s.code(
            r"chi_density <- function(s, df) {
  exp(log(2) + (df / 2) * log(df / 2) - lgamma(df / 2) + (df - 1) * log(s) - df * s^2 / 2)
}
max_t_prob <- function(c, lam, df) {
  r <- sqrt(1 - lam^2)
  inner <- function(cs) {
    integrate(function(z) {
      A <- outer(z, lam)
      R <- matrix(r, length(z), length(lam), byrow = TRUE)
      dnorm(z) * apply(pnorm((cs - A) / R) - pnorm((-cs - A) / R), 1, prod)
    }, -Inf, Inf, rel.tol = 1e-12, subdivisions = 1000L)$value
  }
  if (!is.finite(df)) return(inner(c))
  integrate(function(s) vapply(s, function(x) inner(c * x) * chi_density(x, df), 0),
            0, Inf, rel.tol = 1e-10, subdivisions = 1000L)$value
}",
        );
        s.blank();
        r"  lam <- sqrt(ns[j] / (ns[j] + ns[i[1]]))
  stat <- t
  p_adj <- vapply(abs(t), function(x) 1 - max_t_prob(x, lam, df_err), 0)
  crit <- uniroot(function(c) max_t_prob(c, lam, df_err) - conf, c(0.01, 60),
                  tol = 1e-12)$root
  lo <- diff - crit * se
  hi <- diff + crit * se"
    } else {
        s.note(
            "Dunnett T3 : |t| de Welch comparé au module maximum studentisé de m \
             statistiques (m = nombre de comparaisons), loi intégrée numériquement.",
            "Dunnett T3: Welch's |t| compared with the studentized maximum modulus of m \
             statistics (m = number of comparisons), distribution integrated numerically.",
        );
        s.code(
            r"chi_density <- function(s, df) {
  exp(log(2) + (df / 2) * log(df / 2) - lgamma(df / 2) + (df - 1) * log(s) - df * s^2 / 2)
}
max_modulus_prob <- function(c, m, df) {
  integrate(function(s) (2 * pnorm(c * s) - 1)^m * chi_density(s, df), 0, Inf,
            rel.tol = 1e-12, subdivisions = 1000L)$value
}",
        );
        s.blank();
        r"  m <- length(diff)
  stat <- t
  p_adj <- vapply(seq_len(m), function(r) 1 - max_modulus_prob(abs(t[r]), m, df[r]), 0)
  crit <- vapply(seq_len(m), function(r) {
    uniroot(function(c) max_modulus_prob(c, m, df[r]) - conf, c(0.01, 100), tol = 1e-12)$root
  }, 0)
  lo <- diff - crit * se
  hi <- diff + crit * se"
    }
}

/// R body shared by studentized-range methods (Tukey and Games-Howell).
const TUKEY_BODY: &str = r"  k <- length(groups)
  stat <- abs(t) * sqrt(2)
  p_adj <- ptukey(stat, k, df, lower.tail = FALSE)
  crit <- qtukey(conf, k, df) / sqrt(2)
  lo <- diff - crit * se
  hi <- diff + crit * se";

/// Emits explanatory notes and returns the R lines for studentized-range methods.
fn studentized_range_code(s: &mut Script, test: &str) -> &'static str {
    match test {
        "tukey" => {
            s.note(
                "Tukey : q = |t|·√2 suit la loi de l'étendue studentisée de k moyennes \
                 (ptukey, qtukey ; méthode de Tukey-Kramer pour des effectifs inégaux). R \
                 documente ptukey() et qtukey() comme précises à environ 4 décimales : un \
                 écart avec Variance au-delà est attendu.",
                "Tukey: q = |t|·√2 follows the distribution of the studentized range of k means \
                 (ptukey, qtukey; Tukey-Kramer method for unequal sizes). R documents ptukey() \
                 and qtukey() as accurate to about 4 decimal places: a difference with \
                 Variance beyond that is expected.",
            );
            TUKEY_BODY
        }
        "games_howell" => {
            s.note(
                "Games-Howell : q = |t|·√2 avec les degrés de liberté de Welch suit la loi de \
                 l'étendue studentisée (ptukey, qtukey, précises à environ 4 décimales).",
                "Games-Howell: q = |t|·√2 with Welch's degrees of freedom follows the \
                 distribution of the studentized range (ptukey, qtukey, accurate to about 4 \
                 decimal places).",
            );
            TUKEY_BODY
        }
        _ => {
            s.note(
                "Newman-Keuls : q = |t|·√2 est comparé à l'étendue studentisée de r moyennes, r \
                 étant le nombre de moyennes entre les deux (bornes comprises) dans l'ordre \
                 croissant ; pas d'intervalle de confiance.",
                "Newman-Keuls: q = |t|·√2 is compared with the studentized range of r means, r \
                 being the number of means between the two (inclusive) in increasing order; no \
                 confidence interval.",
            );
            r#"  steps <- abs(rank(means, ties.method = "first")[i] - rank(means, ties.method = "first")[j]) + 1
  stat <- abs(t) * sqrt(2)
  p_adj <- ptukey(stat, pmax(steps, 2), df, lower.tail = FALSE)
  lo <- NA; hi <- NA"#
        }
    }
}

/// Emits the explanatory notes (and any helper functions) for `test`, and returns the R lines
/// computing `stat`, `p_adj`, `lo` and `hi` inside `compare_pairs()`.
fn compare_method_body(s: &mut Script, test: &str) -> &'static str {
    match test {
        "tukey" | "games_howell" | "newman_keuls" => studentized_range_code(s, test),
        "bonferroni" => {
            s.note(
                "Bonferroni : P ajustée = min(1, P × m) ; intervalle de Student au niveau \
                 1 − (1 − conf)/m.",
                "Bonferroni: adjusted P = min(1, P × m); Student interval at level \
                 1 − (1 − conf)/m.",
            );
            r"  m <- length(diff)
  stat <- t
  p_adj <- pmin(1, p_raw * m)
  crit <- qt(1 - (1 - conf) / m / 2, df)
  lo <- diff - crit * se
  hi <- diff + crit * se"
        }
        "sidak" => {
            s.note(
                "Šídák : P ajustée = 1 − (1 − P)^m ; intervalle de Student au niveau \
                 (conf)^(1/m).",
                "Šídák: adjusted P = 1 − (1 − P)^m; Student interval at level (conf)^(1/m).",
            );
            r"  m <- length(diff)
  stat <- t
  p_adj <- 1 - (1 - p_raw)^m
  a <- 1 - conf^(1 / m)
  crit <- qt(1 - a / 2, df)
  lo <- diff - crit * se
  hi <- diff + crit * se"
        }
        "fisher" => {
            s.note(
                "Fisher (LSD) : tests t sans correction, intervalle de Student au niveau conf.",
                "Fisher (LSD): t tests without correction, Student interval at level conf.",
            );
            r"  stat <- t
  p_adj <- p_raw
  crit <- qt(1 - (1 - conf) / 2, df)
  lo <- diff - crit * se
  hi <- diff + crit * se"
        }
        "dunnett" | "dunnett_t3" => dunnett_code(s, test),
        other => {
            adjust_functions(s, other);
            adjust_note(s, other);
            match other {
                "holm_sidak" => "  stat <- t\n  p_adj <- holm_sidak(p_raw)\n  lo <- NA; hi <- NA",
                "hochberg" => {
                    "  stat <- t\n  p_adj <- p.adjust(p_raw, \"hochberg\")\n  lo <- NA; hi <- NA"
                }
                "fdr_bh" => "  stat <- t\n  p_adj <- p.adjust(p_raw, \"BH\")\n  lo <- NA; hi <- NA",
                "fdr_by" => "  stat <- t\n  p_adj <- p.adjust(p_raw, \"BY\")\n  lo <- NA; hi <- NA",
                "fdr_bky" => "  stat <- t\n  p_adj <- fdr_bky(p_raw)\n  lo <- NA; hi <- NA",
                _ => "  stat <- t\n  p_adj <- p_raw\n  lo <- NA; hi <- NA",
            }
        }
    }
}

/// The R lines of [`compare_method_body`], the studentized range being integrated
/// numerically when some degrees of freedom are below 2 (`small_df`).
fn method_lines(s: &mut Script, test: &str, small_df: bool) -> String {
    let lines = compare_method_body(s, test);
    if !small_df {
        return lines.to_string();
    }
    lines
        .replace("ptukey(stat, k, df, lower.tail = FALSE)", "mapply(tukey_upper, stat, k, df)")
        .replace("qtukey(conf, k, df) / sqrt(2)", "mapply(tukey_quantile, conf, k, df) / sqrt(2)")
        .replace(
            "ptukey(stat, pmax(steps, 2), df, lower.tail = FALSE)",
            "mapply(tukey_upper, stat, pmax(steps, 2), df)",
        )
}

/// Defines `compare_pairs(groups, pairs, mse, df_err, conf)`, specialized for `test`: one
/// line per pair (i, j) of groups with the difference of the means i − j, its interval, the
/// adjusted P value, the standard error, the statistic, the degrees of freedom and the
/// unadjusted P value, computed as Variance documents them.
pub fn compare_pairs_function(s: &mut Script, test: &str, small_df: bool) {
    let name = test_name(test);
    let small_df = small_df && uses_range(test);
    if small_df {
        small_df_range_functions(s);
    }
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
    let specific = method_lines(s, test, small_df);
    let se_df = if welch {
        r"  vars <- sapply(groups, var)
  qa <- vars[i] / ns[i]; qb <- vars[j] / ns[j]
  se <- unname(sqrt(qa + qb))
  df <- unname((qa + qb)^2 / (qa^2 / (ns[i] - 1) + qb^2 / (ns[j] - 1)))"
    } else {
        r"  se <- unname(sqrt(mse * (1 / ns[i] + 1 / ns[j])))
  df <- rep(df_err, length(diff))"
    };
    s.code(&format!(
        r#"compare_pairs <- function(groups, pairs, mse, df_err, conf) {{
  means <- sapply(groups, mean)
  ns <- sapply(groups, length)
  i <- pairs[, 1]; j <- pairs[, 2]
  diff <- unname(means[i] - means[j])
{se_df}
  t <- diff / se
  p_raw <- 2 * pt(-abs(t), df)
{specific}
  out <- data.frame(diff = diff, lo = lo, hi = hi, p_adj = unname(p_adj), se = se,
                    stat = unname(stat), df = df, p_raw = p_raw)
  rownames(out) <- paste(names(groups)[i], "vs.", names(groups)[j])
  out
}}"#
    ));
}

/// Defines `compare_contrasts(groups, pairs, diff, se, df_err, conf)` for `test`: the same
/// table as [`compare_pairs_function`], for differences between estimates of a model (adjusted
/// means) given with their standard errors. `groups` are the names of the groups.
pub fn compare_contrasts_function(s: &mut Script, test: &str, small_df: bool) {
    let name = test_name(test);
    let small_df = small_df && uses_range(test);
    if small_df {
        small_df_range_functions(s);
    }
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
    let specific = method_lines(s, test, small_df);
    s.code(&format!(
        r#"compare_contrasts <- function(groups, pairs, diff, se, df_err, conf) {{
  df <- rep(df_err, length(diff))
  t <- diff / se
  p_raw <- 2 * pt(-abs(t), df)
{specific}
  out <- data.frame(diff = diff, lo = lo, hi = hi, p_adj = p_adj, se = se, stat = stat,
                    df = df, p_raw = p_raw)
  rownames(out) <- paste(groups[pairs[, 1]], "vs.", groups[pairs[, 2]])
  out
}}"#
    ));
}

/// Inputs for checking a multiple-comparisons table against an R data frame.
pub struct PairsCheck<'a> {
    /// R data frame expression (rows named `"A vs. B"`).
    pub frame: &'a str,
    /// Rows of Variance's multiple-comparisons table.
    pub rows: &'a [ResultRow],
    /// Rows of the accompanying details tab, if present.
    pub details: &'a [ResultRow],
    /// Multiple-comparison test identifier (`"tukey"`, `"sidak"`, …).
    pub test: &'a str,
    /// Whether to compare confidence interval limits.
    pub ci: bool,
    /// Label prefix (e.g. family name in two-way ANOVA).
    pub prefix: &'a str,
    /// Whether the underlying ANOVA is a mixed-effects model (`lme4`).
    pub mixed: bool,
}

/// Compares the pairs of a table of multiple comparisons of Variance with the R data frame.
pub fn check_pairs(s: &mut Script, p: &PairsCheck<'_>) {
    if p.mixed {
        check_pairs_mixed(s, p);
        return;
    }
    let range = uses_range(p.test);
    for r in p.rows {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |col: &str| format!("{}[{}, {}]", p.frame, rstr(&r.label), rstr(col));
        let label = |q: &str| format!("{}{} - {q}", p.prefix, r.label);
        s.check_or_zero(label("mean diff."), at("diff"), cell(Some(r), 0), Some(&at("se")));
        if p.ci {
            let (lo, hi) = interval(Some(r), 1);
            if range {
                // qtukey() is accurate to about 4 decimal places: a fraction of the half-width.
                let half = match r.cells.get(1) {
                    Some(ResultValue::Interval(a, b)) if a.is_finite() && b.is_finite() => {
                        (b - a).abs() / 2.0
                    }
                    _ => 0.0,
                };
                s.check_tol(label("CI, lower limit"), at("lo"), lo, 1e-6, 1e-4 * half);
                s.check_tol(label("CI, upper limit"), at("hi"), hi, 1e-6, 1e-4 * half);
            } else {
                s.check_tol(label("CI, lower limit"), at("lo"), lo, 1e-5, 0.0);
                s.check_tol(label("CI, upper limit"), at("hi"), hi, 1e-5, 0.0);
            }
        }
        let pv = cell(Some(r), 4);
        if range {
            s.check_tol(label("adjusted P"), at("p_adj"), pv, 1e-6, 1e-4);
        } else if matches!(p.test, "dunnett" | "dunnett_t3") {
            s.check_tol(label("adjusted P"), at("p_adj"), pv, 1e-5, 1e-9);
        } else {
            s.check(label("adjusted P"), at("p_adj"), pv);
        }
        if let Some(d) = p.details.iter().find(|d| d.label == r.label) {
            s.check(label("SE of difference"), at("se"), cell(Some(d), 3));
            s.check_or_zero(label("t or q"), at("stat"), cell(Some(d), 4), None);
            s.check(label("DF"), at("df"), cell(Some(d), 5));
            s.check(label("unadjusted P"), at("p_raw"), cell(Some(d), 6));
        }
    }
}

/// Comparisons after a mixed-effects model: the residual variance comes from `lme4`'s
/// numerical optimization, close to Variance's to about 1e-6, an error the standard errors,
/// statistics and P values carry (relative tolerance 1e-4).
fn check_pairs_mixed(s: &mut Script, p: &PairsCheck<'_>) {
    let tol = 1e-4;
    // P values computed as 1 − an integral keep about 1e-12 in absolute terms (R and
    // Variance); ptukey() about 1e-4.
    let p_abs = if uses_range(p.test) {
        1e-4
    } else if matches!(p.test, "dunnett" | "dunnett_t3") {
        1e-9
    } else {
        0.0
    };
    for r in p.rows {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |col: &str| format!("{}[{}, {}]", p.frame, rstr(&r.label), rstr(col));
        let label = |q: &str| format!("{}{} - {q}", p.prefix, r.label);
        s.check_or_zero(label("mean diff."), at("diff"), cell(Some(r), 0), Some(&at("se")));
        if p.ci {
            let (lo, hi) = interval(Some(r), 1);
            // A limit close to 0 is compared at the scale of its interval.
            let half = match r.cells.get(1) {
                Some(ResultValue::Interval(a, b)) if a.is_finite() && b.is_finite() => {
                    (b - a).abs() / 2.0
                }
                _ => 0.0,
            };
            s.check_tol(label("CI, lower limit"), at("lo"), lo, tol, tol * half);
            s.check_tol(label("CI, upper limit"), at("hi"), hi, tol, tol * half);
        }
        s.check_tol(label("adjusted P"), at("p_adj"), cell(Some(r), 4), tol, p_abs);
        if let Some(d) = p.details.iter().find(|d| d.label == r.label) {
            s.check_tol(label("SE of difference"), at("se"), cell(Some(d), 3), tol, 0.0);
            s.check_tol(label("t or q"), at("stat"), cell(Some(d), 4), tol, ROUNDING);
            s.check(label("DF"), at("df"), cell(Some(d), 5));
            s.check_tol(label("unadjusted P"), at("p_raw"), cell(Some(d), 6), tol, 0.0);
        }
    }
}

/// Stores the columns of a data frame of comparisons in `results` under the keys of the
/// validation bench ("mc_diff.A-B").
pub fn store_code(frame: &str, prefix: &str) -> String {
    format!(
        r#"pair_keys <- {open}sub(" vs. ", "-", rownames({frame}), fixed = TRUE){close}
results$mc_diff <- c(results$mc_diff, setNames({frame}$diff, pair_keys))
results$mc_ci_lo <- c(results$mc_ci_lo, setNames({frame}$lo, pair_keys))
results$mc_ci_hi <- c(results$mc_ci_hi, setNames({frame}$hi, pair_keys))
results$mc_p <- c(results$mc_p, setNames({frame}$p_adj, pair_keys))"#,
        open = if prefix.is_empty() { String::new() } else { format!("paste0({}, ", rstr(prefix)) },
        close = if prefix.is_empty() { "" } else { ")" }
    )
}
