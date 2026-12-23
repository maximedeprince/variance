//! Table Export Options and Word / PowerPoint Export Options dialogs.

use super::window;
use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::io::export::ExcludedAs;
use variance_engine::io::office::{OfficePaper, SlideRatio};
use variance_engine::{
    OfficeImageFormat, OfficeKind, OfficeOptions, TableExportFormat, TableExportOptions,
};

/// State of the Table / Results Export Options dialog.
pub struct ExportTableState {
    /// Target data table or results sheet.
    sheet: SheetId,
    /// Whether `sheet` is a results sheet (`false` = data table).
    is_results: bool,
    /// Active results tab index when the dialog was opened.
    active_tab: usize,
    /// Configured table export options.
    opts: TableExportOptions,
}

impl ExportTableState {
    /// Creates an export dialog initialized from the active sheet and preferences.
    pub fn new(app: &App, sheet: SheetId) -> Self {
        let is_results =
            app.session.project.sheet(sheet).is_some_and(|s| s.kind() == SheetKind::Results);
        let opts = TableExportOptions::with_decimal_comma(app.session.decimal_comma());
        Self { sheet, is_results, active_tab: app.ui.results_tab, opts }
    }
}

/// Shows the Table Export Options dialog; returns `false` once closed.
pub(super) fn export_table(ctx: &egui::Context, app: &mut App, st: &mut ExportTableState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Export Table").default_width(500.0).open(&mut open).show(ctx, |ui| {
        export_table_form(ui, app, st);
        export_table_preview(ui, app, st);
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "Export…").clicked() {
                    close = save_exported_table(app, st);
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Format, decimal separator, titles, excluded values, line endings, and results-tab controls.
fn export_table_form(ui: &mut egui::Ui, app: &App, st: &mut ExportTableState) {
    crate::theme::combo_box_label(tr("Format"))
        .selected_text(tr(st.opts.format.label()))
        .width(240.0)
        .show_ui(ui, |ui| {
            for f in TableExportFormat::ALL {
                ui.selectable_value(&mut st.opts.format, f, tr(f.label()));
            }
        });
    if st.opts.format.is_delimited()
        || (!st.is_results && st.opts.format == TableExportFormat::Html)
    {
        ui.horizontal(|ui| {
            ui.label(tr("Decimal separator:"));
            ui.radio_value(&mut st.opts.decimal_comma, false, tr("Point (.)"));
            ui.radio_value(&mut st.opts.decimal_comma, true, tr("Comma (,)"));
        });
    }
    if st.opts.format.is_delimited() {
        if st.is_results {
            results_export_options(ui, app, st);
        } else {
            data_table_export_options(ui, &mut st.opts);
        }
        ui.horizontal(|ui| {
            ui.label(tr("Line endings:"));
            ui.radio_value(&mut st.opts.crlf, false, "LF (Unix / macOS)");
            ui.radio_value(&mut st.opts.crlf, true, "CRLF (Windows / Excel)");
        });
    }
}

/// Data-table-specific delimited-export controls (headers, row titles, excluded values).
fn data_table_export_options(ui: &mut egui::Ui, opts: &mut TableExportOptions) {
    ui.checkbox(&mut opts.titles, tr("Include column titles"));
    ui.checkbox(&mut opts.row_titles, tr("Include row titles column"));
    ui.horizontal(|ui| {
        ui.label(tr("Excluded values:"));
        ui.radio_value(&mut opts.excluded, ExcludedAs::NumberAsterisk, tr("Number with *"));
        ui.radio_value(&mut opts.excluded, ExcludedAs::Number, tr("Plain number"));
        ui.radio_value(&mut opts.excluded, ExcludedAs::Blank, tr("Blank cell"));
    });
}

/// Results-specific delimited-export controls (all tabs vs active tab, output tables).
fn results_export_options(ui: &mut egui::Ui, app: &App, st: &mut ExportTableState) {
    let tab_count = app
        .session
        .project
        .sheet(st.sheet)
        .and_then(|s| s.as_results())
        .and_then(|r| r.book.as_ref())
        .map_or(0, |b| b.tabs.len());
    let mut only_current = st.opts.selected_tab.is_some();
    ui.horizontal(|ui| {
        ui.label(tr("Tabs:"));
        if ui.radio_value(&mut only_current, false, tr("All result tabs")).changed() {
            st.opts.selected_tab = None;
        }
        if tab_count > 0
            && ui.radio_value(&mut only_current, true, tr("Current tab only")).changed()
        {
            st.opts.selected_tab = Some(st.active_tab.min(tab_count - 1));
        }
    });
    ui.checkbox(&mut st.opts.include_outputs, tr("Append analysis output tables"));
}

/// Live preview of the first 8 lines of the exported table/results text.
fn export_table_preview(ui: &mut egui::Ui, app: &App, st: &ExportTableState) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(tr("Preview (first lines):")).strong());
    let snippet = match app.session.export_table_text(st.sheet, &st.opts) {
        Ok(text) => text.lines().take(8).collect::<Vec<_>>().join("\n"),
        Err(e) => format!("({e})"),
    };
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(3)
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            egui::ScrollArea::horizontal().max_height(120.0).show(ui, |ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(snippet).monospace().size(11.0))
                        .wrap_mode(egui::TextWrapMode::Extend),
                );
            });
        });
}

/// Opens a native save dialog and writes the exported table with `st.opts`.
fn save_exported_table(app: &mut App, st: &ExportTableState) -> bool {
    let ext = st.opts.format.extension();
    let stem = app
        .session
        .project
        .sheet(st.sheet)
        .map_or_else(|| "export".into(), |s| variance_engine::safe_file_name(&s.name));
    let Some(path) = crate::app::file_dialog(&app.session.prefs.export_folder)
        .add_filter(tr(st.opts.format.label()), &[ext])
        .set_file_name(format!("{stem}.{ext}"))
        .save_file()
    else {
        return false;
    };
    let r = app.session.export_table_with(st.sheet, &path, &st.opts);
    if app.report(r).is_some() {
        app.status(crate::i18n::tr_args("Exported {}", &[&path.display()]));
        true
    } else {
        false
    }
}

/// Scope of sheets included in a Word or PowerPoint export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeScope {
    /// Only the active sheet.
    Current,
    /// Active sheet and its linked family.
    LinkedSheets,
    /// Every sheet selected in the navigator.
    Selection,
    /// Every graph and layout in the project.
    AllGraphs,
    /// Every sheet in the project.
    WholeProject,
}

/// State of the Word (`.docx`) / PowerPoint (`.pptx`) Export Options dialog.
pub struct ExportOfficeState {
    /// Target Office format (Word or PowerPoint).
    pub kind: OfficeKind,
    /// Which sheets are exported.
    scope: OfficeScope,
    /// Resolution, image format, and document/slide layout options.
    opts: OfficeOptions,
}

impl ExportOfficeState {
    /// Creates an Office export dialog initialized from the current selection.
    pub fn new(app: &App, kind: OfficeKind) -> Self {
        let scope = if app.selected_sheets().len() > 1 {
            OfficeScope::Selection
        } else if app.session.current.is_some() {
            OfficeScope::Current
        } else {
            OfficeScope::WholeProject
        };
        Self { kind, scope, opts: OfficeOptions::default() }
    }
}

/// Shows the Export to Word / PowerPoint options dialog; returns `false` once closed.
pub(super) fn export_office(
    ctx: &egui::Context,
    app: &mut App,
    st: &mut ExportOfficeState,
) -> bool {
    let mut open = true;
    let mut close = false;
    let title = match st.kind {
        OfficeKind::Word => "Export to Word (.docx)",
        OfficeKind::PowerPoint => "Export to PowerPoint (.pptx)",
    };
    window(title).default_width(460.0).open(&mut open).show(ctx, |ui| {
        office_scope_ui(ui, app, &mut st.scope);
        office_figure_ui(ui, &mut st.opts);
        match st.kind {
            OfficeKind::Word => office_docx_ui(ui, &mut st.opts),
            OfficeKind::PowerPoint => office_pptx_ui(ui, &mut st.opts),
        }
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Opening the document takes Word or PowerPoint, out of reach of a web page.
                if super::RUNS_PROGRAMS {
                    if crate::theme::primary_button(ui, "Create & Open").clicked() {
                        close = run_office_export(app, st, false);
                    }
                    if crate::theme::secondary_button(ui, "Save As…").clicked() {
                        close = run_office_export(app, st, true);
                    }
                } else if crate::theme::primary_button(ui, "Save As…").clicked() {
                    close = run_office_export(app, st, true);
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Radio controls choosing which sheets to include in the Office document.
fn office_scope_ui(ui: &mut egui::Ui, app: &App, scope: &mut OfficeScope) {
    ui.strong(tr("Sheets to include"));
    let has_current = app.session.current.is_some();
    let multi = app.selected_sheets().len() > 1;
    ui.add_enabled(
        has_current,
        egui::RadioButton::new(*scope == OfficeScope::Current, tr("Current sheet")),
    )
    .clicked()
    .then(|| *scope = OfficeScope::Current);
    ui.add_enabled(
        has_current,
        egui::RadioButton::new(
            *scope == OfficeScope::LinkedSheets,
            tr("Current sheet and linked family"),
        ),
    )
    .clicked()
    .then(|| *scope = OfficeScope::LinkedSheets);
    if multi {
        ui.radio_value(
            scope,
            OfficeScope::Selection,
            crate::i18n::tr_args("Selected sheets ({})", &[&app.selected_sheets().len()]),
        );
    }
    ui.radio_value(scope, OfficeScope::AllGraphs, tr("All graphs and layouts"));
    ui.radio_value(scope, OfficeScope::WholeProject, tr("Entire project"));
    ui.add_space(4.0);
}

/// Figure embedding format (PNG DPI vs Vector EMF) controls.
fn office_figure_ui(ui: &mut egui::Ui, opts: &mut OfficeOptions) {
    ui.strong(tr("Graphs and layouts"));
    ui.horizontal(|ui| {
        ui.label(tr("Format:"));
        ui.radio_value(&mut opts.image_format, OfficeImageFormat::Png, tr("PNG (universal)"));
        ui.radio_value(
            &mut opts.image_format,
            OfficeImageFormat::Emf,
            tr("Vector EMF (Microsoft Office)"),
        );
    });
    if opts.image_format == OfficeImageFormat::Png {
        ui.horizontal(|ui| {
            ui.label(tr("Resolution (dpi):"));
            for d in [150.0, 300.0, 600.0] {
                ui.selectable_value(&mut opts.dpi, d, format!("{d:.0}"));
            }
            ui.checkbox(&mut opts.transparent, tr("Transparent"));
        });
    }
    ui.add_space(4.0);
}

/// Word-specific page size, orientation, caption, page-break, and width controls.
fn office_docx_ui(ui: &mut egui::Ui, opts: &mut OfficeOptions) {
    ui.strong(tr("Word document layout"));
    ui.horizontal(|ui| {
        ui.label(tr("Paper:"));
        ui.radio_value(&mut opts.docx.paper, OfficePaper::A4, "A4");
        ui.radio_value(&mut opts.docx.paper, OfficePaper::Letter, tr("Letter"));
        ui.checkbox(&mut opts.docx.landscape, tr("Landscape"));
    });
    ui.horizontal(|ui| {
        ui.label(tr("Max figure width:"));
        ui.add(egui::Slider::new(&mut opts.docx.picture_width_pct, 40.0..=100.0).suffix("%"));
    });
    ui.checkbox(&mut opts.docx.include_titles, tr("Include sheet titles above each item"));
    ui.checkbox(&mut opts.docx.page_break_between, tr("Start each sheet on a new page"));
}

/// PowerPoint-specific slide ratio, title, and table-pagination controls.
fn office_pptx_ui(ui: &mut egui::Ui, opts: &mut OfficeOptions) {
    ui.strong(tr("PowerPoint presentation layout"));
    ui.horizontal(|ui| {
        ui.label(tr("Slide ratio:"));
        ui.radio_value(&mut opts.pptx.ratio, SlideRatio::Widescreen16x9, tr("16:9 Widescreen"));
        ui.radio_value(&mut opts.pptx.ratio, SlideRatio::Standard4x3, tr("4:3 Standard"));
    });
    ui.checkbox(&mut opts.pptx.include_titles, tr("Include slide titles"));
    ui.horizontal(|ui| {
        ui.label(tr("Table rows per slide:"));
        ui.add(egui::DragValue::new(&mut opts.pptx.rows_per_slide).range(6..=30));
    });
}

/// Resolves the ordered list of sheets selected by `scope`.
fn office_sheet_ids(app: &App, scope: OfficeScope) -> Vec<SheetId> {
    match scope {
        OfficeScope::Current => app.session.current.into_iter().collect(),
        OfficeScope::LinkedSheets => app.linked_sheets(),
        OfficeScope::Selection => app.selected_sheets(),
        OfficeScope::AllGraphs => app
            .session
            .sheets(SheetKind::Graph)
            .into_iter()
            .chain(app.session.sheets(SheetKind::Layout))
            .collect(),
        OfficeScope::WholeProject => app.session.project.sheets.iter().map(|s| s.id).collect(),
    }
}

/// Runs the Word/PowerPoint export either saving to a user-chosen path or opening a temp copy.
fn run_office_export(app: &mut App, st: &ExportOfficeState, save_as: bool) -> bool {
    let ids = office_sheet_ids(app, st.scope);
    if ids.is_empty() {
        app.status("No sheets to export");
        return false;
    }
    let (ext, filter) = match st.kind {
        OfficeKind::Word => ("docx", "Word document"),
        OfficeKind::PowerPoint => ("pptx", "PowerPoint presentation"),
    };
    let dest = if save_as {
        let stem = ids
            .first()
            .and_then(|id| app.session.project.sheet(*id))
            .map_or_else(|| "Variance".into(), |s| variance_engine::safe_file_name(&s.name));
        let Some(path) = crate::app::file_dialog(&app.session.prefs.export_folder)
            .add_filter(tr(filter), &[ext])
            .set_file_name(format!("{stem}.{ext}"))
            .save_file()
        else {
            return false;
        };
        Some(path)
    } else {
        None
    };
    let r = app.session.export_office(&ids, st.kind, &st.opts, dest.as_deref());
    if let Some(p) = app.report(r) {
        app.status(crate::i18n::tr_args("Document created: {}", &[&p.display()]));
        true
    } else {
        false
    }
}
