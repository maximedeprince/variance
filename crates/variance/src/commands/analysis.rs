//! Statistical analysis execution, parameter editing, simulation reruns, and results commands.

use super::Cmd;
use crate::app::App;
use crate::dialogs::{self, Dialog};
use variance_engine::core::style::Highlight;
use variance_engine::core::{SheetId, SheetKind, TableKind};

impl App {
    /// Handles Analyze menu and results-sheet commands; returns `Some(cmd)` if unhandled.
    pub(super) fn exec_analysis(&mut self, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::AnalyzeDialog => {
                self.ui.dialog = Dialog::Analyze(Box::new(dialogs::AnalyzeState::new(self)));
            }
            Cmd::WhichTest => self.ui.dialog = Dialog::WhichTest,
            Cmd::RunAnalysisOn(id, sheet, out, sets) => {
                let mut st = dialogs::ParamsState::new_analysis(&self.session, id, sheet, out);
                if sets.len() == st.datasets.len() && sets.iter().any(|b| *b) {
                    st.datasets = sets;
                }
                self.ui.dialog = Dialog::Params(Box::new(st));
            }
            Cmd::RunAnalysis(id) => self.run_analysis_on_current(id),
            Cmd::ChangeParams => self.open_change_params(),
            Cmd::SimulateAgain => self.run_simulation_again(),
            Cmd::RecalcAll => {
                self.session.recalc_all();
                self.status("All analyses recalculated");
            }
            Cmd::DataAnalyzedDialog => {
                if let Some((r, SheetKind::Results)) = self.current()
                    && let Some(st) = dialogs::DataAnalyzed::new(self, r)
                {
                    self.ui.dialog = Dialog::DataAnalyzed(st);
                }
            }
            Cmd::DecimalFormatDialog => {
                if let Some((r, SheetKind::Results)) = self.current()
                    && let Some(st) = dialogs::DecimalFormat::new(self, r)
                {
                    self.ui.dialog = Dialog::DecimalFormat(st);
                }
            }
            Cmd::ResultsCellColor(h) => self.set_results_cell_color(h),
            other => return Some(other),
        }
        None
    }

    /// The table that an analysis started now would use: that of the active data sheet, the
    /// first output table of the active results, or the source of the active graph. The second
    /// value is the output table of a results sheet.
    pub fn active_table(&self) -> Option<(SheetId, Option<usize>)> {
        let (id, kind) = self.current()?;
        match kind {
            SheetKind::Data => Some((id, None)),
            SheetKind::Results => Some((id, Some(0))),
            SheetKind::Graph => {
                let graph = self.session.project.sheet(id)?.as_graph()?;
                Some((graph.source, graph.source_output))
            }
            _ => None,
        }
    }

    /// Type of [`Self::active_table`]: the analyses that can run now depend on it.
    pub fn active_table_kind(&self) -> Option<TableKind> {
        let (id, output) = self.active_table()?;
        self.session.project.table(id, output).map(|table| table.kind)
    }

    /// Starts parameter configuration for analysis `id` using the active sheet's source table.
    fn run_analysis_on_current(&mut self, id: &'static str) {
        match self.active_table() {
            Some((sid, out)) => {
                self.ui.dialog = Dialog::Params(Box::new(dialogs::ParamsState::new_analysis(
                    &self.session,
                    id,
                    sid,
                    out,
                )));
            }
            None => self.status("Select a data table to analyze"),
        }
    }

    /// Opens the parameter dialog for the active results sheet or a graph's source analysis.
    fn open_change_params(&mut self) {
        let target = match self.current() {
            Some((id, SheetKind::Results)) => Some(id),
            Some((id, SheetKind::Graph)) => {
                self.session.project.sheet(id).and_then(|s| s.as_graph()).and_then(|g| {
                    g.curves.first().map(|c| c.results).or_else(|| {
                        self.session
                            .project
                            .sheet(g.source)
                            .filter(|s| s.kind() == SheetKind::Results)
                            .map(|s| s.id)
                    })
                })
            }
            _ => None,
        };
        match target {
            Some(id) => {
                if let Some(st) = dialogs::ParamsState::edit(&self.session, id) {
                    self.ui.dialog = Dialog::Params(Box::new(st));
                }
            }
            None => self.status(
                "No analysis here: open a results sheet (or a graph of results) to change its \
                 parameters, or analyze these data first",
            ),
        }
    }

    /// Regenerates random draws when the active sheet (or graph source) is a simulation analysis.
    fn run_simulation_again(&mut self) {
        let target = self.current().and_then(|(id, k)| match k {
            SheetKind::Results => Some(id),
            SheetKind::Graph => {
                self.session.project.sheet(id).and_then(|s| s.as_graph()).map(|g| g.source)
            }
            _ => None,
        });
        // Only simulations draw new random numbers: other analyses would just be
        // recalculated identically.
        let simulation = |s: &variance_engine::Session, id: SheetId| {
            s.project.sheet(id).and_then(|s| s.as_results()).is_some_and(|r| {
                variance_engine::analysis::find(&r.analysis)
                    .is_some_and(|d| d.family == variance_engine::analysis::Family::Simulation)
            })
        };
        match target.filter(|id| simulation(&self.session, *id)) {
            Some(id) => {
                let r = self.session.simulate_again(id);
                self.report(r);
            }
            None => {
                self.status("Run Simulation Again applies to the results of a simulation");
            }
        }
    }

    /// Applies or clears a highlight color on the active cell of a results sheet.
    fn set_results_cell_color(&mut self, h: Highlight) {
        if let Some((r, SheetKind::Results)) = self.current() {
            let (tab, (row, col)) = (self.ui.results_tab, self.ui.results_cursor);
            let res = self.session.modify("Cell color", &[r], |p| {
                if let Some(rs) = p.sheet_mut(r).and_then(|s| s.as_results_mut()) {
                    rs.highlights.retain(|x| (x.0, x.1, x.2) != (tab, row, col));
                    if h != Highlight::None {
                        rs.highlights.push((tab, row, col, h));
                    }
                }
                Ok(())
            });
            if let Err(e) = res {
                self.status(e.to_string());
            }
        }
    }
}
