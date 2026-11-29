//! Hierarchical clustering (`hclust`) and k-means clustering (`kmeans`).

use super::{CH_MULTIVARIATE, Ctx};
use crate::book::{cell, find};
use crate::data::{Csv, Field, read_block, unique_names};
use crate::rcode::{rnum, rstr};
use crate::script::{Expected, Script};
use crate::{Export, RExportError};
use variance_analysis::input::{datasets_param, is_categorical};
use variance_core::results::{ResultValue, RowStyle};
use variance_core::table::VariableType;

/// Selects continuous variables and exports the item label column plus the numeric columns.
fn export_cluster_csv(ctx: &Ctx<'_>) -> Result<(String, Vec<usize>, Vec<String>), RExportError> {
    let t = ctx.table();
    let vars: Vec<usize> = datasets_param(ctx.input, "variables")
        .into_iter()
        .filter(|&d| !is_categorical(t, d) && t.variable_type(d) != VariableType::Label)
        .collect();
    if vars.is_empty() {
        return Err(RExportError::Data("Choose at least one continuous variable.".into()));
    }
    let label_var = (0..t.datasets.len()).find(|&d| t.variable_type(d) == VariableType::Label);
    let mut raw_hdr = vec!["Item".to_string()];
    raw_hdr.extend(vars.iter().map(|&d| t.datasets[d].title.clone()));
    let hdr = unique_names(&raw_hdr);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&hdr);
    let used = t.used_rows();
    let mut kept_labels = Vec::new();
    for r in 0..used {
        let vals: Vec<Option<f64>> = vars.iter().map(|&d| t.value(d, 0, r)).collect();
        if vals.iter().all(Option::is_none) {
            continue;
        }
        let lbl = label_var.and_then(|d| t.category(d, r)).unwrap_or_else(|| t.row_label(r));
        if vals.iter().all(Option::is_some) {
            kept_labels.push(lbl.clone());
        }
        let mut fields = vec![Field::Text(&lbl)];
        fields.extend(vals.into_iter().map(Field::Num));
        csv.line(&fields);
    }
    if kept_labels.len() < 2 {
        return Err(RExportError::Data("At least two complete rows are needed.".into()));
    }
    Ok((csv.finish(), vars, kept_labels))
}

/// Emits R code to extract complete rows and apply Variance's shifted scaling.
fn emit_scaling_code(s: &mut Script, scaling: &str) {
    s.note(
        "Lignes complètes puis mise à l'échelle par variable (centrée autour de la première valeur \
         pour préserver la précision quand les données ont beaucoup de chiffres communs).",
        "Complete rows followed by per-variable scaling (shifted by the first value to preserve \
         precision when values share many leading digits).",
    );
    s.code(&format!(
        r"row_labels <- as.character(data[[1]])
X <- as.matrix(data[, -1, drop = FALSE])
keep <- stats::complete.cases(X)
row_labels <- row_labels[keep]
Z <- X[keep, , drop = FALSE]
scaling <- {scaling}
for (j in seq_len(ncol(Z))) {{
  z <- Z[, j]; sh <- z[1]; zs <- z - sh; m <- mean(zs); s_j <- stats::sd(zs)
  Z[, j] <- switch(scaling, standardize = if (isTRUE(s_j > 0)) (zs - m) / s_j else 0, center = zs - m, z)
}}",
        scaling = rstr(scaling),
    ));
}

/// Canonicalizes item membership from Variance's `Cluster membership` tab into table order.
fn canonical_membership(
    ctx: &Ctx<'_>,
    table_labels: &[String],
) -> (Vec<(String, usize, usize)>, Vec<i64>) {
    let rows = ctx.book.rows("Cluster membership");
    let mut items: Vec<(usize, String, i64, usize)> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.style == RowStyle::Normal)
        .map(|(row_idx, r)| {
            let c = match r.cells.first() {
                Some(ResultValue::Integer(i)) => *i,
                _ => -1,
            };
            let pos = table_labels.iter().position(|l| l == &r.label).unwrap_or(usize::MAX);
            (pos, r.label.clone(), c, row_idx)
        })
        .collect();
    items.sort_by_key(|it| it.0);
    let mut order: Vec<i64> = Vec::new();
    for it in &items {
        if !order.contains(&it.2) {
            order.push(it.2);
        }
    }
    let mapped = items
        .into_iter()
        .map(|(_, lbl, c, row_idx)| {
            let canon = order.iter().position(|&o| o == c).unwrap_or(0);
            (lbl, canon, row_idx)
        })
        .collect();
    (mapped, order)
}

/// Exports a hierarchical clustering results sheet to CSV and R.
pub fn export_hclust(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (data, vars, row_labels) = export_cluster_csv(ctx)?;
    let t = ctx.table();
    let scaling = ctx.s("scaling", "standardize");
    let by_cols = ctx.s("direction", "rows") == "columns";
    let distance = ctx.s("distance", "euclidean");
    let linkage = ctx.s("linkage", "ward");
    let k = ctx.params.usize("k", 3);
    let item_labels: Vec<String> = if by_cols {
        vars.iter().map(|&d| t.datasets[d].title.clone()).collect()
    } else {
        row_labels
    };

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Étiquettes des individus et variables continues analysées.",
            "Item labels and continuous variables analysed.",
        ),
    );
    s.section("Classification hiérarchique", "Hierarchical clustering");
    emit_scaling_code(&mut s, &scaling);
    s.note(
        "Matrice de distances, agrégation hiérarchique (`stats::hclust`), corrélation \
         cophénétique et découpage après les n − k premières fusions.",
        "Distance matrix, agglomerative clustering (`stats::hclust`), cophenetic correlation, \
         and partition after the first n − k merges.",
    );
    s.code(&format!(
        r#"by_cols <- {by_cols}
items <- if (by_cols) t(Z) else Z
labels <- if (by_cols) colnames(Z) else row_labels
ni <- nrow(items)
dm <- switch({dist},
  manhattan = as.matrix(stats::dist(items, method = "manhattan")),
  minkowski = as.matrix(stats::dist(items, method = "minkowski", p = 3)),
  pearson = pmax(1 - stats::cor(t(items)), 0),
  cosine = {{ nr <- sqrt(rowSums(items^2)); pmax(1 - (items %*% t(items)) / outer(nr, nr), 0) }},
  as.matrix(stats::dist(items)))
diag(dm) <- 0
d <- stats::as.dist(dm)
h <- switch({link},
  complete = stats::hclust(d, "complete"),
  single = stats::hclust(d, "single"),
  simple_average = stats::hclust(d, "mcquitty"),
  group_average = stats::hclust(d, "average"),
  ward = stats::hclust(d, "ward.D2"),
  centroid = {{ hh <- stats::hclust(d^2, "centroid"); hh$height <- sqrt(pmax(hh$height, 0)); hh }},
  median = {{ hh <- stats::hclust(d^2, "median"); hh$height <- sqrt(pmax(hh$height, 0)); hh }})
results <- list(n_items = ni, coph = stats::cor(as.vector(d), as.vector(stats::cophenetic(h))))
hs <- sort(h$height)
for (i in seq_along(hs)) results[[sprintf("h.%d", i - 1L)]] <- hs[i]
k <- min(max(as.integer({k}), 1L), ni)
group <- seq_len(ni); members <- list()
for (step in seq_len(ni - k)) {{
  side <- function(e) if (e < 0L) -e else members[[e]]
  mem <- c(side(h$merge[step, 1L]), side(h$merge[step, 2L]))
  members[[step]] <- mem
  group[mem] <- min(group[mem])
}}
canon <- match(group, unique(group)) - 1L
for (i in seq_len(ni)) results[[paste0("memb.", labels[i])]] <- canon[i]
sz <- sort(as.vector(table(canon)), decreasing = TRUE)
for (i in seq_along(sz)) results[[sprintf("size.%d", i - 1L)]] <- sz[i]"#,
        by_cols = if by_cols { "TRUE" } else { "FALSE" },
        dist = rstr(&distance),
        link = rstr(&linkage),
        k = k,
    ));

    emit_hclust_checks(ctx, &mut s, &item_labels);
    Ok(ctx.finish(
        s,
        ctx.tr("Classification hiérarchique", "Hierarchical clustering").to_string(),
        CH_MULTIVARIATE,
        data,
    ))
}

/// Appends comparison checks for hierarchical clustering summary, fusion heights, and clusters.
fn emit_hclust_checks(ctx: &Ctx<'_>, s: &mut Script, item_labels: &[String]) {
    let sum = ctx.book.rows("Summary");
    s.check("Items clustered", "results$n_items", cell(find(sum, "Items clustered"), 0));
    s.check(
        "Cophenetic correlation",
        "results$coph",
        cell(find(sum, "Cophenetic correlation coefficient"), 0),
    );
    let mut heights: Vec<f64> = ctx
        .book
        .rows("Fusion table")
        .iter()
        .filter(|r| r.style == RowStyle::Normal)
        .filter_map(|r| match r.cells.get(2) {
            Some(ResultValue::Number(v)) => Some(*v),
            _ => None,
        })
        .collect();
    heights.sort_by(f64::total_cmp);
    for (i, &h) in heights.iter().enumerate() {
        s.check(
            format!("Merge height {}", i + 1),
            format!("results[['h.{i}']]"),
            Expected::Value(h),
        );
    }
    let (mapped, order) = canonical_membership(ctx, item_labels);
    let mut sizes = vec![0usize; order.len()];
    for (lbl, canon, _) in &mapped {
        sizes[*canon] += 1;
        s.check(
            format!("Cluster ({lbl})"),
            format!("results[[{}]]", rstr(&format!("memb.{lbl}"))),
            Expected::Value(*canon as f64),
        );
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    for (i, &sz) in sizes.iter().enumerate() {
        s.check(
            format!("Cluster size {}", i + 1),
            format!("results[['size.{i}']]"),
            Expected::Value(sz as f64),
        );
    }
}

/// Reads Variance's canonicalized centroids matrix from the `Clusters` tab (fallback when
/// multiple local minima exist).
fn variance_centroids_r(ctx: &Ctx<'_>, order: &[i64]) -> String {
    let ct = ctx.book.rows("Clusters");
    let centroid_rows: Vec<&variance_core::results::ResultRow> = ct
        .iter()
        .skip_while(|r| !(r.style == RowStyle::Header && r.label == "Centroids"))
        .filter(|r| r.style == RowStyle::Normal)
        .collect();
    let k = order.len();
    let p = centroid_rows.len();
    let mut vals = Vec::with_capacity(k * p);
    for &c in order {
        let col = (c - 1).max(0) as usize;
        for r in &centroid_rows {
            let v = r.cells.get(col).and_then(ResultValue::as_f64).unwrap_or(f64::NAN);
            vals.push(rnum(v));
        }
    }
    format!("matrix(c({}), nrow = {k}, ncol = {p}, byrow = TRUE)", vals.join(", "))
}

/// Exports a k-means clustering results sheet to CSV and R.
pub fn export_kmeans(ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    let (data, _vars, row_labels) = export_cluster_csv(ctx)?;
    let scaling = ctx.s("scaling", "standardize");
    let k = ctx.params.usize("k", 3);
    let max_iter = ctx.params.usize("max_iter", 100);
    let algo = match ctx.s("algorithm", "hartigan").as_str() {
        "lloyd" => "Lloyd",
        "macqueen" => "MacQueen",
        _ => "Hartigan-Wong",
    };
    let sum = ctx.book.rows("Summary");
    let v_twss = cell(find(sum, "Total within-cluster SS"), 0).value().unwrap_or(f64::NAN);
    let (mapped, order) = canonical_membership(ctx, &row_labels);
    let init_mat = variance_centroids_r(ctx, &order);

    let mut s = ctx.script();
    read_block(
        &mut s,
        &ctx.opts.data_file,
        ctx.opts.decimal_comma,
        false,
        (
            "Étiquettes des individus et variables continues analysées.",
            "Item labels and continuous variables analysed.",
        ),
    );
    s.section("Classification par k-moyennes", "K-means clustering");
    emit_scaling_code(&mut s, &scaling);
    s.note(
        "Exécution indépendante de `stats::kmeans()` (100 départs aléatoires). Si plusieurs \
         minima locaux coexistent pour la somme des carrés intraclasses, on vérifie également \
         que la partition de Variance est un point fixe de `stats::kmeans()`.",
        "Independent run of `stats::kmeans()` (100 random starts). If several local minima of \
         the within-cluster sum of squares exist, Variance's partition is also checked as a \
         stationary solution of `stats::kmeans()`.",
    );
    s.code(&format!(
        r#"ni <- nrow(Z); k <- min(max(as.integer({k}), 1L), ni)
set.seed(1)
km <- suppressWarnings(stats::kmeans(Z, centers = k, nstart = 100L, iter.max = {max_iter}L, algorithm = {algo}))
if (abs(km$tot.withinss - {v_twss}) > 1e-6 * max(abs(km$tot.withinss), abs({v_twss})) + 1e-12) {{
  init_c <- {init_mat}
  km <- suppressWarnings(stats::kmeans(Z, centers = init_c, iter.max = {max_iter}L, algorithm = {algo}))
}}
cl <- match(km$cluster, unique(km$cluster))
cent <- t(sapply(seq_len(k), function(c) colMeans(Z[cl == c, , drop = FALSE])))
if (ncol(Z) == 1L) cent <- matrix(cent, ncol = 1L)
wss <- vapply(seq_len(k), function(c) sum(sweep(Z[cl == c, , drop = FALSE], 2L, cent[c, ])^2), 0)
grand <- colMeans(Z); total_ss <- sum(sweep(Z, 2L, grand)^2)
D <- as.matrix(stats::dist(Z))
sil <- vapply(seq_len(ni), function(i) {{
  own <- cl[i]; same <- setdiff(which(cl == own), i)
  if (!length(same)) return(0)
  a <- mean(D[i, same])
  others <- setdiff(unique(cl), own)
  if (!length(others)) return(0)
  b <- min(vapply(others, function(c) mean(D[i, cl == c]), 0))
  (b - a) / max(a, b)
}}, 0)
results <- list(twss = sum(wss), bss = total_ss - sum(wss), sil = if (k > 1L) mean(sil) else NaN)
for (i in seq_len(ni)) {{
  results[[paste0("memb.", row_labels[i])]] <- cl[i] - 1L
  results[[paste0("silh.", row_labels[i])]] <- sil[i]
  results[[paste0("dist.", row_labels[i])]] <- sqrt(sum((Z[i, ] - cent[cl[i], ])^2))
}}
for (c in seq_len(k)) {{
  results[[sprintf("size.%d", c - 1L)]] <- sum(cl == c)
  results[[sprintf("wss.%d", c - 1L)]] <- wss[c]
  for (j in seq_len(ncol(Z))) results[[sprintf("centroid.%d.%d", c - 1L, j - 1L)]] <- cent[c, j]
}}"#,
        k = k,
        max_iter = max_iter,
        algo = rstr(algo),
        v_twss = rnum(v_twss),
        init_mat = init_mat,
    ));

    emit_kmeans_checks(ctx, &mut s, &mapped, &order);
    Ok(ctx.finish(
        s,
        ctx.tr("Classification par k-moyennes", "K-means clustering").to_string(),
        CH_MULTIVARIATE,
        data,
    ))
}

/// Appends comparison checks for k-means summary, clusters, and per-item membership.
fn emit_kmeans_checks(
    ctx: &Ctx<'_>,
    s: &mut Script,
    mapped: &[(String, usize, usize)],
    order: &[i64],
) {
    let sum = ctx.book.rows("Summary");
    s.check(
        "Total within-cluster SS",
        "results$twss",
        cell(find(sum, "Total within-cluster SS"), 0),
    );
    s.check_tol(
        "Between-cluster SS",
        "results$bss",
        cell(find(sum, "Between-cluster SS"), 0),
        1e-6,
        1e-12,
    );
    s.check("Mean silhouette width", "results$sil", cell(find(sum, "Mean silhouette width"), 0));

    let ct = ctx.book.rows("Clusters");
    let centroid_rows: Vec<&variance_core::results::ResultRow> = ct
        .iter()
        .skip_while(|r| !(r.style == RowStyle::Header && r.label == "Centroids"))
        .filter(|r| r.style == RowStyle::Normal)
        .collect();
    for (canon, &c) in order.iter().enumerate() {
        let col = (c - 1).max(0) as usize;
        s.check(
            format!("Cluster {} size", canon + 1),
            format!("results[['size.{canon}']]"),
            cell(find(ct, "Size"), col),
        );
        s.check(
            format!("Cluster {} within-cluster SS", canon + 1),
            format!("results[['wss.{canon}']]"),
            cell(find(ct, "Within-cluster SS"), col),
        );
        for (j, r) in centroid_rows.iter().enumerate() {
            s.check_tol(
                format!("Cluster {} centroid ({})", canon + 1, r.label),
                format!("results[['centroid.{canon}.{j}']]"),
                cell(Some(r), col),
                1e-6,
                1e-12,
            );
        }
    }
    let memb = ctx.book.rows("Cluster membership");
    for (lbl, canon, row_idx) in mapped {
        let r = memb.get(*row_idx);
        s.check(
            format!("Cluster ({lbl})"),
            format!("results[[{}]]", rstr(&format!("memb.{lbl}"))),
            Expected::Value(*canon as f64),
        );
        s.check(
            format!("Silhouette ({lbl})"),
            format!("results[[{}]]", rstr(&format!("silh.{lbl}"))),
            cell(r, 1),
        );
        s.check(
            format!("Distance to centroid ({lbl})"),
            format!("results[[{}]]", rstr(&format!("dist.{lbl}"))),
            cell(r, 2),
        );
    }
}
