//! Export of data tables (and result tables) to delimited text and XML.

use variance_core::results::{ResultBook, RowStyle};
use variance_core::table::{CellValue, DataTable, GridCol};

/// How excluded values are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExcludedAs {
    /// As ordinary numbers.
    Number,
    /// Number followed by an asterisk.
    #[default]
    NumberAsterisk,
    /// Left blank.
    Blank,
}

/// Table export options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableExport {
    /// Field delimiter.
    pub delimiter: char,
    /// Use a decimal comma.
    pub decimal_comma: bool,
    /// Write column titles.
    pub titles: bool,
    /// Include the row-titles column.
    pub row_titles: bool,
    /// Excluded values.
    pub excluded: ExcludedAs,
    /// Use Windows CRLF (`\r\n`) line endings instead of LF (`\n`).
    pub crlf: bool,
}

impl TableExport {
    /// Comma-separated values.
    pub fn csv() -> Self {
        Self {
            delimiter: ',',
            decimal_comma: false,
            titles: true,
            row_titles: true,
            excluded: ExcludedAs::NumberAsterisk,
            crlf: false,
        }
    }

    /// Tab-separated text.
    pub fn tsv() -> Self {
        Self { delimiter: '\t', ..Self::csv() }
    }
}

/// Delimited-text export options for a results sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultsExport {
    /// Field delimiter.
    pub delimiter: char,
    /// Use a decimal comma for numeric values.
    pub decimal_comma: bool,
    /// Export only a single tab (`Some(index)`) or every tab (`None`).
    pub selected_tab: Option<usize>,
    /// Append analysis output tables after the result tabs.
    pub include_outputs: bool,
    /// Use Windows CRLF (`\r\n`) line endings instead of LF (`\n`).
    pub crlf: bool,
}

impl ResultsExport {
    /// Default options exporting every tab and output table with `delimiter`.
    #[must_use]
    pub fn all(delimiter: char, decimal_comma: bool) -> Self {
        Self { delimiter, decimal_comma, selected_tab: None, include_outputs: true, crlf: false }
    }
}

/// Quotes a field when it contains the delimiter, a double quote or a newline.
fn quote(s: &str, delim: char) -> String {
    if s.contains(delim) || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Writes a data table as delimited text.
pub fn table_to_text(t: &DataTable, opts: TableExport) -> String {
    let delim = if opts.decimal_comma && opts.delimiter == ',' { ';' } else { opts.delimiter };
    let nl = if opts.crlf { "\r\n" } else { "\n" };
    let cols: Vec<GridCol> = t
        .grid_columns()
        .into_iter()
        .filter(|c| opts.row_titles || *c != GridCol::RowTitle)
        .collect();
    let used = t.used_rows();
    let mut out = String::new();
    if opts.titles {
        let titles: Vec<String> = cols
            .iter()
            .map(|c| match c {
                GridCol::RowTitle => String::new(),
                GridCol::X if t.x_format == variance_core::table::XFormat::StartEndDates => {
                    "Start date".into()
                }
                GridCol::XError if t.x_format == variance_core::table::XFormat::StartEndDates => {
                    "End date".into()
                }
                GridCol::X => t.x_title.clone(),
                GridCol::XError => format!("{} error", t.x_title),
                GridCol::Y(d, s) => {
                    let ds = &t.datasets[*d];
                    if ds.subcolumns.len() > 1 {
                        let sub = ds
                            .subcolumn_titles
                            .get(*s)
                            .cloned()
                            .unwrap_or_else(|| format!("{}", s + 1));
                        format!("{}:{}", ds.title, sub)
                    } else {
                        ds.title.clone()
                    }
                }
            })
            .collect();
        out.push_str(
            &titles.iter().map(|s| quote(s, delim)).collect::<Vec<_>>().join(&delim.to_string()),
        );
        out.push_str(nl);
    }
    for r in 0..used {
        let fields: Vec<String> = cols
            .iter()
            .map(|&c| {
                let cell = t.cell(c, r);
                let mut s = match &cell.value {
                    CellValue::Empty => String::new(),
                    CellValue::Number(v) => {
                        let f = variance_core::format::format_general(*v);
                        if opts.decimal_comma { f.replace('.', ",") } else { f }
                    }
                    CellValue::Text(s) => s.clone(),
                };
                if cell.excluded {
                    match opts.excluded {
                        ExcludedAs::Blank => s.clear(),
                        ExcludedAs::NumberAsterisk => s.push('*'),
                        ExcludedAs::Number => {}
                    }
                }
                quote(&s, delim)
            })
            .collect();
        out.push_str(&fields.join(&delim.to_string()));
        out.push_str(nl);
    }
    out
}

/// One results tab as delimited text (header, then one line per row).
pub fn result_tab_to_text(book: &ResultBook, tab: usize, delimiter: char) -> String {
    let Some(tab) = book.tabs.get(tab) else { return String::new() };
    let d = delimiter.to_string();
    let mut lines = Vec::new();
    let mut header = vec![String::new()];
    header.extend(tab.columns.iter().cloned());
    lines.push(header.iter().map(|s| quote(s, delimiter)).collect::<Vec<_>>().join(&d));
    for row in &tab.rows {
        if row.style == RowStyle::Blank {
            lines.push(String::new());
            continue;
        }
        let mut f = vec![quote(&row.label, delimiter)];
        f.extend(
            row.cells
                .iter()
                .map(|c| quote(&c.display(book.digits.max(1), book.p_style), delimiter)),
        );
        lines.push(f.join(&d));
    }
    lines.join("\n")
}

/// Writes every tab of a result book as delimited text.
pub fn results_to_text(book: &ResultBook, delimiter: char) -> String {
    results_to_text_with(book, delimiter, false)
}

/// Results as delimited text; with `decimal_comma`, numbers are written with a decimal comma
/// (the delimiter is then a tab or a semicolon). The output tables follow the tabs.
pub fn results_to_text_with(book: &ResultBook, delimiter: char, decimal_comma: bool) -> String {
    results_to_text_opts(book, ResultsExport::all(delimiter, decimal_comma))
}

/// Results as delimited text with full tab, output-table, decimal, and line-ending options.
pub fn results_to_text_opts(book: &ResultBook, opts: ResultsExport) -> String {
    let delimiter = if opts.decimal_comma && opts.delimiter == ',' { ';' } else { opts.delimiter };
    let nl = if opts.crlf { "\r\n" } else { "\n" };
    let cell = |c: &variance_core::results::ResultValue| {
        let s = c.display(book.digits.max(1), book.p_style);
        if opts.decimal_comma && c.as_f64().is_some() { s.replace('.', ",") } else { s }
    };
    let mut out = String::new();
    let tabs: Vec<&variance_core::results::ResultTab> = match opts.selected_tab {
        Some(i) => book.tabs.get(i).into_iter().collect(),
        None => book.tabs.iter().collect(),
    };
    for tab in tabs {
        out.push_str(&quote(&tab.name, delimiter));
        out.push_str(nl);
        let mut header = vec![String::new()];
        header.extend(tab.columns.iter().cloned());
        out.push_str(
            &header
                .iter()
                .map(|s| quote(s, delimiter))
                .collect::<Vec<_>>()
                .join(&delimiter.to_string()),
        );
        out.push_str(nl);
        for row in &tab.rows {
            if row.style == RowStyle::Blank {
                out.push_str(nl);
                continue;
            }
            let mut f = vec![quote(&row.label, delimiter)];
            f.extend(row.cells.iter().map(|c| quote(&cell(c), delimiter)));
            out.push_str(&f.join(&delimiter.to_string()));
            out.push_str(nl);
        }
        out.push_str(nl);
    }
    if opts.include_outputs {
        for o in &book.outputs {
            out.push_str(&quote(&o.name, delimiter));
            out.push_str(nl);
            let te = TableExport {
                delimiter,
                decimal_comma: opts.decimal_comma,
                crlf: opts.crlf,
                ..TableExport::csv()
            };
            out.push_str(&table_to_text(&o.table, te));
            out.push_str(nl);
        }
    }
    out
}

/// Results as XML: one element per tab and row, the displayed values as text.
pub fn results_to_xml(title: &str, book: &ResultBook) -> String {
    let esc = |s: &str| {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    };
    let mut out =
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<results name=\"{}\">\n", esc(title));
    for tab in &book.tabs {
        out.push_str(&format!("  <tab name=\"{}\">\n", esc(&tab.name)));
        out.push_str("    <columns>");
        for c in &tab.columns {
            out.push_str(&format!("<column>{}</column>", esc(c)));
        }
        out.push_str("</columns>\n");
        for row in tab.rows.iter().filter(|r| r.style != RowStyle::Blank) {
            out.push_str(&format!("    <row label=\"{}\">", esc(row.label.trim())));
            for c in &row.cells {
                out.push_str(&format!(
                    "<cell>{}</cell>",
                    esc(&c.display(book.digits.max(1), book.p_style))
                ));
            }
            out.push_str("</row>\n");
        }
        out.push_str("  </tab>\n");
    }
    out.push_str("</results>\n");
    out
}

/// A data table as a simple HTML document (the values as in a tab-separated export).
pub fn table_to_html(title: &str, t: &DataTable, decimal_comma: bool) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let text = table_to_text(t, TableExport { decimal_comma, ..TableExport::tsv() });
    let mut out = format!(
        "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>{0}</title></head><body>\n<h1>{0}</h1>\n<table border=\"1\" cellspacing=\"0\" cellpadding=\"3\">\n",
        esc(title)
    );
    for (i, line) in text.lines().enumerate() {
        let tag = if i == 0 { "th" } else { "td" };
        out.push_str("<tr>");
        for cell in line.split('\t') {
            out.push_str(&format!("<{tag}>{}</{tag}>", esc(cell.trim_matches('"'))));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</table>\n</body></html>\n");
    out
}

/// Writes a result book as a simple HTML document.
pub fn results_to_html(title: &str, book: &ResultBook) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut out = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title><style>body{{font-family:Arial,sans-serif}}table{{border-collapse:collapse;margin-bottom:1.5em}}td,th{{border:1px solid #ccc;padding:3px 8px}}th{{background:#f0f0f0}}.h td{{font-weight:bold;background:#fafafa}}</style></head><body><h1>{}</h1>",
        esc(title),
        esc(title)
    );
    for tab in &book.tabs {
        out.push_str(&format!("<h2>{}</h2><table><tr><th></th>", esc(&tab.name)));
        for c in &tab.columns {
            out.push_str(&format!("<th>{}</th>", esc(c)));
        }
        out.push_str("</tr>");
        for row in &tab.rows {
            let class = if row.style == RowStyle::Header { " class=\"h\"" } else { "" };
            out.push_str(&format!("<tr{class}><td>{}</td>", esc(&row.label)));
            for c in &row.cells {
                out.push_str(&format!(
                    "<td>{}</td>",
                    esc(&c.display(book.digits.max(1), book.p_style))
                ));
            }
            out.push_str("</tr>");
        }
        out.push_str("</table>");
    }
    out.push_str("</body></html>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_core::table::{TableKind, YFormat};

    #[test]
    fn csv_export() {
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 2);
        t.set_text(GridCol::X, 0, "1");
        t.set_text(GridCol::Y(0, 0), 0, "2.5*");
        t.set_text(GridCol::X, 1, "2");
        t.set_text(GridCol::Y(0, 0), 1, "3");
        let csv = table_to_text(&t, TableExport::csv());
        assert_eq!(csv, ",X,Series A\n,1,2.5*\n,2,3\n");
        let fr = table_to_text(
            &t,
            TableExport { decimal_comma: true, excluded: ExcludedAs::Blank, ..TableExport::csv() },
        );
        assert!(fr.contains(";1;\n") && fr.contains(";2;3"));
    }

    #[test]
    fn results_as_xml_and_tables_as_html() {
        use variance_core::results::{ResultBook, ResultTab, ResultValue};
        let mut tab = ResultTab::new("Results", vec!["Value".into()]);
        tab.row("P <value>", vec![ResultValue::Number(0.25)]);
        let book = ResultBook { tabs: vec![tab], digits: 4, ..Default::default() };
        let xml = results_to_xml("t test", &book);
        assert!(xml.starts_with("<?xml"));
        assert!(xml.contains("<row label=\"P &lt;value&gt;\"><cell>0.25</cell></row>"));
        let fr = results_to_text_with(&book, ';', true);
        assert!(fr.contains("0,25"));
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 1);
        t.set_text(GridCol::X, 0, "1");
        t.set_text(GridCol::Y(0, 0), 0, "2.5");
        let html = table_to_html("Data", &t, false);
        assert!(html.contains("<th>X</th>") && html.contains("<td>2.5</td>"));

        // Options: omit row titles, CRLF line endings, selected results tab only.
        let no_rt =
            table_to_text(&t, TableExport { row_titles: false, crlf: true, ..TableExport::csv() });
        assert_eq!(no_rt, "X,Series A\r\n1,2.5\r\n");
        let single_tab = results_to_text_opts(
            &book,
            ResultsExport {
                selected_tab: Some(0),
                include_outputs: false,
                crlf: true,
                ..ResultsExport::all('\t', false)
            },
        );
        assert!(single_tab.contains("Results\r\n") && single_tab.contains("0.25\r\n"));
    }
}
