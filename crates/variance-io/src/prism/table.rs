//! Maps a Prism data table and its headerless CSV records to a Variance table.

use super::{MAX_TABLE_CELLS, Title};
use crate::{IoError, IoResult};
use csv::StringRecord;
use serde::Deserialize;
use std::collections::HashMap;
use variance_core::table::{
    Cell, DataTable, GridCol, TableKind, VariableType, XFormat, YFormat, parse_date, parse_elapsed,
    parse_number,
};

/// The layout of a data sheet's CSV, with references to its column descriptors.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Table {
    pub(super) uid: String,
    format: String,
    data_format: String,
    replicates_count: Option<usize>,
    pub(super) data_sets: Vec<String>,
    pub(super) x_data_set: Option<String>,
    x_data_set_format: Option<String>,
    pub(super) row_titles_data_set: Option<String>,
    pub(super) subcolumn_titles_data_set: Option<String>,
}

/// Dataset metadata. Each dataset occupies one or more adjacent CSV fields.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Dataset {
    title: Option<Title>,
    format: String,
    current_type: Option<String>,
    #[serde(rename = "useOldCategoriesID", alias = "useOldCategoriesId", default)]
    use_old_categories_id: bool,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    categories: Vec<Category>,
    #[serde(default)]
    replicates: Vec<Replicate>,
    #[serde(rename = "replicate ranges", default)]
    replicate_ranges: Vec<ReplicateRange>,
    #[serde(default)]
    titles: Vec<DatasetTitles>,
}

/// The literal label of a categorical level.
#[derive(Deserialize)]
struct Category {
    #[serde(default)]
    name: Title,
}

/// Custom subcolumn labels associated with one dataset.
#[derive(Deserialize)]
struct DatasetTitles {
    column: usize,
    replicates: Vec<SubcolumnTitle>,
}

/// Label and zero-based index of one replicate.
#[derive(Deserialize)]
struct SubcolumnTitle {
    replicate: usize,
    #[serde(default)]
    name: Title,
}

/// Per-subcolumn metadata.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Replicate {
    value_type: Option<String>,
    #[serde(default)]
    common_attributes: Vec<String>,
    #[serde(default)]
    cell_attributes: Vec<CellAttributes>,
}

/// A contiguous span of subcolumns sharing the same metadata.
#[derive(Deserialize)]
struct ReplicateRange {
    range: String,
    replicate: Replicate,
}

/// Cell flags for a row or span of rows in a subcolumn.
#[derive(Deserialize)]
struct CellAttributes {
    rows: String,
    #[serde(default)]
    attributes: Vec<String>,
}

/// How raw CSV values in a Prism column are parsed into Variance cells.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CellKind {
    Number,
    Text,
    Date,
    ElapsedTime,
}

/// One CSV field and where it goes in the Variance grid.
struct Column<'a> {
    grid: GridCol,
    cell_kind: CellKind,
    all_excluded: bool,
    replicate: Option<&'a Replicate>,
}

impl Table {
    /// Builds a table without inferring the layout from the data values.
    pub(super) fn import(
        &self,
        metadata: &HashMap<String, Dataset>,
        rows: &[StringRecord],
        declared_shape: (usize, usize),
    ) -> IoResult<DataTable> {
        let kind = self.kind()?;
        let (y_format, subcolumns, stored_y_format) = self.y_layout(kind)?;
        let (x_format, x_fields, x_storage) = self.x_layout(kind)?;
        let label_fields = usize::from(self.row_titles_data_set.is_some());
        let width = self
            .data_sets
            .len()
            .checked_mul(subcolumns)
            .and_then(|n| n.checked_add(x_fields + label_fields))
            .ok_or_else(|| format_error("Prism data table is too large"))?;
        validate_shape(rows, declared_shape, width)?;

        let replicates = if y_format == YFormat::Replicates { subcolumns } else { 1 };
        let mut table =
            DataTable::new(kind, y_format, replicates, self.data_sets.len(), rows.len().max(1));
        if x_format != XFormat::Numbers {
            table.set_x_format(x_format);
        }
        let columns = self.columns(
            &mut table,
            metadata,
            subcolumns,
            stored_y_format,
            (x_format, x_fields, x_storage),
            width,
        )?;
        for (field, column) in columns.iter().enumerate() {
            column.import(&mut table, rows, field)?;
        }
        Ok(table)
    }

    fn kind(&self) -> IoResult<TableKind> {
        Ok(match self.format.as_str() {
            "xy" => TableKind::XY,
            "column" => TableKind::Column,
            "grouped" => TableKind::Grouped,
            "contingency" => TableKind::Contingency,
            "survival" => TableKind::Survival,
            "parts_of_whole" => TableKind::PartsOfWhole,
            "multivariable" => TableKind::MultipleVariables,
            "nested" => TableKind::Nested,
            other => return Err(format_error(format!("unsupported Prism table type {other:?}"))),
        })
    }

    /// Prism stores CV as a standard deviation and high/low limits as signed offsets
    /// from the mean. Use the equivalent Variance summary formats to keep these values.
    fn y_layout(&self, kind: TableKind) -> IoResult<(YFormat, usize, &str)> {
        let (format, storage) = match self.data_format.as_str() {
            "y_single" => (YFormat::Replicates, "y_single"),
            "y_replicates" => (YFormat::Replicates, "y_replicates"),
            "y_sd" | "y_cv" => (YFormat::MeanSd, "y_sd"),
            "y_se" => (YFormat::MeanSem, "y_se"),
            "y_sd_n" | "y_cv_n" => (YFormat::MeanSdN, "y_sd_n"),
            "y_se_n" => (YFormat::MeanSemN, "y_se_n"),
            "y_plus_minus" | "y_high_low" => (YFormat::MeanPlusMinus, "y_plus_minus"),
            other => return Err(format_error(format!("unsupported Prism Y format {other:?}"))),
        };
        let count = if storage == "y_replicates" {
            self.replicates_count
                .filter(|&n| n > 0)
                .ok_or_else(|| format_error("missing or invalid Prism replicate count"))?
        } else {
            format.fixed_subcolumns().unwrap_or(1)
        };
        let supports_summary =
            matches!(kind, TableKind::XY | TableKind::Grouped | TableKind::Column);
        if (count > 1 && !kind.supports_subcolumns())
            || (format != YFormat::Replicates && !supports_summary)
            || self.data_sets.is_empty()
        {
            return Err(format_error("unsupported Prism Y layout for this table type"));
        }
        Ok((format, count, storage))
    }

    fn x_layout(&self, kind: TableKind) -> IoResult<(XFormat, usize, Option<&str>)> {
        if kind.has_x() != self.x_data_set.is_some() {
            return Err(format_error("Prism X metadata does not match the table type"));
        }
        match (kind, self.x_data_set_format.as_deref()) {
            (TableKind::XY | TableKind::Survival, Some("y_single")) => {
                Ok((XFormat::Numbers, 1, Some("y_single")))
            }
            (TableKind::XY, Some(fmt @ ("y_sd" | "y_se" | "x_error"))) => {
                Ok((XFormat::NumbersWithError, 2, Some(fmt)))
            }
            (
                TableKind::XY | TableKind::Survival,
                Some(fmt @ ("x_date" | "x_dates" | "date" | "dates")),
            ) => Ok((XFormat::Dates, 1, Some(fmt))),
            (
                TableKind::XY | TableKind::Survival,
                Some(fmt @ ("x_time" | "x_elapsed" | "time" | "elapsed_time")),
            ) => Ok((XFormat::ElapsedTime, 1, Some(fmt))),
            (TableKind::Survival, Some(fmt @ ("x_start_end_dates" | "start_end_dates"))) => {
                Ok((XFormat::StartEndDates, 2, Some(fmt)))
            }
            (kind, None) if !kind.has_x() => Ok((XFormat::Numbers, 0, None)),
            (_, other) => Err(format_error(format!("unsupported Prism X format {other:?}"))),
        }
    }

    /// Finds metadata in CSV order: optional row titles, optional X, then contiguous Y blocks.
    fn columns<'a>(
        &self,
        table: &mut DataTable,
        metadata: &'a HashMap<String, Dataset>,
        subcolumns: usize,
        stored_y_format: &str,
        x_spec: (XFormat, usize, Option<&str>),
        width: usize,
    ) -> IoResult<Vec<Column<'a>>> {
        let dataset = |uid: &str| {
            metadata.get(uid).ok_or_else(|| format_error(format!("missing Prism dataset {uid:?}")))
        };
        let mut columns = Vec::with_capacity(width);
        if let Some(uid) = &self.row_titles_data_set {
            let data = dataset(uid)?;
            let replicates = data.replicates("text", 1)?;
            columns.push(Column::new(GridCol::RowTitle, CellKind::Text, data, replicates[0])?);
        }
        if let Some(uid) = &self.x_data_set {
            let (x_format, x_fields, x_storage) = x_spec;
            let data = dataset(uid)?;
            let expected = x_storage.unwrap_or("y_single");
            let format = if data.format == expected
                || (x_format != XFormat::Numbers
                    && matches!(data.format.as_str(), "text" | "y_single"))
            {
                data.format.as_str()
            } else {
                expected
            };
            let replicates = data.replicates(format, x_fields)?;
            if let Some(title) = &data.title {
                table.x_title = title.as_str().to_string();
            }
            let x_cell_kind = match x_format {
                XFormat::Dates | XFormat::StartEndDates => CellKind::Date,
                XFormat::ElapsedTime => CellKind::ElapsedTime,
                XFormat::Numbers | XFormat::NumbersWithError => CellKind::Number,
            };
            columns.push(Column::new(GridCol::X, x_cell_kind, data, replicates[0])?);
            if x_fields == 2 {
                columns.push(Column::new(GridCol::XError, x_cell_kind, data, replicates[1])?);
            }
        }
        for (index, uid) in self.data_sets.iter().enumerate() {
            let data = dataset(uid)?;
            // Some archives use the display format in the dataset as well. Both known
            // representations of CV and high/low use the same CSV storage units.
            let format =
                if data.format == self.data_format { &self.data_format } else { stored_y_format };
            let replicates = data.replicates(format, subcolumns)?;
            let var_type = data.variable_type(table.kind)?;
            let output = &mut table.datasets[index];
            if let Some(title) = &data.title {
                output.title = title.as_str().to_string();
            }
            output.var_type = var_type;
            if var_type == VariableType::Categorical {
                output.levels = data
                    .categories
                    .iter()
                    .map(|category| category.name.as_str().to_string())
                    .collect();
            }
            let cell_kind = if matches!(var_type, VariableType::Categorical | VariableType::Label) {
                CellKind::Text
            } else {
                CellKind::Number
            };
            for (sub, replicate) in replicates.into_iter().enumerate() {
                columns.push(Column::new(GridCol::Y(index, sub), cell_kind, data, replicate)?);
            }
        }
        if let Some(uid) = &self.subcolumn_titles_data_set {
            dataset(uid)?.apply_titles(table, subcolumns)?;
        }
        Ok(columns)
    }
}

impl Dataset {
    /// Expands the explicit or compressed subcolumn definitions into grid order.
    fn replicates(&self, format: &str, count: usize) -> IoResult<Vec<Option<&Replicate>>> {
        if self.format != format {
            return Err(format_error(format!(
                "Prism dataset format {:?} does not match table storage {format:?}",
                self.format
            )));
        }
        if self.replicates.len() > count
            || (!self.replicates.is_empty() && !self.replicate_ranges.is_empty())
        {
            return Err(format_error("Prism subcolumn metadata does not match the table layout"));
        }
        let mut slots = vec![None; count];
        for (slot, replicate) in slots.iter_mut().zip(&self.replicates) {
            *slot = Some(replicate);
        }
        for entry in &self.replicate_ranges {
            for i in index_range(&entry.range, count)? {
                if slots[i].replace(&entry.replicate).is_some() {
                    return Err(format_error("overlapping Prism subcolumn ranges"));
                }
            }
        }
        Ok(slots)
    }

    fn variable_type(&self, kind: TableKind) -> IoResult<VariableType> {
        match (kind, self.current_type.as_deref()) {
            (_, None) => Ok(VariableType::Auto),
            (TableKind::MultipleVariables, Some("continuous")) => Ok(VariableType::Continuous),
            (TableKind::MultipleVariables, Some("label")) => Ok(VariableType::Label),
            (TableKind::MultipleVariables, Some("categorical")) if self.use_old_categories_id => {
                Err(format_error("unsupported Prism legacy categorical IDs"))
            }
            (TableKind::MultipleVariables, Some("categorical")) => Ok(VariableType::Categorical),
            (_, Some(other)) => {
                Err(format_error(format!("unsupported Prism variable type {other:?}")))
            }
        }
    }

    fn apply_titles(&self, table: &mut DataTable, subcolumns: usize) -> IoResult<()> {
        if self.format != "text_replicates" {
            return Err(format_error("invalid Prism subcolumn title format"));
        }
        for titles in &self.titles {
            let dataset = table.datasets.get_mut(titles.column).ok_or_else(|| {
                format_error("Prism subcolumn titles reference a missing dataset")
            })?;
            dataset.subcolumn_titles.resize(subcolumns, String::new());
            for title in &titles.replicates {
                let label = dataset.subcolumn_titles.get_mut(title.replicate).ok_or_else(|| {
                    format_error("Prism subcolumn title references a missing replicate")
                })?;
                *label = title.name.as_str().to_string();
            }
        }
        Ok(())
    }
}

impl<'a> Column<'a> {
    fn new(
        grid: GridCol,
        cell_kind: CellKind,
        data: &Dataset,
        replicate: Option<&'a Replicate>,
    ) -> IoResult<Self> {
        let mut all_excluded = false;
        for flag in &data.flags {
            match flag.as_str() {
                "EXCLUDED" => all_excluded = true,
                "UPPER_LOWER_STYLE" => {}
                other => {
                    return Err(format_error(format!("unsupported Prism dataset flag {other:?}")));
                }
            }
        }
        Ok(Self { grid, cell_kind, all_excluded, replicate })
    }

    /// Reads one CSV column, then applies explicit per-row exclusions from the metadata.
    fn import(&self, table: &mut DataTable, rows: &[StringRecord], field: usize) -> IoResult<()> {
        if let Some(replicate) = self.replicate {
            replicate.validate_type(self.cell_kind)?;
        }
        let default_excluded =
            self.replicate.map(|r| excluded(&r.common_attributes)).transpose()?.unwrap_or(false);
        if self.grid == GridCol::RowTitle {
            // Row titles are labels in Variance; validate cell flags without rejecting stray
            // EXCLUDED markers placed on a row title in Prism.
            if let Some(replicate) = self.replicate {
                for flags in &replicate.cell_attributes {
                    let _ = excluded(&flags.attributes)?;
                }
            }
            for (title, row) in table.row_titles.iter_mut().zip(rows) {
                *title = row[field].to_string();
            }
            return Ok(());
        }
        for (index, row) in rows.iter().enumerate() {
            let value = &row[field];
            let mut cell = self.parse(value, index, field)?;
            cell.excluded = (self.all_excluded || default_excluded) && !cell.is_empty();
            *table.cell_mut(self.grid, index).expect("validated Prism column") = cell;
        }
        if let Some(replicate) = self.replicate {
            self.apply_cell_flags(table, rows.len(), replicate)?;
        }
        Ok(())
    }

    fn parse(&self, value: &str, row: usize, field: usize) -> IoResult<Cell> {
        if value.is_empty() {
            return Ok(Cell::default());
        }
        match self.cell_kind {
            CellKind::Text => Ok(Cell::text(value)),
            CellKind::Number => parse_prism_number(value).map(Cell::number).ok_or_else(|| {
                format_error(format!(
                    "invalid Prism number at CSV row {}, column {}",
                    row + 1,
                    field + 1
                ))
            }),
            CellKind::Date => parse_date(value)
                .or_else(|| parse_prism_number(value))
                .map(Cell::number)
                .ok_or_else(|| {
                    format_error(format!(
                        "invalid Prism date at CSV row {}, column {}",
                        row + 1,
                        field + 1
                    ))
                }),
            CellKind::ElapsedTime => parse_elapsed(value)
                .or_else(|| parse_prism_number(value))
                .map(Cell::number)
                .ok_or_else(|| {
                    format_error(format!(
                        "invalid Prism elapsed time at CSV row {}, column {}",
                        row + 1,
                        field + 1
                    ))
                }),
        }
    }

    fn apply_cell_flags(
        &self,
        table: &mut DataTable,
        rows: usize,
        replicate: &Replicate,
    ) -> IoResult<()> {
        for attributes in &replicate.cell_attributes {
            let excluded = excluded(&attributes.attributes)?;
            for index in index_range(&attributes.rows, rows)? {
                let cell = table.cell_mut(self.grid, index).expect("validated Prism column");
                cell.excluded = (self.all_excluded || excluded) && !cell.is_empty();
            }
        }
        Ok(())
    }
}

fn parse_prism_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    trimmed.parse::<f64>().ok().or_else(|| parse_number(trimmed)).filter(|n| n.is_finite())
}

impl Replicate {
    fn validate_type(&self, cell_kind: CellKind) -> IoResult<()> {
        match self.value_type.as_deref() {
            None | Some("real" | "int") => Ok(()),
            Some("string") if cell_kind != CellKind::Number => Ok(()),
            Some(other) => Err(format_error(format!("unsupported Prism cell type {other:?}"))),
        }
    }
}

/// Reads the flags that affect analysis. The remaining known flags describe presentation
/// and numeric representation.
fn excluded(attributes: &[String]) -> IoResult<bool> {
    let mut excluded = false;
    for attribute in attributes {
        match attribute.as_str() {
            "EXCLUDED" => excluded = true,
            "NUMERIC" | "NOTCONV" | "POSITIVE" | "INTEGER" | "FLOAT" | "USER" | "NOAUTODEC"
            | "SCI_NOTATION" => {}
            other => return Err(format_error(format!("unsupported Prism cell flag {other:?}"))),
        }
    }
    Ok(excluded)
}

/// A zero-based single index or inclusive `start~end` range.
fn index_range(input: &str, limit: usize) -> IoResult<std::ops::RangeInclusive<usize>> {
    let (a, b) = input.split_once('~').unwrap_or((input, input));
    let bounds = a.parse::<usize>().ok().zip(b.parse::<usize>().ok());
    match bounds {
        Some((a, b)) if a <= b && b < limit => Ok(a..=b),
        _ => Err(format_error(format!("invalid Prism index range {input:?}"))),
    }
}

fn validate_shape(
    rows: &[StringRecord],
    (declared_rows, declared_width): (usize, usize),
    width: usize,
) -> IoResult<()> {
    // Include Variance's row-title column even if the source has none.
    if rows.len().max(1).saturating_mul(width.saturating_add(1)) > MAX_TABLE_CELLS {
        return Err(format_error("Prism data table is too large"));
    }
    let empty_table = declared_rows == 0 && rows.is_empty() && declared_width == 0;
    if declared_rows != rows.len()
        || (!empty_table && declared_width != width)
        || rows.iter().any(|row| row.len() != width)
    {
        return Err(format_error("Prism CSV dimensions do not match the table metadata"));
    }
    Ok(())
}

fn format_error(message: impl Into<String>) -> IoError {
    IoError::Format(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn categorical_cells_preserve_labels_and_level_order() {
        let table: Table = serde_json::from_value(json!({
            "uid": "table",
            "format": "multivariable",
            "dataFormat": "y_single",
            "dataSets": ["category"]
        }))
        .unwrap();
        let dataset: Dataset = serde_json::from_value(json!({
            "title": {"string": "Cohort", "version": 1},
            "format": "y_single",
            "currentType": "categorical",
            "categories": [{"name": "control"}, {"name": "001"}]
        }))
        .unwrap();
        let rows = [StringRecord::from(vec!["001"]), StringRecord::from(vec!["control"])];
        let imported = table.import(&HashMap::from([("category".into(), dataset)]), &rows, (2, 1));
        let imported = imported.unwrap();
        assert_eq!(imported.datasets[0].title, "Cohort");
        assert_eq!(imported.category(0, 0).as_deref(), Some("001"));
        assert_eq!(imported.levels(0), ["control", "001"]);
    }

    #[test]
    fn summaries_preserve_stored_dispersion() {
        for (format, storage, fields, format_expected) in [
            ("y_cv", "y_sd", vec!["-5", "2"], YFormat::MeanSd),
            ("y_high_low", "y_plus_minus", vec!["-5", "2", "3"], YFormat::MeanPlusMinus),
        ] {
            let table: Table = serde_json::from_value(json!({
                "uid": "table",
                "format": "grouped",
                "dataFormat": format,
                "dataSets": ["group"]
            }))
            .unwrap();
            let dataset: Dataset = serde_json::from_value(json!({
                "format": storage,
                "flags": ["UPPER_LOWER_STYLE"]
            }))
            .unwrap();
            let size = (1, fields.len());
            let data = HashMap::from([("group".into(), dataset)]);
            let table = table.import(&data, &[StringRecord::from(fields)], size).unwrap();
            let summary = table.row_summary(0, 0).unwrap();
            assert_eq!(table.y_format, format_expected);
            assert_eq!(table.replicates, 1);
            assert_eq!(summary.mean, -5.0);
            assert_eq!(summary.plus, 2.0);
            assert_eq!(summary.minus, if format == "y_cv" { 2.0 } else { 3.0 });
        }
    }

    #[test]
    fn rejects_legacy_categorical_ids_with_real_prism_key_casing() {
        let table: Table = serde_json::from_value(json!({
            "uid": "table",
            "format": "multivariable",
            "dataFormat": "y_single",
            "dataSets": ["category"]
        }))
        .unwrap();
        let dataset: Dataset = serde_json::from_value(json!({
            "title": "Group",
            "format": "y_single",
            "currentType": "categorical",
            "useOldCategoriesID": true,
            "categories": [{"name": "control"}, {"name": "treated"}]
        }))
        .unwrap();
        let rows = [StringRecord::from(vec!["0"]), StringRecord::from(vec!["1"])];
        let err = table
            .import(&HashMap::from([("category".into(), dataset)]), &rows, (2, 1))
            .unwrap_err();
        assert!(err.to_string().contains("legacy categorical"), "{err}");
    }

    #[test]
    fn imports_blank_table_with_zero_declared_csv_shape() {
        let table: Table = serde_json::from_value(json!({
            "uid": "table",
            "format": "column",
            "dataFormat": "y_single",
            "dataSets": ["a", "b"]
        }))
        .unwrap();
        let data = HashMap::from([
            (
                "a".into(),
                serde_json::from_value(json!({"title": "Ctrl", "format": "y_single"})).unwrap(),
            ),
            (
                "b".into(),
                serde_json::from_value(json!({"title": "Drug", "format": "y_single"})).unwrap(),
            ),
        ]);
        let imported = table.import(&data, &[], (0, 0)).unwrap();
        assert_eq!(imported.datasets.len(), 2);
        assert_eq!(imported.datasets[0].title, "Ctrl");
        assert_eq!(imported.datasets[1].title, "Drug");
        assert_eq!(imported.used_rows(), 0);
    }

    #[test]
    fn imports_excluded_row_titles_and_decimal_commas() {
        // Real Zenodo pattern: EXCLUDED on a row title cell does not drop the table.
        let col_table: Table = serde_json::from_value(json!({
            "uid": "t1",
            "format": "column",
            "dataFormat": "y_single",
            "rowTitlesDataSet": "rt",
            "dataSets": ["y"]
        }))
        .unwrap();
        let rt: Dataset = serde_json::from_value(json!({
            "format": "text",
            "replicates": [{
                "valueType": "string",
                "cellAttributes": [{"rows": "0", "attributes": ["EXCLUDED"]}]
            }]
        }))
        .unwrap();
        let y: Dataset = serde_json::from_value(json!({
            "title": "FN 1h",
            "format": "y_single",
            "replicates": [{"valueType": "real"}]
        }))
        .unwrap();
        let rows = [StringRecord::from(vec!["Mean", "0,95"]), StringRecord::from(vec!["", "1.25"])];
        let imported = col_table
            .import(&HashMap::from([("rt".into(), rt), ("y".into(), y)]), &rows, (2, 2))
            .unwrap();
        assert_eq!(imported.row_titles, ["Mean", ""]);
        assert_eq!(imported.value(0, 0, 0), Some(0.95));
        assert_eq!(imported.value(0, 0, 1), Some(1.25));
    }

    #[test]
    fn imports_advanced_x_formats() {
        // XY with X error bars (2 X fields).
        let xerr_table: Table = serde_json::from_value(json!({
            "uid": "t2",
            "format": "xy",
            "dataFormat": "y_single",
            "xDataSetFormat": "x_error",
            "xDataSet": "x",
            "dataSets": ["y"]
        }))
        .unwrap();
        let xerr_ds: Dataset =
            serde_json::from_value(json!({"title": "Time", "format": "x_error"})).unwrap();
        let y_ds: Dataset =
            serde_json::from_value(json!({"title": "Signal", "format": "y_single"})).unwrap();
        let imported = xerr_table
            .import(
                &HashMap::from([("x".into(), xerr_ds), ("y".into(), y_ds)]),
                &[StringRecord::from(vec!["10", "0.5", "42"])],
                (1, 3),
            )
            .unwrap();
        assert_eq!(imported.x_format, XFormat::NumbersWithError);
        assert_eq!(imported.x_value(0), Some(10.0));
        assert_eq!(imported.cell(GridCol::XError, 0).num(), Some(0.5));
        assert_eq!(imported.value(0, 0, 0), Some(42.0));

        // XY with calendar dates and elapsed times.
        let date_table: Table = serde_json::from_value(json!({
            "uid": "t3",
            "format": "xy",
            "dataFormat": "y_single",
            "xDataSetFormat": "x_date",
            "xDataSet": "x",
            "dataSets": ["y"]
        }))
        .unwrap();
        let x_date: Dataset = serde_json::from_value(json!({
            "format": "text",
            "replicates": [{"valueType": "string"}]
        }))
        .unwrap();
        let y_ds: Dataset = serde_json::from_value(json!({"format": "y_single"})).unwrap();
        let imported = date_table
            .import(
                &HashMap::from([("x".into(), x_date), ("y".into(), y_ds)]),
                &[
                    StringRecord::from(vec!["13-Jul-2013", "10"]),
                    StringRecord::from(vec!["6-Aug-2013", "20"]),
                ],
                (2, 2),
            )
            .unwrap();
        assert_eq!(imported.x_format, XFormat::Dates);
        assert_eq!(imported.x_value(0), Some(0.0));
        assert_eq!(imported.x_value(1), Some(24.0));

        let time_table: Table = serde_json::from_value(json!({
            "uid": "t4",
            "format": "xy",
            "dataFormat": "y_single",
            "xDataSetFormat": "x_time",
            "xDataSet": "x",
            "dataSets": ["y"]
        }))
        .unwrap();
        let x_time: Dataset = serde_json::from_value(json!({
            "format": "text",
            "replicates": [{"valueType": "string"}]
        }))
        .unwrap();
        let y_ds: Dataset = serde_json::from_value(json!({"format": "y_single"})).unwrap();
        let imported = time_table
            .import(
                &HashMap::from([("x".into(), x_time), ("y".into(), y_ds)]),
                &[StringRecord::from(vec!["0:30:00.000", "98"])],
                (1, 2),
            )
            .unwrap();
        assert_eq!(imported.x_format, XFormat::ElapsedTime);
        assert_eq!(imported.x_value(0), Some(0.5));
    }
}
