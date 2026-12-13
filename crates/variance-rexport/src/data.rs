//! The data file: the values the analysis used, as a CSV file, and the R code that reads it.

use crate::rcode::{csv_num, csv_text, fill, rstr};
use crate::script::Script;

/// CSV file being written.
pub struct Csv {
    sep: char,
    decimal_comma: bool,
    lines: Vec<String>,
}

/// One field of a CSV line.
pub enum Field<'a> {
    /// Number (`None`: missing value, empty field).
    Num(Option<f64>),
    /// Text.
    Text(&'a str),
}

impl Csv {
    /// Empty file; a decimal comma goes with the semicolon separator.
    pub fn new(decimal_comma: bool) -> Self {
        Csv { sep: if decimal_comma { ';' } else { ',' }, decimal_comma, lines: Vec::new() }
    }

    /// Appends a line.
    pub fn line(&mut self, fields: &[Field<'_>]) {
        let sep = self.sep.to_string();
        let parts: Vec<String> = fields
            .iter()
            .map(|f| match f {
                Field::Num(Some(v)) => csv_num(*v, self.decimal_comma),
                Field::Num(None) => String::new(),
                Field::Text(s) => csv_text(&variance_core::format::encode_csv_text(s), self.sep),
            })
            .collect();
        self.lines.push(parts.join(&sep));
    }

    /// Header line.
    pub fn header(&mut self, names: &[String]) {
        let f: Vec<Field<'_>> = names.iter().map(|n| Field::Text(n)).collect();
        self.line(&f);
    }

    /// The file: UTF-8 with a byte order mark (spreadsheets then read the accents), lines
    /// ended by CR LF.
    pub fn finish(self) -> String {
        let mut s = String::from('\u{feff}');
        for l in self.lines {
            s.push_str(&l);
            s.push_str("\r\n");
        }
        s
    }
}

/// Names made unique (a repeated name gets " (2)", " (3)"…), so that R can tell the
/// columns apart.
pub fn unique_names(names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(names.len());
    for n in names {
        let base = if n.trim().is_empty() { "?".to_string() } else { n.clone() };
        let mut cand = base.clone();
        let mut k = 2;
        while out.contains(&cand) {
            cand = format!("{base} ({k})");
            k += 1;
        }
        out.push(cand);
    }
    out
}

/// Wide table: one column per data set, one line per row of the data table (the subjects
/// of a paired design stay on the same line).
pub fn wide(names: &[String], cols: &[Vec<Option<f64>>], decimal_comma: bool) -> String {
    let mut csv = Csv::new(decimal_comma);
    csv.header(names);
    let n = cols.iter().map(Vec::len).max().unwrap_or(0);
    for i in 0..n {
        let f: Vec<Field<'_>> =
            cols.iter().map(|c| Field::Num(c.get(i).copied().flatten())).collect();
        csv.line(&f);
    }
    csv.finish()
}

/// XY data set in a wide file: its title and the names of its Y columns (one per
/// replicate).
pub struct XyColumns {
    /// Title of the data set (unique).
    pub title: String,
    /// Names of its Y columns in the file.
    pub columns: Vec<String>,
}

/// Wide XY file: the column `X`, then the Y columns of each data set (`title`, or
/// `title [1]`, `title [2]`… with replicates; the mean for data entered as mean, SD and N),
/// one line per row of the table that has an X value and a Y value.
pub fn xy_wide(
    t: &variance_core::table::DataTable,
    datasets: &[usize],
    decimal_comma: bool,
) -> (String, Vec<XyColumns>) {
    let mut raw = vec!["X".to_string()];
    raw.extend(datasets.iter().map(|&d| t.datasets[d].title.clone()));
    let titles: Vec<String> = unique_names(&raw).into_iter().skip(1).collect();
    let summary = t.is_summary_format();
    let mut header = vec!["X".to_string()];
    let mut counts = Vec::new();
    for (&d, title) in datasets.iter().zip(&titles) {
        let reps = if summary { 1 } else { t.datasets[d].subcolumns.len().max(1) };
        if reps == 1 {
            header.push(title.clone());
        } else {
            header.extend((1..=reps).map(|k| format!("{title} [{k}]")));
        }
        counts.push(reps);
    }
    // Names made unique over the whole header, then given back to their data sets.
    let header = unique_names(&header);
    let mut sets = Vec::new();
    let mut at = 1;
    for (title, n) in titles.iter().zip(counts) {
        sets.push(XyColumns { title: title.clone(), columns: header[at..at + n].to_vec() });
        at += n;
    }
    let mut csv = Csv::new(decimal_comma);
    csv.header(&header);
    for r in 0..t.n_rows {
        let Some(x) = t.x_value(r) else { continue };
        let mut ys: Vec<Option<f64>> = Vec::new();
        for &d in datasets {
            if summary {
                ys.push(t.row_summary(d, r).map(|s| s.mean).filter(|v| v.is_finite()));
            } else {
                let reps = t.datasets[d].subcolumns.len().max(1);
                ys.extend((0..reps).map(|k| t.value(d, k, r)));
            }
        }
        if ys.iter().all(Option::is_none) {
            continue;
        }
        let mut f = vec![Field::Num(Some(x))];
        f.extend(ys.into_iter().map(Field::Num));
        csv.line(&f);
    }
    (csv.finish(), sets)
}

/// One column of a multiple-variables CSV export.
pub struct MvColumn {
    /// Dataset index in the source table.
    pub dataset: usize,
    /// Unique CSV column header name.
    pub name: String,
    /// Ordered factor levels (empty when the variable is numeric).
    pub levels: Vec<String>,
}

/// Exports selected columns of a multiple-variables (or column) table as CSV, preserving
/// numeric values and categorical text labels in row order.
pub fn mv_wide(
    t: &variance_core::table::DataTable,
    vars: &[usize],
    decimal_comma: bool,
) -> (String, Vec<MvColumn>) {
    let raw: Vec<String> = vars.iter().map(|&v| t.datasets[v].title.clone()).collect();
    let names = unique_names(&raw);
    let cols: Vec<MvColumn> = vars
        .iter()
        .zip(names)
        .map(|(&dataset, name)| {
            let levels = if variance_analysis::input::is_categorical(t, dataset) {
                t.levels(dataset)
            } else {
                Vec::new()
            };
            MvColumn { dataset, name, levels }
        })
        .collect();
    let mut csv = Csv::new(decimal_comma);
    let hdr: Vec<String> = cols.iter().map(|c| c.name.clone()).collect();
    csv.header(&hdr);
    let used = t.used_rows();
    for r in 0..used {
        let mut owned: Vec<Option<String>> = Vec::with_capacity(cols.len());
        let mut nums: Vec<Option<f64>> = Vec::with_capacity(cols.len());
        let mut any = false;
        for c in &cols {
            if c.levels.is_empty() {
                let v = t.value(c.dataset, 0, r);
                if v.is_some() {
                    any = true;
                }
                owned.push(None);
                nums.push(v);
            } else {
                let s = t.category(c.dataset, r);
                if s.is_some() {
                    any = true;
                }
                owned.push(s);
                nums.push(None);
            }
        }
        if !any {
            continue;
        }
        let fields: Vec<Field<'_>> = cols
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if c.levels.is_empty() {
                    Field::Num(nums[i])
                } else {
                    Field::Text(owned[i].as_deref().unwrap_or(""))
                }
            })
            .collect();
        csv.line(&fields);
    }
    (csv.finish(), cols)
}

/// Section of the script that finds and reads the data file. `row_names`: the first column
/// holds the names of the rows (contingency tables).
pub fn read_block(
    s: &mut Script,
    file: &str,
    decimal_comma: bool,
    row_names: bool,
    what: (&str, &str),
) {
    read_block_as(s, file, decimal_comma, row_names, what, "");
}

/// Like [`read_block`], every column being read as text (ratings given as categories, which
/// must keep their exact spelling even when they look like numbers).
pub fn read_block_text(s: &mut Script, file: &str, decimal_comma: bool, what: (&str, &str)) {
    read_block_as(s, file, decimal_comma, false, what, ", colClasses = \"character\"");
}

/// Writes the data-reading section; `extra` is appended to the arguments of `read.csv`.
pub(crate) fn read_block_as(
    s: &mut Script,
    file: &str,
    decimal_comma: bool,
    row_names: bool,
    what: (&str, &str),
    extra: &str,
) {
    s.section("Lecture des données", "Reading the data");
    s.note(
        "Le fichier de données est cherché dans le dossier de ce script, puis dans le dossier \
         de travail de R (getwd()).",
        "The data file is looked for in the folder of this script, then in R's working \
         directory (getwd()).",
    );
    s.code(&fill(
        r#"data_file <- @file@
for (frame in sys.frames()) {
  if (!is.null(frame$ofile)) data_file <- file.path(dirname(frame$ofile), @file@)
}
script_arg <- sub("^--file=", "", grep("^--file=", commandArgs(FALSE), value = TRUE))
if (!file.exists(data_file) && length(script_arg) > 0) {
  data_file <- file.path(dirname(script_arg[1]), @file@)
}
if (!file.exists(data_file)) stop(@missing@, data_file)"#,
        &[
            ("file", &rstr(file)),
            ("missing", &rstr(s.tr("fichier de données introuvable : ", "data file not found: "))),
        ],
    ));
    s.blank();
    s.note(what.0, what.1);
    if decimal_comma {
        s.note(
            "Le fichier utilise la virgule décimale et le point-virgule comme séparateur : \
             read.csv2() le lit.",
            "The file uses a decimal comma and a semicolon separator: read.csv2() reads it.",
        );
    }
    let reader = if decimal_comma { "read.csv2" } else { "read.csv" };
    let rn = if row_names { ", row.names = 1" } else { "" };
    s.code(&format!(
        "data <- {reader}(data_file, check.names = FALSE, na.strings = \"\", \
         fileEncoding = \"UTF-8-BOM\"{rn}{extra})"
    ));
    // Text that could be interpreted as a spreadsheet formula, and literal leading
    // apostrophes, carry one extra apostrophe in the companion file.
    s.code(
        r#"decode_text <- function(x) sub("^'", "", x)
names(data) <- decode_text(names(data))
text_columns <- vapply(data, is.character, logical(1))
data[text_columns] <- lapply(data[text_columns], decode_text)"#,
    );
    if row_names {
        s.code("rownames(data) <- decode_text(rownames(data))");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_table_with_missing_values() {
        let csv = wide(
            &["A".into(), "B, C".into()],
            &[vec![Some(1.5), None], vec![Some(2.0), Some(3.25)]],
            false,
        );
        assert_eq!(csv, "\u{feff}A,\"B, C\"\r\n1.5,2\r\n,3.25\r\n");
        let csv = wide(&["A".into()], &[vec![Some(1.5)]], true);
        assert_eq!(csv, "\u{feff}A\r\n1,5\r\n");
    }

    #[test]
    fn companion_csv_protects_text_and_preserves_numbers() {
        let mut csv = Csv::new(true);
        csv.header(&["=Dose".into(), "'=Dose".into()]);
        csv.line(&[Field::Text("@Group;B"), Field::Num(Some(-1.25))]);
        assert_eq!(csv.finish(), "\u{feff}'=Dose;''=Dose\r\n\"'@Group;B\";-1,25\r\n");
    }

    #[test]
    fn repeated_names_become_unique() {
        let n = unique_names(&["A".into(), "A".into(), String::new()]);
        assert_eq!(n, vec!["A", "A (2)", "?"]);
    }
}
