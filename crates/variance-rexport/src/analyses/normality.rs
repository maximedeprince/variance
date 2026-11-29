//! Normality and lognormality tests: D'Agostino-Pearson omnibus K², Anderson-Darling A²*,
//! Shapiro-Wilk W, Kolmogorov-Smirnov (Lilliefors / Dallal-Wilkinson), and normal vs.
//! lognormal likelihood comparison.

use super::{CH_DESCRIBE, Ctx, column_values, need_raw_values, trim_rows};
use crate::book::{cell, find};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Emits the pure base-R normality test functions (D'Agostino-Pearson, Anderson-Darling,
/// Shapiro-Wilk, Lilliefors KS, and relative natural log).
fn emit_normality_helpers(s: &mut Script) {
    s.section("Tests de normalité", "Normality tests");
    s.note(
        "Quatre tests de normalité documentés : D'Agostino-Pearson (K²), Anderson-Darling (A²*, \
         D'Agostino & Stephens 1986), Shapiro-Wilk (shapiro.test) et Kolmogorov-Smirnov \
         (Lilliefors / Dallal-Wilkinson 1986). Les valeurs sont centrées sur x[1] pour garder \
         toute la précision numérique.",
        "Four documented normality tests: D'Agostino-Pearson (K²), Anderson-Darling (A²*, \
         D'Agostino & Stephens 1986), Shapiro-Wilk (shapiro.test) and Kolmogorov-Smirnov \
         (Lilliefors / Dallal-Wilkinson 1986). Values are shifted by x[1] to preserve precision.",
    );
    s.code(
        r"ln_rel <- function(x, s) {
  r <- x / s
  ifelse(r >= 0.5 & r <= 2, log1p((x - s) / s), log(x) - log(s))
}
dagostino_k2 <- function(x) {
  n <- length(x); d <- x - mean(x); m2 <- mean(d^2); m3 <- mean(d^3); m4 <- mean(d^4)
  sb1 <- m3 / m2^1.5; b2 <- m4 / m2^2
  y <- sb1 * sqrt((n + 1) * (n + 3) / (6 * (n - 2)))
  beta2 <- 3 * (n^2 + 27 * n - 70) * (n + 1) * (n + 3) / ((n - 2) * (n + 5) * (n + 7) * (n + 9))
  w2 <- -1 + sqrt(2 * (beta2 - 1)); delta <- 1 / sqrt(log(sqrt(w2))); cc <- sqrt(2 / (w2 - 1))
  z1 <- delta * log(y / cc + sqrt((y / cc)^2 + 1))
  e <- 3 * (n - 1) / (n + 1); v <- 24 * n * (n - 2) * (n - 3) / ((n + 1)^2 * (n + 3) * (n + 5))
  xx <- (b2 - e) / sqrt(v)
  sbeta1 <- 6 * (n^2 - 5 * n + 2) / ((n + 7) * (n + 9)) * sqrt(6 * (n + 3) * (n + 5) / (n * (n - 2) * (n - 3)))
  a <- 6 + (8 / sbeta1) * (2 / sbeta1 + sqrt(1 + 4 / sbeta1^2))
  q <- (1 - 2 / a) / (1 + xx * sqrt(2 / (a - 4)))
  z2 <- (1 - 2 / (9 * a) - sign(q) * abs(q)^(1 / 3)) / sqrt(2 / (9 * a))
  k2 <- z1^2 + z2^2; c(k2, exp(-k2 / 2))
}
ad_test <- function(x) {
  xs <- sort(x); n <- length(xs); z <- (xs - mean(xs)) / sd(xs)
  lf <- log(pmax(pnorm(z), 1e-300)); ls <- log(pmax(pnorm(rev(z), lower.tail = FALSE), 1e-300))
  a2 <- -n - sum((2 * seq_len(n) - 1) * (lf + ls)) / n
  a <- a2 * (1 + 0.75 / n + 2.25 / n^2)
  p <- if (a >= 0.6) exp(1.2937 - 5.709 * a + 0.0186 * a^2)
       else if (a >= 0.34) exp(0.9177 - 4.279 * a - 1.38 * a^2)
       else if (a >= 0.2) 1 - exp(-8.318 + 42.796 * a - 59.938 * a^2)
       else 1 - exp(-13.436 + 101.14 * a - 223.73 * a^2)
  c(a, min(max(p, 0), 1))
}
ks_lillie <- function(x) {
  xs <- sort(x); n <- length(xs); f <- pnorm((xs - mean(xs)) / sd(xs))
  d <- max(max(seq_len(n) / n - f), max(f - (seq_len(n) - 1) / n))
  kd <- if (n > 100) d * (n / 100)^0.49 else d; nd <- min(n, 100)
  p <- exp(-7.01256 * kd^2 * (nd + 2.78019) + 2.99587 * kd * sqrt(nd + 2.78019) - 0.122119 +
           0.974598 / sqrt(nd) + 1.67997 / nd)
  c(d, min(max(p, 0), 1))
}",
    );
}

/// Checks a normality P cell (skipping lower-bound strings like `">0.1000"`).
fn check_p_cell(
    s: &mut Script,
    label: String,
    expr: String,
    row: Option<&variance_core::results::ResultRow>,
    j: usize,
) {
    if matches!(row.and_then(|r| r.cells.get(j)), Some(ResultValue::Text(t)) if t.trim().starts_with('>'))
    {
        return;
    }
    let exp = cell(row, j);
    if exp != Expected::Missing {
        s.check_tol(label, expr, exp, 1e-4, 1e-8);
    }
}

/// Exports a normality / lognormality test sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.is_empty() {
        return Err(RExportError::Data(
            "Normality tests need at least one column with values.".into(),
        ));
    }
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| column_values(t, g.dataset)).collect();
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let bflag = |k: &str, d: bool| if ctx.params.bool(k, d) { "TRUE" } else { "FALSE" };
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Une colonne par jeu de données.", "One column per data set."),
    );
    emit_normality_helpers(&mut s);
    let tab_cols = ctx.book.columns("Normality tests");
    let out_names: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(j, n)| tab_cols.get(j).cloned().unwrap_or_else(|| n.clone()))
        .collect();
    s.code(&format!(
        r#"cols_in <- {cols_in}; out_names <- {out_names}
on <- c(dagostino = {dag}, ad = {ad}, sw = {sw}, ks = {ks})
results <- list()
run_set <- function(x, prefix, nm) {{
  n <- length(x); ident <- n == 0L || all(x == x[1]); y <- if (n) x - x[1] else x
  rec <- function(k, ok, fn) {{
    if (!on[[k]]) return(invisible())
    r <- if (ok && !ident) fn() else c(NaN, NaN)
    results[[paste0(prefix, k, "_stat.", nm)]] <<- r[1]
    results[[paste0(prefix, k, "_p.", nm)]] <<- r[2]
  }}
  rec("dagostino", n >= 8L, function() dagostino_k2(y))
  rec("ad", n >= 8L, function() ad_test(y))
  rec("sw", n >= 3L && n <= 5000L, function() {{ sw <- shapiro.test(y); c(unname(sw$statistic), sw$p.value) }})
  rec("ks", n >= 5L, function() ks_lillie(y))
}}
for (j in seq_along(cols_in)) {{
  x <- data[[cols_in[j]]]; x <- x[!is.na(x)]; nm <- out_names[j]
  results[[paste0("n.", nm)]] <- length(x)
  if ({do_norm}) run_set(x, "", nm)
  if ({do_log}) {{
    if (length(x) && all(x > 0)) run_set(ln_rel(x, x[1]), "log_", nm)
    else for (k in names(on)[on]) {{ results[[paste0("log_", k, "_stat.", nm)]] <- NaN; results[[paste0("log_", k, "_p.", nm)]] <- NaN }}
  }}
  if ({do_lik}) {{
    n <- length(x)
    if (n >= 3L && all(x > 0)) {{
      var_ml <- function(u) {{ w <- u - u[1]; sum((w - mean(w))^2) / n }}
      l1 <- -n / 2 * (log(2 * pi * var_ml(x)) + 1)
      l2 <- -n / 2 * (log(2 * pi * var_ml(ln_rel(x, x[1]))) + 1) - sum(log(x))
      mx <- max(l1, l2); e1 <- exp(l1 - mx); e2 <- exp(l2 - mx)
      results[[paste0("prob_normal.", nm)]] <- e1 / (e1 + e2)
      results[[paste0("prob_lognormal.", nm)]] <- e2 / (e1 + e2)
    }} else {{
      results[[paste0("prob_normal.", nm)]] <- NaN; results[[paste0("prob_lognormal.", nm)]] <- NaN
    }}
  }}
}}"#,
        cols_in = rstr_vec(&names),
        out_names = rstr_vec(&out_names),
        dag = bflag("dagostino", true),
        ad = bflag("anderson", true),
        sw = bflag("shapiro", true),
        ks = bflag("ks", true),
        do_norm = bflag("normal", true),
        do_log = bflag("lognormal", false),
        do_lik = bflag("likelihood", false),
    ));
    emit_normality_checks(ctx, &mut s, &out_names);
    Ok(ctx.finish(
        s,
        ctx.tr("Tests de normalité", "Normality tests").to_string(),
        CH_DESCRIBE,
        data,
    ))
}

/// Appends normality, lognormality, likelihood comparison, and N checks against Variance.
fn emit_normality_checks(ctx: &Ctx<'_>, s: &mut Script, out_names: &[String]) {
    let tab = ctx.book.rows("Normality tests");
    let tests = [
        ("D'Agostino-Pearson test", "dagostino"),
        ("Anderson-Darling test", "ad"),
        ("Shapiro-Wilk test", "sw"),
        ("Kolmogorov-Smirnov test", "ks"),
    ];
    for (header, prefix) in [("Normal distribution", ""), ("Lognormal distribution", "log_")] {
        let rows = ctx.book.section("Normality tests", header);
        for (label, key) in tests {
            let Some(pos) = rows.iter().position(|r| {
                r.style == RowStyle::Normal && r.label == format!("{label}: statistic")
            }) else {
                continue;
            };
            let stat = &rows[pos];
            let prow = rows[pos + 1..].iter().find(|r| r.label == "P value");
            for (j, nm) in out_names.iter().enumerate() {
                s.check_tol(
                    format!("{nm} ({header}): {label}"),
                    format!("results[[{}]]", rstr(&format!("{prefix}{key}_stat.{nm}"))),
                    cell(Some(stat), j),
                    1e-4,
                    1e-8,
                );
                check_p_cell(
                    s,
                    format!("{nm} ({header}): {label} P value"),
                    format!("results[[{}]]", rstr(&format!("{prefix}{key}_p.{nm}"))),
                    prow,
                    j,
                );
            }
        }
    }
    let lik = ctx.book.section("Normality tests", "Likelihood comparison");
    for (label, key) in
        [("Probability of normal", "prob_normal"), ("Probability of lognormal", "prob_lognormal")]
    {
        if let Some(r) = find(lik, label) {
            for (j, nm) in out_names.iter().enumerate() {
                s.check(
                    format!("{nm}: {label}"),
                    format!("results[[{}]]", rstr(&format!("{key}.{nm}"))),
                    cell(Some(r), j),
                );
            }
        }
    }
    if let Some(r) = find(tab, "Number of values") {
        for (j, nm) in out_names.iter().enumerate() {
            s.check(
                format!("{nm}: N"),
                format!("results[[{}]]", rstr(&format!("n.{nm}"))),
                cell(Some(r), j),
            );
        }
    }
}
