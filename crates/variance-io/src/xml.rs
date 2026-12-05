//! XML exchange format: data tables, info constants and notes.
//!
//! The element structure (`Table`, `XColumn`, `YColumn`, `Subcolumn`, `d`, `Info`,
//! `Constant`…) is the one of the `.pzfx` exchange files, which can therefore be imported
//! (interoperability only: Variance writes `.xml` files, whose root element is
//! `VarianceFile`).

use crate::prism::{ImportReport, import_summary};
use crate::project::OpenedProject;
use crate::{IoError, IoResult};
use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::borrow::Cow;
use std::fmt::Write;
use variance_core::info::InfoConstant;
use variance_core::table::{
    Cell, DataTable, GridCol, TableKind, VariableType, XFormat, YFormat, parse_date, parse_elapsed,
};
use variance_core::{InfoSheet, Project, SheetContent, SheetKind};

/// Maps XML `TableType` / `ExtTableType` attributes to a [`TableKind`].
fn table_kind(table_type: &str, ext: &str) -> TableKind {
    if ext.eq_ignore_ascii_case("MultipleVariables") {
        return TableKind::MultipleVariables;
    }
    if ext.eq_ignore_ascii_case("Nested") {
        return TableKind::Nested;
    }
    match table_type {
        "XY" => TableKind::XY,
        "TwoWay" => TableKind::Grouped,
        "Contingency" => TableKind::Contingency,
        "Survival" => TableKind::Survival,
        "PartsOfWhole" => TableKind::PartsOfWhole,
        "Nested" => TableKind::Nested,
        _ => TableKind::Column,
    }
}

/// Returns the XML `TableType` and optional `ExtTableType` attributes for `k`.
fn table_type_name(k: TableKind) -> (&'static str, Option<&'static str>) {
    match k {
        TableKind::XY => ("XY", None),
        TableKind::Column => ("OneWay", None),
        TableKind::Grouped => ("TwoWay", None),
        TableKind::Contingency => ("Contingency", None),
        TableKind::Survival => ("Survival", None),
        TableKind::PartsOfWhole => ("PartsOfWhole", None),
        TableKind::MultipleVariables => ("OneWay", Some("MultipleVariables")),
        TableKind::Nested => ("Nested", None),
    }
}

/// Maps an XML `YFormat` attribute value to a [`YFormat`].
fn y_format(s: &str) -> YFormat {
    match s {
        "SD" => YFormat::MeanSd,
        "SE" => YFormat::MeanSem,
        "CV" => YFormat::MeanCv,
        "SDN" => YFormat::MeanSdN,
        "SEN" => YFormat::MeanSemN,
        "CVN" => YFormat::MeanCvN,
        "low-high" => YFormat::MeanPlusMinus,
        "upper-lower-limits" => YFormat::MeanUpperLower,
        _ => YFormat::Replicates,
    }
}

/// Returns the XML `YFormat` attribute name for `f`.
fn y_format_name(f: YFormat) -> &'static str {
    match f {
        YFormat::Replicates => "replicates",
        YFormat::MeanSd => "SD",
        YFormat::MeanSem => "SE",
        YFormat::MeanCv => "CV",
        YFormat::MeanSdN => "SDN",
        YFormat::MeanSemN => "SEN",
        YFormat::MeanCvN => "CVN",
        YFormat::MeanPlusMinus => "low-high",
        YFormat::MeanUpperLower => "upper-lower-limits",
    }
}

/// Maps an XML `XFormat` attribute value to an [`XFormat`].
fn x_format(s: &str) -> XFormat {
    match s.to_ascii_lowercase().as_str() {
        "error" => XFormat::NumbersWithError,
        "date" | "dates" => XFormat::Dates,
        "time" | "elapsed" => XFormat::ElapsedTime,
        "startend" | "start-end" => XFormat::StartEndDates,
        _ => XFormat::Numbers,
    }
}

/// Maps a Prism `MVType` attribute (e.g. `"Manual|Categorical"`, `"Continues"`) to [`VariableType`].
fn parse_mv_type(s: &str) -> VariableType {
    for part in s.split('|') {
        match part.trim().to_ascii_lowercase().as_str() {
            "categorical" => return VariableType::Categorical,
            "continuous" | "continues" => return VariableType::Continuous,
            "label" => return VariableType::Label,
            _ => {}
        }
    }
    VariableType::Auto
}

/// One parsed `<YColumn>` element with its optional multiple-variables metadata.
struct ParsedYColumn {
    title: String,
    var_type: VariableType,
    levels: Vec<String>,
    subs: Vec<Vec<Cell>>,
}

/// Accumulates the elements of one `<Table>` before constructing a [`DataTable`].
#[derive(Default)]
struct TableBuilder {
    name: String,
    kind: Option<TableKind>,
    y_format: YFormat,
    x_format: XFormat,
    replicates: usize,
    row_titles: Vec<String>,
    x: Vec<Cell>,
    x_error: Vec<Cell>,
    x_adv: Vec<Vec<Cell>>,
    x_title: String,
    x_adv_title: String,
    has_x_column: bool,
    subcolumn_titles: Option<(bool, Vec<Vec<String>>)>,
    columns: Vec<ParsedYColumn>,
}

/// Parses raw text cells with `parser` while preserving exclusion flags.
/// Returns `None` if no cells parse or if any non-empty cell fails to parse.
fn parse_advanced_cells(raw: &[Cell], parser: impl Fn(&str) -> Option<f64>) -> Option<Vec<Cell>> {
    let mut parsed = Vec::with_capacity(raw.len());
    let mut any = false;
    for cell in raw {
        if cell.is_empty() {
            parsed.push(Cell::default());
            continue;
        }
        let text = cell.display();
        let val = parser(text.trim())?;
        let mut out = Cell::number(val);
        out.excluded = cell.excluded;
        parsed.push(out);
        any = true;
    }
    any.then_some(parsed)
}

impl TableBuilder {
    /// Resolves `(x_format, x, x_error, x_title)` from `<XColumn>` and `<XAdvancedColumn>`.
    fn resolve_x(&mut self) -> (XFormat, Vec<Cell>, Vec<Cell>, String) {
        let mut x = std::mem::take(&mut self.x);
        let mut x_error = std::mem::take(&mut self.x_error);
        let x_adv = std::mem::take(&mut self.x_adv);
        let title = if self.x_title.is_empty() {
            std::mem::take(&mut self.x_adv_title)
        } else {
            std::mem::take(&mut self.x_title)
        };
        match self.x_format {
            XFormat::Dates => {
                if let Some(first) = x_adv.first()
                    && let Some(dates) = parse_advanced_cells(first, parse_date)
                {
                    return (XFormat::Dates, dates, Vec::new(), title);
                }
                (XFormat::Numbers, x, x_error, title)
            }
            XFormat::ElapsedTime => {
                if let Some(first) = x_adv.first()
                    && let Some(times) = parse_advanced_cells(first, parse_elapsed)
                {
                    return (XFormat::ElapsedTime, times, Vec::new(), title);
                }
                (XFormat::Numbers, x, x_error, title)
            }
            XFormat::StartEndDates => {
                if x_adv.len() >= 2
                    && let (Some(start), Some(end)) = (
                        parse_advanced_cells(&x_adv[0], parse_date),
                        parse_advanced_cells(&x_adv[1], parse_date),
                    )
                {
                    return (XFormat::StartEndDates, start, end, title);
                }
                (XFormat::Numbers, x, x_error, title)
            }
            fmt @ (XFormat::Numbers | XFormat::NumbersWithError) => {
                if !self.has_x_column && x.is_empty() && !x_adv.is_empty() {
                    let mut iter = x_adv.into_iter().map(|col| {
                        col.into_iter()
                            .map(|c| {
                                let mut parsed = Cell::parse(&c.display());
                                if c.excluded && !parsed.is_empty() {
                                    parsed.excluded = true;
                                }
                                parsed
                            })
                            .collect()
                    });
                    x = iter.next().unwrap_or_default();
                    x_error = iter.next().unwrap_or_default();
                }
                (fmt, x, x_error, title)
            }
        }
    }

    /// Applies `<SubColumnTitles>` (per-dataset with `OwnSet="1"` or shared) to `table`.
    fn apply_subcolumn_titles(table: &mut DataTable, spec: Option<(bool, Vec<Vec<String>>)>) {
        let Some((own_set, subs)) = spec else { return };
        let subcount = table.subcolumns();
        if subs.is_empty() || subcount == 0 {
            return;
        }
        if own_set {
            for (d, ds) in table.datasets.iter_mut().enumerate() {
                let mut titles = vec![String::new(); subcount];
                for (s, col) in subs.iter().take(subcount).enumerate() {
                    if let Some(label) = col.get(d) {
                        titles[s].clone_from(label);
                    }
                }
                if titles.iter().any(|t| !t.is_empty()) {
                    ds.subcolumn_titles = titles;
                }
            }
        } else {
            let shared: Vec<String> = if subs.len() > 1 {
                subs.iter()
                    .take(subcount)
                    .map(|col| col.first().cloned().unwrap_or_default())
                    .collect()
            } else {
                subs[0].iter().take(subcount).cloned().collect()
            };
            if shared.iter().any(|t| !t.is_empty()) {
                for ds in &mut table.datasets {
                    let mut titles = vec![String::new(); subcount];
                    for (s, label) in shared.iter().enumerate() {
                        titles[s].clone_from(label);
                    }
                    ds.subcolumn_titles = titles;
                }
            }
        }
    }

    /// Builds the finished [`DataTable`] from the parsed XML columns.
    fn build(mut self) -> DataTable {
        let kind = self.kind.unwrap_or(TableKind::Column);
        let (x_fmt, x, x_error, x_title) = self.resolve_x();
        let n = self
            .row_titles
            .len()
            .max(x.len())
            .max(x_error.len())
            .max(self.columns.iter().flat_map(|c| c.subs.iter().map(Vec::len)).max().unwrap_or(0))
            .max(1);
        let reps = self
            .columns
            .iter()
            .map(|c| c.subs.len())
            .max()
            .unwrap_or(1)
            .max(self.replicates)
            .max(1);
        let mut t = DataTable::new(
            kind,
            self.y_format,
            if self.y_format == YFormat::Replicates { reps } else { 1 },
            0,
            n,
        );
        if x_fmt != XFormat::Numbers {
            t.set_x_format(x_fmt);
        }
        if !x_title.is_empty() {
            t.x_title = x_title;
        }
        for (i, r) in self.row_titles.into_iter().enumerate() {
            t.row_titles[i] = r;
        }
        if kind.has_x() {
            for (i, c) in x.into_iter().enumerate() {
                t.x[i] = c;
            }
            for (i, c) in x_error.into_iter().enumerate() {
                if let Some(cell) = t.cell_mut(GridCol::XError, i) {
                    *cell = c;
                }
            }
        }
        for col in self.columns {
            let d = t.datasets.len();
            t.push_dataset(&col.title);
            if kind == TableKind::MultipleVariables {
                t.datasets[d].var_type = col.var_type;
                if col.var_type == VariableType::Categorical && !col.levels.is_empty() {
                    t.datasets[d].levels = col.levels;
                }
            }
            for (s, cells) in col.subs.into_iter().enumerate() {
                for (r, c) in cells.into_iter().enumerate() {
                    if let Some(cell) = t.cell_mut(GridCol::Y(d, s), r) {
                        *cell = c;
                    }
                }
            }
        }
        Self::apply_subcolumn_titles(&mut t, self.subcolumn_titles);
        t
    }
}

/// Semantic XML element currently receiving character data, even inside inline formatting tags.
#[derive(Clone, Copy)]
enum TextTarget {
    None,
    Cell,
    TableTitle,
    InfoTitle,
    ColumnTitle,
    ConstantName,
    ConstantValue,
    Notes,
}

/// Parser state of the XML import.
#[derive(Default)]
struct State {
    project: Project,
    stack: Vec<String>,
    table: Option<TableBuilder>,
    info: Option<(String, InfoSheet)>,
    constant: InfoConstant,
    cell_excluded: bool,
    cell_text: String,
    current_sub: Vec<Cell>,
    col_title: String,
    col_var_type: VariableType,
    col_levels: Vec<String>,
    col_subs: Vec<Vec<Cell>>,
    sub_titles_own_set: bool,
    saw_prism_root: bool,
    found_root: bool,
}

impl State {
    /// Finds the enclosing semantic text target, skipping inline formatting tags (`Font`,
    /// `TextAlign`, `SUB`, `SUP`…).
    fn text_target(&self) -> TextTarget {
        for idx in (0..self.stack.len()).rev() {
            let parent = idx.checked_sub(1).map_or("", |p| self.stack[p].as_str());
            match self.stack[idx].as_str() {
                "d" => return TextTarget::Cell,
                "Title" => {
                    return match parent {
                        "Table" | "HugeTable" => TextTarget::TableTitle,
                        "Info" => TextTarget::InfoTitle,
                        "YColumn" | "XColumn" | "XAdvancedColumn" => TextTarget::ColumnTitle,
                        _ => TextTarget::None,
                    };
                }
                "Name" if parent == "Constant" => return TextTarget::ConstantName,
                "Value" if parent == "Constant" => return TextTarget::ConstantValue,
                "Notes" => return TextTarget::Notes,
                "Subcolumn" | "SubColumnTitles" | "CategoryDictionary" | "YColumn" | "XColumn"
                | "XAdvancedColumn" | "RowTitlesColumn" | "Constant" | "Info" | "Table"
                | "HugeTable" | "FloatingNote" => {
                    return TextTarget::None;
                }
                _ => {}
            }
        }
        TextTarget::None
    }

    /// Handles an XML start tag.
    fn open(&mut self, name: &str, attrs: &[(String, String)]) {
        let attr = |k: &str| {
            attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap_or_default()
        };
        if self.stack.is_empty() && name.ends_with("File") {
            self.found_root = true;
        }
        if name.eq_ignore_ascii_case("GraphPadPrismFile") {
            self.found_root = true;
            self.saw_prism_root = true;
        }
        match name {
            "Table" | "HugeTable" => {
                self.table = Some(TableBuilder {
                    kind: Some(table_kind(&attr("TableType"), &attr("ExtTableType"))),
                    y_format: y_format(&attr("YFormat")),
                    x_format: x_format(&attr("XFormat")),
                    replicates: attr("Replicates").parse().unwrap_or(1),
                    ..Default::default()
                });
            }
            "Info" => {
                self.info = Some((
                    String::new(),
                    InfoSheet { constants: Vec::new(), ..Default::default() },
                ));
            }
            "Constant" => self.constant = InfoConstant::default(),
            "YColumn" => {
                self.col_title.clear();
                self.col_var_type = parse_mv_type(&attr("MVType"));
                self.col_levels.clear();
                self.col_subs.clear();
            }
            "XColumn" | "XAdvancedColumn" | "RowTitlesColumn" => {
                self.col_title.clear();
                self.col_subs.clear();
            }
            "SubColumnTitles" => {
                self.sub_titles_own_set = attr("OwnSet") == "1";
                self.col_subs.clear();
            }
            "Subcolumn" => self.current_sub.clear(),
            "d" => {
                self.cell_excluded = attr("Excluded") == "1";
                self.cell_text.clear();
            }
            tag if tag.eq_ignore_ascii_case("br") => {
                if matches!(self.text_target(), TextTarget::Notes)
                    && let Some(i) = self.info.as_mut()
                {
                    i.1.notes.push('\n');
                }
            }
            _ => {}
        }
        self.stack.push(name.to_string());
    }

    /// Handles character data inside the current XML element.
    fn text(&mut self, s: &str) {
        match self.text_target() {
            TextTarget::Cell => self.cell_text.push_str(s),
            TextTarget::TableTitle => {
                if let Some(tb) = self.table.as_mut() {
                    tb.name.push_str(s);
                }
            }
            TextTarget::InfoTitle => {
                if let Some(i) = self.info.as_mut() {
                    i.0.push_str(s);
                }
            }
            TextTarget::ColumnTitle => self.col_title.push_str(s),
            TextTarget::ConstantName => self.constant.name.push_str(s),
            TextTarget::ConstantValue => self.constant.value.push_str(s),
            TextTarget::Notes => {
                if let Some(i) = self.info.as_mut() {
                    i.1.notes.push_str(s);
                }
            }
            TextTarget::None => {}
        }
    }

    /// Finalizes a `<d>` cell, keeping raw text inside labels, subcolumn titles, advanced X
    /// columns, category dictionaries, and categorical/label variables.
    fn close_cell(&mut self) {
        if self.stack.last().map(String::as_str) == Some("CategoryDictionary") {
            let level = self.cell_text.trim().to_string();
            if !level.is_empty() {
                self.col_levels.push(level);
            }
            self.cell_text.clear();
            return;
        }
        let is_mv =
            self.table.as_ref().is_some_and(|t| t.kind == Some(TableKind::MultipleVariables));
        let keep_raw = self.stack.iter().any(|n| {
            matches!(n.as_str(), "RowTitlesColumn" | "SubColumnTitles" | "XAdvancedColumn")
        }) || (is_mv
            && matches!(self.col_var_type, VariableType::Categorical | VariableType::Label)
            && self.stack.iter().any(|n| n == "YColumn"));
        let cell = if keep_raw {
            let text = self.cell_text.trim();
            if text.is_empty() {
                Cell::default()
            } else {
                let mut c = Cell::text(text);
                if self.cell_excluded
                    && !self
                        .stack
                        .iter()
                        .any(|n| matches!(n.as_str(), "RowTitlesColumn" | "SubColumnTitles"))
                {
                    c.excluded = true;
                }
                c
            }
        } else {
            let mut c = Cell::parse(&self.cell_text);
            if self.cell_excluded && !c.is_empty() {
                c.excluded = true;
            }
            c
        };
        self.current_sub.push(cell);
        self.cell_text.clear();
    }

    /// Trims the title accumulated for the enclosing table, info sheet, or column.
    fn close_title(&mut self) {
        match self.stack.last().map(String::as_str) {
            Some("Table" | "HugeTable") => {
                if let Some(tb) = self.table.as_mut() {
                    tb.name = tb.name.trim().to_string();
                }
            }
            Some("Info") => {
                if let Some(i) = self.info.as_mut() {
                    i.0 = i.0.trim().to_string();
                }
            }
            Some("YColumn" | "XColumn" | "XAdvancedColumn") => {
                self.col_title = self.col_title.trim().to_string();
            }
            _ => {}
        }
    }

    /// Stores `<XColumn>` and `<XAdvancedColumn>` separately so `<XColumn>` is authoritative for
    /// numeric X while `<XAdvancedColumn>` provides dates/elapsed times when `XFormat` requests it.
    fn close_x_column(&mut self, name: &str) {
        let mut subs = std::mem::take(&mut self.col_subs);
        let title = std::mem::take(&mut self.col_title);
        if let Some(tb) = self.table.as_mut() {
            if name == "XColumn" {
                tb.has_x_column = true;
                tb.x = if subs.is_empty() { Vec::new() } else { subs.remove(0) };
                tb.x_error = subs.into_iter().next().unwrap_or_default();
                if !title.is_empty() {
                    tb.x_title = title;
                }
            } else {
                tb.x_adv = subs;
                if !title.is_empty() {
                    tb.x_adv_title = title;
                }
            }
        }
    }

    /// Handles an XML end tag, finalizing the corresponding cell, column or sheet.
    fn close(&mut self, name: &str) -> IoResult<()> {
        self.stack.pop();
        match name {
            "d" => self.close_cell(),
            "Title" => self.close_title(),
            "Name" if self.stack.last().map(String::as_str) == Some("Constant") => {
                self.constant.name = self.constant.name.trim().to_string();
            }
            "Value" if self.stack.last().map(String::as_str) == Some("Constant") => {
                self.constant.value = self.constant.value.trim().to_string();
            }
            "Notes" => {
                if let Some(i) = self.info.as_mut() {
                    i.1.notes = i.1.notes.replace("\r\n", "\n").trim().to_string();
                }
            }
            "Subcolumn" => self.col_subs.push(std::mem::take(&mut self.current_sub)),
            "YColumn" => {
                let col = ParsedYColumn {
                    title: std::mem::take(&mut self.col_title),
                    var_type: std::mem::take(&mut self.col_var_type),
                    levels: std::mem::take(&mut self.col_levels),
                    subs: std::mem::take(&mut self.col_subs),
                };
                if let Some(tb) = self.table.as_mut() {
                    tb.columns.push(col);
                }
            }
            "SubColumnTitles" => {
                let subs = std::mem::take(&mut self.col_subs)
                    .into_iter()
                    .map(|col| col.into_iter().map(|c| c.display()).collect())
                    .collect();
                if let Some(tb) = self.table.as_mut() {
                    tb.subcolumn_titles = Some((self.sub_titles_own_set, subs));
                }
            }
            "XColumn" | "XAdvancedColumn" => self.close_x_column(name),
            "RowTitlesColumn" => {
                let subs = std::mem::take(&mut self.col_subs);
                if let Some(tb) = self.table.as_mut() {
                    tb.row_titles = subs
                        .first()
                        .map(|s| s.iter().map(Cell::display).collect())
                        .unwrap_or_default();
                }
            }
            "Constant" => {
                let c = std::mem::take(&mut self.constant);
                if let Some(i) = self.info.as_mut()
                    && (!c.name.is_empty() || !c.value.is_empty())
                {
                    i.1.constants.push(c);
                }
            }
            "Info" => {
                if let Some((title, sheet)) = self.info.take() {
                    let n = if title.is_empty() { "Project notes".to_string() } else { title };
                    self.project
                        .add_sheet(&n, SheetContent::Info(sheet))
                        .map_err(|e| IoError::Format(e.to_string()))?;
                }
            }
            "Table" | "HugeTable" => {
                if let Some(tb) = self.table.take() {
                    let n = if tb.name.is_empty() {
                        format!("Table {}", self.project.sheets_of(SheetKind::Data).len() + 1)
                    } else {
                        tb.name.clone()
                    };
                    self.project
                        .add_sheet(&n, SheetContent::Data(tb.build()))
                        .map_err(|e| IoError::Format(e.to_string()))?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// Extracts the tag name and decoded attributes of an XML start tag.
fn element(e: &BytesStart<'_>) -> (String, Vec<(String, String)>) {
    let name = e.name().as_ref().to_string();
    let attrs = e
        .attributes()
        .flatten()
        .map(|a| {
            (
                a.key.as_ref().to_string(),
                a.normalized_value(XmlVersion::Implicit1_0)
                    .map(Cow::into_owned)
                    .unwrap_or_default(),
            )
        })
        .collect();
    (name, attrs)
}

/// Imports an XML exchange file into a new project.
///
/// # Errors
///
/// [`IoError::Format`] if the XML is malformed, does not look like a recognised exchange
/// file, contains no data table, or a sheet cannot be added to the project.
pub fn import_xml(text: &str) -> IoResult<Project> {
    Ok(import_xml_inner(text)?.0)
}

/// Imports an XML or `.pzfx` exchange file and attaches a Prism import report when applicable.
pub(crate) fn import_xml_with_report(text: &str, prism_extension: bool) -> IoResult<OpenedProject> {
    let (project, saw_prism_root) = import_xml_inner(text)?;
    let is_prism = prism_extension || saw_prism_root;
    let import_notice = is_prism.then(|| {
        let report = ImportReport {
            imported_tables: project.sheets_of(SheetKind::Data).len(),
            imported_info: project.sheets_of(SheetKind::Info).len(),
            imported_graphs: 0,
            skipped_graphs: 0,
            failed_tables: 0,
            limit_skipped_tables: 0,
            failed_info: 0,
            details: &[],
        };
        import_summary(&report)
    });
    Ok(OpenedProject { project, import_notice })
}

fn import_xml_inner(text: &str) -> IoResult<(Project, bool)> {
    let mut reader = Reader::from_str(text);
    let mut st = State { project: Project::new(), ..Default::default() };
    let mut pending = String::new();
    let flush = |pending: &mut String, st: &mut State| {
        if !pending.is_empty() {
            st.text(pending);
            pending.clear();
        }
    };
    loop {
        match reader.read_event().map_err(|e| IoError::Format(format!("XML: {e}")))? {
            Event::Start(e) => {
                flush(&mut pending, &mut st);
                let (name, attrs) = element(&e);
                st.open(&name, &attrs);
            }
            Event::Empty(e) => {
                flush(&mut pending, &mut st);
                let (name, attrs) = element(&e);
                st.open(&name, &attrs);
                st.close(&name)?;
            }
            Event::Text(t) => pending.push_str(&t.xml10_content()),
            Event::CData(c) => pending.push_str(&c.xml10_content()),
            Event::GeneralRef(r) => {
                if let Ok(Some(ch)) = r.resolve_char_ref() {
                    pending.push(ch);
                } else if let Some(s) = resolve_xml_entity(r.as_ref()) {
                    pending.push_str(s);
                }
            }
            Event::End(e) => {
                flush(&mut pending, &mut st);
                let name = e.name().as_ref().to_string();
                st.close(&name)?;
            }
            Event::Eof => {
                flush(&mut pending, &mut st);
                break;
            }
            _ => {}
        }
    }
    if !st.found_root && st.project.sheets.is_empty() {
        return Err(IoError::Format("not a recognised XML data file".into()));
    }
    if st.project.sheets_of(SheetKind::Data).is_empty() {
        return Err(IoError::Format("the file contains no data table".into()));
    }
    Ok((st.project, st.saw_prism_root))
}

/// Escapes XML special characters for text and double-quoted attribute values.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Appends one `<Subcolumn>` element holding up to `n` cells.
fn write_cells(out: &mut String, cells: &[Cell], n: usize) {
    out.push_str("<Subcolumn>");
    for c in cells.iter().take(n) {
        let v = c.display();
        if c.excluded {
            let _ = write!(out, "<d Excluded=\"1\">{}</d>", esc(&v));
        } else if v.is_empty() {
            out.push_str("<d/>");
        } else {
            let _ = write!(out, "<d>{}</d>", esc(&v));
        }
    }
    out.push_str("</Subcolumn>\n");
}

/// Writes one data table as an XML `Table` element.
pub fn table_xml(name: &str, t: &DataTable, id: usize) -> String {
    let n = t.used_rows();
    let (tt, ext) = table_type_name(t.kind);
    let mut s = format!(
        "<Table ID=\"Table{id}\" XFormat=\"{}\" YFormat=\"{}\" Replicates=\"{}\" TableType=\"{tt}\"{} EVFormat=\"AsteriskAfterNumber\">\n<Title>{}</Title>\n",
        if t.x_format == XFormat::NumbersWithError {
            "error"
        } else if t.kind.has_x() {
            "numbers"
        } else {
            "none"
        },
        y_format_name(t.y_format),
        t.subcolumns(),
        ext.map_or(String::new(), |e| format!(" ExtTableType=\"{e}\"")),
        esc(name)
    );
    if t.row_titles.iter().any(|r| !r.is_empty()) {
        s.push_str("<RowTitlesColumn>");
        let cells: Vec<Cell> = t
            .row_titles
            .iter()
            .map(|r| if r.is_empty() { Cell::default() } else { Cell::text(r.clone()) })
            .collect();
        write_cells(&mut s, &cells, n);
        s.push_str("</RowTitlesColumn>\n");
    }
    if t.kind.has_x() {
        let _ = write!(
            s,
            "<XColumn Subcolumns=\"{}\"><Title>{}</Title>",
            if t.x_error.is_empty() { 1 } else { 2 },
            esc(&t.x_title)
        );
        write_cells(&mut s, &t.x, n);
        if !t.x_error.is_empty() {
            write_cells(&mut s, &t.x_error, n);
        }
        s.push_str("</XColumn>\n");
    }
    for ds in &t.datasets {
        let _ = write!(
            s,
            "<YColumn Subcolumns=\"{}\"><Title>{}</Title>",
            ds.subcolumns.len(),
            esc(&ds.title)
        );
        for sc in &ds.subcolumns {
            write_cells(&mut s, sc, n);
        }
        s.push_str("</YColumn>\n");
    }
    s.push_str("</Table>\n");
    s
}

/// Exports the data tables and info sheets of a project (or only the given tables).
pub fn export_xml(project: &Project, tables: Option<&[variance_core::SheetId]>) -> String {
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(s, "<VarianceFile Version=\"{}\">", variance_core::APP_VERSION);
    let _ = writeln!(
        s,
        "<Created><OriginalVersion CreatedByProgram=\"{}\" CreatedByVersion=\"{}\"/></Created>",
        variance_core::APP_NAME,
        variance_core::APP_VERSION
    );
    let infos = project.sheets_of(SheetKind::Info);
    if !infos.is_empty() {
        s.push_str("<InfoSequence>");
        for i in 0..infos.len() {
            let _ = write!(s, "<Ref ID=\"Info{i}\"/>");
        }
        s.push_str("</InfoSequence>\n");
        for (i, id) in infos.iter().enumerate() {
            let Some(sheet) = project.sheet(*id) else { continue };
            let Some(info) = sheet.as_info() else { continue };
            let _ = write!(
                s,
                "<Info ID=\"Info{i}\"><Title>{}</Title><Notes>{}</Notes>",
                esc(&sheet.name),
                esc(&info.notes)
            );
            for c in &info.constants {
                let _ = write!(
                    s,
                    "<Constant><Name>{}</Name><Value>{}</Value></Constant>",
                    esc(&c.name),
                    esc(&c.value)
                );
            }
            s.push_str("</Info>\n");
        }
    }
    let ids: Vec<variance_core::SheetId> =
        tables.map_or_else(|| project.sheets_of(SheetKind::Data), <[_]>::to_vec);
    s.push_str("<TableSequence>");
    for i in 0..ids.len() {
        let _ = write!(s, "<Ref ID=\"Table{i}\"/>");
    }
    s.push_str("</TableSequence>\n");
    for (i, id) in ids.iter().enumerate() {
        if let Some(sheet) = project.sheet(*id)
            && let Some(t) = sheet.as_table()
        {
            s.push_str(&table_xml(&sheet.name, t, i));
        }
    }
    s.push_str("</VarianceFile>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_exchange_document() {
        let xml = r#"<?xml version="1.0"?>
<ExchangeFile FormatVersion="5.00">
<InfoSequence><Ref ID="Info0"/></InfoSequence>
<Info ID="Info0"><Title>Lab notes</Title><Notes><Font Size="10">Hello</Font></Notes>
<Constant><Name>Recorded on</Name><Value>2024-01-01</Value></Constant></Info>
<TableSequence><Ref ID="Table0"/></TableSequence>
<Table ID="Table0" XFormat="numbers" YFormat="replicates" Replicates="2" TableType="XY">
<Title>Binding</Title>
<RowTitlesColumn><Subcolumn><d>a</d><d/><d>c</d></Subcolumn></RowTitlesColumn>
<XColumn Subcolumns="1"><Title>Conc</Title><Subcolumn><d>1</d><d>2</d><d>3</d></Subcolumn></XColumn>
<YColumn Subcolumns="2"><Title>Total</Title>
<Subcolumn><d>10</d><d Excluded="1">20</d><d>30</d></Subcolumn>
<Subcolumn><d>11</d><d>21</d><d/></Subcolumn></YColumn>
</Table>
</ExchangeFile>"#;
        let p = import_xml(xml).unwrap();
        let data = p.sheets_of(SheetKind::Data);
        assert_eq!(data.len(), 1);
        let s = p.sheet(data[0]).unwrap();
        assert_eq!(s.name, "Binding");
        let t = s.as_table().unwrap();
        assert_eq!(t.x_title, "Conc");
        assert_eq!(t.datasets[0].title, "Total");
        assert_eq!(t.value(0, 0, 1), None);
        assert_eq!(t.value(0, 1, 1), Some(21.0));
        assert_eq!(t.row_titles[2], "c");
        let info = p.sheet(p.sheets_of(SheetKind::Info)[0]).unwrap().as_info().unwrap().clone();
        assert_eq!(info.constant("Recorded on"), Some("2024-01-01"));
        assert!(info.notes.contains("Hello"));
        let out = export_xml(&p, None);
        let back = import_xml(&out).unwrap();
        let t2 =
            back.sheet(back.sheets_of(SheetKind::Data)[0]).unwrap().as_table().unwrap().clone();
        assert_eq!(t2.value(0, 0, 2), Some(30.0));
        assert!(t2.datasets[0].subcolumns[0][1].excluded);
    }

    #[test]
    fn import_xml_decodes_entities() {
        let xml = r#"<?xml version="1.0"?>
<ExchangeFile FormatVersion="5.00">
<InfoSequence><Ref ID="Info0"/></InfoSequence>
<Info ID="Info0"><Title>A &amp; B</Title><Notes><Font>p &lt; 0.05 &amp; &#945; = 5%</Font></Notes></Info>
<TableSequence><Ref ID="Table0"/></TableSequence>
<Table ID="Table0" XFormat="none" YFormat="replicates" Replicates="1" TableType="OneWay">
<Title>Dose &amp; Response</Title>
<YColumn Subcolumns="1"><Title>&quot;Ctrl&quot;</Title><Subcolumn><d>1</d><d>2</d></Subcolumn></YColumn>
</Table>
</ExchangeFile>"#;
        let p = import_xml(xml).unwrap();
        let data = p.sheet(p.sheets_of(SheetKind::Data)[0]).unwrap();
        assert_eq!(data.name, "Dose & Response");
        assert_eq!(data.as_table().unwrap().datasets[0].title, "\"Ctrl\"");
        let info = p.sheet(p.sheets_of(SheetKind::Info)[0]).unwrap();
        assert_eq!(info.name, "A & B");
        assert_eq!(info.as_info().unwrap().notes, "p < 0.05 & α = 5%");
    }

    #[test]
    fn pzfx_preserves_formatted_cells_dates_and_reports_prism_notice() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<GraphPadPrismFile PrismXMLVersion="5.00">
<Info ID="Info0">
  <Title><Font>Study notes</Font></Title>
  <Notes><Font>Hello </Font><Font Bold="1">world</Font><br/><Font>Line 2</Font></Notes>
  <Constant><Name><Font>Lot</Font></Name><Value>A-12</Value></Constant>
  <Constant><Name></Name><Value></Value></Constant>
</Info>
<Table ID="Table0" XFormat="date" YFormat="replicates" Replicates="2" TableType="XY" EVFormat="AsteriskAfterNumber">
  <Title>CO<SUB>2</SUB> response</Title>
  <RowTitlesColumn><Subcolumn><d>001</d><d>Sample*</d></Subcolumn></RowTitlesColumn>
  <XColumn Subcolumns="1"><Title><TextAlign>Days</TextAlign></Title><Subcolumn><d>0</d><d>24</d></Subcolumn></XColumn>
  <XAdvancedColumn Subcolumns="1"><Title>Date</Title><Subcolumn><d>13-Jul-2013</d><d>6-Aug-2013</d></Subcolumn></XAdvancedColumn>
  <YColumn Subcolumns="2"><Title><Font>Treated</Font></Title>
    <Subcolumn><d><TextAlign>12,5</TextAlign></d><d Excluded="1">14,25</d></Subcolumn>
    <Subcolumn><d>13,0*</d><d>15,5</d></Subcolumn>
  </YColumn>
</Table>
</GraphPadPrismFile>"#;

        let opened = import_xml_with_report(xml, true).unwrap();
        let notice = opened.import_notice.unwrap();
        assert!(notice.contains("Imported 1 Prism data table and 1 info sheet"), "{notice}");
        assert!(notice.contains("remain in the source file"), "{notice}");

        let p = opened.project;
        let xy_sheet = p.sheet(p.sheets_of(SheetKind::Data)[0]).unwrap();
        assert_eq!(xy_sheet.name, "CO2 response");
        let xy = xy_sheet.as_table().unwrap();
        assert_eq!(xy.kind, TableKind::XY);
        assert_eq!(xy.x_format, XFormat::Dates);
        assert_eq!(xy.x_title, "Days");
        assert_eq!(xy.x_value(0), Some(0.0));
        assert_eq!(xy.x_value(1), Some(24.0));
        assert_eq!(xy.row_titles, ["001", "Sample*"]);
        assert_eq!(xy.datasets[0].title, "Treated");
        assert_eq!(xy.value(0, 0, 0), Some(12.5));
        assert_eq!(xy.value(0, 0, 1), None);
        assert_eq!(xy.cell(GridCol::Y(0, 0), 1).raw_num(), Some(14.25));
        assert_eq!(xy.value(0, 1, 0), None);
        assert_eq!(xy.cell(GridCol::Y(0, 1), 0).raw_num(), Some(13.0));
        assert_eq!(xy.value(0, 1, 1), Some(15.5));

        let info_sheet = p.sheet(p.sheets_of(SheetKind::Info)[0]).unwrap();
        assert_eq!(info_sheet.name, "Study notes");
        let info = info_sheet.as_info().unwrap();
        assert_eq!(info.notes, "Hello world\nLine 2");
        assert_eq!(info.constants.len(), 1);
        assert_eq!(info.constant("Lot"), Some("A-12"));

        // Stylesheet-wrapped Prism XML (`.xml` saved with an embedded XSL header) also reports.
        let wrapped = format!("<xsl:stylesheet version=\"1.0\">{xml}</xsl:stylesheet>");
        let wrapped_opened = import_xml_with_report(&wrapped, false).unwrap();
        assert!(wrapped_opened.import_notice.is_some());

        // Variance's own XML export does not trigger a Prism import notice.
        let variance_xml = export_xml(&p, None);
        let native = import_xml_with_report(&variance_xml, false).unwrap();
        assert!(native.import_notice.is_none());
    }

    #[test]
    fn pzfx_preserves_nested_subcolumn_titles_elapsed_time_and_mv_categories() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<GraphPadPrismFile PrismXMLVersion="5.00">
<Table ID="Table1" XFormat="none" YFormat="replicates" Replicates="3" TableType="TwoWay" ExtTableType="Nested">
  <Title>Nested assay</Title>
  <SubColumnTitles OwnSet="1">
    <Subcolumn><d><TextAlign align="Center">Herd 1</TextAlign></d><d>Herd 4</d></Subcolumn>
    <Subcolumn><d>Herd 2</d><d>Herd 5</d></Subcolumn>
    <Subcolumn><d>Herd 3</d><d>Herd 6</d></Subcolumn>
  </SubColumnTitles>
  <YColumn Subcolumns="3"><Title>Group A</Title>
    <Subcolumn><d>1</d></Subcolumn>
    <Subcolumn><d>2</d></Subcolumn>
    <Subcolumn><d>3</d></Subcolumn>
  </YColumn>
  <YColumn Subcolumns="3"><Title>Group B</Title>
    <Subcolumn><d>4</d></Subcolumn>
    <Subcolumn><d>5</d></Subcolumn>
    <Subcolumn><d>6</d></Subcolumn>
  </YColumn>
</Table>
<Table ID="Table2" XFormat="time" YFormat="replicates" Replicates="1" TableType="XY">
  <Title>Elapsed</Title>
  <XColumn Subcolumns="1"><Title>Minutes</Title><Subcolumn><d>30</d><d>72</d></Subcolumn></XColumn>
  <XAdvancedColumn Subcolumns="1"><Title/><Subcolumn><d>0:30:00.000</d><d>1:12:00.000</d></Subcolumn></XAdvancedColumn>
  <YColumn Subcolumns="1"><Title>pO2</Title><Subcolumn><d>98</d><d>95</d></Subcolumn></YColumn>
</Table>
<Table ID="Table3" XFormat="none" YFormat="replicates" Replicates="1" TableType="OneWay" ExtTableType="MultipleVariables">
  <Title>MV Study</Title>
  <YColumn Subcolumns="1" MVType="Manual|Categorical">
    <Title>Treatment</Title>
    <CategoryDictionary><d id="1">0</d><d id="0">1</d></CategoryDictionary>
    <Subcolumn><d>1</d><d>0</d></Subcolumn>
  </YColumn>
  <YColumn Subcolumns="1" MVType="Manual|Continues">
    <Title>Age</Title>
    <Subcolumn><d>45</d><d>52</d></Subcolumn>
  </YColumn>
  <YColumn Subcolumns="1" MVType="Manual|Label">
    <Title>Patient</Title>
    <Subcolumn><d>001</d><d>002</d></Subcolumn>
  </YColumn>
</Table>
</GraphPadPrismFile>"#;

        let p = import_xml(xml).unwrap();
        let data = p.sheets_of(SheetKind::Data);
        assert_eq!(data.len(), 3);

        let nested = p.sheet(data[0]).unwrap().as_table().unwrap();
        assert_eq!(nested.kind, TableKind::Nested);
        assert_eq!(nested.replicates, 3);
        assert_eq!(nested.value(0, 2, 0), Some(3.0));
        assert_eq!(nested.datasets[0].subcolumn_titles, ["Herd 1", "Herd 2", "Herd 3"]);
        assert_eq!(nested.datasets[1].subcolumn_titles, ["Herd 4", "Herd 5", "Herd 6"]);

        let elapsed = p.sheet(data[1]).unwrap().as_table().unwrap();
        assert_eq!(elapsed.x_format, XFormat::ElapsedTime);
        assert!((elapsed.x_value(0).unwrap() - 0.5).abs() < 1e-9);
        assert!((elapsed.x_value(1).unwrap() - 1.2).abs() < 1e-9);

        let mv = p.sheet(data[2]).unwrap().as_table().unwrap();
        assert_eq!(mv.kind, TableKind::MultipleVariables);
        assert_eq!(mv.datasets[0].var_type, VariableType::Categorical);
        assert_eq!(mv.datasets[0].levels, ["0", "1"]);
        assert_eq!(mv.cell(GridCol::Y(0, 0), 0).display(), "1");
        assert_eq!(mv.datasets[1].var_type, VariableType::Continuous);
        assert_eq!(mv.value(1, 0, 0), Some(45.0));
        assert_eq!(mv.datasets[2].var_type, VariableType::Label);
        assert_eq!(mv.cell(GridCol::Y(2, 0), 0).display(), "001");
    }
}
