//! Clustering: hierarchical clustering and k-means on multiple-variables tables.

use crate::build::{int, num, txt, xy_table};
use crate::input::{is_categorical, mv_numeric};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisDef, AnalysisInput, AnalysisResult, Family, GraphHint, input_err};
use variance_core::graph::GraphKind;
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::{DataTable, GridCol, TableKind, VariableType, YFormat};
use variance_stats::cluster::{self, Distance, KMeansAlgorithm, Linkage};
use variance_stats::descriptive::{mean, sd};

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
pub(crate) fn defs() -> Vec<AnalysisDef> {
    vec![
        AnalysisDef {
            id: "hclust",
            name: "Hierarchical Clustering",
            family: Family::Clustering,
            tables: &[TableKind::MultipleVariables],
            description: "Agglomerative clustering with seven linkage methods; dendrogram and heat map.",
            params: hclust_params,
            run: run_hclust,
            graph: GraphHint::Output(0, GraphKind::MvHeatmap),
        },
        AnalysisDef {
            id: "kmeans",
            name: "K-means Clustering",
            family: Family::Clustering,
            tables: &[TableKind::MultipleVariables],
            description: "Partition rows into k clusters (Forgy/Lloyd, MacQueen, Hartigan-Wong).",
            params: kmeans_params,
            run: run_kmeans,
            graph: GraphHint::Output(1, GraphKind::XyPointsLines),
        },
    ]
}

/// Choices of the scaling of the variables before clustering.
const SCALING: &[(&str, &str)] = &[
    ("standardize", "Standardize (z scores)"),
    ("center", "Center (subtract the mean)"),
    ("none", "No scaling"),
];

/// The data clustered.
struct DataMatrix {
    /// Titles of the variables.
    names: Vec<String>,
    /// Table rows with a value in every variable.
    rows: Vec<usize>,
    /// The scaled values: one vector per row, one value per variable.
    data: Vec<Vec<f64>>,
}

/// Reads the continuous variables chosen, keeps the complete rows and scales the values
/// (`scaling`: standardize, center or none).
fn data_matrix(input: &AnalysisInput<'_>, scaling: &str) -> AnalysisResult<DataMatrix> {
    let t = input.table;
    let vars: Vec<usize> = crate::input::datasets_param(input, "variables")
        .into_iter()
        .filter(|&d| !is_categorical(t, d) && t.variable_type(d) != VariableType::Label)
        .collect();
    if vars.is_empty() {
        return Err(input_err("choose at least one continuous variable"));
    }
    let cols: Vec<Vec<f64>> = vars.iter().map(|&d| mv_numeric(t, d)).collect();
    let used = t.used_rows();
    let rows: Vec<usize> = (0..used).filter(|&r| cols.iter().all(|c| c[r].is_finite())).collect();
    if rows.len() < 2 {
        return Err(input_err("at least two complete rows are needed"));
    }
    // Mean and SD of each variable computed on its values minus the first one (an exact
    // subtraction for values that share many leading digits): the centered values then keep
    // their digits, which a mean rounded near 1e9 used to take away.
    let stats: Vec<(f64, f64, f64)> = cols
        .iter()
        .map(|c| {
            let shift = c[rows[0]];
            let v: Vec<f64> = rows.iter().map(|&r| c[r] - shift).collect();
            (shift, mean(&v), sd(&v))
        })
        .collect();
    let data: Vec<Vec<f64>> = rows
        .iter()
        .map(|&r| {
            cols.iter()
                .zip(&stats)
                .map(|(c, (shift, m, s))| match scaling {
                    "standardize" => {
                        if *s > 0.0 {
                            (c[r] - shift - m) / s
                        } else {
                            0.0
                        }
                    }
                    "center" => c[r] - shift - m,
                    _ => c[r],
                })
                .collect()
        })
        .collect();
    Ok(DataMatrix {
        names: vars.iter().map(|&d| t.datasets[d].title.clone()).collect(),
        rows,
        data,
    })
}

/// Labels of the rows clustered: the values of the Label variable when the table has one, else the
/// row titles.
fn row_labels(t: &DataTable, rows: &[usize]) -> Vec<String> {
    // A Label variable names the rows (a grouping variable such as Sex would repeat names).
    let label_var = (0..t.datasets.len()).find(|&d| t.variable_type(d) == VariableType::Label);
    rows.iter()
        .map(|&r| label_var.and_then(|d| t.category(d, r)).unwrap_or_else(|| t.row_label(r)))
        .collect()
}

// ------------------------------------------------------------------ hierarchical
/// The options of the analysis *Hierarchical Clustering*.
fn hclust_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "variables",
            "Variables (empty = all continuous)",
            "Data",
            ParamKind::Datasets,
        ),
        ParamSpec::new(
            "direction",
            "Cluster",
            "Data",
            ParamKind::Choice {
                default: "rows",
                options: &[("rows", "Rows"), ("columns", "Columns (variables)")],
            },
        ),
        ParamSpec::new(
            "scaling",
            "Scaling",
            "Data",
            ParamKind::Choice { default: "standardize", options: SCALING },
        ),
        ParamSpec::new(
            "distance",
            "Distance",
            "Method",
            ParamKind::Choice {
                default: "euclidean",
                options: &[
                    ("euclidean", "Euclidean"),
                    ("manhattan", "Manhattan"),
                    ("pearson", "Pearson correlation"),
                    ("cosine", "Cosine"),
                    ("minkowski", "Minkowski (p = 3)"),
                ],
            },
        ),
        ParamSpec::new(
            "linkage",
            "Linkage",
            "Method",
            ParamKind::Choice {
                default: "ward",
                options: &[
                    ("complete", "Complete"),
                    ("single", "Single"),
                    ("simple_average", "Simple average (WPGMA)"),
                    ("centroid", "Centroid"),
                    ("median", "Median"),
                    ("group_average", "Group average (UPGMA)"),
                    ("ward", "Ward's minimum variance"),
                ],
            },
        ),
        ParamSpec::new(
            "k",
            "Number of clusters",
            "Clusters",
            ParamKind::Integer { default: 3, min: 1, max: 1000 },
        ),
    ]
}

/// Runs the analysis *Hierarchical Clustering*.
fn run_hclust(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let DataMatrix { names, rows, data } =
        data_matrix(input, input.params.str("scaling", "standardize"))?;
    let by_columns = input.params.str("direction", "rows") == "columns";
    let items: Vec<Vec<f64>> = if by_columns {
        (0..names.len()).map(|j| data.iter().map(|r| r[j]).collect()).collect()
    } else {
        data.clone()
    };
    let labels: Vec<String> = if by_columns { names.clone() } else { row_labels(t, &rows) };
    let metric = match input.params.str("distance", "euclidean") {
        "manhattan" => Distance::Manhattan,
        "pearson" => Distance::Pearson,
        "cosine" => Distance::Cosine,
        "minkowski" => Distance::Minkowski(3.0),
        _ => Distance::Euclidean,
    };
    let linkage = match input.params.str("linkage", "ward") {
        "complete" => Linkage::Complete,
        "single" => Linkage::Single,
        "simple_average" => Linkage::SimpleAverage,
        "centroid" => Linkage::Centroid,
        "median" => Linkage::Median,
        "group_average" => Linkage::GroupAverage,
        _ => Linkage::Ward,
    };
    let dist = cluster::distance_matrix(&items, metric);
    if (0..dist.rows()).any(|i| (0..dist.cols()).any(|j| !dist[(i, j)].is_finite())) {
        return Err(input_err(
            "distance undefined between some items: a correlation (or cosine) distance needs              items whose values are not all equal (not all zero for the cosine)",
        ));
    }
    let tree = cluster::hierarchical(&dist, linkage)?;
    let k = input.params.usize("k", 3).clamp(1, items.len());
    let clusters = cluster::cut_k(&tree, k);
    let coph = cluster::cophenetic_correlation(&dist, &cluster::cophenetic(&tree));
    let name_of = |id: usize| {
        if id < labels.len() {
            labels[id].clone()
        } else {
            format!("Node {}", id - labels.len() + 1)
        }
    };
    let mut merges = ResultTab::new(
        "Fusion table",
        vec!["Joined".into(), "With".into(), "Height".into(), "Size".into()],
    );
    for (i, m) in tree.merges.iter().enumerate() {
        merges.row(
            format!("Step {}", i + 1),
            vec![txt(name_of(m.a)), txt(name_of(m.b)), num(m.height), int(m.size)],
        );
    }
    let mut summary = ResultTab::new("Summary", vec!["Value".into()]);
    summary
        .row("Items clustered", vec![int(items.len())])
        .row("Cophenetic correlation coefficient", vec![num(coph)])
        .row("Number of clusters", vec![int(k)]);
    let mut members = ResultTab::new("Cluster membership", vec!["Cluster".into()]);
    for &leaf in &tree.order {
        members.row(labels[leaf].clone(), vec![int(clusters[leaf] + 1)]);
    }
    // Output: data reordered by the dendrogram (feeds the heat map graph).
    let mut out =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, rows.len());
    let row_order: Vec<usize> =
        if by_columns { (0..rows.len()).collect() } else { tree.order.clone() };
    let col_order: Vec<usize> =
        if by_columns { tree.order.clone() } else { (0..names.len()).collect() };
    for (ci, &j) in col_order.iter().enumerate() {
        out.push_dataset(&names[j]);
        out.datasets[ci].var_type = VariableType::Continuous;
        for (ri, &r) in row_order.iter().enumerate() {
            out.set_number(GridCol::Y(ci, 0), ri, data[r][j]);
        }
    }
    let rl = row_labels(t, &rows);
    for (ri, &r) in row_order.iter().enumerate() {
        out.row_titles[ri] = rl[r].clone();
    }
    Ok(ResultBook {
        tabs: vec![summary, members, merges],
        outputs: vec![OutputTable { name: "Clustered data".into(), table: out }],
        // The heat map and dendrogram graphs of the output draw this tree.
        tree: (!by_columns).then(|| variance_core::results::ResultTree {
            n: tree.n,
            merges: tree.merges.iter().map(|m| (m.a, m.b, m.height, m.size)).collect(),
            order: tree.order.clone(),
        }),
        ..Default::default()
    })
}

// ------------------------------------------------------------------ k-means
/// The options of the analysis *K-means Clustering*.
fn kmeans_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "variables",
            "Variables (empty = all continuous)",
            "Data",
            ParamKind::Datasets,
        ),
        ParamSpec::new(
            "scaling",
            "Scaling",
            "Data",
            ParamKind::Choice { default: "standardize", options: SCALING },
        ),
        ParamSpec::new(
            "k",
            "Number of clusters",
            "Clusters",
            ParamKind::Integer { default: 3, min: 1, max: 1000 },
        ),
        ParamSpec::new(
            "k_max",
            "Evaluate k from 1 to (elbow and silhouette)",
            "Clusters",
            ParamKind::Integer { default: 8, min: 2, max: 50 },
        ),
        ParamSpec::new(
            "algorithm",
            "Algorithm",
            "Method",
            ParamKind::Choice {
                default: "hartigan",
                options: &[
                    ("hartigan", "Hartigan-Wong"),
                    ("lloyd", "Forgy/Lloyd"),
                    ("macqueen", "MacQueen"),
                ],
            },
        ),
        ParamSpec::new(
            "max_iter",
            "Maximum iterations",
            "Method",
            ParamKind::Integer { default: 100, min: 1, max: 100_000 },
        ),
        ParamSpec::new(
            "starts",
            "Random starts",
            "Method",
            ParamKind::Integer { default: 10, min: 1, max: 1000 },
        ),
        ParamSpec::new(
            "seed",
            "Random seed",
            "Method",
            ParamKind::Integer { default: 1, min: 0, max: i64::MAX },
        ),
    ]
}

/// Runs the analysis *K-means Clustering*.
fn run_kmeans(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let DataMatrix { names, rows, data } =
        data_matrix(input, input.params.str("scaling", "standardize"))?;
    let algo = match input.params.str("algorithm", "hartigan") {
        "lloyd" => KMeansAlgorithm::ForgyLloyd,
        "macqueen" => KMeansAlgorithm::MacQueen,
        _ => KMeansAlgorithm::HartiganWong,
    };
    let k = input.params.usize("k", 3).clamp(1, data.len());
    let (max_iter, starts, seed) = (
        input.params.usize("max_iter", 100),
        input.params.usize("starts", 10),
        input.params.usize("seed", 1) as u64,
    );
    let r = cluster::kmeans(&data, k, algo, max_iter, starts, seed)?;
    let dist = cluster::distance_matrix(&data, Distance::Euclidean);
    let sil = cluster::silhouette(&dist, &r.labels);
    let mut summary = ResultTab::new("Summary", vec!["Value".into()]);
    summary
        .row("Number of clusters", vec![int(k)])
        .row("Total within-cluster SS", vec![num(r.total_within_ss)])
        .row("Between-cluster SS", vec![num(r.between_ss)])
        .row(
            "Mean silhouette width",
            vec![if k > 1 {
                num(sil.iter().sum::<f64>() / sil.len() as f64)
            } else {
                variance_core::results::ResultValue::Empty
            }],
        )
        .row("Iterations", vec![int(r.iterations)]);
    let mut clusters =
        ResultTab::new("Clusters", (1..=k).map(|i| format!("Cluster {i}")).collect());
    clusters.row("Size", r.sizes.iter().map(|s| int(*s)).collect());
    clusters.row("Within-cluster SS", r.within_ss.iter().map(|v| num(*v)).collect());
    clusters.header("Centroids");
    for (j, n) in names.iter().enumerate() {
        clusters.row(n.clone(), r.centroids.iter().map(|c| num(c[j])).collect());
    }
    let labels = row_labels(t, &rows);
    let mut members = ResultTab::new(
        "Cluster membership",
        vec!["Cluster".into(), "Silhouette".into(), "Distance to centroid".into()],
    );
    for (i, l) in labels.iter().enumerate() {
        let d = data[i]
            .iter()
            .zip(&r.centroids[r.labels[i]])
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        members.row(l.clone(), vec![int(r.labels[i] + 1), num(sil[i]), num(d)]);
    }
    // Elbow and silhouette curves.
    let k_max = input.params.usize("k_max", 8).clamp(2, data.len());
    let ks: Vec<f64> = (1..=k_max).map(|v| v as f64).collect();
    let mut wss = Vec::new();
    let mut sils = Vec::new();
    for kk in 1..=k_max {
        if let Ok(rr) = cluster::kmeans(&data, kk, algo, max_iter, starts, seed) {
            wss.push(rr.total_within_ss);
            sils.push(if kk > 1 {
                let s = cluster::silhouette(&dist, &rr.labels);
                s.iter().sum::<f64>() / s.len() as f64
            } else {
                f64::NAN
            });
        } else {
            wss.push(f64::NAN);
            sils.push(f64::NAN);
        }
    }
    Ok(ResultBook {
        tabs: vec![summary, clusters, members],
        outputs: vec![
            OutputTable {
                name: "Data with clusters".into(),
                table: data_with_clusters(&names, &data, &r.labels, &labels),
            },
            OutputTable {
                name: "Elbow and silhouette".into(),
                table: xy_table(
                    "Number of clusters",
                    &ks,
                    &[("Within SS".into(), wss), ("Mean silhouette".into(), sils)],
                ),
            },
        ],
        // The silhouette (at most 1) on its own axis, beside the sums of squares.
        right_axis: vec![(1, 1)],
        ..Default::default()
    })
}

/// The data clustered (scaled as analysed), one row per observation titled by its label,
/// with the cluster of each row in a last column.
fn data_with_clusters(
    names: &[String],
    data: &[Vec<f64>],
    clusters: &[usize],
    labels: &[String],
) -> DataTable {
    let mut out =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 0, data.len());
    for (j, n) in names.iter().enumerate() {
        out.push_dataset(n);
        for (i, row) in data.iter().enumerate() {
            out.set_number(GridCol::Y(j, 0), i, row[j]);
        }
    }
    let cidx = out.datasets.len();
    out.push_dataset("Cluster");
    for (i, l) in clusters.iter().enumerate() {
        out.set_text(GridCol::Y(cidx, 0), i, &format!("Cluster {}", l + 1));
        out.row_titles[i] = labels[i].clone();
    }
    out
}
