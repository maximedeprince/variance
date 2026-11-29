//! Deming (errors-in-variables / orthogonal) regression with jackknife standard errors and
//! confidence intervals.

use super::{CH_DIAGNOSTIC, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{read_block, xy_wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};

/// Appends Deming regression comparison checks for one dataset column `j`.
fn check_deming_set(ctx: &Ctx<'_>, s: &mut Script, j: usize, nm: &str) {
    let best = ctx.book.section("Main results", "Fitted parameters");
    let se_rows = ctx.book.section("Main results", "Std. Error (jackknife)");
    let ci_rows = ctx.book.section("Main results", &ctx.ci_label());
    let all_rows = ctx.book.rows("Main results");
    let key = |q: &str| format!("results[[{}]]", rstr(&format!("{q}.{nm}")));
    s.check(format!("{nm}: Slope"), key("slope"), cell(find(best, "Slope"), j));
    s.check(format!("{nm}: Y-intercept"), key("intercept"), cell(find(best, "Y-intercept"), j));
    s.check(format!("{nm}: X-intercept"), key("x_intercept"), cell(find(best, "X-intercept"), j));
    s.check(format!("{nm}: SE of slope"), key("se_slope"), cell(find(se_rows, "Slope"), j));
    s.check(
        format!("{nm}: SE of Y-intercept"),
        key("se_intercept"),
        cell(find(se_rows, "Y-intercept"), j),
    );
    let (slo, shi) = interval(find(ci_rows, "Slope"), j);
    s.check(format!("{nm}: CI slope lower"), key("ci_slope_lo"), slo);
    s.check(format!("{nm}: CI slope upper"), key("ci_slope_hi"), shi);
    let (ilo, ihi) = interval(find(ci_rows, "Y-intercept"), j);
    s.check(format!("{nm}: CI Y-intercept lower"), key("ci_intercept_lo"), ilo);
    s.check(format!("{nm}: CI Y-intercept upper"), key("ci_intercept_hi"), ihi);
    s.check(
        format!("{nm}: Number of XY pairs"),
        key("n"),
        cell(find(all_rows, "Number of XY pairs"), j),
    );
}

/// Exports a Deming regression results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    if sets.is_empty() {
        return Err(RExportError::Data("Deming regression needs at least one XY data set.".into()));
    }
    let known = ctx.s("errors", "equal") == "known";
    let lambda = if known {
        let sx = ctx.params.f64("sd_x", 1.0);
        let sy = ctx.params.f64("sd_y", 1.0);
        (sy / sx).powi(2)
    } else {
        1.0
    };
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Première colonne : X ; colonnes suivantes : valeurs Y de chaque série.",
            "First column: X; following columns: Y values of each data set.",
        ),
    );
    s.section("Régression de Deming", "Deming regression");
    s.note(
        "Régression orthogonale (ou de Deming pour un rapport de variances d'erreur λ = (σy/σx)² \
         donné). Les erreurs-types et intervalles de confiance sont calculés par jackknife.",
        "Orthogonal regression (or Deming regression for a given error-variance ratio λ = \
         (σy/σx)²). Standard errors and confidence intervals are computed by jackknife.",
    );
    s.code(&format!(
        r"lambda <- {lambda}; conf <- {conf}
deming_fit <- function(x, y, lam) {{
  n <- length(x); xm <- mean(x); ym <- mean(y)
  sxx <- sum((x - xm)^2) / (n - 1); syy <- sum((y - ym)^2) / (n - 1)
  sxy <- sum((x - xm) * (y - ym)) / (n - 1)
  d <- syy - lam * sxx; r <- sqrt(d^2 + 4 * lam * sxy^2)
  b <- if (d >= 0) (d + r) / (2 * sxy) else 2 * lam * sxy / (r - d)
  c(b, ym - b * xm)
}}
results <- list()",
        lambda = rnum(lambda),
    ));
    let tab_cols = ctx.book.columns("Main results");
    for (j, set) in sets.iter().enumerate() {
        let nm = tab_cols.get(j).map_or(set.title.as_str(), String::as_str);
        s.code(&format!(
            r"ycols <- {ycols}
xx <- numeric(0); yy <- numeric(0)
for (cn in ycols) {{
  ok <- !is.na(data$X) & !is.na(data[[cn]])
  xx <- c(xx, data$X[ok]); yy <- c(yy, data[[cn]][ok])
}}
n <- length(xx)
if (n >= 3L) {{
  f <- deming_fit(xx, yy, lambda)
  jk <- t(vapply(seq_len(n), function(i) deming_fit(xx[-i], yy[-i], lambda), numeric(2)))
  se <- apply(jk, 2, function(u) sqrt((n - 1) / n * sum((u - mean(u))^2)))
  tq <- qt(0.5 + conf / 2, n - 2)
  results[[{k_sl}]] <- f[1]; results[[{k_in}]] <- f[2]; results[[{k_xi}]] <- -f[2] / f[1]
  results[[{k_ses}]] <- se[1]; results[[{k_sei}]] <- se[2]
  results[[{k_slo}]] <- f[1] - tq * se[1]; results[[{k_shi}]] <- f[1] + tq * se[1]
  results[[{k_ilo}]] <- f[2] - tq * se[2]; results[[{k_ihi}]] <- f[2] + tq * se[2]
  results[[{k_n}]] <- n
}}",
            ycols = rstr_vec(&set.columns),
            k_sl = rstr(&format!("slope.{nm}")),
            k_in = rstr(&format!("intercept.{nm}")),
            k_xi = rstr(&format!("x_intercept.{nm}")),
            k_ses = rstr(&format!("se_slope.{nm}")),
            k_sei = rstr(&format!("se_intercept.{nm}")),
            k_slo = rstr(&format!("ci_slope_lo.{nm}")),
            k_shi = rstr(&format!("ci_slope_hi.{nm}")),
            k_ilo = rstr(&format!("ci_intercept_lo.{nm}")),
            k_ihi = rstr(&format!("ci_intercept_hi.{nm}")),
            k_n = rstr(&format!("n.{nm}")),
        ));
        check_deming_set(ctx, &mut s, j, nm);
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Régression de Deming", "Deming regression").to_string(),
        CH_DIAGNOSTIC,
        data,
    ))
}
