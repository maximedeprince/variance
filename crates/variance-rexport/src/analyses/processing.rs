//! Data processing exports: Transform, Transform Concentrations, Normalize, Remove Baseline,
//! and Fraction of Total.

use super::{CH_DESCRIBE, CH_PROCESS, Ctx, column_values, trim_rows};
use crate::Export;
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::{Expected, Script};
use variance_core::results::RowStyle;
use variance_core::table::{DataTable, TableKind, YFormat};

/// Short string identifier of a table's [`YFormat`] used by R processing helpers.
pub(super) fn yfmt_tag(fmt: YFormat) -> &'static str {
    match fmt {
        YFormat::Replicates => "replicates",
        YFormat::MeanSd => "mean_sd",
        YFormat::MeanSdN => "mean_sd_n",
        YFormat::MeanSem => "mean_sem",
        YFormat::MeanSemN => "mean_sem_n",
        YFormat::MeanCv => "mean_cv",
        YFormat::MeanCvN => "mean_cv_n",
        YFormat::MeanPlusMinus => "mean_pm",
        YFormat::MeanUpperLower => "mean_ul",
    }
}

/// Exports any data table (XY, Column, Grouped, Replicates or Summary) to CSV preserving
/// `X` (if present) and every subcolumn of every selected data set.
pub(super) fn proc_csv(ctx: &Ctx<'_>) -> (String, bool, usize, Vec<Vec<String>>) {
    let t = ctx.table();
    let has_x = t.kind == TableKind::XY;
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let titles = unique_names(&raw_titles);
    let nsub = t.subcolumns().max(1);
    let mut header = Vec::new();
    if has_x {
        header.push("X".to_string());
    }
    let mut set_cols = Vec::with_capacity(ds.len());
    for (title, &d) in titles.iter().zip(ds) {
        let sc = t.datasets[d].subcolumns.len().max(1);
        let cols: Vec<String> = if sc == 1 {
            vec![title.clone()]
        } else {
            (1..=sc).map(|k| format!("{title} [{k}]")).collect()
        };
        header.extend(cols.iter().cloned());
        set_cols.push(cols);
    }
    let header = unique_names(&header);
    let mut at = usize::from(has_x);
    for cols in &mut set_cols {
        let n = cols.len();
        *cols = header[at..at + n].to_vec();
        at += n;
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    let nr = t.n_rows;
    for r in 0..nr {
        let mut fields = Vec::new();
        if has_x {
            fields.push(Field::Num(t.x_value(r)));
        }
        for &d in ds {
            let sc = t.datasets[d].subcolumns.len().max(1);
            for k in 0..sc {
                fields.push(Field::Num(t.value(d, k, r)));
            }
        }
        csv.line(&fields);
    }
    (csv.finish(), has_x, nsub, set_cols)
}

/// Emits shared R helpers that unpack `data` into per-dataset matrices `mats` and define
/// summary-table affine/nonlinear propagation helpers matching Variance's rules.
pub(super) fn emit_proc_unpack(
    s: &mut Script,
    has_x: bool,
    fmt: YFormat,
    titled: bool,
    set_cols: &[Vec<String>],
) {
    let col_lists: Vec<String> = set_cols.iter().map(|c| rstr_vec(c)).collect();
    s.code(&format!(
        r#"has_x <- {hx}; fmt <- {fmt}; titled <- {titled}
x_in <- if (has_x) as.numeric(data$X) else numeric(0)
set_cols <- list({cl})
mats <- lapply(set_cols, function(cns) as.matrix(data[, cns, drop = FALSE]))
nr <- nrow(data); nsub <- if (length(mats)) ncol(mats[[1]]) else 1L
proc_row_val <- function(m, r) {{
  if (fmt != "replicates") return(if (is.na(m[r, 1L])) NA_real_ else m[r, 1L])
  v <- m[r, ]; v <- v[!is.na(v)]
  if (!length(v)) NA_real_ else v[1L] + mean(v - v[1L])
}}
proc_used_rows <- function() {{
  if (titled) return(nr)
  any_r <- vapply(seq_len(nr), function(r) (has_x && !is.na(x_in[r])) ||
                    any(vapply(mats, function(m) any(!is.na(m[r, ])), TRUE)), TRUE)
  if (any(any_r)) max(which(any_r)) else 0L
}}
summary_affine_row <- function(m, r, a, b) {{
  mu <- m[r, 1L]; if (is.na(mu)) return(m)
  e1 <- if (ncol(m) >= 2L) m[r, 2L] else NA_real_; e2 <- if (ncol(m) >= 3L) m[r, 3L] else NA_real_
  m2 <- a * mu + b; n1 <- NA_real_; n2 <- NA_real_
  if (fmt %in% c("mean_sd", "mean_sd_n", "mean_sem", "mean_sem_n")) n1 <- abs(a) * e1
  else if (fmt %in% c("mean_cv", "mean_cv_n")) n1 <- abs(a) * e1 / 100 * abs(mu) / abs(m2) * 100
  else if (fmt == "mean_pm") {{ if (isTRUE(a >= 0)) {{ n1 <- a * e1; n2 <- a * e2 }} else {{ n1 <- -a * e2; n2 <- -a * e1 }} }}
  else if (fmt == "mean_ul") {{ u <- a * e1 + b; l <- a * e2 + b; if (isTRUE(a >= 0)) {{ n1 <- u; n2 <- l }} else {{ n1 <- l; n2 <- u }} }}
  fin <- function(z) if (is.finite(z)) z else NA_real_
  m[r, 1L] <- fin(m2)
  if (ncol(m) >= 2L && (!is.na(e1) || fmt %in% c("mean_pm", "mean_ul"))) m[r, 2L] <- fin(n1)
  if (fmt %in% c("mean_pm", "mean_ul")) m[r, 3L] <- fin(n2)
  m
}}
pack_output <- function(res, out_mats, xo = NULL, nsub_o = NULL) {{
  if (!is.null(xo)) for (r in seq_along(xo)) res[[sprintf("x.%d", r - 1L)]] <- if (is.finite(xo[r])) xo[r] else NaN
  res$nsub <- if (is.null(nsub_o)) (if (length(out_mats)) ncol(out_mats[[1]]) else 1L) else nsub_o
  res$ndatasets <- length(out_mats)
  for (d in seq_along(out_mats)) for (sc in seq_len(ncol(out_mats[[d]]))) for (r in seq_len(nrow(out_mats[[d]]))) {{
    z <- out_mats[[d]][r, sc]; res[[sprintf("y.%d.%d.%d", d - 1L, sc - 1L, r - 1L)]] <- if (is.finite(z)) z else NaN
  }}
  res
}}"#,
        hx = if has_x { "TRUE" } else { "FALSE" },
        fmt = rstr(yfmt_tag(fmt)),
        titled = if titled { "TRUE" } else { "FALSE" },
        cl = col_lists.join(", "),
    ));
}

/// Checks sampled (or all, when small) cells of an output `DataTable` against `results`.
pub(super) fn check_output_table(s: &mut Script, out: &DataTable, max_rows: usize) {
    s.check("Output subcolumns", "results$nsub", Expected::Value(out.subcolumns() as f64));
    s.check("Output data sets", "results$ndatasets", Expected::Value(out.datasets.len() as f64));
    let nr = out.n_rows;
    let step = (nr / max_rows.max(1)).max(1);
    for r in (0..nr).step_by(step).chain((nr > 1).then(|| nr - 1)) {
        if r > 0 && r == nr - 1 && (nr - 1).is_multiple_of(step) {
            continue;
        }
        if out.kind.has_x() {
            let xv = out.x_value(r).unwrap_or(f64::NAN);
            s.check(format!("X[{r}]"), format!("results[['x.{r}']]"), Expected::Value(xv));
        }
        for (d, ds) in out.datasets.iter().enumerate() {
            for (sc, col) in ds.subcolumns.iter().enumerate() {
                let yv = col.get(r).and_then(variance_core::Cell::num).unwrap_or(f64::NAN);
                s.check(
                    format!("Y[{d},{sc},{r}]"),
                    format!("results[['y.{d}.{sc}.{r}']]"),
                    Expected::Value(yv),
                );
            }
        }
    }
}

/// Translates a user Variance expression (`y_expr` or `x_expr`) into an R function body on
/// scalar `(X, Y, K)`.
fn user_expr_r(expr: &str, target: &str, fallback: &str) -> String {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    let prog = variance_expr::Program::compile(trimmed, &["X", "Y", "K"], target)
        .or_else(|_| variance_expr::Program::compile_expression(trimmed, &["X", "Y", "K"]));
    match prog {
        Ok(p) => p.to_r_body(&["X", "Y", "K"], "numeric(0)"),
        Err(_) => fallback.to_string(),
    }
}

/// R body applying standard, pharmacological, or custom transforms to summary or replicate data.
const R_TRANSFORM_BODY: &str = r#"round_away <- function(x) sign(x) * floor(abs(x) + 0.5)
pharma_y <- function(ph, y, x) switch(ph, hanes_woolf = x / y, lineweaver_burk = 1 / y,
                                      log_log = log10(y), scatchard = y / x,
                                      hill = log10(y / (ymax - y)), y)
apply_y <- function(y, x) switch(yf,
  none = y, y_k = y * k, y_plus_k = y + k, y_minus_k = y - k, y_div_k = y / k, y2 = y * y,
  y_pow_k = y^k, log = log10(y), neglog = -log10(y), ln = log(y), log2 = log2(y),
  exp10 = 10^y, exp = exp(y), exp2 = 2^y, inv = 1 / y, sqrt = sqrt(y),
  logit = log(y / (1 - y)), probit = qnorm(y), sin = sin(y), cos = cos(y), tan = tan(y),
  asin = asin(y), abs = abs(y), k_minus_y = k - y, k_div_y = k / y,
  round_k = { mm <- 10^trunc(k); round_away(y * mm) / mm },
  y_div_x = y / x, y_minus_x = y - x, y_plus_x = y + x, y_times_x = y * x, x_minus_y = x - y,
  user = uy(x, y, k), y)
pharma_on <- pharma != "none"; is_sum <- fmt != "replicates"
xrow <- function(r) if (has_x && !is.na(x_in[r])) x_in[r] else r
out_mats <- mats
if (!each_rep && nsub > 1L && !is_sum)
  out_mats <- lapply(out_mats, function(m) matrix(vapply(seq_len(nrow(m)), function(r) proc_row_val(m, r), 0), ncol = 1L))
if (is_sum) {
  affine <- !pharma_on && yf %in% c("none", "y_k", "y_plus_k", "y_minus_k", "y_div_k", "k_minus_y",
                                    "y_div_x", "y_minus_x", "y_plus_x", "y_times_x", "x_minus_y", "zscore")
  out_mats <- lapply(out_mats, function(m) {
    means <- m[!is.na(m[, 1L]), 1L]; mm <- mean(means); sdm <- sd(means)
    if (affine) {
      for (r in seq_len(nrow(m))) {
        x <- xrow(r)
        ab <- switch(yf, y_k = c(k, 0), y_plus_k = c(1, k), y_minus_k = c(1, -k), y_div_k = c(1 / k, 0),
                     k_minus_y = c(-1, k), y_div_x = c(1 / x, 0), y_minus_x = c(1, -x), y_plus_x = c(1, x),
                     y_times_x = c(x, 0), x_minus_y = c(-1, x), zscore = c(1 / sdm, -mm / sdm), c(1, 0))
        m <- summary_affine_row(m, r, ab[1L], ab[2L])
      }
      m
    } else {
      rk <- rank(means); out <- matrix(NA_real_, nrow(m), 3L)
      g <- function(r, y) { x <- xrow(r); if (pharma_on) pharma_y(pharma, y, x) else if (yf == "rank") rk[match(y, means)] else apply_y(y, x) }
      for (r in seq_len(nrow(m))) {
        mu <- m[r, 1L]; if (is.na(mu)) next
        e1 <- if (ncol(m) >= 2L) m[r, 2L] else NA_real_; e2 <- if (ncol(m) >= 3L) m[r, 3L] else NA_real_
        rng <- if (fmt %in% c("mean_sd", "mean_sd_n", "mean_sem", "mean_sem_n")) { if (!is.na(e1)) c(mu - e1, mu + e1) else NULL }
               else if (fmt %in% c("mean_cv", "mean_cv_n")) { if (!is.na(e1)) c(mu - e1 / 100 * abs(mu), mu + e1 / 100 * abs(mu)) else NULL }
               else if (fmt == "mean_pm") { if (!is.na(e1) && !is.na(e2)) c(mu - e2, mu + e1) else NULL }
               else { if (!is.na(e1) && !is.na(e2)) c(e2, e1) else NULL }
        gm <- g(r, mu); out[r, 1L] <- if (is.finite(gm)) gm else NA_real_
        if ((pharma_on || yf != "rank") && !is.null(rng)) {
          a <- g(r, rng[1L]); b <- g(r, rng[2L])
          if (is.finite(a) && is.finite(b)) { out[r, 2L] <- max(a, b); out[r, 3L] <- min(a, b) }
        }
      }
      out
    }
  })
} else {
  out_mats <- lapply(out_mats, function(m) {
    vals <- as.vector(m); vals <- vals[!is.na(vals)]; sh <- if (length(vals)) vals[1L] else 0
    mu <- sh + mean(vals - sh); sdv <- sd(vals - sh); rk <- rank(vals); out <- m
    for (r in seq_len(nrow(m))) for (j in seq_len(ncol(m))) {
      y <- m[r, j]; if (is.na(y)) next
      x <- xrow(r)
      v <- if (pharma_on) y else if (yf == "rank") rk[match(y, vals)] else if (yf == "zscore") ((y - sh) - (mu - sh)) / sdv else apply_y(y, x)
      if (pharma_on) v <- pharma_y(pharma, v, x)
      out[r, j] <- if (is.finite(v)) v else NA_real_
    }
    out
  })
}
xo <- NULL
if (has_x) {
  xo <- vapply(seq_len(nr), function(r) {
    x <- x_in[r]; if (is.na(x)) return(NA_real_)
    nx <- if (pharma_on) x else switch(xf, log = log10(x), ln = log(x), inv = 1 / x, sqrt = sqrt(x),
                                       x_k = x * k, x_plus_k = x + k, user = ux(x, NaN, k), x)
    nx <- switch(pharma, lineweaver_burk = 1 / x, log_log = log10(x), hill = log10(x), nx)
    if (is.finite(nx)) nx else NA_real_
  }, 0)
  if (pharma %in% c("eadie_hofstee", "scatchard")) {
    xs <- numeric(0); cols_p <- lapply(mats, function(m) numeric(0))
    for (i in seq_along(mats)) for (r in seq_len(nr)) {
      x <- x_in[r]; if (is.na(x)) next
      ys <- if (each_rep) { z <- mats[[i]][r, ]; z[!is.na(z)] } else { z <- proc_row_val(mats[[i]], r); z[!is.na(z)] }
      for (y in ys) {
        nxy <- if (pharma == "eadie_hofstee") c(y / x, y) else c(y, y / x)
        if (!all(is.finite(nxy))) next
        xs <- c(xs, nxy[1L])
        for (j in seq_along(cols_p)) cols_p[[j]] <- c(cols_p[[j]], if (j == i) nxy[2L] else NA_real_)
      }
    }
    xo <- xs; out_mats <- lapply(cols_p, function(cc) matrix(cc, ncol = 1L))
  }
  if (interchange && length(out_mats) == 1L && ncol(out_mats[[1]]) == 1L) {
    tmp <- xo; xo <- out_mats[[1]][, 1L]; out_mats[[1]][, 1L] <- tmp
  }
}
results <- pack_output(list(), out_mats, xo)"#;

/// Exports the `transform` analysis (standard, pharmacological, or custom expression) to R.
pub fn export_transform(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let yf = ctx.s("y_function", "log");
    let xf = ctx.s("x_function", "none");
    let pharma = ctx.s("pharma", "none");
    let k = ctx.params.f64("k", 1.0);
    let ymax = ctx.params.f64("ymax", 100.0);
    let each_rep = ctx.params.bool("each_replicate", true);
    let interchange = ctx.params.bool("interchange", false);
    let uy_body = user_expr_r(&ctx.s("y_expr", ""), "Y", "  Y");
    let ux_body = user_expr_r(&ctx.s("x_expr", ""), "X", "  X");
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Données d'entrée de la transformation.", "Input data of the transformation."),
    );
    s.section("Transformation des données", "Transforming the data");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(&format!(
        "k <- {k}; yf <- {yf}; xf <- {xf}; pharma <- {pharma}; ymax <- {ymax}\n\
         each_rep <- {each_rep}; interchange <- {interchange}\n\
         uy <- function(X, Y, K) {{\n{uy_body}\n}}\nux <- function(X, Y, K) {{\n{ux_body}\n}}",
        k = rnum(k),
        yf = rstr(&yf),
        xf = rstr(&xf),
        pharma = rstr(&pharma),
        ymax = rnum(ymax),
        each_rep = if each_rep { "TRUE" } else { "FALSE" },
        interchange = if interchange { "TRUE" } else { "FALSE" },
    ));
    s.code(R_TRANSFORM_BODY);
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(
        s,
        ctx.tr("Transformation des données", "Transform data").to_string(),
        CH_PROCESS,
        data,
    )
}

/// Exports `transform_conc` (concentration X transformation) to CSV and R.
pub fn export_transform_conc(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let zero_val = ctx.s("replace_zero", "").trim().parse::<f64>().ok();
    let op = ctx.s("operation", "none");
    let k = ctx.params.f64("k", 1.0);
    let log_mode = ctx.s("log", "log10");
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Concentrations X et valeurs Y d'origine.", "Original X concentrations and Y values."),
    );
    s.section("Transformation des concentrations (X)", "Transform concentrations (X)");
    emit_proc_unpack(&mut s, has_x, t.y_format, false, &set_cols);
    s.code(&format!(
        r"zero_rep <- {zv}; op <- {op}; k <- {k}; log_m <- {lm}
xo <- vapply(x_in, function(x) {{
  if (is.na(x)) return(NA_real_)
  if (x == 0 && !is.na(zero_rep)) x <- zero_rep
  x <- switch(op, multiply = x * k, divide = x / k, x)
  x <- switch(log_m, log10 = log10(x), ln = log(x), log2 = log2(x), x)
  if (is.finite(x)) x else NA_real_
}}, 0)
results <- pack_output(list(rows = sum(!is.na(xo))), mats, xo)",
        zv = zero_val.map_or_else(|| "NA_real_".into(), rnum),
        op = rstr(&op),
        k = rnum(k),
        lm = rstr(&log_mode),
    ));
    let tab = ctx.book.rows("Transform concentrations");
    s.check("Rows transformed", "results$rows", cell(find(tab, "Rows transformed"), 0));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(
        s,
        ctx.tr("Transformation de concentrations", "Transform concentrations").to_string(),
        CH_PROCESS,
        data,
    )
}

/// Exports `normalize` (0%–100% or 0–1 normalization) to CSV and R.
pub fn export_normalize(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let scale = if ctx.params.bool("as_fraction", false) { 1.0 } else { 100.0 };
    let zero = ctx.s("zero", "smallest");
    let hundred = ctx.s("hundred", "largest");
    let zv = ctx.params.f64("zero_value", 0.0);
    let hv = ctx.params.f64("hundred_value", 100.0);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Données d'entrée à normaliser.", "Input data to normalize."),
    );
    s.section("Normalisation", "Normalization");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(&format!(
        r#"S <- {scale}; zero_m <- {zm}; hund_m <- {hm}; zv <- {zv}; hv <- {hv}
is_sum <- fmt != "replicates"; results <- list(); out_mats <- mats
for (d in seq_along(out_mats)) {{
  m <- out_mats[[d]]
  rows_l <- Filter(length, lapply(seq_len(nrow(m)), function(r) {{ z <- if (is_sum) m[r, 1L] else m[r, ]; z[!is.na(z)] }}))
  vals <- unlist(rows_l); k0 <- d - 1L
  if (!length(vals)) {{ results[[sprintf("zero.%d", k0)]] <- NaN; results[[sprintf("hundred.%d", k0)]] <- NaN; next }}
  mean_of <- function(z) z[1L] + mean(z - z[1L])
  Z <- switch(zero_m, first = mean_of(rows_l[[1L]]), value = zv, min(vals))
  H <- switch(hund_m, last = mean_of(rows_l[[length(rows_l)]]), value = hv, sum = sum(vals), mean = mean_of(vals), max(vals))
  if (hund_m %in% c("sum", "mean")) Z <- 0
  if (is_sum) {{ a <- S / (H - Z); for (r in seq_len(nrow(m))) m <- summary_affine_row(m, r, a, -Z * a) }}
  else {{ m <- S * (m - Z) / (H - Z); m[!is.finite(m)] <- NA_real_ }}
  out_mats[[d]] <- m; results[[sprintf("zero.%d", k0)]] <- Z; results[[sprintf("hundred.%d", k0)]] <- H
}}
results <- pack_output(results, out_mats, if (has_x) x_in else NULL)"#,
        scale = rnum(scale),
        zm = rstr(&zero),
        hm = rstr(&hundred),
        zv = rnum(zv),
        hv = rnum(hv),
    ));
    let tab = ctx.book.rows("Normalization");
    for j in 0..ctx.book.columns("Normalization").len() {
        s.check(
            format!("Set {}: 0%", j + 1),
            format!("results[['zero.{j}']]"),
            cell(find(tab, "Zero (0%)"), j),
        );
        s.check(
            format!("Set {}: 100%", j + 1),
            format!("results[['hundred.{j}']]"),
            cell(find(tab, "One hundred (100%)"), j),
        );
    }
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(s, ctx.tr("Normalisation", "Normalize").to_string(), CH_PROCESS, data)
}

/// Exports `baseline` (remove baseline and column math) to CSV and R.
pub fn export_baseline(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let mode = ctx.s("baseline", "column");
    let calc = ctx.s("calc", "difference");
    let base_col =
        (ctx.params.f64("column", 0.0).round() as usize).min(set_cols.len().saturating_sub(1)) + 1;
    let n_rows = (ctx.params.f64("n_rows", 3.0).round() as usize).max(1);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Données d'entrée avant soustraction de la ligne de base.",
            "Input data before baseline removal.",
        ),
    );
    s.section("Soustraction de la ligne de base", "Remove baseline and column math");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(&format!(
        r#"mode <- {mode}; calc <- {calc}; base_c <- {base_col}L; n_r <- {n_rows}L
used <- proc_used_rows(); is_sum <- fmt != "replicates"
targets <- if (mode == "column") setdiff(seq_along(mats), base_c) else seq_along(mats)
op <- function(v, b) switch(calc, ratio = v / b, percent = 100 * v / b, percent_diff = 100 * (v - b) / b,
                            sum = v + b, product = v * b, v - b)
results <- list(); out_mats <- list()
for (d in targets) {{
  m <- mats[[d]]
  rv <- function(r) if (r >= 1L && r <= nr) proc_row_val(m, r) else NA_real_
  mean_rows <- function(rs) {{ z <- vapply(rs, rv, 0); z <- z[!is.na(z)]; if (length(z)) z[1L] + mean(z - z[1L]) else NaN }}
  row_b <- switch(mode, first_row = rv(1L), last_row = rv(used),
                  first_rows = mean_rows(seq_len(min(n_r, used))),
                  last_rows = mean_rows(if (used >= 1L) max(1L, used - n_r + 1L):used else integer(0)), NaN)
  if (mode != "column") results[[sprintf("base.%d", length(out_mats))]] <- row_b
  bm <- mats[[base_c]]
  bval <- function(sc, r) {{
    if (mode != "column") return(row_b)
    z <- if (!is_sum) bm[r, min(sc, ncol(bm))] else NA_real_
    if (is.na(z)) proc_row_val(bm, r) else z
  }}
  if (is_sum) {{
    for (r in seq_len(nrow(m))) {{
      b <- bval(1L, r)
      ab <- switch(calc, ratio = c(1 / b, 0), percent = c(100 / b, 0), percent_diff = c(100 / b, -100),
                   sum = c(1, b), product = c(b, 0), c(1, -b))
      m <- summary_affine_row(m, r, ab[1L], ab[2L])
    }}
  }} else {{
    for (sc in seq_len(ncol(m))) for (r in seq_len(nrow(m))) {{
      if (is.na(m[r, sc])) next
      z <- op(m[r, sc], bval(sc, r)); m[r, sc] <- if (is.finite(z)) z else NA_real_
    }}
  }}
  out_mats[[length(out_mats) + 1L]] <- m
}}
results <- pack_output(results, out_mats, if (has_x) x_in else NULL, nsub_o = nsub)"#,
        mode = rstr(&mode),
        calc = rstr(&calc),
    ));
    let tab = ctx.book.rows("Baseline");
    for (j, r) in tab.iter().filter(|r| r.label.starts_with("Baseline of ")).enumerate() {
        s.check(r.label.clone(), format!("results[['base.{j}']]"), cell(Some(r), 0));
    }
    if let Some(out) = ctx.book.book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    ctx.finish(
        s,
        ctx.tr("Ligne de base et calcul entre colonnes", "Remove baseline and column math")
            .to_string(),
        CH_PROCESS,
        data,
    )
}

/// Appends comparison checks for `fraction_total` (fractions, totals, and Wilson CIs).
fn emit_fraction_checks(ctx: &Ctx<'_>, s: &mut Script, mode: &str) {
    let tab = ctx.book.rows("Share of total");
    let by_row = mode == "row";
    let n_sets = ctx.book.columns("Share of total").len().saturating_sub(usize::from(by_row));
    let mut i = 0usize;
    for r in tab.iter().filter(|r| r.style == RowStyle::Normal) {
        match r.label.as_str() {
            "Total" => {
                for j in 0..n_sets {
                    s.check(
                        format!("Total (col {})", j + 1),
                        format!("results[['tot.{j}']]"),
                        cell(Some(r), j),
                    );
                }
            }
            "Grand total" => s.check("Grand total", "results$grand", cell(Some(r), 0)),
            _ => {
                for j in 0..n_sets {
                    s.check(
                        format!("{} (col {})", r.label, j + 1),
                        format!("results[['frac.{i}.{j}']]"),
                        cell(Some(r), j),
                    );
                }
                if by_row {
                    s.check(
                        format!("{}: row total", r.label),
                        format!("results[['rowtot.{i}']]"),
                        cell(Some(r), n_sets),
                    );
                }
                i += 1;
            }
        }
    }
    let ci_tab = ctx.book.rows(&format!("{} of fractions", ctx.ci_label()));
    for (ri, r) in ci_tab.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        for j in 0..n_sets {
            let (lo, hi) = interval(Some(r), j);
            s.check_tol(
                format!("CI {} (col {}) lower", r.label, j + 1),
                format!("results[['ci_lo.{ri}.{j}']]"),
                lo,
                1e-6,
                1e-12,
            );
            s.check_tol(
                format!("CI {} (col {}) upper", r.label, j + 1),
                format!("results[['ci_hi.{ri}.{j}']]"),
                hi,
                1e-6,
                1e-12,
            );
        }
    }
}

/// Exports `fraction_total` (share of column, row, or grand total + Wilson CIs) to CSV and R.
pub fn export_fraction_total(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut cols: Vec<Vec<Option<f64>>> = ds.iter().map(|&d| column_values(t, d)).collect();
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let mode = ctx.s("divide_by", "column");
    let scale = if ctx.params.bool("as_percent", true) { 100.0 } else { 1.0 };
    let do_ci = mode == "column" && ctx.params.bool("ci", true);
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Tableau des valeurs ou effectifs dont on calcule la part du total.",
            "Table of values or counts whose fraction of total is computed.",
        ),
    );
    s.section("Fraction du total", "Fraction of total");
    s.code(&format!(
        r#"m <- as.matrix(data); nr <- nrow(m); k <- ncol(m)
ct <- colSums(m, na.rm = TRUE); rt <- rowSums(m, na.rm = TRUE); g <- sum(ct)
S <- {scale}; mode <- {mode}; results <- list()
for (i in seq_len(nr)) {{
  for (j in seq_len(k)) {{
    den <- switch(mode, row = rt[i], grand = g, ct[j])
    results[[sprintf("frac.%d.%d", i - 1L, j - 1L)]] <- S * m[i, j] / den
  }}
  if (mode == "row") results[[sprintf("rowtot.%d", i - 1L)]] <- rt[i]
}}
if (mode != "row") for (j in seq_len(k)) results[[sprintf("tot.%d", j - 1L)]] <- ct[j]
if (mode == "grand") results$grand <- g
if ({do_ci}) {{
  z <- qnorm(0.5 + {conf} / 2)
  for (i in seq_len(nr)) for (j in seq_len(k)) {{
    n <- ct[j]; pr <- m[i, j] / n
    ctr <- (pr + z^2 / (2 * n)) / (1 + z^2 / n)
    hw <- z / (1 + z^2 / n) * sqrt(pr * (1 - pr) / n + z^2 / (4 * n^2))
    results[[sprintf("ci_lo.%d.%d", i - 1L, j - 1L)]] <- S * max(0, ctr - hw)
    results[[sprintf("ci_hi.%d.%d", i - 1L, j - 1L)]] <- S * min(1, ctr + hw)
  }}
}}"#,
        scale = rnum(scale),
        mode = rstr(&mode),
        do_ci = if do_ci { "TRUE" } else { "FALSE" },
    ));
    emit_fraction_checks(ctx, &mut s, &mode);
    ctx.finish(s, ctx.tr("Fraction du total", "Fraction of total").to_string(), CH_DESCRIBE, data)
}
