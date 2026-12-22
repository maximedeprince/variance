//! Simple and multiple binary logistic regression (binomial GLM with logit link, odds ratios,
//! pseudo-R², Hosmer-Lemeshow goodness of fit, ROC AUC, and classification table).

use super::{CH_REGRESSION, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{mv_wide, read_block, xy_wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Shared R helper computing ROC area, Hanley-McNeil SE, score CI, and P value.
fn emit_roc_helper(s: &mut Script) {
    s.code(
        r"roc_area <- function(cc, pp, conf) {
  nC <- length(cc); nP <- length(pp)
  A <- mean(outer(pp, cc, function(a, b) (a > b) + 0.5 * (a == b)))
  se_at <- function(th) sqrt((th * (1 - th) + (nP - 1) * (th / (2 - th) - th^2) +
                              (nC - 1) * (2 * th^2 / (1 + th) - th^2)) / (nP * nC))
  z <- qnorm(0.5 + conf / 2); gap <- function(th) abs(A - th) - z * se_at(th)
  solve_b <- function(inside, outside) {
    if (gap(outside) <= 0) return(outside)
    for (it in 1:200) { mid <- (inside + outside) / 2; if (gap(mid) > 0) outside <- mid else inside <- mid }
    (inside + outside) / 2
  }
  N <- nP + nC; tt <- table(c(cc, pp))
  se0 <- sqrt(((N + 1) - sum(tt^3 - tt) / (N * (N - 1))) / (12 * nP * nC))
  list(auc = A, se = se_at(A), lo = solve_b(A, 0), hi = solve_b(A, 1), p = 2 * pnorm(-abs((A - 0.5) / se0)))
}",
    );
}

/// Checks one data set of simple logistic regression against `Main results`.
fn check_simple_set(ctx: &Ctx<'_>, s: &mut Script, j: usize, nm: &str) {
    let tab = ctx.book.rows("Main results");
    let has_text = |r: Option<&variance_core::results::ResultRow>| {
        matches!(r.and_then(|r| r.cells.get(j)), Some(ResultValue::Text(_)))
    };
    if has_text(find(tab, "Could not fit")) {
        return;
    }
    let key = |q: &str| format!("results[[{}]]", rstr(&format!("{q}.{nm}")));
    let data_sec = ctx.book.section("Main results", "Data");
    s.check(format!("{nm}: N"), key("n"), cell(find(data_sec, "Number of observations"), j));
    let warned = has_text(find(tab, "Warning"));
    s.check(
        format!("{nm}: convergence warning"),
        key("warning"),
        Expected::Value(f64::from(u8::from(warned))),
    );
    if warned {
        return;
    }
    let best = ctx.book.section("Main results", "Fitted parameters");
    let se_sec = ctx.book.section("Main results", "Std. Error");
    let ci_sec = ctx.book.section("Main results", &ctx.ci_label());
    let gof = ctx.book.section("Main results", "Goodness of fit");
    let lrt = ctx.book.section("Main results", "Likelihood ratio test");
    for (label, k) in [
        ("β0 (intercept)", "b0"),
        ("β1 (slope)", "b1"),
        ("X where Y = 50%", "x50"),
        ("Odds ratio (per unit X)", "or"),
    ] {
        s.check(format!("{nm}: {label}"), key(k), cell(find(best, label), j));
    }
    s.check(format!("{nm}: SE(β0)"), key("se_b0"), cell(find(se_sec, "β0"), j));
    s.check(format!("{nm}: SE(β1)"), key("se_b1"), cell(find(se_sec, "β1"), j));
    for (label, k) in [("β0", "ci_b0"), ("β1", "ci_b1"), ("Odds ratio", "or_ci")] {
        let (lo, hi) = interval(find(ci_sec, label), j);
        s.check(format!("{nm}: {label} CI lower"), key(&format!("{k}_lo")), lo);
        s.check(format!("{nm}: {label} CI upper"), key(&format!("{k}_hi")), hi);
    }
    s.check(format!("{nm}: Tjur R²"), key("tjur"), cell(find(gof, "Tjur's R squared"), j));
    s.check(
        format!("{nm}: Cox-Snell R²"),
        key("coxsnell"),
        cell(find(gof, "Cox-Snell's R squared"), j),
    );
    s.check(format!("{nm}: Deviance"), key("deviance"), cell(find(gof, "Deviance"), j));
    s.check(format!("{nm}: LR chi-square"), key("lr_chi2"), cell(find(lrt, "Chi-square"), j));
    s.check(format!("{nm}: LR P value"), key("lr_p"), cell(find(lrt, "P value"), j));
    s.check(format!("{nm}: Wald P value"), key("wald_p"), cell(find(lrt, "Wald P value (β1)"), j));
    let auc = ctx.book.section("Main results", "Area under the ROC curve");
    if !auc.is_empty() {
        s.check(format!("{nm}: ROC AUC"), key("auc"), cell(find(auc, "Area"), j));
        s.check(format!("{nm}: ROC SE"), key("auc_se"), cell(find(auc, "Std. Error"), j));
        let (lo, hi) = interval(find(auc, &ctx.ci_label()), j);
        s.check(format!("{nm}: ROC CI lower"), key("auc_ci_lo"), lo);
        s.check(format!("{nm}: ROC CI upper"), key("auc_ci_hi"), hi);
        s.check(format!("{nm}: ROC P value"), key("auc_p"), cell(find(auc, "P value"), j));
    }
}

/// Exports a simple logistic regression results sheet to CSV and R.
pub fn export_simple(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    if sets.is_empty() {
        return Err(RExportError::Data(
            "Simple logistic regression needs at least one XY data set.".into(),
        ));
    }
    let conf = rnum(ctx.conf());
    let do_roc = ctx.params.bool("roc", true);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonne X (prédicteur) et colonnes Y binaires (0 ou 1) de chaque série.",
            "Column X (predictor) and binary Y columns (0 or 1) of each data set.",
        ),
    );
    s.section("Régression logistique simple", "Simple logistic regression");
    s.note(
        "Régression logistique binomiale (glm, lien logit) ajustée sur X centré, avec matrice \
         d'information évaluée aux estimations finales, rapport de cotes exp(β1), pseudo-R² et \
         aire sous la courbe ROC.",
        "Binomial logistic regression (glm, logit link) fitted on centered X, with Fisher \
         information evaluated at the final estimates, odds ratio exp(β1), pseudo-R² and ROC AUC.",
    );
    if do_roc {
        emit_roc_helper(&mut s);
    }
    s.code(&format!("conf <- {conf}; z <- qnorm(0.5 + conf / 2); results <- list()"));
    let tab_cols = ctx.book.columns("Main results");
    for (j, set) in sets.iter().enumerate() {
        let nm = tab_cols.get(j).map_or(set.title.as_str(), String::as_str);
        s.code(&format!(
            r#"ycols <- {ycols}; xx <- numeric(0); yy <- numeric(0)
for (cn in ycols) {{
  ok <- !is.na(data$X) & !is.na(data[[cn]])
  xx <- c(xx, data$X[ok]); yy <- c(yy, data[[cn]][ok])
}}
nm <- {nm}; put <- function(k, v) results[[paste0(k, ".", nm)]] <<- v
n <- length(xx)
if (n >= 3L && length(unique(xx)) >= 2L && all(yy %in% c(0, 1))) {{
  xm <- mean(xx); xc <- xx - xm
  fit <- tryCatch(suppressWarnings(glm(yy ~ xc, family = binomial(),
                                       control = glm.control(epsilon = 1e-14, maxit = 200))),
                  error = function(e) NULL)
  if (!is.null(fit) && !any(is.na(coef(fit)))) {{
    put("n", n); cf <- coef(fit)
    if (abs(cf[2]) * sqrt(mean(xc^2)) < 1e-10) {{
      fit$coefficients[2] <- 0; cf[2] <- 0; mu <- rep(plogis(unname(cf[1])), n)
    }} else {{
      mu <- plogis(unname(cf[1]) + unname(cf[2]) * xc)
    }}
    if (!fit$converged || any(mu < 1e-10 | mu > 1 - 1e-10)) {{
      put("warning", 1)
    }} else {{
      put("warning", 0); sx <- sqrt(mean(xc^2))
      Vs <- solve(crossprod(cbind(1, xc / sx) * sqrt(mu * (1 - mu))))
      V <- matrix(c(Vs[1, 1], Vs[1, 2] / sx, Vs[1, 2] / sx, Vs[2, 2] / sx^2), 2)
      b1 <- unname(cf[2]); b0 <- unname(cf[1]) - b1 * xm
      se1 <- sqrt(V[2, 2]); se0 <- sqrt(V[1, 1] - 2 * xm * V[1, 2] + xm^2 * V[2, 2])
      put("b0", b0); put("b1", b1); put("x50", -b0 / b1); put("or", exp(b1))
      put("se_b0", se0); put("se_b1", se1)
      put("ci_b0_lo", b0 - z * se0); put("ci_b0_hi", b0 + z * se0)
      put("ci_b1_lo", b1 - z * se1); put("ci_b1_hi", b1 + z * se1)
      put("or_ci_lo", exp(b1 - z * se1)); put("or_ci_hi", exp(b1 + z * se1))
      put("tjur", mean(mu[yy == 1]) - mean(mu[yy == 0]))
      ll <- -fit$deviance / 2; ll0 <- -fit$null.deviance / 2
      put("coxsnell", 1 - exp(2 * (ll0 - ll) / n)); put("deviance", fit$deviance)
      chi <- fit$null.deviance - fit$deviance
      put("lr_chi2", chi); put("lr_p", pchisq(chi, 1, lower.tail = FALSE))
      put("wald_p", 2 * pnorm(-abs(b1 / se1)))
      if ({do_roc} && any(yy == 0) && any(yy == 1)) {{
        r <- roc_area(mu[yy == 0], mu[yy == 1], conf)
        put("auc", r$auc); put("auc_se", r$se); put("auc_ci_lo", r$lo)
        put("auc_ci_hi", r$hi); put("auc_p", r$p)
      }}
    }}
  }}
}}"#,
            ycols = rstr_vec(&set.columns),
            nm = rstr(nm),
            do_roc = if do_roc { "TRUE" } else { "FALSE" },
        ));
        check_simple_set(ctx, &mut s, j, nm);
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Régression logistique simple", "Simple logistic regression").to_string(),
        CH_REGRESSION,
        data,
    ))
}

/// Checks multiple logistic regression estimates, odds ratios, goodness of fit, and classification.
fn check_multiple(ctx: &Ctx<'_>, s: &mut Script) {
    let est = ctx.book.rows("Parameter estimates");
    let cls = ctx.book.rows("Classification");
    let tot = find(cls, "Total");
    let n_obs: f64 = (0..2)
        .filter_map(|j| match tot.and_then(|r| r.cells.get(j)) {
            Some(ResultValue::Integer(v)) => Some(*v as f64),
            Some(ResultValue::Number(v)) => Some(*v),
            _ => None,
        })
        .sum();
    s.check("Number of observations", "results$n", Expected::Value(n_obs));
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
        ctx.book.rows("Odds ratios").iter().filter(|r| r.style == RowStyle::Normal).enumerate()
    {
        let k = i + 1;
        s.check(format!("{}: OR", r.label), format!("results[['or.{k}']]"), cell(Some(r), 0));
        let (lo, hi) = interval(Some(r), 1);
        s.check(format!("{}: OR CI lower", r.label), format!("results[['or_ci_lo.{k}']]"), lo);
        s.check(format!("{}: OR CI upper", r.label), format!("results[['or_ci_hi.{k}']]"), hi);
    }
    let gof = ctx.book.rows("Goodness of fit");
    for (label, key, with_p) in [
        ("Tjur's R squared", "tjur", false),
        ("McFadden's R squared", "mcfadden", false),
        ("Cox-Snell's R squared", "coxsnell", false),
        ("Nagelkerke's R squared", "nagelkerke", false),
        ("Log likelihood ratio (G squared)", "g2", true),
        ("Hosmer-Lemeshow statistic", "hl", true),
        ("AICc", "aicc", false),
        ("Area under the ROC curve", "auc", true),
    ] {
        if let Some(r) = find(gof, label) {
            s.check(label, format!("results${key}"), cell(Some(r), 0));
            if with_p {
                s.check(format!("{label}: P value"), format!("results${key}_p"), cell(Some(r), 1));
            }
        }
    }
    for (label, key) in [("Observed 0", "obs0"), ("Observed 1", "obs1"), ("Total", "total")] {
        let r = find(cls, label);
        s.check(format!("{label}: pred 0"), format!("results${key}_pred0"), cell(r, 0));
        s.check(format!("{label}: pred 1"), format!("results${key}_pred1"), cell(r, 1));
        s.check(format!("{label}: % correct"), format!("results${key}_pct"), cell(r, 2));
    }
}

/// R code body fitting multiple logistic regression and computing diagnostics.
const R_MULTI_LOGISTIC_BODY: &str = r#"df <- data[complete.cases(data), , drop = FALSE]
yv <- df[[y_col]]
y <- if (is.factor(yv)) as.numeric(yv == levels(yv)[2L]) else as.numeric(yv)
cols_l <- lapply(pred_names, function(k) {
  x <- df[[k]]
  if (is.factor(x)) {
    lv <- levels(droplevels(x)); if (length(lv) < 2L) return(list())
    out <- lapply(lv[-1L], function(l) as.numeric(x == l)); names(out) <- paste0(k, "[", lv[-1L], "]"); out
  } else { out <- list(as.numeric(x)); names(out) <- k; out }
})
all_c <- unlist(cols_l, recursive = FALSE)
if (interactions && length(pred_names) > 1L) {
  for (a in 1:(length(pred_names) - 1L)) for (b in (a + 1L):length(pred_names))
    for (ca in names(cols_l[[a]])) for (cb in names(cols_l[[b]]))
      all_c[[paste0(ca, ":", cb)]] <- cols_l[[a]][[ca]] * cols_l[[b]][[cb]]
}
X <- cbind(Intercept = 1, do.call(cbind, all_c)); n <- nrow(X); k <- ncol(X)
m <- c(0, colMeans(X[, -1L, drop = FALSE]))
sc <- c(1, apply(X[, -1L, drop = FALSE], 2, function(u) sqrt(mean((u - mean(u))^2))))
Z <- sweep(sweep(X, 2, m), 2, sc, "/"); Z[, 1] <- 1
fit <- suppressWarnings(glm.fit(Z, y, family = binomial(), control = glm.control(epsilon = 1e-10, maxit = 100)))
more <- tryCatch(suppressWarnings(glm.fit(Z, y, family = binomial(), start = fit$coefficients,
                                          control = glm.control(epsilon = 1e-14, maxit = 200))), error = function(e) NULL)
mu <- fit$fitted.values; results <- list(n = n)
far <- !is.null(more) && any(more$fitted.values < 1e-10 | more$fitted.values > 1 - 1e-10)
if (!fit$converged || far || any(mu < 1e-10 | mu > 1 - 1e-10)) {
  results$warning <- 1
} else {
  results$warning <- 0; z <- qnorm(0.5 + conf / 2)
  gam <- if (isTRUE(more$converged) && more$rank == k) more$coefficients else fit$coefficients
  small <- seq_along(gam) > 1L & abs(gam) < 1e-10
  if (any(small)) gam[small] <- 0
  eta <- numeric(n); for (j in seq_len(k)) eta <- eta + Z[, j] * unname(gam[j])
  mu <- plogis(eta)
  Vz <- chol2inv(qr.R(qr(Z * sqrt(mu * (1 - mu)))))
  Tm <- diag(1 / sc, k); Tm[1, -1] <- -m[-1] / sc[-1]
  b <- as.vector(Tm %*% gam); V <- Tm %*% Vz %*% t(Tm); se <- sqrt(diag(V))
  for (j in seq_len(k)) {
    lo <- b[j] - z * se[j]; hi <- b[j] + z * se[j]
    results[[paste0("b.", j)]] <- b[j]; results[[paste0("se.", j)]] <- se[j]
    results[[paste0("ci_lo.", j)]] <- lo; results[[paste0("ci_hi.", j)]] <- hi
    results[[paste0("z.", j)]] <- abs(b[j] / se[j]); results[[paste0("p.", j)]] <- 2 * pnorm(-abs(b[j] / se[j]))
    results[[paste0("or.", j)]] <- exp(b[j]); results[[paste0("or_ci_lo.", j)]] <- exp(lo); results[[paste0("or_ci_hi.", j)]] <- exp(hi)
  }
  ll <- sum(y * log(mu) + (1 - y) * log(1 - mu)); yb <- mean(y)
  ll0 <- sum(y * log(yb) + (1 - y) * log(1 - yb))
  results$tjur <- mean(mu[y == 1]) - mean(mu[y == 0]); results$mcfadden <- 1 - ll / ll0
  results$coxsnell <- 1 - exp(2 * (ll0 - ll) / n)
  results$nagelkerke <- results$coxsnell / (1 - exp(2 * ll0 / n))
  results$g2 <- 2 * (ll - ll0); results$g2_p <- pchisq(results$g2, k - 1, lower.tail = FALSE)
  if (n >= 20L) {
    idx <- order(mu, method = "radix"); ps <- mu[idx]; tie <- c(FALSE, abs(diff(ps)) <= 1e-12)
    distinct <- 1L + sum(!tie[-1L])
    bounds <- if (distinct < 10L) { st <- which(!tie); cbind(st - 1L, c(st[-1L] - 1L, n)) }
              else { g_i <- 0:9; cbind((g_i * n) %/% 10L, ((g_i + 1L) * n) %/% 10L) }
    if (nrow(bounds) >= 3L) {
      hl <- 0
      for (r in seq_len(nrow(bounds))) {
        sub <- idx[(bounds[r, 1] + 1L):bounds[r, 2]]
        o <- sum(y[sub]); e <- sum(mu[sub]); den <- e * (1 - e / length(sub))
        if (den > 0) hl <- hl + (o - e)^2 / den
      }
      results$hl <- hl; results$hl_p <- pchisq(hl, nrow(bounds) - 2L, lower.tail = FALSE)
    }
  }
  results$aicc <- -2 * ll + 2 * k + 2 * k * (k + 1) / (n - k - 1)
  # Probabilities equal up to rounding are ties, and reach the cutoff that they equal.
  o <- order(mu); g <- cumsum(c(TRUE, diff(mu[o]) > 1e-12)); pr <- mu; pr[o] <- mu[o][match(g, g)]
  if (any(y == 0) && any(y == 1)) { r <- roc_area(pr[y == 0], pr[y == 1], conf); results$auc <- r$auc; results$auc_p <- r$p }
  pr1 <- pr >= cutoff - 1e-12
  a <- sum(y == 0 & !pr1); bb <- sum(y == 0 & pr1); cc <- sum(y == 1 & !pr1); dd <- sum(y == 1 & pr1)
  results$obs0_pred0 <- a; results$obs0_pred1 <- bb; results$obs0_pct <- 100 * a / max(a + bb, 1)
  results$obs1_pred0 <- cc; results$obs1_pred1 <- dd; results$obs1_pct <- 100 * dd / max(cc + dd, 1)
  results$total_pred0 <- a + cc; results$total_pred1 <- bb + dd; results$total_pct <- 100 * (a + dd) / n
}"#;

/// Exports a multiple logistic regression results sheet to CSV and R.
pub fn export_multiple(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let y_var = variance_analysis::input::dataset_param(ctx.input, "y", 0);
    let mut preds: Vec<usize> = ctx
        .params
        .numbers("predictors")
        .iter()
        .map(|&v| v as usize)
        .filter(|&d| d != y_var && d < t.datasets.len())
        .collect();
    if preds.is_empty() {
        preds = (0..t.datasets.len()).filter(|&d| d != y_var).collect();
    }
    let mut vars = vec![y_var];
    vars.extend(&preds);
    let (data, cols) = mv_wide(t, &vars, ctx.opts.decimal_comma);
    let pred_names: Vec<String> = cols[1..].iter().map(|c| c.name.clone()).collect();
    let interactions = ctx.params.bool("interactions", false);
    let cutoff = ctx.params.f64("cutoff", 0.5);
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Variable binaire Y et variables explicatives du modèle logistique multiple.",
            "Binary outcome Y and explanatory variables of the multiple logistic model.",
        ),
    );
    s.section("Régression logistique multiple", "Multiple logistic regression");
    emit_roc_helper(&mut s);
    let mut flines = Vec::new();
    for c in &cols {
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
    s.code(&format!(
        "y_col <- {y_col}; pred_names <- {pred_names}; interactions <- {inter}; conf <- {conf}; cutoff <- {cutoff}",
        y_col = rstr(&cols[0].name),
        pred_names = rstr_vec(&pred_names),
        inter = if interactions { "TRUE" } else { "FALSE" },
        cutoff = rnum(cutoff),
    ));
    s.code(R_MULTI_LOGISTIC_BODY);
    check_multiple(ctx, &mut s);
    ctx.finish(
        s,
        ctx.tr("Régression logistique multiple", "Multiple logistic regression").to_string(),
        CH_REGRESSION,
        data,
    )
}
