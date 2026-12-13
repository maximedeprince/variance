//! Analysis of covariance: F tests of the groups and of the covariate, parallel lines,
//! adjusted means and their comparisons.

use super::linear::emit_points;
use super::{CH_GROUPS, Ctx, center_note, noise_rule, offset_values};
use crate::Export;
use crate::book::{cell, find, interval, section};
use crate::data::{XyColumns, read_block, xy_wide};
use crate::rcode::rnum;
use crate::script::Script;
use variance_core::results::ResultRow;

/// Puts the points of every group in one data set and fits the parallel lines.
fn emit_model(s: &mut Script, offset: bool) {
    s.section("Le modèle : des droites parallèles", "The model: parallel lines");
    s.note(
        "X est la covariable, G le groupe. Le modèle y ~ x + G donne à chaque groupe sa propre \
         hauteur et à tous la même pente.",
        "X is the covariate, G the group. The model y ~ x + G gives each group its own height \
         and all of them the same slope.",
    );
    if offset {
        center_note(s);
    } else {
        s.note(
            "Les valeurs sont centrées sur leur moyenne : mêmes tests, même pente, calcul plus \
             précis.",
            "The values are centered on their mean: same tests, same slope, more accurate \
             computation.",
        );
    }
    s.code(
        r#"X <- unlist(lapply(point_sets, `[[`, "x"), use.names = FALSE)
Y <- unlist(lapply(point_sets, `[[`, "y"), use.names = FALSE)
G <- factor(rep(names(point_sets), sapply(point_sets, function(p) length(p$x))),
            levels = names(point_sets))
x_mean <- mean(X); y_mean <- mean(Y)
x <- X - x_mean; y <- Y - y_mean"#,
    );
    noise_rule(s, "Y");
    s.code(
        r"common <- lm(y ~ x + G)
print(summary(common))
df_res <- df.residual(common)
ss_res <- clean(deviance(common))
ms_res <- ss_res / df_res",
    );
}

/// The F tests of the groups and of the covariate, each adjusted for the other one, and the
/// common slope.
fn emit_tests(ctx: &Ctx<'_>, s: &mut Script) {
    s.section(
        "Les groupes et la covariable, chacun ajusté sur l'autre",
        "The groups and the covariate, each adjusted for the other one",
    );
    s.note(
        "anova() teste les termes dans l'ordre où ils entrent : le terme entré en dernier est \
         ajusté sur l'autre. Ce sont les sommes des carrés de type II (car::Anova), égales ici \
         à celles de type III puisque le modèle n'a pas d'interaction. Êta² partiel = \
         SC effet / (SC effet + SC résiduelle).",
        "anova() tests the terms in the order they enter: the last one entered is adjusted for \
         the other. These are the Type II sums of squares (car::Anova), equal here to the Type \
         III ones since the model has no interaction. Partial eta squared = \
         effect SS / (effect SS + residual SS).",
    );
    s.code(&format!(
        r#"ss <- c(groups = clean(anova(lm(y ~ x + G))["G", "Sum Sq"]),
        covariate = clean(anova(lm(y ~ G + x))["x", "Sum Sq"]))
effects <- data.frame(ss = ss, df = c(nlevels(G) - 1, 1))
effects$ms <- effects$ss / effects$df
effects$f <- effects$ms / ms_res
effects$p <- pf(effects$f, effects$df, df_res, lower.tail = FALSE)
effects$eta2 <- effects$ss / (effects$ss + ss_res)
print(effects)
V <- summary(common)$cov.unscaled * ms_res
b <- coef(common)
if (effects["covariate", "ss"] == 0) b["x"] <- 0
t_crit <- qt(0.5 + {conf} / 2, df_res)
slope <- unname(b["x"]); se_slope <- sqrt(V["x", "x"])
ss_total <- clean(sum((Y - mean(Y))^2))"#,
        conf = rnum(ctx.conf())
    ));
}

/// Records the checks of the F tests, of the slope and of the ANOVA table.
fn check_tests(ctx: &Ctx<'_>, s: &mut Script) {
    let Some(tab) = ctx.book.tab("ANCOVA results") else { return };
    let sec = |h: &str| section(tab, h).unwrap_or(&[]);
    let table = ctx.book.tab("ANCOVA table").map_or(&[][..], |t| &t.rows[..]);
    for (header, row, name) in [
        ("Groups, adjusted for the covariate", "groups", "Groups"),
        ("Covariate", "covariate", "Covariate"),
    ] {
        let rows = sec(header);
        let at = |c: &str| format!("effects[\"{row}\", \"{c}\"]");
        s.check(format!("{name}: F"), at("f"), cell(find(rows, "F"), 0));
        s.check(format!("{name}: DFn"), at("df"), cell(find(rows, "DFn"), 0));
        s.check(format!("{name}: DFd"), "df_res", cell(find(rows, "DFd"), 0));
        s.check(format!("{name}: P value"), at("p"), cell(find(rows, "P value"), 0));
        s.check(
            format!("{name}: partial eta squared"),
            at("eta2"),
            cell(find(rows, "Partial eta squared"), 0),
        );
        s.check(format!("{name}: SS"), at("ss"), cell(find(table, name), 0));
        s.check(format!("{name}: MS"), at("ms"), cell(find(table, name), 2));
    }
    s.check("Residual: SS", "ss_res", cell(find(table, "Residual"), 0));
    s.check("Residual: MS", "ms_res", cell(find(table, "Residual"), 2));
    s.check("Total: SS", "ss_total", cell(find(table, "Total"), 0));
    let cov = sec("Covariate");
    let cl = ctx.ci_label();
    s.check("Common slope", "slope", cell(find(cov, "Common slope"), 0));
    s.check("SE of the slope", "se_slope", cell(find(cov, "Standard error of the slope"), 0));
    let (lo, hi) = interval(find(cov, &format!("{cl} of the slope")), 0);
    s.check(format!("{cl} of the slope, lower limit"), "slope - t_crit * se_slope", lo);
    s.check(format!("{cl} of the slope, upper limit"), "slope + t_crit * se_slope", hi);
    let gof = sec("Goodness of Fit");
    s.check("R squared", "1 - ss_res / ss_total", cell(find(gof, "R squared"), 0));
    s.check("SD of the residuals", "sqrt(ms_res)", cell(find(gof, "SD of the residuals"), 0));
    let data = sec("Data summary");
    s.check("Number of points", "length(Y)", cell(find(data, "Number of points"), 0));
}

/// The test of the assumption of parallel lines, when Variance could compute it.
fn emit_slopes(ctx: &Ctx<'_>, s: &mut Script) {
    let rows = ctx
        .book
        .tab("ANCOVA results")
        .and_then(|t| section(t, "Parallel lines (equal slopes)"))
        .unwrap_or(&[]);
    if find(rows, "F").is_none() {
        return;
    }
    s.section("Les droites sont-elles parallèles ?", "Are the lines parallel?");
    s.note(
        "L'interaction x:G donne à chaque groupe sa propre pente. Si elle est significative, \
         l'écart entre les groupes dépend de la covariable et les moyennes ajustées ne \
         suffisent pas à le décrire.",
        "The interaction x:G gives each group its own slope. If it is significant, the gap \
         between the groups depends on the covariate and the adjusted means are not enough to \
         describe it.",
    );
    s.code(
        r#"separate <- lm(y ~ x * G)
interaction <- anova(separate)
print(interaction)
slopes_df1 <- interaction["x:G", "Df"]; slopes_df2 <- df.residual(separate)
slopes_f <- (clean(interaction["x:G", "Sum Sq"]) / slopes_df1) /
  (clean(deviance(separate)) / slopes_df2)
slopes_p <- pf(slopes_f, slopes_df1, slopes_df2, lower.tail = FALSE)"#,
    );
    for (label, expr, row) in [
        ("Slopes: F", "slopes_f", "F"),
        ("Slopes: DFn", "slopes_df1", "DFn"),
        ("Slopes: DFd", "slopes_df2", "DFd"),
        ("Slopes: P value", "slopes_p", "P value"),
    ] {
        s.check(label, expr, cell(find(rows, row), 0));
    }
}

/// The adjusted means, their standard errors and their intervals.
fn emit_means(ctx: &Ctx<'_>, s: &mut Script, sets: &[&XyColumns]) {
    s.section("Moyennes ajustées", "Adjusted means");
    s.note(
        "La moyenne ajustée d'un groupe est la hauteur de sa droite à une même valeur `at` de la \
         covariable. Chaque ligne de L contient les coefficients du modèle pour un groupe : \
         moyenne = L·b, variance = L·V·L'. emmeans::emmeans(common, \"G\") donne les mêmes \
         valeurs (à y_mean près, les données étant centrées).",
        "The adjusted mean of a group is the height of its line at the same value `at` of the \
         covariate. Each row of L holds the coefficients of the model for a group: mean = L·b, \
         variance = L·V·L'. emmeans::emmeans(common, \"G\") gives the same values (apart from \
         y_mean, the data being centered).",
    );
    let at = if ctx.s("at", "mean") == "custom" {
        rnum(ctx.params.f64("at_value", 0.0))
    } else {
        "x_mean".to_string()
    };
    s.code(&format!(
        r"at <- {at}
L <- model.matrix(~ x + G, data.frame(x = at - x_mean, G = factor(levels(G), levels(G))))
own_slope <- function(p) {{
  if (length(unique(p$x)) < 2) return(NA)
  coef(lm(I(p$y - mean(p$y)) ~ I(p$x - mean(p$x))))[[2]]
}}
adjusted <- data.frame(n = sapply(point_sets, function(p) length(p$x)),
                       mean_x = sapply(point_sets, function(p) mean(p$x)),
                       mean_y = sapply(point_sets, function(p) mean(p$y)),
                       mean = y_mean + as.vector(L %*% b),
                       se = sqrt(rowSums((L %*% V) * L)),
                       slope = sapply(point_sets, own_slope))
adjusted$lo <- adjusted$mean - t_crit * adjusted$se
adjusted$hi <- adjusted$mean + t_crit * adjusted$se
print(adjusted)"
    ));
    let rows = ctx.book.tab("Adjusted means").map_or(&[][..], |t| &t.rows[..]);
    // The rows follow the order of the groups: two data sets may share a title.
    for (i, (set, r)) in sets.iter().zip(rows).enumerate() {
        let at = |c: &str| format!("adjusted[{}, \"{c}\"]", i + 1);
        let lab = |q: &str| format!("{q} ({})", set.title);
        for (label, col, index) in [
            ("Number of points", "n", 0),
            ("Mean of X", "mean_x", 1),
            ("Mean of Y", "mean_y", 2),
            ("Adjusted mean", "mean", 3),
            ("SE of the adjusted mean", "se", 4),
            ("Slope of the group alone", "slope", 6),
        ] {
            s.check(lab(label), at(col), cell(Some(r), index));
        }
        let (lo, hi) = interval(Some(r), 5);
        s.check(lab("CI of the adjusted mean, lower limit"), at("lo"), lo);
        s.check(lab("CI of the adjusted mean, upper limit"), at("hi"), hi);
    }
}

/// The comparisons of the adjusted means; `control` is the position of the control group.
fn emit_comparisons(ctx: &Ctx<'_>, s: &mut Script, control: usize, small_df: bool) {
    let rows = |name: &str| -> &[ResultRow] { ctx.book.tab(name).map_or(&[], |t| &t.rows[..]) };
    let which = ctx.s("comparisons", "all");
    if which == "none" {
        return;
    }
    let against_control = which == "control";
    let asked = ctx.s("mc_test", "tukey");
    let test = if against_control && asked == "tukey" { "sidak" } else { asked.as_str() };
    s.section("Comparaisons multiples", "Multiple comparisons");
    s.note(
        "La différence entre deux moyennes ajustées ne dépend pas de la valeur de la covariable, \
         les droites étant parallèles. Son erreur standard tient compte de l'écart entre les \
         moyennes de X des deux groupes.",
        "The difference between two adjusted means does not depend on the value of the \
         covariate, the lines being parallel. Its standard error takes into account the gap \
         between the means of X of the two groups.",
    );
    if against_control {
        if asked == "tukey" {
            s.note(
                "Le test de Tukey vaut pour toutes les paires : contre un témoin, Variance \
                 utilise celui de Šídák.",
                "Tukey's test is meant for all the pairs: against a control, Variance uses \
                 Šídák's.",
            );
        }
        s.code(&format!(
            "control <- {}\npairs <- cbind(control, setdiff(seq_len(nlevels(G)), control))",
            control + 1
        ));
    } else {
        s.code("pairs <- t(combn(nlevels(G), 2))");
    }
    super::mc::compare_contrasts_function(s, test, small_df);
    s.note(
        "Une différence dont la somme des carrés d² / (L·(M'M)⁻¹·L') est au niveau du bruit \
         d'arrondi vaut 0, selon la même règle que plus haut.",
        "A difference whose sum of squares d² / (L·(M'M)⁻¹·L') is at the level of the rounding \
         noise is 0, by the same rule as above.",
    );
    s.code(&format!(
        r"D <- L[pairs[, 1], , drop = FALSE] - L[pairs[, 2], , drop = FALSE]
unscaled <- rowSums((D %*% summary(common)$cov.unscaled) * D)
differences <- as.vector(D %*% b)
differences[sapply(differences^2 / unscaled, clean) == 0] <- 0
mc <- compare_contrasts(levels(G), pairs, differences, sqrt(ms_res * unscaled),
                        df_res, conf = {conf})
print(mc)",
        conf = rnum(ctx.conf())
    ));
    super::mc::check_pairs(
        s,
        &super::mc::PairsCheck {
            frame: "mc",
            rows: rows("Multiple comparisons"),
            details: rows("Multiple comparisons (details)"),
            test,
            ci: super::mc::has_ci(test),
            prefix: "",
            mixed: false,
        },
    );
}

/// Exports an analysis of covariance results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let means = ctx.s("replicates", "each") == "mean";
    let found = variance_analysis::input::xy_sets(t, &ctx.input.datasets, means);
    let offset = offset_values(found.iter().flat_map(|s| s.y.iter()))
        || offset_values(found.iter().flat_map(|s| s.x.iter()));
    let used: Vec<usize> = found.iter().filter(|s| !s.x.is_empty()).map(|s| s.dataset).collect();
    let points: usize = found.iter().map(|s| s.x.len()).sum();
    let (data, sets) = xy_wide(t, &ctx.input.datasets, ctx.opts.decimal_comma);
    let groups: Vec<&XyColumns> = ctx
        .input
        .datasets
        .iter()
        .zip(&sets)
        .filter(|(d, _)| used.contains(d))
        .map(|(_, set)| set)
        .collect();
    let first = used.first().copied().unwrap_or(0);
    let chosen = variance_analysis::input::dataset_param(ctx.input, "control", first);
    let control = used.iter().position(|&d| d == chosen).unwrap_or(0);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonne X (la covariable), puis les Y de chaque groupe (une colonne par réplicat) ; \
             une case vide est une valeur manquante (NA).",
            "Column X (the covariate), then the Ys of each group (one column per replicate); an \
             empty cell is a missing value (NA).",
        ),
    );
    emit_points(&mut s, &sets, means, 1);
    emit_model(&mut s, offset);
    emit_tests(ctx, &mut s);
    check_tests(ctx, &mut s);
    emit_slopes(ctx, &mut s);
    emit_means(ctx, &mut s, &groups);
    // The residual degrees of freedom are N − k − 1.
    emit_comparisons(ctx, &mut s, control, points < used.len() + 3);
    ctx.finish(
        s,
        ctx.tr("Analyse de covariance (ANCOVA)", "Analysis of covariance (ANCOVA)").to_string(),
        CH_GROUPS,
        data,
    )
}
