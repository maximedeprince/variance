//! Commands triggered by menus, toolbar buttons and keyboard shortcuts.
//!
//! Execution is dispatched by domain across submodules ([`file`], [`edit`], [`view`], [`insert`],
//! [`analysis`], and [`format`]) so every command handler stays short and focused.

mod analysis;
mod edit;
mod file;
mod format;
mod insert;
mod view;

pub use file::examples_folder;

use crate::app::App;
use crate::dialogs::Dialog;
use eframe::egui;
use std::path::PathBuf;
use variance_engine::core::graph::{Annotation, GraphKind};
use variance_engine::core::style::Highlight;
use variance_engine::core::{SheetId, SheetKind};

/// A user command.
#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    // File
    /// Starts a new blank project, prompting if the current project has unsaved edits.
    NewProject,
    /// Opens the Start / New Table dialog.
    NewTableDialog,
    /// Prompts for a project file to open.
    Open,
    /// Opens a specific project file path.
    OpenPath(PathBuf),
    /// Opens a local document after confirming its path.
    OpenConfirmedDocument(PathBuf),
    /// Opens the exact attachment that was shown in the confirmation dialog.
    OpenConfirmedAttachment(variance_engine::core::project::Attachment),
    /// Saves the current project (or prompts for a path when unnamed).
    Save,
    /// Prompts for a new path and saves the project.
    SaveAs,
    /// Prompts for a path and saves the project as a template (`.vart`).
    SaveTemplate,
    /// Prompts for a data file to import into a table.
    Import,
    /// Exports the active sheet (graph, layout, table, results, or notes).
    Export,
    /// Prompts for a file path and exports the active data or results table.
    ExportTable,
    /// Exports the data and an R script that redoes the analysis of the results sheet.
    CheckInR,
    /// Exports the data and a Python (`NumPy` / `SciPy`) script that redoes the analysis.
    CheckInPython,
    /// Copies a manuscript-ready Methods paragraph describing the active results sheet.
    CopyMethods,
    /// Exports all graphs (and linked layouts) to PDF files in a chosen folder.
    ExportAllGraphs,
    /// Opens the script editor dialog.
    ScriptEditor,
    /// Closes the application, prompting if the project has unsaved edits.
    Quit,
    // Edit
    /// Undoes the most recent edit.
    Undo,
    /// Redoes the most recently undone edit.
    Redo,
    /// Copies the current selection to the clipboard.
    Copy,
    /// Cuts the current selection to the clipboard.
    Cut,
    /// Pastes clipboard contents into the active sheet.
    Paste,
    /// Pastes clipboard contents transposed into the active table or notes sheet.
    PasteTranspose,
    /// Selects all cells, objects, or rows in the active sheet.
    SelectAll,
    /// Selects the active column of a data table.
    SelectColumn,
    /// Selects the active row of a data table.
    SelectRow,
    /// Sorts rows of the active data table by X values.
    SortByX,
    /// Sorts rows of the active data table alphabetically by row title.
    SortByRowTitle,
    /// Reverses the row order of the active data table.
    ReverseRows,
    /// Toggles exclusion of selected values in a data or results output table.
    ExcludeValues,
    /// Clears the selected cells or deletes the selected graph/layout elements.
    ClearCells,
    /// Inserts blank rows at the cursor in the active data table.
    InsertRows,
    /// Deletes the selected rows from the active data table.
    DeleteRows,
    /// Inserts a new data set column at the cursor in the active data table.
    InsertDataSet,
    /// Deletes the data set under the cursor in the active data table.
    DeleteDataSet,
    /// Applies a highlight color to the selected data table cells.
    CellColor(Highlight),
    /// Prompts to delete the active sheet or selected navigator sheets.
    DeleteSheet,
    /// Opens the rename dialog for the active sheet.
    RenameSheet,
    /// Toggles read-only locking on the active sheet.
    FreezeSheet,
    /// Applies a navigator highlight color to the selected sheet(s).
    Highlight(Highlight),
    /// Opens the Preferences dialog.
    Preferences,
    /// Opens the Find dialog.
    Find,
    /// Opens the keyboard-first Command Palette (`Ctrl+K`).
    CommandPalette,
    // View
    /// Increases canvas zoom by 25%.
    ZoomIn,
    /// Decreases canvas zoom by 25%.
    ZoomOut,
    /// Sets canvas zoom to a specific factor.
    Zoom(f32),
    /// Toggles the left navigator panel.
    ToggleNavigator,
    /// Toggles the right inspector panel and persists the choice.
    ToggleInspector,
    /// Toggles the top ribbon toolbar.
    ToggleToolbar,
    /// Toggles the bottom status bar.
    ToggleStatus,
    /// Navigates to the first sheet in section `SheetKind`.
    GotoSection(SheetKind),
    /// Navigates to sheet `SheetId`.
    Goto(SheetId),
    /// Navigates to the previous sheet in project order.
    PrevSheet,
    /// Navigates to the next sheet in project order.
    NextSheet,
    // Insert
    /// Creates a new info/notes sheet.
    NewInfo,
    /// Opens the New Graph dialog for the active table or results.
    NewGraph,
    /// Opens the Create Graphs dialog to plot selected tables at once.
    BatchGraphsDialog,
    /// Opens the New Layout dialog.
    NewLayoutDialog,
    /// Rearranges the graphs of the current layout.
    ArrangeLayoutDialog,
    /// Duplicates the active sheet.
    DuplicateSheet,
    /// Duplicates the active sheet together with all linked sheets.
    DuplicateLinkedSheets,
    /// The family with emptied data tables ("Copy linked sheets with an empty table").
    CopyLinkedSheets,
    /// Repeat Analyses and Graphs from Another Table: the analyses and graphs of another table, on this one.
    RepeatOnTable,
    /// Opens the Create Series dialog for the active data table.
    CreateSeries,
    /// Adds or edits pairwise significance brackets on the active graph.
    Pairwise,
    /// Adds or edits compact letter display annotations on the active graph.
    Letters,
    /// Adds or edits a number-at-risk table below a survival graph.
    RiskTable,
    /// Activates the text drawing tool (or places a text object directly).
    AddText,
    /// Activates the line drawing tool (or places a line directly).
    AddLine,
    /// Activates the arrow drawing tool (or places an arrow directly).
    AddArrow,
    /// Activates the rectangle drawing tool (or places a rectangle directly).
    AddRect,
    /// Activates the ellipse drawing tool (or places an ellipse directly).
    AddEllipse,
    /// Activates the arc drawing tool (or places an arc directly).
    AddArc,
    /// Activates the labeled-line drawing tool (or places one directly).
    AddLineText,
    // Analyze
    /// Opens the Analyze Data dialog.
    AnalyzeDialog,
    /// Opens the questions that lead to the right analysis.
    WhichTest,
    /// Opens analysis parameter setup for the named analysis on the active sheet.
    RunAnalysis(&'static str),
    /// Analysis of chosen data: input sheet, output table of results, data sets analysed.
    RunAnalysisOn(&'static str, SheetId, Option<usize>, Vec<bool>),
    /// Opens parameters for the active results sheet or a graph's fitted analysis.
    ChangeParams,
    /// Re-runs a simulation analysis with fresh random draws.
    SimulateAgain,
    /// Recalculates every analysis in the project.
    RecalcAll,
    // Change
    /// Opens the Format Graph dialog for the active graph.
    FormatGraph,
    /// Format Graph opened on one of its parts (an axis, a data set, the legend…).
    FormatGraphAt(crate::views::graph::FormatFocus),
    /// Change Graph Type dialog (pictures of the graph types).
    ChangeGraphTypeDialog,
    /// Format Axes dialog, on one of its tabs.
    FormatAxes(Option<crate::format::axes::AxesTab>),
    /// Format Object dialog of the selected drawing, picture or text.
    FormatObject,
    /// Opens the Format Table dialog for the active data table.
    FormatTable,
    /// Switches the active graph directly to `GraphKind`.
    GraphType(GraphKind),
    /// Applies a named color scheme to the active graph.
    ColorScheme(String),
    /// Cycles through built-in color schemes by `delta`.
    CycleScheme(i32),
    /// Scales the active graph dimensions by a factor.
    ResizeGraph(f32),
    /// Opens the Match Graphs dialog.
    MatchGraphs,
    /// Toggles portrait/landscape orientation on the active layout.
    Landscape,
    // Arrange
    /// Operation on the selected objects.
    Object(crate::objects::ObjectOp),
    /// Opens the Position and Size dialog for the selected object.
    PositionDialog,
    // Family
    /// Prompts to delete the active sheet and all linked sheets.
    DeleteLinkedSheets,
    /// Immediately deletes the given sheet IDs (confirmed callback).
    DeleteSheetsNow(Vec<SheetId>),
    /// Opens the thumbnail gallery for the active sheet's linked family.
    LinkedSheetsGallery,
    /// Applies a highlight color tag to every sheet linked to the active sheet.
    TagLinkedSheets(Highlight),
    /// Saves the active sheet's linked family as a standalone project.
    SaveLinkedSheets,
    /// Saves the active sheet's linked family as a reusable method template.
    SaveLinkedSheetsMethod,
    /// Opens the Print dialog pre-selected for the linked family.
    PrintLinkedSheets,
    /// Starts an e-mail draft attaching the linked family.
    MailLinkedSheets,
    /// Exports all layouts in the project (or linked family) to PDF files.
    ExportAllLayouts,
    // File (more)
    /// Alias closing the active project.
    CloseAll,
    /// Closes the project (asking to save its changes) and shows the start page.
    CloseProject,
    /// Saves a copy of the project without changing the current file path.
    SaveCopy,
    /// Renames the project file on disk.
    RenameFile,
    /// Saves the project into the user examples folder as a template.
    SaveExample,
    /// Merges sheets from another project file into the current project.
    Merge,
    /// Opens the Print dialog.
    Print,
    /// The Print dialog, ready to save a PDF.
    PrintToPdf,
    /// Opens the operating system printer setup dialog.
    PrinterSetup,
    /// Exports the current sheet to Word (`.docx`).
    SendToWord,
    /// Exports the current sheet to PowerPoint (`.pptx`).
    SendToPowerPoint,
    /// Copies the whole sheet to the clipboard, in the form other programs paste best.
    CopySheet,
    /// Starts an e-mail draft attaching the active sheet.
    MailSheet,
    /// Starts an e-mail draft attaching the whole project.
    MailProject,
    /// Checks compatibility of the project with the XML exchange format.
    CheckCompatibility,
    /// Picks a script file from disk and opens it in the script editor.
    OpenScriptFile,
    /// Registers `.var` and `.vart` file associations with the OS.
    RegisterExtension,
    /// Opens an automatic backup as an unsaved project.
    Recover(PathBuf),
    // Edit (more)
    /// Opens the Paste Special dialog for the active data table.
    PasteSpecial,
    /// Opens the Insert rows/data sets dialog.
    InsertDialog,
    /// Opens the Delete rows/data sets dialog.
    DeleteDialog,
    /// Opens the Reorder Sheets dialog.
    ReorderSheets,
    /// Opens the external data Links dialog.
    Links,
    // View (more)
    /// Fits the active graph or layout to the central viewport.
    ZoomFit,
    /// Toggles canvas rulers.
    ToggleRulers,
    /// Toggles canvas alignment grids.
    ToggleGrids,
    /// Toggles visibility of the row-title column in data tables.
    ToggleRowTitles,
    /// Toggles the thumbnail gallery for the active section.
    Gallery,
    /// Clears all suppressed alert flags in preferences.
    RestoreAlerts,
    /// Switches the results sheet to tab index `usize`.
    GotoResultsTab(usize),
    /// Moves to the next (`+1`) or previous (`-1`) results tab.
    NextResultsTab(i32),
    /// Sets the central split-view layout mode.
    Split(crate::app::SplitMode),
    // Insert (more)
    /// Opens the New Table dialog with automatic graph creation unchecked.
    NewTableNoGraph,
    /// Activates the framed text box tool (or places a text box directly).
    AddTextBox,
    /// Opens the Insert Embedded Table dialog on a graph or layout.
    EmbeddedTableDialog,
    /// Opens the special character palette for `CharSet`.
    CharMap(crate::dialogs::CharSet),
    /// Opens the Insert Info Constant dialog on a graph or layout.
    InsertConstantDialog,
    /// Opens the Place Graphs on Layout dialog.
    PlaceGraphDialog,
    /// Adds a floating sticky note of color `Highlight` on the active sheet.
    FloatingNote(Highlight),
    /// Opens the Attachments and Voice Memos dialog.
    AttachFile,
    /// The equations saved in the project.
    EquationsDialog,
    /// Prompts for a picture file and inserts it onto the active graph or layout.
    ImportPicture,
    // Format Points
    /// Opens the Format Points dialog for selected table or results cells.
    FormatPointsDialog,
    // Appearance
    /// Switches the application color theme and persists preferences.
    SetTheme(variance_engine::core::prefs::Theme),
    /// Switches the user interface language and persists preferences.
    SetLanguage(variance_engine::core::prefs::Language),
    // Info sheets
    /// Prompts for a text file and imports constants and notes into the active info sheet.
    ImportNotes,
    /// Opens the Notes Font dialog for the active info sheet.
    NotesFontDialog,
    /// Opens the Notes Paragraph Format dialog for the active info sheet.
    NotesFormatDialog,
    /// Opens the Attach Info Sheet to a Table dialog.
    LinkInfoDialog,
    /// Applies a rich-text markup tag to the active info sheet notes selection.
    NotesMark(crate::views::info::NotesMark),
    // Change (more)
    /// Opens the Decimal Places dialog for the active data or results sheet.
    NumberFormatDialog,
    /// Opens the Column Width dialog for data tables.
    ColumnWidthDialog,
    /// Adjusts font size by `f32` points on the active selection or sheet.
    FontSize(f32),
    /// Opens the Column Names dialog for the active data table.
    ColumnTitlesDialog,
    /// Appends one replicate subcolumn to the active data table.
    OneMoreSubcolumn,
    /// Opens the Data Sets on Graph dialog for the active graph.
    DataSetsDialog,
    /// Reverses the drawing order of data sets on the active graph.
    ReverseDataSets,
    /// Toggles reverse legend ordering on the active graph.
    ReverseLegend,
    /// Toggles reversed row order on the active graph.
    ReverseGraphRows,
    /// Transposes rows and columns plotted by the active graph.
    TransposeGraph,
    /// Toggles vertical/horizontal orientation on the active graph.
    RotateBars,
    /// Opens the Background Color dialog for the active graph or layout.
    BackgroundColor,
    /// Opens the Plot Area Color dialog for the active graph.
    PlotAreaColor,
    /// Opens the Define Color Scheme dialog.
    DefineColorScheme,
    /// Opens the Resize Graph dialog.
    ResizeDialog,
    /// Toggles numeric value labels on bar graphs.
    ToggleBarLabels,
    /// Toggles the `Y = X` identity reference line on XY graphs.
    ToggleIdentityLine,
    /// Opens the Page Size dialog for the active layout.
    PageSizeDialog,
    /// Opens the Data Analyzed dialog for the active results sheet.
    DataAnalyzedDialog,
    /// Opens the Results Decimal Format dialog.
    DecimalFormatDialog,
    /// Sets a cell highlight color on the active results sheet cell.
    ResultsCellColor(Highlight),
    // Tools and help (more)
    /// Opens the statistical calculators dialog.
    Calculators,
    /// Opens the built-in user or statistics guide.
    Guide(crate::dialogs::Guide),
    // Navigator
    /// Expands (`true`) or collapses (`false`) all navigator section folders.
    ExpandFolders(bool),
    /// Toggles the combined family/section navigator view.
    ToggleCombinedFolder,
    // Help
    /// Opens the main User Guide.
    Help,
    /// Opens the Keyboard Shortcuts reference dialog.
    Shortcuts,
    /// Opens the About Variance dialog.
    About,
    /// Checks GitHub Releases for a newer version of Variance (opt-in).
    CheckUpdates,
    /// Replaces the project by the demonstration project.
    DemoProject,
    /// The user allowed the automatic scripts of the project just opened.
    AllowProjectScripts,
}

impl App {
    /// Returns the active sheet ID if it is a data table.
    pub(super) fn current_table(&self) -> Option<SheetId> {
        self.current().filter(|(_, k)| *k == SheetKind::Data).map(|(i, _)| i)
    }

    /// Returns the active sheet ID if it is a graph.
    pub(super) fn current_graph(&self) -> Option<SheetId> {
        self.current().filter(|(_, k)| *k == SheetKind::Graph).map(|(i, _)| i)
    }

    /// Returns all sheets linked to the current sheet, preserving project order.
    pub(crate) fn linked_sheets(&self) -> Vec<SheetId> {
        let Some(id) = self.session.current else { return Vec::new() };
        let fam = self.session.project.family(id);
        self.session.project.sheets.iter().filter(|s| fam.contains(&s.id)).map(|s| s.id).collect()
    }

    /// Unwraps an engine result, displaying an error dialog on failure.
    pub(crate) fn report<T>(&mut self, r: Result<T, variance_engine::EngineError>) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                self.ui.dialog = Dialog::Message("Variance".into(), e.to_string());
                None
            }
        }
    }

    /// Reports an engine result to the status bar on success or a modal dialog on error.
    pub(super) fn done<T>(
        &mut self,
        r: Result<T, variance_engine::EngineError>,
        ok: impl FnOnce(T) -> String,
    ) {
        match r {
            Ok(v) => {
                let msg = ok(v);
                self.status(msg);
            }
            Err(e) => self.ui.dialog = Dialog::Message("Variance".into(), e.to_string()),
        }
    }

    /// Applies an undoable edit to the active graph, or reports status when none is selected.
    pub(super) fn edit_current_graph(
        &mut self,
        label: &str,
        f: impl FnOnce(&mut variance_engine::core::GraphSpec),
    ) {
        match self.current() {
            Some((g, SheetKind::Graph)) => {
                if let Err(e) = self.session.edit_graph(g, label, f) {
                    self.status(e.to_string());
                }
            }
            _ => self.status("Select a graph first"),
        }
    }

    /// Appends an annotation object to a graph or layout sheet as one undo step.
    pub(super) fn push_annotation(
        &mut self,
        id: SheetId,
        kind: SheetKind,
        a: Annotation,
        label: &str,
    ) {
        let r = match kind {
            SheetKind::Graph => self.session.edit_graph(id, label, |g| g.annotations.push(a)),
            SheetKind::Layout => self.session.edit_layout(id, label, |l| l.annotations.push(a)),
            _ => Ok(()),
        };
        if let Err(e) = r {
            self.status(e.to_string());
        }
    }

    /// Executes a command by routing it through domain handlers.
    pub fn exec(&mut self, ctx: &egui::Context, cmd: Cmd) {
        #[cfg(target_arch = "wasm32")]
        let again = {
            crate::web::files::command_begins();
            cmd.clone()
        };
        self.route(ctx, cmd);
        #[cfg(target_arch = "wasm32")]
        crate::web::files::command_ends(again);
    }

    /// Hands a command over to the domain handlers, until one takes it.
    fn route(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let Some(cmd) = self.exec_file(ctx, cmd) else { return };
        let Some(cmd) = self.exec_edit(ctx, cmd) else { return };
        let Some(cmd) = self.exec_view(ctx, cmd) else { return };
        let Some(cmd) = self.exec_insert(ctx, cmd) else { return };
        let Some(cmd) = self.exec_analysis(cmd) else { return };
        let Some(cmd) = self.exec_format(ctx, cmd) else { return };
        self.status(format!("{cmd:?} is not available here"));
    }
}
