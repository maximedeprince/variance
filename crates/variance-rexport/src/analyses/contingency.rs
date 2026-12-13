//! Contingency tables: Fisher's exact test, chi-square (with or without Yates' correction),
//! chi-square test for trend, and the effect sizes of a 2×2 table.

use super::{CH_CONTINGENCY, Ctx};
use crate::book::{Rows, cell, find, interval};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::rnum;
use crate::script::Script;
use crate::{Export, RExportError};

/// Emits R×C Fisher's exact test (Freeman-Halton exact or Patefield Monte Carlo).
fn emit_fisher_rc<'c>(ctx: &'c Ctx<'_>, s: &mut Script, main: Rows<'_>) -> &'c str {
    let is_mc = find(main, "Simulated tables").is_some();
    s.section("Test exact de Fisher (R×C)", "Fisher's exact test (R×C)");
    if is_mc {
        s.note(
            "Table trop grande pour une énumération exacte : Variance estime la P par \
             simulation de Monte-Carlo (algorithme de Patefield, 20 000 tables, graine \
             fixe). R utilise son propre générateur aléatoire (B = 50 000), donc les deux \
             estimations concordent à l'erreur d'échantillonnage près.",
            "Table too large for exact enumeration: Variance estimates P by Monte Carlo \
             simulation (Patefield's algorithm, 20,000 tables, fixed seed). R uses its \
             own random stream (B = 50,000), so the two estimates agree within Monte \
             Carlo sampling error.",
        );
        s.code(
            r"set.seed(20260400)
test <- fisher.test(counts, simulate.p.value = TRUE, B = 50000)
print(test)
results$p <- test$p.value",
        );
        s.check_tol("P value", "results$p", cell(find(main, "P value"), 0), 0.0, 0.03);
    } else {
        s.note(
            "fisher.test() calcule la P exacte bilatérale de Freeman-Halton sur la table \
             R×C (somme des probabilités des tables au plus aussi probables que la table \
             observée, à marges fixées).",
            "fisher.test() computes the exact two-sided Freeman-Halton P value on the R×C \
             table (sum of probabilities of tables at most as likely as the observed one, \
             with fixed margins).",
        );
        s.code(
            r"test <- fisher.test(counts, workspace = 2e7)
print(test)
results$p <- test$p.value",
        );
        s.check("P value", "results$p", cell(find(main, "P value"), 0));
    }
    ctx.tr("Table de contingence - test exact de Fisher", "Contingency table - Fisher's exact test")
}

/// Emits the R code for the selected contingency test (`"fisher"`, `"trend"`, or chi-square)
/// and returns the localized analysis title.
fn emit_contingency_test<'c>(
    ctx: &'c Ctx<'_>,
    s: &mut Script,
    test: &str,
    is_2x2: bool,
) -> &'c str {
    let alt = ctx.alternative();
    let main = ctx.book.rows("Contingency results");
    match test {
        "fisher" if is_2x2 => {
            s.section("Test exact de Fisher", "Fisher's exact test");
            s.note(
                "fisher.test() calcule la P exacte de la table 2×2 (loi hypergéométrique).",
                "fisher.test() computes the exact P value of the 2×2 table (hypergeometric \
                 distribution).",
            );
            s.code(&format!(
                "test <- fisher.test(counts, alternative = \"{alt}\")\nprint(test)\nresults$p <- \
                 test$p.value"
            ));
            s.check("P value", "results$p", cell(find(main, "P value"), 0));
            ctx.tr(
                "Table de contingence - test exact de Fisher",
                "Contingency table - Fisher's exact test",
            )
        }
        "fisher" => emit_fisher_rc(ctx, s, main),
        "trend" => {
            s.section("Test du χ² de tendance", "Chi-square test for trend");
            s.note(
                "Les lignes sont ordonnées (scores 1, 2, 3…) et la première colonne compte les \
                 événements : prop.trend.test() teste une évolution linéaire de leur proportion \
                 au fil des lignes (au moins 3 lignes et exactement 2 colonnes, comme le précise \
                 le guide).",
                "The rows are ordered (scores 1, 2, 3…) and the first column counts the events: \
                 prop.trend.test() tests a linear change of their proportion down the rows (at \
                 least 3 rows and exactly 2 columns, as the guide says).",
            );
            s.code(
                r"test <- prop.trend.test(counts[, 1], rowSums(counts))
print(test)
results$chi2 <- unname(test$statistic)
results$p <- test$p.value",
            );
            s.check("Chi-square", "results$chi2", cell(find(main, "Chi-square"), 0));
            s.check("P value", "results$p", cell(find(main, "P value"), 0));
            ctx.tr(
                "Table de contingence - test du χ² de tendance",
                "Contingency table - chi-square test for trend",
            )
        }
        _ => {
            let yates = test == "chi_yates";
            s.section("Test du χ²", "Chi-square test");
            s.note(
                "Les lignes et les colonnes de total nul n'apportent aucune information : le test \
                 porte sur les autres (comme le précise le guide). chisq.test() n'applique la \
                 correction de Yates qu'aux tables 2×2. Effectifs attendus = total de la ligne × \
                 total de la colonne / total général.",
                "Rows and columns with a zero total carry no information: the test is computed \
                 on the others (as the guide says). chisq.test() applies Yates' correction to \
                 2×2 tables only. Expected counts = row total × column total / grand total.",
            );
            s.code(&format!(
                r"keep_rows <- rowSums(counts) > 0
keep_cols <- colSums(counts) > 0
test <- suppressWarnings(chisq.test(counts[keep_rows, keep_cols, drop = FALSE],
                                    correct = {yates}))
print(test)
results$chi2 <- unname(test$statistic)
results$df <- unname(test$parameter)
results$p <- test$p.value
expected <- outer(rowSums(counts), colSums(counts)) / sum(counts)
print(expected)",
                yates = if yates { "TRUE" } else { "FALSE" }
            ));
            let chi = cell(find(main, "Chi-square"), 0);
            // A statistic of exactly 0 (Yates' correction) against R's rounding noise.
            s.check_tol("Chi-square", "results$chi2", chi, 1e-6, 1e-10);
            s.check("df", "results$df", cell(find(main, "df"), 0));
            s.check("P value", "results$p", cell(find(main, "P value"), 0));
            let et = ctx.book.rows("Expected counts");
            for (i, row) in et.iter().enumerate() {
                for j in 0..row.cells.len() {
                    s.check(
                        format!("Expected count ({}, {})", row.label, j + 1),
                        format!("expected[{}, {}]", i + 1, j + 1),
                        cell(Some(row), j),
                    );
                }
            }
            if yates {
                ctx.tr(
                    "Table de contingence - χ² avec la correction de Yates",
                    "Contingency table - chi-square with Yates' correction",
                )
            } else {
                ctx.tr("Table de contingence - test du χ²", "Contingency table - chi-square test")
            }
        }
    }
}

/// Exports a contingency table analysis results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    let mut counts: Vec<Vec<f64>> = Vec::new();
    let mut row_names = Vec::new();
    for r in 0..t.n_rows {
        let row: Vec<f64> =
            ctx.input.datasets.iter().map(|&d| t.value(d, 0, r).unwrap_or(f64::NAN)).collect();
        if row.iter().all(|v| v.is_finite()) {
            counts.push(row);
            row_names.push(t.row_label(r));
        }
    }
    if counts.len() < 2 || counts[0].len() < 2 {
        return Err(RExportError::Data(
            "Enter counts in at least two rows and two columns.".into(),
        ));
    }
    let rows = unique_names(&row_names);
    let cols = unique_names(
        &ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect::<Vec<_>>(),
    );
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    let mut header = vec![String::new()];
    header.extend(cols.iter().cloned());
    csv.header(&header);
    for (name, row) in rows.iter().zip(&counts) {
        let mut f = vec![Field::Text(name)];
        f.extend(row.iter().map(|v| Field::Num(Some(*v))));
        csv.line(&f);
    }
    let data = csv.finish();
    let is_2x2 = counts.len() == 2 && counts[0].len() == 2;
    let mut test = ctx.s("test", "auto");
    if test == "auto" {
        test = if is_2x2 { "fisher".into() } else { "chi".into() };
    }
    let conf = rnum(ctx.conf());

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        true,
        (
            "Table des effectifs : la première colonne donne le nom des lignes.",
            "Table of counts: the first column gives the names of the rows.",
        ),
    );
    s.code("counts <- as.matrix(data)\nprint(counts)\nresults <- list()");
    let title = emit_contingency_test(ctx, &mut s, &test, is_2x2);
    if is_2x2 {
        effect_sizes(ctx, &mut s, &conf);
    }
    Ok(ctx.finish(s, title.to_string(), CH_CONTINGENCY, data))
}

/// R code computing the odds ratio and Woolf confidence interval of a 2×2 table.
const OR_CODE: &str = r"cells <- c(a, b, c, d)
if (any(cells == 0)) cells <- cells + 0.5
log_or <- log(cells[1] * cells[4] / (cells[2] * cells[3]))
se_log_or <- sqrt(sum(1 / cells))
results$or <- (a * d) / (b * c)
results$or_ci_lo <- exp(log_or - z * se_log_or)
results$or_ci_hi <- exp(log_or + z * se_log_or)";

/// Localized explanation of the odds ratio and Woolf interval.
const OR_NOTE: (&str, &str) = (
    "Rapport des cotes (a·d)/(b·c), intervalle de Woolf sur son logarithme ; si une case \
     est nulle, 0,5 est ajouté à chaque case pour l'intervalle.",
    "Odds ratio (a·d)/(b·c), Woolf interval on its logarithm; when a cell is zero, 0.5 is \
     added to every cell for the interval.",
);

/// Emits diagnostic accuracy measures (sensitivity, specificity, PPV, NPV, likelihood ratio).
fn emit_diagnostic_effects(ctx: &Ctx<'_>, s: &mut Script, eff: Rows<'_>, conf: &str) {
    let method = ctx.s("ci_method", "wilson");
    let (fr, en, ci) = match method.as_str() {
        "exact" => (
            "intervalles exacts de Clopper-Pearson (binom.test)",
            "exact Clopper-Pearson intervals (binom.test)",
            "binom.test(x, n, conf.level = conf)$conf.int",
        ),
        "wald" => (
            "intervalles de Wald, p ± z·√(p(1 − p)/n), ramenés dans [0 ; 1]",
            "Wald intervals, p ± z·√(p(1 − p)/n), brought back into [0; 1]",
            "c(max(0, x / n - z * sqrt(x / n * (1 - x / n) / n)), min(1, x / n + z * \
             sqrt(x / n * (1 - x / n) / n)))",
        ),
        _ => (
            "intervalles de Wilson (score), ceux de prop.test(correct = FALSE)",
            "Wilson (score) intervals, those of prop.test(correct = FALSE)",
            "suppressWarnings(prop.test(x, n, conf.level = conf, correct = FALSE))$conf.int",
        ),
    };
    s.note(
        &format!(
            "Sensibilité a/(a + c), spécificité d/(b + d), valeurs prédictives positive \
             a/(a + b) et négative d/(c + d), avec des {fr} ; rapport de vraisemblance \
             = sensibilité / (1 − spécificité)."
        ),
        &format!(
            "Sensitivity a/(a + c), specificity d/(b + d), positive a/(a + b) and \
             negative d/(c + d) predictive values, with {en}; likelihood ratio = \
             sensitivity / (1 − specificity)."
        ),
    );
    s.code(&format!(
        r#"conf <- {conf}
proportion <- function(x, n) if (n == 0) c(NaN, NaN, NaN) else c(x / n, {ci})
for (item in list(list("sens", a, a + c), list("spec", d, b + d),
                  list("ppv", a, a + b), list("npv", d, c + d))) {{
  v <- proportion(item[[2]], item[[3]])
  results[[item[[1]]]] <- v[1]
  results[[paste0(item[[1]], "_ci_lo")]] <- v[2]
  results[[paste0(item[[1]], "_ci_hi")]] <- v[3]
}}
results$lr <- results$sens / (1 - results$spec)"#
    ));
    effect_check(s, eff, "Sensitivity", "sens", true);
    effect_check(s, eff, "Specificity", "spec", true);
    effect_check(s, eff, "Positive predictive value", "ppv", true);
    effect_check(s, eff, "Negative predictive value", "npv", true);
    effect_check(s, eff, "Likelihood ratio", "lr", false);
}

/// Emits relative risk, attributable risk (Newcombe interval), NNT and odds ratio.
fn emit_relative_risk_effects(ctx: &Ctx<'_>, s: &mut Script, eff: Rows<'_>, conf: &str) {
    s.note(
        "Risque relatif (a/(a + b)) / (c/(c + d)), intervalle sur son logarithme (non \
         calculable sans événement dans une ligne) ; différence des proportions avec \
         l'intervalle hybride de Newcombe, formé des intervalles de Wilson de chaque \
         proportion ; nombre de sujets à traiter = 1 / |différence|.",
        "Relative risk (a/(a + b)) / (c/(c + d)), interval on its logarithm (not \
         computable without event in a row); difference of the proportions with \
         Newcombe's hybrid interval, made of the Wilson intervals of each proportion; \
         number needed to treat = 1 / |difference|.",
    );
    s.code(&format!(
        r"p1 <- a / (a + b); p2 <- c / (c + d)
results$rr <- p1 / p2
if (a > 0 && c > 0) {{
  se_log_rr <- sqrt(1 / a - 1 / (a + b) + 1 / c - 1 / (c + d))
  results$rr_ci_lo <- exp(log(results$rr) - z * se_log_rr)
  results$rr_ci_hi <- exp(log(results$rr) + z * se_log_rr)
}} else {{
  results$rr_ci_lo <- NaN; results$rr_ci_hi <- NaN
}}
results$rr_inv <- 1 / results$rr
results$rr_inv_ci_lo <- 1 / results$rr_ci_hi
results$rr_inv_ci_hi <- 1 / results$rr_ci_lo
wilson <- function(x, n) {{
  if (n == 0) return(c(NaN, NaN))  # {no_subject}
  suppressWarnings(prop.test(x, n, conf.level = {conf}, correct = FALSE))$conf.int
}}
w1 <- wilson(a, a + b); w2 <- wilson(c, c + d)
results$rd <- p1 - p2
results$rd_ci_lo <- max(-1, results$rd - sqrt((p1 - w1[1])^2 + (w2[2] - p2)^2))
results$rd_ci_hi <- min(1, results$rd + sqrt((w1[2] - p1)^2 + (p2 - w2[1])^2))
results$nnt <- 1 / abs(results$rd)",
        no_subject =
            ctx.tr("une ligne sans sujet : pas d'intervalle", "a row without subject: no interval")
    ));
    s.note(OR_NOTE.0, OR_NOTE.1);
    s.code(OR_CODE);
    effect_check(s, eff, "Relative risk", "rr", true);
    effect_check(s, eff, "1 / relative risk", "rr_inv", true);
    effect_check(s, eff, "Attributable risk (difference)", "rd", true);
    effect_check(s, eff, "Number needed to treat (or harm)", "nnt", false);
    effect_check(s, eff, "Odds ratio", "or", true);
}

/// Emits 2×2 table effect sizes (odds ratio, diagnostic accuracy, or relative risk).
fn effect_sizes(ctx: &Ctx<'_>, s: &mut Script, conf: &str) {
    let eff = ctx.book.rows("Effect size");
    if eff.is_empty() {
        return;
    }
    s.section("Taille de l'effet (table 2×2)", "Effect size (2×2 table)");
    s.note(
        "Cases de la table : a = ligne 1, colonne 1 ; b = ligne 1, colonne 2 ; c = ligne 2, \
         colonne 1 ; d = ligne 2, colonne 2.",
        "Cells of the table: a = row 1, column 1; b = row 1, column 2; c = row 2, column 1; \
         d = row 2, column 2.",
    );
    s.code(&format!(
        "a <- counts[1, 1]; b <- counts[1, 2]; c <- counts[2, 1]; d <- counts[2, 2]\nz <- qnorm(0.5 \
         + {conf} / 2)"
    ));
    match ctx.params.str("effect", "rr") {
        "or" => {
            s.note(OR_NOTE.0, OR_NOTE.1);
            s.code(OR_CODE);
            s.code(
                "results$or_inv <- 1 / results$or\nresults$or_inv_ci_lo <- 1 / \
                 results$or_ci_hi\nresults$or_inv_ci_hi <- 1 / results$or_ci_lo",
            );
            effect_check(s, eff, "Odds ratio", "or", true);
            effect_check(s, eff, "1 / odds ratio", "or_inv", true);
        }
        "diag" => emit_diagnostic_effects(ctx, s, eff, conf),
        _ => emit_relative_risk_effects(ctx, s, eff, conf),
    }
}

/// Records checks for one effect size row and (optionally) its confidence interval limits.
fn effect_check(s: &mut Script, eff: Rows<'_>, label: &str, key: &str, with_ci: bool) {
    let row = find(eff, label);
    s.check(label, format!("results${key}"), cell(row, 0));
    if with_ci {
        let (lo, hi) = interval(row, 1);
        s.check(format!("{label}, CI lower limit"), format!("results${key}_ci_lo"), lo);
        s.check(format!("{label}, CI upper limit"), format!("results${key}_ci_hi"), hi);
    }
}
