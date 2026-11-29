//! XML exchange format: data tables, info constants and notes.
//!
//! The element structure (`Table`, `XColumn`, `YColumn`, `Subcolumn`, `d`, `Info`,
//! `Constant`…) is the one of the `.pzfx` exchange files, which can therefore be imported
//! (interoperability only: Variance writes `.xml` files, whose root element is
//! `VarianceFile`).

use crate::{IoError, IoResult};
use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::borrow::Cow;
use std::fmt::Write;
use variance_core::info::InfoConstant;
use variance_core::table::{Cell, CellValue, DataTable, GridCol, TableKind, XFormat, YFormat};
use variance_core::{InfoSheet, Project, SheetContent, SheetKind};

/// Maps XML `TableType` / `ExtTableType` attributes to a [`TableKind`].
fn table_kind(table_type: &str, ext: &str) -> TableKind {
    if ext.eq_ignore_ascii_case("MultipleVariables") {
        return TableKind::MultipleVariables;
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
    x_title: String,
    columns: Vec<(String, Vec<Vec<Cell>>)>,
}

impl TableBuilder {
    /// Builds the finished [`DataTable`] from the parsed XML columns.
    fn build(self) -> DataTable {
        let kind = self.kind.unwrap_or(TableKind::Column);
        let n = self
            .row_titles
            .len()
            .max(self.x.len())
            .max(self.columns.iter().flat_map(|c| c.1.iter().map(Vec::len)).max().unwrap_or(0))
            .max(1);
        let reps =
            self.columns.iter().map(|c| c.1.len()).max().unwrap_or(1).max(self.replicates).max(1);
        let mut t = DataTable::new(
            kind,
            self.y_format,
            if self.y_format == YFormat::Replicates { reps } else { 1 },
            0,
            n,
        );
        if self.x_format == XFormat::NumbersWithError {
            t.set_x_format(XFormat::NumbersWithError);
        }
        if !self.x_title.is_empty() {
            t.x_title = self.x_title;
        }
        for (i, r) in self.row_titles.into_iter().enumerate() {
            t.row_titles[i] = r;
        }
        if kind.has_x() {
            for (i, c) in self.x.into_iter().enumerate() {
                t.x[i] = c;
            }
            for (i, c) in self.x_error.into_iter().enumerate() {
                if let Some(cell) = t.cell_mut(GridCol::XError, i) {
                    *cell = c;
                }
            }
        }
        for (title, subs) in self.columns {
            let d = t.datasets.len();
            t.push_dataset(&title);
            for (s, cells) in subs.into_iter().enumerate() {
                for (r, c) in cells.into_iter().enumerate() {
                    if let Some(cell) = t.cell_mut(GridCol::Y(d, s), r) {
                        *cell = c;
                    }
                }
            }
        }
        t
    }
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
    col_subs: Vec<Vec<Cell>>,
    found_root: bool,
}

impl State {
    /// Returns the element name `n` levels above the top of the tag stack (empty if none).
    fn parent(&self, n: usize) -> &str {
        self.stack.len().checked_sub(n + 1).map_or("", |i| self.stack[i].as_str())
    }

    /// Handles an XML start tag.
    fn open(&mut self, name: &str, attrs: &[(String, String)]) {
        let attr = |k: &str| {
            attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap_or_default()
        };
        if self.stack.is_empty() {
            self.found_root = name.ends_with("File");
        }
        match name {
            "Table" => {
                self.table = Some(TableBuilder {
                    kind: Some(table_kind(&attr("TableType"), &attr("ExtTableType"))),
                    y_format: y_format(&attr("YFormat")),
                    x_format: if attr("XFormat") == "error" {
                        XFormat::NumbersWithError
                    } else {
                        XFormat::Numbers
                    },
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
            "YColumn" | "XColumn" | "XAdvancedColumn" | "RowTitlesColumn" => {
                self.col_title.clear();
                self.col_subs.clear();
            }
            "Subcolumn" => self.current_sub.clear(),
            "d" => {
                self.cell_excluded = attr("Excluded") == "1";
                self.cell_text.clear();
            }
            _ => {}
        }
        self.stack.push(name.to_string());
    }

    /// Handles character data inside the current XML element.
    fn text(&mut self, s: &str) {
        let cur = self.stack.last().cloned().unwrap_or_default();
        match cur.as_str() {
            "d" => self.cell_text.push_str(s),
            "Title" => match self.parent(1) {
                "Table" => {
                    if let Some(tb) = self.table.as_mut() {
                        tb.name.push_str(s);
                    }
                }
                "Info" => {
                    if let Some(i) = self.info.as_mut() {
                        i.0.push_str(s);
                    }
                }
                "YColumn" | "XColumn" | "XAdvancedColumn" => self.col_title.push_str(s),
                _ => {}
            },
            "Name" if self.parent(1) == "Constant" => self.constant.name.push_str(s),
            "Value" if self.parent(1) == "Constant" => self.constant.value.push_str(s),
            _ => {
                if self.stack.iter().any(|n| n == "Notes")
                    && let Some(i) = self.info.as_mut()
                {
                    if !i.1.notes.is_empty() {
                        i.1.notes.push('\n');
                    }
                    i.1.notes.push_str(s);
                }
            }
        }
    }

    /// Handles an XML end tag, finalizing the corresponding cell, column or sheet.
    fn close(&mut self, name: &str) -> IoResult<()> {
        self.stack.pop();
        match name {
            "d" => {
                let mut c = Cell::parse(&self.cell_text);
                if self.cell_excluded && !c.is_empty() {
                    c.excluded = true;
                }
                self.current_sub.push(c);
                self.cell_text.clear();
            }
            "Subcolumn" => {
                let sub = std::mem::take(&mut self.current_sub);
                self.col_subs.push(sub);
            }
            "YColumn" => {
                let col = (std::mem::take(&mut self.col_title), std::mem::take(&mut self.col_subs));
                if let Some(tb) = self.table.as_mut() {
                    tb.columns.push(col);
                }
            }
            "XColumn" | "XAdvancedColumn" => {
                let mut subs = std::mem::take(&mut self.col_subs);
                let title = std::mem::take(&mut self.col_title);
                if let Some(tb) = self.table.as_mut()
                    && (tb.x.is_empty() || name == "XColumn")
                {
                    if !subs.is_empty() {
                        tb.x = subs.remove(0);
                    }
                    if let Some(err) = subs.into_iter().next() {
                        tb.x_error = err;
                    }
                    if !title.is_empty() {
                        tb.x_title = title;
                    }
                }
            }
            "RowTitlesColumn" => {
                let subs = std::mem::take(&mut self.col_subs);
                if let Some(tb) = self.table.as_mut() {
                    tb.row_titles = subs
                        .first()
                        .map(|s| {
                            s.iter()
                                .map(|c| match &c.value {
                                    CellValue::Text(t) => t.clone(),
                                    CellValue::Number(v) => {
                                        variance_core::format::format_general(*v)
                                    }
                                    CellValue::Empty => String::new(),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                }
            }
            "Constant" => {
                let c = std::mem::take(&mut self.constant);
                if let Some(i) = self.info.as_mut() {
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
            "Table" => {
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
    let mut reader = Reader::from_str(text);
    let mut st = State { project: Project::new(), ..Default::default() };
    let mut pending = String::new();
    let flush = |pending: &mut String, st: &mut State| {
        let trimmed = pending.trim();
        if !trimmed.is_empty() {
            st.text(trimmed);
        }
        pending.clear();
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
    Ok(st.project)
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
}
