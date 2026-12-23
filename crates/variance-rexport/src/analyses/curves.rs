//! Spline / LOWESS curve fitting (`spline`) and plotting of mathematical functions
//! (`plot_function`), using [`variance_expr::Equation::to_r_function`] for any library or
//! custom equation.

use super::{CH_CURVES, Ctx};
use crate::data::{Csv, Field, read_block, xy_wide};
use crate::rcode::{rnum, rnum_vec, rstr, rstr_vec};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};

/// Emits the base-R spline/LOWESS/Akima/interpolation helper selected by `method`.
fn emit_spline_method(s: &mut Script, method: &str, knots: usize, smoothing: f64) {
    s.code(
        r"linear_interp <- function(xs, ys, t) {
  n <- length(xs); if (n == 0L) return(NaN); if (n == 1L) return(ys[1])
  k <- sum(xs <= t); i <- if (k == 0L) 1L else if (k >= n) n - 1L else k
  x0 <- xs[i]; x1 <- xs[i + 1L]
  if (x1 == x0) ys[i] else ys[i] + (ys[i + 1L] - ys[i]) * (t - x0) / (x1 - x0)
}",
    );
    match method {
        "akima" => s.code(
            r"eval_curve <- function(x, y, grid) {
  n <- length(x); if (n < 3L) return(vapply(grid, function(v) linear_interp(x, y, v), 0))
  sl <- diff(y) / diff(x)
  s0 <- 2 * sl[1] - sl[2]; sm1 <- 2 * s0 - sl[1]
  sn <- 2 * sl[n - 1L] - sl[n - 2L]; sn1 <- 2 * sn - sl[n - 1L]
  sl <- c(sm1, s0, sl, sn, sn1)
  t <- vapply(seq_len(n), function(i) {
    m1 <- sl[i]; m2 <- sl[i + 1L]; m3 <- sl[i + 2L]; m4 <- sl[i + 3L]
    w1 <- abs(m4 - m3); w2 <- abs(m2 - m1)
    if (w1 + w2 < 1e-300) 0.5 * (m2 + m3) else (w1 * m2 + w2 * m3) / (w1 + w2)
  }, 0)
  vapply(grid, function(v) {
    k <- sum(x <= v); i <- if (k == 0L) 1L else if (k >= n) n - 1L else k
    h <- x[i + 1L] - x[i]; d <- (y[i + 1L] - y[i]) / h; u <- v - x[i]
    c2 <- (3 * d - 2 * t[i] - t[i + 1L]) / h; c3 <- (t[i] + t[i + 1L] - 2 * d) / (h * h)
    y[i] + t[i] * u + c2 * u^2 + c3 * u^3
  }, 0)
}",
        ),
        "lowess" => s.code(&format!(
            r"eval_curve <- function(x, y, grid) {{
  n <- length(x); frac <- {smoothing}
  if (n < 3L) return(vapply(grid, function(v) linear_interp(x, y, v), 0))
  y_scale <- max(diff(range(y)), max(abs(y)), 1)
  r <- min(n, max(2L, as.integer(ceiling(frac * n))))
  robust <- rep(1, n); fitted <- numeric(n)
  for (it in 0:3) {{
    for (i in seq_len(n)) {{
      d <- abs(x - x[i]); h <- max(sort(d)[r], 1e-300); u <- d / h
      w <- ifelse(u < 1, (1 - u^3)^3 * robust, 0)
      dx <- x - x[i]; dy <- y - y[i]
      sw <- sum(w); swx <- sum(w * dx); swy <- sum(w * dy)
      swxx <- sum(w * dx * dx); swxy <- sum(w * dx * dy); den <- sw * swxx - swx * swx
      fitted[i] <- if (abs(den) > 1e-12 * sw * max(swxx, 1e-300)) {{
        b <- (sw * swxy - swx * swy) / den; y[i] + (swy - b * swx) / sw
      }} else if (sw > 0) y[i] + swy / sw else y[i]
    }}
    if (it == 3L) break
    res <- abs(y - fitted); sc <- sort(res)[floor(n / 2) + 1L]
    if (sc <= 1e-12 * y_scale) break
    u <- res / (6 * sc); robust <- ifelse(u < 1, (1 - u^2)^2, 0)
  }}
  vapply(grid, function(v) linear_interp(x, fitted, v), 0)
}}",
            smoothing = rnum(smoothing),
        )),
        "smoothing" => s.code(&format!(
            r"eval_curve <- function(x, y, grid) {{
  knots <- {knots}L; if (length(x) < knots + 4L) stop('too few points for this number of knots')
  a <- min(x); w <- max(x) - a; if (!(w > 0)) w <- 1
  # X brought to 0-1: sorted values, distinct values and degree of the pieces.
  u <- sort((x - a) / w); d <- u[c(TRUE, diff(u) > 1e-9)]; p <- min(3L, length(d) - 1L)
  inner <- numeric(0)
  if (p == 3L) for (k in seq_len(knots)) {{
    q <- as.numeric(quantile(u, k / (knots + 1), type = 6))
    if (q - max(0, inner) > 1e-9 && 1 - q > 1e-9) inner <- c(inner, q)
  }}
  with_ends <- function(inner) c(rep(0, p + 1L), inner, rep(1, p + 1L))
  # Schoenberg-Whitney: each B-spline needs an X value of its own where it is not zero.
  determined <- function(t) {{
    m <- length(t) - p - 1L; v <- -1
    for (j in seq_len(m)) {{
      free <- d[d > v & (j == 1L | d > t[j] + 1e-9)]
      if (!length(free)) return(FALSE)
      v <- free[1L]; if (j < m && v >= t[j + p + 1L] - 1e-9) return(FALSE)
    }}
    TRUE
  }}
  # Otherwise the outermost knots are left out: the largest, then the smallest, and so on.
  largest <- TRUE
  while (!determined(with_ends(inner))) {{
    inner <- if (largest) inner[-length(inner)] else inner[-1L]; largest <- !largest
  }}
  design <- function(v) if (p == 0L) matrix(1, length(v), 1L) else
    splines::splineDesign(with_ends(inner), pmin((v - a) / w, 1), ord = p + 1L)
  as.numeric(design(grid) %*% qr.coef(qr(design(x), tol = 0), y))
}}"
        )),
        "segments" => s.code(
            "eval_curve <- function(x, y, grid) vapply(grid, function(v) linear_interp(x, y, v), 0)",
        ),
        _ => s.code(
            "eval_curve <- function(x, y, grid) if (length(x) == 2L) approx(x, y, xout = grid, rule = 2)$y else splinefun(x, y, method = \"natural\")(grid)",
        ),
    }
}

/// Checks sampled rows of a single-subcolumn XY output table (`x.r`, `y.d.0.r`).
pub(super) fn check_xy_output(s: &mut Script, out_tab: &variance_core::DataTable, max_rows: usize) {
    let nr = out_tab.n_rows;
    let step = (nr / max_rows.max(1)).max(1);
    for r in (0..nr).step_by(step).chain((nr > 1).then(|| nr - 1)) {
        if r > 0 && r == nr - 1 && (nr - 1).is_multiple_of(step) {
            continue;
        }
        if let Some(xv) = out_tab.x_value(r) {
            s.check(format!("X[{r}]"), format!("results[['x.{r}']]"), Expected::Value(xv));
        }
        for d in 0..out_tab.datasets.len() {
            if let Some(yv) = out_tab.value(d, 0, r) {
                s.check_tol(
                    format!("{}[{r}]", out_tab.datasets[d].title),
                    format!("results[['y.{d}.0.{r}']]"),
                    Expected::Value(yv),
                    1e-5,
                    1e-8,
                );
            }
        }
    }
}

/// Exports a spline / LOWESS curve analysis to CSV and R.
pub fn export_spline(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (data, sets) = xy_wide(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma);
    if sets.is_empty() {
        return Err(RExportError::Data("Spline/LOWESS needs at least one XY data set.".into()));
    }
    let method = ctx.s("method", "cubic");
    let smoothing_mode = matches!(method.as_str(), "lowess" | "smoothing");
    let n_pts = (ctx.params.f64("points", 200.0).round() as usize).clamp(10, 5000);
    let knots = (ctx.params.f64("knots", 4.0).round() as usize).max(1);
    let smooth_frac = ctx.params.f64("smoothing", 0.33);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Colonnes X et Y des séries analysées.", "X and Y columns of the analysed data sets."),
    );
    s.section("Spline ou courbe LOWESS", "Spline or LOWESS curve");
    emit_spline_method(&mut s, &method, knots, smooth_frac);
    let col_lists: Vec<String> = sets.iter().map(|st| rstr_vec(&st.columns)).collect();
    s.code(&format!(
        r#"set_cols <- list({col_lists})
smoothing_mode <- {sm}; n_pts <- {n_pts}L; curves <- list()
for (ycs in set_cols) {{
  xs <- numeric(0); ys <- numeric(0)
  for (i in seq_len(nrow(data))) {{
    xv <- data$X[i]; if (is.na(xv)) next
    vv <- vapply(ycs, function(cn) data[[cn]][i], 0); vv <- vv[!is.na(vv)]
    if (!length(vv)) next
    if (smoothing_mode) {{ xs <- c(xs, rep(xv, length(vv))); ys <- c(ys, vv) }}
    else {{ xs <- c(xs, xv); ys <- c(ys, vv[1] + mean(vv - vv[1])) }}
  }}
  o <- order(xs, method = "radix"); xs <- xs[o]; ys <- ys[o]
  if (!smoothing_mode && length(xs)) {{
    ux <- unique(xs); ys <- vapply(ux, function(u) mean(ys[xs == u]), 0); xs <- ux
  }}
  if (length(xs) < 2L) next
  grid <- seq(xs[1], xs[length(xs)], length.out = n_pts)
  vals <- tryCatch(eval_curve(xs, ys, grid), error = function(e) NULL)
  if (!is.null(vals)) curves[[length(curves) + 1L]] <- list(grid = grid, values = vals)
}}
lo <- min(vapply(curves, function(c) c$grid[1], 0))
hi <- max(vapply(curves, function(c) c$grid[length(c$grid)], 0))
xc <- seq(lo, hi, length.out = n_pts)
results <- list(nsub = 1, ndatasets = length(curves))
for (r in seq_along(xc)) results[[sprintf("x.%d", r - 1L)]] <- xc[r]
for (d in seq_along(curves)) {{
  c_d <- curves[[d]]; a <- c_d$grid[1]; b <- c_d$grid[length(c_d$grid)]
  tol <- 1e-12 * max(abs(b - a), 1)
  for (r in seq_along(xc)) {{
    xv <- xc[r]
    yv <- if (xv >= a - tol && xv <= b + tol) linear_interp(c_d$grid, c_d$values, min(max(xv, a), b)) else NaN
    results[[sprintf("y.%d.0.%d", d - 1L, r - 1L)]] <- yv
  }}
}}"#,
        col_lists = col_lists.join(", "),
        sm = if smoothing_mode { "TRUE" } else { "FALSE" },
    ));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_xy_output(&mut s, &out.table, 25);
    }
    Ok(ctx.finish(s, ctx.tr("Spline / LOWESS", "Spline / LOWESS").to_string(), CH_CURVES, data))
}

/// Parses `"key = value"` parameter overrides for `plot_function`.
fn parse_kv(text: &str) -> Vec<(String, f64)> {
    text.lines()
        .filter_map(|line| {
            let (k, v) = line.split_once('=')?;
            let val = v.trim().parse::<f64>().ok()?;
            val.is_finite().then(|| (k.trim().to_ascii_lowercase(), val))
        })
        .collect()
}

/// Exports a `plot_function` results sheet to CSV (X grid) and base R using `Equation::to_r_function`.
pub fn export_plot_function(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (eq, eq_name) =
        variance_analysis::resolve_equation(ctx.input, "equation", "custom_equation")
            .map_err(|e| RExportError::Data(e.to_string()))?;
    let a = ctx.params.f64("x_start", -5.0);
    let b = ctx.params.f64("x_end", 5.0);
    let n = (ctx.params.f64("segments", 200.0).round() as usize).clamp(2, 10000);
    let kv = parse_kv(&ctx.s("values", ""));
    let pnames = eq.parameters();
    let base_p: Vec<f64> = pnames
        .iter()
        .map(|pn| {
            let low = pn.to_ascii_lowercase();
            kv.iter().find(|(k, _)| *k == low).map_or(1.0, |(_, v)| *v)
        })
        .collect();
    let fp = ctx.s("family_param", "").trim().to_ascii_lowercase();
    let fv: Vec<f64> = ctx
        .s("family_values", "")
        .split([',', ';'])
        .filter_map(|s| s.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .collect();
    let fp_idx = if !fp.is_empty() && !fv.is_empty() {
        pnames.iter().position(|pn| pn.to_ascii_lowercase() == fp)
    } else {
        None
    };
    let runs: Vec<Vec<f64>> = match fp_idx {
        Some(idx) => fv
            .iter()
            .map(|&v| {
                let mut p = base_p.clone();
                p[idx] = v;
                p
            })
            .collect(),
        None => vec![base_p],
    };
    let deriv = ctx.s("derivative", "none");
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["X".into()]);
    for i in 0..=n {
        csv.line(&[Field::Num(Some(a + (b - a) * (i as f64) / (n as f64)))]);
    }
    let data = csv.finish();
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        ("Grille des abscisses X évaluées.", "Grid of evaluated X abscissas."),
    );
    s.section("Évaluation de la fonction", "Evaluating the function");
    s.note(
        &format!("Équation « {eq_name} » traduite en R de base et évaluée sur la grille X."),
        &format!("Equation \"{eq_name}\" translated to base R and evaluated on the X grid."),
    );
    s.code(&eq.to_r_function("model_fn"));
    let run_vecs: Vec<String> = runs.iter().map(|r| rnum_vec(r)).collect();
    s.code(&format!(
        r#"xs <- data$X; runs <- list({runs}); deriv_mode <- {deriv}
deriv_num <- function(x, y) {{
  m <- length(x); out <- rep(NaN, m); if (m < 2L) return(out)
  out[1L] <- (y[2L] - y[1L]) / (x[2L] - x[1L])
  out[m] <- (y[m] - y[m - 1L]) / (x[m] - x[m - 1L])
  if (m > 2L) for (i in 2:(m - 1L)) out[i] <- (y[i + 1L] - y[i - 1L]) / (x[i + 1L] - x[i - 1L])
  out
}}
cols <- list()
for (pv in runs) {{
  ys <- model_fn(xs, pv); cols[[length(cols) + 1L]] <- ys
  if (deriv_mode == "d1") cols[[length(cols) + 1L]] <- deriv_num(xs, ys)
  else if (deriv_mode == "d2") cols[[length(cols) + 1L]] <- deriv_num(xs, deriv_num(xs, ys))
  else if (deriv_mode == "integral") {{
    acc <- 0; ig <- numeric(length(xs))
    for (i in seq_along(xs)) {{ if (i > 1L) acc <- acc + 0.5 * (xs[i] - xs[i - 1L]) * (ys[i] + ys[i - 1L]); ig[i] <- acc }}
    cols[[length(cols) + 1L]] <- ig
  }}
}}
results <- list(nsub = 1, ndatasets = length(cols))
for (r in seq_along(xs)) results[[sprintf("x.%d", r - 1L)]] <- xs[r]
for (d in seq_along(cols)) for (r in seq_along(xs)) results[[sprintf("y.%d.0.%d", d - 1L, r - 1L)]] <- cols[[d]][r]"#,
        runs = run_vecs.join(", "),
        deriv = rstr(&deriv),
    ));
    if let Some(out) = ctx.book.book.outputs.first() {
        check_xy_output(&mut s, &out.table, 25);
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Courbe d'une fonction", "Plot a function").to_string(),
        CH_CURVES,
        data,
    ))
}
