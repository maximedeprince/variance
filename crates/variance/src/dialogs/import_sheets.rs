//! Selective sheet importer for `.prism`, `.prismt`, `.pzfx`, `.xml`, `.var` and `.vart` files:
//! pick only the tables or sheets you want to bring into the current project.

use super::{BatchGraphsState, Dialog, window};
use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use crate::theme::{self, Palette};
use eframe::egui;
use std::collections::VecDeque;
use variance_engine::core::{Project, Sheet, SheetContent, SheetId, SheetKind};
use variance_engine::io::project::OpenedProject;

/// One selectable sheet in [`ImportSheetsState`].
pub struct ImportSheetRow {
    /// Original sheet ID inside the source project.
    pub id: SheetId,
    /// Sheet display name.
    pub name: String,
    /// Sheet section (`Data`, `Info`, `Results`, `Graph`, `Layout`).
    pub kind: SheetKind,
    /// Short factual summary (table kind & dimensions, constants count, etc.).
    summary: String,
    /// Whether this sheet will be imported.
    pub selected: bool,
}

/// State of the Import Sheets dialog.
pub struct ImportSheetsState {
    /// Display name of the source file.
    pub source_name: String,
    /// Parsed source project kept in memory until the user confirms or cancels.
    project: Project,
    /// Optional Prism import notice (e.g. skipped tables).
    pub import_notice: Option<String>,
    /// Selectable sheets in source order.
    pub rows: Vec<ImportSheetRow>,
    /// Offer to open `Create Graphs…` immediately after importing tables.
    pub open_create_graphs: bool,
}

impl ImportSheetsState {
    /// Builds dialog state from an already-opened project file.
    #[must_use]
    pub fn new(source_name: String, opened: OpenedProject) -> Self {
        let default_selected = opened.project.sheets.len() <= 5;
        let rows = opened
            .project
            .sheets
            .iter()
            .map(|s| ImportSheetRow {
                id: s.id,
                name: s.name.clone(),
                kind: s.kind(),
                summary: summarize_sheet(s),
                selected: default_selected,
            })
            .collect();
        Self {
            source_name,
            project: opened.project,
            import_notice: opened.import_notice,
            rows,
            open_create_graphs: false,
        }
    }

    /// Toggles `target` and updates dependent or required sheets so imported graphs and analyses
    /// always keep valid source references.
    pub fn set_selected(&mut self, target: SheetId, selected: bool) {
        if let Some(row) = self.rows.iter_mut().find(|r| r.id == target) {
            row.selected = selected;
        }
        if selected {
            // Checking a Results, Graph or Layout also checks the sheets it depends on.
            let mut queue = VecDeque::from([target]);
            while let Some(id) = queue.pop_front() {
                let Some(sheet) = self.project.sheet(id) else { continue };
                if sheet.kind() == SheetKind::Info {
                    continue;
                }
                for req in sheet.references() {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.id == req)
                        && !row.selected
                    {
                        row.selected = true;
                        queue.push_back(req);
                    }
                }
            }
        } else {
            // Unchecking a source sheet unchecks downstream Results, Graphs and Layouts.
            for dep in self.project.downstream(target) {
                if let Some(row) = self.rows.iter_mut().find(|r| r.id == dep)
                    && row.kind != SheetKind::Info
                {
                    row.selected = false;
                }
            }
        }
    }

    /// Returns the currently selected sheet IDs in source order.
    #[must_use]
    pub fn selected_ids(&self) -> Vec<SheetId> {
        self.rows.iter().filter(|r| r.selected).map(|r| r.id).collect()
    }
}

/// Formats a concise one-line description of a source sheet.
fn summarize_sheet(sheet: &Sheet) -> String {
    match &sheet.content {
        SheetContent::Data(t) => {
            let rows = t.used_rows();
            let sets = t.datasets.len();
            if rows == 0 {
                crate::i18n::tr_args("Table · {} · empty", &[&tr(t.kind.label())])
            } else {
                let row_noun = tr(if rows == 1 { "row" } else { "rows" });
                let set_noun = tr(if sets == 1 { "set" } else { "sets" });
                crate::i18n::tr_args(
                    "Table · {} · {} {} × {} {}",
                    &[&tr(t.kind.label()), &rows, &row_noun, &sets, &set_noun],
                )
            }
        }
        SheetContent::Info(info) => {
            let n = info.constants.len();
            let has_notes = !info.notes.trim().is_empty();
            match (n, has_notes) {
                (0, true) => tr("Info · notes").into_owned(),
                (0, false) => tr("Info · empty").into_owned(),
                (1, true) => tr("Info · 1 constant · notes").into_owned(),
                (1, false) => tr("Info · 1 constant").into_owned(),
                (k, true) => crate::i18n::tr_args("Info · {} constants · notes", &[&k]),
                (k, false) => crate::i18n::tr_args("Info · {} constants", &[&k]),
            }
        }
        SheetContent::Results(r) => {
            let name = variance_engine::analysis::find(&r.analysis)
                .map_or(r.analysis.as_str(), |d| d.name);
            crate::i18n::tr_args("Analysis · {}", &[&tr(name)])
        }
        SheetContent::Graph(g) => crate::i18n::tr_args("Graph · {}", &[&tr(g.kind.label())]),
        SheetContent::Layout(l) => {
            let n = l.items.len();
            let noun = tr(if n == 1 { "item" } else { "items" });
            crate::i18n::tr_args("Layout · {} {}", &[&n, &noun])
        }
    }
}

/// Renders the Import Sheets dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut ImportSheetsState) -> bool {
    let mut open = true;
    let mut close = false;
    let mut import = false;
    let title = format!("Import Sheets - {}", st.source_name);
    window(&title).default_width(580.0).max_width(720.0).open(&mut open).show(ctx, |ui| {
        let p = theme::ui_palette(ui);
        ui.label(
            egui::RichText::new(tr(
                "Choose which sheets to add to the current project. Everything is added in one \
                 undoable step.",
            ))
            .size(12.0)
            .color(p.text_weak),
        );
        if let Some(notice) = &st.import_notice
            && notice.contains("skipped")
        {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(notice).size(11.5).color(p.text_weak));
        }
        ui.add_space(6.0);
        toolbar(ui, st, p);
        ui.add_space(4.0);
        sheet_list(ui, st, p);
        let selected_tables =
            st.rows.iter().filter(|r| r.selected && r.kind == SheetKind::Data).count();
        if selected_tables > 0 {
            ui.add_space(6.0);
            let label = if selected_tables == 1 {
                "Open New Graph… after import"
            } else {
                "Open Create Graphs… after import"
            };
            ui.checkbox(&mut st.open_create_graphs, tr(label));
        }
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        footer(ui, st, p, &mut import, &mut close);
    });
    if import {
        apply_import(app, st);
        return false;
    }
    open && !close
}

/// Applies the selected sheet import and optionally chains into graph creation.
fn apply_import(app: &mut App, st: &ImportSheetsState) {
    let selected = st.selected_ids();
    let r = app.session.merge_selected(&st.project, &selected);
    if let Some(created) = app.report(r) {
        app.status(crate::i18n::tr_args(
            imported_sheets_template(created.len()),
            &[&created.len(), &st.source_name],
        ));
        if st.open_create_graphs {
            let tables: Vec<SheetId> = created
                .iter()
                .copied()
                .filter(|&id| {
                    app.session.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Data)
                })
                .collect();
            if tables.len() > 1 {
                app.ui.dialog = Dialog::BatchGraphs(Box::new(BatchGraphsState::for_tables(
                    &app.session,
                    &tables,
                )));
            } else if let Some(&id) = tables.first() {
                app.session.current = Some(id);
                app.cmd(Cmd::NewGraph);
            }
        }
    }
}

/// Renders quick-select buttons (`All`, `Tables only`, `None`) and selection counter.
fn toolbar(ui: &mut egui::Ui, st: &mut ImportSheetsState, p: &Palette) {
    let has_non_data = st.rows.iter().any(|r| r.kind != SheetKind::Data);
    let selected = st.rows.iter().filter(|r| r.selected).count();
    let total = st.rows.len();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Select:")).size(12.0).color(p.text_weak));
        if ui.small_button(tr("All")).clicked() {
            for r in &mut st.rows {
                r.selected = true;
            }
        }
        if has_non_data && ui.small_button(tr("Tables only")).clicked() {
            for r in &mut st.rows {
                r.selected = r.kind == SheetKind::Data;
            }
        }
        if ui.small_button(tr("None")).clicked() {
            for r in &mut st.rows {
                r.selected = false;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(crate::i18n::tr_args(
                    "{} of {} selected",
                    &[&selected, &total],
                ))
                .size(12.0)
                .color(p.text_weak),
            );
        });
    });
}

/// Renders the scrollable list of selectable sheets.
fn sheet_list(ui: &mut egui::Ui, st: &mut ImportSheetsState, p: &Palette) {
    let mut toggled: Option<(SheetId, bool)> = None;
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(3)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, row) in st.rows.iter().enumerate() {
                    let fill = if index % 2 == 1 { p.faint } else { p.surface };
                    egui::Frame::new().fill(fill).inner_margin(egui::Margin::symmetric(8, 5)).show(
                        ui,
                        |ui| {
                            ui.horizontal(|ui| {
                                let mut checked = row.selected;
                                if ui.checkbox(&mut checked, "").changed() {
                                    toggled = Some((row.id, checked));
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    let mut title = egui::RichText::new(&row.name).color(p.text);
                                    if row.selected {
                                        title = title.strong();
                                    }
                                    ui.add(egui::Label::new(title).truncate())
                                        .on_hover_text(&row.name);
                                    ui.label(
                                        egui::RichText::new(&row.summary)
                                            .size(11.5)
                                            .color(p.text_weak),
                                    );
                                });
                            });
                        },
                    );
                }
            });
        });
    if let Some((id, state)) = toggled {
        st.set_selected(id, state);
    }
}

/// Renders the footer with Cancel and Import buttons.
fn footer(
    ui: &mut egui::Ui,
    st: &ImportSheetsState,
    p: &Palette,
    import: &mut bool,
    close: &mut bool,
) {
    let selected = st.rows.iter().filter(|r| r.selected).count();
    ui.horizontal(|ui| {
        if st.import_notice.is_some() {
            ui.label(
                egui::RichText::new(tr(
                    "Prism analyses, graphs and layouts remain in the source file.",
                ))
                .size(11.5)
                .color(p.text_weak),
            );
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = match selected {
                0 => tr("Import").into_owned(),
                1 => tr("Import 1 Sheet").into_owned(),
                n => crate::i18n::tr_args("Import {} Sheets", &[&n]),
            };
            if theme::primary_button_enabled(ui, selected > 0, &label).clicked() {
                *import = true;
            }
            if theme::secondary_button(ui, "Cancel").clicked() {
                *close = true;
            }
        });
    });
}

/// Status message after sheets were imported from another project: one template per number
/// (`{}` = count, then the source name), so each language can agree its words with it.
pub(crate) fn imported_sheets_template(count: usize) -> &'static str {
    if count == 1 { "Imported {} sheet from {}" } else { "Imported {} sheets from {}" }
}
