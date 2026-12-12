//! Simple linear regression of each data set, line forced through a point, runs test, and
//! the comparison of the slopes and intercepts of several lines.

use super::{CH_REGRESSION, Ctx, center_note, offset_values};
use crate::book::{cell, find, interval};
use crate::data::{XyColumns, read_block, xy_wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};

/// Emits the R code that extracts `(x, y)` points for each XY data set (list `point_sets`),
/// leaving out those with fewer than `needed` points.
pub fn emit_points(s: &mut Script, sets: &[XyColumns], means: bool, needed: usize) {
    s.section("Les points de chaque série", "The points of each data set");
    if means {
        s.note(
            "Comme choisi dans Variance, chaque ligne donne un seul point : la moyenne de ses \
             réplicats.",
            "As chosen in Variance, each row gives a single point: the mean of its \
             replicates.",
        );
        s.code(
            r"points <- function(cols) {
  y <- rowMeans(data[cols], na.rm = TRUE)
  keep <- is.finite(data$X) & is.finite(y)
  list(x = data$X[keep], y = y[keep])
}",
        );
    } else {
        s.note(
            "Comme choisi dans Variance, chaque réplicat est un point (ligne par ligne).",
            "As chosen in Variance, each replicate is a point (row by row).",
        );
        s.code(
            r"points <- function(cols) {
  m <- as.matrix(data[cols])
  x <- rep(data$X, each = ncol(m))
  y <- as.vector(t(m))
  keep <- is.finite(x) & is.finite(y)
  list(x = x[keep], y = y[keep])
}",
        );
    }
    let items: Vec<String> = sets
        .iter()
        .map(|set| format!("  {} = points({})", rstr(&set.title), rstr_vec(&set.columns)))
        .collect();
    s.code(&format!(
        "point_sets <- list(\n{}\n)\npoint_sets <- point_sets[sapply(point_sets, function(p) \
         length(p$x)) >= {needed}]",
        items.join(",\n")
    ));
}

/// Emits `fit_line(x, y)`, the optional runs test helper, and runs the fit on every set.
fn emit_fit_line(ctx: &Ctx<'_>, s: &mut Script, forced: bool, offset: bool, runs: bool) {
    let conf = rnum(ctx.conf());
    s.section("Droite de régression", "Regression line");
    if forced {
        let x0 = rnum(ctx.params.f64("x0", 0.0));
        let y0 = rnum(ctx.params.f64("y0", 0.0));
        s.note(
            &format!(
                "La droite est forcée à passer par le point ({x0}, {y0}) : régression sans \
                 ordonnée à l'origine de y − y0 sur x − x0. Variance calcule R² par rapport \
                 à la moyenne de Y (1 − SC résiduelle / SC totale) ; summary() de R le \
                 calculerait par rapport à 0 pour un modèle sans constante."
            ),
            &format!(
                "The line is forced through the point ({x0}, {y0}): regression without \
                 intercept of y − y0 on x − x0. Variance computes R squared relative to the \
                 mean of Y (1 − residual SS / total SS); R's summary() would compute it relative \
                 to 0 for a model without constant."
            ),
        );
        s.code(&format!(
            r"x0 <- {x0}; y0 <- {y0}
fit_line <- function(x, y) {{
  fit <- lm(I(y - y0) ~ 0 + I(x - x0))
  b <- coef(fit)[[1]]
  se_b <- summary(fit)$coefficients[1, 2]
  a <- y0 - b * x0
  se_a <- abs(x0) * se_b
  df <- length(x) - 1
  ss_res <- sum(residuals(fit)^2)
  f <- (b / se_b)^2
  r2 <- 1 - ss_res / sum((y - mean(y))^2)"
        ));
    } else {
        s.note(
            "lm(y ~ x) : pente et ordonnée à l'origine avec leurs erreurs standard ; \
             intervalles de Student à n − 2 ddl ; R² ; Sy.x = écart-type des résidus ; F teste \
             une pente nulle. L'abscisse à l'origine vaut −ordonnée / pente.",
            "lm(y ~ x): slope and intercept with their standard errors; Student intervals with \
             n − 2 df; R squared; Sy.x = SD of the residuals; F tests a zero slope. The \
             X-intercept is −intercept / slope.",
        );
        if offset {
            center_note(s);
            s.note(
                "On ajuste donc y − moyenne(y) sur x − moyenne(x) (même pente), puis on revient \
                 à l'ordonnée à l'origine de la droite d'origine ; avec x centré, son erreur \
                 standard est √(SE₀² + moyenne(x)² · SE(pente)²).",
                "y − mean(y) is therefore fitted on x − mean(x) (same slope), then the intercept \
                 of the original line is recovered; with x centered, its standard error is \
                 √(SE₀² + mean(x)² · SE(slope)²).",
            );
            s.code(
                r#"fit_line <- function(x, y) {
  xm <- mean(x); ym <- mean(y)
  fit <- lm(I(y - ym) ~ I(x - xm))
  cf <- summary(fit)$coefficients
  b <- cf[2, 1]; se_b <- cf[2, 2]
  a <- ym + cf[1, 1] - b * xm
  se_a <- sqrt(cf[1, 2]^2 + xm^2 * se_b^2)
  df <- length(x) - 2
  ss_res <- sum(residuals(fit)^2)
  f <- anova(fit)[1, "F value"]
  r2 <- summary(fit)$r.squared"#,
            );
        } else {
            s.code(
                r#"fit_line <- function(x, y) {
  fit <- lm(y ~ x)
  cf <- summary(fit)$coefficients
  b <- cf[2, 1]; se_b <- cf[2, 2]
  a <- cf[1, 1]; se_a <- cf[1, 2]
  df <- length(x) - 2
  ss_res <- sum(residuals(fit)^2)
  f <- anova(fit)[1, "F value"]
  r2 <- summary(fit)$r.squared"#,
            );
        }
    }
    s.code(&format!(
        r"  tc <- qt(0.5 + {conf} / 2, df)
  c(slope = b, intercept = a, x_intercept = -a / b, se_slope = se_b, se_intercept = se_a,
    ci_slope_lo = b - tc * se_b, ci_slope_hi = b + tc * se_b,
    ci_intercept_lo = a - tc * se_a, ci_intercept_hi = a + tc * se_a,
    r2 = r2, syx = sqrt(ss_res / df), f = f, dfd = df, p = pf(f, 1, df, lower.tail = FALSE),
    {runs}n = length(x), n_x = length(unique(x)))
}}",
        runs = if runs { "runs_p = runs_p((y - (a + b * x))[order(x)]),\n    " } else { "" }
    ));
    if runs {
        emit_runs_test(s);
    }
    s.code(
        r"lines <- sapply(point_sets, function(p) fit_line(p$x, p$y))
print(signif(lines, 7))
results <- lapply(setNames(rownames(lines), rownames(lines)),
                  function(k) setNames(lines[k, ], colnames(lines)))",
    );
}

/// Emits the exact runs test helper `runs_p(res)`.
fn emit_runs_test(s: &mut Script) {
    s.note(
        "Test des suites (runs) : les résidus, rangés par X croissant, forment des suites de \
         même signe (les résidus nuls sont ignorés). Trop peu de suites signale une courbure \
         : P = probabilité exacte d'observer au plus ce nombre de suites.",
        "Runs test: the residuals, sorted by increasing X, form runs of the same sign (zero \
         residuals are ignored). Too few runs reveal a curvature: P = exact probability of \
         observing at most this number of runs.",
    );
    s.code(
        r"runs_p <- function(res) {
  s <- res[res != 0 & is.finite(res)] > 0
  n1 <- sum(s); n2 <- length(s) - n1
  if (n1 == 0 || n2 == 0) return(NaN)
  runs <- 1 + sum(s[-1] != s[-length(s)])
  total <- choose(n1 + n2, n1)
  prob <- function(r) {
    if (r %% 2 == 0) {
      k <- r / 2
      2 * choose(n1 - 1, k - 1) * choose(n2 - 1, k - 1) / total
    } else {
      k <- (r - 1) / 2
      (choose(n1 - 1, k) * choose(n2 - 1, k - 1) + choose(n1 - 1, k - 1) * choose(n2 - 1, k)) / total
    }
  }
  min(1, sum(vapply(2:runs, prob, 0)))
}",
    );
}

/// Records checks against Variance's `"Main results"` tab for every fitted line.
fn check_lines(ctx: &Ctx<'_>, s: &mut Script, sets: &[XyColumns], runs: bool) {
    let Some(tab) = ctx.book.tab("Main results") else { return };
    let cl = ctx.ci_label();
    let sec = |h: &str| crate::book::section(tab, h).unwrap_or(&[]);
    let (best, se, ci, gof, zero, runs_rows, data_rows) = (
        sec("Fitted parameters"),
        sec("Std. Error"),
        sec(&cl),
        sec("Goodness of Fit"),
        sec("Slope different from zero"),
        sec("Runs test"),
        sec("Data"),
    );
    for set in sets {
        let Some(j) = tab.columns.iter().position(|c| *c == set.title) else { continue };
        let at = |k: &str| format!("lines[{}, {}]", rstr(k), rstr(&set.title));
        let lab = |q: &str| format!("{q} ({})", set.title);
        s.check(lab("Slope"), at("slope"), cell(find(best, "Slope"), j));
        s.check(lab("Y-intercept"), at("intercept"), cell(find(best, "Y-intercept"), j));
        s.check(lab("X-intercept"), at("x_intercept"), cell(find(best, "X-intercept"), j));
        s.check(lab("SE of slope"), at("se_slope"), cell(find(se, "Slope"), j));
        s.check(lab("SE of Y-intercept"), at("se_intercept"), cell(find(se, "Y-intercept"), j));
        let (lo, hi) = interval(find(ci, "Slope"), j);
        s.check(lab(&format!("{cl} of slope, lower limit")), at("ci_slope_lo"), lo);
        s.check(lab(&format!("{cl} of slope, upper limit")), at("ci_slope_hi"), hi);
        let (lo, hi) = interval(find(ci, "Y-intercept"), j);
        s.check(lab(&format!("{cl} of Y-intercept, lower limit")), at("ci_intercept_lo"), lo);
        s.check(lab(&format!("{cl} of Y-intercept, upper limit")), at("ci_intercept_hi"), hi);
        s.check(lab("R squared"), at("r2"), cell(find(gof, "R squared"), j));
        s.check(lab("Sy.x"), at("syx"), cell(find(gof, "Sy.x"), j));
        s.check(lab("F"), at("f"), cell(find(zero, "F"), j));
        s.check(lab("DFd"), at("dfd"), cell(find(zero, "DFd"), j));
        s.check(lab("P value"), at("p"), cell(find(zero, "P value"), j));
        if runs {
            s.check(
                lab("P value (runs)"),
                at("runs_p"),
                cell(find(runs_rows, "P value (runs)"), j),
            );
        }
        s.check(
            lab("Number of X values"),
            at("n_x"),
            cell(find(data_rows, "Number of X values"), j),
        );
        s.check(lab("Count of values"), at("n"), cell(find(data_rows, "Count of values"), j));
    }
}

/// Emits the nested-model slope and intercept comparison section when present in the book.
fn emit_line_comparison(ctx: &Ctx<'_>, s: &mut Script, offset: bool) {
    let Some(ct) = ctx.book.tab("Comparison of the lines") else { return };
    let alpha = rnum(ctx.params.f64("alpha", 0.05));
    s.section("Les droites diffèrent-elles ?", "Are the lines different?");
    s.note(
        &format!(
            "Comparaison de modèles emboîtés (anova) : des pentes différentes (y ~ x * \
             série) contre une pente commune (y ~ x + série). Si les pentes ne diffèrent pas \
             (P ≥ alpha = {alpha}), on teste ensuite une seule droite (y ~ x) contre des \
             droites parallèles, et la pente commune est celle du modèle y ~ x + série."
        ),
        &format!(
            "Comparison of nested models (anova): different slopes (y ~ x * data set) \
             against a common slope (y ~ x + data set). If the slopes do not differ \
             (P ≥ alpha = {alpha}), a single line (y ~ x) is then tested against parallel \
             lines, and the common slope is that of the model y ~ x + data set."
        ),
    );
    let center = if offset {
        format!(
            "\nX <- X - mean(X); Y <- Y - mean(Y)  # {}",
            ctx.tr(
                "centrés (voir plus haut) : mêmes tests, même pente",
                "centered (see above): same tests, same slope"
            )
        )
    } else {
        String::new()
    };
    s.code(&format!(
        r#"X <- unlist(lapply(point_sets, `[[`, "x"), use.names = FALSE)
Y <- unlist(lapply(point_sets, `[[`, "y"), use.names = FALSE){center}
G <- factor(rep(names(point_sets), sapply(point_sets, function(p) length(p$x))),
            levels = names(point_sets))
separate <- lm(Y ~ X * G)
common <- lm(Y ~ X + G)
single <- lm(Y ~ X)
slopes <- anova(common, separate)
print(slopes)
results$slopes_f <- slopes$F[2]
results$slopes_df1 <- slopes$Df[2]
results$slopes_df2 <- slopes$Res.Df[2]
results$slopes_p <- slopes[2, "Pr(>F)"]
if (results$slopes_p >= {alpha}) {{
  intercepts <- anova(single, common)
  print(intercepts)
  results$intercepts_f <- intercepts$F[2]
  results$intercepts_df1 <- intercepts$Df[2]
  results$intercepts_df2 <- intercepts$Res.Df[2]
  results$intercepts_p <- intercepts[2, "Pr(>F)"]
  results$pooled_slope <- unname(coef(common)["X"])
}}"#
    ));
    for (header, prefix) in
        [("Equality of the slopes", "slopes"), ("Equality of the intercepts", "intercepts")]
    {
        let Some(rows) = crate::book::section(ct, header) else { continue };
        let what = if prefix == "slopes" { "Slopes" } else { "Intercepts" };
        s.check(format!("{what}: F"), format!("results${prefix}_f"), cell(find(rows, "F"), 0));
        s.check(
            format!("{what}: DFn"),
            format!("results${prefix}_df1"),
            cell(find(rows, "DFn"), 0),
        );
        s.check(
            format!("{what}: DFd"),
            format!("results${prefix}_df2"),
            cell(find(rows, "DFd"), 0),
        );
        s.check(
            format!("{what}: P value"),
            format!("results${prefix}_p"),
            cell(find(rows, "P value"), 0),
        );
        if let Some(r) = find(rows, "Pooled slope") {
            s.check("Pooled slope", "results$pooled_slope", cell(Some(r), 0));
        }
    }
}

/// Exports a simple linear regression results sheet to CSV and R.
#[expect(clippy::unnecessary_wraps, reason = "signature shared by every analysis export")]
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let forced = ctx.s("force", "none") == "point";
    let means = ctx.s("replicates", "each") == "mean";
    let sets_var = variance_analysis::input::xy_sets(t, &ctx.input.datasets, means);
    let needed = if forced { 2 } else { 3 };
    let offset = offset_values(sets_var.iter().flat_map(|s| s.y.iter()))
        || offset_values(sets_var.iter().flat_map(|s| s.x.iter()));
    let (data, sets) = xy_wide(t, &ctx.input.datasets, ctx.opts.decimal_comma);
    let runs = ctx.params.bool("runs_test", false);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonne X, puis les Y de chaque série (une colonne par réplicat) ; une case vide \
             est une valeur manquante (NA).",
            "Column X, then the Ys of each data set (one column per replicate); an empty cell \
             is a missing value (NA).",
        ),
    );
    emit_points(&mut s, &sets, means, needed);
    emit_fit_line(ctx, &mut s, forced, offset, runs);
    check_lines(ctx, &mut s, &sets, runs);
    emit_line_comparison(ctx, &mut s, offset);
    Ok(ctx.finish(
        s,
        ctx.tr("Régression linéaire simple", "Simple linear regression").to_string(),
        CH_REGRESSION,
        data,
    ))
}
