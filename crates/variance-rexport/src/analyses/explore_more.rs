//! Additional descriptive & exploratory analyses: row statistics, frequency distributions,
//! observed vs. expected frequencies, smoothing/derivatives/integrals, area under curve
//! (AUC), and P-value stack adjustment.

use super::{CH_DESCRIBE, CH_GROUPS, CH_PROCESS, Ctx, column_values, need_raw_values, trim_rows};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names, wide, xy_wide};
use crate::rcode::{rnum, rnum_vec, rstr, rstr_vec};
use crate::script::Expected;
use crate::{Export, RExportError};
use variance_core::results::{ResultValue, RowStyle};

/// Exports row-by-row summary statistics (Mean, SD, SEM, CI, N, Sum) to CSV and R.
pub fn export_row_stats(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), "Value".into()]);
    let mut kept_rows = Vec::new();
    for r in 0..t.n_rows {
        let mut any = false;
        let rl = t.row_label(r);
        for &d in &ctx.input.datasets {
            for sc in &t.datasets[d].subcolumns {
                if let Some(v) = sc.get(r).and_then(variance_core::Cell::num) {
                    csv.line(&[Field::Text(&rl), Field::Num(Some(v))]);
                    any = true;
                }
            }
        }
        if any {
            kept_rows.push(rl);
        }
    }
    let data = csv.finish();
    let conf = rnum(ctx.conf());
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Toutes les valeurs de chaque ligne réunies.", "All values of each row pooled together."),
    );
    s.section("Statistiques par ligne", "Row statistics");
    s.code(&format!(
        r"row_order <- {rows}; conf <- {conf}; results <- list()
for (idx in seq_along(row_order)) {{
  x <- data$Value[data$Row == row_order[idx]]; x <- x[!is.na(x)]
  i <- idx - 1L; sh <- x[1]; xs <- x - sh; n <- length(x); m <- mean(xs) + sh
  results[[sprintf('mean.%d', i)]] <- m; results[[sprintf('n.%d', i)]] <- n
  results[[sprintf('sum.%d', i)]] <- sum(xs) + n * sh
  if (n >= 2L) {{
    sdv <- sd(xs); sem <- sdv / sqrt(n); tq <- qt(0.5 + conf / 2, n - 1)
    results[[sprintf('sd.%d', i)]] <- sdv; results[[sprintf('sem.%d', i)]] <- sem
    results[[sprintf('ci_lo.%d', i)]] <- m - tq * sem; results[[sprintf('ci_hi.%d', i)]] <- m + tq * sem
  }} else {{
    for (k in c('sd', 'sem', 'ci_lo', 'ci_hi')) results[[sprintf('%s.%d', k, i)]] <- NaN
  }}
}}",
        rows = rstr_vec(&kept_rows),
    ));
    let tab = ctx.book.rows("Row statistics");
    let cols = ctx.book.columns("Row statistics");
    let col = |nm: &str| cols.iter().position(|c| c == nm);
    let ci_col = col(&ctx.ci_label());
    for (i, r) in tab.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        for (key, name) in
            [("mean", "Mean"), ("sd", "SD"), ("sem", "SEM"), ("n", "N"), ("sum", "Sum")]
        {
            if let Some(c) = col(name) {
                s.check(
                    format!("{}: {name}", r.label),
                    format!("results[['{key}.{i}']]"),
                    cell(Some(r), c),
                );
            }
        }
        if let Some(c) = ci_col {
            let (lo, hi) = interval(Some(r), c);
            s.check(format!("{}: CI lower", r.label), format!("results[['ci_lo.{i}']]"), lo);
            s.check(format!("{}: CI upper", r.label), format!("results[['ci_hi.{i}']]"), hi);
        }
    }
    ctx.finish(s, ctx.tr("Statistiques par ligne", "Row statistics").to_string(), CH_DESCRIBE, data)
}

/// Exports a frequency distribution (histogram bins) analysis to CSV and R.
pub fn export_frequency(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| column_values(t, g.dataset)).collect();
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let mode = ctx.s("bins", "auto");
    let output = ctx.s("output", "counts");
    let cum = ctx.params.bool("cumulative", false);
    let width = ctx.params.f64("width", 1.0);
    let first_str = ctx.s("first", "");
    let first_val = first_str.trim().parse::<f64>().ok();
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Une colonne par jeu de données.", "One column per data set."),
    );
    s.section("Distribution des fréquences", "Frequency distribution");
    s.code(&format!(
        r#"cols_in <- {cols_in}; mode <- {mode}; output_kind <- {out_k}; cum_flag <- {cum}
round_away <- function(x) sign(x) * floor(abs(x) + 0.5)
vals_l <- lapply(cols_in, function(cn) {{ x <- data[[cn]]; x[!is.na(x)] }})
allv <- unlist(vals_l)
tr <- function(cnt) {{
  v <- if (cum_flag) cumsum(cnt) else cnt
  switch(output_kind, fractions = v / sum(cnt), percent = 100 * v / sum(cnt), v)
}}
if (mode == "none") {{
  centers <- sort(unique(allv))
  out_vals <- lapply(vals_l, function(cl) tr(vapply(centers, function(x) sum(cl == x), 0)))
}} else {{
  if (mode == "width") {{ w <- {width} }} else {{
    n <- length(allv); w <- 1
    if (n >= 2L) {{
      iqr <- unname(diff(quantile(allv, c(0.25, 0.75), type = 6)))
      w0 <- if (iqr > 0) 2 * iqr / n^(1 / 3) else diff(range(allv)) / (log2(n) + 1)
      if (w0 > 0) {{ e <- floor(log10(w0)); f <- w0 / 10^e; w <- (if (f < 1.5) 1 else if (f < 2.25) 2 else if (f < 3.5) 2.5 else if (f < 7.5) 5 else 10) * 10^e }}
    }}
  }}
  first_c <- {first_expr}
  if (is.na(first_c)) first_c <- round_away(min(allv) / w) * w
  start <- first_c - w / 2
  pos <- function(z) {{ f <- (z - start) / w; r <- round_away(f); ifelse(abs(f - r) <= 1e-9 * pmax(abs(r), 1), r, f) }}
  nb <- floor(pos(max(allv))) + 1L
  centers <- start + (seq_len(nb) - 1L) * w + w / 2
  out_vals <- lapply(vals_l, function(cl) {{ f <- pos(cl); f <- f[f >= 0]; tabulate(pmin(floor(f), nb - 1L) + 1L, nbins = nb) |> tr() }})
}}
results <- list(classes = length(centers))
for (kk in seq_along(centers)) {{
  results[[sprintf("center.%d", kk - 1L)]] <- centers[kk]
  for (j in seq_along(out_vals)) results[[sprintf("val.%d.%d", kk - 1L, j - 1L)]] <- out_vals[[j]][kk]
}}"#,
        cols_in = rstr_vec(&names),
        mode = rstr(&mode),
        out_k = rstr(&output),
        cum = if cum { "TRUE" } else { "FALSE" },
        width = rnum(width),
        first_expr = first_val.map_or_else(|| "NA_real_".into(), rnum),
    ));
    let tab = ctx.book.rows("Frequency distribution");
    let hist = ctx.book.output("Histogram");
    let rows: Vec<_> = tab.iter().filter(|r| r.style == RowStyle::Normal).collect();
    s.check("Number of classes", "results$classes", Expected::Value(rows.len() as f64));
    let step = (rows.len() / 20).max(1);
    for (k, r) in rows.iter().enumerate() {
        if k % step != 0 && k + 1 != rows.len() {
            continue;
        }
        if let Some(c) = hist.and_then(|h| h.table.x_value(k)) {
            s.check(
                format!("Class {} center", k + 1),
                format!("results[['center.{k}']]"),
                Expected::Value(c),
            );
        }
        for j in 0..names.len() {
            s.check(
                format!("Class {} ({})", k + 1, names[j]),
                format!("results[['val.{k}.{j}']]"),
                cell(Some(r), j),
            );
        }
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Distribution des fréquences", "Frequency distribution").to_string(),
        CH_DESCRIBE,
        data,
    ))
}

/// Exports observed vs. expected frequencies (chi-square goodness of fit or exact binomial test).
pub fn export_compare_expected(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let d0 =
        *ctx.input.datasets.first().ok_or_else(|| RExportError::Data("No data set.".into()))?;
    let mut cols = vec![column_values(t, d0)];
    trim_rows(&mut cols);
    let cname = t.datasets[d0].title.clone();
    let data = wide(std::slice::from_ref(&cname), &cols, ctx.opts.decimal_comma);
    let exp_nums: Vec<f64> = ctx
        .s("expected", "")
        .split([',', ';', '\n'])
        .filter_map(|s| s.trim().parse::<f64>().ok())
        .collect();
    let test = ctx.s("test", "auto");
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Effectifs observés dans chaque catégorie.", "Observed counts in each category."),
    );
    s.section("Effectifs observés et attendus", "Observed vs. expected frequencies");
    s.code(&format!(
        r#"obs <- data[[{cn}]]; obs <- obs[!is.na(obs)]
e_in <- {exp_vec}; if (!length(e_in)) e_in <- rep(1, length(obs))
N <- sum(obs); E <- e_in / sum(e_in) * N; results <- list()
if (length(obs) == 2L && {test} != "chi") {{
  results$p_binom <- binom.test(obs[1], N, E[1] / N)$p.value
}} else {{
  chi <- sum((obs - E)^2 / E); dfv <- length(obs) - 1
  results$chi2 <- chi; results$df <- dfv; results$p <- pchisq(chi, dfv, lower.tail = FALSE)
}}
for (i in seq_along(obs)) {{
  results[[sprintf("exp.%d", i - 1L)]] <- E[i]; results[[sprintf("diff.%d", i - 1L)]] <- obs[i] - E[i]
}}"#,
        cn = rstr(&cname),
        exp_vec = if exp_nums.is_empty() { "numeric(0)".into() } else { rnum_vec(&exp_nums) },
        test = rstr(&test),
    ));
    let chi_sec = ctx.book.section("Observed vs expected", "Chi-square goodness of fit");
    if !chi_sec.is_empty() {
        s.check("Chi-square", "results$chi2", cell(find(chi_sec, "Chi-square"), 0));
        s.check("df", "results$df", cell(find(chi_sec, "df"), 0));
        s.check("P value", "results$p", cell(find(chi_sec, "P value"), 0));
    }
    let bin_sec = ctx.book.section("Observed vs expected", "Binomial test");
    if !bin_sec.is_empty() {
        s.check(
            "Binomial P value",
            "results$p_binom",
            cell(find(bin_sec, "P value (two-sided)"), 0),
        );
    }
    let det = ctx.book.rows("Discrepancies");
    for (i, r) in det.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        s.check(
            format!("{}: expected", r.label),
            format!("results[['exp.{i}']]"),
            cell(Some(r), 1),
        );
        s.check(
            format!("{}: difference", r.label),
            format!("results[['diff.{i}']]"),
            cell(Some(r), 2),
        );
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Comparaison aux effectifs attendus", "Compare observed and expected").to_string(),
        CH_DESCRIBE,
        data,
    ))
}

/// Exports Savitzky-Golay smoothing, first/second derivative, or cumulative integral to CSV and R.
pub fn export_smooth(ctx: &Ctx<'_>) -> Export {
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    let op = ctx.s("operation", "smooth");
    let half = ctx.params.f64("neighbors", 2.0).round().max(0.0) as usize;
    let ord = ctx.s("order", "2").parse::<usize>().unwrap_or(2);
    let first = ctx.params.bool("smooth_first", false);
    let y0 = ctx.params.f64("y0", 0.0);
    let col_lists: Vec<String> = sets.iter().map(|st| rstr_vec(&st.columns)).collect();
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonnes X et Y des courbes lissées, dérivées ou intégrées.",
            "X and Y columns of curves smoothed, differentiated or integrated.",
        ),
    );
    s.section("Lissage, dérivée ou intégrale", "Smoothing, derivative or integral");
    s.code(&format!(
        r#"sg_smooth <- function(x, y, half, ord_max) {{
  n <- length(y); if (n == 0L || half == 0L) return(y)
  vapply(seq_len(n), function(i) {{
    lo <- max(1L, i - half); hi <- min(n, i + half)
    ord <- min(ord_max, length(unique(x[lo:hi])) - 1L)
    step <- if (hi > lo) (x[hi] - x[lo]) / (hi - lo) else 0
    if (!(is.finite(step) && step > 0)) step <- 1
    tv <- (x[lo:hi] - x[i]) / step; X <- outer(tv, 0:ord, "^")
    keep <- integer(0)
    for (j in seq_len(ncol(X))) {{
      v <- X[, j]; n0 <- sqrt(sum(v^2)); if (!(n0 > 0)) next
      r <- if (length(keep)) qr.resid(qr(X[, keep, drop = FALSE], tol = 0), v) else v
      if (sqrt(sum(r^2)) > 1e-9 * n0) keep <- c(keep, j)
    }}
    b <- qr.coef(qr(X[, keep, drop = FALSE], tol = 0), y[lo:hi])
    if (is.finite(b[1])) b[1] else y[i]
  }}, 0)
}}
deriv_num <- function(x, y) {{
  n <- length(x); if (n < 2L) return(rep(NaN, n))
  vapply(seq_len(n), function(i) {{
    ab <- if (i == 1L) c(1L, 2L) else if (i == n) c(n - 1L, n) else c(i - 1L, i + 1L)
    (y[ab[2]] - y[ab[1]]) / (x[ab[2]] - x[ab[1]])
  }}, 0)
}}
set_cols <- list({col_lists}); op <- {op}; half <- {half}L; ord <- {ord}L; first <- {first}; y0 <- {y0}
res <- list()
for (d in seq_along(set_cols)) {{
  ycs <- set_cols[[d]]; xs <- numeric(0); yabs <- numeric(0); all_y <- numeric(0)
  for (i in seq_len(nrow(data))) {{
    xv <- data$X[i]; if (is.na(xv)) next
    vv <- vapply(ycs, function(cn) data[[cn]][i], 0); vv <- vv[!is.na(vv)]
    if (!length(vv)) next
    xs <- c(xs, xv); yabs <- c(yabs, vv[1] + mean(vv - vv[1])); all_y <- c(all_y, vv)
  }}
  sh <- if (length(all_y)) all_y[1] else 0
  yd <- yabs - sh; o <- order(xs, method = "radix"); xs <- xs[o]; yd <- yd[o]; yabs <- yabs[o]
  if (op == "smooth" || first) yd <- sg_smooth(xs, yd, half, ord)
  out_y <- switch(op,
    d1 = deriv_num(xs, yd), d2 = deriv_num(xs, deriv_num(xs, yd)),
    integral = {{ yy <- if (first) yd + sh else yabs; acc <- y0; r <- numeric(length(xs))
      for (i in seq_along(xs)) {{ if (i > 1L) acc <- acc + 0.5 * (xs[i] - xs[i - 1L]) * (yy[i] + yy[i - 1L]); r[i] <- acc }}; r }},
    yd + sh)
  res[[d]] <- list(x = xs, out = out_y)
}}
xc <- sort(unique(unlist(lapply(res, function(r) r$x))))
results <- list(nsub = 1, ndatasets = length(res))
for (r in seq_along(xc)) results[[sprintf("x.%d", r - 1L)]] <- xc[r]
for (d in seq_along(res)) for (r in seq_along(xc)) {{
  idx <- match(xc[r], res[[d]]$x)
  results[[sprintf("y.%d.0.%d", d - 1L, r - 1L)]] <- if (is.na(idx)) NaN else res[[d]]$out[idx]
}}"#,
        col_lists = col_lists.join(", "),
        op = rstr(&op),
        first = if first { "TRUE" } else { "FALSE" },
        y0 = rnum(y0),
    ));
    if let Some(out) = ctx.book.book.outputs.first() {
        super::curves::check_xy_output(&mut s, &out.table, 25);
    }
    ctx.finish(
        s,
        ctx.tr("Lissage, dérivée et intégrale", "Smooth, differentiate and integrate").to_string(),
        CH_PROCESS,
        data,
    )
}

/// Exports Area Under Curve (AUC) and peak detection to CSV and R.
pub fn export_auc(ctx: &Ctx<'_>) -> Export {
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    let col_lists: Vec<String> = sets.iter().map(|st| rstr_vec(&st.columns)).collect();
    let base_mode = ctx.s("baseline", "value");
    let base_val = ctx.params.f64("value", 0.0);
    let n_base = ctx.params.f64("n", 3.0).round().max(1.0) as usize;
    let below = ctx.params.bool("below", false);
    let min_pts = ctx.params.f64("min_points", 1.0).round().max(1.0) as usize;
    let min_h = ctx.params.f64("min_height", 10.0) / 100.0;
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Colonnes X et Y des courbes intégrées.", "X and Y columns of integrated curves."),
    );
    s.section("Aire sous la courbe (AUC) et pics", "Area under the curve (AUC) and peaks");
    s.code(&format!(
        r#"set_cols <- list({col_lists})
base_mode <- {bm}; base_val <- {bv}; n_base <- {nb}L
below_ok <- {below}; min_pts <- {mp}L; frac <- {mh}; results <- list()
for (dd in seq_along(set_cols)) {{
  ycs <- set_cols[[dd]]; xx <- numeric(0); yy <- numeric(0)
  for (i in seq_len(nrow(data))) {{
    xv <- data$X[i]; if (is.na(xv)) next
    vv <- vapply(ycs, function(cn) data[[cn]][i], 0); vv <- vv[!is.na(vv)]
    if (length(vv)) {{ xx <- c(xx, xv); yy <- c(yy, mean(vv)) }}
  }}
  o <- order(xx, method = "radix"); xx <- xx[o]; yy <- yy[o]; k0 <- dd - 1L
  n0 <- max(1L, min(n_base, length(yy)))
  base <- switch(base_mode, first = mean(yy[seq_len(n0)]),
                 last = mean(yy[(length(yy) - n0 + 1L):length(yy)]), base_val)
  results[[sprintf("baseline.%d", k0)]] <- base; n <- length(xx)
  if (n < 2L) {{ for (nm in c("total", "positive", "negative", "peaks")) results[[sprintf("%s.%d", nm, k0)]] <- NaN; next }}
  pos <- 0; neg <- 0; peaks <- list(); cur <- NULL
  flush_pk <- function(st, en, bl, ar) list(height = max(0, if (bl) base - yy[st:en] else yy[st:en] - base), area = ar, below = bl, npts = en - st + 1L)
  for (i in seq_len(n - 1L)) {{
    a <- yy[i] - base; b <- yy[i + 1L] - base; dx <- xx[i + 1L] - xx[i]
    segs <- if (a * b < 0) {{ tv <- a / (a - b); list(c(0.5 * a * tv * dx, a < 0), c(0.5 * b * (1 - tv) * dx, b < 0)) }}
            else list(c(0.5 * (a + b) * dx, (a + b) < 0))
    for (kk in seq_along(segs)) {{
      ar <- segs[[kk]][1]; bl <- segs[[kk]][2] == 1
      if (bl) neg <- neg - ar else pos <- pos + ar
      if (!is.null(cur) && cur$below == bl) cur$area <- cur$area + abs(ar)
      else {{
        if (!is.null(cur)) peaks[[length(peaks) + 1L]] <- flush_pk(cur$start, i, cur$below, cur$area)
        cur <- list(start = if (!is.null(cur) && kk == 2L) i + 1L else i, below = bl, area = abs(ar))
      }}
    }}
  }}
  if (!is.null(cur)) peaks[[length(peaks) + 1L]] <- flush_pk(cur$start, n, cur$below, cur$area)
  peaks <- Filter(function(q) q$npts >= min_pts, peaks)
  hs <- vapply(Filter(function(q) below_ok || !q$below, peaks), function(q) q$height, 0)
  hmax <- if (length(hs)) max(hs) else 0
  kept <- Filter(function(q) q$height > 0 && q$height >= frac * hmax && (below_ok || !q$below), peaks)
  results[[sprintf("total.%d", k0)]] <- pos - neg; results[[sprintf("positive.%d", k0)]] <- pos
  results[[sprintf("negative.%d", k0)]] <- neg; results[[sprintf("peaks.%d", k0)]] <- length(kept)
  results[[sprintf("peak_area.%d", k0)]] <- sum(vapply(kept, function(q) q$area, 0))
}}"#,
        col_lists = col_lists.join(", "),
        bm = rstr(&base_mode),
        bv = rnum(base_val),
        nb = n_base,
        below = if below { "TRUE" } else { "FALSE" },
        mp = min_pts,
        mh = rnum(min_h),
    ));
    let tab = ctx.book.rows("Area under curve");
    let cols = ctx.book.columns("Area under curve");
    for (j, nm) in cols.iter().enumerate() {
        for (key, label) in [
            ("baseline", "Baseline"),
            ("total", "Total Area"),
            ("positive", "Positive area"),
            ("negative", "Negative area"),
            ("peaks", "Number of peaks"),
        ] {
            s.check(
                format!("{nm}: {label}"),
                format!("results[['{key}.{j}']]"),
                cell(find(tab, label), j),
            );
        }
    }
    ctx.finish(
        s,
        ctx.tr("Aire sous la courbe (AUC)", "Area under curve (AUC)").to_string(),
        CH_DESCRIBE,
        data,
    )
}

/// Exports P-value stack adjustment (FDR BKY/BH/BY, Bonferroni, Holm, Hochberg, Šídák,
/// Holm-Šídák) to CSV and R.
pub fn export_pstack(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let d0 = *ctx
        .input
        .datasets
        .first()
        .ok_or_else(|| RExportError::Data("No column of P values.".into()))?;
    let mut cols = vec![column_values(t, d0)];
    trim_rows(&mut cols);
    let cname = t.datasets[d0].title.clone();
    let data = wide(std::slice::from_ref(&cname), &cols, ctx.opts.decimal_comma);
    let method = ctx.s("approach", "fdr_bky");
    let q = ctx.params.f64("q", 5.0) / 100.0;
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Liste des valeurs P brutes à ajuster.", "Stack of raw P values to adjust."),
    );
    s.section("Ajustement d'une liste de valeurs P", "Adjusting a stack of P values");
    s.code(&format!(
        r#"pv <- data[[{cn}]]; pv <- pv[!is.na(pv)]
m <- length(pv); ps <- sort(pv); method <- {method}; Q <- {q}
bky_count <- function(p_s, ql) {{
  q1 <- ql / (1 + ql)
  up <- function(thr) {{ ok <- which(p_s <= thr * seq_len(m)); if (length(ok)) max(ok) else 0L }}
  r1 <- up(q1 / m); if (r1 == 0L || r1 == m) return(r1); up(q1 / (m - r1))
}}
adj <- switch(method,
  fdr_bh = p.adjust(ps, "BH"), fdr_by = p.adjust(ps, "BY"), bonferroni = p.adjust(ps, "bonferroni"),
  holm = p.adjust(ps, "holm"), hochberg = p.adjust(ps, "hochberg"),
  sidak = 1 - (1 - ps)^m, holm_sidak = cummax(1 - (1 - ps)^(m - seq_len(m) + 1L)),
  fdr_bky = {{
    qs <- rep(1, m); lower <- 0; maxc <- bky_count(ps, 1)
    for (k in seq_len(m)) {{
      if (maxc < k) break
      lo <- lower; hi <- 1
      for (it in 1:60) {{ mid <- (lo + hi) / 2; if (bky_count(ps, mid) >= k) hi <- mid else lo <- mid }}
      qs[k] <- min(hi, 1); lower <- lo
    }}
    qs
  }})
results <- list(discoveries = if (method == "fdr_bky") bky_count(ps, Q) else sum(adj <= Q))
for (k in seq_len(m)) results[[sprintf("adj.%d", k)]] <- adj[k]"#,
        cn = rstr(&cname),
        method = rstr(&method),
        q = rnum(q),
    ));
    let tab = ctx.book.rows("P value stack");
    let rows: Vec<_> =
        tab.iter().filter(|r| r.style == RowStyle::Normal && r.cells.len() >= 3).collect();
    let step = (rows.len() / 25).max(1);
    for (idx, r) in rows.iter().enumerate() {
        if idx % step != 0 && idx + 1 != rows.len() {
            continue;
        }
        if let Some(ResultValue::Integer(rank)) = r.cells.first() {
            s.check(
                format!("Rank {rank}: adjusted P / q"),
                format!("results[['adj.{rank}']]"),
                cell(Some(r), 2),
            );
        }
    }
    let sum = ctx.book.rows("Summary");
    let disc = find(sum, "Discoveries").or_else(|| find(sum, "Significant"));
    s.check("Discoveries / significant", "results$discoveries", cell(disc, 0));
    Ok(ctx.finish(
        s,
        ctx.tr("Analyse d'une liste de valeurs P", "Analyze a stack of P values").to_string(),
        CH_GROUPS,
        data,
    ))
}
