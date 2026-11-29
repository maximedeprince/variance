//! Multiple linear regression (ordinary least squares) and Poisson regression with model
//! terms (interactions, powers, categorical variables), VIF, rate ratios, and nested model
//! comparisons.

use super::{CH_REGRESSION, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{MvColumn, mv_wide, read_block};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_analysis::ModelTerm;
use variance_core::results::RowStyle;

/// Formats a list of `ModelTerm`s as an R list of `(var_name, power)` factor specs.
fn r_terms_expr(terms: &[ModelTerm], col_map: &std::collections::HashMap<usize, String>) -> String {
    let items: Vec<String> = terms
        .iter()
        .map(|tm| {
            let fs: Vec<String> =
                tm.iter().map(|&(v, p)| format!("list({}, {}L)", rstr(&col_map[&v]), p)).collect();
            format!("list({})", fs.join(", "))
        })
        .collect();
    format!("list({})", items.join(", "))
}

/// Emits R code converting categorical columns to ordered factors and building the design matrix.
fn emit_design_helpers(
    s: &mut Script,
    cols: &[MvColumn],
    y_col: &str,
    full_r: &str,
    simpler_r: Option<&str>,
    intercept: bool,
) {
    s.section("Matrice de plan du modèle", "Model design matrix");
    let mut factor_lines = Vec::new();
    for c in cols {
        if !c.levels.is_empty() {
            factor_lines.push(format!(
                "data[[{n}]] <- factor(data[[{n}]], levels = {lv})",
                n = rstr(&c.name),
                lv = rstr_vec(&c.levels)
            ));
        }
    }
    if !factor_lines.is_empty() {
        s.code(&factor_lines.join("\n"));
    }
    s.code(&format!(
        r#"df <- data[complete.cases(data), , drop = FALSE]
y <- as.numeric(df[[{y_col}]])
var_cols <- function(nm, pw) {{
  x <- df[[nm]]
  if (is.factor(x)) {{
    lv <- levels(droplevels(x))
    if (length(lv) < 2L) return(list())
    out <- lapply(lv[-1L], function(l) as.numeric(x == l))
    names(out) <- paste0(nm, "[", lv[-1L], "]"); out
  }} else {{
    out <- list(as.numeric(x)^pw)
    names(out) <- if (pw > 1L) paste0(nm, "^", pw) else nm; out
  }}
}}
build_design <- function(terms, add_int) {{
  all_c <- list()
  for (tm in terms) {{
    acc <- list(rep(1, nrow(df))); an <- ""
    for (f in tm) {{
      vc <- var_cols(f[[1]], f[[2]])
      nxt <- list(); nn <- character(0)
      for (a in seq_along(acc)) for (b in seq_along(vc)) {{
        nxt[[length(nxt) + 1L]] <- acc[[a]] * vc[[b]]
        nn <- c(nn, if (nzchar(an[a])) paste0(an[a], ":", names(vc)[b]) else names(vc)[b])
      }}
      acc <- nxt; an <- nn
    }}
    names(acc) <- an; all_c <- c(all_c, acc)
  }}
  X <- if (length(all_c)) do.call(cbind, all_c) else matrix(numeric(0), nrow(df), 0L)
  if (add_int) cbind(Intercept = 1, X) else X
}}
intercept <- {int_flag}
full_terms <- {full_r}
simpler_terms <- {simpler_expr}
X <- build_design(full_terms, intercept)
n <- nrow(X); k <- ncol(X); results <- list()"#,
        y_col = rstr(y_col),
        int_flag = if intercept { "TRUE" } else { "FALSE" },
        simpler_expr = simpler_r.unwrap_or("NULL"),
    ));
}

/// Emits OLS regression, VIF, goodness of fit, and optional extra-sum-of-squares F comparison.
fn emit_ols_code(s: &mut Script, conf: &str) {
    s.section("Régression linéaire multiple (moindres carrés)", "Multiple linear regression (OLS)");
    s.note(
        "Ajustement par QR après suppression des colonnes colinéaires (tolérance 1e-9), avec \
         centrage et mise à l'échelle internes. Les VIF mesurent la colinéarité de chaque terme.",
        "QR least-squares fit after dropping collinear columns (1e-9 tolerance), with internal \
         centering and scaling. VIFs measure collinearity of each predictor column.",
    );
    s.code(&format!(
        r#"kept_columns <- function(M) {{
  keep <- integer(0)
  for (j in seq_len(ncol(M))) {{
    v <- M[, j]; n0 <- sqrt(sum(v^2)); if (!(n0 > 0)) next
    r <- if (length(keep)) qr.resid(qr(M[, keep, drop = FALSE], tol = 0), v) else v
    if (sqrt(sum(r^2)) > 1e-9 * n0) keep <- c(keep, j)
  }}
  keep
}}
ls_doc <- function(M, yv, add_int) {{
  nr <- nrow(M); nc <- ncol(M); keep <- kept_columns(M); r <- length(keep)
  Mk <- M[, keep, drop = FALSE]
  shift <- function(u) u[1] + mean(u - u[1])
  if (add_int) {{
    m <- c(0, if (r > 1L) apply(Mk[, -1L, drop = FALSE], 2, shift) else numeric(0))
    sy <- shift(yv)
  }} else {{ m <- rep(0, r); sy <- 0 }}
  Zc <- sweep(Mk, 2, m); if (add_int) Zc[, 1] <- 1
  yc <- yv - sy; sc <- sqrt(colSums(Zc^2)); Zs <- sweep(Zc, 2, sc, "/")
  q <- qr(Zs, tol = 0); bs <- qr.coef(q, yc); e <- qr.resid(q, yc)
  Rinv <- backsolve(qr.R(q), diag(r))
  Vs <- matrix(0, r, r); Vs[q$pivot, q$pivot] <- Rinv %*% t(Rinv)
  b1 <- bs / sc; V1 <- Vs / outer(sc, sc)
  Tm <- diag(r); if (add_int && r > 1L) Tm[1, -1] <- -m[-1]
  b <- as.vector(Tm %*% b1); if (add_int) b[1] <- b[1] + sy
  V <- Tm %*% V1 %*% t(Tm)
  cf <- rep(NA_real_, nc); cf[keep] <- b
  xtx <- matrix(NA_real_, nc, nc); xtx[keep, keep] <- V
  list(coef = cf, xtx = xtx, rss = sum(e^2), rank = r, keep = keep, yc = yc, e = e)
}}
vif_doc <- function(Mk, j, int_col) {{
  ctr <- function(u) u - (u[1] + mean(u - u[1]))
  tc <- ctr(Mk[, j]); tss <- sum(tc^2); if (!(tss > 0)) return(NaN)
  oth <- setdiff(seq_len(ncol(Mk)), c(j, int_col))
  Z <- cbind(rep(1, nrow(Mk)), if (length(oth)) apply(Mk[, oth, drop = FALSE], 2, ctr) else NULL)
  Z <- Z[, kept_columns(Z), drop = FALSE]
  rss <- sum(qr.resid(qr(Z, tol = 0), tc)^2)
  if (rss <= 1e-18 * tss) Inf else tss / rss
}}
f <- ls_doc(X, y, intercept)
dfr <- n - f$rank; s2 <- f$rss / dfr; tq <- qt(0.5 + {conf} / 2, dfr)
for (j in seq_len(k)) {{
  b <- f$coef[j]; se <- if (is.na(b)) NA_real_ else sqrt(max(0, s2 * f$xtx[j, j]))
  results[[paste0("b.", j)]] <- b; results[[paste0("se.", j)]] <- se
  results[[paste0("ci_lo.", j)]] <- b - tq * se; results[[paste0("ci_hi.", j)]] <- b + tq * se
  results[[paste0("t.", j)]] <- abs(b / se); results[[paste0("p.", j)]] <- 2 * pt(-abs(b / se), dfr)
  results[[paste0("vif.", j)]] <- if (is.na(b) || (intercept && j == 1L)) NaN else
    vif_doc(X[, f$keep, drop = FALSE], match(j, f$keep), if (intercept) 1L else integer(0))
}}
ssr <- function(g) {{
  fc <- g$yc - g$e
  if (g$rank - (if (intercept) 1L else 0L) == 0L) 0 else if (intercept) sum((fc - mean(g$yc))^2) else sum(fc^2)
}}
sst_of <- function(g) if (intercept) sum((g$yc - mean(g$yc))^2) else sum(y^2)
sst <- sst_of(f); kp <- f$rank - if (intercept) 1L else 0L; r2 <- ssr(f) / sst
aicc <- function(rss, K) n * log(rss / n) + 2 * K + 2 * K * (K + 1) / (n - K - 1)
results$df <- dfr; results$multiple_r <- sqrt(max(r2, 0)); results$r2 <- r2
results$adj_r2 <- 1 - (f$rss / sst) * (n - if (intercept) 1L else 0L) / dfr
results$ss <- f$rss; results$syx <- sqrt(s2); results$rmse <- sqrt(f$rss / n)
results$aicc <- aicc(f$rss, f$rank + 1)
results$f <- if (kp > 0L) (ssr(f) / kp) / s2 else NaN
results$dfn <- kp; results$dfd <- dfr
results$p_f <- if (kp > 0L) pf(results$f, kp, dfr, lower.tail = FALSE) else NaN
results$n <- n
if (!is.null(simpler_terms)) {{
  Xs <- build_design(simpler_terms, intercept); g <- ls_doc(Xs, y, intercept)
  dfn <- (n - g$rank) - dfr
  fc <- if (dfn > 0L) (sum((g$e - f$e)^2) / dfn) / (f$rss / dfr) else NaN
  results$cmp_f <- fc; results$cmp_dfn <- dfn; results$cmp_dfd <- dfr
  results$cmp_p <- if (dfn > 0L) pf(fc, dfn, dfr, lower.tail = FALSE) else NaN
  results$cmp_r2_simple <- ssr(g) / sst_of(g); results$cmp_r2_full <- r2
  a_s <- aicc(g$rss, g$rank + 1); a_f <- results$aicc
  results$cmp_aicc_simple <- a_s; results$cmp_aicc_full <- a_f
  results$cmp_prob <- 100 / (1 + exp(0.5 * (a_f - a_s)))
}}"#
    ));
}

/// Emits Poisson GLM regression, rate ratios, deviance, and optional likelihood-ratio comparison.
fn emit_poisson_code(s: &mut Script, conf: &str) {
    s.section("Régression de Poisson", "Poisson regression");
    s.note(
        "Modèle linéaire généralisé de Poisson (lien log) ajusté par glm.fit() sur les colonnes \
         centrées et réduites, puis ramené dans l'échelle d'origine. Les rapports de taux sont \
         exp(β).",
        "Poisson generalized linear model (log link) fitted with glm.fit() on centered and scaled \
         columns, then transformed back. Rate ratios are exp(β).",
    );
    s.code(&format!(
        r#"poisson_doc <- function(M, yv, add_int) {{
  nr <- nrow(M); nc <- ncol(M); shift <- function(u) u[1] + mean(u - u[1])
  m <- rep(0, nc); sc <- rep(1, nc)
  for (j in seq_len(nc)) {{
    if (add_int && j == 1L) next
    if (add_int) m[j] <- shift(M[, j])
    rms <- sqrt(mean((M[, j] - m[j])^2)); if (rms > 0) sc[j] <- rms
  }}
  Z <- sweep(sweep(M, 2, m), 2, sc, "/"); if (add_int) Z[, 1] <- 1
  fit <- suppressWarnings(glm.fit(Z, yv, family = poisson(), control = glm.control(epsilon = 1e-10, maxit = 100)))
  more <- tryCatch(suppressWarnings(glm.fit(Z, yv, family = poisson(), start = fit$coefficients,
                                            control = glm.control(epsilon = 1e-14, maxit = 200))), error = function(e) NULL)
  warn <- !fit$converged || (!is.null(more) && any(more$fitted.values < 1e-10))
  gam <- fit$coefficients
  small <- seq_along(gam) > (if (add_int) 1L else 0L) & abs(gam) < 1e-10
  if (any(small)) gam[small] <- 0
  mu <- as.vector(exp(Z %*% gam))
  Vz <- chol2inv(qr.R(qr(Z * sqrt(mu), tol = 0)))
  Tm <- diag(1 / sc, nc); if (add_int && nc > 1L) Tm[1, -1] <- -m[-1] / sc[-1]
  b <- as.vector(Tm %*% gam); V <- Tm %*% Vz %*% t(Tm)
  ll <- sum(yv * log(pmax(mu, 1e-300)) - mu - lgamma(yv + 1))
  dev <- 2 * sum(ifelse(yv > 0, yv * log(yv / mu) - (yv - mu), mu))
  list(b = b, V = V, ll = ll, dev = dev, warn = warn, k = nc)
}}
z <- qnorm(0.5 + {conf} / 2)
f <- poisson_doc(X, y, intercept)
results$warning <- as.numeric(f$warn)
if (!f$warn) {{
  for (j in seq_len(f$k)) {{
    b <- f$b[j]; se <- sqrt(f$V[j, j]); lo <- b - z * se; hi <- b + z * se
    results[[paste0("b.", j)]] <- b; results[[paste0("se.", j)]] <- se
    results[[paste0("ci_lo.", j)]] <- lo; results[[paste0("ci_hi.", j)]] <- hi
    results[[paste0("t.", j)]] <- abs(b / se); results[[paste0("p.", j)]] <- 2 * pnorm(-abs(b / se))
    if (!(intercept && j == 1L)) {{
      results[[paste0("rr.", j)]] <- exp(b); results[[paste0("rr_ci_lo.", j)]] <- exp(lo)
      results[[paste0("rr_ci_hi.", j)]] <- exp(hi)
    }}
  }}
  ll0 <- if (intercept) {{ yb <- mean(y); sum(y * log(pmax(yb, 1e-300)) - yb - lgamma(y + 1)) }} else sum(-1 - lgamma(y + 1))
  dfl <- if (intercept) f$k - 1L else f$k
  aicc <- function(ll, kk) -2 * ll + 2 * kk + 2 * kk * (kk + 1) / (n - kk - 1)
  results$deviance <- f$dev; results$loglik <- f$ll; results$aicc <- aicc(f$ll, f$k)
  results$lr_chi2 <- 2 * (f$ll - ll0)
  results$lr_p <- if (dfl > 0L) pchisq(results$lr_chi2, dfl, lower.tail = FALSE) else NaN
  if (!is.null(simpler_terms)) {{
    Xs <- build_design(simpler_terms, intercept); g <- poisson_doc(Xs, y, intercept)
    chi <- g$dev - f$dev; dfc <- f$k - ncol(Xs)
    results$cmp_chi2 <- chi; results$cmp_df <- dfc
    results$cmp_p <- pchisq(max(chi, 0), dfc, lower.tail = FALSE)
    a_s <- aicc(g$ll, ncol(Xs)); a_f <- results$aicc
    results$cmp_aicc_simple <- a_s; results$cmp_aicc_full <- a_f
    results$cmp_prob <- 100 / (1 + exp(0.5 * (a_f - a_s)))
  }}
}}"#
    ));
}

/// Checks parameter estimates, goodness-of-fit, rate ratios, and nested model comparison.
fn check_multireg(ctx: &Ctx<'_>, s: &mut Script, is_poisson: bool) {
    let est = ctx.book.rows("Parameter estimates");
    let warned = est.iter().any(|r| r.label == "Warning");
    if is_poisson {
        s.check(
            "Convergence warning (0 = ok, 1 = warning)",
            "results$warning",
            Expected::Value(f64::from(u8::from(warned))),
        );
        if warned {
            return;
        }
    }
    let first_hdr = est.iter().position(|r| r.style == RowStyle::Header).unwrap_or(est.len());
    let mut index = std::collections::HashMap::new();
    let mut k = 0usize;
    for r in est[..first_hdr].iter().filter(|r| r.style == RowStyle::Normal && r.label != "Warning")
    {
        k += 1;
        index.insert(r.label.clone(), k);
        s.check(format!("{}: estimate", r.label), format!("results[['b.{k}']]"), cell(Some(r), 0));
        s.check(format!("{}: SE", r.label), format!("results[['se.{k}']]"), cell(Some(r), 1));
        let (lo, hi) = interval(Some(r), 2);
        s.check(format!("{}: CI lower", r.label), format!("results[['ci_lo.{k}']]"), lo);
        s.check(format!("{}: CI upper", r.label), format!("results[['ci_hi.{k}']]"), hi);
        s.check(format!("{}: |t| / |z|", r.label), format!("results[['t.{k}']]"), cell(Some(r), 3));
        s.check(format!("{}: P value", r.label), format!("results[['p.{k}']]"), cell(Some(r), 4));
        if !is_poisson {
            s.check(format!("{}: VIF", r.label), format!("results[['vif.{k}']]"), cell(Some(r), 5));
        }
    }
    let rest = &est[first_hdr..];
    for (label, key) in [
        ("Degrees of freedom", "df"),
        ("Multiple R", "multiple_r"),
        ("R squared", "r2"),
        ("Adjusted R squared", "adj_r2"),
        ("Sum of squares", "ss"),
        ("Sy.x", "syx"),
        ("RMSE", "rmse"),
        ("AICc", "aicc"),
        ("F", "f"),
        ("DFn", "dfn"),
        ("DFd", "dfd"),
        ("P value", "p_f"),
        ("Number of observations", "n"),
        ("Deviance", "deviance"),
        ("Log likelihood", "loglik"),
    ] {
        if let Some(r) = find(rest, label) {
            s.check(label, format!("results${key}"), cell(Some(r), 0));
        }
    }
    if let Some(r) = rest.iter().find(|r| r.label.starts_with("Likelihood ratio χ²")) {
        s.check("Likelihood ratio chi-square", "results$lr_chi2", cell(Some(r), 0));
        s.check("Likelihood ratio P value", "results$lr_p", cell(Some(r), 4));
    }
    for r in ctx.book.rows("Rate ratios").iter().filter(|r| r.style == RowStyle::Normal) {
        let Some(&j) = index.get(&r.label) else { continue };
        s.check(
            format!("{}: rate ratio", r.label),
            format!("results[['rr.{j}']]"),
            cell(Some(r), 0),
        );
        let (lo, hi) = interval(Some(r), 1);
        s.check(format!("{}: RR CI lower", r.label), format!("results[['rr_ci_lo.{j}']]"), lo);
        s.check(format!("{}: RR CI upper", r.label), format!("results[['rr_ci_hi.{j}']]"), hi);
    }
    let ct = ctx.book.rows("Comparison of models");
    for (label, key) in [
        ("F", "cmp_f"),
        ("DFn", "cmp_dfn"),
        ("DFd", "cmp_dfd"),
        ("Chi-square", "cmp_chi2"),
        ("df", "cmp_df"),
        ("P value", "cmp_p"),
        ("R squared (simpler model)", "cmp_r2_simple"),
        ("R squared (full model)", "cmp_r2_full"),
        ("AICc (simpler model)", "cmp_aicc_simple"),
        ("AICc (full model)", "cmp_aicc_full"),
        ("Probability the full model is better (%)", "cmp_prob"),
    ] {
        if let Some(r) = find(ct, label) {
            s.check(format!("Comparison: {label}"), format!("results${key}"), cell(Some(r), 0));
        }
    }
}

/// Exports a multiple linear or Poisson regression results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let y_var = variance_analysis::input::dataset_param(ctx.input, "y", 0);
    let (full, simpler) = variance_analysis::model_terms(ctx.input, y_var)
        .map_err(|e| RExportError::Data(e.to_string()))?;
    let mut vars = vec![y_var];
    for tm in &full {
        for &(v, _) in tm {
            if !vars.contains(&v) {
                vars.push(v);
            }
        }
    }
    let (data, cols) = mv_wide(t, &vars, ctx.opts.decimal_comma);
    let col_map: std::collections::HashMap<usize, String> =
        cols.iter().map(|c| (c.dataset, c.name.clone())).collect();
    let full_r = r_terms_expr(&full, &col_map);
    let simpler_r = simpler.as_ref().map(|st| r_terms_expr(st, &col_map));
    let intercept = ctx.params.bool("intercept", true);
    let is_poisson = ctx.s("method", "ls") == "poisson";
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Variable dépendante Y et variables explicatives utilisées dans le modèle.",
            "Dependent variable Y and explanatory variables used in the model.",
        ),
    );
    emit_design_helpers(&mut s, &cols, &col_map[&y_var], &full_r, simpler_r.as_deref(), intercept);
    if is_poisson {
        emit_poisson_code(&mut s, &conf);
    } else {
        emit_ols_code(&mut s, &conf);
    }
    check_multireg(ctx, &mut s, is_poisson);
    let title = if is_poisson {
        ctx.tr("Régression de Poisson", "Poisson regression")
    } else {
        ctx.tr("Régression linéaire multiple", "Multiple linear regression")
    };
    Ok(ctx.finish(s, title.to_string(), CH_REGRESSION, data))
}
