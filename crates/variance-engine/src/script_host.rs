//! Implementation of the script host on top of a session.

use crate::session::Session;
use std::path::{Path, PathBuf};
use variance_core::graph::AxisScale;
use variance_core::table::{Cell, DataTable, GridCol, TableKind, YFormat};
use variance_core::{SheetContent, SheetId, SheetKind};
use variance_render::{ExportFormat, ExportSettings};
use variance_script::{HostError, HostResult, ScriptHost, ScriptReport};

/// Wraps any displayable engine or I/O error into a [`HostError`].
fn host_err(e: impl std::fmt::Display) -> HostError {
    HostError::new(e.to_string())
}

/// [`ScriptHost`] adapter driving a mutable [`Session`] and collecting log lines.
struct Host<'a> {
    s: &'a mut Session,
    log: Vec<String>,
}

/// Maps a single-letter script section code (`D`, `I`, `N`, `R`, `G`, `L`) to a [`SheetKind`].
fn section(c: char) -> Option<SheetKind> {
    Some(match c.to_ascii_uppercase() {
        'D' => SheetKind::Data,
        'I' | 'N' => SheetKind::Info,
        'R' => SheetKind::Results,
        'G' => SheetKind::Graph,
        'L' => SheetKind::Layout,
        _ => return None,
    })
}

/// Case-insensitive wildcard match supporting `*` and `?`.
fn wildcard(pattern: &str, name: &str) -> bool {
    /// Recursive matcher over remaining pattern and name character slices.
    fn rec(p: &[char], n: &[char]) -> bool {
        match (p.first(), n.first()) {
            (None, None) => true,
            (Some('*'), _) => rec(&p[1..], n) || (!n.is_empty() && rec(p, &n[1..])),
            (Some('?'), Some(_)) => rec(&p[1..], &n[1..]),
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => rec(&p[1..], &n[1..]),
            _ => false,
        }
    }
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    rec(&p, &n)
}

impl Host<'_> {
    /// Returns the active sheet id, or an error if no sheet is selected.
    fn current(&self) -> HostResult<SheetId> {
        self.s.current.ok_or_else(|| HostError::new("no active sheet: use GoTo first"))
    }

    /// Returns the active sheet id after verifying that it is a data table.
    fn current_table(&self) -> HostResult<SheetId> {
        let id = self.current()?;
        match self.s.project.sheet(id).map(variance_core::Sheet::kind) {
            Some(SheetKind::Data) => Ok(id),
            _ => Err("the active sheet is not a data table".into()),
        }
    }

    /// Returns the active sheet id after verifying that it is a graph or layout.
    fn current_graph(&self) -> HostResult<SheetId> {
        let id = self.current()?;
        match self.s.project.sheet(id).map(variance_core::Sheet::kind) {
            Some(SheetKind::Graph | SheetKind::Layout) => Ok(id),
            _ => Err("the active sheet is not a graph or layout".into()),
        }
    }
}

impl ScriptHost for Host<'_> {
    fn print_current(&mut self) -> HostResult<()> {
        let id = self.s.current.ok_or("no active sheet")?;
        let path = self.s.print(&[id]).map_err(host_err)?;
        self.log.push(format!("Printed {}", path.display()));
        Ok(())
    }

    fn send_to_office(&mut self, word: bool) -> HostResult<()> {
        let id = self.s.current.ok_or("no active sheet")?;
        let kind = if word { crate::OfficeKind::Word } else { crate::OfficeKind::PowerPoint };
        let path = self.s.send_to_office(&[id], kind).map_err(host_err)?;
        self.log.push(format!("Document created: {}", path.display()));
        Ok(())
    }

    fn goto(&mut self, sec: char, sheet: &str) -> HostResult<()> {
        let kind =
            section(sec).ok_or_else(|| format!("unknown section '{sec}' (use D, I, R, G or L)"))?;
        let ids = self.s.sheets(kind);
        let id = match sheet.trim().parse::<usize>() {
            Ok(i) => ids.get(i.saturating_sub(1)).copied(),
            Err(_) => ids.iter().copied().find(|id| {
                self.s.project.sheet(*id).is_some_and(|s| s.name.eq_ignore_ascii_case(sheet.trim()))
            }),
        };
        self.s.current =
            Some(id.ok_or_else(|| format!("sheet '{sheet}' not found in {}", kind.section()))?);
        Ok(())
    }

    fn goto_next(&mut self) -> HostResult<()> {
        let id = self.current()?;
        let kind = self.s.project.sheet(id).map(variance_core::Sheet::kind).ok_or("no sheet")?;
        let ids = self.s.sheets(kind);
        let pos = ids.iter().position(|&i| i == id).unwrap_or(0);
        self.s.current = Some(*ids.get(pos + 1).ok_or("no next sheet")?);
        Ok(())
    }

    fn current_sheet_name(&self) -> String {
        self.s
            .current
            .and_then(|id| self.s.project.sheet(id))
            .map_or_else(String::new, |s| s.name.clone())
    }

    fn sheet_count(&self, sec: char) -> usize {
        section(sec).map_or(0, |k| self.s.sheets(k).len())
    }

    fn value_at(&self, row: usize, col: usize, subcol: usize) -> Option<String> {
        let sheet = self.s.project.sheet(self.s.current?)?;
        match &sheet.content {
            SheetContent::Results(r) => {
                let book = r.book.as_ref()?;
                Some(book.cell_at(0, row, col)?.display(book.digits.max(1), book.p_style))
            }
            SheetContent::Data(t) => {
                let c = t.cell(
                    GridCol::Y(col.checked_sub(1)?, subcol.saturating_sub(1)),
                    row.checked_sub(1)?,
                );
                Some(c.display())
            }
            SheetContent::Info(i) => i.constants.get(row.checked_sub(1)?).map(|c| c.value.clone()),
            _ => None,
        }
    }

    fn sheet_rows(&self) -> Vec<Vec<String>> {
        let Some(sheet) = self.s.current.and_then(|id| self.s.project.sheet(id)) else {
            return Vec::new();
        };
        match &sheet.content {
            SheetContent::Results(r) => r
                .book
                .as_ref()
                .and_then(|b| {
                    b.tabs.first().map(|t| {
                        t.rows
                            .iter()
                            .map(|row| {
                                let mut v = vec![row.label.clone()];
                                v.extend(
                                    row.cells.iter().map(|c| c.display(b.digits.max(1), b.p_style)),
                                );
                                v
                            })
                            .collect()
                    })
                })
                .unwrap_or_default(),
            SheetContent::Data(t) => {
                let cols = t.grid_columns();
                (0..t.used_rows())
                    .map(|r| cols.iter().map(|&c| t.cell(c, r).display()).collect())
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn regenerate(&mut self) -> HostResult<()> {
        let id = self.current()?;
        self.s.simulate_again(id).map_err(host_err)
    }

    fn recalc_all(&mut self) -> HostResult<()> {
        self.s.recalc_all();
        Ok(())
    }

    fn import(&mut self, file: &Path, row: usize, col: usize) -> HostResult<()> {
        let id = self.current_table()?;
        let opts = variance_io::import::ImportOptions::default();
        self.s.project.sheet(id).and_then(|s| s.as_table()).ok_or("not a table")?;
        // Script columns are 1-based like grid columns, whose column 0 holds the row titles.
        self.s.import_into(id, file, row.saturating_sub(1), col, &opts).map_err(host_err)
    }

    fn import_link(&mut self, file: &Path, row: usize, col: usize) -> HostResult<()> {
        let id = self.current_table()?;
        let opts = variance_io::import::ImportOptions::default();
        self.s.project.sheet(id).and_then(|s| s.as_table()).ok_or("not a table")?;
        self.s.import_linked(id, file, row.saturating_sub(1), col, &opts).map_err(host_err)
    }

    fn clear_table(&mut self, cell: Option<(usize, usize, usize)>) -> HostResult<()> {
        let id = self.current_table()?;
        self.s
            .edit_table(id, "Clear table", |t| {
                if let Some((r, c, sub)) = cell {
                    if let Some(x) = t.cell_mut(
                        GridCol::Y(c.saturating_sub(1), sub.saturating_sub(1)),
                        r.saturating_sub(1),
                    ) {
                        *x = Cell::default();
                    }
                } else {
                    t.clear_values();
                    t.row_titles.iter_mut().for_each(String::clear);
                }
            })
            .map_err(host_err)
    }

    fn set_y_replicates(&mut self, n: usize) -> HostResult<()> {
        let id = self.current_table()?;
        self.s.edit_table(id, "Replicates", |t| t.set_replicates(n)).map_err(host_err)
    }

    fn insert_data(&mut self, text: &str, row: usize, col: usize) -> HostResult<()> {
        let id = self.current_table()?;
        self.s
            .edit_table(id, "Insert data", |t| {
                t.paste_text(col, row.saturating_sub(1), text, false);
            })
            .map_err(host_err)
    }

    fn delete_all_data_sets(&mut self) -> HostResult<()> {
        let id = self.current_table()?;
        self.s.edit_table(id, "Delete data sets", |t| t.datasets.clear()).map_err(host_err)
    }

    fn duplicate_data_table(&mut self, clear: bool) -> HostResult<()> {
        let id = self.current_table()?;
        let new = self.s.duplicate_sheet(id).map_err(host_err)?;
        if clear {
            self.s.edit_table(new, "Clear", DataTable::clear_values).map_err(host_err)?;
        }
        Ok(())
    }

    fn duplicate_family(&mut self, prefix: &str, clear: bool) -> HostResult<()> {
        let id = self.current()?;
        self.s.duplicate_family(id, prefix, clear).map(|_| ()).map_err(host_err)
    }

    fn export_graph(&mut self, file: &Path, format: &str, dpi: Option<f32>) -> HostResult<()> {
        let id = self.current_graph()?;
        let fmt =
            ExportFormat::from_name(format).ok_or_else(|| format!("unknown format '{format}'"))?;
        self.s
            .export_sheet(
                id,
                file,
                fmt,
                ExportSettings { dpi: dpi.unwrap_or(300.0), ..Default::default() },
            )
            .map_err(host_err)
    }

    fn export_all(&mut self, file: &Path, format: &str) -> HostResult<()> {
        let fmt =
            ExportFormat::from_name(format).ok_or_else(|| format!("unknown format '{format}'"))?;
        let stem =
            file.file_stem().map_or_else(|| "graph".into(), |s| s.to_string_lossy().to_string());
        let folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
        for (i, g) in self.s.sheets(SheetKind::Graph).into_iter().enumerate() {
            let target = folder.join(format!("{stem}_{:02}.{}", i + 1, fmt.extension()));
            self.s.export_sheet(g, &target, fmt, ExportSettings::default()).map_err(host_err)?;
        }
        Ok(())
    }

    fn export_table(&mut self, file: &Path, all: bool) -> HostResult<()> {
        if all {
            let xml = variance_io::xml::export_xml(&self.s.project, None);
            return variance_io::fs::write(file, xml).map_err(host_err);
        }
        let id = self.current()?;
        self.s.export_table(id, file).map_err(host_err)
    }

    fn set_axis_limits(
        &mut self,
        axis: &str,
        min: f64,
        max: f64,
        interval: Option<f64>,
    ) -> HostResult<()> {
        let id = self.current_graph()?;
        let axis = axis.to_ascii_uppercase();
        self.s
            .edit_graph(id, "Axis limits", |g| {
                let a = match axis.as_str() {
                    "X" => &mut g.x_axis,
                    "Y2" => &mut g.y2_axis,
                    _ => &mut g.y_axis,
                };
                a.auto_range = false;
                a.min = min;
                a.max = max;
                if a.scale == AxisScale::Linear {
                    a.major = interval;
                }
            })
            .map_err(host_err)
    }

    fn set_axis_title(&mut self, axis: &str, title: &str) -> HostResult<()> {
        let id = self.current_graph()?;
        let axis = axis.to_ascii_uppercase();
        let title = title.to_string();
        self.s
            .edit_graph(id, "Axis title", |g| match axis.as_str() {
                "X" => g.x_axis.title = title,
                "Y2" => g.y2_axis.title = title,
                _ => g.y_axis.title = title,
            })
            .map_err(host_err)
    }

    fn set_graph_title(&mut self, title: &str) -> HostResult<()> {
        let id = self.current_graph()?;
        let t = title.to_string();
        self.s.edit_graph(id, "Graph title", |g| g.title = t).map_err(host_err)
    }

    fn apply_color_scheme(&mut self, name: &str) -> HostResult<()> {
        let id = self.current_graph()?;
        if !variance_core::style::builtin_schemes()
            .iter()
            .any(|s| s.name.eq_ignore_ascii_case(name))
        {
            return Err(HostError::new(format!("unknown color scheme '{name}'")));
        }
        let scheme = variance_core::style::scheme_by_name(name);
        self.s.edit_graph(id, "Palette", |g| g.apply_color_scheme(&scheme)).map_err(host_err)
    }

    fn create_layout(
        &mut self,
        rows: usize,
        cols: usize,
        landscape: bool,
        first: usize,
        count: Option<usize>,
    ) -> HostResult<()> {
        let graphs: Vec<SheetId> = self
            .s
            .sheets(SheetKind::Graph)
            .into_iter()
            .skip(first.saturating_sub(1))
            .take(count.unwrap_or(rows * cols))
            .collect();
        self.s.new_layout(&graphs, rows, cols, landscape).map(|_| ()).map_err(host_err)
    }

    fn set_sheet_title(&mut self, name: &str) -> HostResult<()> {
        let id = self.current()?;
        self.s.rename(id, name).map_err(host_err)
    }

    fn set_info(&mut self, key: &str, value: &str) -> HostResult<()> {
        let id = match self.s.sheets(SheetKind::Info).first().copied() {
            Some(i) => i,
            None => self.s.new_info().map_err(host_err)?,
        };
        let (k, v) = (key.to_string(), value.to_string());
        self.s
            .edit_info(id, "Set info", |i| match k.parse::<usize>() {
                Ok(n) if n >= 1 && n <= i.constants.len() => i.constants[n - 1].value = v,
                _ => i.set_constant(&k, &v),
            })
            .map_err(host_err)
    }

    fn save(&mut self, file: Option<&Path>) -> HostResult<()> {
        self.s.save(file).map_err(host_err)
    }

    fn open(&mut self, file: &Path) -> HostResult<()> {
        let notice = self.s.open_with_report(file).map_err(host_err)?;
        self.log.extend(notice);
        Ok(())
    }

    fn close(&mut self) -> HostResult<()> {
        self.s.new_project();
        Ok(())
    }

    fn add_output_table(
        &mut self,
        name: &str,
        titles: &[String],
        rows: &[Vec<String>],
        replace_index: Option<usize>,
    ) -> HostResult<()> {
        let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 0, rows.len().max(1));
        for (j, title) in titles.iter().enumerate() {
            t.push_dataset(title);
            for (r, row) in rows.iter().enumerate() {
                if let Some(v) = row.get(j) {
                    t.set_text(GridCol::Y(j, 0), r, v);
                }
            }
        }
        let existing = replace_index
            .and_then(|i| self.s.sheets(SheetKind::Data).get(i.saturating_sub(1)).copied());
        if let Some(id) = existing {
            self.s.edit_table(id, "Script output", |old| *old = t).map_err(host_err)
        } else {
            let n = name.to_string();
            self.s
                .modify("Script output", &[], |p| Ok(p.add_sheet(&n, SheetContent::Data(t))?))
                .map(|_| ())
                .map_err(host_err)
        }
    }

    fn write_file(&mut self, file: &Path, content: &str) -> HostResult<()> {
        variance_io::fs::write(file, content)
            .map_err(|e| HostError::new(format!("{}: {e}", file.display())))
    }

    fn list_files(&self, folder: &Path, pattern: &str) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(folder)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.is_file()
                            && p.file_name()
                                .is_some_and(|n| wildcard(pattern, &n.to_string_lossy()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    }

    fn log(&mut self, message: &str) {
        self.log.push(message.to_string());
    }
}

/// Runs a script on a session. Returns the report (log and number of commands).
///
/// # Errors
///
/// Returns [`variance_script::ScriptError`] on syntax errors or if any host command fails.
pub fn run_script(
    session: &mut Session,
    src: &str,
    folder: &Path,
) -> Result<ScriptReport, variance_script::ScriptError> {
    let mut host = Host { s: session, log: Vec::new() };
    let mut report = variance_script::run(src, &mut host, folder)?;
    let mut log = std::mem::take(&mut host.log);
    log.append(&mut report.log);
    report.log = log;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::NewTable;
    use variance_core::params::ParamSet;

    #[test]
    fn monte_carlo_script_on_real_session() {
        let mut s = Session::default();
        let (t, _) = s
            .new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::XY) })
            .unwrap();
        let sim = s.add_analysis("sim_column", t, None, &[], &ParamSet::new()).unwrap();
        let out = s
            .project
            .sheet(sim)
            .unwrap()
            .as_results()
            .unwrap()
            .book
            .as_ref()
            .unwrap()
            .outputs
            .len();
        assert_eq!(out, 1);
        s.add_analysis("descriptive", sim, Some(0), &[], &ParamSet::new()).unwrap();
        let script = "Table Variance\nForEach 5\n  GoTo R 1\n  Regenerate\n  GoTo R 2\n  WTable \"Mean A\", 10, 1\nNext\n";
        let dir = std::env::temp_dir();
        let r = run_script(&mut s, script, &dir).unwrap();
        assert!(r.commands >= 20);
        let tables = s.sheets(SheetKind::Data);
        let last = s.project.sheet(*tables.last().unwrap()).unwrap().as_table().unwrap();
        assert_eq!(last.datasets[0].title, "Mean A");
        let values = last.dataset_values(0);
        assert_eq!(values.len(), 5);
        assert!(
            values.windows(2).any(|w| w[0] != w[1]),
            "regenerate must change the data: {values:?}"
        );
    }
}
