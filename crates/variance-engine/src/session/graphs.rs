//! Editing graphs, layouts, info sheets, individual point formats and result exclusions.

use super::{EngineResult, Session, other};
use variance_core::graph::{FormatParts, GraphSpec};
use variance_core::info::InfoSheet;
use variance_core::layout::LayoutSpec;
use variance_core::{Sheet, SheetContent, SheetId};

impl Session {
    /// Applies an edit to a graph (discrete undo step).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a graph, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn edit_graph(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut GraphSpec),
    ) -> EngineResult<()> {
        self.graph_edit(id, label, false, f)
    }

    /// Like [`Session::edit_graph`] for continuous edits (typing in a format field, dragging
    /// a slider): the edits made in a row form one undo step.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a graph, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn edit_graph_live(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut GraphSpec),
    ) -> EngineResult<()> {
        self.graph_edit(id, label, true, f)
    }

    /// Shared implementation of discrete and coalesced graph edits.
    fn graph_edit(
        &mut self,
        id: SheetId,
        label: &str,
        coalesce: bool,
        f: impl FnOnce(&mut GraphSpec),
    ) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("this sheet is locked"));
        }
        self.record(label, &[id], coalesce, |p| {
            let g = p
                .sheet_mut(id)
                .and_then(Sheet::as_graph_mut)
                .ok_or_else(|| other("not a graph"))?;
            f(g);
            Ok(())
        })
    }

    /// Applies an edit to a layout.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a layout, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn edit_layout(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut LayoutSpec),
    ) -> EngineResult<()> {
        self.layout_edit(id, label, false, f)
    }

    /// Continuous edit of a layout (see [`Session::edit_graph_live`]).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a layout, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn edit_layout_live(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut LayoutSpec),
    ) -> EngineResult<()> {
        self.layout_edit(id, label, true, f)
    }

    /// Shared implementation of discrete and coalesced layout edits.
    fn layout_edit(
        &mut self,
        id: SheetId,
        label: &str,
        coalesce: bool,
        f: impl FnOnce(&mut LayoutSpec),
    ) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("this sheet is locked"));
        }
        self.record(label, &[id], coalesce, |p| {
            let l = p
                .sheet_mut(id)
                .and_then(Sheet::as_layout_mut)
                .ok_or_else(|| other("not a layout"))?;
            f(l);
            Ok(())
        })
    }

    /// "Point Style": gives the points `cells` — `(data set, row)` pairs of a data table,
    /// or of output `output` of a results sheet — the color, symbol and size of `look`,
    /// in every graph. A look without any setting reverts them to the format of their
    /// data set.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `sheet` does not exist or is neither a data
    /// table nor a results sheet.
    pub fn format_points(
        &mut self,
        sheet: SheetId,
        output: Option<usize>,
        cells: &[(usize, usize)],
        look: &variance_core::table::PointFormat,
    ) -> EngineResult<()> {
        use variance_core::table::set_point_formats;
        self.modify("Format points", &[sheet], |p| {
            let s = p.sheet_mut(sheet).ok_or_else(|| other("no such sheet"))?;
            match &mut s.content {
                SheetContent::Data(t) => set_point_formats(&mut t.point_formats, cells, look),
                SheetContent::Results(r) => {
                    let o = output.unwrap_or(0);
                    let mut list: Vec<_> = r
                        .point_formats
                        .iter()
                        .filter(|(x, _)| *x == o)
                        .map(|(_, f)| f.clone())
                        .collect();
                    set_point_formats(&mut list, cells, look);
                    r.point_formats.retain(|(x, _)| *x != o);
                    r.point_formats.extend(list.into_iter().map(|f| (o, f)));
                }
                _ => return Err(other("Format Points applies to data tables and results")),
            }
            Ok(())
        })
    }

    /// Excludes the values (data set, row) of output `output` of a results sheet from
    /// the graphs and analyses of that output, or includes them again when they are all
    /// excluded already ("Exclude or Include Values" on results).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `id` is not a results sheet.
    pub fn toggle_results_exclusion(
        &mut self,
        id: SheetId,
        output: usize,
        cells: &[(usize, usize)],
    ) -> EngineResult<bool> {
        let excluded = self.modify("Exclude values", &[id], |p| {
            let r = p
                .sheet_mut(id)
                .and_then(Sheet::as_results_mut)
                .ok_or_else(|| other("not a results sheet"))?;
            let all = cells.iter().all(|&(d, row)| r.excluded.contains(&(output, d, row)));
            if all {
                r.excluded.retain(|x| !cells.iter().any(|&(d, row)| *x == (output, d, row)));
                // Values included again: their cells lose the mark.
                if let Some(out) = r.book.as_mut().and_then(|b| b.outputs.get_mut(output)) {
                    for &(d, row) in cells {
                        for sub in out
                            .table
                            .datasets
                            .get_mut(d)
                            .map(|x| x.subcolumns.as_mut_slice())
                            .unwrap_or_default()
                        {
                            if let Some(c) = sub.get_mut(row) {
                                c.excluded = false;
                            }
                        }
                    }
                }
            } else {
                for &(d, row) in cells {
                    if !r.excluded.contains(&(output, d, row)) {
                        r.excluded.push((output, d, row));
                    }
                }
            }
            r.apply_exclusions();
            Ok(!all)
        })?;
        self.recalc_dependents(id);
        Ok(excluded)
    }

    /// Reverts every point of the source of a graph to the format of its data set.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `graph` is not a graph sheet.
    pub fn clear_point_formats(&mut self, graph: SheetId) -> EngineResult<()> {
        let (source, output) = self
            .project
            .sheet(graph)
            .and_then(Sheet::as_graph)
            .map(|g| (g.source, g.source_output))
            .ok_or_else(|| other("not a graph"))?;
        self.modify("Remove individual formats", &[source], |p| {
            match p.sheet_mut(source).map(|s| &mut s.content) {
                Some(SheetContent::Data(t)) => t.point_formats.clear(),
                Some(SheetContent::Results(r)) => {
                    let o = output.unwrap_or(0);
                    r.point_formats.retain(|(x, _)| *x != o);
                }
                _ => {}
            }
            Ok(())
        })
    }

    /// Applies an edit to an info sheet as an undo step of its own (structural changes:
    /// rows moved, inserted or deleted, format, import).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `id` is not a notes sheet.
    pub fn edit_info_once(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut InfoSheet),
    ) -> EngineResult<()> {
        self.modify(label, &[id], |p| {
            let i = p
                .sheet_mut(id)
                .and_then(Sheet::as_info_mut)
                .ok_or_else(|| other("not a notes sheet"))?;
            f(i);
            Ok(())
        })
    }

    /// Applies an edit to an info sheet (coalesced like [`Session::edit_graph_live`]).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a notes sheet, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn edit_info(
        &mut self,
        id: SheetId,
        label: &str,
        f: impl FnOnce(&mut InfoSheet),
    ) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("this sheet is locked"));
        }
        self.modify_coalesced(label, &[id], |p| {
            let i = p
                .sheet_mut(id)
                .and_then(Sheet::as_info_mut)
                .ok_or_else(|| other("not a notes sheet"))?;
            f(i);
            Ok(())
        })
    }

    /// "Match graphs to an example": copies the format parts selected in `parts` from
    /// `example` to `targets`.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if `example` does not exist, or
    /// [`super::EngineError::Other`] if `example` is not a graph.
    pub fn match_graphs(
        &mut self,
        example: SheetId,
        targets: &[SheetId],
        parts: FormatParts,
    ) -> EngineResult<()> {
        let ex = self
            .project
            .get(example)?
            .as_graph()
            .ok_or_else(|| other("the example must be a graph"))?
            .clone();
        self.modify("Match graphs to an example", targets, |p| {
            for &t in targets {
                if let Some(g) = p.sheet_mut(t).and_then(Sheet::as_graph_mut) {
                    g.apply_format_of(&ex, parts);
                }
            }
            Ok(())
        })
    }

    /// Display list of a graph or layout.
    pub fn render(&self, id: SheetId) -> Option<variance_render::DisplayList> {
        variance_render::render_sheet(&self.project, id, self.render_options)
    }
}
