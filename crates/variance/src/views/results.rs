//! Results viewer: tabs of formatted results, warnings and output tables.

use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use eframe::egui::{self, Color32};
use egui_extras::{Column, TableBuilder};
use variance_engine::core::SheetId;
use variance_engine::core::format::PValueStyle;
use variance_engine::core::results::{OutputTable, ResultTab, ResultsSheet, RowStyle};

/// Draws a results sheet.
pub fn show(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(rs) = app.session.project.sheet(id).and_then(|s| s.as_results()).cloned() else {
        return;
    };
    results_header(ui, app, &rs);
    let p = crate::theme::ui_palette(ui);
    if rs.orphaned {
        ui.colored_label(
            p.warning,
            tr("The data table analysed by this sheet was deleted (orphaned results).").as_ref(),
        );
    }
    if let Some(e) = &rs.error {
        ui.add_space(8.0);
        ui.colored_label(p.red, format!("⚠ {e}"));
        return;
    }
    let Some(book) = rs.book else {
        ui.label(tr("Not computed yet.").as_ref());
        return;
    };
    for w in &book.warnings {
        ui.colored_label(p.warning, format!("⚠ {w}"));
    }
    ui.add_space(4.0);
    // Primary result tabs rendered as a crisp underline tab strip.
    let tab_labels: Vec<&str> = book.tabs.iter().map(|t| t.name.as_str()).collect();
    let mut tab_idx =
        if app.ui.results_tab < book.tabs.len() { app.ui.results_tab } else { usize::MAX };
    if crate::theme::tab_bar_indexed(ui, &mut tab_idx, &tab_labels, |_, _| {}) {
        app.ui.results_tab = tab_idx;
    }
    // Derived output tables (forest plots, QQ plots, residuals) on a quiet secondary strip.
    if book.outputs.is_empty() {
        ui.add_space(4.0);
    } else {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
            ui.label(egui::RichText::new(tr("Outputs:").as_ref()).size(11.5).color(p.text_weak));
            for (i, o) in book.outputs.iter().enumerate() {
                let idx = book.tabs.len() + i;
                let active = app.ui.results_tab == idx;
                let label = egui::RichText::new(format!("⊞ {}", o.name))
                    .size(12.0)
                    .color(if active { p.accent } else { p.text_weak });
                let btn = egui::Button::new(label)
                    .fill(if active { p.selection } else { p.faint })
                    .stroke(egui::Stroke::new(1.0, if active { p.accent } else { p.border }))
                    .corner_radius(3);
                if ui.add(btn).clicked() {
                    app.ui.results_tab = idx;
                }
            }
        });
        ui.add_space(4.0);
        ui.separator();
    }
    let digits = book.digits.max(1);
    if app.ui.results_tab >= book.tabs.len() {
        let oi = app.ui.results_tab - book.tabs.len();
        let Some(out) = book.outputs.get(oi) else {
            app.ui.results_tab = 0;
            return;
        };
        output_table_view(ui, app, id, oi, out, digits);
        return;
    }
    let tab_index = app.ui.results_tab.min(book.tabs.len().saturating_sub(1));
    let tab = &book.tabs[tab_index];
    if tab.rows.iter().any(|r| r.style == RowStyle::Paragraph) {
        narrative(ui, tab);
    } else {
        results_tab_table(ui, app, &rs.highlights, tab_index, tab, (digits, book.p_style));
    }
}

/// Top toolbar and input-table summary line of a results sheet.
fn results_header(ui: &mut egui::Ui, app: &mut App, rs: &ResultsSheet) {
    let def = variance_engine::analysis::find(&rs.analysis);
    ui.horizontal(|ui| {
        use crate::icons::{Icon, button};
        crate::icons::show(ui, Icon::ResultsSheet, 17.0);
        let p = crate::theme::ui_palette(ui);
        ui.label(
            egui::RichText::new(tr(def.map_or(rs.analysis.as_str(), |d| d.name)))
                .font(crate::theme::semibold(15.0))
                .color(p.text),
        );
        ui.add_space(10.0);
        if button(ui, Icon::Params, "Settings…")
            .on_hover_text(tr("Analysis settings (Ctrl+Shift+A)").as_ref())
            .clicked()
        {
            app.cmd(Cmd::ChangeParams);
        }
        if def.is_some_and(|d| d.family == variance_engine::analysis::Family::Simulation)
            && button(ui, Icon::Dice, "Run Simulation Again")
                .on_hover_text(tr("New random data (Shift+F9)").as_ref())
                .clicked()
        {
            app.cmd(Cmd::SimulateAgain);
        }
        if button(ui, Icon::Copy, "Copy")
            .on_hover_text(tr("Copy the tab shown to the clipboard (Ctrl+C)").as_ref())
            .clicked()
        {
            app.cmd(Cmd::Copy);
        }
        if button(ui, Icon::File, "Copy Methods")
            .on_hover_text(
                tr("Copy a manuscript-ready Statistical Analysis / Methods paragraph describing this analysis and its settings")
                    .as_ref(),
            )
            .clicked()
        {
            app.cmd(Cmd::CopyMethods);
        }
        if button(ui, Icon::Export, "Export…").clicked() {
            app.cmd(Cmd::ExportTable);
        }
        if button(ui, Icon::OpenLink, "Check in R…")
            .on_hover_text(
                tr("Verify these results independently in R: run Rscript right inside Variance, open the commented script in R / RStudio, or save the .R script and .csv data")
                    .as_ref(),
            )
            .clicked()
        {
            app.cmd(Cmd::CheckInR);
        }
        if button(ui, Icon::Script, "Check in Python…")
            .on_hover_text(
                tr("Verify these results independently in Python (NumPy / SciPy): run Python right inside Variance or save the standalone .py script and .csv data")
                    .as_ref(),
            )
            .clicked()
        {
            app.cmd(Cmd::CheckInPython);
        }
    });
    let input_name = app
        .session
        .project
        .sheet(rs.input)
        .map_or_else(|| tr("(deleted)").into_owned(), |s| s.name.clone());
    let locked_suffix = if rs.frozen { tr("  ·  locked") } else { std::borrow::Cow::Borrowed("") };
    let line =
        format!("{}{locked_suffix}", crate::i18n::tr_args("Input table: {}", &[&input_name]));
    ui.label(line);
}

/// Renders an analysis output data table (with plot/analyze buttons and per-cell exclusion menu).
fn output_table_view(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    oi: usize,
    out: &OutputTable,
    digits: usize,
) {
    ui.horizontal(|ui| {
        ui.label(crate::i18n::tr_args(
            "{} table, {} rows",
            &[&tr(out.table.kind.label()), &out.table.used_rows()],
        ));
        if crate::icons::button(ui, crate::icons::Icon::GraphSheet, "Plot These Results").clicked()
            && let Err(e) = app.session.new_graph(id, Some(oi), None)
        {
            app.status(e.to_string());
        }
        if crate::icons::button(ui, crate::icons::Icon::Analyze, "Analyze These Results").clicked()
        {
            app.cmd(Cmd::AnalyzeDialog);
        }
    });
    let t = &out.table;
    let cols = t.grid_columns();
    let n = t.used_rows();
    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .columns(Column::initial(90.0).at_least(40.0), cols.len())
        .header(20.0, |mut h| {
            for &c in &cols {
                h.col(|ui| {
                    let title = match c {
                        variance_engine::core::table::GridCol::RowTitle => String::new(),
                        variance_engine::core::table::GridCol::X => t.x_title.clone(),
                        variance_engine::core::table::GridCol::XError => tr("X error").into_owned(),
                        variance_engine::core::table::GridCol::Y(d, _) => {
                            t.datasets[d].title.clone()
                        }
                    };
                    ui.strong(title);
                });
            }
        })
        .body(|body| {
            body.rows(18.0, n, |mut row| {
                let r = row.index();
                for (ci, &c) in cols.iter().enumerate() {
                    row.col(|ui| output_table_cell(ui, app, (id, oi, r, ci), (t, c, digits)));
                }
            });
        });
}

/// Renders one cell of an analysis output table along with selection frame and context menu.
fn output_table_cell(
    ui: &mut egui::Ui,
    app: &mut App,
    pos: (SheetId, usize, usize, usize),
    data: (&variance_engine::core::table::DataTable, variance_engine::core::table::GridCol, usize),
) {
    let (id, oi, r, ci) = pos;
    let (t, c, digits) = data;
    let cell = t.cell(c, r);
    let mut v = match cell.value {
        variance_engine::core::table::CellValue::Number(x) => {
            variance_engine::core::format::format_sig(x, digits)
        }
        _ => cell.display(),
    };
    let rect = ui.max_rect();
    if app.ui.results_cursor == (r, ci) {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            0.0,
            egui::Stroke::new(1.2, ui.visuals().selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    }
    let mut text = egui::RichText::new(&v);
    if cell.excluded {
        v.push('*');
        text = egui::RichText::new(&v).italics().color(Color32::from_rgb(40, 90, 200));
    }
    let resp = ui.add(egui::Label::new(text).sense(egui::Sense::click()));
    if resp.clicked() || resp.secondary_clicked() {
        app.ui.results_cursor = (r, ci);
    }
    let dataset = match c {
        variance_engine::core::table::GridCol::Y(d, _) => Some(d),
        _ => None,
    };
    resp.context_menu(|ui| {
        use crate::icons::Icon;
        use crate::menus::widgets::{Leading, action_row, item, sep, style_menu};
        style_menu(ui);
        if let Some(d) = dataset
            && action_row(
                ui,
                true,
                Leading::Icon(Icon::Exclude),
                "Exclude / Include Value",
                "Ctrl+Shift+D",
            )
        {
            match app.session.toggle_results_exclusion(id, oi, &[(d, r)]) {
                Ok(true) => app.status("Value excluded from graphs and analyses of these results"),
                Ok(false) => app.status("Value included again"),
                Err(e) => app.status(e.to_string()),
            }
        }
        item(ui, app, Icon::Points, "Point Style…", "", Cmd::FormatPointsDialog);
        item(ui, app, Icon::Copy, "Copy", "Ctrl+C", Cmd::Copy);
        sep(ui);
        item(ui, app, Icon::Params, "Analysis Settings…", "Ctrl+Shift+A", Cmd::ChangeParams);
        item(ui, app, Icon::Recalc, "Recalculate All", "F9", Cmd::RecalcAll);
    });
}

/// Renders one value cell of a formatted results tab with tabular alignment, highlights,
/// selection frame, and context menu.
fn results_value_cell(
    ui: &mut egui::Ui,
    app: &mut App,
    highlights: &[(usize, usize, usize, variance_engine::core::style::Highlight)],
    pos: (usize, usize, usize),
    row: &variance_engine::core::results::ResultRow,
    fmt: (usize, PValueStyle),
) {
    let p = crate::theme::ui_palette(ui);
    let (tab_index, ri, c) = pos;
    let (digits, style) = fmt;
    let is_header = row.style == RowStyle::Header;
    let rect = ui.max_rect();
    if is_header {
        ui.painter().rect_filled(rect, 0.0, p.faint);
        if ri > 0 {
            ui.painter().hline(rect.x_range(), rect.top(), egui::Stroke::new(1.0, p.border));
        }
    } else if row.style != RowStyle::Blank {
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            egui::Stroke::new(0.5, p.border.gamma_multiply(0.6)),
        );
    }
    if let Some(h) =
        highlights.iter().find(|x| (x.0, x.1, x.2) == (tab_index, ri, c)).and_then(|x| x.3.color())
    {
        ui.painter().rect_filled(rect, 0.0, crate::paint::c32(h));
    }
    if app.ui.results_cursor == (ri, c) {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            0.0,
            egui::Stroke::new(1.2, p.accent),
            egui::StrokeKind::Inside,
        );
    }
    let cell = row.cells.get(c);
    let is_num = matches!(
        cell,
        Some(
            variance_engine::core::results::ResultValue::Number(_)
                | variance_engine::core::results::ResultValue::P(_)
                | variance_engine::core::results::ResultValue::Integer(_)
                | variance_engine::core::results::ResultValue::Interval(..)
        )
    );
    let is_sig = matches!(cell, Some(variance_engine::core::results::ResultValue::Stars(_)));
    let text = cell.map(|v| v.display(digits, style)).unwrap_or_default();
    let resp = ui
        .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(8.0);
            let rich = if is_num {
                egui::RichText::new(&text).font(egui::FontId::monospace(12.0))
            } else if is_sig && text.starts_with('*') {
                egui::RichText::new(&text).font(crate::theme::semibold(12.5)).color(p.accent)
            } else {
                egui::RichText::new(&text)
            };
            ui.add(egui::Label::new(rich).sense(egui::Sense::click()))
        })
        .inner;
    if resp.clicked() || resp.secondary_clicked() {
        app.ui.results_cursor = (ri, c);
    }
    resp.context_menu(|ui| results_cell_menu(ui, app, ri, c));
}

/// Renders a tabular results tab with clear section hierarchy, right-aligned numbers,
/// cell highlights, cursor highlight, and context menu.
fn results_tab_table(
    ui: &mut egui::Ui,
    app: &mut App,
    highlights: &[(usize, usize, usize, variance_engine::core::style::Highlight)],
    tab_index: usize,
    tab: &ResultTab,
    fmt: (usize, PValueStyle),
) {
    let p = crate::theme::ui_palette(ui);
    let ncol = tab.columns.len();
    TableBuilder::new(ui)
        .striped(false)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(310.0).at_least(90.0))
        .columns(Column::initial(136.0).at_least(50.0), ncol.max(1))
        .header(26.0, |mut h| {
            h.col(|ui| {
                let r = ui.max_rect();
                ui.painter().rect_filled(r, 0.0, p.faint);
                ui.painter().hline(
                    r.x_range(),
                    r.bottom(),
                    egui::Stroke::new(1.0, p.border_strong),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(tr(&tab.name).as_ref())
                        .font(crate::theme::semibold(12.5))
                        .color(p.text),
                );
            });
            for c in 0..ncol.max(1) {
                h.col(|ui| {
                    let r = ui.max_rect();
                    ui.painter().rect_filled(r, 0.0, p.faint);
                    ui.painter().hline(
                        r.x_range(),
                        r.bottom(),
                        egui::Stroke::new(1.0, p.border_strong),
                    );
                    let title = tab.columns.get(c).cloned().unwrap_or_default();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(title)
                                .font(crate::theme::semibold(12.5))
                                .color(p.text),
                        );
                    });
                });
            }
        })
        .body(|body| {
            body.rows(22.0, tab.rows.len(), |mut row| {
                let ri = row.index();
                let r = &tab.rows[ri];
                let is_header = r.style == RowStyle::Header;
                row.col(|ui| {
                    let rect = ui.max_rect();
                    if is_header {
                        ui.painter().rect_filled(rect, 0.0, p.faint);
                        if ri > 0 {
                            ui.painter().hline(
                                rect.x_range(),
                                rect.top(),
                                egui::Stroke::new(1.0, p.border),
                            );
                        }
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(&r.label)
                                .font(crate::theme::semibold(12.5))
                                .color(p.text),
                        );
                    } else if r.style != RowStyle::Blank {
                        ui.painter().hline(
                            rect.x_range(),
                            rect.bottom(),
                            egui::Stroke::new(0.5, p.border.gamma_multiply(0.6)),
                        );
                        ui.add_space(16.0);
                        ui.label(egui::RichText::new(&r.label).color(p.text));
                    }
                });
                for c in 0..ncol.max(1) {
                    row.col(|ui| {
                        results_value_cell(ui, app, highlights, (tab_index, ri, c), r, fmt);
                    });
                }
            });
        });
}

/// Context menu for a cell in a formatted results tab.
fn results_cell_menu(ui: &mut egui::Ui, app: &mut App, ri: usize, c: usize) {
    use crate::icons::Icon;
    use crate::menus::widgets::{
        Leading, action_row, item, plain, sep, style_menu, submenu, to_color32,
    };
    style_menu(ui);
    item(ui, app, Icon::Copy, "Copy", "Ctrl+C", Cmd::Copy);
    plain(ui, app, "Select All", "Ctrl+A", Cmd::SelectAll);
    sep(ui);
    item(ui, app, Icon::Params, "Analysis Settings…", "Ctrl+Shift+A", Cmd::ChangeParams);
    item(ui, app, Icon::DataSheet, "Analyzed Data…", "", Cmd::DataAnalyzedDialog);
    item(ui, app, Icon::NumberFormat, "Decimal Places…", "", Cmd::DecimalFormatDialog);
    item(ui, app, Icon::Points, "Point Style…", "", Cmd::FormatPointsDialog);
    item(ui, app, Icon::Recalc, "Recalculate All", "F9", Cmd::RecalcAll);
    sep(ui);
    submenu(ui, true, Leading::Icon(Icon::Highlight), "Cell Color", |ui| {
        for h in variance_engine::core::style::Highlight::CELL {
            if action_row(ui, true, Leading::Swatch(h.color().map(to_color32)), h.label(), "") {
                app.ui.results_cursor = (ri, c);
                app.cmd(Cmd::ResultsCellColor(h));
            }
        }
    });
}

/// A tab of sentences (narrative results): the questions in bold, the paragraphs wrapped.
fn narrative(ui: &mut egui::Ui, tab: &ResultTab) {
    egui::ScrollArea::vertical().id_salt("narrative").auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(780.0);
        for r in &tab.rows {
            match r.style {
                RowStyle::Header => {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&r.label).font(crate::theme::semibold(14.5)));
                }
                RowStyle::Blank => ui.add_space(8.0),
                RowStyle::Normal | RowStyle::Paragraph => {
                    ui.add(egui::Label::new(egui::RichText::new(&r.label).size(13.5)).wrap());
                }
            }
        }
    });
}
