//! Hierarchical clustering (`hclust` via `scipy.cluster.hierarchy`) and k-means clustering
//! (`kmeans`: Forgy/Lloyd, MacQueen, and Hartigan-Wong).

use super::Ctx;
use crate::script::{
    Csv, CsvField, PyScript, find, num, pybool, pynum, pynum_list, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_analysis::input::{datasets_param, is_categorical};
use variance_core::results::{ResultValue, RowStyle};
use variance_core::table::VariableType;

/// Prepared CSV and metadata for hierarchical and k-means clustering.
struct ClusterData {
    csv: String,
    vars: Vec<usize>,
    row_labels: Vec<String>,
    var_cols: Vec<String>,
}

/// Selects continuous variables and exports the item label column plus the numeric columns.
fn export_cluster_csv(ctx: &Ctx<'_>) -> Result<ClusterData, PyExportError> {
    let t = ctx.table();
    let vars: Vec<usize> = datasets_param(ctx.input, "variables")
        .into_iter()
        .filter(|&d| !is_categorical(t, d) && t.variable_type(d) != VariableType::Label)
        .collect();
    if vars.is_empty() {
        return Err(PyExportError::Data("Choose at least one continuous variable.".into()));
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
        let mut fields = vec![CsvField::Text(&lbl)];
        fields.extend(vals.into_iter().map(CsvField::Num));
        csv.row(&fields);
    }
    if kept_labels.len() < 2 {
        return Err(PyExportError::Data("At least two complete rows are needed.".into()));
    }
    let var_cols = hdr[1..].to_vec();
    Ok(ClusterData { csv: csv.finish(), vars, row_labels: kept_labels, var_cols })
}

/// Complete-case extraction and shifted column scaling matching Variance.
const SCALING_PY: &str = r"row_labels_all = raw_cols['Item']
X_raw = np.column_stack([col_nums(c) for c in VAR_COLS])
keep = np.all(np.isfinite(X_raw), axis=1)
row_labels = [row_labels_all[i] for i in range(len(row_labels_all)) if keep[i]]
Z = X_raw[keep].copy()
for j in range(Z.shape[1]):
    z = Z[:, j]
    sh = z[0]
    zs = z - sh
    m = float(np.mean(zs))
    s_j = float(np.std(zs, ddof=1)) if len(zs) > 1 else 0.0
    if SCALING == 'standardize':
        Z[:, j] = (zs - m) / s_j if s_j > 0.0 else 0.0
    elif SCALING == 'center':
        Z[:, j] = zs - m";

/// Canonicalizes item membership from Variance's `Cluster membership` tab into table order.
fn canonical_membership(
    ctx: &Ctx<'_>,
    table_labels: &[String],
) -> (Vec<(String, usize, usize)>, Vec<i64>) {
    let rows = ctx.book().rows("Cluster membership");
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

/// Hierarchical clustering via `scipy.cluster.hierarchy` and `scipy.spatial.distance`.
const HCLUST_PY: &str = r"from scipy.cluster import hierarchy
from scipy.spatial import distance

items = Z.T if BY_COLS else Z
labels = ITEM_LABELS if BY_COLS else row_labels
ni = items.shape[0]
if DIST_NAME == 'manhattan':
    d = distance.pdist(items, metric='cityblock')
elif DIST_NAME == 'minkowski':
    d = distance.pdist(items, metric='minkowski', p=3.0)
elif DIST_NAME == 'pearson':
    with np.errstate(all='ignore'):
        dm = np.maximum(1.0 - np.corrcoef(items), 0.0)
    np.fill_diagonal(dm, 0.0)
    d = distance.squareform(dm, checks=False)
elif DIST_NAME == 'cosine':
    with np.errstate(all='ignore'):
        nr = np.linalg.norm(items, axis=1)
        dm = np.maximum(1.0 - (items @ items.T) / np.outer(nr, nr), 0.0)
    np.fill_diagonal(dm, 0.0)
    d = distance.squareform(dm, checks=False)
else:
    d = distance.pdist(items, metric='euclidean')

link_map = {
    'complete': 'complete',
    'single': 'single',
    'simple_average': 'weighted',
    'group_average': 'average',
    'ward': 'ward',
    'centroid': 'centroid',
    'median': 'median',
}
Z_link = hierarchy.linkage(d, method=link_map[LINK_NAME])
coph_r = float(hierarchy.cophenet(Z_link, d)[0])
results['n_items'] = float(ni)
results['coph'] = coph_r
hs = np.sort(Z_link[:, 2])
for i, h in enumerate(hs):
    results[f'h.{i}'] = float(h)

k = min(max(K_VAL, 1), ni)
group = list(range(ni))
members = []
for step in range(ni - k):
    a, b = int(Z_link[step, 0]), int(Z_link[step, 1])
    ma = [a] if a < ni else members[a - ni]
    mb = [b] if b < ni else members[b - ni]
    mem = ma + mb
    members.append(mem)
    gmin = min(group[idx] for idx in mem)
    for idx in mem:
        group[idx] = gmin

seen = []
canon = []
for g in group:
    if g not in seen:
        seen.append(g)
    canon.append(seen.index(g))
for i, lbl in enumerate(labels):
    results[f'memb.{lbl}'] = float(canon[i])
sz = sorted((canon.count(c) for c in range(len(seen))), reverse=True)
for i, s_v in enumerate(sz):
    results[f'size.{i}'] = float(s_v)";

/// Exports a hierarchical clustering results sheet to CSV + Python.
pub(crate) fn export_hclust(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let ClusterData { csv: data, vars, row_labels, var_cols } = export_cluster_csv(ctx)?;
    let t = ctx.table();
    let by_cols = ctx.s("direction", "rows") == "columns";
    let item_labels: Vec<String> = if by_cols {
        vars.iter().map(|&d| t.datasets[d].title.clone()).collect()
    } else {
        row_labels
    };
    let mut s = ctx.script("Classification hiérarchique", "Hierarchical clustering");
    s.section("Classification hiérarchique", "Hierarchical clustering");
    s.note(
        "Lignes complètes, mise à l'échelle par variable, matrice de distances, agrégation \
         hiérarchique (scipy.cluster.hierarchy.linkage), corrélation cophénétique et découpage \
         après les n − k premières fusions.",
        "Complete rows, per-variable scaling, distance matrix, agglomerative clustering \
         (scipy.cluster.hierarchy.linkage), cophenetic correlation, and partition after the first \
         n − k merges.",
    );
    s.code(&format!(
        "VAR_COLS = {}\nSCALING = {}\nBY_COLS = {}\nITEM_LABELS = {}\n\
         DIST_NAME = {}\nLINK_NAME = {}\nK_VAL = {}",
        pystr_list(&var_cols),
        pystr(ctx.s("scaling", "standardize")),
        pybool(by_cols),
        pystr_list(&item_labels),
        pystr(ctx.s("distance", "euclidean")),
        pystr(ctx.s("linkage", "ward")),
        ctx.input.params.usize("k", 3),
    ));
    s.code(SCALING_PY);
    s.code(HCLUST_PY);
    emit_hclust_checks(ctx, &mut s, &item_labels);
    Ok(Export { script: s.finish(), data })
}

/// Appends comparison checks for hierarchical clustering summary, fusion heights, and clusters.
fn emit_hclust_checks(ctx: &Ctx<'_>, s: &mut PyScript, item_labels: &[String]) {
    let book = ctx.book();
    let sum = book.rows("Summary");
    s.check("Items clustered", "results['n_items']", num(find(sum, "Items clustered"), 0));
    s.check(
        "Cophenetic correlation",
        "results['coph']",
        num(find(sum, "Cophenetic correlation coefficient"), 0),
    );
    let mut heights: Vec<f64> = book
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
        s.check(format!("Merge height {}", i + 1), format!("results['h.{i}']"), Some(h));
    }
    let (mapped, order) = canonical_membership(ctx, item_labels);
    let mut sizes = vec![0usize; order.len()];
    for (lbl, canon, _) in &mapped {
        sizes[*canon] += 1;
        s.check(
            format!("Cluster ({lbl})"),
            format!("results[{}]", pystr(&format!("memb.{lbl}"))),
            Some(*canon as f64),
        );
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    for (i, &sz) in sizes.iter().enumerate() {
        s.check(format!("Cluster size {}", i + 1), format!("results['size.{i}']"), Some(sz as f64));
    }
}

/// Pure `NumPy` k-means supporting Forgy/Lloyd, MacQueen, and Hartigan-Wong algorithms,
/// multi-start optimization, fixed-point verification, and silhouette widths.
const KMEANS_PY: &str = r"from scipy.spatial import distance

def km_centroids(Z, labels, k):
    n, p = Z.shape
    c = np.zeros((k, p), dtype=float)
    cnt = np.bincount(labels, minlength=k)
    for l in range(k):
        if cnt[l] > 0:
            c[l] = np.mean(Z[labels == l], axis=0)
    taken = set()
    for l in range(k):
        if cnt[l] > 0:
            continue
        best_i, best_d = None, -1.0
        for i in range(n):
            if i in taken or cnt[labels[i]] <= 1:
                continue
            d = float(np.sum((Z[i] - c[labels[i]]) ** 2))
            if d > best_d:
                best_d, best_i = d, i
        if best_i is not None:
            c[l] = Z[best_i]
            taken.add(best_i)
    return c

def km_once(Z, init_c, algo, max_iter):
    n, p = Z.shape
    k = init_c.shape[0]
    d2 = np.sum((Z[:, None, :] - init_c[None, :, :]) ** 2, axis=2)
    labels = np.argmin(d2, axis=1)
    if algo == 'lloyd':
        for _ in range(max_iter):
            cent = km_centroids(Z, labels, k)
            new_l = np.argmin(np.sum((Z[:, None, :] - cent[None, :, :]) ** 2, axis=2), axis=1)
            if np.array_equal(new_l, labels):
                break
            labels = new_l
    elif algo == 'macqueen':
        cent = km_centroids(Z, labels, k)
        cnt = np.bincount(labels, minlength=k).astype(float)
        for _ in range(max_iter):
            changed = False
            for i in range(n):
                old = int(labels[i])
                if cnt[old] <= 1.0:
                    continue
                new = int(np.argmin(np.sum((cent - Z[i]) ** 2, axis=1)))
                if new != old:
                    cent[old] = (cent[old] * cnt[old] - Z[i]) / (cnt[old] - 1.0)
                    cnt[old] -= 1.0
                    cent[new] = (cent[new] * cnt[new] + Z[i]) / (cnt[new] + 1.0)
                    cnt[new] += 1.0
                    labels[i] = new
                    changed = True
            if not changed:
                break
    else:
        cent = km_centroids(Z, labels, k)
        cnt = np.bincount(labels, minlength=k).astype(float)
        for _ in range(max_iter):
            changed = False
            for i in range(n):
                old = int(labels[i])
                if cnt[old] <= 1.0:
                    continue
                d_old = float(np.sum((Z[i] - cent[old]) ** 2)) * cnt[old] / (cnt[old] - 1.0)
                gains = np.sum((cent - Z[i]) ** 2, axis=1) * cnt / (cnt + 1.0)
                gains[old] = np.inf
                new = int(np.argmin(gains))
                if gains[new] + 1e-12 * max(d_old, 1.0) < d_old:
                    cent[old] = (cent[old] * cnt[old] - Z[i]) / (cnt[old] - 1.0)
                    cnt[old] -= 1.0
                    cent[new] = (cent[new] * cnt[new] + Z[i]) / (cnt[new] + 1.0)
                    cnt[new] += 1.0
                    labels[i] = new
                    changed = True
            if not changed:
                break
    cent = km_centroids(Z, labels, k)
    twss = float(np.sum((Z - cent[labels]) ** 2))
    return labels, cent, twss

ni = Z.shape[0]
k = min(max(K_VAL, 1), ni)
rng = np.random.default_rng(1)
best = None
for _ in range(100):
    idx = rng.choice(ni, size=k, replace=False)
    res = km_once(Z, Z[idx], ALGO, MAX_ITER)
    if best is None or res[2] < best[2]:
        best = res
labels, cent, twss = best
if abs(twss - V_TWSS) > 1e-6 * max(abs(twss), abs(V_TWSS)) + 1e-12:
    labels, cent, twss = km_once(Z, np.array(INIT_C, dtype=float), ALGO, MAX_ITER)

seen = []
cl = []
for g in labels.tolist():
    if g not in seen:
        seen.append(g)
    cl.append(seen.index(g))
cl = np.array(cl, dtype=int)
cent = np.vstack([np.mean(Z[cl == c], axis=0) for c in range(len(seen))])
wss = np.array([float(np.sum((Z[cl == c] - cent[c]) ** 2)) for c in range(len(seen))], dtype=float)
grand = np.mean(Z, axis=0)
total_ss = float(np.sum((Z - grand) ** 2))
D = distance.squareform(distance.pdist(Z, metric='euclidean'))
sil = np.zeros(ni, dtype=float)
for i in range(ni):
    own = cl[i]
    same = np.flatnonzero((cl == own) & (np.arange(ni) != i))
    if len(same) == 0 or len(seen) <= 1:
        sil[i] = 0.0
        continue
    a = float(np.mean(D[i, same]))
    b = min(float(np.mean(D[i, cl == c])) for c in range(len(seen)) if c != own)
    m_ab = max(a, b)
    sil[i] = (b - a) / m_ab if m_ab > 0.0 else 0.0

results['twss'] = float(np.sum(wss))
results['bss'] = float(total_ss - np.sum(wss))
results['sil'] = float(np.mean(sil)) if k > 1 else float('nan')
for i, lbl in enumerate(row_labels):
    results[f'memb.{lbl}'] = float(cl[i])
    results[f'silh.{lbl}'] = float(sil[i])
    results[f'dist.{lbl}'] = float(np.linalg.norm(Z[i] - cent[cl[i]]))
for c in range(len(seen)):
    results[f'size.{c}'] = float(np.sum(cl == c))
    results[f'wss.{c}'] = float(wss[c])
    for j in range(Z.shape[1]):
        results[f'centroid.{c}.{j}'] = float(cent[c, j])";

/// Reads Variance's canonicalized centroids matrix from the `Clusters` tab as a Python nested list.
fn variance_centroids_py(ctx: &Ctx<'_>, order: &[i64]) -> String {
    let ct = ctx.book().rows("Clusters");
    let centroid_rows: Vec<&variance_core::results::ResultRow> = ct
        .iter()
        .skip_while(|r| !(r.style == RowStyle::Header && r.label == "Centroids"))
        .filter(|r| r.style == RowStyle::Normal)
        .collect();
    let rows: Vec<String> = order
        .iter()
        .map(|&c| {
            let col = (c - 1).max(0) as usize;
            let vals: Vec<f64> = centroid_rows
                .iter()
                .map(|r| r.cells.get(col).and_then(ResultValue::as_f64).unwrap_or(f64::NAN))
                .collect();
            pynum_list(&vals, 8)
        })
        .collect();
    format!("[{}]", rows.join(", "))
}

/// Exports a k-means clustering results sheet to CSV + Python.
pub(crate) fn export_kmeans(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let ClusterData { csv: data, row_labels, var_cols, .. } = export_cluster_csv(ctx)?;
    let sum = ctx.book().rows("Summary");
    let v_twss = num(find(sum, "Total within-cluster SS"), 0).unwrap_or(f64::NAN);
    let (mapped, order) = canonical_membership(ctx, &row_labels);
    let init_mat = variance_centroids_py(ctx, &order);
    let algo = match ctx.s("algorithm", "hartigan") {
        "lloyd" => "lloyd",
        "macqueen" => "macqueen",
        _ => "hartigan",
    };
    let mut s = ctx.script("Classification par k-moyennes", "K-means clustering");
    s.section("Classification par k-moyennes", "K-means clustering");
    s.note(
        "Exécution indépendante des k-moyennes en NumPy/SciPy (100 départs aléatoires). Si \
         plusieurs minima locaux coexistent pour la somme des carrés intraclasses, la partition \
         de Variance est également vérifiée comme point fixe de l'algorithme.",
        "Independent k-means run in NumPy/SciPy (100 random starts). If several local minima of \
         the within-cluster sum of squares exist, Variance's partition is also verified as a \
         stationary fixed point of the algorithm.",
    );
    s.code(&format!(
        "VAR_COLS = {}\nSCALING = {}\nK_VAL = {}\nMAX_ITER = {}\nALGO = {}\nV_TWSS = {}\nINIT_C = {}",
        pystr_list(&var_cols),
        pystr(ctx.s("scaling", "standardize")),
        ctx.input.params.usize("k", 3),
        ctx.input.params.usize("max_iter", 100),
        pystr(algo),
        pynum(v_twss),
        init_mat,
    ));
    s.code(SCALING_PY);
    s.code(KMEANS_PY);
    emit_kmeans_checks(ctx, &mut s, &mapped, &order);
    Ok(Export { script: s.finish(), data })
}

/// Appends comparison checks for k-means summary, clusters, and per-item membership.
fn emit_kmeans_checks(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    mapped: &[(String, usize, usize)],
    order: &[i64],
) {
    let book = ctx.book();
    let sum = book.rows("Summary");
    s.check(
        "Total within-cluster SS",
        "results['twss']",
        num(find(sum, "Total within-cluster SS"), 0),
    );
    s.check_tol(
        "Between-cluster SS",
        "results['bss']",
        num(find(sum, "Between-cluster SS"), 0),
        1e-6,
        1e-12,
    );
    s.check("Mean silhouette width", "results['sil']", num(find(sum, "Mean silhouette width"), 0));
    let ct = book.rows("Clusters");
    let centroid_rows: Vec<&variance_core::results::ResultRow> = ct
        .iter()
        .skip_while(|r| !(r.style == RowStyle::Header && r.label == "Centroids"))
        .filter(|r| r.style == RowStyle::Normal)
        .collect();
    for (canon, &c) in order.iter().enumerate() {
        let col = (c - 1).max(0) as usize;
        s.check(
            format!("Cluster {} size", canon + 1),
            format!("results['size.{canon}']"),
            num(find(ct, "Size"), col),
        );
        s.check(
            format!("Cluster {} within-cluster SS", canon + 1),
            format!("results['wss.{canon}']"),
            num(find(ct, "Within-cluster SS"), col),
        );
        for (j, r) in centroid_rows.iter().enumerate() {
            s.check_tol(
                format!("Cluster {} centroid ({})", canon + 1, r.label),
                format!("results['centroid.{canon}.{j}']"),
                num(Some(r), col),
                1e-6,
                1e-12,
            );
        }
    }
    let memb = book.rows("Cluster membership");
    for (lbl, canon, row_idx) in mapped {
        let r = memb.get(*row_idx);
        s.check(
            format!("Cluster ({lbl})"),
            format!("results[{}]", pystr(&format!("memb.{lbl}"))),
            Some(*canon as f64),
        );
        s.check(
            format!("Silhouette ({lbl})"),
            format!("results[{}]", pystr(&format!("silh.{lbl}"))),
            num(r, 1),
        );
        s.check(
            format!("Distance to centroid ({lbl})"),
            format!("results[{}]", pystr(&format!("dist.{lbl}"))),
            num(r, 2),
        );
    }
}
