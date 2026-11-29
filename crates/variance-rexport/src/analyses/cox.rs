//! Cox proportional hazards regression (`survival::coxph`), hazard ratios, global LR/Wald/
//! Score tests, Harrell's C concordance, and Grambsch-Therneau Schoenfeld proportional-hazards
//! test.

use super::{CH_SURVIVAL, Ctx};
use crate::Export;
use crate::book::{cell, find, interval, text_number};
use crate::data::{mv_wide, read_block};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use variance_core::results::RowStyle;

/// R code body fitting `survival::coxph` and extracting hazard ratios, tests, C-index, and PH.
const R_COX_BODY: &str = r#"df <- data[complete.cases(data), , drop = FALSE]; df <- droplevels(df)
time_v <- as.numeric(df[[t_col]]); event_v <- as.numeric(df[[e_col]])
keep <- pred_names[vapply(pred_names, function(k) !is.factor(df[[k]]) || nlevels(df[[k]]) >= 2L, TRUE)]
old_contr <- options(contrasts = c("contr.treatment", "contr.poly"))
X0 <- model.matrix(as.formula(paste("~", paste(sprintf("`%s`", keep), collapse = " + "))), data = df)[, -1L, drop = FALSE]
options(old_contr)
sdx <- apply(X0, 2, sd)
Z <- sweep(sweep(X0, 2, colMeans(X0)), 2, sdx, "/")
ctl <- coxph.control(eps = 1e-12, iter.max = 50, toler.chol = 1e-15)
fit <- tryCatch(suppressWarnings(coxph(Surv(time_v, event_v) ~ Z, ties = ties, control = ctl)), error = function(e) NULL)
results <- list(n = nrow(df), events = sum(event_v))
if (is.null(fit) || any(is.na(coef(fit))) || any(sqrt(diag(as.matrix(fit$var))) > 50 | abs(coef(fit)) > 15) || fit$iter >= 50) {
  results$warning <- 1
} else {
  results$warning <- 0; g <- coef(fit); pdim <- length(g); z <- qnorm(0.5 + conf / 2)
  f0 <- tryCatch(suppressWarnings(coxph(Surv(time_v, event_v) ~ Z, ties = ties, init = g,
                                        control = coxph.control(iter.max = 0))), error = function(e) NULL)
  Vz <- as.matrix(if (is.null(f0)) fit$var else f0$var)
  b <- g / sdx; V <- Vz / outer(sdx, sdx); se <- sqrt(diag(V))
  for (k in seq_len(pdim)) {
    lo <- b[k] - z * se[k]; hi <- b[k] + z * se[k]
    results[[paste0("b.", k)]] <- unname(b[k]); results[[paste0("se.", k)]] <- se[k]
    results[[paste0("ci_lo.", k)]] <- unname(lo); results[[paste0("ci_hi.", k)]] <- unname(hi)
    results[[paste0("z.", k)]] <- unname(abs(b[k] / se[k])); results[[paste0("p.", k)]] <- unname(2 * pnorm(-abs(b[k] / se[k])))
    results[[paste0("hr.", k)]] <- unname(exp(b[k]))
    results[[paste0("hr_ci_lo.", k)]] <- unname(exp(lo)); results[[paste0("hr_ci_hi.", k)]] <- unname(exp(hi))
  }
  lr <- 2 * (fit$loglik[2] - fit$loglik[1])
  results$lr_chi2 <- lr; results$lr_df <- pdim; results$lr_p <- pchisq(lr, pdim, lower.tail = FALSE)
  w <- as.numeric(t(g) %*% solve(Vz, g))
  results$wald_chi2 <- w; results$wald_df <- pdim; results$wald_p <- pchisq(w, pdim, lower.tail = FALSE)
  results$score_chi2 <- fit$score; results$score_df <- pdim; results$score_p <- pchisq(fit$score, pdim, lower.tail = FALSE)
  results$loglik <- fit$loglik[2]; results$m2ll <- -2 * fit$loglik[2]; results$aic <- -2 * fit$loglik[2] + 2 * pdim
  lp <- numeric(nrow(Z)); for (j in seq_along(g)) lp <- lp + Z[, j] * unname(g[j])
  conc <- 0; comp <- 0
  for (i in which(event_v == 1)) {
    j <- which(time_v > time_v[i]); comp <- comp + length(j)
    conc <- conc + sum(lp[i] > lp[j]) + 0.5 * sum(lp[i] == lp[j])
  }
  results$c_index <- conc / comp
  r_sc <- tryCatch(as.matrix(residuals(fit, type = "schoenfeld")), error = function(e) NULL)
  if (!is.null(r_sc) && nrow(r_sc) >= 3L) {
    tev <- as.numeric(rownames(r_sc)); d <- nrow(r_sc); rk <- rank(tev); gt <- rk - mean(rk); sg <- sum(gt^2)
    u <- colSums(gt * r_sc); Vu <- as.vector(Vz %*% u); rs <- sweep(d * r_sc %*% Vz, 2, g, "+")
    for (k in seq_len(pdim)) {
      chi <- d * Vu[k]^2 / (Vz[k, k] * sg)
      results[[paste0("ph_rho.", k)]] <- suppressWarnings(cor(rs[, k], rk))
      results[[paste0("ph_chi2.", k)]] <- chi; results[[paste0("ph_p.", k)]] <- pchisq(chi, 1, lower.tail = FALSE)
    }
    gl <- d * as.numeric(t(u) %*% Vz %*% u) / sg
    results$ph_global_chi2 <- gl; results$ph_global_p <- pchisq(gl, pdim, lower.tail = FALSE)
  }
}"#;

/// Checks Cox regression estimates, hazard ratios, global tests, and Schoenfeld PH diagnostics.
fn check_cox(ctx: &Ctx<'_>, s: &mut Script) {
    let est = ctx.book.rows("Parameter estimates");
    let tests = ctx.book.rows("Model tests");
    let se_row = find(tests, "Subjects / events");
    s.check("Subjects", "results$n", text_number(se_row, 0, 0, None));
    s.check("Events", "results$events", text_number(se_row, 0, 1, None));
    let warned = est.iter().any(|r| r.label == "Warning");
    s.check("Convergence warning", "results$warning", Expected::Value(f64::from(u8::from(warned))));
    if warned {
        return;
    }
    for (i, r) in est.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        let k = i + 1;
        s.check(format!("{}: estimate", r.label), format!("results[['b.{k}']]"), cell(Some(r), 0));
        s.check(format!("{}: SE", r.label), format!("results[['se.{k}']]"), cell(Some(r), 1));
        let (lo, hi) = interval(Some(r), 2);
        s.check(format!("{}: CI lower", r.label), format!("results[['ci_lo.{k}']]"), lo);
        s.check(format!("{}: CI upper", r.label), format!("results[['ci_hi.{k}']]"), hi);
        s.check(format!("{}: |z|", r.label), format!("results[['z.{k}']]"), cell(Some(r), 3));
        s.check(format!("{}: P value", r.label), format!("results[['p.{k}']]"), cell(Some(r), 4));
    }
    for (i, r) in
        ctx.book.rows("Hazard ratios").iter().filter(|r| r.style == RowStyle::Normal).enumerate()
    {
        let k = i + 1;
        s.check(format!("{}: HR", r.label), format!("results[['hr.{k}']]"), cell(Some(r), 0));
        let (lo, hi) = interval(Some(r), 1);
        s.check(format!("{}: HR CI lower", r.label), format!("results[['hr_ci_lo.{k}']]"), lo);
        s.check(format!("{}: HR CI upper", r.label), format!("results[['hr_ci_hi.{k}']]"), hi);
    }
    for (label, key) in [
        ("Partial likelihood ratio test", "lr"),
        ("Wald test", "wald"),
        ("Score (logrank) test", "score"),
    ] {
        let r = find(tests, label);
        s.check(format!("{label}: chi-square"), format!("results${key}_chi2"), cell(r, 0));
        s.check(format!("{label}: df"), format!("results${key}_df"), cell(r, 1));
        s.check(format!("{label}: P value"), format!("results${key}_p"), cell(r, 2));
    }
    s.check(
        "Partial log likelihood",
        "results$loglik",
        cell(find(tests, "Partial log likelihood"), 0),
    );
    s.check("-2*Log likelihood", "results$m2ll", cell(find(tests, "-2*Log likelihood"), 0));
    s.check("AIC", "results$aic", cell(find(tests, "AIC"), 0));
    s.check("Harrell's C", "results$c_index", cell(find(tests, "Harrell's C (concordance)"), 0));
    let ph = ctx.book.rows("Proportional hazards");
    let mut k = 0usize;
    for r in ph.iter().filter(|r| r.style == RowStyle::Normal) {
        if r.label == "Global test" {
            s.check("PH global chi-square", "results$ph_global_chi2", cell(Some(r), 1));
            s.check("PH global P value", "results$ph_global_p", cell(Some(r), 2));
        } else {
            k += 1;
            s.check(
                format!("PH {}: rho", r.label),
                format!("results[['ph_rho.{k}']]"),
                cell(Some(r), 0),
            );
            s.check(
                format!("PH {}: chi-square", r.label),
                format!("results[['ph_chi2.{k}']]"),
                cell(Some(r), 1),
            );
            s.check(
                format!("PH {}: P value", r.label),
                format!("results[['ph_p.{k}']]"),
                cell(Some(r), 2),
            );
        }
    }
}

/// Exports a Cox proportional hazards regression results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let time_var = variance_analysis::input::dataset_param(ctx.input, "time", 0);
    let event_var = variance_analysis::input::dataset_param(ctx.input, "event", 1);
    let mut preds: Vec<usize> = ctx
        .params
        .numbers("predictors")
        .iter()
        .map(|&v| v as usize)
        .filter(|&d| d != time_var && d != event_var && d < t.datasets.len())
        .collect();
    if preds.is_empty() {
        preds = (0..t.datasets.len()).filter(|&d| d != time_var && d != event_var).collect();
    }
    let mut vars = vec![time_var, event_var];
    vars.extend(&preds);
    let (data, cols) = mv_wide(t, &vars, ctx.opts.decimal_comma);
    let ties = if ctx.s("ties", "efron") == "breslow" { "breslow" } else { "efron" };
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    s.package("survival");
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Temps de survie, indicateur d'événement (1 = événement, 0 = censuré) et covariables.",
            "Survival time, event indicator (1 = event, 0 = censored) and covariates.",
        ),
    );
    s.section("Régression de Cox à risques proportionnels", "Cox proportional hazards regression");
    s.note(
        "Modèle de Cox ajusté par survival::coxph() (ex aequo selon Efron ou Breslow) sur les \
         covariables centrées et réduites, avec indice C de Harrell et test de Grambsch-Therneau \
         sur les résidus de Schoenfeld.",
        "Cox model fitted with survival::coxph() (Efron or Breslow ties) on standardized \
         covariates, with Harrell's C index and Grambsch-Therneau test on Schoenfeld residuals.",
    );
    let mut flines = Vec::new();
    for c in &cols[2..] {
        if !c.levels.is_empty() {
            flines.push(format!(
                "data[[{n}]] <- factor(data[[{n}]], levels = {lv})",
                n = rstr(&c.name),
                lv = rstr_vec(&c.levels)
            ));
        }
    }
    if !flines.is_empty() {
        s.code(&flines.join("\n"));
    }
    let pred_names: Vec<String> = cols[2..].iter().map(|c| c.name.clone()).collect();
    s.code(&format!(
        "if (!requireNamespace(\"survival\", quietly = TRUE)) stop({msg})\nlibrary(survival)\n\
         t_col <- {t_col}; e_col <- {e_col}; pred_names <- {pred_names}; ties <- {ties}; conf <- {conf}",
        msg = rstr(ctx.tr(
            "ce script a besoin du paquet survival : install.packages(\"survival\")",
            "this script needs the survival package: install.packages(\"survival\")",
        )),
        t_col = rstr(&cols[0].name),
        e_col = rstr(&cols[1].name),
        pred_names = rstr_vec(&pred_names),
        ties = rstr(ties),
    ));
    s.code(R_COX_BODY);
    check_cox(ctx, &mut s);
    ctx.finish(
        s,
        ctx.tr("Régression de Cox", "Cox proportional hazards regression").to_string(),
        CH_SURVIVAL,
        data,
    )
}
