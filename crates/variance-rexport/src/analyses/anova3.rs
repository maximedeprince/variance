//! Three-way ANOVA: ordinary Type III sums of squares or matched REML mixed-effects model
//! (`lme4::lmer`), cell means, and multiple comparisons.

use super::mc::{PairsCheck, check_pairs, compare_pairs_function};
use super::{CH_GROUPS, Ctx, need_raw_values};
use crate::book::{cell, find, find_prefix};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rstr, rstr_vec};
use crate::script::Script;
use crate::{Export, RExportError};
use variance_core::results::RowStyle;

/// Parsed three-way design geometry and long-format observations.
struct Design3 {
    nr: usize,
    bl: usize,
    cl: usize,
    nd: usize,
    row_names: Vec<String>,
    col_names: Vec<String>,
    csv: String,
}

/// Extracts three-way design metadata and builds the long-format CSV.
fn build_design(ctx: &Ctx<'_>) -> Result<Design3, RExportError> {
    let t = ctx.table();
    let bl = ctx.params.f64("b_levels", 2.0).round().max(1.0) as usize;
    let nd = ctx.input.datasets.len();
    if nd < 2 * bl || !nd.is_multiple_of(bl) {
        return Err(RExportError::Data(format!(
            "Three-way ANOVA needs a multiple of {bl} data sets."
        )));
    }
    let cl = nd / bl;
    let active_rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| {
            ctx.input.datasets.iter().any(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .any(|sc| sc.get(r).and_then(variance_core::Cell::num).is_some())
            })
        })
        .collect();
    if active_rows.len() < 2 {
        return Err(RExportError::Data(
            "Three-way ANOVA needs at least two rows (levels of factor A).".into(),
        ));
    }
    let raw_rows: Vec<String> = active_rows
        .iter()
        .map(|&r| {
            let s = t.row_titles.get(r).map_or("", String::as_str).trim();
            if s.is_empty() { format!("Row {}", r + 1) } else { s.to_string() }
        })
        .collect();
    let raw_cols: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let row_names = unique_names(&raw_rows);
    let col_names = unique_names(&raw_cols);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["A".into(), "B".into(), "C".into(), "Replicate".into(), "Value".into()]);
    for (ri, &r) in active_rows.iter().enumerate() {
        for (j, &d) in ctx.input.datasets.iter().enumerate() {
            let b_lvl = (j % bl) + 1;
            let c_lvl = (j / bl) + 1;
            for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
                let Some(v) = sc.get(r).and_then(variance_core::Cell::num) else { continue };
                csv.line(&[
                    Field::Num(Some((ri + 1) as f64)),
                    Field::Num(Some(b_lvl as f64)),
                    Field::Num(Some(c_lvl as f64)),
                    Field::Num(Some((k + 1) as f64)),
                    Field::Num(Some(v)),
                ]);
            }
        }
    }
    Ok(Design3 { nr: active_rows.len(), bl, cl, nd, row_names, col_names, csv: csv.finish() })
}

/// Emits ordinary Type III three-way ANOVA via sum-to-zero contrasts and nested model fits.
fn emit_ordinary(ctx: &Ctx<'_>, s: &mut Script, interaction: bool, fnames: &[String; 3]) {
    s.section("ANOVA à trois facteurs (Type III)", "Three-way ANOVA (Type III)");
    s.note(
        "Sommes des carrés de type III avec contrastes de somme nulle (contr.sum) : chaque \
         terme est évalué par comparaison entre le modèle complet et le modèle sans ce terme.",
        "Type III sums of squares with sum-to-zero contrasts (contr.sum): each term is tested \
         by comparing the full model against the model without that term.",
    );
    let fml = if interaction { "yc ~ A * B * C" } else { "yc ~ A + B + C" };
    let tags = if interaction {
        "c(a = \"A\", b = \"B\", c = \"C\", ab = \"A:B\", ac = \"A:C\", bc = \"B:C\", abc = \"A:B:C\")"
    } else {
        "c(a = \"A\", b = \"B\", c = \"C\")"
    };
    s.code(&format!(
        r#"old_contr <- options(contrasts = c("contr.sum", "contr.poly"))
data$yc <- data$y - mean(data$y)
fit <- lm({fml}, data = data)
df_res <- fit$df.residual
ss_tot <- sum((data$yc - mean(data$yc))^2)
rss_full <- clean(sum(residuals(fit)^2))
ms_res <- if (df_res > 0) rss_full / df_res else NaN
X <- model.matrix(fit); options(old_contr); asg <- attr(X, "assign"); labs <- attr(terms(fit), "term.labels")
tags <- {tags}
for (tag in names(tags)) {{
  idx <- which(labs == tags[[tag]])
  f0 <- lm.fit(X[, asg != idx, drop = FALSE], data$yc)
  ss <- max(0, clean(sum(f0$residuals^2)) - rss_full)
  df <- qr(X)$rank - f0$rank
  fv <- (ss / df) / ms_res
  results[[paste0("ss.", tag)]] <- ss; results[[paste0("df.", tag)]] <- df
  results[[paste0("ms.", tag)]] <- ss / df
  if (df_res > 0) {{ results[[paste0("f.", tag)]] <- fv; results[[paste0("dfd.", tag)]] <- df_res }}
  results[[paste0("p.", tag)]] <- if (df_res > 0) pf(fv, df, df_res, lower.tail = FALSE) else NaN
  results[[paste0("pct.", tag)]] <- 100 * ss / ss_tot
}}
results$ss.resid <- rss_full; results$df.resid <- df_res; results$ms.resid <- ms_res
results$ss.total <- ss_tot; results$df.total <- nrow(data) - 1
mse <- ms_res; df_err <- df_res"#
    ));
    check_anova_table(ctx, s, fnames, false);
}

/// Emits matched three-way ANOVA via REML mixed-effects model (`lme4::lmer`).
fn emit_mixed(
    ctx: &Ctx<'_>,
    s: &mut Script,
    interaction: bool,
    rm: [bool; 3],
    fnames: &[String; 3],
) {
    s.package("lme4");
    s.section(
        "ANOVA à trois facteurs — modèle mixte (REML)",
        "Three-way ANOVA — mixed model (REML)",
    );
    s.note(
        "Plan apparié : un sujet est défini par la sous-colonne au sein des facteurs non \
         appariés ; modèle mixte REML avec intercept aléatoire par sujet et tests F de Wald.",
        "Matched design: a subject is defined by the subcolumn within the non-matched factors; \
         REML mixed model with a random intercept per subject and Wald F tests.",
    );
    let fml_fixed = if interaction { "~ A * B * C" } else { "~ A + B + C" };
    let tags = if interaction {
        "c(a = \"A\", b = \"B\", c = \"C\", ab = \"A:B\", ac = \"A:C\", bc = \"B:C\", abc = \"A:B:C\")"
    } else {
        "c(a = \"A\", b = \"B\", c = \"C\")"
    };
    let rb = |b: bool| if b { "TRUE" } else { "FALSE" };
    s.code(&format!(
        r#"if (!requireNamespace("lme4", quietly = TRUE)) stop({msg})
old_contr <- options(contrasts = c("contr.sum", "contr.poly"))
rm_flags <- c({ra}, {rb_}, {rc})
data$subj <- factor(paste(if (rm_flags[1]) "*" else data$A,
                          if (rm_flags[2]) "*" else data$B,
                          if (rm_flags[3]) "*" else data$C, data$Replicate))
fml_fixed <- {fml_fixed}
fml <- update(fml_fixed, y ~ . + (1 | subj))
ctl <- lme4::lmerControl(optimizer = "bobyqa",
                         optCtrl = list(rhoend = 1e-12, maxfun = 1e5),
                         check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore",
                         calc.derivs = FALSE)
fit <- suppressMessages(lme4::lmer(fml, data = data, REML = TRUE, control = ctl))
dev <- lme4::lmer(fml, data = data, REML = TRUE, devFunOnly = TRUE,
                  control = lme4::lmerControl(check.nobs.vs.nlev = "ignore", check.nobs.vs.nRE = "ignore"))
th <- unname(lme4::getME(fit, "theta")); ols <- NULL
if (th > 0 && dev(0) <= dev(th) + 1e-12 * abs(dev(th))) {{
  ols <- lm(update(fml_fixed, y ~ .), data = data)
  b_fix <- coef(ols); V_fix <- as.matrix(vcov(ols)); s2s <- 0; s2 <- summary(ols)$sigma^2
}} else {{
  b_fix <- lme4::fixef(fit); V_fix <- as.matrix(vcov(fit))
  vc <- as.data.frame(lme4::VarCorr(fit)); s2s <- vc$vcov[vc$grp == "subj"]; s2 <- sigma(fit)^2
}}
X <- model.matrix(fml_fixed, data); asg <- attr(X, "assign"); labs <- attr(terms(fml_fixed), "term.labels")
nsub <- nlevels(data$subj); N <- nrow(data)
term_f <- lapply(strsplit(labs, ":"), function(f) match(f, c("A", "B", "C")))
within <- vapply(term_f, function(f) any(rm_flags[f]), TRUE)
width <- vapply(seq_along(labs), function(t) sum(asg == t), 0)
within_df <- N - nsub - sum(width[within]); between_df <- nsub - 1 - sum(width[!within])
tags <- {tags}
for (t in seq_along(labs)) {{
  df2 <- if (within[t]) within_df else between_df
  idx <- which(asg == t); bb <- b_fix[idx]; VV <- V_fix[idx, idx, drop = FALSE]
  fv <- as.numeric(t(bb) %*% solve(VV, bb)) / length(idx)
  tag <- names(tags)[match(labs[t], tags)]
  results[[paste0("df.", tag)]] <- length(idx); results[[paste0("f.", tag)]] <- fv
  results[[paste0("dfd.", tag)]] <- df2
  results[[paste0("p.", tag)]] <- pf(fv, length(idx), df2, lower.tail = FALSE)
}}
results$sd_subject <- sqrt(s2s); results$sd_resid <- sqrt(s2)
l0 <- as.numeric(logLik(lm(update(fml_fixed, y ~ .), data = data), REML = TRUE))
l1 <- if (is.null(ols)) as.numeric(logLik(fit)) else l0
results$lrt_chi2 <- max(0, 2 * (l1 - l0))
results$lrt_p <- 0.5 * pchisq(results$lrt_chi2, 1, lower.tail = FALSE)"#,
        msg = rstr(ctx.tr(
            "ce script a besoin du paquet lme4 : install.packages(\"lme4\")",
            "this script needs the lme4 package: install.packages(\"lme4\")",
        )),
        ra = rb(rm[0]),
        rb_ = rb(rm[1]),
        rc = rb(rm[2]),
    ));
    check_anova_table(ctx, s, fnames, true);
}

/// Checks residual/total rows (ordinary) or variance components + matching LRT (mixed).
fn check_anova_tail(ctx: &Ctx<'_>, s: &mut Script, at: crate::book::Rows<'_>, mixed: bool) {
    let tol = 1e-4;
    if mixed {
        if let Some(r) = find_prefix(at, "SD of ")
            && r.label != "SD of the residual"
        {
            let sd_res = cell(find(at, "SD of the residual"), 0).value().unwrap_or(0.0);
            s.check_tol(
                "SD of subjects",
                "results$sd_subject",
                cell(Some(r), 0),
                tol,
                1e-4 * sd_res.abs(),
            );
        }
        s.check_tol(
            "SD of the residual",
            "results$sd_resid",
            cell(find(at, "SD of the residual"), 0),
            tol,
            0.0,
        );
        let m = ctx.book.section("ANOVA table", "Effectiveness of the matching");
        if !m.is_empty() {
            s.check_tol(
                "Matching LRT chi-square",
                "results$lrt_chi2",
                cell(find(m, "Chi-square (likelihood ratio)"), 0),
                tol,
                1e-5,
            );
            s.check_tol(
                "Matching LRT P value",
                "results$lrt_p",
                cell(find(m, "P value"), 0),
                tol,
                1e-5,
            );
        }
    } else {
        let res = find(at, "Residual");
        s.check("Residual: SS", "results$ss.resid", cell(res, 0));
        s.check("Residual: DF", "results$df.resid", cell(res, 1));
        s.check("Residual: MS", "results$ms.resid", cell(res, 2));
        let tot = find(at, "Total");
        s.check("Total: SS", "results$ss.total", cell(tot, 0));
        s.check("Total: DF", "results$df.total", cell(tot, 1));
    }
}

/// Checks every term, residual/total or random-effect SD, and LRT row in `ANOVA table`.
fn check_anova_table(ctx: &Ctx<'_>, s: &mut Script, fnames: &[String; 3], mixed: bool) {
    let at = ctx.book.rows("ANOVA table");
    let cols = ctx.book.columns("ANOVA table");
    let col = |name: &str| cols.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    let tol = 1e-4;
    for r in at.iter().filter(|r| r.style == RowStyle::Normal) {
        let tag: Option<String> = r
            .label
            .split(" × ")
            .map(|part| fnames.iter().position(|n| n == part).map(|i| ['a', 'b', 'c'][i]))
            .collect();
        let Some(tag) = tag else { continue };
        if !mixed {
            s.check(format!("{}: SS", r.label), format!("results$ss.{tag}"), cell(Some(r), 0));
            s.check(format!("{}: MS", r.label), format!("results$ms.{tag}"), cell(Some(r), 2));
            s.check(
                format!("{}: share (%)", r.label),
                format!("results$pct.{tag}"),
                cell(Some(r), pct_col),
            );
        }
        s.check(format!("{}: DF", r.label), format!("results$df.{tag}"), cell(Some(r), 1));
        if mixed {
            s.check_tol(
                format!("{}: F", r.label),
                format!("results$f.{tag}"),
                cell(Some(r), f_col),
                tol,
                0.0,
            );
            s.check(
                format!("{}: DFd", r.label),
                format!("results$dfd.{tag}"),
                cell(Some(r), dfd_col),
            );
            s.check_tol(
                format!("{}: P value", r.label),
                format!("results$p.{tag}"),
                cell(Some(r), p_col),
                tol,
                0.0,
            );
        } else {
            s.check(format!("{}: F", r.label), format!("results$f.{tag}"), cell(Some(r), f_col));
            s.check(
                format!("{}: DFd", r.label),
                format!("results$dfd.{tag}"),
                cell(Some(r), dfd_col),
            );
            s.check(
                format!("{}: P value", r.label),
                format!("results$p.{tag}"),
                cell(Some(r), p_col),
            );
        }
    }
    check_anova_tail(ctx, s, at, mixed);
}

/// Emits cell means and multiple comparisons checks for three-way ANOVA.
fn emit_means_and_mc(ctx: &Ctx<'_>, s: &mut Script, d: &Design3, mixed: bool) {
    let mt_means = ctx.book.rows("Cell means");
    if !mt_means.is_empty() {
        s.section("Moyennes des cases", "Cell means");
        s.code(&format!(
            r"for (ri in seq_len({nr})) for (j in seq_len({nd})) {{
  bv <- (j - 1L) %% {bl}L + 1L; cv <- (j - 1L) %/% {bl}L + 1L
  x <- data$Value[as.integer(data$A) == ri & as.integer(data$B) == bv & as.integer(data$C) == cv]
  results[[sprintf('mean.%d.%d', ri - 1L, j - 1L)]] <- if (length(x)) mean(x) else NaN
}}",
            nr = d.nr,
            nd = d.nd,
            bl = d.bl
        ));
        for (i, r) in mt_means.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
            for j in 0..d.nd {
                s.check(
                    format!("Cell mean ({}, {})", r.label, d.col_names[j]),
                    format!("results[['mean.{i}.{j}']]"),
                    cell(Some(r), j),
                );
            }
        }
    }
    let mt = ctx.book.rows("Multiple comparisons");
    if mt.is_empty() {
        return;
    }
    let scheme = ctx.s("comparisons", "none");
    let mut test = ctx.s("mc_test", "tukey");
    if test == "dunnett" && !matches!(scheme.as_str(), "control" | "rows_control") {
        test = "sidak".into();
    }
    s.section("Comparaisons multiples", "Multiple comparisons");
    if !mixed {
        let df_resid = cell(find(ctx.book.rows("ANOVA table"), "Residual"), 1);
        let small_df = df_resid.value().is_some_and(|v| v < 2.0);
        compare_pairs_function(s, &test, small_df);
        s.blank();
    }
    emit_mc3_body(ctx, s, d, &scheme, &test, mixed, mt);
}

/// Emits the R code building the pair list and comparing means/contrasts for three-way ANOVA.
fn emit_mc3_body(
    ctx: &Ctx<'_>,
    s: &mut Script,
    d: &Design3,
    scheme: &str,
    test: &str,
    mixed: bool,
    mt: crate::book::Rows<'_>,
) {
    let by_rows = matches!(scheme, "rows" | "rows_control");
    let ctl_row = (ctx.params.f64("control_row", 1.0).round() as usize).clamp(1, d.nr);
    s.code(&format!(
        r#"nr <- {nr}L; bl <- {bl}L; cl <- {cl}L; nd <- {nd}L; by_rows <- {by_rows}
row_t <- {row_t}; col_t <- {col_t}
k_mc <- if (by_rows) nr else nr * nd
level_of <- function(gi) {{ r <- (gi - 1L) %/% nd + 1L; dd <- (gi - 1L) %% nd; c(r, dd %% bl + 1L, dd %/% bl + 1L) }}
gname <- function(gi) if (by_rows) row_t[gi] else paste0(row_t[(gi - 1L) %/% nd + 1L], ":", col_t[(gi - 1L) %% nd + 1L])
allp <- if (k_mc > 1L) t(combn(k_mc, 2L)) else matrix(0L, 0L, 2L)
pairs <- switch({scheme},
  all = allp, rows = allp, control = cbind(1L, 2:k_mc),
  one_factor = allp[apply(allp, 1, function(pr) sum(level_of(pr[1]) != level_of(pr[2])) == 1L), , drop = FALSE],
  below = cbind(seq_len(nd), nd + seq_len(nd)),
  rows_control = cbind({ctl_row}L, setdiff(seq_len(k_mc), {ctl_row}L)))
cell_vals <- function(gi) {{
  if (by_rows) data$y[as.integer(data$A) == gi]
  else {{ lv <- level_of(gi); data$y[as.integer(data$A) == lv[1] & as.integer(data$B) == lv[2] & as.integer(data$C) == lv[3]] }}
}}
filled <- vapply(seq_len(k_mc), function(gi) length(cell_vals(gi)) > 0L, TRUE)
pairs <- pairs[filled[pairs[, 1]] & filled[pairs[, 2]], , drop = FALSE]
used <- sort(unique(as.vector(pairs)))"#,
        nr = d.nr,
        bl = d.bl,
        cl = d.cl,
        nd = d.nd,
        by_rows = if by_rows { "TRUE" } else { "FALSE" },
        row_t = rstr_vec(&d.row_names),
        col_t = rstr_vec(&d.col_names),
        scheme = rstr(scheme),
    ));
    if mixed {
        super::mc::adjust_functions(
            s,
            match test {
                "holm_sidak" => "holm_sidak",
                "fdr_bky" => "fdr_bky",
                _ => "",
            },
        );
        emit_mixed_mc3_code(ctx, s, test);
    } else {
        s.code(&format!(
            r#"groups_mc <- lapply(setNames(used, vapply(used, gname, "")), cell_vals)
pr_mc <- cbind(match(pairs[, 1], used), match(pairs[, 2], used))
mc <- compare_pairs(groups_mc, pr_mc, mse, df_err, conf = {})
print(mc)"#,
            rnum(ctx.conf())
        ));
    }
    s.code(&super::mc::store_code("mc", ""));
    check_pairs(
        s,
        &PairsCheck {
            frame: "mc",
            rows: mt,
            details: &[],
            test,
            ci: super::mc::has_ci(test),
            prefix: "",
            mixed,
        },
    );
}

/// Emits contrast-based multiple comparisons for matched (REML) three-way ANOVA.
fn emit_mixed_mc3_code(ctx: &Ctx<'_>, s: &mut Script, test: &str) {
    let conf = rnum(ctx.conf());
    let adj = super::mc::adjust_expr(
        match test {
            "bonferroni" => "bonferroni",
            "sidak" | "dunnett" => "sidak",
            "holm_sidak" => "holm_sidak",
            "hochberg" => "hochberg",
            "fdr_bky" => "fdr_bky",
            "fdr_bh" => "fdr_bh",
            "fdr_by" => "fdr_by",
            _ => "none",
        },
        "p_raw",
    );
    s.code(&format!(
        r#"xrow <- function(mat) {{
  ndf <- data.frame(A = factor(mat[, 1], levels = seq_len(nr)),
                    B = factor(mat[, 2], levels = seq_len(bl)),
                    C = factor(mat[, 3], levels = seq_len(cl)))
  colMeans(model.matrix(fml_fixed, ndf))
}}
des <- function(gi) if (by_rows) xrow(t(sapply(seq_len(nd), function(dd) c(gi, (dd - 1L) %% bl + 1L, (dd - 1L) %/% bl + 1L)))) else xrow(matrix(level_of(gi), 1))
est <- t(apply(pairs, 1, function(pr) {{
  l <- des(pr[1]) - des(pr[2])
  w <- if (by_rows) rm_flags[1] else all(level_of(pr[1]) == level_of(pr[2]) | rm_flags)
  c(sum(l * b_fix), sqrt(max(0, as.numeric(t(l) %*% V_fix %*% l))), if (w) within_df else between_df)
}}))
diff_v <- est[, 1]; se_v <- est[, 2]; df_v <- est[, 3]; m_c <- nrow(pairs); k_u <- length(used)
if ({is_tukey}) {{
  q_v <- abs(diff_v) / (se_v / sqrt(2))
  p_adj <- ptukey(q_v, k_u, df_v, lower.tail = FALSE)
  hw <- qtukey({conf}, k_u, df_v) / sqrt(2) * se_v
}} else {{
  t_v <- abs(diff_v) / se_v
  p_raw <- 2 * pt(-t_v, df_v)
  p_adj <- {adj}
  hw <- if ({is_bonf}) qt(1 - (1 - {conf}) / (2 * m_c), df_v) * se_v else
        if ({is_sidak}) qt(1 - (1 - {conf}^(1 / m_c)) / 2, df_v) * se_v else
        qt(0.5 + {conf} / 2, df_v) * se_v
}}
mc <- data.frame(diff = diff_v,
                 lo = if ({has_ci}) diff_v - hw else rep(NaN, length(diff_v)),
                 hi = if ({has_ci}) diff_v + hw else rep(NaN, length(diff_v)),
                 p_adj = p_adj,
                 se = se_v, stat = abs(diff_v) / se_v, df = df_v, p_raw = 2 * pt(-abs(diff_v) / se_v, df_v))
rownames(mc) <- paste(vapply(pairs[, 1], gname, ""), "vs.", vapply(pairs[, 2], gname, ""))
print(mc)"#,
        has_ci = if super::mc::has_ci(test) { "TRUE" } else { "FALSE" },
        is_tukey = if test == "tukey" { "TRUE" } else { "FALSE" },
        is_bonf = if test == "bonferroni" { "TRUE" } else { "FALSE" },
        is_sidak = if matches!(test, "sidak" | "dunnett") { "TRUE" } else { "FALSE" },
    ));
}

/// Exports a three-way ANOVA results sheet to CSV and R.
pub fn export(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    need_raw_values(ctx.table())?;
    let d = build_design(ctx)?;
    let interaction = ctx.params.bool("interaction", true);
    let rm = [
        ctx.params.bool("rm_a", false),
        ctx.params.bool("rm_b", false),
        ctx.params.bool("rm_c", false),
    ];
    let mixed = rm.iter().any(|&b| b);
    let fnames =
        [ctx.s("a_name", "Factor A"), ctx.s("b_name", "Factor B"), ctx.s("c_name", "Factor C")];
    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Une ligne par mesure : niveaux des trois facteurs A, B, C, indice de réplicat et valeur.",
            "One row per measurement: levels of factors A, B, C, replicate index and value.",
        ),
    );
    s.section("Les trois facteurs", "The three factors");
    s.code(&format!(
        "data$A <- factor(data$A, levels = seq_len({}L))\ndata$B <- factor(data$B, levels = \
         seq_len({}L))\ndata$C <- factor(data$C, levels = seq_len({}L))\nresults <- list()",
        d.nr, d.bl, d.cl
    ));
    super::noise_rule(&mut s, "data$Value");
    s.code("data$y <- data$Value - data$Value[1]");
    if mixed {
        emit_mixed(ctx, &mut s, interaction, rm, &fnames);
    } else {
        emit_ordinary(ctx, &mut s, interaction, &fnames);
    }
    emit_means_and_mc(ctx, &mut s, &d, mixed);
    if mixed {
        s.code("options(old_contr)");
    }
    let title = ctx.tr("ANOVA à trois facteurs", "Three-way ANOVA");
    Ok(ctx.finish(s, title.to_string(), CH_GROUPS, d.csv))
}
