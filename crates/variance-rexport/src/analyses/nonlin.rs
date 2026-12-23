//! Nonlinear regression (curve fitting) and standard curve interpolation: translates any
//! library or custom equation (explicit, implicit, or ODE) into base R via
//! [`variance_expr::Equation::to_r_function`], fits via Levenberg-Marquardt, computes
//! asymptotic or profile-likelihood confidence intervals, and interpolates unknowns.

use super::{CH_CURVES, Ctx};
use crate::book::{cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rnum_vec, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_analysis::NonlinInfo;
use variance_core::results::{ResultValue, RowStyle};

/// Builds the CSV for nonlinear regression / interpolation: `Row, X` plus one or more Y
/// columns per data set (preserving unknown rows where `X` is missing for interpolation).
fn build_nonlin_csv(ctx: &Ctx<'_>, include_unknowns: bool) -> (String, Vec<(String, Vec<String>)>) {
    let t = ctx.table();
    let ds = &ctx.input.datasets;
    let raw_titles: Vec<String> = ds.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let titles = unique_names(&raw_titles);
    let summary = t.is_summary_format();
    let mut header = vec!["Row".to_string(), "X".to_string()];
    let mut counts = Vec::new();
    for (&d, title) in ds.iter().zip(&titles) {
        let reps = if summary { 1 } else { t.datasets[d].subcolumns.len().max(1) };
        if reps == 1 {
            header.push(title.clone());
        } else {
            header.extend((1..=reps).map(|k| format!("{title} [{k}]")));
        }
        counts.push(reps);
    }
    let header = unique_names(&header);
    let mut set_cols = Vec::new();
    let mut at = 2;
    for (title, n) in titles.iter().zip(counts) {
        set_cols.push((title.clone(), header[at..at + n].to_vec()));
        at += n;
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    for r in 0..t.n_rows {
        let xv = t.x_value(r);
        if xv.is_none() && !include_unknowns {
            continue;
        }
        let mut ys = Vec::new();
        for &d in ds {
            if summary {
                ys.push(t.row_summary(d, r).map(|s| s.mean).filter(|v| v.is_finite()));
            } else {
                let reps = t.datasets[d].subcolumns.len().max(1);
                ys.extend((0..reps).map(|k| t.value(d, k, r)));
            }
        }
        if ys.iter().all(Option::is_none) {
            continue;
        }
        let rlbl = t.row_label(r);
        let mut fields = vec![Field::Text(&rlbl), Field::Num(xv)];
        fields.extend(ys.into_iter().map(Field::Num));
        csv.line(&fields);
    }
    (csv.finish(), set_cols)
}

/// Emits the base-R Levenberg-Marquardt optimizer, profile-CI solver, and interpolation helper.
fn emit_lm_helpers(ctx: &Ctx<'_>, s: &mut Script, info: &NonlinInfo, with_interp: bool) {
    let weighting = ctx.s("weighting", "none");
    let powk = rnum(ctx.params.f64("weight_k", 1.0));
    s.section("Modèle et algorithme d'ajustement", "Model and fitting algorithm");
    s.note(
        &format!(
            "Équation « {} » traduite en R de base, puis ajustée par l'algorithme de \
             Levenberg-Marquardt (dérivées numériques centrées, pas h = 1e-6·max(|θ|, 1e-6)).",
            info.name
        ),
        &format!(
            "Equation \"{}\" translated to base R, then fitted with Levenberg-Marquardt \
             (central finite differences, step h = 1e-6·max(|θ|, 1e-6)).",
            info.name
        ),
    );
    s.code(&info.eq.to_r_function("model_fn"));
    s.blank();
    s.code(&format!(
        r"weighting <- {weighting}; weight_k <- {powk}; conf <- {conf}
weight_resid <- function(x, y, f) {{
  w <- switch(weighting,
    rel = 1 / abs(f),
    powk = 1 / abs(f)^(weight_k / 2),
    invx = 1 / sqrt(abs(x)),
    invx2 = 1 / abs(x),
    rep(1, length(f)))
  (y - f) * w
}}
lm_fit <- function(t0, lo, hi, resid_fn, free = rep(TRUE, length(t0)), maxit = 1000) {{
  th <- pmin(pmax(t0, lo), hi); idx_f <- which(free); nf <- length(idx_f)
  r <- resid_fn(th); if (!all(is.finite(r))) return(NULL)
  ss <- sum(r^2); lam <- 1e-3; small <- 0L
  jac_f <- function(t) {{
    J <- matrix(0, length(r), nf)
    for (j in seq_len(nf)) {{
      k <- idx_f[j]; h <- 1e-6 * max(abs(t[k]), 1e-6)
      tp <- t; tm <- t; tp[k] <- min(hi[k], t[k] + h); tm[k] <- max(lo[k], t[k] - h)
      J[, j] <- (resid_fn(tp) - resid_fn(tm)) / (tp[k] - tm[k])
    }}
    J
  }}
  J <- jac_f(th)
  for (it in seq_len(maxit)) {{
    A <- crossprod(J); g <- -crossprod(J, r); improved <- FALSE
    while (lam < 1e16) {{
      d <- diag(A); d[!(d > 0)] <- 1
      step <- tryCatch(solve(A + lam * diag(d, nf), g), error = function(e) NULL)
      if (is.null(step) || !all(is.finite(step))) {{ lam <- lam * 10; next }}
      cand <- th; cand[idx_f] <- pmin(pmax(th[idx_f] + as.vector(step), lo[idx_f]), hi[idx_f])
      rc <- resid_fn(cand)
      if (all(is.finite(rc))) {{
        sn <- sum(rc^2)
        if (sn <= ss) {{
          rel <- (ss - sn) / max(ss, 1e-300)
          ms <- max(abs(cand[idx_f] - th[idx_f]) / pmax(abs(th[idx_f]), 1e-10))
          th <- cand; r <- rc; ss <- sn; lam <- max(lam / 10, 1e-12); improved <- TRUE
          small <- if (rel < 1e-12 || ms < 1e-12 || ss < 1e-300) small + 1L else 0L
          break
        }}
      }}
      lam <- lam * 10
    }}
    if (!improved || small >= 2L) break
    J <- jac_f(th)
  }}
  list(th = th, ss = ss, r = r, J = jac_f(th))
}}",
        weighting = rstr(&weighting),
        conf = rnum(ctx.conf()),
    ));
    if ctx.s("ci_method", "profile") != "symmetric" {
        s.code(PROFILE_BOUND_R);
    }
    if with_interp {
        s.code(
            r"interp_solve <- function(fn, lo, hi) {
  span <- max(abs(hi - lo), 1e-12); a <- lo - 0.1 * span; b <- hi + 0.1 * span
  px <- a; pv <- fn(a)
  for (i in 1:400) {
    xx <- a + (b - a) * i / 400; vv <- fn(xx)
    if (is.finite(pv) && is.finite(vv) && pv * vv <= 0) {
      if (pv == 0) return(px)
      if (vv == 0) return(xx)
      return(uniroot(fn, c(px, xx), tol = 1e-14)$root)
    }
    px <- xx; pv <- vv
  }
  NA_real_
}",
        );
    }
}

/// Profile-likelihood bound: steps outward from the best fit, then bisection. The sum of squares
/// can have several valleys: where a bound is about to be placed, the others are looked for, as in
/// Variance.
const PROFILE_BOUND_R: &str = r"profile_bound <- function(i, dir, th, se, lo_b, hi_b, resid_g, target, fq, curves, near) {
  others <- seq_along(th) != i
  step0 <- if (is.finite(se[i]) && se[i] > 0) se[i] else 0.1 * max(abs(th[i]), 1)
  reach <- 100 * sqrt(fq) * se[i]; if (!is.finite(reach) || reach <= 0) reach <- Inf
  # A refit does not count when another parameter is so large that adding v to it loses its digits.
  lost <- function(v, t) {
    size <- max(abs(v), step0); huge <- others & abs(t) > 1e13 * size
    if (!any(huge)) return(FALSE)
    here <- resid_g(t); moved <- resid_g(replace(t, i, v + 1e-3 * size))
    if (!isTRUE(all(abs(here - moved) <= 1e-12 * pmax(abs(here), 1)))) return(FALSE)
    ss <- sum(resid_g(ifelse(huge, t * 1e-6, t))^2)
    !is.finite(ss) || ss >= target
  }
  below <- function(f) !is.null(f) && f$ss < target
  refit <- function(v, start, free = others, maxit = 1000) {
    start[i] <- v; f <- lm_fit(start, lo_b, hi_b, resid_g, free, maxit)
    if (below(f) && lost(v, f$th)) NULL else f
  }
  # Another valley below the target at v: each other parameter of the same data sets is scanned,
  # and the lowest points of the scan start a full refit.
  other_valley <- function(v, inside) {
    for (j in near) {
      scan <- lapply(c(-10, -3, -1, -0.3, -0.1, -0.03, -0.01, 0.01, 0.03, 0.1, 0.3, 1, 3, 10),
                     function(k) refit(v, replace(th, j, th[j] * k), replace(others, j, FALSE), 100))
      ss <- vapply(scan, function(f) if (is.null(f)) Inf else f$ss, 0)
      low <- is.finite(ss) & ss <= c(Inf, ss[-length(ss)]) & ss <= c(ss[-1], Inf)
      near_inside <- lapply(c(10, 0.1, -0.1, -1, -10), function(k) replace(inside, j, inside[j] * k))
      for (s in c(lapply(scan[low], function(f) f$th), near_inside)) {
        f <- refit(v, s, maxit = 100); if (below(f)) return(f)
      }
    }
    NULL
  }
  # The refit at v reached by small steps, to stay in a narrow valley.
  follow <- function(from, v, inside) {
    for (k in 1:16) {
      f <- refit(from + (v - from) * k / 16, inside); if (!below(f)) return(NULL)
      inside <- f$th
    }
    f
  }
  # After a change of valley, a crossing found where the curve amplifies the rounding of a parameter
  # 1e7 times is arbitrary.
  ill_conditioned <- function(t) {
    amplified <- function(f, g) isTRUE(any(abs(g - f) > 1e7 * 1e-9 * max(abs(f))))
    any(vapply(which(others), function(j) any(mapply(amplified, curves(t), curves(replace(t, j, t[j] * (1 + 1e-9))))), NA))
  }
  inside <- th; prev <- th[i]; step <- step0; growth <- 1.6; wary <- FALSE
  for (it in 1:40) {
    last <- step >= reach; cand <- th[i] + dir * min(step, reach)
    if (cand < lo_b[i] || cand > hi_b[i]) break
    f <- refit(cand, inside)
    if (wary && !below(f)) { f <- follow(prev, cand, inside); if (is.null(f)) f <- other_valley(cand, inside) }
    if (below(f)) {
      if (last) break
      inside <- f$th; prev <- cand; step <- step * growth; growth <- min(2 * growth - 1, 1.6); next
    }
    a <- prev; b <- cand
    for (k in 1:40) {
      m <- (a + b) / 2; f <- refit(m, inside)
      if (below(f)) { a <- m; inside <- f$th } else b <- m
      if (abs(b - a) <= 1e-7 * max(abs(m), 1e-12)) break
    }
    f <- refit(b, inside)
    if (!below(f)) {
      lower <- other_valley(b, inside)
      if (is.null(lower)) { if (is.null(f) || (wary && ill_conditioned(inside))) break; return((a + b) / 2) }
      f <- lower
    }
    if (abs(b - th[i]) >= reach) break
    inside <- f$th; prev <- b; step <- 1.05 * abs(b - th[i]); growth <- 1.1; wary <- TRUE
  }
  dir * Inf
}";

/// Emits the R code that computes confidence intervals (symmetric or profile likelihood),
/// goodness of fit, and optional unknown interpolation for the current fitted group.
fn emit_group_postfit(s: &mut Script, np: usize, symmetric: bool, with_interp: bool, ng: usize) {
    s.code(&format!(
        r#"if (converged) {{
  se <- sqrt(diag(Ai) * ss / dof); ci <- matrix(NA_real_, nf, 2L)
  if ({symmetric}) {{
    tq <- qt(0.5 + conf / 2, dof); ci <- cbind(th - tq * se, th + tq * se)
  }} else {{
    fq <- qf(conf, 1, dof); target <- ss * (1 + fq / dof)
    curves <- function(t) lapply(seq_along(g_sets), function(si) model_fn(g_sets[[si]]$x, local_p(t, si)))
    for (i in seq_len(nf)) {{
      near <- setdiff(sort(unique(as.vector(idx_mat[rowSums(idx_mat == i, na.rm = TRUE) > 0, ]))), i)
      for (dir in c(-1, 1))
        ci[i, (dir + 3L) / 2L] <- profile_bound(i, dir, th, se, lo_b, hi_b, resid_g, target, fq, curves, near)
    }}
  }}
  kk <- nf + 1; aicc <- n_tot * log(ss / n_tot) + 2 * kk + 2 * kk * (kk + 1) / (n_tot - kk - 1)
  for (si in seq_along(g_names)) {{
    nm <- g_names[si]; put <- function(k, v) results[[paste0(k, ".", nm)]] <<- v
    for (q in seq_len({np}L)) {{
      fi <- idx_mat[si, q]; if (is.na(fi)) next
      put(paste0("b_", pn[q]), th[fi]); put(paste0("se_", pn[q]), se[fi])
      put(paste0("ci_lo_", pn[q]), ci[fi, 1L]); put(paste0("ci_hi_", pn[q]), ci[fi, 2L])
    }}
    st <- g_sets[[si]]; e <- st$y - model_fn(st$x, local_p(th, si))
    put("df", dof); put("ss", ss); put("syx", sqrt(ss / dof)); put("aicc", aicc)
    put("r2", 1 - sum(e^2) / sum((st$y - mean(st$y))^2))
  }}
}}"#,
        symmetric = if symmetric { "TRUE" } else { "FALSE" },
    ));
    if with_interp && ng == 1 {
        s.code(
            r#"if (converged) {
  ycs <- g_cols[[1]]; nm <- g_names[1]; st <- g_sets[[1]]
  lo_x <- min(st$x); hi_x <- max(st$x); V_p <- Ai * ss / dof; tq <- qt(0.5 + conf / 2, max(dof, 1))
  curve_g <- function(xx) {
    f0 <- model_fn(xx, local_p(th, 1L))
    gg <- vapply(seq_len(nf), function(j) {
      h <- 1e-6 * max(abs(th[j]), 1e-6); tp <- th; tm <- th; tp[j] <- tp[j] + h; tm[j] <- tm[j] - h
      (model_fn(xx, local_p(tp, 1L)) - model_fn(xx, local_p(tm, 1L))) / (2 * h)
    }, 0)
    list(f = f0, half = tq * sqrt(max(0, as.numeric(t(gg) %*% V_p %*% gg))))
  }
  for (i in seq_len(nrow(data))) {
    if (!is.na(data$X[i])) next
    vv <- vapply(ycs, function(cn) data[[cn]][i], 0); vv <- vv[!is.na(vv)]
    if (!length(vv)) next
    uy <- vv[1] + mean(vv - vv[1]); rl <- data$Row[i]
    x0 <- interp_solve(function(xx) model_fn(xx, local_p(th, 1L)) - uy, lo_x, hi_x)
    results[[paste0("iy.", nm, ".", rl)]] <- uy; results[[paste0("ix.", nm, ".", rl)]] <- x0
    if (is.na(x0)) {
      results[[paste0("ix_lo.", nm, ".", rl)]] <- NaN; results[[paste0("ix_hi.", nm, ".", rl)]] <- NaN
    } else {
      a <- interp_solve(function(xx) { cg <- curve_g(xx); cg$f + cg$half - uy }, lo_x, hi_x)
      b <- interp_solve(function(xx) { cg <- curve_g(xx); cg$f - cg$half - uy }, lo_x, hi_x)
      if (is.na(a) || is.na(b)) {
        results[[paste0("ix_lo.", nm, ".", rl)]] <- -Inf; results[[paste0("ix_hi.", nm, ".", rl)]] <- Inf
      } else {
        results[[paste0("ix_lo.", nm, ".", rl)]] <- min(a, b, x0)
        results[[paste0("ix_hi.", nm, ".", rl)]] <- max(a, b, x0)
      }
    }
  }
}"#,
        );
    }
}

/// Emits R code fitting one group of data sets and extracting SEs, CIs, GOF, and interpolation.
fn emit_group_fit(
    ctx: &Ctx<'_>,
    s: &mut Script,
    info: &NonlinInfo,
    g_idx: usize,
    set_cols: &[(String, Vec<String>)],
    with_interp: bool,
) {
    let grp = &info.groups[g_idx];
    let np = info.param_names.len();
    let ng = grp.sets.len();
    let symmetric = ctx.s("ci_method", "profile") == "symmetric";
    let means = ctx.s("replicates", "each") == "mean";
    let rmin = variance_core::table::parse_number(ctx.params.str("range_min", ""))
        .unwrap_or(f64::NEG_INFINITY);
    let rmax = variance_core::table::parse_number(ctx.params.str("range_max", ""))
        .unwrap_or(f64::INFINITY);
    let tab_cols = ctx.book.columns("Main results");

    let mut map_entries = Vec::new();
    let mut fix_entries = Vec::new();
    for si in 0..ng {
        for q in 0..np {
            match grp.mapping[si][q] {
                Ok(fi) => {
                    map_entries.push(format!("{}L", fi + 1));
                    fix_entries.push("NA_real_".to_string());
                }
                Err(v) => {
                    map_entries.push("NA_integer_".to_string());
                    fix_entries.push(rnum(v));
                }
            }
        }
    }
    let col_lists: Vec<String> = grp
        .sets
        .iter()
        .map(|&si| {
            let ds_pos =
                ctx.input.datasets.iter().position(|&d| d == info.sets[si].dataset).unwrap_or(si);
            rstr_vec(&set_cols[ds_pos].1)
        })
        .collect();
    let set_names: Vec<String> = grp
        .sets
        .iter()
        .map(|&si| tab_cols.get(si).cloned().unwrap_or_else(|| info.sets[si].name.clone()))
        .collect();
    let lo_v: Vec<f64> = grp.bounds.iter().map(|b| b.0).collect();
    let hi_v: Vec<f64> = grp.bounds.iter().map(|b| b.1).collect();

    s.code(&format!(
        r#"g_cols <- list({col_lists}); g_names <- {g_names}
idx_mat <- matrix(c({map_entries}), nrow = {ng}L, ncol = {np}L, byrow = TRUE)
fix_mat <- matrix(c({fix_entries}), nrow = {ng}L, ncol = {np}L, byrow = TRUE)
th0 <- {th0}; lo_b <- {lo_b}; hi_b <- {hi_b}; pn <- {pn}
g_sets <- lapply(seq_along(g_cols), function(si) {{
  ycs <- g_cols[[si]]; xx <- numeric(0); yy <- numeric(0)
  for (i in seq_len(nrow(data))) {{
    xv <- data$X[i]; if (is.na(xv) || xv < {rmin} || xv > {rmax}) next
    vv <- vapply(ycs, function(cn) data[[cn]][i], 0); vv <- vv[!is.na(vv)]
    if (!length(vv)) next
    if ({means}) {{ xx <- c(xx, xv); yy <- c(yy, mean(vv)) }}
    else {{ xx <- c(xx, rep(xv, length(vv))); yy <- c(yy, vv) }}
  }}
  list(x = xx, y = yy)
}})
for (si in seq_along(g_names)) {{
  results[[paste0("n_x.", g_names[si])]] <- length(unique(g_sets[[si]]$x))
  results[[paste0("n_y.", g_names[si])]] <- length(g_sets[[si]]$y)
}}
local_p <- function(th, si) vapply(seq_len({np}L), function(q) if (is.na(idx_mat[si, q])) fix_mat[si, q] else th[idx_mat[si, q]], 0)
resid_g <- function(th) unlist(lapply(seq_along(g_sets), function(si) {{
  st <- g_sets[[si]]; weight_resid(st$x, st$y, model_fn(st$x, local_p(th, si)))
}}))
n_tot <- sum(vapply(g_sets, function(st) length(st$y), 0L)); nf <- length(th0)
fit_g <- if (n_tot > nf) lm_fit(th0, lo_b, hi_b, resid_g) else NULL
converged <- !is.null(fit_g) && qr(fit_g$J)$rank == nf
if (converged) {{
  th <- fit_g$th; ss <- fit_g$ss; dof <- n_tot - nf
  qj <- qr(fit_g$J); Ai <- matrix(0, nf, nf); Ai[qj$pivot, qj$pivot] <- chol2inv(qr.R(qj))
  dep <- 1 - 1 / (colSums(fit_g$J^2) * diag(Ai))
  yall <- unlist(lapply(g_sets, function(st) st$y))
  if (any(dep > 0.9999) || ss <= 1e-20 * sum((yall - mean(yall))^2)) converged <- FALSE
}}
for (nm in g_names) results[[paste0("converged.", nm)]] <- as.numeric(converged)"#,
        col_lists = col_lists.join(", "),
        g_names = rstr_vec(&set_names),
        map_entries = map_entries.join(", "),
        fix_entries = fix_entries.join(", "),
        th0 = rnum_vec(&grp.initial),
        lo_b = rnum_vec(&lo_v),
        hi_b = rnum_vec(&hi_v),
        pn = rstr_vec(&info.param_names),
        rmin = rnum(rmin),
        rmax = rnum(rmax),
        means = if means { "TRUE" } else { "FALSE" },
    ));
    emit_group_postfit(s, np, symmetric, with_interp, ng);
}

/// Absolute tolerance of a value that the fit knows to a fraction of its standard error `se`, at
/// least `least`: the fit stops near the minimum, not on it, so a value close to zero has few
/// correct digits.
fn fit_tolerance(se: Option<f64>, least: f64) -> f64 {
    se.filter(|v| v.is_finite()).map_or(least, |v| least.max(1e-5 * v.abs()))
}

/// Half-width of an interval, when both limits are finite.
fn half_width(lo: Option<f64>, hi: Option<f64>) -> Option<f64> {
    Some(0.5 * (hi? - lo?)).filter(|v| v.is_finite())
}

/// Checks fitted nonlinear parameters, SEs, CIs, GOF, and optional interpolated unknowns.
fn check_nonlin(ctx: &Ctx<'_>, s: &mut Script, info: &NonlinInfo) {
    let tab = ctx.book.rows("Main results");
    let cols = ctx.book.columns("Main results");
    let best = ctx.book.section("Main results", "Fitted parameters");
    let se_sec = ctx.book.section("Main results", "Std. Error");
    let ci_sec = ctx.book.section_prefix("Main results", &ctx.ci_label());
    let gof = ctx.book.section("Main results", "Goodness of Fit");
    let pts = ctx.book.section("Main results", "Number of points");
    let status = find(tab, "Status");
    let tol = 1e-4;
    // The script interpolates only on the fits that Variance reports as "Converged".
    let mut converged_sets: Vec<&str> = Vec::new();
    for (j, set) in cols.iter().enumerate() {
        let key = |q: &str| format!("results[[{}]]", rstr(&format!("{q}.{set}")));
        let converged = matches!(
            status.and_then(|r| r.cells.get(j)),
            Some(ResultValue::Text(t)) if t == "Converged"
        );
        s.check(format!("{set}: X values"), key("n_x"), cell(find(pts, "X values"), j));
        s.check(format!("{set}: Y values"), key("n_y"), cell(find(pts, "Y values analyzed"), j));
        if !converged {
            continue;
        }
        converged_sets.push(set.as_str());
        for n in &info.param_names {
            if !matches!(find(best, n).and_then(|r| r.cells.get(j)), Some(ResultValue::Number(_))) {
                continue;
            }
            let se = cell(find(se_sec, n), j).value();
            s.check_tol(
                format!("{set}: {n}"),
                key(&format!("b_{n}")),
                cell(find(best, n), j),
                tol,
                fit_tolerance(se, 1e-8),
            );
            s.check_tol(
                format!("{set}: SE({n})"),
                key(&format!("se_{n}")),
                cell(find(se_sec, n), j),
                1e-3,
                1e-8,
            );
            let (lo, hi) = interval(find(ci_sec, n), j);
            if lo.value().is_some_and(f64::is_finite) {
                s.check_tol(
                    format!("{set}: CI({n}) lower"),
                    key(&format!("ci_lo_{n}")),
                    lo,
                    1e-3,
                    fit_tolerance(se, 1e-6),
                );
            }
            if hi.value().is_some_and(f64::is_finite) {
                s.check_tol(
                    format!("{set}: CI({n}) upper"),
                    key(&format!("ci_hi_{n}")),
                    hi,
                    1e-3,
                    fit_tolerance(se, 1e-6),
                );
            }
        }
        s.check(format!("{set}: df"), key("df"), cell(find(gof, "Degrees of Freedom"), j));
        s.check_tol(format!("{set}: R²"), key("r2"), cell(find(gof, "R squared"), j), tol, 1e-6);
        s.check_tol(
            format!("{set}: SS"),
            key("ss"),
            cell(find(gof, "Sum of Squares"), j),
            tol,
            1e-10,
        );
        s.check_tol(format!("{set}: Sy.x"), key("syx"), cell(find(gof, "Sy.x"), j), tol, 1e-8);
        s.check_tol(format!("{set}: AICc"), key("aicc"), cell(find(gof, "AICc"), j), tol, 1e-6);
    }
    let itab = ctx.book.rows("Interpolated X values");
    let mut cur_set = String::new();
    for r in itab {
        if r.style == RowStyle::Header {
            cur_set = r.label.clone();
            continue;
        }
        if !converged_sets.contains(&cur_set.as_str()) {
            continue;
        }
        let k = |q: &str| format!("results[[{}]]", rstr(&format!("{q}.{cur_set}.{}", r.label)));
        s.check(format!("{cur_set} ({}): Y", r.label), k("iy"), cell(Some(r), 0));
        let (lo, hi) = interval(Some(r), 2);
        let half = half_width(lo.value(), hi.value());
        s.check_tol(
            format!("{cur_set} ({}): interpolated X", r.label),
            k("ix"),
            cell(Some(r), 1),
            1e-3,
            fit_tolerance(half, 1e-6),
        );
        let near = fit_tolerance(half, 1e-5);
        s.check_tol(format!("{cur_set} ({}): CI X lower", r.label), k("ix_lo"), lo, 1e-2, near);
        s.check_tol(format!("{cur_set} ({}): CI X upper", r.label), k("ix_hi"), hi, 1e-2, near);
    }
}

/// Exports a nonlinear regression or standard-curve interpolation sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>, is_interp: bool) -> Result<Export, RExportError> {
    let info =
        variance_analysis::nonlin_info(ctx.input).map_err(|e| RExportError::Data(e.to_string()))?;
    let with_interp = is_interp || ctx.params.bool("interpolate", is_interp);
    let (data, set_cols) = build_nonlin_csv(ctx, with_interp);
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Colonne Row (nom de ligne), X et valeurs Y de chaque série (X vide = inconnu à interpoler).",
            "Column Row (row label), X and Y values of each data set (empty X = unknown to interpolate).",
        ),
    );
    emit_lm_helpers(ctx, &mut s, &info, with_interp);
    s.section("Ajustement des séries", "Fitting the data sets");
    s.code("results <- list()");
    for g_idx in 0..info.groups.len() {
        emit_group_fit(ctx, &mut s, &info, g_idx, &set_cols, with_interp);
    }
    check_nonlin(ctx, &mut s, &info);
    let title = if is_interp {
        ctx.tr("Interpolation sur une courbe étalon", "Standard curve interpolation")
    } else {
        ctx.tr("Régression non linéaire", "Nonlinear regression")
    };
    Ok(ctx.finish(s, title.to_string(), CH_CURVES, data))
}
