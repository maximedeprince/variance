//! One-sample tests: t test, t test on logarithms (ratio), Wilcoxon signed rank test.

use super::{
    CH_GROUPS, Ctx, close_values, column_values, log10_rel_function, need_raw_values, trim_rows,
};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};

/// Emits the Wilcoxon signed-rank one-sample test block.
fn emit_wilcoxon<'c>(ctx: &'c Ctx<'_>, s: &mut Script, alt: &str, conf: &str) -> &'c str {
    s.section("Test des rangs signés de Wilcoxon", "Wilcoxon signed rank test");
    super::ttest::signed_rank_function(s);
    s.blank();
    s.note(
        "Pour chaque colonne : W = somme des rangs positifs − somme des rangs négatifs \
         des écarts x − mu ; l'écart affiché par Variance est médiane − mu, et \
         l'intervalle est celui de Hodges-Lehmann, dans les unités des données.",
        "For each column: W = sum of positive ranks − sum of negative ranks of the \
         differences x − mu; the discrepancy Variance shows is median − mu, and the \
         interval is the Hodges-Lehmann interval, in the units of the data.",
    );
    s.code(&format!(
        r#"for (name in columns) {{
  x <- {x}
  x <- x[!is.na(x)]
  results$center[name] <- median(x)
  results$n[name] <- length(x)
  w <- tryCatch(signed_rank(x, mu, pratt = {pratt}, alternative = "{alt}", conf = {conf}),
                error = function(e) NULL)
  if (is.null(w)) next
  cat("\n", name, ": W =", w$w, " P =", w$p, "\n")
  results$w[name] <- w$w
  results$p[name] <- w$p
  results$discrepancy[name] <- median(x) - mu
  results$ci_lo[name] <- w$hl_lo
  results$ci_hi[name] <- w$hl_hi
}}"#,
        x = "data[[name]]",
        pratt = if ctx.params.bool("pratt", false) { "TRUE" } else { "FALSE" },
    ));
    ctx.tr("Test à un échantillon — Wilcoxon", "One-sample test — Wilcoxon")
}

/// Emits the log-ratio one-sample t-test block.
fn emit_ratio_t<'c>(
    ctx: &'c Ctx<'_>,
    s: &mut Script,
    cols: &[Vec<Option<f64>>],
    mu: f64,
    alt: &str,
    conf: &str,
) -> &'c str {
    let values: Vec<f64> =
        cols.iter().flatten().flatten().copied().chain(std::iter::once(mu)).collect();
    let rel = close_values(&values);
    s.section("Test t sur les logarithmes (rapport)", "t test on logarithms (ratio)");
    s.note(
        "Le test porte sur log10(x / mu) (valeurs et mu positifs) : 10^moyenne est le \
         rapport de la moyenne géométrique à mu, et l'intervalle de ce rapport est \
         10^intervalle.",
        "The test works on log10(x / mu) (positive values and mu): 10^mean is the ratio \
         of the geometric mean to mu, and the interval of this ratio is 10^interval.",
    );
    if rel {
        log10_rel_function(s);
    }
    let lx = if rel { "log10_rel(x, mu)" } else { "log10(x / mu)" };
    s.code(&format!(
        r#"for (name in columns) {{
  x <- data[[name]]
  x <- x[!is.na(x)]
  results$center[name] <- mean(x)
  results$n[name] <- length(x)
  if (mu <= 0 || any(x <= 0) || length(x) < 2) next
  lx <- {lx}
  test <- tryCatch(t.test(lx, mu = 0, alternative = "{alt}"), error = function(e) NULL)
  if (is.null(test)) next
  print(test)
  ci <- t.test(lx, conf.level = {conf})$conf.int
  results$t[name] <- unname(test$statistic)
  results$df[name] <- unname(test$parameter)
  results$p[name] <- test$p.value
  results$ratio[name] <- 10^mean(lx)
  results$ci_lo[name] <- 10^ci[1]
  results$ci_hi[name] <- 10^ci[2]
}}"#
    ));
    ctx.tr(
        "Test à un échantillon — test t sur les logarithmes",
        "One-sample test — t test on logarithms",
    )
}

/// Emits the ordinary one-sample Student t-test block.
fn emit_student_t<'c>(ctx: &'c Ctx<'_>, s: &mut Script, alt: &str, conf: &str) -> &'c str {
    s.section("Test t à un échantillon", "One-sample t test");
    s.note(
        "t.test(x, mu = mu) compare la moyenne à mu. Variance affiche l'écart \
         (moyenne − mu) et son intervalle de confiance bilatéral : on retranche donc mu \
         aux bornes de l'intervalle de la moyenne.",
        "t.test(x, mu = mu) compares the mean with mu. Variance shows the discrepancy \
         (mean − mu) and its two-sided confidence interval: mu is therefore subtracted \
         from the limits of the interval of the mean.",
    );
    s.code(&format!(
        r#"for (name in columns) {{
  x <- data[[name]]
  x <- x[!is.na(x)]
  results$center[name] <- mean(x)
  results$n[name] <- length(x)
  test <- tryCatch(t.test(x, mu = mu, alternative = "{alt}"), error = function(e) NULL)
  if (is.null(test)) next
  print(test)
  ci <- t.test(x, mu = mu, conf.level = {conf})$conf.int
  results$t[name] <- unname(test$statistic)
  results$df[name] <- unname(test$parameter)
  results$p[name] <- test$p.value
  results$discrepancy[name] <- mean(x) - mu
  results$ci_lo[name] <- ci[1] - mu
  results$ci_hi[name] <- ci[2] - mu
}}"#
    ));
    ctx.tr("Test à un échantillon — test t", "One-sample test — t test")
}

/// Emits the R code of the one-sample test chosen (`"wilcoxon"`, `"ratio"` or `"t"`) and
/// returns the localized analysis title.
fn emit_test<'c>(
    ctx: &'c Ctx<'_>,
    s: &mut Script,
    test: &str,
    cols: &[Vec<Option<f64>>],
    mu: f64,
) -> &'c str {
    let conf = rnum(ctx.conf());
    let alt = ctx.alternative();
    match test {
        "wilcoxon" => emit_wilcoxon(ctx, s, alt, &conf),
        "ratio" => emit_ratio_t(ctx, s, cols, mu, alt, &conf),
        _ => emit_student_t(ctx, s, alt, &conf),
    }
}

/// Exports a one-sample test results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.is_empty() {
        return Err(RExportError::Data("This analysis needs a data set with values.".into()));
    }
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| column_values(t, g.dataset)).collect();
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let test = ctx.s("test", "t");
    let mu = ctx.params.f64("mu", 0.0);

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
    s.section("Valeur théorique et colonnes", "Hypothetical value and columns");
    s.note(
        "Chaque colonne est comparée séparément à la valeur théorique mu.",
        "Each column is compared separately with the hypothetical value mu.",
    );
    s.code(&format!("mu <- {}\ncolumns <- {}\nresults <- list()", rnum(mu), rstr_vec(&names)));
    let title = emit_test(ctx, &mut s, &test, &cols, mu);
    let rows = ctx.book.rows("Results");
    let cl = ctx.ci_label();
    for (j, (name, title)) in names.iter().zip(&titles).enumerate() {
        let key = |q: &str| format!("results${q}[{}]", rstr(name));
        let lab = |q: &str| format!("{q} ({title})");
        s.check(
            lab("Actual mean / median"),
            key("center"),
            cell(find(rows, "Actual mean / median"), j),
        );
        s.check(lab("Number of values"), key("n"), cell(find(rows, "Number of values"), j));
        if test == "wilcoxon" {
            s.check(
                lab("W (signed rank sum)"),
                key("w"),
                cell(find(rows, "W (signed rank sum)"), j),
            );
        } else {
            s.check(lab("t"), key("t"), cell(find(rows, "t"), j));
            s.check(lab("df"), key("df"), cell(find(rows, "df"), j));
        }
        s.check(lab("P value"), key("p"), cell(find(rows, "P value"), j));
        if test == "ratio" {
            s.check(
                lab("Ratio (geometric mean / theoretical)"),
                key("ratio"),
                cell(find(rows, "Ratio (geometric mean / theoretical)"), j),
            );
        } else {
            s.check(lab("Discrepancy"), key("discrepancy"), cell(find(rows, "Discrepancy"), j));
        }
        let (lo, hi) = interval(find(rows, &cl), j);
        s.check(lab(&format!("{cl}, lower limit")), key("ci_lo"), lo);
        s.check(lab(&format!("{cl}, upper limit")), key("ci_hi"), hi);
    }
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}
