//! Variance data tables built from the data of a case.

use crate::case::{MvVar, SurvGroup, TableSpec};
use variance_core::table::{Cell, CellValue, DataTable, GridCol, TableKind, VariableType, YFormat};

/// Title of the j-th data set when the case does not give one: A, B, C… Z, AA, AB…
pub fn letter_title(j: usize) -> String {
    variance_core::table::letter(j)
}

/// Returns the explicit title for dataset `j`, falling back to its alphabetical letter.
fn title(titles: &[String], j: usize) -> String {
    titles.get(j).cloned().unwrap_or_else(|| letter_title(j))
}

/// Builds a [`TableKind::Column`] table from column vectors.
fn build_column(columns: &[Vec<Option<f64>>], titles: &[String]) -> DataTable {
    let rows = columns.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let mut t =
        DataTable::new(TableKind::Column, YFormat::Replicates, 1, columns.len().max(1), rows);
    for (j, col) in columns.iter().enumerate() {
        t.datasets[j].title = title(titles, j);
        for (i, v) in col.iter().enumerate() {
            if let Some(v) = v {
                t.set_number(GridCol::Y(j, 0), i, *v);
            }
        }
    }
    t
}

/// Builds a [`TableKind::XY`] table from X values and replicated Y datasets.
fn build_xy(x: &[Option<f64>], y: &[Vec<Vec<Option<f64>>>], titles: &[String]) -> DataTable {
    let rows = x.len().max(y.iter().map(Vec::len).max().unwrap_or(0)).max(1);
    let reps = y.iter().flatten().map(Vec::len).max().unwrap_or(1).max(1);
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, reps, y.len().max(1), rows);
    for (i, v) in x.iter().enumerate() {
        if let Some(v) = v {
            t.set_number(GridCol::X, i, *v);
        }
    }
    for (d, ds) in y.iter().enumerate() {
        t.datasets[d].title = title(titles, d);
        for (i, row) in ds.iter().enumerate() {
            for (k, v) in row.iter().enumerate() {
                if let Some(v) = v {
                    t.set_number(GridCol::Y(d, k), i, *v);
                }
            }
        }
    }
    t
}

/// Builds a [`TableKind::Grouped`] table from row titles and `[row][col][rep]` cells.
fn build_grouped(rows: &[String], cells: &[Vec<Vec<Option<f64>>>], titles: &[String]) -> DataTable {
    let n_rows = cells.len().max(1);
    let n_cols = cells.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let reps = cells.iter().flatten().map(Vec::len).max().unwrap_or(1).max(1);
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, reps, n_cols, n_rows);
    for j in 0..n_cols {
        t.datasets[j].title = title(titles, j);
    }
    for (i, row) in cells.iter().enumerate() {
        t.row_titles[i] = rows.get(i).cloned().unwrap_or_else(|| format!("Row {}", i + 1));
        for (j, cell) in row.iter().enumerate() {
            for (k, v) in cell.iter().enumerate() {
                if let Some(v) = v {
                    t.set_number(GridCol::Y(j, k), i, *v);
                }
            }
        }
    }
    t
}

/// Builds a [`TableKind::Nested`] table from `[group][unit][rep]` measurements.
fn build_nested(groups: &[Vec<Vec<Option<f64>>>], titles: &[String]) -> DataTable {
    let n_groups = groups.len().max(1);
    let units = groups.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let reps = groups.iter().flatten().map(Vec::len).max().unwrap_or(0).max(1);
    let mut t = DataTable::new(TableKind::Nested, YFormat::Replicates, units, n_groups, reps);
    for j in 0..n_groups {
        t.datasets[j].title = title(titles, j);
    }
    for (j, g) in groups.iter().enumerate() {
        for (u, unit) in g.iter().enumerate() {
            for (i, v) in unit.iter().enumerate() {
                if let Some(v) = v {
                    t.set_number(GridCol::Y(j, u), i, *v);
                }
            }
        }
    }
    t
}

/// Builds a [`TableKind::Contingency`] table from count rows.
fn build_contingency(counts: &[Vec<f64>], rows: &[String], titles: &[String]) -> DataTable {
    let n_rows = counts.len().max(1);
    let n_cols = counts.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, n_cols, n_rows);
    for j in 0..n_cols {
        t.datasets[j].title = title(titles, j);
    }
    for (i, row) in counts.iter().enumerate() {
        t.row_titles[i] = rows.get(i).cloned().unwrap_or_else(|| format!("Row {}", i + 1));
        for (j, v) in row.iter().enumerate() {
            t.set_number(GridCol::Y(j, 0), i, *v);
        }
    }
    t
}

/// Builds a [`TableKind::Survival`] table from time/event groups.
fn build_survival(groups: &[SurvGroup], titles: &[String]) -> DataTable {
    let n: usize = groups.iter().map(|g| g.time.len()).sum();
    let mut t =
        DataTable::new(TableKind::Survival, YFormat::Replicates, 1, groups.len().max(1), n.max(1));
    let mut r = 0;
    for (g, grp) in groups.iter().enumerate() {
        t.datasets[g].title = title(titles, g);
        for (time, ev) in grp.time.iter().zip(&grp.event) {
            t.set_number(GridCol::X, r, *time);
            t.set_number(GridCol::Y(g, 0), r, f64::from(*ev));
            r += 1;
        }
    }
    t
}

/// Builds a summary-format (Mean + SD/SEM/CV/N) table.
fn build_summary(
    table: &str,
    format: &str,
    x: &[Option<f64>],
    y: &[Vec<Vec<Option<f64>>>],
    titles: &[String],
) -> DataTable {
    let kind = match table {
        "xy" => TableKind::XY,
        "grouped" => TableKind::Grouped,
        _ => TableKind::Column,
    };
    let fmt = match format {
        "mean_sem" => YFormat::MeanSem,
        "mean_cv" => YFormat::MeanCv,
        "mean_sd_n" => YFormat::MeanSdN,
        "mean_sem_n" => YFormat::MeanSemN,
        "mean_cv_n" => YFormat::MeanCvN,
        "mean_pm" => YFormat::MeanPlusMinus,
        "mean_ul" => YFormat::MeanUpperLower,
        _ => YFormat::MeanSd,
    };
    let rows = x.len().max(y.iter().map(Vec::len).max().unwrap_or(0)).max(1);
    let mut t = DataTable::new(kind, fmt, 1, y.len().max(1), rows);
    if kind == TableKind::XY {
        for (i, v) in x.iter().enumerate() {
            if let Some(v) = v {
                t.set_number(GridCol::X, i, *v);
            }
        }
    }
    if kind == TableKind::Grouped {
        for (i, r) in t.row_titles.iter_mut().enumerate() {
            *r = format!("Row {}", i + 1);
        }
    }
    for (d, ds) in y.iter().enumerate() {
        t.datasets[d].title = title(titles, d);
        for (i, row) in ds.iter().enumerate() {
            for (k, v) in row.iter().enumerate() {
                if let Some(v) = v {
                    t.set_number(GridCol::Y(d, k), i, *v);
                }
            }
        }
    }
    t
}

/// Builds a [`TableKind::MultipleVariables`] table from continuous and categorical variables.
fn build_mv(vars: &[MvVar]) -> DataTable {
    let rows = vars.iter().map(|v| v.values.len().max(v.labels.len())).max().unwrap_or(0).max(1);
    let mut t = DataTable::new(
        TableKind::MultipleVariables,
        YFormat::Replicates,
        1,
        vars.len().max(1),
        rows,
    );
    for (j, v) in vars.iter().enumerate() {
        t.datasets[j].title = v.name.clone();
        if v.categorical() {
            t.datasets[j].var_type = VariableType::Categorical;
            t.datasets[j].levels = v.levels.clone();
            for (i, l) in v.labels.iter().enumerate() {
                if let Some(l) = l
                    && let Some(c) = t.cell_mut(GridCol::Y(j, 0), i)
                {
                    *c = Cell { value: CellValue::Text(l.clone()), ..Cell::default() };
                }
            }
        } else {
            t.datasets[j].var_type = VariableType::Continuous;
            for (i, x) in v.values.iter().enumerate() {
                if let Some(x) = x {
                    t.set_number(GridCol::Y(j, 0), i, *x);
                }
            }
        }
    }
    t
}

/// Builds the data table of a case.
pub fn build(spec: &TableSpec) -> DataTable {
    match spec {
        TableSpec::Column { columns, titles } => build_column(columns, titles),
        TableSpec::Xy { x, y, titles } => build_xy(x, y, titles),
        TableSpec::Grouped { rows, cells, titles } => build_grouped(rows, cells, titles),
        TableSpec::Nested { groups, titles } => build_nested(groups, titles),
        TableSpec::Contingency { counts, rows, titles } => build_contingency(counts, rows, titles),
        TableSpec::Survival { groups, titles } => build_survival(groups, titles),
        TableSpec::Summary { table, format, x, y, titles } => {
            build_summary(table, format, x, y, titles)
        }
        TableSpec::Mv { vars } => build_mv(vars),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_table() {
        let t = build(&TableSpec::Column {
            columns: vec![vec![Some(1.0), None, Some(3.0)], vec![Some(4.0)]],
            titles: vec![],
        });
        assert_eq!(t.datasets.len(), 2);
        assert_eq!(t.dataset_values(0), vec![1.0, 3.0]);
        assert_eq!(t.dataset_values(1), vec![4.0]);
        assert_eq!(t.datasets[1].title, "B");
    }

    #[test]
    fn survival_table() {
        let t = build(&TableSpec::Survival {
            groups: vec![
                SurvGroup { time: vec![1.0, 2.0], event: vec![1, 0] },
                SurvGroup { time: vec![3.0], event: vec![1] },
            ],
            titles: vec![],
        });
        assert_eq!(t.n_rows, 3);
        assert_eq!(t.x_value(2), Some(3.0));
        assert_eq!(t.value(1, 0, 2), Some(1.0));
        assert_eq!(t.value(0, 0, 2), None);
    }
}
