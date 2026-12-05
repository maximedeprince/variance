//! Dialogs for configuring info-sheet notes formatting and linked data table.

use super::edit;
use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::info::{NotesFont, NotesFormat};
use variance_engine::core::style::Color;
use variance_engine::core::{SheetId, SheetKind};

/// State of the Text Font… and Text Format… dialogs.
#[derive(Debug, Clone)]
pub struct NotesFormatState {
    /// Sheet.
    pub sheet: SheetId,
    /// Edited format.
    pub format: NotesFormat,
    /// Font page (`true`) or paragraph page.
    pub font_page: bool,
}

impl NotesFormatState {
    /// Dialog for the current format of a sheet.
    pub fn new(app: &App, sheet: SheetId, font_page: bool) -> Option<Self> {
        let format = app.session.project.sheet(sheet)?.as_info()?.format.clone();
        Some(Self { sheet, format, font_page })
    }
}

/// Draws the Text Font… or Text Format… dialog; returns `false` once closed.
pub fn format_dialog(ctx: &egui::Context, app: &mut App, st: &mut NotesFormatState) -> bool {
    let mut open = true;
    let mut close = false;
    let title = if st.font_page { "Text Font" } else { "Text Format" };
    crate::theme::dialog(title).resizable(false).open(&mut open).show(ctx, |ui| {
        let f = &mut st.format;
        if st.font_page {
            egui::Grid::new("notes_font").num_columns(2).show(ui, |ui| {
                ui.label(tr("Font:"));
                crate::theme::combo_box("notes_family").selected_text(tr(f.font.label())).show_ui(
                    ui,
                    |ui| {
                        for x in NotesFont::ALL {
                            ui.selectable_value(&mut f.font, x, tr(x.label()));
                        }
                    },
                );
                ui.end_row();
                ui.label(tr("Size:"));
                ui.add(
                    egui::DragValue::new(&mut f.size).range(4.0..=96.0).speed(0.5).suffix(" pt"),
                );
                ui.end_row();
                ui.label(tr("Color:"));
                let mut c = [f.color.r, f.color.g, f.color.b];
                if ui.color_edit_button_srgb(&mut c).changed() {
                    f.color = Color::rgb(c[0], c[1], c[2]);
                }
                ui.end_row();
                ui.label(tr("Style:"));
                ui.horizontal(|ui| {
                    ui.checkbox(&mut f.bold, tr("Bold"));
                    ui.checkbox(&mut f.italic, tr("Italic"));
                });
                ui.end_row();
            });
            ui.label(
                egui::RichText::new(tr(
                    "Applies to all the notes; use the toolbar for the selected text.",
                ))
                .small()
                .weak(),
            );
        } else {
            egui::Grid::new("notes_format").num_columns(3).show(ui, |ui| {
                let row = |ui: &mut egui::Ui, label: &str, v: &mut f32, max: f32| {
                    ui.label(tr(label));
                    ui.add(egui::DragValue::new(v).range(0.0..=max).speed(0.01).max_decimals(2));
                    ui.label(tr("in."));
                    ui.end_row();
                };
                ui.strong(tr("Indents"));
                ui.end_row();
                row(ui, "Left:", &mut f.left_indent, 5.0);
                row(ui, "Paragraph:", &mut f.paragraph_indent, 5.0);
                row(ui, "Right:", &mut f.right_indent, 5.0);
                row(ui, "Tab Spacing:", &mut f.tab_spacing, 5.0);
                ui.label(tr("Line Spacing:"));
                ui.add(
                    egui::DragValue::new(&mut f.line_spacing)
                        .range(0.5..=5.0)
                        .speed(0.05)
                        .max_decimals(2),
                );
                ui.label(tr("lines"));
                ui.end_row();
            });
            ui.checkbox(&mut f.wrap, tr("Text Wrap"));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                st.format.clamp();
                let format = st.format.clone();
                let label = if st.font_page { "Notes font" } else { "Notes format" };
                edit(app, st.sheet, label, |i| i.format = format);
                close = true;
            }
            if ui.button(tr("Cancel")).clicked() {
                close = true;
            }
        });
    });
    open && !close
}

/// Draws the Attach to a Table… dialog; returns `false` once closed.
pub fn link_dialog(
    ctx: &egui::Context,
    app: &mut App,
    st: &mut (SheetId, Option<SheetId>),
) -> bool {
    let mut open = true;
    let mut close = false;
    crate::theme::dialog("Attach to a Table").resizable(false).open(&mut open).show(ctx, |ui| {
        ui.label(tr("These notes document:"));
        let tables = app.session.sheets(SheetKind::Data);
        ui.radio_value(&mut st.1, None, tr("The whole project"));
        for t in tables {
            let name = app.session.project.sheet(t).map_or_else(String::new, |s| s.name.clone());
            ui.radio_value(&mut st.1, Some(t), crate::i18n::tr_args("Data table \"{}\"", &[&name]));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                let linked = st.1;
                edit(app, st.0, "Attach to a table", |i| i.linked_table = linked);
                close = true;
            }
            if ui.button(tr("Cancel")).clicked() {
                close = true;
            }
        });
    });
    open && !close
}
