//! Ribbon groups for project files, editing, sheet management, analyses, and sheet formatting.

use super::{State, item, labeled, menu_sep, palette_row, row, swatch_opt, tool};
use crate::app::App;
use crate::commands::Cmd;
use crate::icons::Icon;
use eframe::egui;
use variance_engine::core::SheetKind;
use variance_engine::core::graph::GraphKind;
use variance_engine::core::style::Highlight;

/// File group controls: New, Open/Recent, Save, Save As/Copy/Template.
pub(super) fn file(ui: &mut egui::Ui, app: &mut App) {
    row(ui, |ui| {
        let r = tool(
            ui,
            Icon::NewFile,
            "New project, data table or demonstration project",
            true,
            true,
            false,
        );
        egui::Popup::menu(&r).show(|ui| {
            if item(ui, Some(Icon::NewFile), "New Project", "Ctrl+N", true) {
                app.cmd(Cmd::NewProject);
            }
            if item(ui, Some(Icon::DataSheet), "New Table…", "", true) {
                app.cmd(Cmd::NewTableDialog);
            }
            menu_sep(ui);
            if item(ui, Some(Icon::Demo), "Open the Demonstration Project", "", true) {
                app.cmd(Cmd::DemoProject);
            }
        });
        let r =
            tool(ui, Icon::Open, "Open a project, or one of the recent files", true, true, false);
        egui::Popup::menu(&r).show(|ui| {
            if item(ui, Some(Icon::Open), "Open…", "Ctrl+O", true) {
                app.cmd(Cmd::Open);
            }
            let recent = app.session.prefs.recent_files.clone();
            if !recent.is_empty() {
                menu_sep(ui);
                for f in recent.into_iter().take(8) {
                    let name = std::path::Path::new(&f)
                        .file_name()
                        .map_or_else(|| f.clone(), |n| n.to_string_lossy().to_string());
                    if item(ui, Some(Icon::File), &name, "", true) {
                        app.cmd(Cmd::OpenPath(f.into()));
                    }
                }
            }
        });
    });
    row(ui, |ui| {
        if tool(ui, Icon::Save, "Save the project (Ctrl+S)", true, false, false).clicked() {
            app.cmd(Cmd::Save);
        }
        let r = tool(ui, Icon::SaveAs, "Save as, save a copy or a template", true, true, false);
        egui::Popup::menu(&r).show(|ui| {
            if item(ui, Some(Icon::SaveAs), "Save As…", "Ctrl+Shift+S", true) {
                app.cmd(Cmd::SaveAs);
            }
            if item(ui, Some(Icon::Duplicate), "Save a Copy…", "", true) {
                app.cmd(Cmd::SaveCopy);
            }
            if item(ui, Some(Icon::SaveAs), "Save as Template…", "", true) {
                app.cmd(Cmd::SaveTemplate);
            }
        });
    });
}

/// Sheet group controls: create/duplicate/delete on the top row, tag/lock/attach below.
pub(super) fn sheet(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let has = st.sheet.is_some();
    row(ui, |ui| sheet_manage_row(ui, app, st, has));
    row(ui, |ui| sheet_status_row(ui, app, st, has));
}

/// Top row of the Sheets group: New Sheet menu, Duplicate menu, and Delete.
fn sheet_manage_row(ui: &mut egui::Ui, app: &mut App, st: &State, has: bool) {
    let r = tool(
        ui,
        Icon::NewSheet,
        "New table, graph, layout, notes or sticky note",
        true,
        true,
        false,
    );
    egui::Popup::menu(&r).show(|ui| {
        if item(ui, Some(Icon::DataSheet), "New Table…", "", true) {
            app.cmd(Cmd::NewTableDialog);
        }
        if item(
            ui,
            Some(Icon::GraphSheet),
            "New Graph of These Data",
            "",
            matches!(st.kind, Some(SheetKind::Data | SheetKind::Results)),
        ) {
            app.cmd(Cmd::NewGraph);
        }
        if item(ui, Some(Icon::LayoutSheet), "New Layout…", "", true) {
            app.cmd(Cmd::NewLayoutDialog);
        }
        if item(ui, Some(Icon::InfoSheet), "New Notes Sheet", "", true) {
            app.cmd(Cmd::NewInfo);
        }
        if item(ui, Some(Icon::Note), "Sticky Note", "", has) {
            app.cmd(Cmd::FloatingNote(Highlight::Yellow));
        }
    });
    let r = tool(ui, Icon::Duplicate, "Duplicate the sheet or its linked sheets", has, true, false);
    egui::Popup::menu(&r).show(|ui| {
        if item(ui, Some(Icon::Duplicate), "Duplicate Sheet", "", true) {
            app.cmd(Cmd::DuplicateSheet);
        }
        if item(ui, Some(Icon::LinkedSheets), "Duplicate Linked Sheets…", "", true) {
            app.cmd(Cmd::DuplicateLinkedSheets);
        }
        if item(
            ui,
            Some(Icon::RepeatOnTable),
            "Reuse the Analyses and Graphs of Another Table…",
            "",
            true,
        ) {
            app.cmd(Cmd::RepeatOnTable);
        }
        if item(ui, Some(Icon::LinkedSheets), "Copy Linked Sheets with an Empty Table…", "", true)
        {
            app.cmd(Cmd::CopyLinkedSheets);
        }
    });
    if tool(ui, Icon::Delete, "Delete the selected sheet(s)", has, false, false).clicked() {
        app.cmd(Cmd::DeleteSheet);
    }
}

/// Bottom row of the Sheets group: Color tag menu, Lock toggle, and Attachments.
fn sheet_status_row(ui: &mut egui::Ui, app: &mut App, st: &State, has: bool) {
    let r = tool(ui, Icon::Highlight, "Color tag of the sheet in the navigator", has, true, false);
    egui::Popup::menu(&r).show(|ui| {
        for h in Highlight::SHEET {
            if swatch_opt(ui, h.color(), h.label()) {
                app.cmd(Cmd::Highlight(h));
            }
        }
    });
    if tool(ui, Icon::Freeze, "Lock the sheet: no recalculation, no editing", has, false, st.frozen)
        .clicked()
    {
        app.cmd(Cmd::FreezeSheet);
    }
    if tool(ui, Icon::Attach, "Attachments and voice memos of the sheet", has, false, false)
        .clicked()
    {
        app.cmd(Cmd::AttachFile);
    }
}

/// Undo and Redo column inside the Edit group.
pub(super) fn undo(ui: &mut egui::Ui, app: &mut App) {
    // "Undo <step>" is translated before the shortcut is appended (see `i18n::tr`).
    let tip = |verb: &str, step: Option<&str>, keys: &str| {
        let action = step.map_or_else(|| verb.to_string(), |l| format!("{verb} {l}"));
        format!("{} ({keys})", crate::i18n::tr(&action))
    };
    let undo_tip = tip("Undo", app.session.undo.undo_label(), "Ctrl+Z");
    let redo_tip = tip("Redo", app.session.undo.redo_label(), "Ctrl+Y");
    let (can_undo, can_redo) = (app.session.undo.can_undo(), app.session.undo.can_redo());
    if tool(ui, Icon::Undo, &undo_tip, can_undo, false, false).clicked() {
        app.cmd(Cmd::Undo);
    }
    if tool(ui, Icon::Redo, &redo_tip, can_redo, false, false).clicked() {
        app.cmd(Cmd::Redo);
    }
}

/// Cut, Copy, Paste, and Paste Special column inside the Edit group.
pub(super) fn clipboard(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let editable = st.is(SheetKind::Data) || st.is(SheetKind::Info);
    let cut = editable || (st.canvas() && st.objects);
    let copy = st.sheet.is_some();
    let paste = editable || st.canvas();
    row(ui, |ui| {
        if tool(ui, Icon::Cut, "Cut (Ctrl+X)", cut, false, false).clicked() {
            app.cmd(Cmd::Cut);
        }
        if tool(ui, Icon::Copy, "Copy (Ctrl+C)", copy, false, false).clicked() {
            app.cmd(Cmd::Copy);
        }
    });
    row(ui, |ui| {
        if tool(ui, Icon::Paste, "Paste (Ctrl+V)", paste, false, false).clicked() {
            app.cmd(Cmd::Paste);
        }
        let r =
            tool(ui, Icon::PasteSpecial, "Paste transposed or with options", editable, true, false);
        egui::Popup::menu(&r).show(|ui| {
            if item(ui, Some(Icon::PasteSpecial), "Paste Transposed", "", true) {
                app.cmd(Cmd::PasteTranspose);
            }
            if item(ui, None, "Paste Special…", "Ctrl+Shift+V", st.is(SheetKind::Data)) {
                app.cmd(Cmd::PasteSpecial);
            }
        });
    });
}

/// Analyses group controls: quick-launch analysis icons, Analyze chooser, settings, recalc, dice.
pub(super) fn analysis(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let quick = [
        (Icon::FitCurve, "nonlin", "Nonlinear regression (curve fitting)"),
        (Icon::LinearFit, "linear", "Simple linear regression"),
        (Icon::TTest, "ttest", "t test: compare two groups"),
        (Icon::Anova, "anova1", "One-way ANOVA: compare three or more groups"),
        (Icon::Survival, "survival", "Survival curves (Kaplan-Meier)"),
        (Icon::BoxPlot, "descriptive", "Descriptive statistics"),
    ];
    let results = st.is(SheetKind::Results);
    row(ui, |ui| {
        for (icon, id, tip) in quick {
            if tool(ui, icon, tip, st.accepts(id), false, false).clicked() {
                app.cmd(Cmd::RunAnalysis(id));
            }
        }
    });
    row(ui, |ui| {
        let can = st.input.is_some();
        if labeled(
            ui,
            Icon::Analyze,
            "Analyze",
            "Choose an analysis of these data: regressions, comparisons, survival, transforms…",
            can,
        )
        .clicked()
        {
            app.cmd(Cmd::AnalyzeDialog);
        }
        if tool(
            ui,
            Icon::Params,
            "Edit the settings of this analysis (Ctrl+Shift+A)",
            results,
            false,
            false,
        )
        .clicked()
        {
            app.cmd(Cmd::ChangeParams);
        }
        if tool(ui, Icon::Recalc, "Recalculate every analysis", true, false, false).clicked() {
            app.cmd(Cmd::RecalcAll);
        }
        if tool(ui, Icon::Dice, "Run the simulation again (Shift+F9)", results, false, false)
            .clicked()
        {
            app.cmd(Cmd::SimulateAgain);
        }
    });
}

/// Format (Change) group controls: graph type/format/palette on top, table/point controls below.
pub(super) fn change(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let graph = st.is(SheetKind::Graph);
    let table = st.is(SheetKind::Data);
    let results = st.is(SheetKind::Results);
    row(ui, |ui| change_graph_row(ui, app, st, graph));
    row(ui, |ui| change_table_row(ui, app, table, results));
}

/// Top row of the Format group: Graph Type, Format Graph, Palette, Match Graphs.
fn change_graph_row(ui: &mut egui::Ui, app: &mut App, st: &State, graph: bool) {
    let r = tool(
        ui,
        Icon::GraphType,
        "Change the type of graph",
        graph && st.input.is_some(),
        true,
        false,
    );
    egui::Popup::menu(&r).show(|ui| {
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                for &k in st.input.map_or(&[][..], GraphKind::for_table) {
                    if item(ui, Some(Icon::GraphSheet), k.label(), "", true) {
                        app.cmd(Cmd::GraphType(k));
                    }
                }
            });
        });
    });
    if tool(ui, Icon::FormatGraph, "Format the graph: data sets, axes, colors", graph, false, false)
        .clicked()
    {
        app.cmd(Cmd::FormatGraph);
    }
    let r = tool(ui, Icon::Palette, "Palette of the graph", graph, true, false);
    egui::Popup::menu(&r).show(|ui| {
        if item(ui, Some(Icon::ChevronLeft), "Previous Palette", "", true) {
            app.cmd(Cmd::CycleScheme(-1));
        }
        if item(ui, Some(Icon::ChevronRight), "Next Palette", "", true) {
            app.cmd(Cmd::CycleScheme(1));
        }
        if item(ui, Some(Icon::Palette), "Edit Palettes…", "", true) {
            app.cmd(Cmd::DefineColorScheme);
        }
        menu_sep(ui);
        let mut schemes: Vec<(String, Vec<variance_engine::core::style::Color>)> = app
            .session
            .project
            .color_schemes
            .iter()
            .map(|s| (s.name.clone(), s.colors.clone()))
            .collect();
        schemes.extend(
            variance_engine::core::style::builtin_schemes().into_iter().map(|s| (s.name, s.colors)),
        );
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                for (name, colors) in schemes {
                    if palette_row(ui, &colors, &name) {
                        app.cmd(Cmd::ColorScheme(name));
                    }
                }
            });
        });
    });
    if tool(ui, Icon::MatchGraphs, "Match graphs to an example graph", graph, false, false)
        .clicked()
    {
        app.cmd(Cmd::MatchGraphs);
    }
}

/// Bottom row of the Format group: Sort, Exclude, Number Format, Format Points.
fn change_table_row(ui: &mut egui::Ui, app: &mut App, table: bool, results: bool) {
    let r = tool(ui, Icon::Sort, "Sort or reverse the rows", table, true, false);
    egui::Popup::menu(&r).show(|ui| {
        if item(ui, Some(Icon::Sort), "Sort by X", "", true) {
            app.cmd(Cmd::SortByX);
        }
        if item(ui, Some(Icon::Sort), "Sort by Row Label", "", true) {
            app.cmd(Cmd::SortByRowTitle);
        }
        if item(ui, None, "Reverse Rows", "", true) {
            app.cmd(Cmd::ReverseRows);
        }
    });
    if tool(
        ui,
        Icon::Exclude,
        "Exclude or include the selected values (Ctrl+Shift+D)",
        table || results,
        false,
        false,
    )
    .clicked()
    {
        app.cmd(Cmd::ExcludeValues);
    }
    let number = if results { Cmd::DecimalFormatDialog } else { Cmd::NumberFormatDialog };
    if tool(
        ui,
        Icon::NumberFormat,
        "Number of decimals and number format",
        table || results,
        false,
        false,
    )
    .clicked()
    {
        app.cmd(number);
    }
    if tool(
        ui,
        Icon::Points,
        "Format points: color, symbol and size of the selected values in every graph",
        table || results,
        false,
        false,
    )
    .clicked()
    {
        app.cmd(Cmd::FormatPointsDialog);
    }
}
