//! Script interpreter.

use crate::parser::{Stmt, parse};
use crate::{HostError, HostResult, ScriptError, ScriptHost};
use std::path::{Path, PathBuf};

/// Destination of `WTable` output.
#[derive(Debug, Clone, PartialEq)]
pub enum OutputKind {
    /// A new (or replaced) data table in the project.
    Project(Option<usize>),
    /// Delimited text appended to the output file.
    Text(char),
    /// HTML table appended to the output file.
    Html,
    /// XML file.
    Xml(PathBuf),
}

/// Summary of a script run.
#[derive(Debug, Clone, Default)]
pub struct ScriptReport {
    /// Log messages.
    pub log: Vec<String>,
    /// Number of commands executed.
    pub commands: usize,
}

/// Output table currently being assembled by `Table` / `WTable`.
struct OutTable {
    kind: OutputKind,
    titles: Vec<String>,
    rows: Vec<Vec<String>>,
}

/// Runtime state of a script execution.
struct Interp<'h> {
    host: &'h mut dyn ScriptHost,
    folder: PathBuf,
    project_name: Option<String>,
    section: char,
    loop_n: usize,
    file: Option<PathBuf>,
    output: Option<(PathBuf, String)>,
    table: Option<OutTable>,
    report: ScriptReport,
    stopped: bool,
}

/// Parses and runs a script. `folder` is the initial folder for relative paths.
///
/// # Errors
///
/// [`ScriptError`] on syntax errors, unknown or malformed commands, or any error returned by
/// the [`ScriptHost`].
pub fn run(
    src: &str,
    host: &mut dyn ScriptHost,
    folder: &Path,
) -> Result<ScriptReport, ScriptError> {
    let stmts = parse(src)?;
    let mut it = Interp {
        host,
        folder: folder.to_path_buf(),
        project_name: None,
        section: 'D',
        loop_n: 0,
        file: None,
        output: None,
        table: None,
        report: ScriptReport::default(),
        stopped: false,
    };
    it.block(&stmts)?;
    it.flush_table(0)?;
    if let Some((path, content)) = it.output.take() {
        it.host.write_file(&path, &content).map_err(|e| ScriptError::new(0, e.0))?;
    }
    Ok(it.report)
}

/// Parses argument `i` as `T`, returning `default` when absent or unparseable.
fn num<T: std::str::FromStr>(args: &[String], i: usize, default: T) -> T {
    args.get(i).and_then(|s| s.trim().parse().ok()).unwrap_or(default)
}

impl Interp<'_> {
    /// Expands `%N`, `%F`, `%X` and `%S` placeholders (case-insensitively).
    fn subst(&self, s: &str) -> String {
        let file = self.file.as_ref();
        let fname = file
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let ext = file
            .and_then(|p| p.extension())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        s.replace("%N", &self.loop_n.to_string())
            .replace("%n", &self.loop_n.to_string())
            .replace("%F", &fname)
            .replace("%f", &fname)
            .replace("%X", &ext)
            .replace("%x", &ext)
            .replace("%S", &self.host.current_sheet_name())
            .replace("%s", &self.host.current_sheet_name())
    }

    /// Resolves `s` against the script's current working folder unless it is already absolute.
    fn path(&self, s: &str) -> PathBuf {
        let p = PathBuf::from(s);
        if p.is_absolute() { p } else { self.folder.join(p) }
    }

    /// Executes a sequence of statements until completion or `Exit`.
    fn block(&mut self, stmts: &[Stmt]) -> Result<(), ScriptError> {
        for s in stmts {
            if self.stopped {
                break;
            }
            match s {
                Stmt::ForCount { count, body, .. } => {
                    let saved = self.loop_n;
                    for n in 1..=*count {
                        self.loop_n = n;
                        self.block(body)?;
                        self.end_row();
                        if self.stopped {
                            break;
                        }
                    }
                    self.loop_n = saved;
                }
                Stmt::ForFiles { pattern, body, .. } => {
                    let files = self.host.list_files(&self.folder, pattern);
                    let saved = (self.loop_n, self.file.clone());
                    for (i, f) in files.into_iter().enumerate() {
                        self.loop_n = i + 1;
                        self.file = Some(f);
                        self.block(body)?;
                        self.end_row();
                        if self.stopped {
                            break;
                        }
                    }
                    (self.loop_n, self.file) = saved;
                }
                Stmt::ForSheets { body, line } => {
                    let n = self.host.sheet_count(self.section);
                    for i in 1..=n {
                        self.loop_n = i;
                        self.host
                            .goto(self.section, &i.to_string())
                            .map_err(|e| ScriptError::new(*line, e.0))?;
                        self.block(body)?;
                        self.end_row();
                    }
                }
                Stmt::Command { name, args, data, line } => {
                    let args: Vec<String> = args.iter().map(|a| self.subst(a)).collect();
                    self.report.commands += 1;
                    self.command(name, &args, data.as_deref())
                        .map_err(|e| ScriptError::new(*line, e.0))?;
                }
            }
        }
        Ok(())
    }

    /// Starts a new row in the active output table if the current row has any value.
    fn end_row(&mut self) {
        if let Some(t) = self.table.as_mut()
            && t.rows.last().is_some_and(|r| r.iter().any(|c| !c.is_empty()))
        {
            t.rows.push(vec![String::new(); t.titles.len()]);
        }
    }

    /// Appends `text` (and optionally a newline) to the open output file buffer.
    fn write(&mut self, text: &str, newline: bool) -> HostResult<()> {
        let (_, content) = self.output.as_mut().ok_or("no output file: use OpenOutput first")?;
        content.push_str(text);
        if newline {
            content.push('\n');
        }
        Ok(())
    }

    /// Flushes the current `Table` / `WTable` output to its destination.
    fn flush_table(&mut self, _line: usize) -> Result<(), ScriptError> {
        let Some(mut t) = self.table.take() else { return Ok(()) };
        while t.rows.last().is_some_and(|r| r.iter().all(String::is_empty)) {
            t.rows.pop();
        }
        let err = |e: HostError| ScriptError::new(0, e.0);
        match &t.kind {
            OutputKind::Project(idx) => self
                .host
                .add_output_table("Script output", &t.titles, &t.rows, *idx)
                .map_err(err)?,
            OutputKind::Text(d) => {
                let d = d.to_string();
                let mut s = t.titles.join(&d);
                s.push('\n');
                for r in &t.rows {
                    s.push_str(&r.join(&d));
                    s.push('\n');
                }
                self.write(&s, false).map_err(err)?;
            }
            OutputKind::Html => {
                let mut s = String::from("<table border=\"1\"><tr>");
                for h in &t.titles {
                    s.push_str(&format!("<th>{h}</th>"));
                }
                s.push_str("</tr>");
                for r in &t.rows {
                    s.push_str("<tr>");
                    for c in r {
                        s.push_str(&format!("<td>{c}</td>"));
                    }
                    s.push_str("</tr>");
                }
                s.push_str("</table>");
                self.write(&s, true).map_err(err)?;
            }
            OutputKind::Xml(path) => {
                let mut s = String::from("<?xml version=\"1.0\"?>\n<ScriptTable>\n");
                for r in &t.rows {
                    s.push_str("<Row>");
                    for (h, c) in t.titles.iter().zip(r) {
                        s.push_str(&format!("<Value Column=\"{h}\">{c}</Value>"));
                    }
                    s.push_str("</Row>\n");
                }
                s.push_str("</ScriptTable>\n");
                self.host.write_file(path, &s).map_err(err)?;
            }
        }
        Ok(())
    }

    /// Reads a cell value from the active sheet using 1-based `(row, col, subcol)` arguments.
    fn value(&self, args: &[String], i: usize) -> HostResult<String> {
        let row: usize = num(args, i, 1);
        let col: usize = num(args, i + 1, 1);
        let sub: usize = num(args, i + 2, 1);
        self.host
            .value_at(row, col, sub)
            .ok_or_else(|| HostError::new(format!("no value at row {row}, column {col}")))
    }

    /// Executes `Import` or `ImportLink`, taking the file from the first argument or loop file.
    fn cmd_import(&mut self, name: &str, args: &[String], a0: &str) -> HostResult<()> {
        let (file, rest) = if args.first().is_some_and(|a| a.parse::<usize>().is_err()) {
            (self.path(a0), &args[1..])
        } else {
            (
                self.file
                    .clone()
                    .ok_or("no file to import (use ForEach <pattern> or give a file name)")?,
                args,
            )
        };
        let (row, col) = (num(rest, 0, 1), num(rest, 1, 1));
        if name == "importlink" {
            self.host.import_link(&file, row, col)
        } else {
            self.host.import(&file, row, col)
        }
    }

    /// Executes `SetAxisLimits`: `axis, bottom, top [, interval]`.
    fn cmd_set_axis_limits(&mut self, args: &[String], a0: &str) -> HostResult<()> {
        let nums: Vec<f64> = args.iter().skip(1).filter_map(|s| s.parse().ok()).collect();
        let (lo, hi, step) = match nums.len() {
            4 => (nums[1], nums[2], Some(nums[3])),
            3 => (nums[0], nums[1], Some(nums[2])),
            2 => (nums[0], nums[1], None),
            _ => return Err("SetAxisLimits needs: axis, bottom, top [, interval]".into()),
        };
        self.host.set_axis_limits(a0, lo, hi, step)
    }

    /// Executes `ExportBMP` / `ExportPNG` / `ExportPDF` / `ExportSVG` / …
    fn cmd_export_graph(&mut self, name: &str, args: &[String], a0: &str) -> HostResult<()> {
        let fmt = name.trim_start_matches("export").to_string();
        let dpi = args.get(1).and_then(|s| s.parse::<f32>().ok());
        let mut file = self.path(a0);
        if file.extension().is_none() || fmt == "svg" {
            file.set_extension(&fmt);
        }
        self.host.export_graph(&file, &fmt, dpi)
    }

    /// Executes `Table`, starting a new output table after flushing any open one.
    fn cmd_table(&mut self, args: &[String], a0: &str) -> HostResult<()> {
        self.flush_table(0).map_err(|e| HostError::new(e.message))?;
        let kind = match a0.to_ascii_lowercase().as_str() {
            "text" => OutputKind::Text(
                args.get(1).and_then(|d| d.chars().next()).filter(|c| *c != '&').unwrap_or('\t'),
            ),
            "csv" => OutputKind::Text(args.get(1).and_then(|d| d.chars().next()).unwrap_or(',')),
            "html" => OutputKind::Html,
            "xml" => OutputKind::Xml(self.path(args.get(1).map_or("output.xml", String::as_str))),
            "sql" => return Err("Table SQL (ODBC) is not supported; use Table CSV".into()),
            _ => OutputKind::Project(args.get(1).and_then(|s| s.parse().ok())),
        };
        if matches!(kind, OutputKind::Text(_) | OutputKind::Html) && self.output.is_none() {
            return Err("open an output file with OpenOutput before 'Table Text/CSV/HTML'".into());
        }
        self.table = Some(OutTable { kind, titles: Vec::new(), rows: vec![Vec::new()] });
        Ok(())
    }

    /// Executes `WTable`, appending a value under the named column of the active output table.
    fn cmd_wtable(&mut self, args: &[String], a0: &str) -> HostResult<()> {
        let value = if args.len() >= 3 {
            self.value(args, 1)?
        } else {
            args.get(1).cloned().unwrap_or_default()
        };
        let t = self.table.as_mut().ok_or("no output table: use 'Table …' first")?;
        let col = if let Some(c) = t.titles.iter().position(|x| x == a0) {
            c
        } else {
            t.titles.push(a0.to_string());
            for r in &mut t.rows {
                r.push(String::new());
            }
            t.titles.len() - 1
        };
        let w = t.titles.len();
        if let Some(last) = t.rows.last_mut() {
            last.resize(w, String::new());
            if !last[col].is_empty() {
                t.rows.push(vec![String::new(); w]);
            }
        }
        if let Some(last) = t.rows.last_mut() {
            last[col] = value;
        }
        Ok(())
    }

    /// Executes `WRow`, `WCol`, `WSheet`, `WBlock` and their transposed `WT*` variants.
    fn cmd_write_grid(&mut self, name: &str, args: &[String], cont: bool) -> HostResult<()> {
        let rows = self.host.sheet_rows();
        let transpose = name.starts_with("wt");
        let selected: Vec<Vec<String>> = match name.trim_start_matches("wt").trim_start_matches('w')
        {
            "row" => {
                rows.get(num::<usize>(args, 0, 1).saturating_sub(1)).cloned().into_iter().collect()
            }
            "col" => {
                // WCol column [, first row, last row]: column 0 holds the row titles,
                // rows count from 1. The old form "WCol name, column" is still read.
                let numeric = |a: &String| a.trim().parse::<usize>().is_ok();
                let legacy = args.len() >= 2 && !numeric(&args[0]) && numeric(&args[1]);
                let (c, rest) = if legacy {
                    (num::<usize>(args, 1, 1), &args[2..])
                } else {
                    (num::<usize>(args, 0, 1), args.get(1..).unwrap_or(&[]))
                };
                let (r1, r2) = (num::<usize>(rest, 0, 1).max(1), num(rest, 1, rows.len()));
                vec![
                    rows.iter()
                        .enumerate()
                        .filter(|(i, _)| (r1..=r2).contains(&(i + 1)))
                        .map(|(_, r)| r.get(c).cloned().unwrap_or_default())
                        .collect(),
                ]
            }
            "block" => {
                // WBlock first row, first column [, last row, last column]: rows count
                // from 1, column 0 holds the row titles; without an end, to the end.
                let (r1, c1) = (num::<usize>(args, 0, 1).max(1), num::<usize>(args, 1, 1));
                let (r2, c2) = (num(args, 2, rows.len()), num(args, 3, usize::MAX));
                rows.iter()
                    .enumerate()
                    .filter(|(i, _)| (r1..=r2).contains(&(i + 1)))
                    .map(|(_, r)| {
                        r.iter()
                            .enumerate()
                            .filter(|(j, _)| (c1..=c2).contains(j))
                            .map(|(_, v)| v.clone())
                            .collect()
                    })
                    .collect()
            }
            _ => rows,
        };
        let grid: Vec<Vec<String>> = if transpose {
            let w = selected.iter().map(Vec::len).max().unwrap_or(0);
            (0..w)
                .map(|j| selected.iter().map(|r| r.get(j).cloned().unwrap_or_default()).collect())
                .collect()
        } else {
            selected
        };
        let text = grid.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\n");
        self.write(&text, !cont)
    }

    /// Executes output-file and text-writing commands (`OpenOutput`, `WTitle`, `WCell`, …).
    fn cmd_output(&mut self, name: &str, args: &[String], a0: &str, cont: bool) -> HostResult<()> {
        match name {
            "openoutput" => {
                let path = self.path(a0);
                if let Some((p, c)) = self.output.take() {
                    self.host.write_file(&p, &c)?;
                }
                self.output = Some((path, String::new()));
            }
            "closeoutput" => {
                // A table still being written goes into the file first.
                self.flush_table(0).map_err(|e| HostError::new(e.message))?;
                if let Some((p, c)) = self.output.take() {
                    self.host.write_file(&p, &c)?;
                }
            }
            "wtitle" => {
                let s = self.host.current_sheet_name();
                self.write(&s, !cont)?;
            }
            "wversion" => self.write(concat!("Variance ", env!("CARGO_PKG_VERSION")), !cont)?,
            "wtext" => {
                let text: Vec<&String> = args.iter().filter(|a| *a != "&").collect();
                let s = text.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" ");
                self.write(&s, !cont)?;
            }
            "wdate" => {
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let days = (secs / 86_400) as i64;
                let s = civil_date(days);
                self.write(&s, !cont)?;
            }
            "wcell" => {
                let v = self.value(args, 0)?;
                self.write(&v, !cont)?;
            }
            _ => self.cmd_write_grid(name, args, cont)?,
        }
        Ok(())
    }

    /// Dispatches one command line to the host or internal interpreter state.
    fn command(&mut self, name: &str, args: &[String], data: Option<&str>) -> HostResult<()> {
        let a0 = args.first().cloned().unwrap_or_default();
        let cont = args.last().is_some_and(|a| a == "&");
        match name {
            "setpath" => self.folder = self.path(&a0),
            "setprojectname" => self.project_name = Some(a0),
            "save" => {
                let target = if a0.is_empty() {
                    self.project_name.as_ref().map(|n| self.path(&format!("{n}.var")))
                } else {
                    Some(self.path(&a0))
                };
                self.host.save(target.as_deref())?;
            }
            "open" => self.host.open(&self.path(&a0))?,
            "close" => self.host.close()?,
            "goto" => {
                if a0 == "+" {
                    self.host.goto_next()?;
                } else {
                    let section = a0.chars().next().map_or('D', |c| c.to_ascii_uppercase());
                    self.section = section;
                    let sheet = args.get(1).cloned().unwrap_or_else(|| "1".into());
                    self.host.goto(section, &sheet)?;
                }
            }
            "regenerate" => self.host.regenerate()?,
            "recalcall" => self.host.recalc_all()?,
            "beep" => self.host.log("Beep"),
            "setyreplicates" => self.host.set_y_replicates(num(args, 0, 1))?,
            "cleartable" => {
                let cell =
                    (!args.is_empty()).then(|| (num(args, 0, 1), num(args, 1, 1), num(args, 2, 1)));
                self.host.clear_table(cell)?;
            }
            "deletealldatasets" => self.host.delete_all_data_sets()?,
            "duplicatedatatable" => {
                self.host.duplicate_data_table(a0.eq_ignore_ascii_case("clear"))?;
            }
            "duplicatefamily" => self
                .host
                .duplicate_family(&a0, args.iter().any(|a| a.eq_ignore_ascii_case("clear")))?,
            "import" | "importlink" => self.cmd_import(name, args, &a0)?,
            "insertdata" | "insertdatalink" => {
                self.host.insert_data(data.unwrap_or(""), num(args, 0, 1), num(args, 1, 1))?;
            }
            "exporttable" => self.host.export_table(
                &self.path(&a0),
                args.iter().any(|a| a.eq_ignore_ascii_case("all")),
            )?,
            "applycolorscheme" => self.host.apply_color_scheme(&a0)?,
            "setaxislimits" => self.cmd_set_axis_limits(args, &a0)?,
            "setaxistitle" => {
                if args.len() >= 2 {
                    self.host.set_axis_title(&a0, &args[1..].join(" "))?;
                } else {
                    self.host.set_axis_title("Y", &a0)?;
                }
            }
            "setgraphtitle" => self.host.set_graph_title(&args.join(" "))?,
            "print" => self.host.print_current()?,
            "createlayout" => self.host.create_layout(
                num(args, 0, 1),
                num(args, 1, 1),
                num::<usize>(args, 2, 0) == 1,
                num(args, 3, 1),
                args.get(4).and_then(|s| s.parse().ok()),
            )?,
            "exportbmp" | "exportemf" | "exportjpg" | "exportpng" | "exporttif" | "exportwmf"
            | "exportpdf" | "exporteps" | "exportsvg" => self.cmd_export_graph(name, args, &a0)?,
            "exportallpdf" => self.host.export_all(&self.path(&a0), "pdf")?,
            "sendtoword" | "sendtopp" => self.host.send_to_office(name == "sendtoword")?,
            "copy" | "paste" => self.host.log(&format!(
                "{name}: the clipboard is not used by scripts; use Export… or SendToWord"
            )),
            "table" => self.cmd_table(args, &a0)?,
            "wtable" => self.cmd_wtable(args, &a0)?,
            "nextrow" => self.end_row(),
            "endtable" => self.flush_table(0).map_err(|e| HostError::new(e.message))?,
            "openoutput" | "closeoutput" | "wtitle" | "wversion" | "wtext" | "wdate" | "wcell"
            | "wrow" | "wtrow" | "wcol" | "wtcol" | "wsheet" | "wtsheet" | "wblock" | "wtblock" => {
                self.cmd_output(name, args, &a0, cont)?;
            }
            "setsheettitle" => self.host.set_sheet_title(&a0)?,
            "setinfo" => self.host.set_info(args.get(1).map_or("1", String::as_str), &a0)?,
            "closescriptdialog" | "setscriptdialogtitle" | "createlog" => {}
            "exit" => self.stopped = true,
            other => return Err(HostError::new(format!("unknown command '{other}'"))),
        }
        Ok(())
    }
}

/// Days since 1970-01-01 → `YYYY-MM-DD`.
fn civil_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HostResult;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Mock {
        sheet: String,
        regen: usize,
        tables: Vec<(Vec<String>, Vec<Vec<String>>)>,
        files: HashMap<PathBuf, String>,
        imported: Vec<PathBuf>,
        log: Vec<String>,
    }

    impl ScriptHost for Mock {
        fn goto(&mut self, section: char, sheet: &str) -> HostResult<()> {
            self.sheet = format!("{section}{sheet}");
            Ok(())
        }
        fn goto_next(&mut self) -> HostResult<()> {
            Ok(())
        }
        fn current_sheet_name(&self) -> String {
            self.sheet.clone()
        }
        fn sheet_count(&self, _: char) -> usize {
            2
        }
        fn value_at(&self, row: usize, col: usize, _: usize) -> Option<String> {
            Some(format!("{}:{row},{col}", self.regen))
        }
        fn sheet_rows(&self) -> Vec<Vec<String>> {
            vec![vec!["a".into(), "1".into()], vec!["b".into(), "2".into()]]
        }
        fn regenerate(&mut self) -> HostResult<()> {
            self.regen += 1;
            Ok(())
        }
        fn recalc_all(&mut self) -> HostResult<()> {
            Ok(())
        }
        fn import(&mut self, file: &Path, _: usize, _: usize) -> HostResult<()> {
            self.imported.push(file.to_path_buf());
            Ok(())
        }
        fn clear_table(&mut self, _: Option<(usize, usize, usize)>) -> HostResult<()> {
            Ok(())
        }
        fn set_y_replicates(&mut self, _: usize) -> HostResult<()> {
            Ok(())
        }
        fn insert_data(&mut self, _: &str, _: usize, _: usize) -> HostResult<()> {
            Ok(())
        }
        fn delete_all_data_sets(&mut self) -> HostResult<()> {
            Ok(())
        }
        fn duplicate_data_table(&mut self, _: bool) -> HostResult<()> {
            Ok(())
        }
        fn duplicate_family(&mut self, _: &str, _: bool) -> HostResult<()> {
            Ok(())
        }
        fn export_graph(&mut self, file: &Path, _: &str, _: Option<f32>) -> HostResult<()> {
            self.files.insert(file.to_path_buf(), "graph".into());
            Ok(())
        }
        fn export_all(&mut self, _: &Path, _: &str) -> HostResult<()> {
            Ok(())
        }
        fn export_table(&mut self, _: &Path, _: bool) -> HostResult<()> {
            Ok(())
        }
        fn set_axis_limits(&mut self, _: &str, _: f64, _: f64, _: Option<f64>) -> HostResult<()> {
            Ok(())
        }
        fn set_axis_title(&mut self, _: &str, _: &str) -> HostResult<()> {
            Ok(())
        }
        fn set_graph_title(&mut self, _: &str) -> HostResult<()> {
            Ok(())
        }
        fn apply_color_scheme(&mut self, _: &str) -> HostResult<()> {
            Ok(())
        }
        fn create_layout(
            &mut self,
            _: usize,
            _: usize,
            _: bool,
            _: usize,
            _: Option<usize>,
        ) -> HostResult<()> {
            Ok(())
        }
        fn set_sheet_title(&mut self, _: &str) -> HostResult<()> {
            Ok(())
        }
        fn set_info(&mut self, _: &str, _: &str) -> HostResult<()> {
            Ok(())
        }
        fn save(&mut self, _: Option<&Path>) -> HostResult<()> {
            Ok(())
        }
        fn open(&mut self, _: &Path) -> HostResult<()> {
            Ok(())
        }
        fn close(&mut self) -> HostResult<()> {
            Ok(())
        }
        fn add_output_table(
            &mut self,
            _: &str,
            titles: &[String],
            rows: &[Vec<String>],
            _: Option<usize>,
        ) -> HostResult<()> {
            self.tables.push((titles.to_vec(), rows.to_vec()));
            Ok(())
        }
        fn write_file(&mut self, file: &Path, content: &str) -> HostResult<()> {
            self.files.insert(file.to_path_buf(), content.to_string());
            Ok(())
        }
        fn list_files(&self, folder: &Path, _: &str) -> Vec<PathBuf> {
            vec![folder.join("a.txt"), folder.join("b.txt")]
        }
        fn log(&mut self, m: &str) {
            self.log.push(m.to_string());
        }
    }

    #[test]
    fn monte_carlo_style_script() {
        let mut m = Mock::default();
        let src = "Table Variance 1 Clear\nForEach 3\n  GoTo R 1\n  Regenerate\n  GoTo R 2\n  WTable \"Param\", 2, 1\n  WTable \"Loop\", %N\nNext\n";
        let r = run(src, &mut m, Path::new("/tmp")).unwrap();
        assert!(r.commands > 0);
        let (titles, rows) = &m.tables[0];
        assert_eq!(titles, &vec!["Param".to_string(), "Loop".to_string()]);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2], vec!["3:2,1".to_string(), "3".to_string()]);
    }

    #[test]
    fn import_loop_with_text_output() {
        let mut m = Mock::default();
        let src = "SetPath \"/data\"\nOpenOutput Results.txt\nTable Text\nForEach *.txt\n  GoTo D 1\n  ClearTable\n  Import\n  WTable \"File Name\", %F\nNext\nExportPNG \"g\"\n";
        run(src, &mut m, Path::new("/")).unwrap();
        assert_eq!(m.imported.len(), 2);
        let out = &m.files[&PathBuf::from("/data").join("Results.txt")];
        assert_eq!(out, "File Name\na\nb\n");
        assert!(m.files.contains_key(&PathBuf::from("/data").join("g.png")));
        assert!(run("Frobnicate", &mut m, Path::new("/")).is_err());
    }

    #[test]
    fn wcol_and_wblock_take_a_column_then_bounds() {
        // The mock sheet has two rows: ["a", "1"] and ["b", "2"] (column 0: row titles).
        let mut m = Mock::default();
        let src = "SetPath \"/out\"
OpenOutput r.txt
WCol 1
WCol 0, 2, 2
WCol x, 1
WBlock 1, 0, 1, 1
WBlock 2, 1
CloseOutput
";
        run(src, &mut m, Path::new("/")).unwrap();
        let out = &m.files[&PathBuf::from("/out").join("r.txt")];
        assert_eq!(
            out,
            "1	2
b
1	2
a	1
2
"
        );
    }
}
