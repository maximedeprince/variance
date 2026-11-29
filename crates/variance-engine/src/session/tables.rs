//! Data-table edits, dataset insertion/deletion and file import into tables and info sheets.

use super::sheets::default_axis_titles;
use super::{EngineResult, Session, other};
use std::path::Path;
use variance_core::graph::GraphSpec;
use variance_core::info::InfoSheet;
use variance_core::table::{DataTable, GridCol, TableKind};
use variance_core::{Project, Sheet, SheetContent, SheetId};

impl Session {
    /// Applies an edit to a data table.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a data table, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn edit_table(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut DataTable),
    ) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("this sheet is locked"));
        }
        // Graphs of the table are recorded too: data sets added at the end of the table
        // (paste, "Add data set") appear on the graphs that show all its data sets.
        let mut ids = vec![id];
        ids.extend(graphs_of_table(&self.project, id));
        self.modify(label, &ids, |p| {
            let t = p
                .sheet_mut(id)
                .and_then(Sheet::as_table_mut)
                .ok_or_else(|| other("not a data table"))?;
            let before = t.datasets.len();
            f(t);
            let after = t.datasets.len();
            if after > before {
                follow_dataset_change(p, id, before, &Some, before..after);
            }
            Ok(())
        })
    }

    /// Inserts `count` empty data sets before data set `at` of a table. Graphs, analyses
    /// and individual point formats that designate data sets by position keep designating
    /// the same data; graphs showing every data set of the table show the new ones too.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a data table, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn insert_datasets(&mut self, id: SheetId, at: usize, count: usize) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("this sheet is locked"));
        }
        let mut ids = vec![id];
        ids.extend(self.project.dependents(id));
        self.modify(if count > 1 { "Insert data sets" } else { "Insert data set" }, &ids, |p| {
            let t = p
                .sheet_mut(id)
                .and_then(Sheet::as_table_mut)
                .ok_or_else(|| other("not a data table"))?;
            let before = t.datasets.len();
            let at = at.min(before);
            for k in 0..count {
                let title = variance_core::table::default_title(t.kind, t.datasets.len());
                t.insert_dataset(at + k, &title);
            }
            follow_dataset_change(
                p,
                id,
                before,
                &|d| Some(if d >= at { d + count } else { d }),
                at..at + count,
            );
            Ok(())
        })
    }

    /// Deletes `count` data sets starting at `at` (a table keeps at least one). Graphs and
    /// analyses stop using the deleted data sets and keep using the others.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked, not a data table, or
    /// deleting `count` data sets would leave none.
    pub fn delete_datasets(&mut self, id: SheetId, at: usize, count: usize) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("this sheet is locked"));
        }
        let n =
            self.project.table(id, None).ok_or_else(|| other("not a data table"))?.datasets.len();
        let end = (at + count).min(n);
        if at >= end {
            return Ok(());
        }
        if end - at >= n {
            return Err(other("a data table keeps at least one data set"));
        }
        let mut ids = vec![id];
        ids.extend(self.project.dependents(id));
        self.modify(if end - at > 1 { "Delete data sets" } else { "Delete data set" }, &ids, |p| {
            let t = p
                .sheet_mut(id)
                .and_then(Sheet::as_table_mut)
                .ok_or_else(|| other("not a data table"))?;
            for _ in at..end {
                t.delete_dataset(at);
            }
            let removed = end - at;
            follow_dataset_change(
                p,
                id,
                n,
                &|d| {
                    if d < at {
                        Some(d)
                    } else if d < end {
                        None
                    } else {
                        Some(d - removed)
                    }
                },
                0..0,
            );
            Ok(())
        })
    }

    /// Sets a cell from text.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Session::edit_table`].
    pub fn set_cell(
        &mut self,
        id: SheetId,
        col: GridCol,
        row: usize,
        text: &str,
    ) -> EngineResult<()> {
        self.edit_table(id, "Edit cell", |t| t.set_text(col, row, text))
    }

    /// Imports a file into a new data table. Returns the table id.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Io`] if reading the file fails, or
    /// [`super::EngineError::Core`] if creating the sheet fails.
    pub fn import_new(
        &mut self,
        path: &Path,
        kind: TableKind,
        opts: &variance_io::import::ImportOptions,
        with_graph: bool,
    ) -> EngineResult<SheetId> {
        let (table, name) = variance_io::import::import_file(path, kind, opts)?;
        let sections = variance_io::import::read_info_sections(path, opts)?;
        let datasets: Vec<usize> = (0..table.datasets.len()).collect();
        let scheme = self.prefs.color_scheme.clone();
        let auto_info = self.prefs.auto_info_sheet;
        let constants = self.prefs.default_constants.clone();
        let target = opts
            .info_sheet
            .filter(|&s| self.project.sheet(s).is_some_and(|s| s.as_info().is_some()));
        let id = self.modify("Import", &[], |p| {
            let k = table.kind;
            let id = p.add_sheet(&name, SheetContent::Data(table))?;
            if with_graph {
                let mut g = GraphSpec::new(id, k, &datasets);
                g.apply_color_scheme(&variance_core::style::find_scheme(&p.color_schemes, &scheme));
                default_axis_titles(&mut g, p.table(id, None), None);
                p.add_sheet(&name, SheetContent::Graph(g))?;
            }
            // The <Info> and <Notes> sections go to the chosen info sheet, or to the info
            // sheet of the new table.
            let own = if auto_info || (target.is_none() && !sections.is_empty()) {
                let info = InfoSheet { constants, linked_table: Some(id), ..Default::default() };
                Some(p.add_sheet(&format!("Notes – {name}"), SheetContent::Info(info))?)
            } else {
                None
            };
            if !sections.is_empty()
                && let Some(i) =
                    target.or(own).and_then(|s| p.sheet_mut(s)).and_then(Sheet::as_info_mut)
            {
                i.merge(&sections.constants, sections.notes.as_deref());
            }
            Ok(id)
        })?;
        self.current = Some(id);
        Ok(id)
    }

    /// Adds the constants and notes read from a file to an info sheet: `target` when it
    /// is an info sheet, otherwise the info sheet documenting `table` (created if needed).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if creating the linked info sheet fails.
    pub fn merge_info_sections(
        &mut self,
        table: SheetId,
        target: Option<SheetId>,
        sections: &variance_io::import::InfoSections,
    ) -> EngineResult<SheetId> {
        let is_info = |s: SheetId| self.project.sheet(s).is_some_and(|s| s.as_info().is_some());
        let existing = target.filter(|&s| is_info(s)).or_else(|| {
            self.project
                .sheets
                .iter()
                .find(|s| s.as_info().is_some_and(|i| i.linked_table == Some(table)))
                .map(|s| s.id)
        });
        let name = self.project.sheet(table).map_or_else(String::new, |s| s.name.clone());
        let constants = self.prefs.default_constants.clone();
        let touched: Vec<SheetId> = existing.into_iter().collect();
        self.modify("Import info and notes", &touched, |p| {
            let dest = if let Some(d) = existing {
                d
            } else {
                let info = InfoSheet { constants, linked_table: Some(table), ..Default::default() };
                p.add_sheet(&format!("Notes – {name}"), SheetContent::Info(info))?
            };
            if let Some(i) = p.sheet_mut(dest).and_then(Sheet::as_info_mut) {
                i.merge(&sections.constants, sections.notes.as_deref());
            }
            Ok(dest)
        })
    }

    /// "Import Text…": adds the `<Info>` and `<Notes>` sections of a text file to an info
    /// sheet; a file without such sections becomes notes as a whole. Returns the number
    /// of constants and whether notes were added.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Io`] if reading fails, or [`super::EngineError::Other`]
    /// if the file is empty or `id` is not a notes sheet.
    pub fn import_info(&mut self, id: SheetId, path: &Path) -> EngineResult<(usize, bool)> {
        use variance_io::import::{SectionImport, info_sections, read_text};
        let text = read_text(path)?;
        let mut s = info_sections(&text, SectionImport::Tagged, SectionImport::Tagged);
        let lower = text.to_ascii_lowercase();
        if !lower.contains("<info>") && !lower.contains("<notes>") {
            s.notes = Some(text.trim_end().to_string()).filter(|t| !t.trim().is_empty());
        }
        if s.is_empty() {
            return Err(other("the file contains neither constants nor notes"));
        }
        let n = s.constants.len();
        let notes = s.notes.is_some();
        self.modify("Import notes", &[id], |p| {
            let i = p
                .sheet_mut(id)
                .and_then(Sheet::as_info_mut)
                .ok_or_else(|| other("not a notes sheet"))?;
            i.merge(&s.constants, s.notes.as_deref());
            Ok(())
        })?;
        Ok((n, notes))
    }

    /// Imports a file into an existing data table at a position.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Io`] if reading the file fails, or propagates errors
    /// from [`Session::edit_table`] and [`Session::merge_info_sections`].
    pub fn import_into(
        &mut self,
        id: SheetId,
        path: &Path,
        row: usize,
        col: usize,
        opts: &variance_io::import::ImportOptions,
    ) -> EngineResult<()> {
        let grid = variance_io::import::read_grid(path, opts)?;
        let (grid, _) = variance_io::import::filter_grid(grid, opts);
        let sections = variance_io::import::read_info_sections(path, opts)?;
        self.edit_table(id, "Import", |t| variance_io::import::insert_into(t, &grid, row, col))?;
        if !sections.is_empty() {
            self.merge_info_sections(id, opts.info_sheet, &sections)?;
        }
        Ok(())
    }
}

/// Graphs plotting a data table directly (not one of its analyses).
fn graphs_of_table(p: &Project, table: SheetId) -> Vec<SheetId> {
    p.sheets
        .iter()
        .filter(|s| s.as_graph().is_some_and(|g| g.source == table && g.source_output.is_none()))
        .map(|s| s.id)
        .collect()
}

/// After the data sets of `table` were inserted, deleted or appended, updates what refers
/// to them by position: `map` gives the new index of each former data set (`None` when it
/// was deleted), `added` the indices of the new ones. Graphs that showed every former data
/// set show the new ones as well; analysing "all data sets" needs no change.
fn follow_dataset_change(
    p: &mut Project,
    table: SheetId,
    before: usize,
    map: &dyn Fn(usize) -> Option<usize>,
    added: std::ops::Range<usize>,
) {
    use variance_core::ParamValue;
    for s in &mut p.sheets {
        match &mut s.content {
            SheetContent::Graph(g) => {
                let primary = g.source == table && g.source_output.is_none();
                let mut shown: Vec<usize> = g
                    .datasets
                    .iter()
                    .filter(|d| primary && d.source.is_none())
                    .map(|d| d.dataset)
                    .collect();
                shown.sort_unstable();
                shown.dedup();
                let had_all = primary && shown == (0..before).collect::<Vec<_>>();
                g.datasets.retain_mut(|d| {
                    let from_table = match d.source {
                        Some(id) => id == table && d.source_output.is_none(),
                        None => primary,
                    };
                    if !from_table {
                        return true;
                    }
                    match map(d.dataset) {
                        Some(n) => {
                            d.dataset = n;
                            true
                        }
                        None => false,
                    }
                });
                if had_all {
                    for n in added.clone() {
                        let at = g
                            .datasets
                            .iter()
                            .position(|d| d.source.is_none() && d.dataset > n)
                            .unwrap_or(g.datasets.len());
                        let plotted = g.plotted(n, n);
                        g.datasets.insert(at, plotted);
                    }
                }
                if primary {
                    let b = &mut g.bubble;
                    b.x = map(b.x).unwrap_or(0);
                    b.y = map(b.y).unwrap_or(0);
                    for slot in [&mut b.color, &mut b.size, &mut b.label] {
                        *slot = slot.and_then(map);
                    }
                }
            }
            SheetContent::Results(r) if r.input == table && r.input_output.is_none() => {
                if !r.datasets.is_empty() {
                    r.datasets = r.datasets.iter().filter_map(|&d| map(d)).collect();
                }
                // Parameters that designate data sets (variables of multiple regressions,
                // PCA, clustering…).
                if let Some(def) = variance_analysis::find(&r.analysis) {
                    for spec in (def.params)() {
                        match spec.kind {
                            variance_analysis::spec::ParamKind::Dataset(_) => {
                                if let Some(ParamValue::Number(v)) = r.params.0.get_mut(spec.key)
                                    && *v >= 0.0
                                {
                                    *v = map(*v as usize).unwrap_or(0) as f64;
                                }
                            }
                            variance_analysis::spec::ParamKind::Datasets => {
                                if let Some(ParamValue::Numbers(v)) = r.params.0.get_mut(spec.key) {
                                    *v = v
                                        .iter()
                                        .filter(|x| **x >= 0.0)
                                        .filter_map(|x| map(*x as usize).map(|n| n as f64))
                                        .collect();
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
