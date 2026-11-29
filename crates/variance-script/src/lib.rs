//! # variance-script
//!
//! The automation language of Variance (`.vrs` files, also stored inside projects).
//! It is line oriented and case-insensitive:
//!
//! ```text
//! // Save every graph of the project as a 300 dpi PNG named after its sheet
//! SetPath "C:\figures"
//! GoTo G 1
//! ForEachSheet
//!   ExportPNG "%S", 300
//! Next
//! ```
//!
//! The interpreter ([`run`]) is independent of the application: every action is delegated
//! to a [`ScriptHost`], implemented by the engine (and by a mock in the tests).

mod interp;
mod parser;

pub use interp::{OutputKind, ScriptReport, run};
pub use parser::{Stmt, parse};

use std::path::Path;
use thiserror::Error;

/// Script error with its line number.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("line {line}: {message}")]
pub struct ScriptError {
    /// 1-based line.
    pub line: usize,
    /// Message.
    pub message: String,
}

impl ScriptError {
    /// Creates a script error at the 1-based `line`.
    pub(crate) fn new(line: usize, message: impl Into<String>) -> Self {
        Self { line, message: message.into() }
    }
}

/// Error returned by a [`ScriptHost`] operation (message shown to the user).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct HostError(pub String);

impl HostError {
    /// Creates a host error with the given message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl From<String> for HostError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<&str> for HostError {
    fn from(message: &str) -> Self {
        Self(message.to_string())
    }
}

/// Result alias of host operations (error messages are shown to the user).
pub type HostResult<T> = Result<T, HostError>;

/// Operations the interpreter needs from the application.
pub trait ScriptHost {
    /// Activates a sheet: `section` is D, I, R, G or L; `sheet` a 1-based index or a name.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the section is unknown or no matching sheet exists.
    fn goto(&mut self, section: char, sheet: &str) -> HostResult<()>;
    /// Activates the next sheet of the current section.
    ///
    /// # Errors
    ///
    /// [`HostError`] if there is no active sheet or no following sheet in its section.
    fn goto_next(&mut self) -> HostResult<()>;
    /// Name of the active sheet.
    fn current_sheet_name(&self) -> String;
    /// Number of sheets in a section.
    fn sheet_count(&self, section: char) -> usize;
    /// Value of a cell of the active sheet (results: first tab, 1-based row/column; data
    /// tables: 1-based row, data set column and subcolumn).
    fn value_at(&self, row: usize, col: usize, subcol: usize) -> Option<String>;
    /// Whole active table as rows of text (for `WSheet`/`WBlock`).
    fn sheet_rows(&self) -> Vec<Vec<String>>;
    /// Re-simulates the active simulation (new random numbers).
    ///
    /// # Errors
    ///
    /// [`HostError`] if there is no active sheet or it cannot be regenerated.
    fn regenerate(&mut self) -> HostResult<()>;
    /// Recalculates every analysis.
    ///
    /// # Errors
    ///
    /// [`HostError`] if recalculation fails.
    fn recalc_all(&mut self) -> HostResult<()>;
    /// Imports a file into the active data table at a 1-based position.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table or reading the file fails.
    fn import(&mut self, file: &Path, row: usize, col: usize) -> HostResult<()>;
    /// Imports a file like [`ScriptHost::import`] and links the table to it: the data are
    /// imported again when the file changes.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table or reading the file fails.
    fn import_link(&mut self, file: &Path, row: usize, col: usize) -> HostResult<()> {
        self.import(file, row, col)
    }
    /// Clears the active data table (or one cell when a position is given).
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table.
    fn clear_table(&mut self, cell: Option<(usize, usize, usize)>) -> HostResult<()>;
    /// Sets the number of replicate subcolumns of the active data table.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table or cannot be edited.
    fn set_y_replicates(&mut self, n: usize) -> HostResult<()>;
    /// Inserts tab/comma separated data into the active data table.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table.
    fn insert_data(&mut self, text: &str, row: usize, col: usize) -> HostResult<()>;
    /// Removes all data sets of the active data table.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table.
    fn delete_all_data_sets(&mut self) -> HostResult<()>;
    /// Duplicates the active data table (optionally empty).
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a data table or duplication fails.
    fn duplicate_data_table(&mut self, clear: bool) -> HostResult<()>;
    /// Duplicates the family of the active sheet.
    ///
    /// # Errors
    ///
    /// [`HostError`] if there is no active sheet or duplication fails.
    fn duplicate_family(&mut self, prefix: &str, clear: bool) -> HostResult<()>;
    /// Exports the active graph or layout.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a graph or layout, the format is unknown, or
    /// writing the file fails.
    fn export_graph(&mut self, file: &Path, format: &str, dpi: Option<f32>) -> HostResult<()>;
    /// Exports every graph, one PDF file per graph (`name_01.pdf`, `name_02.pdf`…).
    ///
    /// # Errors
    ///
    /// [`HostError`] if the format is unknown or exporting any graph fails.
    fn export_all(&mut self, file: &Path, format: &str) -> HostResult<()>;
    /// Exports the active table (or all tables).
    ///
    /// # Errors
    ///
    /// [`HostError`] if there is no active table or writing the file fails.
    fn export_table(&mut self, file: &Path, all: bool) -> HostResult<()>;
    /// Sets axis limits of the active graph (`axis` = X, Y or Y2).
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a graph or cannot be edited.
    fn set_axis_limits(
        &mut self,
        axis: &str,
        min: f64,
        max: f64,
        interval: Option<f64>,
    ) -> HostResult<()>;
    /// Sets an axis title of the active graph.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a graph or cannot be edited.
    fn set_axis_title(&mut self, axis: &str, title: &str) -> HostResult<()>;
    /// Sets the title of the active graph.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a graph or cannot be edited.
    fn set_graph_title(&mut self, title: &str) -> HostResult<()>;
    /// Applies a color scheme to the active graph.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the active sheet is not a graph or the scheme name is unknown.
    fn apply_color_scheme(&mut self, name: &str) -> HostResult<()>;
    /// Creates a layout of graphs.
    ///
    /// # Errors
    ///
    /// [`HostError`] if creating the layout fails.
    fn create_layout(
        &mut self,
        rows: usize,
        cols: usize,
        landscape: bool,
        first: usize,
        count: Option<usize>,
    ) -> HostResult<()>;
    /// Renames the active sheet.
    ///
    /// # Errors
    ///
    /// [`HostError`] if there is no active sheet or the new name is rejected.
    fn set_sheet_title(&mut self, name: &str) -> HostResult<()>;
    /// Sets an info constant (by name or 1-based row).
    ///
    /// # Errors
    ///
    /// [`HostError`] if creating or editing the info sheet fails.
    fn set_info(&mut self, key: &str, value: &str) -> HostResult<()>;
    /// Saves the project.
    ///
    /// # Errors
    ///
    /// [`HostError`] if saving fails or no path is known.
    fn save(&mut self, file: Option<&Path>) -> HostResult<()>;
    /// Opens a project.
    ///
    /// # Errors
    ///
    /// [`HostError`] if the file cannot be opened or parsed.
    fn open(&mut self, file: &Path) -> HostResult<()>;
    /// Closes the project.
    ///
    /// # Errors
    ///
    /// [`HostError`] if closing fails.
    fn close(&mut self) -> HostResult<()>;
    /// Creates a data table holding a script output table.
    ///
    /// # Errors
    ///
    /// [`HostError`] if creating or replacing the table fails.
    fn add_output_table(
        &mut self,
        name: &str,
        titles: &[String],
        rows: &[Vec<String>],
        replace_index: Option<usize>,
    ) -> HostResult<()>;
    /// Writes a text file.
    ///
    /// # Errors
    ///
    /// [`HostError`] if writing the file fails.
    fn write_file(&mut self, file: &Path, content: &str) -> HostResult<()>;
    /// Lists files matching a pattern (`*.txt`) in a folder.
    fn list_files(&self, folder: &Path, pattern: &str) -> Vec<std::path::PathBuf>;
    /// Message for the script log.
    fn log(&mut self, message: &str);
    /// Prints the active sheet (`Print`).
    ///
    /// # Errors
    ///
    /// [`HostError`] if printing is unavailable in this host or fails.
    fn print_current(&mut self) -> HostResult<()> {
        Err("Print is not available in this host".into())
    }
    /// Sends the active sheet to Word (`true`) or PowerPoint (`SendToWord`, `SendToPP`).
    ///
    /// # Errors
    ///
    /// [`HostError`] if Office export is unavailable in this host or fails.
    fn send_to_office(&mut self, word: bool) -> HostResult<()> {
        let _ = word;
        Err("Office documents are not available in this host".into())
    }
}
