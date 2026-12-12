//! Equivalence and non-inferiority tests: one-sided t tests against margins, on the difference
//! of the means or on the ratio of the geometric means.

use super::{
    CH_GROUPS, Ctx, close_values, column_values, log10_rel_function, need_raw_values, row_values,
    trim_rows,
};
use crate::book::{cell, find, interval};
use crate::data::{read_block, unique_names, wide};
use crate::rcode::{fill, rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};

/// The loop over the groups. `@prepare@` gives `g` (the group) and `r` (the reference) on the
/// scale of the test, `@test@` the call to `t.test()`.
const LOOP_R: &str = r#"for (name in groups) {
  @prepare@
  test <- function(...) @test@
  two <- tryCatch(test(conf.level = 1 - 2 * alpha), error = function(e) NULL)
  if (is.null(two)) next
  @kept@
  ci <- two$conf.int
  results$effect[name] <- @effect@
  results$se[name] <- two$stderr
  results$df[name] <- unname(two$parameter)
  results$ci_lo[name] <- @shown@ci[1]
  results$ci_hi[name] <- @shown@ci[2]
  results$t[name] <- unname(two$statistic)
  results$p[name] <- two$p.value
  if (!is.na(lower)) {
    low <- test(mu = lower, alternative = "greater")
    results$t_lower[name] <- unname(low$statistic)
    results$p_lower[name] <- low$p.value
  }
  if (!is.na(upper)) {
    up <- test(mu = upper, alternative = "less")
    results$t_upper[name] <- unname(up$statistic)
    results$p_upper[name] <- up$p.value
  }
  results$p_test[name] <- max(results$p_lower[name], results$p_upper[name], na.rm = TRUE)
  cat("\n", name, ": effect =", results$effect[name], " CI =", results$ci_lo[name], "to",
      results$ci_hi[name], " P =", results$p_test[name], "\n")
}"#;

/// Exports an equivalence results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let design = ctx.s("design", "unpaired");
    let one_sample = design == "one_sample";
    if gs.len() < if one_sample { 1 } else { 2 } {
        return Err(RExportError::Data("This analysis needs data sets with values.".into()));
    }
    let chosen = variance_analysis::input::dataset_param(ctx.input, "reference", 0);
    let reference = (!one_sample).then(|| gs.iter().position(|g| g.dataset == chosen).unwrap_or(0));
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs
        .iter()
        .map(|g| {
            if design == "paired" { row_values(t, g.dataset) } else { column_values(t, g.dataset) }
        })
        .collect();
    trim_rows(&mut cols);
    let data = wide(&names, &cols, ctx.opts.decimal_comma);
    let tested: Vec<usize> = (0..gs.len()).filter(|i| Some(*i) != reference).collect();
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
    let ratio = ctx.s("scale", "difference") == "ratio";
    let mu = ctx.params.f64("mu", 0.0);
    emit_margins(ctx, &mut s, ratio);
    let tested_names: Vec<String> = tested.iter().map(|&i| names[i].clone()).collect();
    let mut code = format!("groups <- {}\nresults <- list()", rstr_vec(&tested_names));
    if let Some(i) = reference {
        code.push_str(&format!("\nreference <- {}", rstr(&names[i])));
    } else {
        code.push_str(&format!("\nmu <- {}", rnum(mu)));
    }
    s.code(&code);
    let values: Vec<f64> =
        cols.iter().flatten().flatten().copied().chain(one_sample.then_some(mu)).collect();
    emit_loop(ctx, &mut s, &design, ratio, ratio && close_values(&values));
    checks(ctx, &mut s, &titles, &tested, ratio);
    let title = if ctx.s("goal", "equivalence") == "equivalence" {
        ctx.tr("Test d'équivalence (TOST)", "Equivalence test (TOST)")
    } else {
        ctx.tr("Test de non-infériorité", "Non-inferiority test")
    };
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, data))
}

/// Emits the margins and the level of the tests.
fn emit_margins(ctx: &Ctx<'_>, s: &mut Script, ratio: bool) {
    s.section("Marges et seuil", "Margins and level");
    let goal = ctx.s("goal", "equivalence");
    let (lo, hi) = if ratio {
        (ctx.params.f64("ratio_lower", 0.8), ctx.params.f64("ratio_upper", 1.25))
    } else {
        (ctx.params.f64("lower", 0.0), ctx.params.f64("upper", 0.0))
    };
    let margin = |v: f64, used: bool| match (used, ratio) {
        (false, _) => "NA".to_string(),
        (true, true) => format!("log10({})", rnum(v)),
        (true, false) => rnum(v),
    };
    s.note(
        "Deux tests t unilatéraux (Schuirmann, 1987) : l'effet doit être au-dessus de la marge \
         basse et au-dessous de la marge haute. La P du test est la plus grande des deux ; pour \
         une non-infériorité, une seule marge compte (l'autre vaut NA). Au seuil alpha, la \
         décision est la même que celle de l'intervalle à 100(1 − 2 alpha) %.",
        "Two one-sided t tests (Schuirmann, 1987): the effect must be above the lower margin and \
         below the upper one. The P value of the test is the larger of the two; for \
         non-inferiority, only one margin counts (the other is NA). At the level alpha, the \
         decision is that of the 100(1 − 2 alpha)% interval.",
    );
    if ratio {
        s.note(
            "Le rapport des moyennes géométriques se teste sur les logarithmes : les marges \
             aussi sont en logarithmes, et 10^x redonne des rapports.",
            "The ratio of the geometric means is tested on the logarithms: the margins are in \
             logarithms too, and 10^x gives ratios back.",
        );
    }
    s.code(&format!(
        "lower <- {}\nupper <- {}\nalpha <- {}",
        margin(lo, goal != "lower"),
        margin(hi, goal != "higher"),
        rnum(ctx.params.f64("alpha", 0.05))
    ));
}

/// Emits the loop of the t tests over the groups.
fn emit_loop(ctx: &Ctx<'_>, s: &mut Script, design: &str, ratio: bool, relative: bool) {
    s.section("Chaque groupe contre la référence", "Each group against the reference");
    if relative {
        log10_rel_function(s);
    }
    let log = |x: &str, common: &str| match (ratio, relative) {
        (false, _) => format!("{x} - {common}"),
        (true, true) => format!("log10_rel({x}, {common})"),
        (true, false) => format!("log10({x} / {common})"),
    };
    let mean = |x: &str| {
        if ratio { format!("10^mean(log10({x}))") } else { format!("mean({x})") }
    };
    // Variance refuses a ratio when a value is not positive.
    let positive = |x: &str| {
        if ratio { format!("\n  if (any({x} <= 0)) next") } else { String::new() }
    };
    let (prepare, test, effect, kept) = match design {
        "one_sample" => {
            s.note(
                "Le test porte sur l'écart de chaque valeur à la référence mu.",
                "The test works on the departure of each value from the reference mu.",
            );
            (
                format!(
                    "x <- data[[name]]; x <- x[!is.na(x)]{}\n  g <- {}",
                    positive("c(x, mu)"),
                    log("x", "mu")
                ),
                "t.test(g, ...)",
                "mean(g)",
                format!("results$n[name] <- length(x)\n  results$mean[name] <- {}", mean("x")),
            )
        }
        "paired" => (
            format!(
                "x <- data[[name]]; y <- data[[reference]]\n  \
                 keep <- !is.na(x) & !is.na(y)  # complete pairs\n  x <- x[keep]; y <- y[keep]{}\n  \
                 g <- {}; r <- {}",
                positive("c(x, y)"),
                log("x", "y[1]"),
                log("y", "y[1]")
            ),
            "t.test(g, r, paired = TRUE, ...)",
            "mean(g - r)",
            format!(
                "results$n[name] <- length(x)\n  results$mean[name] <- {}\n  \
                 results$ref_mean[name] <- {}",
                mean("x"),
                mean("y")
            ),
        ),
        _ => (
            format!(
                "x <- data[[name]]; x <- x[!is.na(x)]\n  \
                 y <- data[[reference]]; y <- y[!is.na(y)]{}\n  g <- {}; r <- {}",
                positive("c(x, y)"),
                log("x", "y[1]"),
                log("y", "y[1]")
            ),
            if ctx.s("variances", "welch") == "equal" {
                "t.test(g, r, var.equal = TRUE, ...)"
            } else {
                "t.test(g, r, var.equal = FALSE, ...)"
            },
            "mean(g) - mean(r)",
            format!(
                "results$n[name] <- length(x); results$ref_n[name] <- length(y)\n  \
                 results$mean[name] <- {}\n  results$ref_mean[name] <- {}",
                mean("x"),
                mean("y")
            ),
        ),
    };
    if design != "one_sample" {
        s.note(
            "Les valeurs sont prises relativement à une valeur commune (la première de la \
             référence), ce qui ne change ni la différence ni le rapport.",
            "The values are taken relatively to a common value (the first one of the reference), \
             which changes neither the difference nor the ratio.",
        );
    }
    let shown = if ratio { "10^" } else { "" };
    let effect = if ratio { format!("10^({effect})") } else { effect.to_string() };
    s.code(&fill(
        LOOP_R,
        &[
            ("prepare", &prepare),
            ("test", test),
            ("kept", &kept),
            ("effect", &effect),
            ("shown", shown),
        ],
    ));
}

/// Appends the comparison with the values shown by Variance.
fn checks(ctx: &Ctx<'_>, s: &mut Script, titles: &[String], tested: &[usize], ratio: bool) {
    const TAB: &str = "Equivalence results";
    let rows = ctx.book.rows(TAB);
    let names = unique_names(titles);
    let kind = if ratio { "Geometric mean" } else { "Mean" };
    let usual = ctx.book.section(TAB, "Usual test of a difference (two-tailed t test)");
    let level = variance_analysis::build::ci_label(1.0 - 2.0 * ctx.params.f64("alpha", 0.05));
    let one_margin = ctx.s("goal", "equivalence");
    for (j, &i) in tested.iter().enumerate() {
        let (title, name) = (&titles[i], rstr(&names[i]));
        let mut check = |label: &str, key: &str, row: &str| {
            if find(rows, row).is_some() {
                s.check(
                    format!("{label} ({title})"),
                    format!("results${key}[{name}]"),
                    cell(find(rows, row), j),
                );
            }
        };
        check("Mean of the group", "mean", &format!("{kind} of the group"));
        check("Mean of the reference", "ref_mean", &format!("{kind} of the reference"));
        check("Number of values", "n", "Number of values of the group");
        check("Number of values of the reference", "ref_n", "Number of values of the reference");
        check("Number of pairs", "n", "Number of pairs");
        check("Difference", "effect", "Difference (group - reference)");
        check("Ratio", "effect", "Ratio (group / reference)");
        check("Standard error", "se", "Standard error of the difference");
        check("df", "df", "df");
        check("t against the lower margin", "t_lower", "t against the lower margin");
        check("P against the lower margin", "p_lower", "P value against the lower margin");
        check("t against the upper margin", "t_upper", "t against the upper margin");
        check("P against the upper margin", "p_upper", "P value against the upper margin");
        check("P value of the test", "p_test", "P value of the test (larger of the two)");
        let t_margin = if one_margin == "higher" { "t_lower" } else { "t_upper" };
        check("t against the margin", t_margin, "t against the margin");
        check("P value of the test", "p_test", "P value of the test");
        let (lo, hi) = interval(find(rows, &level), j);
        s.check(format!("{level}, lower limit ({title})"), format!("results$ci_lo[{name}]"), lo);
        s.check(format!("{level}, upper limit ({title})"), format!("results$ci_hi[{name}]"), hi);
        s.check(format!("t ({title})"), format!("results$t[{name}]"), cell(find(usual, "t"), j));
        s.check(
            format!("P value of a difference ({title})"),
            format!("results$p[{name}]"),
            cell(find(usual, "P value"), j),
        );
    }
}
