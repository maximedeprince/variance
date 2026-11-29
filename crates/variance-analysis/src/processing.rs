//! Data processing: transforms, normalization, pruning, baseline subtraction, transposition,
//! fraction of total, outlier identification and rearrangement of multiple-variables tables.

use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisDef, Family, GraphHint};
use variance_core::graph::GraphKind;
use variance_core::table::{Cell, CellValue, TableKind, YFormat};

mod baseline;
mod concentration;
mod extract;
mod fraction_total;
mod normalize;
mod outliers;
mod prune;
mod select;
mod transform;
mod transpose;

use baseline::{baseline_params, run_baseline};
use concentration::{conc_params, run_transform_conc};
pub use extract::extract_defaults;
use extract::{extract_params, run_extract};
use fraction_total::{fraction_params, run_fraction_total};
use normalize::{normalize_params, run_normalize};
use outliers::{outlier_params, run_outliers};
use prune::{prune_params, run_prune};
use select::{run_select, select_params};
use transform::{run_transform, transform_params};
use transpose::run_transpose;

/// The definitions of the analyses of this module, for the [`registry`](crate::registry).
#[expect(clippy::too_many_lines, reason = "a declarative registry, one entry per analysis")]
pub(crate) fn defs() -> Vec<AnalysisDef> {
    const NUMERIC: &[TableKind] = &[
        TableKind::XY,
        TableKind::Column,
        TableKind::Grouped,
        TableKind::Nested,
        TableKind::Contingency,
        TableKind::PartsOfWhole,
    ];
    vec![
        AnalysisDef {
            id: "transform",
            name: "Transform",
            family: Family::DataProcessing,
            tables: NUMERIC,
            description: "Transform X and/or Y values with standard, pharmacological or user-defined functions.",
            params: transform_params,
            run: run_transform,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "transform_conc",
            name: "Rescale X (Concentrations)",
            family: Family::DataProcessing,
            tables: &[TableKind::XY],
            description: "Replace zero, scale and log-transform concentrations.",
            params: conc_params,
            run: run_transform_conc,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "normalize",
            name: "Normalize",
            family: Family::DataProcessing,
            tables: NUMERIC,
            description: "Express each data set as a percentage or fraction of its range.",
            params: normalize_params,
            run: run_normalize,
            graph: GraphHint::Output(0, GraphKind::XyPointsLines),
        },
        AnalysisDef {
            id: "prune",
            name: "Thin Out Rows",
            family: Family::DataProcessing,
            tables: &[TableKind::XY],
            description: "Keep a range of X, or average groups of consecutive rows.",
            params: prune_params,
            run: run_prune,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "baseline",
            name: "Baseline Subtraction and Column Arithmetic",
            family: Family::DataProcessing,
            tables: NUMERIC,
            description: "Subtract (or divide by) a baseline column or rows.",
            params: baseline_params,
            run: run_baseline,
            graph: GraphHint::Output(0, GraphKind::XyPoints),
        },
        AnalysisDef {
            id: "transpose",
            name: "Transpose Table",
            family: Family::DataProcessing,
            tables: &[],
            description: "Rows become data sets and data sets become rows.",
            params: || vec![],
            run: run_transpose,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "fraction_total",
            name: "Share of Total",
            family: Family::DataProcessing,
            tables: &[
                TableKind::Column,
                TableKind::Grouped,
                TableKind::Contingency,
                TableKind::PartsOfWhole,
            ],
            description: "Divide each value by its column, row or grand total.",
            params: fraction_params,
            run: run_fraction_total,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "outliers",
            name: "Outlier Detection",
            family: Family::DataProcessing,
            tables: &[TableKind::Column],
            description: "ROUT, Grubbs or iterative Grubbs outlier detection.",
            params: outlier_params,
            run: run_outliers,
            graph: GraphHint::Output(0, GraphKind::ColumnScatter),
        },
        AnalysisDef {
            id: "extract",
            name: "Reshape Table",
            family: Family::DataProcessing,
            tables: &[TableKind::MultipleVariables],
            description: "Extract variables of a multiple-variables table into an XY or column table.",
            params: extract_params,
            run: run_extract,
            graph: GraphHint::None,
        },
        AnalysisDef {
            id: "select_transform",
            name: "Filter Rows and Compute Variables",
            family: Family::DataProcessing,
            tables: &[TableKind::MultipleVariables],
            description: "Filter rows and compute new variables.",
            params: select_params,
            run: run_select,
            graph: GraphHint::None,
        },
    ]
}

/// Label of the choice `value` of parameter `key` among `specs` (the value itself if unknown).
fn choice_label(specs: &[ParamSpec], key: &str, value: &str) -> String {
    specs
        .iter()
        .find(|s| s.key == key)
        .and_then(|s| match &s.kind {
            ParamKind::Choice { options, .. } => {
                options.iter().find(|(k, _)| *k == value).map(|(_, l)| (*l).to_string())
            }
            _ => None,
        })
        .unwrap_or_else(|| value.to_string())
}

/// Writes a number in a cell, or empties the cell for a value that is not finite.
fn set_cell(c: &mut Cell, v: f64) {
    c.value = if v.is_finite() { CellValue::Number(v) } else { CellValue::Empty };
}

/// Affine operation y → a·y + b (a and b for each row) on a data set entered as mean and
/// error: the mean is transformed, the error scaled exactly (SD, SEM, CV recomputed,
/// plus/minus or limits), N kept.
fn summary_affine(
    ds: &mut variance_core::table::DataSet,
    fmt: YFormat,
    n_rows: usize,
    mut ab: impl FnMut(usize) -> (f64, f64),
) {
    for r in 0..n_rows {
        let get = |ds: &variance_core::table::DataSet, s: usize| {
            ds.subcolumns.get(s).and_then(|c| c.get(r)).and_then(Cell::num)
        };
        let Some(m) = get(ds, 0) else { continue };
        let (a, b) = ab(r);
        let m2 = a * m + b;
        let (e1, e2) = (get(ds, 1), get(ds, 2));
        let nan = f64::NAN;
        let (n1, n2) = match fmt {
            YFormat::MeanSd | YFormat::MeanSdN | YFormat::MeanSem | YFormat::MeanSemN => {
                (e1.map_or(nan, |e| a.abs() * e), nan)
            }
            YFormat::MeanCv | YFormat::MeanCvN => {
                (e1.map_or(nan, |cv| a.abs() * cv / 100.0 * m.abs() / m2.abs() * 100.0), nan)
            }
            YFormat::MeanPlusMinus if a >= 0.0 => {
                (e1.map_or(nan, |e| a * e), e2.map_or(nan, |e| a * e))
            }
            YFormat::MeanPlusMinus => (e2.map_or(nan, |e| -a * e), e1.map_or(nan, |e| -a * e)),
            YFormat::MeanUpperLower => {
                let (u, l) = (e1.map_or(nan, |u| a * u + b), e2.map_or(nan, |l| a * l + b));
                if a >= 0.0 { (u, l) } else { (l, u) }
            }
            YFormat::Replicates => (nan, nan),
        };
        set_cell(&mut ds.subcolumns[0][r], m2);
        if let Some(c) = ds.subcolumns.get_mut(1)
            && (e1.is_some() || matches!(fmt, YFormat::MeanPlusMinus | YFormat::MeanUpperLower))
        {
            set_cell(&mut c[r], n1);
        }
        if matches!(fmt, YFormat::MeanPlusMinus | YFormat::MeanUpperLower)
            && let Some(c) = ds.subcolumns.get_mut(2)
        {
            set_cell(&mut c[r], n2);
        }
    }
}
