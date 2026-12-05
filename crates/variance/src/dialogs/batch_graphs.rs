//! Batch graph creation dialog: choose which tables to plot, adjust the suggested graph type
//! per table, and create the selected graphs in a single undoable step.

use super::window;
use crate::app::App;
use crate::i18n::tr;
use crate::theme::{self, Palette};
use eframe::egui;
use variance_engine::core::graph::GraphKind;
use variance_engine::core::table::{DataTable, TableKind, YFormat};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::{BatchGraphItem, Session, recommend_graph_for_kind};

/// One selectable table row in [`BatchGraphsState`].
pub struct BatchGraphRow {
    /// Target data table.
    pub table: SheetId,
    /// Table sheet name.
    pub name: String,
    /// Current table type stored in the project.
    pub original_kind: TableKind,
    /// Optional suggested table-type conversion (e.g. an XY table whose X column is empty).
    pub switch_to_kind: Option<TableKind>,
    /// Whether the user chose to apply [`Self::switch_to_kind`] before creating the graph.
    pub apply_switch: bool,
    /// Whether this table is checked for graph creation.
    pub selected: bool,
    /// Graph type selected for this table.
    pub graph_kind: GraphKind,
    /// Graph type recommended by Variance for the effective table type.
    pub recommended_kind: GraphKind,
    /// Short explanation of [`Self::recommended_kind`].
    pub reason: &'static str,
    /// Whether the table contains plottable Y data.
    pub has_data: bool,
    /// Number of graphs already linked to this table.
    pub existing_graphs: usize,
    /// Row count used for the compact subtitle.
    used_rows: usize,
    /// Data set count used for the compact subtitle.
    datasets: usize,
    /// Replicate count used for the compact subtitle.
    replicates: usize,
    /// Whether the table uses replicate subcolumns.
    is_replicates: bool,
}

impl BatchGraphRow {
    /// Effective table type used to pick and create the graph.
    #[must_use]
    pub fn effective_kind(&self) -> TableKind {
        if self.apply_switch {
            self.switch_to_kind.unwrap_or(self.original_kind)
        } else {
            self.original_kind
        }
    }

    /// Formats a concise one-line summary of the table's structure.
    fn meta(&self) -> String {
        let mut s = tr(self.effective_kind().label()).into_owned();
        if self.has_data {
            let row_noun = tr(if self.used_rows == 1 { "row" } else { "rows" });
            let set_noun = tr(if self.datasets == 1 { "set" } else { "sets" });
            s.push_str(&format!(" · {} {row_noun} × {} {set_noun}", self.used_rows, self.datasets));
            if self.is_replicates && self.replicates > 1 {
                s.push_str(&crate::i18n::tr_args(" × {} reps", &[&self.replicates]));
            }
        } else {
            s.push_str(&tr(" · empty"));
        }
        if self.existing_graphs > 0 {
            let noun = tr(if self.existing_graphs == 1 { "graph" } else { "graphs" });
            s.push_str(&format!(" · {} {noun}", self.existing_graphs));
        }
        s
    }

    /// Converts this row into a [`BatchGraphItem`] for [`Session::new_graphs`].
    fn to_request(&self) -> BatchGraphItem {
        BatchGraphItem {
            table: self.table,
            kind: self.graph_kind,
            convert_table_to: self.apply_switch.then_some(self.effective_kind()),
        }
    }
}

/// State of the Create Graphs dialog.
pub struct BatchGraphsState {
    /// Tables offered for graph creation, in project order.
    pub rows: Vec<BatchGraphRow>,
}

impl BatchGraphsState {
    /// Builds dialog state for the given data table sheets.
    #[must_use]
    pub fn for_tables(session: &Session, tables: &[SheetId]) -> Self {
        let rows = tables
            .iter()
            .filter_map(|&id| {
                let sheet = session.project.sheet(id)?;
                let table = sheet.as_table()?;
                Some(row_from_table(session, id, &sheet.name, table))
            })
            .collect();
        Self { rows }
    }

    /// Builds dialog state listing every data table in `session`.
    #[must_use]
    pub fn all_tables(session: &Session) -> Self {
        Self::for_tables(session, &session.sheets(SheetKind::Data))
    }

    /// Recomputes the recommended graph type of `row` after toggling `apply_switch`.
    fn refresh_recommendation(row: &mut BatchGraphRow, session: &Session) {
        if let Some(table) = session.project.sheet(row.table).and_then(|s| s.as_table()) {
            let rec = recommend_graph_for_kind(table, row.effective_kind(), &session.prefs);
            row.recommended_kind = rec.kind;
            row.graph_kind = rec.kind;
            row.reason = rec.reason;
        }
    }
}

/// Builds one [`BatchGraphRow`] from a table and its recommendation.
fn row_from_table(session: &Session, id: SheetId, name: &str, table: &DataTable) -> BatchGraphRow {
    let rec = recommend_graph_for_kind(table, table.kind, &session.prefs);
    let existing_graphs = session
        .project
        .sheets
        .iter()
        .filter(|s| s.as_graph().is_some_and(|g| g.source == id && g.source_output.is_none()))
        .count();
    BatchGraphRow {
        table: id,
        name: name.to_string(),
        original_kind: table.kind,
        switch_to_kind: rec.suggested_table_kind,
        apply_switch: false,
        selected: false,
        graph_kind: rec.kind,
        recommended_kind: rec.kind,
        reason: rec.reason,
        has_data: rec.has_data,
        existing_graphs,
        used_rows: table.used_rows(),
        datasets: table.datasets.len(),
        replicates: table.replicates,
        is_replicates: table.y_format == YFormat::Replicates,
    }
}

/// Renders the Create Graphs dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut BatchGraphsState) -> bool {
    let mut open = true;
    let mut close = false;
    let mut create = false;
    window("Create Graphs").default_width(660.0).max_width(780.0).open(&mut open).show(ctx, |ui| {
        let p = theme::ui_palette(ui);
        ui.label(
            egui::RichText::new(tr(
                "Choose which tables to plot. Each table starts with a suggested graph type \
                 that you can adjust now or change later.",
            ))
            .size(12.0)
            .color(p.text_weak),
        );
        ui.add_space(6.0);
        selection_toolbar(ui, st, p);
        ui.add_space(4.0);
        table_list(ui, app, st, p);
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        let selected = st.rows.iter().filter(|r| r.selected).count();
        footer(ui, selected, p, &mut create, &mut close);
    });
    if create {
        let requests: Vec<BatchGraphItem> =
            st.rows.iter().filter(|r| r.selected).map(BatchGraphRow::to_request).collect();
        let r = app.session.new_graphs(&requests);
        if let Some(ids) = app.report(r) {
            // One template per number, so each language can agree its words with it.
            let template = if ids.len() == 1 { "Created {} graph" } else { "Created {} graphs" };
            app.status(crate::i18n::tr_args(template, &[&ids.len()]));
        }
        return false;
    }
    open && !close
}

/// Renders the quick-selection buttons (`Non-empty`, `Without graph`, `All`, `None`) and counter.
fn selection_toolbar(ui: &mut egui::Ui, st: &mut BatchGraphsState, p: &Palette) {
    let has_existing = st.rows.iter().any(|r| r.existing_graphs > 0);
    let selected = st.rows.iter().filter(|r| r.selected).count();
    let total = st.rows.len();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Select:")).size(12.0).color(p.text_weak));
        if ui.small_button(tr("Non-empty")).clicked() {
            for r in &mut st.rows {
                r.selected = r.has_data;
            }
        }
        if has_existing && ui.small_button(tr("Without graph")).clicked() {
            for r in &mut st.rows {
                r.selected = r.has_data && r.existing_graphs == 0;
            }
        }
        if ui.small_button(tr("All")).clicked() {
            for r in &mut st.rows {
                r.selected = true;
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

/// Renders the scrollable list of tables and their graph-type pickers.
fn table_list(ui: &mut egui::Ui, app: &App, st: &mut BatchGraphsState, p: &Palette) {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(3)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if st.rows.is_empty() {
                    ui.add_space(12.0);
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new(tr("No data tables in this project."))
                                .color(p.text_weak),
                        );
                    });
                    ui.add_space(12.0);
                    return;
                }
                for (index, row) in st.rows.iter_mut().enumerate() {
                    row_widget(ui, app, row, index, p);
                }
            });
        });
}

/// Renders one table row with checkbox, metadata, optional type-switch hint, and graph dropdown.
fn row_widget(ui: &mut egui::Ui, app: &App, row: &mut BatchGraphRow, index: usize, p: &Palette) {
    let fill = if index % 2 == 1 { p.faint } else { p.surface };
    egui::Frame::new().fill(fill).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut row.selected, "");
            let info_width = (ui.available_width() - 236.0).max(160.0);
            ui.allocate_ui_with_layout(
                egui::vec2(info_width, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_min_width(info_width);
                    ui.set_max_width(info_width);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let title_color = if row.has_data { p.text } else { p.text_weak };
                    let mut title = egui::RichText::new(&row.name).color(title_color);
                    if row.selected {
                        title = title.strong();
                    }
                    ui.add(egui::Label::new(title).truncate()).on_hover_text(&row.name);
                    ui.label(egui::RichText::new(row.meta()).size(11.5).color(p.text_weak));
                    if let Some(target_kind) = row.switch_to_kind {
                        let hint = crate::i18n::tr_args(
                            "Switch to {} (X column is empty)",
                            &[&tr(target_kind.label())],
                        );
                        if ui
                            .checkbox(
                                &mut row.apply_switch,
                                egui::RichText::new(hint).size(11.5).color(p.accent),
                            )
                            .changed()
                        {
                            BatchGraphsState::refresh_recommendation(row, &app.session);
                        }
                    }
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                graph_kind_combo(ui, row);
            });
        });
    });
}

/// Renders the suggested graph-type selector for one row.
fn graph_kind_combo(ui: &mut egui::Ui, row: &mut BatchGraphRow) {
    let options = GraphKind::for_table(row.effective_kind());
    let tooltip = crate::i18n::tr_args(
        "Suggested: {} - {}",
        &[&tr(row.recommended_kind.label()), &tr(row.reason)],
    );
    let resp = egui::ComboBox::from_id_salt(("batch_graph_kind", row.table))
        .width(220.0)
        .selected_text(tr(row.graph_kind.label()))
        .show_ui(ui, |ui| {
            for &kind in options {
                let text = if kind == row.recommended_kind {
                    crate::i18n::tr_args("{} (suggested)", &[&tr(kind.label())])
                } else {
                    tr(kind.label()).into_owned()
                };
                if ui.selectable_value(&mut row.graph_kind, kind, text).clicked() {
                    row.selected = true;
                }
            }
        });
    resp.response.on_hover_text(tooltip);
}

/// Renders the dialog footer with Cancel and Create buttons.
fn footer(ui: &mut egui::Ui, selected: usize, p: &Palette, create: &mut bool, close: &mut bool) {
    ui.horizontal(|ui| {
        let note = if selected == 0 {
            "Select at least one table to plot."
        } else {
            "All selected graphs are created in one undoable step."
        };
        ui.label(egui::RichText::new(tr(note)).size(12.0).color(p.text_weak));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = match selected {
                0 => tr("Create Graphs").into_owned(),
                1 => tr("Create 1 Graph").into_owned(),
                n => crate::i18n::tr_args("Create {} Graphs", &[&n]),
            };
            if theme::primary_button_enabled(ui, selected > 0, &label).clicked() {
                *create = true;
            }
            if theme::secondary_button(ui, "Cancel").clicked() {
                *close = true;
            }
        });
    });
}
