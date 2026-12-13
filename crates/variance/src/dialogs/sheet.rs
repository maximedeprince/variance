//! Sheet, search, confirmation, and informational dialogs: Confirm, Find, Rename, Reorder,
//! About, and Keyboard Shortcuts.

use super::window;
use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::analysis::registry;
use variance_engine::core::graph::Annotation;
use variance_engine::core::table::GridCol;
use variance_engine::core::{SheetId, SheetKind};

/// Confirmation dialog state.
pub struct ConfirmState {
    /// Title.
    pub title: String,
    /// Message.
    pub message: String,
    /// Commands executed on "Yes".
    pub on_yes: Vec<Cmd>,
}

/// One search match returned by [`find_in_project`].
struct FindHit {
    /// Matched sheet identifier.
    sheet: SheetId,
    /// Human-readable description of the match.
    label: String,
    /// Optional `(row, grid_column)` location when the match lies inside a data table.
    cell: Option<(usize, GridCol)>,
}

/// Find dialog state.
#[derive(Default)]
pub struct FindState {
    /// Search query string entered by the user.
    query: String,
    /// Matching locations found across the active project.
    results: Vec<FindHit>,
}

/// Shows the About Variance window; returns `false` once closed.
pub(super) fn about(ctx: &egui::Context) -> bool {
    let mut open = true;
    window("About Variance").open(&mut open).show(ctx, |ui| {
        ui.heading(format!("Variance {}", variance_engine::core::APP_VERSION));
        ui.label(tr("Biostatistics, curve fitting and scientific graphing."));
        ui.label(crate::i18n::tr_args(
            "{} analyses · {} equations in the library",
            &[&registry().len(), &variance_engine::analysis::equations::LIBRARY.len()],
        ));
        ui.label(tr("Written in Rust."));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr("Zenodo DOI:"));
            if ui.link(variance_engine::core::CONCEPT_DOI).clicked() {
                let _ = variance_engine::system::open(variance_engine::core::CONCEPT_DOI_URL);
            }
            if ui.small_button(tr("Copy DOI").as_ref()).clicked() {
                ui.ctx().copy_text(variance_engine::core::CONCEPT_DOI_URL.to_string());
            }
        });
        ui.add_space(6.0);
        ui.label(
            tr("© 2026 Variance contributors. Free software under the GNU General Public License v3.0 or later."),
        );
        ui.label(
            tr("It includes open-source components whose licenses are listed in THIRD-PARTY-LICENSES.html, distributed with the program."),
        );
        // In the browser, the list is published next to the application.
        if cfg!(target_arch = "wasm32") {
            let label = tr("Open the list of licenses");
            ui.add(
                egui::Hyperlink::from_label_and_url(label.as_ref(), "THIRD-PARTY-LICENSES.html")
                    .open_in_new_tab(true),
            );
        }
    });
    open
}

/// Shows the Keyboard Shortcuts reference window; returns `false` once closed.
pub(super) fn shortcuts(ctx: &egui::Context) -> bool {
    let mut open = true;
    let list = [
        ("File", ""),
        ("Ctrl+N / Ctrl+O", "New project / open"),
        ("Ctrl+S / Ctrl+Shift+S", "Save / save as"),
        ("Ctrl+W", "Close the project"),
        ("Ctrl+Shift+E, Ctrl+P", "Export / print"),
        ("Ctrl+Shift+P / Ctrl+Shift+W", "Export to PowerPoint / Word"),
        ("Edit", ""),
        ("Ctrl+Z / Ctrl+Y (Ctrl+Shift+Z)", "Undo / redo"),
        ("Ctrl+X / C / V", "Cut / copy / paste"),
        ("Ctrl+Shift+V", "Paste with options"),
        ("Ctrl+A", "Select all"),
        ("Ctrl+Shift+D", "Exclude or include the selected values"),
        ("Ctrl+F", "Find (also in cell values)"),
        ("Ctrl+K", "Command Palette (sheets, analyses, commands)"),
        ("Data tables", ""),
        ("Typing", "Replaces the cell"),
        ("Enter / Shift+Enter", "Validate and go down / up"),
        ("Tab / Shift+Tab", "Validate and go right / left"),
        ("Arrows", "Move (Shift: extend the selection)"),
        ("F2, double-click", "Edit the cell"),
        ("Esc", "Cancel the edit"),
        ("Home / End, Ctrl+Home / Ctrl+End", "Start / end of the row, of the table"),
        ("PgUp / PgDn", "One screen up / down"),
        ("Del, Backspace", "Clear the selection"),
        ("Ctrl+Space, Shift+Space", "Select the column / the row"),
        ("Graphs and layouts", ""),
        ("Click, Shift+click, drag", "Select, add to the selection, move"),
        ("Handles", "Resize objects, graphs of layouts, the plot area"),
        ("Double-click", "Edit a text or a title, format an axis or a data set"),
        ("Arrows (Shift: 10 points)", "Nudge the selection"),
        ("Del", "Delete the selection (hide the legend or title)"),
        ("Ctrl+D, Ctrl+G / Ctrl+Shift+G", "Duplicate, group / ungroup"),
        ("Ctrl+B / I / U", "Bold / italic / underline"),
        ("Ctrl+Shift+. / Ctrl+Shift+,", "Larger / smaller text"),
        ("Ctrl+= (Ctrl++) / Ctrl+-, Ctrl+0", "Zoom in / out, actual size"),
        ("Esc", "Leave the drawing tool, clear the selection"),
        ("Sheets and analyses", ""),
        ("Ctrl+PgUp / PgDn", "Previous / next sheet"),
        ("Alt+1 … Alt+5", "Go to the tables / notes / results / graphs / layouts"),
        ("Ctrl+Shift+A", "Analysis settings"),
        ("F9 / Shift+F9", "Recalculate all / run the simulation again"),
        ("F2", "Rename the sheet (outside data tables)"),
        ("F1", "Help"),
    ];
    window("Keyboard Shortcuts").open(&mut open).show(ctx, |ui| {
        egui::Grid::new("sc").striped(true).show(ui, |ui| {
            for (k, d) in list {
                if d.is_empty() {
                    ui.strong(tr(k));
                } else {
                    ui.monospace(tr(k));
                }
                ui.label(tr(d));
                ui.end_row();
            }
        });
    });
    open
}

/// Shows the Rename Sheet dialog; returns `false` once closed.
pub(super) fn rename(ctx: &egui::Context, app: &mut App, id: SheetId, name: &mut String) -> bool {
    let mut open = true;
    let mut close = false;
    window("Rename Sheet").open(&mut open).show(ctx, |ui| {
        let r = ui.text_edit_singleline(name);
        r.request_focus();
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "OK").clicked()
                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    match app.session.rename(id, name) {
                        Ok(()) => close = true,
                        Err(e) => app.status(e.to_string()),
                    }
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Shows the Reorder Sheets dialog; returns `false` once closed.
pub(super) fn reorder(ctx: &egui::Context, app: &mut App, kind: &mut SheetKind) -> bool {
    let mut open = true;
    let mut close = false;
    window("Reorder Sheets").default_width(380.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            for k in SheetKind::ALL {
                ui.selectable_value(kind, k, crate::i18n::section_name(k));
            }
        });
        ui.separator();
        let ids = app.session.sheets(*kind);
        let mut action: Option<(SheetId, i32)> = None;
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for (i, id) in ids.iter().enumerate() {
                let name =
                    app.session.project.sheet(*id).map_or_else(String::new, |s| s.name.clone());
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(i > 0, egui::Button::new("⏶").small())
                        .on_hover_text(tr("Move up"))
                        .clicked()
                    {
                        action = Some((*id, -1));
                    }
                    if ui
                        .add_enabled(i + 1 < ids.len(), egui::Button::new("⏷").small())
                        .on_hover_text(tr("Move down"))
                        .clicked()
                    {
                        action = Some((*id, 1));
                    }
                    if ui
                        .add_enabled(i > 0, egui::Button::new("⏫").small())
                        .on_hover_text(tr("Move to top"))
                        .clicked()
                    {
                        action = Some((*id, -(i as i32)));
                    }
                    ui.label(name);
                });
            }
        });
        if let Some((id, d)) = action
            && let Err(e) = app.session.move_sheet(id, d)
        {
            app.status(e.to_string());
        }
        ui.separator();
        close = ui.button(tr("Close").as_ref()).clicked();
    });
    open && !close
}

/// Shows a Yes/No or Save/Discard/Cancel confirmation dialog; returns `false` once closed.
pub(super) fn confirm(ctx: &egui::Context, app: &mut App, st: &mut ConfirmState) -> bool {
    let mut open = true;
    let mut close = false;
    window(&st.title).open(&mut open).show(ctx, |ui| {
        ui.label(tr(&st.message).as_ref());
        ui.horizontal(|ui| {
            let quitting = st.on_yes.iter().any(|c| {
                matches!(c, Cmd::Quit | Cmd::NewProject | Cmd::DemoProject | Cmd::OpenPath(_))
            });
            if quitting && ui.button(tr("Save").as_ref()).clicked() {
                app.cmd(Cmd::Save);
                // Issued again after saving: they go ahead once the project is saved, or
                // ask again if saving was cancelled.
                for c in st.on_yes.drain(..) {
                    app.cmd(c);
                }
                close = true;
            }
            if ui.button(tr(if quitting { "Discard" } else { "Yes" }).as_ref()).clicked() {
                for c in st.on_yes.drain(..) {
                    if c == Cmd::Quit {
                        app.ui.quit_confirmed = true;
                    }
                    if matches!(c, Cmd::NewProject | Cmd::DemoProject | Cmd::OpenPath(_)) {
                        app.session.dirty = false;
                    }
                    app.cmd(c);
                }
                close = true;
            }
            if ui.button(tr("Cancel").as_ref()).clicked() {
                close = true;
            }
        });
    });
    if (!open || close) && matches!(st.on_yes.as_slice(), [Cmd::OpenConfirmedAttachment(_)]) {
        app.ui.dialog = super::Dialog::Attachments;
    }
    open && !close
}

/// Shows the project-wide Find dialog; returns `false` once closed.
pub(super) fn find(ctx: &egui::Context, app: &mut App, st: &mut FindState) -> bool {
    let mut open = true;
    window("Find").default_width(420.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            let r = ui.text_edit_singleline(&mut st.query);
            if (ui.button(tr("Find").as_ref()).clicked()
                || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
                && !st.query.is_empty()
            {
                let q = st.query.to_lowercase();
                st.results = find_in_project(app, &q);
                if st.results.is_empty() {
                    app.status(crate::i18n::tr_args(
                        "\u{201c}{}\u{201d} was not found",
                        &[&st.query],
                    ));
                }
            }
        });
        ui.label(
            egui::RichText::new(crate::i18n::tr_args("{} result(s)", &[&st.results.len()])).weak(),
        );
        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            for hit in &st.results {
                if ui.link(&hit.label).clicked() {
                    app.cmd(Cmd::Goto(hit.sheet));
                    // A cell found in a table: the cursor goes there.
                    if let Some((row, col)) = hit.cell {
                        let visible = app.session.project.table(hit.sheet, None).and_then(|t| {
                            crate::views::table::visible_columns(t, app.ui.table.hide_row_titles)
                                .iter()
                                .position(|c| *c == col)
                        });
                        if let Some(c) = visible {
                            let t = &mut app.ui.table;
                            t.table = Some(hit.sheet);
                            t.cursor = (row, c);
                            t.anchor = (row, c);
                            t.scroll_to_cursor = true;
                        }
                    }
                }
            }
        });
    });
    open
}

/// Every place of the project where `q` (lowercase) appears: sheet names, data set and row
/// titles, cell values, info sheets, graph titles, axis titles and texts, results.
fn find_in_project(app: &App, q: &str) -> Vec<FindHit> {
    let mut out = Vec::new();
    let has = |s: &str| s.to_lowercase().contains(q);
    for s in &app.session.project.sheets {
        if has(&s.name) {
            out.push(FindHit {
                sheet: s.id,
                label: crate::i18n::tr_args("{}: sheet name", &[&s.name]),
                cell: None,
            });
        }
        if let Some(t) = s.as_table() {
            for (i, d) in t.datasets.iter().enumerate() {
                if has(&d.title) {
                    out.push(FindHit {
                        sheet: s.id,
                        label: crate::i18n::tr_args("{}: data set {}", &[&s.name, &(i + 1)]),
                        cell: Some((0, GridCol::Y(i, 0))),
                    });
                }
            }
            for col in t.grid_columns() {
                for r in 0..t.used_rows() {
                    let text = match col {
                        GridCol::RowTitle => t.row_titles.get(r).cloned().unwrap_or_default(),
                        c => t.cell(c, r).display(),
                    };
                    if !text.is_empty() && has(&text) {
                        let what = match col {
                            GridCol::RowTitle => tr("row label").into_owned(),
                            GridCol::X | GridCol::XError => "X".to_string(),
                            GridCol::Y(d, _) => {
                                t.datasets.get(d).map_or_else(String::new, |x| x.title.clone())
                            }
                        };
                        out.push(FindHit {
                            sheet: s.id,
                            label: crate::i18n::tr_args(
                                "{}: row {}, {}: {}",
                                &[&s.name, &(r + 1), &what, &text],
                            ),
                            cell: Some((r, col)),
                        });
                    }
                }
            }
        }
        if let Some(i) = s.as_info()
            && (has(&i.notes) || i.constants.iter().any(|c| has(&c.name) || has(&c.value)))
        {
            out.push(FindHit {
                sheet: s.id,
                label: crate::i18n::tr_args("{}: info", &[&s.name]),
                cell: None,
            });
        }
        if let Some(g) = s.as_graph() {
            let texts = [&g.title, &g.x_axis.title, &g.y_axis.title, &g.y2_axis.title];
            if texts.iter().any(|t| has(t))
                || g.annotations
                    .iter()
                    .any(|a| matches!(a, Annotation::Text { text, .. } if has(text)))
            {
                out.push(FindHit {
                    sheet: s.id,
                    label: crate::i18n::tr_args("{}: graph text", &[&s.name]),
                    cell: None,
                });
            }
        }
        if let Some(r) = s.as_results().and_then(|r| r.book.as_ref()) {
            let found = r.tabs.iter().any(|t| {
                t.rows.iter().any(|row| {
                    has(&row.label)
                        || row.cells.iter().any(|c| has(&c.display(r.digits.max(1), r.p_style)))
                })
            });
            if found {
                out.push(FindHit {
                    sheet: s.id,
                    label: crate::i18n::tr_args("{}: results", &[&s.name]),
                    cell: None,
                });
            }
        }
        if out.len() >= 500 {
            break;
        }
    }
    out
}
