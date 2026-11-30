//! Two-group comparisons: unpaired, Welch and paired t tests, the t tests on logarithms,
//! Mann-Whitney, Wilcoxon and Kolmogorov-Smirnov tests.

use super::{
    CH_GROUPS, Ctx, close_values, col, column_values, log10_rel_function, need_raw_values,
    row_values, trim_rows,
};
use crate::book::{Rows, cell, find, find_prefix, find_suffix, interval, text_number};
use crate::data::{Csv, Field, read_block, unique_names, wide};
use crate::rcode::{fill, rnum};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};

/// Emits the section that selects the two columns `a` and `b` and drops missing values.
fn emit_groups(s: &mut Script, ta: &str, tb: &str, names: &[String], paired: bool) {
    s.section("Les deux groupes comparés", "The two groups compared");
    s.note(
        &format!(
            "Colonne A : « {ta} » ; colonne B : « {tb} ». Variance calcule les différences \
             B − A : B est donc donnée en premier aux fonctions de R."
        ),
        &format!(
            "Column A: \"{ta}\"; column B: \"{tb}\". Variance computes the differences \
             B − A, so B comes first in R's functions."
        ),
    );
    s.code(&format!("a <- {}\nb <- {}", col(&names[0]), col(&names[1])));
    s.code("results <- list(n_a = sum(!is.na(a)), n_b = sum(!is.na(b)))");
    if paired {
        s.note(
            "Plan apparié : seules les lignes où A et B ont toutes deux une valeur forment des \
             paires.",
            "Paired design: only the rows where both A and B have a value form pairs.",
        );
        s.code("keep <- !is.na(a) & !is.na(b)\na <- a[keep]\nb <- b[keep]");
    } else {
        s.note("Les valeurs manquantes sont retirées.", "Missing values are removed.");
        s.code("a <- a[!is.na(a)]\nb <- b[!is.na(b)]");
    }
}

/// Dispatches to the selected parametric or nonparametric two-group test and returns its title.
fn dispatch_test<'c>(
    ctx: &'c Ctx<'_>,
    s: &mut Script,
    rows: Rows<'_>,
    paired: bool,
    dist: &str,
    rel_logs: bool,
) -> &'c str {
    let p = cell(find(rows, "P value"), 0);
    if dist == "nonparametric" {
        if paired {
            wilcoxon_paired(ctx, s, rows, p);
            ctx.tr(
                "Comparaison de deux groupes — test de Wilcoxon (données appariées)",
                "Two-group comparison — Wilcoxon signed-rank test (paired)",
            )
        } else if ctx.s("nonparam", "mann_whitney") == "ks" {
            kolmogorov_smirnov(s, rows, p);
            ctx.tr(
                "Comparaison de deux groupes — test de Kolmogorov-Smirnov",
                "Two-group comparison — Kolmogorov-Smirnov test",
            )
        } else {
            mann_whitney(ctx, s, rows, p);
            ctx.tr(
                "Comparaison de deux groupes — test de Mann-Whitney",
                "Two-group comparison — Mann-Whitney test",
            )
        }
    } else if paired {
        paired_t(ctx, s, rows, p, dist == "lognormal", rel_logs);
        if dist == "lognormal" {
            ctx.tr(
                "Comparaison de deux groupes — test t apparié sur les rapports",
                "Two-group comparison — ratio paired t test",
            )
        } else {
            ctx.tr(
                "Comparaison de deux groupes — test t apparié",
                "Two-group comparison — paired t test",
            )
        }
    } else {
        let welch = ctx.s("variances", "equal") == "welch";
        unpaired_t(ctx, s, rows, p, welch, dist == "lognormal", rel_logs);
        match (dist == "lognormal", welch) {
            (true, true) => ctx.tr(
                "Comparaison de deux groupes — test t de Welch sur les logarithmes",
                "Two-group comparison — Welch's t test on logarithms",
            ),
            (true, false) => ctx.tr(
                "Comparaison de deux groupes — test t sur les logarithmes",
                "Two-group comparison — t test on logarithms",
            ),
            (false, true) => ctx.tr(
                "Comparaison de deux groupes — test t de Welch",
                "Two-group comparison — Welch's t test",
            ),
            (false, false) => ctx.tr(
                "Comparaison de deux groupes — test t non apparié",
                "Two-group comparison — unpaired t test",
            ),
        }
    }
}

/// Exports a two-group comparison results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(RExportError::Data("This analysis needs two data sets with values.".into()));
    }
    let analysed: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &analysed);
    if t.is_summary_format() {
        let ga = gs.iter().find(|g| g.dataset == ia).unwrap_or(&gs[0]);
        let gb = gs.iter().find(|g| g.dataset == ib).unwrap_or(&gs[1]);
        return Ok(export_summary(ctx, ga, gb));
    }
    need_raw_values(t)?;
    let paired = ctx.s("design", "unpaired") == "paired";
    let dist = ctx.s("distribution", "normal");
    let names = unique_names(&[t.datasets[ia].title.clone(), t.datasets[ib].title.clone()]);
    let mut cols = if paired {
        vec![row_values(t, ia), row_values(t, ib)]
    } else {
        vec![column_values(t, ia), column_values(t, ib)]
    };
    trim_rows(&mut cols);
    let rel_logs = dist == "lognormal" && close_values(cols.iter().flatten().flatten());
    let data = wide(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une colonne par groupe ; une case vide est une valeur manquante (NA).",
            "One column per group; an empty cell is a missing value (NA).",
        ),
    );
    let (ta, tb) = (&t.datasets[ia].title, &t.datasets[ib].title);
    emit_groups(&mut s, ta, tb, &names, paired);
    let rows = ctx.book.rows("Results");
    let title = dispatch_test(ctx, &mut s, rows, paired, &dist, rel_logs);
    let data_rows = ctx.book.section("Results", "Sample sizes");
    s.check(
        format!("Sample size, column A ({ta})"),
        "results$n_a",
        cell(find_prefix(data_rows, "Sample size, column A"), 0),
    );
    s.check(
        format!("Sample size, column B ({tb})"),
        "results$n_b",
        cell(find_prefix(data_rows, "Sample size, column B"), 0),
    );
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}

/// The arguments of `t.test()` shared by every call of a test.
fn t_args(paired: bool, welch: bool) -> &'static str {
    if paired {
        "paired = TRUE"
    } else if welch {
        "var.equal = FALSE"
    } else {
        "var.equal = TRUE"
    }
}

/// Emits the F test of equal variances section when present in the results book.
fn emit_f_test(ctx: &Ctx<'_>, s: &mut Script, x: &str, y: &str) {
    let f_rows = ctx.book.section("Results", "F test of the variances");
    if f_rows.is_empty() {
        return;
    }
    s.section("Test F des variances", "F test of the variances");
    s.note(
        "F = plus grande variance / plus petite variance. Comme le décrit le guide, \
         P = min(1, 2 × P(F ≥ F observé)) ; var.test() double la plus petite des deux \
         queues, ce qui ne diffère que lorsque F est proche de 1.",
        "F = larger variance / smaller variance. As the guide describes, \
         P = min(1, 2 × P(F ≥ observed F)); var.test() doubles the smaller of the two \
         tails, which only differs when F is close to 1.",
    );
    s.code(&fill(
        r"if (var(@y@) >= var(@x@)) { big <- @y@; small <- @x@ } else { big <- @x@; small <- @y@ }
results$f_var <- var(big) / var(small)
results$f_dfn <- length(big) - 1
results$f_dfd <- length(small) - 1
results$p_f <- min(1, 2 * pf(results$f_var, results$f_dfn, results$f_dfd, lower.tail = FALSE))",
        &[("x", x), ("y", y)],
    ));
    s.check("F (variances)", "results$f_var", cell(find(f_rows, "F"), 0));
    s.check("DFn", "results$f_dfn", cell(find(f_rows, "DFn"), 0));
    s.check("DFd", "results$f_dfd", cell(find(f_rows, "DFd"), 0));
    s.check("P value (F test)", "results$p_f", cell(find(f_rows, "P value"), 0));
}

/// Emits an unpaired (Student or Welch, linear or lognormal) t test and its checks.
fn unpaired_t(
    ctx: &Ctx<'_>,
    s: &mut Script,
    rows: Rows<'_>,
    p: Expected,
    welch: bool,
    log: bool,
    rel_logs: bool,
) {
    let conf = rnum(ctx.conf());
    let alt = ctx.alternative();
    let args = t_args(false, welch);
    if log {
        s.section("Logarithmes", "Logarithms");
        s.note(
            "Le test porte sur les logarithmes décimaux des valeurs (qui doivent être \
             positives) : la différence des moyennes des logarithmes donne, par 10^différence, \
             le rapport des moyennes géométriques B/A.",
            "The test works on the base-10 logarithms of the values (which must be positive): \
             the difference of the means of the logarithms gives, through 10^difference, the \
             ratio of the geometric means B/A.",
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
            "var.equal = FALSE : test de Welch, qui ne suppose pas des écarts-types égaux (ses \
             degrés de liberté ne sont en général pas entiers).",
            "var.equal = FALSE: Welch's test, which does not assume equal SDs (its degrees of \
             freedom are usually not whole numbers).",
        );
    } else {
        s.note(
            "var.equal = TRUE : test t de Student, qui suppose des écarts-types égaux dans les \
             deux groupes.",
            "var.equal = TRUE: Student's t test, which assumes equal SDs in both groups.",
        );
    }
    s.code(&format!(
        "test <- t.test({x}, {y}, {args}, alternative = \"{alt}\", conf.level = {conf})\nprint(test)"
    ));
    two_sided_ci(ctx, s, &format!("t.test({x}, {y}, {args}, conf.level = {conf})"));
    s.code(
        "results$p <- test$p.value\nresults$t <- unname(test$statistic)\nresults$df <- \
         unname(test$parameter)\nresults$mean_a <- mean(a)\nresults$mean_b <- mean(b)",
    );
    if log {
        s.code(&format!(
            "results$ratio <- 10^(mean({x}) - mean({y}))\nresults$ci_lo <- 10^ci[1]\nresults$ci_hi \
             <- 10^ci[2]"
        ));
    } else {
        s.code(
            "results$diff <- mean(b) - mean(a)\nresults$se <- test$stderr\nresults$ci_lo <- \
             ci[1]\nresults$ci_hi <- ci[2]",
        );
    }
    r2_code(s, "R² (êta carré)", "R squared (eta squared)");
    s.check("P value", "results$p", p);
    s.check("t", "results$t", cell(find(rows, "t"), 0));
    s.check("df", "results$df", cell(find(rows, "df"), 0));
    s.check("Mean of column A", "results$mean_a", cell(find_prefix(rows, "Mean of column A"), 0));
    s.check("Mean of column B", "results$mean_b", cell(find_prefix(rows, "Mean of column B"), 0));
    let cl = ctx.ci_label();
    let (lo, hi) = interval(find(rows, &cl), 0);
    if log {
        s.check(
            "Ratio of geometric means (B/A)",
            "results$ratio",
            cell(find(rows, "Ratio of geometric means (B/A)"), 0),
        );
    } else {
        let d = cell(find(rows, "Difference between means (B - A)"), 0);
        s.check("Difference between means (B - A)", "results$diff", d);
        s.check(
            "SEM of the difference",
            "results$se",
            cell(find(rows, "SEM of the difference"), 0),
        );
    }
    s.check(format!("{cl}, lower limit"), "results$ci_lo", lo);
    s.check(format!("{cl}, upper limit"), "results$ci_hi", hi);
    s.check(
        "R squared (eta squared)",
        "results$r2",
        cell(find(rows, "R squared (eta squared)"), 0),
    );
    if !log {
        effect_size(ctx, s, false);
        tost(ctx, s, &format!("t.test({x}, {y}, {args}"));
    }
    emit_f_test(ctx, s, x, y);
}

/// Emits a paired (or ratio paired) t test, pairing correlation and checks.
fn paired_t(ctx: &Ctx<'_>, s: &mut Script, rows: Rows<'_>, p: Expected, log: bool, rel_logs: bool) {
    let conf = rnum(ctx.conf());
    let alt = ctx.alternative();
    if log {
        s.section("Logarithmes", "Logarithms");
        s.note(
            "Le test t apparié sur les rapports porte sur les différences des logarithmes \
             décimaux, log10(B) − log10(A) = log10(B/A) : 10^moyenne est la moyenne \
             géométrique des rapports B/A.",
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
        "paired = TRUE : le test porte sur les différences de chaque paire.",
        "paired = TRUE: the test works on the difference within each pair.",
    );
    s.code(&format!(
        "d <- {x} - {y}\ntest <- t.test({x}, {y}, paired = TRUE, alternative = \"{alt}\", \
         conf.level = {conf})\nprint(test)"
    ));
    two_sided_ci(ctx, s, &format!("t.test({x}, {y}, paired = TRUE, conf.level = {conf})"));
    s.code(
        "results$p <- test$p.value\nresults$t <- unname(test$statistic)\nresults$df <- \
         unname(test$parameter)\nresults$n_pairs <- length(d)",
    );
    if log {
        s.code("results$ratio <- 10^mean(d)\nresults$ci_lo <- 10^ci[1]\nresults$ci_hi <- 10^ci[2]");
    } else {
        s.code(
            "results$mean_diff <- mean(d)\nresults$sd_diff <- sd(d)\nresults$se <- sd(d) / \
             sqrt(length(d))\nresults$ci_lo <- ci[1]\nresults$ci_hi <- ci[2]",
        );
    }
    r2_code(s, "R² (êta carré partiel)", "R squared (partial eta squared)");
    s.check("P value", "results$p", p);
    s.check("t", "results$t", cell(find(rows, "t"), 0));
    s.check("df", "results$df", cell(find(rows, "df"), 0));
    s.check("Number of pairs", "results$n_pairs", cell(find(rows, "Number of pairs"), 0));
    let cl = ctx.ci_label();
    let (lo, hi) = interval(find(rows, &cl), 0);
    if log {
        s.check(
            "Geometric mean of ratios (B/A)",
            "results$ratio",
            cell(find(rows, "Geometric mean of ratios (B/A)"), 0),
        );
    } else {
        s.check(
            "Mean of differences (B - A)",
            "results$mean_diff",
            cell(find(rows, "Mean of differences (B - A)"), 0),
        );
        s.check("SD of differences", "results$sd_diff", cell(find(rows, "SD of differences"), 0));
        s.check("SEM of differences", "results$se", cell(find(rows, "SEM of differences"), 0));
    }
    s.check(format!("{cl}, lower limit"), "results$ci_lo", lo);
    s.check(format!("{cl}, upper limit"), "results$ci_hi", hi);
    s.check(
        "R squared (partial eta squared)",
        "results$r2",
        cell(find(rows, "R squared (partial eta squared)"), 0),
    );
    if !log {
        effect_size(ctx, s, true);
        tost(ctx, s, &format!("t.test({x}, {y}, paired = TRUE"));
    }
    let pr = ctx.book.section("Results", "Effectiveness of the pairing");
    if !pr.is_empty() {
        s.section("Efficacité de l'appariement", "Effectiveness of the pairing");
        s.note(
            "Corrélation de Pearson entre A et B, avec la P unilatérale (alternative = \
             \"greater\") : une corrélation positive montre que l'appariement est utile.",
            "Pearson correlation between A and B, with the one-tailed P value (alternative = \
             \"greater\"): a positive correlation shows that the pairing helps.",
        );
        s.code(&format!(
            "pairing <- cor.test({y}, {x}, alternative = \"greater\")\nresults$pair_r <- \
             unname(pairing$estimate)\nresults$pair_p <- pairing$p.value"
        ));
        s.check(
            "Correlation coefficient (r)",
            "results$pair_r",
            cell(find(pr, "Correlation coefficient (r)"), 0),
        );
        s.check(
            "One-tailed P value (pairing)",
            "results$pair_p",
            cell(find(pr, "One-tailed P value"), 0),
        );
    }
}

/// Logarithms of the two groups (relative to the first value of A for close values).
fn log_code(s: &mut Script, rel_logs: bool) {
    if rel_logs {
        log10_rel_function(s);
        s.code("la <- log10_rel(a, a[1])\nlb <- log10_rel(b, a[1])");
    } else {
        s.code("la <- log10(a)\nlb <- log10(b)");
    }
}

/// Two-sided interval of a test, whatever its alternative.
fn two_sided_ci(ctx: &Ctx<'_>, s: &mut Script, call: &str) {
    if ctx.alternative() == "two.sided" {
        s.code("ci <- test$conf.int");
    } else {
        s.note(
            "Variance donne l'intervalle de confiance bilatéral, même pour un test \
             unilatéral : on le calcule avec l'alternative bilatérale.",
            "Variance gives the two-sided confidence interval, even for a one-tailed test: \
             it is computed with the two-sided alternative.",
        );
        s.code(&format!("ci <- {call}$conf.int"));
    }
}

/// Emits R² computed from the t statistic and its degrees of freedom.
fn r2_code(s: &mut Script, fr: &str, en: &str) {
    s.note(&format!("{fr} = t² / (t² + ddl)."), &format!("{en} = t² / (t² + df)."));
    s.code("results$r2 <- results$t^2 / (results$t^2 + results$df)");
}

/// Effect size: Cohen's d (or dz), Hedges' g and its approximate interval.
fn effect_size(ctx: &Ctx<'_>, s: &mut Script, paired: bool) {
    let rows = ctx.book.section("Results", "Effect size");
    if rows.is_empty() {
        return;
    }
    s.section("Taille d'effet", "Effect size");
    if paired {
        s.note(
            "dz de Cohen = moyenne des différences / écart-type des différences ; gz de Hedges \
             = dz × J, avec J = 1 − 3 / (4 ddl − 1) qui corrige le biais des petits \
             échantillons ; intervalle approché de g (Hedges et Olkin, 1985).",
            "Cohen's dz = mean of the differences / SD of the differences; Hedges' gz = \
             dz × J, with J = 1 − 3 / (4 df − 1) correcting the bias of small samples; \
             approximate interval of g (Hedges and Olkin, 1985).",
        );
        s.code(&fill(
            r"n <- length(d)
results$cohen_d <- mean(d) / sd(d)
results$hedges_g <- results$cohen_d * (1 - 3 / (4 * (n - 1) - 1))
se_g <- sqrt(1 / n + results$hedges_g^2 / (2 * n))",
            &[],
        ));
    } else {
        s.note(
            "d de Cohen = différence des moyennes / écart-type commun ; g de Hedges = d × J, \
             avec J = 1 − 3 / (4 ddl − 1) qui corrige le biais des petits échantillons ; \
             intervalle approché de g (Hedges et Olkin, 1985).",
            "Cohen's d = difference of the means / pooled SD; Hedges' g = d × J, with \
             J = 1 − 3 / (4 df − 1) correcting the bias of small samples; approximate interval \
             of g (Hedges and Olkin, 1985).",
        );
        s.code(
            r"na <- length(a); nb <- length(b); df_e <- na + nb - 2
sd_pooled <- sqrt(((na - 1) * var(a) + (nb - 1) * var(b)) / df_e)
results$cohen_d <- (mean(b) - mean(a)) / sd_pooled
results$hedges_g <- results$cohen_d * (1 - 3 / (4 * df_e - 1))
se_g <- sqrt((na + nb) / (na * nb) + results$hedges_g^2 / (2 * (na + nb)))",
        );
    }
    s.code(&format!(
        "z <- qnorm(0.5 + {} / 2)\nresults$g_ci_lo <- results$hedges_g - z * se_g\nresults$g_ci_hi \
         <- results$hedges_g + z * se_g",
        rnum(ctx.conf())
    ));
    if paired {
        s.check(
            "Cohen's dz",
            "results$cohen_d",
            cell(find(rows, "Cohen's dz (mean / SD of differences)"), 0),
        );
        s.check("Hedges' gz", "results$hedges_g", cell(find(rows, "Hedges' gz"), 0));
    } else {
        s.check(
            "Cohen's d",
            "results$cohen_d",
            cell(find(rows, "Cohen's d (difference / pooled SD)"), 0),
        );
        s.check("Hedges' g", "results$hedges_g", cell(find(rows, "Hedges' g"), 0));
    }
    let (lo, hi) = interval(find_suffix(rows, " of g (approximate)"), 0);
    s.check("CI of g, lower limit", "results$g_ci_lo", lo);
    s.check("CI of g, upper limit", "results$g_ci_hi", hi);
}

/// Equivalence test by two one-sided t tests. `call` is the beginning of the call to
/// `t.test()`, without its closing parenthesis.
fn tost(ctx: &Ctx<'_>, s: &mut Script, call: &str) {
    let rows = ctx.book.section("Results", "Equivalence test (TOST)");
    if rows.is_empty() {
        return;
    }
    let margin = rnum(ctx.params.f64("equivalence", 0.0));
    let alpha = rnum(ctx.params.f64("alpha", 0.05));
    s.section("Test d'équivalence (TOST)", "Equivalence test (TOST)");
    s.note(
        &format!(
            "Deux tests t unilatéraux (Schuirmann, 1987) avec la marge ± {margin} : la \
             différence B − A est jugée équivalente à 0 si les deux P sont inférieures à \
             alpha = {alpha}, c'est-à-dire si l'intervalle à 100(1 − 2 alpha) % est compris \
             entre les marges."
        ),
        &format!(
            "Two one-sided t tests (Schuirmann, 1987) with the margin ± {margin}: the \
             difference B − A is declared equivalent to 0 when both P values are below \
             alpha = {alpha}, that is when the 100(1 − 2 alpha)% interval lies within the \
             margins."
        ),
    );
    s.code(&fill(
        r#"margin <- @margin@
results$tost_p_low <- @call@, mu = -margin, alternative = "greater")$p.value
results$tost_p_high <- @call@, mu = margin, alternative = "less")$p.value
results$tost_p <- max(results$tost_p_low, results$tost_p_high)
tost_ci <- @call@, conf.level = 1 - 2 * @alpha@)$conf.int
results$tost_ci_lo <- tost_ci[1]
results$tost_ci_hi <- tost_ci[2]"#,
        &[("margin", &margin), ("call", call), ("alpha", &alpha)],
    ));
    s.check(
        "TOST: P value (difference > -margin)",
        "results$tost_p_low",
        cell(find_prefix(rows, "P value (difference >"), 0),
    );
    s.check(
        "TOST: P value (difference < margin)",
        "results$tost_p_high",
        cell(find_prefix(rows, "P value (difference <"), 0),
    );
    s.check(
        "TOST P value (larger of the two)",
        "results$tost_p",
        cell(find(rows, "TOST P value (larger of the two)"), 0),
    );
    let (lo, hi) = interval(find_suffix(rows, " of the difference"), 0);
    s.check("TOST interval, lower limit", "results$tost_ci_lo", lo);
    s.check("TOST interval, upper limit", "results$tost_ci_hi", hi);
}

/// R function of the signed rank test (paired Wilcoxon test, one-sample Wilcoxon test).
pub fn signed_rank_function(s: &mut Script) {
    s.note(
        "Test des rangs signés de Wilcoxon sur x − mu, tel que Variance le documente : avec \
         la méthode de Wilcoxon (pratt = FALSE), les différences nulles sont écartées avant le \
         classement ; avec celle de Pratt, elles sont classées mais ne comptent dans aucune des \
         deux sommes. La P est exacte sans ex aequo ni zéro jusqu'à 50 différences ; sinon \
         c'est l'approximation normale corrigée des ex aequo, sans correction de continuité. \
         L'estimation de Hodges-Lehmann est la médiane des moyennes de Walsh (moyennes de \
         toutes les paires de différences) ; son intervalle est formé de deux de ces moyennes, \
         de rangs k + 1 et m − k, avec k tiré de l'approximation normale.",
        "Wilcoxon signed rank test of x − mu, as Variance documents it: with Wilcoxon's \
         method (pratt = FALSE), the zero differences are discarded before ranking; with \
         Pratt's, they are ranked but count in neither sum. The P value is exact without ties \
         or zeros up to 50 differences; otherwise it is the normal approximation corrected for \
         ties, without continuity correction. The Hodges-Lehmann estimate is the median of the \
         Walsh averages (averages of every pair of differences); its interval is made of two of \
         these averages, of ranks k + 1 and m − k, with k from the normal approximation.",
    );
    let pratt_note = s
        .tr(
            "Pratt : moyenne et variance de la somme des rangs positifs quand n0 rangs sont des zéros.",
            "Pratt: mean and variance of the sum of positive ranks when n0 ranks are zeros.",
        )
        .to_string();
    s.code(&fill(
        r#"signed_rank <- function(x, mu, pratt, alternative, conf) {
  d <- x - mu
  used <- if (pratt) d else d[d != 0]
  if (length(used) == 0) stop("all differences are zero")
  r <- rank(abs(used))
  w_pos <- sum(r[used > 0])
  w_neg <- sum(r[used < 0])
  n0 <- sum(used == 0)
  exact <- !anyDuplicated(abs(used)) && n0 == 0 && length(used) <= 50
  if (exact || !pratt) {
    p <- wilcox.test(used, mu = 0, alternative = alternative, exact = exact,
                     correct = FALSE)$p.value
  } else {
    # @pratt@
    n <- length(used)
    ties <- table(abs(used))
    mean_w <- (n * (n + 1) - n0 * (n0 + 1)) / 4
    var_w <- (n * (n + 1) * (2 * n + 1) - n0 * (n0 + 1) * (2 * n0 + 1)) / 24 -
      sum(ties^3 - ties) / 48
    z <- (w_pos - mean_w) / sqrt(var_w)
    p <- switch(alternative,
                two.sided = min(1, 2 * pnorm(-abs(z))),
                greater = pnorm(z, lower.tail = FALSE),
                less = pnorm(z))
  }
  n <- length(d)
  walsh <- outer(d, d, "+") / 2
  walsh <- sort(walsh[upper.tri(walsh, diag = TRUE)])
  m <- length(walsh)
  k <- floor(n * (n + 1) / 4 - qnorm(0.5 + conf / 2) * sqrt(n * (n + 1) * (2 * n + 1) / 24))
  k <- min(max(k, 0), m - 1)
  list(p = p, exact = as.numeric(exact), w_pos = w_pos, w_neg = w_neg, w = w_pos - w_neg,
       median = median(d), hl = median(walsh) + mu,
       hl_lo = walsh[k + 1] + mu, hl_hi = walsh[m - k] + mu)
}"#,
        &[("pratt", &pratt_note)],
    ));
}

/// Emits the paired Wilcoxon signed-rank test and its Hodges-Lehmann checks.
fn wilcoxon_paired(ctx: &Ctx<'_>, s: &mut Script, rows: Rows<'_>, p: Expected) {
    let pratt = ctx.params.bool("pratt", false);
    s.section("Test de Wilcoxon pour données appariées", "Wilcoxon signed-rank test (paired)");
    signed_rank_function(s);
    s.blank();
    s.note("Le test porte sur les différences B − A.", "The test works on the differences B − A.");
    s.code(&format!(
        "d <- b - a\nw <- signed_rank(d, 0, pratt = {}, alternative = \"{}\", conf = {})\nstr(w)",
        if pratt { "TRUE" } else { "FALSE" },
        ctx.alternative(),
        rnum(ctx.conf())
    ));
    s.code(
        "results$p <- w$p\nresults$exact <- w$exact\nresults$w_pos <- w$w_pos\nresults$w_neg <- \
         w$w_neg\nresults$w <- w$w\nresults$n_pairs <- length(d)\nresults$median <- \
         w$median\nresults$hl <- w$hl\nresults$hl_ci_lo <- w$hl_lo\nresults$hl_ci_hi <- w$hl_hi",
    );
    s.check("P value", "results$p", p);
    let exact = crate::book::text(find(rows, "P value method"), 0)
        .map_or(Expected::Missing, |t| Expected::Value(if t == "Exact" { 1.0 } else { 0.0 }));
    s.check("Exact P value (1 = yes, 0 = approximation)", "results$exact", exact);
    let sums = find(rows, "Positive and negative rank sums");
    s.check("Sum of positive ranks", "results$w_pos", text_number(sums, 0, 0, None));
    s.check(
        "Sum of negative ranks (shown negative)",
        "-results$w_neg",
        text_number(sums, 0, 1, None),
    );
    s.check("W (signed rank sum)", "results$w", cell(find(rows, "W (signed rank sum)"), 0));
    s.check("Number of pairs", "results$n_pairs", cell(find(rows, "Number of pairs"), 0));
    let med = ctx.book.section("Results", "Median of differences");
    s.check("Median of differences", "results$median", cell(find(med, "Median"), 0));
    s.check("Hodges-Lehmann estimate", "results$hl", cell(find(med, "Hodges-Lehmann estimate"), 0));
    let (lo, hi) = interval(find(med, &ctx.ci_label()), 0);
    s.check("Hodges-Lehmann interval, lower limit", "results$hl_ci_lo", lo);
    s.check("Hodges-Lehmann interval, upper limit", "results$hl_ci_hi", hi);
}

/// Emits the Mann-Whitney rank-sum test and optional Hodges-Lehmann estimate.
fn mann_whitney(ctx: &Ctx<'_>, s: &mut Script, rows: Rows<'_>, p: Expected) {
    let conf = rnum(ctx.conf());
    let correct = if ctx.params.bool("continuity", false) { "TRUE" } else { "FALSE" };
    s.section("Test de Mann-Whitney", "Mann-Whitney test");
    s.note(
        "Test de la somme des rangs (wilcox.test). Variance calcule la P exacte quand il n'y \
         a pas d'ex aequo et que chaque groupe a au plus 50 valeurs ; sinon l'approximation \
         normale ajustée pour les ex aequo. Le réglage correct s'applique à l'approximation.",
        "Rank sum test (wilcox.test). Variance computes the exact P value when there are no \
         ties and each group has at most 50 values; otherwise the normal approximation \
         adjusted for ties. The correct setting applies to the approximation.",
    );
    s.code(&format!(
        "na <- length(a); nb <- length(b)\nexact <- !anyDuplicated(c(a, b)) && na <= 50 && nb <= \
         50\ntest <- wilcox.test(b, a, alternative = \"{}\", exact = exact, correct = {correct})\nprint(test)",
        ctx.alternative()
    ));
    s.note(
        "Sommes des rangs de chaque groupe (rangs de toutes les valeurs réunies) et U = la \
         plus petite des deux statistiques U.",
        "Rank sum of each group (ranks of all the values together) and U = the smaller of the \
         two U statistics.",
    );
    s.code(
        r"ranks <- rank(c(a, b))
results$p <- test$p.value
results$exact <- as.numeric(exact)
results$rank_sum_a <- sum(ranks[seq_len(na)])
results$rank_sum_b <- sum(ranks[na + seq_len(nb)])
u_a <- results$rank_sum_a - na * (na + 1) / 2
results$u <- min(u_a, na * nb - u_a)
results$median_a <- median(a)
results$median_b <- median(b)
results$median_diff <- median(b) - median(a)",
    );
    s.check("P value", "results$p", p);
    let exact = crate::book::text(find(rows, "P value method"), 0)
        .map_or(Expected::Missing, |t| Expected::Value(if t == "Exact" { 1.0 } else { 0.0 }));
    s.check("Exact P value (1 = yes, 0 = approximation)", "results$exact", exact);
    let sums = find(rows, "Rank sums (A, B)");
    s.check("Rank sum of A", "results$rank_sum_a", text_number(sums, 0, 0, None));
    s.check("Rank sum of B", "results$rank_sum_b", text_number(sums, 0, 1, None));
    s.check("Mann-Whitney U", "results$u", cell(find(rows, "Mann-Whitney U"), 0));
    s.check(
        "Median of column A",
        "results$median_a",
        cell(find_prefix(rows, "Median of column A"), 0),
    );
    s.check(
        "Median of column B",
        "results$median_b",
        cell(find_prefix(rows, "Median of column B"), 0),
    );
    s.check(
        "Difference: Actual (B - A)",
        "results$median_diff",
        cell(find(rows, "Difference: Actual (B - A)"), 0),
    );
    if find(rows, "Hodges-Lehmann difference").is_some() {
        s.section("Estimation de Hodges-Lehmann", "Hodges-Lehmann estimate");
        s.note(
            "Médiane de toutes les différences b − a entre une valeur de B et une valeur de A. \
             Son intervalle (méthode du guide) est formé des différences triées de rangs k + 1 \
             et m − k, avec k = partie entière de na·nb/2 − z·√(na·nb·(na + nb + 1)/12). \
             wilcox.test(conf.int = TRUE) calcule un autre intervalle (quantiles exacts ou \
             recherche numérique).",
            "Median of all the differences b − a between a value of B and a value of A. Its \
             interval (method of the guide) is made of the sorted differences of ranks k + 1 \
             and m − k, with k = integer part of na·nb/2 − z·√(na·nb·(na + nb + 1)/12). \
             wilcox.test(conf.int = TRUE) computes another interval (exact quantiles or a \
             numerical search).",
        );
        s.code(&format!(
            r#"dd <- sort(as.vector(outer(b, a, "-")))
m <- length(dd)
k <- floor(na * nb / 2 - qnorm(0.5 + {conf} / 2) * sqrt(na * nb * (na + nb + 1) / 12))
k <- min(max(k, 0), m - 1)
results$hl <- median(dd)
results$hl_ci_lo <- dd[k + 1]
results$hl_ci_hi <- dd[m - k]"#
        ));
        s.check(
            "Hodges-Lehmann difference",
            "results$hl",
            cell(find(rows, "Hodges-Lehmann difference"), 0),
        );
        let (lo, hi) = interval(find(rows, &ctx.ci_label()), 0);
        s.check("Hodges-Lehmann interval, lower limit", "results$hl_ci_lo", lo);
        s.check("Hodges-Lehmann interval, upper limit", "results$hl_ci_hi", hi);
    }
}

/// Emits the two-sample Kolmogorov-Smirnov test with Stephens' P-value approximation.
fn kolmogorov_smirnov(s: &mut Script, rows: Rows<'_>, p: Expected) {
    s.section("Test de Kolmogorov-Smirnov", "Kolmogorov-Smirnov test");
    s.note(
        "D = plus grand écart entre les deux fonctions de répartition empiriques (ks.test). La \
         P est celle de la loi asymptotique avec la correction de Stephens, comme le décrit le \
         guide : λ = (√ne + 0,12 + 0,11/√ne)·D, ne = na·nb/(na + nb). ks.test() donne une P \
         exacte ou asymptotique sans cette correction.",
        "D = largest distance between the two empirical distribution functions (ks.test). The \
         P value is that of the asymptotic distribution with Stephens' correction, as the guide \
         describes: λ = (√ne + 0.12 + 0.11/√ne)·D, ne = na·nb/(na + nb). ks.test() gives an \
         exact or asymptotic P value without this correction.",
    );
    s.code(
        r#"na <- length(a); nb <- length(b)
ks <- suppressWarnings(ks.test(a, b, exact = FALSE))
results$d <- unname(ks$statistic)
ne <- na * nb / (na + nb)
lambda <- (sqrt(ne) + 0.12 + 0.11 / sqrt(ne)) * results$d
j <- 1:200
results$p <- if (lambda < 0.2) 1 else
  min(1, max(0, 2 * sum((-1)^(j - 1) * exp(-2 * j^2 * lambda^2))))
results$median_diff <- median(b) - median(a)
print(results[c("d", "p")])"#,
    );
    s.check("P value", "results$p", p);
    s.check("Kolmogorov-Smirnov D", "results$d", cell(find(rows, "Kolmogorov-Smirnov D"), 0));
    s.check(
        "Difference between medians (B - A)",
        "results$median_diff",
        cell(find(rows, "Difference between medians (B - A)"), 0),
    );
}

/// Exports an unpaired parametric t test entered as summary statistics (`Mean`, `SD`, `N`).
fn export_summary(
    ctx: &Ctx<'_>,
    ga: &variance_analysis::input::Group,
    gb: &variance_analysis::input::Group,
) -> Export {
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Group".into(), "Mean".into(), "SD".into(), "N".into()]);
    for g in [ga, gb] {
        csv.line(&[
            Field::Text(&g.name),
            Field::Num(Some(g.summary.mean)),
            Field::Num(Some(g.summary.sd)),
            Field::Num(Some(g.summary.n)),
        ]);
    }
    let data = csv.finish();
    let welch = ctx.s("variances", "equal") == "welch";
    let alt = ctx.alternative();
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Données résumées (moyenne, écart-type, effectif) des deux groupes comparés.",
            "Summary data (mean, standard deviation, sample size) of the two compared groups.",
        ),
    );
    s.section(
        if welch {
            "Test t de Welch (données résumées)"
        } else {
            "Test t non apparié (données résumées)"
        },
        if welch { "Welch's t test (summary data)" } else { "Unpaired t test (summary data)" },
    );
    s.code(&fill(
        r#"ma <- data$Mean[1]; sa <- data$SD[1]; na <- data$N[1]
mb <- data$Mean[2]; sb <- data$SD[2]; nb <- data$N[2]
va <- sa^2; vb <- sb^2
diff <- mb - ma
if (@welch@) {
  se <- sqrt(va / na + vb / nb)
  df <- (va / na + vb / nb)^2 / ((va / na)^2 / (na - 1) + (vb / nb)^2 / (nb - 1))
} else {
  df <- na + nb - 2
  sp2 <- ((na - 1) * va + (nb - 1) * vb) / df
  se <- sqrt(sp2 * (1 / na + 1 / nb))
}
t_stat <- diff / se
p_val <- switch("@alt@",
                two.sided = 2 * pt(-abs(t_stat), df),
                greater = pt(t_stat, df, lower.tail = FALSE),
                less = pt(t_stat, df))
t_crit <- qt(0.5 + @conf@ / 2, df)
results <- list(
  p = p_val, t = t_stat, df = df, mean_a = ma, mean_b = mb, diff = diff, se = se,
  ci_lo = diff - t_crit * se, ci_hi = diff + t_crit * se,
  r2 = t_stat^2 / (t_stat^2 + df), n_a = na, n_b = nb
)"#,
        &[("welch", if welch { "TRUE" } else { "FALSE" }), ("alt", alt), ("conf", &conf)],
    ));
    emit_summary_checks(ctx, &mut s, &conf);
    let title = if welch {
        ctx.tr(
            "Comparaison de deux groupes — test t de Welch",
            "Two-group comparison — Welch's t test",
        )
    } else {
        ctx.tr(
            "Comparaison de deux groupes — test t non apparié",
            "Two-group comparison — unpaired t test",
        )
    };
    ctx.finish(s, title.to_string(), CH_GROUPS, data)
}

/// Checks core t-test, effect-size, TOST, variance-test, and sample-size rows for summary input.
fn emit_summary_checks(ctx: &Ctx<'_>, s: &mut Script, conf: &str) {
    let rows = ctx.book.rows("Results");
    s.check("P value", "results$p", cell(find(rows, "P value"), 0));
    s.check("t", "results$t", cell(find(rows, "t"), 0));
    s.check("df", "results$df", cell(find(rows, "df"), 0));
    s.check("Mean of column A", "results$mean_a", cell(find_prefix(rows, "Mean of column A"), 0));
    s.check("Mean of column B", "results$mean_b", cell(find_prefix(rows, "Mean of column B"), 0));
    s.check(
        "Difference between means (B - A)",
        "results$diff",
        cell(find(rows, "Difference between means (B - A)"), 0),
    );
    s.check("SEM of the difference", "results$se", cell(find(rows, "SEM of the difference"), 0));
    let cl = ctx.ci_label();
    let (lo, hi) = interval(find(rows, &cl), 0);
    s.check(format!("{cl}, lower limit"), "results$ci_lo", lo);
    s.check(format!("{cl}, upper limit"), "results$ci_hi", hi);
    s.check(
        "R squared (eta squared)",
        "results$r2",
        cell(find(rows, "R squared (eta squared)"), 0),
    );
    emit_summary_extras(ctx, s, conf);
    let data_rows = ctx.book.section("Results", "Sample sizes");
    s.check(
        "Sample size, column A",
        "results$n_a",
        cell(find_prefix(data_rows, "Sample size, column A"), 0),
    );
    s.check(
        "Sample size, column B",
        "results$n_b",
        cell(find_prefix(data_rows, "Sample size, column B"), 0),
    );
}

/// Emits effect size, TOST and variance F test checks for summary-data t tests.
fn emit_summary_extras(ctx: &Ctx<'_>, s: &mut Script, conf: &str) {
    let eff = ctx.book.section("Results", "Effect size");
    if !eff.is_empty() {
        s.code(&format!(
            r"df_e <- na + nb - 2
sd_pooled <- sqrt(((na - 1) * va + (nb - 1) * vb) / df_e)
results$cohen_d <- diff / sd_pooled
results$hedges_g <- results$cohen_d * (1 - 3 / (4 * df_e - 1))
se_g <- sqrt((na + nb) / (na * nb) + results$hedges_g^2 / (2 * (na + nb)))
z_g <- qnorm(0.5 + {conf} / 2)
results$g_ci_lo <- results$hedges_g - z_g * se_g
results$g_ci_hi <- results$hedges_g + z_g * se_g"
        ));
        s.check(
            "Cohen's d",
            "results$cohen_d",
            cell(find(eff, "Cohen's d (difference / pooled SD)"), 0),
        );
        s.check("Hedges' g", "results$hedges_g", cell(find(eff, "Hedges' g"), 0));
        let (lo, hi) = interval(find_suffix(eff, " of g (approximate)"), 0);
        s.check("CI of g, lower limit", "results$g_ci_lo", lo);
        s.check("CI of g, upper limit", "results$g_ci_hi", hi);
    }
    let f_rows = ctx.book.section("Results", "F test of the variances");
    if !f_rows.is_empty() {
        s.code(
            r"if (vb >= va) { results$f_var <- vb / va; results$f_dfn <- nb - 1; results$f_dfd <- na - 1 } else {
  results$f_var <- va / vb; results$f_dfn <- na - 1; results$f_dfd <- nb - 1
}
results$p_f <- min(1, 2 * pf(results$f_var, results$f_dfn, results$f_dfd, lower.tail = FALSE))",
        );
        s.check("F (variances)", "results$f_var", cell(find(f_rows, "F"), 0));
        s.check("DFn", "results$f_dfn", cell(find(f_rows, "DFn"), 0));
        s.check("DFd", "results$f_dfd", cell(find(f_rows, "DFd"), 0));
        s.check("P value (F test)", "results$p_f", cell(find(f_rows, "P value"), 0));
    }
}
