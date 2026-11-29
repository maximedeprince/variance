//! Nested t test and nested one-way ANOVA: REML mixed-effects model (`lme4::lmer`),
//! pooled-replicates fallback when the unit variance is zero, or unit-means analysis.

use super::{CH_GROUPS, Ctx, need_raw_values};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_core::results::RowStyle;

/// Extracts nested observations into a long-format CSV `(Group, Unit, Value)`.
fn build_nested_csv(ctx: &Ctx<'_>) -> Result<(String, Vec<String>, bool), RExportError> {
    let t = ctx.table();
    let mut group_names = Vec::new();
    let mut rows: Vec<(String, String, f64)> = Vec::new();
    let mut unit_id = 0usize;
    let mut any_within_var = false;
    let raw_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let unique_titles = unique_names(&raw_titles);
    for (gi, &d) in ctx.input.datasets.iter().enumerate() {
        let mut group_has_data = false;
        for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
            let vals: Vec<f64> = sc.iter().filter_map(variance_core::Cell::num).collect();
            if vals.is_empty() {
                continue;
            }
            group_has_data = true;
            unit_id += 1;
            let uname = format!("U{unit_id}_S{}", k + 1);
            if vals.len() > 1 && vals.iter().any(|&v| (v - vals[0]).abs() > 0.0) {
                any_within_var = true;
            }
            for v in vals {
                rows.push((unique_titles[gi].clone(), uname.clone(), v));
            }
        }
        if group_has_data {
            group_names.push(unique_titles[gi].clone());
        }
    }
    if group_names.len() < 2 {
        return Err(RExportError::Data(
            "Nested analyses need at least two groups with data.".into(),
        ));
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Group".into(), "Unit".into(), "Value".into()]);
    for (g, u, v) in &rows {
        csv.line(&[Field::Text(g), Field::Text(u), Field::Num(Some(*v))]);
    }
    Ok((csv.finish(), group_names, any_within_var))
}

/// Detects the active analysis path (1 = mixed REML, 2 = pooled, 3 = unit means) and header.
fn detect_path(ctx: &Ctx<'_>) -> (u8, String) {
    let tab = ctx.book.rows("Nested results");
    for r in tab.iter().filter(|r| r.style == RowStyle::Header) {
        if r.label.ends_with("(mixed model, REML)") {
            return (1, r.label.clone());
        }
        if r.label.ends_with("on the pooled replicates") {
            return (2, r.label.clone());
        }
        if r.label == "Nested t test" || r.label == "Nested one-way ANOVA" {
            return (3, r.label.clone());
        }
    }
    (1, String::new())
}

/// R code body for nested mixed-model / pooled / unit-means paths.
const R_NESTED_BODY: &str = r#"ys <- data$Value - data$Value[1]
data$ys <- ys
units <- split(ys, data$Unit)
unit_grp <- vapply(split(as.integer(data$Group), data$Unit), `[`, 0L, 1L)
nsub <- length(units); N <- nrow(data)
within_ss <- sum(vapply(units, function(u) sum((u - mean(u))^2), 0))
estimable <- mode != "nobound" && N > g && nsub >= 2L &&
  within_ss > (64 * .Machine$double.eps)^2 * sum(ys^2)
two_grp <- function(a, b) {
  tt <- t.test(b, a, var.equal = TRUE, alternative = alt)
  ci <- t.test(b, a, var.equal = TRUE, conf.level = conf)$conf.int
  results$t <<- unname(tt$statistic); results$df <<- unname(tt$parameter); results$p <<- tt$p.value
  results$diff <<- mean(b) - mean(a); results$ci_lo <<- ci[1]; results$ci_hi <<- ci[2]
}
many_grp <- function(groups_l) {
  yy <- unlist(groups_l); ff <- factor(rep(seq_along(groups_l), lengths(groups_l)))
  a <- anova(lm(yy ~ ff))
  results$f <<- a["ff", "F value"]; results$dfn <<- a["ff", "Df"]
  results$dfd <<- a["Residuals", "Df"]; results$p <<- a["ff", "Pr(>F)"]
}
if (estimable) {
  ctl <- lme4::lmerControl(optimizer = "bobyqa",
                           optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                           check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore",
                           calc.derivs = FALSE)
  fit <- suppressMessages(lme4::lmer(ys ~ Group + (1 | Unit), data = data, REML = TRUE, control = ctl))
  dev <- lme4::lmer(ys ~ Group + (1 | Unit), data = data, REML = TRUE, devFunOnly = TRUE,
                    control = lme4::lmerControl(check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore"))
  th <- unname(lme4::getME(fit, "theta")); ols <- NULL
  vc <- as.data.frame(lme4::VarCorr(fit)); s2u <- vc$vcov[vc$grp == "Unit"]; s2 <- sigma(fit)^2
  if (th > 0 && dev(0) <= dev(th) + 1e-12 * abs(dev(th))) {
    ols <- lm(ys ~ Group, data = data); s2u <- 0; s2 <- summary(ols)$sigma^2
  }
  if (mode == "remove" && s2u <= 1e-10 * s2) {
    results$path <- 2
    vals <- lapply(seq_len(g), function(k) ys[as.integer(data$Group) == k])
    if (g == 2L) two_grp(vals[[1]], vals[[2]]) else many_grp(vals)
  } else {
    results$path <- 1
    if (is.null(ols)) { b <- lme4::fixef(fit)[-1]; V <- as.matrix(vcov(fit))[-1, -1, drop = FALSE] }
    else { b <- coef(ols)[-1]; V <- as.matrix(vcov(ols))[-1, -1, drop = FALSE] }
    df2 <- nsub - g
    if (g == 2L) {
      se <- sqrt(V[1, 1]); tv <- unname(b[1] / se); tc <- qt(0.5 + conf / 2, df2)
      results$t <- tv; results$df <- df2; results$p <- 2 * pt(-abs(tv), df2)
      results$diff <- unname(b[1]); results$ci_lo <- unname(b[1] - tc * se); results$ci_hi <- unname(b[1] + tc * se)
    } else {
      fv <- as.numeric(t(b) %*% solve(V, b)) / (g - 1)
      results$f <- fv; results$dfn <- g - 1; results$dfd <- df2
      results$p <- pf(fv, g - 1, df2, lower.tail = FALSE)
    }
    results$var_units <- s2u; results$var_within <- s2; results$icc <- s2u / (s2u + s2)
    l0 <- as.numeric(logLik(lm(ys ~ Group, data = data), REML = TRUE))
    l1 <- if (is.null(ols)) as.numeric(logLik(fit)) else l0
    results$lrt_chi2 <- max(0, 2 * (l1 - l0))
    results$lrt_p <- 0.5 * pchisq(results$lrt_chi2, 1, lower.tail = FALSE)
    results$n_units <- nsub
  }
} else {
  results$path <- 3
  means <- lapply(seq_len(g), function(k) vapply(units[unit_grp == k], mean, 0))
  if (g == 2L) two_grp(means[[1]], means[[2]]) else many_grp(means)
  wdf <- sum(lengths(units) - 1L)
  results$var_within <- if (wdf > 0L) within_ss / wdf else NaN
  nbar <- N / nsub; dfu <- sum(lengths(means) - 1L)
  ssu <- sum(vapply(means, function(m) sum((m - mean(m))^2), 0))
  msu <- if (dfu > 0L) nbar * ssu / dfu else NaN
  results$var_units <- (msu - results$var_within) / nbar
  results$n_units <- nsub
}"#;

/// Emits the R code for the nested mixed-model / pooled / unit-means decision.
fn emit_nested_code(ctx: &Ctx<'_>, s: &mut Script, g: usize, needs_lme4: bool) {
    let mode = ctx.s("zero_variance", "keep");
    let conf = rnum(ctx.conf());
    let alt = ctx.alternative();
    if needs_lme4 {
        s.package("lme4");
    }
    s.section("Analyse nichée", "Nested analysis");
    s.note(
        "Un modèle mixte REML (intercept aléatoire par unité expérimentale / sous-colonne) \
         compare les groupes en tenant compte de la dépendance des réplicats techniques. \
         Selon l'option choisie, si la variance entre unités est nulle, le terme aléatoire \
         peut être conservé, retiré (réplicats réunis) ou remplacé par l'analyse des moyennes \
         d'unités.",
        "A REML mixed-effects model (random intercept per experimental unit / subcolumn) \
         compares the groups while accounting for nested technical replicates. Depending on \
         the option, zero between-unit variance keeps the random term, drops it (pooled \
         replicates), or analyses the unit means.",
    );
    if needs_lme4 {
        s.code(&format!(
            "if (!requireNamespace(\"lme4\", quietly = TRUE)) stop({})",
            rstr(ctx.tr(
                "ce script a besoin du paquet lme4 : install.packages(\"lme4\")",
                "this script needs the lme4 package: install.packages(\"lme4\")",
            ))
        ));
    }
    s.code(&format!(
        "old_contr <- options(contrasts = c(\"contr.treatment\", \"contr.poly\"))\nmode <- {mode}; \
         conf <- {conf}; alt <- {alt}; g <- {g}L",
        mode = rstr(&mode),
        alt = rstr(alt),
    ));
    s.code(R_NESTED_BODY);
    s.code("options(old_contr)");
}

/// Checks every nested-analysis result row against Variance's `Nested results` tab.
fn check_nested(ctx: &Ctx<'_>, s: &mut Script, path: u8, header: &str) {
    let sec = ctx.book.section("Nested results", header);
    let tol = if path == 1 { 1e-4 } else { 1e-6 };
    if find(sec, "t").is_some() {
        s.check_tol("t", "results$t", cell(find(sec, "t"), 0), tol, 0.0);
        s.check("df", "results$df", cell(find(sec, "df"), 0));
        s.check_tol("P value", "results$p", cell(find(sec, "P value"), 0), tol, 0.0);
        s.check_tol(
            "Difference between means (B - A)",
            "results$diff",
            cell(find(sec, "Difference between means (B - A)"), 0),
            tol,
            0.0,
        );
        let cl = ctx.ci_label();
        let (lo, hi) = interval(find(sec, &cl), 0);
        s.check_tol(format!("{cl}, lower limit"), "results$ci_lo", lo, tol, 0.0);
        s.check_tol(format!("{cl}, upper limit"), "results$ci_hi", hi, tol, 0.0);
    } else {
        s.check_tol("F", "results$f", cell(find(sec, "F"), 0), tol, 0.0);
        s.check("DFn", "results$dfn", cell(find(sec, "DFn"), 0));
        s.check("DFd", "results$dfd", cell(find(sec, "DFd"), 0));
        s.check_tol("P value", "results$p", cell(find(sec, "P value"), 0), tol, 0.0);
    }
    let vc = ctx.book.section_prefix("Nested results", "Variance components");
    if !vc.is_empty() {
        let vw = cell(find(vc, "Variance within subcolumns (replicates)"), 0);
        let vw_abs = vw.value().map_or(0.0, f64::abs);
        s.check_tol(
            "Variance between subcolumns (units)",
            "results$var_units",
            cell(find(vc, "Variance between subcolumns (units)"), 0),
            tol,
            1e-6 * vw_abs.max(1e-12),
        );
        s.check_tol("Variance within subcolumns (replicates)", "results$var_within", vw, tol, 0.0);
        if path == 1 {
            s.check_tol(
                "Intraclass correlation",
                "results$icc",
                cell(find(vc, "Intraclass correlation"), 0),
                tol,
                1e-6,
            );
            s.check_tol(
                "Likelihood ratio chi-square",
                "results$lrt_chi2",
                cell(find(vc, "Likelihood ratio χ² (variance between subcolumns)"), 0),
                tol,
                1e-5,
            );
            s.check_tol(
                "P value (variance between subcolumns)",
                "results$lrt_p",
                cell(find(vc, "P value (variance between subcolumns)"), 0),
                tol,
                1e-5,
            );
        }
        s.check(
            "Number of experimental units",
            "results$n_units",
            cell(find(vc, "Number of experimental units"), 0),
        );
    }
}

/// Exports a nested t test or nested one-way ANOVA results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>, is_anova: bool) -> Result<Export, RExportError> {
    need_raw_values(ctx.table())?;
    let (data, group_names, any_within_var) = build_nested_csv(ctx)?;
    let (path, header) = detect_path(ctx);
    let mode = ctx.s("zero_variance", "keep");
    let needs_lme4 = mode != "nobound" && any_within_var;
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par réplicat : Group = groupe, Unit = unité expérimentale (sous-colonne), \
             Value = valeur mesurée.",
            "One row per replicate: Group = group, Unit = experimental unit (subcolumn), Value = \
             measured value.",
        ),
    );
    s.section("Groupes et unités", "Groups and units");
    s.code(&format!(
        "data$Group <- factor(data$Group, levels = {})\ndata$Unit <- factor(data$Unit, levels = \
         unique(data$Unit))\nresults <- list()",
        rstr_vec(&group_names)
    ));
    emit_nested_code(ctx, &mut s, group_names.len(), needs_lme4);
    check_nested(ctx, &mut s, path, &header);
    let title = if is_anova {
        ctx.tr("ANOVA à un facteur nichée", "Nested one-way ANOVA")
    } else {
        ctx.tr("Test t niché", "Nested t test")
    };
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}
