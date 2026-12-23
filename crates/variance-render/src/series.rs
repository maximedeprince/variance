//! Extraction of plottable series (centers, error bars, distributions) from data tables
//! according to the graph settings.

use variance_core::Project;
use variance_core::graph::{Center, ErrorKind, GraphKind, GraphSpec, PlottedDataSet, Whiskers};
use variance_core::table::{Cell, DataTable, RowSummary, YFormat};
use variance_stats::descriptive::{mean, percentile, sd, sorted};
use variance_stats::dist::{Continuous, StudentT};

/// Resolves the source table for plotted data set `d`, falling back to `primary`.
fn resolve_table<'a>(
    project: Option<&'a Project>,
    primary: &'a DataTable,
    d: &PlottedDataSet,
) -> &'a DataTable {
    d.source.and_then(|id| project?.table(id, d.source_output)).unwrap_or(primary)
}

/// A point of an XY-like series.
#[derive(Debug, Clone)]
pub struct Pt {
    /// X value (or category position).
    pub x: f64,
    /// Center Y value.
    pub y: f64,
    /// Lower end of the error bar.
    pub lo: f64,
    /// Upper end of the error bar.
    pub hi: f64,
    /// Horizontal error (half-width), NaN when absent.
    pub x_err: f64,
    /// Individual replicate values.
    pub values: Vec<f64>,
    /// Source row.
    pub row: usize,
}

/// One plotted data set as XY points.
#[derive(Debug, Clone)]
pub struct PointSeries {
    /// Index in `GraphSpec::datasets`.
    pub index: usize,
    /// Title.
    pub title: String,
    /// Points.
    pub points: Vec<Pt>,
}

/// Distribution summary of a group of values (one category).
#[derive(Debug, Clone, Default)]
pub struct Dist {
    /// Values.
    pub values: Vec<f64>,
    /// Center (mean, median or geometric mean).
    pub center: f64,
    /// Lower error.
    pub lo: f64,
    /// Upper error.
    pub hi: f64,
    /// Quartiles and median.
    pub q1: f64,
    /// Median.
    pub median: f64,
    /// Third quartile.
    pub q3: f64,
    /// Lower whisker.
    pub wlo: f64,
    /// Upper whisker.
    pub whi: f64,
    /// Points beyond the whiskers.
    pub outliers: Vec<f64>,
    /// Minimum.
    pub min: f64,
    /// Maximum.
    pub max: f64,
    /// Table row of each value of `values` (column graphs; empty when unknown).
    pub rows: Vec<usize>,
    /// Table data set and row summarized (grouped graphs).
    pub cell: Option<(usize, usize)>,
}

/// Center and error interval of raw values.
pub fn summarize(values: &[f64], center: Center, err: ErrorKind) -> (f64, f64, f64) {
    let v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let s = sorted(&v);
    let c = match center {
        Center::Mean => mean(&v),
        Center::Median => percentile(&s, 0.5),
        Center::GeometricMean => {
            if v.iter().all(|x| *x > 0.0) {
                mean(&v.iter().map(|x| x.ln()).collect::<Vec<_>>()).exp()
            } else {
                mean(&v)
            }
        }
    };
    let n = v.len() as f64;
    let (lo, hi) = match err {
        ErrorKind::None => (c, c),
        ErrorKind::Sd => {
            let d = if v.len() > 1 { sd(&v) } else { 0.0 };
            (c - d, c + d)
        }
        ErrorKind::Sem => {
            let d = if v.len() > 1 { sd(&v) / n.sqrt() } else { 0.0 };
            (c - d, c + d)
        }
        ErrorKind::Ci95 => {
            let d = if v.len() > 1 {
                StudentT::new(n - 1.0).quantile(0.975) * sd(&v) / n.sqrt()
            } else {
                0.0
            };
            (c - d, c + d)
        }
        ErrorKind::Range => (s[0], s[s.len() - 1]),
        ErrorKind::Iqr => (percentile(&s, 0.25), percentile(&s, 0.75)),
    };
    (c, lo, hi)
}

/// Full distribution summary for box/violin plots.
pub fn distribution(values: &[f64], center: Center, err: ErrorKind, whiskers: Whiskers) -> Dist {
    let s = sorted(values);
    if s.is_empty() {
        return Dist { center: f64::NAN, ..Default::default() };
    }
    let (c, lo, hi) = summarize(&s, center, err);
    let (q1, med, q3) = (percentile(&s, 0.25), percentile(&s, 0.5), percentile(&s, 0.75));
    let (wlo, whi) = match whiskers {
        Whiskers::Tukey => {
            let iqr = q3 - q1;
            let lo_f = q1 - 1.5 * iqr;
            let hi_f = q3 + 1.5 * iqr;
            (
                s.iter().copied().find(|v| *v >= lo_f).unwrap_or(s[0]),
                s.iter().rev().copied().find(|v| *v <= hi_f).unwrap_or(s[s.len() - 1]),
            )
        }
        Whiskers::MinMax => (s[0], s[s.len() - 1]),
        Whiskers::P10P90 => (percentile(&s, 0.10), percentile(&s, 0.90)),
        Whiskers::P5P95 => (percentile(&s, 0.05), percentile(&s, 0.95)),
        Whiskers::P2_5P97_5 => (percentile(&s, 0.025), percentile(&s, 0.975)),
        Whiskers::P1P99 => (percentile(&s, 0.01), percentile(&s, 0.99)),
    };
    let outliers = s.iter().copied().filter(|v| *v < wlo || *v > whi).collect();
    Dist {
        center: c,
        lo,
        hi,
        q1,
        median: med,
        q3,
        wlo,
        whi,
        outliers,
        min: s[0],
        max: s[s.len() - 1],
        values: s,
        rows: Vec::new(),
        cell: None,
    }
}

/// Half-widths (below, above) of the error bar of a row entered as mean and error, for the
/// error asked: the SD, SEM and 95% CI come from the SD (or SEM, or CV) and N entered, when
/// they are known; a range or an interquartile range cannot be computed from a mean and an
/// error (no bar, NaN). Errors entered as ± or as limits are shown as they are.
fn summary_error(t: &DataTable, s: &RowSummary, kind: ErrorKind) -> (f64, f64) {
    if kind == ErrorKind::None {
        return (0.0, 0.0);
    }
    match t.y_format {
        YFormat::MeanPlusMinus | YFormat::MeanUpperLower => (s.minus, s.plus),
        fmt => {
            let sem = if matches!(fmt, YFormat::MeanSem | YFormat::MeanSemN) {
                s.plus
            } else {
                s.sd / s.n.sqrt()
            };
            let e = match kind {
                ErrorKind::Sd => s.sd,
                ErrorKind::Sem => sem,
                ErrorKind::Ci95 if s.n >= 2.0 && sem.is_finite() => {
                    StudentT::new(s.n - 1.0).quantile(0.975) * sem
                }
                _ => f64::NAN,
            };
            (e, e)
        }
    }
}

/// XY points of the plotted data sets from `t` alone.
pub fn xy_series(t: &DataTable, spec: &GraphSpec) -> Vec<PointSeries> {
    xy_series_in(None, t, spec)
}

/// XY points of the plotted data sets, resolving foreign data sets from `project`.
pub fn xy_series_in(
    project: Option<&Project>,
    primary: &DataTable,
    spec: &GraphSpec,
) -> Vec<PointSeries> {
    spec.datasets
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            if !d.visible {
                return None;
            }
            let t = resolve_table(project, primary, d);
            if d.dataset >= t.datasets.len() {
                return None;
            }
            let mut points = Vec::new();
            for r in 0..t.n_rows {
                let x = if t.kind.has_x() {
                    match t.x_value(r) {
                        Some(x) => x,
                        None => continue,
                    }
                } else {
                    r as f64
                };
                let Some(sum) = t.row_summary(d.dataset, r) else { continue };
                let (y, lo, hi) = if sum.values.is_empty() {
                    let (m, p) = summary_error(t, &sum, spec.error_kind);
                    if !p.is_finite() || !m.is_finite() {
                        (sum.mean, sum.mean, sum.mean)
                    } else {
                        (sum.mean, sum.mean - m.max(0.0), sum.mean + p.max(0.0))
                    }
                } else {
                    summarize(&sum.values, spec.center, spec.error_kind)
                };
                if !y.is_finite() {
                    continue;
                }
                let x_err = t.x_error.get(r).and_then(Cell::num).unwrap_or(f64::NAN);
                points.push(Pt { x, y, lo, hi, x_err, values: sum.values, row: r });
            }
            Some(PointSeries { index: i, title: t.datasets[d.dataset].title.clone(), points })
        })
        .collect()
}

/// One distribution per plotted data set (column graphs) from `t` alone.
pub fn column_dists(t: &DataTable, spec: &GraphSpec) -> Vec<(usize, String, Dist)> {
    column_dists_in(None, t, spec)
}

/// One distribution per plotted data set (column graphs), resolving foreign tables in `project`.
pub fn column_dists_in(
    project: Option<&Project>,
    primary: &DataTable,
    spec: &GraphSpec,
) -> Vec<(usize, String, Dist)> {
    // An estimation plot shows the difference of the means with its confidence interval,
    // whatever center the graph had before.
    let center = if spec.kind == GraphKind::ColumnEstimation { Center::Mean } else { spec.center };
    spec.datasets
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            if !d.visible {
                return None;
            }
            let t = resolve_table(project, primary, d);
            if d.dataset >= t.datasets.len() {
                return None;
            }
            let dist = if t.is_summary_format() {
                let s = (0..t.n_rows).find_map(|r| t.row_summary(d.dataset, r));
                match s {
                    Some(s) => {
                        let (m, p) = summary_error(t, &s, spec.error_kind);
                        let m = if m.is_finite() { m.max(0.0) } else { 0.0 };
                        let p = if p.is_finite() { p.max(0.0) } else { 0.0 };
                        Dist {
                            center: s.mean,
                            lo: s.mean - m,
                            hi: s.mean + p,
                            q1: s.mean,
                            median: s.mean,
                            q3: s.mean,
                            wlo: s.mean - m,
                            whi: s.mean + p,
                            min: s.mean,
                            max: s.mean,
                            ..Default::default()
                        }
                    }
                    None => Dist { center: f64::NAN, ..Default::default() },
                }
            } else {
                let mut dist = distribution(
                    &t.dataset_values(d.dataset),
                    center,
                    spec.error_kind,
                    spec.whiskers,
                );
                // Rows of the sorted values, for the individual formats of the points.
                let mut pairs: Vec<(f64, usize)> = (0..t.n_rows)
                    .flat_map(|r| {
                        (0..t.replicates.max(1))
                            .filter_map(move |k| t.value(d.dataset, k, r).map(|v| (v, r)))
                    })
                    .collect();
                pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
                if pairs.len() == dist.values.len() {
                    dist.rows = pairs.into_iter().map(|p| p.1).collect();
                }
                dist
            };
            Some((i, t.datasets[d.dataset].title.clone(), dist))
        })
        .collect()
}

/// The distributions of one set of a grouped graph: the index of its plotted data set, its
/// title, and one distribution per row.
pub type GroupedSet = (usize, String, Vec<Dist>);

/// Grouped data from `t` alone: for each plotted data set, one distribution per used row.
pub fn grouped_dists(t: &DataTable, spec: &GraphSpec) -> (Vec<String>, Vec<GroupedSet>) {
    grouped_dists_in(None, t, spec)
}

/// Grouped data resolving foreign data sets from `project`.
pub fn grouped_dists_in(
    project: Option<&Project>,
    primary: &DataTable,
    spec: &GraphSpec,
) -> (Vec<String>, Vec<GroupedSet>) {
    let max_rows = spec
        .datasets
        .iter()
        .map(|d| resolve_table(project, primary, d).used_rows())
        .fold(primary.used_rows(), usize::max);
    let mut rows: Vec<usize> = (0..max_rows)
        .filter(|&r| {
            spec.datasets.iter().any(|d| {
                let t = resolve_table(project, primary, d);
                d.dataset < t.datasets.len() && t.row_summary(d.dataset, r).is_some()
            })
        })
        .collect();
    if spec.reverse_rows {
        rows.reverse();
    }
    let titles: Vec<String> = rows.iter().map(|&r| primary.row_label(r)).collect();
    let sets: Vec<(usize, String, Vec<Dist>)> = spec
        .datasets
        .iter()
        .enumerate()
        .filter_map(|(i, d)| {
            if !d.visible {
                return None;
            }
            let t = resolve_table(project, primary, d);
            if d.dataset >= t.datasets.len() {
                return None;
            }
            let dists = rows
                .iter()
                .map(|&r| (r, t.row_summary(d.dataset, r)))
                .map(|(r, summary)| {
                    (
                        r,
                        match summary {
                            Some(s) if s.values.is_empty() => {
                                let (m, p) = summary_error(t, &s, spec.error_kind);
                                let m = if m.is_finite() { m.max(0.0) } else { 0.0 };
                                let p = if p.is_finite() { p.max(0.0) } else { 0.0 };
                                Dist {
                                    center: s.mean,
                                    lo: s.mean - m,
                                    hi: s.mean + p,
                                    q1: s.mean,
                                    median: s.mean,
                                    q3: s.mean,
                                    wlo: s.mean,
                                    whi: s.mean,
                                    min: s.mean,
                                    max: s.mean,
                                    ..Default::default()
                                }
                            }
                            Some(s) => {
                                distribution(&s.values, spec.center, spec.error_kind, spec.whiskers)
                            }
                            None => Dist { center: f64::NAN, ..Default::default() },
                        },
                    )
                })
                .map(|(r, dist)| Dist { cell: Some((d.dataset, r)), ..dist })
                .collect();
            Some((i, t.datasets[d.dataset].title.clone(), dists))
        })
        .collect();
    if spec.transpose {
        // Rows become the data sets (colored in order) and data sets the categories.
        let categories = sets.iter().map(|s| s.1.clone()).collect();
        let transposed = titles
            .iter()
            .enumerate()
            .map(|(r, title)| (r, title.clone(), sets.iter().map(|s| s.2[r].clone()).collect()))
            .collect();
        return (categories, transposed);
    }
    (titles, sets)
}

/// Gaussian kernel density estimate on a grid (Silverman bandwidth).
pub fn kde(values: &[f64], grid: &[f64]) -> Vec<f64> {
    let n = values.len() as f64;
    if values.len() < 2 {
        return vec![0.0; grid.len()];
    }
    let s = sd(values);
    let sv = sorted(values);
    let iqr = percentile(&sv, 0.75) - percentile(&sv, 0.25);
    let spread = if iqr > 0.0 { s.min(iqr / 1.34) } else { s };
    let h = (0.9 * spread * n.powf(-0.2)).max(1e-12);
    grid.iter()
        .map(|&g| {
            values.iter().map(|v| (-0.5 * ((g - v) / h).powi(2)).exp()).sum::<f64>()
                / (n * h * (2.0 * std::f64::consts::PI).sqrt())
        })
        .collect()
}
