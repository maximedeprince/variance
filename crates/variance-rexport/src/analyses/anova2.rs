//! Ordinary two-way ANOVA (type III sums of squares) and its multiple comparisons.

use super::mc::{
    PairsCheck, adjust_expr, adjust_functions, adjust_note, check_pairs, compare_pairs_function,
};
use super::{CH_GROUPS, Ctx, need_raw_values};
use crate::book::{cell, find};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_core::results::RowStyle;

/// Adjustment of a single family of comparisons across rows or columns: the method of the
/// test (Tukey, Dunnett… adjust with Šídák's method).
fn family_method(test: &str) -> &'static str {
    match test {
        "bonferroni" => "bonferroni",
        "holm_sidak" => "holm_sidak",
        "hochberg" => "hochberg",
        "fisher" => "none",
        "fdr_bky" => "fdr_bky",
        "fdr_bh" => "fdr_bh",
        "fdr_by" => "fdr_by",
        _ => "sidak",
    }
}

/// Emits the type III two-way ANOVA R code and checks against Variance's ANOVA table.
fn emit_type3_anova(
    ctx: &Ctx<'_>,
    s: &mut Script,
    interaction: bool,
    row_name: &str,
    col_name: &str,
) {
    s.section("ANOVA à deux facteurs", "Two-way ANOVA");
    s.note(
        "Sommes des carrés de type III : chaque effet est testé après ajustement pour tous les \
         autres, avec des contrastes de somme nulle (contr.sum). C'est la méthode de Variance, \
         valable aussi quand les cases n'ont pas toutes le même nombre de valeurs. drop1() \
         retire chaque terme du modèle à son tour ; car::Anova(fit, type = 3) donne les mêmes \
         sommes.",
        "Type III sums of squares: each effect is tested after adjusting for all the others, \
         with sum-to-zero contrasts (contr.sum). This is Variance's method, also valid when \
         the cells do not all have the same number of values. drop1() removes each term of the \
         model in turn; car::Anova(fit, type = 3) gives the same sums.",
    );
    let (formula, scope, terms) = if interaction {
        (
            "Value ~ Row * Column",
            "~ Row + Column + Row:Column",
            vec![("int", "Row:Column"), ("row", "Row"), ("col", "Column")],
        )
    } else {
        s.note(
            "Modèle additif (sans interaction), comme choisi dans Variance.",
            "Additive model (without interaction), as chosen in Variance.",
        );
        ("Value ~ Row + Column", "~ Row + Column", vec![("row", "Row"), ("col", "Column")])
    };
    s.code(&format!(
        r#"old_contr <- options(contrasts = c("contr.sum", "contr.poly"))
fit <- lm({formula}, data = data)
type3 <- drop1(fit, scope = {scope}, test = "F")
options(old_contr)
print(type3)
ss_resid <- clean(deviance(fit))
df_resid <- df.residual(fit)
ss_total <- sum((data$Value - mean(data$Value))^2)"#
    ));
    for (tag, term) in &terms {
        s.code(&format!(
            r#"results$ss.{tag} <- clean(type3[{term}, "Sum of Sq"])
results$df.{tag} <- type3[{term}, "Df"]
results$ms.{tag} <- results$ss.{tag} / results$df.{tag}
results$f.{tag} <- results$ms.{tag} / (ss_resid / df_resid)
results$dfd.{tag} <- df_resid
results$p.{tag} <- pf(results$f.{tag}, results$df.{tag}, df_resid, lower.tail = FALSE)
results$pct.{tag} <- 100 * results$ss.{tag} / ss_total"#,
            term = rstr(term)
        ));
    }
    s.code(
        r"results$ss.resid <- ss_resid; results$df.resid <- df_resid
results$ms.resid <- ss_resid / df_resid
results$ss.total <- ss_total; results$df.total <- nrow(data) - 1",
    );
    let at = ctx.book.rows("ANOVA table");
    // Columns found by their titles: SS, DF, MS, F, DFd, P value, Summary, share (%).
    let columns = ctx.book.columns("ANOVA table");
    let col = |name: &str| columns.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    for (tag, label) in [("int", "Interaction"), ("row", row_name), ("col", col_name)] {
        if !interaction && tag == "int" {
            continue;
        }
        let Some(r) = find(at, label) else { continue };
        let r = Some(r);
        s.check(format!("{label}: SS"), format!("results$ss.{tag}"), cell(r, 0));
        s.check(format!("{label}: DF"), format!("results$df.{tag}"), cell(r, 1));
        s.check(format!("{label}: MS"), format!("results$ms.{tag}"), cell(r, 2));
        s.check(format!("{label}: F"), format!("results$f.{tag}"), cell(r, f_col));
        s.check(format!("{label}: DFd"), format!("results$dfd.{tag}"), cell(r, dfd_col));
        s.check(format!("{label}: P value"), format!("results$p.{tag}"), cell(r, p_col));
        s.check(
            format!("{label}: share of the total variation (%)"),
            format!("results$pct.{tag}"),
            cell(r, pct_col),
        );
    }
    let res = find(at, "Residual");
    s.check("Residual: SS", "results$ss.resid", cell(res, 0));
    s.check("Residual: DF", "results$df.resid", cell(res, 1));
    s.check("Residual: MS", "results$ms.resid", cell(res, 2));
    let tot = find(at, "Total");
    s.check("Total: SS", "results$ss.total", cell(tot, 0));
    s.check("Total: DF", "results$df.total", cell(tot, 1));
}

/// Exports an ordinary two-way ANOVA results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let g = variance_analysis::input::grouped(t, &ctx.input.datasets);
    if g.rows.len() < 2 || g.cols.len() < 2 {
        return Err(RExportError::Data(
            "This analysis needs at least two rows and two data sets.".into(),
        ));
    }
    if ctx.s("rm", "none") != "none" {
        return super::anova2_rm::export(ctx, &g);
    }
    let rows = unique_names(&g.rows);
    let cols = unique_names(&g.cols);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".to_string(), "Column".to_string(), "Value".to_string()]);
    for (r, row) in g.cells.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            for &v in cell {
                csv.line(&[Field::Text(&rows[r]), Field::Text(&cols[c]), Field::Num(Some(v))]);
            }
        }
    }
    let data = csv.finish();
    let interaction = ctx.params.bool("interaction", true);
    let row_name = ctx.s("row_name", "Row Factor");
    let col_name = ctx.s("col_name", "Column Factor");

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par valeur : Row = niveau du facteur des lignes, Column = niveau du \
             facteur des colonnes (le groupe de données), Value = la valeur.",
            "One line per value: Row = level of the row factor, Column = level of the column \
             factor (the data set), Value = the value.",
        ),
    );
    s.section("Les deux facteurs", "The two factors");
    s.note(
        &format!(
            "Facteur des lignes (« {row_name} » dans Variance) et facteur des colonnes \
             (« {col_name} »), avec leurs niveaux dans l'ordre de la table."
        ),
        &format!(
            "Row factor (\"{row_name}\" in Variance) and column factor (\"{col_name}\"), with \
             their levels in the order of the table."
        ),
    );
    s.code(&format!(
        "row_levels <- {}\ncol_levels <- {}\ndata$Row <- factor(data$Row, levels = \
         row_levels)\ndata$Column <- factor(data$Column, levels = col_levels)\nresults <- list()",
        rstr_vec(&rows),
        rstr_vec(&cols)
    ));
    super::noise_rule(&mut s, "data$Value");
    if super::offset_values(g.cells.iter().flatten().flatten()) {
        super::center_note(&mut s);
        s.code("data$Value <- data$Value - mean(data$Value)");
    }
    emit_type3_anova(ctx, &mut s, interaction, &row_name, &col_name);

    let mt = ctx.book.rows("Multiple comparisons");
    if !mt.is_empty() {
        s.code("mse <- ss_resid / df_resid\ndf_err <- df_resid");
        comparisons_from_err(ctx, &mut s, mt, false);
    }
    Ok(ctx.finish(s, ctx.tr("ANOVA à deux facteurs", "Two-way ANOVA").to_string(), CH_GROUPS, data))
}

/// Emits the R code that builds the list `families` of pairwise comparisons.
fn emit_families_code(s: &mut Script, comparisons: &str, conf: &str) {
    match comparisons {
        "within_cols" => {
            s.note(
                "Une famille par colonne : les cases de la colonne sont comparées deux à deux \
                 (une colonne avec une case vide est sautée).",
                "One family per column: the cells of the column are compared in pairs (a column \
                 with an empty cell is skipped).",
            );
            s.code(&format!(
                r"for (cl in col_levels) {{
  cells <- lapply(setNames(row_levels, row_levels),
                  function(rw) data$Value[data$Row == rw & data$Column == cl])
  if (any(lengths(cells) == 0)) next
  families[[cl]] <- compare_pairs(cells, t(combn(length(cells), 2)), mse, df_err, conf = {conf})
}}"
            ));
        }
        "main_cols" | "main_rows" => {
            let (by, levels) = if comparisons == "main_cols" {
                ("Column", "col_levels")
            } else {
                ("Row", "row_levels")
            };
            s.note(
                "Effet principal : toutes les valeurs de chaque niveau sont réunies, quelle que \
                 soit la case.",
                "Main effect: all the values of each level are pooled, whatever the cell.",
            );
            s.code(&format!(
                r#"cells <- lapply(setNames({levels}, {levels}), function(lv) data$Value[data${by} == lv])
families[["Main effect"]] <- compare_pairs(cells, t(combn(length(cells), 2)), mse, df_err,
                                           conf = {conf})"#
            ));
        }
        _ => {
            s.note(
                "Une famille par ligne : les cases de la ligne sont comparées deux à deux (une \
                 ligne avec une case vide est sautée).",
                "One family per row: the cells of the row are compared in pairs (a row with an \
                 empty cell is skipped).",
            );
            s.code(&format!(
                r"for (rw in row_levels) {{
  cells <- lapply(setNames(col_levels, col_levels),
                  function(cl) data$Value[data$Row == rw & data$Column == cl])
  if (any(lengths(cells) == 0)) next
  families[[rw]] <- compare_pairs(cells, t(combn(length(cells), 2)), mse, df_err, conf = {conf})
}}"
            ));
        }
    }
}

/// Emits multiple comparisons for two-way ANOVA (ordinary or RM), assuming `mse` and `df_err`
/// are already defined in R.
pub(super) fn comparisons_from_err(
    ctx: &Ctx<'_>,
    s: &mut Script,
    mt: crate::book::Rows<'_>,
    mixed: bool,
) {
    let test = ctx.s("mc_test", "sidak");
    let comparisons = ctx.s("comparisons", "within_rows");
    s.section("Comparaisons multiples", "Multiple comparisons");
    s.note(
        "Comme le précise le guide, Variance compare les moyennes brutes des cases (ou des \
         lignes, des colonnes), avec le carré moyen résiduel du modèle et ses ddl ; emmeans \
         utiliserait des moyennes ajustées par le modèle, différentes dans le modèle additif.",
        "As the guide says, Variance compares the raw means of the cells (or of the rows, the \
         columns), with the residual mean square of the model and its df; emmeans would use \
         means adjusted by the model, which differ in the additive model.",
    );
    let df_resid = cell(find(ctx.book.rows("ANOVA table"), "Residual"), 1);
    let small_df = df_resid.value().is_some_and(|d| d < 2.0);
    compare_pairs_function(s, &test, small_df);
    s.blank();
    s.code("families <- list()");
    let conf = rnum(ctx.conf());
    emit_families_code(s, &comparisons, &conf);
    let n_families = mt.iter().filter(|r| r.style == RowStyle::Header).count();
    if ctx.s("family", "per_row") == "all" && n_families > 1 {
        let method = family_method(&test);
        s.note(
            "Une seule famille pour toutes les comparaisons : les P non ajustées de toutes les \
             familles sont ajustées ensemble (les intervalles restent ceux de chaque famille).",
            "A single family for every comparison: the unadjusted P values of all the families \
             are adjusted together (the intervals stay those of each family).",
        );
        adjust_functions(s, method);
        adjust_note(s, method);
        s.code(&format!(
            r"p_all <- unlist(lapply(families, function(f) f$p_raw), use.names = FALSE)
p_adj_all <- {adj}
start <- 0
for (f in names(families)) {{
  m <- nrow(families[[f]])
  families[[f]]$p_adj <- p_adj_all[start + seq_len(m)]
  start <- start + m
}}",
            adj = adjust_expr(method, "p_all")
        ));
    }
    s.code(
        r#"for (f in names(families)) {
  cat("\n", f, "\n")
  print(families[[f]][, c("diff", "lo", "hi", "p_adj")])
}"#,
    );
    // Families in Variance's order; the R list has the same order.
    let mut index = 0usize;
    let mut i = 0;
    while i < mt.len() {
        if mt[i].style != RowStyle::Header {
            i += 1;
            continue;
        }
        let title = mt[i].label.clone();
        let end = mt[i + 1..]
            .iter()
            .position(|r| r.style == RowStyle::Header)
            .map_or(mt.len(), |p| i + 1 + p);
        index += 1;
        let frame = format!("families[[{index}]]");
        s.code(&super::mc::store_code(&frame, &format!("{title}:")));
        check_pairs(
            s,
            &PairsCheck {
                frame: &frame,
                rows: &mt[i + 1..end],
                details: &[],
                test: &test,
                ci: true,
                prefix: &format!("{title}: "),
                mixed,
            },
        );
        i = end;
    }
}
