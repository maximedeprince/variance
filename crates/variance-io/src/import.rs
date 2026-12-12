//! Import of delimited text files and spreadsheets into data tables, and of the `<Info>`
//! and `<Notes>` sections of text files into info sheets.

use crate::{IoError, IoResult};
use serde::{Deserialize, Serialize};
use std::path::Path;
use variance_core::SheetId;
use variance_core::table::{DataTable, GridCol, TableKind, YFormat, parse_number};

/// What to import from a text file into an info sheet (constants or notes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SectionImport {
    /// Nothing.
    Skip,
    /// The portion of the file between `<Info>` and `</Info>` (or `<Notes>` and
    /// `</Notes>`).
    #[default]
    Tagged,
    /// Rows `first..=last` of the file (1-based).
    Rows(usize, usize),
}

/// Constants and notes read from a text file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InfoSections {
    /// `(name, value)` pairs.
    pub constants: Vec<(String, String)>,
    /// Notes.
    pub notes: Option<String>,
}

impl InfoSections {
    /// Whether nothing was found.
    pub fn is_empty(&self) -> bool {
        self.constants.is_empty() && self.notes.as_deref().is_none_or(|n| n.trim().is_empty())
    }
}

/// Whether the first row holds column titles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Header {
    /// Detect automatically.
    #[default]
    Auto,
    /// First row is a header.
    Yes,
    /// No header.
    No,
}

/// Role of the first column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FirstColumn {
    /// X for XY/survival tables, row titles when it contains text, data otherwise.
    #[default]
    Auto,
    /// X values.
    X,
    /// Row titles.
    RowTitles,
    /// Ordinary data.
    Data,
}

/// Import options (the "Source", "Filter" and "Placement" choices of the import dialog).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportOptions {
    /// Field delimiter (`None` = detect).
    pub delimiter: Option<char>,
    /// Header handling.
    pub header: Header,
    /// First column role.
    pub first_column: FirstColumn,
    /// Rows to skip at the top of the file.
    pub skip_rows: usize,
    /// Maximum number of data rows (`None` = all).
    pub max_rows: Option<usize>,
    /// Keep one row out of N (decimation).
    pub every_nth: usize,
    /// Strings meaning "missing value".
    pub missing: Vec<String>,
    /// Values followed by `*` are imported as excluded.
    pub asterisk_excluded: bool,
    /// Transpose rows and columns.
    pub transpose: bool,
    /// Worksheet name for spreadsheets (`None` = first sheet).
    pub sheet: Option<String>,
    /// Unstack: `(group column, value column)`, where each group becomes a data set.
    pub unstack: Option<(usize, usize)>,
    /// Number of replicate subcolumns per data set in the destination table.
    pub replicates: usize,
    /// Info constants to import.
    pub info: SectionImport,
    /// Notes to import.
    pub notes: SectionImport,
    /// Info sheet receiving the constants and notes (`None` = the info sheet of the
    /// table, created when needed).
    pub info_sheet: Option<SheetId>,
    /// Name of the new table (`None` = name of the file).
    pub table_name: Option<String>,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            delimiter: None,
            header: Header::Auto,
            first_column: FirstColumn::Auto,
            skip_rows: 0,
            max_rows: None,
            every_nth: 1,
            missing: vec!["NA".into(), "N/A".into(), ".".into(), "NaN".into(), "-".into()],
            asterisk_excluded: true,
            transpose: false,
            sheet: None,
            unstack: None,
            replicates: 1,
            info: SectionImport::Tagged,
            notes: SectionImport::Tagged,
            info_sheet: None,
            table_name: None,
        }
    }
}

/// Byte range of the first `<tag>…</tag>` section (tags matched without regard to case):
/// `(start of the opening tag, start of the content, end of the content, end of the
/// closing tag)`.
fn section(text: &str, tag: &str) -> Option<(usize, usize, usize, usize)> {
    let lower = text.to_ascii_lowercase();
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let a = lower.find(&open)?;
    let content = a + open.len();
    let b = lower[content..].find(&close).map_or(text.len(), |k| content + k);
    let end = (b + close.len()).min(text.len());
    Some((a, content, b, end))
}

/// The text without its `<Info>` and `<Notes>` sections, which are never data.
pub fn strip_sections(text: &str) -> String {
    let mut s = text.to_string();
    for tag in ["info", "notes"] {
        while let Some((a, _, _, end)) = section(&s, tag) {
            // Remove the whole lines of the section.
            let line_start = s[..a].rfind('\n').map_or(0, |k| k + 1);
            let line_end = s[end..].find('\n').map_or(s.len(), |k| end + k + 1);
            let start = if s[line_start..a].trim().is_empty() { line_start } else { a };
            let stop = if s[end..line_end].trim().is_empty() { line_end } else { end };
            s.replace_range(start..stop, "");
        }
    }
    s
}

/// Splits a line of constants: `name<TAB>value`, `name=value`, `name,value`,
/// `name;value` or `name: value`.
pub fn constant_line(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let unquote = |s: &str| s.trim().trim_matches('"').trim().to_string();
    let split = ['\t', '=', ',', ';', ':'].iter().find_map(|&d| line.split_once(d));
    Some(match split {
        Some((name, value)) => (unquote(name), unquote(value)),
        None => (unquote(line), String::new()),
    })
}

/// Reads the info constants and notes of a text: tagged sections or row ranges.
pub fn info_sections(text: &str, info: SectionImport, notes: SectionImport) -> InfoSections {
    let rows = |first: usize, last: usize| -> Vec<&str> {
        text.lines().skip(first.max(1) - 1).take(last.saturating_sub(first.max(1)) + 1).collect()
    };
    let constants = match info {
        SectionImport::Skip => Vec::new(),
        SectionImport::Tagged => section(text, "info")
            .map(|(_, a, b, _)| text[a..b].lines().filter_map(constant_line).collect())
            .unwrap_or_default(),
        SectionImport::Rows(first, last) => {
            rows(first, last).into_iter().filter_map(constant_line).collect()
        }
    };
    let notes = match notes {
        SectionImport::Skip => None,
        SectionImport::Tagged => section(text, "notes")
            .map(|(_, a, b, _)| text[a..b].trim_start_matches(['\r', '\n']).trim_end().to_string()),
        SectionImport::Rows(first, last) => Some(rows(first, last).join("\n")),
    };
    InfoSections { constants, notes: notes.filter(|n| !n.trim().is_empty()) }
}

/// Text of an info sheet with `<Info>` and `<Notes>` sections, read back by
/// [`info_sections`].
pub fn info_text(info: &variance_core::InfoSheet) -> String {
    let mut s = String::from("<Info>\n");
    for c in &info.constants {
        s.push_str(&format!(
            "{}\t{}\n",
            c.name.replace(['\t', '\n'], " "),
            c.value.replace(['\t', '\n'], " ")
        ));
    }
    s.push_str("</Info>\n<Notes>\n");
    s.push_str(info.notes.trim_end());
    s.push_str("\n</Notes>\n");
    s
}

/// Reads a text file (UTF-8, or Latin-1 when it is not valid UTF-8).
///
/// # Errors
///
/// [`IoError::Io`] if the file cannot be read.
pub fn read_text(path: &Path) -> IoResult<String> {
    let bytes = crate::fs::read(path)?;
    let text = match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().iter().map(|&b| b as char).collect(), // Latin-1 fallback
    };
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

/// Whether `path` has a spreadsheet extension handled by `calamine`.
fn is_spreadsheet(path: &Path) -> bool {
    let ext =
        path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    matches!(ext.as_str(), "xlsx" | "xlsm" | "xls" | "xlsb" | "ods")
}

/// Info constants and notes of a file, according to the import options (nothing for
/// spreadsheets).
///
/// # Errors
///
/// [`IoError::Io`] if reading the text file fails.
pub fn read_info_sections(path: &Path, opts: &ImportOptions) -> IoResult<InfoSections> {
    if is_spreadsheet(path) {
        return Ok(InfoSections::default());
    }
    Ok(info_sections(&read_text(path)?, opts.info, opts.notes))
}

/// Raw grid of strings read from a file.
pub type Grid = Vec<Vec<String>>;

/// Detects the delimiter of a text sample.
pub fn detect_delimiter(sample: &str) -> char {
    let lines: Vec<&str> = sample.lines().filter(|l| !l.trim().is_empty()).take(20).collect();
    let mut best = ('\t', 0usize);
    for d in ['\t', ';', ','] {
        let counts: Vec<usize> = lines.iter().map(|l| l.matches(d).count()).collect();
        let min = counts.iter().copied().min().unwrap_or(0);
        if min > best.1 {
            best = (d, min);
        }
    }
    if best.1 == 0 && lines.iter().any(|l| l.split_whitespace().count() > 1) { ' ' } else { best.0 }
}

/// Parses delimited text.
///
/// # Errors
///
/// [`IoError::Format`] if the CSV parser rejects a malformed record.
pub fn parse_text(text: &str, opts: &ImportOptions) -> IoResult<Grid> {
    let delim = opts.delimiter.unwrap_or_else(|| detect_delimiter(text));
    let mut grid = Vec::new();
    if delim == ' ' {
        for line in text.lines() {
            grid.push(line.split_whitespace().map(str::to_string).collect());
        }
    } else {
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(delim as u8)
            .has_headers(false)
            .flexible(true)
            .trim(csv::Trim::All)
            .from_reader(text.as_bytes());
        for rec in rdr.records() {
            let rec = rec.map_err(|e| IoError::Format(e.to_string()))?;
            grid.push(rec.iter().map(str::to_string).collect());
        }
    }
    Ok(grid)
}

/// Reads the raw grid of a text file or spreadsheet.
///
/// # Errors
///
/// [`IoError::Io`] if reading the file fails, or [`IoError::Format`] if parsing the text or
/// spreadsheet fails.
pub fn read_grid(path: &Path, opts: &ImportOptions) -> IoResult<Grid> {
    if is_spreadsheet(path) {
        return read_spreadsheet(path, opts.sheet.as_deref());
    }
    parse_text(&strip_sections(&read_text(path)?), opts)
}

/// Opens a spreadsheet file.
#[cfg(not(target_arch = "wasm32"))]
fn workbook(path: &Path) -> IoResult<calamine::Sheets<std::io::BufReader<std::fs::File>>> {
    calamine::open_workbook_auto(path).map_err(|e| IoError::Format(e.to_string()))
}

/// Opens a spreadsheet file held in memory.
#[cfg(target_arch = "wasm32")]
fn workbook(path: &Path) -> IoResult<calamine::Sheets<std::io::Cursor<Vec<u8>>>> {
    calamine::open_workbook_auto_from_rs(crate::fs::open(path)?)
        .map_err(|e| IoError::Format(e.to_string()))
}

/// Names of the worksheets of a spreadsheet (empty for a text file).
///
/// # Errors
///
/// [`IoError::Format`] if the workbook cannot be opened.
pub fn sheet_names(path: &Path) -> IoResult<Vec<String>> {
    use calamine::Reader;
    if !is_spreadsheet(path) {
        return Ok(Vec::new());
    }
    let wb = workbook(path)?;
    Ok(wb.sheet_names().clone())
}

/// Reads a worksheet of a spreadsheet file.
///
/// # Errors
///
/// [`IoError::Format`] if the workbook cannot be opened, contains no worksheet, or the
/// requested sheet cannot be read.
pub fn read_spreadsheet(path: &Path, sheet: Option<&str>) -> IoResult<Grid> {
    use calamine::{Data, Reader};
    let mut wb = workbook(path)?;
    let names = wb.sheet_names().clone();
    let name = sheet
        .map(str::to_string)
        .or_else(|| names.first().cloned())
        .ok_or_else(|| IoError::Format("the workbook has no worksheet".into()))?;
    let range = wb.worksheet_range(&name).map_err(|e| IoError::Format(e.to_string()))?;
    Ok(range
        .rows()
        .map(|row| {
            row.iter()
                .map(|c| match c {
                    Data::Empty => String::new(),
                    Data::String(s) => s.clone(),
                    Data::Float(f) => variance_core::format::format_general(*f),
                    Data::Int(i) => i.to_string(),
                    Data::Bool(b) => {
                        if *b {
                            "1".into()
                        } else {
                            "0".into()
                        }
                    }
                    other => other.to_string(),
                })
                .collect()
        })
        .collect())
}

/// Whether `s` parses as a number (allowing a trailing exclusion asterisk).
fn is_numeric(s: &str) -> bool {
    parse_number(s.trim_end_matches('*')).is_some()
}

/// Applies filters (skip, decimation, max rows, missing codes, transpose, unstack).
pub fn filter_grid(mut grid: Grid, opts: &ImportOptions) -> (Grid, Option<Vec<String>>) {
    grid.drain(..opts.skip_rows.min(grid.len()));
    grid.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    if opts.transpose {
        let w = grid.iter().map(Vec::len).max().unwrap_or(0);
        grid = (0..w)
            .map(|j| grid.iter().map(|r| r.get(j).cloned().unwrap_or_default()).collect())
            .collect();
    }
    let header = match opts.header {
        Header::Yes => true,
        Header::No => false,
        Header::Auto => {
            grid.len() > 1
                && grid[0]
                    .iter()
                    .zip(&grid[1])
                    .any(|(a, b)| !a.trim().is_empty() && !is_numeric(a) && is_numeric(b))
                && grid[0].iter().all(|a| !is_numeric(a) || a.trim().is_empty())
        }
    };
    let titles = if header && !grid.is_empty() { Some(grid.remove(0)) } else { None };
    let step = opts.every_nth.max(1);
    let mut rows: Grid = grid.into_iter().step_by(step).collect();
    if let Some(m) = opts.max_rows {
        rows.truncate(m);
    }
    for r in &mut rows {
        for c in r.iter_mut() {
            if opts.missing.iter().any(|m| m.eq_ignore_ascii_case(c.trim())) {
                c.clear();
            }
            if !opts.asterisk_excluded && c.ends_with('*') {
                c.pop();
            }
        }
    }
    if let Some((g, v)) = opts.unstack {
        let mut groups: Vec<String> = Vec::new();
        let mut cols: Vec<Vec<String>> = Vec::new();
        for r in &rows {
            let key = r.get(g).cloned().unwrap_or_default();
            let val = r.get(v).cloned().unwrap_or_default();
            let k = if let Some(k) = groups.iter().position(|x| *x == key) {
                k
            } else {
                groups.push(key);
                cols.push(Vec::new());
                groups.len() - 1
            };
            cols[k].push(val);
        }
        let n = cols.iter().map(Vec::len).max().unwrap_or(0);
        let out: Grid = (0..n)
            .map(|i| cols.iter().map(|c| c.get(i).cloned().unwrap_or_default()).collect())
            .collect();
        return (out, Some(groups));
    }
    (rows, titles)
}

/// Builds a new data table of the given kind from a filtered grid.
pub fn grid_to_table(
    grid: &Grid,
    titles: Option<&[String]>,
    kind: TableKind,
    opts: &ImportOptions,
) -> DataTable {
    let width = grid.iter().map(Vec::len).max().unwrap_or(0);
    let first_text =
        grid.iter().any(|r| r.first().is_some_and(|c| !c.trim().is_empty() && !is_numeric(c)));
    let role = match opts.first_column {
        FirstColumn::Auto if kind.has_x() => FirstColumn::X,
        FirstColumn::Auto if first_text && kind != TableKind::MultipleVariables => {
            FirstColumn::RowTitles
        }
        FirstColumn::Auto => FirstColumn::Data,
        r => r,
    };
    let reps = if matches!(
        kind,
        TableKind::XY | TableKind::Grouped | TableKind::Column | TableKind::Nested
    ) {
        opts.replicates.max(1)
    } else {
        1
    };
    let data_cols = width.saturating_sub(usize::from(role != FirstColumn::Data));
    let n_sets = data_cols.div_ceil(reps).max(1);
    let mut t = DataTable::new(kind, YFormat::Replicates, reps, n_sets, grid.len().max(1));
    let offset = usize::from(role != FirstColumn::Data);
    if let Some(ti) = titles {
        if role == FirstColumn::X
            && let Some(x) = ti.first().filter(|s| !s.is_empty())
        {
            t.x_title = x.clone();
        }
        for d in 0..n_sets {
            if let Some(s) = ti.get(offset + d * reps).filter(|s| !s.trim().is_empty()) {
                t.datasets[d].title = s.trim().to_string();
            }
        }
    }
    for (r, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if cell.trim().is_empty() {
                continue;
            }
            if j < offset {
                match role {
                    FirstColumn::X => t.set_text(GridCol::X, r, cell),
                    _ => t.row_titles[r] = cell.trim().to_string(),
                }
            } else {
                let k = j - offset;
                t.set_text(GridCol::Y(k / reps, k % reps), r, cell);
            }
        }
    }
    t
}

/// Imports a file into a new table. Returns the table and a suggested sheet name.
///
/// # Errors
///
/// [`IoError::Io`] if reading the file fails, or [`IoError::Format`] if parsing fails or no
/// data rows remain after filtering.
pub fn import_file(
    path: &Path,
    kind: TableKind,
    opts: &ImportOptions,
) -> IoResult<(DataTable, String)> {
    let grid = read_grid(path, opts)?;
    let (grid, titles) = filter_grid(grid, opts);
    if grid.is_empty() {
        return Err(IoError::Format("the file contains no data".into()));
    }
    let t = grid_to_table(&grid, titles.as_deref(), kind, opts);
    let name = match opts.table_name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => n.to_string(),
        None => path
            .file_stem()
            .map_or_else(|| "Imported".to_string(), |s| s.to_string_lossy().to_string()),
    };
    Ok((t, name))
}

/// Inserts a grid into an existing table at a grid position (like a paste).
pub fn insert_into(table: &mut DataTable, grid: &Grid, start_row: usize, start_col: usize) {
    let text = grid.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\n");
    table.paste_text(start_col, start_row, &text, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_and_notes_sections() {
        let text = "<Info>\nProject\tP-12\nOperator = Ana\n\"Lot\",\"42\"\n</Info>\n<NOTES>\nFirst line\n  indented\n</notes>\nDose,Response\n1,2\n2,4\n";
        let s = info_sections(text, SectionImport::Tagged, SectionImport::Tagged);
        assert_eq!(
            s.constants,
            vec![
                ("Project".to_string(), "P-12".to_string()),
                ("Operator".to_string(), "Ana".to_string()),
                ("Lot".to_string(), "42".to_string())
            ]
        );
        assert_eq!(s.notes.as_deref(), Some("First line\n  indented"));
        // The sections are not data.
        let stripped = strip_sections(text);
        assert_eq!(stripped, "Dose,Response\n1,2\n2,4\n");
        let grid = parse_text(&stripped, &ImportOptions::default()).unwrap();
        assert_eq!(grid.len(), 3);
        // Row ranges and skipping.
        let r = info_sections("a=1\nb=2\nc=3\n", SectionImport::Rows(2, 3), SectionImport::Skip);
        assert_eq!(r.constants.len(), 2);
        assert_eq!(r.constants[0].0, "b");
        assert!(r.notes.is_none());
        assert!(info_sections("1,2\n", SectionImport::Tagged, SectionImport::Tagged).is_empty());
        let n = info_sections("x\ny\nz", SectionImport::Skip, SectionImport::Rows(1, 2));
        assert_eq!(n.notes.as_deref(), Some("x\ny"));
        // An exported info sheet is read back unchanged.
        let mut info = variance_core::InfoSheet {
            notes: "Line <b>one</b>\n\tTwo".into(),
            ..Default::default()
        };
        info.set_constant("Project", "P-1");
        let back = info_sections(&info_text(&info), SectionImport::Tagged, SectionImport::Tagged);
        assert_eq!(back.notes.as_deref(), Some(info.notes.as_str()));
        assert!(back.constants.contains(&("Project".to_string(), "P-1".to_string())));
    }

    #[test]
    fn csv_with_header_and_x() {
        let text = "Dose;Control;Treated\n1;2,5;3\n2;NA;4\n3;6*;7\n";
        let opts = ImportOptions::default();
        let grid = parse_text(text, &opts).unwrap();
        assert_eq!(detect_delimiter(text), ';');
        let (g, titles) = filter_grid(grid, &opts);
        let t = grid_to_table(&g, titles.as_deref(), TableKind::XY, &opts);
        assert_eq!(t.x_title, "Dose");
        assert_eq!(t.datasets[1].title, "Treated");
        assert_eq!(t.value(0, 0, 0), Some(2.5));
        assert_eq!(t.value(0, 0, 1), None);
        assert_eq!(t.value(0, 0, 2), None); // excluded with '*'
        assert_eq!(t.x_value(2), Some(3.0));
    }

    #[test]
    fn unstack_groups() {
        let text = "Group,Value\nA,1\nB,2\nA,3\nB,4\nC,5\n";
        let opts =
            ImportOptions { unstack: Some((0, 1)), header: Header::Yes, ..Default::default() };
        let (g, titles) = filter_grid(parse_text(text, &opts).unwrap(), &opts);
        let o2 = ImportOptions { first_column: FirstColumn::Data, ..opts };
        let t = grid_to_table(&g, titles.as_deref(), TableKind::Column, &o2);
        assert_eq!(t.datasets.len(), 3);
        assert_eq!(t.dataset_values(0), vec![1.0, 3.0]);
        assert_eq!(t.datasets[2].title, "C");
    }
}
