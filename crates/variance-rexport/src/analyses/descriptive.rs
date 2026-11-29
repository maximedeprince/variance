//! Descriptive statistics of each column.

use super::{CH_DESCRIBE, Ctx, column_values, need_raw_values, trim_rows};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_core::TableKind;

/// Rows of Variance's table: (label, key of the R function `describe()`).
fn plain_rows(cl: &str) -> Vec<(String, &'static str)> {
    vec![
        ("Number of values".into(), "n"),
        ("Minimum".into(), "min"),
        ("10% Percentile".into(), "p10"),
        ("25% Percentile".into(), "q1"),
        ("Median".into(), "median"),
        ("75% Percentile".into(), "q3"),
        ("90% Percentile".into(), "p90"),
        ("Maximum".into(), "max"),
        ("Range".into(), "range"),
        ("Mean".into(), "mean"),
        ("Std. Deviation".into(), "sd"),
        ("Standard error of the mean".into(), "sem"),
        (format!("Lower {cl} of mean"), "ci_mean_lo"),
        (format!("Upper {cl} of mean"), "ci_mean_hi"),
        ("Lower CI of median".into(), "ci_median_lo"),
        ("Upper CI of median".into(), "ci_median_hi"),
        ("Actual confidence level of median CI (%)".into(), "ci_median_level"),
        ("Coefficient of variation (%)".into(), "cv_pct"),
        ("Skewness".into(), "skew"),
        ("Kurtosis".into(), "kurt"),
        ("Geometric mean".into(), "geomean"),
        ("Geometric SD factor".into(), "geosd_factor"),
        ("Harmonic mean".into(), "harmmean"),
        ("Quadratic mean".into(), "quadmean"),
        ("Median absolute deviation".into(), "mad"),
        ("Sum".into(), "sum"),
    ]
}

/// Emits the R function `describe(x, conf)` matching Variance's descriptive formulas.
fn emit_describe_function(s: &mut Script) {
    s.section("Fonction de description", "Description function");
    s.note(
        "describe() calcule pour une colonne toutes les statistiques que Variance peut \
         afficher, avec ses méthodes :",
        "describe() computes for one column every statistic Variance can show, with its \
         methods:",
    );
    s.note(
        "- percentiles : méthode n° 6 de quantile(), qui interpole sur le rang (n + 1)p ;",
        "- percentiles: method 6 of quantile(), which interpolates at rank (n + 1)p;",
    );
    s.note(
        "- intervalle de la moyenne par la loi de Student ; intervalle de la médiane par les \
         statistiques d'ordre (loi binomiale), avec son niveau de confiance réel, car seuls \
         certains niveaux sont atteignables ;",
        "- interval of the mean from Student's distribution; interval of the median from the \
         order statistics (binomial distribution), with its actual confidence level, since \
         only some levels can be reached;",
    );
    s.note(
        "- asymétrie et aplatissement corrigés pour la taille de l'échantillon (la formule \
         des logiciels SAS et SPSS) ; les écarts sont pris à partir d'une valeur centrale, ce \
         qui garde tous leurs chiffres quand les valeurs sont grandes et proches ;",
        "- skewness and kurtosis corrected for the sample size (the formula of SAS and SPSS); \
         the deviations are taken from a central value, which keeps all their digits when the \
         values are large and close to each other;",
    );
    s.note(
        "- moyennes géométrique et harmonique (valeurs positives seulement) et quadratique, \
         avec l'intervalle de la moyenne des logarithmes, des inverses ou des carrés, ramené \
         dans les unités des données ; écart absolu médian sans facteur d'échelle.",
        "- geometric and harmonic means (positive values only) and quadratic mean, with the \
         interval of the mean of the logarithms, of the reciprocals or of the squares, brought \
         back to the units of the data; median absolute deviation without scale factor.",
    );
    let median_note = s
        .tr(
            "Médiane : statistiques d'ordre de rangs l et n − l + 1, l étant le plus grand rang\n  \
             # tel que P(B ≤ l − 1) ≤ alpha / 2 pour B ~ Binomiale(n, 1/2).",
            "Median: order statistics of ranks l and n − l + 1, l being the largest rank with\n  \
             # P(B ≤ l − 1) ≤ alpha / 2 for B ~ Binomial(n, 1/2).",
        )
        .to_string();
    s.code(&crate::rcode::fill(
        r"describe <- function(x, conf) {
  x <- sort(x[!is.na(x)])
  n <- length(x)
  q <- function(p) unname(quantile(x, p, type = 6))
  ci_t <- function(v) {
    if (length(v) < 2) return(c(NaN, NaN))
    h <- qt(0.5 + conf / 2, length(v) - 1) * sd(v) / sqrt(length(v))
    c(mean(v) - h, mean(v) + h)
  }
  # @median@
  med_lo <- NaN; med_hi <- NaN; med_level <- NaN
  if (n >= 2) {
    l <- 0
    for (cand in seq_len(n %/% 2)) {
      if (pbinom(cand - 1, n, 0.5) <= (1 - conf) / 2) l <- cand else break
    }
    if (l == 0) {
      med_lo <- x[1]; med_hi <- x[n]; med_level <- 1 - 2 * 0.5^n
    } else {
      med_lo <- x[l]; med_hi <- x[n - l + 1]; med_level <- 1 - 2 * pbinom(l - 1, n, 0.5)
    }
  }
  d <- x - x[ceiling(n / 2)]
  sdv <- if (n >= 2) sd(d) else NaN
  dc <- d - mean(d)
  m2 <- mean(dc^2); m3 <- mean(dc^3); m4 <- mean(dc^4)
  skew <- if (n >= 3 && is.finite(sdv) && sdv > 0) m3 / m2^1.5 * sqrt(n * (n - 1)) / (n - 2) else NaN
  kurt <- if (n >= 4 && is.finite(sdv) && sdv > 0)
    ((n + 1) * (m4 / m2^2 - 3) + 6) * (n - 1) / ((n - 2) * (n - 3)) else NaN
  ci_mean <- ci_t(x)
  geo <- c(NaN, NaN, NaN, NaN); harm <- c(NaN, NaN, NaN)
  if (n > 0 && x[1] > 0) {
    l <- log(x)
    geo <- c(exp(mean(l)), exp(if (n >= 2) sd(l) else NaN), exp(ci_t(l)))
    ch <- ci_t(1 / x)
    harm <- c(1 / mean(1 / x), if (is.finite(ch[1]) && ch[1] > 0) 1 / rev(ch) else c(NaN, NaN))
  }
  cq <- ci_t(x^2)
  c(n = n, min = x[1], p10 = q(0.10), q1 = q(0.25), median = median(x), q3 = q(0.75),
    p90 = q(0.90), max = x[n], range = x[n] - x[1], mean = mean(x), sd = sdv,
    sem = sdv / sqrt(n), ci_mean_lo = ci_mean[1], ci_mean_hi = ci_mean[2],
    ci_median_lo = med_lo, ci_median_hi = med_hi, ci_median_level = 100 * med_level,
    cv_pct = 100 * sdv / mean(x), skew = skew, kurt = kurt,
    geomean = geo[1], geosd_factor = geo[2], ci_geo_lo = geo[3], ci_geo_hi = geo[4],
    harmmean = harm[1], ci_harm_lo = harm[2], ci_harm_hi = harm[3],
    quadmean = sqrt(mean(x^2)), ci_quad_lo = sqrt(max(0, cq[1])), ci_quad_hi = sqrt(cq[2]),
    mad = mad(x, constant = 1), sum = sum(x))
}",
        &[("median", &median_note)],
    ));
}

/// Exports a descriptive statistics results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let (titles, mut cols): (Vec<String>, Vec<Vec<Option<f64>>>) =
        if t.kind == TableKind::MultipleVariables {
            ctx.input
                .datasets
                .iter()
                .filter(|&&d| !variance_analysis::input::is_categorical(t, d))
                .map(|&d| {
                    (t.datasets[d].title.clone(), (0..t.n_rows).map(|r| t.value(d, 0, r)).collect())
                })
                .unzip()
        } else {
            need_raw_values(t)?;
            variance_analysis::input::groups(ctx.input)
                .into_iter()
                .filter(|g| !g.from_summary)
                .map(|g| (g.name.clone(), column_values(t, g.dataset)))
                .unzip()
        };
    if titles.is_empty() {
        return Err(RExportError::Data("There are no values to describe.".into()));
    }
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une colonne par groupe ; une case vide est une valeur manquante (NA).",
            "One column per group; an empty cell is a missing value (NA).",
        ),
    );
    emit_describe_function(&mut s);
    s.section("Statistiques de chaque colonne", "Statistics of each column");
    s.note(
        "Une colonne du tableau stats par colonne de données (les colonnes vides sont \
         ignorées).",
        "One column of the table stats per data column (empty columns are left out).",
    );
    s.code(&format!(
        r"columns <- {cols}
columns <- columns[sapply(columns, function(name) any(!is.na(data[[name]])))]
stats <- sapply(columns, function(name) describe(data[[name]], conf = {conf}))
print(signif(stats, 7))
results <- lapply(setNames(rownames(stats), rownames(stats)),
                  function(k) setNames(stats[k, ], colnames(stats)))",
        cols = rstr_vec(&names),
        conf = rnum(ctx.conf())
    ));

    let tab = ctx.book.rows("Descriptive statistics");
    let cl = ctx.ci_label();
    let var_cols = ctx.book.columns("Descriptive statistics");
    for (name, title) in names.iter().zip(&titles) {
        let Some(j) = var_cols.iter().position(|c| c == title) else { continue };
        let at = |k: &str| format!("stats[{}, {}]", rstr(k), rstr(name));
        for (label, key) in plain_rows(&cl) {
            let Some(row) = find(tab, &label) else { continue };
            s.check(format!("{label} ({title})"), at(key), cell(Some(row), j));
        }
        for (label, key) in [
            (format!("{cl} of geometric mean"), "ci_geo"),
            (format!("{cl} of harmonic mean"), "ci_harm"),
            (format!("{cl} of quadratic mean"), "ci_quad"),
        ] {
            let Some(row) = find(tab, &label) else { continue };
            let (lo, hi) = interval(Some(row), j);
            s.check(format!("{label}, lower limit ({title})"), at(&format!("{key}_lo")), lo);
            s.check(format!("{label}, upper limit ({title})"), at(&format!("{key}_hi")), hi);
        }
    }
    Ok(ctx.finish(
        s,
        ctx.tr("Statistiques descriptives", "Descriptive statistics").to_string(),
        CH_DESCRIBE,
        data,
    ))
}
