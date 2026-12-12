//! Sessions: a project plus undo history, preferences and the active sheet.

mod analyses;
mod demo;
mod export;
mod files;
mod graphs;
mod sheets;
mod tables;

pub(crate) use analyses::short_name;
pub use export::{TableExportFormat, TableExportOptions};
pub use sheets::{BatchGraphItem, GraphRecommendation, recommend_graph, recommend_graph_for_kind};

use std::path::{Path, PathBuf};
use std::time::Duration;
use thiserror::Error;
use variance_core::prefs::Preferences;
use variance_core::table::{TableKind, XFormat, YFormat};
use variance_core::undo::{Transaction, UndoStack};
use variance_core::{Project, SheetId, SheetKind};
use variance_render::RenderOptions;
use web_time::Instant;

/// Engine errors (messages are shown to the user).
#[derive(Debug, Error)]
pub enum EngineError {
    /// Model error.
    #[error(transparent)]
    Core(#[from] variance_core::CoreError),
    /// File error.
    #[error(transparent)]
    Io(#[from] variance_io::IoError),
    /// Export error.
    #[error(transparent)]
    Export(#[from] variance_render::ExportError),
    /// Other error.
    #[error("{0}")]
    Other(String),
}

impl From<std::io::Error> for EngineError {
    fn from(e: std::io::Error) -> Self {
        EngineError::Io(variance_io::IoError::Io(e))
    }
}

/// Result alias.
pub type EngineResult<T> = Result<T, EngineError>;

/// Builds an [`EngineError::Other`] from a message.
pub(crate) fn other(msg: impl Into<String>) -> EngineError {
    EngineError::Other(msg.into())
}

/// Options of a new data table.
#[derive(Debug, Clone)]
pub struct NewTable {
    /// Table type.
    pub kind: TableKind,
    /// Y entry format.
    pub y_format: YFormat,
    /// Replicates (subcolumns) per data set.
    pub replicates: usize,
    /// X format.
    pub x_format: XFormat,
    /// Number of data sets.
    pub datasets: usize,
    /// Number of rows.
    pub rows: usize,
    /// Also create a graph.
    pub with_graph: bool,
    /// Fill with sample data (index of the sample, see [`crate::samples`]).
    pub sample: Option<usize>,
}

impl NewTable {
    /// Default options for a table type.
    pub fn of(kind: TableKind) -> Self {
        let (datasets, replicates) = match kind {
            TableKind::XY | TableKind::Column => (3, 1),
            TableKind::Grouped => (3, 3),
            TableKind::Contingency | TableKind::Survival => (2, 1),
            TableKind::PartsOfWhole => (1, 1),
            TableKind::MultipleVariables => (5, 1),
            TableKind::Nested => (2, 3),
        };
        Self {
            kind,
            y_format: YFormat::Replicates,
            replicates,
            x_format: XFormat::Numbers,
            datasets,
            rows: 30,
            with_graph: true,
            sample: None,
        }
    }
}

/// When the scripts stored in a project run automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptTrigger {
    /// Right after the project is opened.
    Open,
    /// Right before the project is closed.
    Close,
}

/// An open project with its editing state.
pub struct Session {
    /// The project.
    pub project: Project,
    /// File path (None for an unsaved project).
    pub path: Option<PathBuf>,
    /// Unsaved changes.
    pub dirty: bool,
    /// Undo history.
    pub undo: UndoStack,
    /// Preferences.
    pub prefs: Preferences,
    /// Active sheet.
    pub current: Option<SheetId>,
    /// Rendering options.
    pub render_options: RenderOptions,
    /// Messages for the status bar / log.
    pub messages: Vec<String>,
    pub(super) seed_counter: u64,
    /// Label, sheets and time of the last edit that may absorb the next one.
    last_edit: Option<(String, Vec<SheetId>, Instant)>,
}

/// Successive edits with the same label on the same sheets closer than this in time form
/// a single undo step (typing in a text field, dragging a slider, repeated resizing).
const COALESCE_WINDOW: Duration = Duration::from_millis(1500);

impl Default for Session {
    fn default() -> Self {
        Self::new(Preferences::default())
    }
}

impl Session {
    /// New empty session.
    pub fn new(prefs: Preferences) -> Self {
        let render_options = RenderOptions { true_minus: prefs.true_minus };
        Self {
            project: Project::new(),
            path: None,
            dirty: false,
            undo: UndoStack::default(),
            prefs,
            current: None,
            render_options,
            messages: Vec::new(),
            seed_counter: variance_stats::random::Rng::seed_from_time(),
            last_edit: None,
        }
    }

    /// Display title ("Untitled" or the file name, with a star when modified).
    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or_else(|| "Untitled".to_string(), |n| n.to_string_lossy().to_string());
        format!("{}{}", name, if self.dirty { " *" } else { "" })
    }

    /// Sheets of a section in navigator order.
    pub fn sheets(&self, kind: SheetKind) -> Vec<SheetId> {
        self.project.sheets_of(kind)
    }

    /// Runs `f` as one undoable operation touching the given sheets, then recalculates the
    /// analyses that depend on them.
    ///
    /// # Errors
    ///
    /// Propagates any [`EngineError`] returned by `f`.
    pub fn modify<R>(
        &mut self,
        label: &str,
        ids: &[SheetId],
        f: impl FnOnce(&mut Project) -> EngineResult<R>,
    ) -> EngineResult<R> {
        self.record(label, ids, false, f)
    }

    /// Like [`Session::modify`], but merged into the previous undo step when that step has
    /// the same label and sheets and was recorded less than [`COALESCE_WINDOW`] ago.
    ///
    /// # Errors
    ///
    /// Propagates any [`EngineError`] returned by `f`.
    pub fn modify_coalesced<R>(
        &mut self,
        label: &str,
        ids: &[SheetId],
        f: impl FnOnce(&mut Project) -> EngineResult<R>,
    ) -> EngineResult<R> {
        self.record(label, ids, true, f)
    }

    /// Records `f` as an undo step (coalescing when requested) and recomputes dependent analyses.
    pub(super) fn record<R>(
        &mut self,
        label: &str,
        ids: &[SheetId],
        coalesce: bool,
        f: impl FnOnce(&mut Project) -> EngineResult<R>,
    ) -> EngineResult<R> {
        let out = self.record_only(label, ids, coalesce, f);
        for &id in ids {
            self.recalc_dependents(id);
        }
        out
    }

    /// Changes an analysis (its parameters, its data…) recording the sheets `ids` (the
    /// results sheet `id` among them), then recomputes it and what depends on it, once each
    /// and in that order.
    pub(crate) fn modify_analysis<R>(
        &mut self,
        label: &str,
        id: SheetId,
        ids: &[SheetId],
        f: impl FnOnce(&mut Project) -> EngineResult<R>,
    ) -> EngineResult<R> {
        let out = self.record_only(label, ids, false, f)?;
        self.recalc(id);
        self.recalc_dependents(id);
        Ok(out)
    }

    /// Records an operation as an undo step (without recomputing anything).
    pub(super) fn record_only<R>(
        &mut self,
        label: &str,
        ids: &[SheetId],
        coalesce: bool,
        f: impl FnOnce(&mut Project) -> EngineResult<R>,
    ) -> EngineResult<R> {
        let mut tx = Transaction::begin(&self.project, label);
        for &id in ids {
            tx.touch(&self.project, id);
        }
        let before_ids: Vec<SheetId> = self.project.sheets.iter().map(|s| s.id).collect();
        let out = f(&mut self.project);
        // Record sheets created by the operation.
        for s in &self.project.sheets {
            if !before_ids.contains(&s.id) {
                tx.touch(&Project::default(), s.id);
            }
        }
        if let Some(entry) = tx.commit(&self.project) {
            let now = Instant::now();
            let continues = coalesce
                && self.last_edit.as_ref().is_some_and(|(l, i, t)| {
                    l == label && i == ids && now.duration_since(*t) < COALESCE_WINDOW
                });
            if continues {
                if let Err(entry) = self.undo.merge_into_last(entry) {
                    self.undo.push(entry);
                }
            } else {
                self.undo.push(entry);
            }
            self.last_edit = coalesce.then(|| (label.to_string(), ids.to_vec(), now));
            self.dirty = true;
        }
        out
    }

    /// Mark of the undo history, for [`Session::squash_undo`].
    pub fn undo_mark(&self) -> u64 {
        self.undo.mark()
    }

    /// Makes the operations recorded since `mark` one undo step named `label`.
    pub fn squash_undo(&mut self, mark: u64, label: &str) {
        self.undo.squash(mark, label);
    }

    /// Undoes the last operation.
    pub fn undo(&mut self) -> bool {
        self.last_edit = None;
        let before: Vec<SheetId> = self.project.sheets.iter().map(|s| s.id).collect();
        match self.undo.undo(&mut self.project) {
            Some(ids) => {
                self.show_restored(&before);
                self.after_history(&ids);
                true
            }
            None => false,
        }
    }

    /// After undo or redo: a sheet brought back (a deletion undone) becomes the active one.
    fn show_restored(&mut self, before: &[SheetId]) {
        if let Some(s) = self.project.sheets.iter().find(|s| !before.contains(&s.id)) {
            self.current = Some(s.id);
        }
    }

    /// Redoes the last undone operation.
    pub fn redo(&mut self) -> bool {
        self.last_edit = None;
        let before: Vec<SheetId> = self.project.sheets.iter().map(|s| s.id).collect();
        match self.undo.redo(&mut self.project) {
            Some(ids) => {
                self.show_restored(&before);
                self.after_history(&ids);
                true
            }
            None => false,
        }
    }

    /// Marks the session dirty, recalculates affected results and keeps `current` valid.
    fn after_history(&mut self, ids: &[SheetId]) {
        self.dirty = true;
        for &id in ids {
            if self.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Results) {
                self.recalc(id);
            }
            self.recalc_dependents(id);
        }
        if self.current.is_some_and(|c| self.project.sheet(c).is_none()) {
            self.current = self.project.sheets.first().map(|s| s.id);
        }
    }

    /// Whether the project stores scripts that run automatically when it is opened or
    /// closed. Callers ask the user before running them: a script can modify the project
    /// and write files.
    pub fn has_automatic_scripts(&self) -> bool {
        self.project.scripts.iter().any(|s| s.run_on_open || s.run_on_close)
    }

    /// Runs, in order, the project's scripts flagged for `trigger`, from the project's
    /// folder; returns their combined log (a failing script does not stop the next one).
    pub fn run_automatic_scripts(&mut self, trigger: ScriptTrigger) -> Vec<String> {
        let folder = self
            .path
            .as_ref()
            .and_then(|p| p.parent())
            .map_or_else(crate::system::script_folder, Path::to_path_buf);
        let scripts: Vec<_> = self
            .project
            .scripts
            .iter()
            .filter(|s| match trigger {
                ScriptTrigger::Open => s.run_on_open,
                ScriptTrigger::Close => s.run_on_close,
            })
            .cloned()
            .collect();
        let mut log = Vec::new();
        for script in scripts {
            match crate::script_host::run_script(self, &script.source, &folder) {
                Ok(report) => {
                    log.extend(report.log);
                    log.push(format!("{}: {} command(s)", script.name, report.commands));
                }
                Err(e) => log.push(format!("{}: error: {e}", script.name)),
            }
        }
        log
    }
}

#[cfg(test)]
mod tests;
