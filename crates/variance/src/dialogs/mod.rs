//! Modal and tool dialog windows of Variance, organized by domain.

pub mod analysis;
pub mod batch_graphs;
pub mod check_in_python;
pub mod check_in_r;
pub mod equations;
mod everyday_words;
pub mod export;
pub mod graph;
pub mod import;
pub mod import_sheets;
pub mod layout;
pub mod new_graph;
pub mod palette;
pub mod params;
pub mod project;
pub mod repeat;
pub mod sheet;
pub mod table;
mod table_icons;
mod tile;
pub mod tools;
pub mod updates;
pub mod welcome;
pub mod which_test;

pub use analysis::{AnalyzeState, DataAnalyzed, DecimalFormat};
pub use batch_graphs::BatchGraphsState;
pub use check_in_python::CheckInPythonState;
pub use check_in_r::CheckInRState;
pub use equations::EquationsState;
pub use export::{ExportOfficeState, ExportTableState};
pub use graph::{ColorSchemeState, DataSetsState, MatchGraphsState, PairwiseState, SheetColor};
pub use import::ImportState;
pub use import_sheets::ImportSheetsState;
pub use layout::{EmbeddedTable, InsertConstant, LayoutState, PageSizeState, PlaceGraphState};
pub use new_graph::NewGraphState;
pub use palette::CommandPaletteState;
pub use params::ParamsState;
pub use project::{ExportState, PrintState, PrintWhat, ScriptState};
pub use repeat::RepeatState;
pub use sheet::{ConfirmState, FindState};
pub use table::{Cells, ColumnTitles, FormatPoints, PasteSpecial, SeriesState};
pub use tools::{Calculators, CharMap, CharSet, Guide};
pub use updates::UpdatesState;
pub use welcome::WelcomeState;
pub use which_test::WhichTest;

use crate::app::App;
use crate::commands::Cmd;
use eframe::egui;
use std::path::PathBuf;
use variance_engine::core::prefs::Preferences;
use variance_engine::core::{SheetId, SheetKind};

/// Summary shown after importing a Prism project or exchange file (`.prism` or `.pzfx`).
pub struct ImportSummaryState {
    /// Dialog title.
    pub title: String,
    /// Summary of imported tables/info sheets, omissions, and any skipped items.
    pub message: String,
    /// Imported data tables, offered for quick single or batch graph creation.
    pub tables: Vec<SheetId>,
}

/// The open dialog (one at a time).
#[derive(Default)]
pub enum Dialog {
    /// None.
    #[default]
    None,
    /// Start window / new table.
    Welcome(Box<WelcomeState>),
    /// Choice of analysis.
    Analyze(Box<AnalyzeState>),
    /// Questions that lead to an analysis (the answers are in the state of the interface).
    WhichTest,
    /// Analysis parameters.
    Params(Box<ParamsState>),
    /// Export of a graph or layout.
    Export(ExportState),
    /// Export options for a data table or results sheet.
    ExportTable(Box<ExportTableState>),
    /// Export options for Word (.docx) or PowerPoint (.pptx).
    ExportOffice(Box<ExportOfficeState>),
    /// Print or save PDF.
    Print(PrintState),
    /// Import options.
    Import(Box<ImportState>),
    /// Selective sheet import from `.prism`, `.prismt`, `.pzfx`, `.xml` or `.var`.
    ImportSheets(Box<ImportSheetsState>),
    /// Preferences.
    Preferences(Box<Preferences>),
    /// Script editor.
    Script(Box<ScriptState>),
    /// About Variance.
    About,
    /// Keyboard shortcuts reference.
    Shortcuts,
    /// Rename a sheet.
    Rename(SheetId, String),
    /// Reorder sheets within a section.
    Reorder(SheetKind),
    /// Yes/no or Save/Discard/Cancel question.
    Confirm(ConfirmState),
    /// Informational or error message.
    Message(String, String),
    /// Summary shown after importing a `.prism` or `.pzfx` file.
    ImportSummary(ImportSummaryState),
    /// Format Graph (appearance of the data sets, data sets on the graph, settings).
    FormatGraph(Box<crate::format::graph::FormatGraphState>),
    /// Format data table.
    TableFormat(SheetId),
    /// Project-wide find.
    Find(FindState),
    /// Fill column with a numeric series.
    Series(SeriesState),
    /// Match Graphs to an Example.
    MatchGraphs(MatchGraphsState),
    /// Layout arrangement.
    Layout(LayoutState),
    /// Create New Graph / Change Graph Type.
    NewGraph(Box<NewGraphState>),
    /// Batch graph creation for multiple tables with suggested graph types.
    BatchGraphs(Box<BatchGraphsState>),
    /// Format Axes.
    FormatAxes(Box<crate::format::axes::FormatAxesState>),
    /// Format Object: object `index` of a graph or layout.
    FormatObject(SheetId, usize),
    /// Paste Special into a data table.
    PasteSpecial(Box<PasteSpecial>),
    /// Insert or delete table rows / data sets.
    Cells(Cells),
    /// Decimal places of a data table.
    NumberFormat(SheetId, Option<u8>),
    /// Data table column width.
    ColumnWidth(f32),
    /// Column and subcolumn titles editor.
    ColumnTitles(ColumnTitles),
    /// Analyzed data source and dataset selector for results.
    DataAnalyzed(DataAnalyzed),
    /// Significant digits and P value style of results.
    DecimalFormat(DecimalFormat),
    /// External linked data files manager.
    Links,
    /// Exact position and size of a selected canvas object.
    Position([f32; 4]),
    /// Insert an embedded table onto a graph or layout.
    EmbeddedTable(EmbeddedTable),
    /// Insert a live constant or analysis result text onto a graph or layout.
    InsertConstant(InsertConstant),
    /// Place graphs or placeholders onto the current layout.
    PlaceGraph(Box<PlaceGraphState>),
    /// Plot area dimensions of the current graph.
    Resize([f32; 2]),
    /// Plotted data sets visibility and drawing order.
    DataSets(DataSetsState),
    /// Custom color palette editor.
    ColorScheme(Box<ColorSchemeState>),
    /// Layout page size and orientation.
    PageSize(PageSizeState),
    /// Background or plot-area fill color.
    SheetColor(SheetColor),
    /// Sheet file attachments and voice memo recorder.
    Attachments,
    /// Unsaved-work autosave backup recovery.
    Recovery(Vec<PathBuf>),
    /// Standalone statistical calculators.
    Calculators(Box<Calculators>),
    /// Special character palette.
    CharMap(CharMap),
    /// Built-in short reference guide.
    Guide(Guide),
    /// Full bilingual User Guide and Statistics Tutorial.
    Manual(Box<crate::guide::GuideState>),
    /// Info-sheet notes font and paragraph format dialog.
    NotesFormat(crate::views::info::NotesFormatState),
    /// Per-point formatting overrides.
    FormatPoints(FormatPoints),
    /// Attach an info sheet to a data table.
    LinkInfo((SheetId, Option<SheetId>)),
    /// Pairwise significance brackets configuration.
    Pairwise(Box<PairwiseState>),
    /// Saved custom equations editor.
    Equations(Box<EquationsState>),
    /// Repeat Analyses and Graphs from Another Table.
    RepeatOnTable(RepeatState),
    /// Independent verification of a results sheet in R.
    CheckInR(Box<CheckInRState>),
    /// Independent verification of a results sheet in Python (`NumPy` / `SciPy`).
    CheckInPython(Box<CheckInPythonState>),
    /// Keyboard-first Command Palette (`Ctrl+K`).
    CommandPalette(Box<CommandPaletteState>),
    /// Opt-in check for newer Variance releases on GitHub.
    Updates(Box<UpdatesState>),
}

impl Dialog {
    /// Whether no dialog is open.
    pub fn is_none(&self) -> bool {
        matches!(self, Dialog::None)
    }

    /// "Quit without saving?" confirmation.
    pub fn confirm_quit() -> Dialog {
        Dialog::Confirm(ConfirmState {
            title: "Unsaved changes".into(),
            message: "The project has unsaved changes. Quit anyway?".into(),
            on_yes: vec![Cmd::Quit],
        })
    }

    /// "Discard changes?" confirmation before `cmd`.
    pub fn confirm_discard(cmd: Cmd) -> Dialog {
        Dialog::Confirm(ConfirmState {
            title: "Unsaved changes".into(),
            message: "Discard the unsaved changes of the current project?".into(),
            on_yes: vec![cmd],
        })
    }
}

/// Resizable dialog window styled with the application theme.
pub(super) fn window(title: &str) -> egui::Window<'static> {
    crate::theme::dialog(title).resizable(true)
}

/// Whether R and Python can be started from here: a page of the browser cannot run programs.
const RUNS_PROGRAMS: bool = cfg!(not(target_arch = "wasm32"));

/// Notice of the browser version in the "Check in…" dialogs, with the way to the version that
/// runs the checks itself.
fn check_in_browser_notice(ui: &mut egui::Ui, text: &str) {
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.faint)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(text)).size(12.0).color(p.text));
            ui.add_space(2.0);
            let link = egui::RichText::new(crate::i18n::tr("Download Variance")).size(12.0);
            // In another tab: this one holds the project.
            ui.add(
                egui::Hyperlink::from_label_and_url(link, updates::RELEASES_URL)
                    .open_in_new_tab(true),
            );
        });
}

/// Standard right-aligned Cancel / OK footer strip returning `(ok_clicked, cancel_clicked)`.
pub(super) fn buttons(ui: &mut egui::Ui) -> (bool, bool) {
    let mut ok = false;
    let mut cancel = false;
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ok = crate::theme::primary_button(ui, "OK").clicked();
            cancel = crate::theme::secondary_button(ui, "Cancel").clicked();
        });
    });
    (ok, cancel)
}

/// Section title followed by a horizontal rule, used inside multi-section dialogs.
pub(super) fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        crate::theme::section_label(ui, title);
        let rest = ui.available_rect_before_wrap();
        let y = rest.center().y;
        let p = crate::theme::ui_palette(ui);
        ui.painter().line_segment(
            [egui::pos2(rest.left() + 6.0, y), egui::pos2(rest.right(), y)],
            egui::Stroke::new(1.0, p.border),
        );
    });
    ui.add_space(3.0);
}

/// Shows the open dialog.
pub fn show(ctx: &egui::Context, app: &mut App) {
    // A dialog that opens (or replaces another one) opens in the middle of the window.
    let kind = (!app.ui.dialog.is_none()).then(|| std::mem::discriminant(&app.ui.dialog));
    if kind != app.ui.last_dialog {
        app.ui.dialog_serial += 1;
        app.ui.last_dialog = kind;
    }
    crate::theme::set_dialog_serial(app.ui.dialog_serial);
    let mut dialog = std::mem::take(&mut app.ui.dialog);
    let keep = show_dialog(ctx, app, &mut dialog);
    // A command may have opened another dialog meanwhile.
    if keep && app.ui.dialog.is_none() {
        app.ui.dialog = dialog;
    }
}

/// Dispatches rendering of the active [`Dialog`] variant, returning `true` to keep it open.
fn show_dialog(ctx: &egui::Context, app: &mut App, dialog: &mut Dialog) -> bool {
    match dialog {
        Dialog::None => false,
        Dialog::Welcome(st) => welcome::welcome(ctx, app, st),
        Dialog::Analyze(st) => analysis::analyze(ctx, app, st),
        Dialog::WhichTest => which_test::show(ctx, app),
        Dialog::Params(st) => !params::show(ctx, app, st),
        Dialog::Export(st) => project::export(ctx, app, st),
        Dialog::ExportTable(st) => export::export_table(ctx, app, st),
        Dialog::ExportOffice(st) => export::export_office(ctx, app, st),
        Dialog::Print(st) => project::print(ctx, app, st),
        Dialog::Import(st) => import::show(ctx, app, st),
        Dialog::ImportSheets(st) => import_sheets::show(ctx, app, st),
        Dialog::Preferences(p) => project::preferences(ctx, app, p),
        Dialog::Script(st) => project::script(ctx, app, st),
        Dialog::About => sheet::about(ctx),
        Dialog::Shortcuts => sheet::shortcuts(ctx),
        Dialog::Rename(id, name) => sheet::rename(ctx, app, *id, name),
        Dialog::Reorder(kind) => sheet::reorder(ctx, app, kind),
        Dialog::Confirm(st) => sheet::confirm(ctx, app, st),
        Dialog::Message(title, msg) => show_message(ctx, title, msg),
        Dialog::ImportSummary(st) => show_import_summary(ctx, app, st),
        Dialog::FormatGraph(st) => crate::format::graph::show(ctx, app, st),
        Dialog::TableFormat(id) => show_table_format(ctx, app, *id),
        Dialog::Find(st) => sheet::find(ctx, app, st),
        Dialog::Series(st) => table::series(ctx, app, st),
        Dialog::MatchGraphs(st) => graph::match_graphs(ctx, app, st),
        Dialog::Layout(st) => layout::layout(ctx, app, st),
        Dialog::NewGraph(st) => new_graph::new_graph_dialog(ctx, app, st),
        Dialog::BatchGraphs(st) => batch_graphs::show(ctx, app, st),
        Dialog::FormatAxes(st) => crate::format::axes::show(ctx, app, st),
        Dialog::FormatObject(id, index) => layout::format_object(ctx, app, *id, *index),
        Dialog::PasteSpecial(st) => table::paste_special(ctx, app, st),
        Dialog::Cells(st) => table::cells(ctx, app, st),
        Dialog::NumberFormat(id, d) => table::number_format(ctx, app, *id, d),
        Dialog::ColumnWidth(w) => table::column_width(ctx, app, w),
        Dialog::ColumnTitles(st) => table::column_titles(ctx, app, st),
        Dialog::DataAnalyzed(st) => analysis::data_analyzed(ctx, app, st),
        Dialog::DecimalFormat(st) => analysis::decimal_format(ctx, app, st),
        Dialog::Links => project::links(ctx, app),
        Dialog::Position(v) => layout::position(ctx, app, v),
        Dialog::EmbeddedTable(st) => layout::embedded_table(ctx, app, st),
        Dialog::InsertConstant(st) => layout::insert_constant(ctx, app, st),
        Dialog::PlaceGraph(list) => layout::place_graph(ctx, app, list),
        Dialog::Resize(v) => graph::resize(ctx, app, v),
        Dialog::DataSets(st) => graph::datasets(ctx, app, st),
        Dialog::ColorScheme(st) => graph::color_scheme(ctx, app, st),
        Dialog::PageSize(st) => layout::page_size(ctx, app, st),
        Dialog::SheetColor(st) => graph::sheet_color(ctx, app, st),
        Dialog::Attachments => project::attachments(ctx, app),
        Dialog::Recovery(files) => project::recovery(ctx, app, files),
        Dialog::Calculators(st) => tools::calculators(ctx, st),
        Dialog::CharMap(st) => tools::charmap(ctx, app, st),
        Dialog::Guide(g) => tools::guide(ctx, *g),
        Dialog::Manual(st) => crate::guide::show(ctx, app, st),
        Dialog::NotesFormat(st) => crate::views::info::format_dialog(ctx, app, st),
        Dialog::FormatPoints(st) => table::format_points(ctx, app, st),
        Dialog::LinkInfo(st) => crate::views::info::link_dialog(ctx, app, st),
        Dialog::Pairwise(st) => graph::pairwise(ctx, app, st),
        Dialog::Equations(st) => equations::show(ctx, app, st),
        Dialog::RepeatOnTable(st) => repeat::show(ctx, app, st),
        Dialog::CheckInR(st) => check_in_r::show(ctx, app, st),
        Dialog::CheckInPython(st) => check_in_python::show(ctx, app, st),
        Dialog::CommandPalette(st) => palette::show(ctx, app, st),
        Dialog::Updates(st) => updates::show(ctx, app, st),
    }
}

/// Renders a simple OK message box.
fn show_message(ctx: &egui::Context, title: &str, msg: &str) -> bool {
    let mut open = true;
    let mut ok = false;
    window(title).open(&mut open).show(ctx, |ui| {
        ui.label(crate::i18n::tr(msg).as_ref());
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ok = crate::theme::primary_button(ui, "OK").clicked();
            });
        });
    });
    open && !ok
}

/// Renders a Prism import summary with direct access to the transition guide and graph creation.
fn show_import_summary(ctx: &egui::Context, app: &mut App, st: &ImportSummaryState) -> bool {
    let mut open = true;
    let mut close = false;
    let mut open_guide = false;
    let mut graph_action = false;
    let multi = st.tables.len() > 1;
    window(&st.title).default_width(480.0).max_width(560.0).open(&mut open).show(ctx, |ui| {
        let p = crate::theme::ui_palette(ui);
        egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
            ui.label(&st.message);
            ui.add_space(6.0);
            let tip = if multi {
                "Use Format Table… above a table to change its type (for example XY to \
                 Two factors), or Create Graphs… to plot selected tables with suggested styles."
            } else {
                "Use Format Table… above a table to change its type (for example XY to \
                 Two factors), or Graph to plot it."
            };
            ui.label(
                egui::RichText::new(crate::i18n::tr(tip).as_ref()).size(12.0).color(p.text_weak),
            );
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.link(crate::i18n::tr("Coming from GraphPad Prism?").as_ref()).clicked() {
                open_guide = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "OK").clicked() {
                    close = true;
                }
                if !st.tables.is_empty() {
                    let label = if multi { "Create Graphs…" } else { "New Graph…" };
                    if crate::theme::secondary_button(ui, label).clicked() {
                        graph_action = true;
                    }
                }
            });
        });
    });
    if open_guide {
        let lang = if app.session.prefs.guide_english {
            crate::guide::Lang::En
        } else {
            crate::guide::Lang::Fr
        };
        app.ui.dialog =
            Dialog::Manual(Box::new(crate::guide::GuideState::at(lang, "07-prism-transition")));
        return false;
    }
    if graph_action {
        if multi {
            app.ui.dialog = Dialog::BatchGraphs(Box::new(BatchGraphsState::for_tables(
                &app.session,
                &st.tables,
            )));
        } else if let Some(&id) = st.tables.first() {
            app.session.current = Some(id);
            app.cmd(Cmd::NewGraph);
        }
        return false;
    }
    open && !close
}

/// Renders the Table Type and Format window wrapping the inspector's table editor.
fn show_table_format(ctx: &egui::Context, app: &mut App, id: SheetId) -> bool {
    let mut open = true;
    let mut close = false;
    window("Table Type and Format").resizable(false).max_width(430.0).open(&mut open).show(
        ctx,
        |ui| {
            ui.set_width(398.0);
            egui::ScrollArea::vertical().max_height(500.0).show(ui, |ui| {
                crate::inspector::table_editor(ui, app, id);
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::primary_button(ui, "Done").clicked() {
                        close = true;
                    }
                });
            });
        },
    );
    open && !close
}

#[cfg(test)]
pub use new_graph::tabs;
#[cfg(test)]
pub use welcome::YChoice;
