# Reference results of the Variance validation bench.
#
#   Rscript --vanilla validation/r/reference.R <cases.jsonl> <results.jsonl> [--jobs=N]
#
# R is used here as an independent external program: this script reads the cases written by
# `variance-validate`, computes each analysis with R's own functions (t.test, wilcox.test,
# TukeyHSD, car::Anova, survival::survdiff, fisher.test, lme4…) under the options that
# match the methods documented in Variance's guide (docs/guide), and writes R's results
# under the same keys as Variance's extractor. When Variance documents a method that R
# does not provide (a Hodges-Lehmann interval from order statistics, the Gehan-Breslow
# weights, the two-stage FDR of Benjamini, Krieger and Yekutieli…), the documented formula
# is computed here with R's primitives and distribution functions.
#
# Output: one JSON object per case, {"id", "status": "ok" | "error" | "unsupported",
# "message", "values": {key: number | "NaN" | "Inf" | "-Inf" | "NA"}}.

local({
  lib <- Sys.getenv("R_LIBS_USER")
  if (nzchar(lib) && dir.exists(lib)) .libPaths(c(lib, .libPaths()))
})

PACKAGES <- c("jsonlite", "car", "lme4", "mvtnorm", "e1071", "DescTools", "survival", "MASS", "nortest",
              "minpack.lm", "irr", "mcr", "emmeans", "pROC", "psych")

load_packages <- function() {
  # Windows R falls back to ASCII when a shell supplies the Unix locale name C.UTF-8.
  # Use the system language with the UTF-8 code page when reading/writing JSONL.
  if (.Platform$OS.type == "windows" && !l10n_info()[["UTF-8"]]) {
    Sys.setlocale("LC_CTYPE", ".UTF-8")
  }
  for (p in PACKAGES) suppressPackageStartupMessages(requireNamespace(p, quietly = TRUE))
  invisible(TRUE)
}

`%||%` <- function(a, b) if (is.null(a) || length(a) == 0) b else a

# ------------------------------------------------------------------------------- output

num_json <- function(x) {
  x <- suppressWarnings(as.numeric(x))
  if (length(x) == 0) return('"NA"')
  x <- x[1]
  if (is.nan(x)) return('"NaN"')
  if (is.na(x)) return('"NA"')
  if (is.infinite(x)) return(if (x > 0) '"Inf"' else '"-Inf"')
  sprintf("%.17g", x)
}

str_json <- function(s) as.character(jsonlite::toJSON(as.character(s), auto_unbox = TRUE))

out_line <- function(id, status, values = list(), message = "") {
  keys <- names(values)
  body <- if (length(keys)) {
    paste(vapply(seq_along(keys), function(i) paste0(str_json(keys[i]), ":", num_json(values[[i]])), ""), collapse = ",")
  } else ""
  paste0('{"id":', str_json(id), ',"status":"', status, '"',
         if (nzchar(message)) paste0(',"message":', str_json(substr(message, 1, 300))) else "",
         ',"values":{', body, '}}')
}

unsupported <- function(msg) {
  stop(structure(class = c("unsupported", "error", "condition"), list(message = msg, call = NULL)))
}

# ------------------------------------------------------------------------------- helpers

conf_of <- function(p) {
  c <- as.numeric(p$confidence %||% 95)
  if (c > 1) c / 100 else c
}

alt_of <- function(t) switch(t %||% "two", two = "two.sided", greater = "greater", less = "less", "two.sided")

titles_of <- function(titles, k) {
  t <- unlist(titles)
  if (length(t) < k) t <- c(t, LETTERS[(length(t) + 1):k])
  t[seq_len(k)]
}

col_values <- function(col) {
  x <- suppressWarnings(as.numeric(unlist(lapply(col, function(v) if (is.null(v)) NA else v))))
  x
}

# Columns of a column table as numeric vectors (NA = missing), padded to the same length.
columns_of <- function(case) {
  cols <- lapply(case$table$columns, col_values)
  n <- max(vapply(cols, length, 0L), 0L)
  lapply(cols, function(x) c(x, rep(NA_real_, n - length(x))))
}

ci_t <- function(x, conf) {
  n <- length(x)
  if (n < 2) return(c(NaN, NaN))
  h <- qt(0.5 + conf / 2, n - 1) * sd(x) / sqrt(n)
  c(mean(x) - h, mean(x) + h)
}

# Nonparametric CI of the median from order statistics (binomial), as documented.
ci_median <- function(s, conf) {
  n <- length(s)
  if (n < 2) return(c(NaN, NaN, NaN))
  alpha <- 1 - conf
  l <- 0
  for (cand in seq_len(n %/% 2)) {
    if (pbinom(cand - 1, n, 0.5) <= alpha / 2) l <- cand else break
  }
  if (l == 0) return(c(s[1], s[n], 1 - 2 * 0.5^n))
  c(s[l], s[n - l + 1], 1 - 2 * pbinom(l - 1, n, 0.5))
}

tie_term <- function(x) {
  t <- table(x)
  sum(as.numeric(t)^3 - as.numeric(t))
}

# Adjusted P values (Variance's methods).
holm_sidak <- function(p) {
  m <- length(p); o <- order(p); out <- numeric(m); running <- 0
  for (r in seq_len(m)) {
    i <- o[r]; a <- 1 - (1 - p[i])^(m - r + 1)
    running <- max(running, a); out[i] <- running
  }
  out
}

bky_q <- function(p) {
  m <- length(p)
  if (m == 0) return(numeric(0))
  o <- order(p); s <- p[o]
  smin <- rev(cummin(rev(s / seq_len(m))))
  # Thresholds compared as products (the candidates below are these very products), so that
  # a threshold reached exactly is not lost to the rounding of a division.
  count_at <- function(t) {
    r1 <- sum(smin * m <= t)
    if (r1 == 0 || r1 == m) return(r1)
    sum(smin * (m - r1) <= t)
  }
  # q value of rank k: smallest Q = t / (1 − t) such that the procedure at level Q
  # declares at least k discoveries; t = Q / (1 + Q) ≤ 1/2. The candidates for t are the
  # thresholds where a count changes.
  cands <- sort(unique(c(smin * m, as.vector(outer(smin, m - seq_len(m - 1))))))
  cands <- cands[cands <= 0.5 + 1e-15]
  counts <- vapply(cands, count_at, 0)
  q <- numeric(m)
  for (k in seq_len(m)) {
    ok <- which(counts >= k)
    q[k] <- if (length(ok)) { t <- cands[ok[1]]; min(1, t / (1 - t)) } else 1
  }
  out <- numeric(m); out[o] <- q
  out
}

adjust_p <- function(p, method) {
  ok <- is.finite(p)
  out <- rep(NaN, length(p))
  if (!any(ok)) return(out)
  out[ok] <- adjust_finite(p[ok], method)
  out
}

adjust_finite <- function(p, method) {
  switch(method,
    none = p,
    bonferroni = pmin(1, p * length(p)),
    sidak = 1 - (1 - p)^length(p),
    holm_sidak = holm_sidak(p),
    hochberg = p.adjust(p, "hochberg"),
    fdr_bh = p.adjust(p, "BH"),
    fdr_by = p.adjust(p, "BY"),
    fdr_bky = bky_q(p),
    stop("unknown adjustment ", method))
}

# ------------------------------------------------------------------------------- Wilcoxon

# Signed rank test of x − mu as documented by Variance (Wilcoxon's or Pratt's handling of
# zeros, exact distribution without ties or zeros for at most 50 differences, normal
# approximation with tie correction and without continuity correction otherwise), with the
# Hodges-Lehmann estimate and interval computed on all differences.
signed_rank <- function(x, mu, pratt, alt, conf) {
  d <- x - mu
  used <- if (pratt) d else d[d != 0]
  if (length(used) == 0) stop("no non-zero differences")
  r <- rank(abs(used))
  w_pos <- sum(r[used > 0]); w_neg <- sum(r[used < 0])
  nonzero <- sum(used != 0)
  ties <- anyDuplicated(abs(used)) > 0
  exact <- !ties && nonzero == length(used) && nonzero <= 50
  if (exact || !pratt) {
    # Wilcoxon's method discards the zero differences before ranking; R 4.6's exact branch
    # ranks them (as Pratt does) and uses a conditional distribution, so they are removed
    # here first.
    xx <- if (pratt) x - mu else used
    pr <- wilcox.test(xx, mu = 0, alternative = alt, exact = exact, correct = FALSE)$p.value
    if (!exact) {
      n <- length(used)
      if (n * (n + 1) * (2 * n + 1) / 24 - tie_term(abs(used)) / 48 <= 0) stop("all differences are zero")
    }
  } else {
    n <- length(used); n0 <- n - nonzero
    mean_w <- (n * (n + 1) - n0 * (n0 + 1)) / 4
    var_w <- (n * (n + 1) * (2 * n + 1) - n0 * (n0 + 1) * (2 * n0 + 1)) / 24 - tie_term(abs(used)) / 48
    if (var_w <= 0) stop("all differences are zero")
    z <- (w_pos - mean_w) / sqrt(var_w)
    pr <- switch(alt, two.sided = min(1, 2 * pnorm(-abs(z))), greater = pnorm(z, lower.tail = FALSE), less = pnorm(z))
  }
  n <- length(d)
  hl <- c(NaN, NaN, NaN)
  if (n <= 3000) {
    w <- outer(d, d, "+") / 2
    w <- sort(w[upper.tri(w, diag = TRUE)])
    m <- length(w)
    z <- qnorm(0.5 + conf / 2)
    k <- floor(n * (n + 1) / 4 - z * sqrt(n * (n + 1) * (2 * n + 1) / 24))
    k <- min(max(k, 0), m - 1)
    hl <- c(median(w), w[k + 1], w[m - k]) + mu
  }
  list(p = pr, exact = as.numeric(exact), w_pos = w_pos, w_neg = w_neg, w = w_pos - w_neg,
       median = median(d), hl = hl[1], hl_lo = hl[2], hl_hi = hl[3])
}

# ------------------------------------------------------------------------------- descriptive

ref_descriptive <- function(case) {
  p <- case$params; conf <- conf_of(p)
  cols <- columns_of(case); k <- length(cols)
  tt <- titles_of(case$table$titles, k)
  v <- list()
  for (j in seq_len(k)) {
    x <- cols[[j]]; x <- x[!is.na(x)]
    if (length(x) == 0) next
    nm <- tt[j]; n <- length(x); s <- sort(x)
    put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
    q <- function(pr) unname(quantile(s, pr, type = 6))
    put("n", n); put("min", s[1]); put("max", s[n]); put("range", s[n] - s[1])
    put("q1", q(0.25)); put("median", median(s)); put("q3", q(0.75))
    if (isTRUE(p$percentiles)) { put("p10", q(0.10)); put("p90", q(0.90)) }
    # Moments of the values minus a central value (exact for values near it): deviations
    # from the mean rounded to a double carry its error (values near 1e9 differing by units).
    sc <- s - s[ceiling(n / 2)]
    m <- mean(s); sdv <- if (n >= 2) sd(sc) else NaN
    put("mean", m); put("sd", sdv); put("sem", sdv / sqrt(n))
    cim <- ci_t(s, conf); put("ci_mean_lo", cim[1]); put("ci_mean_hi", cim[2])
    cmed <- ci_median(s, conf)
    put("ci_median_lo", cmed[1]); put("ci_median_hi", cmed[2]); put("ci_median_level", 100 * cmed[3])
    put("cv_pct", 100 * sdv / m)
    put("skew", if (n >= 3 && is.finite(sdv) && sdv > 0) e1071::skewness(sc, type = 2) else NaN)
    put("kurt", if (n >= 4 && is.finite(sdv) && sdv > 0) e1071::kurtosis(sc, type = 2) else NaN)
    if (s[1] > 0) {
      l <- log(s)
      put("geomean", exp(mean(l))); put("geosd_factor", exp(if (n >= 2) sd(l) else NaN))
      cg <- ci_t(l, conf); put("ci_geo_lo", exp(cg[1])); put("ci_geo_hi", exp(cg[2]))
      r <- 1 / s; put("harmmean", 1 / mean(r))
      ch <- ci_t(r, conf)
      if (is.finite(ch[1]) && ch[1] > 0) { put("ci_harm_lo", 1 / ch[2]); put("ci_harm_hi", 1 / ch[1]) }
      else { put("ci_harm_lo", NaN); put("ci_harm_hi", NaN) }
    } else {
      for (kk in c("geomean", "geosd_factor", "ci_geo_lo", "ci_geo_hi", "harmmean", "ci_harm_lo", "ci_harm_hi")) put(kk, NaN)
    }
    sq <- s^2; put("quadmean", sqrt(mean(sq)))
    cq <- ci_t(sq, conf); put("ci_quad_lo", sqrt(max(0, cq[1]))); put("ci_quad_hi", sqrt(cq[2]))
    put("mad", mad(s, constant = 1)); put("sum", sum(s))
  }
  v
}

# ------------------------------------------------------------------------------- t tests

# Base-10 logarithms of x / s (positive values). For ratios between 1/2 and 2, from the exact
# difference x - s with log1p (the identity log10(x / s) = log1p((x - s) / s) / log(10)):
# the logarithms of values sharing many leading digits keep the digits of their ratios,
# which log10(x) - log10(s) loses. The statistics of log-transformed data used here do not
# depend on the common value s.
log10_rel <- function(x, s) {
  r <- x / s
  ifelse(r >= 0.5 & r <= 2, log1p((x - s) / s) / log(10), log10(x) - log10(s))
}

effect_rows <- function(v, d, n_eff, df, se2_extra, conf) {
  if (!is.finite(d) || df < 2) return(v)
  g <- d * (1 - 3 / (4 * df - 1))
  se <- sqrt(n_eff + g^2 * se2_extra)
  z <- qnorm(0.5 + conf / 2)
  v$cohen_d <- d; v$hedges_g <- g; v$g_ci_lo <- g - z * se; v$g_ci_hi <- g + z * se
  v
}

tost_rows <- function(v, margin, alpha, tfun, se, df) {
  if (!(margin > 0 && is.finite(se) && se > 0 && df > 0)) return(v)
  p_low <- tfun(mu = -margin, alternative = "greater")$p.value
  p_high <- tfun(mu = margin, alternative = "less")$p.value
  ci <- tfun(conf.level = 1 - 2 * alpha)$conf.int
  v$tost_p_low <- p_low; v$tost_p_high <- p_high; v$tost_p <- max(p_low, p_high)
  v$tost_ci_lo <- ci[1]; v$tost_ci_hi <- ci[2]
  v
}

ref_ttest <- function(case) {
  p <- case$params; conf <- conf_of(p); alt <- alt_of(p$tail); alpha <- as.numeric(p$alpha %||% 0.05)
  cols <- columns_of(case)
  a0 <- cols[[1]]; b0 <- cols[[2]]
  if (!any(!is.na(a0)) || !any(!is.na(b0))) stop("needs two data sets with values")
  paired <- identical(p$design, "paired"); dist <- p$distribution %||% "normal"
  v <- list(n_a = sum(!is.na(a0)), n_b = sum(!is.na(b0)))
  if (paired) { keep <- !is.na(a0) & !is.na(b0); a <- a0[keep]; b <- b0[keep] } else { a <- a0[!is.na(a0)]; b <- b0[!is.na(b0)] }
  margin <- as.numeric(p$equivalence %||% 0)
  if (dist == "nonparametric") {
    if (paired) {
      if (length(a) == 0) stop("no complete pairs")
      d <- b - a
      sr <- signed_rank(d, 0, isTRUE(p$pratt), alt, conf)
      v$p <- sr$p; v$exact <- sr$exact; v$w_pos <- sr$w_pos; v$w_neg <- sr$w_neg; v$w <- sr$w
      v$n_pairs <- length(d); v$median <- sr$median; v$hl <- sr$hl; v$hl_ci_lo <- sr$hl_lo; v$hl_ci_hi <- sr$hl_hi
    } else if (identical(p$nonparam, "ks")) {
      nA <- length(a); nB <- length(b)
      d <- unname(suppressWarnings(ks.test(a, b, exact = FALSE))$statistic)
      ne <- nA * nB / (nA + nB)
      lambda <- (sqrt(ne) + 0.12 + 0.11 / sqrt(ne)) * d
      pk <- if (lambda < 0.2) 1 else { kk <- 1:200; 2 * sum((-1)^(kk - 1) * exp(-2 * kk^2 * lambda^2)) }
      v$p <- min(max(pk, 0), 1); v$d <- d; v$median_diff <- median(b) - median(a)
    } else {
      nA <- length(a); nB <- length(b); all <- c(a, b)
      r <- rank(all); ra <- sum(r[seq_len(nA)]); rb <- sum(r[nA + seq_len(nB)])
      ua <- ra - nA * (nA + 1) / 2; u <- min(ua, nA * nB - ua)
      ties <- anyDuplicated(all) > 0
      exact <- !ties && nA <= 50 && nB <= 50
      if (!exact) {
        N <- nA + nB
        if (nA * nB / 12 * ((N + 1) - tie_term(all) / (N * (N - 1))) <= 0) stop("all values are identical")
      }
      v$p <- wilcox.test(b, a, alternative = alt, exact = exact, correct = isTRUE(p$continuity))$p.value
      v$exact <- as.numeric(exact); v$rank_sum_a <- ra; v$rank_sum_b <- rb; v$u <- u
      v$median_a <- median(a); v$median_b <- median(b); v$median_diff <- median(b) - median(a)
      if (nA * nB <= 4e6) {
        dd <- sort(as.vector(outer(b, a, "-"))); m <- length(dd)
        z <- qnorm(0.5 + conf / 2)
        k <- floor(nA * nB / 2 - z * sqrt(nA * nB * (nA + nB + 1) / 12)); k <- min(max(k, 0), m - 1)
        v$hl <- median(dd); v$hl_ci_lo <- dd[k + 1]; v$hl_ci_hi <- dd[m - k]
      }
    }
    return(v)
  }
  if (dist == "lognormal") {
    if (any(c(a, b) <= 0)) stop("lognormal test needs positive values")
    la <- log10_rel(a, a[1]); lb <- log10_rel(b, a[1])
  } else { la <- a; lb <- b }
  if (paired) {
    n <- length(la)
    if (n < 2) stop("at least 2 pairs are needed")
    dd <- lb - la
    if (sd(dd) == 0) stop("all differences are identical")
    tfun <- function(...) t.test(lb, la, paired = TRUE, ...)
    tt <- tfun(alternative = alt); ci <- tfun(conf.level = conf)$conf.int
    t <- unname(tt$statistic); df <- unname(tt$parameter)
    v$p <- tt$p.value; v$t <- t; v$df <- df; v$n_pairs <- n
    if (dist == "lognormal") { v$ratio <- 10^mean(dd); v$ci_lo <- 10^ci[1]; v$ci_hi <- 10^ci[2] }
    else { v$mean_diff <- mean(dd); v$sd_diff <- sd(dd); v$se <- sd(dd) / sqrt(n); v$ci_lo <- ci[1]; v$ci_hi <- ci[2] }
    v$r2 <- t^2 / (t^2 + df)
    if (dist != "lognormal") {
      v <- effect_rows(v, mean(dd) / sd(dd), 1 / n, n - 1, 1 / (2 * n), conf)
      v <- tost_rows(v, margin, alpha, tfun, sd(dd) / sqrt(n), df)
    }
    if (n >= 3 && sd(la) > 0 && sd(lb) > 0) {
      cr <- cor.test(la, lb, alternative = "greater")
      v$pair_r <- unname(cr$estimate); v$pair_p <- cr$p.value
    }
  } else {
    welch <- identical(p$variances, "welch")
    nA <- length(la); nB <- length(lb)
    # The test, the difference and the variances are computed on the values minus a common
    # value (exact for values near it): with values sharing many leading digits, each mean
    # rounded to a double carries an error that the difference of the means would keep.
    if (dist != "lognormal") { sh <- la[1]; la <- la - sh; lb <- lb - sh }
    tfun <- function(...) t.test(lb, la, var.equal = !welch, ...)
    tt <- tfun(alternative = alt); ci <- tfun(conf.level = conf)$conf.int
    # Documented refusal when the standard error is zero (t.test only refuses data constant
    # relative to their means, which the shift brings to zero).
    if (!isTRUE(tt$stderr > 0)) stop("zero variance in both groups")
    t <- unname(tt$statistic); df <- unname(tt$parameter)
    v$p <- tt$p.value; v$t <- t; v$df <- df
    v$mean_a <- mean(a); v$mean_b <- mean(b)
    if (dist == "lognormal") { v$ratio <- 10^(mean(lb) - mean(la)); v$ci_lo <- 10^ci[1]; v$ci_hi <- 10^ci[2] }
    else { v$diff <- mean(lb) - mean(la); v$se <- tt$stderr; v$ci_lo <- ci[1]; v$ci_hi <- ci[2] }
    v$r2 <- t^2 / (t^2 + df)
    if (dist != "lognormal") {
      sp <- sqrt(((nA - 1) * var(la) + (nB - 1) * var(lb)) / (nA + nB - 2))
      v <- effect_rows(v, (mean(lb) - mean(la)) / sp, (nA + nB) / (nA * nB), nA + nB - 2, 1 / (2 * (nA + nB)), conf)
      v <- tost_rows(v, margin, alpha, tfun, tt$stderr, df)
    }
    if (nA >= 2 && nB >= 2 && var(la) > 0 && var(lb) > 0) {
      if (var(la) >= var(lb)) { big <- la; small <- lb } else { big <- lb; small <- la }
      vt <- var.test(big, small)
      # Documented: P = min(1, 2 P(F >= F_obs)) with F = larger / smaller variance; var.test
      # doubles the smaller tail instead (they differ when that upper tail exceeds 1/2).
      v$f_var <- unname(vt$statistic); v$f_dfn <- length(big) - 1; v$f_dfd <- length(small) - 1
      v$p_f <- min(1, 2 * pf(unname(vt$statistic), length(big) - 1, length(small) - 1, lower.tail = FALSE))
    }
  }
  v
}

# ------------------------------------------------------------------------------- equivalence
# Two one-sided t tests (or one, for non-inferiority) by t.test(mu = margin), on the
# differences or on the logarithms of the ratios (base 10, relative to a common value).
ref_equivalence <- function(case) {
  p <- case$params; alpha <- as.numeric(p$alpha %||% 0.05)
  cols <- columns_of(case); k <- length(cols); tt <- titles_of(case$table$titles, k)
  one <- identical(p$design, "one_sample"); paired <- identical(p$design, "paired")
  ratio <- identical(p$scale, "ratio"); goal <- p$goal %||% "equivalence"
  mu <- as.numeric(p$mu %||% 0)
  if (ratio) { lower <- log10(p$ratio_lower); upper <- log10(p$ratio_upper) }
  else { lower <- as.numeric(p$lower); upper <- as.numeric(p$upper) }
  ref <- as.integer(p$reference %||% 0) + 1L
  groups <- if (one) seq_len(k) else setdiff(seq_len(k), ref)
  scaled <- function(x, s) if (ratio) log10_rel(x, s) else x - s
  shown <- function(x) if (ratio) 10^x else x
  centre <- function(x) if (ratio) x[1] * 10^mean(log10_rel(x, x[1])) else mean(x)
  v <- list()
  compare <- function(j) {
    x <- cols[[j]]; r <- list()
    if (!one) {
      y <- cols[[ref]]
      if (paired) { keep <- !is.na(x) & !is.na(y); x <- x[keep]; y <- y[keep] } else y <- y[!is.na(y)]
    }
    x <- x[!is.na(x)]
    if (ratio && (any(x <= 0) || (one && mu <= 0) || (!one && any(y <= 0)))) stop("positive values needed")
    if (length(x) < 2 || (!one && length(y) < 2)) stop("not enough values")
    if (one || paired) {
      d <- if (one) scaled(x, mu) else scaled(x, y[1]) - scaled(y, y[1])
      if (sd(d) == 0) stop("all the differences are identical")
      tfun <- function(...) t.test(d, ...)
      effect <- mean(d)
    } else {
      g <- scaled(x, y[1]); h <- scaled(y, y[1])
      if (var(g) + var(h) == 0) stop("zero variance in both groups")
      tfun <- function(...) t.test(g, h, var.equal = identical(p$variances, "equal"), ...)
      effect <- mean(g) - mean(h)
      r$ref_n <- length(y)
    }
    r$center <- centre(x); if (!one) r$ref_center <- centre(y)
    r$n <- length(x)
    two <- tfun(conf.level = 1 - 2 * alpha)
    if (ratio) r$ratio <- 10^effect else { r$diff <- effect; r$se <- two$stderr }
    r$df <- unname(two$parameter)
    r$ci_lo <- shown(two$conf.int[1]); r$ci_hi <- shown(two$conf.int[2])
    r$t <- unname(two$statistic); r$p <- two$p.value
    low <- tfun(mu = lower, alternative = "greater"); up <- tfun(mu = upper, alternative = "less")
    if (goal == "equivalence") {
      r$t_lower <- unname(low$statistic); r$p_lower <- low$p.value
      r$t_upper <- unname(up$statistic); r$p_upper <- up$p.value
      r$p_test <- max(low$p.value, up$p.value)
    } else {
      side <- if (goal == "higher") low else up
      r$t_margin <- unname(side$statistic); r$p_test <- side$p.value
    }
    r
  }
  keys <- c("center", if (!one) "ref_center", "n", if (!one && !paired) "ref_n",
            if (ratio) "ratio" else c("diff", "se"), "df", "ci_lo", "ci_hi", "t", "p",
            if (goal == "equivalence") c("t_lower", "p_lower", "t_upper", "p_upper", "p_test")
            else c("t_margin", "p_test"))
  done <- lapply(groups, function(j) tryCatch(compare(j), error = function(e) NULL))
  if (all(vapply(done, is.null, TRUE))) stop("no group can be compared")
  for (i in seq_along(groups)) for (kk in keys)
    v[[paste0(kk, ".", tt[groups[i]])]] <- if (is.null(done[[i]])) NaN else done[[i]][[kk]]
  v
}

# ------------------------------------------------------------------------------- one sample

ref_one_sample <- function(case) {
  p <- case$params; conf <- conf_of(p); alt <- alt_of(p$tail); mu <- as.numeric(p$mu %||% 0)
  cols <- columns_of(case); k <- length(cols); tt <- titles_of(case$table$titles, k)
  test <- p$test %||% "t"
  v <- list()
  for (j in seq_len(k)) {
    x <- cols[[j]]; x <- x[!is.na(x)]
    if (length(x) == 0) next
    nm <- tt[j]
    put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
    put("center", if (test == "wilcoxon") median(x) else mean(x))
    put("n", length(x))
    res <- tryCatch({
      if (test == "wilcoxon") {
        sr <- signed_rank(x, mu, isTRUE(p$pratt), alt, conf)
        list(w = sr$w, p = sr$p, disc = median(x) - mu, lo = sr$hl_lo, hi = sr$hl_hi)
      } else if (test == "ratio") {
        if (mu <= 0 || any(x <= 0)) stop("ratio t test requires positive values")
        lx <- log10_rel(x, mu)  # logarithms of the ratios to mu
        if (length(lx) < 2 || sd(lx) == 0) stop("not enough variation")
        t1 <- t.test(lx, alternative = alt)
        ci <- t.test(lx, conf.level = conf)$conf.int
        list(t = unname(t1$statistic), df = unname(t1$parameter), p = t1$p.value,
             ratio = 10^mean(lx), lo = 10^ci[1], hi = 10^ci[2])
      } else {
        if (length(x) < 2 || sd(x) == 0) stop("not enough variation")
        # On the differences from the hypothetical value (exact for values near it): the
        # discrepancy keeps its digits when the values share many leading digits with it.
        d <- x - mu
        t1 <- t.test(d, alternative = alt)
        ci <- t.test(d, conf.level = conf)$conf.int
        list(t = unname(t1$statistic), df = unname(t1$parameter), p = t1$p.value,
             disc = mean(d), lo = ci[1], hi = ci[2])
      }
    }, error = function(e) NULL)
    keys <- if (test == "wilcoxon") c("w", "p", "discrepancy", "ci_lo", "ci_hi")
            else if (test == "ratio") c("t", "df", "p", "ratio", "ci_lo", "ci_hi")
            else c("t", "df", "p", "discrepancy", "ci_lo", "ci_hi")
    if (is.null(res)) { for (kk in keys) put(kk, NaN); next }
    if (test == "wilcoxon") { put("w", res$w); put("p", res$p); put("discrepancy", res$disc) }
    else if (test == "ratio") { put("t", res$t); put("df", res$df); put("p", res$p); put("ratio", res$ratio) }
    else { put("t", res$t); put("df", res$df); put("p", res$p); put("discrepancy", res$disc) }
    put("ci_lo", res$lo); put("ci_hi", res$hi)
  }
  v
}

# ------------------------------------------------------------------------------- multiple comparisons

# Studentized range. R's ptukey/qtukey are documented as accurate to about 4 decimal places
# (errors of 1e-3 to 1e-2 at small df were measured against the exact relation of k = 2 with
# Student's t), not enough for a 1e-6 comparison: the distribution is integrated here with
# integrate(). Upper tail of the range of k standard normals, without cancellation:
# 1 − P(R ≤ w) = k ∫ φ(z) (a^(k−1) − b^(k−1)) dz, a = 1 − Φ(z), b = Φ(z + w) − Φ(z),
# a − b = 1 − Φ(z + w).
range_sf <- function(w, k) {
  if (w <= 0) return(1)
  f <- function(z) {
    a <- pnorm(z, lower.tail = FALSE); u <- pnorm(z + w, lower.tail = FALSE); b <- a - u
    s <- 0
    for (i in 0:(k - 2)) s <- s + a^i * b^(k - 2 - i)
    k * dnorm(z) * u * s
  }
  integrate(f, -Inf, Inf, rel.tol = 1e-10, abs.tol = 0, subdivisions = 2000L)$value
}

scaled_chi_density <- function(s, df) exp(log(2) + (df / 2) * log(df / 2) - lgamma(df / 2) + (df - 1) * log(s) - df * s^2 / 2)

ptukey_sf <- function(q, k, df) {
  if (is.nan(q) || !isTRUE(df > 0)) return(NaN)
  if (q <= 0) return(1)
  if (!is.finite(q)) return(0)
  if (!is.finite(df)) return(range_sf(q, k))
  integrate(function(s) vapply(s, function(ss) range_sf(q * ss, k) * scaled_chi_density(ss, df), 0), 0, Inf,
            rel.tol = 1e-9, abs.tol = 0, subdivisions = 2000L)$value
}

qtukey_precise <- function(conf, k, df) {
  if (!isTRUE(df > 0)) return(NaN)
  uniroot(function(q) ptukey_sf(q, k, df) - (1 - conf), c(1e-3, 300), tol = 1e-12)$root
}

# Studentized maximum modulus P(max_i |T_i| <= c), m independent normal numerators sharing
# one chi denominator with df degrees of freedom (adaptive integration).
psmm <- function(c, m, df) {
  if (is.nan(c) || !isTRUE(df > 0)) return(NaN)
  if (!is.finite(c)) return(1)
  inner <- function(s) (2 * pnorm(c * s) - 1)^m
  dens <- function(s) exp(log(2) + (df / 2) * log(df / 2) - lgamma(df / 2) + (df - 1) * log(s) - df * s^2 / 2)
  integrate(function(s) inner(s) * dens(s), 0, Inf, rel.tol = 1e-12, subdivisions = 1000L)$value
}

qsmm <- function(level, m, df) if (!isTRUE(df > 0)) NaN else uniroot(function(c) psmm(c, m, df) - level, c(0.01, 100), tol = 1e-12)$root

# P(max_j |T_j| <= c) for multivariate t statistics with correlations lambda_i * lambda_j
# (Dunnett's comparisons with a control): adaptive integration over the standard normal z
# and over the scaled chi variable s (mvtnorm's deterministic algorithm does not handle t
# probabilities, its randomized one is not precise enough for a 1e-6 comparison).
pmax_product <- function(c, lam, df) {
  r <- sqrt(1 - lam^2)
  inner <- function(cs) {
    integrate(function(z) {
      A <- outer(z, lam)
      R <- matrix(r, length(z), length(lam), byrow = TRUE)
      dnorm(z) * apply(pnorm((cs - A) / R) - pnorm((-cs - A) / R), 1, prod)
    }, -Inf, Inf, rel.tol = 1e-12, subdivisions = 1000L)$value
  }
  if (!is.finite(df)) return(inner(c))
  dens <- function(s) exp(log(2) + (df / 2) * log(df / 2) - lgamma(df / 2) + (df - 1) * log(s) - df * s^2 / 2)
  integrate(function(s) vapply(s, function(ss) inner(c * ss) * dens(ss), 0), 0, Inf,
            rel.tol = 1e-10, subdivisions = 1000L)$value
}

pdunnett <- function(t, n0, nt, df) {
  if (!isTRUE(df > 0)) return(NaN)
  if (!is.finite(t)) return(if (is.nan(t)) NaN else 0)
  1 - pmax_product(abs(t), sqrt(nt / (nt + n0)), df)
}

qdunnett <- function(conf, n0, nt, df) {
  if (!isTRUE(df > 0)) return(NaN)
  lam <- sqrt(nt / (nt + n0))
  uniroot(function(c) pmax_product(c, lam, df) - conf, c(0.01, 60), tol = 1e-12)$root
}

# One family of comparisons as documented: means, sizes, variances of the groups; pairs
# (i, j) with difference mean_i − mean_j; pooled MSE and df except for Games-Howell and
# Dunnett T3 (Welch).
mc_family <- function(means, ns, vars, pairs, mse, df, test, conf) {
  k <- length(means); m <- nrow(pairs); level <- 1 - conf
  i <- pairs[, 1]; j <- pairs[, 2]
  diff <- means[i] - means[j]
  if (test %in% c("games_howell", "dunnett_t3")) {
    qa <- vars[i] / ns[i]; qb <- vars[j] / ns[j]
    se <- sqrt(qa + qb); dfc <- (qa + qb)^2 / (qa^2 / (ns[i] - 1) + qb^2 / (ns[j] - 1))
  } else {
    se <- sqrt(mse * (1 / ns[i] + 1 / ns[j])); dfc <- rep(df, m)
  }
  t <- diff / se
  p_raw <- 2 * pt(-abs(t), dfc)
  stat <- t; p_adj <- rep(NaN, m); lo <- rep(NaN, m); hi <- rep(NaN, m); has_ci <- TRUE
  if (test %in% c("tukey", "games_howell")) {
    q <- abs(t) * sqrt(2); stat <- q
    p_adj <- vapply(seq_len(m), function(r) ptukey_sf(q[r], k, dfc[r]), 0)
    crits <- list()
    crit <- vapply(seq_len(m), function(r) {
      key <- format(dfc[r], digits = 17)
      if (is.null(crits[[key]])) crits[[key]] <<- qtukey_precise(conf, k, dfc[r]) / sqrt(2)
      crits[[key]]
    }, 0)
    lo <- diff - crit * se; hi <- diff + crit * se
  } else if (test == "newman_keuls") {
    pos <- rank(means, ties.method = "first")
    r <- abs(pos[i] - pos[j]) + 1
    q <- abs(t) * sqrt(2); stat <- q
    p_adj <- vapply(seq_len(m), function(rr) ptukey_sf(q[rr], max(r[rr], 2), dfc[rr]), 0); has_ci <- FALSE
  } else if (test == "bonferroni") {
    p_adj <- pmin(1, p_raw * m); tc <- qt(1 - level / m / 2, dfc); lo <- diff - tc * se; hi <- diff + tc * se
  } else if (test == "sidak") {
    p_adj <- 1 - (1 - p_raw)^m; a <- 1 - (1 - level)^(1 / m)
    tc <- qt(1 - a / 2, dfc); lo <- diff - tc * se; hi <- diff + tc * se
  } else if (test == "fisher") {
    p_adj <- p_raw; tc <- qt(1 - level / 2, dfc); lo <- diff - tc * se; hi <- diff + tc * se
  } else if (test %in% c("holm_sidak", "hochberg", "fdr_bh", "fdr_by", "fdr_bky")) {
    p_adj <- adjust_p(p_raw, test); has_ci <- FALSE
  } else if (test == "dunnett") {
    n0 <- ns[i[1]]; nt <- ns[j]
    crit <- qdunnett(conf, n0, nt, df)
    p_adj <- vapply(t, function(tt) pdunnett(tt, n0, nt, df), 0)
    lo <- diff - crit * se; hi <- diff + crit * se
  } else if (test == "dunnett_t3") {
    p_adj <- vapply(seq_len(m), function(r) 1 - psmm(abs(t[r]), m, dfc[r]), 0)
    crit <- vapply(seq_len(m), function(r) qsmm(conf, m, dfc[r]), 0)
    lo <- diff - crit * se; hi <- diff + crit * se
  }
  list(diff = diff, se = se, stat = stat, df = dfc, p_raw = p_raw, p_adj = p_adj, lo = lo, hi = hi, has_ci = has_ci)
}

put_family <- function(v, f, labels, prefix = "", details = TRUE) {
  for (r in seq_along(labels)) {
    k <- paste0(prefix, labels[r])
    v[[paste0("mc_diff.", k)]] <- f$diff[r]
    if (f$has_ci) { v[[paste0("mc_ci_lo.", k)]] <- f$lo[r]; v[[paste0("mc_ci_hi.", k)]] <- f$hi[r] }
    v[[paste0("mc_p.", k)]] <- f$p_adj[r]
    if (details) {
      v[[paste0("mc_se.", k)]] <- f$se[r]; v[[paste0("mc_stat.", k)]] <- f$stat[r]
      v[[paste0("mc_df.", k)]] <- f$df[r]; v[[paste0("mc_p_raw.", k)]] <- f$p_raw[r]
    }
  }
  v
}

# ------------------------------------------------------------------------------- one-way ANOVA

ref_anova1 <- function(case) {
  p <- case$params; conf <- conf_of(p)
  cols <- columns_of(case); k0 <- length(cols)
  tt <- titles_of(case$table$titles, k0)
  keep <- vapply(cols, function(x) any(!is.na(x)), TRUE)
  cols <- cols[keep]; names_g <- tt[keep]; k <- length(cols)
  if (k < 2) stop("needs at least 2 data sets with values")
  dist <- p$distribution %||% "normal"; paired <- identical(p$design, "paired")
  if (dist == "lognormal") {
    if (any(unlist(cols) <= 0, na.rm = TRUE)) stop("lognormal ANOVA needs positive values")
    s_log <- unlist(cols)[!is.na(unlist(cols))][1]
    cols <- lapply(cols, function(x) log10_rel(x, s_log))
  }
  vals <- lapply(cols, function(x) x[!is.na(x)])
  # The parametric statistics (all unchanged by a common shift of the values) are computed on
  # the values minus a common value, exact for values near it: with values sharing many
  # leading digits (1e9 + a few units, NIST SmLs07-09), the means rounded to doubles would
  # keep only part of the digits of their differences. Ranks use the raw values.
  sh <- if (dist == "nonparametric") 0 else unlist(vals)[1]
  vals <- lapply(vals, function(x) x - sh)
  means <- vapply(vals, mean, 0); ns <- vapply(vals, length, 0)
  vars <- vapply(vals, function(x) if (length(x) > 1) var(x) else NaN, 0)
  comparisons <- p$comparisons %||% "all"
  control <- min(as.integer(p$control %||% 0), k - 1) + 1
  pairs <- switch(comparisons,
    all = if (k >= 2) t(combn(k, 2)) else matrix(0, 0, 2),
    control = cbind(control, setdiff(seq_len(k), control)),
    matrix(0, 0, 2))
  labels <- if (nrow(pairs)) paste0(names_g[pairs[, 1]], "-", names_g[pairs[, 2]]) else character(0)
  v <- list()
  rows <- do.call(cbind, cols) - sh
  complete <- rows[stats::complete.cases(rows), , drop = FALSE]
  # Floors of the rounding noise: from the raw values (documented rule).
  sumsq_raw <- function(x) sum((x + sh)^2)
  if (dist == "nonparametric") {
    if (paired) {
      if (nrow(complete) < 1) stop("no complete rows")
      ft <- friedman.test(complete)
      v$stat <- unname(ft$statistic); v$p <- ft$p.value
      rk <- t(apply(complete, 1, rank)); mr <- colMeans(rk)
      se <- sqrt(k * (k + 1) / (6 * nrow(complete)))
    } else if (identical(p$nonparam, "jonckheere")) {
      y <- unlist(vals); g <- factor(rep(seq_len(k), ns))
      N <- length(y)
      if (N < 3L) stop("too few values")
      if (length(unique(y)) == 1L) stop("all values are identical")
      jt_alt <- p$jt_alternative %||% "two"
      J <- unname(DescTools::JonckheereTerpstraTest(y, ordered(g), exact = FALSE)$statistic)
      ts <- as.numeric(table(y))
      mu_j <- (N^2 - sum(ns^2)) / 4
      var_j <- (N * (N - 1) * (2 * N + 5) - sum(ns * (ns - 1) * (2 * ns + 5)) - sum(ts * (ts - 1) * (2 * ts + 5))) / 72 +
        sum(ns * (ns - 1) * (ns - 2)) * sum(ts * (ts - 1) * (ts - 2)) / (36 * N * (N - 1) * (N - 2)) +
        sum(ns * (ns - 1)) * sum(ts * (ts - 1)) / (8 * N * (N - 1))
      if (!is.finite(var_j) || var_j <= 0) stop("all values are identical")
      z_j <- (J - mu_j) / sqrt(var_j)
      exact_jt <- (length(ts) == N) && (N <= 100L)
      if (exact_jt) {
        pmf <- 1; acc <- ns[1]
        for (nj in ns[-1]) {
          step <- dwilcox(0:(acc * nj), acc, nj)
          nxt <- numeric(length(pmf) + length(step) - 1L)
          for (u in seq_along(step)) nxt[u:(u + length(pmf) - 1L)] <- nxt[u:(u + length(pmf) - 1L)] + pmf * step[u]
          pmf <- nxt; acc <- acc + nj
        }
        idx <- as.integer(round(J))
        p_inc <- if (idx == 0L) 1 else min(1, sum(pmf[(idx + 1L):length(pmf)]))
        p_dec <- if (idx + 1L >= length(pmf)) 1 else min(1, sum(pmf[1L:(idx + 1L)]))
        p_jt <- switch(jt_alt, increasing = p_inc, decreasing = p_dec, min(1, 2 * min(p_inc, p_dec)))
      } else {
        p_jt <- switch(jt_alt,
          increasing = pnorm(z_j, lower.tail = FALSE),
          decreasing = pnorm(z_j),
          min(1, 2 * pnorm(-abs(z_j))))
      }
      v$stat <- J; v$z <- z_j; v$p <- p_jt; v$exact <- as.numeric(exact_jt)
      rk <- rank(y); mr <- tapply(rk, g, mean)
      se <- NULL
    } else {
      y <- unlist(vals); g <- factor(rep(seq_len(k), ns))
      if (length(unique(y)) == 1) stop("all values are identical")
      # H in its centred form, sum((R_j - n_j (N + 1) / 2)^2 / n_j), as documented:
      # kruskal.test uses the expanded form, whose rounding noise when the mean ranks are
      # equal (H = 1e-14 instead of 0) moves P away from 1 by 1e-7.
      rk <- rank(y); mr <- tapply(rk, g, mean); N <- length(y)
      Rj <- tapply(rk, g, sum); nj <- tapply(rk, g, length); tt <- table(y)
      H <- 12 / (N * (N + 1)) * sum((Rj - nj * (N + 1) / 2)^2 / nj) / (1 - sum(tt^3 - tt) / (N^3 - N))
      v$stat <- H; v$p <- pchisq(H, k - 1, lower.tail = FALSE)
      se <- NULL
    }
    for (j in seq_len(k)) v[[paste0("mean_rank.", names_g[j])]] <- mr[j]
    if (nrow(pairs)) {
      i <- pairs[, 1]; j <- pairs[, 2]
      d <- mr[i] - mr[j]
      if (paired) {
        z <- d / se
      } else {
        dt <- dunn.test.ref(y, g, i, j)
        z <- dt
      }
      praw <- 2 * pnorm(-abs(z))
      method <- switch(p$mc_test %||% "tukey", sidak = "sidak", holm_sidak = "holm_sidak", hochberg = "hochberg",
                       fdr_bky = "fdr_bky", fdr_bh = "fdr_bh", fdr_by = "fdr_by", fisher = "none", "bonferroni")
      padj <- adjust_p(praw, method)
      for (r in seq_along(labels)) { v[[paste0("dunn_diff.", labels[r])]] <- d[r]; v[[paste0("dunn_p.", labels[r])]] <- padj[r] }
    }
    return(v)
  }
  test <- p$mc_test %||% "tukey"
  if (comparisons == "control" && test == "tukey") test <- "dunnett"
  partial <- sum(rowSums(!is.na(rows)) > 0 & rowSums(!is.na(rows)) < k)
  rm_method <- p$rm_method %||% "auto"
  use_mixed <- paired && (rm_method == "mixed" || (rm_method == "auto" && partial > 0))
  if (use_mixed) {
    long <- data.frame(y = as.vector(rows), cond = factor(rep(seq_len(k), each = nrow(rows))),
                       subj = factor(rep(seq_len(nrow(rows)), k)))
    long <- long[!is.na(long$y), ]
    long$subj <- droplevels(long$subj)
    # Values exactly additive in subjects and conditions: no residual variance, the restricted
    # likelihood has no maximum (documented refusal; lme4 would stop at its own limit).
    rss_add <- sum(residuals(lm(I(y - mean(y)) ~ cond + subj, data = long))^2)
    if (rss_add <= (64 * .Machine$double.eps)^2 * sumsq_raw(long$y))
      stop("no residual variance: the values are exactly additive in subjects and conditions")
    fit <- lme4::lmer(y ~ cond + (1 | subj), data = long, REML = TRUE,
                      control = lme4::lmerControl(optimizer = "bobyqa", optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                                                   check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore",
                                                   calc.derivs = FALSE))
    b <- lme4::fixef(fit)[-1]; V <- as.matrix(stats::vcov(fit))[-1, -1, drop = FALSE]
    fval <- as.numeric(t(b) %*% solve(V, b)) / (k - 1)
    nsub <- nlevels(long$subj); N <- nrow(long)
    df2 <- N - nsub - (k - 1)
    vc <- as.data.frame(lme4::VarCorr(fit))
    s2s <- vc$vcov[vc$grp == "subj"]; s2 <- stats::sigma(fit)^2
    v$mixed_f <- fval; v$mixed_df1 <- k - 1; v$mixed_df2 <- df2; v$p <- pf(fval, k - 1, df2, lower.tail = FALSE)
    v$var_subject <- s2s; v$var_resid <- s2
    l1 <- as.numeric(stats::logLik(fit)); l0 <- as.numeric(stats::logLik(lm(y ~ cond, data = long), REML = TRUE))
    chi <- max(0, 2 * (l1 - l0)); v$lrt_chi2 <- chi; v$lrt_p <- 0.5 * pchisq(chi, 1, lower.tail = FALSE)
    v$n_subjects <- nsub; v$n_values <- N; v$reml_loglik <- l1
    # Precision attainable for this fit, passed to the comparator: the REML deviance is
    # flat around its minimum (variance components determined to 2 δθ/θ, δθ from its
    # curvature and a relative precision of 1e-12 of the deviance), and residuals small next
    # to the data lose digits (ε · max|y| / σ, with a margin of 1000).
    dev <- lme4::lmer(y ~ cond + (1 | subj), data = long, REML = TRUE, devFunOnly = TRUE,
                      control = lme4::lmerControl(check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore"))
    th <- unname(lme4::getME(fit, "theta")); rho_th <- 0
    if (th > 1e-8) {
      h <- 1e-3 * th; d0 <- dev(th); d2 <- (dev(th + h) - 2 * d0 + dev(th - h)) / h^2
      if (is.finite(d2) && d2 > 0) rho_th <- 2 * sqrt(2 * 1e-12 * abs(d0) / d2) / th
    }
    rho_res <- 1e3 * .Machine$double.eps * max(abs(long$y)) / sqrt(s2)  # shifted values
    v[["__rel_tol"]] <- max(1e-6, rho_th, if (is.finite(rho_res)) rho_res else 0)
    mse <- s2; df_err <- df2
  } else if (paired) {
    n <- nrow(complete)
    if (n < 2) stop("at least 2 complete rows are needed")
    long <- data.frame(y = as.vector(complete), cond = factor(rep(seq_len(k), each = n)), subj = factor(rep(seq_len(n), k)))
    a <- anova(lm(I(y - mean(y)) ~ cond + subj, data = long))
    ss_t <- a["cond", "Sum Sq"]; ss_s <- a["subj", "Sum Sq"]; ss_r <- a["Residuals", "Sum Sq"]
    noise <- (64 * .Machine$double.eps)^2 * sumsq_raw(complete)
    resid2 <- sum((complete - outer(rowMeans(complete), rep(1, k)) - outer(rep(1, n), colMeans(complete)) + mean(complete))^2)
    if (resid2 <= noise) ss_r <- 0
    if (n * sum((colMeans(complete) - mean(complete))^2) <= noise) ss_t <- 0
    if (k * sum((rowMeans(complete) - mean(complete))^2) <= noise) ss_s <- 0
    df_t <- k - 1; df_s <- n - 1; df_r <- (n - 1) * (k - 1)
    ms_r <- ss_r / df_r
    f_t <- (ss_t / df_t) / ms_r; f_s <- (ss_s / df_s) / ms_r
    S <- stats::cov(complete); kk <- k
    Cm <- S - outer(rowMeans(S), rep(1, kk)) - outer(rep(1, kk), colMeans(S)) + mean(S)
    den <- (kk - 1) * sum(Cm^2)
    # As documented, ε = 1 when the centered covariance matrix vanishes.
    eps <- if (sum(Cm^2) <= (64 * .Machine$double.eps)^2 * sum(S^2)) 1 else min(1, max(1 / (kk - 1), sum(diag(Cm))^2 / den))
    gg <- identical(p$sphericity %||% "gg", "gg")
    v$f <- f_t; v$p <- if (gg) pf(f_t, eps * df_t, eps * df_r, lower.tail = FALSE) else pf(f_t, df_t, df_r, lower.tail = FALSE)
    v$gg_eps <- eps; v$r2 <- ss_t / (ss_t + ss_r)
    v$subj_f <- f_s; v$subj_p <- pf(f_s, df_s, df_r, lower.tail = FALSE)
    v$ss.treat <- ss_t; v$df.treat <- df_t; v$ms.treat <- ss_t / df_t
    v$ss.subj <- ss_s; v$df.subj <- df_s; v$ms.subj <- ss_s / df_s
    v$ss.resid <- ss_r; v$df.resid <- df_r; v$ms.resid <- ms_r
    v$ss.total <- sum((long$y - mean(long$y))^2); v$df.total <- n * k - 1
    mse <- ms_r; df_err <- df_r
  } else {
    y <- unlist(vals); g <- factor(rep(seq_len(k), ns))
    N <- length(y)
    if (N - k < 1) stop("not enough values")
    # lm is given the centered response: with a large offset (values near 1e9) its QR
    # decomposition of the raw data loses up to 1e-7 in the sums of squares.
    a <- anova(lm(I(y - mean(y)) ~ g))
    ss_b <- a["g", "Sum Sq"]; ss_w <- a["Residuals", "Sum Sq"]
    # Sums of squares at the level of rounding noise are zero (documented rule): constant
    # groups have no within variance (lm's QR decomposition leaves rounding noise instead).
    noise <- (64 * .Machine$double.eps)^2 * sumsq_raw(y)
    if (sum(vapply(vals, function(x) sum((x - mean(x))^2), 0)) <= noise) ss_w <- 0
    if (sum(ns * (means - mean(y))^2) <= noise) ss_b <- 0
    ms_w <- ss_w / (N - k)
    v$f <- (ss_b / (k - 1)) / ms_w; v$p <- pf(v$f, k - 1, N - k, lower.tail = FALSE)
    if (ss_w > 0 && ss_b > 0) { v$f <- a["g", "F value"]; v$p <- a["g", "Pr(>F)"] }
    v$ss.between <- ss_b; v$df.between <- k - 1; v$ms.between <- ss_b / (k - 1)
    v$ss.within <- ss_w; v$df.within <- N - k; v$ms.within <- ms_w
    ss_tot <- sum((y - mean(y))^2); v$ss.total <- ss_tot; v$df.total <- N - 1
    v$r2 <- ss_b / ss_tot
    # Welch's and Brown-Forsythe's ANOVA use the groups of at least two values; Bartlett's
    # test too (as documented); the Brown-Forsythe test of variances uses every group.
    used <- which(ns >= 2)
    if (identical(p$sd, "unequal") && length(used) >= 2) {
      yu <- unlist(vals[used]); gu <- factor(rep(seq_along(used), ns[used])); Nu <- length(yu)
      if (all(vars[used] > 0)) {
        wt <- oneway.test(yu ~ gu, var.equal = FALSE)
        v$welch_f <- unname(wt$statistic); v$welch_df1 <- unname(wt$parameter[1]); v$welch_df2 <- unname(wt$parameter[2]); v$welch_p <- wt$p.value
      }
      cw <- (1 - ns[used] / Nu) * vars[used]
      if (sum(cw) > 0) {
        fstar <- sum(ns[used] * (means[used] - mean(yu))^2) / sum(cw)
        cj <- cw / sum(cw); df2 <- 1 / sum(cj^2 / (ns[used] - 1))
        v$bf_f <- fstar; v$bf_df1 <- length(used) - 1; v$bf_df2 <- df2; v$bf_p <- pf(fstar, length(used) - 1, df2, lower.tail = FALSE)
      }
    }
    dev <- lapply(vals, function(x) abs(x - median(x)))
    ssw_dev <- sum(vapply(dev, function(d) sum((d - mean(d))^2), 0))
    # The rounding of the medians is of the order of ε·|y|: the floor uses the data.
    lt <- if (ssw_dev > (64 * .Machine$double.eps)^2 * sumsq_raw(y) && N > k)
      tryCatch(car::leveneTest(y, g, center = median), error = function(e) NULL) else NULL
    if (!is.null(lt) && is.finite(lt[1, "F value"])) {
      v$lev_f <- lt[1, "F value"]; v$lev_df1 <- lt[1, "Df"]; v$lev_df2 <- lt[2, "Df"]; v$lev_p <- lt[1, "Pr(>F)"]
    }
    if (length(used) >= 2 && all(vars[used] > 0)) {
      bt <- bartlett.test(unlist(vals[used]), factor(rep(seq_along(used), ns[used])))
      v$bart_chi2 <- unname(bt$statistic); v$bart_df <- unname(bt$parameter); v$bart_p <- bt$p.value
    }
    if (comparisons == "trend" && k >= 3) {
      score <- as.numeric(g)
      ss_trend <- anova(lm(I(y - mean(y)) ~ score))["score", "Sum Sq"]
      if (ss_trend <= noise) ss_trend <- 0
      fl <- ss_trend / ms_w
      v$trend_slope <- unname(coef(lm(I(y - mean(y)) ~ I(score - mean(score))))[2]); v$trend_r2 <- ss_trend / ss_tot
      v$trend_f <- fl; v$trend_p <- pf(fl, 1, N - k, lower.tail = FALSE)
    }
    mse <- ms_w; df_err <- N - k
  }
  if (nrow(pairs)) {
    f <- mc_family(means, ns, vars, pairs, mse, df_err, test, conf)
    v <- put_family(v, f, labels)
  }
  v
}

# Dunn's z statistics after Kruskal-Wallis (tie-corrected), for the pairs (i, j).
dunn.test.ref <- function(y, g, i, j) {
  N <- length(y); rk <- rank(y); mr <- tapply(rk, g, mean); n <- tabulate(g, nlevels(g))
  s2 <- N * (N + 1) / 12 - tie_term(y) / (12 * (N - 1))
  (mr[i] - mr[j]) / sqrt(s2 * (1 / n[i] + 1 / n[j]))
}

# ------------------------------------------------------------------------------- two-way ANOVA

# Geisser-Greenhouse epsilon of the rows (subjects) of a matrix (documented formula): doubly
# centered covariance matrix, bounded to [1/(k - 1), 1], 1 when it vanishes up to rounding.
gg_epsilon <- function(M) {
  k <- ncol(M); if (nrow(M) < 2 || k < 2) return(1)
  M <- M - M[1, 1]
  S <- stats::cov(M)
  Cm <- S - outer(rowMeans(S), rep(1, k)) - outer(rep(1, k), colMeans(S)) + mean(S)
  if (sum(Cm^2) <= (64 * .Machine$double.eps)^2 * sum(S^2)) return(1)
  min(1, max(1 / (k - 1), sum(diag(Cm))^2 / ((k - 1) * sum(Cm^2))))
}

# Two-way ANOVA with repeated measures. Columns: factor A (data sets), rows: factor B,
# subcolumns: subjects ("both": the same subjects in every cell; "rows": each column a group
# of subjects measured at every row).
ref_anova2_rm <- function(case) {
  p <- case$params; both <- identical(p$rm, "both")
  cells <- case$table$cells
  interaction <- isTRUE(p$interaction %||% TRUE)
  nb <- length(cells); na <- max(vapply(cells, length, 0L))
  cellvec <- function(i, j) if (j <= length(cells[[i]])) col_values(cells[[i]][[j]]) else numeric(0)
  rows <- Filter(function(i) any(vapply(seq_len(na), function(j) any(!is.na(cellvec(i, j))), TRUE)), seq_len(nb))
  if (length(rows) < 2 || na < 2) stop("two-way ANOVA needs at least two rows and two data sets")
  counts <- unlist(lapply(rows, function(i) vapply(seq_len(na), function(j) sum(!is.na(cellvec(i, j))), 0)))
  method <- p$rm_method %||% "auto"
  mixed <- method == "mixed" || (method == "auto" && any(counts != counts[1]))
  v <- list()
  allv <- unlist(lapply(rows, function(i) lapply(seq_len(na), function(j) cellvec(i, j))))
  sh <- allv[!is.na(allv)][1]
  if (!mixed) {
    # Balanced design (GLM): the first s values of each cell (documented), s the smallest count.
    s <- min(counts)
    if (s < 2) stop("repeated measures need at least two subjects (replicates) in every cell")
    d <- data.frame()
    for (j in seq_len(na)) for (bi in seq_along(rows)) {
      x <- cellvec(rows[bi], j); x <- x[!is.na(x)][seq_len(s)]
      d <- rbind(d, data.frame(y = x - sh, raw = x, A = j, B = bi, k = seq_len(s)))
    }
    d$subj <- factor(if (both) d$k else (d$A - 1) * s + d$k)
    d$A <- factor(d$A); d$B <- factor(d$B)
    na_ <- na; nb_ <- length(rows)
    noise <- (64 * .Machine$double.eps)^2 * sum(d$raw^2)
    clean <- function(x) if (x <= noise) 0 else x
    sm <- summary(if (both) stats::aov(y ~ A * B + Error(subj / (A * B)), data = d)
                  else stats::aov(y ~ A * B + Error(subj / B), data = d))
    get <- function(stratum, term, col = "Sum Sq") {
      t <- sm[[stratum]][[1]]; rownames(t) <- trimws(rownames(t)); t[term, col]
    }
    ss_tot <- sum((d$y - mean(d$y))^2)
    put <- function(tag, ss, df, err_ms, err_df) {
      v[[paste0("ss.", tag)]] <<- ss; v[[paste0("df.", tag)]] <<- df; v[[paste0("ms.", tag)]] <<- ss / df
      fv <- (ss / df) / err_ms
      v[[paste0("f.", tag)]] <<- fv; v[[paste0("dfd.", tag)]] <<- err_df
      v[[paste0("p.", tag)]] <<- pf(fv, df, err_df, lower.tail = FALSE)
      v[[paste0("pct.", tag)]] <<- 100 * ss / ss_tot
    }
    if (!both) {
      ss_a <- clean(get("Error: subj", "A")); ss_subj <- clean(get("Error: subj", "Residuals"))
      w <- "Error: subj:B"
      ss_b <- clean(get(w, "B")); ss_ab <- clean(get(w, "A:B")); ss_res <- clean(get(w, "Residuals"))
      df_subj <- na_ * (s - 1); df_res <- na_ * (s - 1) * (nb_ - 1)
      ms_subj <- ss_subj / df_subj; ms_res <- ss_res / df_res
      put("col", ss_a, na_ - 1, ms_subj, df_subj)
      put("row", ss_b, nb_ - 1, ms_res, df_res)
      put("int", ss_ab, (na_ - 1) * (nb_ - 1), ms_res, df_res)
      v$ss.subj <- ss_subj; v$df.subj <- df_subj; v$ms.subj <- ms_subj
      v$f.subj <- ms_subj / ms_res; v$dfd.subj <- df_res; v$p.subj <- pf(ms_subj / ms_res, df_subj, df_res, lower.tail = FALSE)
      # Epsilon from the pooled within-group covariance of the levels of B.
      M <- do.call(rbind, lapply(split(d, d$subj), function(g) {
        g <- g[order(g$B), ]
        g$y - tapply(d$y[d$A == g$A[1]], d$B[d$A == g$A[1]], mean)[g$B] + tapply(d$y, d$B, mean)[g$B]
      }))
    } else {
      ss_s <- clean(get("Error: subj", "Residuals"))
      ss_a <- clean(get("Error: subj:A", "A")); ss_as <- clean(get("Error: subj:A", "Residuals"))
      ss_b <- clean(get("Error: subj:B", "B")); ss_bs <- clean(get("Error: subj:B", "Residuals"))
      ss_ab <- clean(get("Error: subj:A:B", "A:B")); ss_res <- clean(get("Error: subj:A:B", "Residuals"))
      df_as <- (na_ - 1) * (s - 1); df_bs <- (nb_ - 1) * (s - 1); df_res <- (na_ - 1) * (nb_ - 1) * (s - 1)
      ms_res <- ss_res / df_res
      put("col", ss_a, na_ - 1, ss_as / df_as, df_as)
      put("row", ss_b, nb_ - 1, ss_bs / df_bs, df_bs)
      put("int", ss_ab, (na_ - 1) * (nb_ - 1), ms_res, df_res)
      v$ss.subj <- ss_s; v$df.subj <- s - 1; v$ms.subj <- ss_s / (s - 1)
      v$f.subj <- (ss_s / (s - 1)) / ms_res; v$dfd.subj <- df_res
      v$p.subj <- pf(v$f.subj, s - 1, df_res, lower.tail = FALSE)
      v$ss.col_subj <- ss_as; v$df.col_subj <- df_as; v$ms.col_subj <- ss_as / df_as
      v$ss.row_subj <- ss_bs; v$df.row_subj <- df_bs; v$ms.row_subj <- ss_bs / df_bs
      # Epsilon from the subject means of each level of B (averaged over A).
      M <- t(sapply(seq_len(s), function(kk) tapply(d$y[d$k == kk], d$B[d$k == kk], mean)))
    }
    v$ss.resid <- ss_res; v$df.resid <- df_res; v$ms.resid <- ms_res
    v$gg_eps <- gg_epsilon(as.matrix(M))
    return(v)
  }
  # Mixed model (REML): effect coding, a random intercept per subject (documented), each term
  # tested by a Wald F with the documented denominator degrees of freedom.
  d <- data.frame()
  for (j in seq_len(na)) for (bi in seq_along(rows)) {
    x <- cellvec(rows[bi], j)
    for (kk in seq_along(x)) if (!is.na(x[kk]))
      d <- rbind(d, data.frame(y = x[kk] - sh, raw = x[kk], A = j, B = bi, subj = if (both) kk else (j - 1) * 1000 + kk))
  }
  d$A <- factor(d$A, levels = seq_len(na)); d$B <- factor(d$B, levels = seq_along(rows)); d$subj <- factor(d$subj)
  nA <- na; nB <- length(rows)
  old <- options(contrasts = c("contr.sum", "contr.poly")); on.exit(options(old))
  fml <- if (interaction) y ~ A * B + (1 | subj) else y ~ A + B + (1 | subj)
  # Values exactly additive in subjects and fixed effects: no residual variance (documented refusal).
  X <- model.matrix(if (interaction) ~ A * B else ~ A + B, d)
  rss_add <- sum(stats::lm.fit(cbind(X, model.matrix(~ subj, d)[, -1, drop = FALSE]), d$y)$residuals^2)
  if (rss_add <= (64 * .Machine$double.eps)^2 * sum(d$y^2))
    stop("no residual variance: the values are exactly additive in subjects and conditions")
  ctl <- lme4::lmerControl(optimizer = "bobyqa", optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                           check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore", calc.derivs = FALSE,
                           check.rankX = "stop.deficient")
  fit <- suppressMessages(lme4::lmer(fml, data = d, REML = TRUE, control = ctl))
  b <- lme4::fixef(fit); V <- as.matrix(stats::vcov(fit))
  asg <- attr(X, "assign")
  nsub <- nlevels(d$subj); N <- nrow(d); pfix <- ncol(X)
  n_ab <- if (interaction) (nA - 1) * (nB - 1) else 0
  within_df <- if (both) N - (nsub + pfix - 1) else N - (nsub + (nB - 1) + n_ab)
  a_df2 <- if (both) within_df else nsub - nA
  wald <- function(term, df2, tag) {
    idx <- which(asg == term); bb <- b[idx]; VV <- V[idx, idx, drop = FALSE]
    fv <- as.numeric(t(bb) %*% solve(VV, bb)) / length(idx)
    v[[paste0("f.", tag)]] <<- fv; v[[paste0("df.", tag)]] <<- length(idx); v[[paste0("dfd.", tag)]] <<- df2
    v[[paste0("p.", tag)]] <<- pf(fv, length(idx), df2, lower.tail = FALSE)
  }
  if (interaction) wald(3, within_df, "int")
  wald(2, within_df, "row")
  wald(1, a_df2, "col")
  # Precision attainable at a flat REML optimum (as for the one-way mixed model).
  dev <- lme4::lmer(fml, data = d, REML = TRUE, devFunOnly = TRUE,
                    control = lme4::lmerControl(check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore"))
  th <- unname(lme4::getME(fit, "theta")); rho_th <- 0
  if (th > 1e-8) {
    h <- 1e-3 * th; d0 <- dev(th); d2 <- (dev(th + h) - 2 * d0 + dev(th - h)) / h^2
    if (is.finite(d2) && d2 > 0) rho_th <- 2 * sqrt(2 * 1e-12 * abs(d0) / d2) / th
  }
  rho_res <- 1e3 * .Machine$double.eps * max(abs(d$raw)) / stats::sigma(fit)
  v[["__rel_tol"]] <- max(1e-6, rho_th, if (is.finite(rho_res)) rho_res else 0)
  v
}

ref_anova2 <- function(case) {
  p <- case$params; conf <- conf_of(p)
  if (!identical(p$rm %||% "none", "none")) return(ref_anova2_rm(case))
  cells <- case$table$cells
  a <- length(cells); b <- max(vapply(cells, length, 0L))
  ys <- c(); rf <- c(); cf <- c()
  keep_rows <- c()
  for (i in seq_len(a)) {
    any_v <- FALSE
    for (j in seq_len(b)) {
      x <- col_values(cells[[i]][[j]]); x <- x[!is.na(x)]
      if (length(x)) { ys <- c(ys, x); rf <- c(rf, rep(i, length(x))); cf <- c(cf, rep(j, length(x))); any_v <- TRUE }
    }
    if (any_v) keep_rows <- c(keep_rows, i)
  }
  if (length(keep_rows) < 2 || b < 2) stop("needs at least two rows and two data sets")
  R <- factor(rf); C <- factor(cf)
  interaction <- isTRUE(p$interaction %||% TRUE)
  old <- options(contrasts = c("contr.sum", "contr.poly")); on.exit(options(old))
  yc <- ys - mean(ys)  # centered: better conditioned with a large offset, same sums of squares
  fit <- if (interaction) lm(yc ~ R * C) else lm(yc ~ R + C)
  df_res <- fit$df.residual
  ss_tot <- sum((yc - mean(yc))^2)
  v <- list()
  terms <- if (interaction) c(row = "R", col = "C", int = "R:C") else c(row = "R", col = "C")
  # Sums of squares at the level of the rounding noise of the fit are zero (the rule
  # documented for Variance): data constant within cells have no residual variance.
  noise <- (64 * .Machine$double.eps)^2 * sum(ys^2)
  clean <- function(x) if (x <= noise) 0 else x
  rss_full <- clean(sum(residuals(fit)^2))
  at <- if (df_res > 0 && rss_full > 0) tryCatch(car::Anova(fit, type = 3), error = function(e) NULL) else NULL
  if (!is.null(at)) {
    for (tag in names(terms)) {
      tr <- terms[[tag]]
      ss <- clean(at[tr, "Sum Sq"]); df <- at[tr, "Df"]
      fv <- (ss / df) / (rss_full / df_res)
      v[[paste0("ss.", tag)]] <- ss; v[[paste0("df.", tag)]] <- df; v[[paste0("ms.", tag)]] <- ss / df
      v[[paste0("dfd.", tag)]] <- df_res; v[[paste0("f.", tag)]] <- fv; v[[paste0("p.", tag)]] <- pf(fv, df, df_res, lower.tail = FALSE)
      v[[paste0("pct.", tag)]] <- 100 * ss / ss_tot
    }
    v$ss.resid <- rss_full; v$df.resid <- df_res; v$ms.resid <- rss_full / df_res
  } else {
    # Type III sums of squares by model comparison (no residual degree of freedom, or a
    # residual sum of squares car::Anova takes for zero).
    X <- model.matrix(fit); asg <- attr(X, "assign"); labs <- attr(stats::terms(fit), "term.labels")
    ms_res <- if (df_res > 0) rss_full / df_res else NaN
    for (tag in names(terms)) {
      idx <- which(labs == terms[[tag]])
      X0 <- X[, asg != idx, drop = FALSE]
      f0 <- lm.fit(X0, yc)
      ss <- max(0, clean(sum(f0$residuals^2)) - rss_full); df <- qr(X)$rank - f0$rank
      fv <- (ss / df) / ms_res
      v[[paste0("ss.", tag)]] <- ss; v[[paste0("df.", tag)]] <- df; v[[paste0("ms.", tag)]] <- ss / df
      if (df_res > 0) { v[[paste0("dfd.", tag)]] <- df_res; v[[paste0("f.", tag)]] <- fv }
      v[[paste0("p.", tag)]] <- if (df_res > 0) pf(fv, df, df_res, lower.tail = FALSE) else NaN
      v[[paste0("pct.", tag)]] <- 100 * ss / ss_tot
    }
    v$ss.resid <- rss_full; v$df.resid <- df_res; v$ms.resid <- ms_res
  }
  v$ss.total <- ss_tot; v$df.total <- length(ys) - 1
  mse <- if (df_res > 0) rss_full / df_res else NaN
  comparisons <- p$comparisons %||% "within_rows"
  test <- p$mc_test %||% "sidak"
  rows_t <- titles_of(case$table$rows %||% paste("Row", seq_len(a)), a)
  if (is.null(case$table$rows)) rows_t <- paste("Row", seq_len(a))
  cols_t <- titles_of(case$table$titles, b)
  # Group statistics of the comparisons on the values minus a common value (exact for values
  # near it): the differences of the means keep their digits with a large common offset.
  cellv <- function(i, j) { x <- col_values(cells[[i]][[j]]); x[!is.na(x)] - ys[1] }
  fams <- list()
  stats_of <- function(groups) list(m = vapply(groups, mean, 0), n = vapply(groups, length, 0),
                                    v = vapply(groups, function(x) if (length(x) > 1) var(x) else NaN, 0))
  if (comparisons == "within_rows") {
    for (i in keep_rows) {
      gr <- lapply(seq_len(b), function(j) cellv(i, j))
      if (any(vapply(gr, length, 0) < 1)) next
      fams[[length(fams) + 1]] <- list(title = rows_t[i], g = gr, names = cols_t)
    }
  } else if (comparisons == "within_cols") {
    for (j in seq_len(b)) {
      gr <- lapply(keep_rows, function(i) cellv(i, j))
      if (any(vapply(gr, length, 0) < 1)) next
      fams[[length(fams) + 1]] <- list(title = cols_t[j], g = gr, names = rows_t[keep_rows])
    }
  } else if (comparisons %in% c("main_cols", "main_rows")) {
    gr <- if (comparisons == "main_cols") lapply(seq_len(b), function(j) unlist(lapply(keep_rows, function(i) cellv(i, j))))
          else lapply(keep_rows, function(i) unlist(lapply(seq_len(b), function(j) cellv(i, j))))
    fams[[1]] <- list(title = "Main effect", g = gr, names = if (comparisons == "main_cols") cols_t else rows_t[keep_rows])
  }
  results <- list()
  for (fam in fams) {
    s <- stats_of(fam$g); kk <- length(fam$g)
    pr <- t(combn(kk, 2))
    f <- mc_family(s$m, s$n, s$v, pr, mse, df_res, test, conf)
    results[[length(results) + 1]] <- list(fam = fam, pr = pr, f = f)
  }
  if (identical(p$family, "all") && length(results) > 1) {
    method <- switch(test, bonferroni = "bonferroni", holm_sidak = "holm_sidak", hochberg = "hochberg", fisher = "none",
                     fdr_bky = "fdr_bky", fdr_bh = "fdr_bh", fdr_by = "fdr_by", "sidak")
    all_p <- unlist(lapply(results, function(r) r$f$p_raw))
    adj <- adjust_p(all_p, method); pos <- 0
    for (r in seq_along(results)) {
      m <- length(results[[r]]$f$p_raw)
      results[[r]]$f$p_adj <- adj[pos + seq_len(m)]; pos <- pos + m
    }
  }
  for (r in results) {
    labels <- paste0(r$fam$names[r$pr[, 1]], "-", r$fam$names[r$pr[, 2]])
    r$f$has_ci <- TRUE
    if (!(test %in% c("tukey", "bonferroni", "sidak", "fisher", "dunnett", "dunnett_t3", "games_howell"))) {
      r$f$lo <- rep(NaN, length(labels)); r$f$hi <- rep(NaN, length(labels))
    }
    v <- put_family(v, r$f, labels, prefix = paste0(r$fam$title, ":"), details = FALSE)
  }
  v
}

# ------------------------------------------------------------------------------- correlation

ref_correlation <- function(case) {
  p <- case$params; conf <- conf_of(p); alt <- alt_of(p$tail)
  method <- p$method %||% "pearson"
  spear <- identical(method, "spearman")
  kend <- identical(method, "kendall")
  one <- function(x, y) {
    ok <- is.finite(x) & is.finite(y); x <- x[ok]; y <- y[ok]; n <- length(x)
    if (n < 3) return(NULL)
    if (sd(x) == 0 || sd(y) == 0) return(NULL)
    if (kend) {
      exact <- (n < 50L) && !anyDuplicated(x) && !anyDuplicated(y)
      ct <- suppressWarnings(cor.test(x, y, method = "kendall", exact = exact, alternative = alt))
      counts <- vapply(seq_len(n), function(i) {
        sx <- sign(x[i] - x); sy <- sign(y[i] - y); pr <- sx * sy
        c(sum(pr > 0), sum(pr < 0), sum(sx == 0), sum(sy == 0))
      }, numeric(4))
      c_i <- counts[1, ]; d_i <- counts[2, ]; rk <- counts[3, ]; ck <- counts[4, ]
      dr <- n * n - sum(rk); dc <- n * n - sum(ck)
      denom <- sqrt(dr * dc)
      tau <- max(-1, min(1, (sum(c_i) - sum(d_i)) / denom))
      g <- 2 * (c_i - d_i) / denom - tau * ((n - rk) / dr + (n - ck) / dc)
      se <- sqrt(max(0, sum(g^2)))
      zc <- qnorm(0.5 + conf / 2)
      ci <- pmax(-1, pmin(1, tau + c(-1, 1) * zc * se))
      return(list(r = tau, se = se, p = ct$p.value, lo = ci[1], hi = ci[2],
                  concordant = sum(c_i) / 2, discordant = sum(d_i) / 2, n = n))
    }
    ct <- if (spear) suppressWarnings(cor.test(x, y, method = "spearman", exact = FALSE, alternative = alt))
          else cor.test(x, y, alternative = alt)
    r <- max(-1, min(1, unname(ct$estimate)))
    # A perfect (rank) correlation computed as 1 − ε by rounding is 1: no Fisher interval.
    if (abs(abs(r) - 1) < 1e-13) r <- sign(r)
    ci <- c(NaN, NaN)
    if (n > 3 && abs(r) < 1) {
      if (!spear) ci <- cor.test(x, y, conf.level = conf)$conf.int
      else { z <- atanh(r); se <- 1 / sqrt(n - 3); zc <- qnorm(0.5 + conf / 2); ci <- tanh(c(z - zc * se, z + zc * se)) }
    }
    list(r = r, p = ct$p.value, lo = ci[1], hi = ci[2], n = n)
  }
  v <- list()
  if (identical(case$table$kind, "xy")) {
    x <- col_values(case$table$x)
    ys <- case$table$y; k <- length(ys); tt <- titles_of(case$table$titles, k)
    for (d in seq_len(k)) {
      rows <- ys[[d]]
      y <- vapply(seq_along(x), function(i) {
        if (i > length(rows)) return(NA_real_)
        vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
        if (length(vv)) mean(vv) else NA_real_
      }, 0)
      res <- one(x, y); nm <- tt[d]
      if (is.null(res)) next
      v[[paste0("r.", nm)]] <- res$r; v[[paste0("ci_lo.", nm)]] <- res$lo; v[[paste0("ci_hi.", nm)]] <- res$hi
      if (kend) {
        v[[paste0("se.", nm)]] <- res$se
        v[[paste0("concordant.", nm)]] <- res$concordant
        v[[paste0("discordant.", nm)]] <- res$discordant
      } else {
        v[[paste0("r2.", nm)]] <- res$r^2
      }
      v[[paste0("p.", nm)]] <- res$p; v[[paste0("n.", nm)]] <- res$n
    }
    return(v)
  }
  cols <- columns_of(case); k <- length(cols); tt <- titles_of(case$table$titles, k)
  if (k < 2) stop("correlation needs at least two variables")
  if (identical(p$missing, "listwise")) {
    keep <- stats::complete.cases(do.call(cbind, cols))
    cols <- lapply(cols, function(x) x[keep])
  }
  for (i in seq_len(k - 1)) for (j in (i + 1):k) {
    res <- one(cols[[i]], cols[[j]]); key <- paste0(tt[i], "-", tt[j])
    if (is.null(res)) { for (q in c("r", "p", "ci_lo", "ci_hi")) v[[paste0(q, ".", key)]] <- NaN; next }
    v[[paste0("r.", key)]] <- res$r; v[[paste0("p.", key)]] <- res$p
    v[[paste0("ci_lo.", key)]] <- res$lo; v[[paste0("ci_hi.", key)]] <- res$hi
  }
  v
}

# ------------------------------------------------------------------------------- partial correlation

ref_partial_corr <- function(case) {
  p <- case$params; conf <- conf_of(p); alt <- alt_of(p$tail)
  use_spearman <- identical(p$method, "spearman")
  vars <- case$table$vars
  xi <- as.integer(p$x %||% 0) + 1L
  yi <- as.integer(p$y %||% 1) + 1L
  ctrl_raw <- p$controls
  if (is.null(ctrl_raw) || length(ctrl_raw) == 0L) {
    zi <- setdiff(seq_along(vars), c(xi, yi))
  } else {
    zi <- unique(as.integer(unlist(ctrl_raw)) + 1L)
  }
  if (length(zi) < 1L) stop("partial correlation needs at least one control variable")
  x_all <- col_values(vars[[xi]]$values)
  y_all <- col_values(vars[[yi]]$values)
  Z_list <- lapply(zi, function(j) col_values(vars[[j]]$values))
  M <- do.call(cbind, c(list(x_all, y_all), Z_list))
  ok <- stats::complete.cases(M)
  M <- M[ok, , drop = FALSE]
  n <- nrow(M)
  if (n < 4L) stop("at least 4 complete rows are needed for a partial correlation")
  x <- M[, 1]; y <- M[, 2]; Z <- M[, -(1:2), drop = FALSE]
  if (sd(x) == 0 || sd(y) == 0) stop("one variable has zero variance")

  ct_s <- if (use_spearman) suppressWarnings(cor.test(x, y, method = "spearman", exact = FALSE, alternative = alt))
          else cor.test(x, y, alternative = alt)
  r_simple <- max(-1, min(1, unname(ct_s$estimate)))
  if (abs(abs(r_simple) - 1) < 1e-13) r_simple <- sign(r_simple)
  ci_s <- c(NaN, NaN)
  if (n > 3L && abs(r_simple) < 1) {
    half_s <- qnorm(0.5 + conf / 2) / sqrt(n - 3)
    ci_s <- tanh(atanh(r_simple) + c(-1, 1) * half_s)
  }

  if (use_spearman) {
    x <- rank(x, ties.method = "average")
    y <- rank(y, ties.method = "average")
    Z <- apply(Z, 2, rank, ties.method = "average")
  }
  xc <- x - mean(x); yc <- y - mean(y)
  norm_x <- sqrt(sum(xc^2)); norm_y <- sqrt(sum(yc^2))
  Zc <- sweep(Z, 2, colMeans(Z), "-")
  norms <- sqrt(colSums(Zc^2))
  keep_nz <- norms > 0
  if (!any(keep_nz)) stop("control variables have zero variance")
  Zc <- sweep(Zc[, keep_nz, drop = FALSE], 2, norms[keep_nz], "/")
  qf <- qr(Zc, tol = 1e-9)
  q <- qf$rank
  if (q < 1L) stop("control variables have zero variance")
  if (n <= q + 2L) stop("not enough complete rows for independent control variables")
  Z_ind <- Zc[, qf$pivot[seq_len(q)], drop = FALSE]
  rx <- stats::lm(xc ~ Z_ind + 0)$residuals
  rx <- stats::lm(rx ~ Z_ind + 0)$residuals
  ry <- stats::lm(yc ~ Z_ind + 0)$residuals
  ry <- stats::lm(ry ~ Z_ind + 0)$residuals
  tol <- 1e-9
  if (sqrt(sum(rx^2)) <= tol * norm_x || sqrt(sum(ry^2)) <= tol * norm_y) {
    stop("X or Y is completely explained by the control variables")
  }

  r_part <- max(-1, min(1, cor(rx, ry)))
  if (abs(abs(r_part) - 1) < 1e-13) r_part <- sign(r_part)
  df <- n - 2 - q
  t_part <- if (abs(r_part) >= 1) sign(r_part) * Inf else r_part * sqrt(df / (1 - r_part^2))
  p_part <- switch(alt,
    greater = stats::pt(t_part, df, lower.tail = FALSE),
    less = stats::pt(t_part, df, lower.tail = TRUE),
    2 * stats::pt(-abs(t_part), df)
  )
  ci_p <- c(NaN, NaN)
  if (n > q + 3L && abs(r_part) < 1) {
    half_p <- qnorm(0.5 + conf / 2) / sqrt(n - 3 - q)
    ci_p <- tanh(atanh(r_part) + c(-1, 1) * half_p)
  }
  list(
    r = r_part, r2 = r_part^2, ci_lo = ci_p[1], ci_hi = ci_p[2],
    t = t_part, df = df, p = p_part,
    r_simple = r_simple, ci_simple_lo = ci_s[1], ci_simple_hi = ci_s[2],
    p_simple = ct_s$p.value, n = n, rank_z = q, dropped_z = length(zi) - q
  )
}

# ------------------------------------------------------------------------------- linear regression

runs_p <- function(res) {
  s <- res[res != 0 & is.finite(res)] > 0
  n1 <- sum(s); n2 <- length(s) - n1
  if (n1 == 0 || n2 == 0) return(NaN)
  runs <- 1 + sum(s[-1] != s[-length(s)])
  tot <- choose(n1 + n2, n1)
  pr <- function(r) {
    if (r %% 2 == 0) { k <- r / 2; 2 * choose(n1 - 1, k - 1) * choose(n2 - 1, k - 1) / tot }
    else { k <- (r - 1) / 2; (choose(n1 - 1, k) * choose(n2 - 1, k - 1) + choose(n1 - 1, k - 1) * choose(n2 - 1, k)) / tot }
  }
  min(1, sum(vapply(2:runs, pr, 0)))
}

ref_linear <- function(case) {
  p <- case$params; conf <- conf_of(p); alpha <- as.numeric(p$alpha %||% 0.05)
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  tt <- titles_of(case$table$titles, k)
  means <- identical(p$replicates, "mean")
  point <- identical(p$force, "point"); x0 <- as.numeric(p$x0 %||% 0); y0 <- as.numeric(p$y0 %||% 0)
  needed <- if (point) 2 else 3
  sets <- list()
  for (d in seq_len(k)) {
    xx <- c(); yy <- c(); rows <- ys[[d]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (!length(vv)) next
      if (means) { xx <- c(xx, x[i]); yy <- c(yy, mean(vv)) } else { xx <- c(xx, rep(x[i], length(vv))); yy <- c(yy, vv) }
    }
    if (length(xx) >= needed) sets[[tt[d]]] <- list(x = xx, y = yy)
  }
  if (!length(sets)) stop("each data set needs enough XY points")
  v <- list()
  for (nm in names(sets)) {
    xx <- sets[[nm]]$x; yy <- sets[[nm]]$y; n <- length(xx)
    put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
    if (point) {
      if (sum((xx - x0)^2) <= 0) next
      fit <- lm(I(yy - y0) ~ 0 + I(xx - x0))
      b <- unname(coef(fit)[1]); se_b <- summary(fit)$coefficients[1, 2]; df <- n - 1
      a <- y0 - b * x0; se_a <- abs(x0) * se_b
      ss_res <- sum(residuals(fit)^2); f <- (b / se_b)^2
    } else {
      if (var(xx) <= 0) next
      # Fitted on centered X and Y (same line, better conditioned: with Y near 1e9, lm on
      # the raw data lost up to 4e-7 in F; the exact value was checked with fractions).
      xm <- mean(xx); ym <- mean(yy)
      fit <- lm(I(yy - ym) ~ I(xx - xm)); cf <- summary(fit)$coefficients
      b <- cf[2, 1]; se_b <- cf[2, 2]; df <- n - 2
      a <- ym + cf[1, 1] - b * xm; se_a <- sqrt(cf[1, 2]^2 + xm^2 * se_b^2)
      ss_res <- sum(residuals(fit)^2)
      f <- if (df > 0) anova(fit)[1, "F value"] else NaN
      # Sums of squares at the level of rounding noise are zero (documented rule): with Y
      # constant, the slope is 0 and F = 0 / 0 (lm's QR decomposition leaves rounding noise).
      noise <- (64 * .Machine$double.eps)^2 * sum(yy^2)
      ss_reg <- sum((fitted(fit) + ym - mean(yy))^2)
      if (ss_res <= noise || ss_reg <= noise) {
        sxx <- sum((xx - mean(xx))^2)
        if (ss_reg <= noise) { ss_reg <- 0; b <- 0; a <- mean(yy) }
        if (ss_res <= noise) ss_res <- 0
        s2 <- ss_res / df
        se_b <- sqrt(s2 / sxx); se_a <- sqrt(s2 * (1 / n + mean(xx)^2 / sxx)); f <- ss_reg / s2
      }
    }
    tc <- qt(0.5 + conf / 2, df)
    ss_tot <- sum((yy - mean(yy))^2)
    if (ss_tot <= (64 * .Machine$double.eps)^2 * sum(yy^2)) ss_tot <- 0
    put("slope", b); put("intercept", a); put("x_intercept", -a / b)
    put("se_slope", se_b); put("se_intercept", se_a)
    put("ci_slope_lo", b - tc * se_b); put("ci_slope_hi", b + tc * se_b)
    put("ci_intercept_lo", a - tc * se_a); put("ci_intercept_hi", a + tc * se_a)
    put("r2", if (ss_tot > 0) 1 - ss_res / ss_tot else NaN); put("syx", sqrt(ss_res / df))
    put("f", f); put("dfd", df); put("p", pf(f, 1, df, lower.tail = FALSE))
    if (isTRUE(p$runs_test)) {
      o <- order(xx)
      put("runs_p", runs_p((yy - (a + b * xx))[o]))
    }
    put("n", n); put("n_x", length(unique(xx)))
  }
  if (isTRUE(p$compare) && length(sets) >= 2 && !point) {
    X <- unlist(lapply(sets, `[[`, "x")); Y <- unlist(lapply(sets, `[[`, "y"))
    noise <- (64 * .Machine$double.eps)^2 * sum((Y - Y[1])^2)
    X <- X - mean(X); Y <- Y - mean(Y)
    G <- factor(rep(seq_along(sets), vapply(sets, function(s) length(s$x), 0L)))
    m_sep <- lm(Y ~ X * G); m_com <- lm(Y ~ X + G); m_one <- lm(Y ~ X)
    # Documented rule: sums of squares at the level of the rounding noise are zero (F
    # infinite, or undefined when the tested difference is zero too); the intercepts are
    # compared unless the slopes differ significantly.
    clean <- function(x) if (x <= noise) 0 else x
    ss_sep <- clean(deviance(m_sep)); ss_com <- clean(deviance(m_com)); ss_one <- clean(deviance(m_one))
    k <- nlevels(G); N <- length(Y)
    f_of <- function(num, df1, den, df2) (clean(num) / df1) / (den / df2)
    p_of <- function(f, df1, df2) if (is.nan(f)) NaN else pf(f, df1, df2, lower.tail = FALSE)
    f1 <- f_of(ss_com - ss_sep, k - 1, ss_sep, N - 2 * k)
    v$slopes_f <- f1; v$slopes_df1 <- k - 1; v$slopes_df2 <- N - 2 * k; v$slopes_p <- p_of(f1, k - 1, N - 2 * k)
    if (!isTRUE(v$slopes_p < alpha)) {
      f2 <- f_of(ss_one - ss_com, k - 1, ss_com, N - k - 1)
      v$intercepts_f <- f2; v$intercepts_df1 <- k - 1; v$intercepts_df2 <- N - k - 1
      v$intercepts_p <- p_of(f2, k - 1, N - k - 1)
      v$pooled_slope <- unname(coef(m_com)["X"])
    }
  }
  v
}

# ------------------------------------------------------------------------------- ANCOVA
# One data set per group, the covariate in X. The effects are tested by anova() with the
# effect entered last (Type II = Type III sums of squares, the model having no interaction),
# the adjusted means and their contrasts come from emmeans. Everything is fitted on values
# centered on their means (same tests, better conditioned).
ref_ancova <- function(case) {
  p <- case$params; conf <- conf_of(p)
  x <- col_values(case$table$x); ys <- case$table$y
  tt <- titles_of(case$table$titles, length(ys))
  means <- identical(p$replicates, "mean")
  sets <- list()
  for (d in seq_along(ys)) {
    xx <- c(); yy <- c(); rows <- ys[[d]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (!length(vv)) next
      if (means) vv <- mean(vv)
      xx <- c(xx, rep(x[i], length(vv))); yy <- c(yy, vv)
    }
    if (length(xx)) sets[[tt[d]]] <- list(x = xx, y = yy, d = d)
  }
  k <- length(sets)
  if (k < 2) stop("at least two groups are needed")
  ns <- vapply(sets, function(s) length(s$x), 0L); N <- sum(ns)
  if (any(ns < 2)) stop("each group needs two points")
  if (N - k - 1 < 1) stop("no residual degree of freedom")
  if (all(vapply(sets, function(s) length(unique(s$x)) == 1, TRUE))) stop("constant covariate")
  X <- unlist(lapply(sets, `[[`, "x"), use.names = FALSE)
  Y <- unlist(lapply(sets, `[[`, "y"), use.names = FALSE)
  G <- factor(rep(names(sets), ns), levels = names(sets))
  # Documented rule: sums of squares at the level of the rounding noise are zero.
  noise <- (64 * .Machine$double.eps)^2 * sum(Y^2)
  clean <- function(s) if (s <= noise) 0 else s
  xm <- mean(X); ym <- mean(Y); Xc <- X - xm; Yc <- Y - ym
  common <- lm(Yc ~ Xc + G)
  # One step of iterative refinement: the residuals, recomputed from the coefficients, are
  # fitted again, which gives back to the slope and to the residual sum of squares the digits
  # that lm() loses when the lines fit closely (checked against exact rational arithmetic).
  left <- as.vector(Yc - model.matrix(common) %*% coef(common)); again <- lm(left ~ Xc + G)
  df_res <- N - k - 1
  ss_res <- clean(deviance(again))
  f_of <- function(ss, df1, den, df2) (clean(ss) / df1) / (den / df2)
  p_of <- function(f, df1, df2) if (is.nan(f)) NaN else pf(f, df1, df2, lower.tail = FALSE)
  v <- list()
  # The covariate is tested on the deviations from the group means, which lm() would otherwise
  # form itself, with a loss of digits when the groups are far apart.
  Yw <- Yc - ave(Yc, G)
  ss <- c(group = anova(common)["G", "Sum Sq"],
          covariate = anova(lm(Yw ~ G + Xc))["Xc", "Sum Sq"])
  dfs <- c(group = k - 1, covariate = 1)
  for (e in names(ss)) {
    key <- if (e == "group") "group" else "cov"
    f <- f_of(ss[[e]], dfs[[e]], ss_res, df_res)
    v[[paste0(key, "_f")]] <- f
    v[[paste0(key, "_df1")]] <- dfs[[e]]; v[[paste0(key, "_df2")]] <- df_res
    v[[paste0(key, "_p")]] <- p_of(f, dfs[[e]], df_res)
    v[[paste0(key, "_eta2")]] <- clean(ss[[e]]) / (clean(ss[[e]]) + ss_res)
    v[[paste0("ss.", e)]] <- clean(ss[[e]]); v[[paste0("df.", e)]] <- dfs[[e]]
    v[[paste0("ms.", e)]] <- clean(ss[[e]]) / dfs[[e]]
  }
  ss_tot <- clean(sum((Y - mean(Y))^2))
  v$ss.residual <- ss_res; v$df.residual <- df_res; v$ms.residual <- ss_res / df_res
  v$ss.total <- ss_tot; v$df.total <- N - 1
  b <- if (clean(ss[["covariate"]]) == 0) 0 else unname(coef(common)["Xc"] + coef(again)["Xc"])
  se_b <- if (ss_res == 0) 0 else summary(common)$coefficients["Xc", 2]
  tc <- qt(0.5 + conf / 2, df_res)
  v$slope <- b; v$se_slope <- se_b
  v$ci_slope_lo <- b - tc * se_b; v$ci_slope_hi <- b + tc * se_b
  # One line per group: the slope of a group whose covariate is constant is not estimated.
  separate <- lm(left ~ Xc * G); s <- anova(separate)
  if ("Xc:G" %in% rownames(s) && s["Xc:G", "Df"] >= 1 && df.residual(separate) >= 1) {
    df1 <- s["Xc:G", "Df"]; df2 <- df.residual(separate)
    f <- f_of(s["Xc:G", "Sum Sq"], df1, clean(deviance(separate)), df2)
    v$slopes_f <- f; v$slopes_df1 <- df1; v$slopes_df2 <- df2; v$slopes_p <- p_of(f, df1, df2)
  }
  v$r2 <- if (ss_tot > 0) 1 - ss_res / ss_tot else NaN
  v$syx <- sqrt(ss_res / df_res); v$groups <- k; v$n <- N
  at <- if (identical(p$at, "custom")) as.numeric(p$at_value) else xm
  v$at <- at
  emm <- emmeans::emmeans(common, "G", at = list(Xc = at - xm))
  e <- as.data.frame(summary(emm, level = conf))
  for (i in seq_len(k)) {
    put <- function(key, val) v[[paste0(key, ".", names(sets)[i])]] <<- val
    xx <- sets[[i]]$x; yy <- sets[[i]]$y
    se <- if (ss_res == 0) 0 else e$SE[i]
    put("n", ns[[i]]); put("mean_x", mean(xx)); put("mean_y", mean(yy))
    put("adj", ym + e$emmean[i]); put("adj_se", se)
    put("adj_lo", ym + e$emmean[i] - tc * se); put("adj_hi", ym + e$emmean[i] + tc * se)
    put("slope_alone", if (length(unique(xx)) == 1) NaN
                       else unname(coef(lm(I(yy - mean(yy)) ~ I(xx - mean(xx))))[2]))
  }
  comparisons <- p$comparisons %||% "all"
  if (comparisons != "none") {
    test <- p$mc_test %||% "tukey"
    if (comparisons == "control") {
      origin <- vapply(sets, function(s) s$d, 0L)
      ctl <- match(as.integer(p$control %||% 0) + 1L, origin); if (is.na(ctl)) ctl <- 1L
      pr <- cbind(ctl, setdiff(seq_len(k), ctl))
      if (test == "tukey") test <- "sidak"
    } else pr <- t(combn(k, 2))
    weights <- lapply(seq_len(nrow(pr)), function(r) {
      w <- numeric(k); w[pr[r, 1]] <- 1; w[pr[r, 2]] <- -1; w
    })
    ct <- as.data.frame(summary(emmeans::contrast(emm, weights, adjust = "none")))
    se <- if (ss_res == 0) rep(0, nrow(pr)) else ct$SE
    # The rule of the noise applies to the sum of squares of each difference, d^2 / l'(X'X)^-1 l.
    L <- cbind(0, 0, diag(k)[, -1, drop = FALSE]); L[, 1] <- 1
    l <- L[pr[, 1], , drop = FALSE] - L[pr[, 2], , drop = FALSE]
    unscaled <- rowSums((l %*% summary(common)$cov.unscaled) * l)
    d <- vapply(seq_len(nrow(pr)), function(i) {
      if (clean(ct$estimate[i]^2 / unscaled[i]) == 0) 0 else ct$estimate[i]
    }, 0)
    fam <- mc_contrasts(d, se, rep(df_res, nrow(pr)), k, test, conf)
    t_ratio <- d / se
    fam$se <- se; fam$df <- rep(df_res, nrow(pr)); fam$p_raw <- 2 * pt(-abs(t_ratio), df_res)
    fam$stat <- if (test == "tukey") abs(t_ratio) * sqrt(2) else t_ratio
    v <- put_family(v, fam, paste0(names(sets)[pr[, 1]], "-", names(sets)[pr[, 2]]))
  }
  v
}

# ------------------------------------------------------------------------------- contingency

prop_ci <- function(x, n, conf, method) {
  if (n <= 0) return(c(NaN, NaN, NaN))
  p <- x / n
  ci <- switch(method,
    exact = binom.test(x, n, conf.level = conf)$conf.int,
    wald = { z <- qnorm(0.5 + conf / 2); h <- z * sqrt(p * (1 - p) / n); c(max(0, p - h), min(1, p + h)) },
    suppressWarnings(prop.test(x, n, conf.level = conf, correct = FALSE)$conf.int))
  c(p, ci[1], ci[2])
}

ref_contingency <- function(case) {
  p <- case$params; conf <- conf_of(p); alt <- alt_of(p$tail)
  m <- do.call(rbind, lapply(case$table$counts, as.numeric))
  if (nrow(m) < 2 || ncol(m) < 2) stop("enter counts in at least two rows and two columns")
  if (any(m < 0) || any(m != round(m))) stop("contingency tables must contain counts")
  is22 <- nrow(m) == 2 && ncol(m) == 2
  test <- p$test %||% "auto"
  if (test == "auto") test <- if (is22) "fisher" else "chi"
  v <- list()
  if (test == "fisher") {
    if (is22) {
      v$p <- fisher.test(m, alternative = alt)$p.value
    } else {
      if (sum(m) <= 0) stop("table is empty")
      keep_r <- rowSums(m) > 0; keep_c <- colSums(m) > 0
      if (sum(keep_r) < 2 || sum(keep_c) < 2) {
        v$p <- 1.0
      } else {
        sub <- m[keep_r, keep_c, drop = FALSE]
        if (nrow(sub) == 2 && ncol(sub) == 2) {
          v$p <- fisher.test(sub, alternative = "two.sided")$p.value
        } else {
          exact_p <- if (sum(sub) <= 150 && length(sub) <= 12) {
            tryCatch(fisher.test(sub, workspace = 2e6)$p.value, error = function(e) NULL)
          } else NULL
          if (!is.null(exact_p)) {
            v$p <- exact_p
          } else {
            set.seed(20260400)
            pv <- fisher.test(sub, simulate.p.value = TRUE, B = 50000)$p.value
            v$p <- pv
            v[["__abs_tol.p"]] <- 6 * sqrt(max(pv * (1 - pv), 0) / 50000) + 6 / 50001
          }
        }
      }
    }
  } else if (test == "trend") {
    # As documented: at least three ordered rows and exactly two columns.
    if (nrow(m) < 3 || ncol(m) != 2) stop("trend test needs at least 3 ordered rows and 2 columns")
    # Documented refusals: an empty table, and a zero variance of the statistic (no event,
    # only events, or every subject in one row), where prop.trend.test gives NA or an error.
    ni <- rowSums(m); N <- sum(ni); sc <- seq_len(nrow(m))
    if (N <= 0) stop("table is empty")
    pb <- sum(m[, 1]) / N
    if (!isTRUE(pb * (1 - pb) * (sum(ni * sc^2) - sum(ni * sc)^2 / N) > 0)) stop("no variability")
    pt <- suppressWarnings(prop.trend.test(m[, 1], rowSums(m)))
    v$chi2 <- unname(pt$statistic); v$p <- pt$p.value
  } else {
    # Rows and columns with a zero total carry no information: the test is computed on the
    # others (their expected counts are 0).
    keep_r <- rowSums(m) > 0; keep_c <- colSums(m) > 0
    if (sum(keep_r) < 2 || sum(keep_c) < 2) stop("at least two rows and two columns need a nonzero total")
    ct <- suppressWarnings(chisq.test(m[keep_r, keep_c, drop = FALSE], correct = (test == "chi_yates")))
    v$chi2 <- unname(ct$statistic); v$df <- unname(ct$parameter); v$p <- ct$p.value
    ex <- outer(rowSums(m), colSums(m)) / sum(m)
    for (i in seq_len(nrow(m))) for (j in seq_len(ncol(m))) v[[paste0("expected.", i, ".", j)]] <- ex[i, j]
  }
  if (is22) {
    a <- m[1, 1]; b <- m[1, 2]; c <- m[2, 1]; d <- m[2, 2]; z <- qnorm(0.5 + conf / 2)
    effect <- p$effect %||% "rr"
    or_ci <- function() {
      aa <- c(a, b, c, d); if (any(aa == 0)) aa <- aa + 0.5
      lor <- log(aa[1] * aa[4] / (aa[2] * aa[3])); se <- sqrt(sum(1 / aa))
      exp(c(lor - z * se, lor + z * se))
    }
    if (effect == "or") {
      or <- (a * d) / (b * c); ci <- or_ci()
      v$or <- or; v$or_ci_lo <- ci[1]; v$or_ci_hi <- ci[2]
      v$or_inv <- 1 / or; v$or_inv_ci_lo <- 1 / ci[2]; v$or_inv_ci_hi <- 1 / ci[1]
    } else if (effect == "diag") {
      method <- p$ci_method %||% "wilson"
      for (it in list(list("sens", a, a + c), list("spec", d, b + d), list("ppv", a, a + b), list("npv", d, c + d))) {
        r <- prop_ci(it[[2]], it[[3]], conf, method)
        v[[it[[1]]]] <- r[1]; v[[paste0(it[[1]], "_ci_lo")]] <- r[2]; v[[paste0(it[[1]], "_ci_hi")]] <- r[3]
      }
      v$lr <- (a / (a + c)) / (1 - d / (b + d))
    } else {
      p1 <- a / (a + b); p2 <- c / (c + d); rr <- p1 / p2
      if (a > 0 && c > 0) {
        se <- sqrt(1 / a - 1 / (a + b) + 1 / c - 1 / (c + d))
        ci <- exp(log(rr) + c(-1, 1) * z * se)
      } else ci <- c(NaN, NaN)
      v$rr <- rr; v$rr_ci_lo <- ci[1]; v$rr_ci_hi <- ci[2]
      v$rr_inv <- 1 / rr; v$rr_inv_ci_lo <- 1 / ci[2]; v$rr_inv_ci_hi <- 1 / ci[1]
      dci <- DescTools::BinomDiffCI(a, a + b, c, c + d, conf.level = conf, method = "score")
      v$rd <- p1 - p2; v$rd_ci_lo <- max(-1, dci[1, "lwr.ci"]); v$rd_ci_hi <- min(1, dci[1, "upr.ci"])
      v$nnt <- 1 / abs(p1 - p2)
      or <- (a * d) / (b * c); oci <- or_ci()
      v$or <- or; v$or_ci_lo <- oci[1]; v$or_ci_hi <- oci[2]
    }
  }
  v
}

# ------------------------------------------------------------------------------- survival

ref_survival <- function(case) {
  p <- case$params; conf <- conf_of(p)
  groups <- case$table$groups; k0 <- length(groups); tt <- titles_of(case$table$titles, k0)
  gl <- list()
  for (g in seq_len(k0)) {
    tm <- as.numeric(unlist(groups[[g]]$time)); ev <- as.numeric(unlist(groups[[g]]$event))
    if (length(tm)) gl[[tt[g]]] <- list(time = tm, event = ev)
  }
  if (!length(gl)) stop("no survival data")
  if (any(unlist(lapply(gl, `[[`, "time")) < 0)) stop("survival times cannot be negative")
  v <- list(); bands <- p$errors %||% "none"; z <- qnorm(0.5 + conf / 2)
  for (nm in names(gl)) {
    d <- gl[[nm]]
    fit <- survival::survfit(survival::Surv(d$time, d$event) ~ 1, conf.type = "log-log", conf.int = conf)
    s <- fit$surv; tms <- fit$time; ne <- fit$n.event
    se_s <- s * fit$std.err
    gw <- cumsum(ifelse(fit$n.risk > ne, ne / (fit$n.risk * (fit$n.risk - ne)), 0))
    for (i in seq_along(tms)) {
      v[[paste0("km_t.", nm, ".", i)]] <- tms[i]; v[[paste0("km_s.", nm, ".", i)]] <- s[i]
      if (bands != "none") {
        if (bands == "se") { lo <- s[i] - se_s[i]; hi <- s[i] + se_s[i] }
        else if (s[i] > 0 && s[i] < 1) { lo <- fit$lower[i]; hi <- fit$upper[i] }
        else { lo <- s[i]; hi <- s[i] }
        if (!is.finite(se_s[i]) && bands == "se") { lo <- s[i] - s[i] * sqrt(gw[i]); hi <- s[i] + s[i] * sqrt(gw[i]) }
        v[[paste0("km_lo.", nm, ".", i)]] <- min(1, max(0, lo)); v[[paste0("km_hi.", nm, ".", i)]] <- min(1, max(0, hi))
      }
    }
    lower <- ifelse(s > 0 & s < 1, fit$lower, s); upper <- ifelse(s > 0 & s < 1, fit$upper, s)
    # A survival within 1e-9 of 50 % counts as 50 % (documented rule; the products round).
    first_below <- function(curve) { i <- which(curve <= 0.5 + 1e-9 & ne > 0); if (length(i)) tms[i[1]] else NA }
    med <- first_below(s); lo <- first_below(lower); hi <- first_below(upper)
    v[[paste0("median.", nm)]] <- if (is.na(med)) NaN else med
    if (is.na(lo)) { v[[paste0("median_ci_lo.", nm)]] <- NaN; v[[paste0("median_ci_hi.", nm)]] <- NaN }
    else { v[[paste0("median_ci_lo.", nm)]] <- lo; v[[paste0("median_ci_hi.", nm)]] <- if (is.na(hi)) Inf else hi }
    v[[paste0("n.", nm)]] <- length(d$time); v[[paste0("events.", nm)]] <- sum(d$event == 1)
    v[[paste0("censored.", nm)]] <- sum(d$event == 0)
  }
  k <- length(gl)
  if (k >= 2) {
    time <- unlist(lapply(gl, `[[`, "time")); status <- unlist(lapply(gl, `[[`, "event"))
    grp <- factor(rep(names(gl), vapply(gl, function(d) length(d$time), 0L)), levels = names(gl))
    sd <- survival::survdiff(survival::Surv(time, status) ~ grp)
    # Degrees of freedom: groups with expected events, minus 1 (as print.survdiff counts them).
    dfe <- max(0, sum(sd$exp > 0) - 1)  # 0 without any expected event: no test (documented)
    v$lr_chi2 <- sd$chisq; v$lr_df <- dfe; v$lr_p <- if (dfe > 0) pchisq(sd$chisq, dfe, lower.tail = FALSE) else NaN
    for (i in seq_len(k)) { v[[paste0("obs.", names(gl)[i])]] <- sd$obs[i]; v[[paste0("exp.", names(gl)[i])]] <- sd$exp[i] }
    if (k >= 3) {
      sc <- seq_len(k); num <- sum(sc * (sd$obs - sd$exp)); den <- as.numeric(t(sc) %*% sd$var %*% sc)
      if (den > 0) { v$trend_chi2 <- num^2 / den; v$trend_df <- 1; v$trend_p <- pchisq(num^2 / den, 1, lower.tail = FALSE) }
    }
    # Gehan-Breslow-Wilcoxon: weights = number at risk, hypergeometric variance.
    et <- sort(unique(time[status == 1]))
    O <- rep(0, k); E <- rep(0, k); V <- matrix(0, k, k)
    for (t0 in et) {
      nj <- vapply(seq_len(k), function(g) sum(time[grp == names(gl)[g]] >= t0), 0)
      dj <- vapply(seq_len(k), function(g) sum(time[grp == names(gl)[g]] == t0 & status[grp == names(gl)[g]] == 1), 0)
      n <- sum(nj); dd <- sum(dj); w <- n
      O <- O + w * dj; E <- E + w * dd * nj / n
      if (n > 1) V <- V + w^2 * dd * (n - dd) / (n - 1) * (diag(nj / n) - outer(nj / n, nj / n))
    }
    mm <- k - 1; df <- (O - E)[seq_len(mm)]
    chi <- as.numeric(t(df) %*% MASS::ginv(V[seq_len(mm), seq_len(mm), drop = FALSE]) %*% df)
    v$gbw_chi2 <- chi; v$gbw_df <- dfe; v$gbw_p <- if (dfe > 0) pchisq(chi, dfe, lower.tail = FALSE) else NaN
    if (k == 2) {
      var1 <- sd$var[1, 1]
      if (var1 > 0 && all(sd$exp > 0)) {
        l <- (sd$obs[1] - sd$exp[1]) / var1
        v$hr_mh <- exp(l); v$hr_mh_ci_lo <- exp(l - z / sqrt(var1)); v$hr_mh_ci_hi <- exp(l + z / sqrt(var1))
        hr <- (sd$obs[1] / sd$exp[1]) / (sd$obs[2] / sd$exp[2]); se <- sqrt(1 / sd$exp[1] + 1 / sd$exp[2])
        v$hr_lr <- hr; v$hr_lr_ci_lo <- exp(log(hr) - z * se); v$hr_lr_ci_hi <- exp(log(hr) + z * se)
      }
    }
    if (isTRUE(p$pairwise) && k > 2) {
      prs <- t(combn(k, 2)); pv <- c(); labs <- c()
      for (r in seq_len(nrow(prs))) {
        sel <- grp %in% names(gl)[prs[r, ]]
        s2 <- tryCatch(survival::survdiff(survival::Surv(time[sel], status[sel]) ~ droplevels(grp[sel])), error = function(e) NULL)
        if (is.null(s2)) next
        d2 <- sum(s2$exp > 0) - 1
        pv <- c(pv, if (d2 > 0) pchisq(s2$chisq, d2, lower.tail = FALSE) else NaN)
        labs <- c(labs, paste0(names(gl)[prs[r, 1]], "-", names(gl)[prs[r, 2]]))
      }
      method <- switch(p$correction %||% "bonferroni", holm_sidak = "holm_sidak", hochberg = "hochberg", fdr_bky = "fdr_bky",
                       none = "none", "bonferroni")
      adj <- adjust_p(pv, method)
      for (r in seq_along(labs)) { v[[paste0("pw_p.", labs[r])]] <- pv[r]; v[[paste0("pw_padj.", labs[r])]] <- adj[r] }
    }
  }
  v
}

# ------------------------------------------------------------------------------- driver

# ------------------------------------------------------------------------------- normality tests

# Natural logarithms of x relative to s, ln(x / s): from the exact difference x - s with log1p
# for ratios between 1/2 and 2 (values sharing many leading digits keep their digits).
ln_rel <- function(x, s) {
  r <- x / s
  ifelse(r >= 0.5 & r <= 2, log1p((x - s) / s), log(x) - log(s))
}

# D'Agostino-Pearson omnibus K², as documented (D'Agostino 1970 for the skewness, Anscombe
# and Glynn 1983 for the kurtosis); no R function computes it in the packages used.
dagostino_k2 <- function(x) {
  n <- length(x); d <- x - mean(x)
  m2 <- mean(d^2); m3 <- mean(d^3); m4 <- mean(d^4)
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
  k2 <- z1^2 + z2^2
  c(k2, exp(-k2 / 2))
}

ref_normality <- function(case) {
  p <- case$params
  cols <- columns_of(case); k <- length(cols); tt <- titles_of(case$table$titles, k)
  on <- c(dagostino = isTRUE(p$dagostino %||% TRUE), ad = isTRUE(p$anderson %||% TRUE),
          sw = isTRUE(p$shapiro %||% TRUE), ks = isTRUE(p$ks %||% TRUE))
  v <- list()
  put <- function(key, nm, val) v[[paste0(key, ".", nm)]] <<- val
  # The tests do not change when a constant is added to the values: they are computed on the
  # values minus one of them (exact for values near it), so that the mean, rounded to a
  # double, does not leak into the standardized values when the values share many digits.
  run <- function(x, prefix, nm) {
    n <- length(x)
    ident <- n == 0 || all(x == x[1])
    y <- if (n) x - x[1] else x
    res <- function(key, ok, f) {
      if (!on[[key]]) return(invisible())
      r <- if (ok && !ident) f() else c(NaN, NaN)
      put(paste0(prefix, key, "_stat"), nm, r[1]); put(paste0(prefix, key, "_p"), nm, r[2])
    }
    res("dagostino", n >= 8, function() dagostino_k2(y))
    res("ad", n >= 8, function() {
      a <- nortest::ad.test(y)
      c(unname(a$statistic) * (1 + 0.75 / n + 2.25 / n^2), a$p.value)  # A²* shown, as documented
    })
    res("sw", n >= 3 && n <= 5000, function() {
      s <- shapiro.test(y); p <- s$p.value
      if (n == 3) {
        # Same P written with the gaps between the values: the arcsine of sqrt(W) used by
        # shapiro.test loses half of its digits when W is close to 1.
        d <- diff(sort(y)); exact <- 6 / pi * asin(sqrt(3) * min(d) / (2 * sqrt(sum(d^2) + prod(d))))
        if (abs(exact - p) < 1e-7) p <- exact
      }
      c(unname(s$statistic), p)
    })
    res("ks", n >= 5, function() {
      d <- unname(nortest::lillie.test(y)$statistic)
      # P of Dallal and Wilkinson (1986), as documented; Variance only gives a bound above
      # 0.10, where lillie.test switches to another approximation (Stephens).
      kd <- if (n > 100) d * (n / 100)^0.49 else d; nd <- min(n, 100)
      c(d, exp(-7.01256 * kd^2 * (nd + 2.78019) + 2.99587 * kd * sqrt(nd + 2.78019) - 0.122119 +
                 0.974598 / sqrt(nd) + 1.67997 / nd))
    })
  }
  for (j in seq_len(k)) {
    x <- cols[[j]]; x <- x[!is.na(x)]; nm <- tt[j]
    put("n", nm, length(x))
    if (isTRUE(p$normal %||% TRUE)) run(x, "", nm)
    if (isTRUE(p$lognormal)) {
      if (length(x) && all(x > 0)) {
        run(ln_rel(x, x[1]), "log_", nm)
      } else {
        for (key in names(on)[on]) { put(paste0("log_", key, "_stat"), nm, NaN); put(paste0("log_", key, "_p"), nm, NaN) }
      }
    }
    if (isTRUE(p$likelihood)) {
      n <- length(x)
      if (n >= 3 && all(x > 0)) {
        # Maximum likelihood of each model (documented): l = -n/2 (ln(2 pi var_ML) + 1), the
        # lognormal one with the Jacobian -sum(ln x). Variances from shifted values.
        var_ml <- function(u) { w <- u - u[1]; sum((w - mean(w))^2) / n }
        l1 <- -n / 2 * (log(2 * pi * var_ml(x)) + 1)
        l2 <- -n / 2 * (log(2 * pi * var_ml(ln_rel(x, x[1]))) + 1) - sum(log(x))
        mx <- max(l1, l2); e1 <- exp(l1 - mx); e2 <- exp(l2 - mx)
        put("prob_normal", nm, e1 / (e1 + e2)); put("prob_lognormal", nm, e2 / (e1 + e2))
      } else {
        put("prob_normal", nm, NaN); put("prob_lognormal", nm, NaN)
      }
    }
  }
  v
}

# ------------------------------------------------------------------------------- McNemar's test

ref_mcnemar <- function(case) {
  p <- case$params; conf <- conf_of(p)
  rows <- case$table$counts
  a <- rows[[1]][1]; b <- rows[[1]][2]; c <- rows[[2]][1]; d <- rows[[2]][2]
  n <- a + b + c + d; disc <- b + c
  v <- list(b = b, c = c, n = n)
  v$p_exact <- if (disc > 0) binom.test(b, disc)$p.value else 1
  corr <- if (isTRUE(p$continuity %||% TRUE)) 1 else 0
  # Documented: (|b - c| - 1)^2 / (b + c); the corrected difference is brought to 0 when
  # b = c (mcnemar.test would give 1 / (b + c)).
  v$chi2 <- if (disc > 0) max(0, abs(b - c) - corr)^2 / disc else NaN
  v$p_chi <- if (disc > 0) pchisq(v$chi2, 1, lower.tail = FALSE) else NaN
  if (disc > 0) {
    v$or <- if (c > 0) b / c else Inf
    ci <- binom.test(b, disc, conf.level = conf)$conf.int  # Clopper-Pearson
    odds <- function(q) if (q < 1) q / (1 - q) else Inf
    v$or_ci_lo <- odds(ci[1]); v$or_ci_hi <- odds(ci[2])
  } else {
    v$or <- NaN
  }
  v$p1 <- (a + b) / n; v$p2 <- (a + c) / n; v$diff <- (b - c) / n
  se <- sqrt(max(0, disc - (b - c)^2 / n)) / n; z <- qnorm(0.5 + conf / 2)
  v$diff_ci_lo <- v$diff - z * se; v$diff_ci_hi <- v$diff + z * se
  v
}

# ------------------------------------------------------------------------------- Bland-Altman

ref_bland_altman <- function(case) {
  p <- case$params; conf <- conf_of(p)
  cols <- columns_of(case)
  a0 <- cols[[as.integer(p$a %||% 0) + 1]]; b0 <- cols[[as.integer(p$b %||% 1) + 1]]
  keep <- !is.na(a0) & !is.na(b0); a <- a0[keep]; b <- b0[keep]
  if (length(a) < 2) stop("Bland-Altman needs at least two pairs")
  calc <- p$calc %||% "diff"; avg <- (a + b) / 2
  d <- switch(calc, diff_ba = b - a, ratio = a / b, percent = 100 * (a - b) / avg, a - b)
  ok <- is.finite(d) & (calc != "ratio" | d > 0)
  if (sum(ok) < 2) stop("Bland-Altman needs at least two pairs with a defined difference, ratio or percentage")
  # Ratios on the logarithmic scale, from the exact difference a - b (log1p).
  w <- if (calc == "ratio") log1p((a[ok] - b[ok]) / b[ok]) else d[ok]
  back <- if (calc == "ratio") exp else identity
  n <- length(w); m <- mean(w); s <- sd(w)
  level <- min(max(as.numeric(p$limits %||% 95) / 100, 0.5), 0.9999)
  z <- qnorm(0.5 + level / 2); tq <- qt(0.5 + conf / 2, n - 1)
  se_bias <- s / sqrt(n); se_lim <- s * sqrt(1 / n + z^2 / (2 * (n - 1)))  # Bland and Altman (1999)
  lo <- m - z * s; hi <- m + z * s
  list(bias = back(m), sd = s, bias_ci_lo = back(m - tq * se_bias), bias_ci_hi = back(m + tq * se_bias),
       loa_lo = back(lo), loa_hi = back(hi),
       loa_lo_ci_lo = back(lo - tq * se_lim), loa_lo_ci_hi = back(lo + tq * se_lim),
       loa_hi_ci_lo = back(hi - tq * se_lim), loa_hi_ci_hi = back(hi + tq * se_lim), n = n)
}

# ------------------------------------------------------------------------------- Cohen's kappa

ref_kappa <- function(case) {
  p <- case$params; conf <- conf_of(p)
  x <- do.call(rbind, lapply(case$table$counts, as.numeric))
  k <- nrow(x); n <- sum(x)
  if (k < 2 || ncol(x) != k) stop("kappa needs a square table")
  wt <- p$weights %||% "none"
  dist <- abs(outer(1:k, 1:k, "-")) / (k - 1)
  W <- switch(wt, linear = 1 - dist, quadratic = 1 - dist^2, diag(k))
  pr <- rowSums(x) / n; pc <- colSums(x) / n
  po <- sum(W * x) / n; pe <- sum(W * outer(pr, pc))
  if (1 - pe <= 1e-12) stop("the agreement expected by chance is 1: kappa is not defined")
  # Independent exact check on the occupied margins, before using the package SEs.
  # If every 2x2 contrast is zero, all tables with these margins have po = pe.
  # Integer scores avoid the cancellation in DescTools' difference of second moments.
  distances <- abs(outer(seq_len(k), seq_len(k), "-"))
  scores <- switch(wt, linear = distances, quadratic = distances^2, diag(k))
  scores <- scores[pr > 0, pc > 0, drop = FALSE]
  row_diffs <- sweep(scores, 1, scores[, 1], "-")
  if (all(sweep(row_diffs, 2, row_diffs[1, ], "-") == 0)) {
    v <- list(po = po, pe = pe, kappa = 0, ci_lo = 0, ci_hi = 0, se = 0, n = n,
              se0 = 0, z = NaN, p = NaN)
    if (wt == "none") v$kmax <- 0
    return(v)
  }
  # Kappa and its interval with the standard error of Fleiss, Cohen and Everitt (1969).
  d <- DescTools::CohenKappa(x, weights = switch(wt, linear = "Equal-Spacing", quadratic = "Fleiss-Cohen", "Unweighted"),
                             conf.level = conf)
  zc <- qnorm(0.5 + conf / 2)
  v <- list(po = po, pe = pe, kappa = d[["kappa"]], ci_lo = d[["lwr.ci"]], ci_hi = d[["upr.ci"]],
            se = (d[["upr.ci"]] - d[["lwr.ci"]]) / (2 * zc), n = n)
  # Standard error under kappa = 0 (same paper) and z test: irr::kappa2 on the ratings when
  # every category is used (irr builds its categories from the ratings), else the formula.
  wr <- as.vector(W %*% pc); wc <- as.vector(t(W) %*% pr)
  s0 <- sum(outer(pr, pc) * (W - outer(wr, wc, "+"))^2) - pe^2
  v$se0 <- sqrt(max(0, s0 / (n * (1 - pe)^2)))
  if (all(rowSums(x) + colSums(x) > 0)) {
    idx <- which(x > 0, arr.ind = TRUE)
    rat <- idx[rep(seq_len(nrow(idx)), x[idx]), , drop = FALSE]
    z <- irr::kappa2(rat, weight = switch(wt, linear = "equal", quadratic = "squared", "unweighted"))$statistic
  } else {
    z <- v$kappa / v$se0
  }
  v$z <- z; v$p <- 2 * pnorm(-abs(z))
  if (wt == "none") v$kmax <- (sum(pmin(pr, pc)) - pe) / (1 - pe)
  v
}

# Fleiss' kappa of the subjects rated by every rater (one variable per rater, each distinct
# rating a category): kappa and z from irr::kappam.fleiss, interval and standard error from
# DescTools::KappaM (standard error under kappa = 0, as in Variance). The kappa of a category
# is Fleiss' kappa of the ratings reduced to "this category" / "another one" (irr again).
ref_fleiss_kappa <- function(case) {
  p <- case$params; conf <- conf_of(p); zc <- qnorm(0.5 + conf / 2)
  x <- do.call(cbind, lapply(case$table$vars, function(v) {
    if (length(v$labels)) as.character(unlist(lapply(v$labels, function(l) if (is.null(l)) NA else l)))
    else as.character(col_values(v$values))
  }))
  m <- ncol(x)
  if (m < 2) stop("Fleiss' kappa needs at least two raters")
  rated <- rowSums(!is.na(x))
  complete <- x[rated == m, , drop = FALSE]
  if (nrow(complete) == 0) stop("no subject is rated by every rater")
  lev <- sort(unique(as.vector(complete)))
  if (length(lev) < 2) stop("every rating falls in the same category: kappa is not defined")
  counts <- matrix(sapply(lev, function(l) rowSums(complete == l)), ncol = length(lev))
  N <- nrow(complete); pj <- colSums(counts) / (N * m)
  k <- irr::kappam.fleiss(complete)
  d <- DescTools::KappaM(complete, method = "Fleiss", conf.level = conf)
  z <- unname(k$statistic)
  v <- list(po = mean((rowSums(counts^2) - m) / (m * (m - 1))), pe = sum(pj^2),
            kappa = k$value, ci_lo = d[["lwr.ci"]], ci_hi = d[["upr.ci"]],
            se0 = (d[["upr.ci"]] - d[["lwr.ci"]]) / (2 * zc), z = z, p = 2 * pnorm(-abs(z)),
            n = N, left_out = sum(rated > 0 & rated < m), raters = m, k = length(lev))
  for (j in seq_along(lev)) {
    kj <- irr::kappam.fleiss(ifelse(complete == lev[j], "yes", "no"))
    zj <- unname(kj$statistic)
    v[[paste0("pj.", lev[j])]] <- pj[j]
    v[[paste0("kj.", lev[j])]] <- kj$value
    v[[paste0("sej.", lev[j])]] <- sqrt(2 / (N * m * (m - 1)))
    v[[paste0("zj.", lev[j])]] <- zj
    v[[paste0("p.", lev[j])]] <- 2 * pnorm(-abs(zj))
  }
  v
}

# ------------------------------------------------------------------------------- intraclass correlation

# irr::icc gives each coefficient with its F test and interval (McGraw and Wong, 1996), except
# the interval of ICC(A,k): irr builds it from the Satterthwaite degrees of freedom of the
# average coefficient, where the interval of the mean of k raters is the Spearman-Brown
# transform of the interval of one rater (Shrout and Fleiss, 1979), as DescTools::ICC and
# psych::ICC compute it. The mean squares come from aov().
ref_icc <- function(case) {
  p <- case$params; conf <- conf_of(p)
  x <- do.call(cbind, columns_of(case)); k <- ncol(x)
  given <- rowSums(!is.na(x))
  ratings <- x[given == k, , drop = FALSE]; n <- nrow(ratings)
  if (k < 2 || n < 2) stop("the intraclass correlation needs two subjects rated by every rater")
  # Subtract the first value (exact for close values, leaves every mean square and ICC
  # unchanged) so irr::icc and aov() keep their digits on offset data.
  ratings <- ratings - ratings[1, 1]
  long <- data.frame(y = as.vector(ratings), subject = factor(rep(seq_len(n), k)),
                     rater = factor(rep(seq_len(k), each = n)))
  ms <- function(fit) {
    s <- summary(fit)[[1]]
    setNames(s[["Mean Sq"]], trimws(rownames(s)))
  }
  two <- ms(aov(y ~ subject + rater, data = long)); one <- ms(aov(y ~ subject, data = long))
  dt <- DescTools::ICC(ratings, conf.level = conf)$results
  form <- function(model, type, unit, r0) {
    oneway <- model == "oneway"
    r <- irr::icc(ratings, model = if (oneway) "oneway" else "twoway",
                  type = if (oneway) "agreement" else type, unit = unit, r0 = r0, conf.level = conf)
    v <- list(icc = r$value, ci_lo = r$lbound, ci_hi = r$ubound, f = r$Fvalue, df1 = r$df1,
              df2 = r$df2, p = pf(r$Fvalue, r$df1, r$df2, lower.tail = FALSE))
    if (!oneway && type == "agreement" && unit == "average") {
      v$ci_lo <- dt$lwr.ci[dt$type == "ICC2k"]; v$ci_hi <- dt$upr.ci[dt$type == "ICC2k"]
    }
    v
  }
  model <- p$model %||% "twoway_random"
  v <- form(model, p$type %||% "agreement", p$unit %||% "single",
            min(max(as.numeric(p$r0 %||% 0), 0), 0.99))
  v$msr <- two[["subject"]]
  if (model == "oneway") {
    v$msw <- one[["Residuals"]]
  } else {
    v$msc <- two[["rater"]]; v$mse <- two[["Residuals"]]
  }
  v$n <- n; v$left_out <- sum(given > 0 & given < k); v$raters <- k
  forms <- list("1_1" = c("oneway", "agreement", "single"), "2_1" = c("twoway", "agreement", "single"),
                "3_1" = c("twoway", "consistency", "single"), "1_k" = c("oneway", "agreement", "average"),
                "2_k" = c("twoway", "agreement", "average"), "3_k" = c("twoway", "consistency", "average"))
  for (key in names(forms)) {
    a <- forms[[key]]; f <- form(a[1], a[2], a[3], 0)
    v[[paste0("form.", key)]] <- f$icc
    v[[paste0("form_lo.", key)]] <- f$ci_lo
    v[[paste0("form_hi.", key)]] <- f$ci_hi
    v[[paste0("form_f.", key)]] <- f$f
    v[[paste0("form_df1.", key)]] <- f$df1
    v[[paste0("form_df2.", key)]] <- f$df2
    v[[paste0("form_p.", key)]] <- f$p
  }
  v
}

# ------------------------------------------------------------------------------- Lin's concordance correlation

# DescTools::CCC gives rho_c, its Fisher z-transformation CI (Lin 1989; erratum 2000),
# bias correction factor Cb, scale shift (SD B / SD A) and location shift.
ref_ccc <- function(case) {
  p <- case$params; conf <- conf_of(p)
  cols <- columns_of(case)
  a0 <- cols[[as.integer(p$a %||% 0) + 1]]; b0 <- cols[[as.integer(p$b %||% 1) + 1]]
  len <- max(length(a0), length(b0))
  length(a0) <- len; length(b0) <- len
  keep <- !is.na(a0) & !is.na(b0); a <- a0[keep]; b <- b0[keep]
  left_out <- sum(xor(!is.na(a0), !is.na(b0)))
  if (length(a) < 3) stop("Lin's concordance correlation needs at least three pairs")
  if (all(a == a[1]) || all(b == b[1])) stop("both methods must vary")
  # Common shift keeps full precision on offset data without changing any CCC quantity.
  sh <- a[1]; a <- a - sh; b <- b - sh
  res <- DescTools::CCC(a, b, ci = "z-transform", conf.level = conf)
  est <- res$rho.c$est; lo <- res$rho.c$lwr.ci; hi <- res$rho.c$upr.ci
  if (abs(est) >= 1 && (is.nan(lo) || is.nan(hi))) { lo <- sign(est); hi <- sign(est) }
  r <- cor(a, b); cb <- res$C.b; u <- res$l.shift; n <- length(a)
  if (!is.finite(cb)) cb <- 2 / (res$s.shift + 1 / res$s.shift + u^2)
  se <- sqrt(max(0, ((1 - r^2) * cb^2 * (1 - est^2) + 2 * cb * est^2 * (1 - est) * u^2 -
                     0.5 * cb^2 * est^2 * u^4) / (n - 2)))
  list(rho_c = est, ci_lo = lo, ci_hi = hi, se = se, r = r, cb = cb,
       scale_shift = res$s.shift, location_shift = u, n = n, left_out = left_out)
}

# ------------------------------------------------------------------------------- Deming regression

# Documented slope b = [d + sqrt(d^2 + 4 lambda sxy^2)] / (2 sxy), d = syy - lambda sxx, in
# its algebraically equal form 2 lambda sxy / (sqrt(...) - d) when d < 0 (no cancellation).
deming_fit <- function(x, y, lambda) {
  n <- length(x); xm <- mean(x); ym <- mean(y)
  sxx <- sum((x - xm)^2) / (n - 1); syy <- sum((y - ym)^2) / (n - 1); sxy <- sum((x - xm) * (y - ym)) / (n - 1)
  d <- syy - lambda * sxx; r <- sqrt(d^2 + 4 * lambda * sxy^2)
  b <- if (d >= 0) (d + r) / (2 * sxy) else 2 * lambda * sxy / (r - d)
  c(b, ym - b * xm)
}

ref_deming <- function(case) {
  p <- case$params; conf <- conf_of(p)
  known <- identical(p$errors, "known")
  lambda <- if (known) (as.numeric(p$sd_y) / as.numeric(p$sd_x))^2 else 1
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  tt <- titles_of(case$table$titles, k)
  v <- list()
  for (dd in seq_len(k)) {
    xx <- c(); yy <- c(); rows <- ys[[dd]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (length(vv)) { xx <- c(xx, rep(x[i], length(vv))); yy <- c(yy, vv) }
    }
    nm <- tt[dd]; n <- length(xx)
    put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
    if (n < 3) next
    f <- deming_fit(xx, yy, lambda)
    jk <- t(vapply(seq_len(n), function(i) deming_fit(xx[-i], yy[-i], lambda), numeric(2)))
    se <- apply(jk, 2, function(u) sqrt((n - 1) / n * sum((u - mean(u))^2)))
    tq <- qt(0.5 + conf / 2, n - 2)
    put("slope", f[1]); put("intercept", f[2]); put("x_intercept", -f[2] / f[1])
    put("se_slope", se[1]); put("se_intercept", se[2])
    put("ci_slope_lo", f[1] - tq * se[1]); put("ci_slope_hi", f[1] + tq * se[1])
    put("ci_intercept_lo", f[2] - tq * se[2]); put("ci_intercept_hi", f[2] + tq * se[2])
    put("n", n)
  }
  v
}

# ------------------------------------------------------------------------------- Passing-Bablok regression

# Power of ten that turns all the values into whole numbers, or 1 when there is none.
power_to_whole <- function(v) {
  for (u in 10^(0:15)) {
    w <- v * u
    if (max(abs(w)) > 2^53) break
    if (all(abs(w - round(w)) <= 4 * .Machine$double.eps * abs(w))) return(u)
  }
  1
}

ref_passing_bablok <- function(case) {
  if (!requireNamespace("mcr", quietly = TRUE)) stop("mcr package is required")
  p <- case$params; conf <- conf_of(p)
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  tt <- titles_of(case$table$titles, k)
  v <- list()
  fitted <- 0L
  for (dd in seq_len(k)) {
    xx <- c(); yy <- c(); rows <- ys[[dd]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (length(vv)) { xx <- c(xx, rep(x[i], length(vv))); yy <- c(yy, vv) }
    }
    nm <- tt[dd]; n <- length(xx)
    put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
    if (n < 3 || length(unique(xx)) < 2 || length(unique(yy)) < 2) next
    # Whole numbers proportional to the data: 36.9 - 36.6 and 37.1 - 36.8 differ by their last
    # digits, which puts the slopes equal to -1 on either side of -1, in mcr as well.
    u <- power_to_whole(c(xx, yy))
    xw <- if (u > 1) round(xx * u) else xx; yw <- if (u > 1) round(yy * u) else yy
    fit <- mcr::mcreg(xw, yw, method.reg = "PaBa", method.ci = "analytical",
                      slope.measure = "tangent", alpha = 1 - conf)
    para <- fit@para
    b <- unname(para["Slope", "EST"]); a <- unname(para["Intercept", "EST"]) / u
    b_lo <- unname(para["Slope", "LCI"]); b_hi <- unname(para["Slope", "UCI"])
    a_lo <- unname(para["Intercept", "LCI"]) / u; a_hi <- unname(para["Intercept", "UCI"]) / u
    ii <- rep(seq_len(n - 1L), (n - 1L):1L)
    jj <- sequence((n - 1L):1L, from = 2L:n)
    pr <- (xw[jj] - xw[ii]) * (yw[jj] - yw[ii])
    pos_cor <- sum(pr > 0) >= sum(pr < 0)
    if (!pos_cor) yw <- -yw
    dx <- xw[jj] - xw[ii]; dy <- yw[jj] - yw[ii]
    keep <- !(dx == 0 & dy == 0)
    sl <- ifelse(dx[keep] == 0, Inf, dy[keep] / dx[keep])
    sl <- sl[sl != -1]
    N_sl <- length(sl)
    K_sl <- sum(sl < -1)
    c_int <- floor(qnorm(0.5 + conf / 2) * sqrt(n * (n - 1) * (2 * n + 5) / 18) + 0.5)
    lo_p <- (N_sl - c_int + 1) / 2 + K_sl; hi_p <- (N_sl + c_int + 1) / 2 + K_sl
    if (floor(lo_p) < 1 || ceiling(hi_p) > N_sl) {
      b_lo <- -Inf; b_hi <- Inf; a_lo <- -Inf; a_hi <- Inf
    } else if (is.infinite(b_lo) || is.infinite(b_hi) || max(abs(c(b_lo, b_hi))) > 1e15) {
      # mcr returns tan(pi/2) for a vertical slope, and sometimes no interval at all on small
      # samples with slopes of -1: read the limits at the published positions.
      sl <- sort(sl)
      at <- function(p) (sl[floor(p)] + sl[ceiling(p)]) / 2
      lim <- c(at(lo_p), at(hi_p))
      cut_y <- function(s) if (is.finite(s)) median(yw - s * xw) / u else -Inf
      b_lo <- lim[1]; b_hi <- lim[2]; a_lo <- cut_y(b_hi); a_hi <- cut_y(b_lo)
      if (!pos_cor) {
        b_lo <- -lim[2]; b_hi <- -lim[1]; swap <- a_lo; a_lo <- -a_hi; a_hi <- -swap
      }
    }
    res <- (yy - b * xx) - a
    tol <- 1e-12 * max(abs(yy) + abs(b * xx), abs(a))
    n_pos <- sum(res > tol); n_neg <- sum(res < -tol)
    if (n_pos == 0L || n_neg == 0L) {
      H <- 0; p_cusum <- 1
    } else {
      # Rank of each projection, those equal up to rounding sharing the same one.
      D <- (xx - xx[1]) + b * (yy - yy[1])
      o <- order(D)
      D[o] <- cumsum(c(TRUE, diff(D[o]) > 1e-12 * max(abs(xx) + abs(b * yy))))
      ks <- suppressWarnings(stats::ks.test(D[res > tol], D[res < -tol], exact = FALSE))
      H <- sqrt(n_pos * n_neg / (n_pos + n_neg)) * unname(ks$statistic)
      # stats::ks.test(..., exact = FALSE) calls C_pkolmogorov_two_limit with tol = 1e-6
      # (truncating P at ~1e-8); evaluate the exact asymptotic Kolmogorov survival function
      # to full double precision (matching scipy.stats.kstwobign.sf).
      p_cusum <- if (H <= 0) 1 else if (H < 1) {
        kk <- 1:20
        1 - sqrt(2 * pi) / H * sum(exp(-(2 * kk - 1)^2 * pi^2 / (8 * H^2)))
      } else {
        kk <- 1:50
        2 * sum((-1)^(kk - 1) * exp(-2 * kk^2 * H^2))
      }
      p_cusum <- min(1, max(0, p_cusum))
    }
    put("slope", b); put("intercept", a)
    put("x_intercept", if (b == 0) NaN else -a / b)
    put("ci_slope_lo", b_lo); put("ci_slope_hi", b_hi)
    put("ci_intercept_lo", a_lo); put("ci_intercept_hi", a_hi)
    put("cusum_h", H); put("cusum_p", p_cusum)
    put("n", n); put("n_slopes", N_sl)
    fitted <- fitted + 1L
  }
  if (fitted == 0L) stop("no data set could be fitted")
  v
}

# ------------------------------------------------------------------------------- ROC curve

ref_roc <- function(case) {
  p <- case$params; conf <- conf_of(p); cols <- columns_of(case)
  sgn <- if (identical(p$direction, "lower")) -1 else 1
  cc <- cols[[as.integer(p$controls %||% 0) + 1]]; pp <- cols[[as.integer(p$patients %||% 1) + 1]]
  cc <- sgn * cc[!is.na(cc)]; pp <- sgn * pp[!is.na(pp)]
  nC <- length(cc); nP <- length(pp)
  if (nC == 0 || nP == 0) stop("ROC needs controls and patients")
  # Area = Mann-Whitney statistic (ties count 1/2).
  A <- mean(outer(pp, cc, function(a, b) (a > b) + 0.5 * (a == b)))
  # Hanley and McNeil (1982) standard error, as documented.
  se_at <- function(th) sqrt((th * (1 - th) + (nP - 1) * (th / (2 - th) - th^2) +
                              (nC - 1) * (2 * th^2 / (1 + th) - th^2)) / (nP * nC))
  z <- qnorm(0.5 + conf / 2); se <- se_at(A)
  v <- list(auc = A, se = se, n_controls = nC, n_patients = nP)
  if (identical(p$auc_ci, "wald")) {
    v$auc_ci_lo <- max(0, A - z * se); v$auc_ci_hi <- min(1, A + z * se)
  } else {
    # Score-type interval: the areas theta with |A - theta| = z SE(theta), one below A and
    # one above (documented). Bisection between A, where the gap is negative or zero, and the
    # bound 0 or 1 (uniroot would stop at the trivial root theta = A when A is 0 or 1).
    gap <- function(th) abs(A - th) - z * se_at(th)
    solve <- function(inside, outside) {
      if (gap(outside) <= 0) return(outside)
      for (it in 1:200) {
        mid <- (inside + outside) / 2
        if (gap(mid) > 0) outside <- mid else inside <- mid
      }
      (inside + outside) / 2
    }
    v$auc_ci_lo <- solve(A, 0); v$auc_ci_hi <- solve(A, 1)
  }
  # P: normal approximation of the area under A = 0.5 with the correction for ties.
  N <- nP + nC; tt <- table(c(cc, pp))
  se0 <- sqrt(((N + 1) - sum(tt^3 - tt) / (N * (N - 1))) / (12 * nP * nC))
  v$p <- 2 * pnorm(-abs((A - 0.5) / se0))
  # Cutoffs: midpoints of consecutive distinct values, highest first (the extreme cutoffs,
  # beyond every value, are not shown).
  u <- sort(unique(c(cc, pp)))
  cuts <- if (length(u) > 1) rev(0.5 * (u[-length(u)] + u[-1])) else numeric(0)
  pct <- if (isTRUE(p$percent %||% TRUE)) 100 else 1
  method <- if (identical(p$ci_method, "exact")) "exact" else "wilson"
  best <- NA; best_sum <- -Inf
  for (i in seq_along(cuts)) {
    cu <- cuts[i]; tp <- sum(pp > cu); tn <- sum(cc <= cu)
    se_i <- tp / nP; sp_i <- tn / nC
    a <- prop_ci(tp, nP, conf, method); b <- prop_ci(tn, nC, conf, method)
    v[[paste0("se.", i)]] <- pct * se_i; v[[paste0("se_ci_lo.", i)]] <- pct * a[2]; v[[paste0("se_ci_hi.", i)]] <- pct * a[3]
    v[[paste0("sp.", i)]] <- pct * sp_i; v[[paste0("sp_ci_lo.", i)]] <- pct * b[2]; v[[paste0("sp_ci_hi.", i)]] <- pct * b[3]
    v[[paste0("lr.", i)]] <- se_i / (1 - sp_i); v[[paste0("lrn.", i)]] <- (1 - se_i) / sp_i
    v[[paste0("j.", i)]] <- se_i + sp_i - 1
    # Largest Youden index; among equal ones, the lowest cutoff (the last one of the table).
    if (se_i + sp_i >= best_sum) { best_sum <- se_i + sp_i; best <- i }
  }
  if (!is.na(best)) { v$youden <- best_sum - 1; v$youden_cutoff <- sgn * cuts[best] }
  v
}

# ------------------------------------------------------------------------------- logistic regression

# Linear predictor X %*% b computed column-by-column in R rather than via BLAS dgemv:
# OpenBLAS's vectorized dgemv can differ by 1 ULP between its SIMD main loop and scalar
# tail on identical covariate rows, breaking exact ties in ROC AUC and Harrell's C.
linpred <- function(X, b) {
  eta <- numeric(nrow(X))
  for (j in seq_along(b)) eta <- eta + X[, j] * unname(b[j])
  eta
}

# ROC quantities of two groups (area, SE, score CI, P), as in ref_roc.
roc_area <- function(cc, pp, conf) {
  nC <- length(cc); nP <- length(pp)
  A <- mean(outer(pp, cc, function(a, b) (a > b) + 0.5 * (a == b)))
  se_at <- function(th) sqrt((th * (1 - th) + (nP - 1) * (th / (2 - th) - th^2) +
                              (nC - 1) * (2 * th^2 / (1 + th) - th^2)) / (nP * nC))
  z <- qnorm(0.5 + conf / 2)
  gap <- function(th) abs(A - th) - z * se_at(th)
  solve <- function(inside, outside) {
    if (gap(outside) <= 0) return(outside)
    for (it in 1:200) { mid <- (inside + outside) / 2; if (gap(mid) > 0) outside <- mid else inside <- mid }
    (inside + outside) / 2
  }
  N <- nP + nC; tt <- table(c(cc, pp))
  se0 <- sqrt(((N + 1) - sum(tt^3 - tt) / (N * (N - 1))) / (12 * nP * nC))
  list(auc = A, se = se_at(A), lo = solve(A, 0), hi = solve(A, 1), p = 2 * pnorm(-abs((A - 0.5) / se0)))
}

ref_logistic_simple <- function(case) {
  p <- case$params; conf <- conf_of(p); z <- qnorm(0.5 + conf / 2)
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  tt <- titles_of(case$table$titles, k)
  v <- list(); fitted_any <- FALSE
  for (dd in seq_len(k)) {
    xx <- c(); yy <- c(); rows <- ys[[dd]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (length(vv)) { xx <- c(xx, rep(x[i], length(vv))); yy <- c(yy, vv) }
    }
    nm <- tt[dd]; n <- length(xx)
    put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
    if (n < 3 || length(unique(xx)) < 2 || any(!(yy %in% c(0, 1)))) next
    # Fitted on X minus its mean (the slope, the deviance and the fitted probabilities do not
    # depend on it; better conditioned), the intercept moved back afterwards.
    xm <- mean(xx); xc <- xx - xm
    fit <- tryCatch(suppressWarnings(glm(yy ~ xc, family = binomial,
                                         control = glm.control(epsilon = 1e-14, maxit = 200))),
                    error = function(e) NULL)
    if (is.null(fit) || any(is.na(coef(fit)))) next
    fitted_any <- TRUE
    put("n", n)
    cf <- coef(fit)
    # Documented: a slope at the level of rounding noise (below 1e-10 for X centered and
    # scaled to a unit root mean square) is zero, and the predictions are then all equal.
    if (abs(cf[2]) * sqrt(mean(xc^2)) < 1e-10) {
      fit$coefficients[2] <- 0; cf[2] <- 0
      mu <- rep(plogis(unname(cf[1])), n)
    } else {
      # Element-wise R arithmetic (not BLAS dgemv inside fitted(fit)) so identical X rows
      # receive bit-for-bit identical probabilities for tie handling in roc_area.
      mu <- plogis(unname(cf[1]) + unname(cf[2]) * xc)
    }
    # Documented warning: separation (a fitted probability within 1e-10 of 0 or 1) or no
    # convergence; the estimates are then not defined and only the warning is compared.
    if (!fit$converged || any(mu < 1e-10 | mu > 1 - 1e-10)) { put("warning", 1); next }
    put("warning", 0)
    # Covariance at the final estimates, inverse of X'WX with w = mu (1 - mu) (documented);
    # vcov() uses the weights of the previous iteration (1e-7 apart at convergence).
    # (On X centered and scaled, then moved back: X near 1e9 or of order 1e-8.)
    sx <- sqrt(mean(xc^2))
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
    if (isTRUE(p$roc %||% TRUE) && any(yy == 0) && any(yy == 1)) {
      r <- roc_area(mu[yy == 0], mu[yy == 1], conf)
      put("auc", r$auc); put("auc_se", r$se); put("auc_ci_lo", r$lo); put("auc_ci_hi", r$hi); put("auc_p", r$p)
    }
  }
  if (!fitted_any) stop("no data set could be fitted")
  v
}

# ------------------------------------------------------------------------------- Cox regression

mv_var <- function(v) {
  if (length(v$labels)) factor(as.character(unlist(lapply(v$labels, function(l) if (is.null(l)) NA else l))),
                               levels = as.character(unlist(v$levels)))
  else col_values(v$values)
}

ref_cox <- function(case) {
  p <- case$params; conf <- conf_of(p); z <- qnorm(0.5 + conf / 2)
  vars <- case$table$vars
  preds <- as.integer(unlist(p$predictors))
  df <- data.frame(time = mv_var(vars[[as.integer(p$time %||% 0) + 1]]),
                   event = mv_var(vars[[as.integer(p$event %||% 1) + 1]]))
  for (j in seq_along(preds)) df[[paste0("x", j)]] <- mv_var(vars[[preds[j] + 1]])
  df <- df[stats::complete.cases(df), , drop = FALSE]
  if (any(!(df$event %in% c(0, 1)))) stop("the event variable must be 1 or 0")
  if (any(df$time < 0)) stop("elapsed times cannot be negative")
  ties <- if (identical(p$ties, "breslow")) "breslow" else "efron"
  # Levels absent from the analysed rows are dropped (documented: the reference is the first
  # level present). The model is fitted on the columns of the design centered and scaled to
  # a unit SD (the same model: covariates near 1e9 or of order 1e-8 made the information
  # matrix singular), and the estimates and covariance moved back afterwards.
  df <- droplevels(df)
  # A factor with a single level present gives no column (documented).
  keep <- names(df)[-(1:2)]
  keep <- keep[vapply(keep, function(k) !is.factor(df[[k]]) || nlevels(df[[k]]) >= 2, TRUE)]
  if (!length(keep)) stop("no covariate left")
  X0 <- model.matrix(as.formula(paste("~", paste(keep, collapse = " + "))), data = df)[, -1, drop = FALSE]
  sdx <- apply(X0, 2, sd); if (any(!(sdx > 0))) stop("a covariate is constant in the rows analysed")
  Z <- sweep(sweep(X0, 2, colMeans(X0)), 2, sdx, "/")
  if (nrow(Z) < ncol(Z) + 2 || sum(df$event) == 0) stop("too few subjects or events")
  # A covariate that is an exact linear combination of the others: refused (documented);
  # coxph does not always notice it.
  if (qr(Z, tol = 1e-10)$rank < ncol(Z)) stop("collinear covariates")
  ctl <- survival::coxph.control(eps = 1e-12, iter.max = 50, toler.chol = 1e-15)  # 50 iterations (documented)
  fit <- tryCatch(suppressWarnings(survival::coxph(survival::Surv(df$time, df$event) ~ Z, ties = ties, control = ctl)),
                  error = function(e) NULL)
  # Columns of full rank, but a fit that fails or an information matrix singular at the
  # solution (a coefficient going to infinity, monotone likelihood): the documented warning.
  if (is.null(fit) || any(is.na(coef(fit)))) return(list(n = nrow(df), events = sum(df$event), warning = 1))
  g <- coef(fit); pdim <- length(g)
  v <- list(n = nrow(df), events = sum(df$event))
  # Documented warning: a coefficient that may be infinite (monotone likelihood: SE x SD > 50
  # or |b| x SD > 15 for its covariate, that is on the scaled covariate), or no convergence.
  if (any(sqrt(diag(as.matrix(fit$var))) > 50 | abs(g) > 15) || fit$iter >= 50) { v$warning <- 1; return(v) }
  v$warning <- 0
  # Covariance at the final estimates (information evaluated at them).
  f0 <- tryCatch(suppressWarnings(survival::coxph(survival::Surv(df$time, df$event) ~ Z, ties = ties, init = g,
                                                  control = survival::coxph.control(iter.max = 0))),
                 error = function(e) NULL)
  Vz <- as.matrix(if (is.null(f0)) fit$var else f0$var)
  b <- g / sdx; V <- Vz / outer(sdx, sdx); se <- sqrt(diag(V))
  for (k in seq_len(pdim)) {
    lo <- b[k] - z * se[k]; hi <- b[k] + z * se[k]
    v[[paste0("b.", k)]] <- unname(b[k]); v[[paste0("se.", k)]] <- se[k]
    v[[paste0("ci_lo.", k)]] <- unname(lo); v[[paste0("ci_hi.", k)]] <- unname(hi)
    v[[paste0("z.", k)]] <- unname(abs(b[k] / se[k])); v[[paste0("p.", k)]] <- unname(2 * pnorm(-abs(b[k] / se[k])))
    v[[paste0("hr.", k)]] <- unname(exp(b[k]))
    v[[paste0("hr_ci_lo.", k)]] <- unname(exp(lo)); v[[paste0("hr_ci_hi.", k)]] <- unname(exp(hi))
  }
  lr <- 2 * (fit$loglik[2] - fit$loglik[1])
  v$lr_chi2 <- lr; v$lr_df <- pdim; v$lr_p <- pchisq(lr, pdim, lower.tail = FALSE)
  w <- as.numeric(t(g) %*% solve(Vz, g))  # Wald statistic, unchanged by the scaling
  v$wald_chi2 <- w; v$wald_df <- pdim; v$wald_p <- pchisq(w, pdim, lower.tail = FALSE)
  v$score_chi2 <- fit$score; v$score_df <- pdim; v$score_p <- pchisq(fit$score, pdim, lower.tail = FALSE)
  v$loglik <- fit$loglik[2]; v$m2ll <- -2 * fit$loglik[2]; v$aic <- -2 * fit$loglik[2] + 2 * pdim
  # Harrell's C as documented: (i, j) comparable when i had the event and t_j > t_i strictly
  # (equal times are not comparable); concordant when i has the larger linear predictor.
  lp <- linpred(Z, g); conc <- 0; comp <- 0
  for (i in which(df$event == 1)) {
    j <- which(df$time > df$time[i])
    comp <- comp + length(j); conc <- conc + sum(lp[i] > lp[j]) + 0.5 * sum(lp[i] == lp[j])
  }
  v$c_index <- conc / comp
  # Grambsch and Therneau test on the rank of the event times, classic form (documented).
  # (On the scaled covariates: the statistics and correlations do not change with it.)
  r <- tryCatch(as.matrix(residuals(fit, type = "schoenfeld")), error = function(e) NULL)
  if (!is.null(r) && nrow(r) >= 3) {  # at least three events (documented)
    tev <- as.numeric(rownames(r)); d <- nrow(r)
    rk <- rank(tev); gt <- rk - mean(rk); sg <- sum(gt^2)
    u <- colSums(gt * r); Vu <- as.vector(Vz %*% u)
    rs <- sweep(d * r %*% Vz, 2, g, "+")
    for (k in seq_len(pdim)) {
      chi <- d * Vu[k]^2 / (Vz[k, k] * sg)
      v[[paste0("ph_rho.", k)]] <- suppressWarnings(cor(rs[, k], rk))
      v[[paste0("ph_chi2.", k)]] <- chi; v[[paste0("ph_p.", k)]] <- pchisq(chi, 1, lower.tail = FALSE)
    }
    gl <- d * as.numeric(t(u) %*% Vz %*% u) / sg
    v$ph_global_chi2 <- gl; v$ph_global_p <- pchisq(gl, pdim, lower.tail = FALSE)
  }
  v
}

# ------------------------------------------------------------------------------- multiple logistic regression

# Model matrix as documented: an intercept, one column per continuous variable, one indicator
# per level present after the first for a categorical variable, and (option) the products of
# each pair of columns of two different variables, the columns of the first variable outside.
documented_design <- function(df, vars, interactions) {
  cols <- lapply(vars, function(k) {
    x <- df[[k]]
    if (is.factor(x)) {
      lv <- levels(droplevels(x))
      if (length(lv) < 2) return(list())
      out <- lapply(lv[-1], function(l) as.numeric(x == l)); names(out) <- paste0(k, "[", lv[-1], "]"); out
    } else { out <- list(as.numeric(x)); names(out) <- k; out }
  })
  all <- unlist(cols, recursive = FALSE)
  if (interactions && length(vars) > 1) {
    for (a in 1:(length(vars) - 1)) for (b in (a + 1):length(vars)) {
      for (ca in names(cols[[a]])) for (cb in names(cols[[b]])) all[[paste0(ca, ":", cb)]] <- cols[[a]][[ca]] * cols[[b]][[cb]]
    }
  }
  cbind(Intercept = 1, do.call(cbind, all))
}

# Hosmer-Lemeshow as documented: 10 groups of equal size by increasing predicted probability
# (stable order); with fewer than 10 distinct probabilities (ties within 1e-12), one group per
# distinct value; at least 3 groups, DF = groups - 2.
hosmer_lemeshow_doc <- function(y, prob, groups = 10) {
  n <- length(y); if (n < groups * 2) return(NULL)
  idx <- order(prob, method = "radix"); ps <- prob[idx]
  tie <- c(FALSE, abs(diff(ps)) <= 1e-12)
  distinct <- 1 + sum(!tie[-1])
  if (distinct < groups) {
    starts <- which(!tie); bounds <- cbind(starts - 1, c(starts[-1] - 1, n))
  } else {
    g <- 0:(groups - 1); bounds <- cbind((g * n) %/% groups, ((g + 1) * n) %/% groups)
  }
  if (nrow(bounds) < 3) return(NULL)
  stat <- 0
  for (r in seq_len(nrow(bounds))) {
    s <- idx[(bounds[r, 1] + 1):bounds[r, 2]]
    o <- sum(y[s]); e <- sum(prob[s]); ng <- length(s); den <- e * (1 - e / ng)
    if (den > 0) stat <- stat + (o - e)^2 / den
  }
  df <- nrow(bounds) - 2
  c(stat, pchisq(stat, df, lower.tail = FALSE))
}

# Documented: predicted probabilities equal up to rounding (1e-12) are ties. The equations of
# the fit can give exactly the same probability to subjects whose predictors differ.
tied_probabilities <- function(prob) {
  o <- order(prob); g <- cumsum(c(TRUE, diff(prob[o]) > 1e-12))
  prob[o] <- prob[o][match(g, g)]
  prob
}

ref_multiple_logistic <- function(case) {
  p <- case$params; conf <- conf_of(p); z <- qnorm(0.5 + conf / 2)
  vars <- case$table$vars
  preds <- as.integer(unlist(p$predictors))
  yv <- mv_var(vars[[as.integer(p$y %||% 0) + 1]])
  df <- data.frame(y = if (is.factor(yv)) yv else yv)
  nm <- vapply(preds, function(j) vars[[j + 1]]$name, "")
  for (j in seq_along(preds)) df[[nm[j]]] <- mv_var(vars[[preds[j] + 1]])
  df <- df[stats::complete.cases(df), , drop = FALSE]
  if (is.factor(df$y)) {
    if (nlevels(df$y) != 2) stop("the outcome must have exactly two values")
    y <- as.numeric(df$y == levels(df$y)[2])
  } else y <- df$y
  if (any(!(y %in% c(0, 1)))) stop("logistic regression needs Y coded as 0 or 1")
  X <- documented_design(df, nm, isTRUE(p$interactions))
  n <- nrow(X); k <- ncol(X)
  if (n < k + 1) stop("not enough complete rows for this model")
  # Fitted on the columns centered and scaled (the same model), moved back afterwards.
  m <- c(0, colMeans(X[, -1, drop = FALSE])); s <- c(1, apply(X[, -1, drop = FALSE], 2, function(u) sqrt(mean((u - mean(u))^2))))
  if (any(!(s > 0))) stop("design matrix is singular (collinear predictors?)")
  Z <- sweep(sweep(X, 2, m), 2, s, "/"); Z[, 1] <- 1
  if (qr(Z, tol = 1e-10)$rank < k) stop("design matrix is singular (collinear predictors?)")
  # Convergence as documented (relative change of the deviance below 1e-10, 100 iterations):
  # with nearly collinear columns, a tighter criterion only meets the rounding noise.
  fit <- tryCatch(suppressWarnings(glm.fit(Z, y, family = binomial(), control = glm.control(epsilon = 1e-10, maxit = 100))),
                  error = function(e) NULL)
  if (is.null(fit) || any(is.na(fit$coefficients))) stop("the model cannot be fitted")
  v <- list(n = n)
  mu <- fit$fitted.values
  # Separation (documented): the deviance levels off while the coefficients keep growing.
  # Iterating on from this solution, the predicted probabilities then reach 0 or 1.
  more <- tryCatch(suppressWarnings(glm.fit(Z, y, family = binomial(), start = fit$coefficients,
                                            control = glm.control(epsilon = 1e-14, maxit = 200))),
                   error = function(e) NULL)
  far <- !is.null(more) && any(more$fitted.values < 1e-10 | more$fitted.values > 1 - 1e-10)
  if (!fit$converged || far || any(mu < 1e-10 | mu > 1 - 1e-10)) { v$warning <- 1; return(v) }
  v$warning <- 0
  # A small change in deviance alone does not ensure accurate coefficients: a Wald endpoint
  # near zero subtracts two almost equal numbers. Use the refined fit when it converged.
  gam <- if (isTRUE(more$converged) && more$rank == k) more$coefficients else fit$coefficients
  # Documented: a coefficient at the level of rounding noise (scaled column) is zero.
  small <- seq_along(gam) > 1 & abs(gam) < 1e-10
  if (any(small)) gam[small] <- 0
  mu <- plogis(linpred(Z, gam))
  Vz <- chol2inv(qr.R(qr(Z * sqrt(mu * (1 - mu)))))  # (Z'WZ)^-1 by QR, without forming Z'WZ
  Tm <- diag(1 / s, k); Tm[1, -1] <- -m[-1] / s[-1]
  b <- as.vector(Tm %*% gam); V <- Tm %*% Vz %*% t(Tm); se <- sqrt(diag(V))
  for (j in seq_len(k)) {
    lo <- b[j] - z * se[j]; hi <- b[j] + z * se[j]
    v[[paste0("b.", j)]] <- b[j]; v[[paste0("se.", j)]] <- se[j]
    v[[paste0("ci_lo.", j)]] <- lo; v[[paste0("ci_hi.", j)]] <- hi
    v[[paste0("z.", j)]] <- abs(b[j] / se[j]); v[[paste0("p.", j)]] <- 2 * pnorm(-abs(b[j] / se[j]))
    v[[paste0("or.", j)]] <- exp(b[j]); v[[paste0("or_ci_lo.", j)]] <- exp(lo); v[[paste0("or_ci_hi.", j)]] <- exp(hi)
  }
  ll <- sum(y * log(mu) + (1 - y) * log(1 - mu)); yb <- mean(y)
  ll0 <- sum(y * log(yb) + (1 - y) * log(1 - yb))
  v$tjur <- mean(mu[y == 1]) - mean(mu[y == 0]); v$mcfadden <- 1 - ll / ll0
  v$coxsnell <- 1 - exp(2 * (ll0 - ll) / n); v$nagelkerke <- v$coxsnell / (1 - exp(2 * ll0 / n))
  g2 <- 2 * (ll - ll0); v$g2 <- g2; v$g2_p <- pchisq(g2, k - 1, lower.tail = FALSE)
  hl <- hosmer_lemeshow_doc(y, mu); if (!is.null(hl)) { v$hl <- hl[1]; v$hl_p <- hl[2] }
  v$aicc <- -2 * ll + 2 * k + 2 * k * (k + 1) / (n - k - 1)
  pr <- tied_probabilities(mu)
  if (any(y == 0) && any(y == 1)) { r <- roc_area(pr[y == 0], pr[y == 1], conf); v$auc <- r$auc; v$auc_p <- r$p }
  cut <- as.numeric(p$cutoff %||% 0.5); pr1 <- pr >= cut - 1e-12
  a <- sum(y == 0 & !pr1); bb <- sum(y == 0 & pr1); cc <- sum(y == 1 & !pr1); dd <- sum(y == 1 & pr1)
  v$obs0_pred0 <- a; v$obs0_pred1 <- bb; v$obs0_pct <- 100 * a / max(a + bb, 1)
  v$obs1_pred0 <- cc; v$obs1_pred1 <- dd; v$obs1_pct <- 100 * dd / max(cc + dd, 1)
  v$total_pred0 <- a + cc; v$total_pred1 <- bb + dd; v$total_pct <- 100 * (a + dd) / n
  v
}

# ------------------------------------------------------------------------------- principal component analysis

ref_pca <- function(case) {
  p <- case$params
  vars <- case$table$vars
  X <- do.call(cbind, lapply(vars, function(v) col_values(v$values)))
  # Documented: a variable constant over its values is left out; at least two variables.
  varying <- apply(X, 2, function(u) { u <- u[!is.na(u)]; length(u) > 0 && any(u != u[1]) })
  X <- X[, varying, drop = FALSE]
  if (ncol(X) < 2) stop("PCA needs at least two continuous variables that vary")
  X <- X[stats::complete.cases(X), , drop = FALSE]
  n <- nrow(X); k <- ncol(X)
  if (n < 3) stop("PCA needs at least 3 complete rows and 2 variables")
  std <- !identical(p$method, "center")
  # Centered on the values minus one of them (exact), then the documented computation.
  Z <- sweep(X, 2, X[1, ]); Z <- sweep(Z, 2, colMeans(Z))
  if (std) { s <- apply(Z, 2, function(u) sqrt(sum(u^2) / (n - 1))); Z <- sweep(Z, 2, s, "/") }
  C <- crossprod(Z) / (n - 1)
  e <- eigen(C, symmetric = TRUE)
  # Documented: an eigenvalue below 1e-12 of the largest (rounding noise) is 0.
  lam <- e$values; lam[lam <= 1e-12 * max(lam)] <- 0; V <- e$vectors
  # Documented sign: the largest coordinate (in absolute value) of each eigenvector positive.
  # (Among coordinates equal to the largest within 1e-9, the first one.)
  for (j in seq_len(k)) { i <- which(abs(V[, j]) >= max(abs(V[, j])) * (1 - 1e-9))[1]; if (V[i, j] < 0) V[, j] <- -V[, j] }
  tot <- sum(lam); prop <- lam / tot; cum <- cumsum(prop)
  v <- list()
  for (j in seq_len(k)) { v[[paste0("eigen.", j)]] <- lam[j]; v[[paste0("prop.", j)]] <- 100 * prop[j]; v[[paste0("cum.", j)]] <- 100 * cum[j] }
  sel <- p$selection %||% "parallel"; th <- as.numeric(p$threshold %||% 1)
  m <- switch(sel, kaiser = sum(lam > 1), threshold = sum(lam > th), fixed = min(floor(th), k),
              variance = which(cum >= th / 100 - 1e-12)[1], NA)
  if (!is.na(m)) v$selected <- max(1, m)
  # Eigenvectors of eigenvalues closer than 1e-6 (relative) to a neighbour are not determined.
  gap <- function(j) min(abs(lam[j] - lam[-j])) / max(lam[1], 1e-300)
  scores <- Z %*% V
  for (j in seq_len(k)) {
    if (k > 1 && gap(j) < 1e-6) next
    for (i in seq_len(k)) { v[[paste0("vec.", i, ".", j)]] <- V[i, j]; v[[paste0("load.", i, ".", j)]] <- V[i, j] * sqrt(lam[j]) }
    if (j <= 2) for (r in seq_len(n)) v[[paste0("score", j, ".", r)]] <- scores[r, j]
  }
  v
}

# ------------------------------------------------------------------------------- nonlinear regression

# Variance's documented automatic starting values of the covered equations, from the rule
# variables of the points of a data set (in the order of the table).
nl_auto_start <- function(name, x, y) {
  ymin <- min(y); ymax <- max(y); ymid <- (ymin + ymax) / 2
  xatymid <- x[which.min(abs(y - ymid))]
  yatxmin <- y[which.min(x)]; yatxmax <- y[max(which(x == max(x)))]
  xrange <- max(max(x) - min(x), 1e-12)
  xm <- mean(x); sxx <- sum((x - xm)^2); slope <- if (sxx > 0) sum((x - xm) * (y - mean(y))) / sxx else 0
  switch(name,
    "Agonist, log dose, variable slope (4PL)" = c(Bottom = ymin, Top = ymax, LogEC50 = xatymid, HillSlope = if (slope < 0) -1 else 1),
    "Exponential decay, one phase" = c(Y0 = yatxmin, Plateau = yatxmax, K = 4 / xrange),
    "Michaelis-Menten" = c(Vmax = ymax, Km = xatymid),
    "Exponential growth" = c(Y0 = sign(yatxmax) * abs(yatxmin), K = 1 / xrange),
    "Polynomial, degree 2" = c(B0 = mean(y) - slope * xm, B1 = slope, B2 = 0),
    "Standard curve: 4PL, log dose" = c(Bottom = ymin, Top = ymax, LogEC50 = xatymid, HillSlope = if (slope < 0) -1 else 1),
    "Standard curve: line" = c(YIntercept = mean(y) - slope * xm, Slope = slope),
    "Standard curve: quadratic" = c(B0 = mean(y) - slope * xm, B1 = slope, B2 = 0),
    "Standard curve: hyperbola" = c(Bmax = ymax, Kd = xatymid))
}

nl_rhs <- function(name) {
  switch(name,
    "Agonist, log dose, variable slope (4PL)" = quote(Bottom + (Top - Bottom) / (1 + 10^((LogEC50 - x) * HillSlope))),
    "Exponential decay, one phase" = quote((Y0 - Plateau) * exp(-K * x) + Plateau),
    "Michaelis-Menten" = quote(Vmax * x / (Km + x)),
    "Exponential growth" = quote(Y0 * exp(K * x)),
    "Polynomial, degree 2" = quote(B0 + B1 * x + B2 * x^2),
    "Standard curve: 4PL, log dose" = quote(Bottom + (Top - Bottom) / (1 + 10^((LogEC50 - x) * HillSlope))),
    "Standard curve: line" = quote(YIntercept + Slope * x),
    "Standard curve: quadratic" = quote(B0 + B1 * x + B2 * x^2),
    "Standard curve: hyperbola" = quote(Bmax * x / (Kd + x)),
    NULL)
}

ref_nonlin <- function(case) {
  p <- case$params; conf <- conf_of(p)
  rhs <- nl_rhs(p$equation); if (is.null(rhs)) unsupported("equation not covered")
  nl_fits <- list()  # fits of the data sets fitted alone, for the interpolation
  start <- unlist(p[["__start"]]); pn <- names(start); np <- length(pn)
  # Exact derivatives of the model (symbolic differentiation).
  G <- deriv(rhs, pn, function.arg = c(pn, "x"))
  # Constraints: "P = value" (fixed) and "P shared" (one value for all the data sets).
  fixed <- setNames(rep(NA_real_, np), pn); shared <- setNames(rep(FALSE, np), pn)
  for (line in strsplit(p$constraints %||% "", "\n", fixed = TRUE)[[1]]) {
    line <- trimws(line); if (!nzchar(line)) next
    m <- regmatches(line, regexec("^(\\w+)\\s*=\\s*(.+)$", line))[[1]]
    if (length(m) == 3 && m[2] %in% pn) { fixed[m[2]] <- as.numeric(m[3]); next }
    m <- regmatches(line, regexec("^(\\w+)\\s+shared$", line))[[1]]
    if (length(m) == 2 && m[2] %in% pn) { shared[m[2]] <- TRUE; next }
    unsupported("constraint not covered")
  }
  weighting <- p$weighting %||% "none"
  if (!(weighting %in% c("none", "rel"))) unsupported("weighting not covered")
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  tt <- titles_of(case$table$titles, k)
  means <- identical(p$replicates, "mean")
  ok_info <- c(1, 2, 3, 4, 6, 7, 8)
  sets <- lapply(seq_len(k), function(dd) {
    xx <- c(); yy <- c(); rows <- ys[[dd]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (!length(vv)) next
      if (means) { xx <- c(xx, x[i]); yy <- c(yy, mean(vv)) } else { xx <- c(xx, rep(x[i], length(vv))); yy <- c(yy, vv) }
    }
    list(x = xx, y = yy)
  })
  keep <- which(vapply(sets, function(s) length(s$x) > 0, TRUE))
  v <- list()
  for (dd in keep) {
    v[[paste0("n_x.", tt[dd])]] <- length(unique(sets[[dd]]$x)); v[[paste0("n_y.", tt[dd])]] <- length(sets[[dd]]$y)
  }
  # Data sets fitted together: all of them when a parameter is shared, else each alone.
  groups <- if (any(shared)) list(keep) else as.list(keep)
  for (g in groups) {
    ng <- length(g)
    # Free parameters: index of parameter q of the si-th set of the group (NA: fixed).
    idx <- matrix(NA_integer_, ng, np); th0 <- c()
    for (si in seq_len(ng)) for (q in seq_len(np)) {
      if (!is.na(fixed[q])) next
      if (shared[q] && si > 1) { idx[si, q] <- idx[1, q]; next }
      th0 <- c(th0, unname(start[q])); idx[si, q] <- length(th0)
    }
    nf <- length(th0)
    local_th <- function(th, si) vapply(seq_len(np), function(q) if (is.na(idx[si, q])) fixed[[q]] else th[idx[si, q]], 0)
    # Residuals (weighted) and their Jacobian over the free parameters.
    resid <- function(th) unlist(lapply(seq_len(ng), function(si) {
      s <- sets[[g[si]]]; f <- as.vector(do.call(G, c(as.list(setNames(local_th(th, si), pn)), list(x = s$x))))
      if (weighting == "rel") (s$y - f) / abs(f) else s$y - f
    }))
    jacob <- function(th) do.call(rbind, lapply(seq_len(ng), function(si) {
      s <- sets[[g[si]]]; e <- do.call(G, c(as.list(setNames(local_th(th, si), pn)), list(x = s$x)))
      f <- as.vector(e); gr <- attr(e, "gradient")
      d <- if (weighting == "rel") -sign(f) * s$y * gr / f^2 else -gr
      J <- matrix(0, length(s$x), nf)
      for (q in seq_len(np)) if (!is.na(idx[si, q])) J[, idx[si, q]] <- J[, idx[si, q]] + d[, q]
      J
    }))
    raw <- function(th, si) {
      s <- sets[[g[si]]]; s$y - as.vector(do.call(G, c(as.list(setNames(local_th(th, si), pn)), list(x = s$x))))
    }
    # Least squares (MINPACK with the exact Jacobian) over the free parameters `free`, the
    # others held at their values in t0; NULL when the curve cannot be computed. A step where
    # the curve is not finite gets huge residuals, so that it is refused (as Variance does).
    lsq <- function(t0, free) {
      fit <- tryCatch(minpack.lm::nls.lm(par = t0[free],
          fn = function(q) { t <- t0; t[free] <- q; r <- resid(t); r[!is.finite(r)] <- 1e100; r },
          jac = function(q) { t <- t0; t[free] <- q; J <- jacob(t)[, free, drop = FALSE]; J[!is.finite(J)] <- 0; J },
          control = minpack.lm::nls.lm.control(ftol = 1e-15, ptol = 1e-15, maxiter = 1000)),
        error = function(e) NULL)
      if (is.null(fit)) return(NULL)
      t <- t0; t[free] <- fit$par
      ss <- sum(resid(t)^2)
      if (!is.finite(ss)) return(NULL)
      list(th = t, ss = ss, info = fit$info)
    }
    n <- sum(vapply(g, function(dd) length(sets[[dd]]$y), 0))
    put_g <- function(key, val) for (dd in g) v[[paste0(key, ".", tt[dd])]] <<- val
    if (n <= nf) { put_g("converged", 0); next }
    # Starts: the true parameters of each data set, and those of the first data set for
    # all; the fit with the lowest sum of squares is kept (the global minimum).
    own <- p[["__starts"]]
    th1 <- th0
    if (length(own) >= max(g)) for (si in seq_len(ng)) for (q in seq_len(np)) {
      i <- idx[si, q]; if (is.na(i) || (shared[q] && si > 1)) next
      th1[i] <- as.numeric(own[[g[si]]][[pn[q]]])
    }
    # (Also from these starts with every parameter multiplied or divided by 2 and 10: with
    # weights 1/Y^2 and few points, the sum of squares has several valleys.)
    # The documented automatic start of Variance (a shared parameter takes the value of
    # the first data set).
    th_doc <- th0
    for (si in seq_len(ng)) {
      s <- sets[[g[si]]]; a <- nl_auto_start(p$equation, s$x, s$y)
      for (q in seq_len(np)) { i <- idx[si, q]; if (!is.na(i) && !(shared[q] && si > 1)) th_doc[i] <- a[[pn[q]]] }
    }
    f <- NULL
    starts <- list(th_doc, th1, th0)
    for (fac in c(2, 0.5, 10, 0.1)) starts <- c(starts, list(th1 * fac))
    # Only a regular minimum counts (finite derivatives, full rank): a start can reach a
    # degenerate limit (a Hill slope going to infinity) with a lower sum of squares.
    regular <- function(r) { J <- jacob(r$th); all(is.finite(J)) && qr(J)$rank == nf }
    for (st in starts) {
      r <- lsq(st, rep(TRUE, nf))
      if (!is.null(r) && r$info %in% ok_info && (is.null(f) || r$ss < f$ss) && regular(r)) f <- r
    }
    if (is.null(f)) { put_g("converged", 0); next }
    # Compared only when the documented start reaches the lowest minimum found: otherwise the
    # sum of squares has several minima and the one Variance reports depends on where its
    # search starts (a limit of every local optimization, documented in the guide).
    fd <- lsq(th_doc, rep(TRUE, nf))
    if (is.null(fd) || !(fd$info %in% ok_info) || fd$ss > f$ss * (1 + 1e-9) + 1e-300)
      unsupported("several local minima: the documented starting values do not lead to the lowest one")
    # Variance's documented algorithm (Levenberg-Marquardt of the guide: central differences
    # with h = 1e-6 max(|theta|, 1e-6), (J'J + lambda diag(J'J)) delta = -J'r, lambda from 1e-3,
    # divided by 10 after an accepted step, multiplied by 10 otherwise, two small steps) run
    # from the documented starting values: when it stops in another valley than the lowest
    # minimum (a flat curve with LogEC50 near -28 where MINPACK finds -5.95), the fit depends on
    # the path of the search, a limit of every local optimization: not compared.
    lm_doc <- function(t0) {
      th <- t0; r <- resid(th); if (!all(is.finite(r))) return(Inf)
      ss <- sum(r^2); lam <- 1e-3; small <- 0
      jac_num <- function(t) {
        J <- matrix(0, length(r), nf)
        for (j in seq_len(nf)) {
          h <- 1e-6 * max(abs(t[j]), 1e-6); tp <- t; tm <- t; tp[j] <- tp[j] + h; tm[j] <- tm[j] - h
          J[, j] <- (resid(tp) - resid(tm)) / (2 * h)
        }
        J
      }
      J <- jac_num(th)
      for (it in 1:1000) {
        A <- crossprod(J); g <- -crossprod(J, r); improved <- FALSE
        while (lam < 1e16) {
          d <- diag(A); d[!(d > 0)] <- 1
          step <- tryCatch(solve(A + lam * diag(d, nf), g), error = function(e) NULL)
          if (is.null(step) || !all(is.finite(step))) { lam <- lam * 10; next }
          cand <- th + as.vector(step); rc <- resid(cand)
          if (all(is.finite(rc))) {
            sn <- sum(rc^2)
            if (sn <= ss) {
              rel <- (ss - sn) / max(ss, 1e-300); ms <- max(abs(cand - th) / pmax(abs(th), 1e-10))
              th <- cand; r <- rc; ss <- sn; lam <- max(lam / 10, 1e-12); improved <- TRUE
              small <- if (rel < 1e-12 || ms < 1e-12 || ss < 1e-300) small + 1 else 0
              break
            }
          }
          lam <- lam * 10
        }
        if (!improved || small >= 2) break
        J <- jac_num(th)
      }
      ss
    }
    if (!isTRUE(lm_doc(th_doc) <= f$ss * (1 + 1e-6) + 1e-300))
      unsupported("the documented algorithm stops in another valley from the documented starting values")
    th <- f$th; ss <- f$ss; dof <- n - nf
    # The 4PL curve is unchanged when Bottom and Top are exchanged and HillSlope changes sign:
    # the form with Bottom < Top is Variance's (its starting values are Bottom = smallest Y,
    # Top = largest Y).
    if (all(c("Bottom", "Top", "HillSlope") %in% pn) && all(is.na(fixed[c("Bottom", "Top", "HillSlope")]))) {
      flip <- vapply(seq_len(ng), function(si) th[idx[si, "Bottom" == pn]] > th[idx[si, "Top" == pn]], TRUE)
      if (all(flip) || (any(flip) && !shared["HillSlope"])) {
        done <- c()
        for (si in which(flip)) {
          bi <- idx[si, which(pn == "Bottom")]; ti <- idx[si, which(pn == "Top")]; hi <- idx[si, which(pn == "HillSlope")]
          tmp <- th[bi]; th[bi] <- th[ti]; th[ti] <- tmp
          if (!(hi %in% done)) { th[hi] <- -th[hi]; done <- c(done, hi) }
        }
      }
    }
    J <- jacob(th); qj <- qr(J)
    yall <- unlist(lapply(g, function(dd) sets[[dd]]$y))
    # Documented status: a perfect fit, or a parameter whose dependency exceeds 0.9999
    # ("Ambiguous"), is not a converged fit.
    if (qj$rank < nf || ss <= 1e-20 * sum((yall - mean(yall))^2)) { put_g("converged", 0); next }
    Ai <- matrix(0, nf, nf); Ai[qj$pivot, qj$pivot] <- chol2inv(qr.R(qj))
    dep <- 1 - 1 / (colSums(J^2) * diag(Ai))
    # Documented: an eigenvalue of J'J scaled to a unit diagonal below 1e-10 of the largest is
    # a direction the data do not determine (infinite variance, dependency 1).
    dsc <- 1 / sqrt(colSums(J^2)); Sc <- crossprod(J) * outer(dsc, dsc)
    lam <- eigen(Sc, symmetric = TRUE, only.values = TRUE)$values
    # Variance differentiates numerically with the step h = 1e-6 max(|theta|, 1e-6): a
    # parameter whose step changes no residual by more than their rounding has no visible
    # effect (a zero column of its Jacobian: an undetermined direction, documented).
    hj <- 1e-6 * pmax(abs(th), 1e-6)
    rsc <- unlist(lapply(seq_len(ng), function(si) {
      s <- sets[[g[si]]]; fv <- s$y - raw(th, si)
      (abs(s$y) + abs(fv)) * (if (weighting == "rel") 1 / abs(fv) else 1)
    }))
    unseen <- vapply(seq_len(nf), function(j) all(2 * hj[j] * abs(J[, j]) <= 4 * .Machine$double.eps * rsc), TRUE)
    if (any(dep > 0.9999) || min(lam) <= 1e-10 * max(lam) || any(unseen)) { put_g("converged", 0); next }
    put_g("converged", 1)
    se <- sqrt(diag(Ai) * ss / dof)
    if (ng == 1 && nf == np) nl_fits[[tt[g[1]]]] <- list(th = setNames(th, pn), V = Ai * ss / dof, dof = dof, G = G)
    # Precision attainable with Variance's documented numerical derivatives: a central
    # difference with the step h = 1e-6 max(|theta|, 1e-6) has a rounding error of about
    # eps max|Y| / h relative to the derivative's size (large for a parameter at 0, such as
    # the linear term of a symmetric parabola), which the covariance amplifies by the
    # parameter's variance inflation 1 / (1 - dependency).
    fit_y <- unlist(lapply(seq_len(ng), function(si) sets[[g[si]]]$y - raw(th, si)))
    ysc <- max(abs(yall)) * (if (weighting == "rel") max(1 / abs(fit_y)) else 1)
    derr <- .Machine$double.eps * ysc / (hj * sqrt(colMeans(J^2)))
    rt <- min(1e-3, 10 * max(derr * diag(Ai) * colSums(J^2)))
    if (is.finite(rt) && rt > 1e-5) v[["__rel_tol"]] <- max(v[["__rel_tol"]] %||% 0, rt)
    # Precision of the standard errors attainable when the parameters are known to about
    # 1e-6 sqrt(df) of their standard errors (Variance's documented convergence): their
    # change for such a move of each parameter, with a margin of 10.
    se_at <- function(t) {
      Jt <- jacob(t); qt2 <- qr(Jt); if (qt2$rank < nf) return(rep(NA_real_, nf))
      A <- matrix(0, nf, nf); A[qt2$pivot, qt2$pivot] <- chol2inv(qr.R(qt2))
      sqrt(diag(A) * sum(resid(t)^2) / dof)
    }
    sens <- 0
    for (j in seq_len(nf)) {
      t2 <- th; t2[j] <- t2[j] + 1e-6 * sqrt(dof) * se[j]; s2 <- se_at(t2)
      if (all(is.finite(s2))) sens <- max(sens, max(abs(s2 - se) / se))
    }
    rt2 <- min(1e-3, 10 * sens)
    if (is.finite(rt2) && rt2 > 1e-5) v[["__rel_tol"]] <- max(v[["__rel_tol"]] %||% 0, rt2)
    ci <- matrix(NA_real_, nf, 2)
    if (identical(p$ci_method, "symmetric")) {
      tq <- qt(0.5 + conf / 2, dof)
      ci <- cbind(th - tq * se, th + tq * se)
    } else {
      # Profile likelihood (documented): where the minimum of the sum of squares over the
      # other parameters reaches SS * (1 + F(1, df) / df); searched from the estimate in steps
      # of SE growing by 1.6 (at most 40, and not beyond 100 t* SE), each refit starting from
      # the refit at the last value inside the interval; a bound not reached is infinite.
      fq <- qf(conf, 1, dof)
      target <- ss * (1 + fq / dof)
      # A target more than 11 times the minimum (F*/df > 10: one or two degrees of freedom)
      # sends the profile through regions where the model degenerates, and the crossings
      # depend on the path of each optimizer: not compared.
      # With weights computed from the curve (1/Y^2), the weighted sum of squares has valleys
      # where the curve passes through zero between the data: not compared either.
      wide <- fq / dof > 10 || weighting == "rel"
      # NULL where the curve cannot be computed (the bound is then unknown).
      prof <- function(i, value, st) { t0 <- th; t0[i] <- value; t0[-i] <- st; lsq(t0, seq_len(nf) != i) }
      # A refit that reaches the target is repeated from the best fit; the lower sum of
      # squares counts.
      # A refit that reaches the target is repeated from the best fit (documented); the
      # reference also tries the best fit with each other parameter multiplied or divided by
      # 10, so as to find the lowest valley (the profile is a minimum over the others).
      refit <- function(i, value, first) {
        r <- prof(i, value, first); if (!is.null(r) && r$ss < target) return(r)
        others <- list(th[-i])
        for (j in seq_len(nf - 1)) for (fac in c(10, 0.1)) { st <- th[-i]; st[j] <- st[j] * fac; others <- c(others, list(st)) }
        for (st in others) {
          r2 <- prof(i, value, st)
          if (!is.null(r2) && (is.null(r) || r2$ss < r$ss)) r <- r2
          if (!is.null(r) && r$ss < target) break
        }
        r
      }
      search <- function(i, dir, from_best = FALSE) {
        step <- if (is.finite(se[i]) && se[i] > 0) se[i] else max(abs(th[i]), 1) * 0.1
        inside <- th[-i]; prev <- th[i]
        if (from_best) refit <- function(i, value, first) prof(i, value, th[-i])
        reach <- 100 * sqrt(fq) * se[i]; if (!is.finite(reach) || reach <= 0) reach <- Inf
        for (it in 1:40) {
          last <- step >= reach
          cand <- th[i] + dir * min(step, reach)
          r <- refit(i, cand, inside); if (is.null(r)) return(dir * Inf)
          if (r$ss < target) {
            if (last) return(dir * Inf)
            inside <- r$th[-i]; prev <- cand; step <- step * 1.6; next
          }
          a <- prev; b <- cand
          for (kk in 1:200) {
            m <- (a + b) / 2
            s <- refit(i, m, inside); if (is.null(s)) return(dir * Inf)
            if (s$ss >= target) b <- m else { a <- m; inside <- s$th[-i] }
            if (abs(b - a) <= 1e-14 * max(abs(a), abs(b))) break
          }
          # The crossing stands if the refit at b from the refit just inside confirms it. It
          # is not compared (NA) when another parameter of the refit lies beyond 100 t* SE of
          # its best value: the bound then comes from a degenerate valley of the sum of squares
          # (a rate going to infinity, a plateau to -Inf), which another refit can miss.
          sb <- refit(i, b, inside); if (is.null(sb)) return(dir * Inf)
          if (sb$ss >= target) {
            far <- abs(inside - th[-i]) > 100 * sqrt(fq) * se[-i]
            return(if (any(far, na.rm = TRUE)) NA else (a + b) / 2)
          }
          if (last) return(dir * Inf)
          inside <- sb$th[-i]; prev <- b; step <- step * 1.6
        }
        dir * Inf
      }
      # A bound is compared only when it does not depend on the path of the refits: the
      # documented search (each refit from the previous one inside the interval) and the
      # same search with every refit from the best fit must agree. Otherwise the profile has
      # several valleys (often one at infinity: a plateau going to -Inf while the rate goes
      # to 0) and the bound is not determined by the data (NA: not compared).
      for (i in seq_len(nf)) for (d in c(-1, 1)) {
        if (wide) next
        a <- search(i, d); b <- search(i, d, TRUE)
        same <- !is.na(a) && !is.na(b) && (
          (is.infinite(a) && is.infinite(b) && sign(a) == sign(b)) ||
          (is.finite(a) && is.finite(b) && abs(a - b) <= 1e-6 * max(abs(a), abs(b), se[i])))
        ci[i, (d + 3) / 2] <- if (isTRUE(same)) a else NA
      }
    }
    kk <- nf + 1; aicc <- n * log(ss / n) + 2 * kk + 2 * kk * (kk + 1) / (n - kk - 1)
    for (si in seq_len(ng)) {
      nm <- tt[g[si]]; put <- function(key, val) v[[paste0(key, ".", nm)]] <<- val
      for (q in seq_len(np)) {
        i <- idx[si, q]; if (is.na(i)) next
        put(paste0("b_", pn[q]), th[i]); put(paste0("se_", pn[q]), se[i])
        if (!is.na(ci[i, 1])) put(paste0("ci_lo_", pn[q]), ci[i, 1])
        if (!is.na(ci[i, 2])) put(paste0("ci_hi_", pn[q]), ci[i, 2])
      }
      e <- raw(th, si); yy <- sets[[g[si]]]$y
      put("df", dof); put("ss", ss); put("syx", sqrt(ss / dof)); put("aicc", aicc)
      put("r2", 1 - sum(e^2) / sum((yy - mean(yy))^2))
    }
  }
  attr(v, "fits") <- nl_fits
  v
}

# ------------------------------------------------------------------------------- nested analyses

ref_nested <- function(case) {
  p <- case$params; conf <- conf_of(p); alt <- alt_of(p$tail)
  mode <- p$zero_variance %||% "keep"
  G <- case$table$groups
  units <- list(); gid <- c()
  for (j in seq_along(G)) for (u in G[[j]]) {
    vv <- col_values(u); vv <- vv[!is.na(vv)]
    if (length(vv)) { units[[length(units) + 1]] <- vv; gid <- c(gid, j) }
  }
  present <- sort(unique(gid))
  if (length(present) < 2) stop("nested analyses need at least two groups with data")
  g <- length(present); gi <- match(gid, present)
  y <- unlist(units); sh <- y[1]
  # Values minus the first one (exact for values that share their leading digits).
  ys <- y - sh; us <- lapply(units, function(u) u - sh)
  grp <- factor(rep(gi, lengths(units)), levels = seq_len(g))
  unit <- factor(rep(seq_along(units), lengths(units)))
  nsub <- length(units); N <- length(y)
  v <- list()
  two <- function(a, b) {
    # Documented: at least 2 values in each group of an unpaired t test.
    if (length(a) < 2 || length(b) < 2) stop("each group needs at least 2 values")
    tt <- t.test(b, a, var.equal = TRUE, alternative = alt)
    ci <- t.test(b, a, var.equal = TRUE, conf.level = conf)$conf.int
    v$t <<- unname(tt$statistic); v$df <<- unname(tt$parameter); v$p <<- tt$p.value
    v$diff <<- mean(b) - mean(a); v$ci_lo <<- ci[1]; v$ci_hi <<- ci[2]
  }
  oneway <- function(groups) {
    yy <- unlist(groups); ff <- factor(rep(seq_along(groups), lengths(groups)))
    a <- anova(lm(yy ~ ff))
    v$f <<- a["ff", "F value"]; v$dfn <<- a["ff", "Df"]; v$dfd <<- a["Residuals", "Df"]
    v$p <<- a["ff", "Pr(>F)"]
  }
  # The mixed model needs replicates that vary within the units: values exactly additive in
  # the units leave the restricted likelihood without a maximum, and Variance then analyses
  # the means of the units (documented).
  within <- sum(vapply(us, function(u) sum((u - mean(u))^2), 0))
  estimable <- mode != "nobound" && N > g && nsub >= 2 &&
    within > (64 * .Machine$double.eps)^2 * sum(ys^2)
  if (estimable) {
    ctl <- lme4::lmerControl(optimizer = "bobyqa", optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                             check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore",
                             calc.derivs = FALSE)
    fit <- suppressMessages(lme4::lmer(ys ~ grp + (1 | unit), REML = TRUE, control = ctl))
    lf <- lme4::lFormula(ys ~ grp + (1 | unit), REML = TRUE,
                         control = lme4::lmerControl(check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore"))
    dev <- do.call(lme4::mkLmerDevfun, lf)
    th <- unname(lme4::getME(fit, "theta"))
    # bobyqa compares deviances, which locates the optimum to about 1e-6 of theta only (1e-5 of
    # the variances). It is refined where the slope of lme4's own deviance is zero, by central
    # differences of order 4, and the model is rebuilt there by lme4.
    if (th > 1e-8) {
      slope <- function(u) { h <- 1e-3
        8 * (dev(exp(u + h)) - dev(exp(u - h))) - (dev(exp(u + 2 * h)) - dev(exp(u - 2 * h))) }
      for (w in c(1e-4, 1e-3, 1e-2)) {
        a <- slope(log(th) - w); b <- slope(log(th) + w)
        if (is.finite(a) && is.finite(b) && a < 0 && b > 0) {
          th <- exp(stats::uniroot(slope, log(th) + c(-w, w), tol = 1e-14)$root)
          # A function of its own: the model keeps the state of the last evaluation.
          at_th <- do.call(lme4::mkLmerDevfun, lf); d_th <- at_th(th)
          fit <- lme4::mkMerMod(environment(at_th), list(par = th, fval = d_th, conv = 0, message = NULL),
                                lf$reTrms, fr = lf$fr)
          break
        }
      }
    }
    vc <- as.data.frame(lme4::VarCorr(fit)); s2u <- vc$vcov[vc$grp == "unit"]; s2 <- stats::sigma(fit)^2
    # REML maximum on the boundary (Variance examines lambda = 0): lme4 can stop at an
    # interior point whose deviance is no lower than at theta = 0 (a variance between units of
    # 32 with a likelihood ratio of 0). The fit at the boundary is ordinary least squares.
    ols <- NULL
    if (th > 0 && dev(0) <= dev(th) + 1e-12 * abs(dev(th))) {
      ols <- lm(ys ~ grp); s2u <- 0; s2 <- summary(ols)$sigma^2; th <- 0
    }
    zero <- s2u <= 1e-10 * s2
    if (!(mode == "remove" && zero)) {
      v$path <- 1
      if (is.null(ols)) { b <- lme4::fixef(fit)[-1]; V <- as.matrix(stats::vcov(fit))[-1, -1, drop = FALSE] }
      else { b <- stats::coef(ols)[-1]; V <- as.matrix(stats::vcov(ols))[-1, -1, drop = FALSE] }
      df2 <- nsub - g
      if (g == 2) {
        se <- sqrt(V[1, 1]); t <- unname(b[1] / se)
        v$t <- t; v$df <- df2; v$p <- 2 * pt(-abs(t), df2)
        tc <- qt(0.5 + conf / 2, df2)
        v$diff <- unname(b[1]); v$ci_lo <- unname(b[1] - tc * se); v$ci_hi <- unname(b[1] + tc * se)
      } else {
        f <- as.numeric(t(b) %*% solve(V, b)) / (g - 1)
        v$f <- f; v$dfn <- g - 1; v$dfd <- df2; v$p <- pf(f, g - 1, df2, lower.tail = FALSE)
      }
      v$var_units <- s2u; v$var_within <- s2; v$icc <- s2u / (s2u + s2)
      l0 <- as.numeric(stats::logLik(lm(ys ~ grp), REML = TRUE))
      l1 <- if (is.null(ols)) as.numeric(stats::logLik(fit)) else l0
      chi <- max(0, 2 * (l1 - l0)); v$lrt_chi2 <- chi; v$lrt_p <- 0.5 * pchisq(chi, 1, lower.tail = FALSE)
      v$n_units <- nsub
      # Precision attainable at a flat REML optimum (as for the one-way mixed model).
      rho_th <- 0
      if (th > 1e-8) {
        h <- 1e-3 * th; d0 <- dev(th); d2 <- (dev(th + h) - 2 * d0 + dev(th - h)) / h^2
        if (is.finite(d2) && d2 > 0) rho_th <- 2 * sqrt(2 * 1e-12 * abs(d0) / d2) / th
      }
      rho_res <- 1e3 * .Machine$double.eps * max(abs(y)) / sqrt(s2)
      v[["__rel_tol"]] <- max(1e-6, rho_th, if (is.finite(rho_res)) rho_res else 0)
      return(v)
    }
    # The random term is removed: every replicate is analysed.
    v$path <- 2
    vals <- lapply(seq_len(g), function(k) ys[as.integer(grp) == k])
    if (g == 2) two(vals[[1]], vals[[2]]) else oneway(vals)
    return(v)
  }
  # Means of the units (NOBOUND, or a mixed model that cannot be estimated), with the
  # variance components of the method of moments (documented, unbounded).
  v$path <- 3
  means <- lapply(seq_len(g), function(k) vapply(us[gi == k], mean, 0))
  if (g == 2) two(means[[1]], means[[2]]) else oneway(means)
  wdf <- sum(lengths(us) - 1)
  v$var_within <- if (wdf > 0) within / wdf else NaN
  nbar <- N / nsub
  dfu <- sum(lengths(means) - 1); ssu <- sum(vapply(means, function(m) sum((m - mean(m))^2), 0))
  msu <- if (dfu > 0) nbar * ssu / dfu else NaN
  v$var_units <- (msu - v$var_within) / nbar
  v$n_units <- nsub
  v
}

# ------------------------------------------------------------------------------- data processing

# Column-table columns as a matrix (rows x data sets, NA = missing).
col_matrix <- function(columns) {
  cols <- lapply(columns, col_values); r <- max(lengths(cols))
  m <- matrix(NA_real_, r, length(cols))
  for (j in seq_along(cols)) if (length(cols[[j]])) m[seq_along(cols[[j]]), j] <- cols[[j]]
  m
}

ref_fraction_total <- function(case) {
  p <- case$params; conf <- conf_of(p)
  m <- col_matrix(case$table$columns); k <- ncol(m)
  used <- max(which(rowSums(!is.na(m)) > 0)); m <- m[seq_len(used), , drop = FALSE]
  ct <- colSums(m, na.rm = TRUE); rt <- rowSums(m, na.rm = TRUE); g <- sum(ct)
  S <- if (isTRUE(p$as_percent %||% TRUE)) 100 else 1
  mode <- p$divide_by %||% "column"
  v <- list()
  for (i in seq_len(used)) {
    for (j in seq_len(k)) {
      den <- switch(mode, row = rt[i], grand = g, ct[j])
      v[[sprintf("frac.%d.%d", i - 1, j - 1)]] <- S * m[i, j] / den
    }
    if (mode == "row") v[[sprintf("rowtot.%d", i - 1)]] <- rt[i]
  }
  if (mode != "row") for (j in seq_len(k)) v[[sprintf("tot.%d", j - 1)]] <- ct[j]
  if (mode == "grand") v$grand <- g
  if (mode == "column" && isTRUE(p$ci %||% TRUE)) {
    # Wilson score interval without continuity correction (documented), bounds in [0, 1].
    z <- qnorm(0.5 + conf / 2)
    for (i in seq_len(used)) for (j in seq_len(k)) {
      n <- ct[j]; pr <- m[i, j] / n
      centre <- (pr + z^2 / (2 * n)) / (1 + z^2 / n)
      half <- z / (1 + z^2 / n) * sqrt(pr * (1 - pr) / n + z^2 / (4 * n^2))
      v[[sprintf("ci_lo.%d.%d", i - 1, j - 1)]] <- S * max(0, centre - half)
      v[[sprintf("ci_hi.%d.%d", i - 1, j - 1)]] <- S * min(1, centre + half)
    }
  }
  v
}

ref_row_stats <- function(case) {
  p <- case$params; conf <- conf_of(p)
  cells <- case$table$cells
  v <- list(); i <- 0
  for (r in seq_along(cells)) {
    x <- unlist(lapply(cells[[r]], col_values)); x <- x[!is.na(x)]
    if (!length(x)) next
    sh <- x[1]; xs <- x - sh; n <- length(x)
    m <- mean(xs) + sh
    v[[sprintf("mean.%d", i)]] <- m; v[[sprintf("n.%d", i)]] <- n; v[[sprintf("sum.%d", i)]] <- sum(xs) + n * sh
    if (n >= 2) {
      s <- sd(xs); sem <- s / sqrt(n); tq <- qt(0.5 + conf / 2, n - 1)
      v[[sprintf("sd.%d", i)]] <- s; v[[sprintf("sem.%d", i)]] <- sem
      v[[sprintf("ci_lo.%d", i)]] <- m - tq * sem; v[[sprintf("ci_hi.%d", i)]] <- m + tq * sem
    } else {
      for (key in c("sd", "sem", "ci_lo", "ci_hi")) v[[sprintf("%s.%d", key, i)]] <- NaN
    }
    i <- i + 1
  }
  v
}

# Grubbs' test (documented): G, critical G and the index of the most extreme value.
grubbs_doc <- function(x, alpha) {
  n <- length(x); if (n < 3) return(NULL)
  sh <- x[1]; xs <- x - sh; m <- mean(xs); s <- sd(xs)
  if (!(s > 0)) return(NULL)
  dev <- abs(xs - m); k <- which.max(dev); g <- dev[k] / s
  tq <- qt(1 - alpha / (2 * n), n - 2)
  crit <- (n - 1) / sqrt(n) * sqrt(tq^2 / (n - 2 + tq^2))
  list(index = k, g = g, crit = crit, out = g > crit)
}

ref_outliers <- function(case) {
  p <- case$params; method <- p$method %||% "rout"; alpha <- as.numeric(p$alpha %||% 0.05)
  q <- as.numeric(p$q %||% 1) / 100
  cols <- lapply(case$table$columns, function(cl) { x <- col_values(cl); x[!is.na(x)] })
  v <- list()
  for (j in seq_along(cols)) {
    x <- cols[[j]]; n <- length(x); key <- function(s) sprintf("%s.%d", s, j - 1)
    v[[key("n")]] <- n; out <- integer(0)
    if (method == "grubbs") {
      gr <- grubbs_doc(x, alpha)
      if (!is.null(gr)) { v[[key("g")]] <- gr$g; v[[key("gcrit")]] <- gr$crit; if (gr$out) out <- gr$index }
    } else if (method == "iterative") {
      left <- seq_len(n)
      repeat {
        gr <- grubbs_doc(x[left], alpha)
        if (is.null(gr) || !gr$out) break
        out <- c(out, left[gr$index]); left <- left[-gr$index]
      }
    } else if (n >= 3) {
      # ROUT (documented): Cauchy M-estimate of the center started at the median, then the
      # Benjamini-Hochberg decision on the t of the residuals (n - 1 df).
      sh <- x[1]; xs <- x - sh
      loc <- median(xs); kk <- ceiling(0.6827 * n)
      for (it in 1:100) {
        c <- max(2.385 * sort(abs(xs - loc))[kk], 1e-12)
        w <- 1 / (1 + ((xs - loc) / c)^2); nxt <- sum(w * xs) / sum(w)
        done <- abs(nxt - loc) < 1e-12 * (abs(loc) + c)
        loc <- nxt; if (done) break
      }
      res <- abs(xs - loc); rsdr <- sort(res)[kk] * n / (n - 1)
      v[[key("center")]] <- loc + sh
      # Documented: a robust SD at the level of rounding (at least 68 % of equal values) is
      # zero, and no value is then declared an outlier.
      if (rsdr > 64 * .Machine$double.eps * max(abs(x))) {
        v[[key("rsdr")]] <- rsdr
        pv <- 2 * pt(res / rsdr, n - 1, lower.tail = FALSE)
        v[[key("pmin")]] <- min(pv)
        ord <- order(-res); last <- 0
        for (r in seq_len(n)) if (pv[ord[r]] < q * r / n) last <- r
        if (last > 0) out <- ord[seq_len(last)]
      }
    }
    v[[key("found")]] <- length(out); v[[key("outsum")]] <- sum(x[out])
  }
  v
}

# Number of discoveries of the two-stage procedure of Benjamini, Krieger and Yekutieli.
bky_count_doc <- function(ps, q) {
  m <- length(ps); q1 <- q / (1 + q)
  up <- function(thr) { ok <- which(ps <= thr * seq_len(m)); if (length(ok)) max(ok) else 0 }
  r1 <- up(q1 / m)
  if (r1 == 0 || r1 == m) return(r1)
  up(q1 / (m - r1))
}

ref_pstack <- function(case) {
  p <- case$params; method <- p$approach %||% "fdr_bky"; Q <- as.numeric(p$q %||% 5) / 100
  pv <- col_values(case$table$columns[[1]]); pv <- pv[!is.na(pv)]
  m <- length(pv); o <- order(pv); ps <- pv[o]
  adj <- switch(method,
    fdr_bh = p.adjust(ps, "BH"), fdr_by = p.adjust(ps, "BY"), bonferroni = p.adjust(ps, "bonferroni"),
    holm = p.adjust(ps, "holm"), hochberg = p.adjust(ps, "hochberg"),
    sidak = 1 - (1 - ps)^m,
    holm_sidak = cummax(1 - (1 - ps)^(m - seq_len(m) + 1)),
    fdr_bky = {
      # q value: the smallest level at which the hypothesis is a discovery (bisection, as
      # documented).
      qs <- rep(1, m); lower <- 0; maxc <- bky_count_doc(ps, 1)
      for (k in seq_len(m)) {
        if (maxc < k) break
        lo <- lower; hi <- 1
        for (it in 1:60) { mid <- (lo + hi) / 2; if (bky_count_doc(ps, mid) >= k) hi <- mid else lo <- mid }
        qs[k] <- min(hi, 1); lower <- lo
      }
      qs
    })
  v <- list()
  for (k in seq_len(m)) v[[sprintf("adj.%d", k)]] <- adj[k]
  v$discoveries <- if (method == "fdr_bky") bky_count_doc(ps, Q) else sum(adj <= Q)
  v
}

ref_compare_expected <- function(case) {
  p <- case$params
  obs <- col_values(case$table$columns[[1]]); obs <- obs[!is.na(obs)]
  e <- as.numeric(trimws(strsplit(p$expected %||% "", ",")[[1]]))
  if (!length(e)) e <- rep(1, length(obs))
  N <- sum(obs); E <- e / sum(e) * N
  v <- list()
  test <- p$test %||% "auto"
  if (length(obs) == 2 && test != "chi") {
    v$p_binom <- binom.test(obs[1], N, E[1] / N)$p.value
  } else {
    chi <- sum((obs - E)^2 / E); df <- length(obs) - 1
    v$chi2 <- chi; v$df <- df; v$p <- pchisq(chi, df, lower.tail = FALSE)
  }
  for (i in seq_along(obs)) { v[[sprintf("exp.%d", i - 1)]] <- E[i]; v[[sprintf("diff.%d", i - 1)]] <- obs[i] - E[i] }
  v
}

# Rounding half away from zero (as Rust's f64::round; R's round goes to the even neighbour).
round_away <- function(x) sign(x) * floor(abs(x) + 0.5)

ref_frequency <- function(case) {
  p <- case$params
  cols <- lapply(case$table$columns, function(cl) { x <- col_values(cl); x[!is.na(x)] })
  all <- unlist(cols); k <- length(cols)
  output <- p$output %||% "counts"; cum <- isTRUE(p$cumulative)
  tr <- function(cnt) {
    v <- if (cum) cumsum(cnt) else cnt
    switch(output, fractions = v / sum(cnt), percent = 100 * v / sum(cnt), v)
  }
  v <- list()
  mode <- p$bins %||% "auto"
  if (mode == "none") {
    xs <- sort(unique(all))
    vals <- lapply(cols, function(cl) tr(vapply(xs, function(x) sum(cl == x), 0)))
    centers <- xs
  } else {
    if (mode == "width") w <- as.numeric(p$width) else {
      # Documented: Freedman-Diaconis with type 6 quartiles, Sturges when the IQR is zero,
      # rounded to 1, 2, 2.5, 5 or 10 times a power of ten.
      n <- length(all); w <- 1
      if (n >= 2) {
        iqr <- unname(diff(quantile(all, c(0.25, 0.75), type = 6)))
        w0 <- if (iqr > 0) 2 * iqr / n^(1 / 3) else diff(range(all)) / (log2(n) + 1)
        if (w0 > 0) {
          e <- floor(log10(w0)); f <- w0 / 10^e
          w <- (if (f < 1.5) 1 else if (f < 2.25) 2 else if (f < 3.5) 2.5 else if (f < 7.5) 5 else 10) * 10^e
        }
      }
    }
    first <- suppressWarnings(as.numeric(p$first %||% ""))
    if (is.na(first)) first <- round_away(min(all) / w) * w
    start <- first - w / 2
    # A position within 1e-9 of a limit is on that limit (documented).
    pos <- function(z) { f <- (z - start) / w; r <- round_away(f); ifelse(abs(f - r) <= 1e-9 * pmax(abs(r), 1), r, f) }
    nb <- floor(pos(max(all))) + 1
    centers <- start + (seq_len(nb) - 1) * w + w / 2
    count <- function(cl) {
      f <- pos(cl); f <- f[f >= 0]; idx <- pmin(floor(f), nb - 1) + 1
      tabulate(idx, nbins = nb)
    }
    vals <- lapply(cols, function(cl) tr(count(cl)))
  }
  for (kk in seq_along(centers)) {
    v[[sprintf("center.%d", kk - 1)]] <- centers[kk]
    for (j in seq_len(k)) v[[sprintf("val.%d.%d", kk - 1, j - 1)]] <- vals[[j]][kk]
  }
  v$classes <- length(centers)
  v
}

ref_auc <- function(case) {
  p <- case$params
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  v <- list()
  for (dd in seq_len(k)) {
    xx <- c(); yy <- c(); rows <- ys[[dd]]
    for (i in seq_along(x)) {
      if (is.na(x[i]) || i > length(rows)) next
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (length(vv)) { xx <- c(xx, x[i]); yy <- c(yy, mean(vv)) }
    }
    o <- order(xx, method = "radix"); xx <- xx[o]; yy <- yy[o]
    key <- function(s) sprintf("%s.%d", s, dd - 1)
    n0 <- max(1, min(as.integer(p$n %||% 3), length(yy)))
    base <- switch(p$baseline %||% "value", first = mean(yy[seq_len(n0)]),
                   last = mean(yy[(length(yy) - n0 + 1):length(yy)]), as.numeric(p$value %||% 0))
    v[[key("baseline")]] <- base
    n <- length(xx)
    if (n < 2) { for (s in c("total", "positive", "negative", "peaks")) v[[key(s)]] <- NaN; next }
    # Documented: trapezoids of y - b, split where the curve crosses b; a peak is a run of
    # segments on the same side, from its first to its last observed point.
    pos <- 0; neg <- 0; peaks <- list(); cur <- NULL
    flush <- function(s, e, below, area) {
      h <- if (below) base - yy[s:e] else yy[s:e] - base
      list(height = max(0, h), area = area, below = below, npts = e - s + 1)
    }
    for (i in seq_len(n - 1)) {
      a <- yy[i] - base; b <- yy[i + 1] - base; dx <- xx[i + 1] - xx[i]
      segs <- if (a * b < 0) { t <- a / (a - b); list(c(0.5 * a * t * dx, a < 0), c(0.5 * b * (1 - t) * dx, b < 0)) }
              else list(c(0.5 * (a + b) * dx, (a + b) < 0))
      for (kk in seq_along(segs)) {
        ar <- segs[[kk]][1]; bl <- segs[[kk]][2] == 1
        if (bl) neg <- neg - ar else pos <- pos + ar
        if (!is.null(cur) && cur$below == bl) cur$area <- cur$area + abs(ar)
        else {
          if (!is.null(cur)) peaks[[length(peaks) + 1]] <- flush(cur$start, i, cur$below, cur$area)
          cur <- list(start = if (!is.null(cur) && kk == 2) i + 1 else i, below = bl, area = abs(ar))
        }
      }
    }
    if (!is.null(cur)) peaks[[length(peaks) + 1]] <- flush(cur$start, n, cur$below, cur$area)
    below_ok <- isTRUE(p$below); mp <- max(1, as.integer(p$min_points %||% 1))
    peaks <- Filter(function(q) q$npts >= mp, peaks)
    hs <- vapply(Filter(function(q) below_ok || !q$below, peaks), function(q) q$height, 0)
    hmax <- if (length(hs)) max(hs) else 0
    frac <- as.numeric(p$min_height %||% 10) / 100
    kept <- Filter(function(q) q$height > 0 && q$height >= frac * hmax && (below_ok || !q$below), peaks)
    v[[key("total")]] <- pos - neg; v[[key("positive")]] <- pos; v[[key("negative")]] <- neg
    v[[key("peaks")]] <- length(kept)
    v[[key("peak_area")]] <- sum(vapply(kept, function(q) q$area, 0))
  }
  v
}

# ------------------------------------------------------------------------------- multiple linear regression

# Columns of the documented model terms: for each term, the products of the columns of its
# factors in the order written (a continuous variable: its values to the power given,
# multiplied out; a categorical one: an indicator per level present after the first).
term_columns <- function(df, terms) {
  var_cols <- function(name, power) {
    x <- df[[name]]
    if (is.factor(x)) {
      lv <- levels(droplevels(x))
      out <- lapply(lv[-1], function(l) as.numeric(x == l)); names(out) <- paste0(name, "[", lv[-1], "]")
      out
    } else {
      v <- as.numeric(x); r <- v
      if (power > 1) for (i in 2:power) r <- r * v
      out <- list(r); names(out) <- if (power > 1) paste0(name, "^", power) else name
      out
    }
  }
  cols <- list(); labs <- character(0)
  for (tm in terms) {
    acc <- list(rep(1, nrow(df))); an <- ""
    for (f in tm) {
      vc <- var_cols(as.character(f[1]), as.numeric(f[2]))
      nxt <- list(); nn <- character(0)
      for (a in seq_along(acc)) for (c in seq_along(vc)) {
        nxt[[length(nxt) + 1]] <- acc[[a]] * vc[[c]]
        nn <- c(nn, if (nzchar(an[a])) paste0(an[a], ":", names(vc)[c]) else names(vc)[c])
      }
      acc <- nxt; an <- nn
    }
    cols <- c(cols, acc); labs <- c(labs, an)
  }
  names(cols) <- labs
  cols
}

# Documented: a column that is a linear combination of the preceding ones (residual norm
# below 1e-9 of its norm) is removed before the fit.
kept_columns <- function(X) {
  keep <- integer(0)
  for (j in seq_len(ncol(X))) {
    v <- X[, j]; n0 <- sqrt(sum(v^2))
    if (!(n0 > 0)) next
    r <- if (length(keep)) qr.resid(qr(X[, keep, drop = FALSE], tol = 0), v) else v
    if (sqrt(sum(r^2)) > 1e-9 * n0) keep <- c(keep, j)
  }
  keep
}

# Least squares on the columns kept: centered (with an intercept, the same model) and scaled,
# solved by QR; estimates and (X'X)^-1 moved back to the original columns.
ls_doc <- function(X, y, intercept) {
  n <- nrow(X); k <- ncol(X)
  keep <- kept_columns(X); r <- length(keep)
  Xk <- X[, keep, drop = FALSE]
  shift <- function(u) u[1] + mean(u - u[1])
  if (intercept) {
    m <- c(0, if (r > 1) apply(Xk[, -1, drop = FALSE], 2, shift) else numeric(0))
    sy <- shift(y)
  } else { m <- rep(0, r); sy <- 0 }
  Zc <- sweep(Xk, 2, m); if (intercept) Zc[, 1] <- 1
  yc <- y - sy
  s <- sqrt(colSums(Zc^2))
  Zs <- sweep(Zc, 2, s, "/")
  q <- qr(Zs, tol = 0)
  bs <- qr.coef(q, yc); e <- qr.resid(q, yc)
  Rinv <- backsolve(qr.R(q), diag(r))
  Vs <- matrix(0, r, r); Vs[q$pivot, q$pivot] <- Rinv %*% t(Rinv)
  b1 <- bs / s; V1 <- Vs / outer(s, s)
  Tm <- diag(r); if (intercept && r > 1) Tm[1, -1] <- -m[-1]
  b <- as.vector(Tm %*% b1); if (intercept) b[1] <- b[1] + sy
  V <- Tm %*% V1 %*% t(Tm)
  coef <- rep(NA_real_, k); coef[keep] <- b
  xtx <- matrix(NA_real_, k, k); xtx[keep, keep] <- V
  list(coef = coef, xtx = xtx, rss = sum(e^2), rank = r, keep = keep, yc = yc, e = e)
}

# VIF (documented): 1 / (1 - R²) = SS / RSS of the regression of column j on the other columns
# kept and a constant, all centered; a column without variance has none.
vif_doc <- function(Xk, j, intercept_col) {
  ctr <- function(u) u - (u[1] + mean(u - u[1]))
  tc <- ctr(Xk[, j]); tss <- sum(tc^2)
  if (!(tss > 0)) return(NaN)
  oth <- setdiff(seq_len(ncol(Xk)), c(j, intercept_col))
  Z <- cbind(rep(1, nrow(Xk)), if (length(oth)) apply(Xk[, oth, drop = FALSE], 2, ctr) else NULL)
  Z <- Z[, kept_columns(Z), drop = FALSE]
  rss <- sum(qr.resid(qr(Z, tol = 0), tc)^2)
  # Combination of the others and a constant up to the collinearity tolerance: infinite.
  if (rss <= 1e-18 * tss) Inf else tss / rss
}

mlin_rows <- function(case) {
  p <- case$params; vars <- case$table$vars
  terms <- p[["__terms"]]
  used <- unique(unlist(lapply(terms, function(tm) vapply(tm, function(f) as.character(f[1]), ""))))
  names_all <- vapply(vars, function(v) v$name, "")
  yv <- vars[[as.integer(p$y %||% 0) + 1]]
  df <- data.frame(y = mv_var(yv))
  for (nm in used) df[[nm]] <- mv_var(vars[[match(nm, names_all)]])
  df[stats::complete.cases(df), , drop = FALSE]
}

ref_multiple_linear <- function(case) {
  p <- case$params; conf <- conf_of(p); intercept <- isTRUE(p$intercept %||% TRUE)
  df <- mlin_rows(case)
  terms <- p[["__terms"]]
  design <- function(tms) {
    cols <- term_columns(df, tms)
    X <- do.call(cbind, cols)
    if (intercept) X <- cbind(Intercept = 1, X)
    X
  }
  X <- design(terms); y <- df$y; n <- nrow(X); k <- ncol(X)
  if (n < k + 1) stop("not enough complete rows for this model")
  removed <- p[["__removed"]]
  simpler <- if (!is.null(removed)) {
    key <- function(tm) paste(vapply(tm, function(f) paste0(f[1], "^", f[2]), ""), collapse = "*")
    Filter(function(tm) key(tm) != key(removed), terms)
  } else NULL
  v <- list()
  if (identical(p$method, "poisson")) return(ref_mlin_poisson(X, y, design, simpler, intercept, conf))
  if (identical(p$method, "negbin")) return(ref_mlin_negbin(X, y, design, simpler, intercept, conf))
  f <- ls_doc(X, y, intercept)
  dfr <- n - f$rank; s2 <- f$rss / dfr; tq <- qt(0.5 + conf / 2, dfr)
  for (j in seq_len(k)) {
    b <- f$coef[j]; se <- sqrt(max(0, s2 * f$xtx[j, j]))
    if (is.na(b)) se <- NA
    v[[paste0("b.", j)]] <- b; v[[paste0("se.", j)]] <- se
    v[[paste0("ci_lo.", j)]] <- b - tq * se; v[[paste0("ci_hi.", j)]] <- b + tq * se
    v[[paste0("t.", j)]] <- abs(b / se); v[[paste0("p.", j)]] <- 2 * pt(-abs(b / se), dfr)
    v[[paste0("vif.", j)]] <- if (is.na(b) || (intercept && j == 1)) NaN else {
      Xk <- X[, f$keep, drop = FALSE]
      vif_doc(Xk, match(j, f$keep), if (intercept) 1 else integer(0))
    }
  }
  # R² from the regression sum of squares, computed from the fitted values (documented
  # formula, the form that keeps a small R² precise).
  ssr <- function(g) {
    fc <- g$yc - g$e
    if (g$rank - (if (intercept) 1 else 0) == 0) 0
    else if (intercept) sum((fc - mean(g$yc))^2) else sum((fc + 0)^2)
  }
  sst_of <- function(g) if (intercept) sum((g$yc - mean(g$yc))^2) else sum(y^2)
  sst <- sst_of(f); kp <- f$rank - if (intercept) 1 else 0
  r2 <- ssr(f) / sst
  fv <- if (kp > 0) (ssr(f) / kp) / s2 else NaN
  K <- f$rank + 1
  aicc <- function(rss, K) n * log(rss / n) + 2 * K + 2 * K * (K + 1) / (n - K - 1)
  v$df <- dfr; v$multiple_r <- sqrt(max(r2, 0)); v$r2 <- r2
  v$adj_r2 <- 1 - (f$rss / sst) * (n - if (intercept) 1 else 0) / dfr
  v$ss <- f$rss; v$syx <- sqrt(s2); v$rmse <- sqrt(f$rss / n); v$aicc <- aicc(f$rss, K)
  v$f <- fv; v$dfn <- kp; v$dfd <- dfr; v$p_f <- if (kp > 0) pf(fv, kp, dfr, lower.tail = FALSE) else NaN; v$n <- n
  if (!is.null(simpler)) {
    Xs <- design(simpler)
    g <- ls_doc(Xs, y, intercept)
    dfs <- n - g$rank; dfn <- dfs - dfr
    # SS_simpler - SS_full as the squared distance of the fitted values (here of the residuals).
    fc <- if (dfn > 0) (sum((g$e - f$e)^2) / dfn) / (f$rss / dfr) else NaN
    v$cmp_f <- fc; v$cmp_dfn <- dfn; v$cmp_dfd <- dfr
    v$cmp_p <- if (dfn > 0) pf(fc, dfn, dfr, lower.tail = FALSE) else NaN
    v$cmp_r2_simple <- ssr(g) / sst_of(g)
    v$cmp_r2_full <- r2
    a_s <- aicc(g$rss, g$rank + 1); a_f <- v$aicc
    v$cmp_aicc_simple <- a_s; v$cmp_aicc_full <- a_f; v$cmp_prob <- 100 / (1 + exp(0.5 * (a_f - a_s)))
  }
  v
}

# Poisson regression by maximum likelihood (documented IRLS), on the columns centered (with an
# intercept) and scaled, moved back afterwards; covariance (X'WX)^-1 at the estimates by QR.
# Whether the maximum likelihood estimates of a Poisson (or negative binomial) regression of
# the counts y on Z are infinite: fitted counts go to 0, and without their rows the design
# loses its rank (the coefficients can move without changing the other fitted counts). A tiny
# fitted count alone is not enough: finite estimates can predict one. Weighted least squares
# with halved steps: glm.fit, which does not shorten its steps, can diverge.
no_finite_estimate <- function(Z, y, b) {
  minus_ll <- function(b) { eta <- pmin(as.vector(Z %*% b), 700); sum(exp(eta) - y * eta) }
  value <- minus_ll(b)
  for (i in 1:60) {
    eta <- as.vector(Z %*% b); mu <- pmax(exp(pmin(eta, 700)), 1e-300)
    step <- lm.fit(Z * sqrt(mu), (y - mu) / sqrt(mu), tol = 1e-14)$coefficients
    if (any(!is.finite(step))) break
    for (h in 1:40) {
      new <- minus_ll(b + step)
      if (is.finite(new) && new <= value + 1e-12 * (abs(value) + 1)) break
      step <- step / 2
    }
    b <- b + step; value <- minus_ll(b)
    if (max(abs(step) / (abs(b) + 1)) < 1e-9) break
  }
  kept <- exp(as.vector(Z %*% b)) >= 1e-10
  any(!kept) && (sum(kept) < ncol(Z) || qr(Z[kept, , drop = FALSE], tol = 1e-9)$rank < ncol(Z))
}

poisson_doc <- function(X, y, intercept) {
  n <- nrow(X); k <- ncol(X)
  shift <- function(u) u[1] + mean(u - u[1])
  m <- rep(0, k); s <- rep(1, k)
  for (j in seq_len(k)) {
    if (intercept && j == 1) next
    if (intercept) m[j] <- shift(X[, j])
    rms <- sqrt(mean((X[, j] - m[j])^2)); if (rms > 0) s[j] <- rms
  }
  Z <- sweep(sweep(X, 2, m), 2, s, "/"); if (intercept) Z[, 1] <- 1
  if (qr(Z, tol = 1e-10)$rank < k) stop("design matrix is singular (collinear predictors?)")
  fit <- tryCatch(suppressWarnings(glm.fit(Z, y, family = poisson(), control = glm.control(epsilon = 1e-10, maxit = 100))),
                  error = function(e) NULL)
  if (is.null(fit) || any(is.na(fit$coefficients))) stop("the model cannot be fitted")
  start <- c(if (intercept) log(max(mean(y), 1e-10)), rep(0, k - intercept))
  warn <- !fit$converged || no_finite_estimate(Z, y, start)
  gam <- fit$coefficients
  small <- seq_along(gam) > (if (intercept) 1 else 0) & abs(gam) < 1e-10
  if (any(small)) gam[small] <- 0
  mu <- as.vector(exp(Z %*% gam))
  Vz <- chol2inv(qr.R(qr(Z * sqrt(mu), tol = 0)))
  Tm <- diag(1 / s, k); if (intercept && k > 1) Tm[1, -1] <- -m[-1] / s[-1]
  b <- as.vector(Tm %*% gam); V <- Tm %*% Vz %*% t(Tm)
  ll <- sum(y * log(pmax(mu, 1e-300)) - mu - lgamma(y + 1))
  dev <- 2 * sum(ifelse(y > 0, y * log(y / mu) - (y - mu), mu))
  list(b = b, V = V, ll = ll, dev = dev, mu = mu, warn = warn, k = k)
}

ref_mlin_poisson <- function(X, y, design, simpler, intercept, conf) {
  n <- nrow(X); z <- qnorm(0.5 + conf / 2)
  f <- poisson_doc(X, y, intercept)
  v <- list(warning = as.numeric(f$warn))
  if (f$warn) return(v)
  k <- f$k
  for (j in seq_len(k)) {
    b <- f$b[j]; se <- sqrt(f$V[j, j]); lo <- b - z * se; hi <- b + z * se
    v[[paste0("b.", j)]] <- b; v[[paste0("se.", j)]] <- se
    v[[paste0("ci_lo.", j)]] <- lo; v[[paste0("ci_hi.", j)]] <- hi
    v[[paste0("t.", j)]] <- abs(b / se); v[[paste0("p.", j)]] <- 2 * pnorm(-abs(b / se))
    if (!(intercept && j == 1)) {
      v[[paste0("rr.", j)]] <- exp(b); v[[paste0("rr_ci_lo.", j)]] <- exp(lo); v[[paste0("rr_ci_hi.", j)]] <- exp(hi)
    }
  }
  ll0 <- if (intercept) { yb <- mean(y); sum(y * log(pmax(yb, 1e-300)) - yb - lgamma(y + 1)) } else sum(-1 - lgamma(y + 1))
  dfl <- if (intercept) k - 1 else k
  aicc <- function(ll, k) -2 * ll + 2 * k + 2 * k * (k + 1) / (n - k - 1)
  v$deviance <- f$dev; v$loglik <- f$ll; v$aicc <- aicc(f$ll, k)
  v$lr_chi2 <- 2 * (f$ll - ll0); v$lr_p <- if (dfl > 0) pchisq(v$lr_chi2, dfl, lower.tail = FALSE) else NaN
  if (!is.null(simpler)) {
    Xs <- design(simpler)
    g <- poisson_doc(Xs, y, intercept)
    chi <- g$dev - f$dev; dfc <- k - ncol(Xs)
    v$cmp_chi2 <- chi; v$cmp_df <- dfc; v$cmp_p <- pchisq(max(chi, 0), dfc, lower.tail = FALSE)
    a_s <- aicc(g$ll, ncol(Xs)); a_f <- v$aicc
    v$cmp_aicc_simple <- a_s; v$cmp_aicc_full <- a_f; v$cmp_prob <- 100 / (1 + exp(0.5 * (a_f - a_s)))
  }
  v
}

nb_ll_ref <- function(y, mu, th) {
  mu <- pmax(mu, 1e-300)
  sum(lgamma(y + th) - lgamma(th) - lgamma(y + 1) +
      ifelse(y > 0, y * log(mu / (mu + th)), 0) - th * log1p(mu / th))
}

# Score and observed information of theta for counts y of means mu. The differences of digamma
# and trigamma functions are sums over 0..y-1: exact, also for a large theta.
nb_theta_score <- function(y, mu, th) {
  d1 <- vapply(y, function(v) sum(1 / (th + seq_len(v) - 1)), 0)
  d2 <- vapply(y, function(v) sum(1 / (th + seq_len(v) - 1)^2), 0)
  c(sum(d1 - log1p(mu / th) + (mu - y) / (mu + th)),
    sum(d2 - 1 / th + 2 / (mu + th) - (y + th) / (mu + th)^2))
}

# Maximum likelihood theta at fixed means mu, Inf when the likelihood still increases at 1e6.
nb_theta <- function(y, mu, th = length(y) / sum((y / mu - 1)^2)) {
  if (nb_theta_score(y, mu, 1e6)[1] > 0) return(Inf)
  for (i in 1:200) {
    u <- nb_theta_score(y, mu, th)
    step <- max(if (u[2] > 0) u[1] / u[2] else sign(u[1]) * th / 2, -th / 2)
    th <- th + step
    if (abs(step) < 1e-13 * th || th > 1e6) break
  }
  if (th > 1e6) Inf else th
}

# Negative binomial regression: the maximum of the likelihood over (coefficients, ln theta) by
# nlminb from the estimates of MASS::glm.nb, then Newton steps to full precision. glm.nb alone
# is not enough: theta.ml stops at a change of 1e-4 and takes the standard error of theta one
# iteration earlier; glm.nb gives up on its alternation limit for a likelihood flat in theta;
# and glm.fit, which does not shorten its steps, can oscillate between two points that are not
# the maximum (gradient not zero, lower likelihood).
negbin_doc <- function(X, y, intercept) {
  n <- nrow(X); k <- ncol(X)
  shift <- function(u) u[1] + mean(u - u[1])
  m <- rep(0, k); s <- rep(1, k)
  for (j in seq_len(k)) {
    if (intercept && j == 1) next
    if (intercept) m[j] <- shift(X[, j])
    rms <- sqrt(mean((X[, j] - m[j])^2)); if (rms > 0) s[j] <- rms
  }
  Z <- sweep(sweep(X, 2, m), 2, s, "/"); if (intercept) Z[, 1] <- 1
  if (qr(Z, tol = 1e-10)$rank < k) stop("design matrix is singular (collinear predictors?)")
  none <- list(warn = TRUE, k = k)
  # The estimates are finite for the same designs and zero counts as in Poisson regression.
  pois <- tryCatch(suppressWarnings(glm.fit(Z, y, family = poisson(), control = glm.control(epsilon = 1e-14, maxit = 200))),
                   error = function(e) NULL)
  if (is.null(pois) || any(is.na(pois$coefficients))) return(none)
  if (no_finite_estimate(Z, y, c(if (intercept) log(max(mean(y), 1e-10)), rep(0, k - intercept)))) return(none)
  # No more variable than a Poisson distribution: the likelihood increases up to theta = Inf.
  th <- nb_theta(y, pois$fitted.values)
  if (!is.finite(th)) return(none)
  v <- c(pois$coefficients, log(th))
  fit <- tryCatch(suppressWarnings(MASS::glm.nb(y ~ Z - 1, control = glm.control(epsilon = 1e-12, maxit = 100))),
                  error = function(e) NULL)
  if (!is.null(fit) && is.finite(fit$theta) && fit$theta > 0 && fit$theta < 1e6) v <- c(fit$coefficients, log(fit$theta))
  means <- function(v) as.vector(exp(pmin(Z %*% v[seq_len(k)], 700)))
  minus_ll <- function(v) -nb_ll_ref(y, means(v), exp(v[k + 1]))
  gradient <- function(v) {
    mu <- means(v); th <- exp(v[k + 1])
    -c(crossprod(Z, th * (y - mu) / (th + mu)), th * nb_theta_score(y, mu, th)[1])
  }
  hessian <- function(v) {
    mu <- means(v); th <- exp(v[k + 1]); u <- nb_theta_score(y, mu, th)
    cross <- -crossprod(Z, th * (y - mu) * mu / (th + mu)^2)
    rbind(cbind(crossprod(Z, Z * (th * mu * (y + th) / (th + mu)^2)), cross), c(cross, th^2 * u[2] - th * u[1]))
  }
  o <- nlminb(v, minus_ll, gradient, hessian, upper = c(rep(Inf, k), log(1e6)),
              control = list(eval.max = 2000, iter.max = 2000, rel.tol = 1e-14))
  v <- as.vector(o$par); settled <- FALSE
  for (i in 1:30) {
    step <- tryCatch(as.vector(solve(hessian(v), -gradient(v), tol = 0)), error = function(e) NULL)
    if (is.null(step) || any(!is.finite(step))) return(none)
    v <- v + step
    if (max(abs(step) / (abs(v) + 1)) < 1e-10) { settled <- TRUE; break }
  }
  # Far from the Poisson limit, rounding noise only lets a flat likelihood settle to 1e-7.
  if (!settled && max(abs(step) / (abs(v) + 1)) > 1e-7) return(none)
  gam <- v[seq_len(k)]; th <- exp(v[k + 1]); mu <- means(v)
  if (th > 1e6) return(none)
  w <- th * mu / (th + mu)
  Vz <- chol2inv(qr.R(qr(Z * sqrt(w), tol = 0)))
  Tm <- diag(1 / s, k); if (intercept && k > 1) Tm[1, -1] <- -m[-1] / s[-1]
  b <- as.vector(Tm %*% gam); V <- Tm %*% Vz %*% t(Tm)
  ll <- nb_ll_ref(y, mu, th)
  dev <- 2 * sum(ifelse(y > 0, y * log(y / mu), 0) - (y + th) * log1p((y - mu) / (mu + th)))
  list(b = b, V = V, th = th, se_th = 1 / sqrt(nb_theta_score(y, mu, th)[2]), ll = ll, dev = dev,
       mu = mu, warn = FALSE, k = k)
}

ref_mlin_negbin <- function(X, y, design, simpler, intercept, conf) {
  n <- nrow(X); z <- qnorm(0.5 + conf / 2)
  if (any(y < 0 | y != round(y))) stop("counts are needed")
  f <- negbin_doc(X, y, intercept)
  v <- list(warning = as.numeric(f$warn))
  if (f$warn) return(v)
  k <- f$k
  for (j in seq_len(k)) {
    b <- f$b[j]; se <- sqrt(f$V[j, j]); lo <- b - z * se; hi <- b + z * se
    v[[paste0("b.", j)]] <- b; v[[paste0("se.", j)]] <- se
    v[[paste0("ci_lo.", j)]] <- lo; v[[paste0("ci_hi.", j)]] <- hi
    v[[paste0("t.", j)]] <- abs(b / se); v[[paste0("p.", j)]] <- 2 * pnorm(-abs(b / se))
    if (!(intercept && j == 1)) {
      v[[paste0("rr.", j)]] <- exp(b); v[[paste0("rr_ci_lo.", j)]] <- exp(lo); v[[paste0("rr_ci_hi.", j)]] <- exp(hi)
    }
  }
  aicc_nb <- function(ll, kk) { kp <- kk + 1; if (n > kp + 1) -2 * ll + 2 * kp + 2 * kp * (kp + 1) / (n - kp - 1) else NaN }
  v$theta <- f$th; v$se_theta <- f$se_th; v$alpha <- 1 / f$th
  v$deviance <- f$dev; v$loglik <- f$ll; v$aicc <- aicc_nb(f$ll, k)
  mu0 <- if (intercept) rep(mean(y), n) else rep(1, n)
  th0 <- nb_theta(y, mu0)
  ll0 <- if (is.finite(th0)) nb_ll_ref(y, mu0, th0) else sum(y * log(pmax(mu0, 1e-300)) - mu0 - lgamma(y + 1))
  dfl <- if (intercept) k - 1 else k
  v$lr_chi2 <- max(2 * (f$ll - ll0), 0)
  v$lr_p <- if (dfl > 0) pchisq(v$lr_chi2, dfl, lower.tail = FALSE) else NaN
  fp <- poisson_doc(X, y, intercept)
  v$lr_pois_chi2 <- max(2 * (f$ll - fp$ll), 0)
  v$lr_pois_p <- if (v$lr_pois_chi2 > 0) 0.5 * pchisq(v$lr_pois_chi2, 1, lower.tail = FALSE) else 1
  if (!is.null(simpler)) {
    Xs <- design(simpler)
    g <- negbin_doc(Xs, y, intercept)
    if (!g$warn) {
      chi <- 2 * (f$ll - g$ll); dfc <- k - ncol(Xs)
      v$cmp_chi2 <- chi; v$cmp_df <- dfc; v$cmp_p <- pchisq(max(chi, 0), dfc, lower.tail = FALSE)
      a_s <- aicc_nb(g$ll, ncol(Xs)); a_f <- v$aicc
      v$cmp_aicc_simple <- a_s; v$cmp_aicc_full <- a_f; v$cmp_prob <- 100 / (1 + exp(0.5 * (a_f - a_s)))
    }
  }
  v
}

# ------------------------------------------------------------------------------- three-way ANOVA

# Multiple comparisons of contrasts already estimated (difference, SE, df of each), among k
# means, adjusted as documented (Dunnett is replaced by Šídák for model contrasts).
mc_contrasts <- function(diff, se, dfc, k, test, conf) {
  m <- length(diff); level <- 1 - conf
  t <- diff / se; p_raw <- 2 * pt(-abs(t), dfc)
  p_adj <- rep(NaN, m); lo <- rep(NaN, m); hi <- rep(NaN, m); has_ci <- TRUE
  if (test == "dunnett") test <- "sidak"
  if (test == "tukey") {
    q <- abs(t) * sqrt(2)
    p_adj <- vapply(seq_len(m), function(r) ptukey_sf(q[r], k, dfc[r]), 0)
    crits <- list()
    crit <- vapply(seq_len(m), function(r) {
      key <- format(dfc[r], digits = 17)
      if (is.null(crits[[key]])) crits[[key]] <<- qtukey_precise(conf, k, dfc[r]) / sqrt(2)
      crits[[key]]
    }, 0)
    lo <- diff - crit * se; hi <- diff + crit * se
  } else if (test == "bonferroni") {
    p_adj <- pmin(1, p_raw * m); tc <- qt(1 - level / m / 2, dfc); lo <- diff - tc * se; hi <- diff + tc * se
  } else if (test == "sidak") {
    p_adj <- 1 - (1 - p_raw)^m; a <- 1 - (1 - level)^(1 / m)
    tc <- qt(1 - a / 2, dfc); lo <- diff - tc * se; hi <- diff + tc * se
  } else if (test == "fisher") {
    p_adj <- p_raw; tc <- qt(1 - level / 2, dfc); lo <- diff - tc * se; hi <- diff + tc * se
  } else {
    p_adj <- adjust_p(p_raw, test); has_ci <- FALSE
  }
  list(diff = diff, p_adj = p_adj, lo = lo, hi = hi, has_ci = has_ci)
}

ref_anova3 <- function(case) {
  p <- case$params; conf <- conf_of(p); bl <- as.integer(p$b_levels %||% 2)
  cells <- case$table$cells
  nd <- max(vapply(cells, length, 0L))
  if (nd < 2 * bl || nd %% bl != 0) stop(sprintf("three-way ANOVA needs a multiple of %d data sets", bl))
  cl <- nd / bl
  cellv <- function(i, j) if (j <= length(cells[[i]])) { x <- col_values(cells[[i]][[j]]); x[!is.na(x)] } else numeric(0)
  rows <- Filter(function(i) any(vapply(seq_len(nd), function(j) length(cellv(i, j)) > 0, TRUE)), seq_along(cells))
  if (length(rows) < 2) stop("three-way ANOVA needs at least two rows (levels of factor A)")
  nr <- length(rows)
  y <- c(); A <- c(); B <- c(); C <- c(); S <- c()
  for (ri in seq_along(rows)) for (j in seq_len(nd)) {
    x0 <- if (j <= length(cells[[rows[ri]]])) col_values(cells[[rows[ri]]][[j]]) else numeric(0)
    for (s in seq_along(x0)) if (!is.na(x0[s])) {
      y <- c(y, x0[s]); A <- c(A, ri); B <- c(B, (j - 1) %% bl + 1); C <- c(C, (j - 1) %/% bl + 1); S <- c(S, s)
    }
  }
  sh <- y[1]; ys <- y - sh
  interaction <- isTRUE(p$interaction %||% TRUE)
  rm <- c(isTRUE(p$rm_a), isTRUE(p$rm_b), isTRUE(p$rm_c))
  old <- options(contrasts = c("contr.sum", "contr.poly")); on.exit(options(old))
  d <- data.frame(ys = ys, A = factor(A, levels = seq_len(nr)), B = factor(B, levels = seq_len(bl)),
                  C = factor(C, levels = seq_len(cl)))
  fml_fixed <- if (interaction) ~ A * B * C else ~ A + B + C
  tags <- c(a = "A", b = "B", c = "C", ab = "A:B", ac = "A:C", bc = "B:C", abc = "A:B:C")
  if (!interaction) tags <- tags[1:3]
  v <- list()
  # The noise rule of the documented sums of squares, on the values minus the first one.
  noise <- (64 * .Machine$double.eps)^2 * sum(ys^2)
  clean <- function(x) if (x <= noise) 0 else x
  mse <- NaN; df_err <- NaN; mixed <- NULL
  if (!any(rm)) {
    yc <- ys - mean(ys)
    fit <- lm(update(fml_fixed, yc ~ .), data = cbind(d, yc = yc))
    df_res <- fit$df.residual
    ss_tot <- sum((yc - mean(yc))^2)
    rss_full <- clean(sum(residuals(fit)^2))
    X <- model.matrix(fit); asg <- attr(X, "assign"); labs <- attr(stats::terms(fit), "term.labels")
    ms_res <- if (df_res > 0) rss_full / df_res else NaN
    at <- if (df_res > 0 && rss_full > 0) tryCatch(car::Anova(fit, type = 3), error = function(e) NULL) else NULL
    for (tag in names(tags)) {
      tr <- tags[[tag]]
      if (!is.null(at)) { ss <- clean(at[tr, "Sum Sq"]); df <- at[tr, "Df"] }
      else {
        idx <- which(labs == tr)
        f0 <- lm.fit(X[, asg != idx, drop = FALSE], yc)
        ss <- max(0, clean(sum(f0$residuals^2)) - rss_full); df <- qr(X)$rank - f0$rank
      }
      fv <- (ss / df) / ms_res
      v[[paste0("ss.", tag)]] <- ss; v[[paste0("df.", tag)]] <- df; v[[paste0("ms.", tag)]] <- ss / df
      if (df_res > 0) { v[[paste0("f.", tag)]] <- fv; v[[paste0("dfd.", tag)]] <- df_res }
      v[[paste0("p.", tag)]] <- if (df_res > 0) pf(fv, df, df_res, lower.tail = FALSE) else NaN
      v[[paste0("pct.", tag)]] <- 100 * ss / ss_tot
    }
    v$ss.resid <- rss_full; v$df.resid <- df_res; v$ms.resid <- ms_res
    v$ss.total <- ss_tot; v$df.total <- length(y) - 1
    mse <- ms_res; df_err <- df_res
  } else {
    # Matched design (documented): a subject is a subcolumn within the levels of the factors
    # that are not matched; random intercept per subject, REML, Wald F of each term.
    key <- paste(if (rm[1]) "*" else A, if (rm[2]) "*" else B, if (rm[3]) "*" else C, S)
    d$subj <- factor(key)
    X <- model.matrix(fml_fixed, d); asg <- attr(X, "assign"); labs <- attr(stats::terms(fml_fixed), "term.labels")
    rss_add <- sum(stats::lm.fit(cbind(X, model.matrix(~ subj, d)[, -1, drop = FALSE]), d$ys)$residuals^2)
    if (rss_add <= noise) stop("no residual variance: the values are exactly additive in subjects and conditions")
    fml <- update(fml_fixed, ys ~ . + (1 | subj))
    ctl <- lme4::lmerControl(optimizer = "bobyqa", optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                             check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore", calc.derivs = FALSE,
                             check.rankX = "stop.deficient")
    fit <- suppressMessages(lme4::lmer(fml, data = d, REML = TRUE, control = ctl))
    b <- lme4::fixef(fit); V <- as.matrix(stats::vcov(fit))
    vc <- as.data.frame(lme4::VarCorr(fit))
    s2s <- vc$vcov[vc$grp == "subj"]; s2 <- stats::sigma(fit)^2
    dev <- lme4::lmer(fml, data = d, REML = TRUE, devFunOnly = TRUE,
                      control = lme4::lmerControl(check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore"))
    th <- unname(lme4::getME(fit, "theta")); rho_th <- 0
    # REML maximum on the boundary (Variance checks lambda = 0 explicitly): the optimizer
    # stops a little inside, or at an interior point, at a deviance no better than at
    # theta = 0 to the precision of the deviance (1e-12 relative). The fit at the boundary is
    # ordinary least squares.
    ols <- NULL
    if (th > 0 && dev(0) <= dev(th) + 1e-12 * abs(dev(th))) {
      ols <- lm(update(fml_fixed, ys ~ .), data = d)
      b <- stats::coef(ols); V <- as.matrix(stats::vcov(ols)); s2s <- 0; s2 <- summary(ols)$sigma^2; th <- 0
    }
    nsub <- nlevels(d$subj); N <- nrow(d)
    term_f <- lapply(strsplit(labs, ":"), function(f) match(f, c("A", "B", "C")))
    within <- vapply(term_f, function(f) any(rm[f]), TRUE)
    width <- vapply(seq_along(labs), function(t) sum(asg == t), 0)
    within_df <- N - nsub - sum(width[within]); between_df <- nsub - 1 - sum(width[!within])
    for (t in seq_along(labs)) {
      df2 <- if (within[t]) within_df else between_df
      if (df2 < 1) stop("too few subjects (matched sets) or values to test every effect of this design")
      idx <- which(asg == t); bb <- b[idx]; VV <- V[idx, idx, drop = FALSE]
      fv <- as.numeric(t(bb) %*% solve(VV, bb)) / length(idx)
      tag <- names(tags)[match(labs[t], tags)]
      v[[paste0("df.", tag)]] <- length(idx); v[[paste0("f.", tag)]] <- fv; v[[paste0("dfd.", tag)]] <- df2
      v[[paste0("p.", tag)]] <- pf(fv, length(idx), df2, lower.tail = FALSE)
    }
    v$sd_subject <- sqrt(s2s); v$sd_resid <- sqrt(s2)
    l0 <- as.numeric(stats::logLik(lm(update(fml_fixed, ys ~ .), data = d), REML = TRUE))
    l1 <- if (is.null(ols)) as.numeric(stats::logLik(fit)) else l0
    chi <- max(0, 2 * (l1 - l0)); v$lrt_chi2 <- chi; v$lrt_p <- 0.5 * pchisq(chi, 1, lower.tail = FALSE)
    if (th > 1e-8) {
      h <- 1e-3 * th; d0 <- dev(th); d2 <- (dev(th + h) - 2 * d0 + dev(th - h)) / h^2
      if (is.finite(d2) && d2 > 0) rho_th <- 2 * sqrt(2 * 1e-12 * abs(d0) / d2) / th
    }
    rho_res <- 1e3 * .Machine$double.eps * max(abs(ys)) / sqrt(s2)
    v[["__rel_tol"]] <- max(1e-6, rho_th, if (is.finite(rho_res)) rho_res else 0)
    mixed <- list(b = b, V = V, within_df = within_df, between_df = between_df)
  }
  # Cell means (by position).
  for (ri in seq_len(nr)) for (j in seq_len(nd)) {
    x <- cellv(rows[ri], j)
    v[[sprintf("mean.%d.%d", ri - 1, j - 1)]] <- if (length(x)) x[1] + mean(x - x[1]) else NaN
  }
  # Multiple comparisons: one family; Tukey's k is the number of means compared.
  scheme <- p$comparisons %||% "none"
  if (scheme != "none") {
    ncols <- nd; by_rows <- scheme %in% c("rows", "rows_control")
    k <- if (by_rows) nr else nr * ncols
    level_of <- function(gi) { r <- (gi - 1) %/% ncols + 1; dd <- (gi - 1) %% ncols; c(r, dd %% bl + 1, dd %/% bl + 1) }
    row_t <- paste("Row", rows)
    col_t <- titles_of(case$table$titles, nd)
    gname <- function(gi) if (by_rows) row_t[gi] else paste0(row_t[(gi - 1) %/% ncols + 1], ":", col_t[(gi - 1) %% ncols + 1])
    allp <- if (k > 1) t(combn(k, 2)) else matrix(0, 0, 2)
    ctl_row <- min(max(as.integer(p$control_row %||% 1), 1), nr)
    pairs <- switch(scheme,
      all = allp, rows = allp,
      control = cbind(1, 2:k),
      one_factor = allp[apply(allp, 1, function(pr) sum(level_of(pr[1]) != level_of(pr[2])) == 1), , drop = FALSE],
      below = cbind(seq_len(ncols), ncols + seq_len(ncols)),
      rows_control = cbind(ctl_row, setdiff(seq_len(k), ctl_row)))
    test <- p$mc_test %||% "tukey"
    if (test == "dunnett" && !(scheme %in% c("control", "rows_control"))) test <- "sidak"
    vals <- function(gi) if (by_rows) unlist(lapply(seq_len(nd), function(j) cellv(rows[gi], j)))
                         else cellv(rows[(gi - 1) %/% ncols + 1], (gi - 1) %% ncols + 1)
    filled <- vapply(seq_len(k), function(gi) length(vals(gi)) > 0, TRUE)
    pairs <- pairs[filled[pairs[, 1]] & filled[pairs[, 2]], , drop = FALSE]
    if (nrow(pairs)) {
      used <- sort(unique(as.vector(pairs)))
      labels <- paste0(vapply(pairs[, 1], gname, ""), "-", vapply(pairs[, 2], gname, ""))
      if (is.null(mixed)) {
        g <- lapply(used, function(gi) vals(gi) - sh)
        s <- list(m = vapply(g, mean, 0), n = vapply(g, length, 0), v = vapply(g, function(x) if (length(x) > 1) var(x) else NaN, 0))
        pr <- cbind(match(pairs[, 1], used), match(pairs[, 2], used))
        f <- mc_family(s$m, s$n, s$v, pr, mse, df_err, test, conf)
      } else {
        # Contrasts of the cell (or row) means estimated by the mixed model.
        xrow <- function(levels_mat) {
          nd_ <- data.frame(A = factor(levels_mat[, 1], levels = seq_len(nr)), B = factor(levels_mat[, 2], levels = seq_len(bl)),
                            C = factor(levels_mat[, 3], levels = seq_len(cl)))
          colMeans(model.matrix(fml_fixed, nd_))
        }
        des <- function(gi) if (by_rows) xrow(t(sapply(seq_len(nd), function(dd) c(gi, (dd - 1) %% bl + 1, (dd - 1) %/% bl + 1))))
                            else xrow(matrix(level_of(gi), 1))
        est <- t(apply(pairs, 1, function(pr) {
          l <- des(pr[1]) - des(pr[2])
          w <- if (by_rows) rm[1] else all(level_of(pr[1]) == level_of(pr[2]) | rm)
          c(sum(l * mixed$b), sqrt(max(0, as.numeric(t(l) %*% mixed$V %*% l))), if (w) mixed$within_df else mixed$between_df)
        }))
        f <- mc_contrasts(est[, 1], est[, 2], est[, 3], length(used), test, conf)
        # A contrast of the mixed model is known to a fraction of its standard error (the fit
        # stops near the REML optimum): its scale for the comparator.
        for (r in seq_along(labels)) v[[paste0("__mc_se.", labels[r])]] <- est[r, 2]
      }
      for (r in seq_along(labels)) {
        v[[paste0("mc_diff.", labels[r])]] <- f$diff[r]
        if (f$has_ci) { v[[paste0("mc_ci_lo.", labels[r])]] <- f$lo[r]; v[[paste0("mc_ci_hi.", labels[r])]] <- f$hi[r] }
        else { v[[paste0("mc_ci_lo.", labels[r])]] <- NaN; v[[paste0("mc_ci_hi.", labels[r])]] <- NaN }
        v[[paste0("mc_p.", labels[r])]] <- f$p_adj[r]
      }
    }
  }
  # Consolidated table: count and sum of each cell after combining B (rows × C) or C (rows × B).
  cons <- p$consolidate %||% "none"
  if (cons != "none") {
    keep <- if (cons == "b") cl else bl
    for (kk in seq_len(keep)) {
      members <- Filter(function(dd) if (cons == "b") (dd - 1) %/% bl + 1 == kk else (dd - 1) %% bl + 1 == kk, seq_len(nd))
      for (ri in seq_len(nr)) {
        x <- unlist(lapply(members, function(dd) cellv(rows[ri], dd)))
        v[[sprintf("cons_n.%d.%d", ri - 1, kk - 1)]] <- length(x)
        v[[sprintf("cons_sum.%d.%d", ri - 1, kk - 1)]] <- sum(x)
      }
    }
  }
  v
}

# ------------------------------------------------------------------------------- row-by-row t tests

ref_multiple_t <- function(case) {
  p <- case$params
  ia <- as.integer(p$a %||% 0) + 1; ib <- as.integer(p$b %||% 1) + 1
  if (ia == ib) stop("choose two different data sets")
  cells <- case$table$cells
  rows_t <- unlist(case$table$rows)
  paired <- identical(p$design, "paired"); test <- p$test %||% "welch"
  cellraw <- function(i, j) if (j <= length(cells[[i]])) col_values(cells[[i]][[j]]) else numeric(0)
  present <- function(x) x[!is.na(x)]
  keep <- Filter(function(i) length(present(cellraw(i, ia))) + length(present(cellraw(i, ib))) > 0, seq_along(cells))
  pooled <- NULL
  if (!paired && test == "pooled") {
    # Documented: variance pooled over every cell (of the two data sets) with at least 2 values.
    ss <- 0; df <- 0
    for (i in keep) for (j in c(ia, ib)) {
      x <- present(cellraw(i, j))
      if (length(x) > 1) { xs <- x - x[1]; ss <- ss + sum((xs - mean(xs))^2); df <- df + length(x) - 1 }
    }
    pooled <- c(ss / df, df)
  }
  res <- list()
  for (i in keep) {
    a <- present(cellraw(i, ia)); b <- present(cellraw(i, ib))
    if (length(a) < 2 || length(b) < 2) next
    mean_of <- function(x) x[1] + mean(x - x[1])
    r <- NULL
    if (paired) {
      # Replicate i of A with replicate i of B (documented), complete pairs only.
      ra <- cellraw(i, ia); rb <- cellraw(i, ib); n <- min(length(ra), length(rb))
      ok <- !is.na(ra[seq_len(n)]) & !is.na(rb[seq_len(n)])
      dd <- rb[seq_len(n)][ok] - ra[seq_len(n)][ok]
      if (length(dd) >= 2 && sd(dd) > 0) {
        se <- sd(dd) / sqrt(length(dd)); t <- mean(dd) / se; df <- length(dd) - 1
        r <- c(mean(dd), se, t, df, 2 * pt(-abs(t), df))
      }
    } else if (test == "mann_whitney") {
      nA <- length(a); nB <- length(b); all <- c(a, b); rk <- rank(all)
      ua <- sum(rk[seq_len(nA)]) - nA * (nA + 1) / 2
      exact <- anyDuplicated(all) == 0 && nA <= 50 && nB <= 50
      N <- nA + nB
      if (exact || nA * nB / 12 * ((N + 1) - tie_term(all) / (N * (N - 1))) > 0) {
        pv <- wilcox.test(b, a, exact = exact, correct = FALSE)$p.value
        r <- c(median(b) - median(a), NaN, min(ua, nA * nB - ua), NaN, pv)
      }
    } else if (!is.null(pooled)) {
      sh <- a[1]; diff <- mean(b - sh) - mean(a - sh)
      se <- sqrt(pooled[1] * (1 / length(a) + 1 / length(b))); t <- diff / se
      r <- c(diff, se, t, pooled[2], 2 * pt(-abs(t), pooled[2]))
    } else {
      sh <- a[1]
      # A row refused by the t test (no variance) is skipped, as documented.
      tt <- tryCatch(t.test(b - sh, a - sh, var.equal = (test == "student")), error = function(e) NULL)
      if (!is.null(tt) && isTRUE(tt$stderr > 0))
        r <- c(mean(b - sh) - mean(a - sh), tt$stderr, unname(tt$statistic), unname(tt$parameter), tt$p.value)
    }
    if (is.null(r)) next
    res[[length(res) + 1]] <- list(name = rows_t[i], ma = mean_of(a), mb = mean_of(b), r = r)
  }
  if (!length(res)) stop("no row has at least two values in both data sets")
  pv <- vapply(res, function(x) x$r[5], 0)
  method <- p$correction %||% "fdr_bky"
  adj <- adjust_p(pv, method)
  q <- as.numeric(p$q %||% 1) / 100
  v <- list()
  for (k in seq_along(res)) {
    x <- res[[k]]; key <- function(s) paste0(s, ".", x$name)
    # Documented decision: "Yes" when the adjusted P is at most Q (an undefined test: "No").
    v[[key("discovery")]] <- as.numeric(isTRUE(adj[k] <= q))
    v[[key("p")]] <- x$r[5]; v[[key("p_adj")]] <- adj[k]
    v[[key("mean_a")]] <- x$ma; v[[key("mean_b")]] <- x$mb
    v[[key("diff")]] <- x$r[1]; v[[key("se")]] <- x$r[2]; v[[key("stat")]] <- x$r[3]; v[[key("df")]] <- x$r[4]
  }
  v
}

# ------------------------------------------------------------------------------- data processing: output tables

summary_nsub <- function(fmt) switch(fmt, mean_sd = 2, mean_sem = 2, mean_cv = 2, 3)

# Table of a processing case as Variance builds it: kind (xy, grouped, column), Y format
# (replicates or a summary format), number of rows, X (NA = empty; XY tables), whether rows
# have titles (grouped tables), and for each data set a matrix rows × subcolumns (NA = empty).
proc_input <- function(case) {
  tb <- case$table
  val <- function(v) if (is.null(v)) NA_real_ else suppressWarnings(as.numeric(v))
  rowvals <- function(r) unlist(lapply(r, val))
  if (tb$kind == "summary") {
    kind <- tb$table; fmt <- tb$format; y <- lapply(tb$y, function(d) lapply(d, rowvals))
  } else if (tb$kind == "xy") {
    kind <- "xy"; fmt <- "replicates"; y <- lapply(tb$y, function(d) lapply(d, rowvals))
  } else if (tb$kind == "grouped") {
    kind <- "grouped"; fmt <- "replicates"
    nd <- max(vapply(tb$cells, length, 0L))
    y <- lapply(seq_len(nd), function(j) lapply(tb$cells, function(row) if (j <= length(row)) rowvals(row[[j]]) else numeric(0)))
  } else {
    kind <- "column"; fmt <- "replicates"
    y <- lapply(tb$columns, function(col) lapply(col, val))
  }
  x <- if (kind == "xy") vapply(tb$x %||% list(), function(v) val(v), 0) else numeric(0)
  nr <- max(1, length(x), max(vapply(y, length, 0L), 0L))
  nsub <- if (fmt == "replicates") max(1, unlist(lapply(y, function(d) vapply(d, length, 0L)))) else summary_nsub(fmt)
  if (kind == "grouped") nr <- max(1, length(tb$cells %||% list()), if (tb$kind == "summary") max(vapply(y, length, 0L)) else 0)
  mats <- lapply(y, function(d) {
    m <- matrix(NA_real_, nr, nsub)
    for (i in seq_along(d)) { v <- d[[i]]; if (length(v)) m[i, seq_along(v)] <- v }
    m
  })
  if (kind == "xy") x <- c(x, rep(NA_real_, nr - length(x)))
  list(kind = kind, fmt = fmt, nr = nr, nsub = nsub, x = x, mats = mats, titled = kind == "grouped")
}

# Mean of the values of a row (correction pass, as Variance's row summary), or the entered mean.
proc_row_value <- function(Tb, m, r) {
  if (Tb$fmt != "replicates") return(if (is.na(m[r, 1])) NA_real_ else m[r, 1])
  v <- m[r, ]; v <- v[!is.na(v)]
  if (!length(v)) NA_real_ else v[1] + mean(v - v[1])
}

# Variance's last used row: the last row with a title, an X or a value.
proc_used_rows <- function(Tb) {
  if (Tb$titled) return(Tb$nr)
  any_row <- vapply(seq_len(Tb$nr), function(r) (Tb$kind == "xy" && !is.na(Tb$x[r])) ||
                      any(vapply(Tb$mats, function(m) any(!is.na(m[r, ])), TRUE)), TRUE)
  if (any(any_row)) max(which(any_row)) else 0
}

# Affine change y -> a y + b of one row of a table of means and errors (documented).
summary_affine_row <- function(m, r, a, b, fmt) {
  mu <- m[r, 1]; if (is.na(mu)) return(m)
  e1 <- if (ncol(m) >= 2) m[r, 2] else NA; e2 <- if (ncol(m) >= 3) m[r, 3] else NA
  m2 <- a * mu + b
  n1 <- NA_real_; n2 <- NA_real_
  if (fmt %in% c("mean_sd", "mean_sd_n", "mean_sem", "mean_sem_n")) n1 <- abs(a) * e1
  else if (fmt %in% c("mean_cv", "mean_cv_n")) n1 <- abs(a) * e1 / 100 * abs(mu) / abs(m2) * 100
  else if (fmt == "mean_pm") { if (isTRUE(a >= 0)) { n1 <- a * e1; n2 <- a * e2 } else { n1 <- -a * e2; n2 <- -a * e1 } }
  else if (fmt == "mean_ul") { u <- a * e1 + b; l <- a * e2 + b; if (isTRUE(a >= 0)) { n1 <- u; n2 <- l } else { n1 <- l; n2 <- u } }
  fin <- function(z) if (is.finite(z)) z else NA_real_
  m[r, 1] <- fin(m2)
  if (ncol(m) >= 2 && (!is.na(e1) || fmt %in% c("mean_pm", "mean_ul"))) m[r, 2] <- fin(n1)
  if (fmt %in% c("mean_pm", "mean_ul")) m[r, 3] <- fin(n2)
  m
}

# Nonlinear function g(row, y) of a table of means and errors: mean, upper and lower limits
# g(mean ± error) sorted (documented); without limits, the means only.
summary_limits_mat <- function(m, fmt, g, limits) {
  out <- matrix(NA_real_, nrow(m), 3)
  for (r in seq_len(nrow(m))) {
    mu <- m[r, 1]; if (is.na(mu)) next
    e1 <- if (ncol(m) >= 2) m[r, 2] else NA; e2 <- if (ncol(m) >= 3) m[r, 3] else NA
    rng <- if (fmt %in% c("mean_sd", "mean_sd_n", "mean_sem", "mean_sem_n")) { if (!is.na(e1)) c(mu - e1, mu + e1) else NULL }
           else if (fmt %in% c("mean_cv", "mean_cv_n")) { if (!is.na(e1)) c(mu - e1 / 100 * abs(mu), mu + e1 / 100 * abs(mu)) else NULL }
           else if (fmt == "mean_pm") { if (!is.na(e1) && !is.na(e2)) c(mu - e2, mu + e1) else NULL }
           else { if (!is.na(e1) && !is.na(e2)) c(e2, e1) else NULL }
    gm <- g(r, mu); out[r, 1] <- if (is.finite(gm)) gm else NA
    if (limits && !is.null(rng)) {
      a <- g(r, rng[1]); b <- g(r, rng[2])
      if (is.finite(a) && is.finite(b)) { out[r, 2] <- max(a, b); out[r, 3] <- min(a, b) }
    }
  }
  out
}

proc_output <- function(v, mats, x = NULL, nsub = NULL) {
  if (!is.null(x)) for (r in seq_along(x)) v[[sprintf("x.%d", r - 1)]] <- if (is.finite(x[r])) x[r] else NaN
  v$nsub <- nsub %||% (if (length(mats)) ncol(mats[[1]]) else 1)
  v$ndatasets <- length(mats)
  for (d in seq_along(mats)) for (s in seq_len(ncol(mats[[d]]))) for (r in seq_len(nrow(mats[[d]]))) {
    z <- mats[[d]][r, s]; v[[sprintf("y.%d.%d.%d", d - 1, s - 1, r - 1)]] <- if (is.finite(z)) z else NaN
  }
  v
}

pharma_y <- function(ph, y, x, ymax) switch(ph, hanes_woolf = x / y, lineweaver_burk = 1 / y, log_log = log10(y),
                                            scatchard = y / x, hill = log10(y / (ymax - y)), y)

ref_transform <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  k <- as.numeric(p$k %||% 1); yf <- p$y_function %||% "log"; xf <- p$x_function %||% "none"
  pharma <- p$pharma %||% "none"; ymax <- as.numeric(p$ymax %||% 100)
  if (yf == "random") unsupported("random noise: Variance's generator")
  uy <- function(X, Y, K) eval(parse(text = p[["__y_expr_r"]]))
  ux <- function(X, Y, K) eval(parse(text = p[["__x_expr_r"]]))
  apply_y <- function(y, x) switch(yf,
    none = y, y_k = y * k, y_plus_k = y + k, y_minus_k = y - k, y_div_k = y / k, y2 = y * y,
    y_pow_k = y^k, log = log10(y), neglog = -log10(y), ln = log(y), log2 = log2(y),
    exp10 = 10^y, exp = exp(y), exp2 = 2^y, inv = 1 / y, sqrt = sqrt(y),
    logit = log(y / (1 - y)), probit = qnorm(y), sin = sin(y), cos = cos(y), tan = tan(y),
    asin = asin(y), abs = abs(y), k_minus_y = k - y, k_div_y = k / y,
    round_k = { mm <- 10^trunc(k); round_away(y * mm) / mm },
    y_div_x = y / x, y_minus_x = y - x, y_plus_x = y + x, y_times_x = y * x, x_minus_y = x - y,
    user = uy(x, y, k), y)
  pharma_on <- pharma != "none"; summary <- Tb$fmt != "replicates"
  xrow <- function(r) if (Tb$kind == "xy" && !is.na(Tb$x[r])) Tb$x[r] else r
  mats <- Tb$mats; fmt_out <- Tb$fmt
  if (!isTRUE(p$each_replicate %||% TRUE) && Tb$nsub > 1 && !summary) {
    mats <- lapply(mats, function(m) matrix(vapply(seq_len(nrow(m)), function(r) proc_row_value(Tb, m, r), 0), ncol = 1))
  }
  if (summary) {
    if (pharma %in% c("eadie_hofstee", "scatchard")) stop("Eadie-Hofstee and Scatchard transforms need individual values")
    affine <- !pharma_on && yf %in% c("none", "y_k", "y_plus_k", "y_minus_k", "y_div_k", "k_minus_y", "y_div_x",
                                     "y_minus_x", "y_plus_x", "y_times_x", "x_minus_y", "zscore")
    mats <- lapply(mats, function(m) {
      means <- m[!is.na(m[, 1]), 1]
      mm <- mean(means); sdm <- sd(means)
      if (affine) {
        for (r in seq_len(nrow(m))) {
          x <- xrow(r)
          ab <- switch(yf, y_k = c(k, 0), y_plus_k = c(1, k), y_minus_k = c(1, -k), y_div_k = c(1 / k, 0),
                       k_minus_y = c(-1, k), y_div_x = c(1 / x, 0), y_minus_x = c(1, -x), y_plus_x = c(1, x),
                       y_times_x = c(x, 0), x_minus_y = c(-1, x), zscore = c(1 / sdm, -mm / sdm), c(1, 0))
          m <- summary_affine_row(m, r, ab[1], ab[2], Tb$fmt)
        }
        m
      } else {
        rk <- rank(means)
        g <- function(r, y) {
          x <- xrow(r)
          if (pharma_on) pharma_y(pharma, y, x, ymax)
          else if (yf == "rank") { pos <- match(y, means); if (is.na(pos)) NaN else rk[pos] }
          else apply_y(y, x)
        }
        summary_limits_mat(m, Tb$fmt, g, pharma_on || yf != "rank")
      }
    })
    if (!affine) fmt_out <- "mean_ul"
  } else {
    mats <- lapply(mats, function(m) {
      vals <- as.vector(m); vals <- vals[!is.na(vals)]
      sh <- if (length(vals)) vals[1] else 0
      mu <- sh + mean(vals - sh); s <- sd(vals - sh); rk <- rank(vals)
      out <- m
      for (r in seq_len(nrow(m))) for (j in seq_len(ncol(m))) {
        y <- m[r, j]; if (is.na(y)) next
        x <- xrow(r)
        v <- if (pharma_on) y else if (yf == "rank") rk[match(y, vals)] else if (yf == "zscore") ((y - sh) - (mu - sh)) / s else apply_y(y, x)
        if (pharma_on) v <- pharma_y(pharma, v, x, ymax)
        out[r, j] <- if (is.finite(v)) v else NA
      }
      out
    })
  }
  xo <- NULL
  if (Tb$kind == "xy") {
    xo <- vapply(seq_len(Tb$nr), function(r) {
      x <- Tb$x[r]; if (is.na(x)) return(NA_real_)
      nx <- if (pharma_on) x else switch(xf, log = log10(x), ln = log(x), inv = 1 / x, sqrt = sqrt(x),
                                          x_k = x * k, x_plus_k = x + k, user = ux(x, NaN, k), x)
      nx <- switch(pharma, lineweaver_burk = 1 / x, log_log = log10(x), hill = log10(x), nx)
      if (is.finite(nx)) nx else NA_real_
    }, 0)
    if (pharma %in% c("eadie_hofstee", "scatchard")) {
      each <- isTRUE(p$each_replicate %||% TRUE)
      xs <- c(); cols <- lapply(Tb$mats, function(m) c())
      for (i in seq_along(Tb$mats)) for (r in seq_len(Tb$nr)) {
        x <- Tb$x[r]; if (is.na(x)) next
        m <- Tb$mats[[i]]
        ys <- if (each) { z <- m[r, ]; z[!is.na(z)] } else { z <- proc_row_value(Tb, m, r); z[!is.na(z)] }
        for (y in ys) {
          nxy <- if (pharma == "eadie_hofstee") c(y / x, y) else c(y, y / x)
          if (!all(is.finite(nxy))) next
          xs <- c(xs, nxy[1])
          for (j in seq_along(cols)) cols[[j]] <- c(cols[[j]], if (j == i) nxy[2] else NA)
        }
      }
      xo <- xs; mats <- lapply(cols, function(cc) matrix(cc, ncol = 1)); fmt_out <- "replicates"
    }
    if (isTRUE(p$interchange) && length(mats) == 1 && ncol(mats[[1]]) == 1) {
      tmp <- xo; xo <- mats[[1]][, 1]; mats[[1]][, 1] <- tmp
    }
  }
  proc_output(list(), mats, xo)
}

ref_transform_conc <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  zero <- suppressWarnings(as.numeric(p$replace_zero %||% "")); k <- as.numeric(p$k %||% 1)
  xo <- vapply(Tb$x, function(x) {
    if (is.na(x)) return(NA_real_)
    if (x == 0 && !is.na(zero)) x <- zero
    x <- switch(p$operation %||% "none", multiply = x * k, divide = x / k, x)
    x <- switch(p$log %||% "log10", log10 = log10(x), ln = log(x), log2 = log2(x), x)
    if (is.finite(x)) x else NA_real_
  }, 0)
  v <- list(rows = sum(!is.na(xo)))
  proc_output(v, Tb$mats, xo)
}

ref_normalize <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  S <- if (isTRUE(p$as_fraction)) 1 else 100
  summary <- Tb$fmt != "replicates"
  zero <- p$zero %||% "smallest"; hundred <- p$hundred %||% "largest"
  v <- list(); mats <- Tb$mats
  for (d in seq_along(mats)) {
    m <- mats[[d]]
    rows <- lapply(seq_len(nrow(m)), function(r) { z <- if (summary) m[r, 1] else m[r, ]; z[!is.na(z)] })
    rows <- Filter(length, rows)
    vals <- unlist(rows)
    key <- function(s) sprintf("%s.%d", s, d - 1)
    if (!length(vals)) { v[[key("zero")]] <- NaN; v[[key("hundred")]] <- NaN; next }
    mean_of <- function(z) z[1] + mean(z - z[1])
    first <- mean_of(rows[[1]]); last <- mean_of(rows[[length(rows)]])
    Z <- switch(zero, first = first, value = as.numeric(p$zero_value %||% 0), min(vals))
    H <- switch(hundred, last = last, value = as.numeric(p$hundred_value %||% 100), sum = sum(vals),
                mean = mean_of(vals), max(vals))
    if (hundred %in% c("sum", "mean")) Z <- 0
    if (summary) {
      a <- S / (H - Z)
      for (r in seq_len(nrow(m))) m <- summary_affine_row(m, r, a, -Z * a, Tb$fmt)
    } else {
      m <- S * (m - Z) / (H - Z)
      m[!is.finite(m)] <- NA
    }
    mats[[d]] <- m
    v[[key("zero")]] <- Z; v[[key("hundred")]] <- H
  }
  proc_output(v, mats, if (Tb$kind == "xy") Tb$x else NULL)
}

ref_baseline <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  mode <- p$baseline %||% "column"; calc <- p$calc %||% "difference"
  base <- min(as.integer(p$column %||% 0), length(Tb$mats) - 1) + 1
  n <- max(1, as.integer(p$n_rows %||% 3)); used <- proc_used_rows(Tb)
  summary <- Tb$fmt != "replicates"
  targets <- if (mode == "column") setdiff(seq_along(Tb$mats), base) else seq_along(Tb$mats)
  op <- function(v, b) switch(calc, ratio = v / b, percent = 100 * v / b, percent_diff = 100 * (v - b) / b,
                              sum = v + b, product = v * b, v - b)
  v <- list(); mats <- list()
  for (d in targets) {
    m <- Tb$mats[[d]]
    rv <- function(r) if (r >= 1 && r <= Tb$nr) proc_row_value(Tb, m, r) else NA_real_
    mean_rows <- function(rs) { z <- vapply(rs, rv, 0); z <- z[!is.na(z)]; if (length(z)) z[1] + mean(z - z[1]) else NaN }
    row_base <- switch(mode, first_row = rv(1), last_row = rv(used),
                       first_rows = mean_rows(seq_len(min(n, used))),
                       last_rows = mean_rows(if (used >= 1) max(1, used - n + 1):used else integer(0)), NaN)
    if (mode != "column") v[[sprintf("base.%d", length(mats))]] <- row_base
    bm <- Tb$mats[[base]]
    bval <- function(s, r) {
      if (mode != "column") return(row_base)
      z <- if (!summary) bm[r, min(s, ncol(bm))] else NA
      if (is.na(z)) z <- proc_row_value(Tb, bm, r)
      z
    }
    if (summary) {
      for (r in seq_len(nrow(m))) {
        b <- bval(1, r)
        ab <- switch(calc, ratio = c(1 / b, 0), percent = c(100 / b, 0), percent_diff = c(100 / b, -100),
                     sum = c(1, b), product = c(b, 0), c(1, -b))
        m <- summary_affine_row(m, r, ab[1], ab[2], Tb$fmt)
      }
    } else {
      for (s in seq_len(ncol(m))) for (r in seq_len(nrow(m))) {
        if (is.na(m[r, s])) next
        z <- op(m[r, s], bval(s, r)); m[r, s] <- if (is.finite(z)) z else NA
      }
    }
    mats[[length(mats) + 1]] <- m
  }
  proc_output(v, mats, if (Tb$kind == "xy") Tb$x else NULL, nsub = Tb$nsub)
}

# ------------------------------------------------------------------------------- smoothing, derivative, integral

# Savitzky-Golay smoothing as documented: window i - k … i + k truncated at the ends, local
# polynomial of degree min(d, distinct X - 1) in (x - x_i) / mean spacing, least squares
# (a column collinear with the previous ones removed, as Variance's least squares).
sg_doc <- function(x, y, half, order) {
  n <- length(y); if (n == 0 || half == 0) return(y)
  vapply(seq_len(n), function(i) {
    lo <- max(1, i - half); hi <- min(n, i + half)
    ord <- min(order, length(unique(x[lo:hi])) - 1)
    step <- if (hi > lo) (x[hi] - x[lo]) / (hi - lo) else 0
    if (!(is.finite(step) && step > 0)) step <- 1
    t <- (x[lo:hi] - x[i]) / step
    X <- outer(t, 0:ord, "^")
    X <- X[, kept_columns(X), drop = FALSE]
    b <- qr.coef(qr(X, tol = 0), y[lo:hi])
    if (is.finite(b[1])) b[1] else y[i]
  }, 0)
}

deriv_doc <- function(x, y) {
  n <- length(x); if (n < 2) return(rep(NaN, n))
  vapply(seq_len(n), function(i) {
    ab <- if (i == 1) c(1, 2) else if (i == n) c(n - 1, n) else c(i - 1, i + 1)
    (y[ab[2]] - y[ab[1]]) / (x[ab[2]] - x[ab[1]])
  }, 0)
}

ref_smooth <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  op <- p$operation %||% "smooth"; half <- as.integer(p$neighbors %||% 2); ord <- as.integer(p$order %||% "2")
  first <- isTRUE(p$smooth_first); y0 <- as.numeric(p$y0 %||% 0)
  res <- list()
  for (d in seq_along(Tb$mats)) {
    m <- Tb$mats[[d]]
    rows <- Filter(function(r) !is.na(Tb$x[r]) && any(!is.na(m[r, ])), seq_len(Tb$nr))
    vals <- as.vector(t(m[rows, , drop = FALSE])); vals <- vals[!is.na(vals)]
    s <- if (length(vals)) vals[1] else 0
    # Means of the replicates minus a common value: the derivative of values sharing many
    # leading digits keeps their digits.
    yd <- vapply(rows, function(r) { z <- m[r, ]; z <- z[!is.na(z)]; mean(z - s) }, 0)
    x <- Tb$x[rows]
    o <- order(x, method = "radix"); x <- x[o]; yd <- yd[o]
    yabs <- vapply(rows[o], function(r) proc_row_value(Tb, m, r), 0)
    if (op == "smooth" || first) yd <- sg_doc(x, yd, half, ord)
    out <- switch(op,
      d1 = deriv_doc(x, yd),
      d2 = deriv_doc(x, deriv_doc(x, yd)),
      integral = {
        yy <- if (first) yd + s else yabs
        acc <- y0; r <- numeric(length(x))
        for (i in seq_along(x)) { if (i > 1) acc <- acc + 0.5 * (x[i] - x[i - 1]) * (yy[i] + yy[i - 1]); r[i] <- acc }
        r
      },
      yd + s)
    res[[d]] <- list(x = x, out = out)
  }
  xc <- sort(unique(unlist(lapply(res, function(r) r$x))))
  mats <- lapply(res, function(r) matrix(vapply(xc, function(v) { i <- match(v, r$x); if (is.na(i)) NA_real_ else r$out[i] }, 0), ncol = 1))
  proc_output(list(), mats, xc)
}

# ------------------------------------------------------------------------------- standard curve interpolation

# Documented search of an interpolated X: from Xmin − 10% to Xmax + 10% of the range of the
# standards, 400 steps, first change of sign, then the root.
interp_solve <- function(f, lo, hi) {
  span <- max(abs(hi - lo), 1e-12); a <- lo - 0.1 * span; b <- hi + 0.1 * span
  px <- a; pv <- f(a)
  for (i in 1:400) {
    xx <- a + (b - a) * i / 400; vv <- f(xx)
    if (is.finite(pv) && is.finite(vv) && pv * vv <= 0) {
      if (pv == 0) return(px)
      if (vv == 0) return(xx)
      return(uniroot(f, c(px, xx), tol = 1e-15)$root)
    }
    px <- xx; pv <- vv
  }
  NA_real_
}

ref_interpolate <- function(case) {
  v <- ref_nonlin(case)
  fits <- attr(v, "fits"); attr(v, "fits") <- NULL
  p <- case$params; conf <- conf_of(p)
  x <- col_values(case$table$x); ys <- case$table$y; k <- length(ys)
  tt <- titles_of(case$table$titles, k)
  for (dd in seq_len(k)) {
    fit <- fits[[tt[dd]]]; if (is.null(fit)) next
    rows <- ys[[dd]]; pts <- c(); unk <- list()
    for (i in seq_along(rows)) {
      vv <- col_values(rows[[i]]); vv <- vv[!is.na(vv)]
      if (!length(vv)) next
      if (i <= length(x) && !is.na(x[i])) pts <- c(pts, x[i])
      else unk[[length(unk) + 1]] <- list(row = i, y = vv[1] + mean(vv - vv[1]))
    }
    if (!length(unk) || !length(pts)) next
    lo <- min(pts); hi <- max(pts)
    curve <- function(xx) { e <- do.call(fit$G, c(as.list(fit$th), list(x = xx))); list(f = as.vector(e), g = attr(e, "gradient")) }
    tq <- qt(0.5 + conf / 2, max(fit$dof, 1))
    half <- function(xx) { cg <- curve(xx); gg <- cg$g[1, ]; tq * sqrt(max(0, as.numeric(t(gg) %*% fit$V %*% gg))) }
    for (u in unk) {
      key <- function(s) sprintf("%s.%s.Row %d", s, tt[dd], u$row)
      x0 <- interp_solve(function(xx) curve(xx)$f - u$y, lo, hi)
      v[[key("iy")]] <- u$y; v[[key("ix")]] <- x0
      if (is.na(x0)) { v[[key("ix_lo")]] <- NaN; v[[key("ix_hi")]] <- NaN; next }
      a <- interp_solve(function(xx) curve(xx)$f + half(xx) - u$y, lo, hi)
      b <- interp_solve(function(xx) curve(xx)$f - half(xx) - u$y, lo, hi)
      if (is.na(a) || is.na(b)) { v[[key("ix_lo")]] <- -Inf; v[[key("ix_hi")]] <- Inf; next }
      l <- min(a, b, x0); h <- max(a, b, x0)
      v[[key("ix_lo")]] <- l; v[[key("ix_hi")]] <- h
      v[[paste0("__ix_scale.", tt[dd], ".Row ", u$row)]] <- (h - l) / 2
    }
  }
  v
}

# ------------------------------------------------------------------------------- prune rows, transpose

ref_prune <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  rows <- which(!is.na(Tb$x)); rows <- rows[order(Tb$x[rows], method = "radix")]
  rv <- function(d, r) proc_row_value(Tb, Tb$mats[[d]], r)
  mean_of <- function(z) z[1] + mean(z - z[1])
  if (identical(p$mode, "average")) {
    # Documented: rows sorted by X, groups of K consecutive rows (the last one possibly
    # incomplete); X = mean of the X, Y = mean of the values of the rows (one per row).
    k <- max(2, as.integer(p$k %||% 2))
    chunks <- if (length(rows)) split(rows, ceiling(seq_along(rows) / k)) else list()
    xo <- vapply(chunks, function(cc) mean_of(Tb$x[cc]), 0)
    mats <- lapply(seq_along(Tb$mats), function(d) matrix(vapply(chunks, function(cc) {
      z <- vapply(cc, function(r) rv(d, r), 0); z <- z[!is.na(z)]
      if (length(z)) mean_of(z) else NaN
    }, 0), ncol = 1))
  } else {
    lo <- suppressWarnings(as.numeric(p$x_min %||% "")); hi <- suppressWarnings(as.numeric(p$x_max %||% ""))
    if (is.na(lo)) lo <- -Inf
    if (is.na(hi)) hi <- Inf
    kept <- rows[Tb$x[rows] >= lo & Tb$x[rows] <= hi]
    xo <- Tb$x[kept]
    mats <- lapply(seq_along(Tb$mats), function(d) matrix(vapply(kept, function(r) rv(d, r), 0), ncol = 1))
  }
  proc_output(list(rows = length(xo)), mats, unname(xo), nsub = 1)
}

ref_transpose <- function(case) {
  Tb <- proc_input(case); used <- proc_used_rows(Tb); nds <- length(Tb$mats)
  mats <- lapply(seq_len(used), function(r) matrix(vapply(seq_len(nds), function(d) proc_row_value(Tb, Tb$mats[[d]], r), 0), ncol = 1))
  proc_output(list(rows_out = nds, sets_out = used), mats, NULL, nsub = 1)
}

# ------------------------------------------------------------------------------- extract, select and transform

ref_extract <- function(case) {
  p <- case$params; vars <- case$table$vars
  yv <- mv_var(vars[[as.integer(p$response %||% 1) + 1]])
  gv <- vars[[as.integer(p$group %||% 0) + 1]]
  if (identical(p$target, "xy")) {
    xv <- mv_var(gv); ok <- !is.na(xv) & !is.na(yv)
    return(proc_output(list(), list(matrix(yv[ok], ncol = 1)), xv[ok], nsub = 1))
  }
  g <- mv_var(gv)
  cols <- lapply(levels(g), function(l) yv[!is.na(g) & g == l & !is.na(yv)])
  n <- max(0, lengths(cols))
  mats <- lapply(cols, function(cc) matrix(c(cc, rep(NA_real_, n - length(cc))), ncol = 1))
  proc_output(list(), mats, NULL, nsub = 1)
}

ref_select_transform <- function(case) {
  p <- case$params; vars <- case$table$vars
  san <- function(s) { o <- gsub("[^[:alnum:]]", "_", s); if (!nzchar(o) || grepl("^[0-9]", o)) o <- paste0("V", o); o }
  n <- max(vapply(vars, function(v) max(length(v$values), length(v$labels)), 0L))
  num <- lapply(vars, function(v) if (length(v$labels)) rep(NaN, n) else { z <- col_values(v$values); c(z, rep(NA_real_, n - length(z))) })
  env <- list2env(setNames(num, vapply(vars, function(v) san(v$name), "")))
  used <- max(c(0, which(vapply(seq_len(n), function(r) any(vapply(vars, function(v)
    (r <= length(v$values) && !is.null(v$values[[r]])) || (r <= length(v$labels) && !is.null(v$labels[[r]])), TRUE)), TRUE))))
  filt <- p[["__filter_r"]] %||% ""
  rows <- if (nzchar(filt)) { z <- eval(parse(text = filt), env)[seq_len(used)]; which(!is.na(z) & z != 0) } else seq_len(used)
  keep <- as.integer(unlist(p$variables)) + 1
  if (!length(keep)) keep <- seq_along(vars)
  mats <- lapply(keep, function(d) matrix(num[[d]][rows], ncol = 1))
  for (line in strsplit(p[["__new_vars_r"]] %||% "", "\n", fixed = TRUE)[[1]]) {
    line <- trimws(line); if (!nzchar(line)) next
    expr <- sub("^[^=]*=", "", line)
    z <- eval(parse(text = expr), env)
    if (length(z) == 1) z <- rep(z, n)
    z <- z[rows]; z[!is.finite(z)] <- NA
    mats[[length(mats) + 1]] <- matrix(z, ncol = 1)
  }
  proc_output(list(rows_kept = length(rows), variables = length(mats)), mats, NULL, nsub = 1)
}

# ------------------------------------------------------------------------------- hierarchical clustering

ref_hclust <- function(case) {
  p <- case$params; vars <- case$table$vars
  cont <- Filter(function(v) !length(v$labels), vars)
  if (!length(cont)) stop("choose at least one continuous variable")
  n <- max(vapply(cont, function(v) length(v$values), 0L))
  X <- sapply(cont, function(v) { z <- col_values(v$values); c(z, rep(NA_real_, n - length(z))) })
  if (!is.matrix(X)) X <- matrix(X, nrow = n)
  rows <- which(stats::complete.cases(X))
  if (length(rows) < 2) stop("at least two complete rows are needed")
  Z <- X[rows, , drop = FALSE]
  scaling <- p$scaling %||% "standardize"
  for (j in seq_len(ncol(Z))) {
    # Centered on the values minus a common value (exact for values near it).
    z <- Z[, j]; sh <- z[1]; zs <- z - sh; m <- mean(zs); s <- sd(zs)
    Z[, j] <- switch(scaling, standardize = if (isTRUE(s > 0)) (zs - m) / s else 0, center = zs - m, z)
  }
  cols <- identical(p$direction, "columns")
  items <- if (cols) t(Z) else Z
  labels <- if (cols) vapply(cont, function(v) v$name, "") else paste("Row", rows)
  ni <- nrow(items)
  dm <- switch(p$distance %||% "euclidean",
    manhattan = as.matrix(dist(items, method = "manhattan")),
    minkowski = as.matrix(dist(items, method = "minkowski", p = 3)),
    pearson = pmax(1 - stats::cor(t(items)), 0),
    cosine = { nr <- sqrt(rowSums(items^2)); pmax(1 - (items %*% t(items)) / outer(nr, nr), 0) },
    as.matrix(dist(items)))
  diag(dm) <- 0
  # Documented refusal: a correlation or cosine distance of a constant (or zero) item.
  if (any(!is.finite(dm))) stop("distance undefined between some items")
  d <- stats::as.dist(dm)
  link <- p$linkage %||% "ward"
  h <- switch(link,
    complete = hclust(d, "complete"), single = hclust(d, "single"), simple_average = hclust(d, "mcquitty"),
    group_average = hclust(d, "average"), ward = hclust(d, "ward.D2"),
    centroid = { hh <- hclust(d^2, "centroid"); hh$height <- sqrt(pmax(hh$height, 0)); hh },
    median = { hh <- hclust(d^2, "median"); hh$height <- sqrt(pmax(hh$height, 0)); hh })
  v <- list(n_items = ni)
  coph <- stats::cophenetic(h)
  v$coph <- stats::cor(as.vector(d), as.vector(coph))
  hs <- sort(h$height)
  for (i in seq_along(hs)) v[[sprintf("h.%d", i - 1)]] <- hs[i]
  # Partition after the first n - k merges (documented), clusters numbered by their first item.
  k <- min(max(as.integer(p$k %||% 3), 1), ni)
  group <- seq_len(ni); members <- list()
  for (s in seq_len(ni - k)) {
    side <- function(e) if (e < 0) -e else members[[e]]
    mem <- c(side(h$merge[s, 1]), side(h$merge[s, 2]))
    members[[s]] <- mem
    group[mem] <- min(group[mem])
  }
  canon <- match(group, unique(group)) - 1
  for (i in seq_len(ni)) v[[paste0("memb.", labels[i])]] <- canon[i]
  sz <- sort(as.vector(table(canon)), decreasing = TRUE)
  for (i in seq_along(sz)) v[[sprintf("size.%d", i - 1)]] <- sz[i]
  v
}

# ------------------------------------------------------------------------------- k-means

ref_kmeans <- function(case) {
  p <- case$params; vars <- case$table$vars
  cont <- Filter(function(v) !length(v$labels), vars)
  n <- max(vapply(cont, function(v) length(v$values), 0L))
  X <- sapply(cont, function(v) { z <- col_values(v$values); c(z, rep(NA_real_, n - length(z))) })
  if (!is.matrix(X)) X <- matrix(X, nrow = n)
  rows <- which(stats::complete.cases(X))
  if (length(rows) < 2) stop("at least two complete rows are needed")
  Z <- X[rows, , drop = FALSE]
  scaling <- p$scaling %||% "standardize"
  for (j in seq_len(ncol(Z))) {
    z <- Z[, j]; sh <- z[1]; zs <- z - sh; m <- mean(zs); s <- sd(zs)
    Z[, j] <- switch(scaling, standardize = if (isTRUE(s > 0)) (zs - m) / s else 0, center = zs - m, z)
  }
  ni <- nrow(Z); k <- min(max(as.integer(p$k %||% 3), 1), ni)
  algo <- switch(p$algorithm %||% "hartigan", lloyd = "Lloyd", macqueen = "MacQueen", "Hartigan-Wong")
  fit <- function(seed) { set.seed(seed); suppressWarnings(stats::kmeans(Z, centers = k, nstart = 100, iter.max = 100, algorithm = algo)) }
  f1 <- fit(1); f2 <- fit(2)
  W1 <- f1$tot.withinss; W2 <- f2$tot.withinss
  # Compared only when the partition minimizing W is reached from every series of starts.
  if (abs(W1 - W2) > 1e-9 * max(W1, W2) + 1e-300) unsupported("several local minima of the within-group sum of squares")
  cl <- match(f1$cluster, unique(f1$cluster))  # numbered by first item in table order
  labels <- paste("Row", rows)
  cent <- t(sapply(seq_len(k), function(c) colMeans(Z[cl == c, , drop = FALSE])))
  if (ncol(Z) == 1) cent <- matrix(cent, ncol = 1)
  wss <- vapply(seq_len(k), function(c) sum(sweep(Z[cl == c, , drop = FALSE], 2, cent[c, ])^2), 0)
  grand <- colMeans(Z); total <- sum(sweep(Z, 2, grand)^2)
  v <- list(twss = sum(wss), bss = total - sum(wss))
  D <- as.matrix(dist(Z))
  sil <- vapply(seq_len(ni), function(i) {
    own <- cl[i]; same <- setdiff(which(cl == own), i)
    if (!length(same)) return(0)
    a <- mean(D[i, same])
    others <- setdiff(unique(cl), own)
    if (!length(others)) return(0)
    b <- min(vapply(others, function(c) mean(D[i, cl == c]), 0))
    (b - a) / max(a, b)
  }, 0)
  v$sil <- if (k > 1) mean(sil) else NaN
  for (i in seq_len(ni)) {
    v[[paste0("memb.", labels[i])]] <- cl[i] - 1; v[[paste0("silh.", labels[i])]] <- sil[i]
    v[[paste0("dist.", labels[i])]] <- sqrt(sum((Z[i, ] - cent[cl[i], ])^2))
  }
  for (c in seq_len(k)) {
    v[[sprintf("size.%d", c - 1)]] <- sum(cl == c); v[[sprintf("wss.%d", c - 1)]] <- wss[c]
    for (j in seq_len(ncol(Z))) v[[sprintf("centroid.%d.%d", c - 1, j - 1)]] <- cent[c, j]
  }
  v
}

# ------------------------------------------------------------------------------- spline / lowess, plot_function, simulations

linear_interp_doc <- function(xs, ys, t) {
  n <- length(xs)
  if (n == 0) return(NaN)
  if (n == 1) return(ys[1])
  k <- sum(xs <= t)
  i <- if (k == 0L) 1L else if (k >= n) n - 1L else k
  x0 <- xs[i]; x1 <- xs[i + 1L]
  if (x1 == x0) ys[i] else ys[i] + (ys[i + 1L] - ys[i]) * (t - x0) / (x1 - x0)
}

akima_doc <- function(x, y, at) {
  n <- length(x)
  if (n < 3) return(vapply(at, function(v) linear_interp_doc(x, y, v), 0))
  if (any(diff(x) <= 0)) stop("X values must be strictly increasing")
  s <- diff(y) / diff(x)
  s0 <- 2 * s[1] - s[2]; sm1 <- 2 * s0 - s[1]
  sn <- 2 * s[n - 1] - s[n - 2]; sn1 <- 2 * sn - s[n - 1]
  s <- c(sm1, s0, s, sn, sn1)
  t <- vapply(seq_len(n), function(i) {
    m1 <- s[i]; m2 <- s[i + 1]; m3 <- s[i + 2]; m4 <- s[i + 3]
    w1 <- abs(m4 - m3); w2 <- abs(m2 - m1)
    if (w1 + w2 < 1e-300) 0.5 * (m2 + m3) else (w1 * m2 + w2 * m3) / (w1 + w2)
  }, 0)
  vapply(at, function(v) {
    k <- sum(x <= v)
    i <- if (k == 0L) 1L else if (k >= n) n - 1L else k
    h <- x[i + 1] - x[i]; d <- (y[i + 1] - y[i]) / h; u <- v - x[i]
    c2 <- (3 * d - 2 * t[i] - t[i + 1]) / h
    c3 <- (t[i] + t[i + 1] - 2 * d) / (h * h)
    y[i] + t[i] * u + c2 * u^2 + c3 * u^3
  }, 0)
}

lowess_doc <- function(x, y, frac, iterations = 3L) {
  n <- length(x); if (n < 3) return(y)
  y_scale <- max(diff(range(y)), max(abs(y)), 1)
  r <- min(n, max(2L, as.integer(ceiling(frac * n))))
  robust <- rep(1, n); fitted <- numeric(n)
  for (it in 0:iterations) {
    for (i in seq_len(n)) {
      d <- abs(x - x[i])
      h <- max(sort(d)[r], 1e-300)
      u <- d / h
      w <- ifelse(u < 1, (1 - u^3)^3 * robust, 0)
      dx <- x - x[i]; dy <- y - y[i]
      sw <- sum(w); swx <- sum(w * dx); swy <- sum(w * dy)
      swxx <- sum(w * dx * dx); swxy <- sum(w * dx * dy)
      den <- sw * swxx - swx * swx
      fitted[i] <- if (abs(den) > 1e-12 * sw * max(swxx, 1e-300)) {
        b <- (sw * swxy - swx * swy) / den; a <- (swy - b * swx) / sw; y[i] + a
      } else if (sw > 0) y[i] + swy / sw else y[i]
    }
    if (it == iterations) break
    res <- abs(y - fitted)
    s <- sort(res)[floor(n / 2) + 1L]
    if (s <= 1e-12 * y_scale) break
    u <- res / (6 * s)
    robust <- ifelse(u < 1, (1 - u^2)^2, 0)
  }
  fitted
}

# Documented: least-squares cubic spline, knots at the quantiles of X. On X brought to 0-1, a
# knot closer than 1e-9 to another or to an end does not count. When the X values do not
# determine the curve (Schoenberg-Whitney conditions: an X value of its own where each B-spline
# is not zero), the outermost knots are left out: the largest, then the smallest, and so on.
reg_spline_doc <- function(x, y, knots, grid) {
  n <- length(x); if (n < knots + 4L) stop("too few points for this number of knots")
  a <- min(x); w <- max(x) - a; if (!(w > 0)) w <- 1
  u <- sort((x - a) / w); d <- u[c(TRUE, diff(u) > 1e-9)]; p <- min(3L, length(d) - 1L)
  inner <- numeric(0)
  if (p == 3L) for (k in seq_len(knots)) {
    q <- as.numeric(stats::quantile(u, k / (knots + 1), type = 6))
    if (q - max(0, inner) > 1e-9 && 1 - q > 1e-9) inner <- c(inner, q)
  }
  with_ends <- function(inner) c(rep(0, p + 1L), inner, rep(1, p + 1L))
  determined <- function(t) {
    m <- length(t) - p - 1L; v <- -1
    for (j in seq_len(m)) {
      free <- d[d > v & (j == 1L | d > t[j] + 1e-9)]
      if (!length(free)) return(FALSE)
      v <- free[1L]
      if (j < m && v >= t[j + p + 1L] - 1e-9) return(FALSE)
    }
    TRUE
  }
  largest <- TRUE
  while (!determined(with_ends(inner))) {
    inner <- if (largest) inner[-length(inner)] else inner[-1L]
    largest <- !largest
  }
  design <- function(v) {
    if (p == 0L) return(matrix(1, length(v), 1L))
    splines::splineDesign(with_ends(inner), pmin((v - a) / w, 1), ord = p + 1L)
  }
  as.numeric(design(grid) %*% qr.coef(qr(design(x), tol = 0), y))
}

ref_spline <- function(case) {
  p <- case$params; Tb <- proc_input(case)
  method <- p$method %||% "cubic"
  smoothing <- method %in% c("lowess", "smoothing")
  n_pts <- max(10L, min(5000L, as.integer(p$points %||% 200L)))
  curves <- list(); failure <- NULL
  for (d in seq_along(Tb$mats)) {
    m <- Tb$mats[[d]]
    xs <- numeric(0); ys <- numeric(0)
    for (r in seq_len(Tb$nr)) {
      xv <- Tb$x[r]; if (is.na(xv)) next
      if (smoothing) {
        vals <- m[r, ]; vals <- vals[!is.na(vals)]
        if (length(vals)) { xs <- c(xs, rep(xv, length(vals))); ys <- c(ys, vals) }
      } else {
        yv <- proc_row_value(Tb, m, r)
        if (!is.na(yv)) { xs <- c(xs, xv); ys <- c(ys, yv) }
      }
    }
    o <- order(xs, method = "radix"); xs <- xs[o]; ys <- ys[o]
    if (!smoothing && length(xs)) {
      ux <- unique(xs)
      uy <- vapply(ux, function(u) mean(ys[xs == u]), 0)
      xs <- ux; ys <- uy
    }
    if (length(xs) < 2) next
    grid <- seq(xs[1], xs[length(xs)], length.out = n_pts)
    vals <- tryCatch(switch(method,
      akima = akima_doc(xs, ys, grid),
      smoothing = reg_spline_doc(xs, ys, as.integer(p$knots %||% 4L), grid),
      lowess = {
        sm <- lowess_doc(xs, ys, as.numeric(p$smoothing %||% 0.33), 3L)
        vapply(grid, function(v) linear_interp_doc(xs, sm, v), 0)
      },
      segments = vapply(grid, function(v) linear_interp_doc(xs, ys, v), 0),
      {
        if (length(xs) == 2L) stats::approx(xs, ys, xout = grid, rule = 2)$y
        else stats::splinefun(xs, ys, method = "natural")(grid)
      }), error = function(e) { failure <<- conditionMessage(e); NULL })
    if (!is.null(vals)) curves[[length(curves) + 1L]] <- list(grid = grid, values = vals)
  }
  if (!length(curves) && !is.null(failure)) stop(failure)
  lo <- min(vapply(curves, function(c) c$grid[1], 0))
  hi <- max(vapply(curves, function(c) c$grid[length(c$grid)], 0))
  xc <- seq(lo, hi, length.out = n_pts)
  mats <- lapply(curves, function(c) {
    a <- c$grid[1]; b <- c$grid[length(c$grid)]
    tol <- 1e-12 * max(abs(b - a), 1)
    col <- vapply(xc, function(x) {
      if (x >= a - tol && x <= b + tol) linear_interp_doc(c$grid, c$values, min(max(x, a), b))
      else NA_real_
    }, 0)
    matrix(col, ncol = 1)
  })
  proc_output(list(), mats, xc)
}

parse_kv_params <- function(txt) {
  out <- list()
  for (line in strsplit(txt %||% "", "\n", fixed = TRUE)[[1]]) {
    if (!grepl("=", line, fixed = TRUE)) next
    parts <- strsplit(line, "=", fixed = TRUE)[[1]]
    k <- trimws(parts[1]); v <- suppressWarnings(as.numeric(trimws(parts[2])))
    if (nzchar(k) && is.finite(v)) out[[tolower(k)]] <- v
  }
  out
}

eval_known_eq <- function(eq, custom, kv, x) {
  g <- function(name) kv[[tolower(name)]] %||% 1
  if (nzchar(custom %||% "")) {
    return(g("A") * exp(-g("B") * x^2) + cos(x))
  }
  switch(eq,
    "Gaussian peak" = g("Amplitude") * exp(-0.5 * ((x - g("Mean")) / g("SD"))^2),
    "Exponential decay, one phase" = (g("Y0") - g("Plateau")) * exp(-g("K") * x) + g("Plateau"),
    "Michaelis-Menten" = g("Vmax") * x / (g("Km") + x),
    "Polynomial, degree 2" = g("B0") + g("B1") * x + g("B2") * x^2,
    "Lorentzian peak" = g("Amplitude") / (1 + ((x - g("Center")) / g("Width"))^2),
    "Sine wave" = g("Amplitude") * sin((2 * pi * x / g("Wavelength")) + g("PhaseShift")),
    stop(paste("unsupported equation:", eq)))
}

ref_plot_function <- function(case) {
  p <- case$params
  eq <- p$equation %||% "Gaussian peak"; custom <- p$custom_equation %||% ""
  kv <- parse_kv_params(p$values %||% "")
  a <- as.numeric(p$x_start %||% -5); b <- as.numeric(p$x_end %||% 5)
  n <- max(2L, min(10000L, as.integer(p$segments %||% 200L)))
  xs <- a + (b - a) * (0:n) / n
  fp <- trimws(p$family_param %||% "")
  fv <- suppressWarnings(as.numeric(trimws(strsplit(p$family_values %||% "", "[,;]")[[1]])))
  fv <- fv[is.finite(fv)]
  runs <- if (nzchar(fp) && length(fv)) {
    lapply(fv, function(v) { k2 <- kv; k2[[tolower(fp)]] <- v; k2 })
  } else list(kv)
  deriv <- p$derivative %||% "none"
  mats <- list()
  for (rkv in runs) {
    ys <- eval_known_eq(eq, custom, rkv, xs)
    mats[[length(mats) + 1L]] <- matrix(ys, ncol = 1)
    if (deriv != "none") {
      ex <- switch(deriv,
        d1 = deriv_doc(xs, ys),
        d2 = deriv_doc(xs, deriv_doc(xs, ys)),
        integral = {
          acc <- 0; out <- numeric(length(xs))
          for (i in seq_along(xs)) { if (i > 1L) acc <- acc + 0.5 * (xs[i] - xs[i - 1L]) * (ys[i] + ys[i - 1L]); out[i] <- acc }
          out
        }, numeric(0))
      mats[[length(mats) + 1L]] <- matrix(ex, ncol = 1)
    }
  }
  proc_output(list(), mats, xs)
}

sim_dist_targets <- function(err, mu, sd_p, df_p, n) {
  if (err == "cauchy") {
    # Asymptotic SE of median is pi*s/(2*sqrt(n)), SE of IQR is ~3.1*s/sqrt(n)
    return(list(med = mu, iqr = 2 * sd_p,
                tol_med = 6 * (pi * sd_p / 2) / sqrt(n),
                tol_iqr = 6 * (3.5 * sd_p) / sqrt(n)))
  }
  if (err == "gaussian") {
    return(list(mean = mu, sd = sd_p, tol_mean = 6 * sd_p / sqrt(n), tol_sd = 6 * sd_p / sqrt(2 * n)))
  }
  if (err == "relative") {
    s <- abs(mu) * sd_p / 100
    return(list(mean = mu, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s / sqrt(2 * n)))
  }
  if (err == "double") {
    # 95% N(0, sd^2) + 5% N(0, (10*sd)^2): var = 5.95*sd^2, E[Z^4] = (0.95 + 0.05*10^4)*3*sd^4
    v <- 5.95 * sd_p^2; s <- sqrt(v)
    kurt <- 3 * (0.95 + 500) / (5.95^2)
    return(list(mean = mu, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s * sqrt(kurt / (4 * n))))
  }
  if (err == "poisson") {
    lam <- max(mu, 0); s <- sqrt(lam)
    kurt <- 3 + if (lam > 0) 1 / lam else 0
    return(list(mean = lam, sd = s, tol_mean = 6 * s / sqrt(n), tol_sd = 6 * s * sqrt(kurt / (4 * n))))
  }
  if (err == "t") {
    # A single extreme draw can move the SD of the sample by more than 6 SE (its law is far
    # from normal): the spread is compared through the interquartile range and the share of
    # values farther than 3 scales from the center, whose laws are close to normal.
    s <- sd_p * sqrt(df_p / (df_p - 2)); q <- qt(0.75, df_p); far <- 2 * pt(-3, df_p)
    return(list(mean = mu, iqr = 2 * q * sd_p, far = far,
                tol_mean = 6 * s / sqrt(n), tol_iqr = 6 * sd_p / (2 * dt(q, df_p) * sqrt(n)),
                tol_far = 6 * sqrt(far * (1 - far) / n)))
  }
  stop(paste("unknown error distribution:", err))
}

# Expected values of a simulated sample and their tolerances, with the names of the results.
put_dist_targets <- function(v, tg, prefix, idx) {
  for (nm in grep("^tol_", names(tg), value = TRUE, invert = TRUE)) {
    key <- sprintf("%s%s.%d", prefix, nm, idx)
    v[[key]] <- tg[[nm]]; v[[paste0("__abs_tol.", key)]] <- tg[[paste0("tol_", nm)]]
  }
  v
}

ref_sim_xy <- function(case) {
  p <- case$params
  eq <- p$equation %||% "Exponential decay, one phase"
  kv <- parse_kv_params(p$values %||% "")
  xs <- as.numeric(p$x_start %||% 0) + as.numeric(p$x_step %||% 1) * (0:(as.integer(p$x_count %||% 10L) - 1L))
  ys <- eval_known_eq(eq, p$custom_equation %||% "", kv, xs)
  err <- p$error %||% "gaussian"; reps <- as.integer(p$replicates %||% 1L)
  if (err == "none") {
    n_sets <- as.integer(p$datasets %||% 1L)
    mats <- lapply(seq_len(n_sets), function(d) matrix(rep(ys, reps), nrow = length(xs), ncol = reps))
    return(proc_output(list(), mats, xs))
  }
  sd_p <- as.numeric(p$sd %||% 1); df_p <- as.numeric(p$df %||% 5)
  v <- list(nrows = length(xs))
  for (i in seq_along(xs)) {
    idx <- i - 1L
    v[[sprintf("x.%d", idx)]] <- xs[i]
    v[[sprintf("row_n.%d", idx)]] <- reps
    v <- put_dist_targets(v, sim_dist_targets(err, ys[i], sd_p, df_p, reps), "row_", idx)
  }
  v
}

ref_sim_column <- function(case) {
  p <- case$params
  k <- as.integer(p$datasets %||% 3L); n <- as.integer(p$n %||% 10L)
  means <- as.numeric(trimws(strsplit(p$means %||% "10", ",")[[1]]))
  err <- p$error %||% "gaussian"
  if (err == "none") {
    mats <- lapply(seq_len(k), function(d) matrix(rep(means[(d - 1L) %% length(means) + 1L], n), ncol = 1))
    return(proc_output(list(), mats, NULL))
  }
  sd_p <- as.numeric(p$sd %||% 1); df_p <- as.numeric(p$df %||% 5)
  v <- list(ndatasets = k)
  for (d in seq_len(k)) {
    idx <- d - 1L; mu <- means[(d - 1L) %% length(means) + 1L]
    v[[sprintf("n.%d", idx)]] <- n
    v <- put_dist_targets(v, sim_dist_targets(err, mu, sd_p, df_p, n), "", idx)
  }
  v
}

ref_sim_contingency <- function(case) {
  p <- case$params
  design <- p$design %||% "prospective"
  n1 <- as.numeric(p$n1 %||% 100); n2 <- as.numeric(p$n2 %||% 100)
  p1 <- as.numeric(p$p1 %||% 0.3); p2 <- as.numeric(p$p2 %||% 0.15)
  pr1 <- as.numeric(p$p_row1 %||% 0.5)
  total <- n1 + n2
  v <- list(total = total)
  if (design == "case_control") {
    v$col1 <- n1; v$col2 <- n2
    v$p1_hat <- p1; v[["__abs_tol.p1_hat"]] <- 6 * sqrt(p1 * (1 - p1) / n1)
    v$p2_hat <- p2; v[["__abs_tol.p2_hat"]] <- 6 * sqrt(p2 * (1 - p2) / n2)
  } else if (design == "cross_sectional") {
    v$p_row1_hat <- pr1; v[["__abs_tol.p_row1_hat"]] <- 6 * sqrt(pr1 * (1 - pr1) / total)
    v$p1_hat <- p1; v[["__abs_tol.p1_hat"]] <- 6 * sqrt(p1 * (1 - p1) / (total * pr1))
    v$p2_hat <- p2; v[["__abs_tol.p2_hat"]] <- 6 * sqrt(p2 * (1 - p2) / (total * (1 - pr1)))
  } else {
    v$row1 <- n1; v$row2 <- n2
    v$p1_hat <- p1; v[["__abs_tol.p1_hat"]] <- 6 * sqrt(p1 * (1 - p1) / n1)
    v$p2_hat <- p2; v[["__abs_tol.p2_hat"]] <- 6 * sqrt(p2 * (1 - p2) / n2)
  }
  v
}

ref_monte_carlo <- function(case) {
  p <- case$params
  N <- as.integer(p$simulations %||% 600L)
  alpha <- as.numeric(p$hit_threshold %||% 0.05)
  v <- list(completed = N, failed = 0, evaluated = N)
  if ((p$sim_analysis %||% "sim_column") == "sim_contingency") {
    n1 <- as.numeric(p$sim_n1 %||% 80); p1 <- as.numeric(p$sim_p1 %||% 0.25); p2 <- as.numeric(p$sim_p2 %||% 0.45)
    pw <- if (abs(p1 - p2) < 1e-12) alpha else stats::power.prop.test(n = n1, p1 = p1, p2 = p2, sig.level = alpha)$power
    v$hit_prop <- pw
    v[["__abs_tol.hit_prop"]] <- 6 * sqrt(max(pw * (1 - pw), 0.02) / N) + 0.02
  } else {
    means <- as.numeric(trimws(strsplit(p$sim_means %||% "10, 11", ",")[[1]]))
    n <- as.numeric(p$sim_n %||% 16); sd_p <- as.numeric(p$sim_sd %||% 2)
    delta <- means[2] - means[1]
    pw <- if (abs(delta) < 1e-12) alpha else stats::power.t.test(n = n, delta = abs(delta), sd = sd_p, sig.level = alpha, type = "two.sample")$power
    v$hit_prop <- pw
    v[["__abs_tol.hit_prop"]] <- 6 * sqrt(max(pw * (1 - pw), 0.02) / N)
    v$diff_mean <- delta
    v[["__abs_tol.diff_mean"]] <- 6 * sd_p * sqrt(2 / n) / sqrt(N)
  }
  v
}

ref_roc_compare <- function(case) {
  p <- case$params
  paired <- (p$design %||% "paired") != "unpaired"
  dir_opt <- p$direction %||% "higher"
  corr <- p$correction %||% "holm"
  conf <- conf_of(p)
  vars <- case$table$vars
  outcome_idx <- as.integer(p$outcome %||% 0L) + 1L
  y_raw <- col_values(vars[[outcome_idx]]$values)

  make_roc <- function(yv, xv) {
    # Always pass direction = "<" (negating xv when lower values indicate patients),
    # because pROC::roc.test() refuses DeLong and silently falls back to bootstrap
    # when two curves carry opposite direction flags.
    if (dir_opt == "lower") {
      pROC::roc(yv, -xv, levels = c(0, 1), direction = "<", quiet = TRUE)
    } else if (dir_opt == "auto") {
      r_hi <- pROC::roc(yv, xv, levels = c(0, 1), direction = "<", quiet = TRUE)
      if (as.numeric(pROC::auc(r_hi)) < 0.5 - 1e-12) {
        pROC::roc(yv, -xv, levels = c(0, 1), direction = "<", quiet = TRUE)
      } else {
        r_hi
      }
    } else {
      pROC::roc(yv, xv, levels = c(0, 1), direction = "<", quiet = TRUE)
    }
  }

  adjust_vec <- function(pv, method) {
    ok <- is.finite(pv)
    out <- rep(NaN, length(pv))
    if (!any(ok)) return(out)
    pv_ok <- pv[ok]; m <- length(pv_ok)
    if (method == "none") { out[ok] <- pv_ok; return(out) }
    if (method == "holm_sidak") {
      ord <- order(pv_ok); ps <- pv_ok[ord]
      adj <- cummax(1 - (1 - ps)^(m - seq_len(m) + 1))
      tmp <- numeric(m); tmp[ord] <- pmin(1, adj); out[ok] <- tmp
      return(out)
    }
    rmethod <- switch(method, bonferroni = "bonferroni", fdr_bh = "BH", "holm")
    out[ok] <- stats::p.adjust(pv_ok, method = rmethod)
    out
  }

  rocs <- list()
  if (paired) {
    m_idxs <- if (!is.null(p$markers) && length(p$markers) > 0L) {
      as.integer(unlist(p$markers)) + 1L
    } else {
      setdiff(seq_along(vars), outcome_idx)
    }
    xs <- lapply(m_idxs, function(idx) col_values(vars[[idx]]$values))
    ok <- !is.na(y_raw)
    for (xv in xs) ok <- ok & is.finite(xv)
    yv <- y_raw[ok]
    if (sum(yv == 0) == 0L || sum(yv == 1) == 0L) stop("both controls and patients are needed")
    rocs <- lapply(xs, function(xv) make_roc(yv, xv[ok]))
  } else {
    m_idx <- as.integer(p$marker %||% 1L) + 1L
    g_idx <- as.integer(p$group %||% 2L) + 1L
    x_raw <- col_values(vars[[m_idx]]$values)
    g_raw <- vapply(vars[[g_idx]]$labels, function(v) if (is.null(v)) NA_character_ else as.character(v), "")
    lvls <- unlist(vars[[g_idx]]$levels)
    ok <- !is.na(y_raw) & is.finite(x_raw) & !is.na(g_raw) & nzchar(g_raw)
    yv <- y_raw[ok]; xv <- x_raw[ok]; gv <- g_raw[ok]
    lvls <- lvls[lvls %in% gv]
    if (length(lvls) < 2L) stop("at least two groups are needed")
    for (lv in lvls) {
      sel <- gv == lv
      if (sum(yv[sel] == 0) == 0L || sum(yv[sel] == 1) == 0L) stop("each group needs both controls and patients")
      rocs[[length(rocs) + 1L]] <- make_roc(yv[sel], xv[sel])
    }
  }

  k <- length(rocs)
  v <- list()
  aucs <- numeric(k); vars_roc <- numeric(k)
  for (i in seq_len(k)) {
    r <- rocs[[i]]
    a <- as.numeric(pROC::auc(r))
    nc <- length(r$controls); np <- length(r$cases)
    vr <- if (nc >= 2L && np >= 2L) max(0, as.numeric(pROC::var(r))) else NaN
    se <- sqrt(vr)
    ci <- if (nc >= 2L && np >= 2L) as.numeric(pROC::ci.auc(r, conf.level = conf, method = "delong")) else c(NaN, a, NaN)
    aucs[i] <- a; vars_roc[i] <- vr
    v[[sprintf("auc.%d", i)]] <- a
    v[[sprintf("se.%d", i)]] <- se
    v[[sprintf("auc_ci_lo.%d", i)]] <- ci[1]
    v[[sprintf("auc_ci_hi.%d", i)]] <- ci[3]
    v[[sprintf("nc.%d", i)]] <- nc
    v[[sprintf("np.%d", i)]] <- np
  }

  raw_p <- numeric(0); pidx <- 0L
  for (i in seq_len(k - 1L)) {
    for (j in (i + 1L):k) {
      pidx <- pidx + 1L
      ri <- rocs[[i]]; rj <- rocs[[j]]
      diff <- aucs[i] - aucs[j]
      if (paired) {
        nc <- length(ri$controls); np <- length(ri$cases)
        if (nc < 2L || np < 2L) {
          se <- NaN; stat <- NaN; pv <- NaN; lo <- NaN; hi <- NaN
        } else {
          tt <- pROC::roc.test(ri, rj, method = "delong", paired = TRUE, conf.level = conf)
          cov_ij <- as.numeric(pROC::cov(ri, rj))
          var_d <- max(0, vars_roc[i] + vars_roc[j] - 2 * cov_ij)
          # Exact 0 when markers have identical placements (avoid 1e-17 cancellation).
          if (abs(diff) == 0 && var_d <= 1e-15 * max(vars_roc[i], vars_roc[j], 1e-30)) var_d <- 0
          se <- sqrt(var_d)
          stat <- as.numeric(tt$statistic)
          pv <- as.numeric(tt$p.value)
          if (se == 0) {
            if (diff == 0) { stat <- 0; pv <- 1; lo <- 0; hi <- 0 }
            else { stat <- sign(diff) * Inf; pv <- 0; lo <- diff; hi <- diff }
          } else {
            lo <- as.numeric(tt$conf.int[1]); hi <- as.numeric(tt$conf.int[2])
          }
        }
        v[[sprintf("diff.%d", pidx)]] <- diff
        v[[sprintf("pse.%d", pidx)]] <- se
        v[[sprintf("diff_ci_lo.%d", pidx)]] <- lo
        v[[sprintf("diff_ci_hi.%d", pidx)]] <- hi
        v[[sprintf("stat.%d", pidx)]] <- stat
        v[[sprintf("p.%d", pidx)]] <- pv
        raw_p <- c(raw_p, pv)
      } else {
        vi <- vars_roc[i]; vj <- vars_roc[j]
        if (!is.finite(vi) || !is.finite(vj)) {
          se <- NaN; stat <- NaN; df_w <- NaN; pv <- NaN; lo <- NaN; hi <- NaN
        } else if (vi + vj == 0) {
          se <- 0; stat <- if (diff == 0) NaN else sign(diff) * Inf
          df_w <- NaN; pv <- NaN; lo <- NaN; hi <- NaN
        } else {
          tt <- pROC::roc.test(ri, rj, method = "delong", paired = FALSE, conf.level = conf)
          se <- sqrt(vi + vj)
          stat <- as.numeric(tt$statistic)
          df_w <- as.numeric(tt$parameter)
          pv <- as.numeric(tt$p.value)
          tc <- stats::qt(0.5 + conf / 2, df_w)
          lo <- diff - tc * se; hi <- diff + tc * se
        }
        v[[sprintf("diff.%d", pidx)]] <- diff
        v[[sprintf("pse.%d", pidx)]] <- se
        v[[sprintf("diff_ci_lo.%d", pidx)]] <- lo
        v[[sprintf("diff_ci_hi.%d", pidx)]] <- hi
        v[[sprintf("stat.%d", pidx)]] <- stat
        v[[sprintf("df.%d", pidx)]] <- df_w
        v[[sprintf("p.%d", pidx)]] <- pv
        raw_p <- c(raw_p, pv)
      }
    }
  }
  adj_p <- adjust_vec(raw_p, corr)
  for (idx in seq_along(adj_p)) v[[sprintf("p_adj.%d", idx)]] <- adj_p[idx]

  if (k >= 3L) {
    q <- k - 1L
    diffs <- vapply(2:k, function(r) aucs[1] - aucs[r], numeric(1))
    S <- matrix(0, k, k)
    if (paired) {
      for (a in seq_len(k)) for (b in a:k) {
        val <- if (length(rocs[[1]]$controls) >= 2L && length(rocs[[1]]$cases) >= 2L) {
          if (a == b) vars_roc[a] else as.numeric(pROC::cov(rocs[[a]], rocs[[b]]))
        } else NaN
        S[a, b] <- val; S[b, a] <- val
      }
    } else {
      diag(S) <- vars_roc
    }
    L <- cbind(rep(1, q), -diag(1, q))
    C <- L %*% S %*% t(L)
    if (any(!is.finite(C)) || any(!is.finite(diffs))) {
      v$global_chi2 <- NaN; v$global_df <- q; v$global_p <- NaN
    } else {
      eig <- eigen(0.5 * (C + t(C)), symmetric = TRUE)
      tol <- 1e-12 * max(max(eig$values), 1e-30)
      proj <- as.vector(crossprod(eig$vectors, diffs))
      keep <- eig$values > tol
      if (any(!keep & abs(proj) > 1e-12)) {
        v$global_chi2 <- Inf; v$global_df <- q; v$global_p <- 0
      } else if (sum(keep) == 0L) {
        v$global_chi2 <- 0; v$global_df <- 0L; v$global_p <- 1
      } else {
        chi2 <- sum(proj[keep]^2 / eig$values[keep])
        df_g <- sum(keep)
        v$global_chi2 <- chi2; v$global_df <- df_g
        v$global_p <- stats::pchisq(chi2, df_g, lower.tail = FALSE)
      }
    }
  }
  v
}

# ------------------------------------------------------------------------------- Cronbach's alpha & McDonald's omega

# One-factor model: loadings and gradient of the discrepancy for given uniquenesses.
one_factor <- function(R, psi) {
  e <- eigen(R / sqrt(outer(psi, psi)), symmetric = TRUE)
  lambda <- sqrt(max(e$values[1] - 1, 0)) * sqrt(psi) * e$vectors[, 1]
  list(lambda = lambda, grad = (psi + lambda^2 - 1) / psi^2)
}

# factanal stops when the likelihood no longer changes, which leaves errors of about 1e-7 on the
# uniquenesses, and more on an omega close to 0. Newton steps on the gradient give the last digits.
finish_one_factor <- function(R, psi, lower = 0.005) {
  free_of <- function(u, g) which(!(u <= lower + 1e-9 & g > 0) & !(u >= 1 - 1e-9 & g < 0))
  size <- function(u) { g <- one_factor(R, u)$grad; max(0, abs(g[free_of(u, g)])) }
  for (it in 1:10) {
    g <- one_factor(R, psi)$grad; free <- free_of(psi, g)
    if (length(free) == 0L || max(abs(g[free])) < 1e-13) break
    H <- sapply(free, function(j) {
      up <- psi; up[j] <- up[j] + 1e-5; down <- psi; down[j] <- down[j] - 1e-5
      (one_factor(R, up)$grad[free] - one_factor(R, down)$grad[free]) / 2e-5
    })
    step <- tryCatch(solve(matrix(H, length(free)), g[free]), error = function(e) NULL)
    if (is.null(step)) break
    cand <- psi; cand[free] <- psi[free] - step
    if (any(cand < lower | cand > 1) || size(cand) >= size(psi)) break
    psi <- cand
  }
  psi
}

ref_cronbach <- function(case) {
  p <- case$params; conf <- conf_of(p)
  auto_rev <- identical(p$reverse, "auto")
  vars <- case$table$vars
  k <- length(vars)
  if (k < 2L) stop("reliability analysis needs at least 2 items")
  names_v <- vapply(vars, function(v) v$name, "")
  M <- do.call(cbind, lapply(vars, function(v) col_values(v$values)))
  colnames(M) <- names_v
  ok <- stats::complete.cases(M)
  X <- M[ok, , drop = FALSE]
  n <- nrow(X)
  if (n < 3L) stop("at least 3 complete respondents are needed")
  # Shift each column by its first row before computing variance/correlation (guards 1e9 offsets).
  Xshift <- sweep(X, 2, X[1, ], "-")
  sds0 <- apply(Xshift, 2, sd)
  if (any(!is.finite(sds0) | sds0 == 0)) stop("every item must vary (zero-variance item found)")

  if (auto_rev) {
    R0 <- cor(Xshift)
    v1 <- eigen(R0, symmetric = TRUE)$vectors[, 1]
    s1 <- sum(v1)
    if (s1 < 0 || (s1 == 0 && v1[which(v1 != 0)[1]] < 0)) v1 <- -v1
    for (j in seq_len(k)) {
      if (v1[j] < 0) Xshift[, j] <- -Xshift[, j]
    }
  }

  tot <- rowSums(Xshift)
  if (sd(tot) == 0) stop("the total score has zero variance")
  # Independent external reference: psych::alpha + DescTools::CronbachAlpha.
  pa <- suppressMessages(suppressWarnings(psych::alpha(Xshift, check.keys = FALSE, warnings = FALSE)))
  alpha_raw <- as.numeric(pa$total$raw_alpha)
  alpha_std <- as.numeric(pa$total$std.alpha)
  # Exact Feldt CI via psych::alpha's feldt formula at requested confidence level.
  df1 <- n - 1; df2 <- (n - 1) * (k - 1); tp <- (1 - conf) / 2
  ci <- if (alpha_raw < 1) {
    c(1 - (1 - alpha_raw) * stats::qf(1 - tp, df1, df2),
      1 - (1 - alpha_raw) * stats::qf(tp, df1, df2))
  } else c(1, 1)

  v <- list(
    alpha_raw = alpha_raw,
    alpha_std = alpha_std,
    ci_lo = ci[1],
    ci_hi = ci[2],
    mean_r = as.numeric(pa$total$average_r),
    n = n,
    k = k
  )

  # McDonald's omega total via base R stats::factanal(factors = 1, lower = 0.005).
  R <- cor(Xshift); sds <- apply(Xshift, 2, sd)
  omega_raw <- NaN; omega_std <- NaN; fa_chi2 <- NaN; fa_p <- NaN
  if (k >= 3L) {
    ev <- eigen(R, symmetric = TRUE, only.values = TRUE)$values
    if (min(ev) > 1e-10 * max(ev)) {
      best_fa <- NULL
      try_fa <- function(st) {
        call_fa <- function(ctrl) {
          tryCatch(
            if (is.null(st)) stats::factanal(covmat = R, factors = 1, n.obs = n, lower = 0.005, control = ctrl)
            else stats::factanal(covmat = R, factors = 1, n.obs = n, lower = 0.005, start = matrix(st, k, 1), control = ctrl),
            error = function(e) NULL
          )
        }
        fa <- call_fa(list(opt = list(factr = 1e2)))
        if (is.null(fa)) fa <- call_fa(list())
        if (!is.null(fa) && (is.null(best_fa) || fa$criteria[1] < best_fa$criteria[1])) {
          best_fa <<- fa
        }
      }
      starts <- c(list(NULL, rep(0.5, k), rep(0.2, k)),
                  lapply(seq_len(k), function(j) { st <- rep(0.8, k); st[j] <- 0.05; st }))
      for (st in starts) try_fa(st)
      if (!is.null(best_fa)) {
        U <- finish_one_factor(R, as.numeric(best_fa$uniquenesses))
        L <- one_factor(R, U)$lambda
        if (sum(L * sds) < 0) L <- -L
        omega_std <- sum(L)^2 / (sum(L)^2 + sum(U))
        omega_raw <- sum(L * sds)^2 / (sum(L * sds)^2 + sum(U * sds^2))
        if (k >= 4L && n > k && !is.null(best_fa$STATISTIC)) {
          fa_chi2 <- as.numeric(best_fa$STATISTIC)
          fa_p <- as.numeric(best_fa$PVAL)
        }
      }
    }
  }
  v$omega_raw <- omega_raw; v$omega_std <- omega_std
  if (is.finite(fa_chi2)) { v$chi2 <- fa_chi2; v$p_fit <- fa_p }

  for (j in seq_len(k)) {
    nm <- names_v[j]
    v[[paste0("item_rest.", nm)]] <- as.numeric(pa$item.stats$r.drop[j])
    if (k > 2L) {
      v[[paste0("drop_raw.", nm)]] <- as.numeric(pa$alpha.drop$raw_alpha[j])
      v[[paste0("drop_std.", nm)]] <- as.numeric(pa$alpha.drop$std.alpha[j])
    } else {
      v[[paste0("drop_raw.", nm)]] <- NaN
      v[[paste0("drop_std.", nm)]] <- NaN
    }
  }
  v
}

# ------------------------------------------------------------------------------- Cochran's Q

ref_cochran_q <- function(case) {
  p <- case$params; conf <- conf_of(p)
  vars <- case$table$vars
  num_idx <- which(vapply(vars, function(vr) (vr$kind %||% "num") != "cat", logical(1)))
  if (length(num_idx) < 2L) stop("at least two binary columns required")
  names_v <- vapply(vars[num_idx], function(vr) vr$name, character(1))
  raw <- do.call(cbind, lapply(vars[num_idx], function(vr) {
    vapply(vr$values, function(x) if (is.null(x)) NA_real_ else as.numeric(x), numeric(1))
  }))
  ok <- apply(raw, 1, function(r) all(is.finite(r)))
  X <- raw[ok, , drop = FALSE]
  n <- nrow(X); k <- ncol(X)
  if (n < 2L) stop("at least two complete subjects required")
  if (any(X != 0 & X != 1)) stop("binary 0/1 values required")
  R <- rowSums(X)
  if (sum(R * (k - R)) <= 0) stop("all subjects have identical responses across all conditions")
  cq <- DescTools::CochranQTest(X)
  v <- list(
    q = as.numeric(cq$statistic),
    df = as.numeric(cq$parameter),
    p = as.numeric(cq$p.value),
    n = n,
    n_disc = sum(R > 0 & R < k)
  )
  C <- colSums(X)
  for (j in seq_len(k)) {
    nm <- names_v[j]
    pr <- prop_ci(C[j], n, conf, "wilson")
    v[[paste0("prop.", nm)]] <- pr[1]
    v[[paste0("prop_lo.", nm)]] <- pr[2]
    v[[paste0("prop_hi.", nm)]] <- pr[3]
  }
  if (isTRUE(p$pairwise %||% TRUE)) {
    pw_test <- p$pairwise_test %||% "exact"
    corr <- p$correction %||% "holm"
    pairs <- combn(seq_len(k), 2, simplify = FALSE)
    raw_p <- numeric(length(pairs))
    labels <- character(length(pairs))
    for (idx in seq_along(pairs)) {
      i <- pairs[[idx]][1]; j <- pairs[[idx]][2]
      b <- sum(X[, i] == 1 & X[, j] == 0)
      c_cnt <- sum(X[, i] == 0 & X[, j] == 1)
      disc <- b + c_cnt
      raw_p[idx] <- if (disc == 0) {
        1.0
      } else if (pw_test == "exact") {
        binom.test(b, disc, p = 0.5)$p.value
      } else if (pw_test == "chi_cc") {
        pchisq(max(0, abs(b - c_cnt) - 1)^2 / disc, 1, lower.tail = FALSE)
      } else {
        pchisq((b - c_cnt)^2 / disc, 1, lower.tail = FALSE)
      }
      labels[idx] <- paste0(names_v[i], " vs. ", names_v[j])
    }
    adj_p <- if (corr == "holm_sidak") {
      ord <- order(raw_p); m <- length(raw_p); out <- numeric(m); prev <- 0
      for (r in seq_len(m)) {
        val <- 1 - (1 - raw_p[ord[r]])^(m - r + 1)
        prev <- max(prev, min(1, val))
        out[ord[r]] <- prev
      }
      out
    } else {
      rm <- switch(corr, bonferroni = "bonferroni", fdr_bh = "BH", none = "none", "holm")
      p.adjust(raw_p, method = rm)
    }
    for (idx in seq_along(pairs)) {
      v[[paste0("pw_p.", labels[idx])]] <- raw_p[idx]
      v[[paste0("pw_padj.", labels[idx])]] <- adj_p[idx]
    }
  }
  v
}

# ------------------------------------------------------------------------------- Cochran-Mantel-Haenszel

ref_cmh <- function(case) {
  p <- case$params; conf <- conf_of(p)
  vars <- case$table$vars
  counts_mode <- !identical(p$layout %||% "counts", "raw")
  need <- if (counts_mode) 4L else 3L
  if (length(vars) < need) stop("not enough variables for CMH")
  si <- as.integer(p$stratum %||% 0L) + 1L
  ei <- as.integer(p$exposure %||% 1L) + 1L
  oi <- as.integer(p$outcome %||% 2L) + 1L
  ci <- if (counts_mode) as.integer(p$count %||% 3L) + 1L else NA_integer_

  read_cat <- function(vr) {
    if (length(vr$labels) > 0L) {
      vals <- vapply(vr$labels, function(x) if (is.null(x)) NA_character_ else as.character(x), character(1))
      lvls <- if (length(vr$levels) > 0L) as.character(vr$levels) else character(0)
      list(vals = vals, lvls = lvls, is_num = FALSE)
    } else {
      vals <- vapply(vr$values, function(x) if (is.null(x)) NA_character_ else as.character(x), character(1))
      list(vals = vals, lvls = character(0), is_num = TRUE)
    }
  }
  s_info <- read_cat(vars[[si]])
  e_info <- read_cat(vars[[ei]])
  o_info <- read_cat(vars[[oi]])
  n_rows <- max(length(s_info$vals), length(e_info$vals), length(o_info$vals))
  w_vals <- if (counts_mode) {
    vapply(vars[[ci]]$values, function(x) if (is.null(x)) NA_real_ else as.numeric(x), numeric(1))
  } else {
    rep(1, n_rows)
  }
  ok <- !is.na(s_info$vals) & nzchar(s_info$vals) &
        !is.na(e_info$vals) & nzchar(e_info$vals) &
        !is.na(o_info$vals) & nzchar(o_info$vals) & is.finite(w_vals)
  s_v <- s_info$vals[ok]; e_v <- e_info$vals[ok]; o_v <- o_info$vals[ok]; w_v <- w_vals[ok]
  if (length(w_v) == 0L) stop("no complete rows")
  if (any(w_v < 0 | w_v != floor(w_v))) stop("counts must be non-negative integers")

  ord_lvls <- function(info, obs) {
    lv <- unique(c(info$lvls[info$lvls %in% obs], obs))
    if (info$is_num) {
      nv <- suppressWarnings(as.numeric(lv))
      if (all(is.finite(nv))) lv <- lv[order(nv)]
    }
    lv
  }
  s_lvls <- ord_lvls(s_info, s_v)
  e_lvls <- ord_lvls(e_info, e_v)
  o_lvls <- ord_lvls(o_info, o_v)
  if (length(s_lvls) < 2L) stop("at least two strata required")
  if (length(e_lvls) != 2L || length(o_lvls) != 2L) stop("exposure and outcome must have 2 levels")

  K <- length(s_lvls)
  arr <- array(0, dim = c(2L, 2L, K), dimnames = list(e_lvls, o_lvls, s_lvls))
  for (idx in seq_along(w_v)) {
    a_i <- match(e_v[idx], e_lvls); b_i <- match(o_v[idx], o_lvls); c_i <- match(s_v[idx], s_lvls)
    arr[a_i, b_i, c_i] <- arr[a_i, b_i, c_i] + w_v[idx]
  }
  # Positive variance check matches Variance and mantelhaen.test.
  vars_k <- vapply(seq_len(K), function(k) {
    m <- arr[, , k]; n <- sum(m)
    if (n <= 1) return(0)
    (m[1, 1] + m[1, 2]) * (m[2, 1] + m[2, 2]) * (m[1, 1] + m[2, 1]) * (m[1, 2] + m[2, 2]) / (n^2 * (n - 1))
  }, numeric(1))
  if (sum(vars_k) <= 0) stop("no stratum has positive variance")

  use_cc <- isTRUE(p$continuity %||% TRUE)
  use_tarone <- isTRUE(p$tarone %||% TRUE)
  mh <- stats::mantelhaen.test(arr, correct = use_cc, conf.level = conf)
  # R's mantelhaen.test drops Yates' correction when |sum(a - E)| < 0.5 (creating a jump
  # discontinuity); Variance clamps max(0, |sum(a - E)| - 0.5) so chi-square stays monotone.
  delta_mh <- sum(vapply(seq_len(K), function(k) {
    m <- arr[, , k]; n <- sum(m)
    if (n <= 0) 0 else m[1, 1] - (m[1, 1] + m[1, 2]) * (m[1, 1] + m[2, 1]) / n
  }, numeric(1)))
  cmh_chi2 <- if (use_cc && abs(delta_mh) < 0.5) 0 else unname(mh$statistic)
  cmh_p <- if (use_cc && abs(delta_mh) < 0.5) 1 else mh$p.value

  z_crit <- stats::qnorm(0.5 + conf / 2)
  woolf <- function(m) {
    a <- m[1, 1]; b <- m[1, 2]; c <- m[2, 1]; d <- m[2, 2]
    if (a + b <= 0 || c + d <= 0 || a + c <= 0 || b + d <= 0) return(c(NaN, NaN, NaN))
    raw <- (a * d) / (b * c)
    if (a * b * c * d == 0) { a <- a + 0.5; b <- b + 0.5; c <- c + 0.5; d <- d + 0.5 }
    adj <- (a * d) / (b * c)
    se <- sqrt(1 / a + 1 / b + 1 / c + 1 / d)
    c(raw, exp(log(adj) - z_crit * se), exp(log(adj) + z_crit * se))
  }
  pooled <- apply(arr, c(1, 2), sum)
  cr <- woolf(pooled)
  common_or <- unname(mh$estimate)

  inf_idx <- which(vapply(seq_len(K), function(k) {
    m <- arr[, , k]
    (m[1, 1] + m[1, 2] > 0) && (m[2, 1] + m[2, 2] > 0) &&
      (m[1, 1] + m[2, 1] > 0) && (m[1, 2] + m[2, 2] > 0)
  }, logical(1)))

  v <- list(
    cmh_chi2 = cmh_chi2,
    cmh_p = cmh_p,
    common_or = common_or,
    common_or_ci_lo = mh$conf.int[1],
    common_or_ci_hi = mh$conf.int[2],
    crude_or = cr[1],
    crude_or_ci_lo = cr[2],
    crude_or_ci_hi = cr[3],
    n_total = sum(arr),
    n_strata = K,
    n_inf = length(inf_idx)
  )
  if (length(inf_idx) >= 2L && is.finite(common_or) && common_or > 0) {
    bd <- DescTools::BreslowDayTest(arr[, , inf_idx, drop = FALSE], correct = use_tarone)
    v$bd_chi2 <- unname(bd$statistic)
    v$bd_df <- unname(bd$parameter)
    v$bd_p <- bd$p.value
  }
  for (k in seq_len(K)) {
    w <- woolf(arr[, , k])
    nm <- s_lvls[k]
    v[[paste0("or.", nm)]] <- w[1]
    v[[paste0("or_lo.", nm)]] <- w[2]
    v[[paste0("or_hi.", nm)]] <- w[3]
  }
  v
}

REF <- list(descriptive = ref_descriptive, ttest = ref_ttest, one_sample = ref_one_sample, equivalence = ref_equivalence,
            anova1 = ref_anova1, anova2 = ref_anova2, correlation = ref_correlation, partial_corr = ref_partial_corr,
            linear = ref_linear, contingency = ref_contingency, survival = ref_survival,
            normality = ref_normality, mcnemar = ref_mcnemar, cochran_q = ref_cochran_q, cmh = ref_cmh, kappa = ref_kappa, fleiss_kappa = ref_fleiss_kappa, icc = ref_icc, ccc = ref_ccc, cronbach = ref_cronbach, bland_altman = ref_bland_altman,
            ancova = ref_ancova, deming = ref_deming, passing_bablok = ref_passing_bablok, roc = ref_roc, roc_compare = ref_roc_compare, logistic_simple = ref_logistic_simple,
            cox = ref_cox, multiple_logistic = ref_multiple_logistic,
            pca = ref_pca, nonlin = ref_nonlin, nested_t = ref_nested, nested_anova = ref_nested,
            fraction_total = ref_fraction_total, row_stats = ref_row_stats, outliers = ref_outliers,
            pstack = ref_pstack, compare_expected = ref_compare_expected, frequency = ref_frequency,
            auc = ref_auc, multiple_linear = ref_multiple_linear, anova3 = ref_anova3,
            multiple_t = ref_multiple_t, transform = ref_transform, transform_conc = ref_transform_conc,
            normalize = ref_normalize, baseline = ref_baseline, smooth = ref_smooth,
            interpolate = ref_interpolate, prune = ref_prune, transpose = ref_transpose,
            extract = ref_extract, select_transform = ref_select_transform, hclust = ref_hclust,
            kmeans = ref_kmeans, spline = ref_spline, plot_function = ref_plot_function,
            sim_xy = ref_sim_xy, sim_column = ref_sim_column, sim_contingency = ref_sim_contingency,
            monte_carlo = ref_monte_carlo)

process_line <- function(line) {
  case <- tryCatch(jsonlite::fromJSON(line, simplifyVector = TRUE, simplifyDataFrame = FALSE, simplifyMatrix = FALSE),
                   error = function(e) NULL)
  if (is.null(case)) return(out_line("?", "error", message = "cannot read the case"))
  f <- REF[[case$analysis]]
  if (is.null(f)) return(out_line(case$id, "unsupported", message = paste("no reference for", case$analysis)))
  res <- tryCatch(suppressWarnings(f(case)),
                  unsupported = function(e) structure(list(msg = conditionMessage(e)), class = "unsup"),
                  error = function(e) structure(list(msg = conditionMessage(e)), class = "err"))
  if (inherits(res, "unsup")) return(out_line(case$id, "unsupported", message = res$msg))
  if (inherits(res, "err")) return(out_line(case$id, "error", message = res$msg))
  out_line(case$id, "ok", res)
}

main <- function() {
  args <- commandArgs(trailingOnly = TRUE)
  files <- args[!startsWith(args, "--")]
  if (length(files) < 2) stop("usage: reference.R <cases.jsonl> <results.jsonl> [--jobs=N]")
  jobs <- 1L
  ja <- args[startsWith(args, "--jobs=")]
  if (length(ja)) jobs <- max(1L, as.integer(sub("--jobs=", "", ja[1])))
  load_packages()
  lines <- readLines(files[1], warn = FALSE, encoding = "UTF-8")
  lines <- lines[nzchar(trimws(lines))]
  t0 <- Sys.time()
  if (jobs > 1L && length(lines) > 50) {
    cl <- parallel::makeCluster(jobs)
    on.exit(parallel::stopCluster(cl))
    parallel::clusterExport(cl, ls(globalenv()), envir = globalenv())
    parallel::clusterEvalQ(cl, { local({ lib <- Sys.getenv("R_LIBS_USER"); if (nzchar(lib) && dir.exists(lib)) .libPaths(c(lib, .libPaths())) }); load_packages() })
    out <- unlist(parallel::parLapplyLB(cl, lines, process_line, chunk.size = 50))
  } else {
    out <- vapply(lines, process_line, "", USE.NAMES = FALSE)
  }
  con <- file(files[2], open = "w", encoding = "UTF-8")
  writeLines(out, con)
  close(con)
  versions <- vapply(PACKAGES, function(p) tryCatch(as.character(utils::packageVersion(p)), error = function(e) "absent"), "")
  message(sprintf("%d cases in %.1f s (%s; %s)", length(lines), as.numeric(difftime(Sys.time(), t0, units = "secs")),
                  R.version.string, paste(names(versions), versions, collapse = ", ")))
}

if (sys.nframe() == 0L) main()
