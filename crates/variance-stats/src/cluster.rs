//! Cluster analysis: distance matrices, agglomerative hierarchical clustering
//! (Lance-Williams update for seven linkage methods), cophenetic correlation,
//! k-means (Forgy/Lloyd, MacQueen, Hartigan) and cluster-validity measures
//! (silhouette, elbow).

use crate::error::{StatsResult, invalid, not_enough};
use crate::linalg::Matrix;
use crate::random::Rng;
use serde::{Deserialize, Serialize};

/// Distance metric between observations.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Distance {
    /// Euclidean distance.
    Euclidean,
    /// Manhattan (city block) distance.
    Manhattan,
    /// 1 − Pearson correlation.
    Pearson,
    /// 1 − cosine similarity.
    Cosine,
    /// Minkowski distance of order p.
    Minkowski(f64),
}

/// Distance between two vectors.
pub fn distance(a: &[f64], b: &[f64], metric: Distance) -> f64 {
    match metric {
        Distance::Euclidean => a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt(),
        Distance::Manhattan => a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum(),
        Distance::Minkowski(p) => {
            a.iter().zip(b).map(|(x, y)| (x - y).abs().powf(p)).sum::<f64>().powf(1.0 / p)
        }
        Distance::Cosine => {
            let d: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
            let na: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
            let nb: f64 = b.iter().map(|x| x * x).sum::<f64>().sqrt();
            undefined_or_nonnegative(1.0 - d / (na * nb))
        }
        Distance::Pearson => {
            let n = a.len() as f64;
            let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
            let mut sab = 0.0;
            let mut saa = 0.0;
            let mut sbb = 0.0;
            for (x, y) in a.iter().zip(b) {
                sab += (x - ma) * (y - mb);
                saa += (x - ma).powi(2);
                sbb += (y - mb).powi(2);
            }
            undefined_or_nonnegative(1.0 - sab / (saa * sbb).sqrt())
        }
    }
}

/// A distance 1 − r rounded below 0 is 0; an undefined one (an item whose values are all
/// equal, or all zero for the cosine) stays NaN (`f64::max` used to turn it into 0).
fn undefined_or_nonnegative(v: f64) -> f64 {
    if v.is_nan() { v } else { v.max(0.0) }
}

/// Full symmetric distance matrix between rows.
pub fn distance_matrix(rows: &[Vec<f64>], metric: Distance) -> Matrix {
    let n = rows.len();
    let mut d = Matrix::zeros(n, n);
    for i in 0..n {
        for j in i + 1..n {
            let v = distance(&rows[i], &rows[j], metric);
            d[(i, j)] = v;
            d[(j, i)] = v;
        }
    }
    d
}

/// Linkage method of hierarchical clustering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Linkage {
    /// Complete linkage (farthest neighbour).
    Complete,
    /// Single linkage (nearest neighbour).
    Single,
    /// Simple average (WPGMA).
    SimpleAverage,
    /// Group average (UPGMA).
    GroupAverage,
    /// Centroid (UPGMC).
    Centroid,
    /// Median (WPGMC).
    Median,
    /// Ward's minimum variance.
    Ward,
}

/// One merge step: clusters `a` and `b` (ids < n are leaves, ids ≥ n refer to the
/// cluster created at step id − n) joined at `height`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Merge {
    /// First cluster id.
    pub a: usize,
    /// Second cluster id.
    pub b: usize,
    /// Fusion height.
    pub height: f64,
    /// Size of the new cluster.
    pub size: usize,
}

/// Result of hierarchical clustering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dendrogram {
    /// Number of leaves.
    pub n: usize,
    /// Merge steps in order.
    pub merges: Vec<Merge>,
    /// Leaf order for drawing without crossings.
    pub order: Vec<usize>,
}

/// Agglomerative hierarchical clustering of a distance matrix.
///
/// # Errors
///
/// Returns `NotEnoughData` with fewer than two items.
pub fn hierarchical(dist: &Matrix, linkage: Linkage) -> StatsResult<Dendrogram> {
    let n = dist.rows();
    if n < 2 {
        return Err(not_enough("at least two items are needed"));
    }
    let squared = matches!(linkage, Linkage::Centroid | Linkage::Median | Linkage::Ward);
    let mut d = dist.clone();
    if squared {
        for i in 0..n {
            for j in 0..n {
                d[(i, j)] = d[(i, j)].powi(2);
            }
        }
    }
    let mut active: Vec<bool> = vec![true; n];
    let mut id: Vec<usize> = (0..n).collect();
    let mut size: Vec<usize> = vec![1; n];
    let mut merges = Vec::with_capacity(n - 1);
    for step in 0..n - 1 {
        let (mut bi, mut bj, mut best) = (0, 0, f64::INFINITY);
        for i in 0..n {
            if !active[i] {
                continue;
            }
            for j in i + 1..n {
                if active[j] && d[(i, j)] < best {
                    best = d[(i, j)];
                    bi = i;
                    bj = j;
                }
            }
        }
        let (ni, nj) = (size[bi] as f64, size[bj] as f64);
        let dij = d[(bi, bj)];
        for k in 0..n {
            if !active[k] || k == bi || k == bj {
                continue;
            }
            let nk = size[k] as f64;
            let (dik, djk) = (d[(bi, k)], d[(bj, k)]);
            let v = match linkage {
                Linkage::Single => 0.5 * dik + 0.5 * djk - 0.5 * (dik - djk).abs(),
                Linkage::Complete => 0.5 * dik + 0.5 * djk + 0.5 * (dik - djk).abs(),
                Linkage::SimpleAverage => 0.5 * (dik + djk),
                Linkage::GroupAverage => (ni * dik + nj * djk) / (ni + nj),
                Linkage::Centroid => {
                    (ni * dik + nj * djk) / (ni + nj) - ni * nj * dij / (ni + nj).powi(2)
                }
                Linkage::Median => 0.5 * dik + 0.5 * djk - 0.25 * dij,
                Linkage::Ward => ((ni + nk) * dik + (nj + nk) * djk - nk * dij) / (ni + nj + nk),
            };
            d[(bi, k)] = v;
            d[(k, bi)] = v;
        }
        let height = if squared { best.max(0.0).sqrt() } else { best };
        merges.push(Merge { a: id[bi], b: id[bj], height, size: size[bi] + size[bj] });
        active[bj] = false;
        size[bi] += size[bj];
        id[bi] = n + step;
    }
    let order = leaf_order(n, &merges);
    Ok(Dendrogram { n, merges, order })
}

/// Order of the `n` leaves along the dendrogram: a depth-first walk from the last merge.
fn leaf_order(n: usize, merges: &[Merge]) -> Vec<usize> {
    fn walk(node: usize, n: usize, merges: &[Merge], out: &mut Vec<usize>) {
        if node < n {
            out.push(node);
        } else {
            let m = merges[node - n];
            walk(m.a, n, merges, out);
            walk(m.b, n, merges, out);
        }
    }
    let mut out = Vec::with_capacity(n);
    if let Some(last) = merges.len().checked_sub(1) {
        walk(n + last, n, merges, &mut out);
    }
    out
}

/// Cluster labels (0-based) obtained by cutting the tree into `k` clusters.
pub fn cut_k(dendro: &Dendrogram, k: usize) -> Vec<usize> {
    fn find(p: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            r = p[r];
        }
        let mut y = x;
        while p[y] != r {
            let next = p[y];
            p[y] = r;
            y = next;
        }
        r
    }
    let n = dendro.n;
    let k = k.clamp(1, n);
    let keep = n - k; // number of merges to apply
    let mut parent: Vec<usize> = (0..2 * n).collect();
    for (s, m) in dendro.merges.iter().take(keep).enumerate() {
        let new = n + s;
        let ra = find(&mut parent, m.a);
        let rb = find(&mut parent, m.b);
        parent[ra] = new;
        parent[rb] = new;
    }
    let mut labels = vec![0; n];
    let mut map: Vec<(usize, usize)> = Vec::new();
    for &leaf in &dendro.order {
        let r = find(&mut parent, leaf);
        let lab = if let Some(&(_, l)) = map.iter().find(|(root, _)| *root == r) {
            l
        } else {
            map.push((r, map.len()));
            map.len() - 1
        };
        labels[leaf] = lab;
    }
    labels
}

/// Cophenetic distance matrix (height at which two items are first joined).
pub fn cophenetic(dendro: &Dendrogram) -> Matrix {
    let n = dendro.n;
    let mut members: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
    let mut c = Matrix::zeros(n, n);
    for m in &dendro.merges {
        let a = members[m.a].clone();
        let b = members[m.b].clone();
        for &i in &a {
            for &j in &b {
                c[(i, j)] = m.height;
                c[(j, i)] = m.height;
            }
        }
        let mut joined = a;
        joined.extend(b);
        members.push(joined);
    }
    c
}

/// Pearson correlation between the original distances and the cophenetic distances.
pub fn cophenetic_correlation(dist: &Matrix, coph: &Matrix) -> f64 {
    let n = dist.rows();
    let mut a = Vec::new();
    let mut b = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            a.push(dist[(i, j)]);
            b.push(coph[(i, j)]);
        }
    }
    crate::correlation::pearson(&a, &b, crate::Tail::Two, 0.95).map_or(f64::NAN, |c| c.r)
}

/// k-means algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KMeansAlgorithm {
    /// Forgy initialisation with Lloyd iterations.
    ForgyLloyd,
    /// MacQueen online updates.
    MacQueen,
    /// Hartigan's point-transfer method (as in Hartigan-Wong).
    HartiganWong,
}

/// Result of k-means clustering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KMeans {
    /// Cluster label of each observation.
    pub labels: Vec<usize>,
    /// Cluster centroids.
    pub centroids: Vec<Vec<f64>>,
    /// Within-cluster sum of squares per cluster.
    pub within_ss: Vec<f64>,
    /// Total within-cluster sum of squares.
    pub total_within_ss: f64,
    /// Between-cluster sum of squares.
    pub between_ss: f64,
    /// Cluster sizes.
    pub sizes: Vec<usize>,
    /// Iterations of the best run.
    pub iterations: usize,
    /// Initial centroids of the best run.
    pub initial_centroids: Vec<Vec<f64>>,
}

fn sq(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum()
}

/// Centroid of each of the `k` clusters; an empty cluster restarts at a point far from the center
/// of its own cluster.
fn centroids_of(rows: &[Vec<f64>], labels: &[usize], k: usize) -> Vec<Vec<f64>> {
    let p = rows[0].len();
    let mut c = vec![vec![0.0; p]; k];
    let mut cnt = vec![0usize; k];
    for (r, &l) in rows.iter().zip(labels) {
        cnt[l] += 1;
        for j in 0..p {
            c[l][j] += r[j];
        }
    }
    for l in 0..k {
        if cnt[l] > 0 {
            c[l].iter_mut().for_each(|v| *v /= cnt[l] as f64);
        }
    }
    // An empty cluster restarts at the point farthest from its own cluster's center (taken
    // from a cluster of several points) rather than staying at the origin.
    let mut taken: Vec<usize> = Vec::new();
    for l in 0..k {
        if cnt[l] > 0 {
            continue;
        }
        let far = (0..rows.len())
            .filter(|i| !taken.contains(i) && cnt[labels[*i]] > 1)
            .max_by(|&a, &b| sq(&rows[a], &c[labels[a]]).total_cmp(&sq(&rows[b], &c[labels[b]])));
        if let Some(i) = far {
            c[l] = rows[i].clone();
            taken.push(i);
        }
    }
    c
}

/// One k-means run from `k` distinct rows drawn at random as the initial centroids.
fn kmeans_once(
    rows: &[Vec<f64>],
    k: usize,
    algo: KMeansAlgorithm,
    max_iter: usize,
    rng: &mut Rng,
) -> KMeansRun {
    let n = rows.len();
    let mut idx: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut idx);
    let init: Vec<Vec<f64>> = idx[..k].iter().map(|&i| rows[i].clone()).collect();
    let mut labels: Vec<usize> = rows.iter().map(|r| nearest(r, &init)).collect();
    let (centroids, iterations) = match algo {
        KMeansAlgorithm::ForgyLloyd => lloyd(rows, &mut labels, init.clone(), max_iter),
        KMeansAlgorithm::MacQueen => macqueen(rows, &mut labels, k, max_iter),
        KMeansAlgorithm::HartiganWong => hartigan_wong(rows, &mut labels, k, max_iter),
    };
    KMeansRun { labels, centroids, iterations, initial_centroids: init }
}

/// One k-means run from random initial centroids.
struct KMeansRun {
    labels: Vec<usize>,
    centroids: Vec<Vec<f64>>,
    iterations: usize,
    initial_centroids: Vec<Vec<f64>>,
}

/// Index of the centroid nearest to `r` (the first one on ties).
fn nearest(r: &[f64], centroids: &[Vec<f64>]) -> usize {
    (0..centroids.len())
        .min_by(|&a, &b| sq(r, &centroids[a]).total_cmp(&sq(r, &centroids[b])))
        .unwrap_or(0)
}

/// Forgy/Lloyd batch updates: centroids of the clusters, then every point to its nearest
/// centroid, until no label changes. Returns the centroids and the iterations used.
fn lloyd(
    rows: &[Vec<f64>],
    labels: &mut Vec<usize>,
    mut cent: Vec<Vec<f64>>,
    max_iter: usize,
) -> (Vec<Vec<f64>>, usize) {
    let k = cent.len();
    let mut iterations = 0;
    for it in 0..max_iter {
        iterations = it + 1;
        cent = centroids_of(rows, labels, k);
        let new: Vec<usize> = rows.iter().map(|r| nearest(r, &cent)).collect();
        if new == *labels {
            break;
        }
        *labels = new;
    }
    (cent, iterations)
}

/// MacQueen online updates: the centroids of both clusters move as soon as a point changes
/// cluster. Returns the final centroids and the iterations used.
fn macqueen(
    rows: &[Vec<f64>],
    labels: &mut [usize],
    k: usize,
    max_iter: usize,
) -> (Vec<Vec<f64>>, usize) {
    let mut iterations = 0;
    for it in 0..max_iter {
        iterations = it + 1;
        let mut changed = false;
        let mut counts = vec![0usize; k];
        let mut cent = centroids_of(rows, labels, k);
        for &l in labels.iter() {
            counts[l] += 1;
        }
        for (i, r) in rows.iter().enumerate() {
            let l = nearest(r, &cent);
            if l != labels[i] {
                changed = true;
                let old = labels[i];
                counts[old] -= 1;
                counts[l] += 1;
                labels[i] = l;
                if counts[old] > 0 {
                    let co = counts[old] as f64;
                    for j in 0..r.len() {
                        cent[old][j] += (cent[old][j] - r[j]) / co;
                    }
                }
                let cn = counts[l] as f64;
                for j in 0..r.len() {
                    cent[l][j] += (r[j] - cent[l][j]) / cn;
                }
            }
        }
        if !changed {
            break;
        }
    }
    (centroids_of(rows, labels, k), iterations)
}

/// Hartigan-Wong transfers: a point moves to the cluster that most reduces the within-cluster
/// sum of squares, with exact updates of both centroids. Returns the centroids and the
/// iterations used.
fn hartigan_wong(
    rows: &[Vec<f64>],
    labels: &mut [usize],
    k: usize,
    max_iter: usize,
) -> (Vec<Vec<f64>>, usize) {
    let mut cent = centroids_of(rows, labels, k);
    let mut counts = vec![0usize; k];
    for &l in labels.iter() {
        counts[l] += 1;
    }
    let mut iterations = 0;
    for it in 0..max_iter {
        iterations = it + 1;
        let mut moved = false;
        for (i, r) in rows.iter().enumerate() {
            let l = labels[i];
            if counts[l] <= 1 {
                continue;
            }
            let nl = counts[l] as f64;
            let cost_out = nl / (nl - 1.0) * sq(r, &cent[l]);
            let (mut best, mut best_cost) = (l, cost_out);
            for m in 0..k {
                if m == l {
                    continue;
                }
                let nm = counts[m] as f64;
                let cost_in = nm / (nm + 1.0) * sq(r, &cent[m]);
                if cost_in < best_cost {
                    best = m;
                    best_cost = cost_in;
                }
            }
            if best != l {
                moved = true;
                let (nl, nm) = (counts[l] as f64, counts[best] as f64);
                for j in 0..r.len() {
                    cent[l][j] = (cent[l][j] * nl - r[j]) / (nl - 1.0);
                    cent[best][j] = (cent[best][j] * nm + r[j]) / (nm + 1.0);
                }
                counts[l] -= 1;
                counts[best] += 1;
                labels[i] = best;
            }
        }
        if !moved {
            break;
        }
    }
    (cent, iterations)
}

/// k-means clustering with `starts` random restarts (best total within SS kept).
///
/// # Errors
///
/// Returns `InvalidArgument` when `k` is not between 1 and the number of rows, and `NotEnoughData`
/// when no start produced a clustering.
pub fn kmeans(
    rows: &[Vec<f64>],
    k: usize,
    algo: KMeansAlgorithm,
    max_iter: usize,
    starts: usize,
    seed: u64,
) -> StatsResult<KMeans> {
    let n = rows.len();
    if k == 0 || k > n {
        return Err(invalid("number of clusters must be between 1 and the number of rows"));
    }
    let mut rng = Rng::new(seed);
    let mut best: Option<KMeans> = None;
    let p = rows[0].len();
    let grand: Vec<f64> =
        (0..p).map(|j| rows.iter().map(|r| r[j]).sum::<f64>() / n as f64).collect();
    let total_ss: f64 = rows.iter().map(|r| sq(r, &grand)).sum();
    for _ in 0..starts.max(1) {
        let KMeansRun { labels, centroids: cent, iterations, initial_centroids: init } =
            kmeans_once(rows, k, algo, max_iter, &mut rng);
        let mut within = vec![0.0; k];
        let mut sizes = vec![0usize; k];
        for (r, &l) in rows.iter().zip(&labels) {
            within[l] += sq(r, &cent[l]);
            sizes[l] += 1;
        }
        let tw: f64 = within.iter().sum();
        if best.as_ref().is_none_or(|b| tw < b.total_within_ss) {
            best = Some(KMeans {
                labels,
                centroids: cent,
                within_ss: within,
                total_within_ss: tw,
                between_ss: total_ss - tw,
                sizes,
                iterations,
                initial_centroids: init,
            });
        }
    }
    best.ok_or_else(|| not_enough("k-means failed"))
}

/// Silhouette width of each observation.
pub fn silhouette(dist: &Matrix, labels: &[usize]) -> Vec<f64> {
    let n = labels.len();
    let k = labels.iter().copied().max().map_or(0, |m| m + 1);
    (0..n)
        .map(|i| {
            let mut sums = vec![0.0; k];
            let mut counts = vec![0usize; k];
            for j in 0..n {
                if j != i {
                    sums[labels[j]] += dist[(i, j)];
                    counts[labels[j]] += 1;
                }
            }
            let own = labels[i];
            if counts[own] == 0 {
                return 0.0;
            }
            let a = sums[own] / counts[own] as f64;
            let b = (0..k)
                .filter(|&c| c != own && counts[c] > 0)
                .map(|c| sums[c] / counts[c] as f64)
                .fold(f64::INFINITY, f64::min);
            if b.is_finite() { (b - a) / a.max(b) } else { 0.0 }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blobs() -> Vec<Vec<f64>> {
        let mut v = Vec::new();
        for i in 0..10 {
            let t = i as f64 * 0.1;
            v.push(vec![t, t * 0.5]);
            v.push(vec![10.0 + t, 10.0 - t]);
        }
        v
    }

    #[test]
    fn hierarchical_two_groups() {
        let rows = blobs();
        let d = distance_matrix(&rows, Distance::Euclidean);
        for link in [
            Linkage::Complete,
            Linkage::Single,
            Linkage::GroupAverage,
            Linkage::Ward,
            Linkage::Centroid,
            Linkage::Median,
            Linkage::SimpleAverage,
        ] {
            let tree = hierarchical(&d, link).unwrap();
            let labels = cut_k(&tree, 2);
            for i in (0..rows.len()).step_by(2) {
                assert_eq!(labels[i], labels[0]);
                assert_ne!(labels[i + 1], labels[0]);
            }
        }
        let tree = hierarchical(&d, Linkage::GroupAverage).unwrap();
        assert!(cophenetic_correlation(&d, &cophenetic(&tree)) > 0.9);
    }

    #[test]
    fn kmeans_two_groups() {
        let rows = blobs();
        for algo in
            [KMeansAlgorithm::ForgyLloyd, KMeansAlgorithm::MacQueen, KMeansAlgorithm::HartiganWong]
        {
            let r = kmeans(&rows, 2, algo, 100, 5, 7).unwrap();
            assert_eq!(r.sizes.iter().copied().max(), Some(10));
        }
        let d = distance_matrix(&rows, Distance::Euclidean);
        let r = kmeans(&rows, 2, KMeansAlgorithm::HartiganWong, 100, 5, 7).unwrap();
        let s = silhouette(&d, &r.labels);
        assert!(s.iter().sum::<f64>() / s.len() as f64 > 0.8);
    }
}
