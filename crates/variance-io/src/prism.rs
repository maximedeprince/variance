//! Read-only import of data tables, info sheets, and linked graph sheets from the ZIP-based
//! Prism 10+ project format (`.prism` / `.prismt`).
//!
//! The document index gives the sheet order. Each data sheet points to its CSV storage and to
//! the metadata for its columns, and each info sheet stores plain-text notes and named
//! constants. Graph sheets linked to imported data tables are imported on a best-effort basis
//! (Prism does not publish a formal graph JSON schema; unlinked or unrecognized graph sheets
//! are skipped and reported in the import summary). See `GraphPad`'s format overview and FAQ
//! 2254 for the container layout.

mod graph;
mod table;

use crate::project::OpenedProject;
use crate::{IoError, IoResult};
use csv::StringRecord;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{Read, Seek};
use variance_core::info::InfoConstant;
use variance_core::table::DataTable;
use variance_core::{InfoSheet, MAX_DATA_TABLES, Project, SheetContent};
use zip::ZipArchive;
use zip::result::ZipError;

// Bound both the decompressed bytes read and the number of cells materialized.
const MAX_ENTRY_BYTES: u64 = 32 * 1024 * 1024;
const MAX_IMPORT_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ROWS: usize = 1_000_000;
const MAX_COLUMNS: usize = 10_000;
const MAX_TABLE_CELLS: usize = 2_000_000;
const MAX_PROJECT_CELLS: usize = 4_000_000;
const MAX_REPORTED_SKIPS: usize = 5;

#[derive(Deserialize)]
struct Document {
    #[serde(rename = "@class")]
    class: String,
    #[serde(default)]
    sheets: DocumentSheets,
}

#[derive(Default, Deserialize)]
struct DocumentSheets {
    #[serde(default)]
    data: Vec<String>,
    #[serde(default)]
    info: Vec<String>,
    #[serde(default)]
    graphs: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(untagged)]
enum Title {
    #[default]
    Empty,
    Plain(String),
    Styled {
        #[serde(default)]
        string: Option<String>,
    },
}

impl Title {
    fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::Plain(text) => text,
            Self::Styled { string } => string.as_deref().unwrap_or(""),
        }
    }

    fn into_text(self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Plain(text) => text,
            Self::Styled { string } => string.unwrap_or_default(),
        }
    }
}

#[derive(Deserialize)]
struct DataSheet {
    #[serde(default)]
    title: Title,
    table: table::Table,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrismInfoSheet {
    #[serde(rename = "@class", default)]
    class: Option<String>,
    #[serde(default)]
    title: Title,
    #[serde(default)]
    experiment_date: Title,
    #[serde(default)]
    notes_text: Title,
    #[serde(default)]
    constants: Vec<PrismInfoConstant>,
}

#[derive(Deserialize)]
struct PrismInfoConstant {
    #[serde(default)]
    name: Title,
    #[serde(default)]
    value: Title,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Storage {
    version: u32,
    number_of_rows: usize,
    number_of_columns: usize,
}

struct Archive<R> {
    zip: ZipArchive<R>,
    remaining_bytes: u64,
    remaining_cells: usize,
}

/// Counts and skip reasons used to format a Prism import summary (`.prism` or `.pzfx`).
pub(crate) struct ImportReport<'a> {
    pub(crate) imported_tables: usize,
    pub(crate) imported_info: usize,
    pub(crate) imported_graphs: usize,
    pub(crate) skipped_graphs: usize,
    pub(crate) failed_tables: usize,
    pub(crate) limit_skipped_tables: usize,
    pub(crate) failed_info: usize,
    pub(crate) details: &'a [String],
}

/// Opens the data tables, info sheets, and linked graph sheets of a Prism archive in document
/// index order.
pub(crate) fn read<R: Read + Seek>(reader: R) -> IoResult<OpenedProject> {
    let zip = ZipArchive::new(reader)
        .map_err(|error| invalid(format!("cannot open the .prism archive ({error})")))?;
    let mut archive =
        Archive { zip, remaining_bytes: MAX_IMPORT_BYTES, remaining_cells: MAX_PROJECT_CELLS };
    let document: Document = archive.json("document.json")?;
    if document.class != "Document" {
        return Err(invalid("document.json does not describe a Prism document"));
    }
    if document.sheets.data.is_empty() {
        return Err(invalid("this Prism project has no data tables"));
    }

    let mut project = Project::new();
    let mut details = Vec::new();
    let mut table_index = graph::TableIndex::default();
    let mut imported_tables = 0usize;
    let mut failed_tables = 0usize;
    let mut limit_skipped_tables = 0usize;
    for (index, id) in document.sheets.data.iter().enumerate() {
        if imported_tables == MAX_DATA_TABLES {
            limit_skipped_tables = document.sheets.data.len() - index;
            break;
        }
        let label = format!("Data table {}", index + 1);
        match archive.data_sheet(id, &label) {
            Ok((title, data, table_uid, dataset_uids)) => {
                let table_kind = data.kind;
                let dataset_count = data.datasets.len();
                let sheet_id = project
                    .add_sheet(&title, SheetContent::Data(data))
                    .map_err(|e| invalid(e.to_string()))?;
                let target = graph::TableTarget { sheet_id, table_kind, dataset_count };
                table_index.sheets.insert(id.clone(), target);
                table_index.tables.insert(table_uid, target);
                for (ds_idx, ds_uid) in dataset_uids.into_iter().enumerate() {
                    table_index.datasets.insert(ds_uid, (target, ds_idx));
                }
                imported_tables += 1;
            }
            Err(error) => {
                failed_tables += 1;
                if details.len() < MAX_REPORTED_SKIPS {
                    details.push(error_detail(&error));
                }
            }
        }
    }
    if imported_tables == 0 {
        return Err(invalid(format!(
            "no Prism data tables could be imported. {}",
            details.join("\n")
        )));
    }

    let mut imported_info = 0usize;
    let mut failed_info = 0usize;
    for (index, id) in document.sheets.info.iter().enumerate() {
        let label = format!("Project info {}", index + 1);
        match archive.info_sheet(id, &label) {
            Ok((title, info)) => {
                project
                    .add_sheet(&title, SheetContent::Info(info))
                    .map_err(|e| invalid(e.to_string()))?;
                imported_info += 1;
            }
            Err(error) => {
                failed_info += 1;
                if details.len() < MAX_REPORTED_SKIPS {
                    details.push(error_detail(&error));
                }
            }
        }
    }

    let mut imported_graphs = 0usize;
    let mut skipped_graphs = 0usize;
    for (index, id) in document.sheets.graphs.iter().enumerate() {
        let label = format!("Graph {}", index + 1);
        if let Ok(Some((title, spec))) = archive.graph_sheet(id, &label, &table_index)
            && project.add_sheet(&title, SheetContent::Graph(spec)).is_ok()
        {
            imported_graphs += 1;
        } else {
            skipped_graphs += 1;
        }
    }

    let report = ImportReport {
        imported_tables,
        imported_info,
        imported_graphs,
        skipped_graphs,
        failed_tables,
        limit_skipped_tables,
        failed_info,
        details: &details,
    };
    let import_notice = Some(import_summary(&report));
    Ok(OpenedProject { project, import_notice })
}

/// Formats a concise user-facing summary of a Prism import (`.prism` or `.pzfx`).
pub(crate) fn import_summary(report: &ImportReport<'_>) -> String {
    let mut parts = Vec::new();
    let table_noun = if report.imported_tables == 1 { "table" } else { "tables" };
    parts.push(format!("{} Prism data {table_noun}", report.imported_tables));
    if report.imported_info > 0 {
        let info_noun = if report.imported_info == 1 { "info sheet" } else { "info sheets" };
        parts.push(format!("{} {info_noun}", report.imported_info));
    }
    if report.imported_graphs > 0 {
        let graph_noun = if report.imported_graphs == 1 { "graph" } else { "graphs" };
        parts.push(format!("{} {graph_noun}", report.imported_graphs));
    }
    let joined = match parts.as_slice() {
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [a, b, c] => format!("{a}, {b} and {c}"),
        _ => parts.join(", "),
    };
    let detail_note = if report.imported_info > 0 {
        "values, labels, subcolumns, exclusions, notes and constants"
    } else {
        "values, labels, subcolumns and exclusions"
    };
    let remaining_note = match (report.imported_graphs, report.skipped_graphs) {
        (0, 0) => "Prism analyses, results, graphs and layouts remain in the source file.".into(),
        (0, s) => {
            let noun = if s == 1 { "graph" } else { "graphs" };
            format!(
                "Prism analyses, results, layouts and {s} {noun} (unsupported or not linked to an \
                 imported table) remain in the source file."
            )
        }
        (_, 0) => "Prism analyses, results and layouts remain in the source file.".into(),
        (_, s) => {
            let noun = if s == 1 { "graph" } else { "graphs" };
            format!(
                "Prism analyses, results, layouts and {s} unlinked or unsupported {noun} remain \
                 in the source file."
            )
        }
    };
    let mut summary = format!("Imported {joined} ({detail_note}).\n\n{remaining_note}");
    let skipped_tables = report.failed_tables + report.limit_skipped_tables;
    if skipped_tables > 0 || report.failed_info > 0 {
        summary.push_str("\n\n");
        append_skipped_header(&mut summary, skipped_tables, report.failed_info);
        for detail in report.details {
            summary.push_str(&format!("\n• {detail}"));
        }
        let unreported =
            (report.failed_tables + report.failed_info).saturating_sub(report.details.len());
        if unreported > 0 {
            let noun = if unreported == 1 { "sheet" } else { "sheets" };
            summary.push_str(&format!("\n• {unreported} additional {noun} skipped."));
        }
        if report.limit_skipped_tables > 0 {
            let noun = if report.limit_skipped_tables == 1 {
                "remaining table was"
            } else {
                "remaining tables were"
            };
            summary.push_str(&format!(
                "\n• Variance supports at most {MAX_DATA_TABLES} data tables per project \
                 ({} {noun} not imported).",
                report.limit_skipped_tables
            ));
        }
    }
    summary
}

fn append_skipped_header(summary: &mut String, skipped_tables: usize, skipped_info: usize) {
    match (skipped_tables, skipped_info) {
        (t, 0) => {
            let noun = if t == 1 { "table was" } else { "tables were" };
            summary.push_str(&format!("{t} data {noun} skipped."));
        }
        (0, i) => {
            let noun = if i == 1 { "info sheet was" } else { "info sheets were" };
            summary.push_str(&format!("{i} {noun} skipped."));
        }
        (t, i) => {
            let t_noun = if t == 1 { "data table" } else { "data tables" };
            let i_noun = if i == 1 { "info sheet" } else { "info sheets" };
            summary.push_str(&format!("{t} {t_noun} and {i} {i_noun} were skipped."));
        }
    }
}

impl<R: Read + Seek> Archive<R> {
    fn data_sheet(
        &mut self,
        id: &str,
        fallback_title: &str,
    ) -> IoResult<(String, DataTable, String, Vec<String>)> {
        let sheet: DataSheet = (|| {
            validate_id(id)?;
            self.json(&format!("data/sheets/{id}/sheet.json"))
        })()
        .map_err(|error| invalid(format!("{fallback_title}: {}", error_detail(&error))))?;
        let mut title = sheet.title.into_text();
        if title.trim().is_empty() {
            title = fallback_title.to_owned();
        }
        let table = self
            .load_table(&sheet.table)
            .map_err(|error| invalid(format!("{title}: {}", error_detail(&error))))?;
        Ok((title, table, sheet.table.uid, sheet.table.data_sets))
    }

    /// Reads an optional Prism 10+ graph sheet and converts it when it links to an imported table.
    ///
    /// Prism does not document where graph sheets are stored: the plausible locations are tried
    /// in turn (`graphs/sheets/…` following the layout of the data sheets), and only the first
    /// one present is read, since each read counts against the import size budget.
    fn graph_sheet(
        &mut self,
        id: &str,
        fallback_title: &str,
        index: &graph::TableIndex,
    ) -> IoResult<Option<(String, variance_core::GraphSpec)>> {
        validate_id(id)?;
        let mut raw = None;
        for path in [
            format!("graphs/{id}/sheet.json"),
            format!("graphs/sheets/{id}/sheet.json"),
            format!("graph/{id}/sheet.json"),
        ] {
            raw = self.entry(&path)?;
            if raw.is_some() {
                break;
            }
        }
        let Some(bytes) = raw else {
            return Ok(None);
        };
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        let value: serde_json::Value = match serde_json::from_slice(bytes) {
            Ok(v) => v,
            Err(_) => return Ok(None),
        };
        Ok(graph::import_graph(&value, fallback_title, index))
    }

    fn info_sheet(&mut self, id: &str, fallback_title: &str) -> IoResult<(String, InfoSheet)> {
        let sheet: PrismInfoSheet = (|| {
            validate_id(id)?;
            self.json(&format!("info/{id}/sheet.json"))
        })()
        .map_err(|error| invalid(format!("{fallback_title}: {}", error_detail(&error))))?;
        if let Some(class) = &sheet.class
            && class != "InfoSheet"
        {
            return Err(invalid(format!(
                "{fallback_title}: unsupported Prism info sheet {class:?}"
            )));
        }
        let mut title = sheet.title.into_text();
        if title.trim().is_empty() {
            title = fallback_title.to_owned();
        }
        let mut constants: Vec<InfoConstant> = sheet
            .constants
            .into_iter()
            .map(|c| InfoConstant { name: c.name.into_text(), value: c.value.into_text() })
            .filter(|c| !c.name.trim().is_empty() || !c.value.trim().is_empty())
            .collect();
        let date = sheet.experiment_date.into_text();
        if !date.trim().is_empty()
            && !constants.iter().any(|c| c.name.eq_ignore_ascii_case("Experiment Date"))
        {
            constants.insert(0, InfoConstant { name: "Experiment Date".into(), value: date });
        }
        let notes = sheet.notes_text.into_text().replace("\r\n", "\n");
        let info = InfoSheet { constants, notes, ..Default::default() };
        Ok((title, info))
    }

    fn load_table(&mut self, table: &table::Table) -> IoResult<DataTable> {
        validate_id(&table.uid)?;
        let path = format!("data/tables/{}", table.uid);
        let storage: Storage = self.json(&format!("{path}/content.json"))?;
        if storage.version != 1 {
            return Err(invalid(format!(
                "unsupported Prism table storage version {}",
                storage.version
            )));
        }
        let cells = storage
            .number_of_rows
            .max(1)
            .saturating_mul(storage.number_of_columns.saturating_add(1));
        if storage.number_of_rows > MAX_ROWS
            || storage.number_of_columns > MAX_COLUMNS
            || cells > MAX_TABLE_CELLS.min(self.remaining_cells)
        {
            return Err(invalid("the data tables exceed the import size limit"));
        }
        if table.data_sets.len() > MAX_COLUMNS {
            return Err(invalid("the data table has too many data sets"));
        }
        let mut metadata = HashMap::new();
        let references = table
            .data_sets
            .iter()
            .chain(&table.x_data_set)
            .chain(&table.row_titles_data_set)
            .chain(&table.subcolumn_titles_data_set);
        for id in references {
            validate_id(id)?;
            if !metadata.contains_key(id) {
                metadata.insert(id.clone(), self.json(&format!("data/sets/{id}.json"))?);
            }
        }
        let csv_path = format!("{path}/data.csv");
        let bytes = self.entry(&csv_path)?;
        let rows = match bytes {
            Some(bytes) => csv_rows(&bytes, &storage)?,
            None if storage.number_of_rows == 0 => Vec::new(),
            None => return Err(invalid("table data.csv is missing")),
        };
        let shape = (storage.number_of_rows, storage.number_of_columns);
        let result = table.import(&metadata, &rows, shape)?;
        self.remaining_cells -= cells;
        Ok(result)
    }

    fn json<T: DeserializeOwned>(&mut self, path: &str) -> IoResult<T> {
        let bytes = self.entry(path)?.ok_or_else(|| invalid(format!("missing {path}")))?;
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        serde_json::from_slice(bytes).map_err(|error| invalid(format!("{path}: {error}")))
    }

    /// Reads an entry in memory and checks the actual uncompressed size as well as the header.
    fn entry(&mut self, path: &str) -> IoResult<Option<Vec<u8>>> {
        let file = match self.zip.by_name(path) {
            Ok(file) => file,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(invalid(format!("{path}: {error}"))),
        };
        let limit = self.remaining_bytes.min(MAX_ENTRY_BYTES);
        if file.size() > limit {
            return Err(invalid(format!("{path} exceeds the import size limit")));
        }
        let mut bytes = Vec::new();
        file.take(limit + 1).read_to_end(&mut bytes)?;
        self.remaining_bytes = self.remaining_bytes.saturating_sub(bytes.len() as u64);
        if bytes.len() as u64 > limit {
            return Err(invalid(format!("{path} exceeds the import size limit")));
        }
        Ok(Some(bytes))
    }
}

fn csv_rows(bytes: &[u8], storage: &Storage) -> IoResult<Vec<StringRecord>> {
    let bytes = if storage.number_of_columns == 1 {
        quote_blank_records(bytes)
    } else {
        Cow::Borrowed(bytes)
    };
    let mut csv = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(&*bytes);
    let mut rows = Vec::new();
    let mut cells = 0usize;
    for row in csv.records() {
        let row = row.map_err(|error| invalid(format!("invalid table CSV ({error})")))?;
        cells = cells.saturating_add(row.len());
        if cells > MAX_TABLE_CELLS || rows.len() == storage.number_of_rows {
            return Err(invalid("table CSV exceeds its declared size or the import size limit"));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// The CSV reader skips empty lines. In a one-column table an empty line is a
/// missing cell, and can be quoted without affecting line breaks inside a field.
fn quote_blank_records(bytes: &[u8]) -> Cow<'_, [u8]> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let mut quoted = false;
    let mut rewritten = None;
    let mut offset = 0;
    for line in bytes.split_inclusive(|&byte| byte == b'\n') {
        if !quoted && matches!(line, b"\n" | b"\r\n") {
            let output = rewritten.get_or_insert_with(|| bytes[..offset].to_vec());
            output.extend_from_slice(b"\"\"");
        }
        if let Some(output) = &mut rewritten {
            output.extend_from_slice(line);
        }
        // Escaped quotes occur in pairs and leave the quoted state unchanged.
        for &byte in line {
            quoted ^= byte == b'"';
        }
        offset += line.len();
    }
    rewritten.map_or(Cow::Borrowed(bytes), Cow::Owned)
}

fn validate_id(id: &str) -> IoResult<()> {
    if id.is_empty() || id.len() > 80 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(invalid("invalid Prism sheet, table or data set identifier"));
    }
    Ok(())
}

fn error_detail(error: &IoError) -> String {
    match error {
        IoError::Format(detail) => detail.clone(),
        _ => error.to_string(),
    }
}

fn invalid(message: impl Into<String>) -> IoError {
    IoError::Format(message.into())
}

#[cfg(test)]
mod tests;
