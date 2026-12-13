//! One-way ANOVA: ordinary, on logarithms, Brown-Forsythe and Welch, repeated measures,
//! mixed-effects model, Kruskal-Wallis and Friedman tests, multiple comparisons, linear trend.

use super::mc::{
    PairsCheck, adjust_expr, adjust_functions, adjust_note, check_pairs, compare_pairs_function,
};
use super::{
    CH_GROUPS, Ctx, close_values, column_values, log10_rel_function, need_raw_values, row_values,
    trim_rows,
};
use crate::book::{Rows, cell, find};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};

/// Emits the data-preparation block: logarithms, rounding-noise rule, centering, `groups`, `long`.
fn emit_groups_block(
    s: &mut Script,
    names: &[String],
    cols: &[Vec<Option<f64>>],
    dist: &str,
    rel_logs: bool,
) {
    s.section("Les groupes", "The groups");
    s.code(&format!("columns <- {}\nresults <- list()", rstr_vec(names)));
    if dist == "lognormal" {
        s.note(
            "ANOVA sur les logarithmes : toutes les statistiques portent sur les logarithmes \
             décimaux des valeurs (positives).",
            "ANOVA on logarithms: every statistic works on the base-10 logarithms of the \
             (positive) values.",
        );
        if rel_logs {
            log10_rel_function(s);
            s.code(&format!(
                "log_ref <- {}[!is.na({})][1]\nfor (name in columns) data[[name]] <- \
                 log10_rel(data[[name]], log_ref)",
                super::col(&names[0]),
                super::col(&names[0])
            ));
        } else {
            s.code("for (name in columns) data[[name]] <- log10(data[[name]])");
        }
    }
    if dist != "nonparametric" {
        super::noise_rule(s, "unlist(data[columns])");
    }
    if dist == "normal" && super::offset_values(cols.iter().flatten().flatten()) {
        super::center_note(s);
        s.code(
            "center <- mean(unlist(data[columns]), na.rm = TRUE)\nfor (name in columns) \
             data[[name]] <- data[[name]] - center",
        );
    }
    s.note(
        "groups : les valeurs de chaque groupe, sans les valeurs manquantes ; long : les mêmes \
         valeurs dans un tableau à deux colonnes (valeur, groupe), la forme qu'attendent aov() \
         et kruskal.test().",
        "groups: the values of each group, without the missing values; long: the same values \
         in a two-column table (value, group), the form aov() and kruskal.test() expect.",
    );
    s.code(
        r"groups <- lapply(setNames(columns, columns), function(name) {
  x <- data[[name]]
  x[!is.na(x)]
})
long <- data.frame(value = unlist(groups, use.names = FALSE),
                   group = factor(rep(columns, lengths(groups)), levels = columns))",
    );
}

/// Exports a one-way ANOVA (or Kruskal-Wallis / Friedman) results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(RExportError::Data(
            "This analysis needs at least two data sets with values.".into(),
        ));
    }
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let paired = ctx.s("design", "unpaired") == "paired";
    let dist = ctx.s("distribution", "normal");
    let mut cols: Vec<Vec<Option<f64>>> = gs
        .iter()
        .map(|g| if paired { row_values(t, g.dataset) } else { column_values(t, g.dataset) })
        .collect();
    trim_rows(&mut cols);
    let rel_logs = dist == "lognormal" && close_values(cols.iter().flatten().flatten());
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let k = names.len();

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        if paired {
            (
                "Une colonne par groupe (traitement), une ligne par sujet ; une case vide est une \
                 valeur manquante (NA).",
                "One column per group (treatment), one row per subject; an empty cell is a \
                 missing value (NA).",
            )
        } else {
            (
                "Une colonne par groupe ; une case vide est une valeur manquante (NA).",
                "One column per group; an empty cell is a missing value (NA).",
            )
        },
    );
    emit_groups_block(&mut s, &names, &cols, &dist, rel_logs);

    let res = ctx.book.rows("ANOVA results");
    let title;
    if dist == "nonparametric" {
        if paired {
            title =
                ctx.tr("ANOVA à un facteur - test de Friedman", "One-way ANOVA - Friedman test");
            friedman(ctx, &mut s, res, k);
        } else if ctx.s("nonparam", "kruskal") == "jonckheere" {
            title = ctx.tr(
                "ANOVA à un facteur - test de Jonckheere-Terpstra",
                "One-way ANOVA - Jonckheere-Terpstra test",
            );
            jonckheere(ctx, &mut s, res);
        } else {
            title = ctx.tr(
                "ANOVA à un facteur - test de Kruskal-Wallis",
                "One-way ANOVA - Kruskal-Wallis test",
            );
            kruskal(ctx, &mut s, res);
        }
        return Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data));
    }
    let mixed = !ctx.book.section("ANOVA results", "Mixed-effects model (REML)").is_empty();
    if mixed {
        title = ctx.tr(
            "ANOVA à un facteur - modèle mixte (mesures répétées)",
            "One-way ANOVA - mixed-effects model (repeated measures)",
        );
        mixed_model(ctx, &mut s, k, &names);
    } else if paired {
        title =
            ctx.tr("ANOVA à un facteur - mesures répétées", "One-way ANOVA - repeated measures");
        repeated(ctx, &mut s, k);
    } else {
        title = if dist == "lognormal" {
            ctx.tr("ANOVA à un facteur sur les logarithmes", "One-way ANOVA on logarithms")
        } else {
            ctx.tr("ANOVA à un facteur", "One-way ANOVA")
        };
        ordinary(ctx, &mut s);
    }
    comparisons(ctx, &mut s, &names);
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}

/// Emits the unequal-variance Brown-Forsythe and Welch ANOVA sections when present.
fn emit_welch_bf(ctx: &Ctx<'_>, s: &mut Script) {
    let bf = ctx.book.section("ANOVA results", "Brown-Forsythe ANOVA test");
    let welch = ctx.book.section("ANOVA results", "Welch's ANOVA test");
    if bf.is_empty() && welch.is_empty() {
        return;
    }
    s.section("ANOVA de Brown-Forsythe et de Welch", "Brown-Forsythe and Welch ANOVA");
    s.note(
        "Ces deux tests ne supposent pas des écarts-types égaux ; ils utilisent les groupes \
         d'au moins deux valeurs (comme le précise le guide). Welch : oneway.test(var.equal \
         = FALSE). Brown-Forsythe : F* = Σ ni (moyenne i − moyenne générale)² / Σ (1 − \
         ni/N) si², avec les degrés de liberté de Satterthwaite au dénominateur.",
        "These two tests do not assume equal SDs; they use the groups of at least two values \
         (as the guide says). Welch: oneway.test(var.equal = FALSE). Brown-Forsythe: F* = \
         Σ ni (mean i − grand mean)² / Σ (1 − ni/N) si², with Satterthwaite's degrees of \
         freedom in the denominator.",
    );
    s.code(
        r"used <- groups[lengths(groups) >= 2]
long_used <- data.frame(value = unlist(used, use.names = FALSE),
                        group = factor(rep(names(used), lengths(used)), levels = names(used)))",
    );
    if !welch.is_empty() {
        s.code(
            r"welch <- oneway.test(value ~ group, data = long_used, var.equal = FALSE)
print(welch)
results$welch_f <- unname(welch$statistic)
results$welch_df1 <- unname(welch$parameter[1])
results$welch_df2 <- unname(welch$parameter[2])
results$welch_p <- welch$p.value",
        );
        s.check("Welch: W", "results$welch_f", cell(find(welch, "W"), 0));
        s.check("Welch: DFn", "results$welch_df1", cell(find(welch, "DFn"), 0));
        s.check("Welch: DFd", "results$welch_df2", cell(find(welch, "DFd"), 0));
        s.check("Welch: P value", "results$welch_p", cell(find(welch, "P value"), 0));
    }
    if !bf.is_empty() {
        s.code(
            r"nu <- lengths(used); vu <- sapply(used, var); N <- sum(nu)
cw <- (1 - nu / N) * vu
results$bf_f <- sum(nu * (sapply(used, mean) - mean(unlist(used)))^2) / sum(cw)
results$bf_df1 <- length(used) - 1
results$bf_df2 <- 1 / sum((cw / sum(cw))^2 / (nu - 1))
results$bf_p <- pf(results$bf_f, results$bf_df1, results$bf_df2, lower.tail = FALSE)",
        );
        s.check("Brown-Forsythe: F*", "results$bf_f", cell(find(bf, "F*"), 0));
        s.check("Brown-Forsythe: DFn", "results$bf_df1", cell(find(bf, "DFn"), 0));
        s.check("Brown-Forsythe: DFd", "results$bf_df2", cell(find(bf, "DFd"), 0));
        s.check("Brown-Forsythe: P value", "results$bf_p", cell(find(bf, "P value"), 0));
    }
}

/// Emits the Brown-Forsythe (median-centered Levene) and Bartlett variance tests when present.
fn emit_variance_tests(ctx: &Ctx<'_>, s: &mut Script) {
    let lev = ctx.book.section("ANOVA results", "Brown-Forsythe test (equal variances)");
    let bart = ctx.book.section("ANOVA results", "Bartlett's test");
    if !lev.is_empty() || !bart.is_empty() {
        s.section("Égalité des variances", "Equality of the variances");
    }
    if !lev.is_empty() {
        s.note(
            "Test de Brown-Forsythe : ANOVA sur les écarts absolus de chaque valeur à la \
             médiane de son groupe (le test de Levene centré sur la médiane, \
             car::leveneTest(center = median)).",
            "Brown-Forsythe test: ANOVA of the absolute deviations of each value from the median \
             of its group (Levene's test centered on the median, car::leveneTest(center = \
             median)).",
        );
        s.code(
            r#"deviation <- abs(long$value - ave(long$value, long$group, FUN = median))
levene <- anova(lm(deviation ~ long$group))
print(levene)
results$lev_f <- levene[1, "F value"]
results$lev_df1 <- levene[1, "Df"]
results$lev_df2 <- levene[2, "Df"]
results$lev_p <- levene[1, "Pr(>F)"]"#,
        );
        s.check("Brown-Forsythe test: F", "results$lev_f", cell(find(lev, "F"), 0));
        s.check("Brown-Forsythe test: DFn", "results$lev_df1", cell(find(lev, "DFn"), 0));
        s.check("Brown-Forsythe test: DFd", "results$lev_df2", cell(find(lev, "DFd"), 0));
        s.check("Brown-Forsythe test: P value", "results$lev_p", cell(find(lev, "P value"), 0));
    }
    if !bart.is_empty() {
        s.note(
            "Test de Bartlett sur les groupes d'au moins deux valeurs (bartlett.test).",
            "Bartlett's test on the groups of at least two values (bartlett.test).",
        );
        s.code(
            r"bartlett <- bartlett.test(groups[lengths(groups) >= 2])
print(bartlett)
results$bart_chi2 <- unname(bartlett$statistic)
results$bart_df <- unname(bartlett$parameter)
results$bart_p <- bartlett$p.value",
        );
        s.check(
            "Bartlett's statistic (corrected)",
            "results$bart_chi2",
            cell(find(bart, "Bartlett's statistic (corrected)"), 0),
        );
        s.check("Bartlett: DF", "results$bart_df", cell(find(bart, "DF"), 0));
        s.check("Bartlett: P value", "results$bart_p", cell(find(bart, "P value"), 0));
    }
}

/// Emits the test for linear trend across column ranks when present.
fn emit_linear_trend(ctx: &Ctx<'_>, s: &mut Script) {
    let trend = ctx.book.rows("Test for linear trend");
    if trend.is_empty() {
        return;
    }
    s.section("Test de tendance linéaire", "Test for linear trend");
    s.note(
        "Les groupes reçoivent les rangs 1, 2, 3… dans l'ordre des colonnes ; la somme des \
         carrés expliquée par la droite valeur ~ rang est testée contre le carré moyen \
         résiduel de l'ANOVA (F à 1 et ddl résiduels).",
        "The groups get the ranks 1, 2, 3… in the order of the columns; the sum of squares \
         explained by the line value ~ rank is tested against the residual mean square of \
         the ANOVA (F with 1 and the residual df).",
    );
    s.code(
        r#"score <- as.numeric(long$group)
trend_fit <- lm(value ~ score, data = long)
ss_trend <- clean(anova(trend_fit)["score", "Sum Sq"])
results$trend_slope <- unname(coef(trend_fit)["score"])
results$trend_r2 <- ss_trend / results$ss.total
results$trend_f <- ss_trend / mse
results$trend_p <- pf(results$trend_f, 1, df_err, lower.tail = FALSE)"#,
    );
    s.check("Trend: slope", "results$trend_slope", cell(find(trend, "Slope"), 0));
    s.check("Trend: R squared", "results$trend_r2", cell(find(trend, "R squared"), 0));
    s.check("Trend: F (1, DFd)", "results$trend_f", cell(find(trend, "F (1, DFd)"), 0));
    s.check("Trend: P value", "results$trend_p", cell(find(trend, "P value"), 0));
}

/// Emits ordinary one-way ANOVA, optional Welch/Brown-Forsythe, variance tests and linear trend.
fn ordinary(ctx: &Ctx<'_>, s: &mut Script) {
    s.section("ANOVA à un facteur", "One-way ANOVA");
    s.note(
        "aov() ajuste le modèle valeur ~ groupe ; summary() donne la table d'ANOVA (sommes des \
         carrés, ddl, carrés moyens, F, P). R² = SC entre groupes / SC totale.",
        "aov() fits the model value ~ group; summary() gives the ANOVA table (sums of squares, \
         df, mean squares, F, P). R squared = between-group SS / total SS.",
    );
    s.code(
        r#"fit <- aov(value ~ group, data = long)
anova_table <- summary(fit)[[1]]
print(anova_table)
results$ss.between <- clean(anova_table[1, "Sum Sq"])
results$df.between <- anova_table[1, "Df"]
results$ms.between <- results$ss.between / results$df.between
results$ss.within <- clean(anova_table[2, "Sum Sq"])
results$df.within <- anova_table[2, "Df"]
results$ms.within <- results$ss.within / results$df.within
results$f <- results$ms.between / results$ms.within
results$p <- pf(results$f, results$df.between, results$df.within, lower.tail = FALSE)
results$ss.total <- sum((long$value - mean(long$value))^2)
results$df.total <- nrow(long) - 1
results$r2 <- results$ss.between / results$ss.total
mse <- results$ms.within
df_err <- results$df.within"#,
    );
    let summary = ctx.book.section("ANOVA results", "ANOVA summary");
    s.check("F", "results$f", cell(find(summary, "F"), 0));
    s.check("P value", "results$p", cell(find(summary, "P value"), 0));
    s.check("R squared", "results$r2", cell(find(summary, "R squared"), 0));
    let at = ctx.book.rows("ANOVA table");
    for (label, tag) in
        [("Between groups", "between"), ("Within groups (residual)", "within"), ("Total", "total")]
    {
        let row = find(at, label);
        s.check(format!("{label}: SS"), format!("results$ss.{tag}"), cell(row, 0));
        s.check(format!("{label}: DF"), format!("results$df.{tag}"), cell(row, 1));
        if tag != "total" {
            s.check(format!("{label}: MS"), format!("results$ms.{tag}"), cell(row, 2));
        }
    }
    emit_welch_bf(ctx, s);
    emit_variance_tests(ctx, s);
    emit_linear_trend(ctx, s);
}

/// Emits complete-case repeated-measures one-way ANOVA with Geisser-Greenhouse epsilon.
fn repeated(ctx: &Ctx<'_>, s: &mut Script, k: usize) {
    let gg = ctx.s("sphericity", "gg") == "gg";
    s.section("ANOVA à mesures répétées", "Repeated measures ANOVA");
    s.note(
        "Seules les lignes complètes (un sujet mesuré dans tous les groupes) entrent dans \
         l'ANOVA à mesures répétées, qui est l'ANOVA à deux facteurs sans interaction valeur ~ \
         traitement + sujet.",
        "Only the complete rows (a subject measured in every group) enter the repeated \
         measures ANOVA, which is the two-way ANOVA without interaction value ~ treatment + \
         subject.",
    );
    s.code(&format!(
        r#"complete <- as.matrix(data[columns])
complete <- complete[complete.cases(complete), , drop = FALSE]
n <- nrow(complete); k <- {k}
long_rm <- data.frame(value = as.vector(complete),
                      treatment = factor(rep(columns, each = n), levels = columns),
                      subject = factor(rep(seq_len(n), k)))
fit <- aov(value ~ treatment + subject, data = long_rm)
anova_table <- summary(fit)[[1]]
print(anova_table)
ss_t <- clean(anova_table[1, "Sum Sq"])
ss_s <- clean(anova_table[2, "Sum Sq"])
ss_r <- clean(anova_table[3, "Sum Sq"])
df_t <- k - 1; df_s <- n - 1; df_r <- (n - 1) * (k - 1)
results$f <- (ss_t / df_t) / (ss_r / df_r)
results$subj_f <- (ss_s / df_s) / (ss_r / df_r)
results$subj_p <- pf(results$subj_f, df_s, df_r, lower.tail = FALSE)
results$r2 <- ss_t / (ss_t + ss_r)"#
    ));
    s.note(
        "ε de Geisser-Greenhouse, à partir de la matrice de covariance des groupes centrée en \
         lignes et en colonnes ; il est borné à [1/(k − 1) ; 1] et vaut 1, par convention, \
         quand cette matrice est nulle.",
        "Geisser-Greenhouse's ε, from the covariance matrix of the groups centered by rows and \
         by columns; it is bounded to [1/(k − 1); 1] and equals 1, by convention, when this \
         matrix vanishes.",
    );
    s.code(
        r"S <- cov(complete)
C <- S - outer(rowMeans(S), rep(1, k)) - outer(rep(1, k), colMeans(S)) + mean(S)
results$gg_eps <- if (sum(C^2) <= (64 * .Machine$double.eps)^2 * sum(S^2)) 1 else
  min(1, max(1 / (k - 1), sum(diag(C))^2 / ((k - 1) * sum(C^2))))",
    );
    if gg {
        s.note(
            "Sphéricité non supposée : la P est corrigée en multipliant les deux degrés de \
             liberté de F par ε.",
            "Sphericity not assumed: the P value is corrected by multiplying both degrees of \
             freedom of F by ε.",
        );
        s.code(
            "results$p <- pf(results$f, results$gg_eps * df_t, results$gg_eps * df_r, \
             lower.tail = FALSE)",
        );
    } else {
        s.note("Sphéricité supposée : pas de correction.", "Sphericity assumed: no correction.");
        s.code("results$p <- pf(results$f, df_t, df_r, lower.tail = FALSE)");
    }
    s.code(
        r"results$ss.treat <- ss_t; results$df.treat <- df_t; results$ms.treat <- ss_t / df_t
results$ss.subj <- ss_s; results$df.subj <- df_s; results$ms.subj <- ss_s / df_s
results$ss.resid <- ss_r; results$df.resid <- df_r; results$ms.resid <- ss_r / df_r
results$ss.total <- sum((long_rm$value - mean(long_rm$value))^2)
results$df.total <- n * k - 1
mse <- results$ms.resid
df_err <- df_r",
    );
    let main = ctx.book.section("ANOVA results", "Repeated measures ANOVA");
    s.check("F", "results$f", cell(find(main, "F"), 0));
    s.check("P value", "results$p", cell(find(main, "P value"), 0));
    s.check(
        "Geisser-Greenhouse's epsilon",
        "results$gg_eps",
        cell(find(main, "Geisser-Greenhouse's epsilon"), 0),
    );
    s.check("R squared", "results$r2", cell(find(main, "R squared"), 0));
    let m = ctx.book.section("ANOVA results", "Effectiveness of the matching");
    s.check("Matching: F", "results$subj_f", cell(find(m, "F"), 0));
    s.check("Matching: P value", "results$subj_p", cell(find(m, "P value"), 0));
    let at = ctx.book.rows("ANOVA table");
    for (label, tag) in [
        ("Between groups", "treat"),
        ("Between subjects (rows)", "subj"),
        ("Residual", "resid"),
        ("Total", "total"),
    ] {
        let row = find(at, label);
        s.check(format!("{label}: SS"), format!("results$ss.{tag}"), cell(row, 0));
        s.check(format!("{label}: DF"), format!("results$df.{tag}"), cell(row, 1));
        if tag != "total" {
            s.check(format!("{label}: MS"), format!("results$ms.{tag}"), cell(row, 2));
        }
    }
}

/// Emits the REML mixed-effects model (`lme4::lmer` or `nlme::gls`) for repeated measures.
fn mixed_model(ctx: &Ctx<'_>, s: &mut Script, k: usize, names: &[String]) {
    let cov = ctx.params.str("covariance", "cs");
    let use_nlme = matches!(cov, "ar1" | "diag" | "unstructured");
    s.package(if use_nlme { "nlme" } else { "lme4" });
    s.section("Modèle mixte (REML)", "Mixed-effects model (REML)");
    emit_mixed_note(s, cov);
    emit_mixed_fit_code(ctx, s, k, cov);
    let lrt_code = match cov {
        "cs" => {
            s.note(
                "Efficacité de l'appariement : test du rapport des vraisemblances restreintes du \
                 modèle avec et sans l'effet des sujets ; la P est divisée par deux, car la \
                 variance des sujets ne peut pas être négative (hypothèse testée à la limite de \
                 son domaine).",
                "Effectiveness of the matching: likelihood ratio test of the restricted \
                 likelihoods of the model with and without the subject effect; the P value is \
                 halved, since the variance of the subjects cannot be negative (hypothesis tested \
                 at the boundary of its range).",
            );
            "results$lrt_p <- 0.5 * pchisq(results$lrt_chi2, 1, lower.tail = FALSE)".to_string()
        }
        "random_slope" => "results$lrt_p <- pchisq(results$lrt_chi2, 3, lower.tail = FALSE)".into(),
        "random_slope_diag" => {
            "results$lrt_p <- pchisq(results$lrt_chi2, 2, lower.tail = FALSE)".into()
        }
        "ar1" => "results$lrt_p <- pchisq(results$lrt_chi2, 1, lower.tail = FALSE)".into(),
        "diag" => {
            format!("results$lrt_p <- pchisq(results$lrt_chi2, {}, lower.tail = FALSE)", k - 1)
        }
        _ => format!(
            "results$lrt_p <- pchisq(results$lrt_chi2, {}, lower.tail = FALSE)",
            k * (k + 1) / 2 - 1
        ),
    };
    s.code(&format!(
        "logLik_without <- as.numeric(logLik(lm(value ~ treatment, data = long_mm), REML = TRUE))\n\
         results$lrt_chi2 <- max(0, 2 * (results$reml_loglik - logLik_without))\n\
         {lrt_code}\n\
         mse <- results$var_resid\n\
         df_err <- results$mixed_df2"
    ));
    check_mixed_model(ctx, s, cov, names);
}

/// Writes the explanatory note for the chosen mixed-effects covariance structure.
fn emit_mixed_note(s: &mut Script, cov: &str) {
    let (fr, en) = match cov {
        "random_slope" => (
            "Modèle mixte avec intercept et pente aléatoires corrélés par sujet \
             (lme4::lmer, value ~ treatment + (1 + time | subject), REML = TRUE).",
            "Mixed-effects model with correlated random intercept and slope per subject \
             (lme4::lmer, value ~ treatment + (1 + time | subject), REML = TRUE).",
        ),
        "random_slope_diag" => (
            "Modèle mixte avec intercept et pente aléatoires indépendants par sujet \
             (lme4::lmer, value ~ treatment + (1 | subject) + (0 + time | subject), REML = TRUE).",
            "Mixed-effects model with uncorrelated random intercept and slope per subject \
             (lme4::lmer, value ~ treatment + (1 | subject) + (0 + time | subject), REML = TRUE).",
        ),
        "ar1" => (
            "Modèle mixte à corrélation autorégressive AR(1) intra-sujet ajusté par REML \
             (nlme::gls avec corAR1).",
            "Mixed-effects model with within-subject AR(1) correlation fitted by REML \
             (nlme::gls with corAR1).",
        ),
        "diag" => (
            "Modèle mixte à covariance diagonale hétérogène (une variance par occasion) ajusté \
             par REML (nlme::gls avec varIdent).",
            "Mixed-effects model with heterogeneous diagonal covariance (one variance per \
             occasion) fitted by REML (nlme::gls with varIdent).",
        ),
        "unstructured" => (
            "Modèle mixte à matrice de covariance intra-sujet non structurée ajusté par REML \
             (nlme::gls avec corSymm et varIdent).",
            "Mixed-effects model with unstructured within-subject covariance matrix fitted by \
             REML (nlme::gls with corSymm and varIdent).",
        ),
        _ => (
            "Toutes les valeurs sont utilisées, y compris celles des lignes incomplètes : modèle \
             valeur ~ traitement + (1 | sujet), ajusté par maximum de vraisemblance restreinte \
             (lme4::lmer). Comme le décrit le guide, F est le test de Wald des effets du \
             traitement, avec ddl = N − nombre de sujets − (k − 1) au dénominateur (lmerTest \
             utiliserait la méthode de Satterthwaite). La tolérance de l'optimisation est \
             resserrée pour retrouver tous les chiffres.",
            "Every value is used, including those of incomplete rows: model value ~ treatment + \
             (1 | subject), fitted by restricted maximum likelihood (lme4::lmer). As the guide \
             describes, F is the Wald test of the treatment effects, with df = N − number of \
             subjects − (k − 1) in the denominator (lmerTest would use Satterthwaite's method). \
             The tolerance of the optimization is tightened to get every digit.",
        ),
    };
    s.note(fr, en);
}

/// Returns the R snippet fitting the one-way mixed model for the selected covariance structure.
fn mixed_fit_snippet(cov: &str, k: usize) -> String {
    match cov {
        "cs" => {
            r#"fit <- lme4::lmer(value ~ treatment + (1 | subject), data = long_mm, REML = TRUE,
                  control = lme4::lmerControl(optimizer = "bobyqa",
                                              optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                                              check.nobs.vs.nlev = "ignore",
                                              check.nobs.vs.nRE = "ignore"))
print(summary(fit))
b <- lme4::fixef(fit)[-1]
V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE]
components <- as.data.frame(lme4::VarCorr(fit))
results$var_subject <- components$vcov[components$grp == "subject"]
results$var_resid <- sigma(fit)^2"#
                .to_string()
        }
        "random_slope" => r#"long_mm$time <- as.numeric(long_mm$treatment) - 1
fit <- suppressMessages(lme4::lmer(
  value ~ treatment + (1 + time | subject), data = long_mm, REML = TRUE,
  control = lme4::lmerControl(optimizer = "bobyqa",
                              optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                              check.nobs.vs.nlev = "ignore",
                              check.nobs.vs.nRE = "ignore")))
print(summary(fit))
b <- lme4::fixef(fit)[-1]
V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE]
vc <- lme4::VarCorr(fit)$subject
results$var_subject <- unname(vc[1, 1])
results$var_slope <- unname(vc[2, 2])
results$corr_int_slope <- if (vc[1, 1] > 1e-18 && vc[2, 2] > 1e-18) {
  unname(vc[1, 2] / sqrt(vc[1, 1] * vc[2, 2]))
} else 0
results$var_resid <- sigma(fit)^2"#
            .to_string(),
        "random_slope_diag" => r#"long_mm$time <- as.numeric(long_mm$treatment) - 1
fit <- suppressMessages(lme4::lmer(
  value ~ treatment + (1 | subject) + (0 + time | subject), data = long_mm, REML = TRUE,
  control = lme4::lmerControl(optimizer = "bobyqa",
                              optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                              check.nobs.vs.nlev = "ignore",
                              check.nobs.vs.nRE = "ignore")))
print(summary(fit))
b <- lme4::fixef(fit)[-1]
V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE]
components <- as.data.frame(lme4::VarCorr(fit))
results$var_subject <- components$vcov[components$var1 == "(Intercept)" & !is.na(components$var1)]
results$var_slope <- components$vcov[components$var1 == "time" & !is.na(components$var1)]
results$var_resid <- sigma(fit)^2"#
            .to_string(),
        "ar1" => r#"long_mm$occ <- as.integer(long_mm$treatment)
fit <- nlme::gls(value ~ treatment, data = long_mm,
                 correlation = nlme::corAR1(form = ~ occ | subject),
                 method = "REML",
                 control = nlme::glsControl(msTol = 1e-12, tolerance = 1e-12, msMaxIter = 500))
print(summary(fit))
b <- coef(fit)[-1]
V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE]
results$rho_ar1 <- unname(coef(fit$modelStruct$corStruct, unconstrained = FALSE))
results$var_resid <- fit$sigma^2"#
            .to_string(),
        "diag" => format!(
            r#"long_mm$occ <- as.integer(long_mm$treatment)
fit <- nlme::gls(value ~ treatment, data = long_mm,
                 weights = nlme::varIdent(form = ~ 1 | occ),
                 method = "REML",
                 control = nlme::glsControl(msTol = 1e-12, tolerance = 1e-12, msMaxIter = 500))
print(summary(fit))
b <- coef(fit)[-1]
V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE]
w <- coef(fit$modelStruct$varStruct, unconstrained = FALSE)
scales <- rep(1, {k}); names(scales) <- as.character(seq_len({k}))
scales[names(w)] <- unname(w)
results$occ_var <- (fit$sigma * unname(scales))^2
results$var_resid <- results$occ_var[1]"#
        ),
        _ => format!(
            r#"long_mm$occ <- as.integer(long_mm$treatment)
fit <- nlme::gls(value ~ treatment, data = long_mm,
                 correlation = nlme::corSymm(form = ~ occ | subject),
                 weights = nlme::varIdent(form = ~ 1 | occ),
                 method = "REML",
                 control = nlme::glsControl(msTol = 1e-12, tolerance = 1e-12, msMaxIter = 500))
print(summary(fit))
b <- coef(fit)[-1]
V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE]
w <- coef(fit$modelStruct$varStruct, unconstrained = FALSE)
scales <- rep(1, {k}); names(scales) <- as.character(seq_len({k}))
scales[names(w)] <- unname(w)
results$occ_var <- (fit$sigma * unname(scales))^2
results$var_resid <- results$occ_var[1]"#
        ),
    }
}

/// Emits the R code fitting the one-way REML mixed model and extracting its statistics.
fn emit_mixed_fit_code(ctx: &Ctx<'_>, s: &mut Script, k: usize, cov: &str) {
    let pkg = if matches!(cov, "ar1" | "diag" | "unstructured") { "nlme" } else { "lme4" };
    let msg = rstr(if pkg == "nlme" {
        ctx.tr(
            "ce script a besoin du paquet nlme : install.packages(\"nlme\")",
            "this script needs the nlme package: install.packages(\"nlme\")",
        )
    } else {
        ctx.tr(
            "ce script a besoin du paquet lme4 : install.packages(\"lme4\")",
            "this script needs the lme4 package: install.packages(\"lme4\")",
        )
    });
    let fit_block = mixed_fit_snippet(cov, k);
    s.code(&format!(
        r#"if (!requireNamespace("{pkg}", quietly = TRUE)) {{
  stop({msg})
}}
rows <- as.matrix(data[columns])
long_mm <- data.frame(value = as.vector(rows),
                      treatment = factor(rep(columns, each = nrow(rows)), levels = columns),
                      subject = factor(rep(seq_len(nrow(rows)), {k})))
long_mm <- long_mm[!is.na(long_mm$value), ]
long_mm$subject <- droplevels(long_mm$subject)
{fit_block}
n_subjects <- nlevels(long_mm$subject)
results$mixed_f <- as.numeric(t(b) %*% solve(V, b)) / ({k} - 1)
results$mixed_df1 <- {k} - 1
results$mixed_df2 <- nrow(long_mm) - n_subjects - ({k} - 1)
results$p <- pf(results$mixed_f, results$mixed_df1, results$mixed_df2, lower.tail = FALSE)
results$n_subjects <- n_subjects
results$n_values <- nrow(long_mm)
results$reml_loglik <- as.numeric(logLik(fit))"#
    ));
}

/// Records checks for the mixed-effects model fixed/random effects and likelihood ratio test.
fn check_mixed_model(ctx: &Ctx<'_>, s: &mut Script, cov: &str, names: &[String]) {
    let main = ctx.book.section("ANOVA results", "Mixed-effects model (REML)");
    let tol = 1e-4;
    s.check_tol("F", "results$mixed_f", cell(find(main, "F"), 0), tol, 0.0);
    s.check("DFn", "results$mixed_df1", cell(find(main, "DFn"), 0));
    s.check("DFd", "results$mixed_df2", cell(find(main, "DFd"), 0));
    s.check_tol("P value", "results$p", cell(find(main, "P value"), 0), tol, 0.0);
    let re = ctx.book.section("ANOVA results", "Random effects");
    let var_resid = cell(find(re, "Variance of the residual"), 0).value().unwrap_or(0.0);
    match cov {
        "cs" => {
            s.check_tol(
                "Variance of subjects",
                "results$var_subject",
                cell(find(re, "Variance of subjects"), 0),
                tol,
                1e-8 * var_resid.abs(),
            );
        }
        "random_slope" | "random_slope_diag" => {
            s.check_tol(
                "Variance of subjects",
                "results$var_subject",
                cell(find(re, "Variance of subjects"), 0),
                tol,
                1e-6 * var_resid.abs(),
            );
            s.check_tol(
                "Variance of slopes",
                "results$var_slope",
                cell(find(re, "Variance of slopes"), 0),
                tol,
                1e-6 * var_resid.abs(),
            );
            if cov == "random_slope" {
                s.check_tol(
                    "Correlation (intercept, slope)",
                    "results$corr_int_slope",
                    cell(find(re, "Correlation (intercept, slope)"), 0),
                    1e-3,
                    1e-4,
                );
            }
        }
        "ar1" => {
            s.check_tol(
                "AR(1) correlation (rho)",
                "results$rho_ar1",
                cell(find(re, "AR(1) correlation (rho)"), 0),
                tol,
                1e-6,
            );
        }
        _ => {
            for (i, name) in names.iter().enumerate() {
                let label = format!("Variance ({name})");
                s.check_tol(
                    &label,
                    format!("results$occ_var[{}]", i + 1),
                    cell(find(re, &label), 0),
                    tol,
                    1e-6 * var_resid.abs(),
                );
            }
        }
    }
    s.check_tol(
        "Variance of the residual",
        "results$var_resid",
        cell(find(re, "Variance of the residual"), 0),
        tol,
        0.0,
    );
    let m = ctx.book.section("ANOVA results", "Effectiveness of the matching");
    s.check_tol(
        "Chi-square (likelihood ratio)",
        "results$lrt_chi2",
        cell(find(m, "Chi-square (likelihood ratio)"), 0),
        tol,
        1e-6,
    );
    s.check_tol("Matching: P value", "results$lrt_p", cell(find(m, "P value"), 0), tol, 1e-6);
    let d = ctx.book.section("ANOVA results", "Data summary");
    s.check("Subjects (rows)", "results$n_subjects", cell(find(d, "Subjects (rows)"), 0));
    s.check(
        "Number of values analysed",
        "results$n_values",
        cell(find(d, "Number of values analysed"), 0),
    );
    s.check_tol(
        "Restricted log-likelihood",
        "results$reml_loglik",
        cell(find(d, "Restricted log-likelihood"), 0),
        1e-6,
        0.0,
    );
}

/// Multiple comparisons after a parametric one-way ANOVA.
fn comparisons(ctx: &Ctx<'_>, s: &mut Script, names: &[String]) {
    let rows = ctx.book.rows("Multiple comparisons");
    if rows.is_empty() {
        return;
    }
    let comparisons = ctx.s("comparisons", "all");
    let mut test = ctx.s("mc_test", "tukey");
    if comparisons == "control" && test == "tukey" {
        test = "dunnett".into();
    }
    let control = control_index(ctx);
    s.section("Comparaisons multiples", "Multiple comparisons");
    if comparisons == "control" && ctx.s("mc_test", "tukey") == "tukey" {
        s.note(
            "Comparaisons à un témoin : Variance remplace alors la méthode de Tukey par celle \
             de Dunnett.",
            "Comparisons with a control: Variance then replaces Tukey's method by Dunnett's.",
        );
    }
    let details = ctx.book.rows("Multiple comparisons (details)");
    let small_df =
        details.iter().filter_map(|d| Expected::value(cell(Some(d), 5))).any(|df| df < 2.0);
    compare_pairs_function(s, &test, small_df);
    s.blank();
    if comparisons == "control" {
        s.note(
            &format!("Chaque groupe est comparé au témoin « {} ».", names[control]),
            &format!("Each group is compared with the control \"{}\".", names[control]),
        );
        s.code(&format!(
            "control <- {}\npairs <- cbind(control, setdiff(seq_along(groups), control))",
            control + 1
        ));
    } else {
        s.note("Toutes les paires de groupes.", "Every pair of groups.");
        s.code("pairs <- t(combn(length(groups), 2))");
    }
    if test == "tukey" {
        s.note(
            "TukeyHSD(fit) donne les mêmes comparaisons, présentées comme j − i (signe opposé).",
            "TukeyHSD(fit) gives the same comparisons, shown as j − i (opposite sign).",
        );
    }
    s.code(&format!(
        "mc <- compare_pairs(groups, pairs, mse, df_err, conf = {})\nprint(mc)",
        rnum(ctx.conf())
    ));
    s.code(&super::mc::store_code("mc", ""));
    let ci = super::mc::has_ci(&test);
    let mixed = !ctx.book.section("ANOVA results", "Mixed-effects model (REML)").is_empty();
    check_pairs(s, &PairsCheck { frame: "mc", rows, details, test: &test, ci, prefix: "", mixed });
}

/// Position of the control among the groups analysed.
fn control_index(ctx: &Ctx<'_>) -> usize {
    let gs = variance_analysis::input::groups(ctx.input);
    let datasets: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let first = datasets.first().copied().unwrap_or(0);
    let c = variance_analysis::input::dataset_param(ctx.input, "control", first);
    datasets.iter().position(|&d| d == c).unwrap_or(0)
}

/// Adjustment method of Dunn's comparisons (the methods that do not apply to ranks give
/// Bonferroni's correction).
fn dunn_method(ctx: &Ctx<'_>) -> &'static str {
    match ctx.params.str("mc_test", "tukey") {
        "sidak" => "sidak",
        "holm_sidak" => "holm_sidak",
        "hochberg" => "hochberg",
        "fdr_bky" => "fdr_bky",
        "fdr_bh" => "fdr_bh",
        "fdr_by" => "fdr_by",
        "fisher" => "none",
        _ => "bonferroni",
    }
}

/// Emits the Kruskal-Wallis rank test and optional Dunn multiple comparisons.
fn kruskal(ctx: &Ctx<'_>, s: &mut Script, res: Rows<'_>) {
    s.section("Test de Kruskal-Wallis", "Kruskal-Wallis test");
    s.note(
        "kruskal.test() : statistique H sur les rangs de toutes les valeurs, corrigée des ex \
         aequo, comparée à la loi du χ² à k − 1 ddl.",
        "kruskal.test(): statistic H on the ranks of all the values, corrected for ties, \
         compared with the chi-square distribution with k − 1 df.",
    );
    s.code(
        r"kw <- kruskal.test(value ~ group, data = long)
print(kw)
results$stat <- unname(kw$statistic)
results$p <- kw$p.value
ranks <- rank(long$value)
results$mean_rank <- tapply(ranks, long$group, mean)",
    );
    s.check("P value", "results$p", cell(find(res, "P value"), 0));
    s.check(
        "Kruskal-Wallis statistic",
        "results$stat",
        cell(find(res, "Kruskal-Wallis statistic"), 0),
    );
    mean_rank_checks(s, res);
    kruskal_dunn(ctx, s);
}

/// Emits the Jonckheere-Terpstra trend test for ordered independent groups and optional Dunn
/// multiple comparisons.
fn jonckheere(ctx: &Ctx<'_>, s: &mut Script, res: Rows<'_>) {
    let alt = ctx.s("jt_alternative", "two");
    s.section("Test de tendance de Jonckheere-Terpstra", "Jonckheere-Terpstra trend test");
    s.note(
        "Somme J des statistiques U de Mann-Whitney sur toutes les paires de groupes ordonnées \
         (i < j). P exacte par convolution de Harding (dwilcox) sans ex aequo et N ≤ 100 ; \
         approximation normale à variance corrigée des ex aequo sinon.",
        "Sum J of Mann-Whitney U statistics over all ordered pairs of groups (i < j). Exact P \
         value by Harding convolution (dwilcox) when untied and N ≤ 100; tie-corrected normal \
         approximation otherwise.",
    );
    s.code(&format!(
        r#"jt_alt <- {alt}
used <- groups[lengths(groups) > 0]
k_g <- length(used)
ns <- lengths(used)
N <- sum(ns)
J <- 0
for (a in seq_len(k_g - 1L)) {{
  for (b in (a + 1L):k_g) {{
    xa <- used[[a]]; xb <- used[[b]]
    for (v in xa) J <- J + sum(xb > v) + 0.5 * sum(xb == v)
  }}
}}
y_all <- unlist(used, use.names = FALSE)
ts <- as.numeric(table(y_all))
mu_j <- (N^2 - sum(ns^2)) / 4
var_j <- (N * (N - 1) * (2 * N + 5) - sum(ns * (ns - 1) * (2 * ns + 5)) - sum(ts * (ts - 1) * (2 * ts + 5))) / 72 +
  sum(ns * (ns - 1) * (ns - 2)) * sum(ts * (ts - 1) * (ts - 2)) / (36 * N * (N - 1) * (N - 2)) +
  sum(ns * (ns - 1)) * sum(ts * (ts - 1)) / (8 * N * (N - 1))
z_j <- (J - mu_j) / sqrt(var_j)
exact_jt <- (length(unique(y_all)) == N) && (N <= 100L)
if (exact_jt) {{
  pmf <- 1
  acc <- ns[1]
  for (nj in ns[-1]) {{
    step <- dwilcox(0:(acc * nj), acc, nj)
    nxt <- numeric(length(pmf) + length(step) - 1L)
    for (u in seq_along(step)) nxt[u:(u + length(pmf) - 1L)] <- nxt[u:(u + length(pmf) - 1L)] + pmf * step[u]
    pmf <- nxt; acc <- acc + nj
  }}
  idx <- as.integer(round(J))
  p_inc <- if (idx == 0L) 1 else min(1, sum(pmf[(idx + 1L):length(pmf)]))
  p_dec <- if (idx + 1L >= length(pmf)) 1 else min(1, sum(pmf[1L:(idx + 1L)]))
  p_jt <- switch(jt_alt, increasing = p_inc, decreasing = p_dec, min(1, 2 * min(p_inc, p_dec)))
}} else {{
  p_jt <- switch(jt_alt,
    increasing = pnorm(z_j, lower.tail = FALSE),
    decreasing = pnorm(z_j),
    min(1, 2 * pnorm(-abs(z_j))))
}}
results$stat <- J
results$z <- z_j
results$p <- p_jt
ranks <- rank(long$value)
results$mean_rank <- tapply(ranks, long$group, mean)
cat(sprintf("Jonckheere-Terpstra J = %.6g, z = %.6g, P = %.6g\n", J, z_j, p_jt))"#,
        alt = rstr(&alt),
    ));
    s.check("P value", "results$p", cell(find(res, "P value"), 0));
    s.check(
        "Jonckheere-Terpstra statistic (J)",
        "results$stat",
        cell(find(res, "Jonckheere-Terpstra statistic (J)"), 0),
    );
    s.check("Standardized J (z)", "results$z", cell(find(res, "Standardized J (z)"), 0));
    mean_rank_checks(s, res);
    kruskal_dunn(ctx, s);
}

/// Emits Dunn's multiple comparisons after an independent-groups rank test.
fn kruskal_dunn(ctx: &Ctx<'_>, s: &mut Script) {
    let mt = ctx.book.rows("Multiple comparisons");
    if mt.is_empty() {
        return;
    }
    let method = dunn_method(ctx);
    s.section("Comparaisons multiples de Dunn", "Dunn's multiple comparisons");
    s.note(
        "Test de Dunn : z = (rang moyen i − rang moyen j) / √(S² (1/ni + 1/nj)), avec \
         S² = N(N + 1)/12 − Σ(t³ − t)/(12(N − 1)) corrigé des ex aequo ; P bilatérale de la loi \
         normale, puis correction.",
        "Dunn's test: z = (mean rank i − mean rank j) / √(S² (1/ni + 1/nj)), with \
         S² = N(N + 1)/12 − Σ(t³ − t)/(12(N − 1)) corrected for ties; two-tailed P value of the \
         normal distribution, then correction.",
    );
    adjust_functions(s, method);
    adjust_note(s, method);
    pairs_code(ctx, s);
    s.code(&format!(
        r#"N <- nrow(long)
ties <- table(long$value)
s2 <- N * (N + 1) / 12 - sum(ties^3 - ties) / (12 * (N - 1))
n_g <- lengths(groups)
i <- pairs[, 1]; j <- pairs[, 2]
rank_diff <- unname(results$mean_rank[i] - results$mean_rank[j])
z <- rank_diff / sqrt(s2 * (1 / n_g[i] + 1 / n_g[j]))
p_raw <- 2 * pnorm(-abs(z))
dunn <- data.frame(rank_diff = rank_diff, p_adj = {adj})
rownames(dunn) <- paste(names(groups)[i], "vs.", names(groups)[j])
print(dunn)
pair_keys <- sub(" vs. ", "-", rownames(dunn), fixed = TRUE)
results$dunn_diff <- setNames(dunn$rank_diff, pair_keys)
results$dunn_p <- setNames(dunn$p_adj, pair_keys)"#,
        adj = adjust_expr(method, "p_raw")
    ));
    dunn_checks(s, mt);
}

/// Emits the Friedman repeated-measures rank test and optional Dunn multiple comparisons.
fn friedman(ctx: &Ctx<'_>, s: &mut Script, res: Rows<'_>, k: usize) {
    s.section("Test de Friedman", "Friedman test");
    s.note(
        "friedman.test() sur les lignes complètes : les valeurs de chaque sujet sont classées \
         entre elles, puis les rangs moyens des groupes sont comparés (loi du χ² à k − 1 ddl).",
        "friedman.test() on the complete rows: the values of each subject are ranked among \
         themselves, then the mean ranks of the groups are compared (chi-square distribution \
         with k − 1 df).",
    );
    s.code(&format!(
        r"complete <- as.matrix(data[columns])
complete <- complete[complete.cases(complete), , drop = FALSE]
ft <- friedman.test(complete)
print(ft)
results$stat <- unname(ft$statistic)
results$p <- ft$p.value
results$mean_rank <- colMeans(t(apply(complete, 1, rank)))
names(results$mean_rank) <- columns
k <- {k}; n <- nrow(complete)"
    ));
    s.check("P value", "results$p", cell(find(res, "P value"), 0));
    s.check("Friedman statistic", "results$stat", cell(find(res, "Friedman statistic"), 0));
    mean_rank_checks(s, res);
    let mt = ctx.book.rows("Multiple comparisons");
    if mt.is_empty() {
        return;
    }
    let method = dunn_method(ctx);
    s.section("Comparaisons multiples de Dunn", "Dunn's multiple comparisons");
    s.note(
        "Après le test de Friedman : z = (rang moyen i − rang moyen j) / √(k(k + 1)/(6n)), P \
         bilatérale de la loi normale, puis correction.",
        "After the Friedman test: z = (mean rank i − mean rank j) / √(k(k + 1)/(6n)), \
         two-tailed P value of the normal distribution, then correction.",
    );
    adjust_functions(s, method);
    adjust_note(s, method);
    pairs_code(ctx, s);
    s.code(&format!(
        r#"i <- pairs[, 1]; j <- pairs[, 2]
rank_diff <- unname(results$mean_rank[i] - results$mean_rank[j])
z <- rank_diff / sqrt(k * (k + 1) / (6 * n))
p_raw <- 2 * pnorm(-abs(z))
dunn <- data.frame(rank_diff = rank_diff, p_adj = {adj})
rownames(dunn) <- paste(names(groups)[i], "vs.", names(groups)[j])
print(dunn)
pair_keys <- sub(" vs. ", "-", rownames(dunn), fixed = TRUE)
results$dunn_diff <- setNames(dunn$rank_diff, pair_keys)
results$dunn_p <- setNames(dunn$p_adj, pair_keys)"#,
        adj = adjust_expr(method, "p_raw")
    ));
    dunn_checks(s, mt);
}

/// Pairs compared: every pair, or each group against the control.
fn pairs_code(ctx: &Ctx<'_>, s: &mut Script) {
    if ctx.s("comparisons", "all") == "control" {
        s.code(&format!(
            "control <- {}\npairs <- cbind(control, setdiff(seq_along(groups), control))",
            control_index(ctx) + 1
        ));
    } else {
        s.code("pairs <- t(combn(length(groups), 2))");
    }
}

/// Records checks for each group's mean rank.
fn mean_rank_checks(s: &mut Script, res: Rows<'_>) {
    for r in res {
        if let Some(g) = r.label.strip_prefix("Mean rank of ") {
            s.check(
                format!("Mean rank of {g}"),
                format!("results$mean_rank[{}]", rstr(g)),
                cell(Some(r), 0),
            );
        }
    }
}

/// Records checks for Dunn's rank-difference multiple comparisons.
fn dunn_checks(s: &mut Script, mt: Rows<'_>) {
    for r in mt {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |c: &str| format!("dunn[{}, {}]", rstr(&r.label), rstr(c));
        s.check(format!("{} - mean rank diff.", r.label), at("rank_diff"), cell(Some(r), 0));
        let p = cell(Some(r), 3);
        if p != Expected::Missing {
            s.check(format!("{} - adjusted P", r.label), at("p_adj"), p);
        }
    }
}
